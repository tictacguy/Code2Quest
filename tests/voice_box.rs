//! A voice with nobody there (`voice = true` on a node), such as Nilo's in his shell: no name,
//! and a box edged in another colour with words of another colour, so nobody takes it for the
//! narrator. In both languages, in a terminal and at the size of a page.

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::ui::{GOLD, SKY, TEXT, VOICE};
use ratatui::buffer::Buffer;
use ratatui::style::Color;

fn hearing(lang: &str, scene: &str) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    let mut settings = ctx.settings.clone();
    settings.language = lang.into();
    ctx.set_settings(settings);
    let mut app = demo::village(ctx);
    let g = &mut app.session.as_mut().unwrap().g;
    g.party.retain(|c| c.id != "mira");
    g.active.retain(|c| c != "mira");
    let talk = Talk::scene(&mut app, scene);
    app.stack.push(Mode::Talk(Box::new(talk)));
    for _ in 0..300 {
        app.tick();
    }
    app
}

/// The colour of the box's corner, and of the first word in it if the words are on cells.
fn colours(buf: &Buffer) -> (Color, Option<Color>) {
    let area = buf.area;
    let cells = || (0..area.height).flat_map(|y| (0..area.width).map(move |x| (x, y)));
    let corner = cells()
        .filter(|&at| buf[at].symbol() == "\u{256d}")
        .max_by_key(|at| at.1)
        .expect("a box");
    let word = cells()
        .filter(|&(x, y)| x > corner.0 && y > corner.1)
        .find(|&at| buf[at].symbol().chars().all(char::is_alphanumeric))
        .map(|at| buf[at].fg);
    (buf[corner].fg, word)
}

#[test]
fn a_voice_has_a_box_and_a_colour_of_its_own() {
    let rgb = |c: code2quest::render::Rgb| Color::Rgb(c.0, c.1, c.2);
    for lang in ["en", "it"] {
        for (scene, edge, words) in [
            ("listen_nilo", SKY, VOICE),
            ("shell_small_found", GOLD, TEXT),
        ] {
            let app = hearing(lang, scene);
            let said = demo::said(&app);
            assert_eq!(said.starts_with('"'), scene == "listen_nilo", "{said}");
            let (box_edge, word) = colours(&demo::render(&app, 80, 24));
            assert_eq!(box_edge, rgb(edge), "{lang} {scene}");
            assert_eq!(word, Some(rgb(words)), "{lang} {scene}");
            // On a page the panel beside the map has corners of its own.
            let page = demo::render(&app, 160, 45);
            let corners = page.content.iter().filter(|c| c.symbol() == "\u{256d}");
            let blue = corners.filter(|c| c.fg == rgb(SKY)).count();
            assert_eq!(blue, usize::from(edge == SKY), "{lang} {scene}, large");
        }
    }
}
