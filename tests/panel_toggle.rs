//! The panel beside the map comes and goes with a key of its own (V unless the player
//! changes it): hidden, the map takes the whole screen, on wide screens and narrow ones,
//! and the choice is kept for the next game like any setting.

use code2quest::app::{App, Ctx, Mode, Settings, demo, view};
use code2quest::input::{Act, Keymap};
use ratatui::layout::Rect;
use std::collections::BTreeMap;

fn keymap() -> Keymap {
    Keymap::parse(Keymap::default_text()).unwrap()
}

/// The village with the demo party, the panel shown as in a new game.
fn village() -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content"));
    let mut s = app.ctx.settings.clone();
    s.panel = true;
    app.set_settings(s);
    app
}

/// Where the map is painted on a screen of `w` x `h` cells: the widest picture drawn.
fn map_area(app: &App, w: u16, h: u16) -> Rect {
    // Only this frame's pictures.
    app.surface.take_layers();
    demo::render(app, w, h);
    app.surface
        .take_layers()
        .into_iter()
        .map(|l| l.area)
        .max_by_key(|a| u32::from(a.width) * u32::from(a.height))
        .expect("the map is drawn")
}

#[test]
fn the_panel_has_its_own_free_key_that_can_be_changed() {
    assert_eq!(Act::parse("panel"), Some(Act::Panel));
    assert_eq!(Act::Panel.name(), "panel");
    let k = keymap();
    assert_eq!(k.keys(Act::Panel), ["v"]);
    // No other action has V.
    assert_eq!(k.owner("v"), Some(Act::Panel));
    for a in Act::all().filter(|&a| a != Act::Panel) {
        assert!(!k.keys(a).iter().any(|key| key == "v"), "{a:?} has V too");
    }
    // Changed by the player, as the Controls page saves it.
    let own = BTreeMap::from([("panel".to_string(), vec!["l".to_string()])]);
    let changed = k.with(&own);
    assert_eq!(changed.keys(Act::Panel), ["l"]);
    assert_eq!(changed.owner("v"), None);
    assert_eq!(changed.owner("l"), Some(Act::Panel));
}

#[test]
fn the_choice_and_the_changed_key_are_kept_for_the_next_game() {
    let dir = std::env::temp_dir().join(format!("c2q-panel-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // A new game shows the panel.
    assert!(Settings::load(None).panel);
    let s = Settings {
        panel: false,
        keys: BTreeMap::from([("panel".to_string(), vec!["l".to_string()])]),
        ..Settings::load(None)
    };
    s.save(Some(&dir));
    let back = Settings::load(Some(&dir));
    assert!(!back.panel);
    assert_eq!(back.keys["panel"], ["l"]);
    // Settings written before the panel could hide keep it shown.
    std::fs::write(dir.join("settings.toml"), "text_speed = \"fast\"\n").unwrap();
    let old = Settings::load(Some(&dir));
    assert!(old.panel);
    assert_eq!(old.text_speed, "fast");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn hidden_the_map_takes_the_whole_screen() {
    // Wide: the panel is 32 columns on the right.
    let wide = Rect::new(0, 0, 160, 45);
    let (map, side) = view::layout(wide, true);
    assert_eq!((map.width, map.height), (128, 45));
    assert_eq!(side, Some(Rect::new(128, 0, 32, 45)));
    assert_eq!(view::layout(wide, false), (wide, None));
    // 100x30 still has the panel.
    let terminal = Rect::new(0, 0, 100, 30);
    assert_eq!(view::layout(terminal, true).0.width, 68);
    assert_eq!(view::layout(terminal, false), (terminal, None));
    // Narrow (a phone): the status line under the map goes too.
    let narrow = Rect::new(0, 0, 60, 34);
    assert_eq!(view::layout(narrow, true), (Rect::new(0, 0, 60, 32), None));
    assert_eq!(view::layout(narrow, false), (narrow, None));
}

#[test]
fn the_key_on_the_map_hides_and_shows_the_panel() {
    let mut app = village();
    assert_eq!(map_area(&app, 160, 45).width, 128);
    let text = demo::text(&demo::render(&app, 160, 45));
    app.press(Act::Panel);
    assert!(!app.ctx.settings.panel);
    assert_eq!(map_area(&app, 160, 45), Rect::new(0, 0, 160, 45));
    let hidden = demo::text(&demo::render(&app, 160, 45));
    assert_ne!(text, hidden, "the panel's words are gone");
    // On a narrow screen nothing is left under the map either.
    assert_eq!(map_area(&app, 60, 34), Rect::new(0, 0, 60, 34));
    app.press(Act::Panel);
    assert!(app.ctx.settings.panel);
    assert_eq!(map_area(&app, 160, 45).width, 128);
    assert_eq!(map_area(&app, 60, 34).height, 32);
}

#[test]
fn hidden_the_menu_pages_still_open_with_their_keys() {
    let mut app = village();
    app.press(Act::Panel);
    for act in [Act::Menu, Act::Map, Act::Journal] {
        app.press(act);
        assert!(
            matches!(app.stack.last(), Some(Mode::Menu(_))),
            "{act:?} opens the menu"
        );
        app.stack.pop();
    }
    app.press(Act::Help);
    assert!(
        matches!(app.stack.last(), Some(Mode::Card(_))),
        "Help shows the keys"
    );
}
