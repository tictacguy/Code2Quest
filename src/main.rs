//! Code2Quest: The Eternal Codex. A turn-based fantasy RPG for the terminal.

use code2quest::app::{App, Ctx, FPS, frame_writer};
use code2quest::persistence::paths::data_dir;
use code2quest::render::term::Caps;
use ratatui::crossterm::event::{self, Event};
use std::time::{Duration, Instant};

const HELP: &str = "\
Code2Quest: The Eternal Codex

Usage: code2quest [--check | --bench [seconds] | --version | --help]

  --check     load and validate all game content, then exit
  --bench     walk around the village for a few seconds (10 by default) and
              report frame times for this terminal; nothing is saved
  --version   print the version
  --help      show this help

Saves, settings, key bindings and the log live in the data folder
(override with C2Q_HOME). C2Q_COLOR=truecolor|256|16|mono and C2Q_ASCII=1
override terminal detection.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--help" | "-h") => {
            println!("{HELP}");
            return;
        }
        Some("--version" | "-V") => {
            println!("code2quest {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("--check") => {
            match Ctx::boot(Caps::detect(), None) {
                Ok(ctx) => {
                    let c = &ctx.content;
                    println!(
                        "content ok: {} maps, {} NPCs, {} quests, {} enemies, {} items, {} sprites",
                        c.maps.len(),
                        c.npcs.len(),
                        c.quests.len(),
                        c.enemies.len(),
                        c.items.len(),
                        ctx.art.sprites.sprites.len()
                    );
                }
                Err(errors) => {
                    for e in &errors {
                        eprintln!("{e}");
                    }
                    eprintln!("{} content error(s)", errors.len());
                    std::process::exit(1);
                }
            }
            return;
        }
        Some("--bench") => {
            let ctx = match Ctx::boot(Caps::detect(), None) {
                Ok(ctx) => ctx,
                Err(_) => {
                    eprintln!("content errors: run --check");
                    std::process::exit(1);
                }
            };
            let seconds = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10.0);
            match bench(ctx, seconds) {
                Ok(r) => println!("{}", r.summary()),
                Err(e) => {
                    eprintln!("code2quest: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        Some(other) => {
            eprintln!("unknown argument {other:?}\n\n{HELP}");
            std::process::exit(2);
        }
        None => {}
    }

    let dir = data_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("cannot create the data folder {}: {e}", dir.display());
    }
    init_log(&dir);
    let ctx = match Ctx::boot(Caps::detect(), Some(dir)) {
        Ok(ctx) => ctx,
        Err(errors) => {
            for e in &errors {
                eprintln!("{e}");
            }
            std::process::exit(1);
        }
    };
    if let Err(e) = run(ctx) {
        eprintln!("code2quest: {e}");
        std::process::exit(1);
    }
}

fn init_log(dir: &std::path::Path) {
    let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("code2quest.log"))
    else {
        return;
    };
    let _ = tracing_subscriber::fmt()
        .with_writer(std::sync::Mutex::new(file))
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .try_init();
}

/// Ask the terminal for key releases (kitty keyboard protocol) where it supports them, and
/// for focus changes. Returns whether releases will be reported. Both are switched off again
/// on exit and on a panic.
fn keyboard_on() -> bool {
    use ratatui::crossterm::event::{
        EnableFocusChange, KeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    };
    use ratatui::crossterm::execute;
    let mut out = std::io::stdout();
    let _ = execute!(out, EnableFocusChange);
    let releases = matches!(
        ratatui::crossterm::terminal::supports_keyboard_enhancement(),
        Ok(true)
    ) && execute!(
        out,
        PushKeyboardEnhancementFlags(
            KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
        )
    )
    .is_ok();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        keyboard_off();
        hook(info);
    }));
    tracing::info!("key releases reported: {releases}");
    releases
}

fn keyboard_off() {
    use ratatui::crossterm::event::{DisableFocusChange, PopKeyboardEnhancementFlags};
    // Popping when nothing was pushed does nothing.
    let _ = ratatui::crossterm::execute!(
        std::io::stdout(),
        PopKeyboardEnhancementFlags,
        DisableFocusChange
    );
}

/// The scripted walk of `--bench` on the real terminal, which is restored afterwards.
fn bench(ctx: Ctx, seconds: f64) -> std::io::Result<code2quest::app::bench::Report> {
    let terminal = ratatui::try_init()?;
    let size = terminal.size()?;
    drop(terminal);
    let r = code2quest::app::bench::run(ctx, std::io::stdout(), (size.width, size.height), seconds);
    ratatui::restore();
    r
}

fn run(ctx: Ctx) -> std::io::Result<()> {
    // ratatui::init enters raw mode and the alternate screen and installs a panic hook that
    // restores the terminal before the message; the game then draws through its own buffer.
    drop(ratatui::try_init()?);
    let releases = keyboard_on();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(
        frame_writer(std::io::stdout()),
    ))?;
    let mut app = App::new(ctx);
    app.releases = releases;
    app.ai = code2quest::app::ai::AiHost::start(app.ctx.dir.as_deref());
    let frame = Duration::from_millis(1000 / FPS);
    let mut next = Instant::now();
    let result = (|| -> std::io::Result<()> {
        while !app.quit {
            app.draw_to(&mut terminal)?;
            next += frame;
            let now = Instant::now();
            if next < now {
                next = now;
            }
            while event::poll(next.saturating_duration_since(Instant::now()))? {
                match event::read()? {
                    // Releases only come from terminals with the kitty keyboard protocol.
                    Event::Key(k) => app.key(k),
                    // A key let go in another window never reports its release.
                    Event::FocusLost => app.held.clear(),
                    Event::Resize(..) => terminal.autoresize()?,
                    _ => {}
                }
                if app.quit {
                    break;
                }
            }
            app.tick();
        }
        Ok(())
    })();
    keyboard_off();
    ratatui::restore();
    tracing::info!("bye");
    result
}
