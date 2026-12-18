//! Title screen, character creation and the load screen.

use super::menu::{SettingsUi, slot_label};
use super::{App, Ctx, Flow, Mode, view};
use crate::content::{Attr, Stats};
use crate::game::{Character, Dir, GameState};
use crate::input::Act;
use crate::key::{KeyCode, KeyEvent};
use crate::render::term::paint;
use crate::render::{Canvas, DrawOpts};
use crate::ui::{self, INK, PANEL};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};

pub struct Title {
    cursor: usize,
    pub age: u64,
    note: String,
}

impl Title {
    pub fn new(ctx: &Ctx) -> Title {
        let note = ctx
            .store_error
            .clone()
            .or_else(|| ctx.store.as_ref().and_then(|s| s.recovered.clone()))
            .unwrap_or_default();
        // With a save, the cursor starts on Continue.
        let has_save = ctx
            .store
            .as_ref()
            .and_then(|s| s.latest().ok().flatten())
            .is_some();
        Title {
            cursor: usize::from(has_save),
            age: 0,
            note,
        }
    }

    /// The main menu as shown: Continue only when a save exists.
    pub fn entries(app: &App) -> Vec<&'static str> {
        let has_save = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.latest().ok().flatten())
            .is_some();
        // The order of the spec's main menu; Continue only when there is something to continue,
        // Load only where games are saved. The online version has no AI yet and no way out of
        // the page but closing it.
        let online = cfg!(target_arch = "wasm32");
        let mut v = vec!["New Game"];
        if has_save {
            v.push("Continue");
        }
        if app.ctx.store.is_some() {
            v.push("Load Game");
        }
        v.push("Settings");
        if !online {
            v.push("AI Configuration");
        }
        v.push("Credits");
        if !online {
            v.push("Exit");
        }
        v
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        let entries = Self::entries(app);
        let n = entries.len();
        match act {
            Some(Act::Up) => self.cursor = (self.cursor + n - 1) % n,
            Some(Act::Down) => self.cursor = (self.cursor + 1) % n,
            Some(Act::Cancel) => self.cursor = n - 1,
            Some(Act::Confirm) => match entries[self.cursor.min(n - 1)] {
                "Continue" => {
                    let latest = app
                        .ctx
                        .store
                        .as_ref()
                        .and_then(|s| s.latest().ok().flatten());
                    if let Some(info) = latest {
                        match load(app, info.slot) {
                            Ok(()) => return Flow::Close,
                            Err(e) => self.note = e,
                        }
                    }
                }
                "New Game" => {
                    return Flow::Swap(Mode::Create(Box::new(Create::new(app))));
                }
                "Load Game" => app.queue.push(Mode::Slots(Slots {
                    cursor: 0,
                    full_screen: true,
                    note: String::new(),
                })),
                "Settings" => app.queue.push(Mode::Settings(SettingsUi::new(true))),
                "AI Configuration" => app
                    .queue
                    .push(Mode::AiSettings(super::aisettings::AiSettings::new(true))),
                "Credits" => app.queue.push(Mode::Card(super::Card::new(
                    super::CardKind::Credits,
                    "Credits",
                    super::title_credits(),
                ))),
                _ => app.quit = true,
            },
            _ => {}
        }
        Flow::Stay
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        buf.set_style(area, t.base());
        let entries = Self::entries(app);
        let menu_h = entries.len() as u16 + 2;
        let art_area = Rect::new(
            area.x,
            area.y,
            area.width,
            area.height.saturating_sub(menu_h + 2),
        );
        if app.ctx.caps.pixels() && art_area.height >= 8 {
            let c = title_canvas(app, art_area, self.age);
            app.surface.paint(buf, art_area, &c, app.ctx.caps.color);
        } else {
            let lines = vec![
                Line::from(""),
                Line::styled("C O D E 2 Q U E S T", t.title()).centered(),
                Line::styled("The Eternal Codex", t.accent()).centered(),
            ];
            Paragraph::new(lines).render(art_area, buf);
        }
        let menu = Rect::new(
            area.x + area.width.saturating_sub(24) / 2,
            art_area.bottom(),
            24.min(area.width),
            menu_h.min(area.height),
        );
        let inner = t.frame(buf, menu, "");
        for (i, e) in entries.iter().enumerate() {
            buf.set_line(
                inner.x,
                inner.y + i as u16,
                &t.row(*e, i == self.cursor.min(entries.len() - 1), true),
                inner.width,
            );
        }
        if !self.note.is_empty() {
            buf.set_stringn(
                area.x + 1,
                area.bottom().saturating_sub(1),
                &self.note,
                area.width as usize - 1,
                t.gold(),
            );
        } else {
            let v = format!("v{}", env!("CARGO_PKG_VERSION"));
            buf.set_string(
                area.right().saturating_sub(v.len() as u16 + 1),
                area.bottom().saturating_sub(1),
                v,
                t.dim(),
            );
        }
    }
}

/// The title art: the night scene with the wordmark over its sky.
fn title_canvas(app: &App, area: Rect, age: u64) -> Canvas {
    let art = &app.ctx.art;
    let (w, h) = app.surface.size(area);
    // Pixel for pixel when there is room for the logo and a good strip of the scene; on small
    // terminals everything is drawn twice as large and halved. The browser always has room:
    // it shows the art at full resolution.
    let scale = if app.surface.images() || (w >= 100 && h >= 44) {
        1
    } else {
        2
    };
    let (cw, ch) = (w * scale, h * scale);
    let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);
    if let Some(def) = &art.title {
        // The layered scene, at the game's 30 frames a second.
        def.draw(art, &mut c, age * 1000 / 30, !app.ctx.settings.effects);
        return if scale == 2 { c.half() } else { c };
    }
    if let Some(scene) = art.sprite("title_scene") {
        let frame = scene.frame_or_first("base");
        let (sw, sh) = (scene.width as i32, scene.height as i32);
        // Centred and cropped at the sides, standing on the bottom; beyond its edges the
        // scene's own border pixels continue, so wide and tall terminals look intentional.
        let sx = (cw - sw) / 2;
        let sy = ch - sh;
        // The edge columns are dithered, so they continue in pairs to keep the checker.
        let edge = |x: i32| {
            if x < 0 {
                x.rem_euclid(2)
            } else if x >= sw {
                sw - 2 + (x - sw).rem_euclid(2)
            } else {
                x
            }
        };
        let px = |x: i32, y: i32| {
            frame.pixels[(y.clamp(0, sh - 1) * sw + edge(x)) as usize]
                .map(|i| art.palette.colors[i as usize])
                .unwrap_or(INK)
        };
        for y in 0..ch {
            for x in 0..cw {
                c.set(x, y, px(x - sx, y - sy));
            }
        }
    }
    // The big logo only when the whole scene fits below it, so it never hides the moon.
    let name = if ch >= 114 { "logo" } else { "logo_small" };
    if let Some(l) = art.sprite(name).or_else(|| art.sprite("logo")) {
        let lx = (cw - l.width as i32) / 2;
        // The logo floats gently.
        let bob = if (age / 30).is_multiple_of(2) { 0 } else { 1 };
        c.draw(&art.palette, l, "base", lx, 2 + bob, DrawOpts::default());
    }
    if scale == 2 { c.half() } else { c }
}

/// Load a slot and start playing it.
pub fn load(app: &mut App, slot: i64) -> Result<(), String> {
    let Some(store) = app.ctx.store.as_ref() else {
        return Err("Saving is not available.".into());
    };
    let saved_at = store
        .list()
        .ok()
        .and_then(|l| l.into_iter().find(|s| s.slot == slot))
        .map(|s| s.saved_at);
    match store.load(slot) {
        Ok(Some(mut g)) => {
            // The world moved on while the game was closed, within the player's limit. The
            // days themselves run in the next world step, like any other night.
            let away = saved_at.map_or(0, |t| crate::persistence::now().saturating_sub(t));
            let days = app.ctx.settings.days_for(away);
            g.time.advance(days * crate::game::time::MINUTES_PER_DAY);
            app.begin(g, None);
            app.toast(match days {
                0 => "Welcome back.".to_string(),
                1 => "Welcome back. A day has passed in the Vale.".to_string(),
                n => format!("Welcome back. {n} days have passed in the Vale."),
            });
            Ok(())
        }
        Ok(None) => Err("That slot is empty.".into()),
        Err(e) => Err(format!("Could not load: {e}")),
    }
}

pub struct Slots {
    cursor: usize,
    pub full_screen: bool,
    note: String,
}

impl Slots {
    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        match act {
            Some(Act::Cancel) => return Flow::Close,
            Some(Act::Up) => self.cursor = (self.cursor + 5) % 6,
            Some(Act::Down) => self.cursor = (self.cursor + 1) % 6,
            Some(Act::Confirm) => match load(app, self.cursor as i64) {
                Ok(()) => return Flow::Close,
                Err(e) => self.note = e,
            },
            _ => {}
        }
        Flow::Stay
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let rect = ui::centered(area, 70, 12);
        let inner = t.frame(buf, rect, "Load Game");
        let infos = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.list().ok())
            .unwrap_or_default();
        for slot in 0..6i64 {
            let label = match infos.iter().find(|i| i.slot == slot) {
                Some(i) => slot_label(i),
                None if slot == 0 => "Auto   (empty)".into(),
                None => format!("Slot {slot}   (empty)"),
            };
            buf.set_line(
                inner.x,
                inner.y + slot as u16,
                &t.row(label, slot as usize == self.cursor, true),
                inner.width,
            );
        }
        buf.set_stringn(
            inner.x,
            inner.y + 8,
            if self.note.is_empty() {
                "Enter: load   Esc: back"
            } else {
                &self.note
            },
            inner.width as usize,
            if self.note.is_empty() {
                t.dim()
            } else {
                t.gold()
            },
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Name,
    Look,
    Class,
    Background,
    Points,
    Confirm,
}

const POINTS: i32 = 4;
const NAME_MAX: usize = 12;

pub struct Create {
    step: Step,
    name: String,
    /// Appearance parts in order, with the chosen option index.
    parts: Vec<(String, usize)>,
    class: usize,
    background: usize,
    extra: Stats,
    cursor: usize,
    pub age: u64,
}

impl Create {
    pub fn new(app: &App) -> Create {
        let mut parts: Vec<(String, usize)> = Vec::new();
        for a in &app.ctx.content.appearances {
            if !parts.iter().any(|(p, _)| *p == a.part) {
                parts.push((a.part.clone(), 0));
            }
        }
        Create {
            step: Step::Name,
            name: "Wren".into(),
            parts,
            class: 0,
            background: 0,
            extra: Stats::default(),
            cursor: 0,
            age: 0,
        }
    }

    fn options<'a>(app: &'a App, part: &str) -> Vec<&'a crate::content::Appearance> {
        app.ctx
            .content
            .appearances
            .iter()
            .filter(|a| a.part == part)
            .collect()
    }

    fn recolor(&self, app: &App) -> Vec<(char, char)> {
        let mut out = Vec::new();
        for (part, i) in &self.parts {
            if let Some(a) = Self::options(app, part).get(*i) {
                out.extend(a.recolor.iter().copied());
            }
        }
        out
    }

    fn spent(&self) -> i32 {
        Attr::ALL.iter().map(|a| self.extra.get(*a)).sum()
    }

    fn base(&self, app: &App) -> Stats {
        let c = &app.ctx.content;
        let class = &c.classes[self.class];
        let bg = c
            .backgrounds
            .get(self.background)
            .map(|b| b.bonus)
            .unwrap_or_default();
        GameState::hero_base(class.base, bg, self.extra)
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        let content = &app.ctx.content;
        if self.step == Step::Name {
            match key.code {
                KeyCode::Char(c)
                    if (c.is_alphanumeric() || c == ' ' || c == '\'' || c == '-')
                        && self.name.chars().count() < NAME_MAX =>
                {
                    if self.age > 0 && self.name == "Wren" && self.cursor == 0 {
                        // First key replaces the suggestion.
                        self.name.clear();
                        self.cursor = 1;
                    }
                    self.name.push(c);
                    return Flow::Stay;
                }
                KeyCode::Backspace => {
                    self.name.pop();
                    self.cursor = 1;
                    return Flow::Stay;
                }
                KeyCode::Enter => {
                    if !self.name.trim().is_empty() {
                        self.name = self.name.trim().to_string();
                        self.step = Step::Look;
                        self.cursor = 0;
                    }
                    return Flow::Stay;
                }
                KeyCode::Esc => return Flow::Swap(Mode::Title(Title::new(&app.ctx))),
                _ => {}
            }
            if act.is_none() {
                return Flow::Stay;
            }
            return Flow::Stay;
        }
        let back = |s: &mut Create| {
            s.step = match s.step {
                Step::Look => Step::Name,
                Step::Class => Step::Look,
                Step::Background => Step::Class,
                Step::Points => Step::Background,
                _ => Step::Points,
            };
            s.cursor = 0;
        };
        match (self.step, act) {
            (_, Some(Act::Cancel)) => back(self),
            (Step::Look, Some(Act::Up)) if !self.parts.is_empty() => {
                self.cursor = (self.cursor + self.parts.len() - 1) % self.parts.len()
            }
            (Step::Look, Some(Act::Down)) if !self.parts.is_empty() => {
                self.cursor = (self.cursor + 1) % self.parts.len()
            }
            (Step::Look, Some(Act::Left | Act::Right)) if !self.parts.is_empty() => {
                let part = self.parts[self.cursor].0.clone();
                let n = Self::options(app, &part).len().max(1);
                let d = if act == Some(Act::Left) { n - 1 } else { 1 };
                self.parts[self.cursor].1 = (self.parts[self.cursor].1 + d) % n;
            }
            (Step::Look, Some(Act::Confirm)) => {
                self.step = Step::Class;
                self.cursor = 0;
            }
            (Step::Class, Some(Act::Up | Act::Left)) => {
                self.class = (self.class + content.classes.len() - 1) % content.classes.len()
            }
            (Step::Class, Some(Act::Down | Act::Right)) => {
                self.class = (self.class + 1) % content.classes.len()
            }
            (Step::Class, Some(Act::Confirm)) => self.step = Step::Background,
            (Step::Background, Some(Act::Up | Act::Left)) if !content.backgrounds.is_empty() => {
                self.background =
                    (self.background + content.backgrounds.len() - 1) % content.backgrounds.len()
            }
            (Step::Background, Some(Act::Down | Act::Right)) if !content.backgrounds.is_empty() => {
                self.background = (self.background + 1) % content.backgrounds.len()
            }
            (Step::Background, Some(Act::Confirm)) => {
                self.step = Step::Points;
                self.cursor = 0;
            }
            (Step::Points, Some(Act::Up)) => self.cursor = (self.cursor + 5) % 6,
            (Step::Points, Some(Act::Down)) => self.cursor = (self.cursor + 1) % 6,
            (Step::Points, Some(Act::Right)) if self.spent() < POINTS => {
                *self.extra.get_mut(Attr::ALL[self.cursor]) += 1
            }
            (Step::Points, Some(Act::Left)) => {
                let v = self.extra.get_mut(Attr::ALL[self.cursor]);
                *v = (*v - 1).max(0);
            }
            (Step::Points, Some(Act::Confirm)) => self.step = Step::Confirm,
            (Step::Confirm, Some(Act::Confirm)) => {
                self.start(app);
                return Flow::Close;
            }
            _ => {}
        }
        Flow::Stay
    }

    fn start(&self, app: &mut App) {
        let content = &app.ctx.content;
        let class = content.classes[self.class].clone();
        let base = self.base(app);
        let mut hero = Character::new("hero", &self.name, &class, "hero", base, content);
        hero.recolor = self.recolor(app);
        let seed = crate::clock::unix_ms()
            .wrapping_mul(1_000_003)
            .wrapping_add(app.frame)
            .max(7);
        let mut g = GameState::new(seed, hero, content);
        if let Some(item) = content
            .backgrounds
            .get(self.background)
            .and_then(|b| b.item.clone())
        {
            g.add_item(&item, 1);
        }
        let scene = (!content.start.scene.is_empty()).then(|| content.start.scene.clone());
        app.begin(g, scene);
        app.autosave(true);
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        buf.set_style(area, t.base());
        let rect = ui::centered(area, 96, 28);
        let steps = ["Name", "Look", "Class", "Origin", "Talents", "Begin"];
        let idx = [
            Step::Name,
            Step::Look,
            Step::Class,
            Step::Background,
            Step::Points,
            Step::Confirm,
        ]
        .iter()
        .position(|s| *s == self.step)
        .unwrap_or(0);
        let inner = t.frame(buf, rect, "A New Traveller");
        let mut crumbs: Vec<Span> = Vec::new();
        for (i, s) in steps.iter().enumerate() {
            crumbs.push(Span::styled(
                format!(" {s} "),
                if i == idx {
                    t.selected()
                } else if i < idx {
                    t.text()
                } else {
                    t.dim()
                },
            ));
            if i + 1 < steps.len() {
                crumbs.push(Span::styled("·", t.dim()));
            }
        }
        buf.set_line(inner.x, inner.y, &Line::from(crumbs), inner.width);

        // Preview on the left: the hero turning around.
        let left = Rect::new(inner.x + 1, inner.y + 2, 34, inner.height.saturating_sub(2));
        let right = Rect::new(
            inner.x + 37,
            inner.y + 2,
            inner.width.saturating_sub(38),
            inner.height.saturating_sub(3),
        );
        if app.ctx.caps.pixels() {
            let dirs = [Dir::Down, Dir::Left, Dir::Up, Dir::Right];
            let dir = dirs[((self.age / 45) % 4) as usize];
            let frame = view::dir_frame(dir, (self.age / 12) % 2 == 1);
            if let Some(c) = view::sprite_canvas(app, "hero", &frame, &self.recolor(app), PANEL) {
                let big = c.scaled(2);
                paint(
                    buf,
                    Rect::new(left.x, left.y, 32, 16.min(left.height)),
                    &big,
                    app.ctx.caps.color,
                );
            }
        }
        let class = &content.classes[self.class];
        let base = self.base(app);
        let mut summary = vec![
            Line::styled(self.name.clone(), t.title()),
            Line::styled(class.name.clone(), t.accent()),
        ];
        if let Some(bg) = content.backgrounds.get(self.background) {
            summary.push(Line::styled(bg.name.clone(), t.dim()));
        }
        let sy = if app.ctx.caps.pixels() {
            left.y + 17
        } else {
            left.y
        };
        Paragraph::new(summary).render(
            Rect::new(
                left.x,
                sy,
                left.width,
                left.height.saturating_sub(sy - left.y),
            ),
            buf,
        );

        let mut lines: Vec<Line> = Vec::new();
        match self.step {
            Step::Name => {
                lines.push(Line::styled("What is your name, traveller?", t.text()));
                lines.push(Line::from(""));
                let caret = if (self.age / 15).is_multiple_of(2) {
                    "_"
                } else {
                    " "
                };
                lines.push(Line::from(vec![
                    Span::styled("  ", t.text()),
                    Span::styled(self.name.clone(), t.title()),
                    Span::styled(caret, t.accent()),
                ]));
                lines.push(Line::from(""));
                lines.push(Line::styled("Type a name, then press Enter.", t.dim()));
            }
            Step::Look => {
                lines.push(Line::styled("How do you look?", t.text()));
                lines.push(Line::from(""));
                for (k, (part, i)) in self.parts.iter().enumerate() {
                    let opts = Self::options(app, part);
                    let name = opts.get(*i).map(|a| a.name.clone()).unwrap_or_default();
                    let mut l = t.row(format!("{:<10}", capital(part)), k == self.cursor, true);
                    l.spans.push(Span::styled(
                        format!(
                            "{} {name} {}",
                            if t.ascii { "<" } else { "◂" },
                            if t.ascii { ">" } else { "▸" }
                        ),
                        t.accent(),
                    ));
                    lines.push(l);
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Left/Right to change, Enter to go on.",
                    t.dim(),
                ));
            }
            Step::Class => {
                for (k, c) in content.classes.iter().enumerate() {
                    let mut l = t.row(format!("{:<16}", c.name), k == self.class, true);
                    l.spans.push(Span::styled(c.role.clone(), t.dim()));
                    lines.push(l);
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(class.description.clone(), t.text()));
                lines.push(Line::styled(
                    format!(
                        "STR {}  DEX {}  CON {}  INT {}  WIS {}  LUK {}",
                        class.base.str,
                        class.base.dex,
                        class.base.con,
                        class.base.int,
                        class.base.wis,
                        class.base.luk
                    ),
                    t.accent(),
                ));
                if !class.runes.is_empty() {
                    let names: Vec<String> = class
                        .runes
                        .iter()
                        .filter_map(|r| content.rune(r))
                        .map(|r| r.name.clone())
                        .collect();
                    lines.push(Line::styled(
                        format!("Runes: {}", names.join(", ")),
                        t.magic(),
                    ));
                }
            }
            Step::Background => {
                lines.push(Line::styled("Where did you grow up on Saltmere?", t.text()));
                lines.push(Line::from(""));
                for (k, b) in content.backgrounds.iter().enumerate() {
                    lines.push(t.row(b.name.clone(), k == self.background, true));
                }
                if let Some(b) = content.backgrounds.get(self.background) {
                    lines.push(Line::from(""));
                    lines.push(Line::styled(b.description.clone(), t.text()));
                    let mut bonus = Vec::new();
                    for a in Attr::ALL {
                        let v = b.bonus.get(a);
                        if v != 0 {
                            bonus.push(format!("{} {v:+}", a.short()));
                        }
                    }
                    if let Some(i) = &b.item {
                        bonus.push(format!("starts with {}", content.item(i).name));
                    }
                    lines.push(Line::styled(bonus.join("  "), t.accent()));
                }
            }
            Step::Points => {
                lines.push(Line::styled(
                    format!(
                        "Spend {} talent points ({} left).",
                        POINTS,
                        POINTS - self.spent()
                    ),
                    t.text(),
                ));
                lines.push(Line::from(""));
                for (k, a) in Attr::ALL.iter().enumerate() {
                    let extra = self.extra.get(*a);
                    let mut l = t.row(format!("{:<14}", a.long()), k == self.cursor, true);
                    l.spans
                        .push(Span::styled(format!("{:>3}", base.get(*a)), t.title()));
                    if extra > 0 {
                        l.spans
                            .push(Span::styled(format!("  (+{extra})"), t.good()));
                    }
                    lines.push(l);
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Left/Right to move points, Enter when done.",
                    t.dim(),
                ));
            }
            Step::Confirm => {
                lines.push(Line::styled(
                    format!("{}, the {}.", self.name, class.name),
                    t.title(),
                ));
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "A fisher's child of Saltmere, the small grey island at the edge of the charts. Tonight the old rune stones on the headland are humming.",
                    t.text(),
                ));
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Press Enter to begin your journey.",
                    t.accent(),
                ));
            }
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(right, buf);
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
