//! An RGB pixel buffer. Scenes draw tiles and sprites here, then it goes to the browser as an
//! image under the text (or the PNG exporter writes it out).

use super::palette::{Palette, Rgb};
use super::sprite::{Frame, Sprite};

#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Rgb>,
}

/// A 4x4 ordered dither: which pixels of a border take the next step up.
const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// How a warm light (`Light::warm`) fades: full out to this share of its radius, then down to
/// nothing `WARM_FADE` pixels past the radius, in `WARM_STEPS` dithered steps.
pub const WARM_FULL: f32 = 0.5;
pub const WARM_FADE: f32 = 24.0;
pub const WARM_STEPS: f32 = 8.0;
/// How strongly a warm light tints what it lights, at its brightest.
pub const WARM_TINT: f32 = 0.28;

/// How bright a warm light is at distance `d` from it, before dithering: 1 out to
/// `WARM_FULL` of the radius, then a smoothstep down to 0 at `WARM_FADE` past the radius.
pub fn warm_falloff(d: f32, radius: f32) -> f32 {
    let (from, to) = (radius * WARM_FULL, radius + WARM_FADE);
    let t = ((d - from) / (to - from)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// A light source for `Canvas::lit`, in canvas pixels.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub x: i32,
    pub y: i32,
    pub radius: f32,
    pub warm: Option<Rgb>,
}

/// How to draw a sprite.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawOpts<'a> {
    pub flip: bool,
    /// Every opaque pixel in this colour (hit flash, silhouette).
    pub flash: Option<Rgb>,
    /// Palette remap: index -> index (appearance variants).
    pub recolor: Option<&'a [(u8, u8)]>,
    /// Blend opaque pixels toward a colour by an amount 0..1.
    pub blend: Option<(Rgb, f32)>,
    /// Draw only every other pixel in a checker pattern (fading, ghosts).
    pub dither: bool,
    /// Canvas pixels per sprite pixel, across and down; 0 counts as 1.
    pub zoom: u32,
}

impl Canvas {
    pub fn new(width: usize, height: usize, fill: Rgb) -> Canvas {
        Canvas {
            width,
            height,
            pixels: vec![fill; width * height],
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Rgb {
        self.pixels[y * self.width + x]
    }

    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.pixels[y as usize * self.width + x as usize] = c;
        }
    }

    pub fn fill(&mut self, c: Rgb) {
        self.pixels.fill(c);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y.max(0)..(y + h).min(self.height as i32) {
            for xx in x.max(0)..(x + w).min(self.width as i32) {
                self.pixels[yy as usize * self.width + xx as usize] = c;
            }
        }
    }

    pub fn draw_frame(
        &mut self,
        palette: &Palette,
        sprite: &Sprite,
        frame: &Frame,
        x: i32,
        y: i32,
        opts: DrawOpts,
    ) {
        let z = opts.zoom.max(1) as usize;
        for oy in 0..sprite.height * z {
            let py = y + oy as i32;
            if py < 0 || py >= self.height as i32 {
                continue;
            }
            let sy = oy / z;
            for ox in 0..sprite.width * z {
                let px = x + ox as i32;
                if px < 0 || px >= self.width as i32 {
                    continue;
                }
                if opts.dither && (px + py) % 2 == 0 {
                    continue;
                }
                let sx = ox / z;
                let src_x = if opts.flip { sprite.width - 1 - sx } else { sx };
                let Some(mut idx) = frame.pixels[sy * sprite.width + src_x] else {
                    continue;
                };
                if let Some(map) = opts.recolor
                    && let Some((_, to)) = map.iter().find(|(from, _)| *from == idx)
                {
                    idx = *to;
                }
                let mut c = opts.flash.unwrap_or(palette.colors[idx as usize]);
                if let Some((toward, t)) = opts.blend {
                    c = c.lerp(toward, t);
                }
                self.pixels[py as usize * self.width + px as usize] = c;
            }
        }
    }

    pub fn draw(
        &mut self,
        palette: &Palette,
        sprite: &Sprite,
        frame: &str,
        x: i32,
        y: i32,
        opts: DrawOpts,
    ) {
        let f = sprite.frame_or_first(frame);
        self.draw_frame(palette, sprite, f, x, y, opts);
    }

    /// Copy another canvas onto this one.
    pub fn blit(&mut self, src: &Canvas, x: i32, y: i32) {
        for sy in 0..src.height {
            for sx in 0..src.width {
                self.set(x + sx as i32, y + sy as i32, src.get(sx, sy));
            }
        }
    }

    /// Blend every pixel toward a colour (night, dusk, fades).
    pub fn tint(&mut self, toward: Rgb, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        for p in &mut self.pixels {
            *p = p.lerp(toward, amount);
        }
    }

    /// Multiply toward darkness keeping hue: used for lighting at night with a warm light radius.
    pub fn darken_outside(&mut self, cx: i32, cy: i32, radius: f32, amount: f32, shade: Rgb) {
        for y in 0..self.height {
            for x in 0..self.width {
                let dx = x as f32 - cx as f32;
                let dy = y as f32 - cy as f32;
                let d = (dx * dx + dy * dy).sqrt();
                // Stepped falloff in 4 bands keeps the pixel-art look (no smooth gradients).
                let band = ((d - radius) / 6.0).clamp(0.0, 4.0).floor() / 4.0;
                if band > 0.0 {
                    let i = y * self.width + x;
                    self.pixels[i] = self.pixels[i].lerp(shade, amount * band);
                }
            }
        }
    }

    /// Darken toward a colour everywhere except near lights. The party's lantern (no warm
    /// colour) is full out to its radius, then falls off in four steps. A warm light (a torch,
    /// a rune) fades softly in dithered steps (`warm_falloff`, no smooth gradient, to keep the
    /// pixel-art look) and tints what it reaches. The dark goes by the brightest light of
    /// all; the tint by the brightest warm one, so it does not stop short where the lantern
    /// takes over.
    pub fn lit(&mut self, toward: Rgb, amount: f32, lights: &[Light]) {
        if amount <= 0.0 {
            return;
        }
        for y in 0..self.height {
            for x in 0..self.width {
                let dither = (BAYER[y % 4][x % 4] + 0.5) / 16.0;
                let mut best = 0.0f32;
                let mut warm: Option<(Rgb, f32)> = None;
                for l in lights {
                    let dx = x as f32 - l.x as f32;
                    let dy = y as f32 - l.y as f32;
                    let d = (dx * dx + dy * dy).sqrt();
                    let b = match l.warm {
                        None if d <= l.radius => 1.0,
                        None => 1.0 - (((d - l.radius) / 6.0).floor() + 1.0).min(4.0) / 4.0,
                        Some(_) => {
                            let s = warm_falloff(d, l.radius) * WARM_STEPS + dither;
                            s.floor().min(WARM_STEPS) / WARM_STEPS
                        }
                    };
                    best = best.max(b);
                    if let Some(c) = l.warm
                        && warm.is_none_or(|(_, w)| b > w)
                    {
                        warm = Some((c, b));
                    }
                }
                let i = y * self.width + x;
                let mut p = self.pixels[i].lerp(toward, amount * (1.0 - best));
                if let Some((c, b)) = warm {
                    p = p.lerp(c, WARM_TINT * b * b);
                }
                self.pixels[i] = p;
            }
        }
    }

    /// Warm pools of light around fixed sources, with nothing darkened elsewhere: outdoors
    /// after dark. Each pool fades from its source out to well past its radius in three steps,
    /// `outer` at the rim to `inner` at the heart, with a dithered border between steps so
    /// there is no hard edge. Pools that overlap add up. It only lightens.
    pub fn glow(&mut self, lights: &[Light], inner: Rgb, outer: Rgb, strength: f32) {
        let (w, h) = (self.width as i32, self.height as i32);
        // Each pool's square on the canvas; the work stays inside the box around them all, so
        // a screen with no lamp in view costs nothing.
        let pools: Vec<(&Light, f32, i32, i32, i32, i32)> = lights
            .iter()
            .map(|l| {
                let reach = l.radius * 1.6 + 8.0;
                let (x0, x1) = ((l.x as f32 - reach) as i32, (l.x as f32 + reach) as i32);
                let (y0, y1) = ((l.y as f32 - reach) as i32, (l.y as f32 + reach) as i32);
                (l, reach, x0.max(0), x1.min(w - 1), y0.max(0), y1.min(h - 1))
            })
            .filter(|&(_, _, x0, x1, y0, y1)| x0 <= x1 && y0 <= y1)
            .collect();
        let Some(bx0) = pools.iter().map(|p| p.2).min() else {
            return;
        };
        let bx1 = pools.iter().map(|p| p.3).max().unwrap_or(bx0);
        let by0 = pools.iter().map(|p| p.4).min().unwrap_or(0);
        let by1 = pools.iter().map(|p| p.5).max().unwrap_or(by0);
        let bw = (bx1 - bx0 + 1) as usize;
        let mut sum = vec![0.0f32; bw * (by1 - by0 + 1) as usize];
        for &(l, reach, x0, x1, y0, y1) in &pools {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (dx, dy) = ((x - l.x) as f32, (y - l.y) as f32);
                    let t = 1.0 - (dx * dx + dy * dy).sqrt() / reach;
                    if t > 0.0 {
                        sum[(y - by0) as usize * bw + (x - bx0) as usize] +=
                            t * t * (3.0 - 2.0 * t);
                    }
                }
            }
        }
        // The light takes the lamp's hue and a little more brightness than the pixel had, so
        // a pale path turns amber instead of white. Where that would clip, a screen blend
        // stands in: the glow never darkens.
        let screen = |a: u8, b: u8| 255 - ((255 - u16::from(a)) * (255 - u16::from(b)) / 255) as u8;
        let tint = |p: Rgb, warm: Rgb, k: f32| {
            let s = p.luma() * (1.2 + 0.5 * k) / warm.luma().max(1.0);
            let c = |w: u8| (f32::from(w) * s).round().min(255.0) as u8;
            let lit = Rgb(c(warm.0), c(warm.1), c(warm.2));
            if lit.luma() >= p.luma() {
                lit
            } else {
                Rgb(
                    screen(p.0, warm.0),
                    screen(p.1, warm.1),
                    screen(p.2, warm.2),
                )
            }
        };
        for (k, b) in sum.into_iter().enumerate() {
            if b <= 0.0 {
                continue;
            }
            let (x, y) = (bx0 as usize + k % bw, by0 as usize + k / bw);
            let i = y * self.width + x;
            let d = (BAYER[y % 4][x % 4] + 0.5) / 16.0;
            let step = (b.min(1.0) * 3.0 + d - 0.5).floor().clamp(0.0, 3.0);
            if step == 0.0 {
                continue;
            }
            let k = step / 3.0;
            let warm = outer.lerp(inner, k);
            let p = self.pixels[i];
            self.pixels[i] = p.lerp(tint(p, warm, k), strength * (0.45 + 0.55 * k));
        }
    }

    /// Half-size copy for compact layouts. Each 2x2 block keeps its most common colour, and
    /// on a tie the darkest one, so outlines survive.
    pub fn half(&self) -> Canvas {
        let w = self.width / 2;
        let h = self.height / 2;
        let mut out = Canvas::new(w.max(1), h.max(1), Rgb(0, 0, 0));
        for y in 0..h {
            for x in 0..w {
                let block = [
                    self.get(2 * x, 2 * y),
                    self.get(2 * x + 1, 2 * y),
                    self.get(2 * x, 2 * y + 1),
                    self.get(2 * x + 1, 2 * y + 1),
                ];
                let mut best = block[0];
                let mut best_n = 0;
                for c in block {
                    let n = block.iter().filter(|o| **o == c).count();
                    if n > best_n || (n == best_n && c.luma() < best.luma()) {
                        best = c;
                        best_n = n;
                    }
                }
                out.pixels[y * w + x] = best;
            }
        }
        out
    }

    /// A copy brought down to `height` pixels (and the width in proportion), never larger.
    /// Like [`Canvas::half`], each block of the original keeps its most common colour, and on
    /// a tie the darkest one, so outlines survive at any ratio.
    pub fn shrink(&self, height: usize) -> Canvas {
        let th = height.clamp(1, self.height.max(1));
        let tw = (self.width * th / self.height.max(1)).max(1);
        let mut out = Canvas::new(tw, th, Rgb(0, 0, 0));
        let mut block = Vec::new();
        for y in 0..th {
            let (y0, y1) = (
                y * self.height / th,
                ((y + 1) * self.height / th).max(y * self.height / th + 1),
            );
            for x in 0..tw {
                let (x0, x1) = (
                    x * self.width / tw,
                    ((x + 1) * self.width / tw).max(x * self.width / tw + 1),
                );
                block.clear();
                for sy in y0..y1.min(self.height) {
                    for sx in x0..x1.min(self.width) {
                        block.push(self.get(sx, sy));
                    }
                }
                let mut best = block[0];
                let mut best_n = 0;
                for &c in &block {
                    let n = block.iter().filter(|o| **o == c).count();
                    if n > best_n || (n == best_n && c.luma() < best.luma()) {
                        best = c;
                        best_n = n;
                    }
                }
                out.pixels[y * tw + x] = best;
            }
        }
        out
    }

    /// Integer upscale, used by the PNG exporter.
    pub fn scaled(&self, factor: usize) -> Canvas {
        let f = factor.max(1);
        let mut out = Canvas::new(self.width * f, self.height * f, Rgb(0, 0, 0));
        for y in 0..out.height {
            for x in 0..out.width {
                out.pixels[y * out.width + x] = self.get(x / f, y / f);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::sprite;

    #[test]
    fn shrinking_by_two_is_halving_and_any_ratio_keeps_the_proportions() {
        let mut c = Canvas::new(6, 4, Rgb(255, 255, 255));
        for (i, p) in c.pixels.iter_mut().enumerate() {
            if i % 3 == 0 {
                *p = Rgb(0, 0, 0);
            }
        }
        assert_eq!(c.shrink(2), c.half());
        let s = Canvas::new(96, 96, Rgb(1, 2, 3)).shrink(46);
        assert_eq!((s.width, s.height), (46, 46));
        assert!(s.pixels.iter().all(|p| *p == Rgb(1, 2, 3)));
        // Never larger than it was.
        assert_eq!(c.shrink(10).height, 4);
    }

    #[test]
    fn draws_with_transparency_flip_and_clip() {
        let pal = Palette::parse("[[color]]\nkey='K'\nname='ink'\nhex='#000000'\n[[color]]\nkey='W'\nname='w'\nhex='#ffffff'").unwrap();
        let s = &sprite::parse("t", "sprite s\nsize 2 1\nframe a\nW.\n", &pal).unwrap()[0];
        let bg = Rgb(9, 9, 9);
        let mut c = Canvas::new(3, 1, bg);
        c.draw(&pal, s, "a", 0, 0, DrawOpts::default());
        assert_eq!(c.pixels, vec![Rgb(255, 255, 255), bg, bg]);
        let mut c = Canvas::new(3, 1, bg);
        c.draw(
            &pal,
            s,
            "a",
            0,
            0,
            DrawOpts {
                flip: true,
                ..Default::default()
            },
        );
        assert_eq!(c.pixels, vec![bg, Rgb(255, 255, 255), bg]);
        let mut c = Canvas::new(3, 1, bg);
        c.draw(&pal, s, "a", -5, 0, DrawOpts::default());
        assert_eq!(c.pixels, vec![bg, bg, bg]);
    }

    #[test]
    fn half_keeps_dark_outlines_on_ties() {
        let mut c = Canvas::new(2, 2, Rgb(200, 200, 200));
        c.set(0, 0, Rgb(0, 0, 0));
        c.set(1, 1, Rgb(0, 0, 0));
        assert_eq!(c.half().pixels, vec![Rgb(0, 0, 0)]);
    }
}
