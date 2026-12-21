//! Only the top row of a roof can be walked, as the way behind a house; the rows below block, so
//! a house is as deep as it looks. `Content::walk_at` is that rule, for the game and for these
//! checks, which keep every map honest about it: the hero can always get behind a house.

use code2quest::assets::Assets;
use code2quest::content::script::{Action, parse_action};
use code2quest::content::{Autotile, Content, MapData};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// A test hamlet with two houses in tiles, roofs three rows deep, and a warp to itself so the
/// party arrives on it. The checks cover it on top of the real maps, so they always have roofs
/// to look at, whatever the real maps are built from.
const HAMLET: &str = r#"
id = "hamlet"
name = "Hamlet"
kind = "town"
region = "Test"
grid = '''
............
.QQQQQ......
.QQQQQ.XXXX.
.qqqqq.XXXX.
.PPPPP.ZZZZ.
.......WWWW.
............
............
'''

[legend]
"." = "grass"
"Q" = "roof_thatch"
"q" = "roof_thatch_edge"
"X" = "roof_red_gable"
"Z" = "roof_red_gable_edge"
"P" = "wall_plaster"
"W" = "wall_wood"

[[warps]]
at = [11, 7]
to = "hamlet"
pos = [0, 7]
"#;

/// The real content plus the test hamlet.
fn content_and_art() -> (Content, Art) {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([("data/maps/hamlet.toml".to_string(), HAMLET.to_string())])
        .collect::<Vec<(String, String)>>();
    let assets = Assets::from_files(files);
    let art = Art::load(&assets).expect("art loads");
    match Content::load(&assets, &art) {
        Ok(c) => (c, art),
        Err(errors) => panic!("{} content errors:\n{}", errors.len(), errors.join("\n")),
    }
}

fn content() -> Content {
    content_and_art().0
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
    let open = |x: i32, y: i32| c.walk_at(|x, y| m.tile_at(x, y), x, y);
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
fn only_the_top_row_of_a_roof_can_be_walked() {
    let c = content();
    // The rule needs roof tiles to be walkable in the first place.
    let blocked: Vec<&str> = c
        .tiles
        .iter()
        .filter(|t| t.autotile == Some(Autotile::Roof) && !t.walk)
        .map(|t| t.id.as_str())
        .collect();
    assert!(blocked.is_empty(), "roof tiles that block: {blocked:?}");
    let (mut top, mut lower) = (0, 0);
    for m in c.maps.values().filter(|m| m.def.generator.is_none()) {
        for house in houses(&c, m) {
            for &(x, y) in &house {
                let walk = c.walk_at(|x, y| m.tile_at(x, y), x, y);
                if house.contains(&(x, y - 1)) {
                    lower += 1;
                    assert!(!walk, "({x}, {y}) is under the top row of a roof");
                } else {
                    top += 1;
                    assert!(walk, "({x}, {y}) is the top row of a roof");
                }
            }
        }
    }
    assert!(top > 0 && lower > 0, "no roofs deep enough to test");
}

/// What keeps the party from getting behind each house of a map, given the tiles it can reach.
fn behind_problems(c: &Content, id: &str, m: &MapData, seen: &BTreeSet<(i32, i32)>) -> Vec<String> {
    let mut problems = Vec::new();
    for house in houses(c, m) {
        let &(x, y) = house.first().unwrap();
        // The roof's top row is the way behind the house.
        if !house.iter().any(|t| seen.contains(t)) {
            problems.push(format!(
                "{id}: the top of the roof at ({x}, {y}) cannot be reached on foot"
            ));
        }
        // The row just above the roof is the way behind the house: at least one tile of it
        // must be reachable, unless the house stands against the top of the map or against
        // water, where the roof's top row is the way along. A wall or trees there close it.
        let top = house.iter().map(|t| t.1).min().unwrap();
        let (left, right) = (
            house.iter().map(|t| t.0).min().unwrap(),
            house.iter().map(|t| t.0).max().unwrap(),
        );
        let against_water =
            (left..=right).all(|x| m.tile_at(x, top - 1).is_some_and(|t| c.tile(t).water));
        if top > 0 && !against_water && !(left..=right).any(|x| seen.contains(&(x, top - 1))) {
            problems.push(format!(
                "{id}: nothing reachable behind the house whose roof starts at ({left}, {top})"
            ));
        }
    }
    problems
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
        checked += houses(&c, m).len();
        problems.extend(behind_problems(&c, id, m, &seen));
    }
    assert!(
        checked > 0,
        "no houses found: the check would prove nothing"
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The real content plus a 10 x 6 test town: a house whose roof starts on row 1, with `top` on
/// row 0 above it (`end` above its last column), `around` on the rest of row 0, and grass round
/// the house. Returns what keeps the party from getting behind it.
fn shore(top: &str, end: &str, around: &str) -> Vec<String> {
    let map = format!(
        r#"
id = "shore"
name = "Shore"
kind = "town"
region = "Test"
grid = '''
UUURRREUUU
GGG^^^^GGG
GGG^^^^GGG
GGGHHHHGGG
GGGGGGGGGG
GGGGGGGGGG
'''

[legend]
"G" = "grass"
"^" = "roof_red"
"H" = "wall_wood"
"R" = "{top}"
"E" = "{end}"
"U" = "{around}"
"#
    );
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([("data/maps/shore.toml".to_string(), map)])
        .collect::<Vec<(String, String)>>();
    let assets = Assets::from_files(files);
    let art = Art::load(&assets).expect("art loads");
    let c = Content::load(&assets, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let m = &c.maps["shore"];
    let seen = reachable(&c, m, &[(0, 5)]);
    assert!(seen.contains(&(3, 1)), "the top of the roof is reachable");
    behind_problems(&c, "shore", m, &seen)
}

#[test]
fn a_house_with_its_back_to_the_sea_is_fine() {
    assert_eq!(shore("water", "water", "water"), Vec::<String>::new());
    assert_eq!(shore("water", "water", "tree"), Vec::<String>::new());
}

#[test]
fn a_house_closed_behind_by_trees_or_a_wall_is_not() {
    let problem = "shore: nothing reachable behind the house whose roof starts at (3, 1)";
    assert_eq!(shore("tree", "tree", "water"), [problem]);
    assert_eq!(shore("wall_wood", "wall_wood", "water"), [problem]);
    // Water above only part of the roof is not the sea along the house.
    assert_eq!(shore("water", "tree", "water"), [problem]);
}

#[test]
fn the_party_walks_out_from_under_a_roof_and_not_back_in() {
    use code2quest::app::{Ctx, Settings, demo};
    use code2quest::input::{Act, Keymap};
    let (c, art) = content_and_art();
    // A tile two rows under the top of a roof, where an older save may stand.
    let m = &c.maps["hamlet"];
    let (x, y) = houses(&c, m)
        .into_iter()
        .flatten()
        .find(|&(x, y)| is_roof(&c, m, x, y - 1) && is_roof(&c, m, x, y - 2))
        .expect("a roof three rows deep");
    let keys = Keymap::parse(Keymap::default_text()).expect("keys");
    let mut app = demo::village(Ctx::new(art, c.clone(), Settings::default(), keys));
    app.warp("hamlet", x, y);
    let pos = |app: &code2quest::app::App| {
        let g = &app.session.as_ref().unwrap().g;
        (g.x, g.y)
    };
    let step = |app: &mut code2quest::app::App, act| {
        app.press(act);
        let frames = app.session.as_ref().unwrap().step_frames();
        for _ in 0..frames + 1 {
            app.tick();
        }
    };
    step(&mut app, Act::Up);
    assert_eq!(pos(&app), (x, y - 1), "stuck under the roof");
    step(&mut app, Act::Up);
    assert_eq!(pos(&app), (x, y - 2), "out on the top row");
    step(&mut app, Act::Down);
    assert_eq!(pos(&app), (x, y - 2), "the rows below the top block again");
}
