//! The dialogue box: words in short steps of three lines, broken between words and as wide
//! as the box, twice the size of the interface text where the box has the room, and each
//! step moves on only with Enter.

use code2quest::app::talk::{PAGE_CHARS, PAGE_LINES, pages};
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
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
    let steps = pages(LONG, PAGE_CHARS);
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
        pages(&"x".repeat(PAGE_CHARS + 4), PAGE_CHARS),
        vec![format!("{}\nxxxx", "x".repeat(PAGE_CHARS))]
    );
    assert_eq!(pages("Hello.", PAGE_CHARS), vec!["Hello.".to_string()]);
}

#[test]
fn each_step_moves_on_only_with_enter() {
    let mut app = talking(LONG);
    let steps = pages(LONG, PAGE_CHARS);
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

#[test]
fn the_words_fill_the_box_from_edge_to_edge() {
    // 1366x768 and 1920x1080, where the words are twice the size and the box is 94 cells
    // inside (46 characters a line), and a small terminal, where they are text in a box
    // 78 cells inside. Each step holds as many words as three lines of the box take, more
    // than three lines of a fixed 36, and every word comes once, whole and in order.
    let words: Vec<&str> = LONG.split_whitespace().collect();
    for (w, h) in [(227, 64), (160, 45), (80, 24)] {
        let mut app = talking(LONG);
        let mut seen: Vec<String> = Vec::new();
        for n in 0.. {
            assert!(n < 20, "{w}x{h}: the line never ends");
            // Drawn once to take the box's measure, written out, and drawn again.
            let _ = demo::render(&app, w, h);
            for _ in 0..300 {
                app.tick();
            }
            let buf = demo::render(&app, w, h);
            let step = page(&app);
            if n == 0 {
                assert!(
                    step.chars().count() > PAGE_LINES * (PAGE_CHARS + 1),
                    "{w}x{h}: the first step stops short of the box's edge: {step:?}"
                );
            }
            if w == 80 {
                // As text: every word of the step on the screen whole, none cut at the edge.
                let cells = demo::text(&buf);
                let on_screen: Vec<&str> = cells
                    .split(|c: char| c.is_whitespace() || c == '│')
                    .collect();
                for word in step.split_whitespace() {
                    assert!(on_screen.contains(&word), "{w}x{h}: {word:?} cut:\n{cells}");
                }
            }
            seen.extend(step.split_whitespace().map(String::from));
            app.press(Act::Confirm);
            if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
                break;
            }
        }
        assert_eq!(seen, words, "{w}x{h}: every word once, in order");
    }
}

#[test]
fn a_box_that_changes_width_mid_line_loses_and_repeats_no_word() {
    // A window made narrower and wider again between steps, as a browser or a terminal
    // may be: the next step starts where the last one stopped, at the new width.
    let words: Vec<&str> = LONG.split_whitespace().collect();
    for sizes in [[(227, 64), (80, 24)], [(80, 24), (227, 64)]] {
        let mut app = talking(LONG);
        let mut seen: Vec<String> = Vec::new();
        for n in 0.. {
            assert!(n < 20, "{sizes:?}: the line never ends");
            let (w, h) = sizes[n % 2];
            let _ = demo::render(&app, w, h);
            for _ in 0..300 {
                app.tick();
            }
            let _ = demo::render(&app, w, h);
            seen.extend(page(&app).split_whitespace().map(String::from));
            app.press(Act::Confirm);
            if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
                break;
            }
        }
        assert_eq!(seen, words, "{sizes:?}: every word once, in order");
    }
}

/// Enter until no dialogue is left on the stack; how many presses it took. In a battle, now and
/// then on Defend, the last command: a boss may have stolen Fight.
fn enter_until_closed(app: &mut App, limit: usize) -> Option<usize> {
    for n in 0..limit {
        let q = std::mem::take(&mut app.queue);
        app.stack.extend(q);
        if !app.stack.iter().any(|m| matches!(m, Mode::Talk(_))) {
            return Some(n);
        }
        if n % 8 == 7 && matches!(app.stack.last(), Some(Mode::Battle(_))) {
            for _ in 0..3 {
                app.press(Act::Down);
            }
        }
        // The key itself: a name asked inside the opening takes typed text, and only Enter
        // closes it.
        app.key(KeyEvent::from(KeyCode::Enter));
        for _ in 0..3 {
            app.tick();
        }
    }
    None
}

#[test]
fn enter_always_closes_the_last_step_of_every_scene() {
    let ids: Vec<String> = demo::village(Ctx::boot(None).expect("content loads"))
        .ctx
        .content
        .scenes
        .keys()
        .cloned()
        .collect();
    assert!(!ids.is_empty());
    for id in ids {
        let mut app = demo::village(Ctx::boot(None).expect("content loads"));
        // Opened from a window, as a menu or a shop may do.
        let m = code2quest::app::menu::Menu::main(&app);
        app.stack.push(Mode::Menu(Box::new(m)));
        let t = code2quest::app::talk::Talk::scene(&mut app, &id);
        app.stack.push(Mode::Talk(Box::new(t)));
        assert!(
            enter_until_closed(&mut app, 2000).is_some(),
            "scene {id}: Enter alone never closes it"
        );
    }
}

#[test]
fn enter_closes_a_dialogue_opened_over_a_shop_the_inn_or_the_baths() {
    use code2quest::app::town::{Prompt, Shop};
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let shop = app
        .ctx
        .content
        .shops
        .keys()
        .next()
        .cloned()
        .expect("a shop");
    let s = Shop::new(&app, &shop);
    app.stack.push(Mode::Shop(Box::new(s)));
    app.show_lines(vec![LONG.to_string()]);
    assert_eq!(
        enter_until_closed(&mut app, 50),
        Some(2 * pages(LONG, PAGE_CHARS).len())
    );
    assert!(
        matches!(app.stack.last(), Some(Mode::Shop(_))),
        "back in the shop"
    );

    // The inn and the baths answer with a line in place of their box.
    for prompt in [Prompt::inn(&app, 0), Prompt::chapel(&app, 0)] {
        app.stack.truncate(1);
        app.stack.push(Mode::Prompt(prompt));
        app.press(Act::Confirm);
        assert!(
            matches!(app.stack.last(), Some(Mode::Talk(_))),
            "the box answers with a line"
        );
        assert!(enter_until_closed(&mut app, 2000).is_some());
        assert!(
            matches!(app.stack.last(), Some(Mode::Explore)),
            "back on the map"
        );
    }
}
