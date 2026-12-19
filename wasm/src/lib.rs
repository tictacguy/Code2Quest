//! Code2Quest in a browser tab, for the online version. The page (`site/app.js`) calls these
//! functions: it hands over messages in the same JSON as the local server gets, ticks the
//! game, and draws the frame messages it gets back with the same code. Nothing is saved and
//! nothing leaves the page.
//!
//! The interface is plain WebAssembly exports, with no generated JavaScript: the page writes
//! a message into the buffer `c2q_inbox` returns and reads a frame from `c2q_frame_ptr`.

use code2quest::app::{App, Ctx};
use code2quest::lang::Lang;
use code2quest::web::Screen;
use code2quest::web::proto::{MAX_INPUT, parse_input};
use std::cell::RefCell;

/// What the title screen says instead of offering Continue and Load.
const SAVING_OFF: &str = "Saving is off in the online version.";

struct Game {
    app: App,
    screen: Screen,
    inbox: Vec<u8>,
    frame: Vec<u8>,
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
    ctx.store_error = Some(SAVING_OFF.into());
    let app = App::new(ctx);
    GAME.with(|g| {
        *g.borrow_mut() = Some(Game {
            app,
            screen: Screen::new(),
            inbox: vec![0; MAX_INPUT],
            frame: Vec::new(),
        })
    });
    1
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
