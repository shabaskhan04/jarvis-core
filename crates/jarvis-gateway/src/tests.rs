use super::*;
use crate::telegram::{step, BotApi};
use axum::{
    body::{to_bytes, Body},
    http::Request,
};
use tower::ServiceExt;

fn setup() -> Shared {
    Gateway::open(":memory:", ":memory:", 30).unwrap()
}
async fn request(g: &Shared, method: &str, path: &str, token: &str, body: &str) -> (u16, String) {
    let response = router(g.clone(), false)
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header("authorization", format!("Bearer {token}"))
                .header("accept", "text/event-stream")
                .body(Body::from(body.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(response.headers().contains_key("x-request-id"));
    let code = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
    (code, String::from_utf8(bytes.to_vec()).unwrap())
}
#[tokio::test]
async fn contract() {
    assert_eq!(
        schema(),
        include_str!("../../../docs/openapi.json").trim_end()
    );
    let g = setup();
    let token = g.lock().unwrap().issue("chat,status").unwrap();
    for &(method, path, scope) in ROUTES {
        let path = path.replace("{subject}", "user").replace("{key}", "name");
        assert_eq!(request(&g, method, &path, "bad", "").await.0, 401);
        if !["chat", "status"].contains(&scope) {
            assert_eq!(request(&g, method, &path, token.expose(), "").await.0, 403);
        }
    }
    let t = token.expose();
    assert_eq!(request(&g, "GET", "/v1/status", t, "").await.0, 200);
    assert_eq!(
        request(&g, "POST", "/v1/chat", t, &"x".repeat(17000))
            .await
            .0,
        413
    );
    assert_eq!(request(&g, "POST", "/v1/chat", t, "{").await.0, 400);
    let (code, s) = request(&g, "POST", "/v1/chat", t, r#"{"text":"calculate 4 / 2"}"#).await;
    assert!(code == 200 && s.contains("data:") && s.contains('2'));
    assert_eq!(
        request(&g, "POST", "/v1/chat", t, r#"{"text":"remember test"}"#)
            .await
            .0,
        403
    );
    let gate = g.lock().unwrap();
    for _ in 0..60 {
        assert!(gate.authorize(t, "status", 60).is_ok());
    }
    assert_eq!(gate.authorize(t, "status", 119).err(), Some(LIMIT));
    assert!(gate.authorize(t, "status", 120).is_ok());
}
#[test]
fn snapshots() {
    assert_eq!(
        cli(&["memory", "search", "red fox"]).unwrap(),
        (
            "GET".into(),
            "/v1/memory/search?q=red%20fox".into(),
            json!({})
        )
    );
    assert_eq!(
        cli(&["status"]).unwrap(),
        ("GET".into(), "/v1/status".into(), json!({}))
    );
    assert!(cli(&["purge"]).is_err());
    assert!(cli(&["vault", "put", "label", "value"]).is_err());
}
use std::collections::VecDeque;
#[derive(Default)]
struct FakeBot {
    updates: VecDeque<Value>,
    sent: Vec<Value>,
    limited: bool,
}
impl BotApi for FakeBot {
    fn call(&mut self, method: &str, body: &Value) -> std::result::Result<Value, i64> {
        match method {
            "getFile" => Err(0),
            "getUpdates" => Ok(Value::Array(self.updates.drain(..).collect())),
            "sendMessage" if self.limited => {
                self.limited = false;
                Err(7)
            }
            "sendMessage" => {
                self.sent.push(body.clone());
                Ok(json!({"message_id":42}))
            }
            "deleteMessage" => {
                self.sent.push(body.clone());
                Ok(json!(true))
            }
            _ => panic!(),
        }
    }
}
fn update(id: i64, chat: i64, s: &str) -> Value {
    json!({"update_id":id,"message":{"chat":{"type":"private","id":chat},"from":{"id":chat},"message_id":id,"text":s}})
}
#[test]
fn telegram_flow() {
    let g = setup();
    let mut fake = FakeBot::default();
    let tick = |api: &mut FakeBot, wall| {
        step(
            &g,
            api,
            &jarvis_core::Fake {
                wall,
                ..Default::default()
            },
        )
        .unwrap()
    };
    let pair = |t| g.lock().unwrap().pair("451723", t).unwrap();
    let old = pair(0);
    fake.updates
        .push_back(update(1, 10, &format!("/pair {}", old.expose())));
    // Poll starts inside the window but returns after expiry.
    struct Crossing(std::cell::Cell<i64>);
    impl Clock for Crossing {
        fn unix_seconds(&self) -> Option<i64> {
            Some(self.0.replace(300))
        }
        fn elapsed_ms(&self) -> u128 {
            0
        }
        fn sleep_ms(&self, _: u64) {}
    }
    step(&g, &mut fake, &Crossing(std::cell::Cell::new(299))).unwrap();
    assert!(fake.sent.is_empty());
    let code = pair(301);
    let cmd = format!("/pair {}", code.expose());
    fake.updates.extend([
        update(2, 10, &cmd),
        update(3, 11, &cmd),
        update(4, 11, "/status"),
        update(2, 10, "/help"),
    ]);
    tick(&mut fake, 302);
    fake.limited = true;
    tick(&mut fake, 302);
    tick(&mut fake, 308);
    assert!(fake.sent.is_empty());
    tick(&mut fake, 309);
    assert_eq!(fake.sent.len(), 1);
    assert!(g.lock().unwrap().pair("451723", 310).is_err());
    let needle = Secret::new(random::<24>().unwrap().to_vec());
    {
        let gate = g.lock().unwrap();
        gate.db.vault("box", &[], &needle, 310).unwrap();
        assert!(!gate.verify_pin("wrong", 310).unwrap());
        assert!(!gate.verify_pin("451723", 311).unwrap());
        assert!(!gate.verify_pin("wrong", 341).unwrap());
        assert!(!gate.verify_pin("451723", 372).unwrap());
    }
    fake.updates.push_back(update(5, 10, "/vault box 451723"));
    for _ in 0..3 {
        tick(&mut fake, 402);
    }
    assert!(fake
        .sent
        .iter()
        .any(|v| v["text"].as_str().is_some_and(|t| t.contains("local"))));
    assert!(!fake.sent.iter().any(|v| v["message_id"] == 42));
    {
        let gate = g.lock().unwrap();
        assert_eq!(gate.redeem("other", 403), Err(DENY));
        assert_eq!(gate.redeem("box", 432), Err(DENY));
        assert_eq!(gate.redeem("box", 403), Ok(()));
        assert_eq!(gate.redeem("box", 404), Err(DENY));
    }
    tick(&mut fake, 432);
    assert!(fake.sent.iter().any(|v| v["message_id"] == 42));
}

#[tokio::test]
async fn records_and_vault_policy() {
    let g = setup();
    let token = g
        .lock()
        .unwrap()
        .issue("memory:read,memory:write,vault:read,vault:write,time")
        .unwrap();
    let t = token.expose();
    for (method, path, body, code) in [
        ("PUT", "/v1/facts/user/city", r#"{"value":"Delhi"}"#, 200),
        ("GET", "/v1/facts/user/city", "", 200),
        ("DELETE", "/v1/facts/user/city", "", 200),
        ("GET", "/v1/facts/user/city", "", 404),
        (
            "POST",
            "/v1/reminders",
            r#"{"when":"in 10 minutes","text":"check mail"}"#,
            200,
        ),
        ("GET", "/v1/reminders", "", 200),
        ("DELETE", "/v1/reminders", r#"{"id":1}"#, 200),
        ("POST", "/v1/memory/add", r#"{"text":"copper river"}"#, 200),
        ("GET", "/v1/memory/search?q=copper", "", 200),
    ] {
        let (actual, v) = request(&g, method, path, t, body).await;
        assert_eq!(actual, code, "{method} {path}");
        if path.ends_with("copper") {
            assert!(v.contains("copper river") && v.contains("score"))
        }
    }
    for _ in 0..2 {
        let secret = Secret::new(format!("{:x}", u128::from_le_bytes(random().unwrap())));
        let payload = Secret::new(json!({"label":"test","value":secret.expose()}).to_string());
        let (code, out) = request(&g, "PUT", "/v1/vault/item", t, payload.expose()).await;
        assert!(code == 200 && !out.contains(secret.expose()));
        let (code, out) = request(
            &g,
            "POST",
            "/v1/vault/get",
            t,
            r#"{"label":"test","confirm":true}"#,
        )
        .await;
        assert!(code == 403 && !out.contains(secret.expose()));
        let gate = g.lock().unwrap();
        assert!(gate.db.lookup("test").unwrap().unwrap().expose() == secret.expose().as_bytes());
    }
    assert_eq!(
        g.lock()
            .unwrap()
            .state
            .query_row("select count(*) from audit where code=403", [], |r| r
                .get::<_, u32>(0))
            .unwrap(),
        2
    );
}

#[test]
fn voice_owner_and_replay() {
    let g = Gateway::open(":memory:", ":memory:", 30).unwrap();
    g.lock()
        .unwrap()
        .state
        .execute("update bot set owner=9", [])
        .unwrap();
    let mut bot = FakeBot::default();
    let clock = jarvis_core::Fake::default();
    for (id, chat, expected) in [(1, 8, 0), (2, 9, 1)] {
        let mut u = update(id, chat, "/vault");
        u["message"]["voice"] = json!({"file_id":"test","duration":1});
        bot.updates.extend([u.clone(), u]);
        step(&g, &mut bot, &clock).unwrap();
        let count: i64 = g
            .lock()
            .unwrap()
            .state
            .query_row("select count(*) from outbox", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, expected);
    }
}

#[test]
#[ignore = "requires local Stage 14 llama-server with the adapter enabled"]
fn stage14_router() {
    use jarvis_brain::{Brain, Completion, Context, Model, Prompt, Reply, Task};
    struct Live;
    impl Model for Live {
        fn complete(&mut self, p: &Prompt) -> Option<Completion> {
            assert_eq!(p.task(), Task::Router);
            let body = json!({"messages":[{"role":"system","content":p.system()},{"role":"user","content":p.data()}],"grammar":p.grammar()?,"temperature":0,"max_tokens":96});
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(30)))
                .max_redirects(0)
                .proxy(None)
                .build()
                .into();
            let bytes = agent
                .post("http://127.0.0.1:18094/v1/chat/completions")
                .header("Content-Type", "application/json")
                .send(body.to_string().as_bytes())
                .ok()?
                .body_mut()
                .with_config()
                .limit(65536)
                .read_to_vec()
                .ok()?;
            let v: Value = serde_json::from_slice(&bytes).ok()?;
            let text = v["choices"][0]["message"]["content"].as_str()?.to_string();
            assert!(
                serde_json::from_str::<Value>(&text).ok()
                    == Some(json!({"tool":"clarify","args":{}}))
            );
            Some(Completion {
                text,
                log_probs: vec![],
            })
        }
    }
    let mut brain = Brain::new(
        jarvis_storage::Store::open(":memory:").unwrap(),
        Live,
        jarvis_core::Fake::default(),
        jarvis_storage::retrieval::FakeEmbedder,
        "UTC",
    );
    brain.tape = jarvis_brain::Tape::Record(vec![]);
    assert!(
        matches!(brain.handle("which one did you mean",Context::default()),Ok(Reply::Text(t)) if t=="Could you clarify?")
    );
    assert!(matches!(brain.tape,jarvis_brain::Tape::Record(ref calls) if calls.len()==1));
}

#[tokio::test]
async fn mcp_protocol() {
    let g = setup();
    let token = g.lock().unwrap().issue("mcp,status,memory:read").unwrap();
    async fn rpc(g: &Shared, t: &str, v: Value) -> Value {
        let (c, s) = request(g, "POST", "/v1/mcp", t, &v.to_string()).await;
        assert_eq!(c, 200);
        serde_json::from_str(&s).unwrap()
    }
    let call = |method: &str, p: Value| {
        rpc(
            &g,
            token.expose(),
            json!({"jsonrpc":"2.0","id":7,"method":method,"params":p}),
        )
    };
    assert!(
        call("initialize", json!({"protocolVersion":"2025-03-26"})).await["result"]["capabilities"]
            ["tools"]
            .is_object()
    );
    let first = call("tools/list", json!({})).await;
    assert!(first["result"]["nextCursor"].is_string());
    assert!(call(
        "tools/list",
        json!({"cursor":first["result"]["nextCursor"]})
    )
    .await["result"]["tools"]
        .is_array());
    assert_eq!(call("bad", json!({})).await["error"]["code"], -32601);
    assert_eq!(
        call("tools/call", json!({"name":"status"})).await["result"]["isError"],
        false
    );
    assert_eq!(
        call(
            "tools/call",
            json!({"name":"vault_get","arguments":{"label":"door","pin":"0000","confirm":true}})
        )
        .await["result"]["isError"],
        true
    );
    assert_eq!(
        request(
            &g,
            "POST",
            "/v1/mcp",
            token.expose(),
            r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":7}}"#
        )
        .await
        .0,
        202
    );
}

#[test]
fn mcp_local_scope_and_audit() {
    let g = setup();
    let mut g = g.lock().unwrap();
    let ts = system().unix_seconds().unwrap();
    g.pair("463721", ts).unwrap();
    let value = Secret::new(b"fake-private-test-fixture".to_vec());
    g.db.put_item("door", &value, ts).unwrap();
    for (scope, failed) in [("mcp", true), ("mcp,vault:read", false)] {
        let key = g.issue(scope).unwrap();
        let (parts, _) = axum::http::Request::builder()
            .method("POST")
            .uri("/v1/mcp")
            .header("authorization", format!("Bearer {}", key.expose()))
            .body(())
            .unwrap()
            .into_parts();
        let body=br#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"vault_get","arguments":{"label":"door","confirm":true,"pin":"463721"}}}"#;
        let reply = Secret::new(g.dispatch(&parts, body, true).unwrap());
        assert!(reply.expose()["result"]["isError"] == failed);
        assert!(g.db.contains_secret(&reply.expose().to_string()).unwrap() != failed);
        assert!(g.dispatch(&parts, body, false).unwrap()["result"]["isError"] == true);
    }
    let count: i64 = g
        .state
        .query_row(
            "select count(*) from mcp_audit where tool='vault_get' and code=200",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}
