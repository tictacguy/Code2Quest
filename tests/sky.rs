//! Outdoors the scenery changes colour through the day instead of going under a veil: dusk,
//! night and dawn files go on top of the map's biome, the colours move minute by minute
//! between them, tiles that give light keep their warm colours, people take each hour's tint,
//! and no light follows the party.

use code2quest::app::mapdraw::Painter;
use code2quest::app::{Ctx, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Hour, Rgb, Sky};
use ratatui::layout::Rect;

fn colour(key: char, hex: &str) -> String {
    format!("[[color]]\nkey = \"{key}\"\nname = \"test-{key}\"\nhex = \"{hex}\"\n")
}

/// The real content with `extra` files added (or replacing real ones).
fn assets(extra: &[(&str, String)]) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .filter(|(p, _)| !extra.iter().any(|(e, _)| e == p))
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain(extra.iter().map(|(p, t)| (p.to_string(), t.clone())))
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

/// The real content with no dusk, night or dawn files but `files`.
fn only_hours(files: &[(&str, String)]) -> Assets {
    let hours = ["assets/dusk/", "assets/night/", "assets/dawn/"];
    let real = Assets::embedded()
        .under("", "")
        .filter(|(p, _)| !hours.iter().any(|h| p.starts_with(h)))
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect::<Vec<(String, String)>>();
    Assets::from_files(
        real.into_iter()
            .chain(files.iter().map(|(p, t)| (p.to_string(), t.clone()))),
    )
}

fn rgb(hex: &str) -> Rgb {
    Rgb::parse(hex).unwrap()
}

const NIGHT: Sky = Sky {
    from: Hour::Night,
    to: Hour::Night,
    t: 0.0,
};

#[test]
fn each_hour_goes_on_top_of_its_biome() {
    let a = only_hours(&[
        // Two biomes that both recolour `j`; only `moor` has a night of its own.
        ("assets/palettes/moor.toml", colour('j', "#ff00ff")),
        ("assets/palettes/fen.toml", colour('j', "#00ff00")),
        ("assets/night/moor.toml", colour('h', "#0000ff")),
        ("assets/night/default.toml", colour('h', "#ff0000")),
        ("assets/dusk/default.toml", colour('h', "#ff8000")),
        ("assets/dawn/default.toml", colour('h', "#ffd0a0")),
    ]);
    let art = Art::load(&a).expect("art loads");
    let at = |biome: Option<&str>, sky, key| {
        let i = art.palette.index(key).unwrap() as usize;
        art.look(biome, sky).scene.colors[i]
    };
    let day_h = art.palette.colors[art.palette.index('h').unwrap() as usize];
    // A key the night does not list keeps the biome's colour.
    assert_eq!(at(Some("moor"), NIGHT, 'j'), rgb("#ff00ff"));
    // A key it lists takes the night's.
    assert_eq!(at(Some("moor"), NIGHT, 'h'), rgb("#0000ff"));
    // A biome with no night takes the default one, still over its own colours.
    assert_eq!(at(Some("fen"), NIGHT, 'h'), rgb("#ff0000"));
    assert_eq!(at(Some("fen"), NIGHT, 'j'), rgb("#00ff00"));
    // The base palette takes the default.
    assert_eq!(at(None, NIGHT, 'h'), rgb("#ff0000"));
    // Dusk and dawn have colours of their own, over the day's, not the night's.
    assert_eq!(at(Some("moor"), Sky::at(18 * 60 + 30), 'h'), rgb("#ff8000"));
    assert_eq!(at(Some("moor"), Sky::at(18 * 60 + 30), 'j'), rgb("#ff00ff"));
    assert_eq!(at(Some("moor"), Sky::at(5 * 60 + 30), 'h'), rgb("#ffd0a0"));
    assert_eq!(at(Some("moor"), Sky::at(12 * 60), 'h'), day_h);
}

#[test]
fn the_colours_move_minute_by_minute() {
    let a = only_hours(&[
        ("assets/night/default.toml", colour('h', "#000000")),
        ("assets/dusk/default.toml", colour('h', "#c86400")),
    ]);
    let art = Art::load(&a).unwrap();
    let i = art.palette.index('h').unwrap() as usize;
    let h = |hour: u64, minute: u64| art.look(None, Sky::at(hour * 60 + minute)).scene.colors[i];
    let (day, dusk, night) = (art.palette.colors[i], rgb("#c86400"), rgb("#000000"));
    assert_eq!(h(17, 29), day);
    // Half way into dusk, then dusk holds for an hour, then half way to night.
    assert_eq!(h(17, 45), day.lerp(dusk, 0.5));
    assert_eq!(h(18, 0), dusk);
    assert_eq!(h(18, 59), dusk);
    assert_eq!(h(19, 30), dusk.lerp(night, 0.5));
    assert_eq!(h(20, 0), night);
    assert_eq!(h(3, 0), night);
    // No dawn file: dawn looks like the day.
    assert_eq!(h(5, 30), day);
    assert_eq!(h(4, 45), night.lerp(day, 0.5));
    // Each minute differs from the last while the colours move: nothing jumps.
    let steps: Vec<Rgb> = (0..30).map(|m| h(17, 30 + m)).collect();
    assert!(steps.windows(2).all(|w| {
        let d = |a: u8, b: u8| a.abs_diff(b);
        d(w[0].0, w[1].0) <= 8 && d(w[0].1, w[1].1) <= 8 && d(w[0].2, w[1].2) <= 8
    }));
    // Lamps come on with dusk and are strongest at night.
    let glow = |hour: u64| art.look(None, Sky::at(hour * 60)).glow;
    assert_eq!(glow(12), 0.0);
    assert!(0.0 < glow(6) && glow(6) < glow(18) && glow(18) < glow(22));
}

#[test]
fn night_files_are_checked() {
    for (file, text, what) in [
        (
            "assets/night/nowhere.toml",
            colour('h', "#000000"),
            "assets/night/nowhere.toml: no biome nowhere",
        ),
        (
            "assets/night/default.toml",
            colour('@', "#000000"),
            "not in the base palette",
        ),
        (
            "assets/night/default.toml",
            colour('h', "#000000") + &colour('h', "#111111"),
            "used twice",
        ),
        (
            "assets/dusk/nowhere.toml",
            colour('h', "#000000"),
            "assets/dusk/nowhere.toml: no biome nowhere (dusk files",
        ),
        (
            "assets/dawn/default.toml",
            "people = { hex = \"#zz0000\", amount = 0.1 }\n".to_string() + &colour('h', "#000000"),
            "people has a bad colour",
        ),
        (
            "assets/dawn/default.toml",
            "people = { hex = \"#ff0000\", amount = 2.0 }\n".to_string(),
            "not between 0 and 1",
        ),
        (
            "assets/dusk/default.toml",
            "peeple = { hex = \"#ff0000\", amount = 0.1 }\n".to_string(),
            "unknown field",
        ),
    ] {
        let err = Art::load(&assets(&[(file, text)])).expect_err(file);
        assert!(err.contains(what), "{file}: {err}");
    }
}

#[test]
fn a_night_colour_no_tile_shows_is_reported() {
    // Blush is only on people's cheeks.
    let a = assets(&[("assets/night/default.toml", colour('6', "#000000"))]);
    let art = Art::load(&a).unwrap();
    let c = Content::load(&a, &art).unwrap();
    assert!(
        c.warnings
            .iter()
            .any(|w| w == "night default: no tile uses key '6'"),
        "{:?}",
        c.warnings
    );
}

/// A wall with a window in it, on grass.
const COTTAGE: &str = r#"
id = "cottage"
name = "Cottage"
kind = "town"
region = "Test"
grid = '''
GGGGG
GHWHG
GGGGG
'''

[legend]
"G" = "grass"
"H" = "wall_wood"
"W" = "window"
"#;

#[test]
fn a_window_keeps_its_gold_and_lemon_from_dusk_to_dawn() {
    let a = assets(&[("data/maps/cottage.toml", COTTAGE.to_string())]);
    let art = Art::load(&a).unwrap();
    let content = Content::load(&a, &art).unwrap();
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        &content,
    );
    let g = GameState::new(1, hero, &content);
    let field = Field::enter("cottage", &g, &content);
    let day = |name: &str| art.palette.named(name);
    for (when, sky) in [
        ("dusk", Sky::at(18 * 60 + 30)),
        ("night", NIGHT),
        ("dawn", Sky::at(5 * 60 + 30)),
    ] {
        let look = art.look(None, sky);
        let scene = &look.scene;
        assert_ne!(
            scene.named("gold"),
            day("gold"),
            "the real {when} changes the scenery's gold"
        );

        let mut c = Canvas::new(80, 48, Rgb(0, 0, 0));
        let mut p = Painter::new_at(&art, &content, &field, 0, &look);
        p.prepare(0, 0, 4, 2);
        p.paint_structures(&mut c, 0, 0, (0, 0, 4, 2));
        // The window's own tile.
        let window: Vec<Rgb> = (16..32)
            .flat_map(|y| (32..48).map(move |x| (x, y)))
            .map(|(x, y)| c.get(x, y))
            .collect();
        for name in ["gold", "lemon"] {
            assert!(
                window.contains(&day(name)),
                "at {when} the window shows the day's {name}"
            );
            if scene.named(name) != day(name) {
                assert!(
                    !window.contains(&scene.named(name)),
                    "and not the {when}'s {name}"
                );
            }
        }
    }
}

#[test]
fn people_take_each_hours_tint() {
    let a = only_hours(&[(
        "assets/dusk/default.toml",
        "people = { hex = \"#ff6000\", amount = 0.2 }\n".to_string(),
    )]);
    let art = Art::load(&a).unwrap();
    let skin = |hour: u64| art.look(None, Sky::at(hour * 60)).people.named("skin");
    let day = skin(12);
    assert_eq!(day, art.palette.named("skin"));
    // Dusk gives a warm tint, dawn none, and the night a light cool one by default.
    assert_eq!(skin(18), day.lerp(rgb("#ff6000"), 0.2));
    assert_eq!(skin(5), day);
    let night = skin(22);
    assert!(night.0 < day.0 && night.2 < day.2 + 40, "{day:?} {night:?}");
}

/// The map canvas with the party at (`x`, `y`) of Saltmere at `hour`.
fn saltmere(x: i32, y: i32, hour: u64) -> (Canvas, Sky) {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.warp("saltmere", x, y);
    let s = app.session.as_mut().unwrap();
    s.g.time.advance_to_hour(hour);
    // At zoom 1 (under 640 device pixels across). The island is larger than the view, so the
    // spots below are on its south-west beach, where the camera rests against the map's corner
    // and does not move with the party.
    let area = Rect::new(0, 0, 52, 40);
    let s = app.session.as_ref().unwrap();
    (view::map_canvas(&app, s, area), view::sky(s))
}

#[test]
fn no_light_follows_the_party_outdoors() {
    for hour in [20, 22, 5] {
        let ((here, light), (away, _)) = (saltmere(9, 52, hour), saltmere(16, 51, hour));
        assert_ne!(light, Sky::DAY, "{hour}:00 is after dark");
        // The same picture with the party here or across the map, apart from the party.
        let differ = (0..here.height)
            .flat_map(|y| (0..here.width).map(move |x| (x, y)))
            .filter(|&(x, y)| here.get(x, y) != away.get(x, y))
            .count();
        // Only the party's own sprites change: a lantern would light hundreds of pixels more.
        assert!(
            differ < 2 * 24 * 26 * 4,
            "{hour}:00: {differ} pixels changed"
        );
    }
}

#[test]
fn lamps_only_lighten_in_a_few_soft_steps() {
    use code2quest::render::Light;
    let ground = Rgb(0x35, 0x75, 0x71);
    let mut c = Canvas::new(200, 200, ground);
    let lamp = Light {
        x: 100,
        y: 100,
        radius: 30.0,
        warm: None,
    };
    c.glow(&[lamp], Rgb(0xf7, 0xe0, 0x7a), Rgb(0xf7, 0xa0, 0x5b), 0.6);
    let all: Vec<Rgb> = (0..200)
        .flat_map(|y| (0..200).map(move |x| (x, y)))
        .map(|(x, y)| c.get(x, y))
        .collect();
    assert!(
        all.iter().all(|p| p.luma() >= ground.luma()),
        "never darker"
    );
    assert_ne!(c.get(100, 100), ground, "lit at the heart");
    assert_eq!(c.get(100, 160), ground, "untouched well past the radius");
    let mut shades = all.clone();
    shades.sort_by_key(|p| (p.0, p.1, p.2));
    shades.dedup();
    assert_eq!(shades.len(), 4, "the ground and three steps: {shades:?}");
}

#[test]
fn a_lamp_on_a_pale_path_turns_it_amber_not_white() {
    use code2quest::render::Light;
    let path = Rgb(0xc0, 0xb8, 0xd8);
    let mut c = Canvas::new(200, 200, path);
    let lamp = Light {
        x: 100,
        y: 100,
        radius: 30.0,
        warm: None,
    };
    c.glow(&[lamp], Rgb(0xf7, 0xe0, 0x7a), Rgb(0xf7, 0xa0, 0x5b), 0.6);
    let heart = c.get(100, 100);
    assert!(
        heart.luma() > path.luma(),
        "brighter at the heart: {heart:?}"
    );
    assert!(
        heart.0 > heart.2 && heart.2 < path.2,
        "warm, with less blue than the path: {heart:?}"
    );
}
