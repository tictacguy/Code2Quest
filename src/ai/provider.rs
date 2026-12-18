//! Model providers behind one small interface: Ollama (local, the default), any server with
//! the OpenAI chat completions API, and Amazon Bedrock's Converse API.
//!
//! HTTP goes through `ureq` with explicit connect and total timeouts, no redirects and a cap
//! on the response size. TLS uses rustls with certificate verification always on. Keys come
//! from environment variables, live only inside the provider and are never printed.

use serde_json::Value;

#[cfg(not(target_arch = "wasm32"))]
mod http;
#[cfg(not(target_arch = "wasm32"))]
pub use http::*;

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

/// Keys pasted from a dotenv file often carry quotes, spaces or a stray `\r`.
pub(crate) fn clean_key(raw: &str) -> Option<String> {
    let k = raw.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    (!k.is_empty()).then(|| k.to_string())
}

/// The online version has no providers: AI stays off.
#[cfg(target_arch = "wasm32")]
pub fn from_config(
    _cfg: &super::config::AiConfig,
    _calls: std::sync::Arc<std::sync::atomic::AtomicU32>,
) -> Option<Box<dyn Provider>> {
    None
}
