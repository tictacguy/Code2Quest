//! The game in a browser page. The page only shows the frames it is given and hands back the
//! keys and clicks; the game itself runs in Rust. On a computer it runs in this process and a local
//! server carries frames and keys over a WebSocket (`local`, `server`). Online it runs in the
//! page itself, compiled to WebAssembly, and the page calls it directly. Both go through the
//! same `Screen` and the same messages (`proto`).

pub mod proto;

#[cfg(not(target_arch = "wasm32"))]
mod local;
#[cfg(not(target_arch = "wasm32"))]
pub mod server;
#[cfg(not(target_arch = "wasm32"))]
pub use local::*;

use crate::app::App;
use crate::render::png::{CH, CW};
use proto::{Encoder, Input, grid_for};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// One page showing the game: what it has been sent and the last key it is owed an answer for.
pub struct Screen {
    enc: Encoder,
    buf: Buffer,
    /// The last key event handled, echoed in every frame.
    ack: u32,
}

impl Default for Screen {
    fn default() -> Self {
        Screen::new()
    }
}

impl Screen {
    pub fn new() -> Screen {
        Screen {
            enc: Encoder::new(),
            buf: Buffer::empty(Rect::default()),
            ack: 0,
        }
    }

    /// Whether the page has said how big it is, so frames can be drawn for it.
    pub fn ready(&self) -> bool {
        self.enc.size().is_some()
    }

    /// Act on a message from the page.
    pub fn input(&mut self, app: &mut App, input: Input) {
        match input {
            Input::Key { event, seq } => {
                app.key(event);
                self.ack = seq;
            }
            Input::Size {
                w,
                h,
                ratio,
                adjust,
            } => {
                let (cols, rows, scale) = grid_for(w, h, ratio, adjust);
                self.enc.resize(cols, rows, scale);
                let s = u32::from(scale);
                app.surface.set_cell_size((CW as u32 * s, CH as u32 * s));
            }
            Input::Blur => app.keys_lost(),
            Input::Click { x, y } => app.click(x, y),
        }
    }

    /// Draw the game and return the message for the page, or None if nothing changed or the
    /// page has not said its size yet.
    pub fn frame(&mut self, app: &App) -> Option<Vec<u8>> {
        let (cols, rows) = self.enc.size()?;
        let area = Rect::new(0, 0, cols, rows);
        if self.buf.area != area {
            self.buf = Buffer::empty(area);
        } else {
            self.buf.reset();
        }
        app.render(&mut self.buf, area);
        let images = app.surface.take_layers();
        let veils = app.surface.take_veils();
        let hits: Vec<Rect> = app.hits.borrow().iter().map(|(r, _)| *r).collect();
        self.enc.frame(&self.buf, &images, &veils, &hits, self.ack)
    }
}
