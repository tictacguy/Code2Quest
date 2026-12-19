//! Small pixel icons for the interface, drawn for this game. Each one is drawn on a canvas
//! that sits on text cells at one art pixel per pixel of the font (`Surface::paint_fine`), with
//! its ink centred on the capitals and digits of the text beside it.

use super::{DIM, GOLD, LEMON, RED, RUNE, SKY, VIOLET};
use crate::render::png::{CH, CW};
use crate::render::{Canvas, Rgb};

/// The outline: the deep indigo of the island's art.
const LINE: Rgb = Rgb(0x2a, 0x2c, 0x46);

/// The colour of each letter in an icon; `.` is the background.
fn ink(k: char) -> Option<Rgb> {
    Some(match k {
        'm' => LINE,
        'Y' => LEMON,
        'L' => Rgb(0xff, 0xf6, 0xc8),
        'y' => GOLD,
        'o' => Rgb(0xa8, 0x72, 0x1e),
        'R' => RED,
        'r' => Rgb(0x9e, 0x3a, 0x2a),
        'p' => Rgb(0xf4, 0xa0, 0x8a),
        'B' => SKY,
        'b' => Rgb(0x2f, 0x5f, 0x9e),
        'c' => Rgb(0xa6, 0xe3, 0xd0),
        'W' => Rgb(0xf1, 0xe6, 0xcc),
        'w' => Rgb(0xc7, 0xb5, 0x97),
        'n' => Rgb(0xb0, 0x7a, 0x47),
        'u' => Rgb(0x6e, 0x44, 0x28),
        'G' => Rgb(0x86, 0xb5, 0x52),
        'g' => Rgb(0x4f, 0x8c, 0x4f),
        'V' => VIOLET,
        'v' => Rgb(0x7a, 0x4e, 0x9e),
        'T' => RUNE,
        'S' => Rgb(0xb4, 0xb0, 0xc2),
        's' => DIM,
        _ => return None,
    })
}

/// An icon of the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Pin,
    Sun,
    Dusk,
    Moon,
    Coin,
    Heart,
    Drop,
    Scroll,
    Bag,
    Map,
    Book,
    Help,
}

impl Icon {
    pub const ALL: [Icon; 12] = [
        Icon::Pin,
        Icon::Sun,
        Icon::Dusk,
        Icon::Moon,
        Icon::Coin,
        Icon::Heart,
        Icon::Drop,
        Icon::Scroll,
        Icon::Bag,
        Icon::Map,
        Icon::Book,
        Icon::Help,
    ];

    /// The pixels, one string per row, every row as wide. The ink is an odd number of rows
    /// tall so it can be centred on the text exactly.
    pub fn rows(self) -> &'static [&'static str] {
        match self {
            Icon::Pin => &[
                "..mmmmm..",
                ".mRRRRRm.",
                "mRRpWRRRm",
                "mRRWWRRRm",
                "mRRRRRRrm",
                ".mRRRRrm.",
                "..mRRrm..",
                "...mRm...",
                "...mRm...",
                "...mrm...",
                "....m....",
            ],
            Icon::Sun => &[
                ".....Y.....",
                ".Y...Y...Y.",
                "..Y.yyy.Y..",
                "...yLLLy...",
                "..yLLLLYy..",
                "YYyLLLYYyYY",
                "..yLLYYYy..",
                "...yYYYy...",
                "..Y.yyy.Y..",
                ".Y...Y...Y.",
                ".....Y.....",
            ],
            Icon::Dusk => &[
                ".....Y.....",
                ".Y...Y...Y.",
                "..Y.....Y..",
                "....yyy....",
                "...yLLLy...",
                "..yLLYYYy..",
                "YYyLYYYYyYY",
                "mmmmmmmmmmm",
                ".bbbbbbbbb.",
                "...bbbbb...",
                ".....b.....",
            ],
            Icon::Moon => &[
                "...mmmm....",
                ".mmLLLm....",
                ".mLLLm.....",
                "mLLLm...Y..",
                "mLLLm..YLY.",
                "mLLLm...Y..",
                "mLLLLm.....",
                "mLLLLLmmmm.",
                ".mLLLLLLLm.",
                "..mmLLLLm..",
                "....mmmm...",
            ],
            Icon::Coin => &[
                "...mmmmm...",
                ".mmYYYYYmm.",
                ".mYLLYYYYm.",
                "mYLYYoYYYym",
                "mYLYYoYYYym",
                "mYYYYoYYYym",
                "mYYYYoYYyym",
                "mYYYYYYyyym",
                ".myYYYyyym.",
                ".mmyyyyymm.",
                "...mmmmm...",
            ],
            Icon::Heart => &[
                ".mmm...mmm.",
                "mRpRm.mRRRm",
                "mpRRRmRRRrm",
                "mRRRRRRRRrm",
                ".mRRRRRRrm.",
                "..mRRRRrm..",
                "...mRRrm...",
                "....mrm....",
                ".....m.....",
            ],
            Icon::Drop => &[
                "...m...", "..mBm..", ".mcBBm.", ".mcBBm.", "mBcBBBm", "mBBBBBm", "mBBBBbm",
                ".mbbbm.", "..mmm..",
            ],
            Icon::Scroll => &[
                "mmmmmmmmmm.",
                "mwWWWWWWWwm",
                ".mWnnnnnWm.",
                ".mWWWWWWWm.",
                ".mWnnnnWWm.",
                ".mWWWWWWWm.",
                ".mWnnnWWWm.",
                "mwWWWWWWWwm",
                ".mmmmmmmmmm",
            ],
            Icon::Bag => &[
                "...mmmmm...",
                "..mnnnnnm..",
                "..m.....m..",
                ".mmmmmmmmm.",
                "mnnnnnnnnnm",
                "mnnnmYmnnnm",
                "mnnnmYmnnnm",
                "mnnnnnnnnnm",
                "mnnnnnnnnum",
                "muuuuuuuuum",
                ".mmmmmmmmm.",
            ],
            Icon::Map => &[
                "mmmmmmmmmmm",
                "mGGGTTGGGGm",
                "mGGTTGRGGGm",
                "mGGGTGGGWGm",
                "mGgGGGGWWGm",
                "mggGGGWWGGm",
                "mgGGGWGGGGm",
                "mGGGGGGGGGm",
                "mmmmmmmmmmm",
            ],
            Icon::Book => &[
                ".mmmmmmmmm.",
                "mVVVVVVVVWm",
                "mVYYYYVVVWm",
                "mVVVVVVVVWm",
                "mVYYYVVVVWm",
                "mVVVVVVVVWm",
                "mVVVVVVVVWm",
                "mvvvvvvvvWm",
                "mmmmmmmmmWm",
                ".mWWWWWWWWm",
                "..mmmmmmmm.",
            ],
            Icon::Help => &[
                "...mmmmm...",
                ".mmTTTTTmm.",
                ".mTTWWWTTm.",
                "mTTWTTTWTTm",
                "mTTTTTTWTTm",
                "mTTTTTWWTTm",
                "mTTTTWTTTTm",
                "mTTTTTTTTTm",
                ".mTTTWTTTm.",
                ".mmTTTTTmm.",
                "...mmmmm...",
            ],
        }
    }

    /// The icon on a canvas of two text cells, `bg` behind it, its ink centred on the
    /// capitals of the text: rows 2 to 8 of a cell, so a centre at 5.5 pixels down.
    pub fn canvas(self, bg: Rgb) -> Canvas {
        let mut c = Canvas::new(CW * 2, CH, bg);
        self.draw(&mut c, 0, 0);
        c
    }

    /// Draw the icon into `c` over the two cells whose top left is at (`x`, `y`).
    pub fn draw(self, c: &mut Canvas, x: i32, y: i32) {
        let rows = self.rows();
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        let ox = x + (CW as i32 * 2 - w) / 2;
        let oy = y + (11 - h) / 2;
        for (j, row) in rows.iter().enumerate() {
            for (i, k) in row.chars().enumerate() {
                if let Some(col) = ink(k) {
                    c.set(ox + i as i32, oy + j as i32, col);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_whole_and_centred_on_the_text() {
        for icon in Icon::ALL {
            let rows = icon.rows();
            let w = rows[0].len();
            assert!(rows.iter().all(|r| r.len() == w), "{icon:?}: ragged rows");
            assert!(w <= CW * 2 && rows.len() <= 11, "{icon:?}: too big");
            assert!(
                rows.len() % 2 == 1,
                "{icon:?}: an even height cannot be centred"
            );
            for r in rows {
                assert!(
                    r.chars().all(|k| k == '.' || ink(k).is_some()),
                    "{icon:?}: {r}"
                );
            }
            // The ink's middle row is the text's: capitals use rows 2 to 8 of a 12-row cell.
            let c = icon.canvas(Rgb(0, 0, 0));
            let inked: Vec<usize> = (0..c.height)
                .filter(|&y| (0..c.width).any(|x| c.get(x, y) != Rgb(0, 0, 0)))
                .collect();
            let (top, bottom) = (inked[0], *inked.last().unwrap());
            assert_eq!(top + bottom, 2 + 8, "{icon:?}: rows {top}..={bottom}");
        }
    }
}
