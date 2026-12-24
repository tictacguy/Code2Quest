//! Scenes played on the map: people come on (`appear:`) and walk up to the party (`walk:`)
//! before anyone speaks, then go to where the story puts them. What `--check` asks of such
//! a scene, how it plays, and what a game left in the middle of one saves.

use code2quest::app::{App, Ctx, Mode, Settings};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::content::script::{Action, Spot, parse_action};
use code2quest::game::{Character, GameState, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::persistence::Store;
use code2quest::render::Art;
use std::path::PathBuf;

/// Open grass, a pond in the top right corner, and a trigger a step west of where the
/// hero starts. Grunk and Quill have story spots here once they have met the hero.
const YARD: &str = r##"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..............~~
..............~~
................
................
................
................
................
................
'''

[legend]
"." = "grass"
"~" = "water"

[[triggers]]
id = "meet"
at = [[10, 4]]
when = ["!flag:zz_met"]
scene = "zz_meet"

[[npcs]]
npc = "grunk"
at = [3, 1]
when = ["flag:zz_met"]

[[npcs]]
npc = "quill"
at = [5, 6]
when = ["flag:zz_met"]
"##;

/// A lane one cell wide between two strips of water, with a trigger in the middle.
const LANE: &str = r##"
id = "lane"
name = "Lane"
kind = "town"
region = "Test"
grid = '''
~~~~~~~~~
.........
~~~~~~~~~
'''

[legend]
"." = "grass"
"~" = "water"

[[triggers]]
id = "pass"
at = [[5, 1]]
scene = "zz_pass"
"##;

/// The scenes: two people come on from the west edge and stop in front of the hero, one of
/// them with a "!"; a choice is remembered. In the lane, Grunk has to get past the hero.
const SCENES: &str = r##"
[[scene]]
id = "zz_meet"
start = "arrive"

[scene.nodes.arrive]
do = [
  "appear:grunk:0:4",
  "appear:quill:0:4",
  "walk:grunk:front:2",
  "walk:quill:front:2:1",
]
go = "halt"

[scene.nodes.halt]
speaker = "grunk"
emote = "!"
say = [["Hold there, traveller."]]
choices = [
  { text = "Wave", do = ["remember:grunk:zz waved back", "set:zz_met"], go = "bye" },
  { text = "Walk on", do = ["set:zz_met"] },
]

[scene.nodes.bye]
speaker = "quill"
say = [["Safe roads."]]

[[scene]]
id = "zz_pass"
start = "go"

[scene.nodes.go]
do = ["appear:grunk:0:1", "walk:grunk:8:1"]
go = "done"

[scene.nodes.done]
speaker = "grunk"
say = [["Pardon me."]]
"##;

fn assets(extra: &[(&str, String)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.push(("data/maps/yard.toml".into(), YARD.into()));
    files.push(("data/maps/lane.toml".into(), LANE.into()));
    files.push(("data/scenes/zz.toml".into(), SCENES.into()));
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

/// The scenes file with `from` replaced by `to`, to break one thing at a time.
fn scenes_with(from: &str, to: &str) -> (&'static str, String) {
    assert!(SCENES.contains(from), "{from:?} is in the scenes");
    ("data/scenes/zz.toml", SCENES.replacen(from, to, 1))
}

fn yard_with(from: &str, to: &str) -> (&'static str, String) {
    assert!(YARD.contains(from), "{from:?} is in the yard");
    ("data/maps/yard.toml", YARD.replacen(from, to, 1))
}

/// A game on `map` at noon, the hero alone, standing at `at` and facing west.
fn game(c: &Content, map: &str, at: (i32, i32)) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.map = map.into();
    (g.x, g.y) = at;
    g.facing = code2quest::game::Dir::Left;
    g.time = GameTime(12 * 60);
    g
}

/// The game playing on `map`, nothing open over it, saving into `store` if given.
fn app_on(map: &str, at: (i32, i32), store: Option<&TempDir>) -> App {
    let (art, c) = load(&[]);
    let content = c.unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    app.ctx.store = store.map(|d| Store::open(&d.0).unwrap());
    let g = game(&app.ctx.content, map, at);
    play(&mut app, g);
    app
}

/// Start playing `g`, as loading it from a slot does.
fn play(app: &mut App, g: GameState) {
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-scenes-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

/// Take a step with a tap of the key, and play the frames it takes.
fn step(app: &mut App, act: Act) {
    app.press(act);
    ticks(app, 6);
}

fn talk(app: &App) -> Option<&code2quest::app::talk::Talk> {
    match app.stack.last() {
        Some(Mode::Talk(t)) => Some(t),
        _ => None,
    }
}

fn hero(app: &App) -> (i32, i32) {
    let s = app.session.as_ref().unwrap();
    (s.g.x, s.g.y)
}

/// Where someone stands on the map, if they are out in it (not waiting behind a cell).
fn at(app: &App, npc: &str) -> Option<(i32, i32)> {
    let s = app.session.as_ref().unwrap();
    s.field
        .npcs
        .iter()
        .find(|n| n.npc == npc && !n.behind)
        .map(|n| (n.x, n.y))
}

fn facing(app: &App, npc: &str) -> code2quest::game::Dir {
    let s = app.session.as_ref().unwrap();
    s.field.npcs.iter().find(|n| n.npc == npc).unwrap().facing
}

/// Play frames until nobody in the scene walks any more; how many it took.
fn until_arrived(app: &mut App, most: u32) -> u32 {
    for k in 0..most {
        if !talk(app).is_some_and(|t| t.walking()) {
            return k;
        }
        app.tick();
    }
    panic!("still walking after {most} frames");
}

/// Confirm through the lines until the choice shows: no line on screen, nobody walking.
fn to_choice(app: &mut App) {
    for _ in 0..20 {
        let t = talk(app).expect("the scene is open");
        if t.page().is_empty() && !t.walking() {
            return;
        }
        app.press(Act::Confirm);
    }
    panic!("no choice came");
}

#[test]
fn appear_and_walk_read_cells_and_spots_in_front_of_the_hero() {
    assert_eq!(
        parse_action("appear:grunk:0:4").unwrap(),
        Action::Appear("grunk".into(), 0, 4)
    );
    assert_eq!(
        parse_action("walk:grunk:30:12").unwrap(),
        Action::Walk("grunk".into(), Spot::At(30, 12))
    );
    assert_eq!(
        parse_action("walk:grunk:front:2").unwrap(),
        Action::Walk("grunk".into(), Spot::Front { ahead: 2, side: 0 })
    );
    assert_eq!(
        parse_action("walk:grunk:front:3:-1").unwrap(),
        Action::Walk("grunk".into(), Spot::Front { ahead: 3, side: -1 })
    );
    assert_eq!(
        parse_action("walk:grunk:front:2:+1").unwrap(),
        Action::Walk("grunk".into(), Spot::Front { ahead: 2, side: 1 })
    );
    for bad in [
        "walk:grunk:front",
        "walk:grunk:front:x",
        "walk:grunk:front:2:1.5",
        "walk:grunk:3",
        "walk:grunk:3:4:5",
        "appear:grunk:3",
        "appear:grunk:a:4",
    ] {
        let e = parse_action(bad).unwrap_err();
        assert!(e.contains("bad action"), "{bad}: {e}");
    }
}

#[test]
fn the_test_scenes_pass_the_check() {
    assert_eq!(errors(&[]), "");
}

#[test]
fn check_names_each_mistake_in_a_scene_with_people_walking() {
    let cases: Vec<((&str, String), &str)> = vec![
        (
            scenes_with("walk:grunk:front:2\"", "walk:nobody:front:2\""),
            "scene zz_meet: node arrive: unknown npc nobody",
        ),
        (
            yard_with(
                "[[npcs]]\nnpc = \"grunk\"",
                "[[triggers]]\nid = \"again\"\nat = [[1, 1]]\nscene = \"zz_meet\"\n\n[[npcs]]\nnpc = \"grunk\"",
            ),
            "scene zz_meet has walk or appear; it plays only from one map trigger",
        ),
        (
            yard_with(
                "[[npcs]]\nnpc = \"grunk\"",
                "[[signs]]\nat = [1, 1]\nscene = \"zz_meet\"\n\n[[npcs]]\nnpc = \"grunk\"",
            ),
            "scene zz_meet has walk or appear; it plays only from one map trigger",
        ),
        (
            scenes_with("appear:grunk:0:4", "appear:grunk:-1:4"),
            "scene zz_meet: cell (-1, 4) is outside yard",
        ),
        (
            scenes_with("appear:grunk:0:4", "appear:grunk:15:0"),
            "scene zz_meet: cell (15, 0) is not walkable on yard",
        ),
        (
            scenes_with("walk:grunk:8:1", "walk:grunk:9:1"),
            "scene zz_pass: cell (9, 1) is outside lane",
        ),
        (
            (
                "data/maps/lane.toml",
                LANE.replacen(".........", "....~....", 1),
            ),
            "scene zz_pass: walk to (8, 1) has no way from (0, 1) on lane",
        ),
        (
            scenes_with(
                "\"walk:grunk:front:2\",",
                "\"walk:grunk:front:2\", \"shop:quill_scrolls\",",
            ),
            "scene zz_meet: node arrive: shop:quill_scrolls is not allowed while people walk",
        ),
    ];
    for ((path, text), want) in cases {
        let got = errors(&[(path, text)]);
        assert!(got.contains(want), "want {want:?}\ngot:\n{got}");
    }
    // Quill walks without coming on, and stands nowhere on the yard.
    let got = errors(&[
        scenes_with("\"appear:quill:0:4\",", ""),
        yard_with(
            "[[npcs]]\nnpc = \"quill\"\nat = [5, 6]\nwhen = [\"flag:zz_met\"]\n",
            "",
        ),
    ]);
    assert!(
        got.contains("scene zz_meet: quill walks but never appears and has no spot on yard"),
        "{got}"
    );
}

#[test]
fn check_wants_somewhere_for_everyone_after_the_scene() {
    let drifter = r#"
[[npc]]
id = "zz_drifter"
name = "Drifter"
sprite = "pell"
species = "Human"
age = 40
occupation = "Drifter"
talk = [{ node = "hi" }]

[npc.nodes.hi]
say = [["Hm."]]
"#;
    let got = errors(&[
        ("data/npcs/zz.toml", drifter.into()),
        scenes_with("appear:quill:0:4", "appear:zz_drifter:0:4"),
    ]);
    assert!(
        got.contains(
            "scene zz_meet: zz_drifter has no story spot after the scene; they would vanish"
        ),
        "{got}"
    );
}

#[test]
fn check_keeps_screens_time_and_travel_out_of_a_scene_with_people_walking() {
    for action in [
        "battle:mudscrap_king",
        "warp:yard:1:1",
        "scene:zz_pass",
        "inn:5",
        "chapel:5",
        "wake:6",
        "wait:dusk",
        "create:name",
    ] {
        let got = errors(&[scenes_with(
            "\"walk:quill:front:2:1\",",
            &format!("\"walk:quill:front:2:1\", \"{action}\","),
        )]);
        assert!(
            got.contains(&format!(
                "scene zz_meet: node arrive: {action} is not allowed while people walk"
            )),
            "{action}: {got}"
        );
    }
}

#[test]
fn walk_and_appear_belong_to_scenes_only() {
    let npcs = std::fs::read_to_string("data/npcs/warren.toml").unwrap();
    let with = npcs.replacen(
        "say = [[\"Psst.",
        "do = [\"walk:ilka:front:1\"]\nsay = [[\"Psst.",
        1,
    );
    assert_ne!(npcs, with);
    let got = errors(&[("data/npcs/warren.toml", with)]);
    assert!(
        got.contains("npc ilka: node cell: walk and appear play only in a scene"),
        "{got}"
    );
}

#[test]
fn people_come_on_in_single_file_and_stop_in_front_of_the_hero() {
    let mut app = app_on("yard", (11, 4), None);
    let time = app.session.as_ref().unwrap().g.time;
    step(&mut app, Act::Left);
    assert_eq!(hero(&app), (10, 4));
    let t = talk(&app).expect("the trigger opened the scene");
    assert!(t.walking(), "people are walking");
    assert_eq!(t.page(), "", "the box is hidden while they walk");
    assert!(
        matches!(at(&app, "grunk"), Some((0 | 1, 4))),
        "Grunk comes on at the edge"
    );
    assert_eq!(
        at(&app, "quill"),
        None,
        "Quill waits behind her for the cell"
    );
    // The keys do not move the party while the scene plays.
    app.press(Act::Left);
    ticks(&mut app, 6);
    assert_eq!(hero(&app), (10, 4));
    let mut frames = 0;
    while talk(&app).is_some_and(|t| t.walking()) {
        let mut seen: Vec<(i32, i32)> = ["grunk", "quill"]
            .iter()
            .filter_map(|n| at(&app, n))
            .collect();
        let k = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), k, "two people on one cell at frame {frames}");
        assert!(!seen.contains(&(10, 4)), "nobody walks onto the hero");
        app.tick();
        frames += 1;
        assert!(frames < 400, "still walking after {frames} frames");
    }
    // West is ahead of the hero: two cells ahead, and Quill one more to the hero's right.
    assert_eq!(at(&app, "grunk"), Some((8, 4)));
    assert_eq!(at(&app, "quill"), Some((8, 3)));
    assert_eq!(facing(&app, "grunk"), code2quest::game::Dir::Right);
    assert_eq!(facing(&app, "quill"), code2quest::game::Dir::Right);
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.time, time, "the clock stood still");
    assert_eq!(s.emote.as_ref().map(|e| e.npc.as_str()), Some("grunk"));
    let t = talk(&app).unwrap();
    assert_eq!(t.page(), "Hold there, traveller.");
}

#[test]
fn after_the_choice_they_walk_to_their_story_spots_and_stay() {
    let mut app = app_on("yard", (11, 4), None);
    step(&mut app, Act::Left);
    until_arrived(&mut app, 400);
    to_choice(&mut app);
    app.press(Act::Confirm);
    assert_eq!(talk(&app).unwrap().page(), "Safe roads.");
    app.press(Act::Confirm);
    app.press(Act::Confirm);
    ticks(&mut app, 2);
    assert!(talk(&app).is_none(), "the scene is over");
    let s = app.session.as_ref().unwrap();
    assert!(s.g.flags.contains("zz_met"));
    assert!(
        s.g.world.npcs["grunk"]
            .memories
            .iter()
            .any(|m| m.text == "zz waved back"),
        "the choice is remembered"
    );
    assert!(s.field.staged.is_empty());
    let grunk = s.field.npcs.iter().find(|n| n.npc == "grunk").unwrap();
    assert!(!grunk.route.is_empty(), "Grunk walks to his spot");
    // Each way goes round the other, so neither waits for the other to move.
    let mut frames = 0;
    while at(&app, "grunk") != Some((3, 1)) || at(&app, "quill") != Some((5, 6)) {
        app.tick();
        frames += 1;
        assert!(frames < 170, "not at their spots after {frames} frames");
    }
    // Back later: there they are, and the scene does not play again.
    app.warp("lane", 6, 1);
    app.warp("yard", 11, 4);
    assert_eq!(at(&app, "grunk"), Some((3, 1)));
    step(&mut app, Act::Left);
    assert!(talk(&app).is_none());
}

#[test]
fn confirm_has_everyone_there_at_once() {
    let mut app = app_on("yard", (11, 4), None);
    step(&mut app, Act::Left);
    assert!(talk(&app).unwrap().walking());
    app.press(Act::Confirm);
    assert!(!talk(&app).unwrap().walking());
    assert_eq!(at(&app, "grunk"), Some((8, 4)));
    assert_eq!(at(&app, "quill"), Some((8, 3)));
    assert_eq!(talk(&app).unwrap().page(), "Hold there, traveller.");
}

#[test]
fn someone_with_the_party_in_the_way_gets_there_all_the_same() {
    let mut app = app_on("lane", (6, 1), None);
    step(&mut app, Act::Left);
    assert_eq!(hero(&app), (5, 1));
    assert!(talk(&app).unwrap().walking());
    let frames = until_arrived(&mut app, 700);
    assert!(frames > 100, "Grunk waited for the hero a while ({frames})");
    assert_eq!(at(&app, "grunk"), Some((8, 1)));
    assert_eq!(facing(&app, "grunk"), code2quest::game::Dir::Left);
}

#[test]
fn a_game_left_during_the_scene_plays_it_again_from_the_step_before() {
    let dir = TempDir::new("left");
    let mut app = app_on("yard", (12, 4), Some(&dir));
    step(&mut app, Act::Left);
    assert!(talk(&app).is_none());
    let saved = |app: &App| app.ctx.store.as_ref().unwrap().load(0).unwrap();
    step(&mut app, Act::Left);
    assert!(talk(&app).unwrap().walking());
    // The page goes away while they walk: it may not save in a scene, and the slot holds
    // the game from before the trigger.
    app.save_on_leave();
    let g = saved(&app).expect("walking saved the game");
    assert!(!g.flags.contains("trigger:yard:meet"));
    // Ctrl+C while they walk, and again at the choice: the step before the trigger.
    for at_choice in [false, true] {
        if at_choice {
            until_arrived(&mut app, 400);
            to_choice(&mut app);
        }
        app.autosave(true);
        let g = saved(&app).unwrap();
        assert_eq!((g.x, g.y), (11, 4), "at choice: {at_choice}");
        assert!(!g.flags.contains("trigger:yard:meet"));
        assert!(!g.flags.contains("zz_met"));
    }
    // Load it: the scene plays once more, and once over the game saves as it is.
    let g = saved(&app).unwrap();
    play(&mut app, g);
    assert!(talk(&app).is_none());
    step(&mut app, Act::Left);
    assert!(talk(&app).unwrap().walking());
    until_arrived(&mut app, 400);
    to_choice(&mut app);
    app.press(Act::Down);
    app.press(Act::Confirm);
    ticks(&mut app, 2);
    assert!(talk(&app).is_none());
    app.autosave(true);
    let g = saved(&app).unwrap();
    assert!(g.flags.contains("trigger:yard:meet") && g.flags.contains("zz_met"));
    assert_eq!((g.x, g.y), (10, 4));
    assert!(
        g.world
            .npcs
            .get("grunk")
            .is_none_or(|p| p.memories.iter().all(|m| m.text != "zz waved back")),
        "the choice not made is not remembered"
    );
    step(&mut app, Act::Right);
    step(&mut app, Act::Left);
    assert!(talk(&app).is_none(), "the scene does not play a third time");
}
