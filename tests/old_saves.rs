//! Games saved by 0.1.2.1 (`tests/fixtures/saves_0.1.2.1/`, one cassette each, slot 1) under
//! the content of today. They were played with that version's own program, from a new game on:
//! the island's day, the crossing and Elder Hal by the keys, then the later places, quests,
//! companions and the fight with Vaedris with its own warps, story actions and battles.
//!
//! The table of moves can hold one `restart`: whoever is past the beginning of a story begins
//! it again elsewhere, once, with everything they have. A quest whose giver is parked is not
//! shown anywhere and waits in the save. And nobody wakes in water that was land.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::view::current_goal;
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::content::script::QuestPhase;
use code2quest::field::{Field, settle};
use code2quest::game::GameState;
use code2quest::input::Keymap;
use code2quest::persistence::cassette::Shelf;
use code2quest::render::Art;

const ISLAND: &str = include_str!("fixtures/saves_0.1.2.1/island.json");
const THORNWICK: &str = include_str!("fixtures/saves_0.1.2.1/thornwick.json");
const REEDHOLM: &str = include_str!("fixtures/saves_0.1.2.1/reedholm.json");
const DROWNWAY: &str = include_str!("fixtures/saves_0.1.2.1/drownway.json");
const NORTH_BRIDGE: &str = include_str!("fixtures/saves_0.1.2.1/north_bridge.json");
const EAST_VALE: &str = include_str!("fixtures/saves_0.1.2.1/east_vale.json");
const ARCHIVE_GATE: &str = include_str!("fixtures/saves_0.1.2.1/archive_gate.json");
const HAL_HOUSE: &str = include_str!("fixtures/saves_0.1.2.1/hal_house.json");
const WARREN_HALL: &str = include_str!("fixtures/saves_0.1.2.1/warren_hall.json");
const VAEDRIS: &str = include_str!("fixtures/saves_0.1.2.1/vaedris.json");

/// Everyone who has left the island.
const ASHORE: [(&str, &str); 9] = [
    ("thornwick", THORNWICK),
    ("reedholm", REEDHOLM),
    ("drownway", DROWNWAY),
    ("north_bridge", NORTH_BRIDGE),
    ("east_vale", EAST_VALE),
    ("archive_gate", ARCHIVE_GATE),
    ("hal_house", HAL_HOUSE),
    ("warren_hall", WARREN_HALL),
    ("vaedris", VAEDRIS),
];

const TO: (&str, i32, i32) = ("vale", 66, 77);
const INN: (&str, i32, i32) = ("coast", 15, 33);

/// A restart for the tests, one layout past the file's own.
const RESTART: &str = r#"
[restart]
layout = LAYOUT
stay = ["saltmere", "boathouse", "lighthouse", "lighthouse_attic", "lighthouse_gran",
        "lighthouse_parents", "lighthouse_upstairs"]
to = ["vale", 66, 77]
inn = ["coast", 15, 33]
set = ["clock_still"]
"#;

/// Water where the road over the bay and the north bridge were.
const FLOOD: &str = r#"
[[patches]]
at = [190, 96]
tile = "river"
when = ["!flag:zz_ebb"]

[[patches]]
at = [67, 53]
tile = "river"
when = ["!flag:zz_ebb"]
"#;

fn load(change: impl Fn(&str, &str) -> String) -> (Art, Result<Content, Vec<String>>) {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), change(p, t)))
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art);
    (art, c)
}

/// The moves of the game with `restart` added, on the layout after theirs.
fn with_restart(text: &str, restart: &str) -> String {
    let (old, new) = layouts(text);
    let moved = text.replacen(
        &format!("layout = {old}\n"),
        &format!("layout = {new}\n"),
        1,
    );
    // The moves that went by the file's own number keep the old one.
    let moved = moved
        .split("[[move]]")
        .enumerate()
        .map(|(i, m)| match i {
            0 => m.to_string(),
            _ if m.contains("layout =") => m.to_string(),
            _ => format!("\nlayout = {old}{m}"),
        })
        .collect::<Vec<_>>()
        .join("[[move]]");
    format!("{moved}\n{}", restart.replace("LAYOUT", &new.to_string()))
}

fn layouts(text: &str) -> (u32, u32) {
    let old = text
        .lines()
        .find_map(|l| l.strip_prefix("layout = "))
        .and_then(|n| n.trim().parse().ok())
        .expect("the file's layout");
    (old, old + 1)
}

fn restarting(restart: &str) -> (Art, Result<Content, Vec<String>>) {
    load(|p, t| match p {
        "data/save_moves.toml" => with_restart(t, restart),
        "data/maps/vale.toml" => format!("{t}\n{FLOOD}"),
        _ => t.to_string(),
    })
}

fn flooded() -> Content {
    load(|p, t| match p {
        "data/maps/vale.toml" => format!("{t}\n{FLOOD}"),
        _ => t.to_string(),
    })
    .1
    .unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn restart_content() -> Content {
    restarting(RESTART)
        .1
        .unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn read(text: &str, c: &Content) -> GameState {
    let r = Shelf::read(text, c).expect("a cassette");
    assert_eq!(r.skipped, 0, "the slot fits the content of today");
    r.shelf.load(1).expect("slot 1")
}

fn at(g: &GameState) -> (&str, i32, i32) {
    (&g.map, g.x, g.y)
}

fn inn(g: &GameState) -> (&str, i32, i32) {
    (&g.last_inn.0, g.last_inn.1, g.last_inn.2)
}

/// Everything about a game but where it stands, where it wakes and what `settle` may set.
fn rest_of(g: &GameState) -> serde_json::Value {
    let mut v = serde_json::to_value(g).unwrap();
    let m = v.as_object_mut().unwrap();
    for k in ["map", "x", "y", "last_inn", "layout", "flags"] {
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
fn whoever_left_the_island_begins_again_once_with_all_they_have() {
    let c = restart_content();
    for (name, text) in ASHORE {
        let was = read(text, &c);
        let mut g = was.clone();
        let notes = settle(&mut g, &c);
        assert_eq!(at(&g), TO, "{name}: {notes:?}");
        assert_eq!(inn(&g), INN, "{name}");
        assert!(stands(&g, &c), "{name}");
        // Levels, companions, items, gold, runes, quests: all as they were.
        assert_eq!(rest_of(&g), rest_of(&was), "{name}");
        let mut flags = was.flags.clone();
        flags.insert("clock_still".into());
        assert_eq!(g.flags, flags, "{name}");

        // The clock stands still, and a defeat wakes the party at the other place.
        assert!(was.clock_runs(&c) && !g.clock_runs(&c), "{name}");
        let mut fallen = g.clone();
        fallen.wake_after_defeat(&c);
        assert_eq!(at(&fallen), INN, "{name}");
        assert_eq!(fallen.time, g.time, "{name}");

        // Walked on, saved and loaded again, it stays where it is.
        (g.map, g.x, g.y) = ("coast".into(), 15, 33);
        g.last_inn = ("thornwick".into(), 45, 57);
        let mut shelf = Shelf::default();
        shelf.save(1, &g, "");
        let mut again = read(&shelf.write(&serde_json::json!({})), &c);
        again.version = g.version;
        assert_eq!(settle(&mut again, &c), [""; 0], "{name}");
        assert_eq!(at(&again), ("coast", 15, 33), "{name}");
        assert_eq!(inn(&again), ("thornwick", 45, 57), "{name}");
    }
}

#[test]
fn a_save_from_the_island_and_a_new_game_do_not_move() {
    let c = restart_content();
    let was = read(ISLAND, &c);
    let mut g = was.clone();
    assert_eq!(settle(&mut g, &c), [""; 0]);
    assert_eq!((at(&g), inn(&g)), (at(&was), inn(&was)));
    assert_eq!(g.flags, was.flags);
    assert_eq!(g.layout, c.layout.layout, "nor later, once ashore");
    (g.map, g.x, g.y) = ("coast".into(), 15, 33);
    assert_eq!(settle(&mut g, &c), [""; 0]);
    assert_eq!(at(&g), INN);
}

#[test]
fn a_full_party_stays_as_it_is() {
    let c = restart_content();
    let mut g = read(REEDHOLM, &c);
    let ids = |g: &GameState| g.party.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
    let all = ["hero", "oswin", "ilka", "maelis", "corvin"];
    assert_eq!(ids(&g), all, "the hero and four companions");
    settle(&mut g, &c);
    assert_eq!(ids(&g), all);
    assert_eq!(g.active, all[..4], "Corvin waits in reserve");
}

#[test]
fn vaedris_stays_beaten() {
    let c = restart_content();
    let mut g = read(VAEDRIS, &c);
    settle(&mut g, &c);
    assert!(g.flags.contains("rootmother_down"));
    assert!(g.runes.contains("anima"));
    assert_eq!(g.bestiary["rootmother"].defeated, 1);
}

#[test]
fn nobody_wakes_in_water_that_was_land() {
    let c = flooded();
    // Without a restart: off the water, to the last inn. Whoever is on land stays there.
    for (name, text, water) in [
        ("drownway", DROWNWAY, true),
        ("north_bridge", NORTH_BRIDGE, true),
        ("east_vale", EAST_VALE, false),
    ] {
        let was = read(text, &c);
        assert_eq!(!stands(&was, &c), water, "{name}");
        let mut g = was.clone();
        settle(&mut g, &c);
        assert!(stands(&g, &c), "{name}: {:?}", at(&g));
        assert_eq!(at(&g), if water { inn(&was) } else { at(&was) }, "{name}");
    }
}

#[test]
fn a_quest_whose_giver_is_parked_is_not_shown_but_waits_in_the_save() {
    let (art, c) = load(|_, t| t.to_string());
    let mut c = c.unwrap();
    for n in c.npcs.values_mut() {
        n.parked = false;
    }
    let g = read(THORNWICK, &c);
    let title = |q: &str| c.quests[q].title.clone();
    let (main, side) = (title("sunken_archive"), title("rook_remedy"));
    let half = g.quests.clone();
    for q in ["sunken_archive", "rook_remedy"] {
        assert_eq!(g.quest_phase(q), QuestPhase::Active, "{q} is half done");
    }

    let journal = |c: Content, art: Art, g: &GameState| {
        let settings = Settings {
            effects: false,
            language: "en".into(),
            ..Settings::default()
        };
        let keys = Keymap::parse(Keymap::default_text()).unwrap();
        let mut app = App::new(Ctx::new(art, c, settings, keys));
        app.begin(g.clone(), None);
        let opened = std::mem::take(&mut app.queue);
        app.stack.extend(opened);
        app.tick();
        let goal = current_goal(&app, app.session.as_ref().unwrap()).map(|g| g.title);
        let m = Menu::open(&app, Page::Quests);
        app.stack.push(Mode::Menu(Box::new(m)));
        app.tick();
        let text = demo::text(&demo::render(&app, 160, 45));
        (goal, text, app.session.unwrap().g.quests)
    };

    // With everybody about, the journal has them and the panel one of them.
    let (goal, text, _) = journal(c.clone(), art.clone(), &g);
    assert!(goal.is_some());
    assert!(text.contains(&main) && text.contains(&side), "{text}");

    // Their givers parked: neither, and nothing of them is lost.
    for q in half.keys() {
        let giver = c.quests[q].giver.clone();
        c.npcs.get_mut(&giver).unwrap().parked = true;
    }
    let (goal, text, kept) = journal(c.clone(), art, &g);
    assert_eq!(goal, None);
    assert!(!text.contains(&main) && !text.contains(&side), "{text}");
    assert_eq!(kept, half);

    // Nor does it go on in secret: a kill it asks for does not count, no day runs out.
    let mut g = g.clone();
    for (q, def) in &c.quests {
        if !half.contains_key(q) {
            continue;
        }
        for o in &def.objectives {
            if let Some(e) = o.done.strip_prefix("defeat:") {
                g.record_defeat(e, "vale", &c);
            }
        }
    }
    g.time.advance(60 * 24 * 60);
    g.update_quests(&c);
    assert_eq!(g.quests, half);
}

#[test]
fn the_restart_is_checked() {
    let errors = |from: &str, to: &str| {
        let r = RESTART.replacen(from, to, 1);
        assert_ne!(r, RESTART);
        restarting(&r).1.err().unwrap_or_default().join("\n")
    };
    for (from, to, what) in [
        ("\"saltmere\"", "\"nowhere\"", "stay: unknown map nowhere"),
        ("to = [\"vale\"", "to = [\"gone\"", "to: unknown map gone"),
        ("15, 33", "0, 0", "inn: coast (0, 0) is not a walkable tile"),
        (
            "layout = LAYOUT",
            "layout = 1",
            "layout 1 is not between 2 and",
        ),
    ] {
        let got = errors(from, to);
        assert!(
            got.contains(&format!("save_moves: restart: {what}")),
            "{what}: {got}"
        );
    }
}
