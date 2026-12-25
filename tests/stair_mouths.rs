//! In front of every stair indoors lies the rug, and never a piece of furniture. A wooden stair
//! that leads somewhere has a mouth at the side of its first step (`enter_from` on the tile),
//! the one side it is taken from; the door to Grandpa's room in the lighthouse has it below.
//! The mouth is open ground with the rug on it, whatever the story has changed in the room, and
//! nobody and nothing stands there; the party lands on it coming back from the other floor. The
//! cell past the rug is open too, and one walks from the mouth to every other way in. The
//! stone stairs of the dungeons are not rooms' and stay out of this.

use code2quest::assets::Assets;
use code2quest::content::{Content, MapKind};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The rug at the side of a stair's first step, and the one before Grandpa's door.
const SIDE_RUG: &str = "stair_rug_side";
const DOOR_RUG: &str = "stair_rug";
/// The drawing the stairs down had before: a hole seen from the wrong side.
const OLD_DOWN: &str = "stairs_wood_down";

type Cell = (i32, i32);

fn is_stair(tile: &str) -> bool {
    ["stair_up_", "stair_down_", "stair_round_", "stairs_wood_"]
        .iter()
        .any(|s| tile.starts_with(s))
}

fn is_door(tile: &str) -> bool {
    tile.starts_with("door_gramps")
}

fn content(change: impl Fn(&str, &str) -> String) -> Content {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), change(p, t)))
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// Everything wrong at the mouths of the stairs, a line each with its map and cell.
fn wrong(c: &Content, side_rug: &str, door_rug: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for (id, m) in &c.maps {
        if m.def.kind != MapKind::Interior || m.def.generator.is_some() {
            continue;
        }
        // The room as drawn, then with each change of the story on its own.
        let mut rooms: Vec<BTreeMap<Cell, usize>> = vec![BTreeMap::new()];
        rooms.extend(
            m.def
                .patches
                .iter()
                .map(|p| BTreeMap::from([(p.at, c.tile_index[&p.tile])])),
        );
        rooms.extend(m.sets.iter().map(|s| s.iter().copied().collect()));
        let tile = |room: usize, x: i32, y: i32| {
            let changed = rooms[room].get(&(x, y)).copied();
            changed.or_else(|| m.tile_at(x, y))
        };
        let name = |room, (x, y): Cell| tile(room, x, y).map_or("nothing", |t| &c.tile(t).id);
        let open = |room, (x, y): Cell| c.walk_at(|x, y| tile(room, x, y), x, y);
        for y in 0..m.height {
            for x in 0..m.width {
                if (0..rooms.len()).any(|r| name(r, (x, y)) == OLD_DOWN) {
                    out.insert(format!("{id} ({x}, {y}): {OLD_DOWN} is still there"));
                }
            }
        }
        // Where the party comes in, by any door or stair.
        let ways_in: BTreeSet<Cell> = c
            .maps
            .values()
            .flat_map(|o| o.def.warps.iter().chain(&o.def.exit))
            .filter(|w| w.to == *id)
            .map(|w| w.pos)
            .collect();
        for w in &m.def.warps {
            let stair = w.at;
            let names: Vec<&str> = (0..rooms.len()).map(|r| name(r, stair)).collect();
            let (rug, at, past) = if names.iter().any(|t| is_door(t)) {
                (door_rug, (stair.0, stair.1 + 1), (stair.0, stair.1 + 2))
            } else if names.iter().any(|t| is_stair(t)) {
                let side = tile(0, stair.0, stair.1).and_then(|t| c.tile(t).enter_from);
                let Some(side) = side else {
                    out.insert(format!(
                        "{id} {stair:?}: {} is entered from every side: it has no enter_from",
                        names[0]
                    ));
                    continue;
                };
                (side_rug, side.of(stair), side.of(side.of(stair)))
            } else {
                continue;
            };
            let mut say = |at: Cell, what: String| {
                out.insert(format!("{id} {at:?}: {what}"));
            };
            for r in 0..rooms.len() {
                let when = if r == 0 { "" } else { ", as the story goes on" };
                let t = name(r, at);
                if !open(r, at) {
                    say(at, format!("the mouth of a stair is shut by {t}{when}"));
                } else if t != rug {
                    say(at, format!("the mouth of a stair has {t}, not {rug}{when}"));
                }
                if !open(r, past) {
                    let t = name(r, past);
                    say(past, format!("{t} is right by the rug of a stair{when}"));
                }
            }
            // On foot from the mouth, in the room as drawn.
            let mut seen = BTreeSet::from([at]);
            let mut queue = VecDeque::from([at]);
            while let Some((x, y)) = queue.pop_front() {
                for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if open(0, n)
                        && c.joined(|x, y| tile(0, x, y), (x, y), n)
                        && !m.def.warps.iter().any(|w| w.at == n)
                        && seen.insert(n)
                    {
                        queue.push_back(n);
                    }
                }
            }
            for from in ways_in.iter().filter(|p| !seen.contains(p)) {
                say(at, format!("no way to the mouth of a stair from {from:?}"));
            }
            let back = &c.maps[&w.to].def.warps;
            if !back.iter().any(|b| b.to == *id && b.pos == at) {
                say(at, format!("coming back from {} lands elsewhere", w.to));
            }
            for n in m.def.npcs.iter().filter(|n| n.at == at) {
                say(at, format!("{} stands at the mouth of a stair", n.npc));
            }
            for (who, n) in &c.npcs {
                if n.kept_schedule().any(|s| s.map == *id && s.at == at) {
                    say(at, format!("{who} comes to the mouth of a stair"));
                }
            }
            if m.def.chests.iter().any(|h| h.at == at) {
                say(at, "a chest is at the mouth of a stair".into());
            }
        }
    }
    out.into_iter().collect()
}

#[test]
fn every_stair_indoors_has_its_rug_and_a_free_mouth() {
    let wrong = wrong(&content(|_, t| t.to_string()), SIDE_RUG, DOOR_RUG);
    let list = wrong.join("\n");
    assert!(wrong.is_empty(), "{} to mend:\n{list}", wrong.len());
}

/// What is said of the inn's ground floor, whose stair is at (10, 3), with the way down landing
/// at its side and `more` added to the map. Its floor there does for the rug.
fn at_the_inn(rug: &str, more: &str) -> Vec<String> {
    let c = content(|p, t| match p {
        "data/maps/inn.toml" => format!("{t}\n{more}"),
        "data/maps/inn_upstairs.toml" => t.replacen("pos = [10, 4]", "pos = [9, 3]", 1),
        _ => t.to_string(),
    });
    let at = c.maps["inn"].tile_at(9, 3).expect("the mouth");
    let rug = if rug.is_empty() { &c.tile(at).id } else { rug };
    wrong(&c, rug, DOOR_RUG)
        .into_iter()
        .filter(|l| l.starts_with("inn ("))
        .collect()
}

#[test]
fn what_is_wrong_at_a_stair_is_told_with_its_map_and_cell() {
    assert_eq!(at_the_inn("", ""), [""; 0]);
    let said = at_the_inn("another", "");
    assert!(
        said.len() == 1 && said[0].starts_with("inn (9, 3): the mouth of a stair has "),
        "{said:?}"
    );
    let patch = |at: &str| {
        format!("[[patches]]\nat = {at}\ntile = \"barrel\"\nwhen = [\"flag:met_hal\"]\n")
    };
    assert_eq!(
        at_the_inn("", &patch("[9, 3]")),
        ["inn (9, 3): the mouth of a stair is shut by barrel, as the story goes on"]
    );
    assert_eq!(
        at_the_inn("", &patch("[8, 3]")),
        ["inn (8, 3): barrel is right by the rug of a stair, as the story goes on"]
    );
    assert_eq!(
        at_the_inn("", "[[npcs]]\nnpc = \"skrimpa\"\nat = [9, 3]\n"),
        ["inn (9, 3): skrimpa stands at the mouth of a stair"]
    );
}
