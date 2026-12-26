//! The lighthouse reads as a tower: the kitchen at the bottom, three bedrooms one above
//! another (yours, Mum and Dad's, Gran's), and Grandpa's room under the lamp. Every bedroom has
//! one way down and one way up, in the same places on every floor: the hatch down on 1,3 and
//! the stairs up against the back wall on 5,2, where Gran's floor has Grandpa's door instead.
//! Each way lands the party beside the way back, and every floor is reached from the ground.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::render::Art;
use std::collections::{BTreeSet, VecDeque};

const FLOORS: [&str; 5] = [
    "lighthouse",
    "lighthouse_upstairs",
    "lighthouse_parents",
    "lighthouse_gran",
    "lighthouse_attic",
];

fn content() -> Content {
    let assets = Assets::embedded();
    let art = Art::load(&assets).expect("art loads");
    match Content::load(&assets, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{} content errors:\n{}", errors.len(), errors.join("\n")),
    }
}

/// The warps of `from` that lead to `to`, as (at, pos).
fn ways(c: &Content, from: &str, to: &str) -> Vec<((i32, i32), (i32, i32))> {
    c.map(from)
        .def
        .warps
        .iter()
        .filter(|w| w.to == to)
        .map(|w| (w.at, w.pos))
        .collect()
}

/// The tile id at (x, y) of `map`.
fn tile(c: &Content, map: &str, (x, y): (i32, i32)) -> String {
    let m = c.map(map);
    c.tile(m.tile_at(x, y).unwrap()).id.clone()
}

/// Whether the party can stand at (x, y) of `map`, with the patches of `flags` applied.
fn walk(c: &Content, map: &str, flags: &[&str], (x, y): (i32, i32)) -> bool {
    let m = c.map(map);
    let patched = |x: i32, y: i32| {
        m.def
            .patches
            .iter()
            .rev()
            .find(|p| {
                p.at == (x, y)
                    && p.when.iter().all(|w| match w.strip_prefix('!') {
                        Some(f) => !flags.contains(&f.trim_start_matches("flag:")),
                        None => flags.contains(&w.trim_start_matches("flag:")),
                    })
            })
            .map(|p| c.tile_index[&p.tile])
            .or_else(|| m.tile_at(x, y))
    };
    c.walk_at(patched, x, y)
}

#[test]
fn every_bedroom_has_one_stair_down_and_one_way_up() {
    let c = content();
    for i in 1..=3 {
        let (below, here, above) = (FLOORS[i - 1], FLOORS[i], FLOORS[i + 1]);
        one_stair_down(&c, here, below);
        assert_eq!(ways(&c, here, above).len(), 1, "{here}: one way up");
    }
    assert_eq!(
        ways(&c, "lighthouse", FLOORS[1]).len(),
        1,
        "the kitchen: one way up"
    );
    one_stair_down(&c, "lighthouse_attic", FLOORS[3]);
}

/// The stairs down of `here` are taken from both cells of their first step, to the same place.
fn one_stair_down(c: &Content, here: &str, below: &str) {
    let ways = ways(c, here, below);
    let at: Vec<(i32, i32)> = ways.iter().map(|w| w.0).collect();
    assert_eq!(at, [(9, 4), (9, 3)], "{here}: one stair down");
    assert_eq!(ways[0].1, ways[1].1, "{here}: to one place");
}

#[test]
fn the_ways_are_in_the_same_places_on_every_floor() {
    let c = content();
    for here in &FLOORS[1..=3] {
        let i = FLOORS.iter().position(|f| f == here).unwrap();
        assert_eq!(
            ways(&c, here, FLOORS[i - 1])[0].0,
            (9, 4),
            "{here}: the hatch down"
        );
        assert_eq!(
            ways(&c, here, FLOORS[i + 1])[0].0,
            (7, 2),
            "{here}: the way up"
        );
        assert_eq!(tile(&c, here, (9, 4)), "stair_down_round_w_s", "{here}");
    }
    assert_eq!(
        ways(&c, "lighthouse", FLOORS[1])[0].0,
        (7, 2),
        "the kitchen's stairs"
    );
    for here in &FLOORS[0..=2] {
        assert_eq!(tile(&c, here, (7, 2)), "stair_round_w", "{here}");
        assert_eq!(tile(&c, here, (8, 2)), "stair_round_e", "{here}");
    }
    assert_eq!(
        tile(&c, "lighthouse_gran", (7, 2)),
        "door_gramps",
        "Gran's floor: Grandpa's door is the way up"
    );
}

#[test]
fn every_way_lands_beside_the_way_back() {
    let c = content();
    for pair in FLOORS.windows(2) {
        for (from, to) in [(pair[0], pair[1]), (pair[1], pair[0])] {
            let (_, pos) = ways(&c, from, to)[0];
            let (back, _) = ways(&c, to, from)[0];
            let steps = (pos.0 - back.0).abs() + (pos.1 - back.1).abs();
            assert!(
                (1..=2).contains(&steps),
                "{from} -> {to}: lands on {pos:?}, {steps} steps from the way back {back:?}"
            );
            assert!(walk(&c, to, &[], pos), "{from} -> {to}: lands on ground");
            assert!(
                !c.map(to).def.warps.iter().any(|w| w.at == pos),
                "{from} -> {to}: lands on another way at {pos:?}"
            );
        }
    }
}

#[test]
fn every_floor_is_reached_from_the_ground() {
    let c = content();
    // Grandpa's door opens the morning after: walk with that morning's patches.
    let flags = ["massacre"];
    let door = c
        .map("saltmere")
        .def
        .warps
        .iter()
        .find(|w| w.to == "lighthouse")
        .unwrap()
        .pos;
    let mut reached = BTreeSet::from(["lighthouse".to_string()]);
    let mut queue = VecDeque::from([("lighthouse".to_string(), door)]);
    while let Some((map, from)) = queue.pop_front() {
        let mut seen = BTreeSet::from([from]);
        let mut cells = VecDeque::from([from]);
        while let Some((x, y)) = cells.pop_front() {
            for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if walk(&c, &map, &flags, n) && seen.insert(n) {
                    cells.push_back(n);
                }
            }
        }
        for w in &c.map(&map).def.warps {
            if FLOORS.contains(&w.to.as_str())
                && seen.contains(&w.at)
                && reached.insert(w.to.clone())
            {
                queue.push_back((w.to.clone(), w.pos));
            }
        }
    }
    for f in FLOORS {
        assert!(
            reached.contains(f),
            "{f} is not reached from the ground floor"
        );
    }
}

#[test]
fn the_story_keeps_its_places() {
    let c = content();
    assert_eq!(
        (c.start.map.as_str(), c.start.pos),
        ("lighthouse_upstairs", (5, 3)),
        "a new game starts beside your bed"
    );
    let up = c.map("lighthouse_upstairs");
    assert!(
        up.def
            .signs
            .iter()
            .any(|s| s.at == (4, 3) && s.scene.as_deref() == Some("sleep")),
        "your bed is where the night begins"
    );
    let chest = up
        .def
        .chests
        .iter()
        .find(|ch| ch.id == "lighthouse_sea_chest")
        .expect("your sea chest");
    assert_eq!(
        (chest.at, chest.item.as_deref(), chest.gold, chest.hidden),
        ((4, 4), Some("herb"), 0, true)
    );
    assert!(
        walk(&c, "lighthouse_upstairs", &[], (5, 3)),
        "reached from beside your bed"
    );
    // A bed is two cells: the sleeper's head on the pillow, the body under the blanket below.
    let patched = |map: &str, at: (i32, i32), tile: &str| {
        c.map(map)
            .def
            .patches
            .iter()
            .any(|p| p.at == at && p.tile == tile)
    };
    let asleep = |map: &str, at: (i32, i32)| patched(map, at, "bed_asleep_head");
    assert!(
        asleep("lighthouse_parents", (2, 3)),
        "Mum and Dad asleep at bedtime"
    );
    assert!(asleep("lighthouse_parents", (3, 3)), "both of them");
    assert!(asleep("lighthouse_gran", (1, 5)), "Gran asleep at bedtime");
    for (map, at) in [
        ("lighthouse_parents", (2, 4)),
        ("lighthouse_parents", (3, 4)),
        ("lighthouse_gran", (1, 6)),
    ] {
        assert!(
            patched(map, at, "bed_asleep"),
            "{map} {at:?}: under the blanket"
        );
    }
    let gran = c.map("lighthouse_gran");
    assert!(
        gran.def
            .triggers
            .iter()
            .any(|t| t.id == "grandpa_room" && t.at == vec![(7, 3), (8, 3)]),
        "Grandpa's room opens from both cells the door is entered from"
    );
}

/// Grandpa's room holds the hero until the wardrobe, and sends him on once dressed: both
/// scenes sit on every cell beside the stairs down that can be walked on, so no way round
/// them is left.
#[test]
fn every_way_to_the_stairs_in_grandpas_room_passes_its_scenes() {
    let c = content();
    let m = c.map("lighthouse_attic");
    let stairs: Vec<(i32, i32)> = m
        .def
        .warps
        .iter()
        .filter(|w| w.to == "lighthouse_gran")
        .map(|w| w.at)
        .collect();
    assert_eq!(stairs, [(9, 4), (9, 3)], "both cells of the first step");
    let flags = ["bedtime", "massacre", "saw_family", "door_seen"];
    let beside: Vec<(i32, i32)> = stairs
        .iter()
        .flat_map(|&(x, y)| [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)])
        .filter(|p| !stairs.contains(p))
        .filter(|&p| walk(&c, "lighthouse_attic", &flags, p))
        .collect();
    assert!(!beside.is_empty(), "the stairs are reached");
    for id in ["look_again", "alone"] {
        let t = m
            .def
            .triggers
            .iter()
            .find(|t| t.id == id)
            .unwrap_or_else(|| panic!("{id} is in Grandpa's room"));
        for p in &beside {
            assert!(t.at.contains(p), "{id} misses {p:?}, beside the stairs");
        }
    }
}

/// Cells nobody can reach on purpose, each with its reason: (map, state, cell, why). None
/// today: the morning after, what stood in the way is no longer floor (see
/// the_morning_after_keeps_its_scene).
const CLOSED: &[(&str, &str, (i32, i32), &str)] = &[];

/// Whether every condition of `when` holds with `flags` set (only `flag:` conditions here).
fn holds(when: &[String], flags: &[&str]) -> bool {
    when.iter().all(|w| match w.strip_prefix('!') {
        Some(f) => !flags.contains(&f.trim_start_matches("flag:")),
        None => flags.contains(&w.trim_start_matches("flag:")),
    })
}

#[test]
fn every_cell_is_reached_in_every_state() {
    let c = content();
    let states: [(&str, &[&str]); 5] = [
        ("day", &[]),
        ("bedtime", &["bedtime"]),
        ("massacre", &["bedtime", "massacre"]),
        ("saw_family", &["bedtime", "massacre", "saw_family"]),
        (
            "farewell",
            &[
                "bedtime",
                "massacre",
                "saw_family",
                "door_seen",
                "grandpa_clothes",
                "take_boat",
                "farewell",
            ],
        ),
    ];
    let mut problems = Vec::new();
    let mut excused = BTreeSet::new();
    for map in FLOORS {
        let m = c.map(map);
        // Where the party arrives: every warp into this map, and the start. The scripted way
        // back into Grandpa's room lands on 5,3, where the door's warp lands too.
        let mut arrivals: Vec<(i32, i32)> = c
            .maps
            .values()
            .flat_map(|o| o.def.warps.iter())
            .filter(|w| w.to == map)
            .map(|w| w.pos)
            .collect();
        if c.start.map == map {
            arrivals.push(c.start.pos);
        }
        let warps: BTreeSet<(i32, i32)> = m.def.warps.iter().map(|w| w.at).collect();
        for (state, flags) in states {
            let mut blocked: BTreeSet<(i32, i32)> = m
                .def
                .npcs
                .iter()
                .filter(|n| holds(&n.when, flags))
                .map(|n| n.at)
                .collect();
            blocked.extend(m.def.chests.iter().filter(|ch| !ch.hidden).map(|ch| ch.at));
            let open = |p: (i32, i32)| walk(&c, map, flags, p) && !blocked.contains(&p);
            let mut seen: BTreeSet<(i32, i32)> =
                arrivals.iter().copied().filter(|&p| open(p)).collect();
            let mut queue: VecDeque<(i32, i32)> = seen.iter().copied().collect();
            while let Some((x, y)) = queue.pop_front() {
                // A warp is stepped on, and the party leaves: nothing is reached through it.
                if warps.contains(&(x, y)) {
                    continue;
                }
                for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if open(n) && seen.insert(n) {
                        queue.push_back(n);
                    }
                }
            }
            for y in 0..m.height {
                for x in 0..m.width {
                    if !open((x, y)) || seen.contains(&(x, y)) {
                        continue;
                    }
                    let why = CLOSED
                        .iter()
                        .find(|e| e.0 == map && e.1 == state && e.2 == (x, y));
                    match why {
                        Some(e) => {
                            excused.insert(*e);
                        }
                        None => problems.push(format!("{map}, {state}: ({x}, {y})")),
                    }
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "cells nobody can reach:\n{}",
        problems.join("\n")
    );
    for e in CLOSED {
        assert!(
            excused.contains(e),
            "{e:?} no longer excuses anything: remove it"
        );
    }
}

#[test]
fn the_morning_after_keeps_its_scene() {
    let c = content();
    let flags = ["bedtime", "massacre"];
    // The ramp's top, the chart on the wall and the broken table are no floor.
    for cell in [(8, 2), (11, 5), (2, 5), (2, 6)] {
        assert!(
            !walk(&c, "lighthouse", &flags, cell),
            "{cell:?} is part of the room"
        );
    }
    // Where the hero comes down the stairs, and where Mum and Dad stand, is floor.
    for cell in [(6, 2), (3, 3), (7, 3)] {
        assert!(walk(&c, "lighthouse", &flags, cell), "{cell:?} is floor");
    }
    // The three are on the map only once the hero has seen them (scene "discovery").
    let morning = |npc: &str| {
        c.map("lighthouse")
            .def
            .npcs
            .iter()
            .find(|n| n.npc == npc && n.when.iter().any(|w| w == "flag:saw_family"))
            .map(|n| n.at)
    };
    // The hearth is out from the night on, as its words say, and burns before.
    let hearth = |flags: &[&str]| {
        let m = c.map("lighthouse");
        let out = m
            .def
            .patches
            .iter()
            .any(|p| p.at == (4, 2) && p.tile == "lh_hearth_out" && holds(&p.when, flags));
        if out { "out" } else { "burning" }
    };
    assert_eq!(hearth(&["bedtime"]), "burning");
    assert_eq!(hearth(&flags), "out");
    assert_eq!(morning("mother"), Some((3, 3)), "Mum by the hearth");
    assert_eq!(
        morning("father"),
        Some((7, 3)),
        "Dad at the foot of the stairs"
    );
    assert_eq!(morning("gran"), Some((4, 6)), "Gran by the table");
    assert!(
        !c.map("lighthouse_gran")
            .def
            .npcs
            .iter()
            .any(|n| n.npc == "gran" && n.when.iter().any(|w| w.contains("massacre"))),
        "Gran is no longer in her room the morning after"
    );
}

/// Once the hero has covered the three, a blanket lies where each of them was, in the way as
/// they were, and everything in the kitchen, the stairs and the way out are still reached.
#[test]
fn the_blankets_take_the_place_of_the_three() {
    let c = content();
    let m = c.map("lighthouse");
    let before = ["bedtime", "massacre", "saw_family", "take_boat"];
    let after = ["bedtime", "massacre", "saw_family", "take_boat", "farewell"];
    let three = |flags: &[&str]| -> BTreeSet<(i32, i32)> {
        let here = m.def.npcs.iter().filter(|n| holds(&n.when, flags));
        here.map(|n| n.at).collect()
    };
    let blankets = |flags: &[&str]| -> BTreeSet<(i32, i32)> {
        let here = m.def.patches.iter().filter(|p| holds(&p.when, flags));
        here.filter(|p| p.tile == "covered_body")
            .map(|p| p.at)
            .collect()
    };
    let places = BTreeSet::from([(3, 3), (7, 3), (4, 6)]);
    assert_eq!(three(&before), places, "the three on the floor");
    assert_eq!(blankets(&before), BTreeSet::new(), "no blanket yet");
    assert_eq!(three(&after), BTreeSet::new(), "nobody uncovered");
    assert_eq!(blankets(&after), places, "a blanket on each");
    for &p in &places {
        assert!(!walk(&c, "lighthouse", &after, p), "{p:?} is not floor");
        let reads = m.def.signs.iter().any(|s| {
            s.at == p && s.scene.as_deref() == Some("covered_body") && holds(&s.when, &after)
        });
        assert!(reads, "the blanket at {p:?} says something");
    }

    // From the mat, where the scene leaves the hero.
    let mut seen = BTreeSet::from([(6, 8)]);
    let mut queue = VecDeque::from([(6, 8)]);
    while let Some((x, y)) = queue.pop_front() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if walk(&c, "lighthouse", &after, n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    assert!(seen.contains(&(6, 9)), "the way out");
    assert!(seen.contains(&(7, 2)), "the stairs");
    let signs = m.def.signs.iter().filter(|s| holds(&s.when, &after));
    let chests = m.def.chests.iter().map(|ch| ch.at);
    for (x, y) in signs.map(|s| s.at).chain(chests) {
        let beside = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
        assert!(
            beside.iter().any(|p| seen.contains(p)),
            "nothing reads ({x}, {y})"
        );
    }
}
