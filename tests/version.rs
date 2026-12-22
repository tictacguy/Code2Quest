//! The version the game shows: on the title and for `--version`, with its fourth number.

use code2quest::GAME_VERSION;
use code2quest::app::{App, Ctx, demo};

#[test]
fn the_title_shows_the_version() {
    let app = App::new(Ctx::boot(None).expect("content loads"));
    let buf = demo::render(&app, 160, 45);
    let bottom: String = (0..160).map(|x| buf[(x, 44)].symbol()).collect();
    assert!(
        bottom.trim_end().ends_with("v0.1.2.1"),
        "bottom row: {bottom:?}"
    );
}

#[test]
fn the_version_has_cargos_three_numbers_and_one_more() {
    assert_eq!(GAME_VERSION, "0.1.2.1");
    // Cargo takes only three numbers, so Cargo.toml writes the fourth after a `+`.
    assert_eq!(
        GAME_VERSION,
        env!("CARGO_PKG_VERSION").replace('+', "."),
        "kept in step with Cargo.toml"
    );
    let (_, last) = GAME_VERSION.rsplit_once('.').unwrap();
    assert!(last.parse::<u32>().is_ok());
}

#[test]
fn version_on_the_command_line() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_code2quest"))
        .arg("--version")
        .env("C2Q_AI", "off")
        .output()
        .expect("the game runs");
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "code2quest 0.1.2.1\n");
}
