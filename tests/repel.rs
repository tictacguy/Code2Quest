//! Repellents: for so many steps no random battles, the longer of two at once, counted in
//! steps walked and kept in the save.

use code2quest::app::{App, Ctx, FIRST_BATTLE_SEEN, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::render::Art;

/// Two test repellents, short and long.
const ITEMS: &str = r#"
[[item]]
id = "test_smoke"
name = "Test Smoke"
kind = "consumable"
description = "For the tests."
price = 10
use = { repel_steps = 20 }

[[item]]
id = "test_ash"
name = "Test Ash"
kind = "consumable"
description = "For the tests."
price = 30
use = { repel_steps = 60 }
"#;

/// The scene before the first battle: a demo game has seen it, so its battles come at once.
const FIRST_BATTLE: &str = r#"
[[scene]]
id = "test_first_battle"
start = "a"

[scene.nodes.a]
say = [["Never fought before."]]
"#;

/// A long row of grass with the Vale's battles.
const MEADOW: &str = r#"
id = "meadow"
name = "Meadow"
kind = "town"
region = "Test"
encounters = "vale"
grid = '''
........................................................................................................................
'''

[legend]
"." = "grass"
"#;

fn assets(items: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/items/consumables.toml" {
                format!("{t}\n{items}")
            } else if p == "data/scenes/warren.toml" {
                format!("{t}\n{FIRST_BATTLE}")
            } else if p == "data/start.toml" {
                // In place of the start's own first battle.
                let kept: Vec<&str> = t
                    .lines()
                    .filter(|l| !l.starts_with("first_battle ="))
                    .collect();
                format!(
                    "{}\nfirst_battle = \"test_first_battle\"\n",
                    kept.join("\n")
                )
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([("data/maps/meadow.toml".to_string(), MEADOW.to_string())])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(items: &str) -> Result<Content, Vec<String>> {
    let a = assets(items);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn app() -> App {
    let a = assets(ITEMS);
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
    app.warp("meadow", 1, 0);
    for _ in 0..60 {
        app.tick();
    }
    let g = &mut app.session.as_mut().unwrap().g;
    g.inventory.insert("test_smoke".into(), 2);
    g.inventory.insert("test_ash".into(), 1);
    app
}

fn use_item(app: &mut App, id: &str) -> Result<String, String> {
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    let hero = g.hero().id.clone();
    g.use_item(id, &hero, &content)
}

/// Walk east until `tiles` are walked or a battle starts; the steps walked and whether a
/// battle started.
fn walk(app: &mut App, tiles: u64) -> (u64, bool) {
    let start = app.session.as_ref().unwrap().g.steps;
    app.held.push(Act::Right);
    app.key(KeyEvent::new_with_kind(
        KeyCode::Right,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    ));
    let mut battle = false;
    for _ in 0..20_000 {
        let g = &app.session.as_ref().unwrap().g;
        if g.steps - start >= tiles {
            break;
        }
        if matches!(app.stack.last(), Some(Mode::Battle(_)))
            || app.queue.iter().any(|m| matches!(m, Mode::Battle(_)))
        {
            battle = true;
            break;
        }
        app.tick();
    }
    app.held.clear();
    app.key(KeyEvent::new_with_kind(
        KeyCode::Right,
        KeyModifiers::NONE,
        KeyEventKind::Release,
    ));
    // The last step ends: that is when it counts.
    for _ in 0..30 {
        app.tick();
    }
    (app.session.as_ref().unwrap().g.steps - start, battle)
}

#[test]
fn a_repellent_keeps_the_longer_of_two_and_is_used_up() {
    let mut app = app();
    let said = use_item(&mut app, "test_smoke").unwrap();
    assert!(said.contains("20 steps"), "{said}");
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.repel_steps, 20);
    assert_eq!(g.count("test_smoke"), 1, "one used");

    use_item(&mut app, "test_ash").unwrap();
    assert_eq!(
        app.session.as_ref().unwrap().g.repel_steps,
        60,
        "the longer"
    );
    use_item(&mut app, "test_smoke").unwrap();
    assert_eq!(
        app.session.as_ref().unwrap().g.repel_steps,
        60,
        "never added up, never shortened"
    );

    // Only while exploring: never offered in battle.
    let d = app.ctx.content.item("test_ash");
    assert!(d.use_effect.as_ref().unwrap().only_exploring());
}

#[test]
fn while_it_lasts_no_random_battle_and_the_meter_stays_put() {
    let mut app = app();
    use_item(&mut app, "test_ash").unwrap();
    let meter = app.session.as_ref().unwrap().g.encounter_meter;
    let (walked, battle) = walk(&mut app, 59);
    assert_eq!(walked, 59);
    assert!(!battle, "no battle while it works");
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.repel_steps, 1, "counted down a step at a time");
    assert_eq!(g.encounter_meter, meter, "the meter did not rise");
    assert!(!g.messages.iter().any(|m| m.contains("wears off")));

    walk(&mut app, 1);
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.repel_steps, 0);
    let log: Vec<&String> = app.session.as_ref().unwrap().log.iter().collect();
    assert!(
        log.iter().any(|m| m.contains("The repellent wears off."))
            || g.messages
                .iter()
                .any(|m| m.contains("The repellent wears off.")),
        "it says so when it wears off: {log:?}"
    );

    // Then battles come back.
    let (_, battle) = walk(&mut app, 2000);
    assert!(battle, "battles again once it wore off");
}

#[test]
fn the_steps_left_are_kept_in_the_save() {
    let mut app = app();
    use_item(&mut app, "test_ash").unwrap();
    walk(&mut app, 5);
    let g = app.session.as_ref().unwrap().g.clone();
    assert_eq!(g.repel_steps, 55);
    let mut store = code2quest::persistence::Store::memory().unwrap();
    store.save(1, &g, "Meadow").unwrap();
    let back = store.load(1).unwrap().unwrap();
    assert_eq!(back.repel_steps, 55);
}

#[test]
fn repel_steps_are_checked() {
    let zero = ITEMS.replace("repel_steps = 20", "repel_steps = 0");
    let errors = load(&zero).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "item test_smoke: repel_steps is more than 0"),
        "{errors:?}"
    );
    let key = ITEMS.replace(
        "kind = \"consumable\"\ndescription = \"For the tests.\"\nprice = 30",
        "kind = \"key\"\ndescription = \"For the tests.\"\nprice = 30",
    );
    let errors = load(&key).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "item test_ash: repel_steps is only for consumables"),
        "{errors:?}"
    );
    assert!(load(ITEMS).is_ok());
}

fn battle_on(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Battle(_)))
        || app.queue.iter().any(|m| matches!(m, Mode::Battle(_)))
}

/// Without the flag a demo game has, the first random battle waits for the first battle's
/// scene: the battle rolled starts when it closes, and the scene never comes again.
#[test]
fn without_the_flag_the_first_battle_scene_plays_once_before_the_battle() {
    let mut app = app();
    let s = app.session.as_mut().unwrap();
    assert!(
        s.g.flags.remove(FIRST_BATTLE_SEEN),
        "a demo game has the flag"
    );
    app.held.push(Act::Right);
    app.key(KeyEvent::new_with_kind(
        KeyCode::Right,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    ));
    let mut scene = false;
    for _ in 0..200_000 {
        assert!(!battle_on(&app), "no battle before the scene");
        if matches!(app.stack.last(), Some(Mode::Talk(_))) {
            scene = true;
            break;
        }
        app.tick();
    }
    app.held.clear();
    app.key(KeyEvent::new_with_kind(
        KeyCode::Right,
        KeyModifiers::NONE,
        KeyEventKind::Release,
    ));
    assert!(scene, "a random battle came, and the scene before it");
    let s = app.session.as_ref().unwrap();
    assert!(s.g.flags.contains(FIRST_BATTLE_SEEN));
    let rolled = s
        .battle_after
        .as_ref()
        .expect("the battle waits")
        .enemies
        .clone();

    // Through the scene: the battle it stood in front of begins, the same one.
    for _ in 0..200 {
        if battle_on(&app) {
            break;
        }
        app.press(Act::Confirm);
        app.tick();
    }
    app.tick();
    let Some(Mode::Battle(b)) = app.stack.last() else {
        panic!("the battle starts once the scene closes");
    };
    let rolled: Vec<&str> = rolled.iter().map(String::as_str).collect();
    assert_eq!(b.foes(), (rolled, None));
    assert!(app.session.as_ref().unwrap().battle_after.is_none());

    // The next battle comes straight away.
    app.fight(vec!["bramblehog".into()], None, None);
    assert!(
        matches!(app.queue.last(), Some(Mode::Battle(_))),
        "no scene the second time"
    );
}
