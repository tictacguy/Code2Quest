//! The game's side of the optional AI: what each request is for, the answer cache, and the
//! text that comes back. Nothing here changes the game: answers are kept only to be shown,
//! and every use has written text to fall back on.

use crate::ai::orchestrator::Validator;
use crate::ai::{self, AiConfig, AiError, Mode, Orchestrator, Prompt, Ticket};
use crate::persistence::Store;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;

/// What an answer will be used for.
#[derive(Clone, Debug, PartialEq)]
pub enum Purpose {
    /// A dialogue window is waiting for it (a line, or companions' banter).
    Talk,
    /// Someone's feelings about news, shown as a toast.
    Reaction { npc: String },
    /// A one-sentence summary of what someone remembers about the hero.
    Summary { npc: String },
    /// A storyteller's version of a chronicle entry.
    Tale { entry: String },
}

pub struct AiHost {
    pub cfg: AiConfig,
    pub orch: Orchestrator,
    /// Calls made this run to an OpenAI-compatible server, against `max_cloud_calls`.
    pub calls: Arc<AtomicU32>,
    waiting: HashMap<Ticket, (String, Vec<Purpose>)>,
    /// Answers for dialogue windows, collected with `take`.
    talk: HashMap<Ticket, Result<String, AiError>>,
    /// Answers found in the cache, handed out at the next poll.
    instant: Vec<(Purpose, Result<String, AiError>)>,
    next_local: Ticket,
    pub summaries: HashMap<String, String>,
    pub tales: HashMap<String, String>,
}

impl AiHost {
    /// No AI at all (tests, screenshots, or switched off).
    pub fn offline() -> AiHost {
        AiHost::with(AiConfig::default(), Orchestrator::offline())
    }

    /// Whatever the player's configuration asks for.
    pub fn start(dir: Option<&Path>) -> AiHost {
        let cfg = AiConfig::load(dir);
        let calls = Arc::new(AtomicU32::new(0));
        let orch = ai::start(&cfg, calls.clone());
        let mut h = AiHost::with(cfg, orch);
        h.calls = calls;
        h
    }

    /// A host around a given provider (tests, or a provider built elsewhere).
    pub fn with_provider(cfg: AiConfig, provider: Box<dyn ai::Provider>) -> AiHost {
        let orch = Orchestrator::start(
            provider,
            cfg.max_concurrent_requests,
            cfg.queue_capacity,
            cfg.max_retries,
        );
        AiHost::with(cfg, orch)
    }

    fn with(cfg: AiConfig, orch: Orchestrator) -> AiHost {
        AiHost {
            cfg,
            orch,
            calls: Arc::new(AtomicU32::new(0)),
            waiting: HashMap::new(),
            talk: HashMap::new(),
            instant: Vec::new(),
            // Cache hits get tickets far from the orchestrator's, so they never collide.
            next_local: u64::MAX / 2,
            summaries: HashMap::new(),
            tales: HashMap::new(),
        }
    }

    /// Apply new settings: save them and restart the provider.
    pub fn reconfigure(&mut self, cfg: AiConfig, dir: Option<&Path>) {
        cfg.save(dir);
        let cfg = cfg.clamped();
        self.orch = ai::start(&cfg, self.calls.clone());
        self.cfg = cfg;
        self.waiting.clear();
    }

    pub fn ready(&self) -> bool {
        self.orch.ready()
    }

    /// A short status for the sidebar and settings.
    pub fn status(&self) -> String {
        match self.orch.mode() {
            Mode::Offline => crate::lang::tr("off").into(),
            Mode::Checking => crate::lang::tr("checking...").into(),
            Mode::Ready { label } => crate::lang::trf("on, {label}", &[("label", &label)]),
            Mode::Fallback(_) => crate::lang::tr("written text (model not reachable)").into(),
        }
    }

    fn model_label(&self) -> String {
        // The same model name on two servers may be two different models, so the cache
        // keeps them apart. Keys never take part in this label.
        format!(
            "{}:{}:{}",
            self.cfg.provider,
            self.cfg.endpoint(),
            self.cfg.model_name()
        )
    }

    /// Ask for something. A cached answer comes back at once; otherwise the request is
    /// queued. `None` when the AI can't take it (off, not ready, busy); use written text.
    pub fn ask(
        &mut self,
        store: Option<&Store>,
        kind: &str,
        priority: u8,
        prompt: Prompt,
        validate: Validator,
        purpose: Purpose,
    ) -> Option<Ticket> {
        if !self.ready() {
            // Submitting also nudges a stale health check, so AI can come back mid-game.
            let _ = self.orch.submit("", 0, prompt, validate);
            return None;
        }
        let key = ai::tasks::key(&self.model_label(), kind, &prompt);
        if let Some(hit) = store.and_then(|s| s.cache_get(&key).ok().flatten()) {
            self.orch.stats.cache_hits += 1;
            let t = self.next_local;
            self.next_local += 1;
            self.deliver(t, purpose, Ok(hit));
            return Some(t);
        }
        let t = self.orch.submit(&key, priority, prompt, validate).ok()?;
        self.waiting
            .entry(t)
            .or_insert_with(|| (key, Vec::new()))
            .1
            .push(purpose);
        Some(t)
    }

    fn deliver(&mut self, t: Ticket, purpose: Purpose, r: Result<String, AiError>) {
        match &purpose {
            Purpose::Talk => {
                self.talk.insert(t, r);
                return;
            }
            Purpose::Summary { npc } => {
                if let Ok(text) = &r {
                    self.summaries.insert(npc.clone(), text.clone());
                }
            }
            Purpose::Tale { entry } => {
                if let Ok(text) = &r {
                    self.tales.insert(entry.clone(), text.clone());
                }
            }
            Purpose::Reaction { .. } => {}
        }
        self.instant.push((purpose, r));
    }

    /// Collect finished work. Never blocks. Returns answers the caller shows itself
    /// (reactions); summaries and tales are kept here, dialogue answers wait for `take`.
    pub fn poll(&mut self, store: Option<&Store>) -> Vec<(Purpose, Result<String, AiError>)> {
        for d in self.orch.poll() {
            let Some((key, purposes)) = self.waiting.remove(&d.ticket) else {
                continue;
            };
            if let (Ok(text), Some(s)) = (&d.result, store)
                && let Err(e) = s.cache_put(&key, text)
            {
                tracing::warn!("AI cache: {e}");
            }
            for p in purposes {
                self.deliver(d.ticket, p, d.result.clone());
            }
        }
        std::mem::take(&mut self.instant)
            .into_iter()
            .filter(|(p, _)| !matches!(p, Purpose::Summary { .. } | Purpose::Tale { .. }))
            .collect()
    }

    /// The answer for a dialogue window, once it is there.
    pub fn take(&mut self, t: Ticket) -> Option<Result<String, AiError>> {
        self.talk.remove(&t)
    }

    /// A dialogue stopped waiting; drop its answer when it comes.
    pub fn forget(&mut self, t: Ticket) {
        self.talk.remove(&t);
        if let Some((_, p)) = self.waiting.get_mut(&t) {
            p.retain(|p| *p != Purpose::Talk);
        }
    }
}

/// A stable name for a chronicle entry.
pub fn entry_key(c: &crate::world::Chronicle) -> String {
    format!("{}:{:x}", c.minute, crate::rng::hash_str(&c.text))
}
