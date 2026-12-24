//! Story spots: a map placement whose condition holds puts that NPC there, on every map and
//! whatever their schedule says. Placements without a condition still give way to the
//! schedule, as before.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{GameState, GameTime};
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

/// The sleeper's schedule keeps them at home at dawn, by day and at night.
const IN_THE_YARD: &str = r#"
[[npcs]]
npc = "test_sleeper"
at = [4, 2]
when = ["flag:sleeper_out"]
"#;

/// A second story spot that holds together with the first one.
const BY_THE_DOOR: &str = r#"
[[npcs]]
npc = "test_sleeper"
at = [4, 3]
when = ["flag:sleeper_out"]
"#;

fn content(extra: &[(&str, &str)]) -> Content {
    let mut files = files();
    for (path, text) in extra {
        let f = files.iter_mut().find(|(p, _)| p == path).unwrap();
        f.1.push_str(text);
    }
    let a = Assets::from_files(files);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art).expect("content loads")
}

/// A game at 10:00 on the first day, when the sleeper's schedule says they are at home.
fn game(content: Content) -> (App, GameState) {
    let art = Art::load(&Assets::embedded()).unwrap();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let app = App::new(Ctx::new(art, content, Settings::default(), keys));
    let mut g = demo::demo_game(&app.ctx);
    g.time = GameTime(10 * 60);
    (app, g)
}

/// Where the sleeper stands on a map, if they are there.
fn sleeper(app: &App, g: &GameState, map: &str) -> Option<(i32, i32)> {
    let f = Field::enter(map, g, &app.ctx.content);
    let mut found = f.npcs.iter().filter(|n| n.npc == "test_sleeper");
    let at = found.next().map(|n| n.home);
    assert!(found.next().is_none(), "the sleeper stands twice on {map}");
    at
}

#[test]
fn the_schedule_holds_until_the_story_spot_does() {
    let (app, mut g) = game(content(&[("data/maps/test_yard.toml", IN_THE_YARD)]));
    assert_eq!(
        sleeper(&app, &g, "test_home"),
        Some((3, 2)),
        "at home, as scheduled"
    );
    assert_eq!(sleeper(&app, &g, "test_yard"), None);

    g.flags.insert("sleeper_out".into());
    assert_eq!(
        sleeper(&app, &g, "test_yard"),
        Some((4, 2)),
        "the story moves them"
    );
    assert_eq!(
        sleeper(&app, &g, "test_home"),
        None,
        "and they are not at home too"
    );

    // At any time of day.
    g.time = GameTime(23 * 60);
    assert_eq!(sleeper(&app, &g, "test_yard"), Some((4, 2)));
    assert_eq!(sleeper(&app, &g, "test_home"), None);
}

#[test]
fn two_story_spots_at_once_take_the_first_in_map_order() {
    let (app, mut g) = game(content(&[
        ("data/maps/test_yard.toml", IN_THE_YARD),
        ("data/maps/test_home.toml", BY_THE_DOOR),
    ]));
    g.flags.insert("sleeper_out".into());
    // test_home comes before test_yard.
    assert_eq!(sleeper(&app, &g, "test_home"), Some((4, 3)));
    assert_eq!(sleeper(&app, &g, "test_yard"), None);
}

/// Every map an NPC stands on, with their spot.
fn everywhere(app: &App, g: &GameState, npc: &str) -> Vec<(String, (i32, i32))> {
    let c = &app.ctx.content;
    c.maps
        .iter()
        .filter(|(_, m)| m.def.generator.is_none())
        .flat_map(|(id, _)| {
            Field::enter(id, g, c)
                .npcs
                .into_iter()
                .filter(|n| n.npc == npc)
                .map(|n| (id.clone(), n.home))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn time_of_day_placements_stay_where_they_were() {
    // The walker and the watch are placed with time conditions that agree with their
    // schedules. Those placements are story spots; nobody may move. Off the night watch, the
    // watch's schedule takes them home.
    let (app, mut g) = game(content(&[]));
    let at = |m: &str, x: i32, y: i32| vec![(m.to_string(), (x, y))];
    // Dawn, day and dusk are "not night".
    for hour in [6, 10, 19] {
        g.time = GameTime(hour * 60);
        assert_eq!(
            everywhere(&app, &g, "test_walker"),
            at("test_yard", 6, 1),
            "{hour}:00"
        );
        // The watch sleeps at home after the night, and eats there at dusk before it.
        let home = if hour == 19 { (4, 3) } else { (1, 1) };
        assert_eq!(
            everywhere(&app, &g, "test_watch"),
            at("test_home", home.0, home.1),
            "{hour}:00"
        );
    }
    g.time = GameTime(23 * 60);
    // At night the walker is asleep at home, and the watch is out.
    assert_eq!(everywhere(&app, &g, "test_walker"), at("test_home", 1, 1));
    assert_eq!(everywhere(&app, &g, "test_watch"), at("test_yard", 8, 2));
    // The sleeper has no story spot: their schedule keeps them at home.
    assert_eq!(everywhere(&app, &g, "test_sleeper"), at("test_home", 7, 1));
}

#[test]
fn parked_people_appear_on_no_map_at_any_hour() {
    // Thornwick's old villagers are parked: their schedules stay written, but nobody reads them
    // and no map places them, at any hour.
    let (app, mut g) = game(content(&[]));
    let c = &app.ctx.content;
    let parked: Vec<&str> = c
        .npcs
        .iter()
        .filter(|(_, n)| n.parked)
        .map(|(id, _)| id.as_str())
        .collect();
    assert!(parked.contains(&"hal"), "the old villagers are parked");
    for hour in 0..24 {
        g.time = GameTime(hour * 60);
        for (map, _) in c.maps.iter().filter(|(_, m)| m.def.generator.is_none()) {
            let field = Field::enter(map, &g, c);
            let seen: Vec<&str> = field.npcs.iter().map(|n| n.npc.as_str()).collect();
            for id in &parked {
                assert!(!seen.contains(id), "{id} on {map} at {hour}:00");
            }
        }
    }
}
