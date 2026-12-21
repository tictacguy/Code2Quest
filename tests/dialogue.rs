//! The dialogue box: words in short steps, broken between words and never full to the edge,
//! twice the size of the interface text where the box has the room, and each step moves on
//! only with Enter.

use code2quest::app::talk::{PAGE_CHARS, PAGE_LINES, pages};
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::input::Act;
use code2quest::render::surface::HOLE;

const LONG: &str = "The river was higher than anyone could remember, and the miller swore \
     that the old stones under the bridge had begun to hum at night, low and steady, like \
     someone counting in a language nobody in the valley had ever learned.";

fn talking(text: &str) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.show_lines(vec![text.to_string()]);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    for _ in 0..300 {
        app.tick();
    }
    app
}

fn page(app: &App) -> String {
    match app.stack.last() {
        Some(Mode::Talk(t)) => t.page(),
        _ => String::new(),
    }
}

#[test]
fn a_long_line_comes_in_short_steps_broken_between_words() {
    let steps = pages(LONG);
    assert!(steps.len() >= 2, "{steps:?}");
    let words: Vec<&str> = LONG.split_whitespace().collect();
    let mut again = Vec::new();
    for step in &steps {
        let lines: Vec<&str> = step.split('\n').collect();
        assert!(lines.len() <= PAGE_LINES, "{step:?}");
        for l in lines {
            assert!(l.chars().count() <= PAGE_CHARS, "{l:?}");
            again.extend(l.split_whitespace());
        }
    }
    assert_eq!(again, words, "every word whole, in order");
    // A word longer than a line is cut, and a short line stays one step.
    assert_eq!(
        pages(&"x".repeat(PAGE_CHARS + 4)),
        vec![format!("{}\nxxxx", "x".repeat(PAGE_CHARS))]
    );
    assert_eq!(pages("Hello."), vec!["Hello.".to_string()]);
}

#[test]
fn each_step_moves_on_only_with_enter() {
    let mut app = talking(LONG);
    let steps = pages(LONG);
    assert_eq!(page(&app), steps[0].replace('\n', " "));
    // Esc does not skip it.
    app.press(Act::Cancel);
    assert_eq!(page(&app), steps[0].replace('\n', " "));
    for want in &steps[1..] {
        app.press(Act::Confirm);
        assert_eq!(page(&app), want.replace('\n', " "));
        // Enter while it is still being written shows it whole; the next one moves on.
        app.press(Act::Confirm);
    }
    app.press(Act::Cancel);
    assert!(
        matches!(app.stack.last(), Some(Mode::Talk(_))),
        "Esc does not close it either"
    );
    app.press(Act::Confirm);
    assert!(
        !matches!(app.stack.last(), Some(Mode::Talk(_))),
        "the last Enter closes it"
    );
}

#[test]
fn the_words_are_twice_the_size_where_the_box_has_room() {
    let app = talking("Hello there, traveller.");
    // 1366x768 and 1920x1080: the words are an image over the box.
    for (w, h) in [(227, 64), (160, 45)] {
        let buf = demo::render(&app, w, h);
        let text = demo::text(&buf);
        assert!(!text.contains("Hello there"), "{w}x{h}: drawn as cells");
        let holes = buf.content().iter().filter(|c| c.symbol() == HOLE).count();
        assert!(
            holes > 2 * PAGE_CHARS * 2 * PAGE_LINES,
            "{w}x{h}: {holes} cells of image"
        );
    }
    // A small terminal keeps them as text.
    let text = demo::text(&demo::render(&app, 80, 24));
    assert!(text.contains("Hello there, traveller."), "{text}");
}
