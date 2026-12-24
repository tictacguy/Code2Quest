//! Parked people and factions (`parked = true`): set aside, they appear nowhere. A parked
//! NPC's schedule stays written but puts them on no map, and no map may place them. A parked
//! faction is not on the menu's World page and its events never happen, while its state
//! stays in the game.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::{Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::input::Keymap;
use code2quest::render::Art;
use code2quest::world::ActiveEvent;

/// A yard of grass with nobody placed on it.
const YARD: &str = r#"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..........
..........
..........
'''

[legend]
"." = "grass"
"#;

/// Someone who spends the day in the yard and sleeps there at night.
const NPCS: &str = r#"
[[npc]]
id = "test_dweller"
name = "Dweller"
sprite = "child_b"
species = "Human"
age = 30
occupation = "Test"
schedule = [
  { time = "day", map = "yard", at = [4, 1], activity = "standing" },
  { time = "night", map = "yard", at = [6, 1], activity = "sleeping", pose = "sleep" },
]
talk = [{ when = ["flag:test_never"], node = "a" }]

[npc.nodes.a]
say = [["Hello."]]
"#;

/// A test faction with an event that would start on the first day.
const FACTION: &str = r#"
[[faction]]
id = "test_guild"
name = "Test Guild"
kind = "village"
label = "Test guild"
leader = "Nobody"
goal = "To be tested."
resources = 50
strength = 50
"#;

const EVENT: &str = r#"
[[event]]
id = "test_fair"
title = "A test fair"
faction = "test_guild"
chance = 1.0
days = 3
news = "there is a test fair"
"#;

fn assets(npcs: &str, yard: &str, parked_faction: bool) -> Assets {
    let faction = if parked_faction {
        format!("{FACTION}parked = true\n")
    } else {
        FACTION.to_string()
    };
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/factions.toml" {
                format!("{t}\n{faction}")
            } else if p == "data/events.toml" {
                format!("{t}\n{EVENT}")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            ("data/maps/yard.toml".to_string(), yard.to_string()),
            ("data/npcs/test_parked.toml".to_string(), npcs.to_string()),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(npcs: &str, yard: &str, parked_faction: bool) -> Result<Content, Vec<String>> {
    let a = assets(npcs, yard, parked_faction);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn ctx(npcs: &str, parked_faction: bool) -> Ctx {
    let a = assets(npcs, YARD, parked_faction);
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
    Ctx::new(art, content, settings, keys)
}

fn parked(npcs: &str) -> String {
    npcs.replace(
        "occupation = \"Test\"\n",
        "occupation = \"Test\"\nparked = true\n",
    )
}

/// Who stands on the yard at `hour`: their ids and spots.
fn on_the_yard(content: &Content, ctx: &Ctx, hour: u64) -> Vec<(String, (i32, i32), bool)> {
    let mut g = demo::demo_game(ctx);
    g.time.advance_to_hour(hour);
    let f = Field::enter("yard", &g, content);
    f.npcs
        .iter()
        .map(|n| (n.npc.clone(), (n.x, n.y), n.asleep))
        .collect()
}

#[test]
fn a_parked_npc_appears_nowhere_and_keeps_their_schedule_written() {
    let c = ctx(NPCS, false);
    let content = c.content.clone();
    assert_eq!(
        on_the_yard(&content, &c, 10),
        [("test_dweller".to_string(), (4, 1), false)],
        "by day their schedule puts them in the yard"
    );
    assert_eq!(
        on_the_yard(&content, &c, 23),
        [("test_dweller".to_string(), (6, 1), true)],
        "asleep at night"
    );

    let c = ctx(&parked(NPCS), false);
    let content = c.content.clone();
    let d = &content.npcs["test_dweller"];
    assert!(d.parked);
    assert_eq!(d.schedule.len(), 2, "the schedule stays as it was written");
    for hour in [6, 10, 19, 23] {
        assert!(
            on_the_yard(&content, &c, hour).is_empty(),
            "nobody on the yard at {hour}:00"
        );
    }
}

#[test]
fn the_check_refuses_a_parked_npc_placed_on_a_map() {
    let placed = YARD.replace(
        "[legend]",
        "[[npcs]]\nnpc = \"test_dweller\"\nat = [2, 1]\n\n[legend]",
    );
    assert!(load(NPCS, &placed, false).is_ok(), "placed and not parked");
    let errors = load(&parked(NPCS), &placed, false).unwrap_err();
    assert_eq!(
        errors,
        ["map yard: npc test_dweller is parked; a parked npc is placed on no map"]
    );
    assert!(
        load(&parked(NPCS), YARD, false).is_ok(),
        "parked and nowhere"
    );
}

/// The yard with a scene in which the dweller shows up.
const VISIT: &str = r#"
[[scene]]
id = "test_visit"
start = "a"

[scene.nodes.a]
do = ["appear:test_dweller:3:1"]
say = [["Someone is here."]]
"#;

#[test]
fn a_parked_npcs_schedule_is_no_place_to_be_after_a_scene() {
    let yard = YARD.replace(
        "[legend]",
        "[[triggers]]\nid = \"visit\"\nat = [[1, 1]]\nscene = \"test_visit\"\n\n[legend]",
    );
    let check = |npcs: &str| {
        let files = assets(npcs, &yard, false)
            .under("", "")
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .chain([("data/scenes/test_visit.toml".to_string(), VISIT.to_string())])
            .collect::<Vec<(String, String)>>();
        let a = Assets::from_files(files);
        Content::load(&a, &Art::load(&a).expect("art loads"))
    };
    assert!(check(NPCS).is_ok(), "the schedule takes them back");
    assert_eq!(
        check(&parked(NPCS)).unwrap_err(),
        ["scene test_visit: test_dweller has no story spot after the scene; they would vanish"]
    );
}

/// The menu's World page as text.
fn world_page(c: Ctx) -> String {
    let mut app = demo::village(c);
    let menu = Menu::open(&app, Page::World);
    app.stack.push(Mode::Menu(Box::new(menu)));
    for _ in 0..5 {
        app.tick();
    }
    demo::text(&demo::render(&app, 120, 40))
}

#[test]
fn a_parked_faction_is_off_the_world_page_and_its_events_never_happen() {
    assert!(world_page(ctx(NPCS, false)).contains("Test Guild"));
    let page = world_page(ctx(NPCS, true));
    assert!(!page.contains("Test Guild"), "{page}");

    for parked in [false, true] {
        let c = ctx(NPCS, parked);
        let content = &c.content;
        let mut g = demo::demo_game(&c);
        g.world.ensure_factions(content);
        assert!(
            g.world.faction("test_guild").is_some(),
            "its state is kept either way"
        );
        let started = g
            .world
            .roll_events(1, 7, content, &["test_fair"], 0)
            .map(|e| e.id.clone());
        assert_eq!(
            started.is_some(),
            !parked,
            "the fair starts only if the guild is not parked"
        );

        // A fair a save already had going does nothing for a parked guild.
        g.world.events = vec![ActiveEvent {
            id: "test_fair".into(),
            until: 9,
        }];
        assert_eq!(g.world.active_events(content).is_empty(), parked);
    }
}
