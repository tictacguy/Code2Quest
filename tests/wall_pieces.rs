//! The walls of a room: the back wall is seen from the front (frames l c r), the sides, the
//! wall at the bottom and what divides the room from above (`WALL_PIECES`). Only indoors, and
//! only for sprites that have those pieces: any other wall is drawn as it always was.

use code2quest::app::mapdraw::{Painter, TILE};
use code2quest::assets::Assets;
use code2quest::content::{Autotile, Content, Layer, WALL_PIECES};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, DrawOpts, Rgb};
use code2quest::ui::INK;

const BG: Rgb = Rgb(0x80, 0xa0, 0x60);
const FRONT: [&str; 3] = ["l", "c", "r"];
/// How the drawings below write each of `WALL_PIECES`, in the same order.
const SIGNS: &str = "[]AB-<>LJY|^!TWE(=)twe{_}uxf";

/// A wall with every piece, all in one colour. Dividers are as wide as real ones, columns 4 to
/// 11 of the cell, and reach the side where they join the front of a wall.
fn thin_wall() -> String {
    let mut s = "\nsprite test_thin\nsize 16 16\n".to_string();
    for frame in FRONT.iter().chain(&WALL_PIECES) {
        let row = match *frame {
            "v" | "v_top" | "v_end" => "....wwwwwwww....\n",
            "tee_l" | "tee_l_up" | "tee_l_low" => "wwwwwwwwwwww....\n",
            "tee_r" | "tee_r_up" | "tee_r_low" => "....wwwwwwwwwwww\n",
            _ => "wwwwwwwwwwwwwwww\n",
        };
        s += &format!("frame {frame}\n{}", row.repeat(16));
    }
    s
}

/// A floor in one colour.
fn floor(id: &str, key: &str) -> (String, String) {
    let row = key.repeat(16) + "\n";
    (
        format!("\nsprite {id}\nsize 16 16\nframe base\n{}", row.repeat(16)),
        format!(
            "\n[[tile]]\nid = \"{id}\"\nsprite = \"{id}\"\nwalk = true\nglyph = \".\"\n\
             color = \"oak\"\nlayer = \"ground\"\n"
        ),
    )
}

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
    let (boards, slabs) = (floor("test_boards", "n"), floor("test_slabs", "l"));
    let sprites = wall_sprite("test_wall", pieces) + &hung + &thin_wall() + &boards.0 + &slabs.0;
    let tiles = wall_tile("test_wall", "wall")
        + &wall_tile("test_hung", "overlay")
        + &wall_tile("test_thin", "wall")
        + "\n[[tile]]\nid = \"test_chest\"\nsprite = \"test_hung\"\nwalk = false\nglyph = \"x\"\n\
           color = \"oak\"\nlayer = \"object\"\n"
        + &boards.1
        + &slabs.1;
    let room = format!(
        "id = \"yard\"\nname = \"Yard\"\nkind = \"{kind}\"\nregion = \"Test\"\n\
         grid = '''\n{}\n'''\n\n[legend]\n\".\" = \"test_boards\"\n\",\" = \"test_slabs\"\n\"#\" = \"test_wall\"\n\
         \"o\" = \"test_hung\"\n\"!\" = \"test_thin\"\n\"x\" = \"test_chest\"\n",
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
        "A=======B",
        "A_______B",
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
        "A===t=====B",
        "A___u_____B",
        "[...|.....]",
        "[...!..^..]",
        "[......|..]",
        "[.^....|..]",
        "L-Y----Y--J",
    ];
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn a_wall_of_one_cell_on_its_own_is_drawn_as_it_always_was() {
    let grid = ["#######", "#.....#", "#..#..#", "#.....#", "#######"];
    let old = read("town", &WALL_PIECES, &grid);
    let new = read("interior", &WALL_PIECES, &grid);
    assert_eq!(new[2].chars().nth(3), old[2].chars().nth(3));
    assert_eq!(new, ["AcccccB", "[.....]", "[..l..]", "[.....]", "L-----J"]);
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
        "[..e====B",
        "[..f____B",
        "[..|....]",
        "[..!....]",
        "[.......]",
        "L-------J",
    ];
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn a_wall_two_cells_high_has_one_cornice_and_one_skirting() {
    // The back wall is one cell high, the walls across the room two and one.
    let grid = [
        "###########",
        "#.........#",
        "#.####....#",
        "#.#o##....#",
        "#......##.#",
        "#.........#",
        "###########",
    ];
    let want = [
        "AcccccccccB",
        "[.........]",
        "[.(==)....]",
        "[.{__}....]",
        "[......lr.]",
        "[.........]",
        "L---------J",
    ];
    assert_eq!(read("interior", &WALL_PIECES, &grid), want);
}

#[test]
fn what_hangs_on_the_back_wall_alone_keeps_the_front_under_it() {
    // A bookcase stands in the wall's lower row on both sides of a hearth.
    let grid = ["#######", "#..o..#", "#.....#", "###o###"];
    let want = ["Acc=ccB", "[.._..]", "[.....]", "L-----J"];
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
            "tile test_wall: sprite test_wall has some of the pieces for the walls of a room, \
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

#[test]
fn a_divider_casts_its_shadow_from_its_own_edges() {
    let grid = [
        "!!!!!!!", "!.....!", "!..!..!", "!..!..!", "!.....!", "!!!!!!!",
    ];
    let (art, content) = load("interior", &WALL_PIECES, &grid).expect("content loads");
    let (_, c) = painted(&art, &content, "yard");
    let dark = BG.lerp(INK, 0.35);
    // The divider stands on cells (3, 2) and (3, 3), its wall from x 52 to 59; the cells round
    // it, away from the shadows of the room's own walls.
    let mut shaded = 0;
    for (y, x) in (32..80).flat_map(|y| (32..96).map(move |x| (y, x))) {
        if y < 64 && (52..60).contains(&x) {
            continue;
        }
        let beside = y < 64 && x >= 60 && x < 64 - (y % 16) / 8;
        let below = (64..67).contains(&y) && (52..60).contains(&x);
        shaded += usize::from(beside || below);
        let want = if beside || below { dark } else { BG };
        assert_eq!(c.get(x, y), want, "pixel ({x}, {y})");
    }
    assert_eq!(shaded, 2 * (8 * 4 + 8 * 3) + 3 * 8);
}

/// A room with its ground, and the same with its structures and their shadows on it.
fn with_ground(grid: &[&str]) -> (Canvas, Canvas) {
    let (art, content) = load("interior", &WALL_PIECES, grid).expect("content loads");
    let class = &content.classes[0];
    let look = class.hero_sprite();
    let hero = Character::new("hero", "Wren", class, look, class.base, &content);
    let g = GameState::new(1, hero, &content);
    let field = Field::enter("yard", &g, &content);
    let (w, h) = (field.width, field.height);
    let mut painter = Painter::new(&art, &content, &field, 0);
    let mut ground = Canvas::new((w * TILE) as usize, (h * TILE) as usize, BG);
    painter.prepare(0, 0, w - 1, h - 1);
    painter.paint_ground(&mut ground, 0, 0);
    let mut c = Canvas::new(ground.width, ground.height, BG);
    painter.paint_ground(&mut c, 0, 0);
    painter.paint_structures(&mut c, 0, 0, (0, 0, w - 1, h - 1));
    (ground, c)
}

#[test]
fn furniture_along_a_divider_stands_on_the_floor_of_its_own_room() {
    // Slabs on the left, under the chests too, though the boards across the wall are nearer.
    let grid = [
        "!!!!!!!!!!",
        "!,xxx!...!",
        "!,xxx!...!",
        "!,xxx!...!",
        "!,,,,....!",
        "!!!!!!!!!!",
    ];
    let (before, c) = with_ground(&grid);
    let (slabs, boards) = (before.get(24, 72), before.get(104, 72));
    assert_ne!(boards, slabs);
    for (y, dx) in (20..64).flat_map(|y| (0..4).map(move |dx| (y, dx))) {
        assert_eq!(c.get(80 + dx, y), slabs, "left of the wall ({dx}, {y})");
    }
    // On the other side, below the divider's shadow and the back wall's, boards.
    assert_eq!(c.get(95, 60), boards, "right of the wall");
}

#[test]
fn each_side_of_a_divider_has_the_floor_of_its_room() {
    // Boards on the left, slabs on the right; the divider starts beside a wall across.
    let grid = [
        "!!!!!!!!", "!.!!!!!!", "!.!,,,,!", "!.!,,,,!", "!.,,,,,!", "!!!!!!!!",
    ];
    let (before, c) = with_ground(&grid);
    // The middle of a cell of each floor.
    let (boards, slabs) = (before.get(24, 40), before.get(72, 40));
    assert_ne!(boards, slabs);
    let shadow = |on: bool, floor: Rgb| if on { floor.lerp(INK, 0.35) } else { floor };
    for ty in 1..=3 {
        for (dy, dx) in (0..16).flat_map(|dy| (0..4).map(move |dx| (dy, dx))) {
            let y = ty * 16 + dy;
            // The first cell hangs from the back wall, whose shadow does not stop beside it.
            let want = shadow(ty == 1 && dy < 3, boards);
            assert_eq!(c.get(32 + dx, y), want, "left of the wall ({dx}, {y})");
            // Its right side is the wall across; below that, slabs in the divider's shadow.
            if ty > 1 {
                let want = shadow(dx < 4 - dy / 8, slabs);
                assert_eq!(c.get(44 + dx, y), want, "right of the wall ({dx}, {y})");
            }
        }
    }
}

#[test]
fn the_shadow_of_the_back_wall_does_not_stop_at_a_divider() {
    let grid = ["!!!!!!!", "!..!..!", "!..!..!", "!.....!", "!!!!!!!"];
    let (art, content) = load("interior", &WALL_PIECES, &grid).expect("content loads");
    let (_, c) = painted(&art, &content, "yard");
    let dark = BG.lerp(INK, 0.35);
    for x in (32..96).filter(|x| !(52..60).contains(x)) {
        for y in 16..19 {
            assert_eq!(c.get(x, y), dark, "under the back wall ({x}, {y})");
        }
        let beside = (60..64).contains(&x);
        assert_eq!(
            c.get(x, 19),
            if beside { dark } else { BG },
            "below it ({x}, 19)"
        );
    }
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
