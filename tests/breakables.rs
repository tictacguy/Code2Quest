//! Crates and barrels that break (`breaks` on a chest): confirmed in front of, one breaks
//! once, says so, gives what it held (or says it held nothing, or plays its scene instead)
//! and is gone for good: nothing is drawn there, the cell is free, it is not back after a
//! save, and it comes before any sign on its cell.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::persistence::Store;
use code2quest::render::Art;

/// A row of grass: a crate with a herb (and a sign on it), an empty barrel and a barrel with
/// a scene.
const YARD: &str = r#"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..........
..........
..........
'''

[[chests]]
id = "yard_crate"
at = [3, 1]
breaks = "crate"
item = "herb"

[[chests]]
id = "yard_barrel"
at = [5, 1]
breaks = "barrel"

[[chests]]
id = "yard_barrel_2"
at = [7, 1]
breaks = "barrel"
scene = "test_barrel"

[[signs]]
at = [3, 1]
text = ["Nailed shut. Not yours to open."]

[legend]
"." = "grass"
"#;

const SCENES: &str = r#"
[[scene]]
id = "test_barrel"
start = "a"

[scene.nodes.a]
say = [["Empty, like the other."]]
"#;

fn assets(yard: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([
            ("data/maps/yard.toml".to_string(), yard.to_string()),
            (
                "data/scenes/test_breakables.toml".to_string(),
                SCENES.to_string(),
            ),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(yard: &str) -> Result<Content, Vec<String>> {
    let a = assets(yard);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

/// The yard, the party at (`x`, 1) facing east, effects off.
fn yard(x: i32) -> App {
    let a = assets(YARD);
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
    app.warp("yard", x, 1);
    for _ in 0..30 {
        app.tick();
    }
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.facing = Dir::Right;
    app
}

/// Confirm in front of the party; every page said until the map is back.
fn confirm(app: &mut App) -> Vec<String> {
    app.press(Act::Confirm);
    let mut said = Vec::new();
    for _ in 0..100 {
        for _ in 0..60 {
            app.tick();
        }
        if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
            return said;
        }
        said.push(demo::said(app));
        app.press(Act::Confirm);
    }
    panic!("the talk never ended: {said:?}");
}

#[test]
fn a_crate_breaks_once_gives_its_herb_and_is_gone_for_good() {
    let mut app = yard(2);
    let herbs = app.session.as_ref().unwrap().g.count("herb");
    let said = confirm(&mut app).join(" ");
    assert!(said.contains("The crate breaks."), "{said}");
    assert!(
        !said.contains("Nailed shut"),
        "the crate before the sign: {said}"
    );
    assert!(!said.contains("nothing inside"), "{said}");
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.count("herb"), herbs + 1, "the herb it held");
    assert!(s.g.chests.contains("yard_crate"));
    assert!(s.field.chest_at(3, 1).is_none(), "gone from the map");
    assert!(
        s.field.walkable(3, 1, &app.ctx.content, &s.g),
        "the cell is free"
    );

    // Not back after a save, and never broken twice.
    let mut store = Store::memory().unwrap();
    store.save(1, &s.g, "Yard").unwrap();
    let back = store.load(1).unwrap().unwrap();
    let f = Field::enter("yard", &back, &app.ctx.content);
    assert!(f.chest_at(3, 1).is_none(), "not back after loading");
    assert!(f.chest_at(5, 1).is_some(), "the barrel still whole");
    let said = confirm(&mut app).join(" ");
    assert!(!said.contains("breaks"), "{said}");
    assert_eq!(app.session.as_ref().unwrap().g.count("herb"), herbs + 1);
}

#[test]
fn an_empty_barrel_says_so_and_one_with_a_scene_plays_it_instead() {
    let mut app = yard(4);
    let said = confirm(&mut app);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("The barrel breaks."), "{said:?}");
    assert!(said[0].contains("There's nothing inside."), "{said:?}");

    let mut app = yard(6);
    let said = confirm(&mut app).join(" | ");
    assert!(said.contains("The barrel breaks."), "{said}");
    assert!(said.contains("Empty, like the other."), "the scene: {said}");
    assert!(
        !said.contains("nothing inside"),
        "the scene instead: {said}"
    );
    assert!(app.session.as_ref().unwrap().field.chest_at(7, 1).is_none());
}

#[test]
fn breakable_chests_are_checked() {
    assert!(load(YARD).is_ok());
    let hidden = YARD.replace("breaks = \"crate\"", "breaks = \"crate\"\nhidden = true");
    assert_eq!(
        load(&hidden).unwrap_err(),
        ["map yard: chest yard_crate: one that breaks is neither hidden nor left open"]
    );
    let lost = YARD.replace("scene = \"test_barrel\"", "scene = \"nowhere\"");
    assert_eq!(
        load(&lost).unwrap_err(),
        ["map yard: chest yard_barrel_2: unknown scene nowhere"]
    );
    let plain = YARD.replace(
        "breaks = \"barrel\"\nscene = \"test_barrel\"",
        "scene = \"test_barrel\"",
    );
    assert_eq!(
        load(&plain).unwrap_err(),
        ["map yard: chest yard_barrel_2: a scene is only for one that breaks"]
    );
}

/// A chest with `when` is there only while its conditions hold: neither drawn nor opened
/// before.
#[test]
fn a_chest_whose_conditions_fail_is_not_there() {
    let page = YARD.replace(
        "[[signs]]",
        "[[chests]]\nid = \"yard_page\"\nat = [8, 2]\nitem = \"herb\"\nwhen = [\"flag:test_later\"]\n\n[[signs]]",
    );
    let a = assets(&page);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let ctx = Ctx::new(art, content, settings, keys);
    let mut g = demo::demo_game(&ctx);
    let f = Field::enter("yard", &g, &ctx.content);
    assert!(f.chest_at(8, 2).is_none(), "not there before");
    g.flags.insert("test_later".into());
    let f = Field::enter("yard", &g, &ctx.content);
    assert!(f.chest_at(8, 2).is_some(), "there once the flag is set");

    let bad = page.replace("flag:test_later", "flagg:test_later");
    let errors = load(&bad).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.starts_with("map yard: chest yard_page: ")),
        "{errors:?}"
    );
}
