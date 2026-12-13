use super::*;
use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

impl Gateway {
    pub(super) fn pair(&self, pin: &str, ts: i64) -> Result<Secret<String>> {
        if !(6..=12).contains(&pin.len()) || !pin.bytes().all(|b| b.is_ascii_digit()) {
            return Err(BAD);
        }
        let code = Secret::new(format!("{:016x}", u64::from_le_bytes(random()?)));
        let salt = SaltString::encode_b64(&random::<16>()?).map_err(|_| DOWN)?;
        let hash = Argon2::default()
            .hash_password(pin.as_bytes(), &salt)
            .map_err(|_| DOWN)?
            .to_string();
        if sql(self.state.execute(
            "update bot set code=?,expires=?,pin=?,failures=0,locked=0 where owner is null",
            params![digest(code.expose()), ts + 300, hash],
        ))? == 0
        {
            return Err(DENY);
        }
        Ok(code)
    }
    pub(super) fn verify_pin(&self, pin: &str, ts: i64) -> Result<bool> {
        let Some(hash) = sql(self
            .state
            .query_row(
                "select pin from bot where pin is not null and locked<=?",
                [ts],
                |r| r.get::<_, String>(0),
            )
            .optional())?
        else {
            return Ok(false);
        };
        let parsed = PasswordHash::new(&hash).map_err(|_| DOWN)?;
        if Argon2::default()
            .verify_password(pin.as_bytes(), &parsed)
            .is_ok()
        {
            sql(self.state.execute("update bot set failures=0,locked=0", []))?;
            return Ok(true);
        }
        sql(self.state.execute("update bot set alert=?1,locked=?1+(30 << min(failures,7)),failures=min(8,failures+1),grant=null",[ts]))?;
        eprintln!("Jarvis security alert. Vault PIN rejected. Access temporarily locked.");
        Ok(false)
    }
    fn queue(&self, body: Option<&str>, message: Option<i64>, due: i64, temp: bool) -> Result<()> {
        if sql(self.state.execute("insert into outbox(body,message,due,temporary) select ?,?,?,? where (select count(*) from outbox)<256",params![body,message,due,temp]))?==0{return Err(LIMIT)}
        Ok(())
    }
    fn update(&mut self, u: &Value, ts: i64) -> Result<()> {
        let Some(id) = u["update_id"]
            .as_i64()
            .filter(|id| (0..i64::MAX).contains(id))
        else {
            return Ok(());
        };
        // Claim before calling the brain so replay cannot repeat a write.
        if sql(self
            .state
            .execute("update bot set offset=?1+1 where offset<=?1", [id]))?
            == 0
        {
            return Ok(());
        }
        let m = &u["message"];
        let Some(chat) = m["chat"]["id"].as_i64().filter(|id| *id > 0) else {
            return Ok(());
        };
        if m["chat"]["type"] != "private"
            || m["from"]["id"] != chat
            || !m["forward_origin"].is_null()
            || !m["via_bot"].is_null()
        {
            return Ok(());
        }
        let Some(s) = m["text"]
            .as_str()
            .filter(|s| s.len() <= 1024 && !s.chars().any(char::is_control))
        else {
            return Ok(());
        };
        let owner: Option<i64> = sql(self
            .state
            .query_row("select owner from bot", [], |r| r.get(0)))?;
        if owner.is_none() {
            let Some(code) = s.strip_prefix("/pair ") else {
                return Ok(());
            };
            if sql(self.state.execute(
                "update bot set owner=?,code=null where owner is null and code=? and expires>? and expires<=?",
                params![chat,digest(code),ts,ts+300],
            ))? != 0
            {
                self.queue(Some("Paired."), None, ts, false)?
            }
            return Ok(());
        }
        if owner != Some(chat) || s.starts_with("/pair") {
            return Ok(());
        }
        let temp = s.starts_with("/vault");
        if store(self.db.contains_secret(s))? && !temp {
            return Ok(());
        }
        let reply = if temp {
            if let Some(mid) = m["message_id"].as_i64() {
                self.queue(None, Some(mid), ts, false)?
            }
            sql(self
                .state
                .execute("insert into audit(ts,code) values(?,0)", [ts]))?;
            if let Some((label, pin)) = s.strip_prefix("/vault ").and_then(|s| s.rsplit_once(' ')) {
                if self.verify_pin(pin, ts)? && store(self.db.lookup(label))?.is_some() {
                    sql(self.state.execute(
                        "update bot set grant=?,until=?",
                        params![digest(label), ts + self.delay],
                    ))?;
                    "Confirm on the local console before this notice expires."
                } else {
                    "Access denied."
                }
            } else {
                "Use /vault LABEL PIN. Confirm locally."
            }
            .to_owned()
        } else {
            let command = match s {
                "/help" | "/start" => {
                    return self.queue(
                        Some("/status /reminders /emergency /vault /queue /help"),
                        None,
                        ts,
                        false,
                    )
                }
                "/status" => "status".into(),
                "/reminders" => "list reminders".into(),
                "/nodes" => "nodes".into(),
                "/queue" => {
                    let pending = store(self.db.listing(Listing::Questions))?;
                    if pending.is_empty() {
                        return self.queue(Some("No queued questions."), None, ts, false);
                    } else {
                        let text: String = pending.join("\n").chars().take(1024).collect();
                        if store(self.db.contains_secret(&text))? {
                            return Err(DENY);
                        }
                        return self.queue(Some(&text), None, ts, false);
                    }
                }
                "/emergency" => "emergency help".into(),
                _ if s.starts_with("/emergency ") || s.starts_with("/remind ") => s[1..].to_owned(),
                _ if s.starts_with('/') => return Ok(()),
                _ => s.to_owned(),
            };
            self.talk(&command, Channel::Telegram)?
        };
        let text: String = reply.chars().take(1024).collect();
        self.queue(Some(&text), None, ts, temp)
    }
}
pub(super) trait BotApi {
    fn call(&mut self, method: &str, body: &Value) -> std::result::Result<Value, i64>;
}
struct Telegram {
    agent: ureq::Agent,
    token: Secret<String>,
    origin: String,
}
impl BotApi for Telegram {
    fn call(&mut self, method: &str, body: &Value) -> std::result::Result<Value, i64> {
        let url = format!("{}/bot{}/{}", self.origin, self.token.expose(), method);
        let data = self
            .agent
            .post(url)
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|_| 0)?
            .body_mut()
            .with_config()
            .limit(262144)
            .read_to_vec()
            .map_err(|_| 0)?;
        let mut response: Value = serde_json::from_slice(&data).map_err(|_| 0)?;
        if response["ok"] != true {
            return Err(response["parameters"]["retry_after"].as_i64().unwrap_or(0));
        }
        Ok(response["result"].take())
    }
}
pub(super) fn step(g: &Shared, api: &mut impl BotApi, clock: &impl Clock) -> Result<i64> {
    let ts = clock.unix_seconds().ok_or(DOWN)?;
    let (offset, wait, next) = {
        let gate = g.lock().map_err(|_| DOWN)?;
        let (offset, owner): (i64, Option<i64>) =
            sql(gate
                .state
                .query_row("select offset,owner from bot", [], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                }))?;
        let next = sql(gate
            .state
            .query_row(
                "select id,body,message,due,temporary,tries from outbox order by due,id limit 1",
                [],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<i64>>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, bool>(4)?,
                        r.get::<_, i64>(5)?,
                    ))
                },
            )
            .optional())?;
        let wait = next.as_ref().map_or(50, |n| (n.3 - ts).clamp(0, 50));
        let pending = if let Some((id, text, mid, _, temp, tries)) = next.filter(|_| wait == 0) {
            let chat = owner.ok_or(DOWN)?;
            let (method, body) = if let Some(mid) = mid {
                ("deleteMessage", json!({"chat_id":chat,"message_id":mid}))
            } else {
                let text = text.ok_or(DOWN)?;
                if store(gate.db.contains_secret(&text))? {
                    sql(gate.state.execute("delete from outbox where id=?", [id]))?;
                    return Ok(0);
                }
                (
                    "sendMessage",
                    json!({"chat_id":chat,"text":text,"link_preview_options":{"is_disabled":true}}),
                )
            };
            Some((id, method, body, temp, tries))
        } else {
            None
        };
        (offset, wait, pending)
    };
    if let Some((id, method, body, temp, tries)) = next {
        let result = api.call(method, &body);
        let ts = clock.unix_seconds().ok_or(DOWN)?;
        let gate = g.lock().map_err(|_| DOWN)?;
        match result {
            Ok(v) if temp => {
                let mid = v["message_id"].as_i64().ok_or(DOWN)?;
                sql(gate.state.execute(
                    "update outbox set message=?,body=null,temporary=0,due=?,tries=0 where id=?",
                    params![mid, ts + gate.delay, id],
                ))?;
            }
            Err(after) if tries < 8 => {
                let delay = after.clamp(0, 86400).max(1 << tries);
                sql(gate.state.execute(
                    "update outbox set due=?,tries=tries+1 where id=?",
                    params![ts + delay, id],
                ))?;
                return Ok(after.clamp(0, 86400));
            }
            _ => {
                sql(gate.state.execute("delete from outbox where id=?", [id]))?;
            }
        }
    } else {
        let result = match api.call(
            "getUpdates",
            &json!({"offset":offset,"timeout":wait,"limit":8,"allowed_updates":["message"]}),
        ) {
            Ok(v) => v,
            Err(n) if n > 0 => return Ok(n.min(86400)),
            _ => return Err(DOWN),
        };
        let ts = clock.unix_seconds().ok_or(DOWN)?;
        let mut gate = g.lock().map_err(|_| DOWN)?;
        for u in result.as_array().ok_or(DOWN)?.iter().take(8) {
            gate.update(u, ts)?
        }
    }
    Ok(0)
}
pub fn poll(g: Shared, token: Secret<String>) -> Result<()> {
    if token.expose().is_empty()
        || !token
            .expose()
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":_-".contains(&b))
    {
        return Err(BAD);
    }
    // Explicit ring selection for the target RAM and build budget.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(65)))
        .build()
        .into();
    let mut api = Telegram {
        agent,
        token,
        origin: "https://api.telegram.org".into(),
    };
    let mut retry = 1;
    loop {
        let delay = match step(&g, &mut api, &system()) {
            Ok(n) => {
                retry = 1;
                n
            }
            Err(_) => {
                retry = (retry * 2).min(120);
                retry
            }
        };
        if delay > 0 {
            system().sleep_ms(delay as u64 * 1000)
        }
    }
}

#[tokio::test]
async fn bot_http() {
    use axum::{extract::Path, routing::post};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let app=Router::new().route("/botfixture/{method}",post(|Path(method):Path<String>,Json(v):Json<Value>|async move{
 match method.as_str(){
 "getUpdates" if v["timeout"]==50 && v["offset"]==0=>
 Json(json!({"ok":true,"result":[{"update_id":17,"message":{"chat":{"id":9,"type":"private"},"from":{"id":9},"text":"calculate 9 / 3"}}]})).into_response(),
 "sendMessage" if v["chat_id"]==9 && v["text"].as_str().is_some_and(|s|s.contains('3'))=>
 (LIMIT,Json(json!({"ok":false,"parameters":{"retry_after":23}}))).into_response(),
 _=>BAD.into_response()
 }
 }));
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    tokio::task::spawn_blocking(move || {
        let mut api = Telegram {
            agent: ureq::Agent::config_builder()
                .proxy(None)
                .http_status_as_error(false)
                .timeout_global(Some(Duration::from_secs(3)))
                .build()
                .into(),
            token: Secret::new("fixture".into()),
            origin,
        };
        let g = Gateway::open(":memory:", ":memory:", 30).unwrap();
        g.lock()
            .unwrap()
            .state
            .execute("update bot set owner=9", [])
            .unwrap();
        let clock = jarvis_core::Fake::default();
        assert_eq!(step(&g, &mut api, &clock), Ok(0));
        assert_eq!(step(&g, &mut api, &clock), Ok(23));
    })
    .await
    .unwrap();
    server.abort()
}
