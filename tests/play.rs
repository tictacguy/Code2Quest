//! Plays the opening of the game through the real interface, the way a player would: keys
//! in, frames ticked, no shortcuts into the game state. Then saves, quits and loads again.

use code2quest::ai::{AiConfig, AiError, Prompt, Provider, provider::Health};
use code2quest::app::talk::Talk;
use code2quest::app::{App, BATTLE_FADE_OUT_FRAMES, Ctx, Mode, Session, ai::AiHost, demo, title};
use code2quest::content::ItemKind;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::rng::Rng;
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
    App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"))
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
        Some(Mode::AiSettings(_)) => "ai settings",
        Some(Mode::Controls(_)) => "controls",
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
    settle_reading(app, false);
}

/// `settle`, and with `read` everything said along the way is returned.
fn settle_reading(app: &mut App, read: bool) -> String {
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
            // Dialogue moves on, and a random encounter is fought with the first command.
            // Now and then with Defend instead, three rows down: a boss may have stolen Fight.
            "battle" if i % 8 == 7 => {
                for _ in 0..3 {
                    app.press(Act::Down);
                }
                app.press(Act::Confirm);
            }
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

fn pos(app: &App) -> (i32, i32) {
    let s = app.session.as_ref().unwrap();
    (s.g.x, s.g.y)
}

/// The first step on a shortest walkable path from the player to any goal tile.
fn first_step(app: &App, goals: &[(i32, i32)]) -> Option<Dir> {
    first_step_around(app, goals, &[])
}

/// The same, on a path that keeps off the tiles in `avoid`.
fn first_step_around(app: &App, goals: &[(i32, i32)], avoid: &[(i32, i32)]) -> Option<Dir> {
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
            {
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
/// The goals are tiles of the map the walk starts on: when a warp or a scene takes the party
/// to another map on the way, the walk is over and returns true, and the caller checks where
/// the party went.
fn walk_to(app: &mut App, goals: &[(i32, i32)]) -> bool {
    walk_around(app, goals, &[])
}

/// The same, keeping off the tiles in `avoid`.
fn walk_around(app: &mut App, goals: &[(i32, i32)], avoid: &[(i32, i32)]) -> bool {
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
fn spots_to_talk(app: &App, t: (i32, i32)) -> Vec<((i32, i32), Dir)> {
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
fn use_at(app: &mut App, t: (i32, i32)) {
    face_and_use(app, t);
    settle(app);
}

/// Walk up to a tile, face it and press confirm, leaving whatever starts there running.
fn face_and_use(app: &mut App, t: (i32, i32)) {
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
fn leave_by(app: &mut App, edge: (i32, i32), d: Act) {
    assert!(walk_to(app, &[edge]), "no way to {edge:?}");
    app.press(d);
    ticks(app, 8);
    settle(app);
}

/// The seed the played games use instead of the clock's.
const SEED: u64 = 2026;

/// A new game takes its seed from the clock, so random battles, and how they end, change from
/// one run to the next. Right after the game begins, the same game again with a fixed seed:
/// the main random stream and the session's own are drawn from it.
fn fix_seed(app: &mut App) {
    let mut g = app.session.take().expect("a game").g;
    g.seed = SEED;
    g.rng = Rng::derive(SEED, "main");
    app.session = Some(Session::new(g, &app.ctx.content));
}

/// Where the map's top edge can be walked off: the first cell of its top row the party can
/// stand on.
fn top_way_out(app: &App) -> (i32, i32) {
    let s = app.session.as_ref().unwrap();
    (0..s.field.width)
        .map(|x| (x, 0))
        .find(|&(x, y)| s.field.walkable(x, y, &app.ctx.content, &s.g))
        .unwrap_or_else(|| panic!("no way out at the top of {}", s.g.map))
}

/// Game minutes since day 1.
fn minute(app: &App) -> u64 {
    app.session.as_ref().unwrap().g.time.0
}

/// Whether the hero still wears the plain sprite rather than their class's clothes.
fn plain(app: &App) -> bool {
    app.session.as_ref().unwrap().g.party[0].sprite == code2quest::content::HERO_SPRITE
}

/// Whether game time moves while the party stands on the map.
fn clock_runs(app: &mut App) -> bool {
    let before = minute(app);
    ticks(app, 600);
    minute(app) > before
}

fn gold(app: &App) -> u32 {
    app.session.as_ref().unwrap().g.gold
}

fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

/// The day on Saltmere, from anywhere on the island to the boat: the visits, Gran sending the
/// hero to bed, the night, the kitchen the morning after, and Grandpa's room, which holds the
/// hero until the wardrobe.
fn the_island_day(app: &mut App) {
    enter(app, "lighthouse");
    talk_to(app, "mother");
    // Gran's first chat leaves the party with her three runes and their codex pages, and names
    // only the runes it did not know: a new game learned them all in the opening frames.
    let s = app.session.as_mut().unwrap();
    let knew = s.g.runes.len();
    s.log.clear();
    talk_to(app, "gran");
    let s = app.session.as_ref().unwrap();
    let learned = s
        .log
        .iter()
        .filter(|l| l.starts_with("You learned the rune"))
        .count();
    assert_eq!(learned, 3 - knew, "{:?}", s.log);
    for r in ["ignis", "aqua", "vita"] {
        assert!(s.g.runes.contains(r), "{r} after Gran");
    }
    for l in ["first_runes", "saltmere"] {
        assert!(s.g.lore.contains(l), "codex {l} after Gran");
    }
    assert!(!flag(app, "bedtime"), "not before the day's visits");
    leave_by(app, (4, 6), Act::Down);
    talk_to(app, "father");
    use_at(app, (15, 24));
    enter(app, "lighthouse");
    talk_to(app, "gran");
    assert!(flag(app, "bedtime"), "Gran sends the hero to bed");
    // A new game's clock stands still all day; a save from before the island runs its own
    // until the night.
    if flag(app, "clock_still") {
        let t = code2quest::game::GameTime(minute(app));
        assert_eq!(
            (t.hour(), t.minute()),
            (20, 0),
            "evening as Gran says the day is done"
        );
        assert!(!clock_runs(app), "on the island the clock stays still");
    } else {
        assert!(
            clock_runs(app),
            "a save's clock keeps running into the evening"
        );
    }
    the_night_and_the_morning_after(app);
}

/// From the evening to the boat: the night in the hero's bed, the kitchen, Grandpa's room and
/// his clothes. Ends in Gran's room, in front of Grandpa's door, with the boat in mind.
fn the_night_and_the_morning_after(app: &mut App) {
    enter(app, "lighthouse_upstairs");
    use_at(app, (3, 5));
    assert!(flag(app, "massacre"));
    // Nothing from the day's news reaches the island overnight.
    let s = app.session.as_ref().unwrap();
    assert!(
        !s.log.iter().any(|l| l.starts_with("News:")),
        "no news the morning after: {:?}",
        s.log
    );
    let t = code2quest::game::GameTime(minute(app));
    assert_eq!((t.hour(), t.minute()), (6, 0), "six in the morning");
    assert!(!clock_runs(app), "the morning after, the clock stays still");

    // Down to the kitchen first: the frame of the morning, and the hero is back where the
    // stairs come down.
    enter(app, "lighthouse");
    assert!(!flag(app, "saw_family"), "nothing seen from the stairs");
    app.press(Act::Down);
    ticks(app, 8);
    settle(app);
    assert!(flag(app, "saw_family"), "the kitchen");
    let s = app.session.as_ref().unwrap();
    assert_eq!((s.g.map.as_str(), s.g.x, s.g.y), ("lighthouse", 5, 3));

    // Then up to Grandpa's door.
    enter(app, "lighthouse_upstairs");
    enter(app, "lighthouse_parents");
    enter(app, "lighthouse_gran");
    assert!(walk_to(app, &[(5, 3)]));
    settle(app);
    assert!(flag(app, "door_seen"), "the broken door");
    enter(app, "lighthouse_attic");
    walk_to(app, &[(7, 3)]);
    settle(app);
    assert_eq!(pos(app), (5, 3), "not out before the wardrobe");
    assert_eq!(app.session.as_ref().unwrap().g.map, "lighthouse_attic");
    use_at(app, (3, 2));
    walk_to(app, &[(7, 3)]);
    settle(app);
    assert!(flag(app, "take_boat"));
    let s = app.session.as_ref().unwrap();
    assert_eq!((s.g.map.as_str(), s.g.x, s.g.y), ("lighthouse_gran", 5, 3));
    assert!(!plain(app), "Grandpa's clothes");
}

/// The striped shell on the beach goes to Grandpa's grave if the hero takes it: on the first
/// visit it is left after the usual words, on a later one it takes the visit's place and the
/// visit is not counted, and a hero who never picks it up just visits.
#[test]
fn the_striped_shell_is_left_on_the_first_visit_a_later_one_or_never() {
    const SHELL: (i32, i32) = (34, 21);
    const GRAVE: (i32, i32) = (15, 24);
    for (case, steps) in [
        ("first visit", &[SHELL, GRAVE][..]),
        ("a later visit", &[GRAVE, SHELL, GRAVE][..]),
        ("never", &[GRAVE, GRAVE, GRAVE][..]),
    ] {
        let dir = TempDir::new("striped");
        let mut app = new_game(&dir);
        enter(&mut app, "lighthouse");
        leave_by(&mut app, (4, 6), Act::Down);
        assert_eq!(app.session.as_ref().unwrap().g.map, "saltmere", "{case}");
        for &at in steps {
            use_at(&mut app, at);
        }
        assert!(flag(&app, "visited_grave"), "{case}: the grave is visited");
        let carried = steps.contains(&SHELL);
        assert_eq!(flag(&app, "striped_found"), carried, "{case}: picked up");
        assert_eq!(
            flag(&app, "striped_left"),
            carried,
            "{case}: left at the grave"
        );
        assert_eq!(
            flag(&app, "seen_grave_2"),
            case == "never",
            "{case}: the shell's visit is not counted"
        );
        if carried {
            // The shell is gone from the beach: nothing more to pick up there.
            use_at(&mut app, SHELL);
            assert!(flag(&app, "striped_left"), "{case}");
        }
    }
}

/// Out of the lighthouse and onto the boat, from Gran's room with the boat in mind: the three
/// are covered on the way out, and the boat leaves for the Coast.
fn to_the_landing(app: &mut App) {
    enter(app, "lighthouse_parents");
    enter(app, "lighthouse_upstairs");
    enter(app, "lighthouse");
    leave_by(app, (4, 6), Act::Down);
    assert!(flag(app, "farewell"), "the three covered on the way out");
    enter(app, "boathouse");
    face_and_use(app, (5, 3));
    let said = settle_reading(app, true);
    let s = app.session.as_ref().unwrap();
    assert_eq!(
        s.g.map,
        "coast",
        "at {:?}, flags {:?}",
        (s.g.x, s.g.y),
        s.g.flags
    );
    assert!(flag(app, "left_saltmere") && flag(app, "woke_in_vale"));
    // The landing on the Coast plays after the warp, to its last screen.
    assert!(said.contains("shelter"), "the arrival on the beach: {said}");
}

/// The day goes in any order: Mum, Dad and the grave, or the grave, Dad and Mum, and Gran
/// last. Either way the story plays through to the landing.
#[test]
fn the_island_is_played_in_either_order_to_the_landing() {
    for order in [["mother", "father", "grave"], ["grave", "father", "mother"]] {
        let dir = TempDir::new("order");
        let mut app = new_game(&dir);
        for visit in order {
            match visit {
                "mother" => {
                    enter(&mut app, "lighthouse");
                    talk_to(&mut app, "mother");
                    leave_by(&mut app, (4, 6), Act::Down);
                }
                "father" => {
                    if app.session.as_ref().unwrap().g.map != "saltmere" {
                        enter(&mut app, "lighthouse");
                        leave_by(&mut app, (4, 6), Act::Down);
                    }
                    talk_to(&mut app, "father");
                }
                _ => {
                    if app.session.as_ref().unwrap().g.map != "saltmere" {
                        enter(&mut app, "lighthouse");
                        leave_by(&mut app, (4, 6), Act::Down);
                    }
                    use_at(&mut app, (15, 24));
                }
            }
            assert!(!flag(&app, "bedtime"), "{order:?}: not before Gran");
            assert_eq!(gold(&app), 0, "{order:?}: no coins on the island");
        }
        enter(&mut app, "lighthouse");
        talk_to(&mut app, "gran");
        assert!(
            flag(&app, "bedtime"),
            "{order:?}: Gran sends the hero to bed"
        );
        the_night_and_the_morning_after(&mut app);
        assert_eq!(gold(&app), 0, "{order:?}: no coins the morning after");
        to_the_landing(&mut app);
        assert_eq!(gold(&app), 0, "{order:?}: still no coins on the beach");
    }
}

/// The evening ends in black: the family is still in the kitchen when the screen starts to
/// darken, and is gone, with the hero sent to bed, only once it is dark.
#[test]
fn the_family_is_still_there_when_the_evening_goes_black() {
    let dir = TempDir::new("evening");
    let mut app = new_game(&dir);
    let s = app.session.as_mut().unwrap();
    for f in ["talked_mother", "talked_father", "visited_grave"] {
        s.g.flags.insert(f.into());
    }
    enter(&mut app, "lighthouse");
    let family = |app: &App| {
        let npcs = &app.session.as_ref().unwrap().field.npcs;
        ["gran", "mother"].map(|id| npcs.iter().any(|n| n.npc == id))
    };
    talk_to_open(&mut app, "gran");
    // Gran's last line, then every frame from its end to the hero being sent to bed.
    let last_line = |app: &App| demo::text(&demo::render(app, 120, 40)).contains("garden");
    let (mut said, mut since) = (false, 0);
    for n in 0..3000 {
        if flag(&app, "bedtime") {
            break;
        }
        assert_eq!(
            family(&app),
            [true, true],
            "frame {n}: gone before the black"
        );
        let on = last_line(&app);
        said |= on;
        since = if said && !on { since + 1 } else { 0 };
        if n % 4 == 0 {
            app.press(Act::Confirm);
        }
        app.tick();
    }
    assert!(said, "Gran's last line");
    assert!(flag(&app, "bedtime"), "Gran sends the hero to bed");
    assert!(since >= 10, "only {since} frames from the last line to bed");
    settle(&mut app);
    assert_eq!(
        family(&app),
        [false, false],
        "the kitchen is empty after the black"
    );
}

/// The morning after holds the hero to its order: Grandpa's door stays shut until the hero
/// has been down to the kitchen, and the way out of the lighthouse sends him back until he
/// has a reason to go.
#[test]
fn the_morning_after_keeps_its_order() {
    let dir = TempDir::new("morning");
    let mut app = new_game(&dir);
    let s = app.session.as_mut().unwrap();
    for f in [
        "talked_mother",
        "talked_father",
        "visited_grave",
        "talked_gran",
        "bedtime",
    ] {
        s.g.flags.insert(f.into());
    }
    // The new game starts in the hero's room, beside the bed.
    use_at(&mut app, (3, 5));
    assert!(flag(&app, "massacre"));

    // Up first: the smashed door, and no way through it yet.
    enter(&mut app, "lighthouse_parents");
    enter(&mut app, "lighthouse_gran");
    assert!(walk_to(&mut app, &[(6, 2)]));
    settle(&mut app);
    assert!(flag(&app, "door_seen"), "the door is seen on the way in");
    app.press(Act::Left);
    ticks(&mut app, 8);
    settle(&mut app);
    let s = app.session.as_ref().unwrap();
    assert_eq!(
        s.g.map, "lighthouse_gran",
        "not into Grandpa's room before the kitchen"
    );
    assert!(!flag(&app, "saw_family"));

    // Down to the kitchen, then the way out sends the hero back onto the mat.
    enter(&mut app, "lighthouse_parents");
    enter(&mut app, "lighthouse_upstairs");
    enter(&mut app, "lighthouse");
    assert!(walk_to(&mut app, &[(5, 4)]));
    settle(&mut app);
    assert!(flag(&app, "saw_family"));
    assert!(walk_to(&mut app, &[(4, 5)]));
    app.press(Act::Down);
    ticks(&mut app, 8);
    settle(&mut app);
    let s = app.session.as_ref().unwrap();
    assert_eq!(
        (s.g.map.as_str(), s.g.x, s.g.y),
        ("lighthouse", 4, 5),
        "not out of the lighthouse without Grandpa's clothes"
    );
}

/// The island's maps in a row, from the beach to Grandpa's room: each one leads to the next.
const ISLAND: [&str; 6] = [
    "saltmere",
    "lighthouse",
    "lighthouse_upstairs",
    "lighthouse_parents",
    "lighthouse_gran",
    "lighthouse_attic",
];

/// Walk along the island's maps to `to`.
fn go(app: &mut App, to: &str) {
    let want = ISLAND.iter().position(|m| *m == to).unwrap();
    for _ in 0..12 {
        let here = app.session.as_ref().unwrap().g.map.clone();
        let at = ISLAND.iter().position(|m| *m == here).unwrap();
        if at == want {
            return;
        }
        if here == "lighthouse" && want == 0 {
            leave_by(app, (4, 6), Act::Down);
        } else if want > at {
            enter(app, ISLAND[at + 1]);
        } else {
            enter(app, ISLAND[at - 1]);
        }
    }
    panic!("lost on the way to {to}");
}

/// Whatever is left of the island, from wherever the party is: the day's visits, the night,
/// the kitchen, Grandpa's room and the boat to the Coast.
fn finish_the_island(app: &mut App) {
    // Grandpa's room holds the hero until the wardrobe is opened.
    if app.session.as_ref().unwrap().g.map == "lighthouse_attic" && !flag(app, "grandpa_clothes") {
        use_at(app, (3, 2));
    }
    if !flag(app, "bedtime") {
        if !flag(app, "talked_mother") {
            go(app, "lighthouse");
            talk_to(app, "mother");
        }
        go(app, "saltmere");
        if !flag(app, "talked_father") {
            talk_to(app, "father");
        }
        if !flag(app, "visited_grave") {
            use_at(app, (15, 24));
        }
        go(app, "lighthouse");
        talk_to(app, "gran");
        assert!(flag(app, "bedtime"), "Gran sends the hero to bed");
    }
    if !flag(app, "massacre") {
        go(app, "lighthouse_upstairs");
        use_at(app, (3, 5));
    }
    if !flag(app, "saw_family") && !flag(app, "take_boat") {
        go(app, "lighthouse");
        assert!(walk_to(app, &[(5, 4)]));
        settle(app);
    }
    if !flag(app, "grandpa_clothes") {
        go(app, "lighthouse_attic");
        use_at(app, (3, 2));
    }
    if !flag(app, "take_boat") {
        go(app, "lighthouse_attic");
        walk_to(app, &[(7, 3)]);
        settle(app);
    }
    assert!(flag(app, "take_boat"), "the boat in mind");
    if app.session.as_ref().unwrap().g.map != "boathouse" {
        go(app, "lighthouse");
        leave_by(app, (4, 6), Act::Down);
        enter(app, "boathouse");
    }
    use_at(app, (5, 3));
    settle(app);
    assert_eq!(app.session.as_ref().unwrap().g.map, "coast");
}

/// A save from 0.1.2.1 made on the island, at any moment of the day or of the morning after,
/// still reaches the boat. Those saves know none of the new flags, and from bedtime on their
/// clock runs, so one made at bedtime may come back with the night long gone. Each step of
/// the old story is tried, from the start of the day to the boathouse with the boat in mind.
#[test]
fn a_save_from_the_island_of_0_1_2_1_reaches_the_boat() {
    const DAY: [&str; 2] = ["clock_still", "plain_clothes"];
    const VISITS: [&str; 4] = [
        "talked_mother",
        "talked_father",
        "visited_grave",
        "talked_gran",
    ];
    // Day 2 of Bloom at 10:00: the evening and the night after it gone by on a running clock.
    const NIGHT_GONE: u64 = 28 * 1440 + 1440 + 600;
    // What it is called, the map, the cell, the flags, and the time if not the new game's.
    type Old = (
        &'static str,
        &'static str,
        (i32, i32),
        Vec<&'static str>,
        Option<u64>,
    );
    let states: [Old; 9] = [
        (
            "the start of the day",
            "saltmere",
            (62, 18),
            DAY.to_vec(),
            None,
        ),
        (
            "the day's visits done",
            "lighthouse",
            (4, 5),
            [&DAY[..], &VISITS[..]].concat(),
            None,
        ),
        (
            "bedtime",
            "lighthouse_upstairs",
            (2, 4),
            [&["plain_clothes", "bedtime"][..], &VISITS[..]].concat(),
            None,
        ),
        (
            "bedtime, with the night long gone",
            "lighthouse_upstairs",
            (2, 4),
            [&["plain_clothes", "bedtime"][..], &VISITS[..]].concat(),
            Some(NIGHT_GONE),
        ),
        (
            "the morning after",
            "lighthouse_upstairs",
            (2, 4),
            [&["plain_clothes", "bedtime", "massacre"][..], &VISITS[..]].concat(),
            None,
        ),
        (
            "in Grandpa's room",
            "lighthouse_attic",
            (5, 3),
            [
                &["plain_clothes", "bedtime", "massacre", "in_grandpa_room"][..],
                &VISITS[..],
            ]
            .concat(),
            None,
        ),
        (
            "in Grandpa's clothes",
            "lighthouse_attic",
            (5, 3),
            [
                &["bedtime", "massacre", "in_grandpa_room", "grandpa_clothes"][..],
                &VISITS[..],
            ]
            .concat(),
            None,
        ),
        (
            "with the boat in mind",
            "lighthouse_gran",
            (5, 3),
            [
                &[
                    "bedtime",
                    "massacre",
                    "in_grandpa_room",
                    "grandpa_clothes",
                    "take_boat",
                ][..],
                &VISITS[..],
            ]
            .concat(),
            None,
        ),
        (
            "in the boathouse with the boat in mind",
            "boathouse",
            (5, 4),
            [
                &[
                    "bedtime",
                    "massacre",
                    "in_grandpa_room",
                    "grandpa_clothes",
                    "take_boat",
                ][..],
                &VISITS[..],
            ]
            .concat(),
            None,
        ),
    ];
    for (state, map, at, flags, time) in states {
        let dir = TempDir::new("old-island");
        let mut app = new_game(&dir);
        let mut g = app.session.as_ref().unwrap().g.clone();
        g.map = map.into();
        (g.x, g.y) = at;
        g.flags = flags.iter().map(|f| f.to_string()).collect();
        if let Some(t) = time {
            g.time = code2quest::game::GameTime(t);
        }
        let store = app.ctx.store.as_mut().unwrap();
        store.save(1, &g, "Saltmere").unwrap();
        let mut app = reopen(app, &dir, 1);
        assert_eq!(app.session.as_ref().unwrap().g.map, map, "{state}");
        finish_the_island(&mut app);
        assert!(flag(&app, "left_saltmere"), "{state}");
    }
}

/// Quit and start again: the game kept in `slot`, on the map and past its first words.
fn reopen(app: App, dir: &TempDir, slot: i64) -> App {
    drop(app);
    let mut app = boot(dir);
    title::load(&mut app, slot).expect("the save loads");
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    settle(&mut app);
    app
}

/// The game closed in the middle of one of the scenes that hold the story together, at any
/// frame from its first to its last: the autosave always has the step before it, so the scene
/// plays again from the start and the story still reaches the Coast.
#[test]
fn a_scene_closed_in_the_middle_plays_again_and_the_story_goes_on() {
    const NIGHT: [&str; 7] = [
        "clock_still",
        "talked_mother",
        "talked_father",
        "visited_grave",
        "talked_gran",
        "bedtime",
        "massacre",
    ];
    // The scene's map, the cell before its trigger, the step onto it, what the story has done
    // by then, and the flag the scene leaves.
    let scenes = [
        ("lighthouse", (5, 3), Act::Down, vec![], "saw_family"),
        ("lighthouse_gran", (6, 3), Act::Up, vec![], "door_seen"),
        (
            "lighthouse_attic",
            (5, 3),
            Act::Right,
            vec!["saw_family", "door_seen", "grandpa_clothes"],
            "take_boat",
        ),
        (
            "lighthouse",
            (5, 5),
            Act::Left,
            vec!["saw_family", "door_seen", "grandpa_clothes", "take_boat"],
            "farewell",
        ),
    ];
    for (map, at, step, done, leaves) in scenes {
        let dir = TempDir::new("reopen");
        let mut app = new_game(&dir);
        let mut g = app.session.as_ref().unwrap().g.clone();
        g.map = map.into();
        (g.x, g.y) = at;
        g.flags = NIGHT.iter().chain(&done).map(|f| f.to_string()).collect();
        let store = app.ctx.store.as_mut().unwrap();
        store.save(1, &g, "Saltmere").unwrap();
        let mut app = reopen(app, &dir, 1);
        assert_eq!(pos(&app), at, "{leaves}: beside the trigger");

        app.press(step);
        for _ in 0..30 {
            if top(&app) == "talk" {
                break;
            }
            app.tick();
        }
        assert_eq!(top(&app), "talk", "{leaves}: the scene starts");
        // The page is closed at every frame of the scene in turn; the last one is kept.
        for n in 0..3000 {
            if top(&app) != "talk" {
                break;
            }
            app.autosave(true);
            let store = app.ctx.store.as_ref().unwrap();
            let kept = store.load(0).unwrap().expect("an autosave");
            assert_eq!(
                (kept.map.as_str(), (kept.x, kept.y)),
                (map, at),
                "{leaves}, frame {n}: the step before the scene"
            );
            assert!(!kept.flags.contains(leaves), "{leaves}, frame {n}");
            if n % 4 == 0 {
                app.press(Act::Confirm);
            }
            app.tick();
        }
        assert_ne!(top(&app), "talk", "{leaves}: the scene ends");

        let mut app = reopen(app, &dir, 0);
        assert_eq!(pos(&app), at, "{leaves}: back before the scene");
        assert!(!flag(&app, leaves), "{leaves}: not seen yet");
        app.press(step);
        ticks(&mut app, 8);
        settle(&mut app);
        assert!(flag(&app, leaves), "{leaves}: the scene plays again");
        finish_the_island(&mut app);
        assert!(flag(&app, "left_saltmere"), "{leaves}: on to the Coast");
    }
}

/// The crates and barrels that break say so, then what was inside, or that there was nothing,
/// and never the words of the ones that stay shut. Their cell is free from then on, also in a
/// game saved and loaded.
#[test]
fn crates_and_barrels_break_once_and_are_gone() {
    let dir = TempDir::new("breaks");
    let mut app = new_game(&dir);
    let mut settings = app.ctx.settings.clone();
    settings.language = "it".into();
    app.set_settings(settings);
    let herb = app.ctx.content.items["herb"].name.clone();
    let open = |app: &App, (x, y): (i32, i32)| {
        let s = app.session.as_ref().unwrap();
        s.field.walkable(x, y, &app.ctx.content, &s.g)
    };
    for (map, start, at, breaks, full) in [
        ("saltmere", (62, 18), (51, 48), "La cassa si rompe.", false),
        ("saltmere", (62, 18), (51, 49), "La botte si rompe.", true),
        ("boathouse", (5, 4), (10, 4), "La cassa si rompe.", true),
        ("boathouse", (5, 4), (10, 2), "La botte si rompe.", false),
    ] {
        app.warp(map, start.0, start.1);
        settle(&mut app);
        assert!(!open(&app, at), "{map} {at:?} stands in the way");
        face_and_use(&mut app, at);
        let said = settle_reading(&mut app, true);
        assert!(said.contains(breaks), "{map} {at:?}: {said}");
        assert_eq!(
            said.contains("Dentro non c'è niente."),
            !full,
            "{map} {at:?}: {said}"
        );
        assert_eq!(said.contains(&herb), full, "{map} {at:?}: {said}");
        for shut in ["Inchiodata", "Acqua piovana"] {
            assert!(!said.contains(shut), "{map} {at:?}: {said}");
        }
        assert!(open(&app, at), "{map} {at:?}: nothing is left there");

        let s = app.session.as_ref().unwrap();
        let g = s.g.clone();
        let store = app.ctx.store.as_mut().unwrap();
        store.save(1, &g, "Saltmere").unwrap();
        app = reopen(app, &dir, 1);
        assert!(open(&app, at), "{map} {at:?}: still gone after a load");
    }
}

/// Talking to Dad again and again through the day: each talk goes one step further through
/// his lines, and the last one is said over and over.
#[test]
fn dads_lines_through_the_day_go_in_order_and_the_last_repeats() {
    let dir = TempDir::new("father");
    let mut app = new_game(&dir);
    enter(&mut app, "lighthouse");
    leave_by(&mut app, (4, 6), Act::Down);
    let steps = [
        ("prima_1", "crab"),
        ("prima_2", "twenty"),
        ("prima_3", "ladle"),
        ("prima_4", "trimming"),
        ("prima_4 again", "trimming"),
    ];
    for (i, (node, line)) in steps.into_iter().enumerate() {
        talk_to_open(&mut app, "father");
        let text = read_through(&mut app, 40);
        assert!(text.contains(line), "{node}: {text}");
        for (other, l) in steps.iter().filter(|(_, l)| *l != line) {
            assert!(!text.contains(l), "{node} says {other}'s line: {text}");
        }
        for n in 1..=3 {
            assert_eq!(
                flag(&app, &format!("father_prima_{n}")),
                n <= i + 1,
                "{node}: father_prima_{n}"
            );
        }
    }
    assert!(flag(&app, "talked_father"));
}

/// Every chest on the island, the hidden ones in the lighthouse's furniture too, and the
/// crates and barrels that break, opens from where the party can stand and gives what the
/// map says.
#[test]
fn every_chest_and_cupboard_on_the_island_opens() {
    let dir = TempDir::new("chests");
    let mut app = boot(&dir);
    app.press(Act::Confirm);
    settle(&mut app);
    for (map, start) in [
        ("lighthouse_upstairs", (2, 4)),
        ("lighthouse", (4, 5)),
        ("saltmere", (62, 18)),
        ("boathouse", (5, 4)),
    ] {
        app.warp(map, start.0, start.1);
        settle(&mut app);
        let chests = app.ctx.content.map(map).def.chests.clone();
        assert!(!chests.is_empty(), "{map} has chests");
        for c in chests {
            let (gold, items) = {
                let g = &app.session.as_ref().unwrap().g;
                (g.gold, g.inventory.clone())
            };
            use_at(&mut app, c.at);
            let g = &app.session.as_ref().unwrap().g;
            assert!(
                g.chests.contains(&c.id),
                "{map}: {} at {:?} stays shut",
                c.id,
                c.at
            );
            assert_eq!(g.gold, gold + c.gold, "{}: its gold", c.id);
            if let Some(i) = &c.item {
                let had = items.get(i).copied().unwrap_or(0);
                assert_eq!(
                    g.inventory.get(i).copied(),
                    Some(had + 1),
                    "{}: its {i}",
                    c.id
                );
            }
        }
    }
    assert_eq!(gold(&app), 0, "a new game finds no coins on the island");
}

/// Pell's cellar keeps one chest, against the far wall: a barley tonic, reached from the foot
/// of the stairs.
#[test]
fn pells_cellar_chest_gives_its_tonic() {
    let dir = TempDir::new("cellar");
    let mut app = boot(&dir);
    app.press(Act::Confirm);
    settle(&mut app);
    app.warp("shop_cellar", 1, 2);
    settle(&mut app);
    let chests = app.ctx.content.map("shop_cellar").def.chests.clone();
    assert_eq!(chests.len(), 1, "one chest in the cellar");
    let c = &chests[0];
    assert_eq!(
        (c.id.as_str(), c.at, c.item.as_deref(), c.gold, c.hidden),
        ("pell_cellar_tonic", (5, 5), Some("tonic"), 0, false)
    );
    let had = {
        let g = &app.session.as_ref().unwrap().g;
        g.inventory.get("tonic").copied().unwrap_or(0)
    };
    // Entering shows the place's banner, and Enter first takes it away.
    if app.session.as_ref().unwrap().banner.is_some() {
        app.press(Act::Confirm);
        ticks(&mut app, 2);
    }
    use_at(&mut app, c.at);
    let g = &app.session.as_ref().unwrap().g;
    assert!(g.chests.contains("pell_cellar_tonic"), "the chest opens");
    assert_eq!(
        g.inventory.get("tonic").copied(),
        Some(had + 1),
        "its tonic"
    );
}

#[test]
fn the_prologue_plays_through_and_the_game_saves_and_loads() {
    let dir = TempDir::new("play");
    let mut app = boot(&dir);
    assert_eq!(top(&app), "title");

    // A new game from the title: the opening makes the hero inside its frames, taking every
    // default the creator offers.
    app.press(Act::Confirm);
    settle(&mut app);
    fix_seed(&mut app);
    assert_ne!(top(&app), "create", "creation finishes");
    assert_eq!(app.session.as_ref().unwrap().g.map, "lighthouse_upstairs");

    // Gran taught the three runes in the opening frames. On the island the clock stands still
    // until the boat leaves, and the hero wears plain clothes until Grandpa's wardrobe.
    assert_eq!(app.session.as_ref().unwrap().g.runes.len(), 3);
    assert!(
        !clock_runs(&mut app),
        "the clock stands still on the island"
    );
    assert!(plain(&app), "plain clothes at first");
    // Bed is refused until Gran sends the hero there.
    use_at(&mut app, (3, 5));
    assert!(!flag(&app, "bedtime") && !flag(&app, "massacre"));
    the_island_day(&mut app);

    // Grandpa's boat takes the hero east, to a new land: three days at sea, and the landing at
    // 10:00 with the clock still, as it stays for the whole of the first chapter.
    let left = minute(&app);
    to_the_landing(&mut app);
    assert_eq!(minute(&app), (left / 1440 + 3) * 1440 + 600);
    assert!(!clock_runs(&mut app), "the clock waits for the story");
    // Saltmere is out of reach from here on, so a defeat must not wake the party there.
    assert_eq!(app.session.as_ref().unwrap().g.last_inn.0, "coast");
    assert!(
        flag(&app, "woke_in_vale"),
        "the boat leaves the island behind"
    );
    // Up the Coast's path and out at the top right, into the Vale.
    let out = top_way_out(&app);
    leave_by(&mut app, out, Act::Up);
    assert_eq!(app.session.as_ref().unwrap().g.map, "vale");

    // Into the town, through the archivist's door, and his first words.
    enter(&mut app, "thornwick");
    enter(&mut app, "hal_house");
    talk_to(&mut app, "scribbolo");
    assert!(flag(&app, "scribbolo_prima_1"));

    // Aldren gives the first quest of the chapter.
    let mill = "quest:mill_wolves=active";
    let active = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        g.check(mill, &app.ctx.content)
    };
    go_out(&mut app, Dir::Down, "thornwick");
    enter(&mut app, "aldren_house");
    assert!(!active(&app), "no quest before Aldren");
    talk_to(&mut app, "aldren");
    assert!(active(&app), "Aldren's job starts the quest");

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

fn map_id(app: &App) -> &str {
    &app.session.as_ref().unwrap().g.map
}

fn has(app: &App, item: &str) -> bool {
    app.session.as_ref().unwrap().g.count(item) > 0
}

fn with_mira(app: &App) -> bool {
    app.session.as_ref().unwrap().g.member("mira").is_some()
}

/// Strong enough to win by pressing Confirm, and left alone by random monsters: the chapter's
/// story is on trial here, not its balance.
fn toughen(app: &mut App) {
    let content = &app.ctx.content;
    let g = &mut app.session.as_mut().unwrap().g;
    g.award_xp(500_000, content);
    g.apply_all(&["heal".to_string()], content);
    g.repel_steps = 100_000;
}

/// Walk off the map by its top or bottom edge, wherever that can be done.
fn go_out(app: &mut App, d: Dir, to: &str) {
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
fn triggers_for(app: &App, scene: &str) -> Vec<(i32, i32)> {
    let s = app.session.as_ref().unwrap();
    let triggers = &app.ctx.content.map(&s.g.map).def.triggers;
    triggers
        .iter()
        .filter(|t| t.scene == scene)
        .flat_map(|t| t.at.clone())
        .collect()
}

/// Walk onto the trigger of the map that plays a scene, and read through it.
fn set_off(app: &mut App, scene: &str) {
    settle(app);
    let cells = triggers_for(app, scene);
    assert!(!cells.is_empty(), "{} never plays {scene}", map_id(app));
    assert!(walk_to(app, &cells), "no way to {scene}: {cells:?}");
    settle(app);
}

/// Where the map has something to examine that plays a scene.
fn signs_for(app: &App, scene: &str) -> Vec<(i32, i32)> {
    let s = app.session.as_ref().unwrap();
    let signs = &app.ctx.content.map(&s.g.map).def.signs;
    signs
        .iter()
        .filter(|x| x.scene.as_deref() == Some(scene))
        .map(|x| x.at)
        .collect()
}

/// Use a key item from the bag, as a player does: the Items page, its last tab, Confirm.
fn use_key_item(app: &mut App, item: &str) {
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
fn landed(dir: &TempDir) -> App {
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

/// Chapter 1 from the landing to the far end of the Drownway: the town, the mill wolves, the
/// night, the missing boy, the cave, the Keeper and the road east.
#[test]
fn the_first_chapter_plays_from_the_landing_to_the_drownway() {
    let dir = TempDir::new("chapter");
    let mut app = landed(&dir);
    let shell = signs_for(&app, "shell_pick_1");
    use_at(&mut app, *shell.first().expect("a shell on the Coast"));
    assert!(has(&app, "shell_1") && flag(&app, "shell_1_taken"));
    go_out(&mut app, Dir::Up, "vale");

    // Day 1. Nilo gives his whistle, Skrimpa the pouch, Aldren the job; then the promise.
    enter(&mut app, "thornwick");
    talk_to(&mut app, "nilo");
    assert!(has(&app, "whistle_nilo"), "Nilo's whistle");
    enter(&mut app, "shop");
    talk_to(&mut app, "skrimpa");
    assert!(has(&app, "coin_pouch"), "Skrimpa's pouch");
    go_out(&mut app, Dir::Down, "thornwick");
    enter(&mut app, "aldren_house");
    talk_to(&mut app, "aldren");
    assert!(
        app.session
            .as_ref()
            .unwrap()
            .g
            .check("quest:mill_wolves=active", &app.ctx.content),
        "Aldren's job"
    );
    go_out(&mut app, Dir::Down, "thornwick");
    talk_to(&mut app, "nilo");
    assert!(flag(&app, "nilo_promise"), "the promise");

    // The wolves, and Aldren pays.
    go_out(&mut app, Dir::Down, "vale");
    set_off(&mut app, "mill_wolves");
    assert!(flag(&app, "wolves_done"), "the wolves are beaten");
    enter(&mut app, "thornwick");
    enter(&mut app, "aldren_house");
    let gold = app.session.as_ref().unwrap().g.gold;
    talk_to(&mut app, "aldren");
    assert!(flag(&app, "wolves_paid"));
    assert_eq!(app.session.as_ref().unwrap().g.gold, gold + 60);
    go_out(&mut app, Dir::Down, "thornwick");

    // A bed at the tavern, and the night.
    enter(&mut app, "inn");
    talk_to(&mut app, "burpina");
    assert!(flag(&app, "night_passed"), "the night");
    assert_eq!(map_id(&app), "inn_upstairs", "the hero wakes by the bed");
    enter(&mut app, "inn");
    go_out(&mut app, Dir::Down, "thornwick");

    // Day 2. Nilo is gone and his mother has no son; the whistle brings his sister.
    let here = &app.session.as_ref().unwrap().field.npcs;
    assert!(here.iter().all(|n| n.npc != "nilo"), "Nilo is gone");
    enter(&mut app, "thornwick_cottage");
    talk_to(&mut app, "ommelda");
    assert!(flag(&app, "asked_home"));
    go_out(&mut app, Dir::Down, "thornwick");
    set_off(&mut app, "whistle_hint");
    assert!(flag(&app, "whistle_hint_seen"), "the hero thinks of it");
    use_key_item(&mut app, "whistle_nilo");
    assert!(with_mira(&app), "Mira joins");
    toughen(&mut app);

    // His shell on the Coast, and Grumbolt knows which cave drips.
    go_out(&mut app, Dir::Down, "vale");
    enter(&mut app, "coast");
    let glint = signs_for(&app, "shell_small_found");
    use_at(&mut app, *glint.first().expect("a new glint on the Coast"));
    assert!(has(&app, "shell_nilo") && !has(&app, "shell_small"));
    assert!(flag(&app, "heard_cave"));
    go_out(&mut app, Dir::Up, "vale");
    enter(&mut app, "thornwick");
    enter(&mut app, "rook_house");
    talk_to(&mut app, "grumbolt");
    assert!(flag(&app, "grotto_known") && has(&app, "grumbolt_rope"));
    go_out(&mut app, Dir::Down, "thornwick");
    go_out(&mut app, Dir::Down, "vale");
    enter(&mut app, "coast");

    // The cave and the Keeper. The sea comes back, and it is dawn on the Coast.
    enter(&mut app, "grotto");
    enter(&mut app, "grotto_lair");
    set_off(&mut app, "keeper");
    assert!(flag(&app, "keeper_beaten") && flag(&app, "keeper_down"));
    assert_eq!(map_id(&app), "coast");
    assert!(!has(&app, "shell_nilo"), "Nilo's voice is his again");
    assert!(with_mira(&app), "Mira stays with the hero");

    // Day 3. Nilo is back, and does not know her.
    go_out(&mut app, Dir::Up, "vale");
    enter(&mut app, "thornwick");
    talk_to(&mut app, "nilo");
    assert!(flag(&app, "nilo_met_after") && has(&app, "whistle_raw"));
    go_out(&mut app, Dir::Down, "vale");

    // The Drownway is dry, and the chapter ends on its far side.
    set_off(&mut app, "leaving");
    assert!(flag(&app, "thornwick_done"));
    assert!(!flag(&app, "clock_still"), "time runs again");
    assert!(with_mira(&app));
    assert_eq!(top(&app), "explore", "the road is the player's");
}

/// Examine a tile without stepping on any of `avoid`, and return what is read. The Keeper
/// stays asleep.
fn read_from_outside(app: &mut App, t: (i32, i32), avoid: &[(i32, i32)]) -> String {
    // What can be walked onto is read by arriving with it straight ahead: one step from the
    // cell behind the one beside it. Anything else is faced by pressing towards it.
    let open = |app: &App, at: (i32, i32)| {
        let s = app.session.as_ref().unwrap();
        !avoid.contains(&at) && s.field.walkable(at.0, at.1, &app.ctx.content, &s.g)
    };
    let onto = {
        let s = app.session.as_ref().unwrap();
        s.field.walkable(t.0, t.1, &app.ctx.content, &s.g)
    };
    let back = if onto { 2 } else { 1 };
    let from: Vec<((i32, i32), Dir)> = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
        .into_iter()
        .filter(|d| open(app, (t.0 - d.delta().0, t.1 - d.delta().1)))
        .map(|d| ((t.0 - back * d.delta().0, t.1 - back * d.delta().1), d))
        .filter(|(at, _)| open(app, *at))
        .collect();
    let goals: Vec<(i32, i32)> = from.iter().map(|(at, _)| *at).collect();
    assert!(walk_around(app, &goals, avoid), "no way to {t:?}");
    let here = pos(app);
    let (_, d) = *from.iter().find(|(at, _)| *at == here).unwrap();
    app.press(act_for(d));
    ticks(app, 7);
    app.press(Act::Confirm);
    ticks(app, 2);
    let text = read_through(app, 400);
    settle(app);
    assert!(!flag(app, "keeper_met"), "{t:?} wakes the Keeper");
    assert_eq!(map_id(app), "grotto_lair");
    text
}

/// Before the fight the Keeper's room can be read: both niches of books, and the circle from
/// outside it, with nothing waking up. The way out stays open, and the table comes last, since
/// its text leads into the fight.
#[test]
fn the_keepers_room_can_be_read_before_the_fight() {
    let dir = TempDir::new("lair");
    let mut app = landed(&dir);
    {
        let content = &app.ctx.content;
        let g = &mut app.session.as_mut().unwrap().g;
        for f in ["wolves_done", "night_passed", "asked_home", "grotto_known"] {
            g.flags.insert(f.into());
        }
        g.add_item("shell_nilo", 1);
        g.recruit("mira", content);
    }
    toughen(&mut app);
    // In from the cave, whose warp says where the party stands.
    let (x, y) = {
        let warps = &app.ctx.content.map("grotto").def.warps;
        let w = warps.iter().find(|w| w.to == "grotto_lair");
        w.expect("the cave leads to the lair").pos
    };
    app.warp("grotto_lair", x, y);
    settle(&mut app);

    // Nothing here steps into the circle: that is what starts the fight.
    let circle = triggers_for(&app, "keeper");
    assert!(!circle.is_empty(), "the circle starts the fight");
    let books = signs_for(&app, "lair_books");
    let mid = app.session.as_ref().unwrap().field.width / 2;
    let west = *books.iter().find(|b| b.0 < mid).expect("the west niche");
    let east = *books.iter().find(|b| b.0 > mid).expect("the east niche");
    let first = read_from_outside(&mut app, west, &circle);
    let second = read_from_outside(&mut app, east, &circle);
    // One sequence for both niches: whoever looks at one and then the other reads both texts.
    assert!(first.contains("Snores"), "{first}");
    assert!(second.contains("whistles"), "{second}");

    let rim: Vec<(i32, i32)> = {
        let signs = &app.ctx.content.map("grotto_lair").def.signs;
        signs
            .iter()
            .filter(|s| circle.contains(&s.at))
            .map(|s| s.at)
            .collect()
    };
    for side in [
        rim.iter().find(|c| c.0 < mid),
        rim.iter().find(|c| c.0 > mid),
    ] {
        let at = *side.expect("the circle can be examined from both sides");
        let text = read_from_outside(&mut app, at, &circle);
        assert!(text.contains("circle"), "{at:?}: {text}");
    }

    // Out to the cave and back.
    let door: Vec<(i32, i32)> = {
        let warps = &app.ctx.content.map("grotto_lair").def.warps;
        let w = warps.iter().filter(|w| w.to == "grotto").map(|w| w.at);
        w.flat_map(|(x, y)| [(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)])
            .collect()
    };
    assert!(walk_around(&mut app, &door, &circle), "the way out is open");
    enter(&mut app, "grotto");
    enter(&mut app, "grotto_lair");
    assert!(!flag(&app, "keeper_met"));

    let table = signs_for(&app, "lair_table");
    use_at(&mut app, *table.first().expect("the table can be examined"));
    assert!(flag(&app, "keeper_met"), "the table leads into the fight");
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
    // Monsters leave gold only once Skrimpa has given the pouch (data/start.toml).
    assert_eq!(app.ctx.content.start.spoils_gold, "item:coin_pouch");
    app.session.as_mut().unwrap().g.add_item("coin_pouch", 1);
    let (xp0, gold0) = {
        let g = &app.session.as_ref().unwrap().g;
        (g.party[0].xp, g.gold)
    };

    app.start_battle(vec!["bramblehog".into()], None, None);
    // The map goes dark first.
    ticks(&mut app, BATTLE_FADE_OUT_FRAMES);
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

    // Without the pouch, a win brings experience and no gold.
    assert!(app.session.as_mut().unwrap().g.take_item("coin_pouch", 1));
    let (xp1, gold1) = {
        let g = &app.session.as_ref().unwrap().g;
        assert_eq!(g.count("coin_pouch"), 0, "no pouch");
        (g.party[0].xp, g.gold)
    };
    app.start_battle(vec!["bramblehog".into()], None, None);
    ticks(&mut app, BATTLE_FADE_OUT_FRAMES);
    assert_eq!(top(&app), "battle");
    for _ in 0..2000 {
        if top(&app) != "battle" {
            break;
        }
        app.press(Act::Confirm);
        ticks(&mut app, 6);
    }
    settle(&mut app);
    let g = &app.session.as_ref().unwrap().g;
    assert!(g.party[0].xp > xp1, "experience for the win, pouch or not");
    assert_eq!(g.gold, gold1, "no gold without the pouch");
}

/// A stand-in model: answers every request with the same line after a delay.
struct Fake {
    line: &'static str,
    delay: std::time::Duration,
}

impl Provider for Fake {
    fn label(&self) -> String {
        "fake".into()
    }
    fn health(&self) -> Result<Health, AiError> {
        Ok(Health {
            version: Some("test".into()),
            models: vec!["fake".into()],
            model_ok: true,
        })
    }
    fn generate(&self, _: &Prompt) -> Result<String, AiError> {
        std::thread::sleep(self.delay);
        Ok(format!(
            "{{\"dialogue\": \"{}\", \"emotion\": \"happy\"}}",
            self.line
        ))
    }
}

#[test]
fn a_save_from_the_old_saltmere_wakes_by_the_lighthouse_and_reaches_the_boat() {
    // Saves from 0.1.2, halfway through the old prologue: on the village's layout, in its
    // square, having met people who no longer live on the island and none of the family, and
    // with none of the new day's flags. One has Ottilie's blessing and her three runes, the
    // other was saved before it and knows none.
    for blessed in [true, false] {
        let dir = TempDir::new(if blessed { "old-blessed" } else { "old-early" });
        let mut app = new_game(&dir);
        let mut g = app.session.as_ref().unwrap().g.clone();
        g.layout = 1;
        g.map = "saltmere".into();
        (g.x, g.y) = (11, 5);
        g.last_inn = ("saltmere".into(), 11, 5);
        g.flags.clear();
        g.runes.clear();
        g.lore.clear();
        if blessed {
            g.flags.insert("gran_blessing".into());
            g.runes = ["ignis", "aqua", "vita"].map(String::from).into();
        }
        g.world.npcs.clear();
        for id in ["gran_ottilie", "tobin", "pim"] {
            let n = g.world.npcs.entry(id.into()).or_default();
            (n.met, n.talks) = (true, 2);
        }
        let store = app.ctx.store.as_mut().unwrap();
        store.save(1, &g, "Saltmere").unwrap();
        drop(app);

        let mut app = boot(&dir);
        title::load(&mut app, 1).expect("the old save loads");
        // The title screen hands over to the map the way its own key handler would.
        let q = std::mem::take(&mut app.queue);
        app.stack.extend(q);
        settle(&mut app);
        let s = app.session.as_ref().unwrap();
        assert_eq!((s.g.map.as_str(), s.g.x, s.g.y), ("saltmere", 62, 18));
        assert_eq!(s.g.last_inn, ("saltmere".to_string(), 62, 18));
        assert_eq!(s.g.layout, 6);
        assert!(
            !s.g.world.npcs.contains_key("gran"),
            "the family is not met yet"
        );
        // Saved before the island's flags existed: its clock runs and it keeps its clothes.
        assert!(!plain(&app), "a save keeps its class's clothes");
        assert!(clock_runs(&mut app), "a save's clock runs");
        the_island_day(&mut app);
    }
}

fn new_game(dir: &TempDir) -> App {
    let mut app = boot(dir);
    assert_eq!(top(&app), "title");
    app.press(Act::Confirm);
    settle(&mut app);
    app
}

#[test]
fn continue_is_offered_only_when_there_is_a_save() {
    let dir = TempDir::new("continue");
    let app = boot(&dir);
    let fresh = title::Title::entries(&app);
    assert_eq!(
        fresh,
        [
            "New Game",
            "Load Game",
            "Settings",
            "AI Configuration",
            "Credits",
            "Exit"
        ]
    );
    drop(app);
    let mut app = new_game(&dir);
    code2quest::app::menu::save_to(&mut app, 1);
    drop(app);
    let app = boot(&dir);
    assert_eq!(title::Title::entries(&app)[..2], ["New Game", "Continue"]);
}

fn with_fake(app: &mut App, line: &'static str, delay_ms: u64, wait_s: u64) {
    // Each stand-in has its own model name, so one's cached answers never serve another.
    let cfg = AiConfig {
        dialogue_wait_seconds: wait_s,
        model: format!("fake-{delay_ms}"),
        ..AiConfig::default()
    };
    let fake = Fake {
        line,
        delay: std::time::Duration::from_millis(delay_ms),
    };
    app.ai = AiHost::with_provider(cfg, Box::new(fake));
    let t = std::time::Instant::now();
    while !app.ai.ready() {
        assert!(t.elapsed().as_secs() < 5, "fake model never ready");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Read a conversation to its end, returning every screen's text along the way.
fn read_through(app: &mut App, max_frames: u32) -> String {
    let mut seen = String::new();
    for _ in 0..max_frames {
        if top(app) != "talk" {
            break;
        }
        seen.push_str(&demo::text(&demo::render(app, 120, 40)));
        seen.push_str(&demo::said(app));
        seen.push('\n');
        app.press(Act::Confirm);
        ticks(app, 3);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    seen
}

#[test]
fn small_talk_gains_a_line_from_the_model_and_never_waits_long() {
    let dir = TempDir::new("ai");
    let mut app = new_game(&dir);
    // The family on the island never makes small talk (every line of theirs has a condition),
    // so out to Rinna on Reedholm's jetty, whose talk has none: the model is asked for one
    // more line.
    app.warp("reedholm", 41, 19);
    settle(&mut app);
    with_fake(&mut app, "The gulls taught me that one.", 0, 5);
    talk_to_open(&mut app, "rinna");
    let seen = read_through(&mut app, 400);
    assert!(
        seen.contains("The gulls taught me"),
        "the model's line is shown"
    );

    // A model slower than the wait: the talk ends on its own with the written lines.
    with_fake(&mut app, "Too late to be heard.", 5_000, 1);
    talk_to_open(&mut app, "rinna");
    let start = std::time::Instant::now();
    // Written lines are read with a key; the wait for the model is never touched, so the
    // window has to give up on its own after one second (30 frames).
    let (mut frames, mut waited) = (0, 0);
    while top(&app) == "talk" && frames < 600 {
        let waiting = matches!(app.stack.last(), Some(Mode::Talk(t)) if t.waiting());
        if waiting {
            waited += 1;
        } else if frames % 20 == 0 {
            app.press(Act::Confirm);
        }
        app.tick();
        frames += 1;
    }
    assert!(
        start.elapsed().as_secs() < 3,
        "ticks never block on the model"
    );
    assert!((25..=35).contains(&waited), "waited {waited} frames");
    assert_eq!(top(&app), "explore");
}

/// Walk to someone and open the conversation, leaving it open.
fn talk_to_open(app: &mut App, npc: &str) {
    for _ in 0..20 {
        settle(app);
        let n = {
            let s = app.session.as_ref().unwrap();
            s.field
                .npcs
                .iter()
                .find(|n| n.npc == npc)
                .map(|n| (n.x, n.y))
        };
        let (nx, ny) = n.unwrap_or_else(|| panic!("{npc} is not here"));
        let beside = [(nx, ny + 1), (nx, ny - 1), (nx - 1, ny), (nx + 1, ny)];
        if walk_to(app, &beside) {
            let (x, y) = pos(app);
            if let Some(d) = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                .into_iter()
                .find(|d| (x + d.delta().0, y + d.delta().1) == (nx, ny))
            {
                app.press(act_for(d));
                ticks(app, 2);
                app.press(Act::Confirm);
                ticks(app, 1);
                if top(app) == "talk" {
                    return;
                }
            }
        }
        ticks(app, 30);
    }
    panic!("could not reach {npc}");
}

#[test]
fn only_the_program_entry_decides_where_the_game_folder_is() {
    // Library code always gets its folder passed in; only main.rs asks the system.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut callers = Vec::new();
    for f in rs_files(&src) {
        if f.extension().is_some_and(|e| e == "rs")
            && !f.ends_with("persistence/paths.rs")
            && std::fs::read_to_string(&f).unwrap().contains("data_dir()")
        {
            callers.push(f.strip_prefix(&src).unwrap().display().to_string());
        }
    }
    assert_eq!(callers, vec!["main.rs".to_string()]);
}

fn rs_files(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(rs_files(&p));
        } else {
            out.push(p);
        }
    }
    out
}

#[test]
fn windows_over_the_map_leave_the_sidebar_whole() {
    let dir = TempDir::new("sidebar");
    let mut app = new_game(&dir);
    for _ in 0..10 {
        if top(&app) == "explore" {
            break;
        }
        app.press(Act::Confirm);
        ticks(&mut app, 12);
    }
    assert_eq!(top(&app), "explore");
    // 160 columns: a 128-column map and a 32-column sidebar.
    let (w, h) = (160, 45);
    let side = |buf: &ratatui::buffer::Buffer| {
        let mut s = String::new();
        for y in 0..h {
            for x in w - 32..w {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        s
    };
    let bare = side(&demo::render(&app, w, h));
    assert!(bare.contains("Lv"), "the sidebar shows the party:\n{bare}");
    for (act, name) in [(Act::Menu, "menu"), (Act::Help, "help")] {
        app.press(act);
        ticks(&mut app, 12);
        assert_ne!(top(&app), "explore", "{name} opens a window");
        let shown = demo::render(&app, w, h);
        assert_eq!(side(&shown), bare, "the {name} window covers the sidebar");
        app.press(Act::Cancel);
        ticks(&mut app, 12);
        assert_eq!(top(&app), "explore");
    }
}
