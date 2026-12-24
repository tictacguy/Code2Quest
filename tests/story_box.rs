//! The box over the opening's frames is one: as tall and as low for the hero's name, look,
//! class, origin and talents as for the words, in every language and on every screen down to
//! the smallest. Where it cannot hold a list or what a choice means, the list scrolls, with
//! arrows, and the words turn their pages.

use code2quest::app::{App, Ctx, MIN_SIZE, Mode, demo};
use code2quest::content::Attr;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::render::surface::Layer;
use code2quest::render::{Canvas, font, png, story};
use code2quest::ui;
use code2quest::web::proto::grid_for;

/// The row of the stage every band starts at.
const BAND: i32 = 160;
/// A cell drawn on with something that is not a letter: an arrow, a key.
const DRAWN: char = '\u{fffd}';

fn sizes() -> Vec<(u16, u16, u16)> {
    let mut all = vec![(MIN_SIZE.0, MIN_SIZE.1, 1), (100, 30, 1)];
    for (w, h) in [(844, 390), (1366, 768), (1536, 864), (1920, 1080)] {
        let (c, r, s) = grid_for(w, h, 100, 0);
        all.push((c, r, u16::from(s)));
    }
    all
}

fn tick(app: &mut App, n: usize) {
    for _ in 0..n {
        app.tick();
    }
}

fn creating(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Create(c)) if c.in_story())
}

/// The frame of the story on screen.
fn frame(app: &App) -> Option<String> {
    app.stack.iter().rev().find_map(|m| match m {
        Mode::Talk(t) => t.frame().map(String::from),
        _ => None,
    })
}

/// A new game in `lang`, past the prelude, with nothing moving in the frames.
fn opening(lang: &str) -> App {
    let mut ctx = Ctx::boot(None).expect("content");
    let mut settings = ctx.settings.clone();
    settings.language = lang.into();
    settings.effects = false;
    ctx.set_settings(settings);
    let mut app = App::new(ctx);
    tick(&mut app, 30);
    app.press(Act::Confirm);
    tick(&mut app, 3);
    app.press(Act::Confirm);
    tick(&mut app, 30);
    app
}

/// Read on to the next time the opening asks for something; false if it is over.
fn to_creator(app: &mut App) -> bool {
    for _ in 0..80 {
        if creating(app) {
            return true;
        }
        if frame(app).is_none() {
            return false;
        }
        tick(app, 120);
        app.press(Act::Confirm);
        tick(app, 20);
    }
    panic!("the opening never ends");
}

fn layers(app: &mut App, (cols, rows, scale): (u16, u16, u16)) -> Vec<Layer> {
    let s = u32::from(scale);
    app.surface
        .set_cell_size((png::CW as u32 * s, png::CH as u32 * s));
    let _ = demo::render(app, cols, rows);
    app.surface.take_layers()
}

/// The first row of the stage darker than the frame is drawn, counted from where the stage is
/// when it is not lifted: where the band starts on the screen.
fn band_top(app: &App, ls: &[Layer]) -> i32 {
    let c = &ls[0].canvas;
    let id = frame(app).expect("a frame");
    let def = app.ctx.art.story.as_ref().unwrap().frame(&id).unwrap();
    let top = (0..24)
        .map(|lift| {
            let cut = 2 * lift;
            let mut plain = Canvas::new(c.width, c.height + cut, ui::INK);
            def.draw(&app.ctx.art, &mut plain, 0, true);
            (0..c.height)
                .take_while(|&y| (0..c.width).all(|x| c.get(x, y) == plain.get(x, y + cut)))
                .count()
        })
        .max()
        .unwrap();
    top as i32 - (c.height as i32 - story::STAGE_H) / 2
}

/// The letters on a picture of cells, one string a row.
fn read(c: &Canvas) -> Vec<String> {
    let inks = [ui::TEXT, ui::LEMON, ui::GREEN, ui::RUNE, ui::DIM];
    let letters: Vec<(char, [u8; 8])> = ('!'..='~')
        .chain("àèéìòùÀÈÉÌÒÙ·◂▸’…".chars())
        .filter_map(|ch| {
            let rows = font::glyph(ch)?;
            let bits = rows.map(|r| {
                r.chars()
                    .enumerate()
                    .fold(0, |m, (x, b)| m | u8::from(b == '#') << x)
            });
            Some((ch, bits))
        })
        .collect();
    (0..c.height / png::CH)
        .map(|row| {
            (0..c.width / png::CW)
                .map(|col| {
                    let mut bits = [0u8; 8];
                    for (y, b) in bits.iter_mut().enumerate() {
                        for x in 0..png::CW {
                            let p = c.get(col * png::CW + x, row * png::CH + 2 + y);
                            *b |= u8::from(inks.contains(&p)) << x;
                        }
                    }
                    if bits == [0; 8] {
                        return ' ';
                    }
                    letters
                        .iter()
                        .find(|(_, l)| *l == bits)
                        .map_or(DRAWN, |(ch, _)| *ch)
                })
                .collect()
        })
        .collect()
}

/// The rows of the hero's making as they read now.
fn text(app: &mut App, size: (u16, u16, u16)) -> Vec<String> {
    read(&layers(app, size).last().expect("the band").canvas)
}

fn find(rows: &[String], what: &str) -> Option<(usize, usize)> {
    rows.iter()
        .enumerate()
        .find_map(|(y, r)| r.find(what).map(|i| (y, r[..i].chars().count())))
}

/// All that is told of a choice, through its pages, from where `start` stands down to the keys.
fn told(app: &mut App, size: (u16, u16, u16), start: &str) -> String {
    let first = text(app, size);
    let (y, x) = find(&first, start).unwrap_or_else(|| panic!("{start}:\n{}", first.join("\n")));
    let mut all: Vec<String> = Vec::new();
    let mut last = Vec::new();
    for _ in 0..60 {
        let rows = text(app, size);
        let page: Vec<String> = rows[y..rows.len() - 1]
            .iter()
            .map(|r| r.chars().skip(x).collect())
            .collect();
        if page != last {
            let mark = page[0].trim_end().rsplit(' ').next().unwrap().to_string();
            let pages = mark
                .split_once('/')
                .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)));
            for (k, l) in page.iter().enumerate() {
                let l = l.trim_end();
                let cut = if k == 0 && pages.is_some() {
                    mark.len()
                } else {
                    0
                };
                all.push(l[..l.len() - cut].trim().to_string());
            }
            last = page;
            if pages.is_none_or(|(a, b)| a == b) {
                return all
                    .join(" ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }
        tick(app, 15);
    }
    panic!("the pages never end: {all:?}");
}

/// The choice under the cursor is in sight, and arrows after the names point to the others:
/// up in the upper half of a cell, down in the lower.
fn chosen(app: &mut App, size: (u16, u16, u16), names: &[String], at: usize, on: &str) {
    let c = layers(app, size).last().unwrap().canvas.clone();
    let rows = read(&c);
    let screen = rows.join("\n");
    let (_, x) = find(&rows, &format!("▸ {}", names[at]))
        .unwrap_or_else(|| panic!("{on}: {} is not in sight\n{screen}", names[at]));
    let list: Vec<String> = rows[..rows.len() - 1]
        .iter()
        .map(|r| r.chars().skip(x + 2).collect())
        .collect();
    let seen = |n: &String| list.iter().any(|r| r.starts_with(n.as_str()));
    let col = x + 2 + names.iter().map(|n| n.chars().count()).max().unwrap();
    let first = list
        .iter()
        .position(|r| names.iter().any(|n| r.starts_with(n.as_str())))
        .unwrap();
    let arrow = |lower: bool| {
        (first * png::CH..list.len() * png::CH)
            .filter(|y| (y % png::CH >= png::CH / 2) == lower)
            .any(|y| (0..png::CW).any(|dx| c.get(col * png::CW + dx, y) == ui::TEXT))
    };
    let (up, down) = (arrow(false), arrow(true));
    assert_eq!(up, !names[..at].iter().all(seen), "{on}: above\n{screen}");
    assert_eq!(down, !names[at..].iter().all(seen), "{on}: below\n{screen}");
}

#[test]
fn the_box_is_as_tall_and_as_low_at_every_step_as_under_the_words() {
    for lang in ["en", "it"] {
        for size in sizes() {
            let mut app = opening(lang);
            let (mut words, mut asked) = (0, 0);
            let mut place = None;
            for _ in 0..200 {
                if frame(&app).is_none() {
                    break;
                }
                tick(&mut app, 20);
                let ls = layers(&mut app, size);
                let at = format!("{lang} {size:?} after {words} pages and {asked} steps");
                assert_eq!(band_top(&app, &ls), BAND, "{at}");
                if creating(&app) {
                    let area = ls.last().unwrap().area;
                    assert_eq!(*place.get_or_insert(area), area, "{at}");
                    assert_eq!(area.bottom(), size.1, "{at}");
                    asked += 1;
                    app.key(KeyEvent::from(KeyCode::Enter));
                } else {
                    words += 1;
                    tick(&mut app, 120);
                    app.press(Act::Confirm);
                }
                tick(&mut app, 20);
            }
            assert_eq!(
                asked, 5,
                "{lang} {size:?}: name, look, class, origin, talents"
            );
            assert!(words > 10, "{lang} {size:?}: {words}");
        }
    }
}

#[test]
fn every_choice_can_be_reached_and_read() {
    for lang in ["en", "it"] {
        for size in sizes() {
            let mut app = opening(lang);
            let c = app.ctx.content.clone();
            let confirm = if lang == "en" { "confirm" } else { "conferma" };
            // The last key's word is whole: the words of the keys stand between cells.
            let keys = |app: &mut App, on: &str| {
                let c = layers(app, size).last().unwrap().canvas.clone();
                let whole = (0..png::CW).any(|dx| {
                    let mut row = Canvas::new(c.width - dx, png::CH, ui::INK);
                    for y in 0..png::CH {
                        for x in 0..row.width {
                            let p = c.get(x + dx, c.height - png::CH + y);
                            row.set(x as i32, y as i32, p);
                        }
                    }
                    read(&row)[0].contains(confirm)
                });
                assert!(whole, "{on}: the keys run off the band");
            };
            let on = |step: &str| format!("{lang} {size:?} {step}");
            let next = |app: &mut App| {
                app.key(KeyEvent::from(KeyCode::Enter));
                tick(app, 20);
                assert!(to_creator(app));
                tick(app, 20);
            };

            assert!(to_creator(&mut app));
            keys(&mut app, &on("name"));
            let ask = if lang == "en" {
                "What is your name"
            } else {
                "Come ti chiami"
            };
            assert!(find(&text(&mut app, size), ask).is_some(), "{}", on("name"));

            next(&mut app);
            keys(&mut app, &on("look"));
            let mut parts: Vec<&str> = Vec::new();
            for a in &c.appearances {
                if !parts.contains(&a.part.as_str()) {
                    parts.push(&a.part);
                }
            }
            for part in &parts {
                // Each part under the cursor with its own choices beside it.
                for a in c.appearances.iter().filter(|a| a.part == *part) {
                    let rows = text(&mut app, size);
                    let row = rows.iter().find(|r| r.contains('▸') && r.contains(&a.name));
                    assert!(row.is_some(), "{}: {}", on("look"), rows.join("\n"));
                    app.press(Act::Right);
                }
                app.press(Act::Down);
            }

            next(&mut app);
            keys(&mut app, &on("class"));
            let names: Vec<String> = c.classes.iter().map(|k| k.name.clone()).collect();
            for _ in 0..names.len() {
                let rows = text(&mut app, size);
                let at = (0..names.len())
                    .find(|&i| find(&rows, &format!("▸ {}", names[i])).is_some())
                    .unwrap_or_else(|| panic!("{}: {}", on("class"), rows.join("\n")));
                chosen(&mut app, size, &names, at, &on("class"));
                let class = &c.classes[at];
                let all = told(&mut app, size, &class.role);
                let mut want = vec![class.role.clone(), class.description.clone()];
                want.extend(Attr::ALL.map(|a| format!("{} {}", a.short(), class.base.get(a))));
                want.extend(class.runes.iter().map(|r| c.rune(r).unwrap().name.clone()));
                for w in want {
                    assert!(all.contains(&w), "{}: {w} is not in {all}", on("class"));
                }
                app.press(Act::Down);
            }

            next(&mut app);
            keys(&mut app, &on("origin"));
            let names: Vec<String> = c.backgrounds.iter().map(|b| b.name.clone()).collect();
            for (i, b) in c.backgrounds.iter().enumerate() {
                chosen(&mut app, size, &names, i, &on("origin"));
                let start = b.description.split(' ').next().unwrap();
                let all = told(&mut app, size, start);
                let mut want = vec![b.description.clone()];
                want.extend(b.item.iter().map(|i| c.item(i).name.clone()));
                for a in Attr::ALL.iter().filter(|a| b.bonus.get(**a) != 0) {
                    want.push(format!("{} {:+}", a.short(), b.bonus.get(*a)));
                }
                for w in want {
                    assert!(all.contains(&w), "{}: {w} is not in {all}", on("origin"));
                }
                app.press(Act::Down);
            }

            next(&mut app);
            keys(&mut app, &on("talents"));
            let names: Vec<String> = Attr::ALL.iter().map(|a| a.long().to_string()).collect();
            for (i, a) in Attr::ALL.iter().enumerate() {
                chosen(&mut app, size, &names, i, &on("talents"));
                let start: String = a.about().split_inclusive(' ').take(1).collect();
                let all = told(&mut app, size, start.trim());
                assert!(all.contains(a.about()), "{}: {all}", on("talents"));
                // The point goes to the talent under the cursor, on its own row.
                app.press(Act::Right);
                let rows = text(&mut app, size);
                let row = rows.iter().find(|r| r.contains(&format!("▸ {}", names[i])));
                assert!(row.unwrap().contains("+1"), "{}: {rows:?}", on("talents"));
                app.press(Act::Left);
                app.press(Act::Down);
            }
        }
    }
}
