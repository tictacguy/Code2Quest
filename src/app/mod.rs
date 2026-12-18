//! The application: a stack of screens (modes) over one game session.
//!
//! The top mode gets the keys and the frame ticks; modes below it stay as they were. Screens
//! never change game rules themselves: they call `GameState` and `Battle` methods and turn the
//! returned requests into new screens. Drawing is a pure function of the app state, so the same
//! code renders to the terminal and to the test backend used for screenshots.

pub mod ai;
pub mod aisettings;
pub mod battle;
#[cfg(not(target_arch = "wasm32"))]
pub mod bench;
pub mod demo;
pub mod explore;
pub mod mapdraw;
pub mod menu;
pub mod settings;
pub mod talk;
pub mod title;
pub mod town;
pub mod view;

use crate::content::Content;
use crate::field::Field;
use crate::game::{Dir, GameState, Request};
use crate::input::{Act, Keymap, is_force_quit};
use crate::key::KeyEvent;
use crate::persistence::Store;
use crate::render::Art;
use crate::render::term::Caps;
use crate::rng::Rng;
use crate::ui::Theme;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget, Wrap};
pub use settings::Settings;
use std::collections::VecDeque;
use std::path::PathBuf;

/// Frames per second of the main loop.
pub const FPS: u64 = 30;

/// A terminal the game draws on.
#[cfg(not(target_arch = "wasm32"))]
pub type Term<W> = ratatui::Terminal<ratatui::backend::CrosstermBackend<W>>;

/// Room for one full frame: a 250x80 screen of true-colour half blocks is about 800 KiB.
const FRAME_BUFFER: usize = 1 << 20;

/// Wrap the terminal's output so each frame leaves in one piece. Without it, standard
/// output's small line buffer sends a frame as hundreds of short writes, and the terminal
/// may draw in between.
pub fn frame_writer<W: std::io::Write>(out: W) -> std::io::BufWriter<W> {
    std::io::BufWriter::with_capacity(FRAME_BUFFER, out)
}
/// Real seconds between autosaves triggered by walking around.
const AUTOSAVE_GAP: u64 = 90;

/// Everything loaded once at startup.
pub struct Ctx {
    pub art: Art,
    pub content: Content,
    pub detected: Caps,
    pub caps: Caps,
    pub theme: Theme,
    pub keys: Keymap,
    pub settings: Settings,
    pub store: Option<Store>,
    /// Why saving is unavailable, shown on the title screen.
    pub store_error: Option<String>,
    pub dir: Option<PathBuf>,
}

impl Ctx {
    pub fn new(
        art: Art,
        content: Content,
        detected: Caps,
        settings: Settings,
        keys: Keymap,
    ) -> Ctx {
        let caps = settings.apply(detected);
        Ctx {
            art,
            content,
            detected,
            caps,
            theme: Theme {
                mode: caps.color,
                ascii: !caps.unicode,
            },
            keys,
            settings,
            store: None,
            store_error: None,
            dir: None,
        }
    }

    /// Load assets and content, then settings, keys and saves from the data folder (or none,
    /// for tests and screenshots).
    pub fn boot(detected: Caps, dir: Option<PathBuf>) -> Result<Ctx, Vec<String>> {
        let assets = crate::assets::Assets::load().map_err(|e| vec![format!("content: {e}")])?;
        let art = Art::load(&assets).map_err(|e| vec![e])?;
        let content = Content::load(&assets, &art)?;
        let settings = Settings::load(dir.as_deref());
        let keys = match &dir {
            Some(d) => Keymap::load(d),
            None => Keymap::parse(Keymap::default_text()).map_err(|e| vec![e])?,
        };
        let mut ctx = Ctx::new(art, content, detected, settings, keys);
        if let Some(d) = &dir {
            match Store::open(d) {
                Ok(store) => ctx.store = Some(store),
                Err(e) => {
                    tracing::error!("saves unavailable: {e}");
                    ctx.store_error = Some(format!("Saving is off: {e}"));
                }
            }
        }
        ctx.dir = dir;
        Ok(ctx)
    }

    pub fn set_settings(&mut self, s: Settings) {
        self.caps = s.apply(self.detected);
        self.theme = Theme {
            mode: self.caps.color,
            ascii: !self.caps.unicode,
        };
        s.save(self.dir.as_deref());
        self.settings = s;
    }
}

/// A step in progress on the map.
#[derive(Clone, Debug)]
pub struct Walk {
    pub from: (i32, i32),
    pub frame: u32,
    /// A warp or exit to take when the step ends.
    pub then: Option<(String, i32, i32)>,
}

pub const STEP_FRAMES: u32 = 5;

/// The smallest screen, in cells, that every layout is made for.
pub const MIN_SIZE: (u16, u16) = (80, 24);

/// What a terminal smaller than `MIN_SIZE` shows until it grows or the player goes on anyway.
pub fn render_too_small(buf: &mut Buffer, area: Rect) {
    let text = vec![
        Line::from(format!(
            "This window is {} x {}. Code2Quest is made for at least {} x {}.",
            area.width, area.height, MIN_SIZE.0, MIN_SIZE.1
        )),
        Line::from(""),
        Line::from("Make the window bigger, or press Enter to play anyway."),
    ];
    buf.reset();
    let h = 5.min(area.height);
    let rect = Rect::new(
        area.x,
        area.y + area.height.saturating_sub(h) / 2,
        area.width,
        h,
    );
    Paragraph::new(text)
        .centered()
        .wrap(Wrap { trim: true })
        .render(rect, buf);
}

/// One game in progress.
pub struct Session {
    pub g: GameState,
    pub field: Field,
    pub walk: Option<Walk>,
    pub queued: Option<Dir>,
    /// Message history for the sidebar.
    pub log: VecDeque<String>,
    /// Cosmetic randomness (NPC wandering, dialogue variants); not saved.
    pub ui_rng: Rng,
    pub frames: u64,
    pub last_autosave: u64,
    /// Time of day the map was last laid out for (NPC schedules).
    pub phase: crate::game::DayPhase,
}

impl Session {
    pub fn new(g: GameState, content: &Content) -> Session {
        let field = Field::enter(&g.map, &g, content);
        let ui_rng = Rng::derive(g.seed ^ g.steps, "ui");
        let phase = g.time.phase();
        Session {
            g,
            field,
            walk: None,
            queued: None,
            log: VecDeque::new(),
            ui_rng,
            frames: 0,
            last_autosave: 0,
            phase,
        }
    }

    /// Move the new game messages into the history and return them.
    pub fn take_messages(&mut self) -> Vec<String> {
        let msgs = std::mem::take(&mut self.g.messages);
        for m in &msgs {
            self.log.push_back(m.clone());
            if self.log.len() > 60 {
                self.log.pop_front();
            }
        }
        msgs
    }

    pub fn location(&self) -> String {
        self.field.name.clone()
    }
}

/// What a mode wants after handling a key or a tick.
pub enum Flow {
    Stay,
    Close,
    Swap(Mode),
}

pub enum Mode {
    Title(title::Title),
    Create(Box<title::Create>),
    Slots(title::Slots),
    Explore,
    Talk(Box<talk::Talk>),
    Menu(Box<menu::Menu>),
    Shop(Box<town::Shop>),
    Prompt(town::Prompt),
    Battle(Box<battle::BattleUi>),
    Card(Card),
    Settings(menu::SettingsUi),
    AiSettings(aisettings::AiSettings),
}

impl Mode {
    /// Full-screen modes hide everything below them.
    fn opaque(&self) -> bool {
        match self {
            Mode::Title(_) | Mode::Create(_) | Mode::Explore | Mode::Battle(_) => true,
            Mode::Card(c) => c.kind.full_screen(),
            Mode::Slots(s) => s.full_screen,
            Mode::Settings(s) => s.full_screen,
            Mode::AiSettings(s) => s.full_screen,
            _ => false,
        }
    }

    fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        match self {
            Mode::Title(t) => t.key(app, act),
            Mode::Create(c) => c.key(app, act, key),
            Mode::Slots(s) => s.key(app, act),
            Mode::Explore => explore::key(app, act, key),
            Mode::Talk(t) => t.key(app, act),
            Mode::Menu(m) => m.key(app, act),
            Mode::Shop(s) => s.key(app, act),
            Mode::Prompt(p) => p.key(app, act),
            Mode::Battle(b) => b.key(app, act),
            Mode::Card(c) => c.key(app, act),
            Mode::Settings(s) => s.key(app, act),
            Mode::AiSettings(s) => s.key(app, act, key),
        }
    }

    fn tick(&mut self, app: &mut App) -> Flow {
        match self {
            Mode::Explore => explore::tick(app),
            Mode::Talk(t) => t.tick(app),
            Mode::Battle(b) => b.tick(app),
            Mode::Card(c) => {
                c.age += 1;
                Flow::Stay
            }
            Mode::Title(t) => {
                t.age += 1;
                Flow::Stay
            }
            Mode::Create(c) => {
                c.age += 1;
                Flow::Stay
            }
            _ => Flow::Stay,
        }
    }

    fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        match self {
            Mode::Title(t) => t.draw(app, buf, area),
            Mode::Create(c) => c.draw(app, buf, area),
            Mode::Slots(s) => s.draw(app, buf, area),
            Mode::Explore => view::draw_explore(app, buf, area),
            Mode::Talk(t) => t.draw(app, buf, area),
            Mode::Menu(m) => m.draw(app, buf, area),
            Mode::Shop(s) => s.draw(app, buf, area),
            Mode::Prompt(p) => p.draw(app, buf, area),
            Mode::Battle(b) => b.draw(app, buf, area),
            Mode::Card(c) => c.draw(app, buf, area),
            Mode::Settings(s) => s.draw(app, buf, area),
            Mode::AiSettings(s) => s.draw(app, buf, area),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    /// Small window over the current screen.
    Notice,
    Help,
    Defeat,
    ChapterEnd,
    ChapterStart,
    Credits,
}

impl CardKind {
    fn full_screen(self) -> bool {
        matches!(
            self,
            CardKind::Defeat | CardKind::ChapterEnd | CardKind::ChapterStart | CardKind::Credits
        )
    }
}

/// A screen of text: notices, help, defeat, chapter end, credits.
pub struct Card {
    pub kind: CardKind,
    pub title: String,
    pub lines: Vec<String>,
    pub age: u64,
}

impl Card {
    pub fn new(kind: CardKind, title: impl Into<String>, lines: Vec<String>) -> Card {
        Card {
            kind,
            title: title.into(),
            lines,
            age: 0,
        }
    }

    fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        if !matches!(act, Some(Act::Confirm | Act::Cancel)) || self.age < 10 {
            return Flow::Stay;
        }
        match self.kind {
            CardKind::Defeat => {
                let content = &app.ctx.content;
                if let Some(s) = app.session.as_mut() {
                    let line = s.g.wake_after_defeat(content);
                    s.field = Field::enter(&s.g.map, &s.g, content);
                    s.walk = None;
                    s.g.say(line);
                }
                app.reset_to_explore();
                app.autosave(true);
                let msgs = app.messages();
                app.queue
                    .push(Mode::Talk(Box::new(talk::Talk::lines(msgs))));
                Flow::Close
            }
            // The next chapter opens from the map (see `App::open_chapter`); the credits
            // close the last chapter written so far.
            CardKind::ChapterEnd => {
                let next = app.session.as_ref().map(|s| s.g.chapter);
                if next.and_then(|n| app.ctx.content.chapter(n)).is_some() {
                    Flow::Close
                } else {
                    Flow::Swap(Mode::Card(Card::new(
                        CardKind::Credits,
                        "Credits",
                        credits(),
                    )))
                }
            }
            CardKind::ChapterStart => {
                let scene = app.session.as_ref().and_then(|s| {
                    let ch = app.ctx.content.chapter(s.g.chapter)?;
                    ch.opening.as_ref()?.scene.clone()
                });
                if let Some(id) = scene {
                    let t = talk::Talk::scene(app, &id);
                    app.queue.push(Mode::Talk(Box::new(t)));
                }
                Flow::Close
            }
            _ => Flow::Close,
        }
    }

    fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let (w, h) = if self.kind.full_screen() {
            (
                area.width.min(72),
                area.height.min(self.lines.len() as u16 + 8),
            )
        } else {
            (
                area.width.min(64),
                area.height.min(self.lines.len() as u16 + 4),
            )
        };
        if self.kind.full_screen() {
            buf.set_style(area, t.base());
            for y in area.top()..area.bottom() {
                for x in area.left()..area.right() {
                    if let Some(c) = buf.cell_mut((x, y)) {
                        c.set_symbol(" ");
                    }
                }
            }
        }
        let rect = crate::ui::centered(area, w, h);
        let inner = t.frame(buf, rect, &self.title);
        let mut lines: Vec<Line> = Vec::new();
        if self.kind.full_screen() {
            lines.push(Line::from(""));
        }
        for (i, l) in self.lines.iter().enumerate() {
            // The credits open with the game's name and its creator, in the title colour.
            let style = if self.kind == CardKind::Credits && i < 2 {
                t.title()
            } else {
                t.text()
            };
            lines.push(Line::styled(l.clone(), style).centered());
        }
        if self.kind.full_screen() {
            lines.push(Line::from(""));
            lines.push(Line::styled("Press Enter", t.dim()).centered());
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(inner, buf);
    }
}

/// Who made the game: the second line of both credits, under the name.
pub const CREATOR: &str = "Created by Tommaso G. Bredariol";

/// How the game is made, true for the build that shows it.
const BUILT: &str = "Built in Rust. Text panels drawn with Ratatui.";
#[cfg(target_arch = "wasm32")]
const HOW: &str = "This online version runs in your browser as WebAssembly.";
#[cfg(not(target_arch = "wasm32"))]
const HOW: &str = "Saves kept with SQLite. Optional dialogue by a local model.";

/// Credits from the title screen.
pub fn title_credits() -> Vec<String> {
    vec![
        "Code2Quest: The Eternal Codex".into(),
        CREATOR.into(),
        "".into(),
        "Story, design, code and pixel art made for this project.".into(),
        "No assets from other games.".into(),
        "".into(),
        BUILT.into(),
        HOW.into(),
        "".into(),
        "Free software under the MIT licence.".into(),
    ]
}

fn credits() -> Vec<String> {
    vec![
        "Code2Quest: The Eternal Codex".into(),
        CREATOR.into(),
        "".into(),
        "Design, code, writing and pixel art made for this project.".into(),
        BUILT.into(),
        "".into(),
        "The road home goes on. Your journey continues in the Vale:".into(),
        "some doors there are still closed, and something old".into(),
        "sleeps under the roots.".into(),
        "".into(),
        "Thank you for playing.".into(),
    ]
}

pub struct App {
    pub ctx: Ctx,
    pub session: Option<Session>,
    pub stack: Vec<Mode>,
    /// Modes opened while handling the top one; pushed above it afterwards.
    pub queue: Vec<Mode>,
    /// Drop every mode except the bottom Explore before pushing the queue.
    reset: bool,
    pub frame: u64,
    pub quit: bool,
    pub toast: Option<(String, u64)>,
    /// When the app started, in milliseconds since the Unix epoch.
    started: u64,
    /// The optional model, and the text it has written.
    pub ai: ai::AiHost,
    /// Ask again for summaries and tales (after loading a game).
    ai_warm: bool,
    /// The terminal reports key releases (kitty keyboard protocol), so `held` can be trusted.
    pub releases: bool,
    /// Direction keys held down right now, most recent last, when the terminal reports
    /// releases. Walking follows the last one directly instead of waiting for the keyboard's
    /// repeat, which some systems never send (macOS press-and-hold on letter keys).
    pub held: Vec<Act>,
    /// Without reported releases: the direction pressed last, the frame of that press and how
    /// many presses of it came in a row, each within `REPEAT_WINDOW` of the one before.
    repeat: Option<(Act, u64, u32)>,
    /// Where pixel art goes: half blocks in the terminal, images in the browser.
    pub surface: crate::render::surface::Surface,
}

/// Frames (200 ms) within which a terminal's key repeat counts as the key still being down,
/// for terminals that never report releases.
pub const REPEAT_WINDOW: u64 = 6;

impl App {
    pub fn new(ctx: Ctx) -> App {
        let title = title::Title::new(&ctx);
        App {
            ctx,
            session: None,
            stack: vec![Mode::Title(title)],
            queue: Vec::new(),
            reset: false,
            frame: 0,
            quit: false,
            toast: None,
            started: crate::clock::unix_ms(),
            ai: ai::AiHost::offline(),
            ai_warm: false,
            releases: false,
            held: Vec::new(),
            repeat: None,
            surface: crate::render::surface::Surface::cells(),
        }
    }

    pub fn key(&mut self, key: KeyEvent) {
        use crate::key::KeyEventKind;
        if key.kind == KeyEventKind::Release {
            self.release(key);
            return;
        }
        if is_force_quit(&key) {
            self.save_and_quit();
            return;
        }
        let act = self.ctx.keys.action(&key);
        if let Some(a) = act
            && self.releases
            && key.kind == KeyEventKind::Press
            && explore::dir_of(act).is_some()
        {
            self.held.retain(|h| *h != a);
            self.held.push(a);
        }
        if let Some(a) = act
            && !self.releases
            && explore::dir_of(act).is_some()
        {
            // Such terminals send the keyboard's repeats as more presses.
            let run = match self.repeat {
                Some((p, f, n)) if p == a && self.frame - f <= REPEAT_WINDOW => n + 1,
                _ => 1,
            };
            self.repeat = Some((a, self.frame, run));
        }
        self.with_top(|m, app| m.key(app, act, &key));
    }

    /// A key went up. Only terminals with the kitty keyboard protocol say so.
    fn release(&mut self, mut key: KeyEvent) {
        key.kind = crate::key::KeyEventKind::Press;
        let Some(act) = self.ctx.keys.action(&key) else {
            return;
        };
        if self.held.contains(&act) {
            self.held.retain(|h| *h != act);
            // A step queued by this key must not outlast it.
            if let Some(s) = self.session.as_mut()
                && s.queued == explore::dir_of(Some(act))
            {
                s.queued = None;
            }
        }
    }

    /// The direction being held. With reported releases that is the last key still down;
    /// otherwise a key whose repeats keep coming (a press and two repeats, the last one less
    /// than `REPEAT_WINDOW` ago), so the walk does not pause between them.
    pub fn held_dir(&self) -> Option<Dir> {
        if self.releases {
            return explore::dir_of(self.held.last().copied());
        }
        match self.repeat {
            Some((a, f, n)) if n >= 3 && self.frame - f <= REPEAT_WINDOW => {
                explore::dir_of(Some(a))
            }
            _ => None,
        }
    }

    /// The window lost the focus: a key let go elsewhere never reports its release.
    pub fn keys_lost(&mut self) {
        self.held.clear();
        self.repeat = None;
    }

    /// Press a game action (scripted input for tests and screenshots).
    pub fn press(&mut self, act: Act) {
        let key = KeyEvent::from(crate::key::KeyCode::Null);
        self.with_top(|m, app| m.key(app, Some(act), &key));
    }

    pub fn tick(&mut self) {
        self.frame += 1;
        if let Some(s) = self.session.as_mut() {
            s.frames += 1;
            if s.frames % FPS == 0 {
                s.g.play_seconds += 1;
            }
        }
        self.with_top(|m, app| m.tick(app));
        self.open_chapter();
        self.world_step();
        self.ai_step();
        if self
            .toast
            .as_ref()
            .is_some_and(|(_, until)| *until < self.frame)
        {
            self.toast = None;
        }
    }

    fn with_top(&mut self, f: impl FnOnce(&mut Mode, &mut App) -> Flow) {
        let Some(mut top) = self.stack.pop() else {
            self.quit = true;
            return;
        };
        let flow = f(&mut top, self);
        let reset = std::mem::take(&mut self.reset);
        if reset {
            self.stack.retain(|m| matches!(m, Mode::Explore));
            if self.stack.is_empty() && self.session.is_some() {
                self.stack.push(Mode::Explore);
            }
        }
        match flow {
            Flow::Stay if !reset => self.stack.push(top),
            Flow::Swap(m) => self.stack.push(m),
            _ => {}
        }
        let queued = std::mem::take(&mut self.queue);
        self.stack.extend(queued);
        if self.stack.is_empty() {
            self.quit = true;
        }
    }

    /// Draw one frame on a real terminal. Every frame goes through here.
    ///
    /// The frame is built in a buffer big enough for a full screen (see `frame_writer`) and
    /// sent as one write inside a synchronized update (DEC mode 2026), so the terminal never
    /// shows half of the old frame and half of the new one. Terminals without the mode ignore
    /// it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn draw_to<W: std::io::Write>(&self, term: &mut Term<W>) -> std::io::Result<()> {
        use ratatui::crossterm::{QueueableCommand, terminal};
        term.backend_mut()
            .queue(terminal::BeginSynchronizedUpdate)?;
        term.draw(|f| self.draw(f))?;
        let out = term.backend_mut();
        out.queue(terminal::EndSynchronizedUpdate)?;
        std::io::Write::flush(out)
    }

    pub fn draw(&self, f: &mut Frame) {
        let area = f.area();
        self.render(f.buffer_mut(), area);
    }

    pub fn render(&self, buf: &mut Buffer, area: Rect) {
        let t = &self.ctx.theme;
        buf.set_style(area, t.base());
        let start = self.stack.iter().rposition(|m| m.opaque()).unwrap_or(0);
        // Windows over the field open over the map, never over the sidebar.
        let mut room = area;
        for m in &self.stack[start..] {
            m.draw(self, buf, room);
            if matches!(m, Mode::Explore) {
                room = view::layout(area).0;
            }
        }
        if let Some((text, _)) = &self.toast {
            let w = (text.chars().count() as u16 + 4).min(area.width);
            let rect = Rect::new(
                area.right().saturating_sub(w),
                area.y,
                w,
                3.min(area.height),
            );
            let inner = t.frame(buf, rect, "");
            buf.set_stringn(inner.x, inner.y, text, inner.width as usize, t.gold());
        }
    }

    /// Show the opening of the chapter being played once the party is back on the map, if it
    /// has not been shown yet. A chapter added to the game after a save finished the one
    /// before it opens the first time that save is played.
    fn open_chapter(&mut self) {
        if !matches!(self.stack.last(), Some(Mode::Explore)) {
            return;
        }
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if s.walk.is_some() || s.g.chapter <= s.g.chapter_opened {
            return;
        }
        let Some(ch) = self.ctx.content.chapter(s.g.chapter) else {
            return;
        };
        s.g.chapter_opened = s.g.chapter;
        if let Some(o) = &ch.opening {
            self.stack.push(Mode::Card(Card::new(
                CardKind::ChapterStart,
                o.title.clone(),
                o.lines.clone(),
            )));
        }
    }

    /// Let the world react to what just happened (memories, reputation, gossip, schedules).
    fn world_step(&mut self) {
        let content = &self.ctx.content;
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let events = std::mem::take(&mut s.g.pending);
        let mut remarks = Vec::new();
        let chronicled = s.g.world.chronicle.len();
        if !events.is_empty() {
            let present: Vec<String> = s.field.npcs.iter().map(|n| n.npc.clone()).collect();
            let party: Vec<String> = s.g.active.iter().skip(1).cloned().collect();
            remarks = s.g.world.observe(&events, content, &present, &party);
            s.g.update_quests(content);
        }
        let new_day = s.g.time.day() > s.g.world.day;
        if new_day {
            let news = s.g.pass_days(content);
            remarks.extend(news);
        }
        // What the optional model is asked to add: feelings about finished quests, tales of
        // new chronicle entries, and (each day) summaries of what people remember.
        let finished: Vec<String> = events
            .iter()
            .filter_map(|e| match &e.kind {
                crate::events::EventKind::QuestCompleted(q) => content.quests.get(q),
                _ => None,
            })
            .map(|q| q.giver.clone())
            .filter(|g| content.npcs.contains_key(g))
            .collect();
        let warm = std::mem::take(&mut self.ai_warm);
        let tales_from = if warm {
            s.g.world.chronicle.len().saturating_sub(6)
        } else {
            chronicled
        };
        self.ai_reactions(&finished);
        self.ai_tales(tales_from);
        if new_day || warm {
            self.ai_summaries();
        }
        let content = &self.ctx.content;
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let phase = s.g.time.phase();
        if phase != s.phase {
            s.phase = phase;
            s.field.refresh(&s.g, content);
        }
        s.log.extend(remarks.iter().cloned());
        if let Some(r) = remarks.pop() {
            self.toast(r);
        }
    }

    /// Answers from the model that are shown right away.
    fn ai_step(&mut self) {
        let done = self.ai.poll(self.ctx.store.as_ref());
        for (purpose, result) in done {
            if let ai::Purpose::Reaction { npc } = purpose {
                let line = self.reaction_line(&npc, result.ok());
                if let Some(s) = self.session.as_mut() {
                    s.log.push_back(line.clone());
                }
                self.toast(line);
            }
        }
    }

    /// "Hal is grateful: ..." from the model's answer, or from their character alone.
    fn reaction_line(&self, npc: &str, answer: Option<String>) -> String {
        let Some(d) = self.ctx.content.npcs.get(npc) else {
            return String::new();
        };
        match answer.as_deref().and_then(|a| a.split_once('|')) {
            Some((word, reason)) => format!("{} is {word}: \"{reason}\"", d.name),
            None => format!(
                "{} is {}.",
                d.name,
                crate::ai::tasks::fallback_reaction(&d.personality)
            ),
        }
    }

    fn ai_reactions(&mut self, npcs: &[String]) {
        for npc in npcs {
            let prompt = self.session.as_ref().and_then(|s| {
                let event = "the traveller finished the task they asked for";
                crate::ai::tasks::reaction(&s.g, &self.ctx.content, npc, event)
            });
            let asked = match prompt {
                Some(p) if self.ai.cfg.tasks.npc_reaction => self.ai.ask(
                    self.ctx.store.as_ref(),
                    "reaction",
                    crate::ai::orchestrator::PRIORITY_EVENT,
                    p,
                    crate::ai::tasks::valid_reaction,
                    ai::Purpose::Reaction { npc: npc.clone() },
                ),
                _ => None,
            };
            if asked.is_none() {
                let line = self.reaction_line(npc, None);
                if let Some(s) = self.session.as_mut() {
                    s.log.push_back(line.clone());
                }
                self.toast(line);
            }
        }
    }

    fn ai_tales(&mut self, from: usize) {
        if !self.ai.cfg.tasks.event_narration || !self.ai.ready() {
            return;
        }
        let Some(s) = self.session.as_ref() else {
            return;
        };
        for c in s.g.world.chronicle.iter().skip(from) {
            let entry = ai::entry_key(c);
            if self.ai.tales.contains_key(&entry) {
                continue;
            }
            let place = self.ctx.content.map(&c.map).def.name.clone();
            let p = crate::ai::tasks::narrate(&s.g, &c.text, &place);
            self.ai.ask(
                self.ctx.store.as_ref(),
                "tale",
                crate::ai::orchestrator::PRIORITY_BACKGROUND,
                p,
                crate::ai::tasks::valid_narration,
                ai::Purpose::Tale { entry },
            );
        }
    }

    fn ai_summaries(&mut self) {
        if !self.ai.cfg.tasks.memory_consolidation || !self.ai.ready() {
            return;
        }
        let Some(s) = self.session.as_ref() else {
            return;
        };
        for (npc, st) in &s.g.world.npcs {
            let memories = summary_source(st);
            if memories.len() < 3 {
                continue;
            }
            if let Some(p) = crate::ai::tasks::consolidate(&self.ctx.content, npc, &memories) {
                self.ai.ask(
                    self.ctx.store.as_ref(),
                    "summary",
                    crate::ai::orchestrator::PRIORITY_MEMORY,
                    p,
                    crate::ai::tasks::valid_summary,
                    ai::Purpose::Summary { npc: npc.clone() },
                );
            }
        }
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), self.frame + FPS * 3));
    }

    /// Drop every screen above the map (after a defeat or a new game).
    pub fn reset_to_explore(&mut self) {
        self.reset = true;
    }

    /// Start a game: the map and its opening scene.
    pub fn begin(&mut self, mut g: GameState, opening: Option<String>) {
        g.catch_up_chapters(&self.ctx.content);
        self.ai.summaries.clear();
        self.ai.tales.clear();
        self.ai_warm = true;
        let s = Session::new(g, &self.ctx.content);
        self.session = Some(s);
        self.stack.clear();
        self.reset = false;
        self.queue.push(Mode::Explore);
        if let Some(scene) = opening {
            let t = talk::Talk::scene(self, &scene);
            self.queue.push(Mode::Talk(Box::new(t)));
        }
    }

    /// Back to the title screen (the session is dropped).
    pub fn to_title(&mut self) {
        self.session = None;
        self.stack.clear();
        self.reset = false;
        self.queue.clear();
        self.queue.push(Mode::Title(title::Title::new(&self.ctx)));
    }

    pub fn messages(&mut self) -> Vec<String> {
        self.session
            .as_mut()
            .map(|s| s.take_messages())
            .unwrap_or_default()
    }

    /// Turn requests from game actions into screens. Returns true if one of them opens a
    /// screen the caller should wait for.
    pub fn run_requests(&mut self, reqs: Vec<Request>) -> bool {
        let mut blocking = false;
        for r in reqs {
            match r {
                Request::Warp(m, x, y) => self.warp(&m, x, y),
                Request::Shop(id) => {
                    self.queue
                        .push(Mode::Shop(Box::new(town::Shop::new(self, &id))));
                    blocking = true;
                }
                Request::Inn(price) => {
                    self.queue
                        .push(Mode::Prompt(town::Prompt::inn(self, price)));
                    blocking = true;
                }
                Request::Chapel(price) => {
                    self.queue
                        .push(Mode::Prompt(town::Prompt::chapel(self, price)));
                    blocking = true;
                }
                Request::Battle {
                    enemies,
                    win_flag,
                    backdrop,
                } => {
                    self.start_battle(enemies, win_flag, backdrop);
                    blocking = true;
                }
                Request::Scene(id) => {
                    let t = talk::Talk::scene(self, &id);
                    self.queue.push(Mode::Talk(Box::new(t)));
                    blocking = true;
                }
                Request::EndChapter(n) => {
                    // `--check` makes sure the chapter exists.
                    if let Some(ch) = self.ctx.content.chapter(n) {
                        let end = &ch.ending;
                        self.queue.push(Mode::Card(Card::new(
                            CardKind::ChapterEnd,
                            end.title.clone(),
                            end.lines.clone(),
                        )));
                        blocking = true;
                    }
                }
            }
        }
        blocking
    }

    pub fn start_battle(
        &mut self,
        enemies: Vec<String>,
        win_flag: Option<String>,
        backdrop: Option<String>,
    ) {
        if let Some(b) = battle::BattleUi::new(self, &enemies, win_flag, backdrop) {
            self.queue.push(Mode::Battle(Box::new(b)));
        }
    }

    /// Move the party to another map (or another spot on this one).
    pub fn warp(&mut self, map: &str, x: i32, y: i32) {
        let content = &self.ctx.content;
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let changed = s.g.map != map;
        s.g.map = map.to_string();
        if changed || s.field.map_id != map {
            s.field = Field::enter(map, &s.g, content);
        }
        let (x, y) = s.field.resolve_pos((x, y));
        s.g.x = x;
        s.g.y = y;
        s.walk = None;
        s.queued = None;
        s.g.encounter_meter = 0.0;
        s.g.note("visit", map, content);
        if changed {
            self.autosave(false);
        }
    }

    /// Write the autosave slot. `force` ignores the time gap.
    /// Save the game in progress, if any, and stop: Ctrl+C, or a signal to the process.
    pub fn save_and_quit(&mut self) {
        self.autosave(true);
        self.quit = true;
    }

    pub fn autosave(&mut self, force: bool) {
        let now = crate::clock::unix_ms().saturating_sub(self.started) / 1000;
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if !force && s.last_autosave > 0 && now < s.last_autosave + AUTOSAVE_GAP {
            return;
        }
        let Some(store) = self.ctx.store.as_mut() else {
            return;
        };
        let location = s.field.name.clone();
        match store.save(0, &s.g, &location) {
            Ok(()) => {
                s.last_autosave = now.max(1);
                if let Err(e) = store.backup(600) {
                    tracing::warn!("backup failed: {e}");
                }
            }
            Err(e) => {
                tracing::error!("autosave failed: {e}");
                self.toast(format!("Autosave failed: {e}"));
            }
        }
    }

    /// Text effects of an action list run from the map (chests, signs).
    pub fn show_lines(&mut self, lines: Vec<String>) {
        if !lines.is_empty() {
            self.queue
                .push(Mode::Talk(Box::new(talk::Talk::lines(lines))));
        }
    }
}

/// The memories a summary is made from: the most important things someone knows about the
/// hero, oldest first, at most six.
pub fn summary_source(st: &crate::world::NpcState) -> Vec<(u64, String)> {
    let mut m: Vec<_> = st
        .memories
        .iter()
        .filter(|m| m.category == "player")
        .collect();
    m.sort_by(|a, b| {
        b.importance
            .partial_cmp(&a.importance)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    m.truncate(6);
    m.sort_by_key(|m| m.id);
    m.into_iter().map(|m| (m.id, m.text.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_credits_name_the_creator_under_the_title() {
        for lines in [title_credits(), credits()] {
            assert_eq!(lines[1], CREATOR);
            let all = lines.join(" ").to_lowercase();
            assert!(
                !all.contains("claude") && !all.contains("generated"),
                "{all}"
            );
        }
    }
}
