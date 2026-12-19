//! The game clock runs in real time on the map, standing or walking, a day in 22 minutes.
//! It stops in battles and menus, comes back the same from a save, and what hangs on the
//! hour (the sky, the map's layout, shop items with `time:`) follows it.

use code2quest::app::{App, Ctx, DAY_SECONDS, FPS, Mode, demo};
use code2quest::game::DayPhase;
use code2quest::input::Act;
use code2quest::persistence::Store;

/// Frames of one game hour on the map.
const HOUR: u64 = DAY_SECONDS * FPS / 24;

fn village_at(hour: u64) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let s = app.session.as_mut().unwrap();
    s.g.time.advance_to_hour(hour);
    s.clock = 0;
    app
}

fn minutes(app: &App) -> u64 {
    app.session.as_ref().unwrap().g.time.0
}

fn ticks(app: &mut App, n: u64) {
    for _ in 0..n {
        app.tick();
    }
}

#[test]
fn an_hour_passes_standing_still_in_its_real_time() {
    assert_eq!(HOUR, 1650, "55 real seconds a game hour");
    let mut app = village_at(10);
    let t0 = minutes(&app);
    ticks(&mut app, HOUR - 1);
    assert_eq!(minutes(&app) - t0, 59);
    app.tick();
    assert_eq!(minutes(&app) - t0, 60, "one hour, to the frame");
}

#[test]
fn walking_adds_no_time_of_its_own() {
    let mut walked = village_at(10);
    let mut stood = village_at(10);
    for _ in 0..40 {
        walked.press(Act::Right);
        walked.press(Act::Left);
        ticks(&mut walked, 15);
        ticks(&mut stood, 15);
    }
    assert!(
        walked.session.as_ref().unwrap().g.steps > 0,
        "the hero walked"
    );
    assert_eq!(minutes(&walked), minutes(&stood));
}

#[test]
fn the_clock_stops_in_menus_and_battles() {
    let mut app = village_at(10);
    let t0 = minutes(&app);
    app.press(Act::Menu);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    assert!(matches!(app.stack.last(), Some(Mode::Menu(_))));
    ticks(&mut app, HOUR);
    assert_eq!(minutes(&app), t0, "the menu holds the clock");
    app.stack.pop();
    app.start_battle(vec!["bramblehog".into()], None, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    ticks(&mut app, HOUR);
    assert!(matches!(app.stack.last(), Some(Mode::Battle(_))));
    assert_eq!(minutes(&app), t0, "a battle holds the clock");
}

#[test]
fn a_save_comes_back_at_the_same_hour() {
    let mut app = village_at(10);
    ticks(&mut app, HOUR * 3 / 2);
    let g = &app.session.as_ref().unwrap().g;
    let mut store = Store::memory().unwrap();
    store.save(1, g, "test").unwrap();
    let back = store.load(1).unwrap().unwrap();
    assert_eq!(back.time, g.time);
    assert_eq!((back.time.hour(), back.time.minute()), (11, 30));
}

#[test]
fn the_sky_and_the_shops_turn_at_the_hour() {
    let mut app = village_at(17);
    let dusk = vec!["time:dusk".to_string()];
    let check = |app: &App| {
        let s = app.session.as_ref().unwrap();
        s.g.check_all(&dusk, &app.ctx.content)
    };
    ticks(&mut app, HOUR - 1);
    {
        let s = app.session.as_ref().unwrap();
        assert_eq!((s.g.time.hour(), s.g.time.minute()), (17, 59));
        assert_eq!(s.phase, DayPhase::Day);
    }
    assert!(!check(&app), "no dusk item before six");
    app.tick();
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.time.phase(), DayPhase::Dusk, "the sky turns at six");
    assert_eq!(s.phase, DayPhase::Dusk, "the map is laid out for dusk");
    assert!(check(&app), "the dusk item is on sale");
}
