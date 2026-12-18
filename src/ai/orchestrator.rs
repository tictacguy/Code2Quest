//! The only door to the model. Game code submits tasks and polls for results each frame;
//! nothing ever waits. Requests go into a bounded priority queue served by a few worker
//! threads; identical requests are merged; answers are validated (with a retry) before they
//! come back; rate limits and passing server errors get a short, limited backoff; every
//! failure turns into an error the caller replaces with written text. This is the same for
//! every provider, local or cloud.

use super::provider::{AiError, Health, Prompt, Provider};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub type Ticket = u64;
/// Longest wait before retrying a busy server, whatever it asks for.
const MAX_BACKOFF: Duration = Duration::from_secs(4);
/// Checks a raw answer and returns the cleaned text to keep.
pub type Validator = fn(&str) -> Result<String, String>;

/// Higher runs first.
pub const PRIORITY_PLAYER: u8 = 5;
pub const PRIORITY_COMPANION: u8 = 4;
pub const PRIORITY_EVENT: u8 = 3;
pub const PRIORITY_MEMORY: u8 = 2;
pub const PRIORITY_BACKGROUND: u8 = 1;

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    /// AI switched off by the player.
    Offline,
    /// Waiting for the first health check.
    Checking,
    /// Model reachable and installed.
    Ready { label: String },
    /// AI wanted but not usable right now; written text is used.
    Fallback(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub requests: u32,
    pub completed: u32,
    pub failed: u32,
    pub merged: u32,
    pub dropped: u32,
    pub cache_hits: u32,
}

pub struct Done {
    pub ticket: Ticket,
    pub key: String,
    pub result: Result<String, AiError>,
    pub elapsed: Duration,
}

struct Job {
    ticket: Ticket,
    key: String,
    priority: u8,
    prompt: Prompt,
    validate: Validator,
}

struct Shared {
    queue: Mutex<Vec<Job>>,
    ready: Condvar,
    stop: AtomicBool,
    mode: Mutex<Mode>,
    health: Mutex<Option<Health>>,
    last_check: Mutex<Option<Instant>>,
    /// Set when only a settings change can help (refused key, spent budget).
    stuck: AtomicBool,
}

pub struct Orchestrator {
    shared: Arc<Shared>,
    provider: Option<Arc<dyn Provider>>,
    results: Receiver<Done>,
    tx: Sender<Done>,
    next: Ticket,
    pending: HashMap<String, Ticket>,
    capacity: usize,
    retries: u32,
    pub stats: Stats,
}

impl Orchestrator {
    /// AI off: everything submitted fails at once with `Disabled`.
    pub fn offline() -> Orchestrator {
        let (tx, results) = channel();
        Orchestrator {
            shared: Arc::new(Shared {
                queue: Mutex::new(Vec::new()),
                ready: Condvar::new(),
                stop: AtomicBool::new(true),
                mode: Mutex::new(Mode::Offline),
                health: Mutex::new(None),
                last_check: Mutex::new(None),
                stuck: AtomicBool::new(false),
            }),
            provider: None,
            results,
            tx,
            next: 1,
            pending: HashMap::new(),
            capacity: 0,
            retries: 0,
            stats: Stats::default(),
        }
    }

    /// AI wanted but not allowed to start (for example a cloud provider the player has not
    /// agreed to yet). Behaves like `offline` but shows why.
    pub fn refused(reason: String) -> Orchestrator {
        let o = Orchestrator::offline();
        *o.shared.mode.lock().unwrap() = Mode::Fallback(reason);
        o
    }

    /// Start workers for a provider and check its health in the background.
    pub fn start(
        provider: Box<dyn Provider>,
        workers: usize,
        capacity: usize,
        retries: u32,
    ) -> Orchestrator {
        let mut o = Orchestrator::offline();
        let provider: Arc<dyn Provider> = Arc::from(provider);
        o.shared.stop.store(false, Ordering::SeqCst);
        *o.shared.mode.lock().unwrap() = Mode::Checking;
        o.provider = Some(provider.clone());
        o.capacity = capacity.max(1);
        o.retries = retries;
        for i in 0..workers.max(1) {
            let shared = o.shared.clone();
            let provider = provider.clone();
            let tx = o.tx.clone();
            std::thread::Builder::new()
                .name(format!("c2q-ai-{i}"))
                .spawn(move || worker(shared, provider, tx, retries))
                .expect("spawn AI worker");
        }
        o.check();
        o
    }

    /// Re-run the health check in the background.
    pub fn check(&self) {
        let Some(p) = self.provider.clone() else {
            return;
        };
        let shared = self.shared.clone();
        *shared.last_check.lock().unwrap() = Some(Instant::now());
        let _ = std::thread::Builder::new()
            .name("c2q-ai-health".into())
            .spawn(move || {
                let mode = match p.health() {
                    Ok(h) if h.model_ok => {
                        *shared.health.lock().unwrap() = Some(h);
                        Mode::Ready { label: p.label() }
                    }
                    Ok(h) => {
                        *shared.health.lock().unwrap() = Some(h);
                        Mode::Fallback("the model is not installed".into())
                    }
                    Err(e) => Mode::Fallback(e.to_string()),
                };
                tracing::info!("AI status: {mode:?}");
                *shared.mode.lock().unwrap() = mode;
            });
    }

    pub fn mode(&self) -> Mode {
        self.shared.mode.lock().unwrap().clone()
    }

    pub fn ready(&self) -> bool {
        matches!(self.mode(), Mode::Ready { .. })
    }

    /// Models the server reported at the last check.
    pub fn models(&self) -> Vec<String> {
        self.shared
            .health
            .lock()
            .unwrap()
            .as_ref()
            .map(|h| h.models.clone())
            .unwrap_or_default()
    }

    pub fn queued(&self) -> usize {
        self.shared.queue.lock().unwrap().len()
    }

    /// In flight or queued.
    pub fn busy(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Ask for something. Returns a ticket, or an error when it can't even be queued (AI off,
    /// not ready, queue full of more important work).
    pub fn submit(
        &mut self,
        key: &str,
        priority: u8,
        prompt: Prompt,
        validate: Validator,
    ) -> Result<Ticket, AiError> {
        if self.provider.is_none() {
            return Err(AiError::Disabled);
        }
        match self.mode() {
            Mode::Ready { .. } => {}
            Mode::Fallback(_) => {
                // Try again now and then, so starting Ollama mid-game brings AI back.
                let stale = self
                    .shared
                    .last_check
                    .lock()
                    .unwrap()
                    .is_none_or(|t| t.elapsed() > Duration::from_secs(60));
                // A refused key or a spent budget only changes when the player changes the
                // settings, so don't keep knocking.
                if stale && !self.shared.stuck.load(Ordering::SeqCst) {
                    self.check();
                }
                return Err(AiError::Disabled);
            }
            _ => return Err(AiError::Disabled),
        }
        self.stats.requests += 1;
        if let Some(t) = self.pending.get(key) {
            self.stats.merged += 1;
            return Ok(*t);
        }
        let ticket = self.next;
        self.next += 1;
        let mut q = self.shared.queue.lock().unwrap();
        if q.len() >= self.capacity {
            // Make room by dropping the least important (and among those the oldest) waiting job,
            // if this one matters more.
            let (i, low) = q
                .iter()
                .enumerate()
                .min_by_key(|(_, j)| (j.priority, j.ticket))
                .map(|(i, j)| (i, j.priority))
                .unwrap();
            if low >= priority {
                self.stats.dropped += 1;
                return Err(AiError::Busy);
            }
            let old = q.remove(i);
            self.stats.dropped += 1;
            let _ = self.tx.send(Done {
                ticket: old.ticket,
                key: old.key,
                result: Err(AiError::Busy),
                elapsed: Duration::ZERO,
            });
        }
        q.push(Job {
            ticket,
            key: key.to_string(),
            priority,
            prompt,
            validate,
        });
        drop(q);
        self.pending.insert(key.to_string(), ticket);
        self.shared.ready.notify_one();
        Ok(ticket)
    }

    /// Finished work since the last call. Never blocks.
    pub fn poll(&mut self) -> Vec<Done> {
        let mut out = Vec::new();
        while let Ok(d) = self.results.try_recv() {
            if self.pending.get(&d.key) == Some(&d.ticket) {
                self.pending.remove(&d.key);
            }
            match &d.result {
                Ok(_) => self.stats.completed += 1,
                Err(AiError::Busy) => {}
                Err(e) => {
                    self.stats.failed += 1;
                    if e.blocking() {
                        *self.shared.mode.lock().unwrap() = Mode::Fallback(e.to_string());
                    }
                    if matches!(e, AiError::Budget | AiError::Http(401 | 403)) {
                        self.shared.stuck.store(true, Ordering::SeqCst);
                    }
                }
            }
            out.push(d);
        }
        out
    }
}

impl Drop for Orchestrator {
    fn drop(&mut self) {
        // Workers stop after their current request; they are not joined so quitting never
        // waits for the model.
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.ready.notify_all();
    }
}

fn worker(shared: Arc<Shared>, provider: Arc<dyn Provider>, tx: Sender<Done>, retries: u32) {
    loop {
        let job = {
            let mut q = shared.queue.lock().unwrap();
            loop {
                if shared.stop.load(Ordering::SeqCst) {
                    return;
                }
                if let Some(i) = q
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, j)| (j.priority, std::cmp::Reverse(j.ticket)))
                    .map(|(i, _)| i)
                {
                    break q.remove(i);
                }
                q = shared.ready.wait(q).unwrap();
            }
        };
        let started = Instant::now();
        let mut attempt = 0;
        let result = loop {
            let r = provider
                .generate(&job.prompt)
                .and_then(|raw| (job.validate)(&raw).map_err(AiError::Invalid));
            match r {
                Err(AiError::Invalid(ref why)) if attempt < retries => {
                    tracing::debug!("AI answer rejected ({why}), retrying");
                    attempt += 1;
                }
                Err(ref e) if e.transient() && attempt < retries => {
                    let wait = match e {
                        AiError::RateLimited(Some(secs)) => Duration::from_secs(*secs),
                        _ => Duration::from_millis(250 << attempt),
                    }
                    .min(MAX_BACKOFF);
                    tracing::debug!("AI server busy ({e}), retrying in {wait:?}");
                    std::thread::sleep(wait);
                    if shared.stop.load(Ordering::SeqCst) {
                        break Err(AiError::Busy);
                    }
                    attempt += 1;
                }
                other => break other,
            }
        };
        if let Err(e) = &result {
            tracing::info!("AI request failed: {e}");
        }
        let _ = tx.send(Done {
            ticket: job.ticket,
            key: job.key,
            result,
            elapsed: started.elapsed(),
        });
    }
}
