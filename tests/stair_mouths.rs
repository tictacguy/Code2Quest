//! In front of every stair indoors lies the rug, and never a piece of furniture. A wooden stair
//! that leads somewhere is taken from the side of its first step (`enter_from` on the tile), and
//! the rug there is exactly as wide as that step: where the step is taller than a cell the rug
//! covers two, and each of them leads onto the stair. The door to Grandpa's room in the
//! lighthouse has its rug below, as wide as the door. The cells under the rug are open ground,
//! whatever the story has changed in the room, and nobody and nothing stands there; the party
//! lands on one of them coming back from the other floor, or just past it where a scene waits on
//! the rug. The cell past the rug is open too (the lower one, where it covers two: furniture may
//! stand along the wall), and one walks from the rug to every other way in. The stone stairs of the dungeons are not
//! rooms' and stay out of this.

use code2quest::assets::Assets;
use code2quest::content::{Content, MapKind, Warp};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How the tiles of the rug are called.
const RUG: &str = "stair_rug";
/// The first and last rows of pixels of the side each stair is taken from, from the top of its
/// lower cell (above it they are negative). Going down it is the first step; going up it is the
/// whole near side of the flight, from its foot to the top of the first step, railing and all, as
/// far up as the floor goes: the wall begins there. The drawings do not tell it from the steps
/// behind, so these are measured by eye.
const STEPS: [(&str, i32, i32); 3] = [
    ("stair_up_", -16, 14),
    ("stair_round_", 0, 14),
    ("stair_down_", -10, 12),
];
/// The first and last columns of pixels of Grandpa's door with its frame, from the left of its
/// cell.
const DOOR: (i32, i32) = (1, 14);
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

fn content(change: impl Fn(&str, &str) -> String) -> (Content, Art) {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), change(p, t)))
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    (c, art)
}

/// The first and last rows (or columns) of pixels drawn by a tile, from the top left of its cell.
fn drawn(c: &Content, art: &Art, t: usize, rows: bool) -> Option<(i32, i32)> {
    let sp = art.sprite(&c.tile(t).sprite)?;
    // A sprite taller than its cell stands on the cell's bottom edge.
    let up = sp.height as i32 - 16;
    let at = (0..sp.height)
        .flat_map(|y| (0..sp.width).map(move |x| (x, y)))
        .filter(|&(x, y)| sp.pixel(&sp.frames[0], x, y).is_some())
        .map(|(x, y)| if rows { y as i32 - up } else { x as i32 });
    let (min, max) = (at.clone().min()?, at.max()?);
    Some((min, max))
}

/// Everything wrong at the mouths of the stairs, a line each with its map and cell.
fn wrong((c, art): &(Content, Art), rug: &str) -> Vec<String> {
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
        // Every cell a rug has to lie on, for the ones that lie elsewhere.
        let mut mouths = BTreeSet::new();
        // The cells a stair is taken by, with where each leads: one that stands there for show
        // (the flight in Aldren's hall) leads nowhere, and has its rug all the same.
        let mut stairs: BTreeMap<Cell, Option<&Warp>> = BTreeMap::new();
        for at in (0..m.height).flat_map(|y| (0..m.width).map(move |x| (x, y))) {
            let t = tile(0, at.0, at.1).map(|t| c.tile(t));
            if t.is_some_and(|t| is_stair(&t.id) && t.enter_from.is_some()) {
                stairs.insert(at, None);
            }
        }
        stairs.extend(m.def.warps.iter().map(|w| (w.at, Some(w))));
        for (&stair, &w) in &stairs {
            let names: Vec<&str> = (0..rooms.len()).map(|r| name(r, stair)).collect();
            let door = names.iter().any(|t| is_door(t));
            let (at, past) = if door {
                ((stair.0, stair.1 + 1), (stair.0, stair.1 + 2))
            } else if names.iter().any(|t| is_stair(t)) {
                let side = tile(0, stair.0, stair.1).and_then(|t| c.tile(t).enter_from);
                let Some(side) = side else {
                    out.insert(format!(
                        "{id} {stair:?}: {} is entered from every side: it has no enter_from",
                        names[0]
                    ));
                    continue;
                };
                (side.of(stair), side.of(side.of(stair)))
            } else {
                continue;
            };
            mouths.insert(at);
            let mut say = |at: Cell, what: String| {
                out.insert(format!("{id} {at:?}: {what}"));
            };
            // The other cell of a step two cells tall, which leads to the same place.
            let leads = |w: Option<&Warp>| w.map(|w| (w.to.clone(), w.pos));
            let other = |dy: i32| {
                let next = (stair.0, stair.1 + dy);
                let twin = stairs
                    .get(&next)
                    .filter(|_| !door && is_stair(name(0, next)))?;
                if leads(*twin) != leads(w) {
                    say(
                        stair,
                        format!("leads elsewhere than {next:?}, the same step"),
                    );
                }
                Some(next)
            };
            let [above, below] = [-1, 1].map(other);
            for r in 0..rooms.len() {
                let when = if r == 0 { "" } else { ", as the story goes on" };
                let t = name(r, at);
                if !open(r, at) {
                    say(at, format!("the mouth of a stair is shut by {t}{when}"));
                } else if !t.starts_with(rug) {
                    say(at, format!("the mouth of a stair has {t}, not a rug{when}"));
                }
                if below.is_none() && !open(r, past) {
                    let t = name(r, past);
                    say(past, format!("{t} is right by the rug of a stair{when}"));
                }
            }
            // The rug against the step, once for the two cells.
            let side = |at: Cell, rows| {
                let t = tile(0, at.0, at.1).filter(|t| c.tile(*t).id.starts_with(rug))?;
                drawn(c, art, t, rows)
            };
            let (step, laid) = if door {
                (Some(DOOR), side(at, false))
            } else {
                let step = STEPS.iter().find(|(s, ..)| names[0].starts_with(s));
                let step = step.map(|s| (s.1, s.2));
                let low = side(at, true);
                let high = above
                    .and_then(|_| side((at.0, at.1 - 1), true))
                    .map(|(a, b)| (a - 16, b - 16));
                // Two pieces with a gap between them are not one rug.
                let whole = match (high, low) {
                    (Some((a, b)), Some((c, d))) if b + 1 == c => Some((a, d)),
                    (Some(_), _) => None,
                    (None, low) => low,
                };
                (step, whole)
            };
            if below.is_none() && step != laid && side(at, true).is_some() {
                say(at, format!("the rug goes {laid:?}, the step {step:?}"));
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
            let Some(w) = w else { continue };
            let back = &c.maps[&w.to].def.warps;
            let twins = [
                above.map(|_| (at.0, at.1 - 1)),
                below.map(|_| (at.0, at.1 + 1)),
            ];
            let waits = m.def.triggers.iter().any(|t| t.at.contains(&at));
            let low = below.map_or(past, |_| (past.0, past.1 + 1));
            let lands = |p: Cell| p == at || twins.contains(&Some(p)) || (waits && p == low);
            if !back.iter().any(|b| b.to == *id && lands(b.pos)) {
                say(at, format!("coming back from {} lands elsewhere", w.to));
            }
        }
        for y in 0..m.height {
            for x in (0..m.width).filter(|x| !mouths.contains(&(*x, y))) {
                if name(0, (x, y)).starts_with(rug) {
                    out.insert(format!("{id} ({x}, {y}): a rug that leads onto no stair"));
                }
            }
        }
    }
    out.into_iter().collect()
}

#[test]
fn every_stair_indoors_has_its_rug_and_a_free_mouth() {
    let wrong = wrong(&content(|_, t| t.to_string()), RUG);
    let list = wrong.join("\n");
    assert!(wrong.is_empty(), "{} to mend:\n{list}", wrong.len());
}

/// What is said of the inn's ground floor with `more` added to the map, when the rug's tiles are
/// called `rug`.
fn at_the_inn(rug: &str, more: &str) -> Vec<String> {
    let c = content(|p, t| match p {
        "data/maps/inn.toml" => format!("{t}\n{more}"),
        _ => t.to_string(),
    });
    wrong(&c, rug)
        .into_iter()
        .filter(|l| l.starts_with("inn ("))
        .collect()
}

#[test]
fn what_is_wrong_at_a_stair_is_told_with_its_map_and_cell() {
    assert_eq!(at_the_inn(RUG, ""), [""; 0]);
    let another =
        |y, half| format!("inn (9, {y}): the mouth of a stair has stair_rug_up_{half}, not a rug");
    assert_eq!(
        at_the_inn("another", ""),
        [another(2, "n"), another(3, "s")]
    );
    let patch = |at: &str| {
        format!("[[patches]]\nat = {at}\ntile = \"barrel\"\nwhen = [\"flag:met_hal\"]\n")
    };
    assert_eq!(
        at_the_inn(RUG, &patch("[9, 3]")),
        ["inn (9, 3): the mouth of a stair is shut by barrel, as the story goes on"]
    );
    assert_eq!(
        at_the_inn(RUG, &patch("[8, 3]")),
        ["inn (8, 3): barrel is right by the rug of a stair, as the story goes on"]
    );
    assert_eq!(
        at_the_inn(RUG, "[[npcs]]\nnpc = \"skrimpa\"\nat = [9, 3]\n"),
        ["inn (9, 3): skrimpa stands at the mouth of a stair"]
    );
}
