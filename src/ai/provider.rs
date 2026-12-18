//! Model providers behind one small interface. Ollama (local) is the primary one; the Bedrock
//! Converse provider exists for the developers' opt-in live tests.
//!
//! HTTP goes through `ureq` with explicit connect and total timeouts and a cap on the response
//! size. TLS uses rustls with certificate verification always on.

use super::config::AiConfig;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Largest response body read from a provider.
const MAX_BODY: u64 = 256 * 1024;
/// Hard output cap for paid providers, whatever the configuration says.
pub const PAID_MAX_TOKENS: u32 = 200;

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
    /// The per-run call budget is spent.
    Budget,
    Disabled,
}

impl std::fmt::Display for AiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AiError::Unreachable(e) => write!(f, "model server unreachable ({e})"),
            AiError::Timeout => write!(f, "the model took too long"),
            AiError::ModelMissing(m) => write!(f, "model {m} is not installed"),
            AiError::Http(c) => write!(f, "model server answered HTTP {c}"),
            AiError::Invalid(e) => write!(f, "unusable answer: {e}"),
            AiError::Busy => write!(f, "too many requests waiting"),
            AiError::Budget => write!(f, "call budget for this run is spent"),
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

fn read_json(resp: &mut ureq::http::Response<ureq::Body>) -> Result<Value, AiError> {
    let text = resp
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(map_err)?;
    serde_json::from_str(&text).map_err(|e| AiError::Invalid(format!("not JSON: {e}")))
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

/// Amazon Bedrock's Converse API with a Bedrock API key (bearer token). Opt-in, for live tests
/// only: every call counts against a hard per-run budget and output is capped.
pub struct BedrockConverse {
    url: String,
    model: String,
    key: String,
    agent: ureq::Agent,
    calls: Arc<AtomicU32>,
    max_calls: u32,
}

impl std::fmt::Debug for BedrockConverse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BedrockConverse")
            .field("model", &self.model)
            .field("key", &"<redacted>")
            .finish()
    }
}

impl BedrockConverse {
    /// Reads the key from the configured environment variable. None if it is not set.
    pub fn new(cfg: &AiConfig, calls: Arc<AtomicU32>) -> Option<BedrockConverse> {
        let key = std::env::var(&cfg.bedrock.api_key_env)
            .ok()
            .filter(|k| !k.is_empty())?;
        Some(Self::with_key(cfg, key, calls))
    }

    /// Build with a key already in hand (tests pass it directly instead of through the
    /// environment).
    pub fn with_key(cfg: &AiConfig, key: String, calls: Arc<AtomicU32>) -> BedrockConverse {
        let b = &cfg.bedrock;
        let (base, https_only) = match &b.endpoint {
            Some(e) => (
                e.trim_end_matches('/').to_string(),
                e.starts_with("https://"),
            ),
            None => (
                format!("https://bedrock-runtime.{}.amazonaws.com", b.region),
                true,
            ),
        };
        BedrockConverse {
            url: format!("{base}/model/{}/converse", b.model),
            model: b.model.clone(),
            key,
            agent: agent(
                cfg.connect_timeout_seconds.max(3),
                cfg.timeout_seconds,
                https_only,
            ),
            calls,
            max_calls: b.max_calls.min(50),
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
        Ok(Health {
            version: None,
            models: vec![self.model.clone()],
            model_ok: true,
        })
    }

    fn generate(&self, p: &Prompt) -> Result<String, AiError> {
        // Count before calling so a failing call still uses budget.
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        if n >= self.max_calls {
            self.calls.fetch_sub(1, Ordering::SeqCst);
            return Err(AiError::Budget);
        }
        let body = json!({
            "system": [{"text": p.system}],
            "messages": [{"role": "user", "content": [{"text": p.user}]}],
            "inferenceConfig": {
                "maxTokens": p.max_tokens.min(PAID_MAX_TOKENS),
                "temperature": p.temperature,
            },
        });
        let mut r = self
            .agent
            .post(&self.url)
            .header("Authorization", &format!("Bearer {}", self.key))
            .send_json(&body)
            .map_err(map_err)?;
        let status = r.status().as_u16();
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
            .ok_or_else(|| AiError::Invalid("no text in the answer".into()))
    }
}

/// Build the configured provider, or None when AI is off or not set up.
pub fn from_config(cfg: &AiConfig, calls: Arc<AtomicU32>) -> Option<Box<dyn Provider>> {
    if !cfg.active() {
        return None;
    }
    match cfg.provider.as_str() {
        "ollama" => Some(Box::new(Ollama::new(cfg))),
        "bedrock" => BedrockConverse::new(cfg, calls).map(|b| Box::new(b) as Box<dyn Provider>),
        _ => None,
    }
}
