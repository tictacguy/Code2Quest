//! Whole buildings with `wall_shadow` cast the shadow of a wall in tiles: their own cell and
//! the `block` cells under their sprite shade the ground to their right and below them, once
//! per pixel, never on a structure. Buildings without it cast nothing, as before.

use code2quest::app::mapdraw::{Painter, TILE};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Rgb};
use code2quest::ui::INK;
use std::collections::HashSet;

/// The ground colour the shadows fall on.
const BG: Rgb = Rgb(0x80, 0xa0, 0x60);
/// The test house: 3 tiles a side, solid.
const HOUSE: usize = 48;
/// The map, in tiles: the house with the field on the left half, the one without on the right.
const W: i32 = 32;
const H: i32 = 12;
/// How far right the second half starts.
const HALF: i32 = 16;

fn house_sprite() -> String {
    let mut s = format!("sprite test_house\nsize {HOUSE} {HOUSE}\nframe base\n");
    for _ in 0..HOUSE {
        s.push_str(&"m".repeat(HOUSE));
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

/// One half of the map, from its top left: the house stands on (5, 6), so its sprite
/// covers columns 4 to 6 and rows 4 to 6, all of them `block` but the house's own cell. A
/// stone wall stands right of the house's top row, and a lone block far from any sprite.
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

fn map() -> String {
    let mut grid = String::new();
    for row in HALF_GRID {
        grid.push_str(row);
        grid.push_str(&row.replace('H', "P"));
        grid.push('\n');
    }
    format!(
        "id = \"yard\"\nname = \"Yard\"\nkind = \"town\"\nregion = \"Test\"\n\
         grid = '''\n{grid}'''\n\n[legend]\n\".\" = \"sand\"\n\"b\" = \"block\"\n\
         \"#\" = \"wall_stone\"\n\"H\" = \"test_house\"\n\"P\" = \"test_house_plain\"\n"
    )
}

fn load(extra_tiles: &str) -> Result<(Art, Content), Vec<String>> {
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
            ("data/maps/yard.toml".to_string(), map()),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art)?;
    Ok((art, content))
}

/// The whole map with only its structures and their shadows painted, on plain ground.
fn painted() -> Canvas {
    let (art, content) = load("").expect("content loads");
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

/// Every pixel off the structures and the casters, with whether it should be in shadow: the wedge of a wall
/// on the cell right of a caster, and the band of a wall on the cell below one.
fn check(c: &Canvas, x0: i32, casts_left: &HashSet<(i32, i32)>, casts_down: &HashSet<(i32, i32)>) {
    let dark = BG.lerp(INK, 0.35);
    let wall = (x0 + 7, 4);
    for ty in 0..H {
        for tx in x0..x0 + HALF {
            // The wall and the house's own cells take no shadow: they are covered anyway.
            if (tx, ty) == wall || casts_left.contains(&(tx, ty)) {
                continue;
            }
            for dy in 0..TILE {
                for dx in 0..TILE {
                    let left = casts_left.contains(&(tx - 1, ty)) && dx < 4 - dy / 8;
                    let above = casts_down.contains(&(tx, ty - 1)) && dy < 3;
                    let want = if left || above { dark } else { BG };
                    let (x, y) = ((tx * TILE + dx) as usize, (ty * TILE + dy) as usize);
                    assert_eq!(
                        c.get(x, y),
                        want,
                        "cell ({tx}, {ty}) pixel ({dx}, {dy}): {}",
                        if want == BG { "lit" } else { "in shadow" }
                    );
                }
            }
        }
    }
}

/// The house's cells in a half: its own and the blocks under its sprite.
fn footprint(x0: i32) -> HashSet<(i32, i32)> {
    (4..=6)
        .flat_map(|x| (4..=6).map(move |y| (x0 + x, y)))
        .collect()
}

#[test]
fn a_building_with_wall_shadow_shades_right_and_below_like_a_wall() {
    let c = painted();
    let wall = (7, 4);
    // The wall shades right and down; the house's cells shade right and down too. The cell
    // under the wall and right of the house is shaded by both, once.
    let mut left = footprint(0);
    left.insert(wall);
    let mut down = footprint(0);
    down.insert(wall);
    check(&c, 0, &left, &down);
}

#[test]
fn a_building_without_it_casts_nothing() {
    let c = painted();
    // Only the wall shades: the plain house and its blocks leave the sand as it was.
    let wall = HashSet::from([(HALF + 7, 4)]);
    check(&c, HALF, &wall, &wall);
}

#[test]
fn wall_shadow_is_only_for_objects() {
    let ground = "\n[[tile]]\nid = \"test_shady_sand\"\nsprite = \"sand\"\nwalk = true\n\
                  glyph = \"~\"\ncolor = \"red\"\nwall_shadow = true\n";
    let Err(errors) = load(ground) else {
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
