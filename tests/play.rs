//! Plays the opening of the game through the real interface, the way a player would: keys
//! in, frames ticked, no shortcuts into the game state. Then saves, quits and loads again.

use code2quest::app::{App, Ctx, Mode, title};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::render::term::{Caps, ColorMode};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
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

fn boot(dir: &TempDir) -> App {
    let caps = Caps {
        color: ColorMode::TrueColor,
        unicode: true,
    };
    App::new(Ctx::boot(caps, Some(dir.0.clone())).expect("content loads"))
}

fn top(app: &App) -> &'static str {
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
        None => "none",
    }
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

/// Read through whatever is being said until the map has the player again.
fn settle(app: &mut App) {
    for _ in 0..3000 {
        let walking = app.session.as_ref().is_some_and(|s| s.walk.is_some());
        match top(app) {
            "explore" if !walking => return,
            "explore" => {}
            // Dialogue moves on, and a random encounter is fought with the first command.
            "talk" | "card" | "prompt" | "battle" => app.press(Act::Confirm),
            other => panic!("unexpected screen while settling: {other}"),
        }
        ticks(app, 4);
    }
    panic!("the game never handed control back");
}

fn pos(app: &App) -> (i32, i32) {
    let s = app.session.as_ref().unwrap();
    (s.g.x, s.g.y)
}

/// The first step on a shortest walkable path from the player to any goal tile.
fn first_step(app: &App, goals: &[(i32, i32)]) -> Option<Dir> {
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
            if !came.contains_key(&n) && s.field.walkable(n.0, n.1, content, &s.g) {
                came.insert(n, p);
                q.push_back(n);
            }
        }
    }
    None
}

fn act_for(d: Dir) -> Act {
    match d {
        Dir::Up => Act::Up,
        Dir::Down => Act::Down,
        Dir::Left => Act::Left,
        Dir::Right => Act::Right,
    }
}

/// Walk to one of the goal tiles with the arrow keys. Returns false if there is no way.
fn walk_to(app: &mut App, goals: &[(i32, i32)]) -> bool {
    for _ in 0..400 {
        settle(app);
        if goals.contains(&pos(app)) {
            return true;
        }
        let Some(d) = first_step(app, goals) else {
            return false;
        };
        app.press(act_for(d));
        ticks(app, 7);
    }
    false
}

/// Walk up to someone, face them and press confirm.
fn talk_to(app: &mut App, npc: &str) {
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
        let beside = [(nx, ny + 1), (nx, ny - 1), (nx - 1, ny), (nx + 1, ny)];
        if walk_to(app, &beside) {
            let (x, y) = pos(app);
            let d = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                .into_iter()
                .find(|d| (x + d.delta().0, y + d.delta().1) == (nx, ny));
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
fn enter(app: &mut App, to: &str) {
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
        for &(x, y) in &warps {
            goals.extend([(x, y + 1), (x, y - 1), (x - 1, y), (x + 1, y)]);
        }
        assert!(walk_to(app, &goals), "cannot reach the way to {to}");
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

fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

#[test]
fn the_prologue_plays_through_and_the_game_saves_and_loads() {
    let dir = TempDir::new("play");
    let mut app = boot(&dir);
    assert_eq!(top(&app), "title");

    // A new hero, taking every default the creation screen offers.
    let c = title::Create::new(&app);
    app.stack = vec![Mode::Create(Box::new(c))];
    // The name field takes typed text, so it needs a real Enter key.
    app.key(KeyEvent::from(KeyCode::Enter));
    for _ in 0..40 {
        if top(&app) != "create" {
            break;
        }
        app.press(Act::Confirm);
        ticks(&mut app, 2);
    }
    assert_ne!(top(&app), "create", "creation finishes");
    settle(&mut app);
    assert_eq!(app.session.as_ref().unwrap().g.map, "saltmere");

    // Leaving too early is refused...
    assert!(!flag(&app, "gran_blessing"));
    talk_to(&mut app, "gran_ottilie");
    assert!(flag(&app, "gran_blessing"), "Gran gives her blessing");

    // ...and with her blessing, the shore path brings the surge and a new land.
    assert!(walk_to(&mut app, &[(8, 13)]), "the shore path is reachable");
    settle(&mut app);
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.map, "vale");
    assert!(flag(&app, "left_saltmere"));
    assert!(
        flag(&app, "woke_in_vale"),
        "the waking scene played after the warp"
    );

    // Into the village, through Elder Hal's door, and the main quest begins.
    enter(&mut app, "thornwick");
    enter(&mut app, "hal_house");
    talk_to(&mut app, "hal");
    assert!(flag(&app, "met_hal"));
    let g = &app.session.as_ref().unwrap().g;
    assert!(
        g.quests.contains_key("sunken_archive"),
        "Hal starts the main quest"
    );

    // The map change autosaved; a manual save goes to slot 1.
    let store = app.ctx.store.as_ref().unwrap();
    assert!(
        store.load(0).unwrap().is_some(),
        "autosave after changing map"
    );
    code2quest::app::menu::save_to(&mut app, 1);
    let saved = app.session.as_ref().unwrap().g.clone();

    // A fresh start of the program finds the save and continues from it.
    drop(app);
    let mut app = boot(&dir);
    title::load(&mut app, 1).expect("slot 1 loads");
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.map, saved.map);
    assert_eq!((s.g.x, s.g.y), (saved.x, saved.y));
    assert_eq!(s.g.flags, saved.flags);
    assert_eq!(s.g.party.len(), saved.party.len());
    assert_eq!(s.g.runes, saved.runes);
}

#[test]
fn a_battle_is_fought_and_won_from_the_menus() {
    let dir = TempDir::new("battle");
    let mut app = boot(&dir);
    let c = title::Create::new(&app);
    app.stack = vec![Mode::Create(Box::new(c))];
    app.key(KeyEvent::from(KeyCode::Enter));
    for _ in 0..40 {
        if top(&app) != "create" {
            break;
        }
        app.press(Act::Confirm);
        ticks(&mut app, 2);
    }
    settle(&mut app);
    let (xp0, gold0) = {
        let g = &app.session.as_ref().unwrap().g;
        (g.party[0].xp, g.gold)
    };

    app.start_battle(vec!["bramblehog".into()], None, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    assert_eq!(top(&app), "battle");
    // Fight, first target, confirm; then read the results. Over and over until it ends.
    for _ in 0..2000 {
        if top(&app) != "battle" {
            break;
        }
        app.press(Act::Confirm);
        ticks(&mut app, 6);
    }
    settle(&mut app);
    let g = &app.session.as_ref().unwrap().g;
    assert!(g.party[0].xp > xp0, "experience for the win");
    assert!(g.gold > gold0, "gold for the win");
    assert!(
        g.bestiary.contains_key("bramblehog"),
        "the bestiary remembers the enemy"
    );
}
