//! The king's hall in Reedholm's keep and the store behind it: the way in from the keep's gate
//! and back out, the store's door both ways, every floor reachable, and the furniture kept off
//! the windows and the doors.

use code2quest::assets::Assets;
use code2quest::content::{Content, MapData};
use code2quest::render::Art;
use std::collections::{BTreeSet, VecDeque};

const HALL: &str = "reedholm_hall";
const STORE: &str = "reedholm_store";
/// Where the keep's gate sets the party down: on the carpet, just inside the hall's door.
const ENTRY: (i32, i32) = (7, 8);

fn content() -> Content {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn id<'c>(c: &'c Content, m: &MapData, x: i32, y: i32) -> &'c str {
    m.tile_at(x, y).map_or("", |t| c.tile(t).id.as_str())
}

fn walk(c: &Content, m: &MapData, x: i32, y: i32) -> bool {
    c.walk_at(|x, y| m.tile_at(x, y), x, y)
}

/// Every cell the party can walk to from `from`.
fn reach(c: &Content, m: &MapData, from: (i32, i32)) -> BTreeSet<(i32, i32)> {
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (x + dx, y + dy);
            if walk(c, m, n.0, n.1) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

#[test]
fn the_hall_is_entered_from_the_keep_gate_and_left_back_onto_it() {
    let c = content();
    let hall = c.map(HALL);
    assert!(
        walk(&c, hall, ENTRY.0, ENTRY.1),
        "the entry can be stood on"
    );
    // The door is the cell below the entry, in the bottom wall; past it is the way out.
    assert!(walk(&c, hall, ENTRY.0, ENTRY.1 + 1), "the door is open");
    assert_eq!(ENTRY.1 + 2, hall.height, "the door is in the bottom wall");
    let exit = hall.def.exit.as_ref().expect("the hall has a way out");
    assert_eq!((exit.to.as_str(), exit.pos), ("reedholm", (52, 12)));
}

#[test]
fn the_store_opens_from_the_hall_and_leads_back_to_its_door() {
    let c = content();
    let (hall, store) = (c.map(HALL), c.map(STORE));
    let door = hall
        .def
        .warps
        .iter()
        .find(|w| w.to == STORE)
        .expect("a door from the hall to the store");
    assert_eq!((door.at, door.pos), ((13, 1), (5, 6)));
    assert!(door.when.is_empty(), "the store is never locked");
    assert!(walk(&c, store, door.pos.0, door.pos.1));
    let back = store.def.exit.as_ref().expect("the store has a way out");
    assert_eq!((back.to.as_str(), back.pos), (HALL, (13, 2)));
    // Back in the hall, the party stands just below the store's door.
    assert!(walk(&c, hall, back.pos.0, back.pos.1));
    assert_eq!((back.pos.0, back.pos.1 - 1), door.at);
}

#[test]
fn every_floor_of_both_rooms_can_be_reached() {
    let c = content();
    let store_entry = c.map(HALL).def.warps[0].pos;
    for (map, from) in [(HALL, ENTRY), (STORE, store_entry)] {
        let m = c.map(map);
        let seen = reach(&c, m, from);
        let floor: BTreeSet<(i32, i32)> = (0..m.height)
            .flat_map(|y| (0..m.width).map(move |x| (x, y)))
            .filter(|&(x, y)| walk(&c, m, x, y))
            .collect();
        let shut: Vec<_> = floor.difference(&seen).collect();
        assert!(shut.is_empty(), "{map}: cells shut off: {shut:?}");
    }
    // The throne is approached from the front, and the store's door from the hall.
    let hall = c.map(HALL);
    let seen = reach(&c, hall, ENTRY);
    assert!(seen.contains(&(7, 3)) && seen.contains(&(13, 2)));
}

#[test]
fn nothing_stands_before_a_window_or_a_door_and_the_hall_keeps_no_stores() {
    let c = content();
    for map in [HALL, STORE] {
        let m = c.map(map);
        for y in 0..m.height {
            for x in 0..m.width {
                let t = id(&c, m, x, y);
                if t.starts_with("window") || t == "door" {
                    assert!(
                        walk(&c, m, x, y + 1),
                        "{map}: the cell below ({x},{y}) blocks the {t}"
                    );
                }
            }
        }
    }
    let hall = c.map(HALL);
    let cells = || (0..hall.height).flat_map(|y| (0..hall.width).map(move |x| (x, y)));
    for (x, y) in cells() {
        let t = id(&c, hall, x, y);
        assert!(
            !["barrel", "crate", "sacks", "basket"].contains(&t),
            "({x},{y}): {t} belongs in the store"
        );
        // Every council table has a chair in profile at each end, turned to it.
        if t == "council_table_l" {
            assert_eq!(id(&c, hall, x - 1, y), "chair_side_r", "({x},{y})");
        }
        if t == "council_table_r" {
            assert_eq!(id(&c, hall, x + 1, y), "chair_side_l", "({x},{y})");
        }
    }
    let tables = cells()
        .filter(|&(x, y)| id(&c, hall, x, y) == "council_table_l")
        .count();
    assert_eq!(tables, 1, "one council table");
    // West of the carpet, below the dais, only two benches against the wall, turned to the
    // carpet and clear of it, for those waiting to be heard.
    let mut benches = Vec::new();
    for (x, y) in cells().filter(|&(x, y)| x > 0 && x < 6 && y > 2 && y < hall.height - 1) {
        match id(&c, hall, x, y) {
            "floor_wood" => {}
            "bench_side_r" => benches.push((x, y)),
            t => panic!("({x},{y}): {t} on the benches' side"),
        }
    }
    assert_eq!(benches, [(1, 4), (1, 6)]);
    for &(x, y) in &benches {
        for (dx, dy) in [(1, -1), (1, 0), (1, 1)] {
            assert!(!id(&c, hall, x + dx, y + dy).starts_with("carpet"));
        }
    }
    // The throne faces the door from the middle of the dais.
    assert_eq!(id(&c, hall, 7, 2), "throne");
    assert_eq!(
        (id(&c, hall, 5, 2), id(&c, hall, 9, 2)),
        ("dais_l", "dais_r")
    );
    assert_eq!(ENTRY.0, 7, "the door is straight below the throne");
}
