//! Light in the dark: the party's lantern keeps its stepped edge, and warm lights (torches,
//! runes) fade softly and tint what they reach, whichever light is the brightest there.

use code2quest::render::canvas::{WARM_FADE, WARM_FULL, WARM_TINT, warm_falloff};
use code2quest::render::{Canvas, Light, Rgb};

const STONE: Rgb = Rgb(120, 110, 100);
const INK: Rgb = Rgb(10, 8, 20);
const AMBER: Rgb = Rgb(0xf7, 0xc0, 0x6a);
const SIZE: usize = 160;

fn lit(lights: &[Light], amount: f32) -> Canvas {
    let mut c = Canvas::new(SIZE, SIZE, STONE);
    c.lit(INK, amount, lights);
    c
}

fn torch(x: i32, y: i32, radius: f32) -> Light {
    Light {
        x,
        y,
        radius,
        warm: Some(AMBER),
    }
}

fn lantern(x: i32, y: i32, radius: f32) -> Light {
    Light {
        x,
        y,
        radius,
        warm: None,
    }
}

#[test]
fn a_warm_light_is_full_near_it_and_gone_past_its_fade() {
    let r = 20.0;
    let c = lit(&[torch(80, 80, r)], 0.9);
    let full = STONE.lerp(AMBER, WARM_TINT);
    let dark = STONE.lerp(INK, 0.9);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d = ((x as f32 - 80.0).powi(2) + (y as f32 - 80.0).powi(2)).sqrt();
            if d <= r * WARM_FULL {
                assert_eq!(c.get(x, y), full, "({x},{y}) at {d:.1} px: full light");
            } else if d >= r + WARM_FADE {
                assert_eq!(c.get(x, y), dark, "({x},{y}) at {d:.1} px: dark");
            }
        }
    }
}

#[test]
fn a_warm_light_fades_smoothly_and_never_brightens_outward() {
    let r = 20.0;
    let mut last = 1.0;
    for i in 0..=400 {
        let d = i as f32 * 0.25;
        let b = warm_falloff(d, r);
        assert!(b <= last + 1e-6, "brighter at {d} px than nearer");
        assert!((0.0..=1.0).contains(&b));
        last = b;
    }
    assert_eq!(warm_falloff(r * WARM_FULL, r), 1.0);
    assert_eq!(warm_falloff(r + WARM_FADE, r), 0.0);
    // Halfway through the fade it is half bright.
    let mid = (r * WARM_FULL + r + WARM_FADE) / 2.0;
    assert!((warm_falloff(mid, r) - 0.5).abs() < 1e-5);
}

#[test]
fn the_dithered_fade_has_no_hard_edge() {
    // Across the fade, the share of lit pixels on each ring steps down a little at a time:
    // no ring jumps from mostly lit to mostly dark.
    let r = 20.0;
    let c = lit(&[torch(80, 80, r)], 0.9);
    let dark = STONE.lerp(INK, 0.9);
    let mut rings = vec![(0usize, 0usize); 80];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d = ((x as f32 - 80.0).powi(2) + (y as f32 - 80.0).powi(2)).sqrt() as usize;
            if d < rings.len() {
                rings[d].0 += 1;
                rings[d].1 += usize::from(c.get(x, y) != dark);
            }
        }
    }
    let share: Vec<f32> = rings.iter().map(|&(n, l)| l as f32 / n as f32).collect();
    for d in 1..share.len() {
        assert!(
            share[d - 1] - share[d] < 0.35,
            "the light drops from {:.2} to {:.2} between {} and {d} px",
            share[d - 1],
            share[d],
            d - 1
        );
    }
}

#[test]
fn the_lantern_keeps_its_edge_in_four_steps() {
    let r = 40.0;
    let c = lit(&[lantern(80, 80, r)], 0.9);
    let at = |d: usize| c.get(80 + d, 80);
    assert_eq!(at(40), STONE, "full out to its radius");
    let steps: Vec<Rgb> = [43, 49, 55, 61, 67].iter().map(|&d| at(d)).collect();
    for (k, want) in [0.25, 0.5, 0.75, 1.0, 1.0].into_iter().enumerate() {
        assert_eq!(steps[k], STONE.lerp(INK, 0.9 * want), "step {k}");
    }
}

#[test]
fn the_lantern_does_not_cut_off_a_torchs_tint() {
    // The tint goes by the torch alone: with the party's lantern overlapping it, every pixel
    // is tinted as without it, so there is no seam where the lantern becomes the brighter.
    let near = 1e-4;
    let alone = lit(&[torch(60, 80, 20.0)], near);
    let both = lit(&[torch(60, 80, 20.0), lantern(100, 80, 44.0)], near);
    assert_eq!(alone, both);
}
