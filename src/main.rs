//! Code2Quest: The Eternal Codex. A turn-based fantasy RPG for the terminal.

use code2quest::app::{App, Ctx, FPS};
use code2quest::persistence::paths::data_dir;
use code2quest::render::term::Caps;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::time::{Duration, Instant};

const HELP: &str = "\
Code2Quest: The Eternal Codex

Usage: code2quest [--check | --version | --help]

  --check     load and validate all game content, then exit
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

fn run(ctx: Ctx) -> std::io::Result<()> {
    // ratatui::init installs a panic hook that restores the terminal before the message.
    let mut terminal = ratatui::try_init()?;
    let mut app = App::new(ctx);
    app.ai = code2quest::app::ai::AiHost::start(app.ctx.dir.as_deref());
    let frame = Duration::from_millis(1000 / FPS);
    let mut next = Instant::now();
    let result = (|| -> std::io::Result<()> {
        while !app.quit {
            terminal.draw(|f| app.draw(f))?;
            next += frame;
            let now = Instant::now();
            if next < now {
                next = now;
            }
            while event::poll(next.saturating_duration_since(Instant::now()))? {
                match event::read()? {
                    Event::Key(k) if k.kind != KeyEventKind::Release => app.key(k),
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
    ratatui::restore();
    tracing::info!("bye");
    result
}
