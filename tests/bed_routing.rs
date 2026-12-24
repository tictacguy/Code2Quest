//! Someone who comes home at nightfall walks into their bed and lies down there, although a
//! bed is not ground anyone walks on.

use code2quest::app::{Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, Pose};
use code2quest::field::Field;
use code2quest::game::GameTime;
use code2quest::input::Keymap;
use code2quest::render::Art;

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

fn ctx() -> Ctx {
    let a = Assets::from_files(files());
    let art = Art::load(&a).expect("art loads");
    let content = match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    Ctx::new(art, content, Settings::default(), keys)
}

#[test]
fn coming_home_at_nightfall_they_get_into_bed() {
    let ctx = ctx();
    let c = &ctx.content;
    let mut g = demo::demo_game(&ctx);
    g.time = GameTime(18 * 60);
    let mut f = Field::enter("test_home", &g, c);
    assert!(f.npcs.iter().all(|n| n.npc != "test_walker"), "out at dusk");
    let was = g.clone();
    g.time = GameTime(22 * 60);
    f.change_phase(&was, &g, c);
    let mut rng = code2quest::rng::Rng::new(7);
    for _ in 0..3000 {
        if f.npcs.iter().any(|n| n.npc == "test_walker" && n.asleep) {
            break;
        }
        f.tick_npcs(&mut rng, &[], c);
    }
    let h = f
        .npcs
        .iter()
        .find(|n| n.npc == "test_walker")
        .expect("home");
    let bed = c.npcs["test_walker"]
        .schedule
        .iter()
        .find(|s| s.pose == Pose::Sleep)
        .unwrap()
        .at;
    assert!(
        c.map("test_home")
            .tile_at(bed.0, bed.1)
            .is_some_and(|t| !c.tile(t).walk),
        "the bed is not ground to walk on"
    );
    assert!(h.asleep, "the walker at ({},{}), awake", h.x, h.y);
    assert_eq!((h.x, h.y), bed, "in bed");
}
