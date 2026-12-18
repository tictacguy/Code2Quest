//! AI configuration: `config/ai.toml` defaults, the player's `ai.toml`, then environment
//! variables. No secret is ever stored here: Bedrock only names the variable holding its key.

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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bedrock {
    pub region: String,
    pub model: String,
    pub api_key_env: String,
    pub max_calls: u32,
    /// Only for tests against a local fake server; real calls always use HTTPS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
}

impl Default for Bedrock {
    fn default() -> Self {
        Bedrock {
            region: "eu-west-2".into(),
            model: "minimax.minimax-m2.5".into(),
            api_key_env: "C2Q_BEDROCK_API_KEY".into(),
            max_calls: 50,
            endpoint: None,
        }
    }
}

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
    pub bedrock: Bedrock,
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
            bedrock: Bedrock::default(),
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
        cfg.clamped()
    }

    pub fn apply_env(&mut self, get: impl Fn(&str) -> Option<String>) {
        if let Some(v) = get("C2Q_AI") {
            self.enabled = !matches!(v.as_str(), "0" | "off" | "false" | "no");
        }
        if let Some(v) = get("C2Q_AI_PROVIDER") {
            self.provider = v;
        }
        if let Some(v) = get("C2Q_AI_MODEL") {
            self.model = v;
        }
        if let Some(v) = get("C2Q_AI_URL") {
            self.base_url = v;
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
        self.bedrock.max_calls = self.bedrock.max_calls.min(50);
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
        wild.bedrock.max_calls = 999;
        let wild = wild.clamped();
        assert_eq!(wild.max_output_tokens, 512);
        assert_eq!(wild.bedrock.max_calls, 50);
    }
}
