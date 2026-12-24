//! The side panel: its buttons answer a click as their keys do, a click anywhere else does
//! nothing, and on every screen size it keeps the party and the buttons whole.

use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::input::Act;
use ratatui::layout::Rect;

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

fn hits(app: &App, w: u16, h: u16) -> Vec<(Rect, Act)> {
    demo::render(app, w, h);
    app.hits.borrow().clone()
}

fn text(app: &App, w: u16, h: u16) -> String {
    demo::text(&demo::render(app, w, h))
}

#[test]
fn the_buttons_answer_a_click_like_their_keys() {
    let mut app = village();
    let hits = hits(&app, 160, 45);
    let acts: Vec<Act> = hits.iter().map(|h| h.1).collect();
    assert_eq!(acts, [Act::Menu, Act::Map, Act::Journal, Act::Help]);
    for (r, _) in &hits {
        assert!(
            r.x >= 128 && r.right() <= 160,
            "the buttons are in the panel: {r:?}"
        );
    }
    // A click on the map does nothing.
    app.click(40, 20);
    assert!(matches!(app.stack.last(), Some(Mode::Explore)));
    // A click on Menu opens the menu, as Tab does.
    let (menu, _) = hits[0];
    app.click(menu.x + 1, menu.y + 1);
    assert!(
        matches!(app.stack.last(), Some(Mode::Menu(_))),
        "the menu opens"
    );
}

#[test]
fn the_panel_fits_every_height() {
    let app = village();
    for h in [24, 30, 34, 45, 59] {
        let shown = text(&app, 160, h);
        let side: String = shown
            .lines()
            .map(|l| l.chars().skip(128).collect::<String>() + "\n")
            .collect();
        // The demo's four in front: Mira, who can't leave during the chapter, takes the last place.
        for name in ["Wren", "Corvin", "Ilka", "Mira"] {
            assert!(side.contains(name), "{h} rows: {name} is missing\n{side}");
        }
        let buttons = hits(&app, 160, h);
        assert_eq!(buttons.len(), 4, "{h} rows: four buttons\n{side}");
        for (r, _) in buttons {
            assert!(r.bottom() < h, "{h} rows: a button below the frame: {r:?}");
        }
    }
}

#[test]
fn messages_fill_spare_rows_wrapped() {
    let mut app = village();
    let long = "News: grey blight in the barley north of the mill, and the farmers are worried.";
    app.session.as_mut().unwrap().log.push_back(long.into());
    // A tall screen leaves rows between the quest and the map.
    let side: String = text(&app, 160, 59)
        .lines()
        .map(|l| {
            l.chars()
                .skip(129)
                .collect::<String>()
                .trim_end()
                .to_string()
                + "\n"
        })
        .collect();
    assert!(side.contains("News: grey blight in the"), "{side}");
    assert!(
        side.contains("worried."),
        "the message wraps instead of being cut:\n{side}"
    );
}

#[test]
fn the_date_fits_the_panel_in_every_language() {
    use code2quest::game::time::{DAYS_PER_SEASON, GameTime, MINUTES_PER_DAY};
    let mut app = village();
    for code in ["en", "it"] {
        let mut s = app.ctx.settings.clone();
        s.language = code.into();
        app.ctx.set_settings(s);
        // The last week of each season: every weekday with every season, two-digit days.
        let days = (0..4).flat_map(|s| {
            (DAYS_PER_SEASON - 7..DAYS_PER_SEASON).map(move |d| s * DAYS_PER_SEASON + d)
        });
        for day in days {
            let session = app.session.as_mut().unwrap();
            session.g.time = GameTime(day * MINUTES_PER_DAY + 10 * 60);
            let date = session.g.time.short();
            let shown = text(&app, 160, 45);
            assert!(
                shown.lines().any(|l| l.contains(&date)),
                "{code}: {date:?} does not fit the panel"
            );
        }
    }
}

#[test]
fn a_place_name_too_long_for_the_panel_ends_in_an_ellipsis_between_words() {
    // On 80x24 the name stands in full on the status line; the panel's top edge is shorter.
    let mut app = village();
    let mut s = app.ctx.settings.clone();
    s.language = "it".into();
    app.ctx.set_settings(s);
    app.warp("archive_gate", 8, 12);
    let full = "Porta dell'Archivio Sommerso";
    assert_eq!(app.session.as_ref().unwrap().field.name, full);
    let mut cut = 0;
    for (w, h) in [(80, 24), (120, 34), (160, 45), (227, 64)] {
        let shown = text(&app, w, h);
        let line = shown
            .lines()
            .find(|l| l.contains("Porta"))
            .unwrap_or_else(|| panic!("{w}x{h}: no place name in\n{shown}"));
        let from = line.find("Porta").unwrap();
        let name = line[from..]
            .split(['─', '│'])
            .next()
            .and_then(|l| l.split("  ").next())
            .unwrap()
            .trim_end();
        if name != full {
            cut += 1;
            let kept = name
                .strip_suffix('…')
                .unwrap_or_else(|| panic!("{w}x{h}: {name:?} is cut without an ellipsis"));
            assert!(
                full.starts_with(&format!("{kept} ")),
                "{w}x{h}: {name:?} is cut in the middle of a word"
            );
        }
    }
    assert!(cut > 0, "the name is too long somewhere");
}
