//! A door that leads nowhere is shut. A door is the cell a building or a tent is entered by:
//! an object, tall, that one walks onto, where no fight starts (`Content::is_door`). With no
//! warp on its cell it is laid shut, the same tile and look but not walked on, so the party
//! no longer stands inside a closed door. A door with a warp stays open, whatever the warp's
//! conditions: it is a real door, only locked for now.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::state::Dir;
use code2quest::game::{Character, GameState, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use code2quest::rng::Rng;

/// Every door with no way in: the map, the cell and the building.
const SHUT: &[(&str, (i32, i32), &str)] = &[
    ("nomad_forest", (7, 3), "nomad_tent"),
    ("nomad_mountain", (7, 3), "nomad_tent"),
    ("nomad_plains", (7, 3), "nomad_tent"),
    ("nomad_water", (8, 4), "nomad_tent"),
    ("reedholm", (23, 2), "stilt_house_tall"),
    ("reedholm", (30, 3), "stilt_house_long"),
    ("reedholm", (38, 4), "stilt_house_tall"),
    ("reedholm", (15, 6), "home_porch"),
    ("reedholm", (3, 9), "home_long"),
    ("reedholm", (14, 12), "cottage_slate"),
    ("reedholm", (3, 16), "cottage_thatch"),
    ("reedholm", (29, 16), "tavern"),
    ("reedholm", (19, 24), "shop"),
    ("reedholm", (43, 31), "stilt_house_low"),
    ("reedholm", (14, 33), "home_long"),
    ("reedholm", (31, 33), "cottage_tile"),
    ("reedholm", (38, 40), "forge"),
    ("reedholm", (52, 40), "boathouse"),
    ("reedholm", (11, 41), "home_porch"),
    ("thornwick", (80, 11), "home_porch"),
    ("thornwick", (83, 30), "forge"),
    ("thornwick", (54, 46), "home_long"),
    ("thornwick", (62, 46), "home_porch"),
];

/// The real content, with `extra` appended to the files it names.
fn assets(extra: &[(&str, &str)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    for (path, text) in extra {
        match files.iter_mut().find(|(p, _)| p == path) {
            Some((_, t)) => t.push_str(text),
            None => files.push((path.to_string(), text.to_string())),
        }
    }
    Assets::from_files(files)
}

fn load(extra: &[(&str, &str)]) -> Content {
    let a = assets(extra);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn game(content: &Content, hour: u64) -> GameState {
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        content,
    );
    let mut g = GameState::new(1, hero, content);
    g.time = GameTime(hour * 60);
    g
}

/// Every door cell laid shut, on every drawn map.
fn shut_cells(c: &Content) -> Vec<(String, (i32, i32), String)> {
    let shut: BTreeSet<usize> = c.shut.values().copied().collect();
    let mut out = Vec::new();
    for (id, m) in c.maps.iter().filter(|(_, m)| !m.tiles.is_empty()) {
        for y in 0..m.height {
            for x in 0..m.width {
                if let Some(t) = m.tile_at(x, y).filter(|t| shut.contains(t)) {
                    out.push((id.clone(), (x, y), c.tile(t).id.clone()));
                }
            }
        }
    }
    out
}

#[test]
fn the_doors_with_no_way_in_are_shut_and_look_the_same() {
    let c = load(&[]);
    let found = shut_cells(&c);
    let want: Vec<(String, (i32, i32), String)> = SHUT
        .iter()
        .map(|&(m, at, t)| (m.to_string(), at, t.to_string()))
        .collect();
    assert_eq!(found, want);
    let mut per_map: BTreeMap<&str, usize> = BTreeMap::new();
    for (m, _, _) in SHUT {
        *per_map.entry(m).or_default() += 1;
    }
    assert_eq!(per_map["thornwick"], 4);
    assert_eq!(per_map["reedholm"], 15);
    for m in [
        "nomad_forest",
        "nomad_mountain",
        "nomad_plains",
        "nomad_water",
    ] {
        assert_eq!(per_map[m], 1, "{m}");
    }
    let door_of: BTreeMap<usize, usize> = c.shut.iter().map(|(&d, &s)| (s, d)).collect();
    for &(m, (x, y), id) in SHUT {
        let map = c.map(m);
        let t = map.tile_at(x, y).unwrap();
        assert!(!c.walk_at(|x, y| map.tile_at(x, y), x, y), "{m} ({x},{y})");
        // The same building: its id, its sprite, all of it but the walk.
        let door = c.tile(door_of[&t]);
        let shut = c.tile(t);
        assert_eq!((shut.id.as_str(), &shut.sprite), (id, &door.sprite));
        assert!(door.walk && c.is_door(door_of[&t]) && !c.is_door(t));
        assert!(map.def.warps.iter().all(|w| w.at != (x, y)));
    }
    // Every door laid open has a warp or a trigger on it, and can be walked on.
    let mut open = 0;
    for (id, m) in c.maps.iter().filter(|(_, m)| !m.tiles.is_empty()) {
        for y in 0..m.height {
            for x in 0..m.width {
                let t = m.tile_at(x, y).unwrap();
                if !c.is_door(t) {
                    continue;
                }
                open += 1;
                let used = m.def.warps.iter().any(|w| w.at == (x, y))
                    || m.def.triggers.iter().any(|g| g.at.contains(&(x, y)));
                let walk = c.walk_at(|x, y| m.tile_at(x, y), x, y);
                assert!(used && walk, "{id} ({x},{y}) {}", c.tile(t).id);
            }
        }
    }
    assert_eq!(
        open, 15,
        "doors with a warp or a trigger on them, laid open"
    );
    // A door with a trigger on it plays its scene when stepped on: it stays open too, like
    // Reedholm's shrine, whose altar stands at its door.
    let reedholm = c.map("reedholm");
    let t = reedholm.tile_at(57, 30).unwrap();
    assert_eq!(c.tile(t).id, "lake_shrine");
    assert!(
        reedholm
            .def
            .triggers
            .iter()
            .any(|g| g.at.contains(&(57, 30)))
    );
    assert!(c.is_door(t) && c.walk_at(|x, y| reedholm.tile_at(x, y), 57, 30));
}

/// The cells reached from every way onto the map (its warps' arrivals and the walkable
/// cells on its edge), with `walk` saying which can be stood on.
fn reached(c: &Content, id: &str, walk: impl Fn(i32, i32) -> bool) -> BTreeSet<(i32, i32)> {
    let m = c.map(id);
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::new();
    let edge = (0..m.width)
        .flat_map(|x| [(x, 0), (x, m.height - 1)])
        .chain((0..m.height).flat_map(|y| [(0, y), (m.width - 1, y)]));
    let arrivals = c
        .maps
        .values()
        .flat_map(|o| &o.def.warps)
        .filter(|w| w.to == id)
        .map(|w| w.pos);
    for at in edge.chain(arrivals) {
        if walk(at.0, at.1) && seen.insert(at) {
            queue.push_back(at);
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if walk(n.0, n.1) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

#[test]
fn shutting_them_cuts_nothing_off() {
    let c = load(&[]);
    let door_of: BTreeMap<usize, usize> = c.shut.iter().map(|(&d, &s)| (s, d)).collect();
    let maps: BTreeSet<&str> = SHUT.iter().map(|s| s.0).collect();
    for id in maps {
        let m = c.map(id);
        let open = |x, y| m.tile_at(x, y).map(|t| *door_of.get(&t).unwrap_or(&t));
        let before = reached(&c, id, |x, y| c.walk_at(open, x, y));
        let after = reached(&c, id, |x, y| c.walk_at(|x, y| m.tile_at(x, y), x, y));
        let doors: BTreeSet<(i32, i32)> = SHUT.iter().filter(|s| s.0 == id).map(|s| s.1).collect();
        // Before, the party could step onto the doors it reached; now exactly those are gone.
        let lost: BTreeSet<(i32, i32)> = before.difference(&after).copied().collect();
        assert!(lost.is_subset(&doors), "{id}: {lost:?}");
        assert!(after.is_subset(&before), "{id}");
        assert!(!lost.is_empty(), "{id}: some door was reached before");
    }
}

#[test]
fn a_door_with_a_warp_stays_open_whatever_its_condition() {
    // The forge in Thornwick, given a way in that opens only with a flag.
    let warp = "\n[[warps]]\nat = [83, 30]\nto = \"inn\"\npos = [7, 8]\nwhen = [\"flag:test_forge_open\"]\n";
    let c = load(&[("data/maps/thornwick.toml", warp)]);
    assert!(shut_cells(&c).iter().all(|s| s.1 != (83, 30)));
    for open in [false, true] {
        let mut g = game(&c, 12);
        if open {
            g.flags.insert("test_forge_open".into());
        }
        let f = Field::enter("thornwick", &g, &c);
        assert!(
            c.walk_at(|x, y| f.tile(x, y), 83, 30),
            "flag {}: the forge's door can be stood on",
            if open { "set" } else { "not set" }
        );
        assert_eq!(c.tile(f.tile(83, 30).unwrap()).id, "forge");
    }
}

#[test]
fn a_sign_on_a_shut_door_is_read_from_the_cell_in_front() {
    let a = assets(&[]);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = App::new(Ctx::new(art, content, Settings::default(), keys));
    let g = demo::demo_game(&app.ctx);
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
    let signs: Vec<((i32, i32), &str, String)> = SHUT
        .iter()
        .filter_map(|&(m, at, _)| {
            let sign = app
                .ctx
                .content
                .map(m)
                .def
                .signs
                .iter()
                .find(|s| s.at == at)?;
            Some((at, m, sign.text.first()?.clone()))
        })
        .collect();
    assert!(signs.len() >= 3, "{signs:?}");
    for ((x, y), m, text) in signs {
        app.warp(m, x, y + 1);
        app.session.as_mut().unwrap().banner = None;
        let s = app.session.as_mut().unwrap();
        s.g.facing = Dir::Up;
        assert_eq!((s.g.x, s.g.y), (x, y + 1), "{m}: in front of the door");
        app.press(Act::Confirm);
        assert!(
            matches!(app.stack.last(), Some(Mode::Talk(_))),
            "{m} ({x},{y})"
        );
        for _ in 0..200 {
            app.tick();
        }
        let shown = format!(
            "{}{}",
            demo::text(&demo::render(&app, 120, 40)),
            demo::said(&app)
        );
        let start: String = text.chars().take(20).collect();
        assert!(shown.contains(&start), "{m} ({x},{y}): {shown}");
        for _ in 0..50 {
            if matches!(app.stack.last(), Some(Mode::Explore)) {
                break;
            }
            app.press(Act::Confirm);
            for _ in 0..4 {
                app.tick();
            }
        }
    }
}

/// Someone of our own in Reedholm, where no house has a way in: by day on the grass by
/// Tobb, at dusk home to the doorstep of the long house (14,33), at night to the tiled
/// cottage's (31,33).
const HOMER: &str = r#"
[[npc]]
id = "test_homer"
name = "Homer"
sprite = "villager_m_c"
species = "Human"
age = 40
occupation = "Boatman"
personality = { sociability = 0.5, honesty = 0.5, caution = 0.5 }
schedule = [
  { time = "dusk", map = "reedholm", at = [14, 34], activity = "home from the lake" },
  { time = "night", map = "reedholm", at = [31, 34], activity = "at the neighbours'" },
]
talk = [{ node = "first" }]

[npc.nodes.first]
say = [["Home, at last."]]
"#;

const HOMER_AT: &str = "\n[[npcs]]\nnpc = \"test_homer\"\nat = [36, 27]\n";

#[test]
fn in_reedholm_people_still_get_home_in_the_evening() {
    // Field::door only leads through warps, and no house here has one: going home is a walk
    // to the doorstep, round the shut doors, and nobody is left stuck on the way.
    let c = load(&[
        ("data/npcs/reedholm.toml", HOMER),
        ("data/maps/reedholm.toml", HOMER_AT),
    ]);
    let shut: BTreeSet<(i32, i32)> = SHUT
        .iter()
        .filter(|s| s.0 == "reedholm")
        .map(|s| s.1)
        .collect();
    let mut g = game(&c, 12);
    let mut f = Field::enter("reedholm", &g, &c);
    let mut rng = Rng::new(7);
    for (hour, home) in [(18, (14, 34)), (21, (31, 34)), (30, (36, 27))] {
        let was = g.clone();
        g.time = GameTime(hour * 60);
        f.change_phase(&was, &g, &c);
        let homer = f.npcs.iter().find(|n| n.npc == "test_homer").unwrap();
        assert_eq!(homer.home, home, "{hour}h");
        assert!(!homer.route.is_empty(), "{hour}h: Homer sets off");
        let mut frames = 0;
        while f.npcs.iter().any(|n| !n.route.is_empty()) {
            assert!(frames < 6000, "{hour}h: still walking: {}", walking(&f));
            f.tick_npcs(&mut rng, &[], &c);
            frames += 1;
            for n in &f.npcs {
                assert!(!shut.contains(&(n.x, n.y)), "{hour}h: {} on a door", n.npc);
            }
        }
        let homer = f.npcs.iter().find(|n| n.npc == "test_homer").unwrap();
        assert_eq!((homer.x, homer.y), home, "{hour}h: Homer got home");
        for n in &f.npcs {
            assert!(
                !shut.contains(&n.home),
                "{hour}h: {} lives on a door",
                n.npc
            );
        }
    }
}

/// Who is still on the way, and where to.
fn walking(f: &Field) -> String {
    f.npcs
        .iter()
        .filter(|n| !n.route.is_empty())
        .map(|n| format!("{} at {:?} for {:?}", n.npc, (n.x, n.y), n.home))
        .collect::<Vec<_>>()
        .join(", ")
}
