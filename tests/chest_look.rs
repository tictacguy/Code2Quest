//! Chests drawn as something else (an old pot, a hollow tree): `look` while closed and
//! `look_open` once opened. A hidden one shows its look even before it is found, and never
//! the chest itself.

use code2quest::app::{App, Ctx, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::FieldChest;
use code2quest::input::Keymap;
use code2quest::render::Art;
use ratatui::layout::Rect;

fn yard(chests: &str) -> String {
    format!(
        r##"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..........
..........
..........
'''

{chests}

[legend]
"." = "grass"
"##
    )
}

const POT: &str = r#"
[[chests]]
id = "test_pot"
at = [6, 1]
gold = 5
hidden = true
look = "pot_old"
look_open = "pot_old_empty"
"#;

fn assets(map: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([("data/maps/yard.toml".to_string(), map.to_string())])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(map: &str) -> Result<Content, Vec<String>> {
    let a = assets(map);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn app(map: &str) -> App {
    let a = assets(map);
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
    app.warp("yard", 2, 1);
    for _ in 0..60 {
        app.tick();
    }
    app
}

fn chest(app: &App) -> FieldChest {
    app.session.as_ref().unwrap().field.chests[0].clone()
}

#[test]
fn a_hidden_chest_with_a_look_is_its_look_closed_and_opened_and_never_a_chest() {
    let app = app(&yard(POT));
    let c = &app.ctx.content;
    let pot = chest(&app);
    let closed = view::chest_sprite(c, &pot, false);
    let opened = view::chest_sprite(c, &pot, true);
    assert_eq!(closed, Some("pot_old"), "shows before it is found");
    assert_eq!(opened, Some("pot_old_empty"));
    for s in [closed, opened] {
        assert!(
            !matches!(s, Some("chest_closed" | "chest_open")),
            "never the chest: {s:?}"
        );
    }

    // Without look_open, the closed look stays once opened.
    let plain = FieldChest {
        look_open: None,
        ..pot.clone()
    };
    assert_eq!(view::chest_sprite(c, &plain, true), Some("pot_old"));

    // Without a look, as before: a hidden chest shows only once found, and as a chest.
    let bare = FieldChest {
        look: None,
        look_open: None,
        ..pot
    };
    assert_eq!(view::chest_sprite(c, &bare, false), None);
    assert_eq!(view::chest_sprite(c, &bare, true), Some("chest_open"));
}

#[test]
fn the_look_is_drawn_and_changes_once_opened() {
    let draw = |map: &str, opened: bool| {
        let mut app = app(map);
        if opened {
            let s = app.session.as_mut().unwrap();
            s.g.chests.insert("test_pot".into());
        }
        let s = app.session.as_ref().unwrap();
        view::map_canvas(&app, s, Rect::new(0, 0, 80, 30)).pixels
    };
    let empty = draw(&yard(""), false);
    let closed = draw(&yard(POT), false);
    let opened = draw(&yard(POT), true);
    assert!(closed != empty, "the hidden pot shows before it is found");
    assert!(opened != closed, "and empties once opened");
}

#[test]
fn a_hidden_chest_with_a_look_stands_in_the_way() {
    let app = app(&yard(POT));
    let s = app.session.as_ref().unwrap();
    assert!(
        !s.field.walkable(6, 1, &app.ctx.content, &s.g),
        "a pot is not walked through"
    );
}

#[test]
fn an_unknown_look_is_an_error() {
    assert!(load(&yard(POT)).is_ok());
    let errors = load(&yard(&POT.replace("\"pot_old\"", "\"pot_nowhere\""))).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "map yard: chest test_pot: unknown look pot_nowhere"),
        "{errors:?}"
    );
    let errors = load(&yard(&POT.replace("look = \"pot_old\"\n", ""))).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "map yard: chest test_pot: look_open needs a look"),
        "{errors:?}"
    );
}

/// The map as pixels, `ticks` frames after arriving.
fn pixels(map: &str, ticks: u64) -> Vec<code2quest::render::Rgb> {
    let mut app = app(map);
    for _ in 0..ticks {
        app.tick();
    }
    let s = app.session.as_ref().unwrap();
    view::map_canvas(&app, s, Rect::new(0, 0, 80, 30)).pixels
}

/// What the chests add to the bare yard, pixel by pixel, `ticks` frames after arriving.
fn added(chests: &str, ticks: u64) -> Vec<Option<code2quest::render::Rgb>> {
    let bare = pixels(&yard(""), ticks);
    pixels(&yard(chests), ticks)
        .into_iter()
        .zip(bare)
        .map(|(p, b)| (p != b).then_some(p))
        .collect()
}

#[test]
fn chests_and_still_looks_stay_as_they_were() {
    let chest = "[[chests]]\nid = \"test_box\"\nat = [4, 1]\ngold = 5\n";
    for chests in [chest, POT] {
        let early = added(chests, 0);
        assert!(early.iter().any(Option::is_some), "drawn: {chests}");
        assert_eq!(
            early,
            added(chests, 7),
            "still, frame after frame: {chests}"
        );
    }
}

#[test]
fn a_look_with_an_animation_moves_and_draws_like_its_tile() {
    let sparkle =
        "[[chests]]\nid = \"test_sparkle\"\nat = [6, 1]\ngold = 5\nlook = \"butterflies\"\n";
    assert_ne!(added(sparkle, 0), added(sparkle, 7), "it moves");
    // The same tile on the map: the same pixels, so no shadow under it either.
    let tile = yard("").replace(
        "..........\n..........\n'''",
        "......*...\n..........\n'''\n",
    );
    let tile = tile.replace(
        "[legend]\n\".\" = \"grass\"",
        "[legend]\n\".\" = \"grass\"\n\"*\" = \"butterflies\"",
    );
    for ticks in [0, 7] {
        let drawn = added(sparkle, ticks);
        assert!(drawn.iter().any(Option::is_some), "drawn");
        // Only where the look draws: the grass under it keeps its tufts, under a tile it
        // has none.
        let unlike = drawn
            .iter()
            .zip(pixels(&tile, ticks))
            .filter(|(d, t)| d.is_some_and(|d| d != *t))
            .count();
        assert_eq!(unlike, 0, "pixels unlike the tile's, {ticks} frames in");
    }
}
