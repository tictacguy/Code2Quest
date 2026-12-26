//! Whoever saved in 0.1.3 finds their feet on the maps of today. That version's maps are kept
//! in `tests/fixtures/maps_0.1.3.txt` as what matters here, where the party could stand, and
//! every cell of them is looked for on the maps of now: one that has been closed, or shut off
//! from the ways in, needs a move in `data/save_moves.toml` that ends on open ground, within
//! reach. No map is named here: one redrawn tomorrow is held to the same.
//!
//! The games of that version (`tests/fixtures/saves_0.1.3/`) were played by its own program.
//!
//! The fixture is `census` of the content of 0.1.3. In its grids `.` is a cell the party can
//! always stand on, `?` one it can stand on at times (a patch or a secret opens or shuts it),
//! `#` one it never can, and `,` and `!` are `.` and `?` where no way in leads.
//!
//! The same is kept of 0.1.2.1, whose games go on where they were on the family's island and
//! begin the chapter again anywhere else. And of both, in `who_*.txt`, who and what stood on the
//! ground and when (`who`), so that a cell somebody has taken since is told too: nobody wakes on
//! top of a person or a chest, whatever the story and the hour have changed on the map.

use code2quest::assets::Assets;
use code2quest::content::{Content, MapKind};
use code2quest::field::{Field, found_flag, settle};
use code2quest::game::GameState;
use code2quest::persistence::cassette::Shelf;
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

const THEN: &str = include_str!("fixtures/maps_0.1.3.txt");
/// The layout of 0.1.3.
const SINCE: u32 = 7;

/// What is kept of a version: its layout, its grounds and who stood on them.
struct Version {
    layout: u32,
    maps: &'static str,
    who: &'static str,
}

const V0_1_3: Version = Version {
    layout: SINCE,
    maps: THEN,
    who: include_str!("fixtures/who_0.1.3.txt"),
};
const V0_1_2_1: Version = Version {
    layout: 6,
    maps: include_str!("fixtures/maps_0.1.2.1.txt"),
    who: include_str!("fixtures/who_0.1.2.1.txt"),
};

type Cell = (i32, i32);

/// The real content with some files changed, and every text in it, for the scripted ways in.
fn load(change: impl Fn(&str, &str) -> String) -> (Content, String) {
    let real = Assets::embedded();
    let files = real.under("", "");
    read(files.map(|(p, t)| (p.to_string(), change(p, t))).collect())
}

fn read(files: Vec<(String, String)>) -> (Content, String) {
    let texts = files
        .iter()
        .filter(|(p, _)| p.starts_with("data/") && !p.starts_with("data/lang/"))
        .map(|(_, t)| t.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    (c, texts)
}

/// Where the party comes onto each map: a new game, doors, edges, stairs, the travellers'
/// tents, the bed after a defeat and the warps of the story.
fn ways_in(c: &Content, texts: &str) -> BTreeMap<String, BTreeSet<Cell>> {
    let mut out: BTreeMap<String, BTreeSet<Cell>> = BTreeMap::new();
    let mut add = |map: &str, at: Cell| {
        out.entry(map.to_string()).or_default().insert(at);
    };
    add(&c.start.map, c.start.pos);
    for (id, m) in &c.maps {
        for w in m.def.warps.iter().chain(&m.def.exit) {
            add(&w.to, w.pos);
        }
        if let Some(g) = &m.def.generator {
            add(&g.up.to, g.up.pos);
            add(&g.down.to, g.down.pos);
        }
        if let Some(r) = &m.def.inn_return {
            let (map, x, y) = r.place(id);
            add(&map, (x, y));
        }
    }
    for camp in c.nomads.iter().flat_map(|n| &n.camp) {
        add(&camp.map, camp.entry);
    }
    for word in ["warp:", "respawn:"] {
        for (i, _) in texts.match_indices(word) {
            let rest = &texts[i + word.len()..];
            let end = rest.find(['"', '\n']).unwrap_or(rest.len());
            let mut parts = rest[..end].split(':');
            let map = parts.next().unwrap_or_default();
            let mut number = || parts.next().and_then(|n| n.parse().ok());
            if let (Some(x), Some(y)) = (number(), number()) {
                add(map, (x, y));
            }
        }
    }
    out
}

/// A map as where the party can stand, in the signs above.
struct Ground {
    width: i32,
    signs: Vec<u8>,
}

impl Ground {
    fn at(&self, (x, y): Cell) -> u8 {
        if x < 0 || y < 0 || x >= self.width {
            return b'#';
        }
        let i = (y * self.width + x) as usize;
        self.signs.get(i).copied().unwrap_or(b'#')
    }

    fn cells(&self) -> impl Iterator<Item = (Cell, u8)> {
        let w = self.width;
        (0..)
            .zip(&self.signs)
            .map(move |(i, s)| ((i % w, i / w), *s))
    }

    /// Every cell joined to `from` by cells whose sign `open` takes.
    fn walk(&self, from: impl IntoIterator<Item = Cell>, open: &[u8]) -> BTreeSet<Cell> {
        let good = |at: &Cell| open.contains(&self.at(*at));
        let mut queue: VecDeque<Cell> = from.into_iter().filter(good).collect();
        let mut seen: BTreeSet<Cell> = queue.iter().copied().collect();
        while let Some((x, y)) = queue.pop_front() {
            for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if good(&next) && seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        seen
    }
}

/// Every drawn map of `c`. Its patches, patch sets and secrets are laid one at a time.
fn grounds(c: &Content, ins: &BTreeMap<String, BTreeSet<Cell>>) -> BTreeMap<String, Ground> {
    let mut out = BTreeMap::new();
    for (id, m) in &c.maps {
        if m.def.generator.is_some() {
            continue;
        }
        let one = |at: Cell, tile: &str| vec![(at, c.lay(&m.def, at, c.tile_index[tile]))];
        let mut ways: Vec<Vec<(Cell, usize)>> = vec![Vec::new()];
        ways.extend(m.def.patches.iter().map(|p| one(p.at, &p.tile)));
        ways.extend(m.def.secrets.iter().map(|s| one(s.at, &s.tile)));
        ways.extend(m.sets.iter().cloned());
        let (mut some, mut all) = (BTreeSet::new(), BTreeSet::new());
        for (n, laid) in ways.iter().enumerate() {
            let laid: BTreeMap<Cell, usize> = laid.iter().copied().collect();
            let tile = |x, y| laid.get(&(x, y)).copied().or_else(|| m.tile_at(x, y));
            let stands: BTreeSet<Cell> = (0..m.height)
                .flat_map(|y| (0..m.width).map(move |x| (x, y)))
                .filter(|&(x, y)| c.walk_at(tile, x, y))
                .collect();
            if n == 0 {
                all = stands.clone();
            }
            all.retain(|at| stands.contains(at));
            some.extend(stands);
        }
        let mut g = Ground {
            width: m.width,
            signs: vec![b'#'; (m.width * m.height) as usize],
        };
        for at in some {
            let sign = if all.contains(&at) { b'.' } else { b'?' };
            g.signs[(at.1 * m.width + at.0) as usize] = sign;
        }
        let near = g.walk(ins.get(id).into_iter().flatten().copied(), b".?");
        for y in 0..m.height {
            for x in (0..m.width).filter(|x| !near.contains(&(*x, y))) {
                let s = &mut g.signs[(y * m.width + x) as usize];
                *s = match *s {
                    b'.' => b',',
                    b'?' => b'!',
                    s => s,
                };
            }
        }
        out.insert(id.clone(), g);
    }
    out
}

/// The grounds as the fixture writes them: a line with the map's name, then its rows.
fn census(grounds: &BTreeMap<String, Ground>) -> String {
    let mut out = String::new();
    for (id, g) in grounds {
        out.push_str(&format!("= {id}\n"));
        for row in g.signs.chunks(g.width as usize) {
            out.push_str(std::str::from_utf8(row).unwrap());
            out.push('\n');
        }
    }
    out
}

fn then() -> BTreeMap<String, Ground> {
    drawn(THEN)
}

/// The grounds of a fixture.
fn drawn(census: &str) -> BTreeMap<String, Ground> {
    let mut out = BTreeMap::new();
    for part in census.split("= ").skip(1) {
        let mut lines = part.lines();
        let id = lines.next().expect("a map's name").to_string();
        let rows: Vec<&str> = lines.collect();
        let ground = Ground {
            width: rows[0].len() as i32,
            signs: rows.concat().into_bytes(),
        };
        out.insert(id, ground);
    }
    out
}

/// What is wrong with where the saves of 0.1.3 are today, a line for each cell.
fn lost(c: &(Content, String)) -> Vec<String> {
    lost_since(c, &V0_1_3)
}

/// The same for the saves of `v`, on the maps where they go on from where they were.
fn lost_since((c, texts): &(Content, String), v: &Version) -> Vec<String> {
    let ins = ways_in(c, texts);
    let now = grounds(c, &ins);
    // Where people are at some hour of their day.
    let spots: BTreeSet<(&String, Cell)> = c
        .npcs
        .values()
        .flat_map(|n| n.kept_schedule().map(|s| (&s.map, s.at)))
        .collect();
    let mut out = Vec::new();
    for (id, old) in &drawn(v.maps) {
        let Some(new) = now.get(id) else {
            out.push(format!("{id}: the map is gone"));
            continue;
        };
        if c.restart_for(v.layout, id, &BTreeSet::new()).is_some() {
            continue;
        }
        let def = &c.maps[id].def;
        // Ground that is always there, joined by such ground to a way in.
        let sure = new.walk(ins.get(id).into_iter().flatten().copied(), b".");
        for (at, was) in old.cells().filter(|(_, s)| *s != b'#') {
            let to = c.layout.today(v.layout, id, at);
            let sign = new.at(to);
            let wrong = if to == at {
                // As good as it was, or better.
                match (was, sign) {
                    (_, b'#') => "is closed and has no move",
                    (b'.' | b',', b'?' | b'!') => "is closed at times and has no move",
                    (b'.' | b'?', b',' | b'!') => "is shut off and has no move",
                    _ => continue,
                }
            } else if sign == b'#' {
                "moves into a wall"
            } else if sign == b'?' || sign == b'!' {
                "moves to a cell closed at times"
            } else if !sure.contains(&to) {
                "moves out of reach"
            } else if def.warps.iter().any(|w| w.at == to) {
                "moves onto a door"
            } else if def.chests.iter().any(|h| h.at == to) {
                "moves onto a chest"
            } else if def.npcs.iter().any(|n| n.at == to) || spots.contains(&(id, to)) {
                "moves onto someone"
            } else {
                continue;
            };
            out.push(format!("{id} {at:?} -> {to:?}: {wrong}"));
        }
    }
    out
}

#[test]
fn every_place_of_0_1_3_is_still_a_place_or_moves_to_one() {
    let lost = lost(&load(|_, t| t.to_string()));
    let list = lost.join("\n");
    assert!(lost.is_empty(), "{} cells:\n{list}", lost.len());
}

/// The table with more rows of the present layout: from a cell to a cell of `map`.
fn with_rows(table: &str, map: &str, rows: &[(Cell, Cell)]) -> String {
    let (moves, restart) = table.split_once("[restart]").expect("a restart");
    let mut out = moves.to_string();
    for ((x, y), (tx, ty)) in rows {
        out.push_str(&format!(
            "[[move]]\nmap = \"{map}\"\nfrom = [{x}, {y}, {x}, {y}]\nto = [{tx}, {ty}]\n\n"
        ));
    }
    format!("{out}[restart]{restart}")
}

/// The drawn grid of a map with some cells drawn with another sign of its legend.
fn redrawn(map: &str, cells: &[Cell], sign: char) -> String {
    let (head, rest) = map.split_once("grid = '''\n").expect("a grid");
    let (grid, tail) = rest.split_once("'''").expect("its end");
    let mut rows: Vec<Vec<char>> = grid.lines().map(|l| l.chars().collect()).collect();
    for &(x, y) in cells {
        rows[y as usize][x as usize] = sign;
    }
    let grid: String = rows
        .iter()
        .map(|r| r.iter().collect::<String>() + "\n")
        .collect();
    format!("{head}grid = '''\n{grid}'''{tail}")
}

/// What is said of the armour shop, with walls on `walls` and these rows.
fn in_the_shop(walls: &[Cell], rows: &[(Cell, Cell)]) -> Vec<String> {
    let c = load(|p, t| match p {
        "data/maps/ada_house.toml" => redrawn(t, walls, '#'),
        "data/save_moves.toml" => with_rows(t, "ada_house", rows),
        _ => t.to_string(),
    });
    lost(&c)
        .into_iter()
        .filter(|l| l.starts_with("ada_house "))
        .collect()
}

#[test]
fn a_closed_cell_without_a_good_move_is_told_whatever_the_map() {
    // As it is, nothing to say; a new wall is told, and a move to open ground mends it.
    assert_eq!(in_the_shop(&[], &[]), [""; 0]);
    let wall = (4, 3);
    assert_eq!(
        in_the_shop(&[wall], &[]),
        ["ada_house (4, 3) -> (4, 3): is closed and has no move"]
    );
    assert_eq!(in_the_shop(&[wall], &[(wall, (4, 4))]), [""; 0]);
    // Not onto whoever stands there.
    assert_eq!(
        in_the_shop(&[wall], &[(wall, (5, 8))]),
        ["ada_house (4, 3) -> (5, 8): moves onto someone"]
    );

    // The way to the bedroom walled up: the cells there are open still, but nobody gets out of
    // them, and a move among them is no better.
    let walls = [(4, 6), (5, 6)];
    let rows = [(walls[0], (4, 7)), ((2, 2), (2, 3))];
    let said = in_the_shop(&walls, &rows);
    assert!(
        said.contains(&"ada_house (2, 2) -> (2, 3): moves out of reach".into())
            && said.contains(&"ada_house (4, 3) -> (4, 3): is shut off and has no move".into())
            && !said.iter().any(|l| l.starts_with("ada_house (4, 6)")),
        "{said:?}"
    );
}

/// The games of 0.1.3: the island through the day and the morning after, a floor of the
/// lighthouse each; Thornwick on the first day, in every house; and the end of the chapter with
/// a companion, on the road and at Reedholm.
const SAVES: [(&str, &str); 5] = [
    ("island", include_str!("fixtures/saves_0.1.3/island.json")),
    (
        "thornwick_1",
        include_str!("fixtures/saves_0.1.3/thornwick_1.json"),
    ),
    (
        "thornwick_2",
        include_str!("fixtures/saves_0.1.3/thornwick_2.json"),
    ),
    (
        "thornwick_3",
        include_str!("fixtures/saves_0.1.3/thornwick_3.json"),
    ),
    ("lake", include_str!("fixtures/saves_0.1.3/lake.json")),
];

fn saves(c: &Content) -> Vec<(String, GameState)> {
    let mut out = Vec::new();
    for (file, text) in SAVES {
        let read = Shelf::read(text, c).expect("a cassette");
        assert_eq!(read.skipped, 0, "{file}");
        for slot in 0..=5 {
            if let Some(g) = read.shelf.load(slot) {
                assert_eq!(g.layout, SINCE, "{file} {slot}");
                out.push((format!("{file} {slot}, {}", g.map), g));
            }
        }
    }
    out
}

/// Everything about a game but the cell it stands on, the one it wakes on and the layout.
fn rest_of(g: &GameState) -> serde_json::Value {
    let mut v = serde_json::to_value(g).unwrap();
    let m = v.as_object_mut().unwrap();
    m["last_inn"] = g.last_inn.0.clone().into();
    for k in ["x", "y", "layout"] {
        assert!(m.remove(k).is_some(), "{k}");
    }
    v
}

/// Whether the party can stand where it is, with the map as its flags have it.
fn stands(g: &GameState, c: &Content) -> bool {
    let f = Field::enter(&g.map, g, c);
    c.walk_at(|x, y| f.tile(x, y), g.x, g.y)
}

#[test]
fn a_game_of_0_1_3_goes_on_where_it_was() {
    let (c, _) = load(|_, t| t.to_string());
    let all = saves(&c);
    let maps: BTreeSet<&str> = all.iter().map(|(_, g)| g.map.as_str()).collect();
    for map in ["saltmere", "reedholm", "reedholm_keep", "thornwick"] {
        assert!(maps.contains(map), "no save on {map}");
    }
    for map in c.maps.keys().filter(|m| m.starts_with("lighthouse")) {
        assert!(maps.contains(map.as_str()), "no save on {map}");
    }
    for w in &c.maps["thornwick"].def.warps {
        assert!(maps.contains(w.to.as_str()), "no save in {}", w.to);
    }
    for (name, was) in &all {
        let mut g = was.clone();
        assert!(c.restart_for(g.layout, &g.map, &g.flags).is_none());
        let notes = settle(&mut g, &c);
        // The same place, or where the table takes it, for the bed too: no story begun again.
        let now = c.layout.today(SINCE, &was.map, (was.x, was.y));
        assert_eq!((g.x, g.y), now, "{name}: {notes:?}");
        let (map, x, y) = &was.last_inn;
        let bed = c.layout.today(SINCE, map, (*x, *y));
        assert_eq!((g.last_inn.1, g.last_inn.2), bed, "{name}: the last rest");
        assert_eq!(rest_of(&g), rest_of(was), "{name}");
        assert_eq!(g.layout, c.layout.layout, "{name}");
        assert!(stands(&g, &c), "{name}");
        assert_eq!(settle(&mut g, &c), [""; 0], "{name}: once");

        // A defeat and a homing thread lead to the last rest, and it is ground to stand on.
        let mut beaten = g.clone();
        beaten.wake_after_defeat(&c);
        assert!(stands(&beaten, &c), "{name}: after a defeat");
        g.add_item("homing_thread", 1);
        g.use_item("homing_thread", "hero", &c)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(stands(&g, &c), "{name}: by the thread");
    }
}

#[test]
fn indoors_every_cell_of_0_1_3_keeps_the_party_in_the_room() {
    let (c, _) = load(|_, t| t.to_string());
    let then = then();
    for (name, was) in saves(&c) {
        if c.maps[&was.map].def.kind != MapKind::Interior {
            continue;
        }
        for (at, _) in then[&was.map].cells().filter(|(_, s)| *s == b'.') {
            let mut g = was.clone();
            (g.x, g.y) = at;
            g.last_inn = (was.map.clone(), at.0, at.1);
            let notes = settle(&mut g, &c);
            let to = c.layout.today(SINCE, &was.map, at);
            assert_eq!((g.last_inn.1, g.last_inn.2), to, "{name} {at:?}: the bed");
            assert_eq!(
                (&g.map, (g.x, g.y)),
                (&was.map, to),
                "{name} {at:?}: {notes:?}"
            );
        }
    }
}

/// The morning after, the kitchen has the three on the floor, then covered, and the hearth is
/// out: whoever saved there wakes on a free cell all the same, on every floor.
#[test]
fn the_morning_after_the_party_wakes_on_a_free_cell_of_the_lighthouse() {
    let (c, _) = load(|_, t| t.to_string());
    let all = saves(&c);
    let (_, morning) = all
        .iter()
        .find(|(_, g)| g.map == "lighthouse_attic")
        .expect("a save of the morning");
    assert!(morning.flags.contains("massacre") && morning.flags.contains("saw_family"));
    let then = then();
    for (map, old) in then.iter().filter(|(m, _)| m.starts_with("lighthouse")) {
        for done in [&[][..], &["grandpa_clothes", "take_boat", "farewell"][..]] {
            for (at, _) in old.cells().filter(|(_, s)| *s == b'.') {
                let mut g = morning.clone();
                g.flags.extend(done.iter().map(|f| f.to_string()));
                (g.map, g.x, g.y) = (map.clone(), at.0, at.1);
                settle(&mut g, &c);
                let to = c.layout.today(SINCE, map, at);
                assert_eq!((&g.map, (g.x, g.y)), (map, to), "{map} {at:?} {done:?}");
                let f = Field::enter(map, &g, &c);
                // On a map that has not changed, a save may stand where someone lies now.
                assert!(
                    to == at || f.walkable(g.x, g.y, &c, &g),
                    "{map} {at:?} {done:?}: {to:?} is taken"
                );
            }
        }
    }
}

/// On the family's island there is no inn to fall back on: from every cell where the party could
/// stand, whatever the story and the hour have changed on the maps, it wakes on the same map.
#[test]
fn on_the_island_no_cell_leads_to_the_last_inn() {
    let (c, _) = load(|_, t| t.to_string());
    let (_, game) = saves(&c).swap_remove(0);
    let then = then();
    let island = |m: &str| m == "saltmere" || m.starts_with("lighthouse");
    for (map, old) in then.iter().filter(|(m, _)| island(m)) {
        let flags: BTreeSet<&str> = c.maps[map]
            .def
            .patches
            .iter()
            .flat_map(|p| &p.when)
            .filter_map(|w| w.trim_start_matches('!').strip_prefix("flag:"))
            .collect();
        let mut tried = BTreeSet::new();
        // Every mix of what the map's patches ask, by day, in the evening and at dawn.
        for (mix, hour) in (0..1 << flags.len()).flat_map(|m| [12, 19, 6].map(|h| (m, h))) {
            let mut g = game.clone();
            g.last_inn = ("inn".into(), 9, 4);
            for (i, f) in flags.iter().enumerate() {
                if mix >> i & 1 == 1 {
                    g.flags.insert(f.to_string());
                } else {
                    g.flags.remove(*f);
                }
            }
            g.time.wake(hour);
            if !tried.insert(Field::enter(map, &g, &c).tiles) {
                continue;
            }
            for (at, was) in old.cells().filter(|(_, s)| *s != b'#') {
                let mut g = g.clone();
                (g.map, g.x, g.y) = (map.clone(), at.0, at.1);
                // The glint in the grass was solid until found: nobody has saved on it before.
                if was == b'?' && c.layout.today(SINCE, map, at) == at && !stands(&g, &c) {
                    continue;
                }
                let notes = settle(&mut g, &c);
                assert_eq!(&g.map, map, "{at:?} {flags:?} {mix:b} {hour}h: {notes:?}");
                assert!(stands(&g, &c), "{map} {at:?} {flags:?} {mix:b} {hour}h");
            }
        }
    }
}

/// Who and what stands on the ground, a line each: `kind map at who conditions`. A `chest` is
/// there while its conditions hold. A person is at the first `story` spot of theirs that holds,
/// on whatever map; or else where their `plan` has them at that hour; or else at their `place`.
fn who(c: &Content) -> String {
    let mut out = String::new();
    let mut line = |kind: &str, map: &str, (x, y): Cell, who: &str, when: &[String]| {
        let when = when.join(" ");
        out.push_str(format!("{kind} {map} {x},{y} {who} {when}").trim_end());
        out.push('\n');
    };
    for (id, m) in c.maps.iter().filter(|(_, m)| m.def.generator.is_none()) {
        for h in m
            .def
            .chests
            .iter()
            .filter(|h| !h.hidden || h.look.is_some())
        {
            line("chest", id, h.at, &h.id, &h.when);
        }
        for p in m.def.npcs.iter().filter(|p| !c.npcs[&p.npc].parked) {
            let kind = if p.when.is_empty() { "place" } else { "story" };
            line(kind, id, p.at, &p.npc, &p.when);
        }
    }
    for (id, n) in &c.npcs {
        for s in n.kept_schedule() {
            line("plan", &s.map, s.at, id, &[format!("time:{}", s.time)]);
        }
    }
    out
}

struct Stood<'a> {
    kind: &'a str,
    map: &'a str,
    at: Cell,
    who: &'a str,
    when: Vec<String>,
}

fn stood(v: &Version) -> Vec<Stood<'static>> {
    let read = |l: &'static str| {
        let mut w = l.split(' ');
        let mut next = || w.next().expect("four words");
        let (kind, map, at, who) = (next(), next(), next(), next());
        let (x, y) = at.split_once(',').expect("a cell");
        Stood {
            kind,
            map,
            at: (x.parse().unwrap(), y.parse().unwrap()),
            who,
            when: w.map(str::to_string).collect(),
        }
    };
    v.who.lines().map(read).collect()
}

/// The cells of `map` where somebody or something stood then, in the state of `g`.
fn taken_then(stood: &[Stood], map: &str, g: &GameState, c: &Content) -> BTreeSet<Cell> {
    let holds = |s: &&Stood| g.check_all(&s.when, c);
    let mut out: BTreeSet<Cell> = stood
        .iter()
        .filter(|s| s.kind == "chest" && s.map == map)
        .filter(holds)
        .map(|s| s.at)
        .collect();
    let people: BTreeSet<&str> = stood
        .iter()
        .filter(|s| s.kind != "chest" && s.map == map)
        .map(|s| s.who)
        .collect();
    for who in people {
        let along = c.npcs.get(who).and_then(|n| n.companion.as_ref());
        if along.is_some_and(|m| g.member(m).is_some()) {
            continue;
        }
        let of = |kind| {
            stood
                .iter()
                .find(|s| s.who == who && s.kind == kind && g.check_all(&s.when, c))
        };
        let place = || {
            stood
                .iter()
                .find(|s| s.who == who && s.kind == "place" && s.map == map)
        };
        let spot = of("story").or_else(|| of("plan")).or_else(place);
        out.extend(spot.filter(|s| s.map == map).map(|s| s.at));
    }
    out
}

/// What the story sets one after the other, the later first: no game has the one without the
/// other.
const AFTER: [(&str, &str); 3] = [
    ("flag:massacre", "flag:bedtime"),
    ("flag:saw_family", "flag:massacre"),
    ("flag:farewell", "flag:saw_family"),
];

/// `game` in every state `map` tells apart, for its ground, its chests and its people, then and
/// now: each mix of what their conditions ask, at every time of day. Where they ask more than
/// ten things, none and all of them, and each one and two of them alone set or alone not.
fn states(c: &Content, map: &str, stood: &[Stood], game: &GameState) -> Vec<GameState> {
    let def = &c.maps[map].def;
    let mut who: BTreeSet<&str> = def.npcs.iter().map(|n| n.npc.as_str()).collect();
    let plans = |n: &str| c.npcs[n].kept_schedule().any(|s| s.map == map);
    who.extend(c.npcs.keys().map(|n| n.as_str()).filter(|n| plans(n)));
    let was = stood.iter().filter(|s| s.map == map && s.kind != "chest");
    who.extend(was.map(|s| s.who));
    let spots = c.maps.values().flat_map(|m| &m.def.npcs);
    let mut conditions: Vec<&String> = Vec::new();
    conditions.extend(
        spots
            .filter(|n| who.contains(n.npc.as_str()))
            .flat_map(|n| &n.when),
    );
    conditions.extend(def.patches.iter().flat_map(|p| &p.when));
    conditions.extend(def.patch_sets.iter().flat_map(|p| &p.when));
    conditions.extend(def.chests.iter().flat_map(|h| &h.when));
    let was = stood.iter().filter(|s| s.map == map || who.contains(s.who));
    conditions.extend(was.flat_map(|s| &s.when));
    let mut asked: BTreeSet<String> = conditions
        .iter()
        .flat_map(|w| w.strip_prefix("any:").unwrap_or(w).split('|'))
        .map(|w| w.trim_start_matches('!').to_string())
        .filter(|w| !w.starts_with("time:"))
        .collect();
    asked.extend(def.levers.iter().map(|l| format!("flag:{}", l.flag)));
    asked.extend(
        def.secrets
            .iter()
            .map(|s| format!("flag:{}", found_flag(map, &s.id))),
    );
    let asked: Vec<String> = asked.into_iter().collect();
    let n = asked.len();
    let all: u64 = (1 << n) - 1;
    let mixes: BTreeSet<u64> = if n <= 10 {
        (0..=all).collect()
    } else {
        let two = (0..n).flat_map(|i| (i..n).map(move |j| 1 << i | 1 << j));
        two.flat_map(|m| [m, all ^ m]).chain([0, all]).collect()
    };
    let mut out = Vec::new();
    for mix in mixes {
        let on = |w: &str| {
            let i = asked.iter().position(|a| a == w);
            i.is_none_or(|i| mix >> i & 1 == 1)
        };
        if AFTER
            .iter()
            .any(|(late, soon)| asked.iter().any(|a| a == late) && on(late) && !on(soon))
        {
            continue;
        }
        let mut g = game.clone();
        g.map = map.to_string();
        for (i, what) in asked.iter().enumerate() {
            let on = mix >> i & 1 == 1;
            match what.split_once(':').expect("a condition") {
                ("flag", f) if on => {
                    g.flags.insert(f.to_string());
                }
                ("flag", f) => {
                    g.flags.remove(f);
                }
                ("item", i) => {
                    g.inventory.remove(i);
                    if on {
                        g.add_item(i, 1);
                    }
                }
                ("party", m) => {
                    assert!(g.member(m).is_some(), "the game has {m} along");
                    if !on {
                        g.party.retain(|p| p.id != m);
                    }
                }
                _ => panic!("{map}: {what}: how is it set?"),
            }
        }
        for hour in [6, 12, 18, 22] {
            let mut g = g.clone();
            g.time.wake(hour);
            out.push(g);
        }
    }
    out
}

/// What is in the way of a party at `at`: the ground, a person or a chest.
fn in_the_way(f: &Field, c: &Content, g: &GameState, (x, y): Cell) -> Option<String> {
    if !c.walk_at(|x, y| f.tile(x, y), x, y) {
        return Some("is no ground".into());
    }
    match f.npc_at(x, y) {
        Some(i) => Some(format!("is on {}", f.npcs[i].npc)),
        None => (!f.walkable(x, y, c, g)).then(|| "is on a chest".into()),
    }
}

/// Every cell where a game of `v` could be saved, in every state of its map: how many there
/// are, and a line for each that does not wake on free ground of the same map. Off the maps
/// where the chapter does not begin again, everybody wakes where it does.
fn in_somebodys_place(c: &Content, v: &Version, only: &[&str]) -> (usize, Vec<String>) {
    let stood = stood(v);
    let mut game = saves(c)
        .into_iter()
        .map(|(_, g)| g)
        .find(|g| g.member("mira").is_some())
        .expect("a game with Mira");
    game.layout = v.layout;
    let (mut cells, mut out) = (0, BTreeSet::new());
    let mut again = None;
    for (id, old) in &drawn(v.maps) {
        if !only.is_empty() && !only.contains(&id.as_str()) {
            continue;
        }
        let saved: Vec<(Cell, u8)> = old.cells().filter(|(_, s)| *s != b'#').collect();
        cells += saved.len();
        if let Some(r) = c.restart_for(v.layout, id, &game.flags) {
            let mut g = game.clone();
            (g.map, (g.x, g.y)) = (id.clone(), saved[0].0);
            settle(&mut g, c);
            assert_eq!((&g.map, g.x, g.y), (&r.to.0, r.to.1, r.to.2), "from {id}");
            again = Some(&r.to);
            continue;
        }
        // The table moves whoever it names, and `settle` goes by it.
        for &(at, _) in &saved {
            let to = c.layout.today(v.layout, id, at);
            if to != at {
                let mut g = game.clone();
                (g.map, (g.x, g.y)) = (id.clone(), at);
                settle(&mut g, c);
                if (&g.map, (g.x, g.y)) != (id, to) {
                    out.insert(format!("{id} {at:?} -> {to:?}: wakes on {}", g.map));
                }
            }
        }
        let mut seen = BTreeSet::new();
        for g in states(c, id, &stood, &game) {
            let f = Field::enter(id, &g, c);
            let then = taken_then(&stood, id, &g, c);
            let people: Vec<Cell> = f.npcs.iter().map(|n| (n.x, n.y)).collect();
            let chests: Vec<Cell> = f.chests.iter().map(|h| h.at).collect();
            if !seen.insert((f.tiles.clone(), people, chests, then.clone())) {
                continue;
            }
            for &(at, was) in saved.iter().filter(|(at, _)| !then.contains(at)) {
                let to = c.layout.today(v.layout, id, at);
                let Some(what) = in_the_way(&f, c, &g, to) else {
                    continue;
                };
                // Ground that comes and goes, as it did: nobody has saved there while away.
                if to == at && matches!(was, b'?' | b'!') && what == "is no ground" {
                    continue;
                }
                out.insert(format!("{id} {at:?} -> {to:?}: {what}"));
            }
        }
    }
    if let Some((map, x, y)) = again {
        for g in states(c, map, &[], &game) {
            let f = Field::enter(map, &g, c);
            if let Some(what) = in_the_way(&f, c, &g, (*x, *y)) {
                out.insert(format!("{map} ({x}, {y}), where all begin again: {what}"));
            }
        }
    }
    (cells, out.into_iter().collect())
}

#[test]
fn nobody_of_0_1_3_wakes_on_somebody_or_something() {
    let (c, _) = load(|_, t| t.to_string());
    let (cells, wrong) = in_somebodys_place(&c, &V0_1_3, &[]);
    println!("0.1.3: {cells} cells");
    assert!(cells > 30_000, "{cells}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn nobody_of_0_1_2_1_wakes_on_somebody_or_something() {
    let real = load(|_, t| t.to_string());
    let lost = lost_since(&real, &V0_1_2_1);
    assert!(lost.is_empty(), "{}", lost.join("\n"));
    let (cells, wrong) = in_somebodys_place(&real.0, &V0_1_2_1, &[]);
    println!("0.1.2.1: {cells} cells");
    assert!(cells > 30_000, "{cells}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The shell of the island: whoever comes from before it moves off its cell, from whatever layout
/// the island has had, and whoever has found it since may stand there.
#[test]
fn only_who_saved_before_the_shell_moves_off_its_cell() {
    let (c, _) = load(|_, t| t.to_string());
    for since in 0..=c.layout.layout {
        let to = if since < SINCE { (34, 22) } else { (34, 21) };
        assert_eq!(c.layout.today(since, "saltmere", (34, 21)), to, "{since}");
    }
}

/// Without their rows, the cells taken since are told, each with who or what is there now.
#[test]
fn a_cell_taken_since_without_a_move_is_told() {
    let rows = [
        ("brannock_house", "[9, 4, 9, 4]"),
        ("rook_house", "[6, 4, 6, 4]"),
        ("saltmere", "[34, 21, 34, 21]"),
    ];
    let (c, _) = load(|p, t| {
        let mut t = t.to_string();
        if p == "data/save_moves.toml" {
            for (map, from) in rows {
                let row = format!("[[move]]\nmap = \"{map}\"\nfrom = {from}\n");
                let (before, after) = t.split_once(&row).expect("its row");
                let (_, rest) = after.split_once("\n\n").expect("the next");
                t = format!("{before}{rest}");
            }
        }
        t
    });
    let maps = rows.map(|(map, _)| map);
    assert_eq!(
        in_somebodys_place(&c, &V0_1_3, &maps).1,
        [
            "brannock_house (9, 4) -> (9, 4): is on choppina",
            "rook_house (6, 4) -> (6, 4): is on grumbolt",
        ]
    );
    assert_eq!(
        in_somebodys_place(&c, &V0_1_2_1, &maps).1,
        ["saltmere (34, 21) -> (34, 21): is no ground"]
    );
}

/// Every file under `dir` that is text, by its path from `root`.
fn files(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files(&p, root, out);
        } else if let Ok(t) = std::fs::read_to_string(&p) {
            let name = p.strip_prefix(root).unwrap().to_str().unwrap();
            out.push((name.to_string(), t));
        }
    }
}

/// Writes the two fixtures of a version from its own data, taken from its tag:
/// `git archive v0.1.3 data assets | tar -x -C DIR`, then
/// `FROM=DIR MAPS=file WHO=file cargo test --test kept_places -- --ignored`.
#[test]
#[ignore = "writes the fixtures of an old version"]
fn write_the_census() {
    let var = |name| std::env::var(name).unwrap_or_else(|_| panic!("{name}: see above"));
    let root = PathBuf::from(var("FROM"));
    let mut found = Vec::new();
    files(&root, &root, &mut found);
    let (c, texts) = read(found);
    let maps = census(&grounds(&c, &ways_in(&c, &texts)));
    std::fs::write(var("MAPS"), maps).unwrap();
    std::fs::write(var("WHO"), who(&c)).unwrap();
}
