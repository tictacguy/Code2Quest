//! A player's hands for the tests that play the game: keys in, frames ticked, and the
//! walking, talking and saving built on them. Each test file uses the part it needs.
#![allow(dead_code)]

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, Session, demo, title};
use code2quest::content::ItemKind;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::rng::Rng;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Where a game saved on the island before the lighthouse was built anew wakes today. Written
/// by hand, not read from the table of moves: a wrong row there has to fail. On any map that is
/// not listed the game stays where it was.
pub fn island_today(map: &str, was: (i32, i32)) -> (i32, i32) {
    match map {
        "lighthouse" => (6, 2),
        "lighthouse_upstairs" | "lighthouse_parents" | "lighthouse_gran" => (8, 4),
        "lighthouse_attic" => (7, 4),
        _ => was,
    }
}

pub fn boot(dir: &TempDir) -> App {
    App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"))
}

pub fn top(app: &App) -> &'static str {
    match app.stack.last() {
        Some(Mode::Title(_)) => "title",
        Some(Mode::Create(_)) => "create",
        Some(Mode::Slots(_)) => "slots",
        Some(Mode::Explore) => "explore",
        Some(Mode::Talk(_)) => "talk",
        Some(Mode::Menu(_)) => "menu",
        Some(Mode::Shop(_)) => "shop",
        Some(Mode::Prompt(_)) => "prompt",
        Some(Mode::Battle(_)) => "battle",
        Some(Mode::Card(_)) => "card",
        Some(Mode::Settings(_)) => "settings",
        Some(Mode::AiSettings(_)) => "ai settings",
        Some(Mode::Controls(_)) => "controls",
        None => "none",
    }
}

pub fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

/// Read through whatever is being said until the map has the player again.
pub fn settle(app: &mut App) {
    settle_reading(app, false);
}

/// `settle`, and with `read` everything said along the way is returned.
pub fn settle_reading(app: &mut App, read: bool) -> String {
    let mut seen = String::new();
    for i in 0..3000 {
        let walking = app.session.as_ref().is_some_and(|s| s.walk.is_some());
        match top(app) {
            "explore" if !walking && !app.closing() => return seen,
            "explore" => {}
            "talk" if read => {
                seen.push_str(&demo::said(app));
                seen.push('\n');
                app.press(Act::Confirm);
            }
            // A thief may have run off with Attack: now and then, the last command, Defend.
            "battle" if i % 8 == 7 => {
                for _ in 0..3 {
                    app.press(Act::Down);
                }
                app.press(Act::Confirm);
            }
            // Dialogue moves on, and a random encounter is fought with the first command.
            "talk" | "card" | "prompt" | "battle" => app.press(Act::Confirm),
            // The opening asks for the hero inside its frames: every default, and the name
            // field takes typed text, so it needs a real Enter key.
            "create" => app.key(KeyEvent::from(KeyCode::Enter)),
            other => panic!("unexpected screen while settling: {other}"),
        }
        ticks(app, 4);
    }
    panic!("the game never handed control back");
}

pub fn pos(app: &App) -> (i32, i32) {
    let s = app.session.as_ref().unwrap();
    (s.g.x, s.g.y)
}

/// The first step on a shortest walkable path from the player to any goal tile.
pub fn first_step(app: &App, goals: &[(i32, i32)]) -> Option<Dir> {
    first_step_around(app, goals, &[])
}

/// The same, on a path that keeps off the tiles in `avoid`.
pub fn first_step_around(app: &App, goals: &[(i32, i32)], avoid: &[(i32, i32)]) -> Option<Dir> {
    let s = app.session.as_ref().unwrap();
    let content = &app.ctx.content;
    let start = (s.g.x, s.g.y);
    let mut came: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut q = VecDeque::from([start]);
    came.insert(start, start);
    while let Some(p) = q.pop_front() {
        if goals.contains(&p) {
            let mut cur = p;
            while came[&cur] != start {
                cur = came[&cur];
            }
            return [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                .into_iter()
                .find(|d| (start.0 + d.delta().0, start.1 + d.delta().1) == cur);
        }
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let n = (p.0 + d.delta().0, p.1 + d.delta().1);
            if !came.contains_key(&n)
                && !avoid.contains(&n)
                && s.field.walkable(n.0, n.1, content, &s.g)
                && s.field.joined(content, p, n)
            {
                came.insert(n, p);
                q.push_back(n);
            }
        }
    }
    None
}

pub fn act_for(d: Dir) -> Act {
    match d {
        Dir::Up => Act::Up,
        Dir::Down => Act::Down,
        Dir::Left => Act::Left,
        Dir::Right => Act::Right,
    }
}

/// Walk to one of the goal tiles with the arrow keys. Returns false if there is no way.
/// The goals are tiles of the map the walk starts on: when a warp or a scene takes the party
/// to another map on the way, the walk is over and returns true, and the caller checks where
/// the party went.
pub fn walk_to(app: &mut App, goals: &[(i32, i32)]) -> bool {
    walk_around(app, goals, &[])
}

/// The same, keeping off the tiles in `avoid`.
pub fn walk_around(app: &mut App, goals: &[(i32, i32)], avoid: &[(i32, i32)]) -> bool {
    settle(app);
    let map = app.session.as_ref().unwrap().g.map.clone();
    for _ in 0..400 {
        settle(app);
        if goals.contains(&pos(app)) || app.session.as_ref().unwrap().g.map != map {
            return true;
        }
        let Some(d) = first_step_around(app, goals, avoid) else {
            return false;
        };
        app.press(act_for(d));
        ticks(app, 7);
    }
    false
}

/// Where the party can stand to talk to someone at `t`, and which way it faces from there:
/// the tiles beside them, and the ones across a shop counter.
pub fn spots_to_talk(app: &App, t: (i32, i32)) -> Vec<((i32, i32), Dir)> {
    let field = &app.session.as_ref().unwrap().field;
    let mut spots = Vec::new();
    for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
        let (dx, dy) = d.delta();
        let near = (t.0 - dx, t.1 - dy);
        spots.push((near, d));
        if field
            .tile(near.0, near.1)
            .is_some_and(|i| app.ctx.content.tile(i).counter)
        {
            spots.push(((near.0 - dx, near.1 - dy), d));
        }
    }
    spots
}

/// Walk up to someone, face them and press confirm.
pub fn talk_to(app: &mut App, npc: &str) {
    for _ in 0..20 {
        settle(app);
        let s = app.session.as_ref().unwrap();
        let n = s
            .field
            .npcs
            .iter()
            .find(|n| n.npc == npc)
            .unwrap_or_else(|| panic!("{npc} is not here"));
        let (nx, ny) = (n.x, n.y);
        let spots = spots_to_talk(app, (nx, ny));
        let beside: Vec<(i32, i32)> = spots.iter().map(|(at, _)| *at).collect();
        if walk_to(app, &beside) {
            let here = pos(app);
            let d = spots.iter().find(|(at, _)| *at == here).map(|(_, d)| *d);
            let still_there = app
                .session
                .as_ref()
                .unwrap()
                .field
                .npcs
                .iter()
                .any(|n| n.npc == npc && (n.x, n.y) == (nx, ny));
            if let (Some(d), true) = (d, still_there) {
                app.press(act_for(d));
                ticks(app, 2);
                app.press(Act::Confirm);
                ticks(app, 2);
                if top(app) == "talk" {
                    settle(app);
                    return;
                }
            }
        }
        // They wandered off; try again.
        ticks(app, 30);
    }
    panic!("could not reach {npc}");
}

/// Walk onto the warp that leads to another map.
pub fn enter(app: &mut App, to: &str) {
    let warps: Vec<(i32, i32)> = {
        let s = app.session.as_ref().unwrap();
        app.ctx
            .content
            .map(&s.g.map)
            .def
            .warps
            .iter()
            .filter(|w| w.to == to)
            .map(|w| w.at)
            .collect()
    };
    assert!(!warps.is_empty(), "no way to {to} from here");
    // Warp tiles are often doors, so aim for the tile in front and then step in.
    for _ in 0..4 {
        settle(app);
        if app.session.as_ref().unwrap().g.map == to {
            return;
        }
        let mut goals = warps.clone();
        let s = app.session.as_ref().unwrap();
        for &(x, y) in &warps {
            // A stair is entered by one side only.
            let around = [(x, y + 1), (x, y - 1), (x - 1, y), (x + 1, y)];
            let joined = |n: &(i32, i32)| s.field.joined(&app.ctx.content, *n, (x, y));
            goals.extend(around.into_iter().filter(joined));
        }
        if !walk_to(app, &goals) {
            let s = app.session.as_ref().unwrap();
            let npcs: Vec<_> = s.field.npcs.iter().map(|n| (&n.npc, n.x, n.y)).collect();
            panic!(
                "cannot reach the way to {to} from {:?} on {}; path: {:?}; npcs {npcs:?}; top {}",
                (s.g.x, s.g.y),
                s.g.map,
                first_step(app, &goals).map(|d| format!("{d:?}")),
                top(app)
            );
        }
        let (x, y) = pos(app);
        if let Some(d) = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
            .into_iter()
            .find(|d| warps.contains(&(x + d.delta().0, y + d.delta().1)))
        {
            app.press(act_for(d));
            ticks(app, 8);
        }
    }
    settle(app);
    assert_eq!(app.session.as_ref().unwrap().g.map, to);
}

/// Walk beside a tile, face it and press Confirm, then read through what it says.
pub fn use_at(app: &mut App, t: (i32, i32)) {
    face_and_use(app, t);
    settle(app);
}

/// Walk up to a tile, face it and press confirm, leaving whatever starts there running.
pub fn face_and_use(app: &mut App, t: (i32, i32)) {
    let beside = [
        (t.0, t.1 + 1),
        (t.0, t.1 - 1),
        (t.0 - 1, t.1),
        (t.0 + 1, t.1),
    ];
    assert!(walk_to(app, &beside), "no way to {t:?}");
    let (x, y) = pos(app);
    let d = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
        .into_iter()
        .find(|d| (x + d.delta().0, y + d.delta().1) == t)
        .unwrap();
    app.press(act_for(d));
    ticks(app, 2);
    app.press(Act::Confirm);
    ticks(app, 2);
}

/// Walk to a tile on the edge of the map and step off it.
pub fn leave_by(app: &mut App, edge: (i32, i32), d: Act) {
    assert!(walk_to(app, &[edge]), "no way to {edge:?}");
    app.press(d);
    ticks(app, 8);
    settle(app);
}

/// The seed the played games use instead of the clock's.
pub const SEED: u64 = 2026;

/// A new game takes its seed from the clock, so random battles, and how they end, change from
/// one run to the next. Right after the game begins, the same game again with a fixed seed:
/// the main random stream and the session's own are drawn from it.
pub fn fix_seed(app: &mut App) {
    let mut g = app.session.take().expect("a game").g;
    g.seed = SEED;
    g.rng = Rng::derive(SEED, "main");
    app.session = Some(Session::new(g, &app.ctx.content));
}

pub fn gold(app: &App) -> u32 {
    app.session.as_ref().unwrap().g.gold
}

pub fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

/// Quit and start again: the game kept in `slot`, on the map and past its first words.
pub fn reopen(app: App, dir: &TempDir, slot: i64) -> App {
    drop(app);
    let mut app = boot(dir);
    title::load(&mut app, slot).expect("the save loads");
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    settle(&mut app);
    app
}

pub fn map_id(app: &App) -> &str {
    &app.session.as_ref().unwrap().g.map
}

pub fn has(app: &App, item: &str) -> bool {
    app.session.as_ref().unwrap().g.count(item) > 0
}

pub fn with_mira(app: &App) -> bool {
    app.session.as_ref().unwrap().g.member("mira").is_some()
}

/// Strong enough to win by pressing Confirm, and left alone by random monsters: the chapter's
/// story is on trial here, not its balance.
pub fn toughen(app: &mut App) {
    let content = &app.ctx.content;
    let g = &mut app.session.as_mut().unwrap().g;
    g.award_xp(500_000, content);
    g.apply_all(&["heal".to_string()], content);
    g.repel_steps = 100_000;
}

/// Walk off the map by its top or bottom edge, wherever that can be done.
pub fn go_out(app: &mut App, d: Dir, to: &str) {
    settle(app);
    let edge: Vec<(i32, i32)> = {
        let s = app.session.as_ref().unwrap();
        let y = if d == Dir::Up { 0 } else { s.field.height - 1 };
        (0..s.field.width)
            .map(|x| (x, y))
            .filter(|&(x, y)| s.field.walkable(x, y, &app.ctx.content, &s.g))
            .collect()
    };
    assert!(walk_to(app, &edge), "no way out of {}", map_id(app));
    app.press(act_for(d));
    ticks(app, 8);
    settle(app);
    assert_eq!(map_id(app), to);
}

/// The tiles of the map whose trigger plays a scene.
pub fn triggers_for(app: &App, scene: &str) -> Vec<(i32, i32)> {
    let s = app.session.as_ref().unwrap();
    let triggers = &app.ctx.content.map(&s.g.map).def.triggers;
    triggers
        .iter()
        .filter(|t| t.scene == scene)
        .flat_map(|t| t.at.clone())
        .collect()
}

/// Walk onto the trigger of the map that plays a scene, and read through it.
pub fn set_off(app: &mut App, scene: &str) {
    settle(app);
    let cells = triggers_for(app, scene);
    assert!(!cells.is_empty(), "{} never plays {scene}", map_id(app));
    assert!(walk_to(app, &cells), "no way to {scene}: {cells:?}");
    settle(app);
}

/// Where the map has something to examine that plays a scene.
pub fn signs_for(app: &App, scene: &str) -> Vec<(i32, i32)> {
    let s = app.session.as_ref().unwrap();
    let signs = &app.ctx.content.map(&s.g.map).def.signs;
    signs
        .iter()
        .filter(|x| x.scene.as_deref() == Some(scene))
        .map(|x| x.at)
        .collect()
}

/// Use a key item from the bag, as a player does: the Items page, its last tab, Confirm.
pub fn use_key_item(app: &mut App, item: &str) {
    settle(app);
    let place = {
        let content = &app.ctx.content;
        let mut keys: Vec<(bool, &str, &str)> = app
            .session
            .as_ref()
            .unwrap()
            .g
            .inventory
            .keys()
            .map(|i| (i, content.item(i)))
            .filter(|(_, d)| matches!(d.kind, ItemKind::Key | ItemKind::Collectible))
            .map(|(i, d)| (d.kind == ItemKind::Key, d.name.as_str(), i.as_str()))
            .collect();
        keys.sort();
        keys.iter()
            .position(|k| k.2 == item)
            .unwrap_or_else(|| panic!("no {item} in the bag"))
    };
    app.press(Act::Inventory);
    ticks(app, 2);
    assert_eq!(top(app), "menu");
    for _ in 0..2 {
        app.press(Act::Right);
    }
    for _ in 0..place {
        app.press(Act::Down);
    }
    app.press(Act::Confirm);
    ticks(app, 2);
    for _ in 0..4 {
        if top(app) == "menu" {
            app.press(Act::Cancel);
            ticks(app, 2);
        }
    }
    settle(app);
}

/// A game that has just landed on the Coast, through the scene of the boat.
pub fn landed(dir: &TempDir) -> App {
    let mut app = new_game(dir);
    fix_seed(&mut app);
    for f in ["massacre", "grandpa_clothes", "take_boat"] {
        app.session.as_mut().unwrap().g.flags.insert(f.into());
    }
    let boat = Talk::scene(&mut app, "launch");
    app.queue.push(Mode::Talk(Box::new(boat)));
    ticks(&mut app, 2);
    settle(&mut app);
    assert_eq!(map_id(&app), "coast");
    toughen(&mut app);
    app
}

pub fn new_game(dir: &TempDir) -> App {
    let mut app = boot(dir);
    assert_eq!(top(&app), "title");
    app.press(Act::Confirm);
    settle(&mut app);
    app
}
