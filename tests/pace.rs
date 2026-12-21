//! The walking pace: slower out on the open land than in towns, interiors and dungeons,
//! with no pause between steps when a direction is held and no delay when the party turns
//! where it stands.

use code2quest::app::{App, Ctx, OVERWORLD_STEP_FRAMES, PLACE_STEP_FRAMES, demo};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// The demo party on `map`, at the west end of a row of `len` + 1 free tiles whose north
/// side is blocked, with no battle coming during the test.
fn on_row(map: &str, len: i32) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.warp(map, 0, 0);
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let f = &s.field;
    let free = |x: i32, y: i32| {
        f.walkable(x, y, content, &s.g)
            && !f.npcs.iter().any(|n| {
                (x - n.home.0).abs() <= n.wander + 1 && (y - n.home.1).abs() <= n.wander + 1
            })
    };
    let at = (1..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .find(|&(x, y)| (x..=x + len).all(|tx| free(tx, y)) && !f.walkable(x, y - 1, content, &s.g))
        .unwrap_or_else(|| panic!("no free row with a wall above on {map}"));
    s.g.x = at.0;
    s.g.y = at.1;
    s.g.facing = Dir::Right;
    s.g.encounter_meter = -1e9;
    app
}

fn walking(app: &App) -> bool {
    app.session.as_ref().unwrap().walk.is_some()
}

fn x(app: &App) -> i32 {
    app.session.as_ref().unwrap().g.x
}

/// Frames from a single press until the step is over.
fn one_step(map: &str) -> u32 {
    let mut app = on_row(map, 2);
    let x0 = x(&app);
    app.press(Act::Right);
    assert!(walking(&app), "the step starts on the press, on {map}");
    let mut frames = 0;
    while walking(&app) {
        app.tick();
        frames += 1;
        assert!(frames < 60, "the step never ends on {map}");
    }
    assert_eq!(x(&app), x0 + 1);
    frames
}

#[test]
fn a_step_is_slower_in_the_vale_than_in_town_and_indoors() {
    assert_eq!((OVERWORLD_STEP_FRAMES, PLACE_STEP_FRAMES), (16, 4));
    assert_eq!(
        one_step("vale"),
        OVERWORLD_STEP_FRAMES,
        "a step in the Vale"
    );
    assert_eq!(
        one_step("thornwick"),
        PLACE_STEP_FRAMES,
        "a step in Thornwick"
    );
    assert_eq!(one_step("inn"), PLACE_STEP_FRAMES, "a step in the inn");
}

#[test]
fn a_held_key_walks_town_without_a_pause_between_steps() {
    let mut app = on_row("thornwick", 6);
    let x0 = x(&app);
    app.key(KeyEvent::new_with_kind(
        KeyCode::Char('d'),
        KeyModifiers::NONE,
        KeyEventKind::Press,
    ));
    for i in 0..4 * PLACE_STEP_FRAMES {
        assert!(walking(&app), "standing still on frame {i}");
        app.tick();
    }
    assert_eq!(x(&app) - x0, 5, "one tile per step, back to back");
}

#[test]
fn a_held_key_walks_the_vale_without_a_pause_between_steps() {
    let mut app = on_row("vale", 6);
    let x0 = x(&app);
    let frames = app.session.as_ref().unwrap().step_frames();
    app.key(KeyEvent::new_with_kind(
        KeyCode::Char('d'),
        KeyModifiers::NONE,
        KeyEventKind::Press,
    ));
    for i in 0..4 * frames {
        assert!(walking(&app), "standing still on frame {i}");
        app.tick();
    }
    assert_eq!(x(&app) - x0, 5, "one tile per step, back to back");
}

#[test]
fn turning_against_a_wall_in_the_vale_is_immediate() {
    let mut app = on_row("vale", 1);
    let y0 = app.session.as_ref().unwrap().g.y;
    app.press(Act::Up);
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.facing, Dir::Up, "turned on the press, no frame later");
    assert!(s.walk.is_none(), "the wall stops the step");
    assert_eq!(s.g.y, y0);
    // And the next direction starts a step at once.
    app.press(Act::Right);
    assert!(walking(&app));
}

/// Hold the right key for `frames` frames on the Vale's row, let go, and return how many
/// frames the hero still moves, the tiles it has gone and the steps counted.
fn let_go_after(frames: u32) -> (u32, i32, u64) {
    let mut app = on_row("vale", 4);
    let (x0, steps0) = (x(&app), app.session.as_ref().unwrap().g.steps);
    let right = |kind| KeyEvent::new_with_kind(KeyCode::Char('d'), KeyModifiers::NONE, kind);
    app.key(right(KeyEventKind::Press));
    for _ in 0..frames {
        app.tick();
    }
    app.key(right(KeyEventKind::Release));
    let mut moving = 0;
    while walking(&app) {
        app.tick();
        moving += 1;
        assert!(moving < 60, "the step never ends");
    }
    let steps = app.session.as_ref().unwrap().g.steps - steps0;
    (moving, x(&app) - x0, steps)
}

#[test]
fn letting_go_stops_the_hero_on_the_tile_it_stands_on_at_once() {
    let step = OVERWORLD_STEP_FRAMES;
    // Just into the second step of a held walk: it is taken back, with no step added.
    let (moving, gone, steps) = let_go_after(step + 2);
    assert!(
        moving <= PLACE_STEP_FRAMES,
        "{moving} frames after letting go"
    );
    assert_eq!((gone, steps), (1, 1), "back on the first tile");
    // Past half way into it: the hero is on the next tile, and the step ends there.
    let (moving, gone, steps) = let_go_after(step + step * 3 / 4);
    assert!(
        moving <= PLACE_STEP_FRAMES,
        "{moving} frames after letting go"
    );
    assert_eq!((gone, steps), (2, 2));
    // A tap still takes one step, and ends it at once.
    let (moving, gone, steps) = let_go_after(1);
    assert!(
        moving <= PLACE_STEP_FRAMES,
        "{moving} frames after letting go"
    );
    assert_eq!((gone, steps), (1, 1));
}
