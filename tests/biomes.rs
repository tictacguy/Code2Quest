//! Biome palettes: a map that names a biome draws its scenery with the colours of
//! `assets/palettes/<biome>.toml`, people keep the base ones, and `--check` catches unknown
//! biomes, bad biome files and biome colours no tile shows. Ground textures go up to 128.

use code2quest::app::mapdraw::{Item, Painter, paint_items};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Rgb};

const MAGENTA: Rgb = Rgb(0xff, 0x00, 0xff);

/// One recoloured key in a biome file.
fn biome(key: char) -> String {
    format!("[[color]]\nkey = \"{key}\"\nname = \"test-{key}\"\nhex = \"#ff00ff\"\n")
}

/// A town of grass only, 20 x 16 tiles.
const MEADOW: &str = r#"
id = "meadow"
name = "Meadow"
kind = "town"
region = "Test"
biome = "test"
grid = '''
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGGGGGG
'''

[legend]
"G" = "grass"
"#;

/// The real content with a `test` biome, the meadow, and `change` applied to each file.
fn assets(extra: &[(&str, String)], change: impl Fn(&str, &str) -> String) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), change(p, t)))
        .chain(extra.iter().map(|(p, t)| (p.to_string(), t.clone())))
        .chain([("data/maps/meadow.toml".to_string(), MEADOW.to_string())])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(a: &Assets) -> (Art, Result<Content, Vec<String>>) {
    let art = Art::load(a).expect("art loads");
    let content = Content::load(a, &art);
    (art, content)
}

fn game(c: &Content) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    GameState::new(1, hero, c)
}

/// A square texture of `j`, with `K` in its top left pixel.
fn texture(name: &str, side: usize) -> String {
    let mut t = format!("sprite {name}\nsize {side} {side}\nframe base\n");
    for y in 0..side {
        let row: String = (0..side)
            .map(|x| if x == 0 && y == 0 { 'K' } else { 'j' })
            .collect();
        t.push_str(&row);
        t.push('\n');
    }
    t
}

/// Grass drawn with the given sprite.
fn grass_is(sprite: &'static str) -> impl Fn(&str, &str) -> String {
    move |p: &str, t: &str| {
        if p == "data/tiles.toml" {
            t.replacen(
                "id = \"grass\"\nsprite = \"grass\"",
                &format!("id = \"grass\"\nsprite = \"{sprite}\""),
                1,
            )
        } else {
            t.to_string()
        }
    }
}

#[test]
fn scenery_takes_the_biome_and_people_keep_the_base() {
    let a = assets(&[("assets/palettes/test.toml", biome('j'))], |_, t| {
        t.to_string()
    });
    let (art, content) = load(&a);
    let content = content.expect("loads");
    let base_j = art.palette.colors[art.palette.index('j').unwrap() as usize];
    let g = game(&content);
    let field = Field::enter("meadow", &g, &content);
    assert_eq!(field.biome.as_deref(), Some("test"), "battles can read it");
    let mut plain = Field::enter("meadow", &g, &content);
    plain.biome = None;

    let mut painted = Painter::new(&art, &content, &field, 0);
    let mut before = Painter::new(&art, &content, &plain, 0);
    painted.prepare(0, 0, 19, 15);
    before.prepare(0, 0, 19, 15);
    let mut changed = 0;
    for y in 16..240 {
        for x in 16..304 {
            let (now, was) = (painted.ground_px(x, y), before.ground_px(x, y));
            if now != was {
                assert_eq!((was, now), (base_j, MAGENTA), "at {x},{y}");
                changed += 1;
            }
        }
    }
    assert!(changed > 0, "the grass shows the biome");

    // The same sprite as scenery and as a person: only scenery takes the biome.
    let item = |scenery| Item {
        feet: 64,
        x: 0,
        y: 0,
        sprite: "grass".into(),
        frame: "base".into(),
        recolor: Vec::new(),
        shadow: None,
        scenery,
        lit: false,
    };
    let draw = |scenery| {
        let mut c = Canvas::new(64, 64, Rgb(0, 0, 0));
        let pals = painted.palettes(&art.palette);
        paint_items(&mut c, &art, pals, &mut [item(scenery)], 0, 0);
        (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .map(|(x, y)| c.get(x, y))
            .collect::<Vec<_>>()
    };
    assert!(draw(true).contains(&MAGENTA));
    assert!(
        !draw(false).contains(&MAGENTA),
        "people keep the base palette"
    );
    assert!(draw(false).contains(&base_j));
}

#[test]
fn check_catches_bad_biomes() {
    // The meadow names `test`, and there is no such file.
    let (_, missing) = load(&assets(&[], |_, t| t.to_string()));
    let errors = missing.unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "map meadow: unknown biome test (no assets/palettes/test.toml)"),
        "{errors:?}"
    );

    // A key the base palette lacks is refused when the art loads.
    let a = assets(&[("assets/palettes/test.toml", biome('~'))], |_, t| {
        t.to_string()
    });
    let e = Art::load(&a).unwrap_err();
    assert!(e.starts_with("assets/palettes/test.toml: key '~'"), "{e}");

    // Blush is on people's cheeks only: recolouring it in a biome changes nothing, so --check
    // warns.
    let a = assets(
        &[("assets/palettes/test.toml", biome('j') + &biome('6'))],
        |_, t| t.to_string(),
    );
    let content = load(&a).1.expect("a warning is not an error");
    assert_eq!(
        content
            .warnings
            .iter()
            .filter(|w| w.starts_with("biome test"))
            .collect::<Vec<_>>(),
        vec!["biome test: no tile uses key '6'"]
    );
}

#[test]
fn ground_textures_go_up_to_128_and_repeat_by_world_pixel() {
    let biome_file = ("assets/palettes/test.toml", biome('j'));
    for (side, ok) in [(128, true), (144, false), (40, false)] {
        let a = assets(
            &[
                biome_file.clone(),
                ("assets/sprites/big.sprite", texture("big_grass", side)),
            ],
            grass_is("big_grass"),
        );
        let (_, content) = load(&a);
        match content {
            Ok(_) => assert!(ok, "{side} should be refused"),
            Err(e) => {
                assert!(!ok, "{side} should load: {e:?}");
                assert!(
                    e.iter().any(|e| e
                        == "tile grass: ground sprites are a multiple of 16 pixels a side, up to 128"),
                    "{e:?}"
                );
            }
        }
    }

    let a = assets(
        &[
            biome_file,
            ("assets/sprites/big.sprite", texture("big_grass", 128)),
        ],
        grass_is("big_grass"),
    );
    let (art, content) = load(&a);
    let content = content.unwrap();
    let field = Field::enter("meadow", &game(&content), &content);
    let mut p = Painter::new(&art, &content, &field, 0);
    p.prepare(0, 0, 19, 15);
    let ink = art.palette.colors[0];
    for y in 100..140 {
        for x in 16..176 {
            assert_eq!(p.ground_px(x, y), p.ground_px(x + 128, y), "{x},{y}");
            let corner = x % 128 == 0 && y % 128 == 0;
            assert_eq!(p.ground_px(x, y) == ink, corner, "{x},{y}");
        }
    }
}
