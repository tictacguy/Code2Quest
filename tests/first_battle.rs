//! The start's `first_battle` and `first_defeat` scenes, and its `spoils_gold` condition.
//! Before the very first battle the game decides on (a random encounter, a story's
//! `battle:`) the first battle's scene plays once, and the same battle starts when it closes.
//! After the first defeat the party wakes and then sees the first defeat's scene, once. A
//! defeat while the clock stands still adds no hours.

use code2quest::app::{
    App, Card, CardKind, Ctx, FIRST_BATTLE_SEEN, FIRST_DEFEAT_DUE, FIRST_DEFEAT_SEEN, Mode,
};
use code2quest::app::{Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::{GameState, Request};
use code2quest::input::{Act, Keymap};
use code2quest::persistence::Store;
use code2quest::render::Art;

const SCENES: &str = r#"
[[scene]]
id = "test_first_battle"
start = "a"

[scene.nodes.a]
say = [["Never fought before."]]

[[scene]]
id = "test_first_defeat"
start = "a"

[scene.nodes.a]
say = [["What happened?"]]
"#;

const START: &str = r#"
first_battle = "test_first_battle"
first_defeat = "test_first_defeat"
"#;

fn assets(start: &str, scenes: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/start.toml" {
                // In place of the start's own lines with the same keys.
                let key = |l: &str| l.split_once('=').map(|(k, _)| k.trim().to_string());
                let given: Vec<String> = start.lines().filter_map(key).collect();
                let kept: Vec<&str> = t
                    .lines()
                    .filter(|l| key(l).is_none_or(|k| !given.contains(&k)))
                    .collect();
                format!("{}\n{start}", kept.join("\n"))
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([(
            "data/scenes/test_first.toml".to_string(),
            scenes.to_string(),
        )])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(start: &str) -> Result<Content, Vec<String>> {
    load_scenes(start, SCENES)
}

fn load_scenes(start: &str, scenes: &str) -> Result<Content, Vec<String>> {
    let a = assets(start, scenes);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

/// The demo village with the test scenes, effects off, the first battle not seen yet.
fn village() -> App {
    let a = assets(START, SCENES);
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
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    let g = &mut app.session.as_mut().unwrap().g;
    assert!(g.flags.remove(FIRST_BATTLE_SEEN), "a demo game has seen it");
    for _ in 0..5 {
        app.tick();
    }
    app
}

fn top(app: &App) -> &'static str {
    match app.stack.last() {
        Some(Mode::Talk(_)) => "talk",
        Some(Mode::Battle(_)) => "battle",
        Some(Mode::Card(_)) => "card",
        Some(Mode::Explore) => "explore",
        _ => "other",
    }
}

fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

/// Confirm through whatever talk is on top until something else is.
fn read_on(app: &mut App) {
    for _ in 0..200 {
        app.tick();
        if top(app) != "talk" {
            return;
        }
        app.press(Act::Confirm);
    }
    panic!("the talk never closed");
}

fn talks(app: &App) -> usize {
    app.stack
        .iter()
        .filter(|m| matches!(m, Mode::Talk(_)))
        .count()
}

#[test]
fn a_story_battle_waits_for_the_first_battle_scene_once() {
    let mut app = village();
    let battle = Request::Battle {
        enemies: vec!["bramblehog".into(), "bramblehog".into()],
        win_flag: Some("zz_won".into()),
        backdrop: None,
    };
    assert!(app.run_requests(vec![battle.clone()]), "the caller waits");
    app.tick();
    assert_eq!(top(&app), "talk", "the scene first");
    assert!(flag(&app, FIRST_BATTLE_SEEN));
    read_on(&mut app);
    let Some(Mode::Battle(b)) = app.stack.last() else {
        panic!("then the battle");
    };
    assert_eq!(
        b.foes(),
        (vec!["bramblehog", "bramblehog"], Some("zz_won")),
        "the same enemies and the same flag for the win"
    );

    // Never again.
    app.stack.pop();
    app.run_requests(vec![battle]);
    app.tick();
    assert_eq!(top(&app), "battle", "straight into the second battle");
}

#[test]
fn start_battle_itself_never_stops_for_the_scene() {
    let mut app = village();
    app.start_battle(vec!["bramblehog".into()], None, None);
    app.tick();
    assert_eq!(top(&app), "battle");
    assert!(!flag(&app, FIRST_BATTLE_SEEN), "the scene is still to come");
}

/// The party falls: the defeat card, read on.
fn fall(app: &mut App) {
    app.queue.push(Mode::Card(Card::new(
        CardKind::Defeat,
        "Fallen",
        Vec::new(),
    )));
    for _ in 0..12 {
        app.tick();
    }
    assert_eq!(top(app), "card");
    app.press(Act::Confirm);
    app.tick();
}

#[test]
fn the_first_defeat_scene_plays_once_after_waking() {
    let mut app = village();
    fall(&mut app);
    assert!(flag(&app, FIRST_DEFEAT_SEEN));
    assert_eq!(top(&app), "talk", "the words on waking");
    assert_eq!(talks(&app), 2, "and the first defeat's scene under them");
    let first = demo::said(&app);
    assert!(
        first.contains("You wake up where you last rested."),
        "{first}"
    );
    // On to the last of the two: it is the scene, and nothing follows it.
    for _ in 0..200 {
        if talks(&app) == 1 {
            break;
        }
        app.tick();
        app.press(Act::Confirm);
    }
    assert_eq!(talks(&app), 1);
    assert_eq!(demo::said(&app), "What happened?");
    read_on(&mut app);
    assert_eq!(top(&app), "explore");

    fall(&mut app);
    assert_eq!(talks(&app), 1, "only the words on waking the second time");
}

#[test]
fn a_game_left_before_the_first_defeat_scene_ends_plays_it_when_loaded() {
    let dir = std::env::temp_dir().join(format!("c2q-first-defeat-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = village();
    app.ctx.store = Some(Store::open(&dir).unwrap());
    let slot = |app: &App| app.ctx.store.as_ref().unwrap().load(0).unwrap().unwrap();
    let load = |app: &mut App, g: GameState| {
        app.begin(g, None);
        let opened = std::mem::take(&mut app.queue);
        app.stack.extend(opened);
        app.tick();
    };
    let page = |app: &App| match app.stack.last() {
        Some(Mode::Talk(t)) => t.page(),
        _ => String::new(),
    };

    // Closed during the words on waking: as the defeat saved it, then as closing does.
    fall(&mut app);
    assert_ne!(page(&app), "What happened?", "still the words on waking");
    let first = slot(&app);
    app.autosave(true);
    let closed = slot(&app);
    for g in [first, closed] {
        assert!(g.flags.contains(FIRST_DEFEAT_DUE));
        load(&mut app, g);
        assert_eq!(page(&app), "What happened?");
        assert!(!flag(&app, FIRST_DEFEAT_DUE));
    }

    // Closed again during the scene itself, it is still to come.
    app.autosave(true);
    let g = slot(&app);
    load(&mut app, g);
    assert_eq!(page(&app), "What happened?");

    // Read to the end it is over for good.
    read_on(&mut app);
    app.autosave(true);
    let g = slot(&app);
    assert!(g.flags.contains(FIRST_DEFEAT_SEEN) && !g.flags.contains(FIRST_DEFEAT_DUE));
    load(&mut app, g);
    assert_eq!(top(&app), "explore");
    fall(&mut app);
    assert_eq!(talks(&app), 1, "only the words on waking");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_first_battle_scene_may_not_go_on_to_another() {
    let with = |node: &str| {
        let scenes = SCENES.replacen("say = [[\"Never fought before.\"]]", node, 1);
        load_scenes(START, &scenes).err().unwrap_or_default()
    };
    let wrong = "start: first_battle: scene test_first_battle: node a: \
                 scene:test_first_defeat would lose the battle";
    assert_eq!(
        with("say = [[\"A.\"]]\ndo = [\"scene:test_first_defeat\"]"),
        [wrong]
    );
    assert_eq!(
        with("say = [[\"A.\"]]\nchoices = [{ text = \"Go\", do = [\"scene:test_first_defeat\"] }]"),
        [wrong]
    );
}

#[test]
fn a_defeat_adds_no_hours_while_the_clock_stands_still() {
    let mut app = village();
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    assert_eq!(content.start.clock, "!flag:clock_still");
    let t0 = g.time.0;
    g.flags.insert("clock_still".into());
    g.wake_after_defeat(&content);
    assert_eq!(g.time.0, t0, "the night of the defeat does not pass");
    g.flags.remove("clock_still");
    g.wake_after_defeat(&content);
    assert_eq!(g.time.0, t0 + 8 * 60, "with the clock running it does");
}

#[test]
fn the_start_scenes_and_the_gold_condition_are_checked() {
    assert!(load(START).is_ok());
    let errors = load("first_battle = \"nowhere\"\nfirst_defeat = \"gone\"\n").unwrap_err();
    assert_eq!(
        errors,
        [
            "start: first_battle: unknown scene nowhere",
            "start: first_defeat: unknown scene gone",
        ]
    );
    let errors = load("spoils_gold = \"pouch\"\n").unwrap_err();
    assert!(
        errors.iter().any(|e| e.starts_with("start: spoils_gold: ")),
        "{errors:?}"
    );
    assert!(load("spoils_gold = \"flag:zz_pouch\"\n").is_ok());
}

/// The first battle's scene opens over the one before a story battle and keeps the save
/// that one made.
#[test]
fn the_first_battle_scene_keeps_the_save_of_the_scene_under_it() {
    let mut app = village();
    let s = app.session.as_mut().unwrap();
    let mut was = s.g.clone();
    was.steps = 12_345;
    s.scene_save = Some(was);
    app.run_requests(vec![Request::Battle {
        enemies: vec!["bramblehog".into()],
        win_flag: None,
        backdrop: None,
    }]);
    app.tick();
    assert_eq!(top(&app), "talk");
    read_on(&mut app);
    let save = app.session.as_ref().unwrap().scene_save.as_ref();
    assert_eq!(save.map(|g| g.steps), Some(12_345));
}
