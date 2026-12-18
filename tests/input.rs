//! Holding a direction: the walk must follow the key, not the keyboard's repeat rate, and stop
//! when the key goes up. Synthetic key events drive the real game in the village.

use code2quest::app::{App, Ctx, REPEAT_WINDOW, STEP_FRAMES, bench};
use code2quest::game::state::Dir;
use code2quest::render::term::{Caps, ColorMode};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

fn village(releases: bool) -> App {
    let caps = Caps {
        color: ColorMode::TrueColor,
        unicode: true,
    };
    let mut app = bench::village(Ctx::boot(caps, None).expect("content loads"));
    app.releases = releases;
    app
}

fn key(c: char, kind: KeyEventKind) -> KeyEvent {
    KeyEvent::new_with_kind(KeyCode::Char(c), KeyModifiers::NONE, kind)
}

fn steps(app: &App) -> u64 {
    app.session.as_ref().unwrap().g.steps
}

fn pos(app: &App) -> (i32, i32) {
    let g = &app.session.as_ref().unwrap().g;
    (g.x, g.y)
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

#[test]
fn a_held_key_walks_at_the_game_pace_without_repeats() {
    // macOS press-and-hold sends no repeats for letter keys: only a press, later a release.
    let mut app = village(true);
    let start = steps(&app);
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, 4 * STEP_FRAMES);
    assert_eq!(steps(&app) - start, 5, "one tile per step, back to back");
    app.key(key('d', KeyEventKind::Release));
    ticks(&mut app, 4 * STEP_FRAMES);
    assert_eq!(
        steps(&app) - start,
        5,
        "the step under way ends and the walk stops"
    );
    assert!(app.held.is_empty());
}

#[test]
fn repeats_do_not_add_steps_after_the_release() {
    let mut app = village(true);
    let start = steps(&app);
    app.key(key('d', KeyEventKind::Press));
    for _ in 0..(2 * STEP_FRAMES) {
        app.key(key('d', KeyEventKind::Repeat));
        app.tick();
    }
    app.key(key('d', KeyEventKind::Repeat));
    app.key(key('d', KeyEventKind::Release));
    ticks(&mut app, 4 * STEP_FRAMES);
    assert_eq!(
        steps(&app) - start,
        3,
        "two whole steps plus the one under way"
    );
}

#[test]
fn the_newest_held_direction_wins_and_the_older_one_resumes() {
    let mut app = village(true);
    let (x0, y0) = pos(&app);
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, STEP_FRAMES);
    app.key(key('s', KeyEventKind::Press));
    ticks(&mut app, STEP_FRAMES);
    let (x1, y1) = pos(&app);
    assert!(y1 > y0, "turned down while right is still held");
    app.key(key('s', KeyEventKind::Release));
    ticks(&mut app, 2 * STEP_FRAMES);
    // Back to the right, still held (the hero turns even where a wall stops the step).
    assert_eq!(app.session.as_ref().unwrap().g.facing, Dir::Right);
    assert!(x1 > x0);
    app.key(key('d', KeyEventKind::Release));
    let before = steps(&app);
    ticks(&mut app, 3 * STEP_FRAMES);
    assert!(steps(&app) - before <= 1);
}

#[test]
fn without_reported_releases_walking_follows_the_repeats() {
    // Terminals without the kitty protocol: the old behaviour, step by repeat.
    let mut app = village(false);
    let start = steps(&app);
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, 3 * STEP_FRAMES);
    assert_eq!(steps(&app) - start, 1, "no repeats, one step");
    for _ in 0..(3 * STEP_FRAMES) {
        app.key(key('d', KeyEventKind::Press));
        app.tick();
        app.tick();
    }
    assert!(steps(&app) - start >= 6, "repeats keep the walk going");
    assert!(app.held.is_empty(), "nothing is tracked without releases");
}

#[test]
fn losing_focus_forgets_held_keys() {
    let mut app = village(true);
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, STEP_FRAMES);
    // What the game loop does on FocusLost.
    app.keys_lost();
    let before = steps(&app);
    ticks(&mut app, 3 * STEP_FRAMES);
    assert!(steps(&app) - before <= 1);
}

#[test]
fn without_releases_a_steady_repeat_counts_as_held_for_a_short_window() {
    // Terminals without the kitty protocol send repeats as presses, about every 33 ms here.
    let mut app = village(false);
    let start = steps(&app);
    // A tap is one step, and so is a second tap well after it.
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, 3 * STEP_FRAMES);
    assert_eq!(steps(&app) - start, 1);
    assert_eq!(app.held_dir(), None);
    // Held: a press, then repeats every frame.
    let before = steps(&app);
    for _ in 0..(4 * STEP_FRAMES) {
        app.key(key('d', KeyEventKind::Press));
        app.tick();
    }
    assert_eq!(app.held_dir(), Some(Dir::Right));
    let walked = steps(&app) - before;
    assert!(walked >= 4, "walked {walked}");
    // Let go: the window runs out and the walk stops within a step.
    ticks(&mut app, REPEAT_WINDOW as u32 + 1);
    assert_eq!(app.held_dir(), None);
    let stopped = steps(&app);
    ticks(&mut app, 3 * STEP_FRAMES);
    assert!(steps(&app) - stopped <= 1);
}
