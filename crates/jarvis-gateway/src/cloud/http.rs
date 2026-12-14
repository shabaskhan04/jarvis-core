use super::*;
pub enum Api {
    OpenAi,
    Anthropic,
}
pub struct Http {
    pub api: Api,
    pub url: String,
    pub key: Secret<String>,
    pub model: String,
}

pub(crate) fn agent(timeout: Duration) -> ureq::Agent {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(timeout))
        .build()
        .into()
}
pub struct Https;
impl Reachability for Https {
    fn check(&self, url: &str) -> bool {
        url.starts_with("https://")
            && agent(Duration::from_secs(3))
                .get(url)
                .call()
                .is_ok_and(|r| r.status() == 204)
    }
}
impl Http {
    fn body(&self, text: &str, tools: bool) -> Value {
        let mut v = json!({"model":self.model,"messages":[{"role":"user","content":text}],"max_tokens":512});
        if tools {
            v["tools"]=Value::Array(["read_file","write_file","list_dir","run","mcp_call"].into_iter().map(|name|{
 let props=match name{
 "run"=>json!({"command":{"type":"string","enum":["ls","wc"]}}),
 "list_dir"=>json!({}),
 "mcp_call"=>json!({"server":{"type":"string"},"tool":{"type":"string"},"arguments":{"type":"string","description":"JSON object, use {} for @list"}}),
 "write_file"=>json!({"path":{"type":"string"},"text":{"type":"string"}}),
 _=>json!({"path":{"type":"string"}})
 };
 let schema=json!({"type":"object","required":props.as_object().map(|o|o.keys().collect::<Vec<_>>()),"properties":props,"additionalProperties":false});
 match self.api{
 Api::OpenAi=>json!({"type":"function","function":{"name":name,"parameters":schema}}),
 Api::Anthropic=>json!({"name":name,"input_schema":schema})
 }
 }).collect());
        }
        v
    }
    fn parse(&self, v: &Value) -> Result<Reply, Failure> {
        let text = |v: &Value| v.as_str().map(String::from).ok_or(Failure::Unknown);
        match self.api {
            Api::OpenAi => {
                let m = &v["choices"][0]["message"];
                if !m["tool_calls"].is_null() {
                    let f = &m["tool_calls"][0]["function"];
                    return Ok(Reply::Tool(
                        text(&f["name"])?,
                        serde_json::from_str(&text(&f["arguments"])?)
                            .map_err(|_| Failure::Invalid)?,
                    ));
                }
                Ok(Reply::Answer(text(&m["content"])?))
            }
            Api::Anthropic => {
                let blocks = v["content"].as_array().ok_or(Failure::Unknown)?;
                if let Some(b) = blocks.iter().find(|b| b["type"] == "tool_use") {
                    return Ok(Reply::Tool(text(&b["name"])?, b["input"].clone()));
                }
                Ok(Reply::Answer(text(&v["content"][0]["text"])?))
            }
        }
    }
}
impl Provider for Http {
    fn permitted(&self, db: &Store, prompt: &str) -> bool {
        let key = self.key.expose();
        !key.is_empty()
            && !prompt.contains(key)
            && [key, &self.model, &self.url]
                .iter()
                .all(|v| !db.contains_secret(v).unwrap_or(true))
    }
    fn prepare(&self, prompt: &str, tools: bool) -> String {
        self.body(prompt, tools).to_string()
    }
    fn send(&self, body: &str, timeout: Duration) -> Result<Reply, Failure> {
        if !(self.url.starts_with("https://")
            || cfg!(test) && self.url.starts_with("http://127.0.0.1:"))
            || self.key.expose().is_empty()
        {
            return Err(Failure::Invalid);
        }
        let req = agent(timeout)
            .post(&self.url)
            .header("content-type", "application/json");
        let req = match self.api {
            Api::OpenAi => req.header("authorization", format!("Bearer {}", self.key.expose())),
            Api::Anthropic => req
                .header("x-api-key", self.key.expose())
                .header("anthropic-version", "2023-06-01"),
        };
        let mut res = req.send(body).map_err(|_| Failure::Unknown)?;
        match res.status().as_u16() {
            429 => Err(Failure::Rate),
            200 => {
                let bytes = res
                    .body_mut()
                    .with_config()
                    .limit(32768)
                    .read_to_vec()
                    .map_err(|_| Failure::Unknown)?;
                self.parse(&serde_json::from_slice(&bytes).map_err(|_| Failure::Unknown)?)
            }
            400..=407 | 409..=428 | 430..=499 => Err(Failure::Invalid),
            _ => Err(Failure::Unknown),
        }
    }
}
