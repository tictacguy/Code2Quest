//! Reedholm's keep inside, one map: the way in from the keep's gate and back out, every room
//! reachable, the axis from the door to the throne clear, nothing before a window or a door, every
//! seat joined to a table or set against a wall, and the household where it should be: nobody
//! standing still in a doorway or before one, nobody wandering into one, and a bed at night for
//! everyone whose night is spent here.

use code2quest::assets::Assets;
use code2quest::content::{Content, MapData, Pose};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const KEEP: &str = "reedholm_keep";
/// Where the keep's gate sets the party down: on the rushes, just inside the door.
const ENTRY: (i32, i32) = (14, 33);
/// The throne, in the middle of the dais at the north end of the axis.
const THRONE: (i32, i32) = (14, 2);

/// The ways between the rooms: in an east-west wall the party passes north and south, in a
/// north-south wall east and west.
#[derive(Clone, Copy, PartialEq)]
enum Wall {
    EastWest,
    NorthSouth,
}
const DOORS: [((i32, i32), Wall); 12] = [
    ((13, 10), Wall::EastWest), // the king's double door
    ((14, 10), Wall::EastWest),
    ((15, 10), Wall::EastWest),
    ((13, 18), Wall::EastWest), // the arch from the great hall to the gallery
    ((14, 18), Wall::EastWest),
    ((15, 18), Wall::EastWest),
    ((4, 27), Wall::EastWest),    // kitchen to pantry
    ((8, 14), Wall::NorthSouth),  // gallery to the family's chamber
    ((20, 14), Wall::NorthSouth), // gallery to the servants' quarters
    ((8, 21), Wall::NorthSouth),  // great hall to the kitchen
    ((20, 21), Wall::NorthSouth), // great hall to the guardroom
    ((20, 30), Wall::NorthSouth), // great hall to the steward's study
];
/// One cell of each room, which the party must reach from the door.
const ROOMS: [(&str, (i32, i32)); 9] = [
    ("the king's hall", (14, 3)),
    ("the gallery", (10, 13)),
    ("the family's chamber", (4, 14)),
    ("the servants' quarters", (24, 14)),
    ("the great hall", (14, 24)),
    ("the kitchen", (4, 23)),
    ("the pantry", (4, 30)),
    ("the guardroom", (23, 24)),
    ("the steward's study", (23, 31)),
];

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

/// A cell one wide: open, with walls or furniture either side of it, east and west or north and
/// south.
fn passage(c: &Content, m: &MapData, x: i32, y: i32) -> bool {
    walk(c, m, x, y)
        && ((!walk(c, m, x - 1, y) && !walk(c, m, x + 1, y))
            || (!walk(c, m, x, y - 1) && !walk(c, m, x, y + 1)))
}

fn cells(m: &MapData) -> impl Iterator<Item = (i32, i32)> + '_ {
    (0..m.height).flat_map(move |y| (0..m.width).map(move |x| (x, y)))
}

/// The doorways and the cells on either side of them, where nobody may stand still.
fn doorways_and_fronts() -> BTreeSet<(i32, i32)> {
    let mut out = BTreeSet::new();
    for ((x, y), wall) in DOORS {
        out.insert((x, y));
        let sides = match wall {
            Wall::EastWest => [(x, y - 1), (x, y + 1)],
            Wall::NorthSouth => [(x - 1, y), (x + 1, y)],
        };
        out.extend(sides);
    }
    // The way out, in the south wall, and the cell inside it.
    out.extend([ENTRY, (ENTRY.0, ENTRY.1 + 1)]);
    out
}

#[test]
fn the_keep_is_entered_from_its_gate_and_left_back_onto_it() {
    let c = content();
    let town = c.map("reedholm");
    let gate = town
        .def
        .warps
        .iter()
        .find(|w| w.to == KEEP)
        .expect("the keep's gate leads in");
    assert_eq!((gate.at, gate.pos), ((52, 11), ENTRY));
    let keep = c.map(KEEP);
    assert!(
        walk(&c, keep, ENTRY.0, ENTRY.1),
        "the entry can be stood on"
    );
    // The door is the cell below the entry, in the bottom wall; past it is the way out.
    assert!(walk(&c, keep, ENTRY.0, ENTRY.1 + 1), "the door is open");
    assert_eq!(ENTRY.1 + 2, keep.height, "the door is in the bottom wall");
    let exit = keep.def.exit.as_ref().expect("the keep has a way out");
    assert_eq!((exit.to.as_str(), exit.pos), ("reedholm", (52, 12)));
    // The old hall and store are gone into the keep.
    assert!(!c.maps.contains_key("reedholm_hall") && !c.maps.contains_key("reedholm_store"));
}

#[test]
fn every_room_and_every_floor_can_be_reached_through_its_doors() {
    let c = content();
    let keep = c.map(KEEP);
    let seen = reach(&c, keep, ENTRY);
    let floor: BTreeSet<(i32, i32)> = cells(keep).filter(|&(x, y)| walk(&c, keep, x, y)).collect();
    let shut: Vec<_> = floor.difference(&seen).collect();
    assert!(shut.is_empty(), "cells shut off: {shut:?}");
    for (room, at) in ROOMS {
        assert!(seen.contains(&at), "{room} at {at:?} is out of reach");
    }
    for ((x, y), wall) in DOORS {
        assert!(walk(&c, keep, x, y), "the doorway ({x},{y}) is open");
        // A doorway is a gap in its wall: the wall goes on beyond the way through.
        let along = match wall {
            Wall::EastWest => [(x - 1, y), (x + 1, y)],
            Wall::NorthSouth => [(x, y - 1), (x, y + 1)],
        };
        for (ax, ay) in along {
            let open = DOORS.iter().any(|&(d, _)| d == (ax, ay));
            assert!(
                open || !walk(&c, keep, ax, ay),
                "({x},{y}) is not a gap in a wall: ({ax},{ay}) can be walked"
            );
        }
    }
}

#[test]
fn the_axis_runs_clear_from_the_door_to_the_throne() {
    let c = content();
    let keep = c.map(KEEP);
    assert_eq!(id(&c, keep, THRONE.0, THRONE.1), "keep_throne");
    assert_eq!(THRONE.0, ENTRY.0, "the throne is straight above the door");
    for y in THRONE.1 + 1..=ENTRY.1 {
        assert!(walk(&c, keep, ENTRY.0, y), "({},{y}) on the axis", ENTRY.0);
        // The axis is three cells wide all the way, through the arch and the king's door.
        for x in [ENTRY.0 - 1, ENTRY.0 + 1] {
            assert!(walk(&c, keep, x, y), "({x},{y}) beside the axis");
        }
    }
    // The throne stands in the middle of its dais.
    let dais = (
        id(&c, keep, THRONE.0 - 2, THRONE.1),
        id(&c, keep, THRONE.0 + 2, THRONE.1),
    );
    assert_eq!(dais, ("keep_dais_l", "keep_dais_r"));
    // The pillars that hold the beams stand in pairs, mirrored either side of the axis, with a
    // free lane between them and the rushes.
    let pillars: Vec<(i32, i32)> = cells(keep)
        .filter(|&(x, y)| id(&c, keep, x, y).starts_with("keep_pillar"))
        .collect();
    assert!(!pillars.is_empty(), "the king's hall has its pillars");
    for &(x, y) in &pillars {
        let twin = (2 * ENTRY.0 - x, y);
        assert!(pillars.contains(&twin), "({x},{y}) has no twin at {twin:?}");
        assert!((x - ENTRY.0).abs() >= 3, "({x},{y}) crowds the axis");
    }
}

#[test]
fn nothing_stands_before_a_window_or_a_door_and_every_seat_is_joined() {
    let c = content();
    let keep = c.map(KEEP);
    let blocked = |x, y| !walk(&c, keep, x, y);
    for (x, y) in cells(keep) {
        let t = id(&c, keep, x, y);
        // What hangs on a wall or burns in it looks into the room: on a face the cell below,
        // on the outer west and east walls the cell beside.
        let before = match t {
            "keep_window_side_l" => Some((x + 1, y)),
            "keep_window_side_r" => Some((x - 1, y)),
            "keep_window" | "keep_window_b" | "keep_banner" | "keep_hearth" | "keep_oven" => {
                Some((x, y + 1))
            }
            _ => None,
        };
        if let Some((bx, by)) = before {
            assert!(
                walk(&c, keep, bx, by),
                "({bx},{by}) blocks the {t} at ({x},{y})"
            );
        }
        // A seat runs along a table beside it, or, seen from the side, against the west wall:
        // none stands alone.
        if t.starts_with("keep_bench_side") {
            let wall = id(&c, keep, x - 1, y);
            assert!(
                wall.starts_with("wall_keep"),
                "({x},{y}): the {t} is off the wall"
            );
        } else if t.contains("bench") || t.starts_with("chair") {
            let table = [(1, 0), (-1, 0)]
                .iter()
                .any(|(dx, dy)| id(&c, keep, x + dx, y + dy).starts_with("keep_table"));
            assert!(table, "({x},{y}): the {t} stands alone");
        }
    }
    for &(x, y) in &doorways_and_fronts() {
        assert!(
            !blocked(x, y),
            "({x},{y}) before or in a doorway is blocked"
        );
    }
    // The king's hall keeps no stores: those go to the pantry.
    for (x, y) in cells(keep).filter(|&(_, y)| y <= 10) {
        let t = id(&c, keep, x, y);
        assert!(
            !["barrel", "crate", "sacks", "keg_rack"].contains(&t),
            "({x},{y}): {t} belongs in the pantry"
        );
    }
}

#[test]
fn the_household_keeps_out_of_the_doorways_and_sleeps_in_its_beds() {
    let c = content();
    let keep = c.map(KEEP);
    let ways = doorways_and_fronts();
    let mut placed: BTreeMap<&str, (i32, i32)> = BTreeMap::new();
    for p in &keep.def.npcs {
        let (x, y) = p.at;
        assert!(walk(&c, keep, x, y), "{} stands on ({x},{y})", p.npc);
        // The box someone may wander in, or the one cell where they stand.
        let w = p.wander;
        for bx in x - w..=x + w {
            for by in y - w..=y + w {
                assert!(
                    !ways.contains(&(bx, by)),
                    "{} at ({x},{y}), wander {w}, reaches the doorway cell ({bx},{by})",
                    p.npc
                );
            }
        }
        // Nobody standing still closes a passage one cell wide, and nobody walking about
        // stops in one.
        if w == 0 {
            assert!(
                !passage(&c, keep, x, y),
                "{} at ({x},{y}) closes a passage",
                p.npc
            );
        }
        for bx in x - w..=x + w {
            for by in y - w..=y + w {
                assert!(
                    w == 0 || !passage(&c, keep, bx, by),
                    "{} at ({x},{y}), wander {w}, reaches ({bx},{by}), one cell wide",
                    p.npc
                );
            }
        }
        // Where the time of day sends them in the keep, awake, they keep a step from home
        // (wander 1 at most): out of the doorways and the passages there too.
        for s in &c.npcs[&p.npc].schedule {
            if s.map != KEEP || s.pose == Pose::Sleep {
                continue;
            }
            let (sx, sy) = s.at;
            let sw = w.min(1);
            assert!(walk(&c, keep, sx, sy), "{} stands on ({sx},{sy})", p.npc);
            for bx in sx - sw..=sx + sw {
                for by in sy - sw..=sy + sw {
                    assert!(
                        !ways.contains(&(bx, by)) && (sw == 0 || !passage(&c, keep, bx, by)),
                        "{} at ({sx},{sy}) at {}, reaches ({bx},{by})",
                        p.npc,
                        s.time
                    );
                }
            }
        }
        placed.insert(&p.npc, p.at);
    }
    // Some walk about by day: a serving man between the long tables, a page by the fire, a
    // guard on his rounds of the gallery, and a lady in the king's hall.
    for (npc, room) in [
        ("brund", ((9, 19), (19, 33))),
        ("pim", ((9, 19), (19, 33))),
        ("keep_guard_rounds", ((9, 11), (19, 17))),
        ("osla", ((1, 1), (27, 9))),
    ] {
        let p = keep.def.npcs.iter().find(|p| p.npc == npc).unwrap();
        let ((x0, y0), (x1, y1)) = room;
        assert!(p.wander >= 1, "{npc} walks about");
        assert!(
            (x0..=x1).contains(&(p.at.0 - p.wander))
                && (x0..=x1).contains(&(p.at.0 + p.wander))
                && (y0..=y1).contains(&(p.at.1 - p.wander))
                && (y0..=y1).contains(&(p.at.1 + p.wander)),
            "{npc} walks about in the room"
        );
    }
    // The princess stands beside the empty throne, off the axis, and does not sit in it.
    let ysmay = placed["ysmay"];
    assert!(
        (ysmay.0 - THRONE.0).abs() == 2 && ysmay.1 == THRONE.1 + 2,
        "{ysmay:?}"
    );
    // The king's door is guarded on both sides, and the throne on both sides, day and night.
    for g in [
        "keep_door_guard_a",
        "keep_door_guard_b",
        "keep_throne_guard_a",
        "keep_throne_guard_b",
        "keep_guard_rounds",
    ] {
        assert!(c.npcs[g].schedule.is_empty(), "{g} keeps the night watch");
    }
    assert_eq!(
        (placed["keep_door_guard_a"], placed["keep_door_guard_b"]),
        ((12, 11), (16, 11))
    );
    // The throne's guards stand off the rushes, level with the dais and either side of it.
    let (ta, tb) = (placed["keep_throne_guard_a"], placed["keep_throne_guard_b"]);
    assert!(ta.1 == THRONE.1 && tb.1 == THRONE.1, "{ta:?} {tb:?}");
    assert_eq!(
        THRONE.0 - ta.0,
        tb.0 - THRONE.0,
        "the throne's guards stand alike"
    );
    // Gerd comes by day to wait on the princess, and goes home at night.
    let gerd = keep.def.npcs.iter().find(|p| p.npc == "gerd").unwrap();
    assert_eq!(gerd.when, vec!["!time:night".to_string()]);
    // Everyone else who lives here sleeps here: a bed of their own, in the keep.
    let mut beds = BTreeSet::new();
    for (npc, _) in placed
        .iter()
        .filter(|(n, _)| !n.contains("_guard_") && **n != "gerd")
    {
        let night: Vec<_> = c.npcs[*npc]
            .schedule
            .iter()
            .filter(|s| s.time == "night")
            .collect();
        assert_eq!(night.len(), 1, "{npc} has a night");
        let s = night[0];
        assert_eq!((s.map.as_str(), s.pose), (KEEP, Pose::Sleep), "{npc}");
        let bed = id(&c, keep, s.at.0, s.at.1);
        assert!(
            bed == "keep_bed_head" || bed == "keep_cot_head",
            "{npc} sleeps in a bed, not on {bed}"
        );
        assert!(beds.insert(s.at), "{npc} shares the bed at {:?}", s.at);
    }
    assert_eq!(beds.len(), 12, "twelve sleep in the keep");
}
