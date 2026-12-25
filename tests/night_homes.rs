//! People at home at night: a schedule slot with `pose = "sleep"` puts them in bed, still and
//! not talking. Stairs are warps between two interiors, and an inn can wake the party in a
//! room on another map.

use code2quest::app::town::Prompt;
use code2quest::app::{App, Ctx, FADE_OUT_FRAMES, Mode, Session, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::{GameState, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use code2quest::rng::Rng;

/// The real content with each `(file, from, to)` replacement made (an empty `from` appends).
/// The inn's real stairs lead to `inn_upstairs`: up from (10, 3), down from its (10, 3).
fn content(edits: &[(&str, &str, &str)]) -> Content {
    let mut files = files();
    for (path, from, to) in edits {
        let f = files.iter_mut().find(|(p, _)| p == path).unwrap();
        if from.is_empty() {
            f.1.push_str(to);
        } else {
            assert!(f.1.contains(from), "{from} is not in {path}");
            f.1 = f.1.replacen(from, to, 1);
        }
    }
    let a = Assets::from_files(files);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art).expect("content loads")
}

/// A yard and a house with two beds, for people with a schedule: the people of the shipped
/// game have none, since the clock stands still in chapter 1.
const HOME: &str = r##"
id = "test_home"
name = "Test Home"
kind = "interior"
region = "Test"
exit = { at = [0, 0], to = "test_yard", pos = [2, 1] }
grid = '''
#########
#H.....H#
#b.....b#
#.......#
####.####
'''

[legend]
"#" = "wall_wood"
"." = "floor_wood"
"H" = "bed_head"
"b" = "bed"
"##;

const YARD: &str = r##"
id = "test_yard"
name = "Test Yard"
kind = "town"
region = "Test"
grid = '''
..........
..........
..........
..........
'''

[legend]
"." = "grass"

[[warps]]
at = [2, 0]
to = "test_home"
pos = [4, 3]
"##;

/// The sleeper keeps to the house; the day walker is out in the yard while it is not night;
/// the night watch is out at night and sleeps by day.
const PEOPLE: &str = r##"
[[npc]]
id = "test_sleeper"
name = "Sleeper"
sprite = "elder"
species = "Human"
age = 70
occupation = "Test"
schedule = [
  { time = "dawn", map = "test_home", at = [3, 2], activity = "making tea" },
  { time = "day", map = "test_home", at = [3, 2], activity = "reading" },
  { time = "night", map = "test_home", at = [7, 1], activity = "asleep", pose = "sleep" },
]
talk = [{ when = ["flag:never"], node = "a" }]

[npc.nodes.a]
say = [["Hello."]]

[[npc]]
id = "test_walker"
name = "Walker"
sprite = "villager_f"
species = "Human"
age = 30
occupation = "Test"
schedule = [{ time = "night", map = "test_home", at = [1, 1], activity = "asleep", pose = "sleep" }]
talk = [{ when = ["flag:never"], node = "a" }]

[npc.nodes.a]
say = [["Hello."]]

[[npc]]
id = "test_watch"
name = "Watch"
sprite = "guard"
species = "Human"
age = 40
occupation = "Test"
schedule = [
  { time = "dawn", map = "test_home", at = [1, 1], activity = "asleep", pose = "sleep" },
  { time = "day", map = "test_home", at = [1, 1], activity = "asleep", pose = "sleep" },
  { time = "dusk", map = "test_home", at = [4, 3], activity = "eating" },
]
talk = [{ when = ["flag:never"], node = "a" }]

[npc.nodes.a]
say = [["Hello."]]
"##;

/// The walker's and the watch's story spots, by the time of day.
const SPOTS: &str = r##"
[[npcs]]
npc = "test_walker"
at = [6, 1]
when = ["!time:night"]

[[npcs]]
npc = "test_watch"
at = [8, 2]
when = ["time:night"]
"##;

/// The shipped files with the test house, yard and people added.
fn files() -> Vec<(String, String)> {
    Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([
            ("data/maps/test_home.toml".to_string(), HOME.to_string()),
            (
                "data/maps/test_yard.toml".to_string(),
                format!("{YARD}{SPOTS}"),
            ),
            ("data/npcs/test_people.toml".to_string(), PEOPLE.to_string()),
        ])
        .collect()
}

/// The sleeper's night at home, asleep in bed.
fn sleeper_in_bed() -> Content {
    content(&[])
}

/// A game on `map` at (`x`, `y`), at `hour` on the first day, on the map.
fn play(content: Content, map: &str, x: i32, y: i32, hour: u64) -> App {
    let art = Art::load(&Assets::embedded()).unwrap();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        text_speed: "instant".into(),
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    let mut g: GameState = demo::demo_game(&app.ctx);
    g.time = GameTime(hour * 60);
    g.map = map.into();
    (g.x, g.y) = (x, y);
    app.session = Some(Session::new(g, &app.ctx.content));
    app.stack = vec![Mode::Explore];
    app
}

fn sleeper(app: &App) -> Option<&code2quest::field::NpcInst> {
    let s = app.session.as_ref().unwrap();
    s.field.npcs.iter().find(|n| n.npc == "test_sleeper")
}

#[test]
fn asleep_at_night_up_and_about_by_day() {
    let night = play(sleeper_in_bed(), "test_home", 4, 3, 23);
    let h = sleeper(&night).expect("the sleeper is at home at night");
    assert!(h.asleep);
    assert_eq!((h.x, h.y), (7, 1));
    assert_eq!(h.wander, 0, "nobody walks in their sleep");

    let day = play(sleeper_in_bed(), "test_home", 4, 3, 10);
    assert!(!sleeper(&day).expect("the sleeper is at home by day").asleep);

    // Without the pose, the night slot is the old one: there, awake.
    let plain = play(
        content(&[(
            "data/npcs/test_people.toml",
            r#"at = [7, 1], activity = "asleep", pose = "sleep" }"#,
            r#"at = [7, 1], activity = "asleep" }"#,
        )]),
        "test_home",
        4,
        3,
        23,
    );
    assert!(!sleeper(&plain).unwrap().asleep);
}

#[test]
fn a_sleeper_keeps_still_and_does_not_talk() {
    let mut app = play(sleeper_in_bed(), "test_home", 6, 1, 23);
    let content = app.ctx.content.clone();
    let s = app.session.as_mut().unwrap();
    let mut rng = Rng::new(7);
    for _ in 0..600 {
        s.field.tick_npcs(&mut rng, &[(6, 1)], &content);
    }
    let h = s
        .field
        .npcs
        .iter()
        .find(|n| n.npc == "test_sleeper")
        .unwrap();
    assert_eq!((h.x, h.y), (7, 1), "still in bed");
    s.g.facing = code2quest::game::Dir::Right;
    app.press(Act::Confirm);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    for _ in 0..5 {
        app.tick();
    }
    let text = code2quest::app::demo::text(&code2quest::app::demo::render(&app, 120, 40));
    let text = format!("{text}{}", code2quest::app::demo::said(&app));
    assert!(text.contains("Sleeper is fast asleep."), "{text}");
}

#[test]
fn stairs_lead_between_two_interiors() {
    let c = content(&[]);
    let mut app = play(c, "inn", 9, 3, 10);
    // A step, then the fade to black before the other floor.
    let walk = |app: &mut App, act| {
        app.press(act);
        for _ in 0..8 + FADE_OUT_FRAMES {
            app.tick();
        }
    };
    // Onto the first step, which is taken from its side.
    walk(&mut app, Act::Right);
    let at = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        (g.map.clone(), g.x, g.y)
    };
    assert_eq!(at(&app), ("inn_upstairs".into(), 10, 4), "up the stairs");
    assert!(app.darkness().is_some(), "coming out of black");
    // Upstairs the stairs stand in the same corner: round to the side of the first step.
    for act in [Act::Left, Act::Up, Act::Right] {
        walk(&mut app, act);
    }
    assert_eq!(at(&app), ("inn".into(), 10, 4), "and back down");
}

#[test]
fn an_inn_can_wake_the_party_upstairs() {
    let c = content(&[(
        "data/maps/inn.toml",
        "inn_return = [9, 4]",
        r#"inn_return = { map = "inn_upstairs", at = [3, 2] }"#,
    )]);
    let mut app = play(c, "inn", 3, 4, 20);
    let prompt = Prompt::inn(&app, 10);
    app.stack.push(Mode::Prompt(prompt));
    app.press(Act::Confirm);
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.last_inn, ("inn_upstairs".to_string(), 3, 2));
}

#[test]
fn a_bad_inn_return_is_reported() {
    let load = |to: &str| {
        let mut files: Vec<(String, String)> = Assets::embedded()
            .under("", "")
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .collect();
        let f = files
            .iter_mut()
            .find(|(p, _)| p == "data/maps/inn.toml")
            .unwrap();
        f.1 = f.1.replacen("inn_return = [9, 4]", to, 1);
        let a = Assets::from_files(files);
        let art = Art::load(&a).unwrap();
        Content::load(&a, &art).err().unwrap_or_default().join("\n")
    };
    assert!(load(r#"inn_return = { map = "attic", at = [1, 1] }"#).contains("unknown map attic"));
    assert!(load("inn_return = [0, 0]").contains("inn_return lands on a blocked tile"));
    assert_eq!(load("inn_return = [9, 4]"), "");
}
