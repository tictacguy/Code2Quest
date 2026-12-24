//! The walls of a room: the back wall is seen from the front (frames l c r), the sides, the
//! wall at the bottom and what divides the room from above (`WALL_PIECES`). Only indoors, and
//! only for sprites that have those pieces: any other wall is drawn as it always was.

use code2quest::app::mapdraw::{Painter, TILE};
use code2quest::assets::Assets;
use code2quest::content::{Autotile, Content, Layer, WALL_PIECES};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, DrawOpts, Rgb};

const BG: Rgb = Rgb(0x80, 0xa0, 0x60);
const FRONT: [&str; 3] = ["l", "c", "r"];
/// How the drawings below write each of `WALL_PIECES`, in the same order.
const SIGNS: &str = "[]AB-<>LJY|^!TWE";

/// A wall whose frames say which they are: a pixel in ink at the far corner, and their number
/// in the first ones of the top row.
fn wall_sprite(name: &str, pieces: &[&str]) -> String {
    let mut s = format!("\nsprite {name}\nsize 16 16\n");
    for (n, frame) in FRONT.iter().chain(pieces).enumerate() {
        s += &format!("frame {frame}\n");
        for y in 0..16 {
            for x in 0..16 {
                let ink = (y == 0 && x < 5 && n >> x & 1 == 1) || (x, y) == (15, 15);
                s.push(if ink { 'm' } else { 'w' });
            }
            s.push('\n');
        }
    }
    s
}

fn wall_tile(id: &str, autotile: &str) -> String {
    format!(
        "\n[[tile]]\nid = \"{id}\"\nsprite = \"{id}\"\nwalk = false\nglyph = \"#\"\n\
         color = \"red\"\nlayer = \"structure\"\nautotile = \"{autotile}\"\n"
    )
}

/// The real content plus a room of `kind`, its walls of a sprite with `pieces`.
fn load(kind: &str, pieces: &[&str], grid: &[&str]) -> Result<(Art, Content), Vec<String>> {
    // What hangs on a wall: one pixel, so the wall under it can be read.
    let hung = "\nsprite test_hung\nsize 16 16\nframe base\n".to_string()
        + &"................\n".repeat(8)
        + "........r.......\n"
        + &"................\n".repeat(7);
    let sprites = wall_sprite("test_wall", pieces) + &hung;
    let tiles = wall_tile("test_wall", "wall") + &wall_tile("test_hung", "overlay");
    let room = format!(
        "id = \"yard\"\nname = \"Yard\"\nkind = \"{kind}\"\nregion = \"Test\"\n\
         grid = '''\n{}\n'''\n\n[legend]\n\".\" = \"floor_wood\"\n\"#\" = \"test_wall\"\n\
         \"o\" = \"test_hung\"\n",
        grid.join("\n")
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
            ("assets/sprites/tiles/test_wall.sprite".into(), sprites),
            ("data/maps/yard.toml".into(), room),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art)?;
    Ok((art, content))
}

/// A field on a map, and its structures with their shadows on plain ground.
fn painted(art: &Art, content: &Content, map: &str) -> (Field, Canvas) {
    let class = &content.classes[0];
    let look = class.hero_sprite();
    let hero = Character::new("hero", "Wren", class, look, class.base, content);
    let g = GameState::new(1, hero, content);
    let field = Field::enter(map, &g, content);
    let (w, h) = (field.width, field.height);
    let mut c = Canvas::new((w * TILE) as usize, (h * TILE) as usize, BG);
    Painter::new(art, content, &field, 0).paint_structures(&mut c, 0, 0, (0, 0, w - 1, h - 1));
    (field, c)
}

/// The room as drawn: each wall cell as the sign of the frame it shows.
fn read(kind: &str, pieces: &[&str], grid: &[&str]) -> Vec<String> {
    let (art, content) = load(kind, pieces, grid).expect("content loads");
    let (_, c) = painted(&art, &content, "yard");
    let signs: Vec<char> = "lcr".chars().chain(SIGNS.chars()).collect();
    let at = |x: usize, y: usize| c.get(x, y);
    grid.iter()
        .enumerate()
        .map(|(y, row)| {
            row.char_indices()
                .map(|(x, ch)| {
                    if ch == '.' {
                        return '.';
                    }
                    let (px, py) = (x * TILE as usize, y * TILE as usize);
                    let ink = at(px + 15, py + 15);
                    let n: usize = (0..5)
                        .map(|b| usize::from(at(px + b, py) == ink) << b)
                        .sum();
                    signs[n]
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_room_has_a_back_wall_sides_and_a_bottom_with_its_door() {
    let grid = [
        "#########",
        "##o#o#o##",
        "#.......#",
        "#.......#",
        "####.####",
    ];
    let want = [
        "AcccccccB",
        "AcccccccB",
        "[.......]",
        "[.......]",
        "L-->.<--J",
    ];
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn a_wall_down_the_room_is_seen_from_above_from_end_to_end() {
    // From the back wall, from the bottom, and between the two.
    let grid = [
        "###########",
        "#####o#####",
        "#...#.....#",
        "#...#..#..#",
        "#......#..#",
        "#.#....#..#",
        "###########",
    ];
    let want = [
        "AcccTcccccB",
        "AcccTcccccB",
        "[...|.....]",
        "[...!..^..]",
        "[......|..]",
        "[.^....|..]",
        "L-Y----Y--J",
    ];
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn a_wall_across_the_room_shows_its_front_and_joins_the_others() {
    let grid = [
        "###########",
        "#....#....#",
        "###..#..###",
        "#....#....#",
        "#.####....#",
        "#....#....#",
        "#....####.#",
        "#....#....#",
        "#.........#",
        "###########",
    ];
    let want = [
        "AccccTccccB",
        "[....|....]",
        "Acr..|..lcB",
        "[....|....]",
        "[.lccW....]",
        "[....|....]",
        "[....Eccr.]",
        "[....|....]",
        "[.........]",
        "L---------J",
    ];
    // The divider ends above open floor.
    let mut want = want.map(String::from);
    want[7] = "[....!....]".into();
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn a_divider_that_starts_with_a_wall_across_joins_its_front() {
    // Two rooms in a corner of the first: the wall across is two rows high.
    let grid = [
        "#########",
        "#.......#",
        "#..######",
        "#..######",
        "#..#....#",
        "#..#....#",
        "#.......#",
        "#########",
    ];
    let want = [
        "AcccccccB",
        "[.......]",
        "[..EccccB",
        "[..EccccB",
        "[..|....]",
        "[..!....]",
        "[.......]",
        "L-------J",
    ];
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn what_hangs_on_the_back_wall_alone_keeps_the_front_under_it() {
    // A bookcase stands in the wall's lower row on both sides of a hearth.
    let grid = ["#######", "#..o..#", "#.....#", "###o###"];
    let want = ["AcccccB", "[..c..]", "[.....]", "L-----J"];
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn outdoors_and_without_the_pieces_walls_are_as_before() {
    let grid = ["#####", "##o##", "#...#", "#.#.#", "##.##"];
    let before = ["lcccr", "lcccr", "l...l", "l.l.l", "lr.lr"];
    assert_eq!(read("interior", &[], &grid), before);
    assert_eq!(read("town", &WALL_PIECES, &grid), before);
}

#[test]
fn a_sprite_has_every_piece_or_none() {
    let some: Vec<&str> = WALL_PIECES
        .into_iter()
        .filter(|p| !["v_top", "tee_l"].contains(p))
        .collect();
    let errors = load("interior", &some, &["###", "#.#", "###"]).unwrap_err();
    assert_eq!(
        errors,
        [
            "tile test_wall: sprite test_wall has some of the wall pieces seen from above, \
             not v_top tee_l"
        ]
    );
}

#[test]
fn the_shadows_of_walls_do_not_depend_on_the_pieces() {
    let grid = ["#####", "#...#", "#.#.#", "#...#", "##.##"];
    let floor = |pieces: &[&str]| -> Vec<Rgb> {
        let (art, content) = load("interior", pieces, &grid).expect("content loads");
        let (_, c) = painted(&art, &content, "yard");
        let on_floor = |x: usize, y: usize| grid[y / 16].as_bytes()[x / 16] == b'.';
        (0..c.height)
            .flat_map(|y| (0..c.width).map(move |x| (x, y)))
            .filter(|&(x, y)| on_floor(x, y))
            .map(|(x, y)| c.get(x, y))
            .collect()
    };
    let with = floor(&WALL_PIECES);
    assert_eq!(with, floor(&[]));
    assert!(with.iter().any(|p| *p != BG), "the walls cast shadows");
}

/// The inn, the keep and the lighthouse have walls of their own, set by hand: each wall and
/// what hangs on it is drawn by the old rule, which looks left and right only.
#[test]
fn walls_set_by_hand_are_drawn_as_before() {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    for map in ["inn", "reedholm_keep", "lighthouse_gran"] {
        let (field, c) = painted(&art, &content, map);
        let palette = art.scene_palette(field.biome.as_deref());
        let def = |x: i32, y: i32| {
            let d = &content.tiles[field.tile(x, y)?];
            (d.layer == Layer::Structure).then_some(d)
        };
        let kind = |x: i32, y: i32| def(x, y).and_then(|d| d.autotile);
        let wallish =
            |x: i32, y: i32| matches!(kind(x, y), Some(Autotile::Wall | Autotile::Overlay));
        let mut walls = 0;
        for (ty, tx) in (0..field.height).flat_map(|y| (0..field.width).map(move |x| (y, x))) {
            // A cell with something hung on it, or under it, is not the wall's alone.
            if kind(tx, ty) != Some(Autotile::Wall) || kind(tx, ty + 1) == Some(Autotile::Overlay) {
                continue;
            }
            let frame = match (wallish(tx - 1, ty), wallish(tx + 1, ty)) {
                (false, _) => "l",
                (true, false) => "r",
                _ => "c",
            };
            let d = def(tx, ty).expect("a wall");
            let sp = art.sprite(&d.sprite).expect("its sprite");
            for p in WALL_PIECES {
                assert!(sp.frame(p).is_none(), "{} has {p}", d.sprite);
            }
            let mut want = Canvas::new(16, 16, BG);
            want.draw(palette, sp, frame, 0, 0, DrawOpts::default());
            for (y, x) in (0..16).flat_map(|y| (0..16).map(move |x| (y, x))) {
                let at = ((tx * TILE) as usize + x, (ty * TILE) as usize + y);
                assert_eq!(c.get(at.0, at.1), want.get(x, y), "{map} ({tx}, {ty})");
            }
            walls += 1;
        }
        println!("{map}: {walls} walls");
        // The lighthouse's round walls are objects, which no wall rule looks at: no cell of it is
        // compared, and this says so if that changes.
        assert_eq!(walls == 0, map == "lighthouse_gran", "{map}: {walls} walls");
    }
}
