//! Windows keep their share of the screen: on every screen the browser may run on, the grid
//! the page picks still gives the character creator and the menu most of the room.

use code2quest::app::{Ctx, demo};
use code2quest::web::proto::grid_for;
use ratatui::buffer::Buffer;

/// (device width, height, pixel ratio %): laptops, 1080p, 1440p, 4K at 1x and 2x, an
/// ultrawide, a 4652x2738 display and a nearly square window on it.
const SCREENS: [(u32, u32, u32); 11] = [
    (1440, 900, 100),
    (2880, 1800, 200),
    (1920, 1080, 100),
    (2560, 1440, 100),
    (5120, 2880, 200),
    (3840, 2160, 100),
    (3840, 2160, 200),
    (2560, 1080, 100),
    (4652, 2738, 200),
    (2702, 2276, 200),
    (1280, 1024, 100),
];

/// Width and height, in cells, of the window whose top border carries `title`, with round
/// corners or square ones.
fn window(buf: &Buffer, title: &str) -> (u16, u16) {
    let (w, h) = (buf.area.width, buf.area.height);
    let sym = |x: u16, y: u16| buf[(x, y)].symbol();
    for y in 0..h {
        let row: String = (0..w).map(|x| sym(x, y)).collect();
        let Some(at) = row.find(title) else { continue };
        let at = row[..at].chars().count() as u16;
        let left = (0..at)
            .rev()
            .find(|&x| matches!(sym(x, y), "╭" | "┌"))
            .expect("a corner");
        let right = (at..w)
            .find(|&x| matches!(sym(x, y), "╮" | "┐"))
            .expect("a corner");
        let bottom = (y..h)
            .find(|&b| matches!(sym(left, b), "╰" | "└"))
            .expect("a corner");
        return (right - left + 1, bottom - y + 1);
    }
    panic!("no window titled {title}");
}

#[test]
fn windows_keep_their_share_of_every_screen() {
    let ctx = || Ctx::boot(None).expect("content loads");
    let creator = demo::screen(ctx(), "create");
    let menu = demo::screen(ctx(), "menu");
    for (sw, sh, ratio) in SCREENS {
        let (cols, rows, _) = grid_for(sw, sh, ratio, 0);
        let pct = |part: u16, whole: u16| u32::from(part) * 100 / u32::from(whole);

        let (w, h) = window(&demo::render(&creator, cols, rows), "A New Traveller");
        assert!(
            pct(w, cols) >= 70 && pct(h, rows) >= 70,
            "{sw}x{sh}: creator {w}x{h} on {cols}x{rows}"
        );

        let (w, h) = window(&demo::render(&menu, cols, rows), "Menu");
        assert!(
            pct(w, cols) >= 35 && pct(h, rows) >= 60,
            "{sw}x{sh}: menu {w}x{h} on {cols}x{rows}"
        );
    }
}
