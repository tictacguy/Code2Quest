//! A place's banner: arriving from somewhere else, once the scene is out of black, a board
//! with the place's emblem and name drops in from the top of the map, bounces, sways, stays a
//! moment and goes back up. It never stops the party; Enter or Esc takes it away at once.
//! With effects off it shows still for the same time.

use super::App;
use crate::content::BannerFrame;
use crate::render::{Canvas, DrawOpts};
use crate::ui::{self, INK, LEMON};

/// How long a banner stays, in frames: about two and a half seconds.
pub const BANNER_FRAMES: u32 = 75;
/// Frames of the drop, and of the way back up at the end.
const DROP: u32 = 10;
const RISE: u32 = 12;

/// The banner of the place just arrived in.
#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub place: String,
    /// Frames shown so far; it starts once the fade-in is over.
    pub age: u32,
}

impl Banner {
    pub fn new(place: &str) -> Banner {
        Banner {
            place: place.into(),
            age: 0,
        }
    }

    /// Where the board hangs at `age`, in art pixels from where it rests: up (negative) while
    /// it drops, hops and goes, and to the side while it sways. `height` is the board's.
    fn offset(&self, height: i32, animate: bool) -> (i32, i32) {
        if !animate {
            return (0, 0);
        }
        let a = self.age as f32;
        let h = height as f32;
        let y = if self.age < DROP {
            // Falling faster and faster, as things do.
            let p = a / DROP as f32;
            -h * (1.0 - p * p)
        } else if self.age >= BANNER_FRAMES - RISE {
            let p = (self.age - (BANNER_FRAMES - RISE)) as f32 / RISE as f32;
            -h * p * p
        } else {
            // Hops that die away after it lands.
            let t = a - DROP as f32;
            -6.0 * (-t / 6.0).exp() * (t * std::f32::consts::PI / 7.0).sin().abs()
        };
        let x = 3.0 * (-a / 20.0).exp() * (a * std::f32::consts::TAU / 24.0).sin();
        (x.round() as i32, y.round() as i32)
    }
}

/// Draw the banner, if one is showing, over the map's `canvas`, hanging from the middle of
/// its top edge: about half as wide as the map, the place's board with its emblem and name.
pub fn draw(app: &App, canvas: &mut Canvas) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let Some(b) = &s.banner else {
        return;
    };
    if app.darkness().is_some() || app.talk_darkness().is_some() {
        return;
    }
    let Some(place) = app.ctx.content.places.get(&b.place) else {
        return;
    };
    let art = &app.ctx.art;
    let (Some(boards), Some(emblems)) = (art.sprite("banners"), art.sprite("emblems")) else {
        return;
    };
    let key = place.frame.key();
    let (l, m, r) = (format!("{key}_l"), format!("{key}_m"), format!("{key}_r"));
    if [&l, &m, &r].iter().any(|f| boards.frame(f).is_none()) {
        return;
    }
    // The emblem as drawn, whatever room its frame leaves around it.
    let emblem = emblems.frame(&place.emblem);
    let Some((ex, ey, ew, eh)) = emblem.and_then(|f| emblems.bounds(f)) else {
        return;
    };
    let tw = boards.width;
    // Enough middle pieces for the emblem and the name side by side, and for half the map.
    let text_w = ui::canvas_text_width(&place.name).max(0) as usize;
    let group = ew + 6 + text_w;
    let mut middles = (group + 24).saturating_sub(2 * tw).div_ceil(tw).max(2);
    while (3 + middles) * tw <= canvas.width / 2 {
        middles += 1;
    }
    let w = (2 + middles) * tw;
    let (dx, dy) = b.offset(boards.height as i32, app.ctx.settings.effects);
    let x = (canvas.width as i32 - w as i32) / 2 + dx;
    let o = DrawOpts::default();
    canvas.draw(&art.palette, boards, &l, x, dy, o);
    for k in 0..middles {
        canvas.draw(&art.palette, boards, &m, x + ((1 + k) * tw) as i32, dy, o);
    }
    canvas.draw(
        &art.palette,
        boards,
        &r,
        x + ((1 + middles) * tw) as i32,
        dy,
        o,
    );
    // The emblem and the name side by side, in the middle of the board both ways.
    let x0 = x + (w - group) as i32 / 2;
    let mid = dy + middle(place.frame);
    let (left, top) = (x0 - ex as i32, mid - (eh / 2) as i32 - ey as i32);
    canvas.draw(&art.palette, emblems, &place.emblem, left, top, o);
    let tx = x0 + ew as i32 + 6;
    ui::canvas_text(canvas, tx, mid - 4, &place.name, LEMON, INK);
}

/// The row a board has its middle above, halfway between its mouldings: rows 16 to 55 of the
/// frame for the boards, and for the castle's cloth 19 to 46, between its two gold bands.
fn middle(board: BannerFrame) -> i32 {
    match board {
        BannerFrame::Village | BannerFrame::Dungeon | BannerFrame::Wild => 36,
        BannerFrame::Castle => 33,
    }
}
