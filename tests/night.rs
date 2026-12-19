//! After dark outdoors the scenery changes colour instead of going under a veil: a night file
//! in `assets/night/` goes on top of the map's biome, dusk and dawn sit two thirds of the way
//! there, tiles that give light keep their warm colours, people take a light cool tint, and no
//! light follows the party.

use code2quest::app::mapdraw::Painter;
use code2quest::app::{Ctx, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Daylight, Rgb};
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

fn rgb(hex: &str) -> Rgb {
    Rgb::parse(hex).unwrap()
}

#[test]
fn a_night_goes_on_top_of_its_biome_and_twilight_is_most_of_the_way() {
    let a = assets(&[
        // Two biomes that both recolour `j`; only `moor` has a night of its own.
        ("assets/palettes/moor.toml", colour('j', "#ff00ff")),
        ("assets/palettes/fen.toml", colour('j', "#00ff00")),
        ("assets/night/moor.toml", colour('h', "#0000ff")),
        ("assets/night/default.toml", colour('h', "#ff0000")),
    ]);
    let art = Art::load(&a).expect("art loads");
    let at = |biome: Option<&str>, light, key| {
        let i = art.palette.index(key).unwrap() as usize;
        art.scene_palettes(biome, light).0.colors[i]
    };
    let day_h = art.palette.colors[art.palette.index('h').unwrap() as usize];
    // A key the night does not list keeps the biome's colour.
    assert_eq!(at(Some("moor"), Daylight::Night, 'j'), rgb("#ff00ff"));
    // A key it lists takes the night's.
    assert_eq!(at(Some("moor"), Daylight::Night, 'h'), rgb("#0000ff"));
    // A biome with no night takes the default one, still over its own colours.
    assert_eq!(at(Some("fen"), Daylight::Night, 'h'), rgb("#ff0000"));
    assert_eq!(at(Some("fen"), Daylight::Night, 'j'), rgb("#00ff00"));
    // The base palette takes the default.
    assert_eq!(at(None, Daylight::Night, 'h'), rgb("#ff0000"));
    // Dusk and dawn: two thirds of the way from day to night.
    assert_eq!(
        at(Some("moor"), Daylight::Twilight, 'h'),
        day_h.lerp(rgb("#0000ff"), 0.65)
    );
    assert_eq!(at(Some("moor"), Daylight::Day, 'h'), day_h);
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
fn a_window_keeps_its_gold_and_lemon_at_night() {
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
    let (scene, _) = art.scene_palettes(None, Daylight::Night);
    let dimmed = scene.named("gold");
    assert_ne!(
        dimmed,
        day("gold"),
        "the real night dims the scenery's gold"
    );

    let mut c = Canvas::new(80, 48, Rgb(0, 0, 0));
    let mut p = Painter::new_at(&art, &content, &field, 0, Daylight::Night);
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
            "the window shows the day's {name}"
        );
        assert!(
            !window.contains(&scene.named(name)),
            "and not the night's {name}"
        );
    }
}

#[test]
fn people_take_a_cool_tint_after_dark() {
    let art = Art::load(&Assets::embedded()).unwrap();
    let skin = |light| art.people_palette(light).named("skin");
    let (day, dusk, night) = (
        skin(Daylight::Day),
        skin(Daylight::Twilight),
        skin(Daylight::Night),
    );
    assert_eq!(day, art.palette.named("skin"));
    assert!(
        day.0 > dusk.0 && dusk.0 > night.0,
        "{day:?} {dusk:?} {night:?}"
    );
    assert!(night.2 < day.2 + 40, "a light tint: {day:?} {night:?}");
}

/// The map canvas with the party at (`x`, `y`) of Saltmere at `hour`.
fn saltmere(x: i32, y: i32, hour: u64) -> (Canvas, Daylight) {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.warp("saltmere", x, y);
    let s = app.session.as_mut().unwrap();
    s.g.time.advance_to_hour(hour);
    // Big enough for the whole map, so the camera does not move with the party.
    let area = Rect::new(0, 0, 120, 40);
    let s = app.session.as_ref().unwrap();
    (view::map_canvas(&app, s, area), view::daylight(s))
}

#[test]
fn no_light_follows_the_party_outdoors() {
    for hour in [20, 22, 5] {
        let ((here, light), (away, _)) = (saltmere(6, 7, hour), saltmere(15, 7, hour));
        assert_ne!(light, Daylight::Day, "{hour}:00 is after dark");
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
