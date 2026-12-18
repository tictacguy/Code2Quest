//! What goes over the WebSocket.
//!
//! **Server to browser**, binary, little endian. One message per frame:
//!
//! ```text
//! u8  kind = 1
//! u8  flags          bit 0: full frame (the grid was resized or the client is new)
//!                    bit 1: the clickable areas follow the images
//! u8  scale          device pixels per cell pixel
//! u8  images         how many images this frame shows, bottom first
//! u16 cols, u16 rows
//! u32 ack            the last key event the game has handled (for latency)
//! u16 glyphs         new glyph shapes, each: u16 id, 12 bytes (one per pixel row, bit 5 = left)
//! images x:
//!     u16 x, y, w, h     the cells it lies under
//!     u16 width, height  in art pixels
//!     u8  zoom           device pixels per art pixel
//!     u8  0
//!     u16 bands          changed rows, each: u16 first row, u16 count, count x width x (r g b)
//! if flags bit 1, the areas that can be clicked now, replacing the ones before (a full frame
//! without it leaves none):
//!     u8  count, count x (u16 x, y, w, h) in cells
//! then runs of cells to the end of the message, each:
//!     u32 first cell (row * cols + col), u16 count,
//!     count x (u16 glyph, u8 fg r g b, u8 bg r g b)
//! ```
//!
//! A glyph id with `VEIL_BIT` set is that glyph on a veil: its background lets the images
//! under it show through, at `VEIL_ALPHA` out of 255 opaque. The text itself stays solid.
//!
//! Cells are 6x12 pixels. A glyph is the set of pixels that take the foreground colour, drawn
//! by `render::png`, so the browser shows exactly what the PNG screenshots show and never
//! uses a font of its own. Glyph `HOLE_GLYPH` is a transparent cell: the image under it shows.
//! Pixel art comes as images at full resolution (see `render::surface`), so it does not depend
//! on the size of the text.
//!
//! **Browser to server**, small JSON text messages: `{"t":"down"|"repeat"|"up","k":key,"m":mods,
//! "s":seq}`, `{"t":"size","w":device_px,"h":device_px,"z":device_pixel_ratio_percent,
//! "a":text_size_steps}`, `{"t":"blur"}` and `{"t":"click","x":col,"y":row}` (sent only for
//! a click on an area the last frame said can be clicked).

use crate::app::MIN_SIZE;
use crate::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crate::render::Rgb;
use crate::render::png::{CH, CW, cell_char, cell_colors, cell_mask};
use crate::render::surface::{HOLE, Layer};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::collections::HashMap;

/// The automatic size keeps about the same number of text rows on every screen, so text and
/// windows take the same share of a laptop and of a 4K monitor: of the whole scales that
/// leave at least `AIM_MIN_ROWS` rows and `AIM_MIN_COLS` columns (room for the map and the
/// side panel), the one whose rows come closest to `AIM_ROWS`, the larger on a tie. Never
/// below one cell pixel per CSS pixel.
const AIM_ROWS: u32 = 45;
const AIM_MIN_ROWS: u32 = 34;
const AIM_MIN_COLS: u32 = 100;
/// Bounds that keep a frame and the game's layout sensible whatever the window says.
const MIN_COLS: u16 = MIN_SIZE.0;
const MIN_ROWS: u16 = MIN_SIZE.1;
const MAX_COLS: u16 = 480;
const MAX_ROWS: u16 = 180;
/// How many steps the player can make the text smaller or larger than the automatic size.
pub const MAX_ADJUST: i8 = 4;

/// Grid size and integer scale (device pixels per cell pixel) for a window of `w` x `h`
/// device pixels at a device pixel ratio of `ratio_pct` percent, made `adjust` steps larger
/// or smaller than the automatic size (the page's A- and A+). The grid never drops below
/// `MIN_SIZE` nor grows past the largest one.
pub fn grid_for(w: u32, h: u32, ratio_pct: u32, adjust: i8) -> (u16, u16, u8) {
    let (cw, ch) = (CW as u32, CH as u32);
    let crisp = ((ratio_pct + 50) / 100).max(1);
    let auto = (1..=8)
        .filter(|&s| h / (ch * s) >= AIM_MIN_ROWS && w / (cw * s) >= AIM_MIN_COLS)
        .min_by_key(|&s| ((h / (ch * s)).abs_diff(AIM_ROWS), std::cmp::Reverse(s)))
        .unwrap_or(crisp)
        .max(crisp);
    let fits = (w / (cw * MIN_COLS as u32))
        .min(h / (ch * MIN_ROWS as u32))
        .max(1);
    let least = w
        .div_ceil(cw * MAX_COLS as u32)
        .max(h.div_ceil(ch * MAX_ROWS as u32));
    let wanted = (auto as i32 + i32::from(adjust)).max(1) as u32;
    let scale = wanted.min(fits).max(least).clamp(1, 8);
    let cols = (w / (cw * scale)).clamp(MIN_COLS.into(), MAX_COLS.into()) as u16;
    let rows = (h / (ch * scale)).clamp(MIN_ROWS.into(), MAX_ROWS.into()) as u16;
    (cols, rows, scale as u8)
}

/// The glyph id of a cell that lets the image under it show.
pub const HOLE_GLYPH: u16 = u16::MAX;
/// Set on a glyph id when the cell lies on a veil. Glyph ids stay far below it.
pub const VEIL_BIT: u16 = 0x8000;
/// A character outside the font: it draws as the font's empty box.
const MISSING: char = '\u{E0FF}';

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cell {
    glyph: u16,
    fg: Rgb,
    bg: Rgb,
}

/// Turns rendered buffers into frame messages, sending only what changed.
#[derive(Default)]
pub struct Encoder {
    cols: u16,
    rows: u16,
    scale: u8,
    /// Glyph ids by character.
    ids: HashMap<char, u16>,
    masks: Vec<[u8; CH]>,
    /// Glyphs the browser already has.
    known: usize,
    /// What the browser shows now; empty until the first frame.
    shown: Vec<Cell>,
    /// The ack in the last frame sent.
    acked: u32,
    /// The images the browser shows now.
    images: Vec<Layer>,
    /// The clickable areas the browser knows.
    hits: Vec<Rect>,
}

impl Encoder {
    pub fn new() -> Encoder {
        Encoder::default()
    }

    pub fn size(&self) -> Option<(u16, u16)> {
        (self.cols > 0).then_some((self.cols, self.rows))
    }

    /// A new window size: the next frame is a full one.
    pub fn resize(&mut self, cols: u16, rows: u16, scale: u8) {
        if (cols, rows, scale) != (self.cols, self.rows, self.scale) {
            self.cols = cols;
            self.rows = rows;
            self.scale = scale;
            self.shown.clear();
            self.images.clear();
            self.hits.clear();
        }
    }

    /// The id of `ch`'s glyph, adding it if new. Characters the font cannot draw all share
    /// the id of its empty box, so ids stay few (the font's size) and far below `VEIL_BIT`.
    fn glyph(&mut self, ch: char) -> u16 {
        if let Some(id) = self.ids.get(&ch) {
            return *id;
        }
        let mask = cell_mask(ch);
        if ch != MISSING && mask == cell_mask(MISSING) {
            let id = self.glyph(MISSING);
            self.ids.insert(ch, id);
            return id;
        }
        let id = self.masks.len() as u16;
        self.masks.push(mask);
        self.ids.insert(ch, id);
        id
    }

    /// The message for `buf` (which must be `cols` x `rows`), the images under it, the
    /// veiled areas and the areas that can be clicked, or None if neither the cells, the
    /// images, the clickable areas nor the ack changed.
    pub fn frame(
        &mut self,
        buf: &Buffer,
        images: &[Layer],
        veils: &[Rect],
        hits: &[Rect],
        ack: u32,
    ) -> Option<Vec<u8>> {
        let (cols, rows) = (self.cols as usize, self.rows as usize);
        if cols == 0 || buf.area.width as usize != cols || buf.area.height as usize != rows {
            return None;
        }
        let full = self.shown.len() != cols * rows;
        let mut now = Vec::with_capacity(cols * rows);
        for (i, cell) in buf.content.iter().enumerate() {
            if cell.symbol() == HOLE {
                now.push(Cell {
                    glyph: HOLE_GLYPH,
                    fg: Rgb(0, 0, 0),
                    bg: Rgb(0, 0, 0),
                });
                continue;
            }
            let glyph = self.glyph(cell_char(cell));
            let (mut fg, bg) = cell_colors(cell);
            if self.masks[glyph as usize] == [0; CH] {
                // Nothing shows the foreground: keep it out of the comparison.
                fg = bg;
            }
            let (x, y) = (
                buf.area.x + (i % cols) as u16,
                buf.area.y + (i / cols) as u16,
            );
            let veiled = veils.iter().any(|v| v.contains((x, y).into()));
            let glyph = if veiled { glyph | VEIL_BIT } else { glyph };
            now.push(Cell { glyph, fg, bg });
        }
        // Runs of changed cells. Short gaps are sent along: a run header costs about as much.
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for (i, c) in now.iter().enumerate() {
            if !full && self.shown[i] == *c {
                continue;
            }
            match runs.last_mut() {
                Some((start, len)) if i - (*start + *len) <= 1 => *len = i + 1 - *start,
                _ => runs.push((i, 1)),
            }
        }
        let images = &images[..images.len().min(u8::MAX as usize)];
        let hits = &hits[..hits.len().min(u8::MAX as usize)];
        // A full frame clears the page's areas, like `resize` clears ours.
        let new_hits = hits != self.hits.as_slice();
        // A key handled with nothing to show still gets its ack back, in a header alone.
        if runs.is_empty() && ack == self.acked && images == self.images.as_slice() && !new_hits {
            return None;
        }
        self.acked = ack;
        let new_glyphs = self.masks.len() - self.known;
        let cells: usize = runs.iter().map(|r| r.1).sum();
        let mut out = Vec::with_capacity(14 + new_glyphs * 14 + runs.len() * 6 + cells * 8);
        let flags = u8::from(full) | (u8::from(new_hits) << 1);
        out.extend([1, flags, self.scale, images.len() as u8]);
        out.extend(self.cols.to_le_bytes());
        out.extend(self.rows.to_le_bytes());
        out.extend(ack.to_le_bytes());
        out.extend((new_glyphs as u16).to_le_bytes());
        for id in self.known..self.masks.len() {
            out.extend((id as u16).to_le_bytes());
            out.extend(self.masks[id]);
        }
        self.known = self.masks.len();
        for (i, img) in images.iter().enumerate() {
            encode_image(&mut out, img, self.images.get(i));
        }
        self.images = images.to_vec();
        if new_hits {
            out.push(hits.len() as u8);
            for r in hits {
                for v in [r.x, r.y, r.width, r.height] {
                    out.extend(v.to_le_bytes());
                }
            }
            self.hits = hits.to_vec();
        }
        for (start, len) in runs {
            // A run never crosses 65535 cells; split it if it would.
            let mut s = start;
            let end = start + len;
            while s < end {
                let n = (end - s).min(u16::MAX as usize);
                out.extend((s as u32).to_le_bytes());
                out.extend((n as u16).to_le_bytes());
                for c in &now[s..s + n] {
                    out.extend(c.glyph.to_le_bytes());
                    out.extend([c.fg.0, c.fg.1, c.fg.2, c.bg.0, c.bg.1, c.bg.2]);
                }
                s += n;
            }
        }
        self.shown = now;
        Some(out)
    }
}

/// Row `y` of a canvas, cut to `w` pixels.
fn row(c: &crate::render::Canvas, y: usize, w: usize) -> &[Rgb] {
    &c.pixels[y * c.width..y * c.width + w]
}

/// One image: where it goes, then the bands of rows that differ from `before` (all of them
/// when its place or size changed).
fn encode_image(out: &mut Vec<u8>, img: &Layer, before: Option<&Layer>) {
    let c = &img.canvas;
    // Anything past these sizes does not fit the header; the surface never makes one.
    let (w, h) = (
        c.width.min(u16::MAX as usize),
        c.height.min(u16::MAX as usize),
    );
    let a = img.area;
    for v in [a.x, a.y, a.width, a.height, w as u16, h as u16] {
        out.extend(v.to_le_bytes());
    }
    out.extend([img.zoom.min(255) as u8, 0]);
    let same_place = before.is_some_and(|b| {
        b.area == img.area && b.zoom == img.zoom && (b.canvas.width, b.canvas.height) == (w, h)
    });
    let mut bands: Vec<(usize, usize)> = Vec::new();
    for y in 0..h {
        if same_place && before.is_some_and(|b| row(&b.canvas, y, w) == row(c, y, w)) {
            continue;
        }
        match bands.last_mut() {
            Some((start, len)) if *start + *len == y => *len += 1,
            _ => bands.push((y, 1)),
        }
    }
    out.extend((bands.len() as u16).to_le_bytes());
    for (start, len) in bands {
        out.extend((start as u16).to_le_bytes());
        out.extend((len as u16).to_le_bytes());
        for y in start..start + len {
            for p in row(c, y, w) {
                out.extend([p.0, p.1, p.2]);
            }
        }
    }
}

/// A message from the browser.
#[derive(Debug, PartialEq)]
pub enum Input {
    Key {
        event: KeyEvent,
        seq: u32,
    },
    /// The window in device pixels, the device pixel ratio in percent and the player's text
    /// size steps (A- and A+).
    Size {
        w: u32,
        h: u32,
        ratio: u32,
        adjust: i8,
    },
    Blur,
    /// A click on the cell at column `x`, row `y`.
    Click {
        x: u16,
        y: u16,
    },
}

#[derive(serde::Deserialize)]
struct Raw {
    t: String,
    #[serde(default)]
    k: String,
    #[serde(default)]
    m: u8,
    #[serde(default)]
    s: u32,
    #[serde(default)]
    w: u32,
    #[serde(default)]
    h: u32,
    #[serde(default)]
    z: u32,
    #[serde(default)]
    a: i8,
    #[serde(default)]
    x: u16,
    #[serde(default)]
    y: u16,
}

/// The longest message the browser has a reason to send.
pub const MAX_INPUT: usize = 256;

/// Parse a message from the browser. Anything unexpected is ignored.
pub fn parse_input(text: &str) -> Option<Input> {
    if text.len() > MAX_INPUT {
        return None;
    }
    let raw: Raw = serde_json::from_str(text).ok()?;
    let kind = match raw.t.as_str() {
        "down" => KeyEventKind::Press,
        "repeat" => KeyEventKind::Repeat,
        "up" => KeyEventKind::Release,
        "size" => {
            let ratio = if raw.z == 0 { 100 } else { raw.z };
            return (raw.w > 0
                && raw.h > 0
                && raw.w <= 16384
                && raw.h <= 16384
                && (25..=1000).contains(&ratio)
                && raw.a.abs() <= MAX_ADJUST)
                .then_some(Input::Size {
                    w: raw.w,
                    h: raw.h,
                    ratio,
                    adjust: raw.a,
                });
        }
        "blur" => return Some(Input::Blur),
        "click" => return Some(Input::Click { x: raw.x, y: raw.y }),
        _ => return None,
    };
    let code = key_code(&raw.k)?;
    let mut mods = KeyModifiers::NONE;
    if raw.m & 1 != 0 {
        mods |= KeyModifiers::SHIFT;
    }
    if raw.m & 2 != 0 {
        mods |= KeyModifiers::CONTROL;
    }
    if raw.m & 4 != 0 {
        mods |= KeyModifiers::ALT;
    }
    Some(Input::Key {
        event: KeyEvent::new_with_kind(code, mods, kind),
        seq: raw.s,
    })
}

/// A browser `KeyboardEvent.key` as the key the game knows.
fn key_code(k: &str) -> Option<KeyCode> {
    Some(match k {
        "ArrowUp" => KeyCode::Up,
        "ArrowDown" => KeyCode::Down,
        "ArrowLeft" => KeyCode::Left,
        "ArrowRight" => KeyCode::Right,
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Esc,
        "Backspace" => KeyCode::Backspace,
        "Tab" => KeyCode::Tab,
        "PageUp" => KeyCode::PageUp,
        "PageDown" => KeyCode::PageDown,
        "Home" => KeyCode::Home,
        "End" => KeyCode::End,
        "Delete" => KeyCode::Delete,
        _ => {
            if let Some(n) = k.strip_prefix('F').and_then(|n| n.parse::<u8>().ok())
                && (1..=12).contains(&n)
            {
                return Some(KeyCode::F(n));
            }
            let mut chars = k.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if !c.is_control() => KeyCode::Char(c),
                _ => return None,
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;
    use ratatui::style::Color;

    fn buf(cols: u16, rows: u16) -> Buffer {
        Buffer::empty(Rect::new(0, 0, cols, rows))
    }

    fn header(m: &[u8]) -> (u8, u8, u16, u16, u32, u16) {
        let u16_at = |i: usize| u16::from_le_bytes([m[i], m[i + 1]]);
        (
            m[0],
            m[1],
            u16_at(4),
            u16_at(6),
            u32::from_le_bytes([m[8], m[9], m[10], m[11]]),
            u16_at(12),
        )
    }

    #[test]
    fn images_go_whole_then_by_changed_rows_and_holes_are_cells() {
        use crate::render::Canvas;
        use crate::render::surface::HOLE;
        let mut e = Encoder::new();
        e.resize(4, 2, 1);
        let mut b = buf(4, 2);
        b[(0, 0)].set_symbol(HOLE);
        let mut c = Canvas::new(3, 4, Rgb(10, 20, 30));
        let layer = |c: &Canvas| Layer {
            area: Rect::new(0, 0, 2, 2),
            zoom: 4,
            canvas: c.clone(),
        };
        let first = e.frame(&b, &[layer(&c)], &[], &[], 0).unwrap();
        assert_eq!(first[3], 1, "one image");
        // After the header and the new glyphs: place, size, zoom, then one band of all rows.
        let u16_at = |m: &[u8], i: usize| u16::from_le_bytes([m[i], m[i + 1]]);
        let img = &first[14 + usize::from(u16_at(&first, 12)) * (2 + CH)..];
        assert_eq!((u16_at(img, 8), u16_at(img, 10), img[12]), (3, 4, 4));
        assert_eq!(
            (u16_at(img, 14), u16_at(img, 16), u16_at(img, 18)),
            (1, 0, 4)
        );
        assert_eq!(&img[20..23], &[10, 20, 30]);
        let cells = &img[20 + 3 * 4 * 3..];
        // The first cell run starts at cell 0 with the hole glyph.
        assert_eq!(u16_at(cells, 6), HOLE_GLYPH);
        // Unchanged: nothing to send.
        assert_eq!(e.frame(&b, &[layer(&c)], &[], &[], 0), None);
        // One row changes: only that band goes.
        c.set(1, 2, Rgb(1, 1, 1));
        let next = e.frame(&b, &[layer(&c)], &[], &[], 0).unwrap();
        let img = &next[14..];
        assert_eq!(
            (u16_at(img, 14), u16_at(img, 16), u16_at(img, 18)),
            (1, 2, 1)
        );
        assert_eq!(
            next.len(),
            14 + 20 + 3 * 3,
            "one row of three pixels, no cells"
        );
        // The image goes away: the count says so.
        assert_eq!(e.frame(&b, &[], &[], &[], 0).unwrap()[3], 0);
    }

    #[test]
    fn veiled_cells_carry_the_veil_bit_and_holes_stay_holes() {
        use crate::render::surface::HOLE;
        let mut e = Encoder::new();
        e.resize(3, 1, 1);
        let mut b = buf(3, 1);
        b[(0, 0)].set_symbol("A");
        b[(1, 0)].set_symbol(HOLE);
        b[(2, 0)].set_symbol("B");
        let m = e.frame(&b, &[], &[Rect::new(0, 0, 2, 1)], &[], 0).unwrap();
        let u16_at = |i: usize| u16::from_le_bytes([m[i], m[i + 1]]);
        let cells = 14 + usize::from(u16_at(12)) * (2 + CH) + 6;
        let ids: Vec<u16> = (0..3).map(|k| u16_at(cells + k * 8)).collect();
        assert_eq!(ids[0] & VEIL_BIT, VEIL_BIT, "A lies on the veil");
        assert_eq!(ids[1], HOLE_GLYPH, "a hole under a veil is still a hole");
        assert_eq!(ids[2] & VEIL_BIT, 0, "B is outside it");
        // The same cells without the veil are a change.
        assert!(e.frame(&b, &[], &[], &[], 0).is_some());
    }

    #[test]
    fn characters_outside_the_font_share_one_glyph() {
        let mut e = Encoder::new();
        let a = e.glyph('\u{4E00}');
        let b = e.glyph('\u{1F600}');
        assert_eq!(a, b);
        assert_ne!(e.glyph('A'), a);
        assert_eq!(e.masks.len(), 2);
    }

    #[test]
    fn grids_scale_by_whole_numbers_and_follow_the_page_zoom() {
        // A 1440x813 page on a 2x screen, windowed and full screen: text one step larger
        // than one cell pixel per CSS pixel, with room for the map and the panel.
        assert_eq!(grid_for(2880, 1626, 200, 0), (160, 45, 3));
        assert_eq!(grid_for(2880, 1800, 200, 0), (160, 50, 3));
        // A- gives the finest map (its large tiles); A+ larger text.
        assert_eq!(grid_for(2880, 1800, 200, -1), (240, 75, 2));
        assert_eq!(grid_for(2880, 1800, 200, 1), (120, 37, 4));
        // A 1920x993 page on a 1x screen.
        assert_eq!(grid_for(1920, 993, 100, 0), (160, 41, 2));
        assert_eq!(grid_for(1920, 993, 100, -1), (320, 82, 1));
        // Never smaller than one device pixel per cell pixel, never past the smallest grid.
        assert_eq!(grid_for(1920, 993, 100, -4), (320, 82, 1));
        assert_eq!(grid_for(1920, 993, 100, 4), (106, 27, 3));
        // A small window keeps the smallest grid the game is made for, at a smaller scale
        // if need be; a tiny one gets that grid anyway and the page shrinks it to fit.
        assert_eq!(grid_for(1000, 600, 200, 0), (83, 25, 2));
        assert_eq!(
            grid_for(300, 100, 100, 0),
            (80, 24, 1),
            "never below the minimum"
        );
        // A huge window at 1x is scaled up rather than sent as a vast grid.
        let (c, r, s) = grid_for(7680, 4320, 100, -4);
        assert!(c <= MAX_COLS && r <= MAX_ROWS && s >= 3, "{c}x{r} at {s}");
        let (c, r, _) = grid_for(16384, 16384, 25, 0);
        assert!(c <= MAX_COLS && r <= MAX_ROWS);
    }

    #[test]
    fn text_takes_the_same_share_of_every_screen() {
        // (device width, height, pixel ratio %): laptops, 1080p, 1440p, 4K at 1x and 2x, a
        // 4652x2738 display and a nearly square window on it.
        let screens = [
            (1440, 900, 100),
            (2880, 1800, 200),
            (1920, 1080, 100),
            (3840, 2160, 200),
            (2560, 1440, 100),
            (5120, 2880, 200),
            (3840, 2160, 100),
            (7680, 4320, 200),
            (4652, 2738, 200),
            (2702, 2276, 200),
        ];
        for (w, h, ratio) in screens {
            let (cols, rows, scale) = grid_for(w, h, ratio, 0);
            // About 45 rows everywhere, so a row is the same share of the screen's height.
            assert!((36..=50).contains(&rows), "{w}x{h}: {rows} rows");
            // Room for the map and the side panel.
            assert!(cols >= 100, "{w}x{h}: {cols} columns");
            // Text at least 18 CSS pixels a row.
            let css_row = CH as u32 * u32::from(scale) * 100 / ratio;
            assert!(css_row >= 18, "{w}x{h}: rows of {css_row} CSS px");
        }
        // The nearly square window from the bug report: 94 rows before, now 47.
        assert_eq!(grid_for(2702, 2276, 200, 0), (112, 47, 4));
    }

    #[test]
    fn first_frame_is_full_then_only_changes_are_sent() {
        let mut e = Encoder::new();
        e.resize(4, 2, 2);
        let mut b = buf(4, 2);
        b[(1, 0)].set_symbol("A").set_fg(Color::Rgb(255, 0, 0));
        let first = e.frame(&b, &[], &[], &[], 7).unwrap();
        let (kind, flags, cols, rows, ack, glyphs) = header(&first);
        assert_eq!((kind, flags, cols, rows, ack), (1, 1, 4, 2, 7));
        assert_eq!(glyphs, 2, "space and A");
        assert_eq!(first.len(), 14 + 2 * 14 + 6 + 8 * 8);
        assert_eq!(e.frame(&b, &[], &[], &[], 7), None, "nothing changed");
        assert_eq!(
            e.frame(&b, &[], &[], &[], 8).map(|m| m.len()),
            Some(14),
            "only the new ack"
        );
        b[(3, 1)].set_symbol("▀").set_fg(Color::Rgb(1, 2, 3));
        let next = e.frame(&b, &[], &[], &[], 9).unwrap();
        let (_, flags, _, _, _, glyphs) = header(&next);
        assert_eq!((flags, glyphs), (0, 1));
        // One run of one cell: the last one.
        let run = &next[14 + 14..];
        assert_eq!(u32::from_le_bytes([run[0], run[1], run[2], run[3]]), 7);
        assert_eq!(u16::from_le_bytes([run[4], run[5]]), 1);
        assert_eq!(run.len(), 6 + 8);
    }

    #[test]
    fn clickable_areas_are_sent_when_they_change() {
        let mut e = Encoder::new();
        e.resize(4, 2, 1);
        let b = buf(4, 2);
        let areas = [Rect::new(1, 0, 2, 1), Rect::new(0, 1, 4, 1)];
        // The first frame: the cells, then the areas after the (no) images.
        let first = e.frame(&b, &[], &[], &areas, 0).unwrap();
        assert_eq!(header(&first).1, 0b11, "full, with areas");
        let glyphs = header(&first).5;
        let at = 14 + usize::from(glyphs) * 14;
        assert_eq!(first[at], 2);
        let words: Vec<u16> = first[at + 1..at + 17]
            .chunks(2)
            .map(|w| u16::from_le_bytes([w[0], w[1]]))
            .collect();
        assert_eq!(words, [1, 0, 2, 1, 0, 1, 4, 1]);
        // The same areas again: nothing to send.
        assert_eq!(e.frame(&b, &[], &[], &areas, 0), None);
        // None any more: a frame that says so, with no cells.
        let gone = e.frame(&b, &[], &[], &[], 0).unwrap();
        assert_eq!((header(&gone).1, gone.len()), (0b10, 14 + 1));
        // After a resize the page has dropped its areas, so they are sent again.
        e.resize(5, 2, 1);
        e.frame(&buf(5, 2), &[], &[], &[], 0).unwrap();
        assert_eq!(
            header(&e.frame(&buf(5, 2), &[], &[], &areas, 0).unwrap()).1,
            0b10
        );
    }

    #[test]
    fn invisible_foregrounds_do_not_count_as_changes() {
        let mut e = Encoder::new();
        e.resize(2, 1, 1);
        let mut b = buf(2, 1);
        e.frame(&b, &[], &[], &[], 0).unwrap();
        b[(0, 0)].set_fg(Color::Rgb(9, 9, 9));
        assert_eq!(
            e.frame(&b, &[], &[], &[], 0),
            None,
            "a space shows no foreground"
        );
    }

    #[test]
    fn a_resize_sends_a_full_frame() {
        let mut e = Encoder::new();
        e.resize(2, 1, 1);
        e.frame(&buf(2, 1), &[], &[], &[], 0).unwrap();
        e.resize(3, 1, 1);
        assert_eq!(
            e.frame(&buf(2, 1), &[], &[], &[], 0),
            None,
            "wrong size is refused"
        );
        let m = e.frame(&buf(3, 1), &[], &[], &[], 0).unwrap();
        assert_eq!(header(&m).1, 1);
    }

    #[test]
    fn keys_sizes_and_junk() {
        let key = |t: &str| parse_input(t);
        assert_eq!(
            key(r#"{"t":"down","k":"ArrowUp","s":3}"#),
            Some(Input::Key {
                event: KeyEvent::new_with_kind(
                    KeyCode::Up,
                    KeyModifiers::NONE,
                    KeyEventKind::Press
                ),
                seq: 3
            })
        );
        assert!(matches!(
            key(r#"{"t":"up","k":"d"}"#),
            Some(Input::Key { event, .. }) if event.kind == KeyEventKind::Release && event.code == KeyCode::Char('d')
        ));
        assert!(matches!(
            key(r#"{"t":"repeat","k":"S","m":1}"#),
            Some(Input::Key { event, .. }) if event.kind == KeyEventKind::Repeat && event.modifiers == KeyModifiers::SHIFT
        ));
        assert!(matches!(
            key(r#"{"t":"down","k":"c","m":2}"#),
            Some(Input::Key { event, .. }) if crate::input::is_force_quit(&event)
        ));
        assert_eq!(
            key(r#"{"t":"down","k":"F1"}"#)
                .map(|i| matches!(i, Input::Key { event, .. } if event.code == KeyCode::F(1))),
            Some(true)
        );
        assert_eq!(
            key(r#"{"t":"size","w":1280,"h":800,"z":200}"#),
            Some(Input::Size {
                w: 1280,
                h: 800,
                ratio: 200,
                adjust: 0
            })
        );
        assert_eq!(
            key(r#"{"t":"size","w":1280,"h":800}"#),
            Some(Input::Size {
                w: 1280,
                h: 800,
                ratio: 100,
                adjust: 0
            }),
            "a page that does not say has a ratio of 1"
        );
        assert_eq!(key(r#"{"t":"blur"}"#), Some(Input::Blur));
        assert_eq!(
            key(r#"{"t":"click","x":140,"y":41}"#),
            Some(Input::Click { x: 140, y: 41 })
        );
        assert_eq!(
            key(r#"{"t":"click","x":-1,"y":2}"#),
            None,
            "no negative cells"
        );
        for junk in [
            "",
            "not json",
            r#"{"t":"down","k":"Shift"}"#,
            r#"{"t":"down","k":"F13"}"#,
            r#"{"t":"size","w":0,"h":5}"#,
            r#"{"t":"size","w":99999,"h":5}"#,
            r#"{"t":"size","w":800,"h":600,"z":5000}"#,
            r#"{"t":"size","w":800,"h":600,"a":9}"#,
            r#"{"t":"exec","k":"rm"}"#,
        ] {
            assert_eq!(key(junk), None, "{junk}");
        }
        let long = format!(r#"{{"t":"down","k":"a","pad":"{}"}}"#, "x".repeat(300));
        assert_eq!(key(&long), None);
    }
}
