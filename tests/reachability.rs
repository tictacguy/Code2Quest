//! Every map can be walked from wherever the party arrives on it. From each arrival (the start of
//! a new game, a warp or a map's edge leading here, stairs, a scripted warp, the inn's waking
//! spot) the party reaches every warp and every door, every chest, sign, lever and plate, and
//! everyone it can talk to.
//!
//! Only the ground decides where the party can walk: `Content::walk_at`, the game's own rule,
//! roofs and escarpments with it. No npc, chest or hour comes into it. The map is the one a new
//! game finds. A patch that hangs on a flag (`flag:X` in its `when`) opens its cells in a second
//! walk with that flag set: a thing reached only then is fine, as long as something in the data
//! sets the flag (a scene, a dialogue, a reward, a battle, a lever, a trigger, a secret found).
//! A thing with conditions of its own is tried with the flags it asks for set as well.
//! A flag nothing sets is reported. Patches on an hour stay as at the start, and what an hour
//! changes later is listed below, each with its reason.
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
use code2quest::field::{Field, Step, found_flag};
use code2quest::game::{Character, Dir, GameState};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Things that are out of reach on purpose, each with its reason: (map, thing, cell, why).
/// One that no longer excuses anything fails the test, so whoever fixes a map removes it.
type Excused = [(&'static str, &'static str, (i32, i32), &'static str)];

const EXCUSED: &Excused = &[
    (
        "chapel",
        "the map",
        (0, 0),
        "the spring keeps its map, but its building is Aldren's house now and no way leads in",
    ),
    (
        "warren",
        "npc ilka",
        (6, 15),
        "Ilka is locked in her cell until she is freed; the party speaks to her through the \
         sealed door at (6, 13), from the trigger at (6, 12). The door opens with ilka_freed, \
         and by then she has left",
    ),
    (
        "reedholm",
        "arrival by the action `warp:reedholm:55:18`",
        (55, 18),
        "the altar's flood and the swim back from the shrine's ledge land on the old quay, \
         above water only at the King's Still, the only time anyone reaches the shrine",
    ),
    (
        "vale",
        "arrival by the action `warp:vale:180:96`",
        (180, 96),
        "Mira turns the hero back on the bridge of the Drownway, where the trigger waits for \
         keeper_down: by then the water that covers it has gone down",
    ),
    (
        "vale",
        "warp to archive_gate",
        (72, 26),
        "the Sunken Archive is shut: its entrance waits for archive_reopened, which nothing sets \
         yet, and the bridge on the way there is under water until the chapter is over",
    ),
    (
        "coast",
        "warp to grotto",
        (7, 9),
        "the mouth of the grotto lies under the sea but for the Ebb, and opens only to a party \
         that knows of it and has Mira: the_grotto_is_reached_at_the_ebb_and_only_then walks it",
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

/// Every flag something in the data sets: an action (`set:`, a battle won), a lever, a
/// trigger that has played, a secret found.
fn flags_set(c: &Content) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for a in all_actions(c) {
        match parse_action(&a) {
            Ok(Action::Set(f) | Action::SetFor(f, _)) => {
                out.insert(f);
            }
            Ok(Action::Battle {
                win_flag: Some(f), ..
            }) => {
                out.insert(f);
            }
            _ => {}
        }
    }
    for (id, m) in &c.maps {
        out.extend(m.def.levers.iter().map(|l| l.flag.clone()));
        out.extend(
            m.def
                .triggers
                .iter()
                .map(|t| format!("trigger:{id}:{}", t.id)),
        );
        out.extend(m.def.secrets.iter().map(|s| found_flag(id, &s.id)));
    }
    out
}

/// The flags the patches of map `id` hang on: set, or not set yet (a flood that goes down).
fn gates(c: &Content, id: &str) -> BTreeSet<String> {
    let d = &c.map(id).def;
    d.patches
        .iter()
        .map(|p| &p.when)
        .chain(d.patch_sets.iter().map(|p| &p.when))
        .flatten()
        .filter_map(|w| w.strip_prefix('!').unwrap_or(w).strip_prefix("flag:"))
        .map(str::to_string)
        .collect()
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
    // The travelling merchants: a tent leads into the camp of its biome, and any edge of the
    // camp back out, to the cell below the tent. A tent can stand on any of the spots.
    if let Some(n) = &c.nomads {
        for camp in &n.camp {
            add(
                &camp.map,
                camp.entry,
                format!("a {} tent on {}", camp.biome, n.map),
            );
        }
        for s in n.all_spots() {
            add(
                &n.map,
                (s.at.0, s.at.1 + 1),
                format!(
                    "the edge of the {} camp, below the tent at {:?}",
                    s.biome, s.at
                ),
            );
        }
    }
    out
}

/// Everything on map `id` the party must get to, how it gets the use of it, and the conditions
/// it is there under (a warp's, a placed npc's): with a flag set, the thing only counts as
/// reached if it is still there.
fn targets(c: &Content, id: &str, field: &Field) -> BTreeMap<Target, (Use, Vec<String>)> {
    let d = &c.map(id).def;
    let mut out = BTreeMap::new();
    let mut put = |thing: String, at: (i32, i32), how: Use, when: &[String]| {
        out.entry(Target { thing, at })
            .or_insert((how, when.to_vec()));
    };
    for w in &d.warps {
        put(format!("warp to {}", w.to), w.at, Use::Step, &w.when);
    }
    for ch in &d.chests {
        put(format!("chest {}", ch.id), ch.at, Use::Face, &[]);
    }
    for s in &d.signs {
        put("sign".into(), s.at, Use::Face, &[]);
    }
    for l in &d.levers {
        put(format!("lever {}", l.flag), l.at, Use::Face, &[]);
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
            put(tid.to_string(), (x, y), how, &[]);
        }
    }
    let talks = |npc: &str| c.npcs.get(npc).is_some_and(|n| !n.talk.is_empty());
    for p in &d.npcs {
        if talks(&p.npc) {
            put(format!("npc {}", p.npc), p.at, Use::Talk, &p.when);
        }
    }
    // A parked NPC's schedule is never read.
    for (npc, n) in c.npcs.iter().filter(|(_, n)| !n.parked) {
        if !talks(npc) {
            continue;
        }
        for s in n.schedule.iter().filter(|s| s.map == id) {
            put(format!("npc {npc} ({})", s.time), s.at, Use::Talk, &[]);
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
            if open(n.0, n.1) && field.joined(c, (x, y), n) && seen.insert(n) {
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
    let set = flags_set(c);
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
        let mut starts = Vec::new();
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
            starts.push(at);
            let seen = reach(c, &field, at);
            for (t, (how, _)) in &targets {
                if !within_reach(c, &field, &seen, t.at, *how) {
                    cut_off
                        .entry(t)
                        .or_default()
                        .push(format!("{:?} ({})", at, by.join(", ")));
                }
            }
        }
        // Walk again with each flag a patch hangs on, then with all those the data sets at
        // once: what that opens is reached by then, from every arrival, if it is still there.
        let gates = gates(c, id);
        let mut steps: Vec<BTreeSet<String>> =
            gates.iter().map(|f| BTreeSet::from([f.clone()])).collect();
        steps.push(gates.intersection(&set).cloned().collect());
        let mut opened: BTreeMap<&Target, Vec<BTreeSet<String>>> = BTreeMap::new();
        for flags in steps {
            let mut gx = g.clone();
            gx.flags.extend(flags.iter().cloned());
            let fx = Field::enter(id, &gx, c);
            let walks: Vec<_> = starts.iter().map(|&at| reach(c, &fx, at)).collect();
            for t in cut_off.keys() {
                let (how, when) = &targets[*t];
                // A thing that needs other flags of the story too (a door broken open one
                // night, shut to the party until the morning) is tried with those as well.
                let more: Vec<String> = when
                    .iter()
                    .filter_map(|w| w.strip_prefix("flag:"))
                    .filter(|f| !flags.contains(*f) && set.contains(*f))
                    .map(str::to_string)
                    .collect();
                if !more.is_empty() {
                    let mut gt = gx.clone();
                    gt.flags.extend(more);
                    let ft = Field::enter(id, &gt, c);
                    if gt.check_all(when, c)
                        && starts
                            .iter()
                            .all(|&at| within_reach(c, &ft, &reach(c, &ft, at), t.at, *how))
                    {
                        opened.entry(t).or_default().push(flags.clone());
                    }
                } else if gx.check_all(when, c)
                    && walks
                        .iter()
                        .all(|seen| within_reach(c, &fx, seen, t.at, *how))
                {
                    opened.entry(t).or_default().push(flags.clone());
                }
            }
        }
        for (t, from) in cut_off {
            let flags = opened.get(t).cloned().unwrap_or_default();
            if flags.iter().any(|f| f.is_subset(&set)) {
                continue;
            }
            let flags: Vec<String> = flags.into_iter().flatten().collect();
            let what = if flags.is_empty() {
                format!("out of reach from {}", from.join("; "))
            } else {
                format!(
                    "within reach only with flag {}, which nothing in the data sets",
                    flags.join(" or ")
                )
            };
            found.push(Found {
                map: id.clone(),
                thing: t.thing.clone(),
                at: t.at,
                what,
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

/// A new game with these flags set.
fn with_flags(c: &Content, flags: &[&str]) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.flags.extend(flags.iter().map(|f| f.to_string()));
    g
}

/// The arrivals on `to` that the party `g` gets by walking map `id` from `from`: every step onto
/// a warp from a cell it reaches, by the game's own rule.
fn ways(c: &Content, g: &GameState, id: &str, from: (i32, i32), to: &str) -> BTreeSet<(i32, i32)> {
    let field = Field::enter(id, g, c);
    let seen = reach(c, &field, from);
    let mut out = BTreeSet::new();
    for w in &c.map(id).def.warps {
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let (dx, dy) = dir.delta();
            let mut g = g.clone();
            (g.x, g.y) = (w.at.0 - dx, w.at.1 - dy);
            if !seen.contains(&(g.x, g.y)) {
                continue;
            }
            if let Step::Warp(map, x, y) = field.step(&g, dir, c)
                && map == to
            {
                out.insert((x, y));
            }
        }
    }
    out
}

/// Thornwick's side of the Vale is an island until the Keeper is down: from the town's gate the
/// party gets to the coast, the tower, the shrine, the warren and the hollow wood, not to Reedholm
/// or the archive. Then the Drownway rises, and it is the only way across: nobody gets to
/// Reedholm around the cell where Mira turns the hero back.
#[test]
fn thornwick_is_cut_off_until_the_keeper_is_down() {
    let c = load_with(&[]);
    let gate = (66, 77);
    let bridge = (181, 96);
    // Doors by the cell they stand on: whether one opens is another matter.
    let door = |to: &str| {
        let warps = &c.map("vale").def.warps;
        let w = warps.iter().find(|w| w.to == to);
        w.unwrap_or_else(|| panic!("no way to {to}")).at
    };
    let near = [
        ("the coast", door("coast"), Use::Step),
        ("the warren", door("warren"), Use::Step),
        ("the hollow wood", door("rootmother_hollow"), Use::Step),
        ("the tower", (151, 109), Use::Face),
        ("the shrine", (73, 118), Use::Face),
    ];
    let (reedholm, archive) = (door("reedholm"), door("archive_gate"));

    let before = with_flags(&c, &["night_passed"]);
    let after = with_flags(&c, &["night_passed", "keeper_down"]);
    for (g, down) in [(&before, false), (&after, true)] {
        let field = Field::enter("vale", g, &c);
        let seen = reach(&c, &field, gate);
        for (what, at, how) in near {
            assert!(
                within_reach(&c, &field, &seen, at, how),
                "{what} is out of reach from Thornwick"
            );
        }
        for y in 51..=56 {
            assert!(!seen.contains(&(67, y)), "the north bridge is open at {y}");
        }
        assert_eq!(
            seen.contains(&reedholm),
            down,
            "Reedholm, Keeper down: {down}"
        );
        assert!(down || !seen.contains(&archive), "the archive is open");
    }

    let field = Field::enter("vale", &after, &c);
    let open = |x: i32, y: i32| (x, y) != bridge && c.walk_at(|x, y| field.tile(x, y), x, y);
    let mut seen = BTreeSet::from([gate]);
    let mut queue = VecDeque::from([gate]);
    while let Some((x, y)) = queue.pop_front() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if open(n.0, n.1) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    assert!(
        !seen.contains(&reedholm),
        "Reedholm is reached around {bridge:?}, where Mira turns the hero back"
    );
}

/// At the Ebb the party walks from where the boat lands to the circle in the hall under the
/// grotto, and all the way back. At any other time the sea shuts the grotto's mouth, and at the
/// Ebb it stays shut to a party that does not know of it.
#[test]
fn the_grotto_is_reached_at_the_ebb_and_only_then() {
    let c = load_with(&[]);
    let landing = (15, 33);
    let circle = (7, 7);
    let mut ebb = with_flags(&c, &["night_passed", "grotto_known"]);
    ebb.recruit("mira", &c);

    let mouth = ways(&c, &ebb, "coast", landing, "grotto");
    assert_eq!(mouth, BTreeSet::from([(5, 22)]), "the way into the grotto");
    let door = ways(&c, &ebb, "grotto", (5, 22), "grotto_lair");
    assert_eq!(door, BTreeSet::from([(7, 11)]), "the way into the hall");
    let hall = Field::enter("grotto_lair", &ebb, &c);
    assert!(
        reach(&c, &hall, (7, 11)).contains(&circle),
        "the circle is out of reach from the hall's door"
    );

    assert!(
        reach(&c, &hall, circle).contains(&(7, 11)),
        "no way back from the circle to the hall's door"
    );
    let out = ways(&c, &ebb, "grotto_lair", (7, 11), "grotto");
    assert_eq!(out, BTreeSet::from([(23, 2)]), "the way out of the hall");
    let sand = ways(&c, &ebb, "grotto", (23, 2), "coast");
    assert_eq!(sand, BTreeSet::from([(9, 11)]), "the way out of the grotto");
    let coast = Field::enter("coast", &ebb, &c);
    assert!(
        reach(&c, &coast, (9, 11)).contains(&landing),
        "no way back from the grotto to the landing"
    );

    for (flags, why) in [
        (&["grotto_known"][..], "before the Ebb"),
        (
            &["night_passed", "grotto_known", "keeper_down"][..],
            "once the sea is back",
        ),
        (&["night_passed"][..], "to a party that does not know of it"),
    ] {
        let mut g = with_flags(&c, flags);
        g.recruit("mira", &c);
        let mouth = ways(&c, &g, "coast", landing, "grotto");
        assert!(mouth.is_empty(), "the grotto opens {why}");
    }
    let alone = with_flags(&c, &["night_passed", "grotto_known"]);
    let mouth = ways(&c, &alone, "coast", landing, "grotto");
    assert!(mouth.is_empty(), "the grotto opens without Mira");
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
npc = "grunk"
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
            "npc grunk".to_string(),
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

/// Two copies of a map whose east room is shut by a wall that a patch opens with a flag. One
/// flag is set by a scene, the other by nothing at all. With the first the room counts as
/// reached; with the second the check says so, and names the flag.
#[test]
fn a_flag_that_opens_a_way_counts_only_if_something_sets_it() {
    let map = |id: &str, flag: &str| {
        format!(
            r##"
id = "{id}"
name = "Test"
kind = "interior"
region = "Test"
grid = '''
#########
#...#...#
....#...#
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

[[patches]]
at = [4, 2]
tile = "floor_wood"
when = ["flag:{flag}"]
"##
        )
    };
    let set = map("reach_gate_set", "reach_gate_open");
    let unset = map("reach_gate_unset", "reach_gate_never");
    let scene = r#"
[[scene]]
id = "reach_gate_scene"
start = "a"

[scene.nodes.a]
say = [["The wall swings back."]]
do = ["set:reach_gate_open"]
"#;
    let c = load_with(&[
        ("data/maps/reach_gate_set.toml", &set),
        ("data/maps/reach_gate_unset.toml", &unset),
        ("data/scenes/reach_gate.toml", scene),
    ]);
    let found = out_of_reach(&c, &[]);
    let on = |id: &str| {
        found
            .iter()
            .filter(|f| f.map == id)
            .map(|f| (f.thing.clone(), f.what.clone()))
            .collect::<Vec<_>>()
    };
    assert!(
        on("reach_gate_set").is_empty(),
        "{:?}",
        on("reach_gate_set")
    );
    assert_eq!(
        on("reach_gate_unset"),
        vec![(
            "chest reach_gate_unset_chest".to_string(),
            "within reach only with flag reach_gate_never, which nothing in the data sets"
                .to_string(),
        )],
    );
}

/// Two copies of a map whose east room opens with one flag and holds a warp that is there only
/// with a second one. A scene sets the first flag, and the second on one map only. There the
/// warp counts as reached, with the two flags together; on the other nothing ever brings it
/// there, and the check still says so.
#[test]
fn a_thing_that_asks_for_a_flag_of_its_own_counts_only_if_something_sets_that_too() {
    let map = |id: &str, own: &str| {
        format!(
            r##"
id = "{id}"
name = "Test"
kind = "interior"
region = "Test"
grid = '''
#########
#...#...#
....#...#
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

[[warps]]
at = [7, 1]
to = "{id}"
pos = [1, 2]
when = ["flag:{own}"]

[[patches]]
at = [4, 2]
tile = "floor_wood"
when = ["flag:reach_pair_open"]
"##
        )
    };
    let both = map("reach_pair_both", "reach_pair_own");
    let one = map("reach_pair_one", "reach_pair_never");
    let scene = r#"
[[scene]]
id = "reach_pair_scene"
start = "a"

[scene.nodes.a]
say = [["The wall swings back."]]
do = ["set:reach_pair_open", "set:reach_pair_own"]
"#;
    let c = load_with(&[
        ("data/maps/reach_pair_both.toml", &both),
        ("data/maps/reach_pair_one.toml", &one),
        ("data/scenes/reach_pair.toml", scene),
    ]);
    let found = out_of_reach(&c, &[]);
    let on = |id: &str| found.iter().filter(|f| f.map == id).collect::<Vec<_>>();
    assert!(
        on("reach_pair_both").is_empty(),
        "{:?}",
        on("reach_pair_both")
    );
    let left = on("reach_pair_one");
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].thing, "warp to reach_pair_one");
    assert_eq!(left[0].at, (7, 1));
    assert!(left[0].what.starts_with("out of reach from"), "{left:?}");
}
