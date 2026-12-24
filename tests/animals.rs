//! Animals that walk about: a tile with `moves` leaves its cell and goes about within its
//! range, on its ground, never in the party's way, asleep at night (all but the crabs), and
//! turns to the party when spoken to. Birds fly off for real when the party comes near.

use code2quest::app::mapdraw::{Item, Painter};
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::{FLIGHT_HEIGHT, FLIGHT_MIN_FRAMES, Field, Flight, REACT_FRAMES};
use code2quest::game::{Dir, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use code2quest::rng::Rng;

/// One small frame, the same for every pose: what is drawn is not what is tested here.
fn sprite(name: &str, frames: &[&str]) -> String {
    let mut s = format!("sprite {name}\nsize 8 8\n");
    for f in frames {
        s.push_str(&format!(
            "frame {f}\n..KKKK..\n.KLLLLK.\nKLLLLLLK\nKLLLLLLK\nKLLLLLLK\nKLLLLLLK\n.KLLLLK.\n..KKKK..\n"
        ));
    }
    s
}

fn walks(ways: &[&str]) -> Vec<String> {
    ways.iter()
        .flat_map(|w| [format!("walk_{w}_0"), format!("walk_{w}_1")])
        .collect()
}

fn sprites() -> String {
    let four = walks(&["down", "up", "left", "right"]);
    let two = walks(&["left", "right"]);
    let mut out = String::new();
    for (name, ways, fly) in [
        ("test_hen", &four, false),
        ("test_crab", &two, false),
        ("test_gull", &four, true),
        ("test_dog", &four, false),
    ] {
        let mut frames: Vec<String> = vec!["f0".into(), "f1".into()];
        frames.extend(ways.iter().cloned());
        frames.extend((0..3).map(|k| format!("react_{k}")));
        if fly {
            frames.extend((0..2).map(|k| format!("fly_{k}")));
        }
        let names: Vec<&str> = frames.iter().map(String::as_str).collect();
        out.push_str(&sprite(name, &names));
    }
    out
}

fn tile(id: &str, moves: &str) -> String {
    format!(
        "\n[[tile]]\nid = \"{id}\"\nsprite = \"{id}\"\nwalk = false\nencounter = 0.0\nglyph = \"a\"\ncolor = \"cream\"\nlayer = \"object\"\nmoves = {moves}\n"
    )
}

fn tiles() -> String {
    [
        tile("test_hen", "{ gait = \"peck\", range = 2 }"),
        tile(
            "test_crab",
            "{ gait = \"scuttle\", range = 3, on = [\"sand\"] }",
        ),
        tile(
            "test_gull",
            "{ gait = \"stroll\", range = 3, flies = true }",
        ),
        tile("test_dog", "{ gait = \"trot\", range = 4 }"),
    ]
    .concat()
}

/// A pen of grass with a strip of sand, a wall, and one of each.
const PEN: &str = r##"
id = "pen"
name = "Pen"
kind = "town"
region = "Test"
grid = '''
....................
....h.......d.......
....................
..........#.........
....g.....#.........
..........#.........
ssssssssssssssssssss
sssssscsssssssssssss
ssssssssssssssssssss
'''

[legend]
"." = "grass"
"s" = "sand"
"#" = "wall_wood"
"h" = "test_hen"
"c" = "test_crab"
"g" = "test_gull"
"d" = "test_dog"
"##;

const EXAMINE: &str = "\n[tiles.test_hen]\ntext = [\"A hen with opinions.\"]\n";

fn assets(tiles: &str, examine: bool) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = match p {
                "data/tiles.toml" => format!("{t}\n{tiles}"),
                "data/examine.toml" if examine => format!("{t}\n{EXAMINE}"),
                _ => t.to_string(),
            };
            (p.to_string(), t)
        })
        .chain([
            ("data/maps/pen.toml".to_string(), PEN.to_string()),
            (
                "assets/sprites/tiles/test_animals.sprite".to_string(),
                sprites(),
            ),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(tiles: &str) -> Result<Content, Vec<String>> {
    let a = assets(tiles, false);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn app(examine: bool) -> App {
    let a = assets(&tiles(), examine);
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
    demo::village(Ctx::new(art, content, settings, keys))
}

fn pen(app: &App, hour: u64) -> Field {
    let mut g = demo::demo_game(&app.ctx);
    g.time = GameTime(hour * 60);
    Field::enter("pen", &g, &app.ctx.content)
}

fn kind<'c>(c: &'c Content, f: &Field, i: usize) -> &'c str {
    &c.tile(f.animals[i].tile).id
}

/// Tick the animals `frames` times with the party far away (or at `hero`), checking after
/// every frame; returns how many cells each animal visited.
fn run(
    f: &mut Field,
    c: &Content,
    hero: (i32, i32),
    night: bool,
    frames: usize,
    mut check: impl FnMut(&Field),
) -> Vec<usize> {
    let mut rng = Rng::new(3);
    let mut seen: Vec<Vec<(i32, i32)>> = f.animals.iter().map(|a| vec![(a.x, a.y)]).collect();
    for _ in 0..frames {
        f.tick_animals(&mut rng, &[hero], hero, night, c);
        check(f);
        for (k, a) in f.animals.iter().enumerate() {
            if !seen[k].contains(&(a.x, a.y)) {
                seen[k].push((a.x, a.y));
            }
        }
    }
    seen.iter().map(Vec::len).collect()
}

#[test]
fn they_leave_their_cell_and_keep_to_their_range_and_ground() {
    let app = app(false);
    let c = &app.ctx.content;
    let mut f = pen(&app, 12);
    assert_eq!(f.animals.len(), 4, "one of each");
    // Their cells now show the ground: grass, or sand under the crab.
    for a in &f.animals {
        let under = c.tile(f.tile(a.start.0, a.start.1).unwrap());
        assert!(
            under.walk && under.moves.is_none(),
            "{} under {:?}",
            under.id,
            a.start
        );
    }
    let visited = run(&mut f, c, (-50, -50), false, 6000, |f| {
        for (i, a) in f.animals.iter().enumerate() {
            let m = c.tile(a.tile).moves.as_ref().unwrap();
            assert!(
                (a.x - a.start.0).abs() <= m.range && (a.y - a.start.1).abs() <= m.range,
                "{} out of range at {:?}",
                kind(c, f, i),
                (a.x, a.y)
            );
            let ground = &c.tile(f.tile(a.x, a.y).unwrap()).id;
            assert_ne!(ground, "wall_wood", "{} in the wall", kind(c, f, i));
            if kind(c, f, i) == "test_crab" {
                assert_eq!(ground, "sand", "the crab keeps to the sand");
                assert_eq!(a.y, a.start.1, "the crab goes only sideways");
            }
        }
        for (i, a) in f.animals.iter().enumerate() {
            for b in &f.animals[i + 1..] {
                assert_ne!((a.x, a.y), (b.x, b.y), "two animals on one cell");
            }
        }
    });
    for (i, n) in visited.iter().enumerate() {
        assert!(*n > 2, "{} hardly moved: {n} cells", kind(c, &f, i));
    }
}

#[test]
fn at_night_they_sleep_but_the_crab() {
    let app = app(false);
    let c = &app.ctx.content;
    let mut f = pen(&app, 23);
    let visited = run(&mut f, c, (-50, -50), true, 4000, |_| {});
    for (i, n) in visited.iter().enumerate() {
        if kind(c, &f, i) == "test_crab" {
            assert!(*n > 1, "the crab is awake");
        } else {
            assert_eq!(*n, 1, "{} asleep", kind(c, &f, i));
        }
    }
}

#[test]
fn they_never_stand_in_the_partys_way() {
    let app = app(false);
    let c = &app.ctx.content;
    let mut f = pen(&app, 12);
    let g = demo::demo_game(&app.ctx);
    let hen = f
        .animals
        .iter()
        .position(|a| c.tile(a.tile).id == "test_hen")
        .unwrap();
    let at = (f.animals[hen].x, f.animals[hen].y);
    assert!(
        f.walkable(at.0, at.1, c, &g),
        "the hero may walk onto the hen's cell"
    );
    // The hero steps onto it: it makes way.
    let mut rng = Rng::new(5);
    for _ in 0..40 {
        f.tick_animals(&mut rng, &[at], at, false, c);
    }
    assert_ne!((f.animals[hen].x, f.animals[hen].y), at, "the hen made way");

    // A gull takes off when the hero comes near, and lands away from them.
    let gull = f
        .animals
        .iter()
        .position(|a| c.tile(a.tile).id == "test_gull")
        .unwrap();
    let near = (f.animals[gull].x + 1, f.animals[gull].y);
    f.tick_animals(&mut rng, &[near], near, false, c);
    assert!(f.animals[gull].flight.is_some(), "up in the air");
    let (x, y) = (f.animals[gull].x, f.animals[gull].y);
    assert!(
        (x - near.0).abs() + (y - near.1).abs() > 2,
        "lands away from the hero"
    );
}

/// The gull as drawn in the window `win`, if it shows there.
fn gull_drawn(app: &App, f: &Field, win: (i32, i32, i32, i32)) -> Option<Item> {
    let mut p = Painter::new(&app.ctx.art, &app.ctx.content, f, 0);
    p.prepare(0, 0, 19, 8);
    p.animals(win).into_iter().find(|i| i.sprite == "test_gull")
}

#[test]
fn a_gull_climbs_flies_on_and_comes_down_in_a_second_and_a_half_or_more() {
    const { assert!(FLIGHT_MIN_FRAMES >= 45, "a second and a half at 30 frames") };
    let short = Flight::new((0, 0), (1, 0));
    assert_eq!(short.frames, FLIGHT_MIN_FRAMES);
    let long = Flight::new((0, 0), (6, 0));
    assert!(long.frames > short.frames, "farther takes longer");

    // Up to its height in the first third, level in the middle, down in the last; across
    // all the way from where it took off to where it lands.
    let mut f = long;
    let path: Vec<(i32, i32, i32)> = (1..=long.frames)
        .rev()
        .map(|left| {
            f.left = left;
            f.offset((6, 0))
        })
        .collect();
    assert_eq!(path[0], (-96, 0, 0), "it starts on the ground where it was");
    let lifts: Vec<i32> = path.iter().map(|p| p.2).collect();
    let top = FLIGHT_HEIGHT as i32;
    let n = lifts.len();
    assert!(
        lifts[n / 3 + 1..2 * n / 3].iter().all(|&l| l == top),
        "{lifts:?}"
    );
    assert!(lifts[..n / 2].windows(2).all(|w| w[0] <= w[1]), "climbs");
    assert!(
        lifts[n / 2..].windows(2).all(|w| w[0] >= w[1]),
        "comes down"
    );
    assert!(*lifts.last().unwrap() <= 1, "all but landed");
    assert!(
        path.windows(2).all(|w| w[0].0 <= w[1].0),
        "always on its way"
    );

    // In the pen it is in the air for the whole flight, flapping, its shadow on the ground.
    let app = app(false);
    let c = &app.ctx.content;
    let mut field = pen(&app, 12);
    let gull = field
        .animals
        .iter()
        .position(|a| c.tile(a.tile).id == "test_gull")
        .unwrap();
    let near = (field.animals[gull].x + 1, field.animals[gull].y);
    let mut rng = Rng::new(5);
    field.tick_animals(&mut rng, &[near], near, false, c);
    let flight = field.animals[gull].flight.expect("up in the air");
    assert_eq!(flight.left, flight.frames);
    for _ in 0..flight.frames / 2 {
        field.tick_animals(&mut rng, &[near], near, false, c);
    }
    let item = gull_drawn(&app, &field, (0, 0, 19, 8)).expect("drawn");
    assert!(item.frame.starts_with("fly_"), "{}", item.frame);
    let (_, shadow_y, _) = item.shadow.unwrap();
    assert_eq!(shadow_y, item.feet - 2, "the shadow stays on the ground");
    assert_eq!(item.y, item.feet - 8 - top, "high up at mid flight");
    let mut ticks = flight.frames / 2;
    while field.animals[gull].flight.is_some() {
        field.tick_animals(&mut rng, &[near], near, false, c);
        ticks += 1;
    }
    assert_eq!(ticks, flight.frames, "landed when the flight is over");

    // Flying out of the window, it shows until it has left it.
    let a = &mut field.animals[gull];
    (a.x, a.y) = (4, 4);
    let mut out = Flight::new((16, 4), (4, 4));
    a.flight = Some(out);
    let win = (12, 0, 19, 8);
    assert!(
        gull_drawn(&app, &field, win).is_some(),
        "taking off in view"
    );
    out.left = 1;
    field.animals[gull].flight = Some(out);
    assert!(
        gull_drawn(&app, &field, win).is_none(),
        "gone once out of it"
    );
}

#[test]
fn spoken_to_they_turn_to_the_party_with_a_line_if_there_is_one() {
    for examine in [false, true] {
        let mut app = app(examine);
        app.warp("pen", 3, 1);
        for _ in 0..40 {
            app.tick();
        }
        let s = app.session.as_mut().unwrap();
        // The hen back on its cell, the hero beside it facing it.
        let hen = s
            .field
            .animals
            .iter()
            .position(|a| a.start == (4, 1))
            .unwrap();
        let a = &mut s.field.animals[hen];
        (a.x, a.y) = (4, 1);
        a.step_anim = 0;
        a.flight = None;
        s.g.facing = Dir::Right;
        app.queue.clear();
        app.press(Act::Confirm);
        let s = app.session.as_ref().unwrap();
        let a = &s.field.animals[hen];
        assert_eq!(a.react, REACT_FRAMES, "it reacts");
        assert_eq!(a.facing, Dir::Left, "turned to the hero");
        let talk = app
            .queue
            .iter()
            .chain(app.stack.iter())
            .any(|m| matches!(m, Mode::Talk(_)));
        assert_eq!(talk, examine, "a line only when examine has one");
    }
}

#[test]
fn moves_is_checked() {
    assert!(load(&tiles()).is_ok());
    let bad = |from: &str, to: &str| load(&tiles().replacen(from, to, 1)).unwrap_err();
    let has = |errors: &[String], what: &str| {
        assert!(
            errors.iter().any(|e| e.contains(what)),
            "{what}: {errors:?}"
        )
    };
    has(
        &bad("range = 2", "range = 9"),
        "tile test_hen: range 9 is not 1 to 8",
    );
    has(
        &bad("on = [\"sand\"]", "on = [\"moon\"]"),
        "tile test_crab: unknown ground moon in on",
    );
    has(&bad("gait = \"peck\"", "gait = \"waddle\""), "waddle");
    has(
        &bad("layer = \"object\"", "layer = \"ground\""),
        "tile test_hen: only an object moves",
    );
    // A dog that would fly needs the frames for it.
    has(
        &bad(
            "gait = \"trot\", range = 4",
            "gait = \"trot\", range = 4, flies = true",
        ),
        "tile test_dog: sprite test_dog has no frame fly_0 for moving",
    );
}

/// The minimap and the map page colour each cell by the field's tile there, and draw no
/// animal: where one was placed they show the ground under it, as if it were not there.
#[test]
fn the_maps_show_the_ground_where_an_animal_was_placed() {
    let app = app(false);
    let c = &app.ctx.content;
    let mut f = pen(&app, 12);
    let ground = |id: &str| c.tile_index[id];
    let placed: Vec<(String, (i32, i32))> = f
        .animals
        .iter()
        .map(|a| (c.tile(a.tile).id.clone(), a.start))
        .collect();
    assert_eq!(
        placed,
        [
            ("test_hen".to_string(), (4, 1)),
            ("test_dog".to_string(), (12, 1)),
            ("test_gull".to_string(), (4, 4)),
            ("test_crab".to_string(), (6, 7)),
        ],
        "every tile with moves is an animal on the field"
    );
    run(&mut f, c, (-50, -50), false, 600, |_| {});
    for (id, (x, y)) in &placed {
        let want = if id == "test_crab" { "sand" } else { "grass" };
        assert_eq!(f.tile(*x, *y), Some(ground(want)), "{id} at ({x}, {y})");
    }
    for y in 0..f.height {
        for x in 0..f.width {
            let t = c.tile(f.tile(x, y).unwrap());
            assert!(t.moves.is_none(), "{} left on the map at ({x}, {y})", t.id);
        }
    }
}
