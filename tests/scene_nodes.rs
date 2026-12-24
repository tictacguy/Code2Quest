//! What a scene's node can ask of the way it plays: `quiet` actions that show no messages
//! of their own, a frame held with no words (`hold_ms`), and a `fade` to black with its
//! actions in the dark.

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

/// The grandmother's three runes, once quietly and once aloud.
const SCENES: &str = r##"
[[scene]]
id = "zz_runes"
start = "a"

[scene.nodes.a]
say = [["You learned three runes."]]
do = ["rune:fortis", "codex:warden"]
quiet = true
go = "b"

[scene.nodes.b]
say = [["Off to bed."]]

[[scene]]
id = "zz_hold"
start = "a"

[scene.nodes.a]
frame = "st1_beach"
hold_ms = 2000
go = "b"

[scene.nodes.b]
frame = "st1_beach"
speaker = "hero"
say = [["Dad?"]]

[[scene]]
id = "zz_hold_after"
start = "a"

[scene.nodes.a]
frame = "st1_birth"
say = [["Before."]]
go = "b"

[scene.nodes.b]
frame = "st1_beach"
hold_ms = 2000
go = "c"

[scene.nodes.c]
frame = "st1_beach"
say = [["After."]]

[[scene]]
id = "zz_fade"
start = "a"

[scene.nodes.a]
say = [["Off to bed, now."]]
do = ["set:zz_bed"]
fade = true
go = "b"

[scene.nodes.b]
say = [["The room is empty."]]

[[scene]]
id = "zz_loud"
start = "a"

[scene.nodes.a]
say = [["A gift."]]
do = ["give:herb"]
"##;

fn assets(extra: &[(&str, String)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.push(("data/scenes/zz_nodes.toml".into(), SCENES.into()));
    for (p, t) in extra {
        files.retain(|(q, _)| q != p);
        files.push(((*p).into(), t.clone()));
    }
    Assets::from_files(files)
}

fn load(extra: &[(&str, String)]) -> (Art, Result<Content, Vec<String>>) {
    let a = assets(extra);
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art);
    (art, c)
}

fn errors(extra: &[(&str, String)]) -> String {
    load(extra).1.err().unwrap_or_default().join("\n")
}

fn scenes_with(from: &str, to: &str) -> (&'static str, String) {
    assert!(SCENES.contains(from), "{from:?} is in the scenes");
    ("data/scenes/zz_nodes.toml", SCENES.replacen(from, to, 1))
}

/// The demo village with the test's scenes, a game on, effects off.
fn app() -> App {
    app_with(false)
}

fn app_with(effects: bool) -> App {
    let (art, c) = load(&[]);
    let content = c.unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    demo::village(Ctx::new(art, content, settings, keys))
}

/// Every page the scene shows, Enter by Enter, until it closes.
fn scene(app: &mut App, id: &str) -> Vec<String> {
    let t = Talk::scene(app, id);
    app.stack.push(Mode::Talk(Box::new(t)));
    let mut said = Vec::new();
    for _ in 0..50 {
        match app.stack.last() {
            Some(Mode::Talk(t)) => {
                let page = t.page();
                if !page.is_empty() {
                    said.push(page);
                }
            }
            _ => return said,
        }
        for _ in 0..120 {
            app.tick();
        }
        app.press(Act::Confirm);
    }
    panic!("the scene never closed: {said:?}");
}

#[test]
fn a_quiet_node_runs_its_actions_and_shows_none_of_their_messages() {
    let mut app = app();
    let knew = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        (g.runes.contains("fortis"), g.lore.contains("warden"))
    };
    assert_eq!(
        knew(&app),
        (false, false),
        "the demo party knows neither yet"
    );
    assert_eq!(
        scene(&mut app, "zz_runes"),
        ["You learned three runes.", "Off to bed."]
    );
    assert_eq!(knew(&app), (true, true), "the actions ran");
    // The log still has them.
    let log = &app.session.as_ref().unwrap().log;
    assert!(log.iter().any(|m| m.contains("Codex")), "{log:?}");

    // Without quiet, the message comes after the line, as before.
    let said = scene(&mut app, "zz_loud");
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0], "A gift.");
}

#[test]
fn check_refuses_a_quiet_node_with_nothing_to_keep_quiet() {
    assert_eq!(errors(&[]), "", "the test's own data is right");
    let got = errors(&[scenes_with(
        "say = [[\"Off to bed.\"]]",
        "say = [[\"Off to bed.\"]]\nquiet = true",
    )]);
    assert!(
        got.contains("scene zz_runes: node b: quiet, with no actions to keep quiet"),
        "{got}"
    );
}

fn open(app: &mut App, id: &str) {
    let t = Talk::scene(app, id);
    app.stack.push(Mode::Talk(Box::new(t)));
}

fn talk(app: &App) -> Option<&Talk> {
    match app.stack.last() {
        Some(Mode::Talk(t)) => Some(t),
        _ => None,
    }
}

fn page(app: &App) -> String {
    talk(app).map(Talk::page).unwrap_or_default()
}

/// Frames until the scene shows words, Enter pressed on every one of them.
fn frames_to_words(app: &mut App) -> u32 {
    for n in 0..400 {
        if !page(app).is_empty() {
            return n;
        }
        app.press(Act::Confirm);
        app.tick();
    }
    panic!("no words came");
}

#[test]
fn a_held_frame_waits_its_time_whatever_is_pressed() {
    let mut app = app();
    open(&mut app, "zz_hold");
    assert_eq!(page(&app), "", "the frame alone, no words");
    assert_eq!(talk(&app).unwrap().frame(), Some("st1_beach"));
    // Two seconds, 60 frames, with Enter pressed on each.
    let n = frames_to_words(&mut app);
    assert!((59..=61).contains(&n), "{n} frames");
    // None of those presses counts for the line: it is still being written.
    assert_eq!(page(&app), "Dad?");
    app.press(Act::Confirm);
    assert!(
        talk(&app).is_some(),
        "the first Enter only shows the line whole"
    );
}

#[test]
fn a_held_frame_counts_from_when_it_is_all_there() {
    // With effects on, the frame dissolves in from the one before for 10 frames first.
    for (effects, from) in [(false, 59), (true, 69)] {
        let mut app = app_with(effects);
        open(&mut app, "zz_hold_after");
        for _ in 0..120 {
            app.tick();
        }
        assert_eq!(page(&app), "Before.");
        app.press(Act::Confirm);
        assert_eq!(page(&app), "");
        let n = frames_to_words(&mut app);
        assert!(
            (from..=from + 2).contains(&n),
            "effects {effects}: {n} frames"
        );
    }
}

#[test]
fn a_fade_closes_the_box_and_runs_the_actions_in_the_dark() {
    let mut app = app_with(true);
    open(&mut app, "zz_fade");
    for _ in 0..120 {
        app.tick();
    }
    assert_eq!(page(&app), "Off to bed, now.");
    let bed = |app: &App| app.session.as_ref().unwrap().g.flags.contains("zz_bed");
    app.press(Act::Confirm);
    // The box is gone at once; the flag waits for the dark.
    assert_eq!(page(&app), "");
    let dark = |app: &App| talk(app).and_then(|t| t.darkness(app));
    assert!(dark(&app).is_some_and(|d| d < 0.1), "{:?}", dark(&app));
    assert!(!bed(&app), "still light: the actions wait");
    let mut to_dark = 0;
    while !bed(&app) {
        assert!(to_dark < 40, "the actions never ran");
        app.press(Act::Confirm);
        app.tick();
        to_dark += 1;
    }
    assert!((15..=16).contains(&to_dark), "{to_dark} frames to black");
    assert_eq!(page(&app), "", "no words in the dark");
    // Then out of black, Enter doing nothing, and the next node.
    let n = frames_to_words(&mut app);
    assert!((17..=19).contains(&n), "{n} frames out of black");
    assert_eq!(page(&app), "The room is empty.");
    assert_eq!(dark(&app), None);
}

#[test]
fn a_fade_is_a_plain_cut_with_effects_off() {
    let mut app = app();
    open(&mut app, "zz_fade");
    for _ in 0..120 {
        app.tick();
    }
    app.press(Act::Confirm);
    assert_eq!(page(&app), "The room is empty.");
    assert!(app.session.as_ref().unwrap().g.flags.contains("zz_bed"));
}

#[test]
fn the_dark_of_a_fade_covers_the_whole_screen() {
    let mut app = app_with(true);
    open(&mut app, "zz_fade");
    for _ in 0..120 {
        app.tick();
    }
    app.press(Act::Confirm);
    // As the actions run in the dark: every cell and every picture black, the panel beside
    // the map too.
    while !app.session.as_ref().unwrap().g.flags.contains("zz_bed") {
        app.tick();
    }
    let _ = app.surface.take_layers();
    let buf = demo::render(&app, 120, 40);
    let black = |c: ratatui::style::Color| {
        !matches!(c, ratatui::style::Color::Rgb(..)) || c == ratatui::style::Color::Rgb(0, 0, 0)
    };
    let lit = buf
        .content()
        .iter()
        .filter(|c| !black(c.fg) || !black(c.bg))
        .count();
    assert_eq!(lit, 0, "{lit} cells still lit");
    for l in app.surface.take_layers() {
        let c = &l.canvas;
        let lit = (0..c.height)
            .flat_map(|y| (0..c.width).map(move |x| (x, y)))
            .filter(|&(x, y)| c.get(x, y) != code2quest::render::Rgb(0, 0, 0))
            .count();
        assert_eq!(lit, 0, "a picture at {:?} still lit", l.area);
    }
}

#[test]
fn check_holds_a_frame_with_no_words_only() {
    for (from, to) in [
        ("frame = \"st1_beach\"\nhold_ms = 2000", "hold_ms = 2000"),
        ("hold_ms = 2000", "hold_ms = 0"),
        ("hold_ms = 2000", "hold_ms = 10001"),
        (
            "hold_ms = 2000\ngo = \"b\"",
            "hold_ms = 2000\nsay = [[\"Too soon.\"]]\ngo = \"b\"",
        ),
    ] {
        let got = errors(&[scenes_with(from, to)]);
        assert!(
            got.contains("scene zz_hold: node a: hold_ms holds a frame with no words"),
            "{to}: {got}"
        );
    }
}
