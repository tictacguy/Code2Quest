//! AI configuration: `config/ai.toml` defaults, the player's `ai.toml`, then environment
//! variables. No secret is ever stored here: cloud providers only name the environment
//! variable that holds their key, and the game reads it when it starts the provider.

use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULTS: &str = include_str!("../../config/ai.toml");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tasks {
    pub npc_dialogue: bool,
    pub npc_reaction: bool,
    pub memory_consolidation: bool,
    pub event_narration: bool,
    pub party_interactions: bool,
}

impl Default for Tasks {
    fn default() -> Self {
        Tasks {
            npc_dialogue: true,
            npc_reaction: true,
            memory_consolidation: true,
            event_narration: true,
            party_interactions: true,
        }
    }
}

/// Any server speaking the OpenAI chat completions API: OpenAI, OpenRouter, LM Studio, vLLM,
/// the llama.cpp server and others.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenAi {
    /// Up to and including the version, e.g. `https://api.openai.com/v1`.
    pub base_url: String,
    /// Empty until the player picks one.
    pub model: String,
    pub api_key_env: String,
    /// Ask for a JSON object when the server supports it (dropped automatically if not).
    pub json_mode: bool,
    /// Read the answer as a stream of server-sent events.
    pub stream: bool,
}

impl Default for OpenAi {
    fn default() -> Self {
        OpenAi {
            base_url: "https://api.openai.com/v1".into(),
            model: String::new(),
            api_key_env: "C2Q_OPENAI_API_KEY".into(),
            json_mode: true,
            stream: false,
        }
    }
}

/// The providers, in the order the settings screen offers them.
pub const PROVIDERS: [&str; 2] = ["ollama", "openai"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiConfig {
    pub enabled: bool,
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub timeout_seconds: u64,
    pub connect_timeout_seconds: u64,
    pub max_retries: u32,
    pub max_concurrent_requests: usize,
    pub queue_capacity: usize,
    pub temperature: f32,
    pub max_output_tokens: u32,
    pub context_budget: u32,
    pub dialogue_wait_seconds: u64,
    pub tasks: Tasks,
    /// The player agreed that conversation context may leave this computer. Set only from the
    /// AI Configuration screen, after the warning, and cleared when going back to local.
    pub cloud_consent: bool,
    /// Calls a cloud provider may make per run of the game.
    pub max_cloud_calls: u32,
    pub openai: OpenAi,
}

impl Default for AiConfig {
    fn default() -> Self {
        AiConfig {
            enabled: true,
            provider: "ollama".into(),
            base_url: "http://localhost:11434".into(),
            model: "qwen2.5:3b".into(),
            timeout_seconds: 25,
            connect_timeout_seconds: 2,
            max_retries: 1,
            max_concurrent_requests: 1,
            queue_capacity: 8,
            temperature: 0.7,
            max_output_tokens: 150,
            context_budget: 2048,
            dialogue_wait_seconds: 6,
            tasks: Tasks::default(),
            cloud_consent: false,
            max_cloud_calls: 200,
            openai: OpenAi::default(),
        }
    }
}

impl AiConfig {
    /// Defaults, then the player's file, then the environment.
    pub fn load(dir: Option<&Path>) -> AiConfig {
        let mut cfg: AiConfig = toml::from_str(DEFAULTS).unwrap_or_default();
        if let Some(text) = dir.and_then(|d| std::fs::read_to_string(d.join("ai.toml")).ok()) {
            match toml::from_str(&text) {
                Ok(c) => cfg = c,
                Err(e) => tracing::warn!("ai.toml: {e}; using defaults"),
            }
        }
        cfg.apply_env(|k| std::env::var(k).ok());
        cfg.known_provider().clamped()
    }

    /// A provider this version does not offer, such as one an older version had, leaves the
    /// game working: AI goes off with local Ollama chosen, and any cloud OK is forgotten.
    /// Settings for it in `ai.toml` are ignored and dropped at the next save.
    pub fn known_provider(mut self) -> AiConfig {
        if self.provider != "off" && !PROVIDERS.contains(&self.provider.as_str()) {
            tracing::warn!(
                "ai.toml: provider {:?} is not offered any more; AI is off, with local Ollama chosen",
                self.provider
            );
            self.provider = "ollama".into();
            self.enabled = false;
            self.cloud_consent = false;
        }
        self
    }

    pub fn apply_env(&mut self, get: impl Fn(&str) -> Option<String>) {
        if let Some(v) = get("C2Q_AI") {
            self.enabled = !matches!(v.as_str(), "0" | "off" | "false" | "no");
        }
        if let Some(v) = get("C2Q_AI_PROVIDER") {
            self.provider = v;
        }
        // Model and address apply to whichever provider is chosen.
        if let Some(v) = get("C2Q_AI_MODEL") {
            match self.provider.as_str() {
                "openai" => self.openai.model = v,
                _ => self.model = v,
            }
        }
        if let Some(v) = get("C2Q_AI_URL") {
            match self.provider.as_str() {
                "openai" => self.openai.base_url = v,
                _ => self.base_url = v,
            }
        }
    }

    /// Keep numbers in ranges a small local model can live with.
    pub fn clamped(mut self) -> AiConfig {
        self.timeout_seconds = self.timeout_seconds.clamp(2, 120);
        self.connect_timeout_seconds = self.connect_timeout_seconds.clamp(1, 10);
        self.max_retries = self.max_retries.min(3);
        self.max_concurrent_requests = self.max_concurrent_requests.clamp(1, 4);
        self.queue_capacity = self.queue_capacity.clamp(1, 64);
        self.temperature = self.temperature.clamp(0.0, 1.5);
        self.max_output_tokens = self.max_output_tokens.clamp(16, 512);
        self.context_budget = self.context_budget.clamp(512, 32768);
        self.dialogue_wait_seconds = self.dialogue_wait_seconds.clamp(1, 30);
        self.max_cloud_calls = self.max_cloud_calls.clamp(1, 1000);
        self
    }

    pub fn save(&self, dir: Option<&Path>) {
        let Some(dir) = dir else { return };
        if let Ok(text) = toml::to_string(self) {
            let tmp = dir.join("ai.toml.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, dir.join("ai.toml"));
            }
        }
    }

    /// Whether AI should be attempted at all.
    pub fn active(&self) -> bool {
        self.enabled && self.provider != "off"
    }

    /// Where requests go for the chosen provider.
    pub fn endpoint(&self) -> String {
        match self.provider.as_str() {
            "openai" => self.openai.base_url.clone(),
            _ => self.base_url.clone(),
        }
    }

    /// The chosen provider's model.
    pub fn model_name(&self) -> &str {
        match self.provider.as_str() {
            "openai" => &self.openai.model,
            _ => &self.model,
        }
    }

    /// The environment variable holding the chosen provider's key, if it uses one.
    pub fn key_env(&self) -> Option<&str> {
        match self.provider.as_str() {
            "openai" => Some(&self.openai.api_key_env),
            _ => None,
        }
    }

    /// Whether the chosen provider's key is set (the value itself is never shown or kept).
    pub fn has_key(&self) -> bool {
        self.key_env()
            .and_then(|k| std::env::var(k).ok())
            .and_then(|v| super::provider::clean_key(&v))
            .is_some()
    }

    /// Whether requests would leave this computer: any endpoint that is not loopback.
    pub fn leaves_machine(&self) -> bool {
        self.active() && !is_loopback(&self.endpoint())
    }

    /// Whether the player has to agree before the provider starts.
    pub fn needs_consent(&self) -> bool {
        self.leaves_machine() && !self.cloud_consent
    }
}

/// The host part of a URL, without scheme, credentials, port or path.
pub fn host_of(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    if let Some(v6) = host.strip_prefix('[') {
        return v6.split(']').next().unwrap_or("");
    }
    host.split(':').next().unwrap_or("")
}

fn is_loopback(url: &str) -> bool {
    let h = host_of(url).to_ascii_lowercase();
    h == "localhost"
        || h.ends_with(".localhost")
        || h == "::1"
        || h.parse::<std::net::Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_file_and_env_overrides_apply() {
        let file: AiConfig = toml::from_str(DEFAULTS).unwrap();
        assert_eq!(file, AiConfig::default());
        let mut c = AiConfig::default();
        c.apply_env(|k| match k {
            "C2Q_AI" => Some("off".into()),
            "C2Q_AI_MODEL" => Some("tiny:1b".into()),
            _ => None,
        });
        assert!(!c.active());
        assert_eq!(c.model, "tiny:1b");
        let mut wild = AiConfig::default();
        wild.max_output_tokens = 100_000;
        wild.max_cloud_calls = 99_999;
        let wild = wild.clamped();
        assert_eq!(wild.max_output_tokens, 512);
        assert_eq!(wild.max_cloud_calls, 1000);
        let mut o = AiConfig::default();
        o.provider = "openai".into();
        o.apply_env(|k| (k == "C2Q_AI_MODEL").then(|| "some-model".to_string()));
        assert_eq!(o.openai.model, "some-model");
        assert_eq!(o.model, "qwen2.5:3b", "the local model is left alone");
    }

    #[test]
    fn only_endpoints_off_this_computer_need_consent() {
        assert_eq!(
            host_of("https://user:pw@api.example.com:8443/v1?x"),
            "api.example.com"
        );
        assert_eq!(host_of("http://[::1]:8080/v1"), "::1");
        let mut c = AiConfig::default();
        assert!(!c.leaves_machine(), "local Ollama is the default");
        c.provider = "openai".into();
        assert!(c.needs_consent(), "api.openai.com is off this computer");
        for local in [
            "http://localhost:1234/v1",
            "http://127.0.0.1:8000/v1",
            "http://[::1]:8080/v1",
        ] {
            c.openai.base_url = local.into();
            assert!(!c.leaves_machine(), "{local}");
        }
        c.openai.base_url = "http://127.0.0.1.example.com/v1".into();
        assert!(c.leaves_machine(), "a look-alike host is not loopback");
        assert!(c.needs_consent());
        c.cloud_consent = true;
        assert!(!c.needs_consent());
        c.enabled = false;
        assert!(!c.leaves_machine(), "AI off sends nothing anywhere");
        c.enabled = true;
        c.provider = "ollama".into();
        c.cloud_consent = false;
        c.base_url = "http://192.168.1.20:11434".into();
        assert!(
            c.needs_consent(),
            "a remote Ollama is off this computer too"
        );
    }

    /// Amazon Bedrock was a provider until 2026-12. A player's `ai.toml` that still chooses
    /// it loads, with AI off and nothing sent anywhere, and the next save forgets it.
    #[test]
    fn a_provider_no_longer_offered_turns_ai_off() {
        let old = r#"
enabled = true
provider = "bedrock"
cloud_consent = true
max_output_tokens = 200

[bedrock]
region = "eu-west-2"
model = "some.model-v1:0"
api_key_env = "C2Q_BEDROCK_API_KEY"
"#;
        let dir = std::env::temp_dir().join(format!("c2q-ai-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ai.toml"), old).unwrap();
        let c = AiConfig::load(Some(&dir));
        assert_eq!(c.provider, "ollama");
        assert!(!c.enabled && !c.active(), "AI is off");
        assert!(!c.cloud_consent, "the old OK is forgotten");
        assert!(!c.leaves_machine());
        assert_eq!(
            c.max_output_tokens, 200,
            "the rest of the file still counts"
        );
        c.save(Some(&dir));
        let saved = std::fs::read_to_string(dir.join("ai.toml")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!saved.contains("bedrock"), "{saved}");
        let mut off = AiConfig::default();
        off.provider = "off".into();
        assert_eq!(off.clone().known_provider(), off, "off stays off");
    }

    #[test]
    fn saved_settings_never_hold_a_key() {
        let mut c = AiConfig::default();
        c.provider = "openai".into();
        c.cloud_consent = true;
        let text = toml::to_string(&c).unwrap();
        assert!(text.contains("api_key_env = \"C2Q_OPENAI_API_KEY\""));
        assert!(!text.to_lowercase().contains("api_key ="), "{text}");
        let back: AiConfig = toml::from_str(&text).unwrap();
        assert_eq!(back, c);
    }
}
