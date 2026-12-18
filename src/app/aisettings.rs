//! AI Configuration: switch the optional model on or off, pick an installed model, set the
//! endpoint and limits, test the connection and see whether the game is using the model or
//! its written text. Every change is saved to `ai.toml` in the game folder at once.

use super::{App, Flow};
use crate::ai::{AiConfig, Mode as AiMode};
use crate::input::Act;
use crate::ui;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

#[derive(Clone, Copy, PartialEq)]
enum Row {
    Enabled,
    Provider,
    Model,
    Endpoint,
    Tokens,
    Creativity,
    Wait,
    Dialogue,
    Reactions,
    Memories,
    Tales,
    Banter,
    Test,
    Defaults,
}

const ROWS: [Row; 14] = [
    Row::Enabled,
    Row::Provider,
    Row::Model,
    Row::Endpoint,
    Row::Tokens,
    Row::Creativity,
    Row::Wait,
    Row::Dialogue,
    Row::Reactions,
    Row::Memories,
    Row::Tales,
    Row::Banter,
    Row::Test,
    Row::Defaults,
];

const TOKENS: [u32; 5] = [60, 100, 150, 200, 300];
const CREATIVITY: [(f32, &str); 4] = [
    (0.3, "steady"),
    (0.5, "measured"),
    (0.7, "lively"),
    (0.9, "playful"),
];
const WAITS: [u64; 4] = [2, 4, 6, 10];

pub struct AiSettings {
    cursor: usize,
    pub full_screen: bool,
    /// Editing the endpoint: the text so far.
    editing: Option<String>,
    note: String,
}

fn step<T: PartialEq + Copy>(list: &[T], now: T, d: i32) -> T {
    let i = list.iter().position(|x| *x == now).unwrap_or(0) as i32;
    list[(i + d).rem_euclid(list.len() as i32) as usize]
}

impl AiSettings {
    pub fn new(full_screen: bool) -> AiSettings {
        AiSettings {
            cursor: 0,
            full_screen,
            editing: None,
            note: String::new(),
        }
    }

    fn apply(app: &mut App, cfg: AiConfig) {
        let dir = app.ctx.dir.clone();
        app.ai.reconfigure(cfg, dir.as_deref());
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        if let Some(text) = self.editing.as_mut() {
            match key.code {
                KeyCode::Char(c) if !c.is_control() && text.len() < 120 => text.push(c),
                KeyCode::Backspace => {
                    text.pop();
                }
                KeyCode::Enter => {
                    let url = text.trim().to_string();
                    self.editing = None;
                    if url.starts_with("http://") || url.starts_with("https://") {
                        let mut cfg = app.ai.cfg.clone();
                        cfg.base_url = url;
                        Self::apply(app, cfg);
                        self.note = "Endpoint saved; checking...".into();
                    } else {
                        self.note = "An endpoint starts with http:// or https://".into();
                    }
                }
                KeyCode::Esc => self.editing = None,
                _ => {}
            }
            return Flow::Stay;
        }
        let n = ROWS.len();
        let d = match act {
            Some(Act::Cancel | Act::Menu) => return Flow::Close,
            Some(Act::Up) => {
                self.cursor = (self.cursor + n - 1) % n;
                return Flow::Stay;
            }
            Some(Act::Down) => {
                self.cursor = (self.cursor + 1) % n;
                return Flow::Stay;
            }
            Some(Act::Left) => -1,
            Some(Act::Right | Act::Confirm) => 1,
            _ => return Flow::Stay,
        };
        let mut cfg = app.ai.cfg.clone();
        self.note.clear();
        match ROWS[self.cursor] {
            Row::Enabled => cfg.enabled = !cfg.enabled,
            Row::Provider => {
                cfg.provider = if cfg.provider == "ollama" {
                    "bedrock".into()
                } else {
                    "ollama".into()
                };
            }
            Row::Model => {
                let mut models = app.ai.orch.models();
                if models.is_empty() {
                    self.note = "No model list yet: test the connection first.".into();
                    return Flow::Stay;
                }
                models.sort();
                let i = models.iter().position(|m| *m == cfg.model);
                let next = match i {
                    Some(i) => (i as i32 + d).rem_euclid(models.len() as i32) as usize,
                    None => 0,
                };
                cfg.model = models[next].clone();
            }
            Row::Endpoint => {
                if act == Some(Act::Confirm) {
                    self.editing = Some(cfg.base_url.clone());
                }
                return Flow::Stay;
            }
            Row::Tokens => cfg.max_output_tokens = step(&TOKENS, cfg.max_output_tokens, d),
            Row::Creativity => {
                let now = CREATIVITY
                    .iter()
                    .min_by(|a, b| {
                        (a.0 - cfg.temperature)
                            .abs()
                            .total_cmp(&(b.0 - cfg.temperature).abs())
                    })
                    .map(|c| c.0)
                    .unwrap_or(0.7);
                let temps: Vec<f32> = CREATIVITY.iter().map(|c| c.0).collect();
                cfg.temperature = step(&temps, now, d);
            }
            Row::Wait => cfg.dialogue_wait_seconds = step(&WAITS, cfg.dialogue_wait_seconds, d),
            Row::Dialogue => cfg.tasks.npc_dialogue = !cfg.tasks.npc_dialogue,
            Row::Reactions => cfg.tasks.npc_reaction = !cfg.tasks.npc_reaction,
            Row::Memories => cfg.tasks.memory_consolidation = !cfg.tasks.memory_consolidation,
            Row::Tales => cfg.tasks.event_narration = !cfg.tasks.event_narration,
            Row::Banter => cfg.tasks.party_interactions = !cfg.tasks.party_interactions,
            Row::Test => {
                if act == Some(Act::Confirm) {
                    app.ai.orch.check();
                    self.note = "Checking the connection...".into();
                }
                return Flow::Stay;
            }
            Row::Defaults => {
                if act == Some(Act::Confirm) {
                    cfg = toml::from_str(crate::ai::config::DEFAULTS).unwrap_or_default();
                    self.note = "Defaults restored.".into();
                } else {
                    return Flow::Stay;
                }
            }
        }
        Self::apply(app, cfg);
        Flow::Stay
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let cfg = &app.ai.cfg;
        if self.full_screen {
            buf.set_style(area, t.base());
        }
        let rect = ui::centered(area, 66, ROWS.len() as u16 + 9);
        let inner = t.frame(buf, rect, "AI Configuration");
        let on = |b: bool| if b { "on" } else { "off" }.to_string();
        let creativity = CREATIVITY
            .iter()
            .min_by(|a, b| {
                (a.0 - cfg.temperature)
                    .abs()
                    .total_cmp(&(b.0 - cfg.temperature).abs())
            })
            .map(|c| c.1)
            .unwrap_or("lively");
        for (k, row) in ROWS.iter().enumerate() {
            let (label, value) = match row {
                Row::Enabled => ("AI", on(cfg.enabled)),
                Row::Provider => (
                    "Provider",
                    if cfg.provider == "bedrock" {
                        "Bedrock (paid, needs a key)".into()
                    } else {
                        "Ollama (local)".into()
                    },
                ),
                Row::Model => (
                    "Model",
                    if cfg.provider == "bedrock" {
                        cfg.bedrock.model.clone()
                    } else {
                        cfg.model.clone()
                    },
                ),
                Row::Endpoint => (
                    "Endpoint",
                    match &self.editing {
                        Some(text) => format!("{text}_"),
                        None => cfg.base_url.clone(),
                    },
                ),
                Row::Tokens => (
                    "Longest answer",
                    format!("{} tokens", cfg.max_output_tokens),
                ),
                Row::Creativity => ("Creativity", creativity.into()),
                Row::Wait => ("Wait for lines", format!("{} s", cfg.dialogue_wait_seconds)),
                Row::Dialogue => ("Small talk", on(cfg.tasks.npc_dialogue)),
                Row::Reactions => ("Reactions", on(cfg.tasks.npc_reaction)),
                Row::Memories => ("Memory summaries", on(cfg.tasks.memory_consolidation)),
                Row::Tales => ("Chronicle tales", on(cfg.tasks.event_narration)),
                Row::Banter => ("Companion banter", on(cfg.tasks.party_interactions)),
                Row::Test => ("Test connection", String::new()),
                Row::Defaults => ("Restore defaults", String::new()),
            };
            let mut line = t.row(format!("{label:<18}"), k == self.cursor, true);
            if !value.is_empty() {
                line.spans.push(Span::styled(value, t.accent()));
            }
            buf.set_line(inner.x, inner.y + k as u16, &line, inner.width);
        }
        let y = inner.y + ROWS.len() as u16 + 1;
        let (status, style) = match app.ai.orch.mode() {
            AiMode::Offline => ("Off: the game uses its written text.".to_string(), t.dim()),
            AiMode::Checking => ("Checking the model...".to_string(), t.dim()),
            AiMode::Ready { label } => (format!("AI mode: {label} is answering."), t.good()),
            AiMode::Fallback(why) => (format!("Fallback mode (written text): {why}"), t.bad()),
        };
        buf.set_stringn(inner.x, y, status, inner.width as usize, style);
        let st = &app.ai.orch.stats;
        let stats = format!(
            "Requests {}  answered {}  cached {}  failed {}",
            st.requests, st.completed, st.cache_hits, st.failed
        );
        buf.set_stringn(inner.x, y + 1, stats, inner.width as usize, t.dim());
        if !self.note.is_empty() {
            buf.set_stringn(inner.x, y + 2, &self.note, inner.width as usize, t.text());
        }
        let help = if self.editing.is_some() {
            "Type the address, Enter to save, Esc to cancel."
        } else {
            "Left/Right to change, Enter on an action. Saved automatically."
        };
        buf.set_line(
            inner.x,
            inner.bottom().saturating_sub(1),
            &Line::styled(help, t.dim()),
            inner.width,
        );
    }
}
