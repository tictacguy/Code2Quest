//! Every map can be walked from wherever the party arrives on it. From each arrival (the start of
//! a new game, a warp or a map's edge leading here, stairs, a scripted warp, the inn's waking
//! spot) the party reaches every warp and every door, every chest, sign, lever and plate, and
//! everyone it can talk to.
//!
//! Only the ground decides where the party can walk: `Content::walk_at`, the game's own rule,
//! roofs and escarpments with it. No npc, chest or hour comes into it. The map is the one a new
//! game finds: patches that hang on a flag or an hour are as they are at the start, and what an
//! hour or a flag changes later is listed below, each with its reason.
//!
//! What counts as reached is what the game lets the party do. A warp or a plate is stepped on:
//! the party must stand on it. Anything else is used from the cell in front of it: a chest, a
//! sign, a lever, a door that does not open by walking in. Someone to talk to may also stand
//! across a shop counter.
//!
//! An arrival on ground the party cannot walk is a finding of its own. When it is excused (a
//! scene that lands the party on a jetty walked only at one hour of the story), the walk does
//! not start from it either: what it would leave out of reach is that hour's business, not the
//! map's.

use code2quest::assets::Assets;
use code2quest::content::script::{Action, parse_action};
use code2quest::content::{Content, Node};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Things that are out of reach on purpose, each with its reason: (map, thing, cell, why).
/// One that no longer excuses anything fails the test, so whoever fixes a map removes it.
type Excused = [(&'static str, &'static str, (i32, i32), &'static str)];

const EXCUSED: &Excused = &[
    (
        "archive_gate",
        "warp to archive_1",
        (8, 2),
        "the black door stays sealed until the Archive is opened (flag archive_open)",
    ),
    (
        "lighthouse_upstairs",
        "warp to lighthouse_attic",
        (5, 2),
        "Grandpa's door is shut until it is found broken open, the morning after (flag massacre)",
    ),
    (
        "warren",
        "npc ilka",
        (4, 4),
        "Ilka is locked in her cell until she is freed; the party speaks to her through the \
         sealed door, from the trigger at (4, 7)",
    ),
];

/// How the party gets the use of a thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Use {
    /// It stands on it: a warp, a plate.
    Step,
    /// It faces it from a cell beside it: a chest, a sign, a lever.
    Face,
    /// It faces it, or faces a counter with it on the other side.
    Talk,
}

/// Something the party must be able to get to.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Target {
    thing: String,
    at: (i32, i32),
}

/// Where the party can arrive on a map, and what brings it there.
#[derive(Clone, Debug)]
struct Arrival {
    at: (i32, i32),
    by: String,
}

/// Something out of reach.
#[derive(Debug)]
struct Found {
    map: String,
    thing: String,
    at: (i32, i32),
    what: String,
}

fn load_with(extra: &[(&str, &str)]) -> Content {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain(extra.iter().map(|(p, t)| (p.to_string(), t.to_string())))
        .collect::<Vec<(String, String)>>();
    let assets = Assets::from_files(files);
    let art = Art::load(&assets).expect("art loads");
    Content::load(&assets, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// Every action string in dialogue, scenes and quest rewards.
fn all_actions(c: &Content) -> Vec<String> {
    let mut out = Vec::new();
    let mut nodes = |n: &Node| {
        out.extend(n.actions.iter().cloned());
        for ch in &n.choices {
            out.extend(ch.actions.iter().cloned());
        }
    };
    for npc in c.npcs.values() {
        npc.nodes.values().for_each(&mut nodes);
    }
    for s in c.scenes.values() {
        s.nodes.values().for_each(&mut nodes);
    }
    for q in c.quests.values() {
        out.extend(q.reward.actions.iter().cloned());
    }
    out
}

/// Where the party can arrive on each map.
fn arrivals(c: &Content) -> BTreeMap<String, Vec<Arrival>> {
    let mut out: BTreeMap<String, Vec<Arrival>> = BTreeMap::new();
    let mut add = |map: &str, at: (i32, i32), by: String| {
        out.entry(map.to_string())
            .or_default()
            .push(Arrival { at, by });
    };
    add(&c.start.map, c.start.pos, "the start of a new game".into());
    for (id, m) in &c.maps {
        let d = &m.def;
        for w in &d.warps {
            add(&w.to, w.pos, format!("the warp at {:?} on {id}", w.at));
        }
        if let Some(e) = &d.exit {
            add(&e.to, e.pos, format!("the edge of {id}"));
        }
        if let Some(g) = &d.generator {
            add(&g.up.to, g.up.pos, format!("the stairs up from {id}"));
            add(&g.down.to, g.down.pos, format!("the stairs down from {id}"));
        }
        if let Some(r) = &d.inn_return {
            let (map, x, y) = r.place(id);
            add(
                &map,
                (x, y),
                format!("waking after a defeat, from the inn on {id}"),
            );
        }
    }
    for a in all_actions(c) {
        if let Ok(Action::Warp(m, x, y) | Action::Respawn(m, x, y)) = parse_action(&a) {
            add(&m, (x, y), format!("the action `{a}`"));
        }
    }
    out
}

/// Everything on map `id` the party must get to, and how it gets the use of it.
fn targets(c: &Content, id: &str, field: &Field) -> BTreeMap<Target, Use> {
    let d = &c.map(id).def;
    let mut out = BTreeMap::new();
    let mut add = |thing: String, at: (i32, i32), how: Use| {
        out.entry(Target { thing, at }).or_insert(how);
    };
    for w in &d.warps {
        add(format!("warp to {}", w.to), w.at, Use::Step);
    }
    for ch in &d.chests {
        add(format!("chest {}", ch.id), ch.at, Use::Face);
    }
    for s in &d.signs {
        add("sign".into(), s.at, Use::Face);
    }
    for l in &d.levers {
        add(format!("lever {}", l.flag), l.at, Use::Face);
    }
    for y in 0..field.height {
        for x in 0..field.width {
            let Some(t) = field.tile(x, y) else { continue };
            let t = c.tile(t);
            let tid = t.id.as_str();
            // A plate or an open door is walked onto; a shut one is used from in front.
            let how = if tid.contains("plate") || tid.contains("door") {
                if t.walk { Use::Step } else { Use::Face }
            } else if tid.contains("chest")
                || tid.starts_with("sign_")
                || tid.contains("signpost")
                || tid.starts_with("lever")
            {
                Use::Face
            } else {
                continue;
            };
            add(tid.to_string(), (x, y), how);
        }
    }
    let talks = |npc: &str| c.npcs.get(npc).is_some_and(|n| !n.talk.is_empty());
    for p in &d.npcs {
        if talks(&p.npc) {
            add(format!("npc {}", p.npc), p.at, Use::Talk);
        }
    }
    for (npc, n) in &c.npcs {
        if !talks(npc) {
            continue;
        }
        for s in n.schedule.iter().filter(|s| s.map == id) {
            add(format!("npc {npc} ({})", s.time), s.at, Use::Talk);
        }
    }
    out
}

/// The cells reachable on foot from `from`. The party may arrive on a cell it could not walk
/// onto (that is reported on its own): it stands there and steps off to open ground.
fn reach(c: &Content, field: &Field, from: (i32, i32)) -> BTreeSet<(i32, i32)> {
    let open = |x: i32, y: i32| c.walk_at(|x, y| field.tile(x, y), x, y);
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (x + dx, y + dy);
            if open(n.0, n.1) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

/// Whether the party, able to stand on the cells `seen`, gets the use of a thing at `at`.
fn within_reach(
    c: &Content,
    field: &Field,
    seen: &BTreeSet<(i32, i32)>,
    at: (i32, i32),
    how: Use,
) -> bool {
    let (x, y) = at;
    let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    match how {
        Use::Step => seen.contains(&at),
        Use::Face => sides
            .iter()
            .any(|(dx, dy)| seen.contains(&(x + dx, y + dy))),
        Use::Talk => sides.iter().any(|&(dx, dy)| {
            let counter = field
                .tile(x + dx, y + dy)
                .is_some_and(|t| c.tile(t).counter);
            seen.contains(&(x + dx, y + dy))
                || (counter && seen.contains(&(x + 2 * dx, y + 2 * dy)))
        }),
    }
}

/// Everything out of reach on the drawn maps of `c`. An arrival on ground the party cannot walk
/// that `excused` lists is reported, so its exception stays in use, but no walk starts there.
fn out_of_reach(c: &Content, excused: &Excused) -> Vec<Found> {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let g = GameState::new(1, hero, c);
    let arrivals = arrivals(c);
    let mut found = Vec::new();
    for (id, m) in &c.maps {
        if m.def.generator.is_some() {
            continue;
        }
        let field = Field::enter(id, &g, c);
        let Some(ins) = arrivals.get(id) else {
            found.push(Found {
                map: id.clone(),
                thing: "the map".into(),
                at: (0, 0),
                what: "nothing leads here".into(),
            });
            continue;
        };
        // One walk per arrival cell, whatever brings the party there.
        let mut by_cell: BTreeMap<(i32, i32), Vec<&str>> = BTreeMap::new();
        for a in ins {
            by_cell.entry(a.at).or_default().push(&a.by);
        }
        let targets = targets(c, id, &field);
        let mut cut_off: BTreeMap<&Target, Vec<String>> = BTreeMap::new();
        for (&at, by) in &by_cell {
            if field.tile(at.0, at.1).is_none() {
                found.push(Found {
                    map: id.clone(),
                    thing: format!("arrival by {}", by[0]),
                    at,
                    what: "it lies off the map".into(),
                });
                continue;
            }
            if !c.walk_at(|x, y| field.tile(x, y), at.0, at.1) {
                let thing = format!("arrival by {}", by[0]);
                let skip = excused
                    .iter()
                    .any(|&(map, t, cell, _)| map == id && t == thing && cell == at);
                found.push(Found {
                    map: id.clone(),
                    thing,
                    at,
                    what: format!(
                        "the party arrives on ground it cannot walk ({})",
                        c.tile(field.tile(at.0, at.1).unwrap()).id
                    ),
                });
                if skip {
                    continue;
                }
            }
            let seen = reach(c, &field, at);
            for (t, &how) in &targets {
                if !within_reach(c, &field, &seen, t.at, how) {
                    cut_off
                        .entry(t)
                        .or_default()
                        .push(format!("{:?} ({})", at, by.join(", ")));
                }
            }
        }
        for (t, from) in cut_off {
            found.push(Found {
                map: id.clone(),
                thing: t.thing.clone(),
                at: t.at,
                what: format!("out of reach from {}", from.join("; ")),
            });
        }
    }
    found
}

/// The findings that the list does not excuse, and the excuses with nothing left to excuse.
fn unexcused(found: Vec<Found>, excused: &Excused) -> (Vec<Found>, Vec<String>) {
    let mut used = BTreeSet::new();
    let wrong = found
        .into_iter()
        .filter(|f| {
            match excused
                .iter()
                .position(|&(map, thing, at, _)| map == f.map && thing == f.thing && at == f.at)
            {
                Some(i) => {
                    used.insert(i);
                    false
                }
                None => true,
            }
        })
        .collect();
    let stale = excused
        .iter()
        .enumerate()
        .filter(|(i, _)| !used.contains(i))
        .map(|(_, (map, thing, at, why))| format!("{map}: {thing} at {at:?} ({why})"))
        .collect();
    (wrong, stale)
}

#[test]
fn from_every_arrival_the_party_reaches_every_door_warp_chest_sign_lever_plate_and_npc() {
    let c = load_with(&[]);
    let drawn = c
        .maps
        .values()
        .filter(|m| m.def.generator.is_none())
        .count();
    assert!(
        drawn >= 20,
        "only {drawn} drawn maps: the check would prove little"
    );
    let (wrong, stale) = unexcused(out_of_reach(&c, EXCUSED), EXCUSED);
    let list = wrong
        .iter()
        .map(|f| format!("{}: {} at {:?}: {}", f.map, f.thing, f.at, f.what))
        .collect::<Vec<_>>();
    assert!(
        list.is_empty(),
        "{} out of reach:\n{}",
        list.len(),
        list.join("\n")
    );
    assert!(
        stale.is_empty(),
        "exceptions with nothing left to excuse:\n{}",
        stale.join("\n")
    );
}

/// Two copies of one small map that the party enters by a warp on its west side: in one the
/// way to the east room is open, in the other a wall shuts it. The check must find the chest,
/// the sign and the npc in the shut room, and nothing in the open one.
#[test]
fn a_shut_passage_is_found() {
    let map = |id: &str, door: char| {
        format!(
            r##"
id = "{id}"
name = "Test"
kind = "interior"
region = "Test"
grid = '''
#########
#...#...#
....{door}...#
#...#...#
#########
'''

[legend]
"#" = "wall_wood"
"." = "floor_wood"

[[warps]]
at = [0, 2]
to = "{id}"
pos = [1, 2]

[[chests]]
id = "{id}_chest"
at = [7, 1]
gold = 1

[[signs]]
at = [7, 3]
text = ["East room."]

[[npcs]]
npc = "hal"
at = [6, 2]
"##
        )
    };
    let open = map("reach_open", '.');
    let shut = map("reach_shut", '#');
    let c = load_with(&[
        ("data/maps/reach_open.toml", &open),
        ("data/maps/reach_shut.toml", &shut),
    ]);
    let found = out_of_reach(&c, &[]);
    let on = |id: &str| {
        found
            .iter()
            .filter(|f| f.map == id)
            .map(|f| f.thing.clone())
            .collect::<BTreeSet<_>>()
    };
    assert!(on("reach_open").is_empty(), "open: {:?}", on("reach_open"));
    assert_eq!(
        on("reach_shut"),
        BTreeSet::from([
            "chest reach_shut_chest".to_string(),
            "sign".to_string(),
            "npc hal".to_string(),
        ]),
    );
}

/// A map whose two warps land on the floor beside them, and a scene that puts the party on a
/// cell of water shut off by walls. Unexcused, the
/// landing on water is found, and from it neither warp can be reached. Excused, it is still
/// found (so its exception is used) and nothing else is: no walk starts on the water.
#[test]
fn an_excused_arrival_on_water_starts_no_walk() {
    let wet = r##"
id = "reach_wet"
name = "Test"
kind = "interior"
region = "Test"
grid = '''
#######
#...#~#
#######
'''

[legend]
"#" = "wall_wood"
"." = "floor_wood"
"~" = "water"

[[warps]]
at = [1, 1]
to = "reach_wet"
pos = [2, 1]

[[warps]]
at = [3, 1]
to = "reach_wet"
pos = [2, 1]
"##;
    // The game will not have a warp land on water, but a scene may put the party anywhere.
    let dive = r#"
[[scene]]
id = "reach_wet_dive"
start = "a"

[scene.nodes.a]
say = [["Into the water."]]
do = ["warp:reach_wet:5:1"]
"#;
    let c = load_with(&[
        ("data/maps/reach_wet.toml", wet),
        ("data/scenes/reach_wet.toml", dive),
    ]);
    let landing = "arrival by the action `warp:reach_wet:5:1`";
    let on = |found: Vec<Found>| {
        found
            .into_iter()
            .filter(|f| f.map == "reach_wet")
            .map(|f| (f.thing, f.at))
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        on(out_of_reach(&c, &[])),
        BTreeSet::from([
            (landing.to_string(), (5, 1)),
            ("warp to reach_wet".to_string(), (1, 1)),
            ("warp to reach_wet".to_string(), (3, 1)),
        ]),
    );
    let excused: &Excused = &[("reach_wet", landing, (5, 1), "a test")];
    let (wrong, stale) = unexcused(out_of_reach(&c, excused), excused);
    assert!(on(wrong).is_empty());
    assert!(stale.is_empty(), "{stale:?}");
}
