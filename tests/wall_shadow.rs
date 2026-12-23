//! Whole buildings with `wall_shadow` cast a shadow on the ground: their sprite's own shape,
//! moved right and down by `BUILDING_SHADOW`, in the colour of the shadows of walls. Shadows
//! of walls and buildings make one mask, so a pixel in both is darkened once, and none falls
//! on a structure. A building's shadow does not fall on water either. Buildings without the
//! field cast nothing, as before; the `block` cells around a building only block the way.
//! Indoors the shift is `building_shadow`'s, shorter for shorter furniture.

use code2quest::app::mapdraw::{BUILDING_SHADOW, Painter, TILE, building_shadow};
use code2quest::assets::Assets;
use code2quest::content::{Content, MapKind};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Rgb};
use code2quest::ui::INK;

/// The ground colour the shadows fall on.
const BG: Rgb = Rgb(0x80, 0xa0, 0x60);
/// The test house: 3 tiles a side, with a hole at the bottom (between stilts) and its top
/// right corner cut off.
const HOUSE: i32 = 48;
/// The map, in tiles: the house with the field on the left half, the one without on the right.
const W: i32 = 32;
const H: i32 = 12;
/// How far right the second half starts.
const HALF: i32 = 16;
/// Where the house stands in each half, and the top left of its sprite in pixels.
const AT: (i32, i32) = (5, 6);
const SPRITE_AT: (i32, i32) = (
    AT.0 * TILE + TILE / 2 - HOUSE / 2,
    AT.1 * TILE + TILE - HOUSE,
);
/// The stone wall right of the house's top row.
const WALL: (i32, i32) = (7, 4);

/// Whether the house's sprite has a pixel at (x, y).
fn solid(x: i32, y: i32) -> bool {
    let inside = (0..HOUSE).contains(&x) && (0..HOUSE).contains(&y);
    let hole = (20..28).contains(&x) && (40..HOUSE).contains(&y);
    let corner = x >= HOUSE - 8 && y < 8;
    inside && !hole && !corner
}

fn house_sprite() -> String {
    let mut s = format!("sprite test_house\nsize {HOUSE} {HOUSE}\nframe base\n");
    for y in 0..HOUSE {
        for x in 0..HOUSE {
            s.push(if solid(x, y) { 'm' } else { '.' });
        }
        s.push('\n');
    }
    s
}

fn house_tile(id: &str, glyph: char, extra: &str) -> String {
    format!(
        "\n[[tile]]\nid = \"{id}\"\nsprite = \"test_house\"\nwalk = true\nencounter = 0\n\
         glyph = \"{glyph}\"\ncolor = \"red\"\ntall = true\nlayer = \"object\"\nshadow = false\n{extra}"
    )
}

/// One half of the map, from its top left: the house on (5, 6) with `block` under its
/// sprite, the stone wall on (7, 4), and a lone block far from anything.
const HALF_GRID: [&str; 12] = [
    "................",
    "................",
    "................",
    "................",
    "....bbb#........",
    "....bbb.........",
    "....bHb...b.....",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// The same half with water in the house's shadow: right of it, where the wall's cell is not,
/// and in the row under it.
const WET_GRID: [&str; 12] = [
    "................",
    "................",
    "................",
    "................",
    "....bbb#........",
    "....bbbw........",
    "....bHbw..b.....",
    "....wwww........",
    "................",
    "................",
    "................",
    "................",
];

/// Whether a cell of a half is water in `WET_GRID`.
fn wet(x0: i32, x: i32, y: i32) -> bool {
    let (tx, ty) = (x.div_euclid(TILE) - x0, y.div_euclid(TILE));
    WET_GRID[ty as usize].as_bytes()[tx as usize] == b'w'
}

fn map(kind: &str, half: &[&str; 12]) -> String {
    let mut grid = String::new();
    for row in half {
        grid.push_str(row);
        grid.push_str(&row.replace('H', "P"));
        grid.push('\n');
    }
    format!(
        "id = \"yard\"\nname = \"Yard\"\nkind = \"{kind}\"\nregion = \"Test\"\n\
         grid = '''\n{grid}'''\n\n[legend]\n\".\" = \"sand\"\n\"b\" = \"block\"\n\
         \"#\" = \"wall_stone\"\n\"w\" = \"water\"\n\"H\" = \"test_house\"\n\"P\" = \"test_house_plain\"\n"
    )
}

fn load(
    kind: &str,
    extra_tiles: &str,
    half: &[&str; 12],
) -> Result<(Art, Content), Vec<String>> {
    let tiles = format!(
        "{}{}{extra_tiles}",
        house_tile("test_house", 'H', "wall_shadow = true\n"),
        house_tile("test_house_plain", 'P', ""),
    );
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                format!("{t}\n{tiles}")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            (
                "assets/sprites/tiles/test_house.sprite".to_string(),
                house_sprite(),
            ),
            ("data/maps/yard.toml".to_string(), map(kind, half)),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art)?;
    Ok((art, content))
}

/// The whole map, a town, each half laid out as `half`, with only its structures and their
/// shadows painted, on plain ground.
fn painted(half: &[&str; 12]) -> Canvas {
    painted_in("town", half)
}

/// The same on a map of `kind`.
fn painted_in(kind: &str, half: &[&str; 12]) -> Canvas {
    let (art, content) = load(kind, "", half).expect("content loads");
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
    let field = Field::enter("yard", &g, &content);
    let painter = Painter::new(&art, &content, &field, 0);
    let mut c = Canvas::new((W * TILE) as usize, (H * TILE) as usize, BG);
    painter.paint_structures(&mut c, 0, 0, (0, 0, W - 1, H - 1));
    c
}

/// Whether a pixel of a half lies in the wall's shadow: the wedge on the cell right of it and
/// the band on the cell below it.
fn wall_shadow(x0: i32, x: i32, y: i32) -> bool {
    let (tx, ty) = (x.div_euclid(TILE), y.div_euclid(TILE));
    let (dx, dy) = (x.rem_euclid(TILE), y.rem_euclid(TILE));
    let wall = (x0 + WALL.0, WALL.1);
    ((tx - 1, ty) == wall && dx < 4 - dy / 8) || ((tx, ty - 1) == wall && dy < 3)
}

/// Whether a pixel of a half lies in the house's shadow: its shape, moved.
fn house_shadow(x0: i32, x: i32, y: i32) -> bool {
    house_shadow_by(BUILDING_SHADOW, x0, x, y)
}

/// The same, the shape moved by `shift`.
fn house_shadow_by(shift: (i32, i32), x0: i32, x: i32, y: i32) -> bool {
    let (sx, sy) = shift;
    solid(x - x0 * TILE - SPRITE_AT.0 - sx, y - SPRITE_AT.1 - sy)
}

/// Every pixel of a half but the wall's own cell: in shadow when `dark` says so, otherwise
/// as it was. Returns how many are in shadow.
fn check(c: &Canvas, x0: i32, dark: impl Fn(i32, i32) -> bool) -> usize {
    let shaded = BG.lerp(INK, 0.35);
    let mut n = 0;
    for y in 0..H * TILE {
        for x in x0 * TILE..(x0 + HALF) * TILE {
            if (x.div_euclid(TILE), y.div_euclid(TILE)) == (x0 + WALL.0, WALL.1) {
                continue;
            }
            let want = if dark(x, y) { shaded } else { BG };
            n += usize::from(want == shaded);
            assert_eq!(
                c.get(x as usize, y as usize),
                want,
                "pixel ({x}, {y}): {}",
                if want == BG { "lit" } else { "in shadow" }
            );
        }
    }
    n
}

#[test]
fn a_building_with_wall_shadow_casts_its_own_shape_moved() {
    let c = painted(&HALF_GRID);
    // The house's shape moved right and down, and the wall's wedge and band, darkened once
    // where they meet; nothing on the wall's cell, which the house's shadow crosses.
    let n = check(&c, 0, |x, y| wall_shadow(0, x, y) || house_shadow(0, x, y));
    assert!(n > 2000, "{n} pixels in shadow");
    // The shadow reaches the full height of the house on its right and runs under its base.
    let (sx, sy) = BUILDING_SHADOW;
    let right = SPRITE_AT.0 + HOUSE + sx - 1;
    let below = SPRITE_AT.1 + HOUSE + sy - 1;
    let dark = BG.lerp(INK, 0.35);
    // (Its top row has the wall beside it.)
    for y in [SPRITE_AT.1 + TILE + sy, SPRITE_AT.1 + HOUSE] {
        assert_eq!(
            c.get(right as usize, y as usize),
            dark,
            "right of the house at {y}"
        );
    }
    assert_eq!(c.get((SPRITE_AT.0 + sx) as usize, below as usize), dark);
}

#[test]
fn a_building_without_it_casts_nothing() {
    let c = painted(&HALF_GRID);
    // Only the wall shades: the plain house and its blocks leave the sand as it was.
    check(&c, HALF, |x, y| wall_shadow(HALF, x, y));
}

#[test]
fn wall_shadow_is_only_for_objects() {
    let ground = "\n[[tile]]\nid = \"test_shady_sand\"\nsprite = \"sand\"\nwalk = true\n\
                  glyph = \"~\"\ncolor = \"red\"\nwall_shadow = true\n";
    let Err(errors) = load("town", ground, &HALF_GRID) else {
        panic!("the content is refused");
    };
    assert!(
        errors
            .iter()
            .any(|e| e
                == "tile test_shady_sand: wall_shadow is only for objects (layer = \"object\")"),
        "{errors:?}"
    );
}

#[test]
fn a_building_casts_no_shadow_on_water() {
    let c = painted(&WET_GRID);
    // The house's shadow darkens the sand around the water and stops at its cells; the wall's
    // shadow is as before, on the water too.
    let n = check(&c, 0, |x, y| {
        wall_shadow(0, x, y) || (house_shadow(0, x, y) && !wet(0, x, y))
    });
    assert!(n > 1500, "{n} pixels in shadow");
    // Water the house's shadow would have reached: on the right and under it.
    let wet_in_shadow = (0..H * TILE)
        .flat_map(|y| (0..HALF * TILE).map(move |x| (x, y)))
        .filter(|&(x, y)| house_shadow(0, x, y) && wet(0, x, y) && !wall_shadow(0, x, y))
        .count();
    assert!(
        wet_in_shadow > 300,
        "{wet_in_shadow} pixels of water kept lit"
    );
}

#[test]
fn indoors_a_shadow_falls_as_far_as_the_sprite_is_tall() {
    // A chair, a keg or a sack one cell tall: close under it, not a block beside it.
    let indoors = |h| building_shadow(MapKind::Interior, h);
    assert_eq!(indoors(16), (2, 1));
    // A bar stool or a side shelf, a cell and a half; the throne; the test house.
    assert_eq!(indoors(24), (3, 2));
    assert_eq!(indoors(38), (4, 3));
    assert_eq!(indoors(HOUSE as usize), (6, 4));
    // Four cells and up: as far as outdoors.
    assert_eq!(indoors(64), BUILDING_SHADOW);
    assert_eq!(indoors(256), BUILDING_SHADOW);
    // Outdoors every sprite casts the full shift, however short.
    for kind in [MapKind::Town, MapKind::Overworld, MapKind::Dungeon] {
        for h in [16, 24, 38, 48, 64, 256] {
            assert_eq!(building_shadow(kind, h), BUILDING_SHADOW, "{kind:?}, {h}");
        }
    }
}

#[test]
fn indoors_the_house_casts_its_shape_moved_less() {
    // The same house on an interior map: its shape moved by (6, 4), not (8, 5).
    let shift = building_shadow(MapKind::Interior, HOUSE as usize);
    assert_eq!(shift, (6, 4));
    let c = painted_in("interior", &HALF_GRID);
    let n = check(&c, 0, |x, y| {
        wall_shadow(0, x, y) || house_shadow_by(shift, 0, x, y)
    });
    assert!(n > 2000, "{n} pixels in shadow");
}
