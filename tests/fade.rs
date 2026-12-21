//! Scene transitions: before another map or a battle the screen goes dark, nothing moving
//! and no key counting; then the new scene comes out of black. Both are a smooth fade, the
//! same share of the way on every pixel. With effects off there is no transition.

use code2quest::app::{
    App, BATTLE_FADE_IN_FRAMES, BATTLE_FADE_OUT_FRAMES, Ctx, FADE_IN_FRAMES, FADE_OUT_FRAMES, FPS,
    Mode, Settings, demo,
};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::render::Rgb;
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
    for _ in 0..FADE_IN_FRAMES {
        app.tick();
    }
    assert_eq!(app.darkness(), None);
    app
}

/// The scene's pixels, in the largest picture drawn.
fn scene(app: &App) -> Vec<Rgb> {
    let area = Rect::new(0, 0, 160, 45);
    let mut buf = Buffer::empty(area);
    app.render(&mut buf, area);
    let layers = app.surface.take_layers();
    let scene = layers
        .iter()
        .max_by_key(|l| l.canvas.width * l.canvas.height)
        .expect("a scene is drawn");
    scene.canvas.pixels.clone()
}

/// How far the scene is from black, on average, per channel.
fn light(app: &App) -> f64 {
    let px = scene(app);
    let off = |a: u8, b: u8| f64::from(a.abs_diff(b));
    px.iter()
        .map(|p| off(p.0, INK.0) + off(p.1, INK.1) + off(p.2, INK.2))
        .sum::<f64>()
        / px.len() as f64
}

fn at(app: &App) -> (String, i32, i32) {
    let g = &app.session.as_ref().unwrap().g;
    (g.map.clone(), g.x, g.y)
}

#[test]
fn the_durations_stay_gentle() {
    let secs = |frames: u32| f64::from(frames) / FPS as f64;
    assert!(
        (0.45..=0.55).contains(&secs(FADE_OUT_FRAMES)),
        "out about 0.5 s"
    );
    assert!(
        (0.55..=0.65).contains(&secs(FADE_IN_FRAMES)),
        "in about 0.6 s"
    );
    let battle = secs(BATTLE_FADE_OUT_FRAMES + BATTLE_FADE_IN_FRAMES);
    assert!(
        (1.0..=1.3).contains(&battle),
        "a battle at most 1.3 s: {battle}"
    );
}

#[test]
fn a_door_goes_dark_first_and_nothing_moves_meanwhile() {
    let mut app = village(true);
    assert_eq!(at(&app).0, "thornwick");
    // In front of the inn's door, the key held.
    {
        let s = app.session.as_mut().unwrap();
        (s.g.x, s.g.y, s.g.facing) = (15, 23, Dir::Up);
    }
    let shown = light(&app);
    app.held.push(Act::Up);
    app.press(Act::Up);
    // A step back out, asked for during the step onto the door.
    app.tick();
    app.press(Act::Down);
    for _ in 0..20 {
        if app.closing() {
            break;
        }
        app.tick();
    }
    assert!(app.closing(), "the door starts a fade");
    assert_eq!(
        at(&app),
        ("thornwick".into(), 15, 22),
        "on the door, still outside"
    );
    // Darker every frame, smoothly, and no step or turn while it lasts.
    let before = scene(&app);
    let mut last = light(&app);
    assert!(last > shown * 0.95, "it starts from the scene as it was");
    for k in 1..FADE_OUT_FRAMES {
        app.press(Act::Left);
        app.tick();
        let now = light(&app);
        assert!(now < last, "darker at frame {k}");
        if k == FADE_OUT_FRAMES / 2 {
            assert!(
                now > shown * 0.3 && now < shown * 0.7,
                "half way: {now} of {shown}"
            );
            // A real fade: no pixel is black unless it was black already (outlines are).
            let half = scene(&app);
            assert_eq!(half.len(), before.len());
            let blackened = half
                .iter()
                .zip(&before)
                .filter(|&(&h, &b)| h == INK && b != INK)
                .count();
            assert_eq!(blackened, 0, "pixels turned black half way");
        }
        last = now;
        let s = app.session.as_ref().unwrap();
        assert!(s.walk.is_none(), "no step on the old map");
        assert_eq!(s.g.facing, Dir::Up, "no key counts");
    }
    assert_eq!(
        at(&app).0,
        "thornwick",
        "still outside until the screen is dark"
    );
    app.tick();
    assert_eq!(at(&app).0, "inn", "inside once it is dark");
    assert!(!app.closing());
    assert!(light(&app) < 1.0, "the inn starts black");
    for _ in 0..FADE_IN_FRAMES {
        app.tick();
    }
    assert_eq!(app.darkness(), None, "shown after 0.6 s");
}

#[test]
fn a_battle_and_the_map_after_it_fade_through_black() {
    let mut app = village(true);
    let in_battle = |app: &App| matches!(app.stack.last(), Some(Mode::Battle(_)));
    app.start_battle(vec!["bramblehog".into()], None, None);
    assert!(app.closing() && !in_battle(&app), "the map goes dark first");
    for _ in 0..BATTLE_FADE_OUT_FRAMES {
        app.tick();
    }
    assert!(in_battle(&app) && !app.closing());
    assert_eq!(app.darkness(), Some(1.0), "the battle starts black");
    for _ in 0..BATTLE_FADE_IN_FRAMES {
        app.tick();
    }
    assert_eq!(app.darkness(), None);
    // Fight, first target, confirm, read the results, until a key ends the battle.
    for _ in 0..2000 {
        app.press(Act::Confirm);
        if app.closing() {
            break;
        }
        for _ in 0..6 {
            app.tick();
        }
    }
    assert!(app.closing(), "the battle never ended");
    assert!(in_battle(&app), "the battle stays while it goes dark");
    for _ in 0..BATTLE_FADE_OUT_FRAMES {
        app.tick();
    }
    assert!(!in_battle(&app), "the map is back once it is dark");
    assert_eq!(app.darkness(), Some(1.0), "and comes out of black");
}

#[test]
fn with_effects_off_there_is_no_transition() {
    let mut app = village(false);
    app.walk_to("vale", 0, 0);
    assert_eq!(at(&app).0, "vale", "the map changes at once");
    assert_eq!(app.darkness(), None);
    assert!(light(&app) > 10.0, "and is shown at once");
    app.start_battle(vec!["bramblehog".into()], None, None);
    assert!(!app.closing());
    assert!(matches!(app.queue.last(), Some(Mode::Battle(_))));
}
