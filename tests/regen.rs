//! Gear that mends its bearer as they walk (an item's `regen`, rootheart's "Mends its
//! bearer as they walk"): HP back every few steps on the map, up to the maximum, for whoever
//! wears it and is still standing.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, Slot};
use code2quest::game::party::REGEN_STEPS;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::render::Art;

/// A long row of grass with no battles.
const MEADOW: &str = r#"
id = "meadow"
name = "Meadow"
kind = "town"
region = "Test"
grid = '''
........................................................................................................................
'''

[legend]
"." = "grass"
"#;

fn app() -> App {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([("data/maps/meadow.toml".to_string(), MEADOW.to_string())])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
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
    app
}

/// Walk east until `tiles` steps are taken; the steps counter before and after.
fn walk(app: &mut App, tiles: u64) -> (u64, u64) {
    let start = app.session.as_ref().unwrap().g.steps;
    app.held.push(Act::Right);
    app.key(KeyEvent::new_with_kind(
        KeyCode::Right,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    ));
    for _ in 0..20_000 {
        if app.session.as_ref().unwrap().g.steps - start >= tiles {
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
    (start, app.session.as_ref().unwrap().g.steps)
}

#[test]
fn rootheart_mends_its_bearer_every_few_steps_up_to_full() {
    let mut app = app();
    let content = app.ctx.content.clone();
    assert_eq!(
        content.item("rootheart").regen,
        2,
        "the data this test is about"
    );
    let g = &mut app.session.as_mut().unwrap().g;
    assert!(g.party.len() >= 2, "a bearer and one without it");
    g.party[0]
        .equipment
        .set(Slot::Accessory, Some("rootheart".into()));
    g.party[1].equipment.set(Slot::Accessory, None);
    for c in &mut g.party {
        c.hp = 1;
    }
    let (from, to) = walk(&mut app, 3 * REGEN_STEPS);
    let mendings = (to / REGEN_STEPS - from / REGEN_STEPS) as i32;
    assert_eq!(mendings, 3, "{from}..{to}");
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(
        g.party[0].hp,
        1 + 2 * mendings,
        "2 HP every {REGEN_STEPS} steps"
    );
    assert_eq!(g.party[1].hp, 1, "nothing without it");

    // Never past the maximum.
    let max = g.party[0].derive(&content).max_hp;
    app.session.as_mut().unwrap().g.party[0].hp = max - 1;
    walk(&mut app, 2 * REGEN_STEPS);
    assert_eq!(app.session.as_ref().unwrap().g.party[0].hp, max);
}

#[test]
fn the_fallen_stay_down_and_standing_still_mends_nothing() {
    let mut app = app();
    let g = &mut app.session.as_mut().unwrap().g;
    g.party[0]
        .equipment
        .set(Slot::Accessory, Some("rootheart".into()));
    g.party[1]
        .equipment
        .set(Slot::Accessory, Some("rootheart".into()));
    g.party[0].hp = 1;
    g.party[1].hp = 0;
    for _ in 0..(REGEN_STEPS * 60) {
        app.tick();
    }
    assert_eq!(
        app.session.as_ref().unwrap().g.party[0].hp,
        1,
        "only walking mends"
    );
    walk(&mut app, 2 * REGEN_STEPS);
    let g = &app.session.as_ref().unwrap().g;
    assert!(g.party[0].hp > 1);
    assert_eq!(g.party[1].hp, 0, "rootheart does not raise the fallen");
}
