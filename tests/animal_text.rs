//! What is written for an animal goes with it. A sign on the cell an animal starts from is
//! read wherever the animal has walked to, and that cell, once empty, says nothing.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

/// A beach: a crab at (3,1) with a sign on its cell.
const BEACH: &str = r#"
id = "beach"
name = "Beach"
kind = "town"
region = "Test"
grid = '''
ssssssssss
sssqssssss
ssssssssss
'''

[[signs]]
at = [3, 1]
text = ["A crab wearing a boot."]

[legend]
"s" = "sand"
"q" = "crab"
"#;

fn beach() -> App {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([("data/maps/beach.toml".to_string(), BEACH.to_string())])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    app.warp("beach", 1, 1);
    for _ in 0..5 {
        app.tick();
    }
    app.session.as_mut().unwrap().banner = None;
    app
}

/// The party at (`x`, 1) facing east, the crab held at (`crab`, 1); what Confirm says.
fn ask(app: &mut App, x: i32, crab: i32) -> String {
    let s = app.session.as_mut().unwrap();
    (s.g.x, s.g.y) = (x, 1);
    s.g.facing = Dir::Right;
    let a = &mut s.field.animals[0];
    assert_eq!(a.start, (3, 1));
    (a.x, a.y) = (crab, 1);
    a.cooldown = 10_000;
    app.press(Act::Confirm);
    for _ in 0..60 {
        app.tick();
    }
    let said = demo::said(app);
    if matches!(app.stack.last(), Some(Mode::Talk(_))) {
        for _ in 0..10 {
            app.press(Act::Confirm);
            app.tick();
        }
    }
    said
}

#[test]
fn an_animals_sign_goes_with_it_and_its_empty_cell_says_nothing() {
    let mut app = beach();
    assert_eq!(app.session.as_ref().unwrap().field.animals.len(), 1);
    assert!(
        ask(&mut app, 2, 3).contains("A crab wearing a boot."),
        "at home"
    );
    assert!(
        ask(&mut app, 5, 6).contains("A crab wearing a boot."),
        "after it walked off"
    );
    assert_eq!(ask(&mut app, 2, 6), "", "its empty cell says nothing");
}
