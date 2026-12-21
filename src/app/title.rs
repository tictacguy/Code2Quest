//! Title screen, character creation and the load screen.

use super::menu::{SettingsUi, slot_label};
use super::{App, Ctx, Flow, Mode, kit, view};
use crate::content::{Attr, Stats};
use crate::game::{Character, Dir, GameState};
use crate::input::Act;
use crate::key::{KeyCode, KeyEvent};
use crate::lang::{tr, trf};
use crate::render::title::STAGE_H;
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
        // With a save, the cursor starts on Continue.
        let has_save = ctx
            .store
            .as_ref()
            .and_then(|s| s.latest().ok().flatten())
            .is_some();
        Title {
            cursor: usize::from(has_save),
            age: 0,
            note: String::new(),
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
                    // A story that makes the hero in its opening frames starts at once.
                    if app.ctx.content.opening_creates_hero() {
                        Create::new(app).start(app);
                        return Flow::Close;
                    }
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
                    tr("Credits"),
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
        // The scene fills the whole screen; the menu lies over it on a veil.
        let (zoom, c) = title_canvas(app, area, self.age);
        app.surface.paint_at(buf, area, zoom, &c);
        // A failed load says why; otherwise the store says why saving is off or what it repaired.
        let note = if self.note.is_empty() {
            app.ctx
                .store_error
                .as_ref()
                .map(|e| e.text())
                .or_else(|| {
                    app.ctx
                        .store
                        .as_ref()
                        .and_then(|s| s.recovered.as_ref())
                        .map(|r| r.text())
                })
                .unwrap_or_default()
        } else {
            self.note.clone()
        };
        let rows = entries.len() as u16 + u16::from(!note.is_empty());
        // As wide as its longest line, the note included, with two cells each side.
        let widest = entries
            .iter()
            .map(|e| label(e).chars().count() + 2)
            .chain([note.chars().count()])
            .max()
            .unwrap_or(0);
        let w = (widest as u16 + 4).max(24).min(area.width);
        let h = (rows + 2).min(area.height);
        let menu = Rect::new(
            area.x + (area.width - w) / 2,
            area.bottom().saturating_sub(h + 1).max(area.y),
            w,
            h,
        );
        veiled(app, buf, menu);
        for (i, e) in entries.iter().enumerate() {
            buf.set_line(
                menu.x + 2,
                menu.y + 1 + i as u16,
                &t.row(label(e), i == self.cursor.min(entries.len() - 1), true),
                menu.width.saturating_sub(4),
            );
        }
        if !note.is_empty() {
            buf.set_stringn(
                menu.x + 2,
                menu.y + 1 + entries.len() as u16,
                &note,
                usize::from(menu.width.saturating_sub(4)),
                t.gold(),
            );
        }
        let v = format!(" v{} ", env!("CARGO_PKG_VERSION"));
        let tag = Rect::new(
            area.right().saturating_sub(v.len() as u16),
            area.bottom().saturating_sub(1),
            (v.len() as u16).min(area.width),
            1.min(area.height),
        );
        veiled(app, buf, tag);
        buf.set_stringn(tag.x, tag.y, v, usize::from(tag.width), t.dim());
    }
}

/// A title menu entry as the player reads it.
fn label(entry: &str) -> &'static str {
    match entry {
        "New Game" => tr("New Game"),
        "Continue" => tr("Continue"),
        "Load Game" => tr("Load Game"),
        "Settings" => tr("Settings"),
        "AI Configuration" => tr("AI Configuration"),
        "Credits" => tr("Credits"),
        _ => tr("Exit"),
    }
}

/// Blank cells over the art, on a veil: the art shows through their background, dimmed.
pub(super) fn veiled(app: &App, buf: &mut Buffer, area: Rect) {
    let area = area.intersection(buf.area);
    for pos in area.positions() {
        buf[pos].reset();
    }
    buf.set_style(area, app.ctx.theme.base());
    app.surface.veil(area);
}

/// The title art, the night scene with the wordmark over its sky, and its zoom: it covers
/// the whole of `area`, cut at the edges, at full resolution.
fn title_canvas(app: &App, area: Rect, age: u64) -> (u32, Canvas) {
    let art = &app.ctx.art;
    let (zoom, (cw, ch)) = app.surface.cover(area, STAGE_H as u32);
    let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);
    if let Some(def) = &art.title {
        // The layered scene, at the game's 30 frames a second.
        def.draw(art, &mut c, age * 1000 / 30, !app.ctx.settings.effects);
        return (zoom, c);
    }
    if let Some(scene) = art.sprite("title_scene") {
        let frame = scene.frame_or_first("base");
        let (sw, sh) = (scene.width as i32, scene.height as i32);
        // Centred and cropped at the sides, standing on the bottom; beyond its edges the
        // scene's own border pixels continue, so wide and tall screens look intentional.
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
    (zoom, c)
}

/// Load a slot and start playing it.
pub fn load(app: &mut App, slot: i64) -> Result<(), String> {
    let Some(store) = app.ctx.store.as_ref() else {
        return Err(tr("Saving is not available.").into());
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
                0 => tr("Welcome back.").to_string(),
                1 => tr("Welcome back. A day has passed in the Vale.").to_string(),
                n => trf(
                    "Welcome back. {n} days have passed in the Vale.",
                    &[("n", &n.to_string())],
                ),
            });
            Ok(())
        }
        Ok(None) => Err(tr("That slot is empty.").into()),
        Err(e) => Err(trf("Could not load: {error}", &[("error", &e.to_string())])),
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
        let inner = t.frame(buf, rect, tr("Load Game"));
        let infos = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.list().ok())
            .unwrap_or_default();
        for slot in 0..6i64 {
            let label = match infos.iter().find(|i| i.slot == slot) {
                Some(i) => slot_label(i),
                None if slot == 0 => tr("Auto   (empty)").into(),
                None => trf("Slot {n}   (empty)", &[("n", &slot.to_string())]),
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
                tr("Enter: load   Esc: back")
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

#[derive(Clone)]
pub struct Create {
    step: Step,
    /// Asked by the story (`create:`): only these steps, over the scene's frame, and the
    /// choices go straight into the game being played.
    story: Option<Vec<Step>>,
    name: String,
    /// Appearance parts in order, with the chosen option index.
    parts: Vec<(String, usize)>,
    /// The player has changed the hair in the Look step, so the class no longer picks it.
    hair_touched: bool,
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
            story: None,
            name: "Wren".into(),
            parts,
            hair_touched: false,
            class: 0,
            background: 0,
            extra: Stats::default(),
            cursor: 0,
            age: 0,
        }
    }

    /// The steps the story asks for with `create:<what>`, picking up what was chosen at the
    /// story's earlier `create:`s.
    pub fn for_story(app: &mut App, what: &str) -> Create {
        let kept = app.session.as_mut().and_then(|s| s.creator.take());
        let mut c = match kept {
            Some(c) => *c,
            None => {
                let mut c = Create::new(app);
                if let Some(s) = &app.session {
                    let hero = s.g.hero();
                    c.name = hero.name.clone();
                    if let Some(i) = app
                        .ctx
                        .content
                        .classes
                        .iter()
                        .position(|k| k.id == hero.class)
                    {
                        c.class = i;
                    }
                }
                c
            }
        };
        let steps = match what {
            "name" => vec![Step::Name],
            "look" => vec![Step::Look],
            _ => vec![Step::Class, Step::Background, Step::Points],
        };
        c.step = steps[0];
        c.story = Some(steps);
        c.cursor = 0;
        c.age = 0;
        if c.step == Step::Class {
            c.hair_follows_class(&app.ctx.content);
        }
        c
    }

    /// Asked by the story: drawn over its frame.
    pub fn in_story(&self) -> bool {
        self.story.is_some()
    }

    /// The story's steps are done: put what was chosen on the hero being played, and keep
    /// the choices for the story's next `create:`.
    fn finish_story(&self, app: &mut App) {
        let content = &app.ctx.content;
        let recolor = self.recolor(app);
        let class_done = self
            .story
            .as_ref()
            .is_some_and(|s| s.contains(&Step::Class));
        let base = self.base(app);
        let Some(s) = app.session.as_mut() else {
            return;
        };
        if class_done {
            let class = content.classes[self.class].clone();
            let mut hero = Character::new(
                "hero",
                &self.name,
                &class,
                class.hero_sprite(),
                base,
                content,
            );
            if !s.g.outfits_on(content) {
                hero.sprite = crate::content::HERO_SPRITE.to_string();
            }
            hero.recolor = recolor.clone();
            s.g.party[0] = hero;
            if let Some(item) = content
                .backgrounds
                .get(self.background)
                .and_then(|b| b.item.clone())
            {
                s.g.add_item(&item, 1);
            }
        }
        let hero = &mut s.g.party[0];
        hero.name = self.name.clone();
        hero.recolor = recolor;
        let mut keep = self.clone();
        keep.story = None;
        s.creator = Some(Box::new(keep));
    }

    /// Whether `step` is the last one the story asked for.
    fn last_in_story(&self, step: Step) -> bool {
        self.story.as_ref().is_some_and(|s| s.last() == Some(&step))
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
        app.ctx.content.look(|part| {
            self.parts
                .iter()
                .find(|(p, _)| p == part)
                .map_or(0, |(_, i)| *i)
        })
    }

    /// Until the player has picked their own, the hair follows the chosen class.
    fn hair_follows_class(&mut self, content: &crate::content::Content) {
        if self.hair_touched {
            return;
        }
        let Some(want) = content.classes[self.class].hair.as_deref() else {
            return;
        };
        let pick = content
            .appearances
            .iter()
            .filter(|a| a.part == "hair")
            .position(|a| a.id == want);
        if let (Some(pick), Some((_, i))) = (pick, self.parts.iter_mut().find(|(p, _)| p == "hair"))
        {
            *i = pick;
        }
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
                        if self.last_in_story(Step::Name) {
                            self.finish_story(app);
                            return Flow::Close;
                        }
                        self.step = Step::Look;
                        self.cursor = 0;
                    }
                    return Flow::Stay;
                }
                // In the story there is nothing to go back to.
                KeyCode::Esc if self.in_story() => return Flow::Stay,
                KeyCode::Esc => return Flow::Swap(Mode::Title(Title::new(&app.ctx))),
                _ => {}
            }
            if act.is_none() {
                return Flow::Stay;
            }
            return Flow::Stay;
        }
        let back = |s: &mut Create| {
            // The story's steps go back only as far as the first it asked for.
            if let Some(steps) = &s.story
                && steps.first() == Some(&s.step)
            {
                return;
            }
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
                self.hair_touched |= part == "hair";
            }
            (Step::Look, Some(Act::Confirm)) if self.last_in_story(Step::Look) => {
                self.finish_story(app);
                return Flow::Close;
            }
            (Step::Look, Some(Act::Confirm)) => {
                self.step = Step::Class;
                self.cursor = 0;
                self.hair_follows_class(content);
            }
            (Step::Class, Some(Act::Up | Act::Left)) => {
                self.class = (self.class + content.classes.len() - 1) % content.classes.len();
                self.hair_follows_class(content);
            }
            (Step::Class, Some(Act::Down | Act::Right)) => {
                self.class = (self.class + 1) % content.classes.len();
                self.hair_follows_class(content);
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
            (Step::Points, Some(Act::Confirm)) if self.last_in_story(Step::Points) => {
                self.finish_story(app);
                return Flow::Close;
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

    pub fn start(&self, app: &mut App) {
        let content = &app.ctx.content;
        let class = content.classes[self.class].clone();
        let base = self.base(app);
        let sprite = class.hero_sprite().to_string();
        let mut hero = Character::new("hero", &self.name, &class, &sprite, base, content);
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
        // The first time, the keys to play: on the map, once the opening scene is over.
        if !app.ctx.settings.guide_seen {
            let guide = Mode::Card(super::explore::guide_card(app));
            let at = app.queue.len().min(1);
            app.queue.insert(at, guide);
        }
        app.autosave(true);
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        // In the story the scene's frame stays around the window.
        if !self.in_story() {
            buf.set_style(area, t.base());
        }
        // Three quarters of the screen, so the hero and the choices are large wherever it runs.
        let rect = ui::centered(
            area,
            96.max(area.width * 3 / 4),
            28.max(area.height * 3 / 4),
        );
        let all = [
            (Step::Name, tr("Name")),
            (Step::Look, tr("Look")),
            (Step::Class, tr("Class")),
            (Step::Background, tr("Origin")),
            (Step::Points, tr("Talents")),
            (Step::Confirm, tr("Begin")),
        ];
        // The story shows only the steps it asked for.
        let steps: Vec<&str> = all
            .iter()
            .filter(|(s, _)| self.story.as_ref().is_none_or(|k| k.contains(s)))
            .map(|(_, name)| *name)
            .collect();
        let idx = all
            .iter()
            .filter(|(s, _)| self.story.as_ref().is_none_or(|k| k.contains(s)))
            .position(|(s, _)| *s == self.step)
            .unwrap_or(0);
        let inner = t.frame(buf, rect, tr("A New Traveller"));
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

        // Preview on the left: the hero of the chosen class walking on the spot and turning.
        // The preview takes two fifths of the window and as much of its height as the three
        // summary lines leave; the hero is drawn at the largest whole zoom that fits.
        let left_w = (inner.width * 2 / 5).max(34);
        let left = Rect::new(
            inner.x + 1,
            inner.y + 2,
            left_w,
            inner.height.saturating_sub(2),
        );
        let right = Rect::new(
            inner.x + left_w + 3,
            inner.y + 2,
            inner.width.saturating_sub(left_w + 4),
            inner.height.saturating_sub(3),
        );
        let dirs = [Dir::Down, Dir::Left, Dir::Up, Dir::Right];
        let dir = dirs[((self.age / 45) % 4) as usize];
        // The clothes the hero will wear: in the story, plain ones until it hands over the
        // class's.
        let plain = self.in_story()
            && app
                .session
                .as_ref()
                .is_some_and(|s| !s.g.outfits_on(content));
        let sprite = if plain {
            crate::content::HERO_SPRITE
        } else {
            content.classes[self.class].hero_sprite()
        };
        let beat = (self.age / 12) as u32;
        let motion = view::Motion::Walk {
            step: beat % 2 == 1,
            quarter: beat % 4,
        };
        let frame = view::person_frame(app.ctx.art.sprite(sprite), dir, motion);
        let figure = Rect::new(
            left.x,
            left.y,
            left.width.saturating_sub(2),
            left.height.saturating_sub(5).max(1),
        );
        // The summary goes right under the hero, wherever the zoom left its feet.
        let mut sy = left.y + 17;
        if let Some(c) = view::sprite_canvas(app, sprite, &frame, &self.recolor(app), PANEL) {
            sy = app.surface.paint_fit(buf, figure, &c).bottom() + 1;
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
                lines.push(Line::styled(tr("What is your name, traveller?"), t.text()));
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
                lines.push(Line::styled(tr("Type a name, then press Enter."), t.dim()));
            }
            Step::Look => {
                lines.push(Line::styled(tr("How do you look?"), t.text()));
                lines.push(Line::from(""));
                for (k, (part, i)) in self.parts.iter().enumerate() {
                    let opts = Self::options(app, part);
                    let name = opts.get(*i).map(|a| a.name.clone()).unwrap_or_default();
                    let mut l = t.row(format!("{:<10}", part_name(part)), k == self.cursor, true);
                    l.spans
                        .push(Span::styled(format!("◂ {name} ▸"), t.accent()));
                    lines.push(l);
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    tr("Left/Right to change, Enter to go on."),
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
                lines.push(Line::from(""));
                lines.extend(attr_table(t, &class.base, usize::from(right.width)));
                if !class.runes.is_empty() {
                    lines.push(Line::from(""));
                    let names: Vec<String> = class
                        .runes
                        .iter()
                        .filter_map(|r| content.rune(r))
                        .map(|r| r.name.clone())
                        .collect();
                    lines.push(Line::styled(
                        trf("Runes: {runes}", &[("runes", &names.join(", "))]),
                        t.magic(),
                    ));
                }
            }
            Step::Background => {
                lines.push(Line::styled(
                    tr("Where did you grow up on Saltmere?"),
                    t.text(),
                ));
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
                        bonus.push(trf(
                            "starts with {item}",
                            &[("item", &content.item(i).name)],
                        ));
                    }
                    lines.push(Line::styled(bonus.join("  "), t.accent()));
                }
            }
            Step::Points => {
                lines.push(Line::styled(
                    trf(
                        "Spend {points} talent points ({left} left).",
                        &[
                            ("points", &POINTS.to_string()),
                            ("left", &(POINTS - self.spent()).to_string()),
                        ],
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
                for l in kit::wrap(Attr::ALL[self.cursor].about(), usize::from(right.width)) {
                    lines.push(Line::styled(l, t.text()));
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    tr("Left/Right to move points, Enter when done."),
                    t.dim(),
                ));
            }
            Step::Confirm => {
                lines.push(Line::styled(
                    trf(
                        "{name}, the {class}.",
                        &[("name", &self.name), ("class", &class.name)],
                    ),
                    t.title(),
                ));
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    tr(
                        "A child of the lighthouse on Saltmere, the lonely grey island far out in the western sea. Gran says it is the only safe place in the world.",
                    ),
                    t.text(),
                ));
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    tr("Press Enter to begin your journey."),
                    t.accent(),
                ));
            }
        }
        // Not trimmed, so the rows keep their columns and the attributes their hanging indent.
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(right, buf);
    }
}

/// The attributes one to a row, each with its value and what it does, the words wrapped
/// under themselves to fit `width`.
fn attr_table(t: &ui::Theme, stats: &Stats, width: usize) -> Vec<Line<'static>> {
    let label = Attr::ALL
        .iter()
        .map(|a| a.short().chars().count())
        .max()
        .unwrap_or(3);
    let indent = label + 6;
    let mut lines = Vec::new();
    for a in Attr::ALL {
        let words = kit::wrap(a.about(), width.saturating_sub(indent).max(12));
        for (k, w) in words.into_iter().enumerate() {
            let head = if k == 0 {
                Span::styled(
                    format!("{:<label$} {:>2}   ", a.short(), stats.get(a)),
                    t.accent(),
                )
            } else {
                Span::raw(" ".repeat(indent))
            };
            lines.push(Line::from(vec![head, Span::styled(w, t.text())]));
        }
    }
    lines
}

/// A part of the look (`hair`) as the player reads it.
fn part_name(part: &str) -> String {
    match part {
        "hair" => tr("Hair").to_string(),
        "skin" => tr("Skin").to_string(),
        "tunic" => tr("Tunic").to_string(),
        _ => {
            let mut c = part.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        }
    }
}
