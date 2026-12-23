//! By day under the open sky the sun casts the shadows: each opaque pixel of a building or an
//! object stands as high as it is above the sprite's bottom edge, up to the tile's
//! `wall_height`, and its shadow falls to the right and a little up, longer in the morning
//! and the evening than at noon. People cast a narrow strip of themselves. The sun's shadows
//! keep off floors and water, and at night there is no sun: the shadows are as before (see
//! tests/wall_shadow.rs).

use code2quest::app::mapdraw::{Item, Painter, Sun, TILE};
use code2quest::assets::Assets;
use code2quest::content::{Content, WALL_HEIGHT_MAX};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Rgb};

/// The ground colour the shadows fall on.
const BG: Rgb = Rgb(0x80, 0xa0, 0x60);
/// The test house: 3 tiles a side, solid but for its top right corner.
const HOUSE: i32 = 48;
const W: i32 = 16;
const H: i32 = 10;
/// Where the house stands, and the right edge of its sprite in pixels.
const AT: (i32, i32) = (5, 6);
const RIGHT: i32 = AT.0 * TILE + TILE / 2 + HOUSE / 2 - 1;
/// The cell right of the house's foot, where its shadow reaches in the morning: by day a
/// shadow stays at the foot of what casts it, a band a few pixels high.
const BESIDE: (i32, i32) = (7, 6);

fn minute(h: u64, m: u64) -> u64 {
    h * 60 + m
}

#[test]
fn the_sun_casts_long_in_the_morning_short_at_noon_and_long_and_back_in_the_evening() {
    let near = |s: Sun, kx: f32, ky: f32| (s.kx - kx).abs() < 0.005 && (s.ky - ky).abs() < 0.005;
    let at = |h, m| Sun::at(minute(h, m)).expect("the sun is up");
    assert!(near(at(8, 0), 0.269, 0.089), "{:?}", at(8, 0));
    assert!(near(at(12, 0), 0.123, 0.086), "{:?}", at(12, 0));
    assert!(near(at(17, 0), 0.178, 0.262), "{:?}", at(17, 0));
    // Dawn casts as at six and dusk as at six in the evening; at night there is no sun.
    assert_eq!(at(5, 0), at(6, 0));
    assert_eq!(at(19, 59), at(18, 0));
    for m in [minute(20, 0), minute(23, 30), minute(0, 0), minute(4, 59)] {
        assert_eq!(Sun::at(m), None, "minute {m}");
    }
    // Always to the right and behind, never longer than the longest.
    for m in minute(5, 0)..minute(20, 0) {
        let s = at(0, m);
        let len = s.kx.hypot(s.ky);
        assert!(s.kx > 0.0 && s.ky > 0.0, "minute {m}: {s:?}");
        assert!(
            (Sun::SHORTEST - 1e-4..=Sun::LONGEST + 1e-4).contains(&len),
            "minute {m}: length {len}"
        );
    }
}

fn house_sprite() -> String {
    let mut s = format!("sprite test_house\nsize {HOUSE} {HOUSE}\nframe base\n");
    for y in 0..HOUSE {
        for x in 0..HOUSE {
            let corner = x >= HOUSE - 8 && y < 8;
            s.push(if corner { '.' } else { 'm' });
        }
        s.push('\n');
    }
    s
}

/// A person, 20 by 22: a body 8 wide in the middle.
fn person_sprite() -> String {
    let mut s = String::from("sprite test_walker\nsize 20 22\nframe down_0\n");
    for _ in 0..22 {
        s.push_str("......KKKKKKKK......\n");
    }
    s
}

fn house_tile(extra: &str) -> String {
    format!(
        "\n[[tile]]\nid = \"test_house\"\nsprite = \"test_house\"\nwalk = true\nencounter = 0\n\
         glyph = \"H\"\ncolor = \"red\"\ntall = true\nlayer = \"object\"\nshadow = false\n\
         wall_shadow = true\n{extra}"
    )
}

/// The yard: the house on (5, 6) with `block` under its sprite, and `beside` in the cell
/// right of it.
fn map(beside: char) -> String {
    let mut grid = String::new();
    for y in 0..H {
        let mut row: Vec<char> = ".".repeat(W as usize).chars().collect();
        if (4..=6).contains(&y) {
            row[4..=6].fill('b');
        }
        if y == AT.1 {
            row[AT.0 as usize] = 'H';
        }
        if y == BESIDE.1 {
            row[BESIDE.0 as usize] = beside;
        }
        grid.extend(row);
        grid.push('\n');
    }
    format!(
        "id = \"yard\"\nname = \"Yard\"\nkind = \"town\"\nregion = \"Test\"\n\
         grid = '''\n{grid}'''\n\n[legend]\n\".\" = \"sand\"\n\"b\" = \"block\"\n\
         \"w\" = \"water\"\n\"=\" = \"dock\"\n\"H\" = \"test_house\"\n"
    )
}

fn load(house: &str, beside: char) -> Result<(Art, Content), Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                format!("{t}\n{}", house_tile(house))
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            (
                "assets/sprites/tiles/test_house.sprite".into(),
                house_sprite(),
            ),
            (
                "assets/sprites/characters/test_walker.sprite".into(),
                person_sprite(),
            ),
            ("data/maps/yard.toml".into(), map(beside)),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art)?;
    Ok((art, content))
}

/// The yard with only its structures and shadows painted on plain ground, at a minute of the
/// day (the sun as the map would have it), with `people` about.
fn painted(house: &str, beside: char, at: u64, people: &[Item]) -> Canvas {
    let (art, content) = load(house, beside).expect("content loads");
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
    let painter = Painter::new(&art, &content, &field, 0).with_sun(Sun::at(at));
    let mut c = Canvas::new((W * TILE) as usize, (H * TILE) as usize, BG);
    painter.paint_structures_among(&mut c, 0, 0, (0, 0, W - 1, H - 1), people);
    c
}

fn dark(c: &Canvas, x: i32, y: i32) -> bool {
    c.get(x as usize, y as usize) != BG
}

/// The pixels in shadow inside a cell.
fn in_cell(c: &Canvas, (tx, ty): (i32, i32)) -> usize {
    (0..TILE * TILE)
        .filter(|i| dark(c, tx * TILE + i % TILE, ty * TILE + i / TILE))
        .count()
}

/// The furthest right a pixel is in shadow, anywhere.
fn rightmost(c: &Canvas) -> i32 {
    (0..W * TILE)
        .rev()
        .find(|&x| (0..H * TILE).any(|y| dark(c, x, y)))
        .expect("a shadow")
}

#[test]
fn the_suns_shadows_keep_off_floors_and_water() {
    let morning = minute(8, 0);
    // On sand the house's morning shadow reaches the cell beside its foot...
    let dry = in_cell(&painted("", '.', morning, &[]), BESIDE);
    assert!(dry > 15, "{dry} pixels");
    // ... on water or a dock it leaves the cell as it is.
    for beside in ['w', '='] {
        assert_eq!(
            in_cell(&painted("", beside, morning, &[]), BESIDE),
            0,
            "{beside}"
        );
    }
    // At night the house's shadow is the old one, moved right and down: it still keeps off
    // the water, and falls on the dock as it always did.
    let night = minute(22, 0);
    assert_eq!(in_cell(&painted("", 'w', night, &[]), BESIDE), 0);
    assert!(in_cell(&painted("", '=', night, &[]), BESIDE) > 40);
}

#[test]
fn wall_height_stops_the_shadow_at_the_eaves() {
    let morning = minute(8, 0);
    let sun = Sun::at(morning).unwrap();
    // The whole house stands: its top row (40 pixels up, past the cut corner) casts furthest.
    let whole = painted("", '.', morning, &[]);
    assert_eq!(rightmost(&whole), RIGHT + (39.0 * sun.kx).round() as i32);
    // Walls 16 high: nothing above them reaches further than they do.
    let low = painted("wall_height = 16\n", '.', morning, &[]);
    assert_eq!(rightmost(&low), RIGHT + (16.0 * sun.kx).round() as i32);
    // The highest allowed is three cells.
    let at_most = format!("wall_height = {WALL_HEIGHT_MAX}\n");
    assert!(load(&at_most, '.').is_ok());
}

#[test]
fn wall_height_is_between_1_and_48_and_only_for_objects() {
    for h in [0, 49] {
        let errors = load(&format!("wall_height = {h}\n"), '.').expect_err("rejected");
        assert!(
            errors
                .iter()
                .any(|e| e == &format!("tile test_house: wall_height {h} is not between 1 and 48")),
            "{errors:?}"
        );
    }
}

#[test]
fn a_person_casts_a_narrow_strip_by_day_and_nothing_at_night() {
    let (art, _) = load("", '.').expect("content loads");
    // On (10, 3), far from the house.
    let walker = code2quest::app::view::person_item(
        &art,
        "test_walker",
        Vec::new(),
        (10 * TILE, 3 * TILE),
        "down_0".into(),
    );
    let (mid, feet) = (walker.shadow.expect("an oval").0, walker.feet);
    let people = [walker];
    let evening = minute(17, 0);
    let sun = Sun::at(evening).unwrap();
    let c = painted("", '.', evening, &people);
    let strip: Vec<(i32, i32)> = (8 * TILE..13 * TILE)
        .flat_map(|x| (0..5 * TILE).map(move |y| (x, y)))
        .filter(|&(x, y)| dark(&c, x, y))
        .collect();
    assert!(strip.len() > 20, "{} pixels", strip.len());
    // Five columns wide, leaning right by three quarters of the person's height at most, and
    // up from the feet, never below them.
    let lean = (0.75 * 21.0 * sun.kx).round() as i32;
    for &(x, y) in &strip {
        assert!((mid - 2..=mid + 2 + lean).contains(&x), "({x}, {y})");
        assert!(y < feet, "({x}, {y})");
    }
    let night = painted("", '.', minute(22, 0), &people);
    assert_eq!(
        (8 * TILE..13 * TILE)
            .flat_map(|x| (0..5 * TILE).map(move |y| (x, y)))
            .filter(|&(x, y)| dark(&night, x, y))
            .count(),
        0
    );
}
