//! Plays the opening of the game through the real interface, the way a player would: keys
//! in, frames ticked, no shortcuts into the game state. Then saves, quits and loads again.

mod player;

use code2quest::ai::{AiConfig, AiError, Prompt, Provider, provider::Health};
use code2quest::app::{App, BATTLE_FADE_OUT_FRAMES, Mode, ai::AiHost, demo, title};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::persistence::cassette::Shelf;
use player::*;
use std::path::PathBuf;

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
    leave_by(app, (6, 9), Act::Down);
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
    use_at(app, (4, 3));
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
    assert_eq!((s.g.map.as_str(), s.g.x, s.g.y), ("lighthouse", 6, 2));

    // Then up to Grandpa's door.
    enter(app, "lighthouse_upstairs");
    enter(app, "lighthouse_parents");
    enter(app, "lighthouse_gran");
    assert!(walk_to(app, &[(7, 3)]));
    settle(app);
    assert!(flag(app, "door_seen"), "the broken door");
    enter(app, "lighthouse_attic");
    walk_to(app, &[(9, 4)]);
    settle(app);
    assert_eq!(pos(app), (7, 4), "not out before the wardrobe");
    assert_eq!(app.session.as_ref().unwrap().g.map, "lighthouse_attic");
    use_at(app, (5, 2));
    walk_to(app, &[(9, 4)]);
    settle(app);
    assert!(flag(app, "take_boat"));
    let s = app.session.as_ref().unwrap();
    assert_eq!((s.g.map.as_str(), s.g.x, s.g.y), ("lighthouse_gran", 7, 3));
    assert!(!plain(app), "Grandpa's clothes");
}

/// The striped shell on the beach goes to Grandpa's grave if the hero takes it: on the first
/// visit it is left after the usual words, on a later one it takes the visit's place and the
/// visit is not counted, and a hero who never picks it up just visits. The grave shows it.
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
        leave_by(&mut app, (6, 9), Act::Down);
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
        // It lies at the foot of the stone from then on, and only then.
        let left = app.ctx.content.tile_index["grave_gramps_shell"];
        assert_eq!(
            app.session.as_ref().unwrap().field.tile(GRAVE.0, GRAVE.1) == Some(left),
            carried,
            "{case}: seen on the grave"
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
    leave_by(app, (6, 9), Act::Down);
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
                    leave_by(&mut app, (6, 9), Act::Down);
                }
                "father" => {
                    if app.session.as_ref().unwrap().g.map != "saltmere" {
                        enter(&mut app, "lighthouse");
                        leave_by(&mut app, (6, 9), Act::Down);
                    }
                    talk_to(&mut app, "father");
                }
                _ => {
                    if app.session.as_ref().unwrap().g.map != "saltmere" {
                        enter(&mut app, "lighthouse");
                        leave_by(&mut app, (6, 9), Act::Down);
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
    use_at(&mut app, (4, 3));
    assert!(flag(&app, "massacre"));

    // Up first: the smashed door, and no way through it yet.
    enter(&mut app, "lighthouse_parents");
    enter(&mut app, "lighthouse_gran");
    assert!(walk_to(&mut app, &[(7, 4)]));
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
    assert!(walk_to(&mut app, &[(6, 3)]));
    settle(&mut app);
    assert!(flag(&app, "saw_family"));
    assert!(walk_to(&mut app, &[(6, 8)]));
    app.press(Act::Down);
    ticks(&mut app, 8);
    settle(&mut app);
    let s = app.session.as_ref().unwrap();
    assert_eq!(
        (s.g.map.as_str(), s.g.x, s.g.y),
        ("lighthouse", 6, 8),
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
            leave_by(app, (6, 9), Act::Down);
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
        use_at(app, (5, 2));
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
        use_at(app, (4, 3));
    }
    if !flag(app, "saw_family") && !flag(app, "take_boat") {
        go(app, "lighthouse");
        assert!(walk_to(app, &[(6, 3)]));
        settle(app);
    }
    if !flag(app, "grandpa_clothes") {
        go(app, "lighthouse_attic");
        use_at(app, (5, 2));
    }
    if !flag(app, "take_boat") {
        go(app, "lighthouse_attic");
        walk_to(app, &[(9, 4)]);
        settle(app);
    }
    assert!(flag(app, "take_boat"), "the boat in mind");
    if app.session.as_ref().unwrap().g.map != "boathouse" {
        go(app, "lighthouse");
        leave_by(app, (6, 9), Act::Down);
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
            (6, 8),
            [&DAY[..], &VISITS[..]].concat(),
            None,
        ),
        (
            "bedtime",
            "lighthouse_upstairs",
            (5, 3),
            [&["plain_clothes", "bedtime"][..], &VISITS[..]].concat(),
            None,
        ),
        (
            "bedtime, with the night long gone",
            "lighthouse_upstairs",
            (5, 3),
            [&["plain_clothes", "bedtime"][..], &VISITS[..]].concat(),
            Some(NIGHT_GONE),
        ),
        (
            "the morning after",
            "lighthouse_upstairs",
            (5, 3),
            [&["plain_clothes", "bedtime", "massacre"][..], &VISITS[..]].concat(),
            None,
        ),
        (
            "in Grandpa's room",
            "lighthouse_attic",
            (7, 4),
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
            (7, 4),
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
            (7, 3),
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

/// Games saved by the version after 0.1.2.1 through the same day and morning, played by its
/// own program: each stays where it was and reaches the boat, once, with no story begun again.
#[test]
fn a_save_from_the_island_of_the_version_after_it_reaches_the_boat() {
    for (name, text) in [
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
    ] {
        let dir = TempDir::new(&format!("later-{name}"));
        let mut app = boot(&dir);
        let shelf = Shelf::read(text, &app.ctx.content)
            .expect("a cassette")
            .shelf;
        let was = shelf.load(1).expect("slot 1");
        app.ctx.store.as_mut().unwrap().save(1, &was, "").unwrap();
        let mut app = reopen(app, &dir, 1);
        let g = &app.session.as_ref().unwrap().g;
        let to = island_today(&was.map, (was.x, was.y));
        assert_eq!((&g.map, (g.x, g.y)), (&was.map, to), "{name}");
        finish_the_island(&mut app);
        app.autosave(true);
        let app = reopen(app, &dir, 0);
        let g = &app.session.as_ref().unwrap().g;
        assert_eq!((g.map.as_str(), g.x, g.y), ("coast", 15, 33), "{name}");
    }
}

/// The games of 0.1.3 on the island, one on each floor of the lighthouse and one outside, each
/// with the story at another point: all go on to the boat, once, on the maps of today.
#[test]
fn a_save_from_the_island_of_0_1_3_reaches_the_boat() {
    let text = include_str!("fixtures/saves_0.1.3/island.json");
    for slot in 0..=5 {
        let dir = TempDir::new(&format!("island-013-{slot}"));
        let mut app = boot(&dir);
        let shelf = Shelf::read(text, &app.ctx.content)
            .expect("a cassette")
            .shelf;
        let was = shelf.load(slot).expect("six games");
        app.ctx.store.as_mut().unwrap().save(1, &was, "").unwrap();
        let mut app = reopen(app, &dir, 1);
        assert_eq!(map_id(&app), was.map, "slot {slot}");
        finish_the_island(&mut app);
        assert_eq!(map_id(&app), "coast", "slot {slot}, from {}", was.map);
    }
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
        ("lighthouse", (6, 2), Act::Down, vec![], "saw_family"),
        ("lighthouse_gran", (8, 4), Act::Left, vec![], "door_seen"),
        (
            "lighthouse_attic",
            (7, 4),
            Act::Right,
            vec!["saw_family", "door_seen", "grandpa_clothes"],
            "take_boat",
        ),
        (
            "lighthouse",
            (7, 8),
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

/// On the way out the hero covers the three in the dark: they lie there uncovered while the
/// first line is read, and by the time the hero speaks a blanket is on each.
#[test]
fn the_three_are_covered_when_the_hero_speaks() {
    let dir = TempDir::new("blankets");
    let mut app = new_game(&dir);
    let mut g = app.session.as_ref().unwrap().g.clone();
    g.map = "lighthouse".into();
    (g.x, g.y) = (7, 8);
    g.flags = [
        "clock_still",
        "bedtime",
        "massacre",
        "saw_family",
        "door_seen",
        "grandpa_clothes",
        "take_boat",
    ]
    .map(String::from)
    .into();
    let store = app.ctx.store.as_mut().unwrap();
    store.save(1, &g, "Saltmere").unwrap();
    let mut app = reopen(app, &dir, 1);
    // How many lie there, and how many blankets.
    let floor = |app: &App| {
        let f = &app.session.as_ref().unwrap().field;
        let blanket = app.ctx.content.tile_index["covered_body"];
        let places = [(3, 3), (7, 3), (4, 6)];
        let covered = places.iter().filter(|p| f.tile(p.0, p.1) == Some(blanket));
        (f.npcs.len(), covered.count())
    };
    assert_eq!(floor(&app), (3, 0), "before the scene");
    app.press(Act::Left);
    let (mut first, mut hero) = (false, false);
    for n in 0..3000 {
        let said = demo::said(&app);
        if said.contains("blankets") {
            first = true;
            // Until the dark, where the scene covers them.
            if !flag(&app, "farewell") {
                assert_eq!(floor(&app), (3, 0), "frame {n}: covered too soon");
            }
        }
        if said.contains("I don't know what") {
            hero = true;
            assert_eq!(floor(&app), (0, 3), "frame {n}: not covered yet");
        }
        if first && top(&app) == "explore" {
            break;
        }
        if n % 4 == 0 && top(&app) == "talk" {
            app.press(Act::Confirm);
        }
        app.tick();
    }
    assert!(first && hero, "both lines are said");
    assert_eq!(floor(&app), (0, 3), "after the scene");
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
    leave_by(&mut app, (6, 9), Act::Down);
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
        ("lighthouse_upstairs", (5, 3)),
        ("lighthouse", (6, 8)),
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
    use_at(&mut app, (4, 3));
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

/// Examine a tile of the Keeper's room without stepping on any of `avoid`, and return what is
/// read. It does not wake the Keeper.
fn read_from_outside(app: &mut App, t: (i32, i32), avoid: &[(i32, i32)]) -> String {
    // What can be walked onto is read by arriving with it straight ahead: one step from the
    // cell behind the one beside it. Anything else is faced by pressing towards it.
    let met = flag(app, "keeper_met");
    // While the name of the place is on screen, Confirm only takes it away.
    app.session.as_mut().unwrap().banner = None;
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
    assert_eq!(flag(app, "keeper_met"), met, "{t:?} wakes the Keeper");
    assert_eq!(map_id(app), "grotto_lair");
    text
}

/// In the Keeper's room for the first time, with Mira and all it takes to win, just in from the
/// cave.
fn in_the_keepers_room(dir: &TempDir) -> App {
    let mut app = landed(dir);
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
    // The warp of the cave says where the party stands.
    let (x, y) = {
        let warps = &app.ctx.content.map("grotto").def.warps;
        let w = warps.iter().find(|w| w.to == "grotto_lair");
        w.expect("the cave leads to the lair").pos
    };
    app.warp("grotto_lair", x, y);
    settle(&mut app);
    app
}

/// Before the fight the Keeper's room can be read from the near side of the table: both new
/// books, the damp one and the circle, with nothing waking up. The way out stays open, and the
/// table comes last, since its text leads into the fight.
#[test]
fn the_keepers_room_can_be_read_before_the_fight() {
    let dir = TempDir::new("lair");
    let mut app = in_the_keepers_room(&dir);

    // Nothing here walks past the table: that is what starts the fight.
    let line = triggers_for(&app, "keeper");
    assert!(!line.is_empty(), "walking past the table starts the fight");
    // Both texts, one at each pile: they share one sequence.
    let first = read_from_outside(&mut app, (2, 8), &line);
    let second = read_from_outside(&mut app, (12, 8), &line);
    assert!(first.contains("Snores"), "{first}");
    assert!(second.contains("whistles"), "{second}");
    let damp = read_from_outside(&mut app, (3, 10), &line);
    assert!(damp.contains("still damp"), "{damp}");
    for at in [(5, 7), (9, 7)] {
        let text = read_from_outside(&mut app, at, &line);
        assert!(text.contains("circle"), "{at:?}: {text}");
    }

    // Out to the cave and back.
    let door: Vec<(i32, i32)> = {
        let warps = &app.ctx.content.map("grotto_lair").def.warps;
        let w = warps.iter().filter(|w| w.to == "grotto").map(|w| w.at);
        w.flat_map(|(x, y)| [(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)])
            .collect()
    };
    assert!(walk_around(&mut app, &door, &line), "the way out is open");
    enter(&mut app, "grotto");
    enter(&mut app, "grotto_lair");
    assert!(!flag(&app, "keeper_met"));

    // The table: what is on it, and then the Keeper.
    let table = signs_for(&app, "lair_table");
    face_and_use(&mut app, *table.first().expect("the table can be examined"));
    let said = settle_reading(&mut app, true);
    let laid = said.find("laid for one").expect("the table's own text");
    let wakes = said.find("the stones move").expect("the Keeper wakes");
    assert!(laid < wakes, "{said}");
    assert!(flag(&app, "keeper_met"), "the table leads into the fight");
}

/// Once the Keeper is beaten nothing starts any more, and the whole room can be read, the niches
/// at the back too.
#[test]
fn the_keepers_room_can_be_read_after_the_fight() {
    let dir = TempDir::new("lair-after");
    let mut app = in_the_keepers_room(&dir);
    for f in ["keeper_met", "keeper_beaten", "keeper_down"] {
        app.session.as_mut().unwrap().g.flags.insert(f.into());
    }
    app.warp("grotto_lair", 7, 11);
    settle(&mut app);
    for (at, words) in [
        ((3, 2), "Snores"),
        ((11, 2), "whistles"),
        ((2, 8), "whistles"),
        ((12, 8), "whistles"),
        ((3, 10), "still damp"),
        ((5, 5), "circle"),
        ((9, 7), "circle"),
        ((7, 8), "laid for one"),
    ] {
        let text = read_from_outside(&mut app, at, &[]);
        assert!(text.contains(words), "{at:?}: {text}");
        assert!(!text.contains("the stones move"), "{at:?}: {text}");
    }
}

/// In 0.1.3 the fight started on the circle, so a game could be saved past the table before it.
/// From there the way back out goes through the fight, and the story goes on.
#[test]
fn a_save_from_past_the_table_still_meets_the_keeper() {
    for at in [(3, 3), (11, 6), (3, 7)] {
        let dir = TempDir::new("lair-past");
        let mut app = in_the_keepers_room(&dir);
        app.warp("grotto_lair", at.0, at.1);
        settle(&mut app);
        app.autosave(true);
        let mut app = reopen(app, &dir, 0);
        assert_eq!((map_id(&app), pos(&app)), ("grotto_lair", at));
        assert!(!flag(&app, "keeper_met"), "{at:?}: not yet");

        assert!(
            walk_to(&mut app, &[(7, 11)]),
            "{at:?}: the way back is shut"
        );
        // Saved on the row itself, one step leaves it: the fight waits for the next time past.
        if at.1 == 7 && !flag(&app, "keeper_met") {
            set_off(&mut app, "keeper");
        }
        assert!(flag(&app, "keeper_down"), "{at:?}: the Keeper is beaten");
        assert_eq!(map_id(&app), "coast", "{at:?}: the story goes on");
    }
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
        assert_eq!(s.g.layout, 8);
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
