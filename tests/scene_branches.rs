//! Scenes and dialogue that change with the story: a scene may open from the first of its
//! `talk` entries that holds, as someone talked to does; a node with a `when` that does not
//! hold is passed over for its `go`; and `any:` and `any2:` hold when at least one or two
//! of a list do, wherever a condition is written, warps included. `--check` reads them all.

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

/// A grave that says something new on each visit, a mother whose lines hang on what the
/// hero has done, and a shell count read with any2.
const SCENES: &str = r##"
[[scene]]
id = "zz_grave"
talk = [
  { when = ["flag:zz_seen_2"], node = "third" },
  { when = ["flag:zz_seen_1"], node = "second" },
  { node = "first" },
]

[scene.nodes.first]
say = [["Grandpa's stone."]]
do = ["set:zz_seen_1"]

[scene.nodes.second]
say = [["Still here, grandpa."]]
do = ["set:zz_seen_2"]

[scene.nodes.third]
say = [["The wind again."]]

[[scene]]
id = "zz_quiet"
talk = [{ when = ["flag:zz_never"], node = "a" }]

[scene.nodes.a]
say = [["Unheard."]]

[[scene]]
id = "zz_mother"
start = "hello"

[scene.nodes.hello]
speaker = "mother"
say = [["There you are."]]
go = "ask"

[scene.nodes.ask]
when = ["!flag:zz_grave_done"]
speaker = "mother"
say = [["Go up to the grave, if you can."]]
do = ["set:zz_asked"]
go = "thanks"

[scene.nodes.thanks]
when = ["flag:zz_grave_done"]
speaker = "mother"
say = [["You went up already. Thank you."]]
go = "shells"

[scene.nodes.shells]
when = ["any2:flag:zz_shell_a|flag:zz_shell_b|flag:zz_shell_c"]
say = [["Shells, plenty of them."]]
go = "end"

[scene.nodes.end]
when = ["any:flag:zz_asked|flag:zz_grave_done"]
say = [["Off you go."]]

[[scene]]
id = "zz_tail"
start = "a"

[scene.nodes.a]
say = [["First."]]
go = "b"

[scene.nodes.b]
when = ["flag:zz_never"]
say = [["Never."]]

[[scene]]
id = "zz_round"
start = "a"

[scene.nodes.a]
when = ["flag:zz_never"]
say = [["A."]]
go = "b"

[scene.nodes.b]
when = ["flag:zz_never"]
say = [["B."]]
go = "a"
"##;

/// Someone to talk to, whose middle line shows only once the hero has a flag.
const NPCS: &str = r##"
[[npc]]
id = "zz_sage"
name = "Sage"
sprite = "ilka"
species = "Human"
age = 70
occupation = "Sage"
talk = [{ when = ["!flag:zz_never"], node = "a" }]

[npc.nodes.a]
say = [["Hello."]]
go = "b"

[npc.nodes.b]
when = ["flag:zz_known"]
say = [["I know you."]]
go = "c"

[npc.nodes.c]
say = [["Farewell."]]
"##;

fn assets(extra: &[(&str, String)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.push(("data/scenes/zz_branches.toml".into(), SCENES.into()));
    files.push(("data/npcs/zz_branches.toml".into(), NPCS.into()));
    for (p, t) in extra {
        // A file given again replaces the one above.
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
    ("data/scenes/zz_branches.toml", SCENES.replacen(from, to, 1))
}

/// The demo village with the test's scenes and people, a game on.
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

fn set(app: &mut App, flag: &str) {
    app.session.as_mut().unwrap().g.flags.insert(flag.into());
}

fn has(app: &App, flag: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(flag)
}

/// Every page `talk` shows, Enter by Enter, until it closes.
fn play(app: &mut App, talk: Talk) -> Vec<String> {
    app.stack.push(Mode::Talk(Box::new(talk)));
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
    panic!("the talk never closed: {said:?}");
}

fn scene(app: &mut App, id: &str) -> Vec<String> {
    let t = Talk::scene(app, id);
    play(app, t)
}

#[test]
fn a_scene_opens_from_the_first_talk_entry_that_holds() {
    let mut app = app();
    assert_eq!(scene(&mut app, "zz_grave"), ["Grandpa's stone."]);
    assert_eq!(scene(&mut app, "zz_grave"), ["Still here, grandpa."]);
    // The last one says the same for ever after.
    for _ in 0..2 {
        assert_eq!(scene(&mut app, "zz_grave"), ["The wind again."]);
    }
}

#[test]
fn a_scene_with_no_entry_holding_shows_nothing() {
    let mut app = app();
    assert!(scene(&mut app, "zz_quiet").is_empty());
}

#[test]
fn a_node_whose_when_fails_is_passed_over_for_its_go() {
    let mut app = app();
    // Nothing done yet: the request, and the closing line, which reads the flag the
    // request has just set.
    assert_eq!(
        scene(&mut app, "zz_mother"),
        [
            "There you are.",
            "Go up to the grave, if you can.",
            "Off you go."
        ]
    );
    assert!(has(&app, "zz_asked"), "a node played runs its actions");

    // Back from the grave, with two shells of three: the thanks and the shells, and the
    // request passed over with its actions. One shell would not be enough.
    let mut app = self::app();
    for f in ["zz_grave_done", "zz_shell_a", "zz_shell_c"] {
        set(&mut app, f);
    }
    assert_eq!(
        scene(&mut app, "zz_mother"),
        [
            "There you are.",
            "You went up already. Thank you.",
            "Shells, plenty of them.",
            "Off you go."
        ]
    );
    assert!(!has(&app, "zz_asked"), "a node passed over runs nothing");
}

#[test]
fn a_node_passed_over_with_no_go_ends_the_talk_and_a_loop_of_them_too() {
    let mut app = app();
    assert_eq!(scene(&mut app, "zz_tail"), ["First."]);
    // Two nodes that fail and lead to each other close the scene rather than hang it.
    assert!(scene(&mut app, "zz_round").is_empty());
}

#[test]
fn someone_talked_to_passes_over_a_node_too() {
    let mut app = app();
    let t = Talk::npc(&mut app, "zz_sage").expect("the sage talks");
    assert_eq!(play(&mut app, t), ["Hello.", "Farewell."]);
    set(&mut app, "zz_known");
    let t = Talk::npc(&mut app, "zz_sage").expect("the sage talks");
    assert_eq!(play(&mut app, t), ["Hello.", "I know you.", "Farewell."]);
}

#[test]
fn any_and_any2_count_the_conditions_that_hold() {
    let mut app = app();
    let check = |app: &App, cond: &str| {
        let s = app.session.as_ref().unwrap();
        s.g.check(cond, &app.ctx.content)
    };
    let one = "any:flag:zz_a|flag:zz_b|!flag:zz_c";
    let two = "any2:flag:zz_a|flag:zz_b|flag:zz_c";
    // Nothing set: !flag:zz_c holds, one of three.
    assert!(check(&app, one));
    assert!(!check(&app, two));
    assert!(!check(&app, &format!("!{one}")));
    set(&mut app, "zz_c");
    assert!(!check(&app, one), "none of the three holds");
    set(&mut app, "zz_a");
    assert!(check(&app, one));
    assert!(check(&app, two), "zz_a and zz_c");
}

#[test]
fn a_warp_opens_on_an_any() {
    // The door that stays shut while the keeper stands, until the boy has been seen (8.16).
    let mut app = app();
    let when = vec!["any:!flag:zz_keeper_down|flag:zz_nilo_met".to_string()];
    let open = |app: &App| {
        let s = app.session.as_ref().unwrap();
        s.g.check_all(&when, &app.ctx.content)
    };
    assert!(open(&app));
    set(&mut app, "zz_keeper_down");
    assert!(!open(&app));
    set(&mut app, "zz_nilo_met");
    assert!(open(&app));
}

#[test]
fn check_reads_talk_entries_node_whens_and_any() {
    assert_eq!(errors(&[]), "", "the test's own data is right");
    let cases = [
        (
            scenes_with("id = \"zz_quiet\"\n", "id = \"zz_quiet\"\nstart = \"a\"\n"),
            "scene zz_quiet: opens with start or with talk, not both",
        ),
        (
            scenes_with(
                "talk = [{ when = [\"flag:zz_never\"], node = \"a\" }]\n",
                "",
            ),
            "scene zz_quiet: needs a start or a talk",
        ),
        (
            scenes_with("node = \"third\"", "node = \"fourth\""),
            "scene zz_grave: talk goes to missing node fourth",
        ),
        (
            scenes_with(
                "{ when = [\"flag:zz_seen_1\"]",
                "{ when = [\"flagg:zz_seen_1\"]",
            ),
            "scene zz_grave: bad condition",
        ),
        (
            scenes_with(
                "when = [\"!flag:zz_grave_done\"]",
                "when = [\"item:zz_nothing\"]",
            ),
            "scene zz_mother: node ask: unknown item zz_nothing",
        ),
        (
            scenes_with(
                "any2:flag:zz_shell_a|flag:zz_shell_b|flag:zz_shell_c",
                "any2:flag:zz_shell_a|flag:zz_shell_b",
            ),
            "any2: lists at least 3 conditions",
        ),
        (
            scenes_with(
                "any:flag:zz_asked|flag:zz_grave_done",
                "any:flag:zz_asked|item:zz_nothing",
            ),
            "scene zz_mother: node end: unknown item zz_nothing",
        ),
    ];
    for ((path, text), want) in cases {
        let got = errors(&[(path, text)]);
        assert!(got.contains(want), "want {want:?} in:\n{got}");
    }
}

#[test]
fn check_reads_the_conditions_of_warps() {
    // The inn's stairs, given a condition naming an item there is not.
    let path = "data/maps/inn.toml";
    let text = Assets::embedded()
        .under("", "")
        .find(|(p, _)| *p == path)
        .map(|(_, t)| t.to_string())
        .expect("the inn");
    let at = text.find("[[warps]]").expect("a warp in the inn");
    let mut broken = text.clone();
    broken.insert_str(
        at + "[[warps]]".len(),
        "\nwhen = [\"any:flag:zz_a|item:zz_nothing\"]",
    );
    let got = errors(&[(path, broken)]);
    assert!(
        got.contains("map inn: warp at (10, 3)") && got.contains("unknown item zz_nothing"),
        "{got}"
    );
}
