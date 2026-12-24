//! Things to examine: a sign with a scene plays it on Confirm while its condition holds,
//! also on a tile that blocks the way, and is read as plain text afterwards. With no sign
//! at the spot, the kind of tile may have its own text in `data/examine.toml`. `--check`
//! refuses signs that would do nothing or point at a missing scene, and texts for tiles
//! that do not exist.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::state::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::lang::Lang;
use code2quest::render::Art;

const MAP: &str = "data/maps/hal_house.toml";

/// A scene of our own, so the test does not depend on the story's text.
const SCENE: &str = r#"
[[scene]]
id = "test_shelf"
start = "a"

[scene.nodes.a]
say = [["Between two atlases you find a letter in a hand you know."]]
do = ["set:test_shelf_read"]
"#;

/// Two bookshelves on the top row of Hal's house (blocked tiles): one with a scene that
/// turns itself off, one whose condition never holds and that has nothing written.
const SIGNS: &str = r#"
[[signs]]
at = [6, 1]
when = ["!flag:test_shelf_read"]
scene = "test_shelf"
text = ["Rows of old maps. You have read what matters."]

[[signs]]
at = [7, 1]
when = ["flag:never_set"]
scene = "test_shelf"
"#;

/// The real content, with `extra` appended to the files it names.
fn assets(extra: &[(&str, &str)]) -> Assets {
    let base = Assets::embedded();
    let mut files: Vec<(String, String)> = base
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    for (path, text) in extra {
        match files.iter_mut().find(|(p, _)| p == path) {
            Some((_, t)) => t.push_str(text),
            None => files.push((path.to_string(), text.to_string())),
        }
    }
    Assets::from_files(files)
}

fn load(extra: &[(&str, &str)]) -> Result<Content, Vec<String>> {
    let a = assets(extra);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn app() -> App {
    app_in(Lang::En)
}

fn app_in(lang: Lang) -> App {
    let a = assets(&[(MAP, SIGNS), ("data/scenes/test.toml", SCENE)]);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load_lang(&a, &art, lang).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let ctx = Ctx::new(art, content, Settings::default(), keys);
    let mut app = App::new(ctx);
    let g = demo::demo_game(&app.ctx);
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
    app
}

fn top(app: &App) -> &'static str {
    match app.stack.last() {
        Some(Mode::Explore) => "explore",
        Some(Mode::Talk(_)) => "talk",
        _ => "other",
    }
}

/// Stand at `x, y` facing up, at the shelves.
fn face_shelf(app: &mut App, x: i32) {
    app.warp("hal_house", x, 2);
    // Arriving in Thornwick hangs out its banner, which the first key would take away.
    app.session.as_mut().unwrap().banner = None;
    let s = app.session.as_mut().unwrap();
    s.g.facing = Dir::Up;
    assert_eq!((s.g.x, s.g.y), (x, 2), "standing below the shelf");
}

/// What the screen says once the typewriter has finished.
fn screen_text(app: &mut App) -> String {
    for _ in 0..200 {
        app.tick();
    }
    let shown = demo::text(&demo::render(app, 120, 40));
    format!("{shown}{}", demo::said(app))
}

fn close_talk(app: &mut App) {
    for _ in 0..50 {
        if top(app) == "explore" {
            return;
        }
        app.press(Act::Confirm);
        for _ in 0..4 {
            app.tick();
        }
    }
    panic!("the conversation never ended");
}

fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

#[test]
fn examining_a_shelf_plays_its_scene_once_then_reads_the_text() {
    let mut app = app();
    face_shelf(&mut app, 6);

    app.press(Act::Confirm);
    assert_eq!(top(&app), "talk", "the scene starts");
    let text = screen_text(&mut app);
    assert!(text.contains("a letter in a hand you know"), "{text}");
    close_talk(&mut app);
    assert!(flag(&app, "test_shelf_read"), "the scene set its flag");

    app.press(Act::Confirm);
    assert_eq!(top(&app), "talk", "the shelf is read as a sign");
    let text = screen_text(&mut app);
    assert!(text.contains("Rows of old maps"), "{text}");
    assert!(
        !text.contains("a letter in a hand"),
        "the scene does not play again"
    );
    close_talk(&mut app);
}

#[test]
fn a_condition_that_fails_with_nothing_written_gives_no_answer() {
    let mut app = app();
    face_shelf(&mut app, 7);
    app.press(Act::Confirm);
    app.tick();
    assert_eq!(top(&app), "explore");
    assert!(!flag(&app, "test_shelf_read"));
}

#[test]
fn check_refuses_signs_that_cannot_work() {
    let cases = [
        (
            "[[signs]]\nat = [6, 1]\nscene = \"no_such_scene\"\n",
            "plays unknown scene no_such_scene",
        ),
        ("[[signs]]\nat = [6, 1]\n", "needs a scene or a text"),
        (
            "[[signs]]\nat = [6, 1]\nwhen = [\"flag:x\"]\ntext = [\"Hi.\"]\n",
            "has a condition but no scene",
        ),
        (
            "[[signs]]\nat = [6, 1]\nwhen = [\"nonsense\"]\nscene = \"intro\"\n",
            "bad condition",
        ),
        (
            "[[signs]]\nat = [60, 1]\ntext = [\"Hi.\"]\n",
            "outside the map",
        ),
    ];
    for (sign, want) in cases {
        let errors = load(&[(MAP, sign)]).err().unwrap_or_default();
        assert!(
            errors
                .iter()
                .any(|e| e.contains("hal_house") && e.contains(want)),
            "{sign:?} should fail with {want:?}, got {errors:?}"
        );
    }
    load(&[(MAP, SIGNS), ("data/scenes/test.toml", SCENE)]).expect("valid signs pass");
}

/// The start of the first line written for bookshelves, as the content gives it (the
/// text box may wrap the rest).
fn shelf_line(app: &App) -> String {
    let lines = app.ctx.content.examine.get("bookshelf");
    let first = lines
        .and_then(|l| l.first())
        .expect("bookshelves have a text");
    first.chars().take(20).collect()
}

#[test]
fn a_shelf_with_no_sign_says_what_its_kind_says() {
    for lang in [Lang::En, Lang::It] {
        let mut app = app_in(lang);
        let want = shelf_line(&app);
        // (3, 1) is a plain bookshelf; (6, 1) has a sign, which comes first.
        face_shelf(&mut app, 3);
        app.press(Act::Confirm);
        assert_eq!(top(&app), "talk", "{lang:?}: the shelf answers");
        let text = screen_text(&mut app);
        assert!(text.contains(&want), "{lang:?}: {want:?} in {text}");
        close_talk(&mut app);

        face_shelf(&mut app, 6);
        app.press(Act::Confirm);
        let text = screen_text(&mut app);
        assert!(!text.contains(&want), "{lang:?}: the sign comes first");
        close_talk(&mut app);
    }
    let it = app_in(Lang::It);
    assert_ne!(
        shelf_line(&app()),
        shelf_line(&it),
        "the Italian is its own"
    );
}

#[test]
fn a_hidden_chest_once_emptied_is_a_shelf_again() {
    let mut app = app();
    // The page is behind the books only once the first chapter is over.
    let s = app.session.as_mut().unwrap();
    s.g.flags.insert("thornwick_done".into());
    let want = shelf_line(&app);
    face_shelf(&mut app, 2);
    app.press(Act::Confirm);
    let text = screen_text(&mut app);
    assert!(text.contains("tucked away"), "{text}");
    close_talk(&mut app);
    app.press(Act::Confirm);
    let text = screen_text(&mut app);
    assert!(text.contains(&want), "{text}");
    close_talk(&mut app);
}

#[test]
fn a_shelf_hides_nothing_until_its_condition_holds() {
    let mut app = app();
    let want = shelf_line(&app);
    face_shelf(&mut app, 2);
    app.press(Act::Confirm);
    let text = screen_text(&mut app);
    assert!(text.contains(&want), "only what the shelf says: {text}");
    assert!(!text.contains("tucked away"), "{text}");
    close_talk(&mut app);
    let g = &app.session.as_ref().unwrap().g;
    assert!(!g.chests.contains("hal_bookshelf"), "nothing opened");
    assert_eq!(g.count("tidewright_page_5"), 0, "no page");
}

#[test]
fn check_refuses_texts_for_tiles_that_are_not_there() {
    let cases = [
        (
            "data/examine.toml",
            "[tiles.no_such_tile]\ntext = [\"Hm.\"]\n",
            "no_such_tile is not a tile",
        ),
        (
            "data/examine.toml",
            "[tiles.sand]\ntext = []\n",
            "needs its text",
        ),
        (
            "data/lang/it/examine.toml",
            "[tiles.sand]\ntext = [\"Sabbia.\"]\n",
            "not in the English file",
        ),
    ];
    for (path, text, want) in cases {
        let a = assets(&[(path, text)]);
        let art = Art::load(&a).expect("art loads");
        let errors = Content::load_lang(&a, &art, Lang::It)
            .err()
            .unwrap_or_default();
        assert!(
            errors
                .iter()
                .any(|e| e.contains("examine") && e.contains(want)),
            "{text:?} in {path} should fail with {want:?}, got {errors:?}"
        );
    }
}
