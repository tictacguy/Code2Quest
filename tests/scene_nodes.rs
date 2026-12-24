//! What a scene's node can ask of the way it plays: `quiet` actions that show no messages
//! of their own.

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

/// The demo village with the test's scenes, a game on.
fn app() -> App {
    let (art, c) = load(&[]);
    let content = c.unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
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
    assert_eq!(knew(&app), (false, false), "the demo party knows neither yet");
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
