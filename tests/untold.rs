//! `untold` on a companion or a quest: what the party knows and nobody else does. Whoever is
//! there when that companion joins or that quest ends keeps no memory of it, no rumour goes
//! round, nobody shows a feeling about it, and the model never hears of it. Without the
//! field people remember and talk as ever.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::time::MINUTES_PER_DAY;
use code2quest::input::Keymap;
use code2quest::render::Art;

const FRIEND: &str = "Zuzzurla";
const TASK: &str = "The Lost Zufolo";
const GIVER: &str = "rook";

/// The demo village with a companion and a quest of its own; `untold` goes on both.
fn village(untold: &str) -> App {
    let friend = format!(
        r#"
[[companion]]
id = "zz_friend"
name = "{FRIEND}"
class = "thief"
sprite = "ilka"
level = 1
stats = {{ str = 5, dex = 5, con = 5, int = 5, wis = 5, luk = 5 }}
gear = []
bio = "A friend for the test."
likes = ["quest"]
{untold}
"#
    );
    let task = format!(
        r#"
[[quest]]
id = "zz_task"
title = "{TASK}"
kind = "side"
giver = "{GIVER}"
description = "A quest for the test."
objectives = [{{ id = "a", text = "Find it", done = "flag:zz_found" }}]
{untold}
"#
    );
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/companions.toml" {
                format!("{t}\n{friend}")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([("data/quests/zz_task.toml".to_string(), task)])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    let present = &app.session.as_ref().unwrap().field.npcs;
    assert!(!present.is_empty(), "somebody is there to see it");
    app.tick();
    app
}

fn act(app: &mut App, action: &str) {
    let s = app.session.as_mut().unwrap();
    s.g.apply_all(&[action.to_string()], &app.ctx.content);
    app.tick();
}

/// Everybody's memories that name the companion or the quest, by source.
fn memories(app: &App) -> Vec<(String, String)> {
    let world = &app.session.as_ref().unwrap().g.world;
    world
        .npcs
        .values()
        .flat_map(|n| &n.memories)
        .filter(|m| m.text.contains(FRIEND) || m.text.contains(TASK))
        .map(|m| (m.source.clone(), m.text.clone()))
        .collect()
}

/// The companion joins, the quest is taken and finished, and a week goes by. Returns what
/// the log of feelings and the notice said on the way.
fn story(app: &mut App) -> String {
    app.toast = None;
    app.session.as_mut().unwrap().log.clear();
    act(app, "recruit:zz_friend");
    act(app, "quest:start:zz_task");
    act(app, "quest:done:zz_task");
    let mut told = app.toast.take().map(|t| t.0).unwrap_or_default();
    for _ in 0..7 {
        app.session
            .as_mut()
            .unwrap()
            .g
            .time
            .advance(MINUTES_PER_DAY);
        app.tick();
    }
    for l in &app.session.as_ref().unwrap().log {
        told += "\n";
        told += l;
    }
    told
}

fn giver(app: &App) -> String {
    app.ctx.content.npcs[GIVER].name.clone()
}

/// What the model would be told when `GIVER` makes small talk.
fn small_talk(app: &App) -> String {
    let g = &app.session.as_ref().unwrap().g;
    let p = code2quest::ai::tasks::npc_line(g, &app.ctx.content, GIVER, "Thornwick", &[]);
    format!("{:?}", p.expect("the giver is someone"))
}

#[test]
fn nobody_remembers_or_passes_on_what_is_untold() {
    let mut app = village("untold = true");
    let told = story(&mut app);
    assert_eq!(memories(&app), [], "nor a rumour in a week");
    let chronicle = &app.session.as_ref().unwrap().g.world.chronicle;
    assert!(
        !chronicle
            .iter()
            .any(|c| c.text.contains(FRIEND) || c.text.contains(TASK)),
        "{chronicle:?}"
    );
    assert!(!told.contains(&format!("{} is ", giver(&app))), "{told}");
    assert!(!told.contains(&format!("{FRIEND} looks pleased")), "{told}");
}

#[test]
fn without_the_field_people_remember_and_talk_as_ever() {
    let mut app = village("");
    let told = story(&mut app);
    let m = memories(&app);
    for (source, name) in [("witnessed", FRIEND), ("witnessed", TASK), ("rumor", "")] {
        assert!(
            m.iter().any(|(s, t)| s == source && t.contains(name)),
            "{source} {name}: {m:?}"
        );
    }
    assert!(told.contains(&format!("{} is ", giver(&app))), "{told}");
    assert!(told.contains(&format!("{FRIEND} looks pleased")), "{told}");
}

#[test]
fn the_model_never_hears_of_an_untold_quest_under_way() {
    for (untold, heard) in [("untold = true", false), ("", true)] {
        let mut app = village(untold);
        app.session.as_mut().unwrap().g.time.advance(60);
        act(&mut app, "quest:start:zz_task");
        assert_eq!(small_talk(&app).contains(TASK), heard, "{untold:?}");
    }
}
