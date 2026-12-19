//! Code2Quest: The Eternal Codex. A turn-based fantasy RPG, played in the browser.

use code2quest::app::{App, Ctx};
use code2quest::persistence::paths::data_dir;

const HELP: &str = "\
Code2Quest: The Eternal Codex

Usage: code2quest [--no-browser | --port N]
       code2quest [--check | --version | --help]

With no options the game opens in your browser. It still runs here: the page
only shows it, on this computer (127.0.0.1) and nowhere else.

  --no-browser  print the address to open instead of opening the browser
  --port N      use this port for the browser page (7473, or a free one, by default)
  --check       load and validate all game content, then exit
  --version     print the version
  --help        show this help

Saves, settings, key bindings and the log live in the data folder
(override with C2Q_HOME).";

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
            match Ctx::boot(None) {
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
                    for w in &c.warnings {
                        println!("warning: {w}");
                    }
                    if let Err(errors) = check_translations(&ctx) {
                        for e in &errors {
                            eprintln!("{e}");
                        }
                        eprintln!("{} translation error(s)", errors.len());
                        std::process::exit(1);
                    }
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
        _ => {}
    }
    let mut open = true;
    let mut port = None;
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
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
    let mut ctx = match Ctx::boot(Some(dir)) {
        Ok(ctx) => ctx,
        Err(errors) => {
            for e in &errors {
                eprintln!("{e}");
            }
            std::process::exit(1);
        }
    };
    ctx.set_system_lang(code2quest::lang::Lang::system());
    if let Err(e) = browser(ctx, port, open) {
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

/// Load the content in every other language too, and say how much is left in English.
fn check_translations(ctx: &Ctx) -> Result<(), Vec<String>> {
    use code2quest::lang::{self, Lang};
    let assets = code2quest::assets::Assets::load().map_err(|e| vec![format!("content: {e}")])?;
    let mut errors = Vec::new();
    for l in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        let path = lang::ui_path(l);
        if let Some(text) = assets.get(&path)
            && let Err(e) = lang::Strings::parse(text)
        {
            errors.push(format!("{path}: {e}"));
        }
        match code2quest::content::Content::load_lang(&assets, &ctx.art, l) {
            Ok(c) if c.untranslated > 0 => println!(
                "warning: {}: {} texts still in English",
                l.code(),
                c.untranslated
            ),
            Ok(_) => println!("{}: every text translated", l.code()),
            Err(e) => errors.extend(e),
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
