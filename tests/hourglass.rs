//! The hourglass: with it in the bag, holding the hasten key makes the game run faster. What
//! is counted in steps stays the same per tile walked, the time played stays real time, and a
//! conversation never turns its pages by itself.

use code2quest::app::{App, Ctx, FPS, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::render::Art;

/// A test hourglass, and a meadow with the Vale's battles: a long row of grass.
const ITEMS: &str = r#"
[[item]]
id = "test_hourglass"
name = "Test Hourglass"
kind = "key"
description = "For the tests."
hasten = 3
"#;

const MEADOW: &str = r#"
id = "meadow"
name = "Meadow"
kind = "town"
region = "Test"
encounters = "vale"
grid = '''
................................................................
................................................................
................................................................
'''

[legend]
"." = "grass"
"#;

fn assets(items: &str, meadow: bool) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            // A first battle scene, which a demo game has seen: its battles come at once.
            let t = if p == "data/items/keys.toml" {
                format!("{t}\n{items}")
            } else if p == "data/start.toml" {
                // In place of the start's own first battle.
                let kept: Vec<&str> = t
                    .lines()
                    .filter(|l| !l.starts_with("first_battle ="))
                    .collect();
                format!("{}\nfirst_battle = \"ilka_cell\"\n", kept.join("\n"))
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain(meadow.then(|| ("data/maps/meadow.toml".to_string(), MEADOW.to_string())))
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(items: &str) -> Result<Content, Vec<String>> {
    let a = assets(items, false);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

/// The demo village with the test content, effects off; the hourglass in the bag or not.
fn village(hourglass: bool) -> App {
    let a = assets(ITEMS, true);
    let art = Art::load(&a).expect("art loads");
    let content = match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    let g = &mut app.session.as_mut().unwrap().g;
    if hourglass {
        g.inventory.insert("test_hourglass".into(), 1);
    } else {
        g.inventory.remove("test_hourglass");
    }
    for _ in 0..5 {
        app.tick();
    }
    app
}

fn key(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
    KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind)
}

fn hold_f(app: &mut App) {
    app.key(key(KeyCode::Char('f'), KeyEventKind::Press));
}

fn let_go_f(app: &mut App) {
    app.key(key(KeyCode::Char('f'), KeyEventKind::Release));
}

#[test]
fn the_hasten_key_needs_the_hourglass_and_is_held() {
    let mut app = village(false);
    hold_f(&mut app);
    assert_eq!(app.hurry(), 1, "no hourglass, no hurry");

    let mut app = village(true);
    assert_eq!(app.hurry(), 1, "not held");
    hold_f(&mut app);
    assert_eq!(app.hurry(), 3, "held, with the hourglass");
    let_go_f(&mut app);
    assert_eq!(app.hurry(), 1, "let go");
    hold_f(&mut app);
    app.keys_lost();
    assert_eq!(app.hurry(), 1, "the window lost the focus");

    // Menus never hurry.
    hold_f(&mut app);
    app.press(Act::Menu);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    assert!(matches!(app.stack.last(), Some(Mode::Menu(_))));
    assert_eq!(app.hurry(), 1, "in the menu");
}

#[test]
fn a_held_key_runs_the_game_faster_and_the_time_played_stays_real() {
    let mut app = village(true);
    let (frame, seconds) = (app.frame, app.session.as_ref().unwrap().g.play_seconds);
    hold_f(&mut app);
    // Four seconds of real time.
    for _ in 0..4 * FPS {
        app.tick();
    }
    assert_eq!(
        app.frame - frame,
        3 * 4 * FPS,
        "three steps of the game a frame"
    );
    let played = app.session.as_ref().unwrap().g.play_seconds - seconds;
    assert!(
        (3..=4).contains(&played),
        "four seconds of real time, not twelve: {played}"
    );
}

/// Walk east along the meadow, holding the key, until `tiles` are walked or a battle starts.
/// Returns what the walk counted, and the frames of real time it took.
fn walk(hurry: bool, tiles: i32) -> (serde_json::Value, u64) {
    let mut app = village(true);
    app.warp("meadow", 1, 1);
    for _ in 0..5 {
        app.tick();
    }
    if hurry {
        hold_f(&mut app);
    }
    app.held.push(Act::Right);
    app.key(key(KeyCode::Right, KeyEventKind::Press));
    let mut frames = 0;
    for _ in 0..5000 {
        let g = &app.session.as_ref().unwrap().g;
        if g.x > tiles || matches!(app.stack.last(), Some(Mode::Battle(_))) || app.closing() {
            break;
        }
        app.tick();
        frames += 1;
    }
    let mut g = serde_json::to_value(&app.session.as_ref().unwrap().g).unwrap();
    // The one thing allowed to differ: the time played is real time.
    g["play_seconds"] = serde_json::Value::Null;
    (g, frames)
}

#[test]
fn steps_and_battles_count_per_tile_not_per_second() {
    let (slow, slow_frames) = walk(false, 40);
    let (fast, fast_frames) = walk(true, 40);
    assert!(
        slow["steps"].as_u64().unwrap() > 3,
        "the party walked: {}",
        slow["steps"]
    );
    // With this seed a battle of the Vale stops the walk before the end of the meadow.
    assert!(
        slow["x"].as_i64().unwrap() < 41,
        "a battle stopped the walk at {}",
        slow["x"]
    );
    // Same steps, same encounter meter, same dice, same place, same battle or none.
    assert_eq!(slow, fast);
    assert!(
        fast_frames * 2 < slow_frames,
        "faster in real time: {fast_frames} frames against {slow_frames}"
    );
}

#[test]
fn a_conversation_scrolls_faster_but_never_turns_its_pages_alone() {
    let mut app = village(true);
    app.show_lines(vec![
        "The first page, long enough to scroll for a while on the screen.".into(),
        "The second page.".into(),
    ]);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    assert!(matches!(app.stack.last(), Some(Mode::Talk(_))));
    hold_f(&mut app);
    assert_eq!(app.hurry(), 3, "a conversation hurries");
    for _ in 0..600 {
        app.tick();
    }
    let Some(Mode::Talk(t)) = app.stack.last() else {
        panic!("the conversation closed by itself");
    };
    assert!(
        t.page().starts_with("The first page"),
        "still on the first page: {:?}",
        t.page()
    );
}

#[test]
fn hasten_is_only_for_key_items_two_to_four_times() {
    let bad = r#"
[[item]]
id = "test_sandglass"
name = "Test Sandglass"
kind = "collectible"
description = "For the tests."
hasten = 3

[[item]]
id = "test_too_fast"
name = "Test Too Fast"
kind = "key"
description = "For the tests."
hasten = 9
"#;
    let Err(errors) = load(bad) else {
        panic!("the content loads with a bad hasten")
    };
    assert!(
        errors
            .iter()
            .any(|e| e == "item test_sandglass: hasten is only for key items"),
        "{errors:?}"
    );
    assert!(
        errors
            .iter()
            .any(|e| e == "item test_too_fast: hasten is 2, 3 or 4 times faster"),
        "{errors:?}"
    );
    assert!(load(ITEMS).is_ok(), "the test hourglass is fine");
}
