//! Scene transitions: another map, a battle and the map after it come out of black in a
//! short ordered dither. Only the drawing waits: the keys work at once. With effects off
//! there is no transition.

use code2quest::app::{App, Ctx, Mode, REVEAL_FRAMES, Settings, demo};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::render::{Canvas, Rgb};
use code2quest::ui::INK;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

fn village(effects: bool) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.set_settings(Settings {
        effects,
        ..app.ctx.settings.clone()
    });
    // Past any transition the demo itself started.
    for _ in 0..REVEAL_FRAMES {
        app.tick();
    }
    assert_eq!(app.revealing(), None);
    app
}

/// The share of the scene's pixels that are still black, in the largest picture drawn.
fn dark(app: &App) -> f64 {
    let area = Rect::new(0, 0, 160, 45);
    let mut buf = Buffer::empty(area);
    app.render(&mut buf, area);
    let layers = app.surface.take_layers();
    let scene = layers
        .iter()
        .max_by_key(|l| l.canvas.width * l.canvas.height)
        .expect("a scene is drawn");
    let px = &scene.canvas.pixels;
    px.iter().filter(|&&p| p == INK).count() as f64 / px.len() as f64
}

#[test]
fn the_dither_opens_evenly_from_black() {
    let paint = Rgb(200, 120, 40);
    let shown_at = |shown| {
        let mut c = Canvas::new(32, 24, paint);
        c.reveal(shown, 9, INK);
        c.pixels.iter().filter(|&&p| p == paint).count()
    };
    assert_eq!(shown_at(0), 0, "all black at the start");
    assert_eq!(shown_at(9), 32 * 24, "untouched at the end");
    for k in 0..9 {
        // Every 4x4 block opens the same pixels at the same step.
        assert_eq!(shown_at(k) % (8 * 6), 0, "uneven grain at step {k}");
        assert!(shown_at(k) < shown_at(k + 1), "no progress at step {k}");
    }
}

#[test]
fn another_map_comes_out_of_black_and_the_keys_work_at_once() {
    let mut app = village(true);
    let before = dark(&app);
    app.warp("vale", 0, 0);
    assert_eq!(app.revealing(), Some(0));
    assert!(dark(&app) > 0.99, "the new map starts black");
    // The keys are not held back: the hero turns on the press.
    app.session.as_mut().unwrap().g.facing = Dir::Left;
    app.press(Act::Right);
    assert_eq!(app.session.as_ref().unwrap().g.facing, Dir::Right);
    app.tick();
    let half = REVEAL_FRAMES / 2;
    for _ in 1..half {
        app.tick();
    }
    let mid = dark(&app);
    assert!(mid > 0.2 && mid < 0.8, "half way, half dark: {mid}");
    for _ in half..REVEAL_FRAMES {
        app.tick();
    }
    assert_eq!(app.revealing(), None);
    assert!(dark(&app) < before.max(0.2), "fully shown after 0.3 s");
}

#[test]
fn a_battle_and_the_map_after_it_come_out_of_black() {
    let mut app = village(true);
    app.start_battle(vec!["bramblehog".into()], None, None);
    let queued = std::mem::take(&mut app.queue);
    app.stack.extend(queued);
    assert!(matches!(app.stack.last(), Some(Mode::Battle(_))));
    assert_eq!(app.revealing(), Some(0), "the battle starts black");
    assert!(dark(&app) > 0.99);
    for _ in 0..REVEAL_FRAMES {
        app.tick();
    }
    assert_eq!(app.revealing(), None);
    // Fight, first target, confirm, read the results, until a key closes the battle.
    let in_battle = |app: &App| matches!(app.stack.last(), Some(Mode::Battle(_)));
    for _ in 0..2000 {
        app.press(Act::Confirm);
        if !in_battle(&app) {
            break;
        }
        for _ in 0..6 {
            app.tick();
        }
    }
    assert!(!in_battle(&app), "the battle never ended");
    assert_eq!(app.revealing(), Some(0), "the map comes back out of black");
}

#[test]
fn with_effects_off_there_is_no_transition() {
    let mut app = village(false);
    app.warp("vale", 0, 0);
    assert_eq!(app.revealing(), None);
    assert!(dark(&app) < 0.5, "the map is shown at once");
    let enemy = app.ctx.content.enemies.keys().next().unwrap().clone();
    app.start_battle(vec![enemy], None, None);
    assert_eq!(app.revealing(), None);
}
