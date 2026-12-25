//! Games saved by 0.1.2.1 (`tests/fixtures/saves_0.1.2.1/`, one cassette each, slot 1) under
//! the content of today. They were played with that version's own program, from a new game on:
//! the island's day, the crossing and Elder Hal by the keys, then the later places, quests,
//! companions and the fight with Vaedris with its own warps, story actions and battles.
//!
//! The first chapter has the sea over the roads, so the table of moves has a `restart`: whoever
//! is past the beginning of the story begins it again on the beach, once, with everything they
//! have. A quest whose giver is parked is not shown anywhere and waits in the save. And nobody
//! wakes in water that was land. The same holds for the games of the version after that one
//! (`tests/fixtures/saves_after_0.1.2.1/`), played by its own program the same way.

mod player;

use code2quest::app::menu::{Menu, Page};
use code2quest::app::view::current_goal;
use code2quest::app::{App, Ctx, Mode, Session, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::content::script::QuestPhase;
use code2quest::field::{Field, settle};
use code2quest::game::GameState;
use code2quest::game::state::Dir;
use code2quest::input::Keymap;
use code2quest::persistence::cassette::Shelf;
use code2quest::render::Art;
use player::*;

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

/// The beach where the boat lands, where the chapter begins.
const BEACH: (&str, i32, i32) = ("coast", 15, 33);
const TEN: u64 = 10 * 60;
const DAY: u64 = 24 * 60;

/// The version online after 0.1.2.1, still without the chapter: on the island through the day
/// and the morning after, and past the sea, the last two in front of the two shut entrances.
const LATER_ON_THE_ISLAND: [(&str, &str); 6] = [
    (
        "start",
        include_str!("fixtures/saves_after_0.1.2.1/start.json"),
    ),
    ("day", include_str!("fixtures/saves_after_0.1.2.1/day.json")),
    (
        "bedtime",
        include_str!("fixtures/saves_after_0.1.2.1/bedtime.json"),
    ),
    (
        "morning",
        include_str!("fixtures/saves_after_0.1.2.1/morning.json"),
    ),
    (
        "kitchen",
        include_str!("fixtures/saves_after_0.1.2.1/kitchen.json"),
    ),
    (
        "attic",
        include_str!("fixtures/saves_after_0.1.2.1/attic.json"),
    ),
];
const LATER_ASHORE: [(&str, &str); 5] = [
    (
        "landed",
        include_str!("fixtures/saves_after_0.1.2.1/landed.json"),
    ),
    (
        "in Thornwick, later",
        include_str!("fixtures/saves_after_0.1.2.1/thornwick.json"),
    ),
    (
        "at Hal's, later",
        include_str!("fixtures/saves_after_0.1.2.1/hal.json"),
    ),
    (
        "by the shut Warren",
        include_str!("fixtures/saves_after_0.1.2.1/warren_shut.json"),
    ),
    (
        "by the shut Archive",
        include_str!("fixtures/saves_after_0.1.2.1/archive_shut.json"),
    ),
];

/// The real content with a file changed.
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

fn with_moves(change: impl Fn(&str) -> String) -> Result<Content, Vec<String>> {
    load(|p, t| match p {
        "data/save_moves.toml" => change(t),
        _ => t.to_string(),
    })
    .1
}

fn real() -> Content {
    with_moves(str::to_string).unwrap_or_else(|e| panic!("{}", e.join("\n")))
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

/// Everything about a game but where it stands, where it wakes and what a restart may set.
fn rest_of(g: &GameState) -> serde_json::Value {
    let mut v = serde_json::to_value(g).unwrap();
    let m = v.as_object_mut().unwrap();
    for k in ["map", "x", "y", "last_inn", "layout", "flags", "time"] {
        assert!(m.remove(k).is_some(), "{k}");
    }
    v
}

/// Whether the party can stand where it is, with the map as its flags have it.
fn stands(g: &GameState, c: &Content) -> bool {
    let f = Field::enter(&g.map, g, c);
    c.walk_at(|x, y| f.tile(x, y), g.x, g.y)
}

/// Every save from past the sea, and the places the played ones do not have: a last rest
/// beyond the water with the party on this side of it, the keep of Reedholm, the floors of the
/// Archive and its vault, and the middle of the night.
fn past_the_sea(c: &Content) -> Vec<(String, GameState)> {
    let mut all: Vec<(String, GameState)> = ASHORE
        .iter()
        .chain(&LATER_ASHORE)
        .map(|(name, text)| (name.to_string(), read(text, c)))
        .collect();
    let asleep_at_reedholm = read(REEDHOLM, c);
    assert_eq!(inn(&asleep_at_reedholm), ("reedholm", 33, 19));
    for (name, map, x, y) in [
        ("in Thornwick, last rest at Reedholm", "thornwick", 45, 57),
        ("the keep of Reedholm", "reedholm_keep", 5, 5),
        ("the Archive, first floor", "archive_1", 5, 5),
        ("the Archive, second floor", "archive_2", 5, 5),
        ("the Archive, third floor", "archive_3", 5, 5),
        ("the vault of the Archive", "archive_vault", 7, 11),
    ] {
        let mut g = asleep_at_reedholm.clone();
        (g.map, g.x, g.y) = (map.into(), x, y);
        all.push((name.into(), g));
    }
    let mut g = asleep_at_reedholm;
    g.time.0 = g.time.0 / DAY * DAY + 22 * 60;
    all.push(("ten at night".into(), g));
    all
}

#[test]
fn whoever_left_the_island_begins_the_chapter_once_with_all_they_have() {
    let c = real();
    for (name, was) in past_the_sea(&c) {
        let mut g = was.clone();
        let notes = settle(&mut g, &c);
        assert_eq!(at(&g), BEACH, "{name}: {notes:?}");
        assert_eq!(inn(&g), BEACH, "{name}: a defeat wakes them there too");
        assert!(stands(&g, &c), "{name}");
        // Levels, companions, items, gold, runes, quests: all as they were.
        assert_eq!(rest_of(&g), rest_of(&was), "{name}");
        let mut flags = was.flags.clone();
        flags.insert("clock_still".into());
        assert_eq!(g.flags, flags, "{name}");

        // Ten in the morning of the day after, as at the landing, and there it stays.
        assert_eq!(g.time.0, (was.time.0 / DAY + 1) * DAY + TEN, "{name}");
        assert!(!g.clock_runs(&c), "{name}");

        // Walked on, saved and loaded again, it stays where it is.
        (g.map, g.x, g.y) = ("vale".into(), 66, 77);
        g.last_inn = ("thornwick".into(), 45, 57);
        let mut shelf = Shelf::default();
        shelf.save(1, &g, "");
        let mut again = read(&shelf.write(&serde_json::json!({})), &c);
        again.version = g.version;
        assert_eq!(settle(&mut again, &c), [""; 0], "{name}");
        assert_eq!(at(&again), ("vale", 66, 77), "{name}");
        assert_eq!(inn(&again), ("thornwick", 45, 57), "{name}");
        assert_eq!(again.time, g.time, "{name}");
    }
}

/// Loaded from its slot the way the title screen does it.
fn opened(g: &GameState, dir: &TempDir) -> App {
    let mut app = boot(dir);
    let store = app.ctx.store.as_mut().unwrap();
    store.save(1, g, "").unwrap();
    let mut app = reopen(app, dir, 1);
    toughen(&mut app);
    app
}

fn to_thornwick(app: &mut App, name: &str) {
    assert_eq!(at(&app.session.as_ref().unwrap().g), BEACH, "{name}");
    go_out(app, Dir::Up, "vale");
    enter(app, "thornwick");
    assert_eq!(map_id(app), "thornwick", "{name}");
}

/// The same party, standing where the game now has it.
fn put(app: &mut App, g: GameState) {
    app.session = Some(Session::new(g, &app.ctx.content));
}

#[test]
fn from_the_beach_thornwick_is_reached_on_foot_after_a_defeat_and_a_homing_thread_too() {
    let c = real();
    for (n, (name, was)) in past_the_sea(&c).into_iter().enumerate() {
        let dir = TempDir::new(&format!("old-walk-{n}"));
        let mut app = opened(&was, &dir);
        to_thornwick(&mut app, &name);

        let mut g = app.session.as_ref().unwrap().g.clone();
        g.wake_after_defeat(&app.ctx.content);
        put(&mut app, g);
        to_thornwick(&mut app, &format!("{name}, after a defeat"));

        let mut g = app.session.as_ref().unwrap().g.clone();
        g.add_item("homing_thread", 1);
        g.use_item("homing_thread", "hero", &app.ctx.content)
            .expect("the thread glows");
        put(&mut app, g);
        to_thornwick(&mut app, &format!("{name}, by the homing thread"));
    }
}

#[test]
fn a_save_from_the_island_and_a_new_game_do_not_move() {
    let c = real();
    for (name, text) in [("island", ISLAND)].iter().chain(&LATER_ON_THE_ISLAND) {
        let was = read(text, &c);
        let mut g = was.clone();
        assert_eq!(settle(&mut g, &c), [""; 0], "{name}");
        assert_eq!((at(&g), inn(&g)), (at(&was), inn(&was)), "{name}");
        assert_eq!((&g.flags, g.time), (&was.flags, was.time), "{name}");
        assert_eq!(g.layout, c.layout.layout, "{name}: nor later, once ashore");
        (g.map, g.x, g.y) = ("thornwick".into(), 45, 57);
        assert_eq!(settle(&mut g, &c), [""; 0], "{name}");
        assert_eq!(at(&g), ("thornwick", 45, 57), "{name}");
    }
}

#[test]
fn on_a_map_that_is_gone_only_who_had_left_the_island_begins_again() {
    let c = real();
    let beach = c.layout.restart.as_ref().expect("the chapter's").to.clone();
    let start = (c.start.map.clone(), c.start.pos.0, c.start.pos.1);
    for (name, text) in ASHORE.iter().chain(&LATER_ASHORE) {
        let mut g = read(text, &c);
        // A house of Reedholm that was a map of its own once.
        (g.map, g.x, g.y) = ("reedholm_store".into(), 5, 5);
        assert!(!c.maps.contains_key(&g.map));
        settle(&mut g, &c);
        assert_eq!((g.map, g.x, g.y), beach, "{name}");
        assert_eq!(g.last_inn, beach, "{name}");
    }
    for (name, text) in [("island", ISLAND)].iter().chain(&LATER_ON_THE_ISLAND) {
        let was = read(text, &c);
        let mut g = was.clone();
        (g.map, g.x, g.y) = ("gone".into(), 5, 5);
        g.last_inn = ("gone".into(), 5, 5);
        settle(&mut g, &c);
        assert_eq!((g.map, g.x, g.y), start, "{name}");
        assert_eq!(g.last_inn, start, "{name}");
        assert_eq!((&g.flags, g.time), (&was.flags, was.time), "{name}");
    }
}

#[test]
fn whoever_begins_again_is_told_once_in_their_language() {
    for (lang, said) in [
        (
            "en",
            "The story has changed: you start again from the Coast, with everything you had.",
        ),
        (
            "it",
            "La storia è cambiata: riparti dalla Costa, con tutto quello che avevi.",
        ),
    ] {
        let dir = TempDir::new(&format!("old-told-{lang}"));
        let mut app = boot(&dir);
        let mut settings = app.ctx.settings.clone();
        settings.language = lang.into();
        app.set_settings(settings);
        let begin = |app: &mut App, g: GameState| {
            app.stack.clear();
            app.begin(g, None);
            let q = std::mem::take(&mut app.queue);
            app.stack.extend(q);
            app.tick();
            // Each page is read more than once while its letters come.
            let mut lines: Vec<String> = Vec::new();
            for l in settle_reading(app, true).lines() {
                if lines.last().is_none_or(|was| was != l) {
                    lines.push(l.to_string());
                }
            }
            lines.join(" ")
        };
        let g = read(REEDHOLM, &app.ctx.content);
        let words = begin(&mut app, g);
        assert_eq!(words, said, "{lang}");
        let g = app.session.as_ref().unwrap().g.clone();
        assert_eq!(begin(&mut app, g), "", "{lang}: not the second time");
        let g = read(ISLAND, &app.ctx.content);
        assert_eq!(begin(&mut app, g), "", "{lang}: nor on the island");
    }
}

#[test]
fn a_later_layout_starts_nobody_again_but_who_never_did() {
    let restart = real().layout.restart.expect("the chapter's").layout;
    let c = with_moves(|t| t.replacen(&format!("\nlayout = {restart}\n"), "\nlayout = 8\n", 1));
    // The boathouse's move went by the file's own number: here it is the later layout's.
    let c = c.unwrap_or_else(|e| panic!("{}", e.join("\n")));
    assert_eq!((restart, c.layout.layout), (7, 8));
    let mut g = read(THORNWICK, &c);
    g.layout = 7;
    let (was, slept, time) = (g.clone(), g.last_inn.clone(), g.time);
    assert_eq!(settle(&mut g, &c), [""; 0], "in the chapter already");
    assert_eq!((at(&g), &g.last_inn, g.time), (at(&was), &slept, time));
    assert_eq!((&g.flags, g.layout), (&was.flags, 8));

    let mut g = read(THORNWICK, &c);
    assert_eq!(g.layout, 6);
    settle(&mut g, &c);
    assert_eq!((at(&g), inn(&g), g.layout), (BEACH, BEACH, 8));
}

#[test]
fn a_full_party_stays_as_it_is() {
    let c = real();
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
    let c = real();
    let mut g = read(VAEDRIS, &c);
    settle(&mut g, &c);
    assert!(g.flags.contains("rootmother_down"));
    assert!(g.runes.contains("anima"));
    assert_eq!(g.bestiary["rootmother"].defeated, 1);
}

#[test]
fn nobody_wakes_in_water_that_was_land() {
    let c = with_moves(|t| t.split("[restart]").next().unwrap().to_string()).unwrap();
    // Without the restart: off the water, to the last inn. Whoever is on land stays there.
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

/// The journal's page of quests as it is read on screen, with `quest` alone in progress.
fn journal_of(c: &Content, art: &Art, quest: &str) -> (String, GameState) {
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut g = read(THORNWICK, c);
    g.quests.clear();
    // Taken on while its giver was still about.
    let mut then = c.clone();
    for n in then.npcs.values_mut() {
        n.parked = false;
    }
    g.apply_all(&[format!("quest:start:{quest}")], &then);
    match quest {
        "tidewright_pages" => {
            for page in ["tidewright_page_1", "tidewright_page_2"] {
                g.add_item(page, 1);
            }
        }
        "thorns_barley" => {
            for _ in 0..3 {
                g.record_defeat("bramblehog", "vale", &then);
            }
        }
        _ => {}
    }
    assert_eq!(g.quest_phase(quest), QuestPhase::Active, "{quest}");
    let mut app = App::new(Ctx::new(art.clone(), c.clone(), settings, keys));
    app.begin(g, None);
    let opened = std::mem::take(&mut app.queue);
    app.stack.extend(opened);
    app.tick();
    let content = app.ctx.content.clone();
    app.session.as_mut().unwrap().g.update_quests(&content);
    let m = Menu::open(&app, Page::Quests);
    app.stack.push(Mode::Menu(Box::new(m)));
    app.tick();
    let text = demo::text(&demo::render(&app, 160, 45));
    (text, app.session.unwrap().g)
}

#[test]
fn every_quest_whose_giver_is_away_is_out_of_the_journal_and_in_the_save() {
    let (art, c) = load(|_, t| t.to_string());
    let c = c.unwrap();
    let mut away = Vec::new();
    for (id, q) in &c.quests {
        let (text, g) = journal_of(&c, &art, id);
        let parked = c.npcs[&q.giver].parked;
        assert_eq!(!text.contains(&q.title), parked, "{id}:\n{text}");
        assert_eq!(g.quest_phase(id), QuestPhase::Active, "{id} waits");
        if id == "tidewright_pages" {
            assert_eq!(g.count("tidewright_page_1"), 1, "Nell's pages are kept");
            assert_eq!(g.count("tidewright_page_2"), 1, "Nell's pages are kept");
        }
        if id == "thorns_barley" {
            assert_eq!(g.quests[id].progress["hogs"], 3, "Oswin's hogs are kept");
        }
        if parked {
            away.push(id.as_str());
        }
    }
    away.sort_unstable();
    assert_eq!(
        away,
        [
            "bounty_blight",
            "bounty_pack",
            "bounty_raiders",
            "fallen_crate",
            "lantern_stone",
            "rook_remedy",
            "sunken_archive",
            "thorns_barley",
            "tidewright_pages",
            "wolves_fold",
        ]
    );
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
    for (from, to, what) in [
        ("\"saltmere\"", "\"nowhere\"", "stay: unknown map nowhere"),
        ("to = [\"coast\"", "to = [\"gone\"", "to: unknown map gone"),
        (
            "inn = [\"coast\", 15, 33]",
            "inn = [\"coast\", 0, 0]",
            "inn: coast (0, 0) is not a walkable tile",
        ),
        ("hour = 10", "hour = 24", "hour 24 is not between 0 and 23"),
        ("layout = 7", "layout = 1", "layout 1 is not between 2 and"),
        ("chapter_restart", "nowhere", "unknown scene nowhere"),
    ] {
        let errors = with_moves(|t| {
            let (moves, restart) = t.split_once("[restart]").unwrap();
            let changed = restart.replacen(from, to, 1);
            assert_ne!(changed, restart, "{from}");
            format!("{moves}[restart]{changed}")
        });
        let got = errors.err().unwrap_or_default().join("\n");
        assert!(
            got.contains(&format!("save_moves: restart: {what}")),
            "{what}: {got}"
        );
    }
}
