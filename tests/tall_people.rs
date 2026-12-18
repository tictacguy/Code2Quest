//! People of any size and a hero sprite per class: `--check` refuses a class sprite that is
//! missing or lacks a frame and warns when appearance choices would not show on it, the
//! creator dresses the hero in the class's sprite, and saves made with the generic sprite
//! move to it.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, PERSON_FRAMES};
use code2quest::input::Keymap;
use code2quest::render::Art;

/// A 24 x 26 person in plain ink, with the given frames.
fn tall_sprite(name: &str, frames: &[&str]) -> String {
    let mut t = format!("sprite {name}\nsize 24 26\n");
    for f in frames {
        t.push_str(&format!("frame {f}\n"));
        for _ in 0..26 {
            t.push_str(&"K".repeat(24));
            t.push('\n');
        }
    }
    t
}

/// The real content with the warrior and the mage wearing `sprite`, defined by `sprite_file`.
fn assets(sprite: &str, sprite_file: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/classes.toml" {
                ["warrior", "mage"].iter().fold(t.to_string(), |t, id| {
                    t.replacen(
                        &format!("id = \"{id}\"\n"),
                        &format!("id = \"{id}\"\nsprite = \"{sprite}\"\n"),
                        1,
                    )
                })
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([("assets/sprites/tall_test.sprite".into(), sprite_file.into())])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(a: &Assets) -> (Art, Result<Content, Vec<String>>) {
    let art = Art::load(a).expect("art loads");
    let content = Content::load(a, &art);
    (art, content)
}

#[test]
fn class_sprites_are_checked() {
    let (_, missing) = load(&assets("nobody", &tall_sprite("tall", &["down_0"])));
    let errors = missing.unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "class warrior: no sprite nobody")
    );

    let (_, partial) = load(&assets("tall", &tall_sprite("tall", &PERSON_FRAMES[..7])));
    let errors = partial.unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "class warrior: sprite tall has no frame right_1"),
        "{errors:?}"
    );

    // Whole, but drawn without the hair, skin and tunic colours: every choice is a no-op.
    let (_, whole) = load(&assets("tall", &tall_sprite("tall", &PERSON_FRAMES)));
    let content = whole.expect("a whole class sprite loads");
    assert!(
        content.warnings.iter().any(|w| w
            .starts_with("class warrior: sprite tall has none of the colours")
            && w.contains("hair")),
        "{:?}",
        content.warnings
    );
    // The real hero sprite takes every choice.
    let (_, real) = load(&Assets::embedded());
    assert_eq!(real.unwrap().warnings, Vec::<String>::new());
}

#[test]
fn the_class_sprite_dresses_the_hero_in_the_creator_and_in_old_saves() {
    let a = assets("tall", &tall_sprite("tall", &PERSON_FRAMES));
    let (art, content) = load(&a);
    let content = content.expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let ctx = Ctx::new(art, content, Settings::default(), keys);

    // The demo creator shows the mage at the largest zoom that fits its preview, 45 x 27 cells
    // of 12 x 24 pixels on a 160 x 48 grid: 22 for 24 x 26 (it would be 33 for the 16 x 16 hero).
    let creator = demo::screen(ctx, "create");
    demo::render(&creator, 160, 48);
    let zooms: Vec<u32> = creator
        .surface
        .take_layers()
        .iter()
        .map(|l| l.zoom)
        .collect();
    assert!(zooms.contains(&22), "{zooms:?}");

    // A save from before the warrior had a sprite of its own.
    let mut app = App::new(creator.ctx);
    let mut g = demo::demo_game(&app.ctx);
    assert_eq!(g.party[0].class, "warrior");
    g.party[0].sprite = "hero".into();
    let companion = g.party[1].sprite.clone();
    app.begin(g, None);
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.party[0].sprite, "tall");
    assert_eq!(s.g.party[1].sprite, companion, "companions keep their own");
    // And the game draws it on the map.
    demo::render(&app, 160, 48);
}
