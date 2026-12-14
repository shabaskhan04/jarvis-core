mod cli;
pub mod cloud;
mod mcp;
mod telegram;
#[cfg(test)]
mod tests;
mod voice;
use axum::{
    body::to_bytes,
    extract::{Query, Request, State},
    http::StatusCode as Code,
    response::{sse::Event, IntoResponse, Response, Sse},
    Json, Router,
};
pub use cli::*;
use jarvis_brain::{Brain, Context, Reply};
use jarvis_core::{Clock, Fs, Secret, System};
use jarvis_storage::{
    retrieval::{Answer, Channel, Config, Embedder},
    Listing, Store,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
pub use telegram::poll;
type Shared = Arc<Mutex<Gateway>>;
type Result<T> = std::result::Result<T, Code>;
const BAD: Code = Code::BAD_REQUEST;
const DENY: Code = Code::FORBIDDEN;
const DOWN: Code = Code::SERVICE_UNAVAILABLE;
const MISS: Code = Code::NOT_FOUND;
const LIMIT: Code = Code::TOO_MANY_REQUESTS;
const AUTH: Code = Code::UNAUTHORIZED;
const LARGE: Code = Code::PAYLOAD_TOO_LARGE;
const ROUTES: &[(&str, &str, &str)] = &[
    ("POST", "/v1/chat", "chat"),
    ("POST", "/v1/voice/say", "voice"),
    ("POST", "/v1/voice/listen", "voice"),
    ("GET", "/v1/memory/search", "memory:read"),
    ("POST", "/v1/memory/add", "memory:write"),
    ("GET", "/v1/facts/{subject}/{key}", "memory:read"),
    ("PUT", "/v1/facts/{subject}/{key}", "memory:write"),
    ("DELETE", "/v1/facts/{subject}/{key}", "memory:write"),
    ("GET", "/v1/vault/labels", "vault:list"),
    ("POST", "/v1/vault/get", "vault:read"),
    ("PUT", "/v1/vault/item", "vault:write"),
    ("GET", "/v1/reminders", "time"),
    ("POST", "/v1/reminders", "time"),
    ("DELETE", "/v1/reminders", "time"),
    ("GET", "/v1/schedules", "time"),
    ("POST", "/v1/schedules", "time"),
    ("DELETE", "/v1/schedules", "time"),
    ("GET", "/v1/status", "status"),
    ("GET", "/v1/doctor", "status"),
    ("GET", "/v1/nodes", "status"),
    ("GET", "/v1/jobs", "status"),
    ("POST", "/v1/admin/sync", "admin"),
    ("POST", "/v1/admin/backup", "admin"),
    ("POST", "/v1/admin/restore", "admin"),
    ("POST", "/v1/mcp", "mcp"),
];
pub fn schema() -> String {
    let mut spec = json!({"openapi":"3.1.0","info":{"title":"Jarvis","version":"1"},"components":{"securitySchemes":{"token":{"type":"http","scheme":"bearer"}}},"security":[{"token":[]}],"paths":{}});
    for &(m, p, s) in ROUTES {
        let mut op = json!({"x-scope":s,"responses":{"200":{"description":"Successful result","content":{"application/json":{}}},"default":{"description":"JSON error and request ID","content":{"application/json":{"schema":{"type":"object","required":["error","id"]}}}}}});
        if p.contains("{subject}") {
            op["parameters"] = json!([{"in":"path","name":"subject","required":true,"schema":{"type":"string"}},{"in":"path","name":"key","required":true,"schema":{"type":"string"}}])
        }
        if p.ends_with("search") {
            op["parameters"] =
                json!([{"in":"query","name":"q","required":true,"schema":{"type":"string"}}])
        }
        if p.ends_with("chat") {
            op["responses"]["200"]["content"]["text/event-stream"] = json!({})
        }
        if p.ends_with("restore") {
            op["requestBody"] = json!({"required":true,"content":{"application/json":{"schema":{"type":"object","required":["archive","confirm"],"properties":{"archive":{"type":"object"},"confirm":{"const":true}}}}}});
        }
        if m != "GET" {
            let fields: &[&str] = match (m, p) {
                ("DELETE", "/v1/reminders" | "/v1/schedules") => &["id"],
                ("POST", "/v1/reminders" | "/v1/schedules") => &["text", "when"],
                (_, "/v1/chat" | "/v1/memory/add" | "/v1/voice/say") => &["text"],
                (_, "/v1/vault/get") => &["label", "pin", "confirm"],
                (_, "/v1/vault/item") => &["label", "value"],
                ("PUT", _) => &["value"],
                _ => &[],
            };
            if !fields.is_empty() {
                let mut shape = json!({"type":"object","required":fields});
                for f in fields {
                    shape["properties"][*f] =
                        json!({"type":match *f{"id"=>"integer","confirm"=>"boolean",_=>"string"}})
                }
                op["requestBody"] =
                    json!({"required":true,"content":{"application/json":{"schema":shape}}});
            }
        }
        spec["paths"][p][m.to_lowercase()] = op;
    }
    // One line per path keeps diffs readable without expanding the generated contract.
    serde_json::to_string(&spec)
        .unwrap_or_default()
        .replace(",\"/v1/", ",\n\"/v1/")
}

struct Offline;
impl jarvis_brain::Model for Offline {
    fn complete(&mut self, _: &jarvis_brain::Prompt) -> Option<jarvis_brain::Completion> {
        None
    }
}
impl Embedder for Offline {
    fn model(&self) -> &str {
        "offline"
    }
    fn embed(&self, _: &str) -> jarvis_storage::Result<Vec<u8>> {
        Err(jarvis_storage::Error::Unavailable)
    }
}
fn now() -> Result<i64> {
    system().unix_seconds().ok_or(DOWN)
}
fn random<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(|_| DOWN)?;
    Ok(b)
}
fn digest(s: &str) -> Vec<u8> {
    Sha256::digest(s.as_bytes()).to_vec()
}
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control))
        .ok_or(BAD)
}
fn store<T>(r: jarvis_storage::Result<T>) -> Result<T> {
    r.map_err(|e| match e {
        jarvis_storage::Error::Invalid => BAD,
        jarvis_storage::Error::TooLarge => LARGE,
        _ => DOWN,
    })
}
fn sql<T>(r: rusqlite::Result<T>) -> Result<T> {
    r.map_err(|_| DOWN)
}
pub struct Gateway {
    db: Store,
    state: Connection,
    device: jarvis_android::Control,
    platform: System,
    brain: Brain<Offline, System, Offline>,
    delay: i64,
}
impl Gateway {
    pub fn open(path: &str, state: &str, delay: i64) -> Result<Shared> {
        if !(1..=60).contains(&delay) || (path == state && path != ":memory:") {
            return Err(BAD);
        }
        let db = store(Store::open(path))?;
        let brain = Brain::new(
            store(Store::open(path))?,
            Offline,
            system(),
            Offline,
            zone().iana_name().unwrap_or("UTC"),
        );
        if state != ":memory:" {
            system().private_file(state)?;
        }
        let state = sql(Connection::open(state))?;
        sql(state.execute_batch(include_str!("state.sql")))?;
        Ok(Arc::new(Mutex::new(Self {
            db,
            state,
            brain,
            device: Default::default(),
            platform: system(),
            delay,
        })))
    }
    fn issue(&self, scopes: &str) -> Result<Secret<String>> {
        if scopes.len() > 256 || !scopes.split(',').all(|s| ROUTES.iter().any(|r| r.2 == s)) {
            return Err(BAD);
        }
        let token = Secret::new(
            random::<32>()?
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
        );
        if sql(self.state.execute(
            "insert into tokens(hash,scopes) select ?,? where (select count(*) from tokens)<128",
            params![digest(token.expose()), scopes],
        ))? == 0
        {
            return Err(LIMIT);
        }
        Ok(token)
    }
    fn authorize(&self, token: &str, scope: &str, ts: i64) -> Result<String> {
        let hash = digest(token);
        let scopes: String = sql(self
            .state
            .query_row("select scopes from tokens where hash=?", [&hash], |r| {
                r.get(0)
            })
            .optional())?
        .ok_or(AUTH)?;
        let minute = ts / 60;
        if sql(self.state.execute("update tokens set hits=case when window=?1 then hits+1 else 1 end,window=?1 where hash=?2 and (window!=?1 or hits<60)",params![minute,hash]))?==0{return Err(LIMIT)}
        if !scopes.split(',').any(|s| s == scope) {
            return Err(DENY);
        }
        Ok(scopes)
    }
    fn redeem(&self, label: &str, ts: i64) -> Result<()> {
        let used = sql(self.state.execute(
            "update bot set grant=null where grant=?1 and until>?2 and until<=?3 and locked<=?2",
            params![digest(label), ts, ts + self.delay],
        ))?;
        if used == 1 {
            Ok(())
        } else {
            Err(DENY)
        }
    }
    fn talk(&mut self, text: &str, channel: Channel) -> Result<String> {
        let ctx = Context {
            config: Config {
                channel,
                ..Default::default()
            },
            ..Default::default()
        };
        match store(self.brain.handle(text, ctx))? {
            Reply::Text(s) => Ok(s),
            Reply::Vault(_) => Err(DENY),
        }
    }
}
fn zone() -> jiff::tz::TimeZone {
    jarvis_storage::time::timezone(None, &system())
}
fn system() -> System {
    System::new(Default::default())
}
trait PrivateFs: Fs {
    fn private_file(&self, path: &str) -> Result<()>;
}
impl PrivateFs for System {
    fn private_file(&self, path: &str) -> Result<()> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
        {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let m = std::fs::symlink_metadata(path).map_err(|_| DOWN)?;
                if m.is_file() && m.permissions().mode() & 0o077 == 0 {
                    Ok(())
                } else {
                    Err(DENY)
                }
            }
            _ => Err(DOWN),
        }
    }
}
static NEXT: AtomicU64 = AtomicU64::new(1);
fn router(g: Shared, local: bool) -> Router {
    Router::new().fallback(handle).with_state((g, local))
}
async fn handle(State((g, local)): State<(Shared, bool)>, req: Request) -> Response {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let g_audit = g.clone();
    let vault = req.uri().path() == "/v1/vault/get";
    let result = async {
        static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(16);
        let slot = SLOTS.try_acquire().map_err(|_| LIMIT)?;
        let (parts, body) = req.into_parts();
        let data = tokio::time::timeout(Duration::from_secs(5), to_bytes(body, 16384))
            .await
            .map_err(|_| Code::REQUEST_TIMEOUT)?
            .map_err(|_| LARGE)?;
        let mcp = parts.uri.path() == "/v1/mcp";
        let event = parts
            .headers
            .get("accept")
            .is_some_and(|v| v == "text/event-stream")
            && parts.uri.path() == "/v1/chat";
        let value = tokio::task::spawn_blocking(move || {
            let _slot = slot;
            let mut guard = g.lock().map_err(|_| DOWN)?;
            guard.dispatch(&parts, &data, local)
        })
        .await
        .map_err(|_| DOWN)??;
        if mcp && value.is_null() {
            return Ok(Code::ACCEPTED.into_response());
        }
        if event {
            let event = Event::default()
                .event("reply")
                .json_data(value)
                .map_err(|_| DOWN)?;
            return Ok(Sse::new(futures_util::stream::iter([Ok::<
                _,
                std::convert::Infallible,
            >(event)]))
            .into_response());
        }
        Ok(Json(value).into_response())
    }
    .await;
    let mut response = result.unwrap_or_else(|code: Code| {
        (code, Json(json!({"error":code.canonical_reason(),"id":id}))).into_response()
    });
    if vault {
        let status = response.status().as_u16();
        let audit = tokio::task::spawn_blocking(move || {
            let guard = g_audit.lock().map_err(|_| DOWN)?;
            sql(guard.state.execute(
                "insert into audit(ts,code) values(?,?)",
                params![now()?, status],
            ))
        })
        .await;
        if !matches!(audit, Ok(Ok(_))) {
            response = (DOWN, Json(json!({"error":"Unavailable","id":id}))).into_response()
        }
    }
    response.headers_mut().insert("x-request-id", id.into());
    response.headers_mut().insert(
        "cache-control",
        axum::http::HeaderValue::from_static("no-store"),
    );
    response
}
impl Gateway {
    fn allow_chat(s: &str, local: bool, scopes: &str) -> Result<()> {
        if !local
            && !matches!(s, "help" | "hello" | "hi" | "thanks" | "how are you?")
            && !s.starts_with("calculate ")
            && !["memory:read", "memory:write", "time", "status"]
                .iter()
                .all(|need| scopes.split(',').any(|s| s == *need))
        {
            return Err(DENY);
        }
        if s.trim().to_lowercase().starts_with("vault") {
            return Err(DENY);
        }
        Ok(())
    }
    fn dispatch(
        &mut self,
        parts: &axum::http::request::Parts,
        data: &[u8],
        local: bool,
    ) -> Result<Value> {
        let ts = now()?;
        let method = parts.method.as_str();
        let path = parts.uri.path();
        let facts = path
            .strip_prefix("/v1/facts/")
            .and_then(|s| s.split_once('/'))
            .filter(|(s, k)| {
                [s, k].iter().all(|v| {
                    !v.is_empty()
                        && v.len() <= 64
                        && v.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
                })
            });
        let route = if facts.is_some() {
            "/v1/facts/{subject}/{key}"
        } else {
            path
        };
        if path == "/v1/mcp" && method != "POST" {
            return Err(Code::METHOD_NOT_ALLOWED);
        }
        let scopes = if local && path != "/v1/mcp" {
            String::new()
        } else {
            let (_, _, scope) = ROUTES
                .iter()
                .find(|r| r.1 == route && r.0 == method)
                .ok_or(MISS)?;
            let token = parts
                .headers
                .get("authorization")
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Bearer "))
                .ok_or(AUTH)?;
            self.authorize(token, scope, ts)?
        };
        if path == "/v1/mcp" {
            if parts.headers.contains_key("origin") {
                return Err(DENY);
            }
            return self.mcp(data, &scopes, local, ts);
        }
        let v: Value = if data.is_empty() {
            json!({})
        } else {
            serde_json::from_slice(data).map_err(|_| BAD)?
        };
        if !v.is_object() {
            return Err(BAD);
        }
        let text = || field(&v, "text");
        let label = || field(&v, "label");
        let safe = |s: &str| {
            if store(self.db.contains_secret(s))? {
                Err(DENY)
            } else {
                Ok(())
            }
        };
        let list = |kind| -> Result<Value> {
            let items = store(self.db.listing(kind))?;
            for s in &items {
                safe(s)?
            }
            Ok(json!({"items":items}))
        };
        let done = json!({"ok":true});
        match (method, path) {
            ("POST", "/local/mcp") if local => self.external(&v, v["confirm"] == true),
            ("POST", "/local/token") if local => {
                Ok(json!({"token":self.issue(field(&v,"scope")?)?.expose()}))
            }
            ("POST", "/local/pair") if local => {
                Ok(json!({"code":self.pair(field(&v,"pin")?,ts)?.expose()}))
            }
            ("POST", "/local/export") if local => {
                serde_json::from_slice(&store(self.db.export())?).map_err(|_| DOWN)
            }
            ("POST", "/local/purge") if local && v["confirm"] == true => {
                sql(self.state.execute_batch("begin;delete from tokens;delete from bot;delete from outbox;delete from audit;delete from mcp_audit;insert into bot(id) values(1);commit;"))?;
                store(self.db.purge())?;
                Ok(done)
            }
            ("GET", "/local/selftest") if local => {
                store(self.db.listing(Listing::Facts))?;
                Ok(done)
            }
            ("POST", "/v1/chat") => {
                let s = text()?;
                Self::allow_chat(s, local, &scopes)?;
                if local {
                    safe(s)?;
                    if let Some(request) = s.strip_prefix("mcp ") {
                        return self
                            .external(&serde_json::from_str(request).map_err(|_| BAD)?, false);
                    }
                    if let Some(reply) =
                        self.device
                            .request(&self.platform, s, self.platform.elapsed_ms(), local)
                    {
                        safe(&reply)?;
                        return Ok(json!({"reply":reply}));
                    }
                }
                Ok(json!({"reply":self.talk(s,Channel::Api)?}))
            }
            ("GET", "/v1/status" | "/v1/doctor") => {
                let alert: Option<i64> =
                    sql(self
                        .state
                        .query_row("select alert from bot", [], |r| r.get(0)))?;
                Ok(
                    json!({"android_probes":(local && path=="/v1/doctor").then(||jarvis_android::doctor(&self.platform)),"status":"ready","pin_alert":alert,"models":"offline","zone":zone().iana_name().unwrap_or("UTC"),"warning":"Digital recovery phrase copies are high-risk."}),
                )
            }
            ("GET", "/v1/jobs") => list(Listing::Jobs),
            ("GET", "/v1/nodes") => list(Listing::Nodes),
            ("GET", "/v1/vault/labels") => list(Listing::Labels),
            ("PUT", "/v1/vault/item") => {
                let value = Secret::new(field(&v, "value")?.as_bytes().to_vec());
                safe(label()?)?;
                sql(self.state.execute("update bot set grant=null", []))?;
                store(self.db.put_item(label()?, &value, ts))?;
                Ok(done)
            }
            ("POST", "/v1/vault/get") => {
                let label = label()?;
                if !local || v["confirm"] != true {
                    return Err(DENY);
                }
                if v["grant"] == true {
                    self.redeem(label, ts)?;
                } else if !self.verify_pin(field(&v, "pin")?, ts)? {
                    return Err(DENY);
                }
                let value = store(self.db.lookup(label))?.ok_or(MISS)?;
                Ok(json!({"value":std::str::from_utf8(value.expose()).map_err(|_|BAD)?}))
            }
            ("POST", "/v1/memory/add") => {
                safe(text()?)?;
                store(self.db.chunk(text()?, ts))?;
                Ok(done)
            }
            ("GET", "/v1/memory/search") => {
                let Query(q) =
                    Query::<std::collections::HashMap<String, String>>::try_from_uri(&parts.uri)
                        .map_err(|_| BAD)?;
                let input = q
                    .get("q")
                    .filter(|s| !s.is_empty() && s.len() <= 1024)
                    .ok_or(BAD)?;
                safe(input)?;
                let config = Config {
                    now: ts,
                    channel: Channel::Api,
                    ..Default::default()
                };
                let mut hits = vec![];
                match store(self.db.retrieve(input, &config, &Offline))? {
                    Answer::Chunks(rows) => {
                        for row in rows {
                            safe(&row.text)?;
                            hits.push(json!({"id":row.id,"score":row.score,"source":row.source,"text":row.text}))
                        }
                    }
                    Answer::Fact(s) | Answer::Pack(s) => {
                        safe(&s)?;
                        hits.push(json!({"text":s,"source":"exact","score":1}))
                    }
                    _ => (),
                }
                Ok(json!({"items":hits}))
            }
            (_, _) if facts.is_some() => {
                let (s, k) = facts.ok_or(BAD)?;
                safe(s)?;
                safe(k)?;
                match method {
                    "GET" => {
                        let value = store(self.db.history(s, k))?.pop().ok_or(MISS)?;
                        safe(&value)?;
                        Ok(json!({"value":value}))
                    }
                    "PUT" => {
                        let value = field(&v, "value")?;
                        safe(value)?;
                        store(self.db.fact(s, k, value, ts, 1.))?;
                        Ok(done)
                    }
                    "DELETE" => {
                        store(self.db.forget_fact(s, k))?;
                        Ok(done)
                    }
                    _ => Err(MISS),
                }
            }
            ("GET", "/v1/reminders") => list(Listing::Reminders),
            ("GET", "/v1/schedules") => list(Listing::Schedules),
            ("DELETE", "/v1/reminders" | "/v1/schedules") => {
                if store(
                    self.db
                        .cancel(v["id"].as_i64().ok_or(BAD)?, path.ends_with("schedules")),
                )? {
                    Ok(done)
                } else {
                    Err(MISS)
                }
            }
            ("POST", "/v1/reminders" | "/v1/schedules") => {
                safe(text()?)?;
                let z = zone();
                let plan = store(jarvis_storage::time::parse(
                    field(&v, "when")?,
                    &system(),
                    &z,
                ))?;
                match (plan.cron, path) {
                    (Some(c), "/v1/schedules") => store(self.db.schedule(
                        text()?,
                        &c,
                        z.iana_name().unwrap_or("UTC"),
                        plan.due,
                    ))?,
                    (None, "/v1/reminders") => store(self.db.reminder(text()?, plan.due))?,
                    _ => return Err(BAD),
                }
                Ok(done)
            }
            ("GET", "/local/models") if local => Ok(json!({"active":[],"inference":"offline"})),
            ("POST", "/v1/admin/restore") => {
                if v["confirm"] != true {
                    return Err(DENY);
                }
                let archive = v.get("archive").ok_or(BAD)?;
                store(
                    self.db
                        .import(&serde_json::to_vec(archive).map_err(|_| BAD)?),
                )?;
                Ok(done)
            }
            ("POST", "/v1/admin/backup") => {
                store(self.db.snapshot("backup.db"))?;
                Ok(done)
            }
            _ if ROUTES.iter().any(|r| r.0 == method && r.1 == path) => Err(Code::NOT_IMPLEMENTED),
            _ => Err(MISS),
        }
    }
}
pub mod backup;
