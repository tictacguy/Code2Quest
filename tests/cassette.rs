//! The online version's saves: one JSON text, the cassette, that the page keeps in the
//! browser and that Export and Import move as a file. A cassette is never trusted.

use code2quest::app::demo::demo_game;
use code2quest::app::{App, BATTLE_FADE_OUT_FRAMES, Ctx, Mode, Settings};
use code2quest::game::GameState;
use code2quest::game::state::SAVE_VERSION;
use code2quest::lang::Lang;
use code2quest::persistence::cassette::{MAX_CASSETTE, Shelf};
use serde_json::{Value, json};

fn ctx() -> Ctx {
    Ctx::boot(None).expect("content loads")
}

fn same(a: &GameState, b: &GameState) -> bool {
    serde_json::to_value(a).unwrap() == serde_json::to_value(b).unwrap()
}

/// A cassette with one slot per `(key, game)`, where a game is any JSON.
fn cassette(slots: &[(&str, Value)]) -> String {
    let slots: serde_json::Map<String, Value> = slots
        .iter()
        .map(|(k, g)| {
            let entry = json!({ "saved_at": 1_766_100_000, "location": "Saltmere", "game": g });
            (k.to_string(), entry)
        })
        .collect();
    json!({ "c2q": 1, "settings": {}, "slots": slots }).to_string()
}

#[test]
fn saves_come_back_as_they_were() {
    let ctx = ctx();
    let mut g = demo_game(&ctx);
    g.gold = 1234;
    g.flags.insert("met_the_ferryman".into());
    let mut shelf = Shelf::default();
    assert!(!shelf.take_dirty());
    shelf.save(0, &g, "Saltmere");
    shelf.save(3, &g, "Saltmere");
    assert!(shelf.take_dirty());
    assert!(!shelf.take_dirty());

    let settings = Settings {
        text_speed: "fast".into(),
        language: "it".into(),
        ..Settings::default()
    };
    let text = shelf.write(&settings);
    let back = Shelf::read(&text, &ctx.content).unwrap();
    assert_eq!(back.skipped, 0);
    assert_eq!(back.shelf.list(), shelf.list());
    let loaded = back.shelf.load(3).unwrap();
    assert!(same(&loaded, &g));
    assert_eq!(
        (loaded.map.as_str(), loaded.x, loaded.y),
        (g.map.as_str(), g.x, g.y)
    );
    let over = back.settings.unwrap();
    assert_eq!(Settings::default().merged(&over), settings);

    // The list is made from the games, not taken from the file.
    let info = &back.shelf.list()[0];
    assert_eq!(info.hero, g.hero().name);
    assert_eq!(info.level, g.hero().level);
    assert_eq!(info.chapter, g.chapter);
}

#[test]
fn what_is_not_a_cassette_is_refused_whole() {
    let c = ctx().content;
    for text in [
        "",
        "not json",
        "[1, 2]",
        "{}",
        r#"{"c2q": 2, "slots": {}}"#,
        r#"{"c2q": "1", "slots": {}}"#,
        r#"{"slots": {}}"#,
    ] {
        assert!(Shelf::read(text, &c).is_err(), "{text:?} was read");
    }
    // An empty cassette is a cassette.
    let empty = Shelf::read(r#"{"c2q": 1}"#, &c).unwrap();
    assert!(empty.shelf.is_empty());
    assert!(empty.settings.is_none());
}

#[test]
fn a_cassette_longer_than_the_limit_is_not_read() {
    let ctx = ctx();
    assert_eq!(MAX_CASSETTE, 5 * 1024 * 1024);
    let mut shelf = Shelf::default();
    let g = demo_game(&ctx);
    for slot in 0..=5 {
        shelf.save(slot, &g, "Saltmere");
    }
    let six = shelf.write(&Settings::default());
    println!("a cassette with six slots: {} bytes", six.len());
    assert!(six.len() * 20 < MAX_CASSETTE);
    // The same text padded past the limit is refused before it is parsed.
    let long = format!("{six}{}", " ".repeat(MAX_CASSETTE + 1 - six.len()));
    assert_eq!(long.len(), MAX_CASSETTE + 1);
    assert!(Shelf::read(&long, &ctx.content).is_err());
    let just = &long[..MAX_CASSETTE];
    assert_eq!(Shelf::read(just, &ctx.content).unwrap().shelf.len(), 6);
}

#[test]
fn a_bad_slot_is_left_out_and_kept_as_it_was() {
    let ctx = ctx();
    let good = serde_json::to_value(demo_game(&ctx)).unwrap();
    let mut newer = good.clone();
    newer["version"] = json!(SAVE_VERSION + 1);
    let mut no_item = good.clone();
    no_item["inventory"] = json!({ "a_sword_from_nowhere": 1 });
    let mut no_class = good.clone();
    no_class["party"][0]["class"] = json!("astronaut");
    let mut stray = good.clone();
    stray["active"] = json!(["nobody"]);
    let text = cassette(&[
        ("0", good.clone()),
        ("1", json!({ "not": "a game" })),
        ("2", good.clone()),
        ("3", newer.clone()),
        ("4", no_item),
        ("5", no_class),
        ("6", good.clone()),
        ("x", good.clone()),
    ]);
    let back = Shelf::read(&text, &ctx.content).unwrap();
    let slots: Vec<i64> = back.shelf.list().iter().map(|s| s.slot).collect();
    assert_eq!(slots, [0, 2]);
    assert_eq!(back.skipped, 6);
    let stray = cassette(&[("1", stray)]);
    assert_eq!(Shelf::read(&stray, &ctx.content).unwrap().skipped, 1);

    // Written back, the slots that did not read stay as they were (a newer game opened in an
    // older page is not lost); the ones with no place are dropped.
    let mut shelf = back.shelf;
    let again: Value = serde_json::from_str(&shelf.write(&Settings::default())).unwrap();
    let keys: Vec<&String> = again["slots"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["0", "1", "2", "3", "4", "5"]);
    assert_eq!(again["slots"]["3"]["game"], newer);
    // Saving over one replaces it.
    shelf.save(3, &demo_game(&ctx), "Saltmere");
    let again: Value = serde_json::from_str(&shelf.write(&Settings::default())).unwrap();
    assert_eq!(again["slots"]["3"]["game"]["version"], json!(SAVE_VERSION));
}

#[test]
fn an_import_goes_over_the_same_slots_and_leaves_the_others() {
    let ctx = ctx();
    let mut g = demo_game(&ctx);
    let mut mine = Shelf::default();
    mine.save(1, &g, "Saltmere");
    mine.save(2, &g, "Saltmere");
    mine.take_dirty();
    g.gold = 77;
    let mut theirs = Shelf::default();
    theirs.save(2, &g, "Saltmere");
    theirs.save(4, &g, "Saltmere");
    let file = Shelf::read(&theirs.write(&Settings::default()), &ctx.content).unwrap();
    assert_eq!(mine.merge(file.shelf), 2);
    assert!(mine.take_dirty());
    let slots: Vec<i64> = mine.list().iter().map(|s| s.slot).collect();
    assert_eq!(slots, [1, 2, 4]);
    assert_eq!(mine.load(2).unwrap().gold, 77);
    assert_ne!(mine.load(1).unwrap().gold, 77);
}

#[test]
fn a_game_whose_map_is_gone_starts_at_the_start() {
    let ctx = ctx();
    let mut g = serde_json::to_value(demo_game(&ctx)).unwrap();
    g["map"] = json!("gone");
    g["last_inn"] = json!(["gone", 0, 0]);
    let back = Shelf::read(&cassette(&[("0", g)]), &ctx.content).unwrap();
    let mut app = App::new(ctx);
    app.begin(back.shelf.load(0).unwrap(), None);
    let s = app.session.as_ref().expect("playing");
    let start = &app.ctx.content.start;
    assert_eq!(
        (s.g.map.as_str(), s.g.x, s.g.y),
        (start.map.as_str(), start.pos.0, start.pos.1)
    );
}

#[test]
fn settings_are_taken_one_by_one() {
    let base = Settings::default();
    let over = |v: Value| v.as_object().unwrap().clone();
    let s = base.merged(&over(json!({
        "language": "it",
        "text_speed": 5,
        "battle_speed": "fast",
        "effects": "yes",
        "days_away": 7,
        "zoom": "huge",
    })));
    assert_eq!(s.language, "it");
    assert_eq!(s.text_speed, base.text_speed);
    assert_eq!(s.battle_speed, "fast");
    assert_eq!(s.effects, base.effects);
    assert_eq!(s.days_away, 7);
    // A value the game does not offer becomes the default.
    let s = base.merged(&over(
        json!({ "language": "xx", "text_speed": "warp", "days_away": 2 }),
    ));
    assert_eq!(s, base);

    // The language of the cassette is the game's at once.
    let mut app = App::new(ctx());
    app.ctx.set_system_lang(Lang::En);
    let s = app.ctx.settings.merged(&over(json!({ "language": "it" })));
    app.set_settings(s);
    assert_eq!(app.ctx.lang, Lang::It);
    let s = app.ctx.settings.merged(&over(json!({ "language": "xx" })));
    app.set_settings(s);
    assert_eq!(app.ctx.settings.language, "auto");
    assert_eq!(app.ctx.lang, Lang::En);
}

#[test]
fn an_import_is_told() {
    let mut app = App::new(ctx());
    for (n, skipped, text) in [
        (-2, 0, "That file is too big to be a save."),
        (
            -1,
            0,
            "That file is not a Code2Quest save. Nothing was changed.",
        ),
        (0, 0, "That file holds no saves. Nothing was changed."),
        (
            0,
            2,
            "No save in that file could be read. Nothing was changed.",
        ),
        (1, 0, "1 save imported."),
        (4, 0, "4 saves imported."),
        (
            2,
            1,
            "2 saves imported. 1 could not be read and was left out.",
        ),
        (
            1,
            3,
            "1 save imported. 3 could not be read and were left out.",
        ),
    ] {
        app.imported(n, skipped);
        assert_eq!(app.toast.as_ref().unwrap().0, text, "{n} {skipped}");
    }
}

#[test]
fn an_imported_file_keeps_no_slot_it_could_not_read() {
    let ctx = ctx();
    let good = serde_json::to_value(demo_game(&ctx)).unwrap();
    let mut empty_party = good.clone();
    empty_party["party"] = json!([]);
    let text = cassette(&[("0", empty_party), ("2", good.clone()), ("3", good)]);
    let file = Shelf::read(&text, &ctx.content).unwrap().for_import();
    assert_eq!(file.skipped, 1);
    let mut mine = Shelf::default();
    assert_eq!(mine.merge(file.shelf), 2);
    let written: Value = serde_json::from_str(&mine.write(&Settings::default())).unwrap();
    let keys: Vec<&String> = written["slots"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["2", "3"]);
}

/// The position saved in slot 0, if any.
fn slot0(app: &App) -> Option<(i32, i32)> {
    let g = app.ctx.store.as_ref()?.load(0).ok()??;
    Some((g.x, g.y))
}

#[test]
fn leaving_the_page_saves_only_where_the_menu_could() {
    use code2quest::input::Act;
    let mut ctx = ctx();
    ctx.store = Some(code2quest::persistence::Store::memory().unwrap());
    let g = demo_game(&ctx);
    let mut app = App::new(ctx);
    // No game yet: nothing to save.
    app.save_on_leave();
    assert_eq!(slot0(&app), None);
    app.begin(g, None);
    // The map is queued; it opens once the screen that started the game is done.
    assert!(!app.can_save());
    let pending = std::mem::take(&mut app.queue);
    app.stack.extend(pending);
    let moved = |app: &mut App, x: i32| {
        let s = app.session.as_mut().unwrap();
        s.g.x = x;
        (s.g.x, s.g.y)
    };

    // On the map, and with the menu open, slot 0 takes the position of the moment.
    let at = moved(&mut app, 3);
    assert!(app.can_save());
    app.save_on_leave();
    assert_eq!(slot0(&app), Some(at));
    app.press(Act::Menu);
    assert!(matches!(app.stack.last(), Some(Mode::Menu(_))));
    let at = moved(&mut app, 4);
    app.save_on_leave();
    assert_eq!(slot0(&app), Some(at));
    app.press(Act::Cancel);
    assert!(matches!(app.stack.last(), Some(Mode::Explore)));

    // In a dialogue or a battle, slot 0 stays as it was.
    let saved = slot0(&app);
    app.show_lines(vec!["A word before you go.".into()]);
    moved(&mut app, 5);
    assert!(!app.can_save());
    app.save_on_leave();
    let pending = std::mem::take(&mut app.queue);
    app.stack.extend(pending);
    assert!(matches!(app.stack.last(), Some(Mode::Talk(_))));
    app.save_on_leave();
    assert_eq!(slot0(&app), saved);
    app.stack.truncate(1);
    app.start_battle(vec!["gnawer".into()], None, None);
    for _ in 0..BATTLE_FADE_OUT_FRAMES {
        app.tick();
    }
    assert!(matches!(app.stack.last(), Some(Mode::Battle(_))));
    app.save_on_leave();
    assert_eq!(slot0(&app), saved);
    // The player's own slots are never touched.
    let slots: Vec<i64> = app
        .ctx
        .store
        .as_ref()
        .unwrap()
        .list()
        .unwrap()
        .iter()
        .map(|s| s.slot)
        .collect();
    assert_eq!(slots, [0]);
}
