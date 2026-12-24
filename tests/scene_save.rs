//! A game left in the middle of a scene with `save_before`: what is saved is the game from
//! before it, whether a trigger or something examined opened it, and a scene that opens
//! over it changes nothing. A defeat saves the waking. And who may speak in a scene.

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::{Character, Dir, GameState, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::lang::Lang;
use code2quest::persistence::Store;
use code2quest::render::Art;
use std::path::PathBuf;

/// A cave with a table to examine and a trigger past it, both opening the same scene, and
/// a bed-side spot to wake at.
const CAVE: &str = r##"
id = "zz_cave"
name = "Cave"
kind = "town"
region = "Test"
grid = '''
............
............
............
............
'''

[legend]
"." = "grass"

[[signs]]
at = [5, 0]
scene = "zz_meet"
when = ["!flag:zz_down"]
save_before = true

[[triggers]]
id = "past"
at = [[8, 2]]
when = ["!flag:zz_down"]
scene = "zz_meet"
repeat = true
save_before = true
"##;

const SCENES: &str = r##"
[[scene]]
id = "zz_meet"
talk = [{ when = ["flag:zz_met"], node = "again" }, { node = "meet" }]

[scene.nodes.meet]
say = [["You might knock."]]
do = ["set:zz_met", "battle:bramblehog|zz_beaten"]
go = "after"

[scene.nodes.again]
say = [["Still not knocking."]]
do = ["battle:bramblehog|zz_beaten"]
go = "after"

[scene.nodes.after]
say = [["The stones fall."]]
do = ["set:zz_down"]

[[scene]]
id = "zz_over"
start = "a"

[scene.nodes.a]
say = [["A word before we start."]]

[[scene]]
id = "zz_foe"
start = "a"

[scene.nodes.a]
speaker = "bramblehog"
say = [["Hm."]]
"##;

/// Someone who shares an enemy's id.
const TWIN: &str = r##"
[[npc]]
id = "bramblehog"
name = "Old Twin"
sprite = "ilka"
species = "Human"
age = 70
occupation = "Twin"
talk = [{ when = ["!flag:zz_never"], node = "a" }]

[npc.nodes.a]
say = [["Hello."]]
"##;

fn load(extra: &[(&str, String)], lang: Lang) -> (Art, Result<Content, Vec<String>>) {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.push(("data/maps/zz_cave.toml".into(), CAVE.into()));
    files.push(("data/scenes/zz_save.toml".into(), SCENES.into()));
    for (p, t) in extra {
        // A file given again replaces the one above.
        files.retain(|(q, _)| q != p);
        files.push(((*p).into(), t.clone()));
    }
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let c = Content::load_lang(&a, &art, lang);
    (art, c)
}

fn errors(extra: &[(&str, String)]) -> String {
    load(extra, Lang::En).1.err().unwrap_or_default().join("\n")
}

fn ctx(extra: &[(&str, String)], lang: Lang) -> Ctx {
    let (art, c) = load(extra, lang);
    let content = c.unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: if lang == Lang::En { "en" } else { "it" }.into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    Ctx::new(art, content, settings, keys)
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-save-{tag}-{}", std::process::id()));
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

/// Before the table, facing it, or a step short of the trigger.
#[derive(Clone, Copy, Debug)]
enum From {
    Table,
    Trigger,
}

impl From {
    fn at(self) -> (i32, i32) {
        match self {
            From::Table => (5, 1),
            From::Trigger => (7, 2),
        }
    }

    fn open(self, app: &mut App) {
        app.press(match self {
            From::Table => Act::Confirm,
            From::Trigger => Act::Right,
        });
        ticks(app, 6);
    }
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

fn app_at(from: From, dir: &TempDir) -> App {
    let mut app = App::new(ctx(&[], Lang::En));
    app.ctx.store = Some(Store::open(&dir.0).unwrap());
    let c = &app.ctx.content;
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.map = "zz_cave".into();
    (g.x, g.y) = from.at();
    g.facing = Dir::Up;
    g.time = GameTime(12 * 60);
    g.last_inn = ("zz_cave".into(), 1, 3);
    play(&mut app, g);
    app
}

fn play(app: &mut App, g: GameState) {
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
}

fn flag(g: &GameState, f: &str) -> bool {
    g.flags.contains(f)
}

/// What closing the game now leaves in the slot.
fn left(app: &mut App) -> GameState {
    app.autosave(true);
    app.ctx.store.as_ref().unwrap().load(0).unwrap().unwrap()
}

fn page(app: &App) -> String {
    match app.stack.last() {
        Some(Mode::Talk(t)) => t.page(),
        _ => String::new(),
    }
}

/// Confirm until `done`.
fn until(app: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    for _ in 0..4000 {
        if done(app) {
            return;
        }
        app.press(Act::Confirm);
        ticks(app, 6);
    }
    panic!("never came to {what}: {:?}", page(app));
}

fn in_battle(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Battle(_)))
}

fn on_map(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Explore))
}

/// Strong enough to win for sure, or all but beaten.
fn set_hero(app: &mut App, strong: bool) {
    let s = app.session.as_mut().unwrap();
    if strong {
        s.g.award_xp(50_000, &app.ctx.content);
        let c = &app.ctx.content;
        s.g.party[0].restore(c);
    } else {
        s.g.party[0].hp = 1;
    }
}

fn untouched(g: &GameState, from: From, when: &str) {
    assert_eq!((g.x, g.y), from.at(), "{from:?} {when}");
    for f in ["zz_met", "zz_beaten", "zz_down"] {
        assert!(!flag(g, f), "{from:?} {when}: {f} was saved");
    }
}

#[test]
fn left_before_or_after_the_battle_the_game_goes_back_to_before_the_scene() {
    for from in [From::Table, From::Trigger] {
        let dir = TempDir::new(&format!("won-{from:?}"));
        let mut app = app_at(from, &dir);
        set_hero(&mut app, true);
        let xp = app.session.as_ref().unwrap().g.party[0].xp;
        from.open(&mut app);
        assert_eq!(page(&app), "You might knock.");
        untouched(&left(&mut app), from, "at the first line");
        until(&mut app, "the battle", in_battle);
        untouched(&left(&mut app), from, "in the battle");
        until(&mut app, "the win", |a| page(a) == "The stones fall.");
        let g = left(&mut app);
        untouched(&g, from, "after the win");
        assert_eq!(g.party[0].xp, xp, "nor what the battle gave");

        // Loaded, it plays again from the start, and once over saves as it is.
        play(&mut app, g);
        assert!(on_map(&app));
        from.open(&mut app);
        assert_eq!(page(&app), "You might knock.", "{from:?}");
        until(&mut app, "the end", on_map);
        let g = left(&mut app);
        assert!(flag(&g, "zz_met") && flag(&g, "zz_beaten") && flag(&g, "zz_down"));
    }
}

#[test]
fn a_defeat_saves_the_waking_and_the_scene_can_be_tried_again() {
    for from in [From::Table, From::Trigger] {
        let dir = TempDir::new(&format!("lost-{from:?}"));
        let mut app = app_at(from, &dir);
        set_hero(&mut app, false);
        from.open(&mut app);
        until(&mut app, "the waking", |a| {
            on_map(a) && a.session.as_ref().unwrap().g.x == 1
        });
        // The slot as the defeat itself left it, then as closing the game leaves it.
        let saved = app.ctx.store.as_ref().unwrap().load(0).unwrap().unwrap();
        for g in [saved, left(&mut app)] {
            assert_eq!((g.x, g.y), (1, 3), "{from:?}: awake where they last rested");
            assert!(flag(&g, "zz_met"), "{from:?}: they have met");
            assert!(!flag(&g, "zz_beaten") && !flag(&g, "zz_down"));
        }
        // Closed and loaded: back there, it opens as for a second time.
        let mut g = left(&mut app);
        (g.x, g.y) = from.at();
        g.facing = Dir::Up;
        play(&mut app, g);
        from.open(&mut app);
        assert_eq!(page(&app), "Still not knocking.", "{from:?}");
    }
}

#[test]
fn a_scene_over_another_leaves_its_save_alone() {
    let dir = TempDir::new("over");
    let from = From::Table;
    let mut app = app_at(from, &dir);
    from.open(&mut app);
    let t = Talk::scene(&mut app, "zz_over");
    app.stack.push(Mode::Talk(Box::new(t)));
    app.session
        .as_mut()
        .unwrap()
        .g
        .flags
        .insert("zz_met".into());
    untouched(&left(&mut app), from, "with another scene over it");
    until(&mut app, "the scene below", |a| {
        page(a) == "You might knock."
    });
    untouched(&left(&mut app), from, "with that one closed");
}

#[test]
fn an_enemy_that_speaks_shows_its_name_in_either_language() {
    let shown = |extra: &[(&str, String)], lang: Lang| {
        let mut app = demo::village(ctx(extra, lang));
        let name = app.ctx.content.enemies["bramblehog"].name.clone();
        let t = Talk::scene(&mut app, "zz_foe");
        app.stack.push(Mode::Talk(Box::new(t)));
        ticks(&mut app, 60);
        (name, demo::text(&demo::render(&app, 80, 24)))
    };
    let (en, text) = shown(&[], Lang::En);
    assert!(text.contains(&en), "{en}: {text}");
    let (it, text) = shown(&[], Lang::It);
    assert_ne!(en, it, "the name is translated");
    assert!(text.contains(&it), "{it}: {text}");
    // Someone with the same id comes first.
    let twin = [("data/npcs/zz_twin.toml", TWIN.to_string())];
    let (en, text) = shown(&twin, Lang::En);
    assert!(text.contains("Old Twin") && !text.contains(&en), "{text}");
}

#[test]
fn check_wants_a_scene_to_save_before_and_a_speaker_there_is() {
    assert_eq!(errors(&[]), "", "the test's own data is right");
    let cave = CAVE.replacen(
        "scene = \"zz_meet\"\nwhen = [\"!flag:zz_down\"]\nsave_before",
        "text = [\"A table.\"]\nsave_before",
        1,
    );
    let got = errors(&[("data/maps/zz_cave.toml", cave)]);
    assert!(
        got.contains("sign at (5, 0) has save_before but no scene to play"),
        "{got}"
    );
    let scenes = SCENES.replacen("speaker = \"bramblehog\"", "speaker = \"zz_nobody\"", 1);
    let got = errors(&[("data/scenes/zz_save.toml", scenes)]);
    assert!(
        got.contains("scene zz_foe: node a: unknown speaker zz_nobody"),
        "{got}"
    );
}
