//! Reedholm, the town on the lake: its walks over the water turn every few planks and never
//! run straight for long, and no house stands on a path. A plank is any tile the data marks
//! walkable and drawn over water; a path is walkable ground that blends with its neighbours
//! and is walked as often as a path or less (path, cobble); a house is a tall walkable object,
//! standing on its door.

use code2quest::app::mapdraw::TILE;
use code2quest::assets::Assets;
use code2quest::content::{Content, Layer};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The longest a walk over the water may run straight, in tiles: four straight planks and the
/// corner, the junction or the end where it turns or stops, which reads in the same line.
const LONGEST_STRAIGHT: i32 = 5;

/// How far from a house's door, in steps, the party must find a path or a plank.
const DOOR_TO_PATH: usize = 3;

fn load() -> (Art, Content) {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    (art, c)
}

#[test]
fn the_walks_over_the_water_never_run_straight_for_long() {
    let (_, c) = load();
    let m = c.map("reedholm");
    let plank = |x: i32, y: i32| {
        m.tile_at(x, y).is_some_and(|t| {
            let t = c.tile(t);
            t.walk && t.ground.as_deref() == Some("water")
        })
    };
    let mut long = Vec::new();
    // Along each row, then down each column: count the planks in a line without a break.
    for (dx, dy, way) in [(1, 0, "across"), (0, 1, "down")] {
        for y in 0..m.height {
            for x in 0..m.width {
                if !plank(x, y) || plank(x - dx, y - dy) {
                    continue;
                }
                let mut n = 1;
                while plank(x + dx * n, y + dy * n) {
                    n += 1;
                }
                if n > LONGEST_STRAIGHT {
                    long.push(format!("{n} {way} from ({x},{y})"));
                }
            }
        }
    }
    assert!(
        long.is_empty(),
        "walks straight for more than {LONGEST_STRAIGHT} tiles:\n{}",
        long.join("\n")
    );
}

/// A house a rule does not hold for, by its tile, and why.
type Excused = [(&'static str, &'static str)];

/// What is wrong with the houses of a town: a house drawn over a path, or a door with no
/// path near it. The houses in `over_a_path` may stand over one, and those in `far_door` may
/// have their door away from any path.
fn houses_off_the_paths(
    art: &Art,
    c: &Content,
    map: &str,
    over_a_path: &Excused,
    far_door: &Excused,
) -> Vec<String> {
    let excused = |list: &Excused, tile: &str| list.iter().any(|&(t, _)| t == tile);
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let g = GameState::new(1, hero, c);
    let field = Field::enter(map, &g, c);
    let path = |t: usize| {
        let d = c.tile(t);
        d.layer == Layer::Ground && d.walk && !d.water && d.blend && d.encounter <= 0.5
    };
    let plank = |t: usize| {
        let d = c.tile(t);
        d.walk && d.ground.as_deref() == Some("water")
    };
    let mut wrong = Vec::new();
    let m = c.map(map);
    let doors = (0..m.height).flat_map(|y| (0..m.width).map(move |x| (x, y)));
    for (x, y) in doors {
        let Some(t) = field.tile(x, y) else { continue };
        let house = c.tile(t);
        // A door that leads nowhere is laid shut: still a door, as in settlements.rs.
        let shut = c.shut.values().any(|&s| s == t);
        if !(house.layer == Layer::Object && house.tall && (house.walk || shut)) {
            continue;
        }
        let name = house.id.as_str();
        // The sprite stands on the door's cell, its feet on the bottom of it, centred. A cell
        // is under the house when the house's drawing covers at least half of it.
        let s = art.sprites.get(&house.sprite).expect("the house's sprite");
        let (w, h) = (s.width as i32, s.height as i32);
        let (left, top) = (x * TILE + TILE / 2 - w / 2, y * TILE + TILE - h);
        let mut cover: BTreeMap<(i32, i32), i32> = BTreeMap::new();
        for (i, p) in s.frames[0].pixels.iter().enumerate() {
            if p.is_some() {
                let (px, py) = (left + i as i32 % w, top + i as i32 / w);
                *cover
                    .entry((px.div_euclid(TILE), py.div_euclid(TILE)))
                    .or_default() += 1;
            }
        }
        for (&(cx, cy), &n) in &cover {
            if n * 2 < TILE * TILE || excused(over_a_path, name) {
                continue;
            }
            if let Some(under) = field.tile(cx, cy).filter(|&t| path(t)) {
                wrong.push(format!(
                    "{map}: {name} at ({x},{y}) is drawn over {} at ({cx},{cy})",
                    c.tile(under).id
                ));
            }
        }
        // In front of the door, a cell to stand on, and a path or a plank a few steps on.
        let front = (x, y + 1);
        if !field.walkable(front.0, front.1, c, &g) {
            wrong.push(format!(
                "{map}: {name} at ({x},{y}): nothing to stand on at the door"
            ));
            continue;
        }
        if excused(far_door, name) {
            continue;
        }
        let mut seen = BTreeSet::from([front]);
        let mut queue = VecDeque::from([(front, 0)]);
        let mut found = false;
        while let Some(((px, py), d)) = queue.pop_front() {
            if field.tile(px, py).is_some_and(|t| path(t) || plank(t)) {
                found = true;
                break;
            }
            if d == DOOR_TO_PATH {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (px + dx, py + dy);
                if n != (x, y) && field.walkable(n.0, n.1, c, &g) && seen.insert(n) {
                    queue.push_back((n, d + 1));
                }
            }
        }
        if !found {
            wrong.push(format!(
                "{map}: {name} at ({x},{y}): no path within {DOOR_TO_PATH} steps of the door"
            ));
        }
    }
    wrong
}

#[test]
fn no_house_stands_on_a_path_and_every_door_has_one_near() {
    let (art, c) = load();
    let over_a_path: &Excused = &[(
        "keep_gate",
        "the keep's gate is drawn over its own courtyard; it is a gate, not a house",
    )];
    let far_door: &Excused = &[(
        "lake_shrine",
        "reached at dusk over the stepping stones, \
         see reedholm_dusk_stones_wind_round_to_the_shrine_steps",
    )];
    let wrong = houses_off_the_paths(&art, &c, "reedholm", over_a_path, far_door);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
