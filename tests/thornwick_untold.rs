//! Thornwick forgets a boy, and then his sister. What the hero does about it stays between
//! them: on day 2, with Mira along and after the Keeper, nobody in town has a memory or
//! a rumour that names either of the two, and the model is never told.

use code2quest::ai::tasks;
use code2quest::app::{App, Ctx, demo, summary_source};
use code2quest::game::time::MINUTES_PER_DAY;
use code2quest::world::WorldState;

const TOWN: &str = "thornwick";
const LOST: [&str; 2] = ["Nilo", "Mira"];

/// The town with the hero alone in it, and nothing remembered yet.
fn town() -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let s = app.session.as_mut().unwrap();
    s.g.party.truncate(1);
    s.g.active.truncate(1);
    s.g.pending.clear();
    s.g.world = WorldState::new(1, &app.ctx.content);
    app.tick();
    app
}

fn act(app: &mut App, actions: &[&str]) {
    let actions: Vec<String> = actions.iter().map(|a| a.to_string()).collect();
    let s = app.session.as_mut().unwrap();
    s.g.apply_all(&actions, &app.ctx.content);
    app.tick();
}

/// Everything that anybody could say or be told of what goes on, a week later.
fn talk_of_the_town(app: &mut App, when: &str) -> String {
    let mut told = String::new();
    for _ in 0..7 {
        let s = app.session.as_mut().unwrap();
        s.g.time.advance(MINUTES_PER_DAY);
        app.tick();
    }
    let content = &app.ctx.content;
    let g = &app.session.as_ref().unwrap().g;
    // The two themselves know their own names; it is everybody else who must not.
    let lost = |id: &str| ["nilo", "mira"].contains(&id);
    for (id, st) in g.world.npcs.iter().filter(|(id, _)| !lost(id)) {
        for m in &st.memories {
            told += &format!("\n{id} remembers: {}", m.text);
        }
        if let Some(p) = tasks::consolidate(content, id, &summary_source(st)) {
            told += &format!("\n{id}, summed up: {p:?}");
        }
    }
    for c in &g.world.chronicle {
        told += &format!("\nchronicle: {}", c.text);
    }
    let mut asked = 0;
    for (id, n) in &content.npcs {
        if n.parked || n.faction.as_deref() != Some(TOWN) || lost(id) {
            continue;
        }
        let p = tasks::npc_line(g, content, id, "Thornwick", &[]).expect("someone");
        told += &format!("\n{id} is asked: {p:?}");
        asked += 1;
    }
    assert!(asked > 10, "{when}: only {asked} people asked");
    told
}

#[test]
fn nobody_in_thornwick_speaks_of_the_two_it_forgot() {
    let mut app = town();
    let title = app.ctx.content.quests["where_is_nilo"].title.clone();
    let phases: [(&str, &[&str]); 3] = [
        (
            "day 2, without Nilo",
            &[
                "set:wolves_done",
                "set:night_passed",
                "quest:start:where_is_nilo",
                "set:asked_home",
            ],
        ),
        (
            "day 2, with Mira",
            &["recruit:mira", "set:heard_cave", "set:grotto_known"],
        ),
        (
            "after the Keeper",
            &[
                "set:keeper_down",
                "set:nilo_met_after",
                "quest:done:where_is_nilo",
            ],
        ),
    ];
    for (when, actions) in phases {
        act(&mut app, actions);
        let told = talk_of_the_town(&mut app, when);
        for name in LOST.into_iter().chain([title.as_str()]) {
            let lines: Vec<&str> = told.lines().filter(|l| l.contains(name)).collect();
            assert!(lines.is_empty(), "{when}: {name} in {lines:#?}");
        }
    }
}
