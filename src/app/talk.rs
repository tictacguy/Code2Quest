//! Dialogue: NPC conversations, scenes, signs and plain messages, with a typewriter box,
//! portraits and choices. Actions in nodes go through `GameState::apply_all`; whatever they
//! ask for (a battle, a shop) opens on top and the conversation waits for it.

use super::kit::big_text;
use super::{App, Flow};
use crate::content::{Choice, Node};
use crate::input::Act;
use crate::render::Canvas;
use crate::ui;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq)]
pub struct Speaker {
    pub name: String,
    pub sprite: Option<String>,
    pub recolor: Vec<(char, char)>,
}

#[derive(Clone, Debug)]
enum Src {
    Npc(String),
    Scene(String),
    Plain,
}

#[derive(Clone, Debug)]
enum Beat {
    Line(Option<Speaker>, String),
    Actions(Vec<String>),
    Choices(Vec<Choice>),
    Go(String),
    /// Wait a little for the model; show its answer, or the written fallback instead.
    Ai(AiBeat),
}

#[derive(Clone, Debug)]
struct AiBeat {
    ticket: crate::ai::Ticket,
    /// Who says the answer (a single line), or `None` for banter, whose lines name speakers.
    speaker: Option<Speaker>,
    /// The two companions of a banter, by id.
    pair: Vec<String>,
    fallback: Vec<Beat>,
    frames: u32,
}

pub struct Talk {
    src: Src,
    beats: VecDeque<Beat>,
    line: Option<(Option<Speaker>, String)>,
    shown: usize,
    choices: Vec<Choice>,
    cursor: usize,
    /// Waiting for a screen opened by an action to close.
    resume: bool,
    /// Waiting for the model.
    waiting: Option<AiBeat>,
}

impl Talk {
    fn empty(src: Src) -> Talk {
        Talk {
            src,
            beats: VecDeque::new(),
            line: None,
            shown: 0,
            choices: Vec::new(),
            cursor: 0,
            resume: false,
            waiting: None,
        }
    }

    /// Narrator lines (messages, signs).
    pub fn lines(lines: Vec<String>) -> Talk {
        let mut t = Talk::empty(Src::Plain);
        t.beats = lines.into_iter().map(|l| Beat::Line(None, l)).collect();
        t.next_line();
        t
    }

    /// Talk to an NPC: the first entry whose conditions hold.
    pub fn npc(app: &mut App, npc: &str) -> Option<Talk> {
        let content = &app.ctx.content;
        let s = app.session.as_ref()?;
        let def = content.npcs.get(npc)?;
        let entry = def.talk.iter().find(|e| s.g.check_all(&e.when, content))?;
        let node = entry.node.clone();
        // Small talk is where people bring up what they remember about you.
        let chatter = entry.when.is_empty();
        let mut t = Talk::empty(Src::Npc(npc.to_string()));
        let mut remark = None;
        if let Some(s) = app.session.as_mut() {
            s.g.note("talk", npc, content);
            s.g.emit(crate::events::EventKind::NpcTalked(npc.to_string()));
            if chatter {
                remark = s.g.world.remark(npc, content);
            }
        }
        t.enter(app, &node);
        if chatter && app.ai.cfg.tasks.npc_dialogue {
            t.ask_line(app, npc);
        }
        if let Some(line) = remark {
            let speaker = t.speaker(app, None);
            t.beats.push_front(Beat::Line(speaker, line));
        }
        t.advance(app);
        Some(t)
    }

    /// Ask the model for one more line of small talk, to follow the written ones. The written
    /// lines are read meanwhile; if the answer is late or wrong, the talk simply ends.
    fn ask_line(&mut self, app: &mut App, npc: &str) {
        let said: Vec<String> = self
            .beats
            .iter()
            .filter_map(|b| match b {
                Beat::Line(_, l) => Some(l.clone()),
                _ => None,
            })
            .collect();
        let Some(s) = app.session.as_ref() else {
            return;
        };
        let place = s.field.name.clone();
        let Some(prompt) = crate::ai::tasks::npc_line(&s.g, &app.ctx.content, npc, &place, &said)
        else {
            return;
        };
        let Some(ticket) = app.ai.ask(
            app.ctx.store.as_ref(),
            "line",
            crate::ai::orchestrator::PRIORITY_PLAYER,
            prompt,
            crate::ai::tasks::valid_line,
            super::ai::Purpose::Talk,
        ) else {
            return;
        };
        let at = self
            .beats
            .iter()
            .rposition(|b| matches!(b, Beat::Line(..)))
            .map(|i| i + 1)
            .unwrap_or(0);
        let speaker = self.speaker(app, None);
        let frames = app.ai.cfg.dialogue_wait_seconds as u32 * super::FPS as u32;
        self.beats.insert(
            at,
            Beat::Ai(AiBeat {
                ticket,
                speaker,
                pair: Vec::new(),
                fallback: Vec::new(),
                frames,
            }),
        );
    }

    /// Two companions talking at the inn after the given line: the model's exchange if it
    /// comes in time, written banter otherwise.
    pub fn banter(app: &mut App, first: Vec<String>, a: &str, b: &str) -> Talk {
        let mut t = Talk::empty(Src::Plain);
        t.beats = first.into_iter().map(|l| Beat::Line(None, l)).collect();
        let (Some(sa), Some(sb)) = (t.speaker(app, Some(a)), t.speaker(app, Some(b))) else {
            t.next_line();
            return t;
        };
        let day = app.session.as_ref().map(|s| s.g.time.day()).unwrap_or(1);
        let fallback: Vec<Beat> = crate::ai::tasks::fallback_banter(&sa.name, &sb.name, day)
            .into_iter()
            .map(|(who, text)| {
                let sp = if who == sa.name { &sa } else { &sb };
                Beat::Line(Some(sp.clone()), text)
            })
            .collect();
        let prompt = app
            .session
            .as_ref()
            .and_then(|s| crate::ai::tasks::banter(&s.g, &app.ctx.content, a, b));
        let ticket = match prompt {
            Some(p) if app.ai.cfg.tasks.party_interactions => app.ai.ask(
                app.ctx.store.as_ref(),
                "banter",
                crate::ai::orchestrator::PRIORITY_COMPANION,
                p,
                crate::ai::tasks::valid_banter,
                super::ai::Purpose::Talk,
            ),
            _ => None,
        };
        match ticket {
            Some(ticket) => t.beats.push_back(Beat::Ai(AiBeat {
                ticket,
                speaker: None,
                pair: vec![a.to_string(), b.to_string()],
                fallback,
                frames: app.ai.cfg.dialogue_wait_seconds as u32 * super::FPS as u32,
            })),
            None => t.beats.extend(fallback),
        }
        t.advance(app);
        t
    }

    /// The model's answer as beats: one line, or banter lines "Name: text".
    fn answer_beats(&self, app: &App, w: &AiBeat, text: &str) -> Vec<Beat> {
        if w.pair.is_empty() {
            return vec![Beat::Line(w.speaker.clone(), text.to_string())];
        }
        let speakers: Vec<Speaker> = w
            .pair
            .iter()
            .filter_map(|id| self.speaker(app, Some(id)))
            .collect();
        text.lines()
            .filter_map(|l| {
                let (who, said) = l.split_once(": ")?;
                // Only the two companions may speak; anything else is dropped.
                let sp = speakers.iter().find(|s| s.name == who)?;
                Some(Beat::Line(Some(sp.clone()), said.to_string()))
            })
            .collect()
    }

    /// Stop waiting: the answer's beats, or the fallback.
    fn resolve_wait(&mut self, app: &mut App, answer: Option<String>) {
        let Some(w) = self.waiting.take() else {
            return;
        };
        let mut beats = answer
            .map(|a| self.answer_beats(app, &w, &a))
            .unwrap_or_default();
        if beats.is_empty() {
            app.ai.forget(w.ticket);
            beats = w.fallback.clone();
        }
        for b in beats.into_iter().rev() {
            self.beats.push_front(b);
        }
        self.advance(app);
    }

    pub fn scene(app: &mut App, id: &str) -> Talk {
        let mut t = Talk::empty(Src::Scene(id.to_string()));
        let start = app.ctx.content.scenes.get(id).map(|s| s.start.clone());
        if let Some(start) = start {
            t.enter(app, &start);
        }
        t.advance(app);
        t
    }

    fn node<'a>(&self, app: &'a App, id: &str) -> Option<&'a Node> {
        let c = &app.ctx.content;
        match &self.src {
            Src::Npc(n) => c.npcs.get(n)?.nodes.get(id),
            Src::Scene(s) => c.scenes.get(s)?.nodes.get(id),
            Src::Plain => None,
        }
    }

    fn speaker(&self, app: &App, who: Option<&str>) -> Option<Speaker> {
        let c = &app.ctx.content;
        let id = match (who, &self.src) {
            (None, Src::Npc(n)) => n.as_str(),
            (None, _) | (Some(""), _) => return None,
            (Some(id), _) => id,
        };
        if id == "hero" {
            let h = app.session.as_ref()?.g.hero();
            return Some(Speaker {
                name: h.name.clone(),
                sprite: Some(h.sprite.clone()),
                recolor: h.recolor.clone(),
            });
        }
        if let Some(n) = c.npcs.get(id) {
            return Some(Speaker {
                name: n.name.clone(),
                sprite: Some(n.sprite.clone()),
                recolor: n.recolor.clone(),
            });
        }
        if let Some(m) = c.companions.get(id) {
            return Some(Speaker {
                name: m.name.clone(),
                sprite: Some(m.sprite.clone()),
                recolor: Vec::new(),
            });
        }
        Some(Speaker {
            name: id.to_string(),
            sprite: None,
            recolor: Vec::new(),
        })
    }

    /// Queue a node's beats in front of what is left.
    fn enter(&mut self, app: &mut App, id: &str) {
        let Some(node) = self.node(app, id).cloned() else {
            tracing::error!("dialogue node {id} not found");
            return;
        };
        let speaker = self.speaker(app, node.speaker.as_deref());
        let (hero, gold) = app
            .session
            .as_ref()
            .map(|s| (s.g.hero().name.clone(), s.g.gold))
            .unwrap_or_default();
        let variant = if node.say.is_empty() {
            Vec::new()
        } else {
            let i = app
                .session
                .as_mut()
                .map(|s| s.ui_rng.below(node.say.len() as u32) as usize)
                .unwrap_or(0);
            node.say[i].clone()
        };
        let mut beats: Vec<Beat> = variant
            .iter()
            .map(|l| Beat::Line(speaker.clone(), ui::fill(l, &hero, gold)))
            .collect();
        if !node.actions.is_empty() {
            beats.push(Beat::Actions(node.actions.clone()));
        }
        if !node.choices.is_empty() {
            beats.push(Beat::Choices(node.choices.clone()));
        } else if let Some(go) = &node.go {
            beats.push(Beat::Go(go.clone()));
        }
        for b in beats.into_iter().rev() {
            self.beats.push_front(b);
        }
    }

    fn next_line(&mut self) -> bool {
        if let Some(Beat::Line(..)) = self.beats.front()
            && let Some(Beat::Line(s, l)) = self.beats.pop_front()
        {
            self.show(s, &l);
            return true;
        }
        false
    }

    /// Show a line in short steps: its first page now, the others next, each on Enter.
    fn show(&mut self, speaker: Option<Speaker>, line: &str) {
        let mut pages = pages(line).into_iter();
        let first = pages.next().unwrap_or_default();
        for p in pages.rev() {
            self.beats.push_front(Beat::Line(speaker.clone(), p));
        }
        self.line = Some((speaker, first));
        self.shown = 0;
    }

    /// Run beats until a line or choice needs the player, or the talk ends.
    fn advance(&mut self, app: &mut App) {
        self.line = None;
        while let Some(beat) = self.beats.pop_front() {
            match beat {
                Beat::Line(s, l) => {
                    self.show(s, &l);
                    return;
                }
                Beat::Actions(actions) => {
                    let content = &app.ctx.content;
                    let Some(s) = app.session.as_mut() else {
                        continue;
                    };
                    let reqs = s.g.apply_all(&actions, content);
                    s.g.update_quests(content);
                    s.field.refresh(&s.g, content);
                    let msgs = s.take_messages();
                    for m in msgs.into_iter().rev() {
                        self.beats.push_front(Beat::Line(None, m));
                    }
                    if app.run_requests(reqs) {
                        self.resume = true;
                        return;
                    }
                }
                Beat::Choices(list) => {
                    let content = &app.ctx.content;
                    let open: Vec<Choice> = match app.session.as_ref() {
                        Some(s) => list
                            .into_iter()
                            .filter(|c| s.g.check_all(&c.when, content))
                            .collect(),
                        None => list,
                    };
                    if !open.is_empty() {
                        self.choices = open;
                        self.cursor = 0;
                        return;
                    }
                }
                Beat::Go(id) => self.enter(app, &id),
                Beat::Ai(w) => {
                    if let Some(r) = app.ai.take(w.ticket) {
                        // Already there (a cached answer): no waiting at all.
                        self.waiting = Some(w);
                        self.resolve_wait(app, r.ok());
                        return;
                    }
                    self.line = Some((w.speaker.clone(), "...".into()));
                    self.shown = 3;
                    self.waiting = Some(w);
                    return;
                }
            }
        }
    }

    /// The step on screen, its lines joined with spaces.
    pub fn page(&self) -> String {
        self.line
            .as_ref()
            .map(|(_, l)| l.replace('\n', " "))
            .unwrap_or_default()
    }

    /// Waiting for the model's answer.
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    fn finished(&self) -> bool {
        self.line.is_none()
            && self.choices.is_empty()
            && self.beats.is_empty()
            && !self.resume
            && self.waiting.is_none()
    }

    fn line_len(&self) -> usize {
        self.line
            .as_ref()
            .map(|(_, l)| l.chars().count())
            .unwrap_or(0)
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        if !self.choices.is_empty() && self.shown >= self.line_len() {
            match act {
                Some(Act::Up) => {
                    self.cursor = (self.cursor + self.choices.len() - 1) % self.choices.len()
                }
                Some(Act::Down) => self.cursor = (self.cursor + 1) % self.choices.len(),
                Some(Act::Confirm) => {
                    let c = self.choices[self.cursor].clone();
                    self.choices.clear();
                    if let Some(go) = &c.go {
                        self.beats.push_front(Beat::Go(go.clone()));
                    }
                    if !c.actions.is_empty() {
                        self.beats.push_front(Beat::Actions(c.actions.clone()));
                    }
                    self.advance(app);
                }
                _ => {}
            }
        } else if act == Some(Act::Confirm) {
            if self.waiting.is_some() {
                // Nobody has to wait for the model.
                self.resolve_wait(app, None);
            } else if self.shown < self.line_len() {
                self.shown = self.line_len();
            } else if self.choices.is_empty() {
                self.advance(app);
            }
        }
        if self.finished() {
            Flow::Close
        } else {
            Flow::Stay
        }
    }

    pub fn tick(&mut self, app: &mut App) -> Flow {
        if self.resume {
            self.resume = false;
            self.advance(app);
        }
        if let Some(w) = self.waiting.as_mut() {
            let ticket = w.ticket;
            w.frames = w.frames.saturating_sub(1);
            let late = w.frames == 0;
            match app.ai.take(ticket) {
                Some(r) => self.resolve_wait(app, r.ok()),
                None if late => self.resolve_wait(app, None),
                None => {
                    // A quiet "thinking" pulse while waiting.
                    if let Some((_, l)) = self.line.as_mut() {
                        *l = ".".repeat(1 + (app.frame / 10 % 3) as usize);
                        self.shown = l.len();
                    }
                    return Flow::Stay;
                }
            }
        }
        self.shown = (self.shown + app.ctx.settings.chars_per_frame()).min(self.line_len());
        if self.finished() {
            Flow::Close
        } else {
            Flow::Stay
        }
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let tall = area.height >= 30;
        let h = if tall { 10 } else { 7 }.min(area.height);
        let w = area.width.min(96);
        let rect = Rect::new(
            area.x + (area.width - w) / 2,
            area.bottom().saturating_sub(h),
            w,
            h,
        );
        let speaker = self.line.as_ref().and_then(|(s, _)| s.clone());
        let title = speaker.as_ref().map(|s| s.name.as_str()).unwrap_or("");
        let inner = t.frame(buf, rect, title);
        let mut text_area = inner;
        if let Some(sp) = &speaker
            && let Some(sprite) = &sp.sprite
        {
            let pw = if tall { 16 } else { 8 };
            if inner.width > pw + 20 {
                let portrait =
                    super::view::portrait_canvas(&app.ctx.art, sprite, &sp.recolor, ui::PANEL);
                let prect = Rect::new(inner.x + 1, inner.y, pw, inner.height.min(pw / 2));
                app.surface.paint_fit(buf, prect, &portrait);
                text_area = Rect::new(
                    inner.x + pw + 3,
                    inner.y,
                    inner.width - pw - 3,
                    inner.height,
                );
            }
        }
        if let Some((_, line)) = &self.line {
            let shown: String = line.chars().take(self.shown).collect();
            let more = self.shown >= self.line_len()
                && self.choices.is_empty()
                && (app.frame / 12).is_multiple_of(2);
            let big = (2 * PAGE_CHARS + 2) as u16;
            if text_area.width >= big && text_area.height > 2 * PAGE_LINES as u16 {
                // Twice the size of the interface text, in the box's own colours, a cell in from its edge.
                let (cw, ch) = (
                    i32::from(text_area.width) * CW,
                    i32::from(text_area.height) * CH,
                );
                let mut c = Canvas::new(cw as usize, ch as usize, ui::PANEL);
                for (k, l) in shown.split('\n').enumerate() {
                    big_text(&mut c, CW, 2 + k as i32 * 2 * CH, l, ui::TEXT, 2);
                }
                if more {
                    // As large as the words: two cells wide, a cell in from the corner.
                    let (x, y) = (cw - 3 * CW, ch - CH - CH / 2);
                    for r in 0..CW {
                        c.fill_rect(x + r, y + r, 2 * (CW - r), 1, ui::LEMON);
                    }
                }
                app.surface.paint_fine(buf, text_area, &c);
            } else {
                let mut p: Vec<Line> = shown
                    .split('\n')
                    .map(|l| Line::styled(l.to_string(), t.text()))
                    .collect();
                if more {
                    p.push(Line::styled("▾", t.accent()).right_aligned());
                }
                Paragraph::new(p)
                    .wrap(Wrap { trim: true })
                    .render(text_area, buf);
            }
        }
        if !self.choices.is_empty() && self.shown >= self.line_len() {
            let cw = self
                .choices
                .iter()
                .map(|c| c.text.chars().count())
                .max()
                .unwrap_or(4) as u16
                + 6;
            let ch = self.choices.len() as u16 + 2;
            let crect = Rect::new(
                rect.right().saturating_sub(cw + 1).max(area.x),
                rect.y.saturating_sub(ch),
                cw.min(area.width),
                ch,
            );
            let ci = t.frame(buf, crect, "");
            let rows: Vec<Line> = self
                .choices
                .iter()
                .enumerate()
                .map(|(i, c)| t.row(c.text.clone(), i == self.cursor, true))
                .collect();
            Paragraph::new(rows).render(ci, buf);
        }
        let _ = Span::raw("");
    }
}

/// Characters on a line of dialogue, and lines in one step: short enough to read at a glance.
pub const PAGE_CHARS: usize = 36;
pub const PAGE_LINES: usize = 3;
const CW: i32 = crate::render::png::CW as i32;
const CH: i32 = crate::render::png::CH as i32;

/// A line of dialogue in steps of at most `PAGE_LINES` lines of `PAGE_CHARS`, broken between
/// words (a word longer than a line is cut). Lines are joined with `\n`.
pub fn pages(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let mut word = word.to_string();
            while word.chars().count() > PAGE_CHARS {
                if !cur.is_empty() {
                    lines.push(std::mem::take(&mut cur));
                }
                let head: String = word.chars().take(PAGE_CHARS).collect();
                word = word.chars().skip(PAGE_CHARS).collect();
                lines.push(head);
            }
            let len = cur.chars().count();
            if len > 0 && len + 1 + word.chars().count() > PAGE_CHARS {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(&word);
        }
        if !cur.is_empty() || lines.is_empty() {
            lines.push(cur);
        }
    }
    lines.chunks(PAGE_LINES).map(|c| c.join("\n")).collect()
}
