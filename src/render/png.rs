//! PNG output: pixel canvases (sprites, tiles, the logo) and whole screens as the browser
//! shows them (screenshots). This is how the art is checked by eye, and how README images are made.

use super::canvas::Canvas;
use super::font::{GLYPH_H, GLYPH_W, glyph};
use super::palette::Rgb;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use std::io::Write;
use std::path::Path;

pub const SCREEN_BG: Rgb = Rgb(0x14, 0x10, 0x1c);
pub const SCREEN_FG: Rgb = Rgb(0xe2, 0xdf, 0xe8);

pub fn encode(canvas: &Canvas, out: impl Write) -> Result<(), String> {
    let mut enc = png::Encoder::new(out, canvas.width as u32, canvas.height as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = canvas.pixels.iter().flat_map(|c| [c.0, c.1, c.2]).collect();
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())
}

pub fn save(canvas: &Canvas, path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    encode(canvas, std::io::BufWriter::new(file))
}

pub fn ratatui_rgb(c: Color, default: Rgb) -> Rgb {
    const BASE: [Rgb; 16] = [
        Rgb(0, 0, 0),
        Rgb(170, 0, 0),
        Rgb(0, 170, 0),
        Rgb(170, 85, 0),
        Rgb(0, 0, 170),
        Rgb(170, 0, 170),
        Rgb(0, 170, 170),
        Rgb(170, 170, 170),
        Rgb(85, 85, 85),
        Rgb(255, 85, 85),
        Rgb(85, 255, 85),
        Rgb(255, 255, 85),
        Rgb(85, 85, 255),
        Rgb(255, 85, 255),
        Rgb(85, 255, 255),
        Rgb(255, 255, 255),
    ];
    match c {
        Color::Reset => default,
        Color::Rgb(r, g, b) => Rgb(r, g, b),
        Color::Indexed(i) if i < 16 => BASE[i as usize],
        Color::Indexed(i) if i >= 232 => {
            let v = 8 + 10 * (i - 232);
            Rgb(v, v, v)
        }
        Color::Indexed(i) => {
            let i = i - 16;
            let lv = |n: u8| if n == 0 { 0 } else { 55 + 40 * n };
            Rgb(lv(i / 36), lv((i / 6) % 6), lv(i % 6))
        }
        Color::Black => BASE[0],
        Color::Red => BASE[1],
        Color::Green => BASE[2],
        Color::Yellow => BASE[3],
        Color::Blue => BASE[4],
        Color::Magenta => BASE[5],
        Color::Cyan => BASE[6],
        Color::Gray => BASE[7],
        Color::DarkGray => BASE[8],
        Color::LightRed => BASE[9],
        Color::LightGreen => BASE[10],
        Color::LightYellow => BASE[11],
        Color::LightBlue => BASE[12],
        Color::LightMagenta => BASE[13],
        Color::LightCyan => BASE[14],
        Color::White => BASE[15],
    }
}

/// Cell size in pixels at scale 1. 6x12 makes half a cell square (6x6).
pub const CW: usize = 6;
pub const CH: usize = 12;

/// The colours a cell shows: foreground and background after reverse and dim.
pub fn cell_colors(cell: &ratatui::buffer::Cell) -> (Rgb, Rgb) {
    let mut fg = ratatui_rgb(cell.fg, SCREEN_FG);
    let mut bg = ratatui_rgb(cell.bg, SCREEN_BG);
    if cell.modifier.contains(Modifier::REVERSED) {
        std::mem::swap(&mut fg, &mut bg);
    }
    if cell.modifier.contains(Modifier::DIM) {
        fg = fg.lerp(bg, 0.45);
    }
    if cell.modifier.contains(Modifier::BOLD) {
        fg = fg.lerp(Rgb(0xff, 0xff, 0xff), 0.18);
    }
    (fg, bg)
}

/// The first character of a cell: what decides its shape. Bold shows as a brighter colour
/// (see `cell_colors`), not a heavier shape.
pub fn cell_char(cell: &ratatui::buffer::Cell) -> char {
    cell.symbol().chars().next().unwrap_or(' ')
}

/// Which of a cell's 6x12 pixels take the foreground colour, one row per entry and one
/// bit per column (bit 5 is the leftmost). The same drawing as `screenshot`, so the browser
/// shows exactly what the screenshots do.
pub fn cell_mask(ch: char) -> [u8; CH] {
    const ON: Rgb = Rgb(255, 255, 255);
    const OFF: Rgb = Rgb(0, 0, 0);
    let mut c = Canvas::new(CW, CH, OFF);
    draw_cell(&mut c, 0, 0, ch, ON, OFF);
    let mut rows = [0u8; CH];
    for (y, row) in rows.iter_mut().enumerate() {
        for x in 0..CW {
            if c.get(x, y) == ON {
                *row |= 1 << (CW - 1 - x);
            }
        }
    }
    rows
}

/// Whether the bitmap font can draw `ch`; anything else would show as an empty box.
pub fn drawable(ch: char) -> bool {
    ch == ' ' || cell_mask(ch) != cell_mask('\u{E0FF}')
}

/// Render the cell grid as an image at scale 1: block characters become pixels, box-drawing
/// characters become lines, text uses the bitmap font. Art images are added by
/// `browser_shot`.
pub fn screenshot(buf: &Buffer) -> Canvas {
    let area = buf.area;
    let mut canvas = Canvas::new(
        area.width as usize * CW,
        area.height as usize * CH,
        SCREEN_BG,
    );
    for y in 0..area.height {
        for x in 0..area.width {
            let cell = &buf[(area.x + x, area.y + y)];
            let (fg, bg) = cell_colors(cell);
            let ox = x as i32 * CW as i32;
            let oy = y as i32 * CH as i32;
            canvas.fill_rect(ox, oy, CW as i32, CH as i32, bg);
            draw_cell(&mut canvas, ox, oy, cell_char(cell), fg, bg);
        }
    }
    canvas
}

/// The buffer as the browser shows it: cells of `CW * scale` x `CH * scale` pixels, with the
/// art images (from `Surface::take_layers`, drawn for that cell size) centred on their cells
/// and showing in the cells left as holes for them, and through the background of cells on a
/// veil (from `Surface::take_veils`), as the page draws them.
pub fn browser_shot(
    buf: &Buffer,
    layers: &[crate::render::surface::Layer],
    veils: &[ratatui::layout::Rect],
    scale: usize,
) -> Canvas {
    use crate::render::surface::{HOLE, VEIL_ALPHA};
    let scale = scale.max(1);
    let text = screenshot(buf).scaled(scale);
    let (cw, ch) = ((CW * scale) as i32, (CH * scale) as i32);
    // The art alone, over the page's black.
    let mut art = Canvas::new(text.width, text.height, Rgb(0, 0, 0));
    for layer in layers {
        let z = layer.zoom.max(1) as i32;
        let a = layer.area;
        let (pw, ph) = (
            layer.canvas.width as i32 * z,
            layer.canvas.height as i32 * z,
        );
        let ox = i32::from(a.x) * cw + (i32::from(a.width) * cw - pw) / 2;
        let oy = i32::from(a.y) * ch + (i32::from(a.height) * ch - ph) / 2;
        for y in 0..ph {
            for x in 0..pw {
                art.set(
                    ox + x,
                    oy + y,
                    layer.canvas.get((x / z) as usize, (y / z) as usize),
                );
            }
        }
    }
    let alpha = f32::from(VEIL_ALPHA) / 255.0;
    let mut out = text.clone();
    for pos in buf.area.positions() {
        let cell = &buf[pos];
        let veiled = veils.iter().any(|v| v.contains(pos));
        let hole = cell.symbol() == HOLE;
        if !hole && !veiled {
            continue;
        }
        let bg = cell_colors(cell).1;
        let x0 = i32::from(pos.x - buf.area.x) * cw;
        let y0 = i32::from(pos.y - buf.area.y) * ch;
        for py in y0..y0 + ch {
            for px in x0..x0 + cw {
                let under = art.get(px as usize, py as usize);
                if hole {
                    out.set(px, py, under);
                } else if text.get(px as usize, py as usize) == bg {
                    out.set(px, py, under.lerp(bg, alpha));
                }
            }
        }
    }
    out
}

fn draw_cell(c: &mut Canvas, ox: i32, oy: i32, ch: char, fg: Rgb, bg: Rgb) {
    let (w, h) = (CW as i32, CH as i32);
    let (mx, my) = (ox + w / 2 - 1, oy + h / 2 - 1);
    let hline =
        |c: &mut Canvas, x0: i32, x1: i32, thick: i32| c.fill_rect(x0, my, x1 - x0, thick, fg);
    let vline =
        |c: &mut Canvas, y0: i32, y1: i32, thick: i32| c.fill_rect(mx, y0, thick, y1 - y0, fg);
    match ch {
        ' ' => {}
        '▀' => c.fill_rect(ox, oy, w, h / 2, fg),
        '▄' => c.fill_rect(ox, oy + h / 2, w, h / 2, fg),
        '█' => c.fill_rect(ox, oy, w, h, fg),
        '▌' => c.fill_rect(ox, oy, w / 2, h, fg),
        '▐' => c.fill_rect(ox + w / 2, oy, w / 2, h, fg),
        '░' | '▒' | '▓' => {
            let keep = match ch {
                '░' => 4,
                '▒' => 2,
                _ => 1,
            };
            for yy in 0..h {
                for xx in 0..w {
                    let on = if keep == 1 {
                        (xx + yy) % 4 != 0
                    } else {
                        (xx + 2 * yy) % keep == 0
                    };
                    if on {
                        c.set(ox + xx, oy + yy, fg);
                    }
                }
            }
        }
        '─' | '━' | '═' => {
            hline(c, ox, ox + w, 1);
            if ch == '═' {
                c.fill_rect(ox, my + 2, w, 1, fg);
            }
        }
        '│' | '┃' | '║' => {
            vline(c, oy, oy + h, 1);
            if ch == '║' {
                c.fill_rect(mx + 2, oy, 1, h, fg);
            }
        }
        '┌' | '╭' | '╔' => {
            hline(c, mx, ox + w, 1);
            vline(c, my, oy + h, 1);
        }
        '┐' | '╮' | '╗' => {
            hline(c, ox, mx + 1, 1);
            vline(c, my, oy + h, 1);
        }
        '└' | '╰' | '╚' => {
            hline(c, mx, ox + w, 1);
            vline(c, oy, my + 1, 1);
        }
        '┘' | '╯' | '╝' => {
            hline(c, ox, mx + 1, 1);
            vline(c, oy, my + 1, 1);
        }
        '├' | '┤' | '┬' | '┴' | '┼' => {
            match ch {
                '├' => hline(c, mx, ox + w, 1),
                '┤' => hline(c, ox, mx + 1, 1),
                _ => hline(c, ox, ox + w, 1),
            }
            match ch {
                '┬' => vline(c, my, oy + h, 1),
                '┴' => vline(c, oy, my + 1, 1),
                _ => vline(c, oy, oy + h, 1),
            }
        }
        _ => {
            let rows = glyph(ch).unwrap_or([
                "#####", "#...#", "#...#", "#...#", "#...#", "#...#", "#####", ".....",
            ]);
            let gx = ox + ((CW - GLYPH_W) / 2) as i32;
            let gy = oy + ((CH - GLYPH_H) / 2) as i32;
            for (ry, row) in rows.iter().enumerate() {
                for (rx, bit) in row.chars().enumerate() {
                    if bit == '#' {
                        c.set(gx + rx as i32, gy + ry as i32, fg);
                    }
                }
            }
            let _ = bg;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    #[test]
    fn encodes_a_png() {
        let canvas = Canvas::new(3, 2, Rgb(1, 2, 3));
        let mut out = Vec::new();
        encode(&canvas, &mut out).unwrap();
        assert_eq!(&out[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn masks_match_the_screenshot_drawing() {
        assert_eq!(cell_mask(' '), [0; CH]);
        let top = cell_mask('▀');
        assert!(top[..CH / 2].iter().all(|r| *r == 0b111111));
        assert!(top[CH / 2..].iter().all(|r| *r == 0));
        let a = cell_mask('A');
        assert!(a.iter().any(|r| *r != 0));
    }

    #[test]
    fn screenshot_maps_half_blocks_to_square_pixels() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
        buf[(0, 0)]
            .set_symbol("▀")
            .set_fg(Color::Rgb(255, 0, 0))
            .set_bg(Color::Rgb(0, 0, 255));
        let shot = screenshot(&buf);
        assert_eq!(shot.get(0, 0), Rgb(255, 0, 0));
        assert_eq!(shot.get(5, 11), Rgb(0, 0, 255));
    }
}
