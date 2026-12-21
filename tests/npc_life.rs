//! Life on the map: the party walks in a line behind the hero, and when the time of day
//! changes people walk to their new places, out of doors and in through them, instead of
//! jumping there.

use code2quest::app::{App, Ctx, Settings, demo, follow};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{GameState, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::render::Art;

/// A street with a wall to walk round, a walled-in corner and a door to a hut.
const STREET: &str = r##"
id = "street"
name = "Street"
kind = "town"
region = "Test"
grid = '''
..............
......#.......
......#.......
......#...#...
......#..#.#..
..........#...
'''

[[warps]]
at = [12, 2]
to = "hut"
pos = [2, 3]

[[npcs]]
npc = "test_kit"
at = [4, 0]
when = ["!time:night"]

[legend]
"." = "grass"
"#" = "wall_wood"
"##;

const HUT: &str = r##"
id = "hut"
name = "Hut"
kind = "interior"
region = "Test"
exit = { at = [0, 0], to = "street", pos = [11, 2] }
grid = '''
#####
#...#
#...#
#...#
##_##
'''

[legend]
"#" = "wall_wood"
"." = "floor_wood"
"_" = "rug"
"##;

/// A meadow with nothing in the way and no battles, for the line.
const MEADOW: &str = r##"
id = "meadow"
name = "Meadow"
kind = "town"
region = "Test"
grid = '''
....................
....................
....................
'''

[legend]
"." = "grass"
"##;

/// The walker: by the wall by day, across it at dusk, in bed in the hut at night. The boxed
/// one has a dusk spot no one can walk to.
const NPCS: &str = r##"
[[npc]]
id = "test_walker"
name = "Walker"
sprite = "child_b"
species = "Human"
age = 30
occupation = "Test"
schedule = [
  { time = "day", map = "street", at = [2, 2], activity = "standing" },
  { time = "dusk", map = "street", at = [8, 1], activity = "standing" },
  { time = "night", map = "hut", at = [2, 1], activity = "asleep", pose = "sleep" },
]
talk = [{ node = "hi" }]

[npc.nodes.hi]
say = [["Hello."]]

[[npc]]
id = "test_kit"
name = "Kit"
sprite = "child_b"
species = "Human"
age = 9
occupation = "Test"
schedule = [
  { time = "night", map = "hut", at = [3, 1], activity = "asleep", pose = "sleep" },
]
talk = [{ node = "hi" }]

[npc.nodes.hi]
say = [["Hello."]]

[[npc]]
id = "test_boxed"
name = "Boxed"
sprite = "child_b"
species = "Human"
age = 30
occupation = "Test"
schedule = [
  { time = "day", map = "street", at = [1, 5], activity = "standing" },
  { time = "dusk", map = "street", at = [10, 4], activity = "standing" },
]
talk = [{ node = "hi" }]

[npc.nodes.hi]
say = [["Hello."]]
"##;

fn assets() -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([
            ("data/maps/street.toml".to_string(), STREET.to_string()),
            ("data/maps/hut.toml".to_string(), HUT.to_string()),
            ("data/maps/meadow.toml".to_string(), MEADOW.to_string()),
            ("data/npcs/test_life.toml".to_string(), NPCS.to_string()),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn app() -> App {
    let a = assets();
    let art = Art::load(&a).expect("art loads");
    let content = match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    demo::village(Ctx::new(art, content, settings, keys))
}

fn content() -> Content {
    app().ctx.content
}

fn at(hour: u64) -> GameState {
    let a = app();
    let mut g = demo::demo_game(&a.ctx);
    g.time = GameTime(hour * 60);
    g
}

/// The clock turns to `hour`: the map lays itself out for it, and people set off.
fn turn(f: &mut Field, g: &mut GameState, content: &Content, minute: u64) {
    let was = g.clone();
    g.time = GameTime(minute);
    f.change_phase(&was, g, content);
}

fn find<'f>(f: &'f Field, id: &str) -> Option<&'f code2quest::field::NpcInst> {
    f.npcs.iter().find(|n| n.npc == id)
}

/// Frames the walker's way takes, at most.
const LONG: usize = 3000;

/// Tick the map until `done`, checking every frame that the walker never jumps more than
/// one tile. Returns the tiles the walker stood on, in order.
fn watch(
    f: &mut Field,
    content: &Content,
    id: &str,
    done: impl Fn(&Field) -> bool,
) -> Vec<(i32, i32)> {
    let mut rng = code2quest::rng::Rng::new(7);
    let mut seen: Vec<(i32, i32)> = find(f, id).map(|n| vec![(n.x, n.y)]).unwrap_or_default();
    for _ in 0..LONG {
        if done(f) {
            return seen;
        }
        f.tick_npcs(&mut rng, &[], content);
        if let Some(n) = find(f, id) {
            let here = (n.x, n.y);
            let last = *seen.last().unwrap();
            if here != last {
                let jump = (here.0 - last.0).abs() + (here.1 - last.1).abs();
                assert_eq!(jump, 1, "{id} jumped from {last:?} to {here:?}");
                seen.push(here);
            }
        }
    }
    panic!("{id} never got there: {seen:?}");
}

#[test]
fn at_dusk_people_walk_to_their_new_spot_round_the_wall() {
    let content = content();
    let mut g = at(12);
    let mut f = Field::enter("street", &g, &content);
    assert_eq!(find(&f, "test_walker").map(|n| (n.x, n.y)), Some((2, 2)));
    turn(&mut f, &mut g, &content, 18 * 60);
    let n = find(&f, "test_walker").unwrap();
    assert_eq!((n.x, n.y), (2, 2), "still where they were by day");
    assert_eq!(n.home, (8, 1), "on the way to the dusk spot");
    let walked = watch(&mut f, &content, "test_walker", |f| {
        find(f, "test_walker").is_some_and(|n| n.route.is_empty() && n.step_anim == 0)
    });
    assert_eq!(walked.last(), Some(&(8, 1)));
    assert!(
        walked
            .iter()
            .all(|&(x, y)| f.tile(x, y).is_some_and(|t| content.tile(t).walk)),
        "never through the wall: {walked:?}"
    );
    assert!(
        walked.contains(&(6, 0)) || walked.contains(&(6, 5)),
        "round the wall: {walked:?}"
    );
}

#[test]
fn with_no_way_there_they_are_moved_at_once_as_before() {
    let content = content();
    let mut g = at(12);
    let mut f = Field::enter("street", &g, &content);
    turn(&mut f, &mut g, &content, 18 * 60);
    let n = find(&f, "test_boxed").unwrap();
    assert_eq!((n.x, n.y), (10, 4), "the walled-in spot, at once");
    assert!(n.route.is_empty());
}

#[test]
fn at_night_they_walk_out_of_the_door_and_are_gone() {
    let content = content();
    let mut g = at(18);
    let mut f = Field::enter("street", &g, &content);
    // Settle at the dusk spot first.
    assert_eq!(find(&f, "test_walker").map(|n| (n.x, n.y)), Some((8, 1)));
    turn(&mut f, &mut g, &content, 22 * 60);
    let n = find(&f, "test_walker").expect("still on the street, on the way out");
    assert!(n.leaving);
    assert_eq!(n.route.last(), Some(&(12, 2)), "the door to the hut");
    let walked = watch(&mut f, &content, "test_walker", |f| {
        find(f, "test_walker").is_none()
    });
    assert_eq!(walked.last(), Some(&(12, 2)), "gone through the door");
}

#[test]
fn in_the_hut_they_come_in_at_the_door_and_lie_down_only_in_bed() {
    let content = content();
    let mut g = at(18);
    let mut f = Field::enter("hut", &g, &content);
    assert!(find(&f, "test_walker").is_none(), "out at dusk");
    turn(&mut f, &mut g, &content, 22 * 60);
    let n = find(&f, "test_walker").expect("comes in");
    assert_eq!((n.x, n.y), (2, 4), "on the doorstep");
    assert!(!n.asleep, "not asleep on the way");
    // Kit comes home at the same time, by the same door: one waits behind it, unseen.
    let kit = find(&f, "test_kit").expect("Kit comes in too");
    assert_eq!((kit.x, kit.y), (2, 4));
    assert_eq!(
        f.npcs.iter().filter(|n| n.behind).count(),
        1,
        "one of the two waits behind the door"
    );
    let walked = watch(&mut f, &content, "test_walker", |f| {
        find(f, "test_walker").is_some_and(|n| n.asleep)
    });
    assert_eq!(walked.last(), Some(&(2, 1)), "asleep in bed");
    let walked = watch(&mut f, &content, "test_kit", |f| {
        find(f, "test_kit").is_some_and(|n| n.asleep)
    });
    assert_eq!(walked.last(), Some(&(3, 1)), "Kit asleep in bed too");
}

fn key(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
    KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind)
}

/// Walk `tiles` steps one way on the meadow and stop. Returns the tiles the hero left.
fn walk(app: &mut App, act: Act, code: KeyCode, tiles: usize) -> Vec<(i32, i32)> {
    let pos = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        (g.x, g.y)
    };
    let mut left = Vec::new();
    let mut last = pos(app);
    app.held.push(act);
    app.key(key(code, KeyEventKind::Press));
    for _ in 0..2000 {
        // A step moves the hero onto the next tile as it starts.
        let now = pos(app);
        if now != last {
            left.push(last);
            last = now;
        }
        if left.len() >= tiles {
            break;
        }
        app.tick();
    }
    app.held.retain(|&a| a != act);
    app.key(key(code, KeyEventKind::Release));
    for _ in 0..60 {
        app.tick();
    }
    assert_eq!(pos(app), last, "no step after letting go");
    left
}

fn on_meadow() -> App {
    let mut app = app();
    app.warp("meadow", 2, 1);
    for _ in 0..60 {
        app.tick();
    }
    app
}

#[test]
fn the_party_walks_in_a_line_on_the_tiles_the_hero_left() {
    let mut app = on_meadow();
    let s = app.session.as_ref().unwrap();
    let members = follow::members(&s.g).len();
    assert_eq!(members, 3, "three members behind the hero");
    assert!(
        follow::line(s).iter().all(|f| f.at == (2, 1)),
        "after the warp, everyone on the hero's tile"
    );

    let left = walk(&mut app, Act::Right, KeyCode::Right, 5);
    let s = app.session.as_ref().unwrap();
    assert!(s.walk.is_none());
    let line: Vec<(i32, i32)> = follow::line(s).iter().map(|f| f.at).collect();
    let behind: Vec<(i32, i32)> = left.iter().rev().take(3).copied().collect();
    assert_eq!(line, behind, "each on a tile the hero left, nearest first");

    // They block nothing: the hero walks back onto the first of them.
    let hero = (s.g.x, s.g.y);
    walk(&mut app, Act::Left, KeyCode::Left, 1);
    let s = app.session.as_ref().unwrap();
    assert_eq!((s.g.x, s.g.y), (hero.0 - 1, hero.1));

    // A warp gathers them on the hero's tile again.
    app.warp("meadow", 10, 2);
    for _ in 0..60 {
        app.tick();
    }
    let s = app.session.as_ref().unwrap();
    assert!(follow::line(s).iter().all(|f| f.at == (10, 2)));
}

#[test]
fn the_line_changes_nothing_the_game_saves() {
    let walked = |solo: bool| {
        let mut app = on_meadow();
        if solo {
            let s = app.session.as_mut().unwrap();
            let hero = s.g.hero().id.clone();
            s.g.active.retain(|id| *id == hero);
        }
        walk(&mut app, Act::Right, KeyCode::Right, 6);
        let g = &app.session.as_ref().unwrap().g;
        (g.x, g.y, g.steps, g.facing)
    };
    assert_eq!(walked(false), walked(true));
}

/// Out by day on a spot kept for when it is not night, in bed at home at night: at five in
/// the morning they come out of the door, at eight in the evening they go back in.
#[test]
fn at_five_they_come_out_of_the_door_and_at_eight_go_back_in() {
    let content = content();
    let mut g = at(4);
    g.time = GameTime(4 * 60 + 59);
    let mut f = Field::enter("street", &g, &content);
    assert!(find(&f, "test_kit").is_none(), "at home before five");
    turn(&mut f, &mut g, &content, 5 * 60);
    let n = find(&f, "test_kit").expect("out at five");
    assert_eq!((n.x, n.y), (12, 2), "coming out of the door");
    let walked = watch(&mut f, &content, "test_kit", |f| {
        find(f, "test_kit").is_some_and(|n| n.route.is_empty() && n.step_anim == 0)
    });
    assert_eq!(walked.last(), Some(&(4, 0)));

    let mut h = at(4);
    h.time = GameTime(4 * 60 + 59);
    let mut hut = Field::enter("hut", &h, &content);
    assert!(find(&hut, "test_kit").is_some_and(|n| n.asleep));
    turn(&mut hut, &mut h, &content, 5 * 60);
    let n = find(&hut, "test_kit").expect("on the way out");
    assert!(n.leaving && !n.asleep);
    let walked = watch(&mut hut, &content, "test_kit", |f| {
        find(f, "test_kit").is_none()
    });
    assert_eq!(walked.last(), Some(&(2, 4)), "out over the doorstep");

    g.time = GameTime(19 * 60 + 59);
    let mut f = Field::enter("street", &g, &content);
    turn(&mut f, &mut g, &content, 20 * 60);
    let n = find(&f, "test_kit").expect("on the way home");
    assert!(n.leaving);
    let walked = watch(&mut f, &content, "test_kit", |f| {
        find(f, "test_kit").is_none()
    });
    assert_eq!(walked.last(), Some(&(12, 2)), "in at the door");
}
