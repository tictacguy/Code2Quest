//! Where pixel art ends up. The cells only carry the text: art is sent as images at full
//! resolution, shown under the text grid at a whole number of device pixels per art pixel,
//! and the cells it covers are left as holes the image shows through.

use super::canvas::Canvas;
use super::png::{CH, CW};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::cell::RefCell;

/// The symbol of a cell that shows the image beneath it.
pub const HOLE: &str = "\u{E000}";

/// The least art, in pixels, an image area shows across and down: twenty 16 px tiles by
/// twelve. The zoom is the largest whole number that still leaves this much.
const AIM_W: u32 = 20 * 16;
const AIM_H: u32 = 12 * 16;

/// An image under the cells of `area`, `zoom` device pixels per art pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub area: Rect,
    pub zoom: u32,
    pub canvas: Canvas,
}

#[derive(Debug)]
pub struct Surface {
    /// Device pixels per cell, across and down.
    cell: (u32, u32),
    layers: RefCell<Vec<Layer>>,
}

impl Default for Surface {
    /// Cells of the bitmap font at scale 2, until the page says its size.
    fn default() -> Surface {
        Surface {
            cell: (CW as u32 * 2, CH as u32 * 2),
            layers: RefCell::default(),
        }
    }
}

impl Surface {
    /// Cells of `w` x `h` device pixels; a zero size is ignored.
    pub fn set_cell_size(&mut self, (w, h): (u32, u32)) {
        if w > 0 && h > 0 {
            self.cell = (w, h);
        }
    }

    /// Device pixels per art pixel for an image over `area`.
    fn zoom(&self, area: Rect) -> u32 {
        let (cw, ch) = self.cell;
        let (w, h) = (u32::from(area.width) * cw, u32::from(area.height) * ch);
        (w / AIM_W).min(h / AIM_H).max(1)
    }

    /// The size in art pixels of the canvas to draw for `area`.
    pub fn size(&self, area: Rect) -> (i32, i32) {
        let (cw, ch) = self.cell;
        let z = self.zoom(area);
        (
            (u32::from(area.width) * cw / z) as i32,
            (u32::from(area.height) * ch / z) as i32,
        )
    }

    /// Show `canvas`, drawn at `size(area)`, in `area`.
    pub fn paint(&self, buf: &mut Buffer, area: Rect, canvas: &Canvas) {
        self.push(buf, area, self.zoom(area), canvas.clone());
    }

    /// Show `canvas` from the top left of `area` with square art pixels half a cell tall,
    /// two to a cell down and one across: small art such as portraits and the minimap.
    /// Whatever does not fit is cut off, and the cells right of or below it are left alone.
    pub fn paint_small(&self, buf: &mut Buffer, area: Rect, canvas: &Canvas) {
        let cols = canvas.width.min(usize::from(area.width));
        let rows = (canvas.height / 2).min(usize::from(area.height));
        if cols == 0 || rows == 0 {
            return;
        }
        let mut cut = Canvas::new(cols, rows * 2, canvas.get(0, 0));
        cut.blit(canvas, 0, 0);
        let (cw, ch) = self.cell;
        let zoom = cw.min(ch / 2).max(1);
        let area = Rect::new(area.x, area.y, cols as u16, rows as u16);
        self.push(buf, area, zoom, cut);
    }

    fn push(&self, buf: &mut Buffer, area: Rect, zoom: u32, canvas: Canvas) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.reset();
                    cell.set_symbol(HOLE);
                }
            }
        }
        self.layers.borrow_mut().push(Layer { area, zoom, canvas });
    }

    /// The images painted since the last call, bottom first.
    pub fn take_layers(&self) -> Vec<Layer> {
        std::mem::take(&mut self.layers.borrow_mut())
    }

    /// Show `canvas` whole from the top left of `area`, at the largest whole zoom that fits
    /// (at least 1, cut to the area if even that does not fit): portraits and figures whose
    /// size depends on the art. Only the cells it covers become holes; the canvas is padded to
    /// whole cells with its top left colour, so draw it on its own background.
    pub fn paint_fit(&self, buf: &mut Buffer, area: Rect, canvas: &Canvas) {
        let (cw, ch) = self.cell;
        let (aw, ah) = (u32::from(area.width) * cw, u32::from(area.height) * ch);
        let (w, h) = (canvas.width as u32, canvas.height as u32);
        if w == 0 || h == 0 || aw == 0 || ah == 0 {
            return;
        }
        let zoom = (aw / w).min(ah / h).max(1);
        let cols = (w * zoom).div_ceil(cw).min(u32::from(area.width));
        let rows = (h * zoom).div_ceil(ch).min(u32::from(area.height));
        let mut padded = Canvas::new(
            (cols * cw).div_ceil(zoom) as usize,
            (rows * ch).div_ceil(zoom) as usize,
            canvas.get(0, 0),
        );
        padded.blit(canvas, 0, 0);
        let area = Rect::new(area.x, area.y, cols as u16, rows as u16);
        self.push(buf, area, zoom, padded);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Rgb;

    #[test]
    fn browsers_get_full_resolution_at_a_whole_zoom() {
        let mut s = Surface::default();
        // 3 device pixels per cell pixel: cells of 18 x 36.
        s.set_cell_size((18, 36));
        // A map area of 226 x 76 cells is 4068 x 2736 device pixels: zoom 12 leaves
        // 339 x 228 art pixels, more than twenty tiles by twelve.
        let area = Rect::new(0, 0, 226, 76);
        assert_eq!(s.zoom(area), 12);
        assert_eq!(s.size(area), (339, 228));
        // Tiny areas still get one device pixel per art pixel.
        assert_eq!(s.zoom(Rect::new(0, 0, 2, 2)), 1);
    }

    #[test]
    fn painting_leaves_holes_and_keeps_the_image() {
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        let area = Rect::new(0, 0, 4, 2);
        let mut buf = Buffer::empty(Rect::new(0, 0, 6, 3));
        let (w, h) = s.size(area);
        let canvas = Canvas::new(w as usize, h as usize, Rgb(1, 2, 3));
        s.paint(&mut buf, area, &canvas);
        assert_eq!(buf[(3, 1)].symbol(), HOLE);
        assert_eq!(buf[(4, 1)].symbol(), " ");
        let layers = s.take_layers();
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].canvas, canvas);
        assert!(s.take_layers().is_empty());
    }

    #[test]
    fn small_art_gets_square_pixels_half_a_cell_tall() {
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 10));
        // A 5 x 7 sprite: the odd last row does not fill a cell and is cut, as half blocks did.
        let canvas = Canvas::new(5, 7, Rgb(9, 9, 9));
        s.paint_small(&mut buf, Rect::new(2, 1, 16, 8), &canvas);
        assert_eq!(buf[(6, 3)].symbol(), HOLE);
        assert_eq!(buf[(7, 3)].symbol(), " ", "right of the art is left alone");
        assert_eq!(buf[(6, 4)].symbol(), " ", "below the art is left alone");
        let layers = s.take_layers();
        assert_eq!(layers[0].area, Rect::new(2, 1, 5, 3));
        assert_eq!(layers[0].zoom, 12);
        assert_eq!((layers[0].canvas.width, layers[0].canvas.height), (5, 6));
        // Bigger than the area: cut to it.
        s.paint_small(
            &mut buf,
            Rect::new(0, 0, 3, 2),
            &Canvas::new(16, 16, Rgb(1, 1, 1)),
        );
        let layers = s.take_layers();
        assert_eq!(layers[0].area, Rect::new(0, 0, 3, 2));
        assert_eq!((layers[0].canvas.width, layers[0].canvas.height), (3, 4));
    }

    #[test]
    fn fitted_art_takes_the_largest_whole_zoom() {
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 20));
        // A 16 x 16 portrait in 16 x 8 cells: zoom 12, the same as `paint_small`.
        let area = Rect::new(1, 1, 16, 8);
        s.paint_fit(&mut buf, area, &Canvas::new(16, 16, Rgb(1, 1, 1)));
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (12, area));
        assert_eq!((l[0].canvas.width, l[0].canvas.height), (16, 16));
        // A 24 x 24 portrait in the same box: zoom 8, still the whole box.
        s.paint_fit(&mut buf, area, &Canvas::new(24, 24, Rgb(1, 1, 1)));
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (8, area));
        assert_eq!((l[0].canvas.width, l[0].canvas.height), (24, 24));
        // 20 x 20 at zoom 9 is 180 x 180: 15 x 8 cells, padded to 20 x 22 art pixels.
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 20));
        s.paint_fit(&mut buf, area, &Canvas::new(20, 20, Rgb(1, 1, 1)));
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (9, Rect::new(1, 1, 15, 8)));
        assert_eq!((l[0].canvas.width, l[0].canvas.height), (20, 22));
        assert_eq!(buf[(15, 8)].symbol(), HOLE);
        assert_eq!(buf[(16, 8)].symbol(), " ", "right of the art is left alone");
        // Too big even at zoom 1: cut to the area.
        s.paint_fit(
            &mut buf,
            Rect::new(0, 0, 2, 1),
            &Canvas::new(100, 100, Rgb(1, 1, 1)),
        );
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (1, Rect::new(0, 0, 2, 1)));
    }
}
