//! The interface's small pixel art and its colours, shared by the side panel and the menu:
//! cards, bars, key caps and portraits. The art lies on text cells at one art pixel per
//! pixel of the font (`Surface::paint_fine`), so it lines up with the text beside it.

use super::view::recolor_map;
use crate::render::font;
use crate::render::png::{CH, CW};
use crate::render::{Art, Canvas, DrawOpts, Rgb};
use crate::ui::{GREEN, INK, RED, TEXT};
use ratatui::style::{Color, Style};

/// A card on the panel, and the card of the party's leader.
pub const CARD: Rgb = Rgb(0x27, 0x20, 0x38);
pub const CARD_HI: Rgb = Rgb(0x33, 0x2a, 0x48);
/// The edge of a button.
pub const EDGE: Rgb = Rgb(0x5a, 0x4e, 0x78);
/// HP at half or less.
pub const AMBER: Rgb = Rgb(0xe8, 0xb0, 0x3a);
/// Lines around the art: the indigo of the island's outlines.
pub const LINE: Rgb = Rgb(0x2a, 0x2c, 0x46);
/// Behind a portrait.
pub const SEA: Rgb = Rgb(0x3f, 0x81, 0x89);
/// The lower edge of a key cap.
pub const KEY_SIDE: Rgb = Rgb(0x9a, 0x96, 0xaa);

pub fn style(fg: Rgb) -> Style {
    Style::default().fg(Color::Rgb(fg.0, fg.1, fg.2))
}

pub fn on(fg: Rgb, bg: Rgb) -> Style {
    style(fg).bg(Color::Rgb(bg.0, bg.1, bg.2))
}

/// Words of `text` in lines of at most `width` characters; a longer word is cut.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let word: String = word.chars().take(width).collect();
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// The first letter in capitals: "tab" shows as "Tab", "m" as "M".
pub fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// A bar of `cols` cells, its ink on the rows of the text beside it (2 to 8): an outline,
/// the dark empty part and the filled part with a lighter top line, and a tick every quarter.
pub fn bar(cols: u16, cur: i32, max: i32, fill: Rgb, bg: Rgb) -> Canvas {
    let (w, h) = (i32::from(cols) * CW as i32, CH as i32);
    let mut c = Canvas::new(w as usize, h as usize, bg);
    c.fill_rect(0, 2, w, 7, LINE);
    c.fill_rect(1, 3, w - 2, 5, INK);
    let inner = w - 2;
    let filled = if max <= 0 {
        0
    } else {
        ((i64::from(cur.max(0)) * i64::from(inner) + i64::from(max) - 1) / i64::from(max)) as i32
    }
    .min(inner);
    if filled > 0 {
        c.fill_rect(1, 3, filled, 5, fill);
        c.fill_rect(1, 3, filled, 1, fill.lerp(Rgb(255, 255, 255), 0.3));
    }
    for q in 1..4 {
        c.fill_rect(1 + inner * q / 4, 3, 1, 5, LINE);
    }
    c
}

/// The colour of an HP bar and its value: green, amber at half or less, red at a quarter.
pub fn hp_color(cur: i32, max: i32) -> Rgb {
    if cur * 4 <= max {
        RED
    } else if cur * 2 <= max {
        AMBER
    } else {
        GREEN
    }
}

/// A key as a small light key cap with its name in the font, one cell wider than the name;
/// the letters sit on the rows of the text beside it.
pub fn key_cap(name: &str, bg: Rgb) -> Canvas {
    let n = name.chars().count() as i32;
    let (w, h) = ((n + 1) * CW as i32, CH as i32);
    let mut c = Canvas::new(w as usize, h as usize, bg);
    c.fill_rect(0, 0, w, h - 1, TEXT);
    c.fill_rect(0, h - 3, w, 2, KEY_SIDE);
    for (x, y) in [(0, 0), (w - 1, 0), (0, h - 2), (w - 1, h - 2)] {
        c.set(x, y, bg);
    }
    for (i, ch) in name.chars().enumerate() {
        let Some(rows) = font::glyph(ch) else {
            continue;
        };
        let gx = CW as i32 / 2 + i as i32 * CW as i32;
        for (ry, row) in rows.iter().enumerate() {
            for (rx, b) in row.chars().enumerate() {
                if b != '.' && b != ' ' {
                    c.set(gx + rx as i32, 2 + ry as i32, INK);
                }
            }
        }
    }
    c
}

/// Text in the game's font at `scale` pixels to a font pixel, its top left at (`x`, `y`):
/// for titles drawn as art.
pub fn big_text(c: &mut Canvas, x: i32, y: i32, text: &str, color: Rgb, scale: i32) {
    for (i, ch) in text.chars().enumerate() {
        let Some(rows) = font::glyph(ch) else {
            continue;
        };
        let gx = x + i as i32 * CW as i32 * scale;
        for (ry, row) in rows.iter().enumerate() {
            for (rx, b) in row.chars().enumerate() {
                if b == '#' {
                    c.fill_rect(
                        gx + rx as i32 * scale,
                        y + ry as i32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }
}

/// A party member's head and shoulders in a 24x24 frame on the sea colour, its corners
/// cut to `bg`.
pub fn portrait(art: &Art, sprite: &str, recolor: &[(char, char)], bg: Rgb) -> Canvas {
    let mut face = Canvas::new(24, 24, SEA);
    if let Some(sp) = art.sprite(sprite) {
        let map = recolor_map(art, recolor);
        face.draw(
            &art.palette,
            sp,
            "down_0",
            (24 - sp.width as i32) / 2,
            3,
            DrawOpts {
                recolor: Some(&map),
                ..Default::default()
            },
        );
    }
    for k in 0..24 {
        for (x, y) in [(k, 0), (k, 23), (0, k), (23, k)] {
            face.set(x, y, LINE);
        }
    }
    for (x, y) in [(0, 0), (23, 0), (0, 23), (23, 23)] {
        face.set(x, y, bg);
    }
    face
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_wraps_on_words() {
        assert_eq!(
            wrap("Find Pell's crate near the bridge.", 22),
            vec!["Find Pell's crate near", "the bridge."]
        );
        assert_eq!(wrap("", 10), Vec::<String>::new());
    }

    #[test]
    fn bars_fill_in_proportion_and_round_up() {
        let full = bar(13, 10, 10, GREEN, CARD);
        let one = bar(13, 1, 100, GREEN, CARD);
        let none = bar(13, 0, 10, GREEN, CARD);
        assert_eq!(full.get(76, 5), GREEN);
        assert_eq!(one.get(1, 5), GREEN, "any HP shows");
        assert_eq!(none.get(1, 5), INK);
        assert_eq!(full.get(5, 0), CARD, "the bar keeps to the text's rows");
        assert_eq!(hp_color(11, 49), RED);
        assert_eq!(hp_color(22, 50), AMBER);
        assert_eq!(hp_color(31, 50), GREEN);
    }
}
