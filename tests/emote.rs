//! The "!" hop: as a node with `emote = "!"` opens, whoever speaks it hops with a "!" above
//! their head for half a second, while the words start at once.

use code2quest::app::talk::{EMOTE_FRAMES, Emote, Talk};
use code2quest::app::{App, Ctx, Mode, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::Art;
use ratatui::layout::Rect;

const FIELD: &str = r##"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..........
..........
..........
'''

[[npcs]]
npc = "test_jumper"
at = [4, 1]

[legend]
"." = "grass"
"##;

const NPCS: &str = r##"
[[npc]]
id = "test_jumper"
name = "Jumper"
sprite = "child_b"
species = "Human"
age = 9
occupation = "Test"
talk = [{ when = ["flag:jumped"], node = "calm" }, { node = "surprise" }]

[npc.nodes.surprise]
emote = "!"
say = [["You! It's you!"]]
do = ["set:jumped"]

[npc.nodes.calm]
say = [["Hello again."]]
"##;

const SCENES: &str = r##"
[[scene]]
id = "test_shout"
start = "a"

[scene.nodes.a]
speaker = "test_jumper"
emote = "!"
say = [["Look out!"]]

[[scene]]
id = "test_far"
start = "a"

[scene.nodes.a]
speaker = "hal"
emote = "!"
say = [["Not here."]]
"##;

/// A test bubble, so the drawing can be seen without the real one.
const BUBBLE: &str = "sprite emote_bang\nsize 8 8\nframe base\n.KKKKKK.\nKLLKKLLK\nKLLKKLLK\nKLLKKLLK\nKLLLLLLK\nKLLKKLLK\n.KKKKKK.\n...KK...\n";

fn assets(scenes: &str, bubble: bool) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([
            ("data/maps/yard.toml".to_string(), FIELD.to_string()),
            ("data/npcs/test_emote.toml".to_string(), NPCS.to_string()),
            (
                "data/scenes/test_emote.toml".to_string(),
                scenes.to_string(),
            ),
        ])
        .chain(bubble.then(|| {
            (
                "assets/sprites/ui/test_emotes.sprite".to_string(),
                BUBBLE.to_string(),
            )
        }))
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(scenes: &str) -> Result<Content, Vec<String>> {
    let a = assets(scenes, false);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn app(bubble: bool) -> App {
    let a = assets(SCENES, bubble);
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
    app.warp("yard", 3, 1);
    for _ in 0..60 {
        app.tick();
    }
    app
}

fn emote(app: &App) -> Option<Emote> {
    app.session.as_ref().unwrap().emote.clone()
}

#[test]
fn the_npc_talked_to_hops_as_the_node_opens_and_the_words_start_at_once() {
    let mut app = app(false);
    let frame = app.frame;
    let t = Talk::npc(&mut app, "test_jumper").expect("talks");
    assert_eq!(
        emote(&app),
        Some(Emote {
            npc: "test_jumper".into(),
            since: frame
        })
    );
    assert!(
        t.page().contains("You!"),
        "the words start at once: {}",
        t.page()
    );

    // Up and down in the first frames, then the "!" alone, then over.
    let e = emote(&app).unwrap();
    assert_eq!(e.at(frame), Some(0));
    assert!(e.at(frame + 4).unwrap() > 0, "in the air");
    assert_eq!(
        e.at(frame + 10),
        Some(0),
        "back on the ground, the \"!\" still up"
    );
    assert_eq!(e.at(frame + EMOTE_FRAMES), None, "over after half a second");

    // The node without an emote: no hop.
    let s = app.session.as_mut().unwrap();
    s.emote = None;
    s.g.flags.insert("jumped".into());
    Talk::npc(&mut app, "test_jumper").expect("talks again");
    assert_eq!(emote(&app), None, "the calm node does not hop");
}

#[test]
fn in_a_scene_the_speaker_hops_if_they_are_on_the_map() {
    let mut a = app(false);
    Talk::scene(&mut a, "test_shout");
    assert_eq!(emote(&a).map(|e| e.npc), Some("test_jumper".into()));

    let mut a = app(false);
    Talk::scene(&mut a, "test_far");
    assert_eq!(
        emote(&a),
        None,
        "Hal is not in the yard: no hop, the scene goes on"
    );
}

#[test]
fn the_hop_and_the_bubble_are_drawn_above_the_head() {
    let draw = |bubble: bool, hop: bool| {
        let mut app = app(bubble);
        if hop {
            let t = Talk::npc(&mut app, "test_jumper").expect("talks");
            app.stack.push(Mode::Talk(Box::new(t)));
        }
        let since = emote(&app).map(|e| e.since);
        // Four frames in: in the air with the "!" up.
        if let Some(since) = since {
            app.frame = since + 4;
        }
        let s = app.session.as_ref().unwrap();
        view::map_canvas(&app, s, Rect::new(0, 0, 120, 40))
    };
    let still = draw(true, false);
    let hop = draw(false, true);
    let bubble = draw(true, true);
    assert_ne!(still.pixels, hop.pixels, "the hop moves the sprite");
    assert_ne!(
        hop.pixels, bubble.pixels,
        "the bubble shows when the art has it"
    );
}

#[test]
fn only_the_exclamation_mark_is_an_emote_for_now() {
    assert!(load(SCENES).is_ok());
    let errors = load(&SCENES.replacen("emote = \"!\"", "emote = \"?\"", 1)).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("node a: emote \"?\" is not one there is; only \"!\"")),
        "{errors:?}"
    );
}
