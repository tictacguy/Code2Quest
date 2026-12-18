//! Code2Quest: The Eternal Codex. A turn-based fantasy RPG, played in the browser or in the
//! terminal.

use code2quest::app::{App, Ctx, FPS, MIN_SIZE, frame_writer, render_too_small};
use code2quest::input::is_force_quit;
use code2quest::persistence::paths::data_dir;
use code2quest::render::term::{Caps, ColorMode};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::time::{Duration, Instant};

const HELP: &str = "\
Code2Quest: The Eternal Codex

Usage: code2quest [--terminal | --no-browser | --port N]
       code2quest [--check | --bench [seconds] | --version | --help]

With no options the game opens in your browser. It still runs here: the page
only shows it, on this computer (127.0.0.1) and nowhere else.

  --terminal    play in this terminal instead of the browser
  --no-browser  print the address to open instead of opening the browser
  --port N      use this port for the browser page (7473, or a free one, by default)
  --check       load and validate all game content, then exit
  --bench       walk around the village for a few seconds (10 by default) in this
                terminal and report frame times; nothing is saved
  --version     print the version
  --help        show this help

Saves, settings, key bindings and the log live in the data folder
(override with C2Q_HOME). In the terminal, C2Q_COLOR=truecolor|256|16|mono and
C2Q_ASCII=1 override terminal detection.";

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
        _ => {}
    }
    let mut terminal = false;
    let mut open = true;
    let mut port = None;
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--terminal" => terminal = true,
            "--no-browser" => open = false,
            "--port" => match rest.next().and_then(|p| p.parse::<u16>().ok()) {
                Some(p) if p > 0 => port = Some(p),
                _ => usage("--port needs a number from 1 to 65535"),
            },
            other => usage(&format!("unknown argument {other:?}")),
        }
    }

    let dir = data_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("cannot create the data folder {}: {e}", dir.display());
    }
    init_log(&dir);
    // The browser always shows true colour and every glyph.
    let caps = if terminal {
        Caps::detect()
    } else {
        Caps {
            color: ColorMode::TrueColor,
            unicode: true,
        }
    };
    let ctx = match Ctx::boot(caps, Some(dir)) {
        Ok(ctx) => ctx,
        Err(errors) => {
            for e in &errors {
                eprintln!("{e}");
            }
            std::process::exit(1);
        }
    };
    let result = if terminal {
        run(ctx)
    } else {
        browser(ctx, port, open)
    };
    if let Err(e) = result {
        eprintln!("code2quest: {e}");
        std::process::exit(1);
    }
}

/// A flag raised by Ctrl+C, closing the terminal (SIGHUP) or a shutdown (SIGTERM), so the
/// game can save before it stops. A second Ctrl+C while saving ends the program at once.
fn stop_flag() -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    #[cfg(unix)]
    {
        use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
        use signal_hook::flag;
        for sig in [SIGINT, SIGTERM, SIGHUP] {
            // Registered first, so it sees the flag as it was before this signal.
            let _ = flag::register_conditional_shutdown(sig, 130, stop.clone());
            if let Err(e) = flag::register(sig, stop.clone()) {
                tracing::warn!("cannot watch signal {sig}: {e}");
            }
        }
    }
    stop
}

fn usage(problem: &str) -> ! {
    eprintln!("{problem}\n\n{HELP}");
    std::process::exit(2);
}

/// Serve the game to the browser on this computer and play until it quits.
fn browser(ctx: Ctx, port: Option<u16>, open: bool) -> std::io::Result<()> {
    use code2quest::web;
    let server = web::server::Server::bind(port)?;
    let url = server.url();
    // The address holds this run's token: it is shown here, to the player, and nowhere else.
    println!("Code2Quest is running at\n\n    {url}\n");
    if open {
        match web::open_browser(&url) {
            Ok(()) => println!("It should open in your browser. If not, open the address above."),
            Err(e) => println!("Could not open a browser ({e}): open the address above."),
        }
    } else {
        println!("Open the address above in your browser.");
    }
    println!(
        "Keep this window open while you play. To stop, quit from the game or press \
         Ctrl+C here: either way the game is saved first."
    );
    let stop = stop_flag();
    let mut app = App::new(ctx);
    app.ai = code2quest::app::ai::AiHost::start(app.ctx.dir.as_deref());
    web::play(app, &server, &stop)?;
    println!("Saved. Goodbye.");
    tracing::info!("bye");
    Ok(())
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
    // In raw mode Ctrl+C arrives as a key; this catches a closed terminal or a shutdown.
    let stop = stop_flag();
    let frame = Duration::from_millis(1000 / FPS);
    let mut next = Instant::now();
    // Below the minimum size the game waits behind a notice until the window grows or the
    // player presses Enter.
    let mut small_ok = false;
    let result = (|| -> std::io::Result<()> {
        while !app.quit {
            if stop.load(std::sync::atomic::Ordering::SeqCst) {
                app.save_and_quit();
                break;
            }
            let size = terminal.size()?;
            let small = !small_ok && (size.width < MIN_SIZE.0 || size.height < MIN_SIZE.1);
            if small {
                terminal.draw(|f| {
                    let area = f.area();
                    render_too_small(f.buffer_mut(), area);
                })?;
            } else {
                app.draw_to(&mut terminal)?;
            }
            next += frame;
            let now = Instant::now();
            if next < now {
                next = now;
            }
            while event::poll(next.saturating_duration_since(Instant::now()))? {
                match event::read()? {
                    // Releases only come from terminals with the kitty keyboard protocol.
                    Event::Key(k) if small => {
                        if k.kind == KeyEventKind::Press && k.code == KeyCode::Enter {
                            small_ok = true;
                        } else if is_force_quit(&k.into()) {
                            app.key(k.into());
                        }
                    }
                    Event::Key(k) => app.key(k.into()),
                    // A key let go in another window never reports its release.
                    Event::FocusLost => app.keys_lost(),
                    Event::Resize(..) => terminal.autoresize()?,
                    _ => {}
                }
                if app.quit {
                    break;
                }
            }
            if !small {
                app.tick();
            }
        }
        Ok(())
    })();
    keyboard_off();
    ratatui::restore();
    tracing::info!("bye");
    result
}
