//! The creator lists the attributes one to a row, each with what it does.

use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::content::Attr;
use code2quest::input::Act;
use code2quest::web::proto::grid_for;

/// The creator on the class step, in `lang`.
fn creator(lang: &str) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    let mut settings = ctx.settings.clone();
    settings.language = lang.into();
    ctx.set_settings(settings);
    let app = demo::screen(ctx, "create");
    assert!(matches!(app.stack.last(), Some(Mode::Create(_))));
    app
}

fn rows(app: &App, cols: u16, rows: u16) -> Vec<String> {
    let buf = demo::render(app, cols, rows);
    (0..rows)
        .map(|y| {
            (0..cols)
                .map(|x| buf[(x, y)].symbol().chars().next().unwrap_or(' '))
                .collect()
        })
        .collect()
}

/// Where `word` starts on `row`, counted in characters.
fn find(row: &str, word: &str) -> Option<usize> {
    row.find(word).map(|i| row[..i].chars().count())
}

/// The characters of `row` from `x`, up to the first gap of two spaces or the window's edge.
fn from(row: &str, x: usize) -> String {
    let rest: String = row.chars().skip(x).take_while(|&c| c != '│').collect();
    rest.split("  ").next().unwrap_or("").trim().to_string()
}

#[test]
fn the_class_step_lists_each_attribute_on_its_own_row_with_what_it_does() {
    let mut english = Vec::new();
    for lang in ["en", "it"] {
        let app = creator(lang);
        // The demo's creator stands on the second class.
        let class = app.ctx.content.classes[1].clone();
        let abouts: Vec<&str> = Attr::ALL.iter().map(|a| a.about()).collect();
        if lang == "en" {
            english = abouts.clone();
        } else {
            for (it, en) in abouts.iter().zip(&english) {
                assert_ne!(it, en, "translated");
            }
        }
        for (w, h) in [(1920, 1080), (1366, 768)] {
            let (cols, rh, _) = grid_for(w, h, 100, 0);
            let screen = rows(&app, cols, rh);
            let at = format!("{lang} {w}");
            // One row each, in a column, top to bottom.
            let mut found = Vec::new();
            for a in Attr::ALL {
                let head = format!("{} ", a.short());
                let (y, x) = screen
                    .iter()
                    .enumerate()
                    .filter_map(|(y, r)| find(r, &head).map(|x| (y, x)))
                    .find(|&(y, x)| {
                        from(&screen[y], x + head.chars().count())
                            .starts_with(&format!("{}", class.base.get(a)))
                    })
                    .unwrap_or_else(|| panic!("{at}: no row for {head}\n{}", screen.join("\n")));
                found.push((a, y, x));
            }
            let x0 = found[0].2;
            assert!(
                found.iter().all(|f| f.2 == x0),
                "{at}: one column: {found:?}"
            );
            assert!(
                found.windows(2).all(|p| p[0].1 < p[1].1),
                "{at}: top to bottom: {found:?}"
            );
            // Beside each, what it does, its words running on under themselves.
            for (k, &(a, y, _)) in found.iter().enumerate() {
                let about = a.about();
                let first = about.split(' ').next().unwrap();
                let px = find(&screen[y], first)
                    .unwrap_or_else(|| panic!("{at}: {first} beside {}: {}", a.short(), screen[y]));
                let end = found.get(k + 1).map_or(y + 4, |f| f.1);
                let words: Vec<String> = (y..end)
                    .map(|r| from(&screen[r], px))
                    .take_while(|t| !t.is_empty())
                    .collect();
                assert_eq!(words.join(" "), about, "{at}");
            }
        }
    }
}

#[test]
fn the_talents_step_says_what_the_chosen_attribute_does() {
    for lang in ["en", "it"] {
        let mut app = creator(lang);
        app.press(Act::Confirm); // the class
        app.press(Act::Confirm); // the origin
        for (k, a) in Attr::ALL.iter().enumerate() {
            if k > 0 {
                app.press(Act::Down);
            }
            let text = demo::text(&demo::render(&app, 160, 45));
            let opening: String = a.about().split(' ').take(4).collect::<Vec<_>>().join(" ");
            assert!(text.contains(&opening), "{lang}: {opening}\n{text}");
            for b in Attr::ALL.iter().filter(|b| *b != a) {
                let other: String = b.about().split(' ').take(4).collect::<Vec<_>>().join(" ");
                assert!(
                    !text.contains(&other),
                    "{lang}: only the chosen one: {other}"
                );
            }
        }
    }
}
