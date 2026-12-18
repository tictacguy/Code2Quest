//! Where pixel art ends up. In a terminal a canvas becomes half-block cells, two art pixels per
//! cell. In the browser the cells only carry the text: art is sent as images at full
//! resolution, shown under the text grid at a whole number of device pixels per art pixel,
//! and the cells it covers are left as holes the image shows through.

use super::canvas::Canvas;
use super::term::{ColorMode, paint};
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

#[derive(Debug, Default)]
pub struct Surface {
    /// In the browser: device pixels per cell, across and down.
    cell: Option<(u32, u32)>,
    layers: RefCell<Vec<Layer>>,
}

impl Surface {
    /// Art goes into the cells as half blocks (terminals, screenshots).
    pub fn cells() -> Surface {
        Surface::default()
    }

    /// Art goes into images, for cells of `w` x `h` device pixels; None goes back to cells.
    pub fn set_cell_size(&mut self, cell: Option<(u32, u32)>) {
        self.cell = cell.filter(|&(w, h)| w > 0 && h > 0);
    }

    /// Whether art is drawn as images (and can always use full-size tiles).
    pub fn images(&self) -> bool {
        self.cell.is_some()
    }

    /// Device pixels per art pixel for an image over `area`.
    fn zoom(&self, area: Rect) -> u32 {
        let (cw, ch) = self.cell.unwrap_or((1, 1));
        let (w, h) = (u32::from(area.width) * cw, u32::from(area.height) * ch);
        (w / AIM_W).min(h / AIM_H).max(1)
    }

    /// The size in art pixels of the canvas to draw for `area`.
    pub fn size(&self, area: Rect) -> (i32, i32) {
        match self.cell {
            None => (i32::from(area.width), i32::from(area.height) * 2),
            Some((cw, ch)) => {
                let z = self.zoom(area);
                (
                    (u32::from(area.width) * cw / z) as i32,
                    (u32::from(area.height) * ch / z) as i32,
                )
            }
        }
    }

    /// Show `canvas`, drawn at `size(area)`, in `area`.
    pub fn paint(&self, buf: &mut Buffer, area: Rect, canvas: &Canvas, mode: ColorMode) {
        if self.cell.is_none() {
            paint(buf, area, canvas, mode);
            return;
        }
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
        self.layers.borrow_mut().push(Layer {
            area,
            zoom: self.zoom(area),
            canvas: canvas.clone(),
        });
    }

    /// The images painted since the last call, bottom first.
    pub fn take_layers(&self) -> Vec<Layer> {
        std::mem::take(&mut self.layers.borrow_mut())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Rgb;

    #[test]
    fn terminals_get_two_pixels_per_cell() {
        let s = Surface::cells();
        assert_eq!(s.size(Rect::new(0, 0, 100, 30)), (100, 60));
        assert!(!s.images());
    }

    #[test]
    fn browsers_get_full_resolution_at_a_whole_zoom() {
        let mut s = Surface::cells();
        // 3 device pixels per cell pixel: cells of 18 x 36.
        s.set_cell_size(Some((18, 36)));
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
        let mut s = Surface::cells();
        s.set_cell_size(Some((12, 24)));
        let area = Rect::new(0, 0, 4, 2);
        let mut buf = Buffer::empty(Rect::new(0, 0, 6, 3));
        let (w, h) = s.size(area);
        let canvas = Canvas::new(w as usize, h as usize, Rgb(1, 2, 3));
        s.paint(&mut buf, area, &canvas, ColorMode::TrueColor);
        assert_eq!(buf[(3, 1)].symbol(), HOLE);
        assert_eq!(buf[(4, 1)].symbol(), " ");
        let layers = s.take_layers();
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].canvas, canvas);
        assert!(s.take_layers().is_empty());
    }
}
