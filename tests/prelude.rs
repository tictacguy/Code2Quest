//! A new game's prelude: two seconds of black, two lines near the top coming up and going
//! again, then the opening frame out of black, and only then its first words. Any key or a
//! click goes straight to the opening. Loading a game never shows it, and the game played
//! after it is the one played without it.

use code2quest::app::{App, Ctx, FPS, Mode, Session, Settings, demo, menu, title};
use code2quest::assets::Assets;
use code2quest::content::{Content, Prelude};
use code2quest::game::GameState;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::lang::Lang;
use code2quest::render::surface::Layer;
use code2quest::render::{Art, Rgb};
use code2quest::rng::Rng;
use code2quest::ui::{INK, TEXT};
use code2quest::web::proto::grid_for;
use std::path::PathBuf;

const SEED: u64 = 0x5eed_2026;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-{tag}-{}", std::process::id()));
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

/// The game's own files, `edit` applied to each.
fn assets(edit: impl Fn(&str, String) -> String) -> Assets {
    Assets::from_files(
        Assets::embedded()
            .under("", "")
            .map(|(p, t)| (p.to_string(), edit(p, t.to_string())))
            .collect::<Vec<_>>(),
    )
}

fn app_from(a: &Assets) -> App {
    let art = Art::load(a).expect("art loads");
    let content = Content::load(a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, Settings::default(), keys))
}

/// The game as it is.
fn game() -> App {
    app_from(&Assets::embedded())
}

/// The prologue with its prelude table taken out.
fn cut_prelude(text: String) -> String {
    let from = text
        .find("[scene.prelude]")
        .expect("the opening has a prelude");
    let to = from
        + text[from..]
            .find("\n[scene.nodes.")
            .expect("nodes follow it")
        + 1;
    format!("{}{}", &text[..from], &text[to..])
}

/// The game as it was before the prelude: the same opening scene without one.
fn as_before() -> App {
    let a = assets(|p, t| {
        if p == "data/scenes/prologue.toml" {
            cut_prelude(t)
        } else {
            t
        }
    });
    app_from(&a)
}

fn prelude(app: &App) -> Prelude {
    let start = &app.ctx.content.start.scene;
    let scene = &app.ctx.content.scenes[start];
    scene.prelude.clone().expect("the opening has a prelude")
}

fn ticks(ms: u32) -> u64 {
    (u64::from(ms) * FPS + 500) / 1000
}

/// The ticks at which the lines start, are all there, start going and are gone, and at which
/// the scene starts coming out of black and is all there.
fn marks(p: &Prelude) -> [u64; 6] {
    let mut at = 0;
    [
        p.black_ms,
        p.text_in_ms,
        p.text_ms,
        p.text_out_ms,
        p.after_ms,
        p.rise_ms,
    ]
    .map(|ms| {
        at += ticks(ms);
        at
    })
}

fn in_prelude(app: &App) -> bool {
    app.stack
        .iter()
        .chain(&app.queue)
        .any(|m| matches!(m, Mode::Talk(t) if t.in_prelude()))
}

fn frame(app: &App) -> Option<String> {
    match app.stack.last() {
        Some(Mode::Talk(t)) => t.frame().map(String::from),
        _ => None,
    }
}

fn tick(app: &mut App, n: u64) {
    for _ in 0..n {
        app.tick();
    }
}

/// New Game on the title, as the player chooses it.
fn new_game(app: &mut App) {
    assert!(matches!(app.stack.last(), Some(Mode::Title(_))));
    app.press(Act::Confirm);
}

/// A new game takes its seed from the clock: from here on both games are the same one.
fn same_game(a: &mut App, b: &mut App) {
    let mut g = b.session.take().expect("a game").g;
    g.seed = SEED;
    g.rng = Rng::derive(SEED, "main");
    a.session = Some(Session::new(g.clone(), &a.ctx.content));
    b.session = Some(Session::new(g, &b.ctx.content));
}

/// Draw the screen at `w` x `h` the way the page does, and return its pictures.
fn layers(app: &mut App, w: u32, h: u32) -> (u16, u16, Vec<Layer>) {
    let (cols, rows, scale) = grid_for(w, h, 100, 0);
    let s = u32::from(scale);
    app.surface.set_cell_size((6 * s, 12 * s));
    let _ = demo::render(app, cols, rows);
    (cols, rows, app.surface.take_layers())
}

fn brightness(p: Rgb) -> u32 {
    u32::from(p.0) + u32::from(p.1) + u32::from(p.2)
}

fn brightest(l: &Layer) -> u32 {
    l.canvas
        .pixels
        .iter()
        .map(|p| brightness(*p))
        .max()
        .unwrap_or(0)
}

fn all_black(ls: &[Layer]) -> bool {
    ls.iter().all(|l| l.canvas.pixels.iter().all(|p| *p == INK))
}

/// What the player sees and reads, step by step, until the map is theirs: the screen on top,
/// the frame and the words. Every step is played the same way: lines typed out and Enter.
fn play_opening(app: &mut App) -> Vec<String> {
    let mut seen = Vec::new();
    for _ in 0..400 {
        let walking = app.session.as_ref().is_some_and(|s| s.walk.is_some());
        let step = match app.stack.last() {
            Some(Mode::Explore) if !walking && app.queue.is_empty() && !app.closing() => {
                return seen;
            }
            Some(Mode::Explore) => "map".to_string(),
            Some(Mode::Talk(t)) => format!("talk {:?} {}", t.frame(), t.page()),
            Some(Mode::Create(c)) => format!("create in story {}", c.in_story()),
            Some(Mode::Card(c)) => format!("card {}", c.title),
            _ => "other".to_string(),
        };
        seen.push(step);
        match app.stack.last() {
            Some(Mode::Talk(_)) | Some(Mode::Card(_)) => {
                tick(app, 40);
                app.press(Act::Confirm);
            }
            Some(Mode::Create(_)) => app.key(KeyEvent::from(KeyCode::Enter)),
            _ => {}
        }
        tick(app, 4);
    }
    panic!("the opening never handed the map over: {seen:?}");
}

#[test]
fn the_first_line_is_the_stone_on_the_cliff_in_every_language() {
    let assets = Assets::embedded();
    let art = Art::load(&assets).unwrap();
    for lang in [Lang::En, Lang::It] {
        let c = Content::load_lang(&assets, &art, lang).expect("content loads");
        let p = c.scenes[&c.start.scene]
            .prelude
            .clone()
            .expect("the opening has a prelude");
        assert_eq!(p.lines.len(), 2, "{lang:?}: two lines");
        // "A plain grave at the edge of the cliff: \"Jonas Merrow. The sea keeps what it takes.\""
        let at_grave = &c.scenes["grave"].nodes["a"].say[0][0];
        let open = at_grave
            .find(": \"")
            .expect("the words on the grave, quoted");
        let close = at_grave.rfind('"').unwrap();
        let carved = &at_grave[open + 3..close];
        let (name, words) = carved.split_once(". ").expect("a name, then the words");
        assert_eq!(name, "Jonas Merrow", "{lang:?}: {at_grave}");
        assert_eq!(
            p.lines[0], words,
            "{lang:?}: the stone says it, word for word"
        );
    }
}

#[test]
fn black_then_the_lines_near_the_top_then_the_frame_and_only_then_its_words() {
    let mut app = game();
    let p = prelude(&app);
    let [from, full, fade, gone, rise, end] = marks(&p);
    assert_eq!(ticks(p.black_ms), 2 * FPS, "two seconds of black");
    new_game(&mut app);
    assert!(in_prelude(&app), "a new game opens with the prelude");
    let opening = frame(&app).expect("the opening has a frame");
    let played = app.session.as_ref().unwrap().g.play_seconds;
    let mut age = 0;
    let mut to = |app: &mut App, t: u64| {
        tick(app, t - age);
        age = t;
    };

    // Black, nothing else, and the scene waits under it.
    to(&mut app, from / 2);
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    assert_eq!(ls.len(), 1, "no words under the black");
    assert!(all_black(&ls), "only black at first");

    // The lines come up out of the black, near the top, and nothing shows below them.
    to(&mut app, (from + full) / 2);
    let (_, rows, ls) = layers(&mut app, 1920, 1080);
    assert_eq!(ls.len(), 2, "the black and the lines");
    let half = brightest(&ls[1]);
    assert!(
        half > brightness(INK) && half < brightness(TEXT),
        "{half}: coming up"
    );
    to(&mut app, (full + fade) / 2);
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    let lines = &ls[1];
    assert_eq!(brightest(lines), brightness(TEXT), "all there");
    assert!(
        lines.area.y > 0 && lines.area.bottom() <= rows / 2,
        "near the top: {:?}",
        lines.area
    );
    assert!(all_black(&ls[..1]), "on black");
    to(&mut app, (fade + gone) / 2);
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    let going = brightest(&ls[1]);
    assert!(
        going > brightness(INK) && going < brightness(TEXT),
        "{going}: going"
    );

    // Gone, and black for a moment.
    to(&mut app, (gone + rise) / 2);
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    assert!(
        all_black(&ls),
        "black again between the lines and the frame"
    );

    // The frame comes out of black, with no words on it yet.
    to(&mut app, rise + 1);
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    let dark = brightest(&ls[0]);
    to(&mut app, (rise + end) / 2);
    let (cols, rows, ls) = layers(&mut app, 1920, 1080);
    assert_eq!(ls.len(), 1, "only the frame while it comes out of black");
    assert_eq!((ls[0].area.width, ls[0].area.height), (cols, rows));
    let mid = brightest(&ls[0]);
    assert!(dark < mid, "lighter as it goes: {dark} then {mid}");
    assert!(in_prelude(&app));

    // Once it is all there the prelude is over, and the words start.
    to(&mut app, end);
    assert!(!in_prelude(&app), "over after {end} ticks");
    assert_eq!(frame(&app), Some(opening));
    let letters = |l: &Layer| l.canvas.pixels.iter().filter(|p| **p == TEXT).count();
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    assert!(brightest(&ls[0]) > mid);
    assert_eq!(ls.len(), 2, "the frame and the band for the words");
    assert_eq!(letters(&ls[1]), 0, "no letter yet on the tick it ends on");
    to(&mut app, end + 30);
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    assert!(letters(&ls[1]) > 0, "then the words, on the band");
    assert!(!demo::said(&app).is_empty());
    let s = app.session.as_ref().unwrap();
    assert_eq!(
        s.g.play_seconds,
        played + 1,
        "the time played starts with the words"
    );
}

#[test]
fn any_key_or_a_click_goes_straight_to_the_opening_as_it_starts_without_a_prelude() {
    // Skipped at once, the screen is the opening's first, tick for tick.
    let (mut a, mut b) = (game(), as_before());
    new_game(&mut a);
    new_game(&mut b);
    same_game(&mut a, &mut b);
    assert!(in_prelude(&a) && !in_prelude(&b));
    // A key the game has no use for still counts, and so does Enter, held or not.
    a.key(KeyEvent::from(KeyCode::Char('z')));
    assert!(!in_prelude(&a), "any key skips it");
    for t in [0, 1, 15, 60] {
        tick(&mut a, t);
        tick(&mut b, t);
        assert_eq!(frame(&a), frame(&b));
        assert_eq!(demo::said(&a), demo::said(&b));
        assert_eq!(layers(&mut a, 1920, 1080).2, layers(&mut b, 1920, 1080).2);
        assert_eq!(a.session.as_ref().unwrap().g, b.session.as_ref().unwrap().g);
    }
    let kinds = |app: &App| {
        app.stack
            .iter()
            .map(|m| match m {
                Mode::Explore => "map",
                Mode::Talk(_) => "talk",
                Mode::Card(_) => "card",
                _ => "other",
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(&a), kinds(&b));

    // A held key's repeats do not skip it; a click anywhere does, half way through the lines.
    for click in [false, true] {
        let mut app = game();
        new_game(&mut app);
        let full = marks(&prelude(&app))[1];
        tick(&mut app, full);
        let held =
            KeyEvent::new_with_kind(KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Repeat);
        app.key(held);
        assert!(in_prelude(&app), "a repeat is not a key pressed");
        if click {
            let _ = demo::render(&app, 160, 45);
            let _ = app.surface.take_layers();
            app.click(150, 40);
        } else {
            app.press(Act::Cancel);
        }
        assert!(
            !in_prelude(&app),
            "skipped by a {}",
            if click { "click" } else { "key" }
        );
        // On the opening's first line, from its first letter.
        let mut fresh = as_before();
        new_game(&mut fresh);
        assert_eq!(demo::said(&app), demo::said(&fresh));
        tick(&mut app, 1);
        tick(&mut fresh, 1);
        assert_eq!(
            layers(&mut app, 1920, 1080).2.len(),
            layers(&mut fresh, 1920, 1080).2.len()
        );
    }
}

#[test]
fn with_a_fixed_seed_the_prologue_is_the_one_played_without_a_prelude() {
    let (mut a, mut b) = (game(), as_before());
    new_game(&mut a);
    new_game(&mut b);
    same_game(&mut a, &mut b);
    // Watched to the end, without a key.
    let end = marks(&prelude(&a))[5];
    let mut waited = 0;
    while in_prelude(&a) {
        a.tick();
        waited += 1;
        assert!(waited <= end, "the prelude goes on past {end} ticks");
    }
    assert_eq!(waited, end);
    let (seen_a, seen_b) = (play_opening(&mut a), play_opening(&mut b));
    assert!(seen_b.len() > 20, "the whole opening: {seen_b:?}");
    assert_eq!(seen_a, seen_b, "the same steps, frames and words");
    let (ga, gb): (&GameState, &GameState) = (
        &a.session.as_ref().unwrap().g,
        &b.session.as_ref().unwrap().g,
    );
    assert_eq!(ga, gb, "the same game at the end, time played included");
}

#[test]
fn only_a_new_game_has_it_never_a_loaded_one() {
    let dir = TempDir::new("prelude");
    let boot = || App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"));
    let mut app = boot();
    new_game(&mut app);
    assert!(in_prelude(&app), "a new game");
    app.press(Act::Confirm);
    let _ = play_opening(&mut app);
    menu::save_to(&mut app, 1);
    drop(app);

    // Continue on the title, and a slot loaded from the list.
    let mut app = boot();
    assert_eq!(title::Title::entries(&app)[1], "Continue");
    // The cursor starts on Continue.
    app.press(Act::Confirm);
    assert!(app.session.is_some(), "the game loaded");
    for _ in 0..3 {
        assert!(!in_prelude(&app), "no prelude after Continue");
        app.tick();
    }
    let mut app = boot();
    title::load(&mut app, 1).expect("slot 1 loads");
    assert!(!in_prelude(&app), "no prelude after loading a slot");
    assert!(
        !app.queue.iter().any(|m| matches!(m, Mode::Talk(_))),
        "no scene at all"
    );
}

#[test]
fn with_effects_off_the_lines_simply_show_and_the_frame_comes_at_once() {
    let mut app = game();
    app.ctx.settings.effects = false;
    let [from, full, _, _, rise, _] = marks(&prelude(&app));
    new_game(&mut app);
    tick(&mut app, (from + full) / 2);
    let (_, _, ls) = layers(&mut app, 1920, 1080);
    assert_eq!(brightest(&ls[1]), brightness(TEXT), "no fading in");
    tick(&mut app, rise - (from + full) / 2);
    assert!(!in_prelude(&app), "the frame at once");
}

#[test]
fn check_refuses_a_prelude_without_lines_or_too_long() {
    let errors = |from: &'static str, to: &'static str| {
        let a = assets(move |p, t| {
            if p == "data/scenes/prologue.toml" {
                t.replacen(from, to, 1)
            } else {
                t
            }
        });
        let art = Art::load(&a).unwrap();
        Content::load(&a, &art).err().unwrap_or_default()
    };
    let e = errors("lines = [\"The sea", "lines = [] # [\"The sea");
    assert!(
        e.iter()
            .any(|m| m == "scene intro: prelude: give it lines, none empty"),
        "{e:?}"
    );
    let e = errors("text_ms = 4500", "text_ms = 30000");
    assert!(
        e.iter()
            .any(|m| m.starts_with("scene intro: prelude:") && m.contains("at most 20000")),
        "{e:?}"
    );
    // Every timing is written down in the data.
    let e = errors("rise_ms = 1500\n", "");
    assert!(e.iter().any(|m| m.contains("rise_ms")), "{e:?}");
}
