//! Holding a direction: the walk must follow the key, not the keyboard's repeat rate, and stop
//! when the key goes up. Synthetic key events drive the real game in the village.

use code2quest::app::{App, Ctx, demo};
use code2quest::game::state::Dir;
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

/// Put the hero at the west end of a straight cobble road, so a walk to the east does not
/// depend on where the demo happens to stand. The road is `len` + 1 tiles long, and the tile
/// below its second one is free too (a test may turn down there). Every tile is cobble (no
/// encounters, exits or doors) and free to step on. No wandering NPC can reach the road or
/// the rows above and below it, nor the tile below.
fn clear_road(app: &mut App, len: i32) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let f = &s.field;
    let reach = |x: i32, y: i32, margin: i32| {
        f.npcs.iter().any(|n| {
            (x - n.home.0).abs() <= n.wander + margin && (y - n.home.1).abs() <= n.wander + margin
        })
    };
    let clear = |x: i32, y: i32, margin: i32| {
        f.tile(x, y)
            .is_some_and(|t| content.tiles[t].id == "cobble")
            && f.walkable(x, y, content, &s.g)
            && !reach(x, y, margin)
    };
    let at = (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .find(|&(x, y)| (x..=x + len).all(|tx| clear(tx, y, 1)) && clear(x + 1, y + 1, 0))
        .expect("no clear cobble road on the demo map: the input tests need one");
    s.g.x = at.0;
    s.g.y = at.1;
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

/// Frames one step takes on the demo map.
fn pace(app: &App) -> u32 {
    app.session.as_ref().unwrap().step_frames()
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

#[test]
fn a_held_key_walks_at_the_game_pace_without_repeats() {
    // macOS press-and-hold sends no repeats for letter keys: only a press, later a release.
    let mut app = village();
    let frames = pace(&app);
    clear_road(&mut app, 6);
    let start = steps(&app);
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, 4 * frames);
    assert_eq!(steps(&app) - start, 5, "one tile per step, back to back");
    app.key(key('d', KeyEventKind::Release));
    ticks(&mut app, 4 * frames);
    assert_eq!(
        steps(&app) - start,
        4,
        "the step just begun is taken back: the hero stops on the tile it stands on"
    );
    assert!(app.held.is_empty());
}

#[test]
fn repeats_do_not_add_steps_after_the_release() {
    let mut app = village();
    let frames = pace(&app);
    clear_road(&mut app, 6);
    let start = steps(&app);
    app.key(key('d', KeyEventKind::Press));
    for _ in 0..(2 * frames) {
        app.key(key('d', KeyEventKind::Repeat));
        app.tick();
    }
    app.key(key('d', KeyEventKind::Repeat));
    app.key(key('d', KeyEventKind::Release));
    ticks(&mut app, 4 * frames);
    assert_eq!(
        steps(&app) - start,
        2,
        "two whole steps; the one just begun is taken back"
    );
}

#[test]
fn the_newest_held_direction_wins_and_the_older_one_resumes() {
    let mut app = village();
    let frames = pace(&app);
    clear_road(&mut app, 6);
    let (x0, y0) = pos(&app);
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, frames);
    app.key(key('s', KeyEventKind::Press));
    ticks(&mut app, frames);
    let (x1, y1) = pos(&app);
    assert!(y1 > y0, "turned down while right is still held");
    app.key(key('s', KeyEventKind::Release));
    ticks(&mut app, 2 * frames);
    // Back to the right, still held (the hero turns even where a wall stops the step).
    assert_eq!(app.session.as_ref().unwrap().g.facing, Dir::Right);
    assert!(x1 > x0);
    app.key(key('d', KeyEventKind::Release));
    let before = steps(&app);
    ticks(&mut app, 3 * frames);
    assert!(steps(&app) - before <= 1);
}

#[test]
fn losing_focus_forgets_held_keys() {
    let mut app = village();
    let frames = pace(&app);
    app.key(key('d', KeyEventKind::Press));
    ticks(&mut app, frames);
    // What the game loop does on FocusLost.
    app.keys_lost();
    let before = steps(&app);
    ticks(&mut app, 3 * frames);
    assert!(steps(&app) - before <= 1);
}
