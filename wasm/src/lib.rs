//! Code2Quest in a browser tab, for the online version. The page (`site/app.js`) calls these
//! functions: it hands over messages in the same JSON as the local server gets, ticks the
//! game, and draws the frame messages it gets back with the same code. Saves and settings
//! stay in the browser: the page keeps them as one JSON text, the cassette
//! (`persistence::cassette`), hands it back with `c2q_restore` when it starts and writes it
//! down again whenever `c2q_saved` gives a new one. Nothing leaves the page unless the player
//! exports the saves.
//!
//! The interface is plain WebAssembly exports, with no generated JavaScript: the page writes
//! a message into the buffer `c2q_inbox` returns and reads a frame from `c2q_frame_ptr`.

use code2quest::app::{App, Ctx, Settings};
use code2quest::lang::Lang;
use code2quest::persistence::Store;
use code2quest::persistence::cassette::{MAX_CASSETTE, Restored, Shelf};
use code2quest::web::Screen;
use code2quest::web::proto::{MAX_INPUT, parse_input};
use std::cell::RefCell;

struct Game {
    app: App,
    screen: Screen,
    inbox: Vec<u8>,
    frame: Vec<u8>,
    /// The last cassette handed out by `c2q_saved`, and the settings written in it.
    out: Vec<u8>,
    written: Settings,
}

thread_local! {
    static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
}

fn with_game<T>(default: T, f: impl FnOnce(&mut Game) -> T) -> T {
    GAME.with(|g| g.borrow_mut().as_mut().map(f).unwrap_or(default))
}

/// Load the content and show the title screen. `italian` is 1 when the browser's language is
/// Italian: the game starts in it, and the player can change it in the settings for the rest
/// of the visit. Returns 1, or 0 if the content does not load.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_start(italian: u32) -> u32 {
    let Ok(mut ctx) = Ctx::boot(None) else {
        return 0;
    };
    ctx.set_system_lang(if italian == 1 { Lang::It } else { Lang::En });
    ctx.store = Some(Store::default());
    let written = ctx.settings.clone();
    let app = App::new(ctx);
    GAME.with(|g| {
        *g.borrow_mut() = Some(Game {
            app,
            screen: Screen::new(),
            inbox: vec![0; MAX_INPUT],
            frame: Vec::new(),
            out: Vec::new(),
            written,
        })
    });
    1
}

/// Make room in the inbox for a cassette of `len` bytes, and return where to write it; null
/// for a text longer than `MAX_CASSETTE` (5 MiB), which is not read.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_reserve(len: u32) -> *mut u8 {
    with_game(std::ptr::null_mut(), |g| {
        let len = len as usize;
        if len > MAX_CASSETTE {
            return std::ptr::null_mut();
        }
        if g.inbox.len() < len {
            g.inbox.resize(len, 0);
        }
        g.inbox.as_mut_ptr()
    })
}

/// The cassette of `len` bytes in the inbox, or -2 for a text over `MAX_CASSETTE` and -1 for
/// one that is not a cassette.
fn read(g: &Game, len: u32) -> Result<Restored, i32> {
    let len = len as usize;
    if len > MAX_CASSETTE {
        return Err(-2);
    }
    let text = g
        .inbox
        .get(..len)
        .and_then(|b| std::str::from_utf8(b).ok())
        .ok_or(-1)?;
    Shelf::read(text, &g.app.ctx.content).map_err(|_| -1)
}

/// Put a cassette's slots over the ones with the same number and take its settings. Returns
/// how many slots it brought.
fn take(app: &mut App, restored: Restored) -> usize {
    let n = match app.ctx.store.as_mut() {
        Some(store) => store.shelf.merge(restored.shelf),
        None => 0,
    };
    if let Some(over) = restored.settings {
        let s = app.ctx.settings.merged(&over);
        app.set_settings(s);
    }
    app.saves_arrived();
    n
}

/// Take the browser's own cassette of `len` bytes in the inbox, right after `c2q_start` and
/// before anything can save. Slots it cannot read are kept as they were and written back.
/// Returns how many slots it brought, -2 for a text over `MAX_CASSETTE`, or -1 for one that
/// is not a cassette; those change nothing.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_restore(len: u32) -> i32 {
    with_game(-1, |g| match read(g, len) {
        Ok(restored) => take(&mut g.app, restored) as i32,
        Err(code) => code,
    })
}

/// Import the cassette file of `len` bytes in the inbox, and tell the player how it went.
/// Its slots go over the ones with the same number; slots it cannot read are left out and
/// counted. A file with no slot to take changes nothing, settings included. Returns what
/// `c2q_restore` would.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_import(len: u32) -> i32 {
    with_game(-1, |g| {
        let restored = match read(g, len) {
            Ok(r) => r.for_import(),
            Err(code) => {
                g.app.imported(code, 0);
                return code;
            }
        };
        let skipped = restored.skipped;
        let n = if restored.shelf.is_empty() {
            0
        } else {
            take(&mut g.app, restored)
        };
        g.app.imported(n as i32, skipped);
        n as i32
    })
}

/// Tell the player that an import failed before the game saw the file: -2 for one the page
/// found too big to read, -1 for one it could not read.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_imported(n: i32) {
    with_game((), |g| g.app.imported(n, 0))
}

/// The tab is being hidden or closed: write the game to the autosave slot (slot 0, never the
/// player's) if the player could save from the menu right now, whatever the time since the
/// last autosave. The page calls `c2q_saved` next.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_autosave() {
    with_game((), |g| g.app.save_on_leave())
}

/// What the player asked of the page, read after each input: 0 nothing, 1 export the saves,
/// 2 import a file. Reading it clears it.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_request() -> u32 {
    with_game(0, |g| g.app.page_ask.take().map_or(0, |a| a as u32))
}

/// After a tick: when the saves or the settings changed since the last call, the length of
/// the new cassette at `c2q_out_ptr`, for the page to keep; otherwise 0.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_saved() -> u32 {
    with_game(0, |g| {
        let ctx = &mut g.app.ctx;
        let Some(store) = ctx.store.as_mut() else {
            return 0;
        };
        let changed = store.shelf.take_dirty() | (ctx.settings != g.written);
        if !changed {
            return 0;
        }
        g.written = ctx.settings.clone();
        g.out = store.shelf.write(&ctx.settings).into_bytes();
        g.out.len() as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn c2q_out_ptr() -> *const u8 {
    with_game(std::ptr::null(), |g| g.out.as_ptr())
}

/// Where the page writes a message of up to `MAX_INPUT` bytes before calling `c2q_input`.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_inbox() -> *mut u8 {
    with_game(std::ptr::null_mut(), |g| g.inbox.as_mut_ptr())
}

/// Act on the message of `len` bytes in the inbox: a key, a click, the window size or a lost
/// focus.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_input(len: u32) {
    with_game((), |g| {
        let len = (len as usize).min(g.inbox.len());
        let Ok(text) = std::str::from_utf8(&g.inbox[..len]) else {
            return;
        };
        if let Some(input) = parse_input(text) {
            g.screen.input(&mut g.app, input);
        }
    })
}

/// Advance the game one tick (1/30 s) once the page has said its size. Returns 1 when the
/// game has ended.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_tick() -> u32 {
    with_game(1, |g| {
        if g.screen.ready() && !g.app.quit {
            g.app.tick();
        }
        u32::from(g.app.quit)
    })
}

/// Draw the game. Returns the length of the frame message at `c2q_frame_ptr`, or 0 when
/// nothing changed.
#[unsafe(no_mangle)]
pub extern "C" fn c2q_frame() -> u32 {
    with_game(0, |g| match g.screen.frame(&g.app) {
        Some(m) => {
            g.frame = m;
            g.frame.len() as u32
        }
        None => 0,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn c2q_frame_ptr() -> *const u8 {
    with_game(std::ptr::null(), |g| g.frame.as_ptr())
}
