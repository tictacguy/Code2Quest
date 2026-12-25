//! Towns keep their ways clear. On every map of kind `town`, nothing that stops the party
//! stands on a way through the town or cuts one, no tall thing is drawn over one, no one
//! standing still closes a narrow one, and every door opens onto one a few steps on.
//!
//! All of it is read from the data. A way is a path (walkable ground that blends with its
//! neighbours and is walked as often as a path or less: path, cobble) or a plank (a walkable
//! tile drawn over water). A thing stands where the game draws it, on the ground it draws
//! under it. A door is a tall walkable object: a building standing on its door cell.

use code2quest::app::mapdraw::TILE;
use code2quest::assets::Assets;
use code2quest::content::{Content, Layer, MapKind};
use code2quest::field::Field;
use code2quest::game::{Character, GameState, GameTime};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How far from a door, in steps, the party must find a way.
const DOOR_TO_WAY: usize = 3;

/// What a town is checked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rule {
    /// Something that stops the party is drawn on a way, or has a way on two opposite sides.
    StandsOnAWay,
    /// A tall thing is drawn over a way, hiding at least half of a cell of it.
    DrawnOverAWay,
    /// A door with nothing to stand on before it, or no way a few steps on. Only where the
    /// map has ways at all: a camp in a clearing has none to lead to.
    DoorOffTheWays,
    /// Someone standing still closes a way one cell wide that goes on past them. Standing
    /// still is being placed on the map with `wander = 0`, or being at any spot of one's day
    /// on the map, asleep there too. One cell wide is read at the npc's own cell: a way on two
    /// opposite sides of it, and ground no one can walk on the other two. Walking is the
    /// ground's alone, the same at any hour, with no one else about.
    StandsInTheWay,
}

/// A thing a rule does not hold for: the map, the thing (a tile, or an npc for
/// `StandsInTheWay`), its cell, the rule, and why.
type Excused = [(&'static str, &'static str, (i32, i32), Rule, &'static str)];

const SQUARE: &str = "square furniture, with three free cells or more all round";

const EXCUSED: &Excused = &[
    (
        "reedholm",
        "lamp",
        (50, 13),
        Rule::StandsOnAWay,
        "the keep's lamps, either side of the way to its gate",
    ),
    (
        "reedholm",
        "lamp",
        (56, 13),
        Rule::StandsOnAWay,
        "the keep's lamps, either side of the way to its gate",
    ),
    (
        "reedholm",
        "lake_king_statue",
        (31, 20),
        Rule::StandsOnAWay,
        SQUARE,
    ),
    (
        "reedholm",
        "lake_king_statue",
        (31, 20),
        Rule::DrawnOverAWay,
        SQUARE,
    ),
    (
        "reedholm",
        "lake_shrine",
        (57, 30),
        Rule::DoorOffTheWays,
        "the drowned shrine stands alone in the lake; its way is the stones that come up at dusk",
    ),
    (
        "saltmere",
        "dock_old_gap",
        (51, 35),
        Rule::StandsOnAWay,
        "the old jetty has fallen in halfway across the bay",
    ),
    (
        "saltmere",
        "garden_canes",
        (54, 14),
        Rule::StandsOnAWay,
        "the beans stand in the beds of the kitchen garden, whose earth is no way through",
    ),
    (
        "saltmere",
        "garden_canes",
        (55, 14),
        Rule::StandsOnAWay,
        "the beans stand in the beds of the kitchen garden, whose earth is no way through",
    ),
    (
        "thornwick",
        "statue_l",
        (43, 28),
        Rule::StandsOnAWay,
        SQUARE,
    ),
    (
        "thornwick",
        "statue_r",
        (44, 28),
        Rule::StandsOnAWay,
        SQUARE,
    ),
    (
        "thornwick",
        "statue_l",
        (43, 28),
        Rule::DrawnOverAWay,
        SQUARE,
    ),
    (
        "thornwick",
        "statue_r",
        (44, 28),
        Rule::DrawnOverAWay,
        SQUARE,
    ),
    ("thornwick", "well", (48, 29), Rule::StandsOnAWay, SQUARE),
];

/// Exceptions a change on its way takes back: each says which, and that change removes it.
const UNTIL_FIXED: &Excused = &[];

fn load() -> (Art, Content) {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    (art, c)
}

fn towns(c: &Content) -> Vec<&str> {
    c.maps
        .iter()
        .filter(|(_, m)| m.def.kind == MapKind::Town)
        .map(|(id, _)| id.as_str())
        .collect()
}

/// One thing found in the way: the map, the thing, its cell, the rule, and what is wrong.
struct Found {
    map: String,
    thing: String,
    at: (i32, i32),
    rule: Rule,
    what: String,
}

/// Everything in the way in one town.
fn in_the_way(art: &Art, c: &Content, map: &str) -> Vec<Found> {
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
    let way = |t: usize| path(t) || plank(t);
    let way_at = |x: i32, y: i32| field.tile(x, y).is_some_and(way);
    // The ground alone decides where anyone can walk: no npc, chest or hour comes into it.
    let walk_at = |x: i32, y: i32| c.walk_at(|x, y| field.tile(x, y), x, y);
    let m = c.map(map);
    let cells: Vec<(i32, i32)> = (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .collect();
    let has_ways = cells.iter().any(|&(x, y)| way_at(x, y));
    let mut found = Vec::new();
    let mut add = |thing: &str, at: (i32, i32), rule: Rule, what: String| {
        found.push(Found {
            map: map.to_string(),
            thing: thing.to_string(),
            at,
            rule,
            what,
        })
    };
    for &(x, y) in &cells {
        let Some(t) = field.tile(x, y) else { continue };
        let d = c.tile(t);
        let name = d.id.as_str();
        if d.layer == Layer::Ground {
            continue;
        }
        // A door that leads nowhere is laid shut: still a door, standing where one stands.
        let shut = c.shut.values().any(|&s| s == t);
        // Something that stops the party, drawn on the ground of a way, or with a way on two
        // opposite sides of it, cutting it. A cell of a building's foot draws nothing of its
        // own, so only the second can be said of it.
        if !d.walk && !shut {
            let seen = art
                .sprites
                .get(&d.sprite)
                .is_some_and(|s| s.frames[0].pixels.iter().any(Option::is_some));
            let under = field.ground_under(c, x, y).filter(|&u| way(u));
            if let Some(under) = under.filter(|_| seen) {
                let on = &c.tile(under).id;
                add(name, (x, y), Rule::StandsOnAWay, format!("stands on {on}"));
            } else if (way_at(x, y - 1) && way_at(x, y + 1))
                || (way_at(x - 1, y) && way_at(x + 1, y))
            {
                add(name, (x, y), Rule::StandsOnAWay, "cuts a way".into());
            }
        }
        // A tall thing hides the way behind it: a cell counts when the drawing covers at
        // least half of it. The sprite stands on its cell, its feet on the bottom, centred.
        if d.tall
            && let Some(s) = art.sprites.get(&d.sprite)
        {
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
                if (cx, cy) == (x, y) || n * 2 < TILE * TILE {
                    continue;
                }
                if let Some(under) = field.tile(cx, cy).filter(|&u| way(u)) {
                    let what = format!("is drawn over {} at ({cx},{cy})", c.tile(under).id);
                    add(name, (x, y), Rule::DrawnOverAWay, what);
                }
            }
        }
        // A door: a cell to stand on before it, and a way a few steps on.
        if !(d.tall && (d.walk || shut) && has_ways) {
            continue;
        }
        let front = (x, y + 1);
        if !walk_at(front.0, front.1) {
            let what = "has nothing to stand on at the door".into();
            add(name, (x, y), Rule::DoorOffTheWays, what);
            continue;
        }
        let mut seen = BTreeSet::from([front]);
        let mut queue = VecDeque::from([(front, 0)]);
        let mut near = false;
        while let Some(((px, py), steps)) = queue.pop_front() {
            if way_at(px, py) {
                near = true;
                break;
            }
            if steps == DOOR_TO_WAY {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (px + dx, py + dy);
                if n != (x, y) && walk_at(n.0, n.1) && seen.insert(n) {
                    queue.push_back((n, steps + 1));
                }
            }
        }
        if !near {
            let what = format!("has no way within {DOOR_TO_WAY} steps of the door");
            add(name, (x, y), Rule::DoorOffTheWays, what);
        }
    }
    // Someone standing still: placed on the map without wandering, or at a spot of their
    // day on this map. A way one cell wide runs on past them on both sides, between cells no
    // one can walk.
    let placed = m
        .def
        .npcs
        .iter()
        .filter(|p| p.wander == 0)
        .map(|p| (p.npc.as_str(), p.at));
    // A parked NPC's schedule is never read.
    let spots = c
        .npcs
        .iter()
        .filter(|(_, n)| !n.parked)
        .flat_map(|(id, n)| {
            n.schedule
                .iter()
                .filter(|s| s.map == map)
                .map(move |s| (id.as_str(), s.at))
        });
    let mut stands: Vec<(&str, (i32, i32))> = placed.chain(spots).collect();
    stands.sort();
    stands.dedup();
    for (npc, (x, y)) in stands {
        let along_ns =
            way_at(x, y - 1) && way_at(x, y + 1) && !walk_at(x - 1, y) && !walk_at(x + 1, y);
        let along_we =
            way_at(x - 1, y) && way_at(x + 1, y) && !walk_at(x, y - 1) && !walk_at(x, y + 1);
        if along_ns || along_we {
            let what = "stands still in a way one cell wide".into();
            add(npc, (x, y), Rule::StandsInTheWay, what);
        }
    }
    found
}

#[test]
fn nothing_stands_on_or_over_a_way_and_every_door_opens_onto_one() {
    let (art, c) = load();
    let towns = towns(&c);
    for town in ["thornwick", "saltmere", "coast"] {
        assert!(towns.contains(&town), "{town} is a town; towns: {towns:?}");
    }
    let excused = EXCUSED.iter().chain(UNTIL_FIXED);
    let mut used = BTreeSet::new();
    let mut wrong = Vec::new();
    for f in towns.iter().flat_map(|map| in_the_way(&art, &c, map)) {
        let pardon = excused
            .clone()
            .position(|&(m, t, at, r, _)| m == f.map && t == f.thing && at == f.at && r == f.rule);
        match pardon {
            Some(i) => {
                used.insert(i);
            }
            None => wrong.push(format!(
                "{}: {} at ({},{}) {}",
                f.map, f.thing, f.at.0, f.at.1, f.what
            )),
        }
    }
    // An exception that no longer finds what it excuses has been fixed: take it out.
    let stale: Vec<String> = excused
        .enumerate()
        .filter(|(i, _)| !used.contains(i))
        .map(|(_, (m, t, (x, y), r, why))| format!("{m}: {t} at ({x},{y}), {r:?}: {why}"))
        .collect();
    assert!(
        wrong.is_empty(),
        "towns: {}\n{}",
        towns.join(", "),
        wrong.join("\n")
    );
    assert!(
        stale.is_empty(),
        "exceptions with nothing left to excuse:\n{}",
        stale.join("\n")
    );
}

/// The most cells a pen may hold: past this the flood has got out.
const PEN_AT_MOST: usize = 30;

/// A pen of our own, since Thornwick's stands empty: three sheep in a field of grass fenced
/// with the pen's pieces, and grass all round it. `west` is the cell of the fence at (1, 4):
/// a piece of fence, or grass where the fence is broken.
fn pen_map(id: &str, west: char) -> String {
    format!(
        r##"
id = "{id}"
name = "Test"
kind = "town"
region = "Test"
grid = '''
............
.UUUUUUU....
.V.....V....
.V.T...V....
.{west}...T.V....
.V..T..V....
.UUUUUUU....
............
............
............
'''

[legend]
"." = "grass"
"U" = "sheep_pen_h"
"V" = "sheep_pen_v"
"T" = "sheep"
"##
    )
}

fn load_with(extra: &[(&str, &str)]) -> Content {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain(extra.iter().map(|(p, t)| (p.to_string(), t.to_string())))
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// The sheep on `map` that are not penned: from each one, the cells anyone could walk to,
/// flooded with no range to stop them, must be a small closed field of grass.
fn loose_sheep(c: &Content, map: &str) -> Vec<String> {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let g = GameState::new(1, hero, c);
    let field = Field::enter(map, &g, c);
    let walk = |x: i32, y: i32| field.tile(x, y).is_some_and(|t| c.tile(t).walk);
    let sheep: Vec<(i32, i32)> = field
        .animals
        .iter()
        .filter(|a| c.tile(a.tile).id == "sheep")
        .map(|a| a.start)
        .collect();
    assert_eq!(sheep.len(), 3, "sheep on {map}: {sheep:?}");
    let mut loose = Vec::new();
    'sheep: for start in sheep {
        let mut pen = BTreeSet::from([start]);
        let mut queue = VecDeque::from([start]);
        while let Some((x, y)) = queue.pop_front() {
            for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if walk(n.0, n.1) && pen.insert(n) {
                    queue.push_back(n);
                }
            }
            if pen.len() > PEN_AT_MOST {
                loose.push(format!("the sheep at {start:?} can walk out of its pen"));
                continue 'sheep;
            }
        }
        let ground: BTreeSet<&str> = pen
            .iter()
            .filter_map(|&(x, y)| field.tile(x, y))
            .map(|t| c.tile(t).id.as_str())
            .collect();
        if ground != BTreeSet::from(["grass"]) {
            loose.push(format!(
                "the pen round the sheep at {start:?} is {ground:?}"
            ));
        }
    }
    loose
}

/// Thornwick's pen stands empty: no sheep is laid on its map, by day or by night.
#[test]
fn no_sheep_are_left_in_thornwick() {
    let (_, c) = load();
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, &c);
    let mut g = GameState::new(1, hero, &c);
    for hour in [12, 23] {
        g.time = GameTime(hour * 60);
        let field = Field::enter("thornwick", &g, &c);
        let sheep: Vec<(i32, i32)> = field
            .animals
            .iter()
            .filter(|a| c.tile(a.tile).id == "sheep")
            .map(|a| a.start)
            .collect();
        assert_eq!(sheep, Vec::<(i32, i32)>::new(), "at {hour}:00");
    }
}

/// Sheep are penned in a closed field of grass: behind a whole fence none of them walks out,
/// and a gap in the fence lets the flood out round every one.
#[test]
fn sheep_are_penned_in_a_closed_field_of_grass() {
    let whole = pen_map("test_pen", 'V');
    let broken = pen_map("test_pen_broken", '.');
    let c = load_with(&[
        ("data/maps/test_pen.toml", &whole),
        ("data/maps/test_pen_broken.toml", &broken),
    ]);
    assert_eq!(loose_sheep(&c, "test_pen"), Vec::<String>::new());
    assert_eq!(loose_sheep(&c, "test_pen_broken").len(), 3);
}
