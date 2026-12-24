//! The story's frames: a scene's node can show a frame of assets/story.toml full screen
//! behind its lines, with the speaker's face as in any dialogue and a caption, and can let
//! the player
//! make the hero there (`create:name`, `create:look`, `create:class`). A new game whose
//! opening does that starts at once with the frames; any other starts with the creator.

use code2quest::app::{App, Ctx, Mode, Settings};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::render::Art;
use code2quest::render::surface::Layer;
use code2quest::web::proto::grid_for;

const STORY: &str = r#"
[[frame]]
id = "t_one"

[[frame.layer]]
sprite = "bs_vale"
frame_ms = 500

[[frame]]
id = "t_two"

[[frame.layer]]
sprite = "bs_ruins"
frame_ms = 400
"#;

const OPENING: &str = r#"
[[scene]]
id = "zz_open"
start = "a"

[scene.nodes.a]
frame = "t_one"
say = [["One stormy night a baby was born."]]
do = ["create:name"]
go = "b"

[scene.nodes.b]
frame = "t_one"
speaker = "hal"
say = [["{hero}. A good name."]]
go = "c"

[scene.nodes.c]
frame = "t_two"
speaker = "hal"
say = [["Look at you, grown."]]
do = ["create:look"]
go = "d"

[scene.nodes.d]
frame = "t_two"
caption = "1st of Bloom"
say = [["Out on the sand, a temper showed itself."]]
do = ["create:class"]
go = "e"

[scene.nodes.e]
say = [["Years later. A morning like any other."]]
"#;

/// The game's files with the story's frames, and `edit` applied to each file.
fn assets(edit: impl Fn(&str, String) -> String) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    // The test's frames go after the game's own, so the real opening keeps its frames.
    match files.iter_mut().find(|(p, _)| p == "assets/story.toml") {
        Some((_, t)) => t.push_str(STORY),
        None => files.push(("assets/story.toml".into(), STORY.into())),
    }
    files.push(("data/scenes/zz_story.toml".into(), OPENING.into()));
    Assets::from_files(files.into_iter().map(|(p, t)| {
        let t = edit(&p, t);
        (p, t)
    }))
}

fn app_with(edit: impl Fn(&str, String) -> String) -> App {
    let a = assets(edit);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, Settings::default(), keys))
}

/// The game with the test opening as the start's scene.
fn story_app() -> App {
    app_with(|p, t| {
        if p == "data/start.toml" {
            t.replace("scene = \"intro\"", "scene = \"zz_open\"")
        } else {
            t
        }
    })
}

fn errors(edit: impl Fn(&str, String) -> String) -> Vec<String> {
    let a = assets(edit);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art).err().unwrap_or_default()
}

fn settle(app: &mut App) {
    for _ in 0..3 {
        app.tick();
    }
}

/// Past the black between a frame and the map: 15 frames into it and 18 out.
fn through_black(app: &mut App) {
    for _ in 0..40 {
        app.tick();
    }
}

/// Let the line on screen finish, then press Enter on it.
fn next(app: &mut App) {
    for _ in 0..90 {
        app.tick();
    }
    app.press(Act::Confirm);
    settle(app);
}

fn top(app: &App) -> &Mode {
    app.stack.last().expect("something on screen")
}

fn frame(app: &App) -> Option<String> {
    match top(app) {
        Mode::Talk(t) => t.frame().map(String::from),
        _ => None,
    }
}

fn in_story_creator(app: &App) -> bool {
    matches!(top(app), Mode::Create(c) if c.in_story())
}

fn hero(app: &App) -> &code2quest::game::Character {
    app.session.as_ref().unwrap().g.hero()
}

fn new_game(app: &mut App) {
    assert!(matches!(top(app), Mode::Title(_)));
    app.press(Act::Confirm);
    settle(app);
}

#[test]
fn check_reports_unknown_frames_lone_captions_and_portraits() {
    assert!(errors(|_, t| t).is_empty(), "{:?}", errors(|_, t| t));
    let scene = |from: &'static str, to: &'static str| {
        move |p: &str, t: String| {
            if p == "data/scenes/zz_story.toml" {
                t.replacen(from, to, 1)
            } else {
                t
            }
        }
    };
    let e = errors(scene("frame = \"t_two\"", "frame = \"t_three\""));
    assert!(
        e.iter()
            .any(|m| m == "scene zz_open: node c: unknown frame t_three in assets/story.toml"),
        "{e:?}"
    );
    // There is no portrait to name: a node shows its speaker's face, as in any dialogue,
    // or with `portrait = false` only their name.
    let e = errors(scene(
        "speaker = \"hal\"\nsay = [[\"Look",
        "speaker = \"hal\"\nportrait = \"granny\"\nsay = [[\"Look",
    ));
    assert!(e.iter().any(|m| m.contains("expected a boolean")), "{e:?}");
    for yes_or_no in ["true", "false"] {
        let e = errors(move |p: &str, t: String| {
            if p == "data/scenes/zz_story.toml" {
                t.replacen(
                    "speaker = \"hal\"\nsay = [[\"Look",
                    &format!("speaker = \"hal\"\nportrait = {yes_or_no}\nsay = [[\"Look"),
                    1,
                )
            } else {
                t
            }
        });
        assert!(e.is_empty(), "portrait = {yes_or_no}: {e:?}");
    }
    let e = errors(scene(
        "say = [[\"Years",
        "caption = \"Later\"\nsay = [[\"Years",
    ));
    assert!(
        e.iter()
            .any(|m| m.contains("node e: a caption needs a frame to sit on")),
        "{e:?}"
    );
    let e = errors(scene("do = [\"create:look\"]", "do = [\"create:hair\"]"));
    assert!(
        e.iter()
            .any(|m| m.contains("must be create:name, create:look or create:class")),
        "{e:?}"
    );
    // A frame where nothing moves.
    let e = errors(|p, t| {
        if p == "assets/story.toml" {
            t.replace("frame_ms = 500", "")
        } else {
            t
        }
    });
    assert!(
        e.iter().any(|m| m.contains("frame t_one: nothing moves")),
        "{e:?}"
    );
}

#[test]
fn a_new_game_without_create_in_its_opening_starts_with_the_creator() {
    // The real opening, with its questions turned into plain flags.
    let mut app = app_with(|p, t| {
        if p == "data/scenes/prologue.toml" {
            t.replace("\"create:", "\"set:asked_")
        } else {
            t
        }
    });
    assert!(!app.ctx.content.opening_creates_hero());
    new_game(&mut app);
    assert!(matches!(top(&app), Mode::Create(c) if !c.in_story()));
    assert!(app.session.is_none(), "no game until the creator is done");
}

#[test]
fn the_opening_makes_the_hero_inside_its_frames() {
    let mut app = story_app();
    assert!(app.ctx.content.opening_creates_hero());
    new_game(&mut app);
    // The game began at once, on the first frame.
    assert!(app.session.is_some());
    assert_eq!(frame(&app).as_deref(), Some("t_one"));
    assert!(matches!(top(&app), Mode::Talk(t) if t.full_screen()));
    // The first line, then the name over the same frame.
    next(&mut app);
    assert!(in_story_creator(&app), "the name is asked");
    // Esc has nothing to go back to.
    app.key(KeyEvent::from(KeyCode::Esc));
    assert!(in_story_creator(&app));
    for _ in 0..4 {
        app.key(KeyEvent::from(KeyCode::Backspace));
    }
    for c in "Ilka".chars() {
        app.key(KeyEvent::from(KeyCode::Char(c)));
    }
    app.key(KeyEvent::from(KeyCode::Enter));
    settle(&mut app);
    assert_eq!(hero(&app).name, "Ilka");
    assert_eq!(frame(&app).as_deref(), Some("t_one"));
    assert_eq!(code2quest::app::demo::said(&app), "Ilka. A good name.");
    // The next frame, then the look.
    next(&mut app);
    assert_eq!(frame(&app).as_deref(), Some("t_two"));
    let before = hero(&app).recolor.clone();
    next(&mut app);
    assert!(in_story_creator(&app), "the look is asked");
    app.press(Act::Right);
    app.press(Act::Confirm);
    settle(&mut app);
    assert_ne!(hero(&app).recolor, before, "the look is the hero's");
    let look = hero(&app).recolor.clone();
    // The caption's node, then the class with its origin and talents.
    assert_eq!(frame(&app).as_deref(), Some("t_two"));
    next(&mut app);
    assert!(in_story_creator(&app), "the class is asked");
    let second = app.ctx.content.classes[1].id.clone();
    app.press(Act::Down);
    for _ in 0..3 {
        assert!(in_story_creator(&app));
        app.press(Act::Confirm);
        settle(&mut app);
    }
    let h = hero(&app);
    assert_eq!(
        (h.name.as_str(), h.class.as_str()),
        ("Ilka", second.as_str())
    );
    // The hair follows the class unless the player picked one; the rest of the look stays.
    assert_eq!(h.recolor.len(), look.len());
    // The last node has no frame: through black, the map shows under the box again.
    assert_eq!(frame(&app).as_deref(), Some("t_two"), "still going dark");
    through_black(&mut app);
    assert_eq!(frame(&app), None);
    assert!(matches!(top(&app), Mode::Talk(t) if !t.full_screen()));
}

/// Draw the screen at `w` x `h` the way the page does, and return its pictures.
fn layers(app: &mut App, w: u32, h: u32) -> (u16, u16, Vec<Layer>) {
    let (cols, rows, scale) = grid_for(w, h, 100, 0);
    let s = u32::from(scale);
    app.surface.set_cell_size((6 * s, 12 * s));
    let _ = code2quest::app::demo::render(app, cols, rows);
    (cols, rows, app.surface.take_layers())
}

/// To Hal speaking over t_two, past the name.
fn to_hal_over_t_two(app: &mut App) {
    new_game(app);
    next(app);
    app.key(KeyEvent::from(KeyCode::Enter));
    settle(app);
    next(app);
    assert_eq!(frame(app).as_deref(), Some("t_two"));
}

#[test]
fn a_frame_fills_the_screen_with_the_face_and_words_on_a_band_along_its_bottom() {
    for (w, h, zoom) in [(1920, 1080, 5), (1366, 768, 4)] {
        let mut app = story_app();
        to_hal_over_t_two(&mut app);
        // Past the dissolve.
        for _ in 0..18 {
            app.tick();
        }
        let (cols, rows, ls) = layers(&mut app, w, h);
        // The frame first, over every cell, at the stage's zoom; nothing of the map.
        let first = &ls[0];
        assert_eq!((first.area.width, first.area.height), (cols, rows));
        assert_eq!(first.zoom, zoom, "{w}");
        assert_eq!(
            ls.iter().filter(|l| l.area == first.area).count(),
            1,
            "only one picture over the whole screen: {:?}",
            ls.iter().map(|l| (l.area, l.zoom)).collect::<Vec<_>>()
        );
        // Then Hal's face, as large as in any dialogue, and his words after it, both on
        // the bottom quarter.
        let rest: Vec<_> = ls[1..].iter().map(|l| l.area).collect();
        assert_eq!(rest.len(), 2, "{w}: the face and the words: {rest:?}");
        let (face, words) = (rest[0], rest[1]);
        let pw = if rows >= 30 { 16 } else { 8 };
        assert!(face.width <= pw && face.height <= pw / 2, "{w}: {face:?}");
        assert!(words.x >= face.right() + 2, "{w}: {face:?} {words:?}");
        for r in [face, words] {
            assert!(r.y >= rows * 70 / 100 && r.bottom() <= rows, "{w}: {r:?}");
        }
        // The band darkens the frame under it, and above it the frame is as drawn.
        let c = &first.canvas;
        let sx = (c.width as i32 - 384) / 2;
        let sy = (c.height as i32 - 216) / 2;
        let plain = {
            let mut c2 = code2quest::render::Canvas::new(c.width, c.height, code2quest::ui::INK);
            let def = app.ctx.art.story.as_ref().unwrap().frame("t_two").unwrap();
            def.draw(&app.ctx.art, &mut c2, 0, true);
            c2
        };
        let dark = |p: code2quest::render::Rgb| u32::from(p.0) + u32::from(p.1) + u32::from(p.2);
        let (x, y) = ((sx + 300) as usize, (sy + 190) as usize);
        assert!(
            dark(c.get(x, y)) < dark(plain.get(x, y)),
            "{w}: the band is darker than the frame"
        );
        let (x, y) = ((sx + 300) as usize, (sy + 100) as usize);
        assert_eq!(
            c.get(x, y),
            plain.get(x, y),
            "{w}: above it the frame is as drawn"
        );
    }
}

#[test]
fn a_long_line_over_a_frame_fills_the_band() {
    // The band runs the width of the screen: a step takes as many words as three lines of
    // it hold, more than three lines of a fixed 36, every word whole and in order.
    const LONG: &str = "The river was higher than anyone could remember, and the miller \
        swore that the old stones under the bridge had begun to hum at night, low and \
        steady, like someone counting in a language nobody in the valley had ever learned.";
    let scene = format!(
        "\n[[scene]]\nid = \"zz_long\"\nstart = \"a\"\n\n[scene.nodes.a]\nframe = \"t_one\"\nsay = [[\"{LONG}\"]]\n"
    );
    let words: Vec<&str> = LONG.split_whitespace().collect();
    for (w, h) in [(1920, 1080), (1366, 768)] {
        let mut app = app_with(|p, t| {
            if p == "data/scenes/zz_story.toml" {
                t + &scene
            } else {
                t
            }
        });
        let talk = code2quest::app::talk::Talk::scene(&mut app, "zz_long");
        app.stack.push(Mode::Talk(Box::new(talk)));
        let _ = layers(&mut app, w, h);
        for _ in 0..300 {
            app.tick();
        }
        let _ = layers(&mut app, w, h);
        let step = match top(&app) {
            Mode::Talk(t) => t.page(),
            _ => panic!("{w}: the scene is not on screen"),
        };
        let got: Vec<&str> = step.split_whitespace().collect();
        assert!(
            step.chars().count() > 3 * 37,
            "{w}: the step stops short of the band's edge: {step:?}"
        );
        assert_eq!(got, words[..got.len()], "{w}: whole words, in order");
    }
}

#[test]
fn a_caption_sits_in_the_middle_and_narration_has_no_face() {
    let mut app = story_app();
    to_hal_over_t_two(&mut app);
    // Through the look, to the caption's node.
    next(&mut app);
    app.press(Act::Confirm);
    settle(&mut app);
    let (cols, rows, ls) = layers(&mut app, 1920, 1080);
    let fine: Vec<_> = ls[1..].iter().map(|l| l.area).collect();
    assert_eq!(fine.len(), 2, "the words and the caption: {fine:?}");
    let caption = fine.iter().find(|r| r.y < rows / 2).expect("a caption");
    assert!(caption.y > rows / 4, "{caption:?}");
    assert!(
        caption.x <= 1 && caption.width + 2 >= cols,
        "across the screen: {caption:?}"
    );
    let words = fine.iter().find(|r| r.y > rows / 2).expect("the words");
    assert!(words.x < cols / 4, "no face: the words start further left");
}

#[test]
fn a_node_without_its_portrait_shows_the_words_and_no_face() {
    // Hal over t_two, with portrait = false: his words, starting where narration does.
    let mut app = app_with(|p, t| match p {
        "data/start.toml" => t.replace("scene = \"intro\"", "scene = \"zz_open\""),
        "data/scenes/zz_story.toml" => t.replacen(
            "speaker = \"hal\"\nsay = [[\"Look",
            "speaker = \"hal\"\nportrait = false\nsay = [[\"Look",
            1,
        ),
        _ => t,
    });
    to_hal_over_t_two(&mut app);
    for _ in 0..18 {
        app.tick();
    }
    let (cols, _, ls) = layers(&mut app, 1920, 1080);
    let rest: Vec<_> = ls[1..].iter().map(|l| l.area).collect();
    assert_eq!(rest.len(), 1, "the words alone: {rest:?}");
    assert!(rest[0].x < cols / 4, "no face before them: {rest:?}");
}

#[test]
fn a_new_frame_dissolves_in_unless_animations_are_reduced() {
    for effects in [true, false] {
        let mut app = story_app();
        app.ctx.settings.effects = effects;
        to_hal_over_t_two(&mut app);
        // t_two on its own, which does not change with time.
        let (_, _, now) = layers(&mut app, 1920, 1080);
        let alone = {
            let c = &now[0].canvas;
            let mut out = code2quest::render::Canvas::new(c.width, c.height, code2quest::ui::INK);
            let def = app.ctx.art.story.as_ref().unwrap().frame("t_two").unwrap();
            def.draw(&app.ctx.art, &mut out, 0, true);
            out
        };
        let row =
            |c: &code2quest::render::Canvas| (0..c.width).map(|x| c.get(x, 20)).collect::<Vec<_>>();
        if effects {
            assert_ne!(
                row(&now[0].canvas),
                row(&alone),
                "mid-dissolve, t_one still shows"
            );
        } else {
            assert_eq!(row(&now[0].canvas), row(&alone), "a hard cut");
        }
        for _ in 0..18 {
            app.tick();
        }
        let (_, _, later) = layers(&mut app, 1920, 1080);
        assert_eq!(row(&later[0].canvas), row(&alone), "then t_two alone");
    }
}

#[test]
fn a_note_waits_for_the_frames_to_end() {
    let mut app = story_app();
    new_game(&mut app);
    app.toast("A caravan came up the road.");
    let shows = |app: &mut App| {
        let buf = code2quest::app::demo::render(app, 160, 45);
        code2quest::app::demo::text(&buf).contains("A caravan came up the road.")
    };
    // Over the frames, long past the time a note stays up, it does not show.
    for _ in 0..300 {
        app.tick();
    }
    assert!(!shows(&mut app), "no note over a frame");
    // Through the name, the look and the class to the last node, which has no frame.
    next(&mut app);
    app.key(KeyEvent::from(KeyCode::Enter));
    settle(&mut app);
    next(&mut app);
    next(&mut app);
    app.press(Act::Confirm);
    settle(&mut app);
    next(&mut app);
    for _ in 0..3 {
        app.press(Act::Confirm);
        settle(&mut app);
    }
    assert!(!shows(&mut app), "nor while the screen goes dark");
    through_black(&mut app);
    assert_eq!(frame(&app), None);
    assert!(shows(&mut app), "the note shows once the map is back");
    // And then goes, as any note does.
    for _ in 0..300 {
        app.tick();
    }
    assert!(!shows(&mut app));
}
