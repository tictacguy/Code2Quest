//! What holds in chapter 1 whatever the order: on the third day nothing opens before Nilo is
//! seen, nobody speaks of the forgotten out of turn, and what breaks on the mainland breaks
//! once.

mod player;

use code2quest::app::App;
use code2quest::content::Content;
use code2quest::game::state::Dir;
use player::*;
use std::collections::{BTreeMap, BTreeSet};

/// The doors of Thornwick that wait for Nilo on the third day: his mother's, the archivist's
/// and the store's.
const WAITING: [&str; 3] = ["thornwick_cottage", "hal_house", "shop"];

/// Step towards a door that may not open, and read what is said.
fn knock(app: &mut App, at: (i32, i32)) -> String {
    let beside = [
        (at.0, at.1 + 1),
        (at.0, at.1 - 1),
        (at.0 - 1, at.1),
        (at.0 + 1, at.1),
    ];
    assert!(walk_to(app, &beside), "no way to the door {at:?}");
    let (x, y) = pos(app);
    let d = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
        .into_iter()
        .find(|d| (x + d.delta().0, y + d.delta().1) == at)
        .unwrap();
    app.press(act_for(d));
    ticks(app, 8);
    settle_reading(app, true)
}

/// Walk onto a trigger and read what it says.
fn read_trigger(app: &mut App, scene: &str) -> String {
    let cells = triggers_for(app, scene);
    let near: Vec<(i32, i32)> = cells
        .iter()
        .flat_map(|&(x, y)| [(x, y + 1), (x, y - 1), (x - 1, y), (x + 1, y)])
        .filter(|p| !cells.contains(p))
        .collect();
    assert!(walk_around(app, &near, &cells), "no way near {scene}");
    let (x, y) = pos(app);
    let d = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
        .into_iter()
        .find(|d| cells.contains(&(x + d.delta().0, y + d.delta().1)))
        .unwrap();
    app.press(act_for(d));
    ticks(app, 8);
    settle_reading(app, true)
}

/// On the third day Mira lets the hero neither leave nor go in where she would find herself
/// forgotten, until they have seen Nilo; every other door is open. After him, all are.
#[test]
fn on_the_third_day_mira_sees_nilo_first() {
    const LINE: &str = "I want to see Nilo.";
    let dir = TempDir::new("rules-doors");
    let mut app = landed(&dir);
    {
        let content = &app.ctx.content;
        let g = &mut app.session.as_mut().unwrap().g;
        for f in ["wolves_done", "night_passed", "asked_home", "keeper_down"] {
            g.flags.insert(f.into());
        }
        g.recruit("mira", content);
    }
    go_out(&mut app, Dir::Up, "vale");
    let said = read_trigger(&mut app, "mira_wants_nilo");
    assert!(said.contains(LINE), "at the Drownway: {said}");
    assert!(!flag(&app, "thornwick_done"));
    enter(&mut app, "thornwick");

    let doors: Vec<(String, (i32, i32), Vec<String>)> = {
        let warps = &app.ctx.content.map("thornwick").def.warps;
        warps
            .iter()
            .map(|w| (w.to.clone(), w.at, w.when.clone()))
            .collect()
    };
    for to in WAITING {
        assert!(doors.iter().any(|d| d.0 == to), "a door to {to}");
    }
    for (to, at, when) in &doors {
        if WAITING.contains(&to.as_str()) {
            let said = knock(&mut app, *at);
            assert!(said.contains(LINE), "{to}: {said}");
            assert_eq!(map_id(&app), "thornwick", "{to} stays shut");
        } else {
            let g = &app.session.as_ref().unwrap().g;
            assert!(g.check_all(when, &app.ctx.content), "{to} is open");
        }
    }
    let said = read_trigger(&mut app, "mira_wants_nilo_gate");
    assert!(said.contains(LINE), "at the gate: {said}");
    assert_eq!(map_id(&app), "thornwick", "not out of the gate");

    talk_to(&mut app, "nilo");
    assert!(flag(&app, "nilo_met_after"));
    for to in WAITING {
        enter(&mut app, to);
        go_out(&mut app, Dir::Down, "thornwick");
    }
    go_out(&mut app, Dir::Down, "vale");
}

/// Whether something can happen in a phase, given the conditions that phase rules out.
fn possible(when: &[String], never: &[&str]) -> bool {
    !when.iter().any(|w| never.contains(&w.as_str()))
}

/// Every line someone says on their own account with `name` in it, in the talks a phase
/// allows, on any path where nobody else has said the name before.
fn names_first(c: &Content, npc: &str, name: &str, never: &[&str]) -> BTreeSet<String> {
    let d = &c.npcs[npc];
    let mut found = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut open: Vec<String> = d
        .talk
        .iter()
        .filter(|t| possible(&t.when, never))
        .map(|t| t.node.clone())
        .collect();
    while let Some(id) = open.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let n = &d.nodes[&id];
        if possible(&n.when, never) {
            let named: Vec<&String> = n
                .say
                .iter()
                .flatten()
                .filter(|l| l.contains(name))
                .collect();
            if !named.is_empty() {
                // The narrator's words are not heard by anyone in the scene.
                match n.speaker.as_deref() {
                    None => found.extend(named.into_iter().cloned()),
                    Some("") => {}
                    Some(_) => continue,
                }
            }
            for ch in &n.choices {
                if possible(&ch.when, never) && !ch.text.contains(name) {
                    open.extend(ch.go.clone());
                }
            }
        }
        open.extend(n.go.clone());
    }
    found
}

/// On the second day nobody in Thornwick names Nilo before the hero does, and on the third
/// nobody but those who saw it happen names Mira. The archivist does once, writing her down
/// among the visitors, and she asks how. (Memories, rumours and the model add nothing in
/// Thornwick: tests/content.rs, everything_thornwicks_people_say_has_a_condition.)
#[test]
fn nobody_speaks_of_the_forgotten_first() {
    const DAY_2: [&str; 2] = ["!flag:night_passed", "flag:keeper_down"];
    const DAY_3: [&str; 2] = ["!flag:night_passed", "!flag:keeper_down"];
    let dir = TempDir::new("rules-names");
    for language in ["en", "it"] {
        let mut app = boot(&dir);
        let mut settings = app.ctx.settings.clone();
        settings.language = language.into();
        app.set_settings(settings);
        let c = &app.ctx.content;
        let mut people: BTreeSet<&str> = BTreeSet::from(["waddlo"]);
        for m in c.maps.values() {
            if m.def.id == "thornwick" || m.def.place.as_deref() == Some("thornwick") {
                people.extend(m.def.npcs.iter().map(|p| p.npc.as_str()));
            }
        }
        // Mira is with the hero on the third day; Nilo is gone on the second.
        people.remove("mira");
        let mut mira = BTreeMap::new();
        for who in people {
            if who != "nilo" {
                let said = names_first(c, who, "Nilo", &DAY_2);
                assert!(said.is_empty(), "{language}, {who} names Nilo: {said:?}");
            }
            let said = names_first(c, who, "Mira", &DAY_3);
            if !said.is_empty() {
                mira.insert(who.to_string(), said.len());
            }
        }
        let archivist = BTreeMap::from([("scribbolo".to_string(), 1)]);
        assert_eq!(mira, archivist, "{language}: who names Mira");
    }
}

/// The crates and barrels in the open on the mainland break once, say what they held, leave
/// their cell free, and are not back in a game saved and loaded. No others break.
#[test]
fn what_breaks_on_the_mainland_breaks_once() {
    let herb = ["coast_wreck", "coast_barrel_herb", "thornwick_crate"];
    let empty = ["coast_barrel_1", "coast_barrel_2"];
    let tavern = ["tavern_barrel_1", "tavern_barrel_2"];
    let dir = TempDir::new("rules-breaks");
    let mut app = landed(&dir);
    let all: BTreeSet<&str> = herb.iter().chain(&empty).chain(&tavern).copied().collect();
    let breakable: BTreeSet<String> = app
        .ctx
        .content
        .maps
        .values()
        .filter(|m| !["saltmere", "boathouse"].contains(&m.def.id.as_str()))
        .flat_map(|m| m.def.chests.iter())
        .filter(|c| c.breaks.is_some())
        .map(|c| c.id.clone())
        .collect();
    let breakable: BTreeSet<&str> = breakable.iter().map(|s| s.as_str()).collect();
    assert_eq!(breakable, all, "what breaks on the mainland");

    let mut from_the_tavern = Vec::new();
    for map in ["coast", "thornwick"] {
        if map == "thornwick" {
            go_out(&mut app, Dir::Up, "vale");
            enter(&mut app, "thornwick");
        }
        let chests: Vec<(String, (i32, i32))> = {
            let chests = &app.ctx.content.map(map).def.chests;
            let broken = chests.iter().filter(|c| c.breaks.is_some());
            broken.map(|c| (c.id.clone(), c.at)).collect()
        };
        for (id, at) in &chests {
            let herbs = app.session.as_ref().unwrap().g.count("herb");
            face_and_use(&mut app, *at);
            let said = settle_reading(&mut app, true);
            assert!(said.contains(" breaks."), "{id}: {said}");
            let id = id.as_str();
            let found = app.session.as_ref().unwrap().g.count("herb") - herbs;
            assert_eq!(found, u32::from(herb.contains(&id)), "{id}: its herb");
            assert_eq!(
                said.contains("There's nothing inside."),
                empty.contains(&id),
                "{id}: {said}"
            );
            if tavern.contains(&id) {
                from_the_tavern.push(said);
            }
        }
        app.autosave(true);
        app = reopen(app, &dir, 0);
        let s = app.session.as_ref().unwrap();
        for (id, (x, y)) in &chests {
            assert!(s.g.chests.contains(id), "{id} stays broken");
            assert!(s.field.chest_at(*x, *y).is_none(), "{id} is back");
            assert!(
                s.field.walkable(*x, *y, &app.ctx.content, &s.g),
                "{id}: its cell is free"
            );
        }
    }
    let [first, second] = &from_the_tavern[..] else {
        panic!("two barrels behind the tavern");
    };
    assert!(first.contains("Knowing Burpina"), "{first}");
    assert!(second.contains("This one's empty too."), "{second}");
}
