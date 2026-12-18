//! Model providers behind one small interface: Ollama (local, the default), any server with
//! the OpenAI chat completions API, and Amazon Bedrock's Converse API.
//!
//! HTTP goes through `ureq` with explicit connect and total timeouts, no redirects and a cap
//! on the response size. TLS uses rustls with certificate verification always on. Keys come
//! from environment variables, live only inside the provider and are never printed.

use super::config::AiConfig;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

/// Largest response body read from a provider.
const MAX_BODY: u64 = 256 * 1024;
/// Hard output cap for cloud providers, whatever the configuration says.
pub const CLOUD_MAX_TOKENS: u32 = 300;

#[derive(Clone, Debug, PartialEq)]
pub enum AiError {
    /// The server could not be reached.
    Unreachable(String),
    Timeout,
    /// The configured model is not installed.
    ModelMissing(String),
    Http(u16),
    /// The answer could not be read or failed validation.
    Invalid(String),
    /// The queue was full, or the request was superseded.
    Busy,
    /// The server is busy or limiting us; `Some` seconds when it said how long to wait.
    RateLimited(Option<u64>),
    /// The per-run call budget is spent.
    Budget,
    /// Something the player has to set up (a key, a model).
    Setup(String),
    Disabled,
}

impl AiError {
    /// Worth trying again shortly: rate limits and passing server trouble.
    pub fn transient(&self) -> bool {
        matches!(
            self,
            AiError::RateLimited(_) | AiError::Http(500 | 502 | 503 | 504)
        )
    }

    /// Nothing will work until the player changes something, so stop asking.
    pub fn blocking(&self) -> bool {
        matches!(
            self,
            AiError::Unreachable(_)
                | AiError::ModelMissing(_)
                | AiError::Setup(_)
                | AiError::Budget
                | AiError::Http(401 | 403)
        )
    }
}

impl std::fmt::Display for AiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AiError::Unreachable(e) => write!(f, "model server unreachable ({e})"),
            AiError::Timeout => write!(f, "the model took too long"),
            AiError::ModelMissing(m) => write!(f, "model {m} is not installed"),
            AiError::Http(c @ (401 | 403)) => {
                write!(f, "the server refused the API key (HTTP {c})")
            }
            AiError::Http(c) => write!(f, "model server answered HTTP {c}"),
            AiError::RateLimited(_) => write!(f, "the server asked us to slow down"),
            AiError::Setup(e) => write!(f, "{e}"),
            AiError::Invalid(e) => write!(f, "unusable answer: {e}"),
            AiError::Busy => write!(f, "too many requests waiting"),
            AiError::Budget => write!(f, "the cloud call budget for this run is spent"),
            AiError::Disabled => write!(f, "AI is off"),
        }
    }
}

/// A prompt with instructions and data kept apart.
#[derive(Clone, Debug, PartialEq)]
pub struct Prompt {
    pub system: String,
    pub user: String,
    pub max_tokens: u32,
    pub temperature: f32,
    /// JSON schema for providers that can enforce it.
    pub schema: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Health {
    pub version: Option<String>,
    pub models: Vec<String>,
    pub model_ok: bool,
}

pub trait Provider: Send + Sync {
    fn label(&self) -> String;
    /// Is the server there, which models does it have, is ours among them.
    fn health(&self) -> Result<Health, AiError>;
    fn generate(&self, prompt: &Prompt) -> Result<String, AiError>;
}

fn agent(connect: u64, total: u64, https_only: bool) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(connect)))
        .timeout_global(Some(Duration::from_secs(total)))
        .http_status_as_error(false)
        .https_only(https_only)
        .max_redirects(0)
        .build()
        .new_agent()
}

fn map_err(e: ureq::Error) -> AiError {
    match e {
        ureq::Error::Timeout(_) => AiError::Timeout,
        ureq::Error::StatusCode(c) => AiError::Http(c),
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed | ureq::Error::Io(_) => {
            AiError::Unreachable(e.to_string())
        }
        other => AiError::Invalid(other.to_string()),
    }
}

fn read_text(resp: &mut ureq::http::Response<ureq::Body>) -> Result<String, AiError> {
    resp.body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(map_err)
}

fn read_json(resp: &mut ureq::http::Response<ureq::Body>) -> Result<Value, AiError> {
    let text = read_text(resp)?;
    serde_json::from_str(&text).map_err(|e| AiError::Invalid(format!("not JSON: {e}")))
}

/// Seconds from a `Retry-After` header, when it is a plain number.
fn retry_after(resp: &ureq::http::Response<ureq::Body>) -> Option<u64> {
    resp.headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse().ok())
}

/// The key from an environment variable, if it is set and not blank.
fn key_from_env(var: &str) -> Option<String> {
    let raw = std::env::var(var).ok()?;
    clean_key(&raw)
}

/// Keys pasted from a dotenv file often carry quotes, spaces or a stray `\r`.
pub(crate) fn clean_key(raw: &str) -> Option<String> {
    let k = raw.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    (!k.is_empty()).then(|| k.to_string())
}

/// Percent-encode a URL path segment (model ids may hold `:` or, as ARNs, `/`).
fn path_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A per-run budget shared by every cloud call. Counted before calling, so a failed call
/// still uses budget and a refused one never leaves the machine.
fn spend(calls: &AtomicU32, max: u32) -> Result<(), AiError> {
    let n = calls.fetch_add(1, Ordering::SeqCst);
    if n >= max {
        calls.fetch_sub(1, Ordering::SeqCst);
        return Err(AiError::Budget);
    }
    Ok(())
}

/// Ollama's HTTP API.
pub struct Ollama {
    base: String,
    model: String,
    ctx: u32,
    agent: ureq::Agent,
}

impl Ollama {
    pub fn new(cfg: &AiConfig) -> Ollama {
        Ollama {
            base: cfg.base_url.trim_end_matches('/').to_string(),
            model: cfg.model.clone(),
            ctx: cfg.context_budget,
            agent: agent(cfg.connect_timeout_seconds, cfg.timeout_seconds, false),
        }
    }
}

/// Ollama names may omit the ":latest" tag.
fn same_model(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        if s.contains(':') {
            s.to_string()
        } else {
            format!("{s}:latest")
        }
    };
    norm(a) == norm(b)
}

impl Provider for Ollama {
    fn label(&self) -> String {
        format!("Ollama, {}", self.model)
    }

    fn health(&self) -> Result<Health, AiError> {
        let mut r = self
            .agent
            .get(format!("{}/api/version", self.base))
            .call()
            .map_err(map_err)?;
        let version = if r.status().is_success() {
            read_json(&mut r)?
                .get("version")
                .and_then(Value::as_str)
                .map(str::to_string)
        } else {
            None
        };
        let mut r = self
            .agent
            .get(format!("{}/api/tags", self.base))
            .call()
            .map_err(map_err)?;
        if !r.status().is_success() {
            return Err(AiError::Http(r.status().as_u16()));
        }
        let tags = read_json(&mut r)?;
        let models: Vec<String> = tags
            .get("models")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|m| m.get("name").and_then(Value::as_str))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let model_ok = models.iter().any(|m| same_model(m, &self.model));
        Ok(Health {
            version,
            models,
            model_ok,
        })
    }

    fn generate(&self, p: &Prompt) -> Result<String, AiError> {
        let body = json!({
            "model": self.model,
            "stream": false,
            "messages": [
                {"role": "system", "content": p.system},
                {"role": "user", "content": p.user},
            ],
            "format": p.schema.clone().unwrap_or_else(|| json!("json")),
            "options": {
                "temperature": p.temperature,
                "num_predict": p.max_tokens,
                "num_ctx": self.ctx,
            },
        });
        let mut r = self
            .agent
            .post(format!("{}/api/chat", self.base))
            .send_json(&body)
            .map_err(map_err)?;
        let status = r.status().as_u16();
        let v = read_json(&mut r)?;
        if status == 404 {
            return Err(AiError::ModelMissing(self.model.clone()));
        }
        if status != 200 {
            return Err(AiError::Http(status));
        }
        v.pointer("/message/content")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| AiError::Invalid("no message in the answer".into()))
    }
}

/// Amazon Bedrock's Converse API with a Bedrock API key (bearer token). Every call counts
/// against the per-run cloud budget and output is capped.
pub struct BedrockConverse {
    url: String,
    model: String,
    key: Option<String>,
    key_env: String,
    agent: ureq::Agent,
    calls: Arc<AtomicU32>,
    max_calls: u32,
}

impl std::fmt::Debug for BedrockConverse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BedrockConverse")
            .field("model", &self.model)
            .field("key", &self.key.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl BedrockConverse {
    /// Reads the key from the configured environment variable.
    pub fn new(cfg: &AiConfig, calls: Arc<AtomicU32>) -> BedrockConverse {
        Self::with_key(cfg, key_from_env(&cfg.bedrock.api_key_env), calls)
    }

    /// Build with a key already in hand (tests pass it directly instead of through the
    /// environment).
    pub fn with_key(cfg: &AiConfig, key: Option<String>, calls: Arc<AtomicU32>) -> BedrockConverse {
        let b = &cfg.bedrock;
        let base = cfg.endpoint().trim_end_matches('/').to_string();
        // Real calls always use HTTPS; only a test endpoint on this computer may not.
        let https_only = b.endpoint.is_none() || base.starts_with("https://");
        BedrockConverse {
            url: format!("{base}/model/{}/converse", path_segment(&b.model)),
            model: b.model.clone(),
            key,
            key_env: b.api_key_env.clone(),
            agent: agent(
                cfg.connect_timeout_seconds.max(3),
                cfg.timeout_seconds,
                https_only,
            ),
            calls,
            max_calls: cfg.max_cloud_calls,
        }
    }

    pub fn calls(&self) -> u32 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Provider for BedrockConverse {
    fn label(&self) -> String {
        format!("Bedrock, {}", self.model)
    }

    /// No call is spent on health: the provider is ready if it has a key.
    fn health(&self) -> Result<Health, AiError> {
        if self.key.is_none() {
            return Err(AiError::Setup(format!("no API key in {}", self.key_env)));
        }
        Ok(Health {
            version: None,
            models: vec![self.model.clone()],
            model_ok: true,
        })
    }

    fn generate(&self, p: &Prompt) -> Result<String, AiError> {
        let Some(key) = &self.key else {
            return Err(AiError::Setup(format!("no API key in {}", self.key_env)));
        };
        spend(&self.calls, self.max_calls)?;
        let body = json!({
            "system": [{"text": p.system}],
            "messages": [{"role": "user", "content": [{"text": p.user}]}],
            "inferenceConfig": {
                "maxTokens": p.max_tokens.min(CLOUD_MAX_TOKENS),
                "temperature": p.temperature,
            },
        });
        let mut r = self
            .agent
            .post(&self.url)
            .header("Authorization", &format!("Bearer {key}"))
            .send_json(&body)
            .map_err(map_err)?;
        let status = r.status().as_u16();
        if status == 429 {
            return Err(AiError::RateLimited(retry_after(&r)));
        }
        let v = read_json(&mut r)?;
        if status != 200 {
            return Err(AiError::Http(status));
        }
        // Reasoning models may put a reasoning block first; take the first text block.
        v.pointer("/output/message/content")
            .and_then(Value::as_array)
            .and_then(|blocks| {
                blocks
                    .iter()
                    .find_map(|b| b.get("text").and_then(Value::as_str))
            })
            .map(str::to_string)
            .ok_or_else(|| {
                // Reasoning models can spend the whole budget thinking and never answer.
                let stop = v.get("stopReason").and_then(Value::as_str).unwrap_or("?");
                AiError::Invalid(format!("no text in the answer (stopped: {stop})"))
            })
    }
}

/// Any server with the OpenAI chat completions API. The key is optional: local servers such
/// as LM Studio or llama.cpp usually need none.
pub struct OpenAiCompatible {
    base: String,
    model: String,
    key: Option<String>,
    json_mode: AtomicBool,
    stream: bool,
    agent: ureq::Agent,
    calls: Arc<AtomicU32>,
    max_calls: u32,
}

impl std::fmt::Debug for OpenAiCompatible {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiCompatible")
            .field("base", &self.base)
            .field("model", &self.model)
            .field("key", &self.key.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl OpenAiCompatible {
    /// Reads the key from the configured environment variable, if any.
    pub fn new(cfg: &AiConfig, calls: Arc<AtomicU32>) -> OpenAiCompatible {
        Self::with_key(cfg, key_from_env(&cfg.openai.api_key_env), calls)
    }

    pub fn with_key(
        cfg: &AiConfig,
        key: Option<String>,
        calls: Arc<AtomicU32>,
    ) -> OpenAiCompatible {
        let o = &cfg.openai;
        OpenAiCompatible {
            base: o.base_url.trim_end_matches('/').to_string(),
            model: o.model.clone(),
            key,
            json_mode: AtomicBool::new(o.json_mode),
            stream: o.stream,
            agent: agent(cfg.connect_timeout_seconds, cfg.timeout_seconds, false),
            calls,
            max_calls: cfg.max_cloud_calls,
        }
    }

    fn with_auth<B>(&self, req: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        match &self.key {
            Some(k) => req.header("Authorization", &format!("Bearer {k}")),
            None => req,
        }
    }

    fn body(&self, p: &Prompt, json_mode: bool) -> Value {
        let mut body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": p.system},
                {"role": "user", "content": p.user},
            ],
            "max_tokens": p.max_tokens.min(CLOUD_MAX_TOKENS),
            "temperature": p.temperature,
            "stream": self.stream,
        });
        if json_mode {
            body["response_format"] = json!({"type": "json_object"});
        }
        body
    }

    /// The text of one answer, plain or streamed as server-sent events.
    fn answer(&self, text: &str) -> Result<String, AiError> {
        if !self.stream {
            let v: Value = serde_json::from_str(text)
                .map_err(|e| AiError::Invalid(format!("not JSON: {e}")))?;
            return v
                .pointer("/choices/0/message/content")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| AiError::Invalid("no message in the answer".into()));
        }
        let mut out = String::new();
        for line in text.lines() {
            let Some(data) = line.strip_prefix("data:").map(str::trim) else {
                continue;
            };
            if data == "[DONE]" {
                break;
            }
            let v: Value = serde_json::from_str(data)
                .map_err(|e| AiError::Invalid(format!("bad stream event: {e}")))?;
            if let Some(piece) = v
                .pointer("/choices/0/delta/content")
                .and_then(Value::as_str)
            {
                out.push_str(piece);
            }
        }
        if out.is_empty() {
            return Err(AiError::Invalid("empty stream".into()));
        }
        Ok(out)
    }
}

impl Provider for OpenAiCompatible {
    fn label(&self) -> String {
        format!("{} at {}", self.model, super::config::host_of(&self.base))
    }

    /// Lists the server's models (free on the APIs that have it). Servers without a model
    /// list are taken at their word.
    fn health(&self) -> Result<Health, AiError> {
        let mut r = self
            .with_auth(self.agent.get(format!("{}/models", self.base)))
            .call()
            .map_err(map_err)?;
        let status = r.status().as_u16();
        let models: Vec<String> = match status {
            200 => read_json(&mut r)?
                .get("data")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|m| m.get("id").and_then(Value::as_str))
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            404 | 405 => Vec::new(),
            c => return Err(AiError::Http(c)),
        };
        if self.model.is_empty() {
            return Err(AiError::Setup("choose a model in AI Configuration".into()));
        }
        let model_ok = models.is_empty() || models.contains(&self.model);
        if !model_ok {
            return Err(AiError::ModelMissing(self.model.clone()));
        }
        Ok(Health {
            version: None,
            models,
            model_ok,
        })
    }

    fn generate(&self, p: &Prompt) -> Result<String, AiError> {
        loop {
            spend(&self.calls, self.max_calls)?;
            let json_mode = self.json_mode.load(Ordering::SeqCst);
            let mut r = self
                .with_auth(self.agent.post(format!("{}/chat/completions", self.base)))
                .send_json(self.body(p, json_mode))
                .map_err(map_err)?;
            let status = r.status().as_u16();
            if status == 429 {
                return Err(AiError::RateLimited(retry_after(&r)));
            }
            let text = read_text(&mut r)?;
            // A server without JSON mode says so once; from then on ask without it. The
            // game's own validation still checks every answer.
            if status == 400 && json_mode && text.contains("response_format") {
                tracing::info!("the server has no JSON mode; asking without it");
                self.json_mode.store(false, Ordering::SeqCst);
                continue;
            }
            if status == 404 {
                return Err(AiError::ModelMissing(self.model.clone()));
            }
            if status != 200 {
                return Err(AiError::Http(status));
            }
            return self.answer(&text);
        }
    }
}

/// Build the configured provider, or None when AI is off.
pub fn from_config(cfg: &AiConfig, calls: Arc<AtomicU32>) -> Option<Box<dyn Provider>> {
    if !cfg.active() {
        return None;
    }
    match cfg.provider.as_str() {
        "ollama" => Some(Box::new(Ollama::new(cfg))),
        "openai" => Some(Box::new(OpenAiCompatible::new(cfg, calls))),
        "bedrock" => Some(Box::new(BedrockConverse::new(cfg, calls))),
        _ => None,
    }
}
