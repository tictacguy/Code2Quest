//! Chapters from `data/chapters.toml`: the ending card, the next chapter's opening (also when
//! the chapter is added after a save finished the one before), old saves that already
//! finished chapter 1, and what `--check` refuses.

use code2quest::app::{App, CardKind, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::GameState;
use code2quest::game::state::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use code2quest::render::term::{Caps, ColorMode};

const MAP: &str = "data/maps/hal_house.toml";
const CHAPTERS: &str = "data/chapters.toml";

/// A shelf that ends chapter 1 when examined, and the scene that opens chapter 2.
const SCENES: &str = r#"
[[scene]]
id = "test_end"
start = "a"

[scene.nodes.a]
say = [["The last page turns."]]
do = ["end_chapter:1"]

[[scene]]
id = "test_ch2"
start = "a"

[scene.nodes.a]
say = [["By morning the river has fallen."]]
do = ["set:ch2_began"]
"#;

const SHELF: &str = r#"
[[signs]]
at = [6, 1]
scene = "test_end"
"#;

const CHAPTER_TWO: &str = r#"
[[chapter]]
number = 2
name = "The Test Hour"

[chapter.opening]
title = "Chapter Two"
lines = ["A barge waits at the landing."]
scene = "test_ch2"

[chapter.ending]
title = "End of Chapter Two"
lines = ["Done."]
"#;

/// The real content, with `extra` appended to the files it names.
fn assets(extra: &[(&str, &str)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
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

/// The game with chapter 1 only, or with chapter 2 written too.
fn content(with_two: bool) -> Content {
    let mut extra = vec![(MAP, SHELF), ("data/scenes/test.toml", SCENES)];
    if with_two {
        extra.push((CHAPTERS, CHAPTER_TWO));
    }
    load(&extra).expect("content loads")
}

fn app(content: Content) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).unwrap();
    let caps = Caps {
        color: ColorMode::TrueColor,
        unicode: true,
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, caps, Settings::default(), keys))
}

/// Start playing `g`, as loading a save does.
fn play(app: &mut App, g: GameState) {
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
}

fn new_game(app: &App) -> GameState {
    demo::demo_game(&app.ctx)
}

/// Examine the shelf that ends chapter 1.
fn examine_shelf(app: &mut App) {
    app.warp("hal_house", 6, 2);
    app.session.as_mut().unwrap().g.facing = Dir::Up;
    app.press(Act::Confirm);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
}

/// Go through whatever comes up until the map is back, and return the titles of the cards
/// shown, in order.
fn cards_until_the_map(app: &mut App) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut quiet = 0;
    for _ in 0..400 {
        app.tick();
        match app.stack.last() {
            Some(Mode::Card(c)) => {
                quiet = 0;
                if c.age == 1 {
                    seen.push(c.title.clone());
                }
                if c.age > 10 {
                    app.press(Act::Confirm);
                }
            }
            Some(Mode::Talk(_)) => {
                quiet = 0;
                app.press(Act::Confirm);
            }
            Some(Mode::Explore) => {
                quiet += 1;
                if quiet > 5 {
                    return seen;
                }
            }
            _ => panic!("unexpected screen"),
        }
    }
    panic!("the map never came back; cards so far: {seen:?}");
}

fn chapter(app: &App) -> (u32, u32) {
    let g = &app.session.as_ref().unwrap().g;
    (g.chapter, g.chapter_opened)
}

fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

#[test]
fn the_last_chapter_written_ends_with_the_credits_and_the_next_opens_once_added() {
    // Today: only chapter 1 exists.
    let mut a = app(content(false));
    let g = new_game(&a);
    play(&mut a, g);
    assert_eq!(cards_until_the_map(&mut a), Vec::<String>::new());
    examine_shelf(&mut a);
    assert_eq!(
        cards_until_the_map(&mut a),
        ["End of Chapter One", "Credits"],
        "the ending card comes from data/chapters.toml"
    );
    assert_eq!(chapter(&a), (2, 1), "in chapter 2, not opened yet");

    // Playing the same scene again does not end chapter 1 twice.
    examine_shelf(&mut a);
    assert_eq!(cards_until_the_map(&mut a), Vec::<String>::new());
    assert_eq!(chapter(&a), (2, 1));
    let saved = a.session.as_ref().unwrap().g.clone();

    // Later: chapter 2 is written, and the save is loaded again.
    let mut b = app(content(true));
    play(&mut b, saved);
    assert_eq!(cards_until_the_map(&mut b), ["Chapter Two"]);
    assert!(flag(&b, "ch2_began"), "the opening scene played");
    assert_eq!(chapter(&b), (2, 2));

    // Once only.
    let again = b.session.as_ref().unwrap().g.clone();
    let mut c = app(content(true));
    play(&mut c, again);
    assert_eq!(cards_until_the_map(&mut c), Vec::<String>::new());
}

#[test]
fn with_the_next_chapter_written_its_opening_follows_the_ending() {
    let mut a = app(content(true));
    let g = new_game(&a);
    play(&mut a, g);
    examine_shelf(&mut a);
    assert_eq!(
        cards_until_the_map(&mut a),
        ["End of Chapter One", "Chapter Two"],
        "no credits while the story goes on"
    );
    assert!(flag(&a, "ch2_began"));
    assert_eq!(chapter(&a), (2, 2));
}

#[test]
fn a_save_that_already_took_the_leaf_continues_in_chapter_two() {
    let mut a = app(content(true));
    let mut g = new_game(&a);
    g.flags.insert("leaf_taken".into());
    assert_eq!((g.chapter, g.chapter_opened), (1, 1));
    play(&mut a, g);
    assert_eq!(cards_until_the_map(&mut a), ["Chapter Two"]);
    assert_eq!(chapter(&a), (2, 2));
}

#[test]
fn the_ending_card_is_a_full_screen_chapter_card() {
    let mut a = app(content(false));
    let g = new_game(&a);
    play(&mut a, g);
    examine_shelf(&mut a);
    for _ in 0..200 {
        a.tick();
        if let Some(Mode::Card(c)) = a.stack.last() {
            assert_eq!(c.kind, CardKind::ChapterEnd);
            let text = demo::text(&demo::render(&a, 100, 30));
            assert!(text.contains("The First Codex Leaf is yours."), "{text}");
            return;
        }
        if matches!(a.stack.last(), Some(Mode::Talk(_))) {
            a.press(Act::Confirm);
        }
    }
    panic!("no ending card");
}

#[test]
fn check_refuses_chapters_that_cannot_work() {
    let card = "[chapter.ending]\ntitle = \"E\"\nlines = [\"x\"]\n";
    let cases = [
        (
            CHAPTERS,
            format!("[[chapter]]\nnumber = 3\nname = \"Three\"\n{card}"),
            "chapter 3 is number 2 in the list",
        ),
        (
            CHAPTERS,
            format!(
                "[[chapter]]\nnumber = 2\nname = \"Two\"\n[chapter.opening]\ntitle = \"T\"\nlines = []\nscene = \"nowhere\"\n{card}"
            ),
            "chapter 2 plays unknown scene nowhere",
        ),
        (
            CHAPTERS,
            format!("[[chapter]]\nnumber = 2\nname = \"Two\"\ndone_when = [\"nonsense\"]\n{card}"),
            "bad condition",
        ),
        (
            "data/scenes/test.toml",
            "[[scene]]\nid = \"t\"\nstart = \"a\"\n[scene.nodes.a]\nsay = [[\"x\"]]\ndo = [\"end_chapter:5\"]\n".to_string(),
            "no chapter 5",
        ),
        (
            "data/scenes/test.toml",
            "[[scene]]\nid = \"t\"\nstart = \"a\"\n[scene.nodes.a]\nsay = [[\"x\"]]\ndo = [\"end_chapter\"]\n".to_string(),
            "end_chapter:1",
        ),
    ];
    for (path, text, want) in &cases {
        let errors = load(&[(*path, text.as_str())]).err().unwrap_or_default();
        assert!(
            errors.iter().any(|e| e.contains(want)),
            "{text:?} should fail with {want:?}, got {errors:?}"
        );
    }
    // Chapter 1 opens with start.toml, so it cannot have an opening of its own.
    let path = CHAPTERS;
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    let ch = files.iter_mut().find(|(p, _)| p == path).unwrap();
    ch.1 = ch.1.replace(
        "[chapter.ending]",
        "[chapter.opening]\ntitle = \"O\"\nlines = []\n\n[chapter.ending]",
    );
    let a = Assets::from_files(files);
    let errors = Content::load(&a, &Art::load(&a).unwrap())
        .err()
        .unwrap_or_default();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("chapter 1 has no opening")),
        "{errors:?}"
    );
    content(true);
}
