//! The colour of a tile's light (`glow_color`): on a dark map it tints what it reaches in
//! that colour, and a light without it stays a lantern's amber.

use code2quest::app::{App, Ctx, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::canvas::WARM_TINT;
use code2quest::render::{Art, Rgb};
use ratatui::layout::Rect;

const AMBER: Rgb = Rgb(0xf7, 0xc0, 0x6a);

/// Two lights of the same radius, the second with `extra` in its definition.
fn tiles(extra: &str) -> String {
    let tile = |id: &str, extra: &str| {
        format!(
            "\n[[tile]]\nid = \"{id}\"\nsprite = \"rune_pillar\"\nwalk = false\nencounter = 0.0\nglyph = \"O\"\ncolor = \"rune\"\nlayer = \"object\"\n{extra}\n"
        )
    };
    tile("test_plain", "glow = 22") + &tile("test_tinted", extra)
}

/// A dark cave with the lights `a` and `b` in it, far enough apart not to meet.
fn assets(extra: &str, a: &str, b: &str) -> Assets {
    let cave = format!(
        r##"
id = "cave"
name = "Cave"
kind = "dungeon"
region = "Test"
dark = true
grid = '''
....................
....................
....a.......b.......
....................
....................
'''

[legend]
"." = "sand"
"a" = "{a}"
"b" = "{b}"
"##
    );
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                format!("{t}\n{}", tiles(extra))
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([("data/maps/cave.toml".to_string(), cave)])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(extra: &str) -> Result<Content, Vec<String>> {
    let a = assets(extra, "test_plain", "test_tinted");
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

const RUNE: &str = "glow = 22\nglow_color = \"rune\"";

fn draw(a: &str, b: &str) -> Vec<Rgb> {
    let files = assets(RUNE, a, b);
    let art = Art::load(&files).expect("art loads");
    let content = Content::load(&files, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app: App = demo::village(Ctx::new(art, content, settings, keys));
    app.warp("cave", 2, 1);
    for _ in 0..60 {
        app.tick();
    }
    let s = app.session.as_ref().unwrap();
    view::map_canvas(&app, s, Rect::new(0, 0, 80, 30)).pixels
}

#[test]
fn a_light_tints_in_its_own_colour_and_amber_without_one() {
    let changed = |a: &[Rgb], b: &[Rgb]| a.iter().zip(b).filter(|(x, y)| x != y).count();
    let amber = draw("test_plain", "test_plain");
    let left = draw("test_tinted", "test_plain");
    let right = draw("test_plain", "test_tinted");
    let both = draw("test_tinted", "test_tinted");
    let (l, r) = (changed(&amber, &left), changed(&amber, &right));
    assert!(l > 0 && r > 0, "each light shows its colour: {l}, {r}");
    assert_eq!(
        changed(&amber, &both),
        l + r,
        "and tints only its own ground"
    );

    // Where the light is full, the two pictures are apart by the tint alone, so by that share
    // of the way from amber to the rune's colour.
    let a = assets(RUNE, "test_plain", "test_plain");
    let rune = Art::load(&a).unwrap().color("rune");
    for (name, of) in [
        ("red", (|c: Rgb| c.0) as fn(Rgb) -> u8),
        ("green", |c| c.1),
        ("blue", |c| c.2),
    ] {
        let want = (f32::from(of(rune)) - f32::from(of(AMBER))) * WARM_TINT;
        let most = amber
            .iter()
            .zip(&left)
            .map(|(&x, &y)| f32::from(of(y)) - f32::from(of(x)))
            .max_by(|x, y| x.abs().total_cmp(&y.abs()))
            .unwrap();
        assert!((most - want).abs() <= 1.5, "{name}: {most}, not {want}");
    }
}

#[test]
fn glow_color_is_a_palette_colour_and_needs_a_glow() {
    assert!(load(RUNE).is_ok());
    assert_eq!(
        load("glow = 22\nglow_color = \"runne\"").unwrap_err(),
        ["tile test_tinted: glow_color: no colour runne"]
    );
    assert_eq!(
        load("glow_color = \"rune\"").unwrap_err(),
        ["tile test_tinted: glow_color without glow"]
    );
}
