//! People at home at night: a schedule slot with `pose = "sleep"` puts them in bed, still and
//! not talking. Stairs are warps between two interiors, and an inn can wake the party in a
//! room on another map.

use code2quest::app::town::Prompt;
use code2quest::app::{App, Ctx, FADE_OUT_FRAMES, Mode, Session, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::{GameState, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use code2quest::rng::Rng;

/// The real content with each `(file, from, to)` replacement made (an empty `from` appends).
/// The inn's real stairs lead to `inn_upstairs`: up from (10, 3), down from its (10, 3).
fn content(edits: &[(&str, &str, &str)]) -> Content {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    for (path, from, to) in edits {
        let f = files.iter_mut().find(|(p, _)| p == path).unwrap();
        if from.is_empty() {
            f.1.push_str(to);
        } else {
            assert!(f.1.contains(from), "{from} is not in {path}");
            f.1 = f.1.replacen(from, to, 1);
        }
    }
    let a = Assets::from_files(files);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art).expect("content loads")
}

/// Hal's night at home, asleep in bed, as the real game has it.
fn hal_in_bed() -> Content {
    content(&[])
}

/// A game on `map` at (`x`, `y`), at `hour` on the first day, on the map.
fn play(content: Content, map: &str, x: i32, y: i32, hour: u64) -> App {
    let art = Art::load(&Assets::embedded()).unwrap();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        text_speed: "instant".into(),
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    let mut g: GameState = demo::demo_game(&app.ctx);
    g.time = GameTime(hour * 60);
    g.map = map.into();
    (g.x, g.y) = (x, y);
    app.session = Some(Session::new(g, &app.ctx.content));
    app.stack = vec![Mode::Explore];
    app
}

fn hal(app: &App) -> Option<&code2quest::field::NpcInst> {
    let s = app.session.as_ref().unwrap();
    s.field.npcs.iter().find(|n| n.npc == "hal")
}

#[test]
fn asleep_at_night_up_and_about_by_day() {
    let night = play(hal_in_bed(), "hal_house", 5, 5, 23);
    let h = hal(&night).expect("Hal is at home at night");
    assert!(h.asleep);
    assert_eq!((h.x, h.y), (9, 2));
    assert_eq!(h.wander, 0, "nobody walks in their sleep");

    let day = play(hal_in_bed(), "hal_house", 5, 5, 10);
    assert!(!hal(&day).expect("Hal is at home by day").asleep);

    // Without the pose, the night slot is the old one: there, awake.
    let plain = play(
        content(&[(
            "data/npcs/thornwick.toml",
            r#"at = [9, 2], activity = "asleep", pose = "sleep" }"#,
            r#"at = [9, 2], activity = "asleep" }"#,
        )]),
        "hal_house",
        5,
        5,
        23,
    );
    assert!(!hal(&plain).unwrap().asleep);
}

#[test]
fn a_sleeper_keeps_still_and_does_not_talk() {
    let mut app = play(hal_in_bed(), "hal_house", 8, 2, 23);
    let content = app.ctx.content.clone();
    let s = app.session.as_mut().unwrap();
    let mut rng = Rng::new(7);
    for _ in 0..600 {
        s.field.tick_npcs(&mut rng, &[(8, 2)], &content);
    }
    let h = s.field.npcs.iter().find(|n| n.npc == "hal").unwrap();
    assert_eq!((h.x, h.y), (9, 2), "still in bed");
    s.g.facing = code2quest::game::Dir::Right;
    app.press(Act::Confirm);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    for _ in 0..5 {
        app.tick();
    }
    let text = code2quest::app::demo::text(&code2quest::app::demo::render(&app, 120, 40));
    let text = format!("{text}{}", code2quest::app::demo::said(&app));
    assert!(text.contains("Hal is fast asleep."), "{text}");
}

#[test]
fn stairs_lead_between_two_interiors() {
    let c = content(&[]);
    let mut app = play(c, "inn", 10, 4, 10);
    // A step, then the fade to black before the other floor.
    let walk = |app: &mut App, act| {
        app.press(act);
        for _ in 0..8 + FADE_OUT_FRAMES {
            app.tick();
        }
    };
    walk(&mut app, Act::Up);
    let at = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        (g.map.clone(), g.x, g.y)
    };
    assert_eq!(at(&app), ("inn_upstairs".into(), 10, 4), "up the stairs");
    assert!(app.darkness().is_some(), "coming out of black");
    // Upstairs the stairs stand in the same corner, so the way down is north again.
    walk(&mut app, Act::Up);
    assert_eq!(at(&app), ("inn".into(), 10, 4), "and back down");
}

#[test]
fn an_inn_can_wake_the_party_upstairs() {
    let c = content(&[(
        "data/maps/inn.toml",
        "inn_return = [9, 4]",
        r#"inn_return = { map = "inn_upstairs", at = [3, 2] }"#,
    )]);
    let mut app = play(c, "inn", 3, 4, 20);
    let prompt = Prompt::inn(&app, 10);
    app.stack.push(Mode::Prompt(prompt));
    app.press(Act::Confirm);
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.last_inn, ("inn_upstairs".to_string(), 3, 2));
}

#[test]
fn a_bad_inn_return_is_reported() {
    let load = |to: &str| {
        let mut files: Vec<(String, String)> = Assets::embedded()
            .under("", "")
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .collect();
        let f = files
            .iter_mut()
            .find(|(p, _)| p == "data/maps/inn.toml")
            .unwrap();
        f.1 = f.1.replacen("inn_return = [9, 4]", to, 1);
        let a = Assets::from_files(files);
        let art = Art::load(&a).unwrap();
        Content::load(&a, &art).err().unwrap_or_default().join("\n")
    };
    assert!(load(r#"inn_return = { map = "attic", at = [1, 1] }"#).contains("unknown map attic"));
    assert!(load("inn_return = [0, 0]").contains("inn_return lands on a blocked tile"));
    assert_eq!(load("inn_return = [9, 4]"), "");
}
