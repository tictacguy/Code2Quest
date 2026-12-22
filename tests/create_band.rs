//! The making of the hero inside the opening's frames: a low band across the bottom of the
//! frame, the picture showing above it and the boy on the beach clear of it, at 1920x1080,
//! at 1280x720 and on a 100x30 terminal; and the
//! scene's words wrapped to the box on a narrow screen instead of cut at its right edge.

use code2quest::app::talk::stage_words;
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::render::{Canvas, png};
use code2quest::web::proto::grid_for;

fn tick(app: &mut App, n: usize) {
    for _ in 0..n {
        app.tick();
    }
}

fn creating(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Create(c)) if c.in_story())
}

/// Through the opening's lines to the next step of the hero's making.
fn to_creator(app: &mut App) {
    for _ in 0..80 {
        if creating(app) {
            return;
        }
        tick(app, 120);
        app.press(Act::Confirm);
        tick(app, 3);
    }
    panic!("the opening never asked for the hero");
}

/// A new game of the real content, on the first step of the hero's making.
fn opening() -> App {
    let mut app = App::new(Ctx::boot(None).expect("content"));
    tick(&mut app, 30);
    app.press(Act::Confirm);
    tick(&mut app, 3);
    to_creator(&mut app);
    app
}

/// The screen as the page shows it, `cols` x `rows` cells of `scale` times the font.
fn shot(app: &mut App, cols: u16, rows: u16, scale: usize) -> Canvas {
    app.surface
        .set_cell_size(((png::CW * scale) as u32, (png::CH * scale) as u32));
    let buf = demo::render(app, cols, rows);
    png::browser_shot(
        &buf,
        &app.surface.take_layers(),
        &app.surface.take_veils(),
        scale,
    )
}

/// How far up `a` shows the picture of `b` (the band lifts the stage behind it if it would
/// cover the figures), and the top of the band in `a`: the first row darker than the same
/// row of `b`, lifted, under the scene's own band or not, after every row above matched or
/// was brighter.
fn band_top(a: &Canvas, b: &Canvas) -> (usize, usize) {
    let same = |ya: usize, yb: usize| (0..a.width).all(|x| a.get(x, ya) == b.get(x, yb));
    let light = |c: &Canvas, y: usize| -> u64 {
        (0..c.width)
            .map(|x| {
                let p = c.get(x, y);
                u64::from(p.0) + u64::from(p.1) + u64::from(p.2)
            })
            .sum()
    };
    let (lift, shared) = (0..b.height)
        .map(|dy| {
            let n = (0..a.height.min(b.height - dy))
                .take_while(|&y| same(y, y + dy))
                .count();
            (dy, n)
        })
        .max_by_key(|&(_, n)| n)
        .unwrap();
    let top = (shared..a.height.min(b.height - lift))
        .find(|&y| light(a, y) < light(b, y + lift))
        .unwrap_or(a.height);
    (lift, top)
}

/// The sizes: 1920x1080 and 1280x720 in the browser, and a 100x30 terminal.
fn sizes() -> [(&'static str, u16, u16, usize, f64); 3] {
    let (c, r, s) = grid_for(1920, 1080, 100, 0);
    let (c7, r7, s7) = grid_for(1280, 720, 100, 0);
    [
        ("1920x1080", c, r, usize::from(s), 0.32),
        ("1280x720", c7, r7, usize::from(s7), 0.32),
        ("100x30", 100, 30, 1, 0.41),
    ]
}

/// The boy with the kite behind the class, the background and the points stands down to
/// this row of the stage (his sprite: 64 rows from row 102).
const BOY_BOTTOM: i64 = 166;

/// The screen row, in pixels, below the stage's row `y` as a scene paints the frame on a
/// screen of `rows` cells `ch` pixels tall: zoomed to cover it, centred.
fn screen_y(y: i64, rows: u16, ch: i64) -> i64 {
    let h = i64::from(rows) * ch;
    let zoom = (h + 215) / 216;
    let canvas = (h + 2 * ch + zoom - 1) / zoom;
    let (sy, oy) = ((canvas - 216) / 2, (h - canvas * zoom) / 2);
    oy + (sy + y) * zoom
}

#[test]
fn each_step_leaves_most_of_the_frame_in_sight() {
    let mut app = opening();
    let mut steps = 0;
    loop {
        for (name, cols, rows, scale, most) in sizes() {
            let with = shot(&mut app, cols, rows, scale);
            // The same moment without the window: the frame as the scene shows it.
            let create = app.stack.pop().unwrap();
            let without = shot(&mut app, cols, rows, scale);
            app.stack.push(create);
            let (lift, top) = band_top(&with, &without);
            let covered = 1.0 - top as f64 / with.height as f64;
            if steps < 2 {
                assert_eq!(lift, 0, "step {steps} at {name}: the stage moved");
            } else {
                // The boy on the beach, lifted with the stage, a row of air above the band.
                let ch = (png::CH * scale) as i64;
                let feet = screen_y(BOY_BOTTOM, rows, ch) - lift as i64;
                assert!(
                    feet + ch <= top as i64,
                    "step {steps} at {name}: the boy reaches row {feet}, the band starts at {top}"
                );
            }
            assert!(
                covered <= most,
                "step {steps} at {name}: the window covers {:.0}% of the screen",
                covered * 100.0
            );
            assert!(covered > 0.1, "step {steps} at {name}: no band drawn");
            // Drawn as pictures on the band, not as the old panel's cells.
            let buf = demo::render(&app, cols, rows);
            let text: String = buf.content().iter().map(|c| c.symbol()).collect();
            assert!(
                !text.contains("A New Traveller"),
                "step {steps} at {name}: the old panel"
            );
        }
        steps += 1;
        // On to the next step: Enter, and through the lines between steps.
        app.key(KeyEvent::from(KeyCode::Enter));
        tick(&mut app, 3);
        if !creating(&app) {
            if app
                .stack
                .iter()
                .any(|m| matches!(m, Mode::Talk(t) if t.frame().is_none()))
            {
                break;
            }
            let more = (0..80).any(|_| {
                if creating(&app) {
                    return true;
                }
                tick(&mut app, 120);
                app.press(Act::Confirm);
                tick(&mut app, 3);
                false
            });
            if !more {
                break;
            }
        }
    }
    assert_eq!(steps, 5, "name, look, class, origin and talents");
}

#[test]
fn a_screen_too_small_for_the_band_keeps_the_panel() {
    let mut app = opening();
    app.surface.set_cell_size((png::CW as u32, png::CH as u32));
    let buf = demo::render(&app, 60, 20);
    let text: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert!(text.contains("A New Traveller"), "{text}");
}

/// A page of the opening as long as a page gets: three lines of up to 36 characters.
const PAGE: &str = "Out there the world is cruel, Wren.\nStorms, wolves, and worse than both.\nStay where the lamp can see you.";

#[test]
fn a_page_keeps_its_own_lines_where_they_fit() {
    let (scale, lines) = stage_words(PAGE, usize::MAX, 72, 6);
    assert_eq!(scale, 2);
    assert_eq!(lines, PAGE.split('\n').collect::<Vec<_>>());
}

#[test]
fn on_a_narrow_box_the_words_wrap_instead_of_running_off() {
    // The words' box on a 100x30 terminal: 65 x 4 beside a speaker's face, 84 x 5 without.
    for (cols, rows) in [(65, 4), (84, 5), (40, 8)] {
        let (scale, lines) = stage_words(PAGE, usize::MAX, cols, rows);
        let scale = scale as usize;
        assert!(lines.len() * scale <= rows, "{cols}x{rows}: {lines:?}");
        for l in &lines {
            assert!(l.chars().count() * scale <= cols, "{cols}x{rows}: {l:?}");
        }
        // Every word is there, in order.
        assert_eq!(
            lines.join(" ").split_whitespace().collect::<Vec<_>>(),
            PAGE.split_whitespace().collect::<Vec<_>>(),
            "{cols}x{rows}"
        );
    }
}

#[test]
fn the_typing_shows_as_many_letters_whatever_the_breaks() {
    // "Out there the world" typed so far: 16 letters.
    let shown = "Out there the world".len();
    let (_, lines) = stage_words(PAGE, shown, 40, 8);
    let letters: usize = lines
        .iter()
        .map(|l| l.chars().filter(|c| !c.is_whitespace()).count())
        .sum();
    assert_eq!(letters, 16);
    assert_eq!(lines.join(" ").trim_end(), "Out there the world");
}
