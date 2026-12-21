//! Small things that make the night outdoors: blades of moonlight across light ground,
//! sparkles on water and fireflies over grass. All of them are placed by tile, from a stable
//! hash, and move with the frame counter, so they cost a few hundred pixels a frame.

use super::mapdraw::{TILE, mix};
use crate::content::Content;
use crate::field::Field;
use crate::render::{Canvas, Rgb};

const MOON: Rgb = Rgb(0xd8, 0xdc, 0xf4);
const SPARK: Rgb = Rgb(0xf4, 0xf6, 0xff);
const SPARK_ARM: Rgb = Rgb(0x9f, 0xd4, 0xf0);
const FIREFLY: Rgb = Rgb(0xe8, 0xf2, 0x8a);

/// Wide diagonal blades of moonlight on light ground (paths, sand, plaster-pale stone).
/// Call after the ground and before anything that stands on it.
///
/// A blade is 24 pixels of every 112 along a row, so only those pixels are visited: the
/// rest of the screen costs nothing.
pub fn moonlight(c: &mut Canvas, cam_x: i32, cam_y: i32) {
    const EVERY: i32 = 112;
    const WIDE: i32 = 24;
    let width = c.width as i32;
    for y in 0..c.height {
        let wy = y as i32 + cam_y;
        // Where along the row a blade starts: (wx + wy / 2) is a multiple of EVERY.
        let mut x0 = (-(cam_x + wy / 2)).rem_euclid(EVERY) - EVERY;
        while x0 < width {
            for along in 0..WIDE {
                let x = x0 + along;
                if x < 0 || x >= width {
                    continue;
                }
                let p = c.get(x as usize, y);
                if p.luma() < 105.0 {
                    continue;
                }
                let amount = if (4..=19).contains(&along) { 0.2 } else { 0.10 };
                c.set(x, y as i32, p.lerp(MOON, amount));
            }
            x0 += EVERY;
        }
    }
}

fn put(c: &mut Canvas, x: i32, y: i32, col: Rgb, amount: f32) {
    if x >= 0 && y >= 0 && (x as usize) < c.width && (y as usize) < c.height {
        let p = c.get(x as usize, y as usize);
        c.set(x, y, p.lerp(col, amount));
    }
}

/// Sparkles that come and go on open water.
pub fn sparkles(c: &mut Canvas, field: &Field, content: &Content, view: View) {
    let View {
        cam_x,
        cam_y,
        win,
        frame,
    } = view;
    for ty in win.1..=win.3 {
        for tx in win.0..=win.2 {
            let Some(t) = field.tile(tx, ty) else {
                continue;
            };
            if !content.tile(t).water {
                continue;
            }
            let h = mix(tx as i64, ty as i64, 91);
            if !h.is_multiple_of(3) {
                continue;
            }
            let step = (frame / 5 + (h >> 8)) % 18;
            let arm = match step {
                0 | 4 => 0,
                1 | 3 => 1,
                2 => 2,
                _ => continue,
            };
            let x = tx * TILE + 2 + ((h >> 16) % 12) as i32 - cam_x;
            let y = ty * TILE + 2 + ((h >> 24) % 12) as i32 - cam_y;
            put(c, x, y, SPARK, 0.9);
            for d in 1..=arm {
                for (dx, dy) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
                    put(c, x + dx, y + dy, SPARK_ARM, 0.7);
                }
            }
        }
    }
}

/// Fireflies drifting over grass, each blinking on its own beat. Call after everything that
/// stands, so they float in front.
pub fn fireflies(c: &mut Canvas, field: &Field, content: &Content, view: View) {
    let View {
        cam_x,
        cam_y,
        win,
        frame,
    } = view;
    let t = frame as f32;
    for ty in win.1..=win.3 {
        for tx in win.0..=win.2 {
            let Some(i) = field.tile(tx, ty) else {
                continue;
            };
            if !content.tile(i).id.starts_with("grass") {
                continue;
            }
            let h = mix(tx as i64, ty as i64, 57);
            if !h.is_multiple_of(6) {
                continue;
            }
            let beat = (frame / 3 + (h >> 8)) % 36;
            if beat >= 20 {
                continue;
            }
            let glow = if (3..17).contains(&beat) { 1.0 } else { 0.5 };
            let (a, b) = ((h >> 16) % 628, (h >> 32) % 628);
            let x = tx * TILE + 8 + (5.0 * (t * 0.031 + a as f32 / 100.0).sin()) as i32 - cam_x;
            let y = ty * TILE + 2 + (3.0 * (t * 0.023 + b as f32 / 100.0).sin()) as i32 - cam_y;
            put(c, x, y, FIREFLY, glow);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                put(c, x + dx, y + dy, FIREFLY, 0.3 * glow);
            }
        }
    }
}

/// What part of the map is on screen, and when.
#[derive(Clone, Copy)]
pub struct View {
    pub cam_x: i32,
    pub cam_y: i32,
    /// Tiles in view: x0, y0, x1, y1.
    pub win: (i32, i32, i32, i32),
    pub frame: u64,
}
