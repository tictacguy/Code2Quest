//! A scene that opens straight into a battle, with no words before it, waits for the battle to
//! be over: nothing after it is said or done before the fight, even if the first battle of the
//! game has a scene of its own to play in between, with the effects on or off. Whoever loses
//! has used up nothing of it, and can try again.

use code2quest::app::{App, Ctx, FIRST_BATTLE_SEEN, FIRST_DEFEAT_SEEN, Mode, Settings};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::{Character, Dir, GameState, GameTime};
use code2quest::input::{Act, Keymap};
use code2quest::persistence::Store;
use code2quest::render::Art;
use std::path::PathBuf;

/// Two triggers, one with words before its battle, and something to examine: `save_before`
/// is written on the first trigger or not.
const CAVE: &str = r##"
id = "zz_den"
name = "Den"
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

[[triggers]]
id = "wolves"
at = [[8, 2]]
when = ["!flag:zz_won"]
scene = "zz_wolves"
repeat = true
SAVE

[[triggers]]
id = "words"
at = [[8, 0]]
when = ["!flag:zz_won"]
scene = "zz_words"
repeat = true
"##;

const SCENES: &str = r##"
[[scene]]
id = "zz_wolves"
start = "fight"

[scene.nodes.fight]
do = ["battle:bramblehog|zz_won"]
go = "after"

[scene.nodes.after]
say = [["They wanted to get away."]]
do = ["set:zz_after"]
go = "dusk"

[scene.nodes.dusk]
do = ["wait:dusk"]

[[scene]]
id = "zz_words"
start = "a"

[scene.nodes.a]
say = [["Who goes there?"]]
do = ["battle:bramblehog|zz_won"]
go = "after"

[scene.nodes.after]
say = [["They wanted to get away."]]
do = ["set:zz_after", "wait:dusk"]

[[scene]]
id = "zz_first_battle"
start = "a"

[scene.nodes.a]
say = [["Never fought before."]]
"##;

const NOON: u64 = 12 * 60;
const DUSK: u64 = 18 * 60;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-order-{tag}-{}", std::process::id()));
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

/// One step short of the trigger on row `y`, at noon with the clock still.
fn app_at(y: i32, effects: bool, save_before: bool, dir: &TempDir) -> App {
    let save = if save_before {
        "save_before = true"
    } else {
        ""
    };
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/start.toml" {
                let own = t.lines().filter(|l| !l.starts_with("first_battle ="));
                let own = own.collect::<Vec<_>>().join("\n");
                format!("{own}\nfirst_battle = \"zz_first_battle\"\n")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            (
                "data/maps/zz_den.toml".to_string(),
                CAVE.replace("SAVE", save),
            ),
            ("data/scenes/zz_den.toml".to_string(), SCENES.to_string()),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    app.ctx.store = Some(Store::open(&dir.0).unwrap());
    let c = &app.ctx.content;
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.map = "zz_den".into();
    (g.x, g.y) = (7, y);
    g.facing = Dir::Up;
    g.time = GameTime(NOON);
    g.last_inn = ("zz_den".into(), 1, 3);
    g.flags.insert("clock_still".into());
    // Only the first battle's scene is on trial.
    g.flags.insert(FIRST_DEFEAT_SEEN.into());
    play(&mut app, g);
    app
}

fn play(app: &mut App, g: GameState) {
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
}

fn game(app: &App) -> &GameState {
    &app.session.as_ref().unwrap().g
}

fn flag(app: &App, f: &str) -> bool {
    game(app).flags.contains(f)
}

/// What closing the game now leaves in the slot.
fn left(app: &mut App) -> GameState {
    app.autosave(true);
    app.ctx.store.as_ref().unwrap().load(0).unwrap().unwrap()
}

fn strong(app: &mut App) {
    let c = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.award_xp(50_000, &c);
    g.party[0].restore(&c);
}

/// Step onto the trigger and press Confirm until the map has the player again, noting each
/// screen as it comes: a line of talk, `battle` or `card`. Before the battle is over nothing
/// after it may have happened.
fn seen(app: &mut App) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    app.press(Act::Right);
    app.tick();
    for n in 0..6000 {
        let now = match app.stack.last() {
            Some(Mode::Talk(t)) => t.page(),
            Some(Mode::Battle(_)) => "battle".into(),
            Some(Mode::Card(_)) => "card".into(),
            _ => String::new(),
        };
        if !now.is_empty() && seen.last() != Some(&now) {
            seen.push(now);
        }
        if !flag(app, "zz_won") {
            assert!(!flag(app, "zz_after"), "the scene went on: {seen:?}");
            assert_eq!(game(app).time.0, NOON, "time went by: {seen:?}");
        }
        let walking = app.session.as_ref().unwrap().walk.is_some();
        let map = matches!(app.stack.last(), Some(Mode::Explore));
        if map && !walking && !app.closing() && app.queue.is_empty() && !seen.is_empty() {
            return seen;
        }
        if n % 4 == 0 && !map {
            app.press(Act::Confirm);
        }
        app.tick();
    }
    panic!("never back on the map: {seen:?}");
}

const FIRST: &str = "Never fought before.";
const AFTER: &str = "They wanted to get away.";

#[test]
fn a_scene_that_opens_into_a_battle_goes_on_only_after_it() {
    for effects in [true, false] {
        for first in [true, false] {
            let dir = TempDir::new(&format!("won-{effects}-{first}"));
            let mut app = app_at(2, effects, false, &dir);
            if !first {
                let g = &mut app.session.as_mut().unwrap().g;
                g.flags.insert(FIRST_BATTLE_SEEN.into());
            }
            strong(&mut app);
            let s = seen(&mut app);
            let at = |what: &str| s.iter().position(|x| x == what);
            let what = format!("effects {effects}, first {first}: {s:?}");
            assert_eq!(at(FIRST), first.then_some(0), "{what}");
            assert_eq!(at("battle"), Some(usize::from(first)), "{what}");
            assert!(at(AFTER) > at("battle"), "{what}");
            assert_eq!(s.iter().filter(|x| *x == AFTER).count(), 1, "{what}");
            assert!(flag(&app, "zz_won") && flag(&app, "zz_after"), "{what}");
            assert_eq!(game(&app).time.0, DUSK, "{what}");
        }
    }
}

#[test]
fn whoever_loses_has_used_up_nothing_of_the_scene_and_tries_again() {
    for effects in [true, false] {
        let dir = TempDir::new(&format!("lost-{effects}"));
        let mut app = app_at(2, effects, false, &dir);
        app.session.as_mut().unwrap().g.party[0].hp = 1;
        let s = seen(&mut app);
        assert_eq!(s[..2], [FIRST, "battle"], "effects {effects}");
        assert!(!s.iter().any(|x| x == AFTER), "effects {effects}: {s:?}");
        assert!(!flag(&app, "zz_won") && !flag(&app, "zz_after"));
        assert_eq!(game(&app).time.0, NOON, "effects {effects}");
        assert_eq!((game(&app).x, game(&app).y), (1, 3), "at the last inn");

        // Closed, opened again and back at the trigger: the same battle, and then the rest.
        let mut g = left(&mut app);
        (g.x, g.y) = (7, 2);
        play(&mut app, g);
        strong(&mut app);
        let s = seen(&mut app);
        assert_eq!(s[0], "battle", "effects {effects}: its scene plays once");
        assert_eq!(s.last().map(String::as_str), Some(AFTER), "{s:?}");
        assert_eq!(game(&app).time.0, DUSK, "effects {effects}");
    }
}

#[test]
fn a_scene_with_words_before_its_battle_plays_as_it_did() {
    for effects in [true, false] {
        let dir = TempDir::new(&format!("words-{effects}"));
        let mut app = app_at(0, effects, false, &dir);
        strong(&mut app);
        let s = seen(&mut app);
        assert_eq!(s[..3], ["Who goes there?", FIRST, "battle"], "{s:?}");
        assert_eq!(s.last().map(String::as_str), Some(AFTER), "{s:?}");
        assert_eq!(game(&app).time.0, DUSK, "effects {effects}");
    }
}

#[test]
fn a_game_left_in_the_middle_goes_back_to_before_the_scene() {
    for effects in [true, false] {
        for screen in [FIRST, "battle", AFTER] {
            let dir = TempDir::new(&format!("left-{effects}-{}", screen.len()));
            let mut app = app_at(2, effects, true, &dir);
            strong(&mut app);
            app.press(Act::Right);
            app.tick();
            let mut came = false;
            for n in 0..6000 {
                came = match app.stack.last() {
                    Some(Mode::Talk(t)) => t.page() == screen,
                    Some(Mode::Battle(_)) => screen == "battle",
                    _ => false,
                };
                if came {
                    break;
                }
                if n % 4 == 0 && !matches!(app.stack.last(), Some(Mode::Explore)) {
                    app.press(Act::Confirm);
                }
                app.tick();
            }
            let what = format!("effects {effects}, left at {screen}");
            assert!(came, "{what}: never there");
            let g = left(&mut app);
            assert_eq!((g.x, g.y, g.time.0), (7, 2, NOON), "{what}");
            for f in ["zz_won", "zz_after"] {
                assert!(!g.flags.contains(f), "{what}: {f} was saved");
            }
            // Loaded, all of it plays again, in the same order.
            play(&mut app, g);
            let s = seen(&mut app);
            assert_eq!(s[..2], [FIRST, "battle"], "{what}: {s:?}");
            assert_eq!(s.last().map(String::as_str), Some(AFTER), "{what}: {s:?}");
            assert_eq!(game(&app).time.0, DUSK, "{what}");
        }
    }
}
