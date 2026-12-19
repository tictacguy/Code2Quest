//! AI Configuration: switch the optional model on or off, choose a provider and a model, set
//! the endpoint and limits, test the connection and see whether the game is using the model or
//! its written text. Every change is saved to `ai.toml` in the game folder at once.
//!
//! Choosing a provider off this computer asks for the player's OK first, and the OK is
//! forgotten as soon as the provider or its address changes. Keys are never typed here: the
//! screen only says whether the environment variable is set.

use super::{App, Flow};
use crate::ai::config::{PROVIDERS, host_of};
use crate::ai::{AiConfig, Mode as AiMode};
use crate::input::Act;
use crate::key::{KeyCode, KeyEvent};
use crate::lang::{tr, trf};
use crate::ui;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Widget, Wrap};

#[derive(Clone, Copy, PartialEq)]
enum Row {
    Enabled,
    Provider,
    Model,
    Endpoint,
    Key,
    Format,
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

/// The rows for a provider: the key row only where a key is used, the answer format only for
/// OpenAI-compatible servers.
fn rows(cfg: &AiConfig) -> Vec<Row> {
    let mut r = vec![Row::Enabled, Row::Provider, Row::Model, Row::Endpoint];
    if cfg.key_env().is_some() {
        r.push(Row::Key);
    }
    if cfg.provider == "openai" {
        r.push(Row::Format);
    }
    r.extend([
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
    ]);
    r
}

const TOKENS: [u32; 5] = [60, 100, 150, 200, 300];
const CREATIVITY: [(f32, &str); 4] = [
    (0.3, "steady"),
    (0.5, "measured"),
    (0.7, "lively"),
    (0.9, "playful"),
];
/// A creativity setting as the player reads it.
fn creativity_name(id: &str) -> &'static str {
    match id {
        "steady" => tr("steady"),
        "measured" => tr("measured"),
        "playful" => tr("playful"),
        _ => tr("lively"),
    }
}
const WAITS: [u64; 4] = [2, 4, 6, 10];
/// (json_mode, stream) for the OpenAI-compatible answer format.
const FORMATS: [(bool, bool); 4] = [(true, false), (true, true), (false, false), (false, true)];

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Model,
    Endpoint,
}

pub struct AiSettings {
    cursor: usize,
    pub full_screen: bool,
    /// Editing a text field: which one and the text so far.
    editing: Option<(Field, String)>,
    /// Showing the cloud warning and waiting for the player's answer.
    asking: bool,
    note: String,
}

fn step<T: PartialEq + Copy>(list: &[T], now: T, d: i32) -> T {
    let i = list.iter().position(|x| *x == now).unwrap_or(0) as i32;
    list[(i + d).rem_euclid(list.len() as i32) as usize]
}

fn provider_name(p: &str) -> &'static str {
    match p {
        "openai" => tr("OpenAI-compatible"),
        _ => tr("Ollama (local)"),
    }
}

impl AiSettings {
    pub fn new(full_screen: bool) -> AiSettings {
        AiSettings {
            cursor: 0,
            full_screen,
            editing: None,
            asking: false,
            note: String::new(),
        }
    }

    /// Save and restart. The OK for cloud use only holds for the provider and address it was
    /// given for; a provider that needs it again stays off and the warning is shown.
    fn apply(&mut self, app: &mut App, mut cfg: AiConfig) {
        let old = &app.ai.cfg;
        if cfg.provider != old.provider || cfg.endpoint() != old.endpoint() || !cfg.leaves_machine()
        {
            cfg.cloud_consent = false;
        }
        self.asking = cfg.needs_consent();
        let dir = app.ctx.dir.clone();
        app.ai.reconfigure(cfg, dir.as_deref());
    }

    fn edit_text(&mut self, app: &mut App, key: &KeyEvent) {
        let Some((field, text)) = self.editing.as_mut() else {
            return;
        };
        match key.code {
            KeyCode::Char(c) if !c.is_control() && text.len() < 160 => text.push(c),
            KeyCode::Backspace => {
                text.pop();
            }
            KeyCode::Esc => self.editing = None,
            KeyCode::Enter => {
                let field = *field;
                let value = text.trim().to_string();
                self.editing = None;
                let mut cfg = app.ai.cfg.clone();
                match (field, cfg.provider.as_str()) {
                    (Field::Model, _) if value.is_empty() => {
                        self.note = tr("A model name can't be empty.").into();
                        return;
                    }
                    (Field::Model, "openai") => cfg.openai.model = value,
                    (Field::Model, _) => cfg.model = value,
                    (Field::Endpoint, provider) => {
                        if !(value.starts_with("http://") || value.starts_with("https://")) {
                            self.note = tr("An endpoint starts with http:// or https://").into();
                            return;
                        }
                        if provider == "openai" {
                            cfg.openai.base_url = value;
                        } else {
                            cfg.base_url = value;
                        }
                    }
                }
                self.note = tr("Saved; checking...").into();
                self.apply(app, cfg);
            }
            _ => {}
        }
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        if self.asking {
            match act {
                Some(Act::Confirm) => {
                    let mut cfg = app.ai.cfg.clone();
                    cfg.cloud_consent = true;
                    self.asking = false;
                    let dir = app.ctx.dir.clone();
                    app.ai.reconfigure(cfg, dir.as_deref());
                    self.note = tr("Cloud AI on; checking...").into();
                }
                Some(Act::Cancel | Act::Menu) => {
                    self.asking = false;
                    self.note = tr("Cloud AI stays off; the game uses its written text.").into();
                }
                _ => {}
            }
            return Flow::Stay;
        }
        if self.editing.is_some() {
            self.edit_text(app, key);
            return Flow::Stay;
        }
        let rows = rows(&app.ai.cfg);
        let n = rows.len();
        self.cursor = self.cursor.min(n - 1);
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
        match rows[self.cursor] {
            Row::Enabled => cfg.enabled = !cfg.enabled,
            Row::Provider => {
                cfg.provider = step(&PROVIDERS, cfg.provider.as_str(), d).to_string();
            }
            Row::Model => {
                let mut models = app.ai.orch.models();
                if act == Some(Act::Confirm) || models.is_empty() {
                    self.editing = Some((Field::Model, cfg.model_name().to_string()));
                    return Flow::Stay;
                }
                models.sort();
                let next = match models.iter().position(|m| m == cfg.model_name()) {
                    Some(i) => (i as i32 + d).rem_euclid(models.len() as i32) as usize,
                    None => 0,
                };
                let m = models[next].clone();
                match cfg.provider.as_str() {
                    "openai" => cfg.openai.model = m,
                    _ => cfg.model = m,
                }
            }
            Row::Endpoint => {
                if act == Some(Act::Confirm) {
                    self.editing = Some((Field::Endpoint, cfg.endpoint()));
                }
                return Flow::Stay;
            }
            Row::Key => {
                if act == Some(Act::Confirm) {
                    self.note = trf(
                        "Keys are read from {var} when the game starts; they are never saved.",
                        &[("var", cfg.key_env().unwrap_or_default())],
                    );
                }
                return Flow::Stay;
            }
            Row::Format => {
                let now = (cfg.openai.json_mode, cfg.openai.stream);
                (cfg.openai.json_mode, cfg.openai.stream) = step(&FORMATS, now, d);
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
                    if cfg.needs_consent() {
                        self.asking = true;
                    } else {
                        app.ai.orch.check();
                        self.note = tr("Checking the connection...").into();
                    }
                }
                return Flow::Stay;
            }
            Row::Defaults => {
                if act == Some(Act::Confirm) {
                    cfg = toml::from_str(crate::ai::config::DEFAULTS).unwrap_or_default();
                    self.note = tr("Defaults restored.").into();
                } else {
                    return Flow::Stay;
                }
            }
        }
        self.apply(app, cfg);
        Flow::Stay
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let cfg = &app.ai.cfg;
        if self.full_screen {
            buf.set_style(area, t.base());
        }
        let rows = rows(cfg);
        let rect = ui::centered(area, 66, rows.len() as u16 + 8);
        let inner = t.frame(buf, rect, tr("AI Configuration"));
        let on = |b: bool| if b { tr("on") } else { tr("off") }.to_string();
        let creativity = CREATIVITY
            .iter()
            .min_by(|a, b| {
                (a.0 - cfg.temperature)
                    .abs()
                    .total_cmp(&(b.0 - cfg.temperature).abs())
            })
            .map(|c| creativity_name(c.1))
            .unwrap_or(tr("lively"));
        let editing = |f: Field| match &self.editing {
            Some((field, text)) if *field == f => Some(format!("{text}_")),
            _ => None,
        };
        let items: Vec<(&str, String)> = rows
            .iter()
            .map(|row| match row {
                Row::Enabled => (tr("AI"), on(cfg.enabled)),
                Row::Provider => (tr("Provider"), provider_name(&cfg.provider).into()),
                Row::Model => (
                    tr("Model"),
                    editing(Field::Model).unwrap_or_else(|| match cfg.model_name() {
                        "" => tr("(none yet: Enter to type one)").into(),
                        m => m.into(),
                    }),
                ),
                Row::Endpoint => (
                    tr("Endpoint"),
                    editing(Field::Endpoint).unwrap_or_else(|| cfg.endpoint()),
                ),
                Row::Key => {
                    let var = cfg.key_env().unwrap_or_default();
                    let state = if cfg.has_key() {
                        tr("present")
                    } else {
                        tr("missing (fine for local servers)")
                    };
                    (
                        tr("API key"),
                        trf("{state}, from {var}", &[("state", state), ("var", var)]),
                    )
                }
                Row::Format => (
                    tr("Answer format"),
                    format!(
                        "{}, {}",
                        if cfg.openai.json_mode {
                            tr("JSON mode")
                        } else {
                            tr("plain text")
                        },
                        if cfg.openai.stream {
                            tr("streamed")
                        } else {
                            tr("all at once")
                        }
                    ),
                ),
                Row::Tokens => (
                    tr("Longest answer"),
                    trf("{n} tokens", &[("n", &cfg.max_output_tokens.to_string())]),
                ),
                Row::Creativity => (tr("Creativity"), creativity.into()),
                Row::Wait => (
                    tr("Wait for lines"),
                    format!("{} s", cfg.dialogue_wait_seconds),
                ),
                Row::Dialogue => (tr("Small talk"), on(cfg.tasks.npc_dialogue)),
                Row::Reactions => (tr("Reactions"), on(cfg.tasks.npc_reaction)),
                Row::Memories => (tr("Memory summaries"), on(cfg.tasks.memory_consolidation)),
                Row::Tales => (tr("Chronicle tales"), on(cfg.tasks.event_narration)),
                Row::Banter => (tr("Companion banter"), on(cfg.tasks.party_interactions)),
                Row::Test => (tr("Test connection"), String::new()),
                Row::Defaults => (tr("Restore defaults"), String::new()),
            })
            .collect();
        // Values line up after the longest label in the language of the moment.
        let w = items
            .iter()
            .map(|(l, _)| l.chars().count() + 2)
            .max()
            .unwrap_or(0)
            .max(18);
        for (k, (label, value)) in items.into_iter().enumerate() {
            let mut line = t.row(format!("{label:<w$}"), k == self.cursor, true);
            if !value.is_empty() {
                line.spans.push(Span::styled(value, t.accent()));
            }
            buf.set_line(inner.x, inner.y + k as u16, &line, inner.width);
        }
        let y = inner.y + rows.len() as u16 + 1;
        let (status, style) = match app.ai.orch.mode() {
            AiMode::Offline => (
                tr("Off: the game uses its written text.").to_string(),
                t.dim(),
            ),
            AiMode::Checking => (tr("Checking the model...").to_string(), t.dim()),
            AiMode::Ready { label } if cfg.leaves_machine() => (
                trf("Cloud AI: {label} is answering.", &[("label", &label)]),
                t.good(),
            ),
            AiMode::Ready { label } => (
                trf("AI mode: {label} is answering.", &[("label", &label)]),
                t.good(),
            ),
            AiMode::Fallback(why) => (
                trf("Fallback mode (written text): {why}", &[("why", &why)]),
                t.bad(),
            ),
        };
        buf.set_stringn(inner.x, y, status, inner.width as usize, style);
        let st = &app.ai.orch.stats;
        let stats = trf(
            "Requests {requests}  answered {answered}  cached {cached}  failed {failed}",
            &[
                ("requests", &st.requests.to_string()),
                ("answered", &st.completed.to_string()),
                ("cached", &st.cache_hits.to_string()),
                ("failed", &st.failed.to_string()),
            ],
        );
        buf.set_stringn(inner.x, y + 1, stats, inner.width as usize, t.dim());
        if !self.note.is_empty() {
            buf.set_stringn(inner.x, y + 2, &self.note, inner.width as usize, t.text());
        }
        let help = if self.editing.is_some() {
            tr("Type, Enter to save, Esc to cancel.")
        } else {
            tr("Left/Right to change, Enter to type or run. Saved automatically.")
        };
        buf.set_line(
            inner.x,
            inner.bottom().saturating_sub(1),
            &Line::styled(help, t.dim()),
            inner.width,
        );
        if self.asking {
            self.draw_warning(app, buf, area);
        }
    }

    /// The warning shown before a provider off this computer may be used.
    fn draw_warning(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let cfg = &app.ai.cfg;
        let endpoint = cfg.endpoint();
        let host = host_of(&endpoint);
        let rect = ui::centered(area, 60, 15);
        Clear.render(rect, buf);
        buf.set_style(rect, t.base());
        let inner = t.frame(buf, rect, tr("Cloud AI"));
        let lines = vec![
            Line::styled(
                trf(
                    "{provider} at {host}",
                    &[("provider", provider_name(&cfg.provider)), ("host", host)],
                ),
                t.gold(),
            ),
            Line::default(),
            Line::styled(
                tr(
                    "To write a line, the game sends this server the context of the conversation: who is speaking, what they remember, recent events and your choices. That text leaves this computer, and the provider's own terms and prices apply. Save files are never sent, and the key only goes to this server.",
                ),
                t.text(),
            ),
            Line::default(),
            Line::styled(
                tr("Local Ollama keeps everything on this computer."),
                t.dim(),
            ),
            Line::default(),
            Line::styled(tr("Enter: use it   Esc: not now"), t.accent()),
        ];
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(inner, buf);
    }
}
