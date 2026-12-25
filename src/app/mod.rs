//! The application: a stack of screens (modes) over one game session.
//!
//! The top mode gets the keys and the frame ticks; modes below it stay as they were. Screens
//! never change game rules themselves: they call `GameState` and `Battle` methods and turn the
//! returned requests into new screens. Drawing is a pure function of the app state, so the same
//! code renders to the browser and to the test backend used for screenshots.

pub mod ai;
pub mod aisettings;
pub mod banner;
pub mod battle;
pub mod controls;
pub mod demo;
pub mod explore;
pub mod follow;
mod kit;
pub mod mapdraw;
pub mod menu;
pub mod night;
pub mod settings;
mod sidebar;
pub mod talk;
pub mod title;
pub mod town;
pub mod view;

use crate::content::Content;
use crate::content::script::Spot;
use crate::field::Field;
use crate::game::{Dir, GameState, Request};
use crate::input::{Act, Keymap, is_force_quit};
use crate::key::KeyEvent;
use crate::lang::{self, Lang, tr, trf};
use crate::persistence::Store;
use crate::render::Art;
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
/// Real seconds a game day lasts while the party is on the map: 22 minutes.
pub const DAY_SECONDS: u64 = 22 * 60;

/// Real seconds between autosaves triggered by walking around.
const AUTOSAVE_GAP: u64 = 90;

/// How far the world behind the menu and the shop darkens toward black.
pub const DIM_BEHIND: f32 = 0.45;

/// Why the game cannot save. The text is made when it is shown, in the language of the moment.
#[derive(Clone, Debug)]
pub enum SavingOff {
    /// The save folder could not be opened.
    Broken(String),
}

impl SavingOff {
    pub fn text(&self) -> String {
        match self {
            SavingOff::Broken(e) => trf("Saving is off: {error}", &[("error", e)]),
        }
    }
}

/// What the online version asks of the page around it, which alone can open and download
/// files (see `wasm/src/lib.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageAsk {
    /// Download the saves as a cassette file.
    Export = 1,
    /// Let the player pick a cassette file and hand it over.
    Import = 2,
}

/// Everything loaded once at startup.
pub struct Ctx {
    pub art: Art,
    pub content: Content,
    pub theme: Theme,
    /// The keys in play: the defaults with the player's own from the settings.
    pub keys: Keymap,
    /// The default keys: `keybindings.toml` in the data folder, or the built-in ones.
    pub default_keys: Keymap,
    pub settings: Settings,
    pub store: Option<Store>,
    /// Why saving is unavailable, shown on the title screen.
    pub store_error: Option<SavingOff>,
    pub dir: Option<PathBuf>,
    /// The language the content and the interface are in now.
    pub lang: Lang,
    /// The system's or the browser's language, used when the setting is `auto`.
    pub system_lang: Lang,
    /// The interface text of `lang`.
    pub strings: &'static lang::Strings,
}

impl Ctx {
    pub fn new(art: Art, content: Content, settings: Settings, keys: Keymap) -> Ctx {
        let lang = content.lang;
        let strings = match lang {
            Lang::En => lang::english(),
            _ => lang::strings(lang, &Self::assets()),
        };
        let ctx = Ctx {
            art,
            content,
            theme: Theme,
            keys: keys.with(&settings.keys),
            default_keys: keys,
            settings,
            store: None,
            store_error: None,
            dir: None,
            lang,
            system_lang: Lang::En,
            strings,
        };
        ctx.enter_lang();
        ctx
    }

    fn assets() -> crate::assets::Assets {
        crate::assets::Assets::load().unwrap_or_else(|e| {
            tracing::warn!("content folder: {e}; using the built-in content");
            crate::assets::Assets::embedded()
        })
    }

    /// Load assets and content, then settings, keys and saves from the data folder (or none,
    /// for tests and screenshots).
    pub fn boot(dir: Option<PathBuf>) -> Result<Ctx, Vec<String>> {
        let assets = crate::assets::Assets::load().map_err(|e| vec![format!("content: {e}")])?;
        let art = Art::load(&assets).map_err(|e| vec![e])?;
        let settings = Settings::load(dir.as_deref());
        // The system's language is told later (`set_system_lang`), so `auto` starts in English.
        let content = Content::load_lang(&assets, &art, settings.lang(Lang::En))?;
        let keys = match &dir {
            Some(d) => Keymap::load(d),
            None => Keymap::parse(Keymap::default_text()).map_err(|e| vec![e])?,
        };
        let mut ctx = Ctx::new(art, content, settings, keys);
        if let Some(d) = &dir {
            match Store::open(d) {
                Ok(store) => ctx.store = Some(store),
                Err(e) => {
                    tracing::error!("saves unavailable: {e}");
                    ctx.store_error = Some(SavingOff::Broken(e.to_string()));
                }
            }
        }
        ctx.dir = dir;
        Ok(ctx)
    }

    pub fn set_settings(&mut self, s: Settings) {
        s.save(self.dir.as_deref());
        self.keys = self.default_keys.with(&s.keys);
        self.settings = s;
        self.apply_language();
    }

    /// Use this thread for the game in `lang`: `tr` answers in it.
    pub fn enter_lang(&self) {
        lang::enter(self.lang, self.strings);
    }

    /// The system's or the browser's language; it counts when the setting is `auto`.
    pub fn set_system_lang(&mut self, l: Lang) {
        self.system_lang = l;
        self.apply_language();
    }

    /// Switch content and interface to the language the settings ask for, if it changed.
    /// Content that does not load in it (a broken translation) leaves the language as it is.
    pub fn apply_language(&mut self) {
        let want = self.settings.lang(self.system_lang);
        if want == self.lang {
            return;
        }
        let assets = Self::assets();
        match Content::load_lang(&assets, &self.art, want) {
            Ok(content) => {
                self.content = content;
                self.strings = lang::strings(want, &assets);
                self.lang = want;
            }
            Err(errors) => {
                for e in errors.iter().take(5) {
                    tracing::error!("{e}");
                }
                tracing::error!("the game stays in {}", self.lang.name());
            }
        }
        self.enter_lang();
    }
}

/// A step in progress on the map.
#[derive(Clone, Debug)]
pub struct Walk {
    pub from: (i32, i32),
    pub frame: u32,
    /// A warp or exit to take when the step ends.
    pub then: Option<(String, i32, i32)>,
    /// Started by a press of its own, not by a key still held from the step before.
    pub fresh: bool,
    /// The key came up: frames the step moves on each tick, so it ends in a few. 0 while
    /// the key is down.
    pub rush: u32,
    /// Going back to the tile it left (`from` is then the tile it had stepped toward).
    pub back: bool,
}

/// Frames a step takes out on the open land, where distances are long: 0.53 s, one art
/// pixel a tick.
pub const OVERWORLD_STEP_FRAMES: u32 = 16;
/// Frames a step takes in towns, interiors and dungeons: 0.13 s.
pub const PLACE_STEP_FRAMES: u32 = 4;

/// Frames one step takes on a map of this kind.
pub fn step_frames(kind: crate::content::MapKind) -> u32 {
    match kind {
        crate::content::MapKind::Overworld => OVERWORLD_STEP_FRAMES,
        _ => PLACE_STEP_FRAMES,
    }
}

/// Frames the screen takes to go dark before another map: 0.5 s. Nothing moves meanwhile.
pub const FADE_OUT_FRAMES: u32 = 15;
/// Frames a new map takes to come out of black: 0.6 s.
pub const FADE_IN_FRAMES: u32 = 18;
/// The same into and out of a battle, a little slower: 1.3 s in all.
pub const BATTLE_FADE_OUT_FRAMES: u32 = 18;
pub const BATTLE_FADE_IN_FRAMES: u32 = 21;

/// From 0 to 1 as `t` goes from 0 to 1, slow at both ends: the curve of every fade.
pub(crate) fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// A scene change on screen: going dark before `cut`, or coming out of black after it.
struct Fade {
    since: u64,
    frames: u32,
    cut: Option<Cut>,
}

/// The change a fade to black hides, made once the screen is dark.
enum Cut {
    Warp(String, i32, i32),
    Battle(Box<battle::BattleUi>),
    /// A battle that is over: what it closed with, and the screens it opened.
    Leave(Flow, Vec<Mode>),
}

/// The smallest screen, in cells, that every layout is made for.
pub const MIN_SIZE: (u16, u16) = (80, 24);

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
    /// The part of a game minute already played on the map, in `DAY_SECONDS * FPS` parts
    /// of a day; not saved.
    pub clock: u64,
    /// The banner of the place just arrived in, while it shows.
    pub banner: Option<banner::Banner>,
    /// What the player has chosen so far while the story makes the hero, between one
    /// `create:` and the next; not saved.
    pub creator: Option<Box<title::Create>>,
    /// Someone hopping with a "!" over their head; not saved.
    pub emote: Option<talk::Emote>,
    /// The party members walking behind the hero; not saved.
    pub line: Vec<follow::Follower>,
    /// While a scene with people walking (`walk:`, `appear:`) or with `save_before` plays:
    /// the game from before it, which the autosave writes instead, so a game left in the
    /// middle plays the scene again from the start. Only the end of that same scene, or a
    /// defeat in it, drops it. Not saved itself.
    pub scene_save: Option<GameState>,
    /// The battle the story's first battle scene stands in front of: it starts when that
    /// scene closes. Not saved.
    pub battle_after: Option<Pending>,
    /// The ground of the map worked out so far, for the frames to come; not saved.
    pub ground: std::cell::RefCell<mapdraw::GroundCache>,
}

impl Session {
    /// Frames one step takes on the map the party is on.
    pub fn step_frames(&self) -> u32 {
        step_frames(self.field.kind)
    }

    /// Every tile the party stands on or is stepping into, the hero's first.
    pub fn player_tiles(&self) -> Vec<(i32, i32)> {
        let mut player = vec![(self.g.x, self.g.y)];
        player.extend(self.walk.as_ref().map(|w| w.from));
        player.extend(follow::tiles(self));
        player
    }

    /// One frame on the map: the clock runs in real time, a game day in `DAY_SECONDS`.
    /// Only the map moves it, so it stops in battles, menus, dialogues and while the page is
    /// hidden; walking adds nothing of its own.
    pub fn run_clock(&mut self, content: &Content) {
        // Until the start's `clock` condition holds, time stands still.
        if !self.g.clock_runs(content) {
            return;
        }
        const DAY_FRAMES: u64 = DAY_SECONDS * FPS;
        self.clock += crate::game::time::MINUTES_PER_DAY;
        let minutes = self.clock / DAY_FRAMES;
        self.clock %= DAY_FRAMES;
        self.g.time.advance(minutes);
    }

    pub fn new(mut g: GameState, content: &Content) -> Session {
        g.expire_flags();
        let field = Field::enter(&g.map, &g, content);
        // Saved on ground that a patch has since put water over, or where a chest moved off a
        // passage now stands: the nearest cell to stand on.
        if let Some((x, y)) = field.ground_for_party(content, (g.x, g.y)) {
            (g.x, g.y) = (x, y);
        }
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
            clock: 0,
            banner: None,
            creator: None,
            emote: None,
            line: Vec::new(),
            scene_save: None,
            battle_after: None,
            ground: Default::default(),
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

/// Set once the start's `first_battle` scene has played (or a game has no need of it).
pub const FIRST_BATTLE_SEEN: &str = "first_battle_seen";
/// Set once the start's `first_defeat` scene has begun.
pub const FIRST_DEFEAT_SEEN: &str = "first_defeat_seen";
/// Only in a game saved before the end of that scene: loading it plays the scene.
pub const FIRST_DEFEAT_DUE: &str = "first_defeat_due";

/// A battle decided on and waiting for a scene in front of it to close.
pub struct Pending {
    pub scene: String,
    pub enemies: Vec<String>,
    pub win_flag: Option<String>,
    pub backdrop: Option<String>,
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
    Controls(Box<controls::Controls>),
}

impl Mode {
    /// Full-screen modes hide everything below them.
    fn opaque(&self) -> bool {
        match self {
            Mode::Title(_) | Mode::Explore | Mode::Battle(_) => true,
            Mode::Create(c) => !c.in_story(),
            Mode::Card(c) => c.kind.full_screen(),
            Mode::Talk(t) => t.full_screen(),
            Mode::Slots(s) => s.full_screen,
            Mode::Settings(s) => s.full_screen,
            Mode::AiSettings(s) => s.full_screen,
            Mode::Controls(c) => c.full_screen,
            _ => false,
        }
    }

    fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        match self {
            Mode::Title(t) => t.key(app, act),
            Mode::Create(c) => c.key(app, act, key),
            Mode::Slots(s) => s.key(app, act),
            Mode::Explore => explore::key(app, act, key),
            // Any key goes straight past a new game's prelude, but not the repeats of one
            // still held from the title.
            Mode::Talk(t) if t.in_prelude() => {
                if key.kind != crate::key::KeyEventKind::Repeat {
                    t.skip_prelude();
                }
                Flow::Stay
            }
            Mode::Talk(t) => t.key(app, act),
            Mode::Menu(m) => m.key(app, act),
            Mode::Shop(s) => s.key(app, act),
            Mode::Prompt(p) => p.key(app, act),
            Mode::Battle(b) => b.key(app, act),
            Mode::Card(c) => c.key(app, act),
            Mode::Settings(s) => s.key(app, act),
            Mode::AiSettings(s) => s.key(app, act, key),
            Mode::Controls(c) => c.key(app, act, key),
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
            Mode::Controls(c) => c.draw(app, buf, area),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    /// Small window over the current screen.
    Notice,
    Help,
    /// The keys to play, once, when a new game first reaches the map.
    Guide,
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
                    // The scene the battle was in is over: what is saved is the waking.
                    s.scene_save = None;
                    let line = s.g.wake_after_defeat(content);
                    s.field = Field::enter(&s.g.map, &s.g, content);
                    s.walk = None;
                    follow::regroup(s);
                    s.g.say(line);
                }
                let first = first_defeat(app);
                app.reset_to_explore();
                app.autosave(true);
                let msgs = app.messages();
                // The words on waking first, the scene of the first defeat after them.
                if let Some(t) = first {
                    app.queue.push(Mode::Talk(Box::new(t)));
                }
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
                        tr("Credits"),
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
                    app.open_talk(|app| Some(talk::Talk::scene(app, &id)));
                }
                Flow::Close
            }
            // Read once: it does not come back, in this game or the next.
            CardKind::Guide => {
                let mut s = app.ctx.settings.clone();
                s.guide_seen = true;
                app.set_settings(s);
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
            lines.push(Line::styled(tr("Press Enter"), t.dim()).centered());
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(inner, buf);
    }
}

/// Who made the game: the second line of both credits, under the name.
pub fn creator() -> String {
    trf("Created by {name}", &[("name", "Tommaso G. Bredariol")])
}

/// How the game is made, true for the build that shows it.
fn built() -> &'static str {
    tr("Built in Rust. Text panels drawn with Ratatui.")
}
#[cfg(target_arch = "wasm32")]
fn how() -> &'static str {
    tr("This online version runs in your browser as WebAssembly.")
}
#[cfg(not(target_arch = "wasm32"))]
fn how() -> &'static str {
    tr("Saves kept with SQLite. Optional dialogue by a local model.")
}

/// The game's name, as on the title.
fn game_name() -> &'static str {
    tr("Code2Quest: The Eternal Codex")
}

/// Credits from the title screen.
pub fn title_credits() -> Vec<String> {
    vec![
        game_name().into(),
        creator(),
        "".into(),
        tr("Story, design, code and pixel art made for this project.").into(),
        tr("No assets from other games.").into(),
        "".into(),
        built().into(),
        how().into(),
        "".into(),
        tr("Free software under the MIT licence.").into(),
    ]
}

/// After waking from the first defeat: the start's `first_defeat` scene, once. A game left
/// before its end, or during the words on waking, plays it when loaded.
fn first_defeat(app: &mut App) -> Option<talk::Talk> {
    let scene = app.ctx.content.start.first_defeat.clone();
    let g = &mut app.session.as_mut()?.g;
    let due = g.flags.remove(FIRST_DEFEAT_DUE);
    if scene.is_empty() || !(g.flags.insert(FIRST_DEFEAT_SEEN.to_string()) || due) {
        return None;
    }
    let mut before = g.clone();
    before.flags.insert(FIRST_DEFEAT_DUE.to_string());
    Some(talk::Talk::scene_from(app, &scene, before))
}

fn credits() -> Vec<String> {
    vec![
        game_name().into(),
        creator(),
        "".into(),
        tr("Design, code, writing and pixel art made for this project.").into(),
        built().into(),
        "".into(),
        tr("The road home goes on. Your journey continues in the Vale:").into(),
        tr("some doors there are still closed, and something old").into(),
        tr("sleeps under the roots.").into(),
        "".into(),
        tr("Thank you for playing.").into(),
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
    /// Direction keys held down right now, most recent last. The page reports releases, so
    /// walking follows the last one directly instead of waiting for the keyboard's repeat,
    /// which some systems never send (macOS press-and-hold on letter keys).
    pub held: Vec<Act>,
    /// The hasten key is held down (see `hurry`).
    pub hasten_held: bool,
    /// Where pixel art goes: images under the text grid.
    pub surface: crate::render::surface::Surface,
    /// What can be clicked on the screen last drawn, and the action a click there presses.
    pub hits: std::cell::RefCell<Vec<(Rect, Act)>>,
    /// What the page should do next, online; it takes it when it reads it.
    pub page_ask: Option<PageAsk>,
    /// A scene change (another map, a battle, the map after it) fading through black.
    fade: Option<Fade>,
}

impl App {
    pub fn new(ctx: Ctx) -> App {
        ctx.enter_lang();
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
            held: Vec::new(),
            hasten_held: false,
            surface: crate::render::surface::Surface::default(),
            hits: std::cell::RefCell::default(),
            page_ask: None,
            fade: None,
        }
    }

    /// Take new settings; the map's name, kept on the field, follows the language.
    pub fn set_settings(&mut self, s: Settings) {
        self.ctx.set_settings(s);
        if let Some(session) = self.session.as_mut() {
            session.field.retitle(&self.ctx.content);
        }
    }

    /// Saves came in from outside (online: the browser's cassette, or an imported file). The
    /// title menu starts again on Continue if there is now something to continue.
    pub fn saves_arrived(&mut self) {
        if let Some(Mode::Title(t)) = self.stack.first_mut() {
            let age = t.age;
            *t = title::Title::new(&self.ctx);
            t.age = age;
        }
    }

    /// Say how an import went: `n` saves taken, -2 for a file too big to read (over
    /// `cassette::MAX_CASSETTE`), or -1 for one that is not a cassette.
    /// `skipped` is how many slots of the file could not be read and were left out.
    pub fn imported(&mut self, n: i32, skipped: usize) {
        let left_out = match skipped {
            0 => String::new(),
            1 => tr("1 could not be read and was left out.").to_string(),
            m => trf(
                "{m} could not be read and were left out.",
                &[("m", &m.to_string())],
            ),
        };
        self.toast(
            match n {
                -2 => tr("That file is too big to be a save.").to_string(),
                n if n < 0 => {
                    tr("That file is not a Code2Quest save. Nothing was changed.").to_string()
                }
                0 if skipped > 0 => {
                    tr("No save in that file could be read. Nothing was changed.").to_string()
                }
                0 => tr("That file holds no saves. Nothing was changed.").to_string(),
                1 => format!("{} {left_out}", tr("1 save imported.")),
                n => format!(
                    "{} {left_out}",
                    trf("{n} saves imported.", &[("n", &n.to_string())])
                ),
            }
            .trim_end()
            .to_string(),
        );
    }

    pub fn key(&mut self, key: KeyEvent) {
        use crate::key::KeyEventKind;
        self.ctx.enter_lang();
        if key.kind == KeyEventKind::Release {
            self.release(key);
            return;
        }
        if is_force_quit(&key) {
            self.save_and_quit();
            return;
        }
        let act = self.ctx.keys.action(&key);
        if act == Some(Act::Hasten) {
            self.hasten_held = true;
        }
        if let Some(a) = act
            && key.kind == KeyEventKind::Press
            && explore::dir_of(act).is_some()
        {
            self.held.retain(|h| *h != a);
            self.held.push(a);
        }
        self.with_top(|m, app| m.key(app, act, &key));
    }

    /// A key went up.
    fn release(&mut self, mut key: KeyEvent) {
        key.kind = crate::key::KeyEventKind::Press;
        let Some(act) = self.ctx.keys.action(&key) else {
            return;
        };
        if act == Act::Hasten {
            self.hasten_held = false;
        }
        if self.held.contains(&act) {
            self.held.retain(|h| *h != act);
            // With no direction left down, the hero stops on the tile it stands on.
            if self.held_dir().is_none()
                && let Some(s) = self.session.as_mut()
            {
                explore::let_go(s);
            }
            // A step queued by this key must not outlast it.
            if let Some(s) = self.session.as_mut()
                && s.queued == explore::dir_of(Some(act))
            {
                s.queued = None;
            }
        }
    }

    /// The direction being held: the last direction key still down.
    pub fn held_dir(&self) -> Option<Dir> {
        explore::dir_of(self.held.last().copied())
    }

    /// The window lost the focus: a key let go elsewhere never reports its release.
    pub fn keys_lost(&mut self) {
        self.held.clear();
        self.hasten_held = false;
        if let Some(s) = self.session.as_mut() {
            explore::let_go(s);
        }
    }

    /// A click on cell (`x`, `y`): whatever can be clicked there on the screen last drawn
    /// does what its key does. Anywhere else a click does nothing.
    pub fn click(&mut self, x: u16, y: u16) {
        let act = self
            .hits
            .borrow()
            .iter()
            .find(|(r, _)| r.contains((x, y).into()))
            .map(|(_, a)| *a);
        if let Some(a) = act {
            self.press(a);
        }
    }

    /// Press a game action (scripted input for tests and screenshots).
    pub fn press(&mut self, act: Act) {
        self.ctx.enter_lang();
        let key = KeyEvent::from(crate::key::KeyCode::Null);
        self.with_top(|m, app| m.key(app, Some(act), &key));
    }

    /// How many times faster the game runs: the best hourglass in the bag while the hasten
    /// key is held, on the map, in a conversation or in a battle; otherwise 1. Menus never
    /// hurry. Nothing of it is saved.
    pub fn hurry(&self) -> u32 {
        let Some(s) = self.session.as_ref().filter(|_| self.hasten_held) else {
            return 1;
        };
        if !matches!(
            self.stack.last(),
            Some(Mode::Explore | Mode::Talk(_) | Mode::Battle(_))
        ) {
            return 1;
        }
        let content = &self.ctx.content;
        s.g.inventory
            .iter()
            .filter(|(_, n)| **n > 0)
            .filter_map(|(id, _)| content.items.get(id))
            .map(|i| i.hasten)
            .max()
            .unwrap_or(0)
            .max(1)
    }

    /// One frame of real time: the time played counts it once, and the game moves on by
    /// `hurry` steps.
    pub fn tick(&mut self) {
        // The time played starts with the opening itself, not with a new game's prelude.
        let prelude = matches!(self.stack.last(), Some(Mode::Talk(t)) if t.in_prelude());
        if let Some(s) = self.session.as_mut().filter(|_| !prelude) {
            s.frames += 1;
            if s.frames % FPS == 0 {
                s.g.play_seconds += 1;
            }
        }
        for _ in 0..self.hurry() {
            self.step();
        }
    }

    /// One step of the game: what a frame does at normal speed.
    fn step(&mut self) {
        self.ctx.enter_lang();
        self.frame += 1;
        if self.closing() {
            let f = self.fade.as_ref().expect("a fade is closing");
            if self.frame - f.since < u64::from(f.frames) {
                return;
            }
            self.cut();
        }
        self.with_top(|m, app| m.tick(app));
        self.open_chapter();
        self.world_step();
        self.ai_step();
        // A note that arrives during a story frame waits for the scene to end.
        if self.in_frame() {
            let until = self.frame + FPS * 3;
            if let Some((_, u)) = self.toast.as_mut() {
                *u = until;
            }
        } else if self
            .toast
            .as_ref()
            .is_some_and(|(_, until)| *until < self.frame)
        {
            self.toast = None;
        }
    }

    /// A story frame fills the screen under whatever is open on top of it.
    fn in_frame(&self) -> bool {
        self.stack
            .iter()
            .rev()
            .find(|m| m.opaque())
            .is_some_and(|m| matches!(m, Mode::Talk(_)))
    }

    fn with_top(&mut self, f: impl FnOnce(&mut Mode, &mut App) -> Flow) {
        // While the screen goes dark nothing moves and no key counts.
        if self.closing() {
            return;
        }
        let Some(mut top) = self.stack.pop() else {
            self.quit = true;
            return;
        };
        let battle = matches!(top, Mode::Battle(_));
        let flow = f(&mut top, self);
        if battle && !matches!(flow, Flow::Stay) && self.ctx.settings.effects && !self.reset {
            // A battle that is over stays on screen while it goes dark; the map comes after.
            let opened = std::mem::take(&mut self.queue);
            self.stack.push(top);
            self.fade_out(BATTLE_FADE_OUT_FRAMES, Cut::Leave(flow, opened));
            return;
        }
        let reset = std::mem::take(&mut self.reset);
        if reset {
            // A scene cut short leaves nobody on stage.
            if let Some(s) = self.session.as_mut() {
                s.field.staged.clear();
            }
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

    pub fn draw(&self, f: &mut Frame) {
        let area = f.area();
        self.render(f.buffer_mut(), area);
    }

    pub fn render(&self, buf: &mut Buffer, area: Rect) {
        self.ctx.enter_lang();
        let t = &self.ctx.theme;
        self.hits.borrow_mut().clear();
        buf.set_style(area, t.base());
        let start = self.stack.iter().rposition(|m| m.opaque()).unwrap_or(0);
        // Windows over the field open over the map, never over the sidebar.
        let mut room = area;
        let dark = self.talk_darkness();
        for (k, m) in self.stack[start..].iter().enumerate() {
            if dark.is_some() && matches!(m, Mode::Card(_)) {
                // A card waiting under the scene shows once the picture is back.
                continue;
            }
            if k > 0 && matches!(m, Mode::Menu(_) | Mode::Shop(_)) {
                // The world behind the menu and the shop sinks back.
                self.surface.dim(room, DIM_BEHIND);
                crate::ui::dim_cells(buf, room, DIM_BEHIND);
            }
            m.draw(self, buf, room);
            if matches!(m, Mode::Explore) {
                room = view::layout(area, self.ctx.settings.panel).0;
            }
        }
        // A scene's fade darkens the whole screen, the panel beside the map too.
        if let Some(d) = dark {
            self.surface.dim(area, d);
            crate::ui::dim_cells(buf, area, d);
        }
        // A note at the top of the scene, clear of the panel beside it.
        let hidden = dark.is_some() || self.in_frame();
        if let Some((text, _)) = self.toast.as_ref().filter(|_| !hidden) {
            let w = (text.chars().count() as u16 + 4).min(room.width);
            let rect = Rect::new(
                room.x + (room.width - w) / 2,
                room.y + u16::from(room.height > 12),
                w,
                3.min(room.height),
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
            .filter(|q| !q.untold)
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
        // Flags set for a while clear when their time is up, and the map follows: patches go
        // back, and people walk to wherever they stand without them.
        if s.g.flags_due() {
            let was = s.g.clone();
            s.g.expire_flags();
            s.field.change_phase(&was, &s.g, content);
        }
        let phase = s.g.time.phase();
        if phase != s.phase {
            let before = std::mem::replace(&mut s.phase, phase);
            // The game a minute ago, if the clock only ticked over: then people walk to their
            // new places. After a longer jump (a night at the inn) they are simply there.
            let mut was = s.g.clone();
            was.time = crate::game::GameTime(s.g.time.0.saturating_sub(1));
            if was.time.phase() == before {
                s.field.change_phase(&was, &s.g, content);
            } else {
                s.field.refresh(&s.g, content);
            }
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
            Some((word, reason)) => trf(
                "{name} is {word}: \"{reason}\"",
                &[("name", &d.name), ("word", word), ("reason", reason)],
            ),
            None => trf(
                "{name} is {word}.",
                &[
                    ("name", &d.name),
                    ("word", crate::ai::tasks::fallback_reaction(&d.personality)),
                ],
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
            let p = crate::ai::tasks::narrate(&s.g, &self.ctx.content, &c.text, &place);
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

    /// Start a game: the map and its opening scene. Only a new game has one, and it plays
    /// the scene's prelude first.
    pub fn begin(&mut self, mut g: GameState, opening: Option<String>) {
        // A story begun again elsewhere: the scene that says so.
        let restart = self.ctx.content.restart_for(g.layout, &g.map, &g.flags);
        let restart = restart.map(|r| r.scene.clone()).filter(|s| !s.is_empty());
        for note in crate::field::settle(&mut g, &self.ctx.content) {
            tracing::warn!("loaded game moved: {note}");
        }
        g.catch_up_chapters(&self.ctx.content);
        g.wear_class_sprite(&self.ctx.content);
        self.ai.summaries.clear();
        self.ai.tales.clear();
        self.ai_warm = true;
        let s = Session::new(g, &self.ctx.content);
        self.session = Some(s);
        self.stack.clear();
        self.reset = false;
        self.queue.push(Mode::Explore);
        if let Some(scene) = opening {
            self.open_talk(|app| {
                let mut t = talk::Talk::scene(app, &scene);
                t.open_at_once(app);
                t.open_with_prelude(app);
                Some(t)
            });
        } else if let Some(scene) = restart {
            self.open_talk(|app| {
                let mut t = talk::Talk::scene(app, &scene);
                t.open_at_once(app);
                Some(t)
            });
        } else if self.first_defeat_due() {
            self.open_talk(|app| {
                let mut t = first_defeat(app)?;
                t.open_at_once(app);
                Some(t)
            });
        }
    }

    fn first_defeat_due(&self) -> bool {
        let s = self.session.as_ref();
        s.is_some_and(|s| s.g.flags.contains(FIRST_DEFEAT_DUE))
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
                    self.fight(enemies, win_flag, backdrop);
                    blocking = true;
                }
                Request::Scene(id) => {
                    self.open_talk(|app| Some(talk::Talk::scene(app, &id)));
                    blocking = true;
                }
                Request::Create(what) => {
                    let c = title::Create::for_story(self, &what);
                    self.queue.push(Mode::Create(Box::new(c)));
                    blocking = true;
                }
                Request::Appear(npc, at) => {
                    if let Some(s) = self.session.as_mut() {
                        let player = s.player_tiles();
                        s.field.appear(&npc, at, &player);
                    }
                }
                Request::Walk(npc, spot) => {
                    let content = &self.ctx.content;
                    if let Some(s) = self.session.as_mut() {
                        let to = match spot {
                            Spot::At(x, y) => (x, y),
                            Spot::Front { ahead, side } => {
                                let (fx, fy) = s.g.facing.delta();
                                // Their right: a quarter turn clockwise on screen.
                                (
                                    s.g.x + fx * ahead - fy * side,
                                    s.g.y + fy * ahead + fx * side,
                                )
                            }
                        };
                        let player = s.player_tiles();
                        if !s.field.walk_to(&npc, to, &player, content) {
                            tracing::warn!("walk:{npc}: they are not on {}", s.field.map_id);
                        }
                    }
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

    /// A scene closed. Whoever it had on stage walks to where they belong now (a story spot,
    /// or out of the door to another map), as when the time of day turns, from where the
    /// game was before the scene. `guarded`: the game kept in `scene_save` is that scene's.
    pub fn scene_over(&mut self, guarded: bool) {
        let content = &self.ctx.content;
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let was = if guarded { s.scene_save.take() } else { None };
        if s.field.staged.is_empty() && was.is_none() {
            return;
        }
        let was = was.unwrap_or_else(|| s.g.clone());
        s.field.end_scene(&was, &s.g, content);
    }

    /// Go dark over `frames`, then make the change. Only called with effects on.
    fn fade_out(&mut self, frames: u32, cut: Cut) {
        self.fade = Some(Fade {
            since: self.frame,
            frames,
            cut: Some(cut),
        });
    }

    /// A new scene is on: show it coming out of black, unless effects are off. Only the
    /// drawing waits; the game and the keys go on at once.
    fn fade_in(&mut self, frames: u32) {
        self.fade = self.ctx.settings.effects.then_some(Fade {
            since: self.frame,
            frames,
            cut: None,
        });
    }

    /// Whether the screen is going dark before a change; nothing moves meanwhile.
    pub fn closing(&self) -> bool {
        self.fade.as_ref().is_some_and(|f| f.cut.is_some())
    }

    /// The frame the map is drawn at: it stops when the screen starts to go dark, so nothing
    /// in the scene moves while it fades out (trees swaying in the wind, people idling).
    pub fn scene_frame(&self) -> u64 {
        match &self.fade {
            Some(f) if f.cut.is_some() => f.since,
            _ => self.frame,
        }
    }

    /// The screen is dark: make the change it hid, and bring the new scene out of black.
    fn cut(&mut self) {
        let Some(cut) = self.fade.take().and_then(|f| f.cut) else {
            return;
        };
        match cut {
            Cut::Warp(m, x, y) => self.warp(&m, x, y),
            Cut::Battle(b) => {
                self.stack.push(Mode::Battle(b));
                self.fade_in(BATTLE_FADE_IN_FRAMES);
            }
            Cut::Leave(flow, opened) => {
                self.stack.pop();
                if let Flow::Swap(m) = flow {
                    self.stack.push(m);
                }
                self.stack.extend(opened);
                self.fade_in(BATTLE_FADE_IN_FRAMES);
            }
        }
    }

    /// How dark the scene is during a transition, from 0 to 1, eased in and out.
    pub fn darkness(&self) -> Option<f32> {
        let f = self.fade.as_ref()?;
        let since = self.frame - f.since;
        if since >= u64::from(f.frames) {
            // Out of black and done; a fade to black holds dark until its change.
            return f.cut.is_some().then_some(1.0);
        }
        let eased = ease(since as f32 / f.frames as f32);
        Some(if f.cut.is_some() { eased } else { 1.0 - eased })
    }

    /// How dark the talk on top has the whole screen, while it fades.
    pub fn talk_darkness(&self) -> Option<f32> {
        match self.stack.last() {
            Some(Mode::Talk(t)) => t.darkness(self),
            _ => None,
        }
    }

    /// The map changed under a frame or in the dark: it needs no coming out of black.
    fn drop_fade_in(&mut self) {
        self.fade.take_if(|f| f.cut.is_none());
    }

    /// Draw the scene's part of a transition over its canvas.
    pub fn fade_scene(&self, c: &mut crate::render::Canvas) {
        if let Some(d) = self.darkness() {
            c.tint(crate::ui::INK, d);
        }
    }

    pub fn start_battle(
        &mut self,
        enemies: Vec<String>,
        win_flag: Option<String>,
        backdrop: Option<String>,
    ) {
        if let Some(b) = battle::BattleUi::new(self, &enemies, win_flag, backdrop) {
            if self.ctx.settings.effects {
                self.fade_out(BATTLE_FADE_OUT_FRAMES, Cut::Battle(Box::new(b)));
            } else {
                self.queue.push(Mode::Battle(Box::new(b)));
            }
        }
    }

    /// Open a talk under whatever it opens itself. One that begins with a battle, a shop or
    /// another scene asks for it while it is being made: that goes on top, and the talk goes
    /// on only once it is over.
    pub fn open_talk(&mut self, make: impl FnOnce(&mut App) -> Option<talk::Talk>) {
        let at = self.queue.len();
        if let Some(t) = make(self) {
            self.queue.insert(at, Mode::Talk(Box::new(t)));
        }
    }

    /// A battle the game has decided on (a random encounter, a story's `battle:`). Before
    /// the very first one the start's `first_battle` scene plays, once; the same battle
    /// starts when it closes. `start_battle` itself never stops for the scene.
    pub fn fight(
        &mut self,
        enemies: Vec<String>,
        win_flag: Option<String>,
        backdrop: Option<String>,
    ) {
        let scene = self.ctx.content.start.first_battle.clone();
        if let Some(s) = self.session.as_mut()
            && !scene.is_empty()
            && s.g.flags.insert(FIRST_BATTLE_SEEN.to_string())
        {
            s.battle_after = Some(Pending {
                scene: scene.clone(),
                enemies,
                win_flag,
                backdrop,
            });
            let t = talk::Talk::scene(self, &scene);
            self.queue.push(Mode::Talk(Box::new(t)));
            return;
        }
        self.start_battle(enemies, win_flag, backdrop);
    }

    /// The scene `id` closed: the battle waiting behind it, if any, begins.
    pub fn battle_after_scene(&mut self, id: &str) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if s.battle_after.as_ref().is_some_and(|p| p.scene == id) {
            let p = s.battle_after.take().expect("checked above");
            self.start_battle(p.enemies, p.win_flag, p.backdrop);
        }
    }

    /// Walk off to another map: the screen goes dark first, unless effects are off.
    pub fn walk_to(&mut self, map: &str, x: i32, y: i32) {
        let other = self.session.as_ref().is_some_and(|s| s.g.map != map);
        if other && self.ctx.settings.effects {
            self.fade_out(FADE_OUT_FRAMES, Cut::Warp(map.to_string(), x, y));
        } else {
            self.warp(map, x, y);
        }
    }

    /// Move the party to another map (or another spot on this one).
    pub fn warp(&mut self, map: &str, x: i32, y: i32) {
        let content = &self.ctx.content;
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let changed = s.g.map != map;
        // Arriving in another place hangs out its banner; the rooms of one place share it.
        let place = |m: &str| content.maps.get(m).and_then(|d| d.def.place.clone());
        if changed {
            let (from, to) = (place(&s.g.map), place(map));
            s.banner = match to {
                Some(p) if from.as_ref() != Some(&p) => Some(banner::Banner::new(&p)),
                _ => None,
            };
        }
        // Into a travelling merchant's camp: whose tent it was, and when it was pitched.
        let camp = content.nomads.as_ref().is_some_and(|n| n.camp_map(map));
        if changed
            && camp
            && let Some(t) = s.field.tent_at(s.g.x, s.g.y)
        {
            s.g.nomad_visit = Some(crate::game::NomadVisit {
                merchant: t.merchant.clone(),
                k: t.k,
            });
        }
        s.g.map = map.to_string();
        if changed || s.field.map_id != map {
            s.field = Field::enter(map, &s.g, content);
        }
        // Out of it, once the map outside has kept the tent the party left by.
        if changed && !camp {
            s.g.nomad_visit = None;
        }
        let (x, y) = s.field.resolve_pos((x, y));
        s.g.x = x;
        s.g.y = y;
        if let Some(d) = s.field.off_a_stair(content, (x, y)) {
            s.g.facing = d;
        }
        s.walk = None;
        s.queued = None;
        follow::regroup(s);
        s.g.encounter_meter = 0.0;
        s.g.note("visit", map, content);
        if changed {
            self.autosave(false);
            self.fade_in(FADE_IN_FRAMES);
        }
    }

    /// Whether the player could save from the menu now: a game is on the map, with nothing
    /// over it but the menu and its pages (no battle, dialogue, scene, shop or card, and
    /// nothing about to open).
    pub fn can_save(&self) -> bool {
        self.session.is_some()
            && self.queue.is_empty()
            && !self.reset
            && matches!(self.stack.first(), Some(Mode::Explore))
            && self.stack[1..]
                .iter()
                .all(|m| matches!(m, Mode::Menu(_) | Mode::Settings(_) | Mode::AiSettings(_)))
    }

    /// The page is going away (online: the tab is hidden or closed). Write the autosave slot
    /// now if the player could save; otherwise leave it as it is.
    pub fn save_on_leave(&mut self) {
        if self.can_save() {
            self.autosave(true);
        }
    }

    /// Save the game in progress, if any, and stop: Ctrl+C, or a signal to the process.
    pub fn save_and_quit(&mut self) {
        self.autosave(true);
        self.quit = true;
    }

    /// Write the autosave slot. `force` ignores the time gap.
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
        let g = s.scene_save.as_ref().unwrap_or(&s.g);
        match store.save(0, g, &location) {
            Ok(()) => {
                s.last_autosave = now.max(1);
                if let Err(e) = store.backup(600) {
                    tracing::warn!("backup failed: {e}");
                }
            }
            Err(e) => {
                tracing::error!("autosave failed: {e}");
                self.toast(trf(
                    "Autosave failed: {error}",
                    &[("error", &e.to_string())],
                ));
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
            assert_eq!(lines[1], creator());
            let all = lines.join(" ").to_lowercase();
            assert!(
                !all.contains("claude") && !all.contains("generated"),
                "{all}"
            );
        }
    }
}
