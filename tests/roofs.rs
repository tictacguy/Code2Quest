//! Roofs are scenery the party can walk under: only walls, doors and windows stop it. These
//! checks keep every map honest about that, so the hero can always get behind a house.

use code2quest::assets::Assets;
use code2quest::content::script::{Action, parse_action};
use code2quest::content::{Autotile, Content, MapData};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

fn content() -> Content {
    let assets = Assets::embedded();
    let art = Art::load(&assets).expect("art loads");
    match Content::load(&assets, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{} content errors:\n{}", errors.len(), errors.join("\n")),
    }
}

fn is_roof(c: &Content, m: &MapData, x: i32, y: i32) -> bool {
    m.tile_at(x, y)
        .is_some_and(|t| c.tile(t).autotile == Some(Autotile::Roof))
}

/// Every action string in dialogue, scenes and quest rewards.
fn all_actions(c: &Content) -> Vec<String> {
    let mut out = Vec::new();
    let mut nodes = |n: &code2quest::content::Node| {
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

/// Where the party can arrive on each map: the start, warps, exits, stairs and scripted warps.
fn arrivals(c: &Content) -> BTreeMap<String, Vec<(i32, i32)>> {
    let mut out: BTreeMap<String, Vec<(i32, i32)>> = BTreeMap::new();
    out.entry(c.start.map.clone())
        .or_default()
        .push(c.start.pos);
    for m in c.maps.values() {
        let d = &m.def;
        let mut warps: Vec<&code2quest::content::Warp> = d.warps.iter().collect();
        warps.extend(d.exit.iter());
        if let Some(g) = &d.generator {
            warps.push(&g.up);
            warps.push(&g.down);
        }
        for w in warps {
            out.entry(w.to.clone()).or_default().push(w.pos);
        }
    }
    for a in all_actions(c) {
        if let Ok(Action::Warp(m, x, y) | Action::Respawn(m, x, y)) = parse_action(&a) {
            out.entry(m).or_default().push((x, y));
        }
    }
    out
}

/// Tiles reachable on foot from the given places.
fn reachable(c: &Content, m: &MapData, from: &[(i32, i32)]) -> BTreeSet<(i32, i32)> {
    let open = |x: i32, y: i32| m.tile_at(x, y).is_some_and(|t| c.tile(t).walk);
    let mut seen: BTreeSet<(i32, i32)> =
        from.iter().copied().filter(|&(x, y)| open(x, y)).collect();
    let mut queue: VecDeque<(i32, i32)> = seen.iter().copied().collect();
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

/// Each house's roof as a set of tiles (roof tiles that touch belong to one house).
fn houses(c: &Content, m: &MapData) -> Vec<BTreeSet<(i32, i32)>> {
    let mut done = BTreeSet::new();
    let mut out = Vec::new();
    for y in 0..m.height {
        for x in 0..m.width {
            if !is_roof(c, m, x, y) || done.contains(&(x, y)) {
                continue;
            }
            let mut house = BTreeSet::from([(x, y)]);
            let mut queue = VecDeque::from([(x, y)]);
            while let Some((x, y)) = queue.pop_front() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (x + dx, y + dy);
                    if is_roof(c, m, n.0, n.1) && house.insert(n) {
                        queue.push_back(n);
                    }
                }
            }
            done.extend(house.iter().copied());
            out.push(house);
        }
    }
    out
}

#[test]
fn roofs_can_be_walked_under() {
    let c = content();
    let blocked: Vec<&str> = c
        .tiles
        .iter()
        .filter(|t| t.autotile == Some(Autotile::Roof) && !t.walk)
        .map(|t| t.id.as_str())
        .collect();
    assert!(blocked.is_empty(), "roof tiles that block: {blocked:?}");
}

#[test]
fn the_party_can_get_behind_every_house() {
    let c = content();
    let arrivals = arrivals(&c);
    let mut problems = Vec::new();
    let mut checked = 0;
    for (id, m) in &c.maps {
        if m.def.generator.is_some() {
            continue;
        }
        let from = arrivals.get(id).cloned().unwrap_or_default();
        let seen = reachable(&c, m, &from);
        for house in houses(&c, m) {
            checked += 1;
            let &(x, y) = house.first().unwrap();
            if !house.iter().any(|t| seen.contains(t)) {
                problems.push(format!(
                    "{id}: the roof at ({x}, {y}) cannot be reached on foot"
                ));
            }
            // The row just above the roof is the way behind the house: at least one tile of
            // it must be reachable, unless the house stands against the top of the map.
            let top = house.iter().map(|t| t.1).min().unwrap();
            let (left, right) = (
                house.iter().map(|t| t.0).min().unwrap(),
                house.iter().map(|t| t.0).max().unwrap(),
            );
            if top > 0 && !(left..=right).any(|x| seen.contains(&(x, top - 1))) {
                problems.push(format!(
                    "{id}: nothing reachable behind the house whose roof starts at ({left}, {top})"
                ));
            }
        }
    }
    assert!(
        checked > 0,
        "no houses found: the check would prove nothing"
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
