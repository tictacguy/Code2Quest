//! Optional AI: a model (local Ollama by default, or a cloud provider the player chooses)
//! adds small talk, reactions, memory summaries, chronicle tales and companion banter. The game never needs it and never waits
//! for it, and the model never changes game state: its checked text is only shown.

pub mod config;
pub mod orchestrator;
pub mod provider;
pub mod tasks;

pub use config::AiConfig;
pub use orchestrator::{Done, Mode, Orchestrator, Ticket};
pub use provider::{AiError, Prompt, Provider};

use std::sync::Arc;
use std::sync::atomic::AtomicU32;

/// Start the orchestrator the configuration asks for: offline if AI is off, waiting for the
/// player's OK if the provider is off this computer and they have not agreed yet.
pub fn start(cfg: &AiConfig, calls: Arc<AtomicU32>) -> Orchestrator {
    if cfg.needs_consent() {
        return Orchestrator::refused("a cloud provider needs your OK in AI Configuration".into());
    }
    match provider::from_config(cfg, calls) {
        Some(p) => Orchestrator::start(
            p,
            cfg.max_concurrent_requests,
            cfg.queue_capacity,
            cfg.max_retries,
        ),
        None => Orchestrator::offline(),
    }
}

#[cfg(test)]
mod tests;
