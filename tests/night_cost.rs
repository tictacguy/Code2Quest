//! The night costs only what it draws: moonlight visits the pixels of its blades and the
//! glow of lamps the box around them, and both give the very picture they gave when they went
//! over the whole screen (kept here as the reference).

use code2quest::app::night::moonlight;
use code2quest::render::Rgb;
use code2quest::render::canvas::{Canvas, Light};

const MOON: Rgb = Rgb(0xd8, 0xdc, 0xf4);

/// Moonlight as it was: every pixel of the screen looked at.
fn old_moonlight(c: &mut Canvas, cam_x: i32, cam_y: i32) {
    for y in 0..c.height {
        for x in 0..c.width {
            let p = c.get(x, y);
            if p.luma() < 105.0 {
                continue;
            }
            let (wx, wy) = (x as i32 + cam_x, y as i32 + cam_y);
            let along = (wx + wy / 2).rem_euclid(112);
            let amount = match along {
                0..=3 | 20..=23 => 0.10,
                4..=19 => 0.2,
                _ => continue,
            };
            c.set(x as i32, y as i32, p.lerp(MOON, amount));
        }
    }
}

/// The glow as it was: a sum over the whole screen.
fn old_glow(this: &mut Canvas, lights: &[Light], inner: Rgb, outer: Rgb, strength: f32) {
    // A 4x4 ordered dither: which pixels of a border take the next step up.
    const BAYER: [[f32; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0],
        [12.0, 4.0, 14.0, 6.0],
        [3.0, 11.0, 1.0, 9.0],
        [15.0, 7.0, 13.0, 5.0],
    ];
    let (w, h) = (this.width as i32, this.height as i32);
    let mut sum = vec![0.0f32; this.pixels.len()];
    for l in lights {
        let reach = l.radius * 1.6 + 8.0;
        let (x0, x1) = ((l.x as f32 - reach) as i32, (l.x as f32 + reach) as i32);
        let (y0, y1) = ((l.y as f32 - reach) as i32, (l.y as f32 + reach) as i32);
        for y in y0.max(0)..=y1.min(h - 1) {
            for x in x0.max(0)..=x1.min(w - 1) {
                let (dx, dy) = ((x - l.x) as f32, (y - l.y) as f32);
                let t = 1.0 - (dx * dx + dy * dy).sqrt() / reach;
                if t > 0.0 {
                    let i = (y * w + x) as usize;
                    sum[i] += t * t * (3.0 - 2.0 * t);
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
    for (i, b) in sum.into_iter().enumerate() {
        if b <= 0.0 {
            continue;
        }
        let (x, y) = (i % this.width, i / this.width);
        let d = (BAYER[y % 4][x % 4] + 0.5) / 16.0;
        let step = (b.min(1.0) * 3.0 + d - 0.5).floor().clamp(0.0, 3.0);
        if step == 0.0 {
            continue;
        }
        let k = step / 3.0;
        let warm = outer.lerp(inner, k);
        let p = this.pixels[i];
        this.pixels[i] = p.lerp(tint(p, warm, k), strength * (0.45 + 0.55 * k));
    }
}

/// A canvas of light and dark pixels in a fixed pattern, so both paths have ground to light.
fn ground(w: usize, h: usize, seed: u32) -> Canvas {
    let mut c = Canvas::new(w, h, Rgb(0, 0, 0));
    let mut s = seed.wrapping_mul(2_654_435_761).max(1);
    for y in 0..h {
        for x in 0..w {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let v = (s % 256) as u8;
            c.set(x as i32, y as i32, Rgb(v, v.wrapping_add(40), v / 2 + 90));
        }
    }
    c
}

fn same(a: &Canvas, b: &Canvas) -> bool {
    a.width == b.width && a.height == b.height && a.pixels == b.pixels
}

#[test]
fn moonlight_gives_the_same_picture_for_less() {
    for (k, (cam_x, cam_y)) in [
        (0, 0),
        (200, 40),
        (-37, -59),
        (113, -1),
        (-224, 333),
        (5, 7),
    ]
    .into_iter()
    .enumerate()
    {
        for (w, h) in [(390, 256), (384, 270), (17, 9), (1, 1)] {
            let mut a = ground(w, h, k as u32 + 1);
            let mut b = a.clone();
            old_moonlight(&mut a, cam_x, cam_y);
            moonlight(&mut b, cam_x, cam_y);
            assert!(same(&a, &b), "camera {cam_x},{cam_y} on {w}x{h}");
        }
    }
}

#[test]
fn the_glow_gives_the_same_picture_for_less() {
    let lamp = |x, y, r| Light {
        x,
        y,
        radius: r,
        warm: None,
    };
    let cases: Vec<Vec<Light>> = vec![
        vec![],
        vec![lamp(100, 80, 20.0)],
        vec![lamp(100, 80, 20.0), lamp(130, 90, 28.0), lamp(-10, 5, 16.0)],
        vec![lamp(-200, -200, 10.0)],
        vec![lamp(389, 255, 40.0), lamp(0, 0, 40.0)],
        vec![lamp(195, 128, 300.0)],
    ];
    let (inner, outer) = (Rgb(0xf6, 0xe0, 0x7a), Rgb(0xe0, 0x7a, 0x3c));
    for (k, lights) in cases.iter().enumerate() {
        for strength in [0.4, 0.8] {
            let mut a = ground(390, 256, k as u32 + 11);
            let mut b = a.clone();
            old_glow(&mut a, lights, inner, outer, strength);
            b.glow(lights, inner, outer, strength);
            assert!(same(&a, &b), "case {k} at {strength}");
        }
    }
}
