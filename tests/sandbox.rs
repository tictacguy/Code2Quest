//! The game writes only inside its own folder (C2Q_HOME, or the one it is given). This file is
//! its own test binary, so it can point HOME and friends at an empty sandbox for the whole
//! process and then check that nothing appeared there.

use code2quest::app::{App, Ctx, Mode, title};
use code2quest::input::Act;
use code2quest::render::term::{Caps, ColorMode};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::path::{Path, PathBuf};
use std::process::Command;

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.push(p.clone());
                out.extend(files_under(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}

#[test]
fn nothing_is_written_outside_the_game_folder() {
    let root = std::env::temp_dir().join(format!("c2q-sandbox-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let home = root.join("home");
    let game = root.join("game");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&game).unwrap();
    // SAFETY: this is the only test in this binary, so no other thread reads the environment.
    unsafe {
        for var in [
            "HOME",
            "USERPROFILE",
            "XDG_DATA_HOME",
            "XDG_CONFIG_HOME",
            "APPDATA",
        ] {
            std::env::set_var(var, &home);
        }
        std::env::set_var("C2Q_HOME", &game);
        // No model either: tests never reach a server, not even a local one.
        std::env::set_var("C2Q_AI", "off");
    }

    // The library: boot, create a hero, play a little, change settings, save, back up.
    let caps = Caps {
        color: ColorMode::TrueColor,
        unicode: true,
    };
    let mut app = App::new(Ctx::boot(caps, Some(game.clone())).unwrap());
    app.ai = code2quest::app::ai::AiHost::start(app.ctx.dir.as_deref());
    let c = title::Create::new(&app);
    app.stack = vec![Mode::Create(Box::new(c))];
    app.key(KeyEvent::from(KeyCode::Enter));
    for _ in 0..200 {
        app.press(Act::Confirm);
        app.tick();
    }
    let s = app.ctx.settings.clone();
    app.ctx.set_settings(s);
    let cfg = app.ai.cfg.clone();
    app.ai.reconfigure(cfg, Some(&game));
    code2quest::app::menu::save_to(&mut app, 2);
    app.autosave(true);
    drop(app);

    // The program itself, as far as it runs without a terminal.
    let exe = env!("CARGO_BIN_EXE_code2quest");
    for args in [&["--version"][..], &["--check"][..], &["--help"][..]] {
        let out = Command::new(exe).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?} failed");
    }

    let stray = files_under(&home);
    assert!(
        stray.is_empty(),
        "written outside the game folder: {stray:?}"
    );
    assert!(
        game.join("saves.db").exists(),
        "the saves are in the game folder"
    );
    let _ = std::fs::remove_dir_all(&root);
}
