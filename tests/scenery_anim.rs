//! Scenery that moves: `[anim.<sprite>]` tables in tiles.toml. Each copy of an object starts at
//! its own point in the cycle, set by the tile it stands on, unless the table says they move
//! together; ground and floors always move together. Sprites without a table keep the old rule.

use code2quest::app::mapdraw::Painter;
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::Art;

/// A sprite of `w` x `h` pixels whose frames are each one solid palette key.
fn sprite(name: &str, w: usize, h: usize, frames: &[(&str, char)]) -> String {
    let mut s = format!("sprite {name}\nsize {w} {h}\n");
    for (f, key) in frames {
        s.push_str(&format!("frame {f}\n"));
        for _ in 0..h {
            s.push_str(&key.to_string().repeat(w));
            s.push('\n');
        }
    }
    s
}

fn tile(id: &str, layer: &str, walk: bool) -> String {
    format!(
        "\n[[tile]]\nid = \"{id}\"\nsprite = \"{id}\"\nwalk = {walk}\nglyph = \"?\"\ncolor = \"summer-leaf\"\nlayer = \"{layer}\"\n"
    )
}

/// Row 1: six beacons (16 x 32). Row 3: six lamps (16 x 16) under the same places. Row 5:
/// six old-style animated stones and row 6 six variant stones. Rows 8 to 12: a pond of test
/// ground. Grass round everything.
const YARD: &str = r#"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
GGGGGGGGGG
GBBBBBBGGG
GGGGGGGGGG
GLLLLLLGGG
GGGGGGGGGG
GSSSSSSGGG
GVVVVVVGGG
GGGGGGGGGG
GPPPPPGGGG
GPPPPPGGGG
GPPPPPGGGG
GPPPPPGGGG
GPPPPPGGGG
GGGGGGGGGG
'''

[legend]
"G" = "grass"
"B" = "test_beacon"
"L" = "test_lamp"
"S" = "test_stone"
"V" = "test_variant"
"P" = "test_pond"
"#;

const BEACON: [(&str, char); 6] = [
    ("a0", 'j'),
    ("a1", 'k'),
    ("a2", 'j'),
    ("a3", 'k'),
    ("n0", 'j'),
    ("n1", 'k'),
];

/// The real content plus the yard, its sprites and tiles, and `anim` at the end of tiles.toml.
fn assets(anim: &str) -> Assets {
    let sprites = [
        sprite("test_beacon", 16, 32, &BEACON),
        sprite("test_lamp", 16, 16, &BEACON),
        sprite(
            "test_stone",
            16,
            16,
            &[("f0", 'j'), ("f1", 'k'), ("f2", 'j')],
        ),
        sprite(
            "test_variant",
            16,
            16,
            &[("a", 'j'), ("b", 'k'), ("c", 'j')],
        ),
        sprite("test_pond", 16, 16, &[("f0", 'j'), ("f1", 'k')]),
    ]
    .concat();
    let tiles = [
        tile("test_beacon", "object", false),
        tile("test_lamp", "object", false),
        tile("test_stone", "object", false),
        tile("test_variant", "object", false),
        tile("test_pond", "ground", true),
    ]
    .concat();
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                format!("{t}{tiles}\n{anim}")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            ("data/maps/yard.toml".to_string(), YARD.to_string()),
            ("assets/sprites/tiles/test_anim.sprite".to_string(), sprites),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(anim: &str) -> (Art, Result<Content, Vec<String>>) {
    let a = assets(anim);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art);
    (art, content)
}

struct Yard {
    art: Art,
    content: Content,
    field: Field,
}

fn yard(anim: &str) -> Yard {
    let (art, content) = load(anim);
    let content = content.unwrap_or_else(|e| panic!("{}", e.join("\n")));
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
    Yard {
        art,
        content,
        field,
    }
}

impl Yard {
    fn painter(&self, tick: u64, night: bool) -> Painter<'_> {
        let mut p = Painter::new(&self.art, &self.content, &self.field, tick).at_night(night);
        p.prepare(0, 0, 9, 13);
        p
    }

    /// The frame of each copy of `sprite`, left to right.
    fn frames(&self, sprite: &str, tick: u64, night: bool) -> Vec<String> {
        let mut items: Vec<_> = self
            .painter(tick, night)
            .objects((0, 0, 9, 13))
            .into_iter()
            .filter(|i| i.sprite == sprite)
            .collect();
        items.sort_by_key(|i| i.x);
        items.into_iter().map(|i| i.frame).collect()
    }
}

const FOUR: &str = "frames = [\"a0\", \"a1\", \"a2\", \"a3\"]";

/// The beacon's night frames. A table with `frames` must show every frame of its sprite, by
/// day or by night; the tests that use it look only at the day.
const NIGHT: &str = "night = [\"n0\", \"n1\"]\nnight_ticks = 1";

#[test]
fn each_copy_starts_where_it_stands_and_keeps_to_it() {
    let y = yard(&format!("[anim.test_beacon]\n{FOUR}\n{NIGHT}\nticks = 2\n"));
    let at = |t| y.frames("test_beacon", t, false);
    assert_eq!(at(0).len(), 6);
    assert!(
        at(0).iter().any(|f| *f != at(0)[0]),
        "copies side by side are not in step: {:?}",
        at(0)
    );
    assert_eq!(at(5), y.frames("test_beacon", 5, false), "stable");
    // Each copy plays the cycle in order, two ticks a frame, from its own starting point.
    for i in 0..6 {
        let fits =
            |start: u64| (0..16).all(|t| at(t)[i] == FOUR_FRAMES[((t + start) % 8 / 2) as usize]);
        assert!((0..8).any(fits), "copy {i}");
    }
}

const FOUR_FRAMES: [&str; 4] = ["a0", "a1", "a2", "a3"];

#[test]
fn together_keeps_every_copy_in_step_and_tick_lists_are_kept() {
    let y = yard(&format!(
        "[anim.test_beacon]\n{FOUR}\n{NIGHT}\nticks = [3, 1, 2, 2]\nphase = \"together\"\n"
    ));
    let seq: Vec<String> = (0..9)
        .map(|t| {
            let all = y.frames("test_beacon", t, false);
            assert!(all.iter().all(|f| *f == all[0]), "in step at {t}: {all:?}");
            all[0].clone()
        })
        .collect();
    assert_eq!(seq, ["a0", "a0", "a0", "a1", "a2", "a2", "a3", "a3", "a0"]);
}

#[test]
fn one_frame_stands_still() {
    // The frames the day leaves out play at night, so that every frame shows.
    let y = yard(
        "[anim.test_beacon]\nframes = [\"a2\"]\nnight = [\"a0\", \"a1\", \"a3\", \"n0\", \"n1\"]\nticks = 4\n",
    );
    for t in [0, 1, 7, 15, 1000] {
        assert_eq!(y.frames("test_beacon", t, false), vec!["a2"; 6]);
    }
}

#[test]
fn night_frames_play_from_dusk_to_dawn() {
    let y = yard("[anim.test_beacon]\nnight = [\"n0\", \"n1\"]\nticks = 1\n");
    let day: Vec<String> = (0..8)
        .flat_map(|t| y.frames("test_beacon", t, false))
        .collect();
    let night: Vec<String> = (0..8)
        .flat_map(|t| y.frames("test_beacon", t, true))
        .collect();
    // By default the day plays every frame the night does not.
    assert!(day.iter().all(|f| f.starts_with('a')), "{day:?}");
    assert!(FOUR_FRAMES.iter().all(|f| day.contains(&f.to_string())));
    assert!(night.iter().all(|f| f == "n0" || f == "n1"), "{night:?}");
}

#[test]
fn a_sprite_taller_than_a_tile_moves_as_its_anchor_tile_says() {
    // The beacon (two tiles tall) and the lamp (one tile) have the same table and stand on
    // the same columns, two rows apart; moved to the same row, they would be in step. So
    // compare each beacon with the lamp table at the beacon's own tile.
    let table = format!("{FOUR}\n{NIGHT}\nticks = [1, 2, 3, 4]\n");
    let y = yard(&format!(
        "[anim.test_beacon]\n{table}\n[anim.test_lamp]\n{table}"
    ));
    let lamps_moved_up = Yard {
        field: {
            let mut f = y.field.clone();
            for x in 1..7 {
                let (up, down) = ((f.width + x) as usize, (3 * f.width + x) as usize);
                f.tiles[up] = f.tiles[down];
                f.tiles[down] = f.tiles[0];
            }
            f
        },
        art: y.art.clone(),
        content: y.content.clone(),
    };
    for t in 0..10 {
        assert_eq!(
            y.frames("test_beacon", t, false),
            lamps_moved_up.frames("test_lamp", t, false),
            "tick {t}"
        );
    }
}

#[test]
fn ground_moves_together() {
    let y = yard("[anim.test_pond]\nticks = 1\n");
    let colours = |t| {
        let p = y.painter(t, false);
        // The middle of the pond, away from any border with the grass.
        let mut c: Vec<_> = (2 * 16..5 * 16)
            .flat_map(|x| (9 * 16..12 * 16).map(move |y| (x, y)))
            .map(|(x, y)| p.ground_px(x, y))
            .collect();
        c.dedup();
        c
    };
    let (a, b) = (colours(0), colours(1));
    assert_eq!(
        (a.len(), b.len()),
        (1, 1),
        "every tile shows the same frame"
    );
    assert_ne!(a, b, "and the frame changes");
    assert_eq!(colours(2), a);
}

#[test]
fn sprites_without_a_table_keep_the_old_rule() {
    let y = yard("");
    // `f…` frames: in step, half a second (15 ticks) each.
    for (t, f) in [(0, "f0"), (14, "f0"), (15, "f1"), (30, "f2"), (45, "f0")] {
        assert_eq!(y.frames("test_stone", t, false), vec![f; 6], "tick {t}");
    }
    // Other frames: a variant for each place, which never changes.
    let v = y.frames("test_variant", 0, false);
    assert!(v.iter().any(|f| *f != v[0]), "{v:?}");
    assert_eq!(y.frames("test_variant", 999, true), v);
    assert!(
        !y.content.anims.contains_key("test_stone")
            && !y.content.anims.contains_key("test_variant")
    );
}

#[test]
fn check_reports_bad_tables() {
    let bad = r#"
[anim.no_such_sprite]
ticks = 2

[anim.test_beacon]
frames = ["a0", "zz"]

[anim.test_lamp]
ticks = 0

[anim.test_stone]
ticks = [1, 2]

[anim.test_variant]
night_ticks = 3

[anim.test_pond]
phase = "place"
"#;
    let errors = load(bad).1.expect_err("bad tables");
    for e in [
        "anim no_such_sprite: no such sprite",
        "anim test_beacon: sprite test_beacon has no frame zz",
        "anim test_lamp: ticks: a frame holds for at least 1 tick",
        "anim test_stone: ticks lists 2 values for 3 frames",
        "anim test_variant: night_ticks without night frames",
        "anim test_pond: ground and floor sprites move together",
    ] {
        assert!(
            errors.iter().any(|x| x.contains(e)),
            "missing {e:?} in:\n{}",
            errors.join("\n")
        );
    }
    let night = "[anim.test_beacon]\nnight = [\"n0\", \"n1\"]\nticks = [1, 1, 1, 1]\n";
    let errors = load(night).1.expect_err("night with the day's tick list");
    assert!(
        errors.iter().any(|e| e.contains(
            "anim test_beacon: ticks (used for the night frames) lists 4 values for 2 frames"
        )),
        "{errors:?}"
    );
    for (table, what) in [
        (
            "[anim.test_beacon]\nphase = \"sideways\"\n",
            "unknown variant",
        ),
        ("[anim.test_beacon]\nspeed = 3\n", "unknown field"),
        ("[anim.test_beacon]\nticks = \"fast\"\n", "data/tiles.toml"),
    ] {
        let errors = load(table).1.expect_err(table);
        assert!(
            errors.iter().any(|e| e.contains(what)),
            "{table}: {errors:?}"
        );
    }
}
