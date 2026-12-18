//! Dialogue: NPC conversations, scenes, signs and plain messages, with a typewriter box,
//! portraits and choices. Actions in nodes go through `GameState::apply_all`; whatever they
//! ask for (a battle, a shop) opens on top and the conversation waits for it.

use super::{App, Flow};
use crate::content::{Choice, Node};
use crate::input::Act;
use crate::render::Canvas;
use crate::render::term::paint;
use crate::ui::{self, INK};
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
        if let Some(line) = remark {
            let speaker = t.speaker(app, None);
            t.beats.push_front(Beat::Line(speaker, line));
        }
        t.advance(app);
        Some(t)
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
            self.line = Some((s, l));
            self.shown = 0;
            return true;
        }
        false
    }

    /// Run beats until a line or choice needs the player, or the talk ends.
    fn advance(&mut self, app: &mut App) {
        self.line = None;
        while let Some(beat) = self.beats.pop_front() {
            match beat {
                Beat::Line(s, l) => {
                    self.line = Some((s, l));
                    self.shown = 0;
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
            }
        }
    }

    fn finished(&self) -> bool {
        self.line.is_none() && self.choices.is_empty() && self.beats.is_empty() && !self.resume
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
        } else if matches!(act, Some(Act::Confirm | Act::Cancel)) {
            if self.shown < self.line_len() {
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
            && let (Some(sprite), true) = (&sp.sprite, app.ctx.caps.pixels())
        {
            let pw = if tall { 16 } else { 8 };
            if inner.width > pw + 20 {
                let portrait = portrait(app, sprite, &sp.recolor, !tall);
                let prect = Rect::new(inner.x + 1, inner.y, pw, inner.height.min(pw / 2));
                paint(buf, prect, &portrait, app.ctx.caps.color);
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
            let mut p = vec![Line::styled(shown, t.text())];
            if self.shown >= self.line_len()
                && self.choices.is_empty()
                && (app.frame / 12).is_multiple_of(2)
            {
                p.push(Line::styled(if t.ascii { "v" } else { "▾" }, t.accent()).right_aligned());
            }
            Paragraph::new(p)
                .wrap(Wrap { trim: true })
                .render(text_area, buf);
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

/// The speaker's face: the top of their front-facing frame on a dark panel.
fn portrait(app: &App, sprite: &str, recolor: &[(char, char)], small: bool) -> Canvas {
    let art = &app.ctx.art;
    let mut c = Canvas::new(16, 16, ui::PANEL);
    if let Some(sp) = art.sprite(sprite) {
        let map = super::view::recolor_map(art, recolor);
        let opts = crate::render::DrawOpts {
            recolor: Some(&map),
            ..Default::default()
        };
        c.draw(&art.palette, sp, "down_0", 0, 0, opts);
    }
    let _ = INK;
    if small { c.half() } else { c }
}
