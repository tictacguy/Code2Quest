//! Night outdoors: no dark veil over the screen. The scenery takes night colours from
//! `assets/night.toml` (the biome format: only the keys it lists change, on top of the map's
//! own palette), so it shifts toward blue, teal and indigo and stays readable. The tiles that
//! give light (windows, lamps, hearths, torches) keep the day's gold, lemon and flame, so the
//! night palette may dim those elsewhere. People take a light cool tint, so they do not look
//! lit by the sun.

use super::palette::{Palette, Rgb};

/// Where the night colours live.
pub const PATH: &str = "assets/night.toml";

/// The colours a light draws its glow with: tiles that give light keep them at night.
const LIGHTS: &[&str] = &["gold", "lemon", "flame"];

/// A map's scenery at night, and the same for tiles that give light.
#[derive(Clone, Debug)]
pub struct Night {
    pub scene: Palette,
    pub lit: Palette,
}

/// `day` with the night colours `fixed` (palette indices and colours) on top.
pub fn night(day: &Palette, fixed: &[(u8, Rgb)]) -> Night {
    let mut scene = day.clone();
    for &(i, c) in fixed {
        scene.colors[i as usize] = c;
    }
    let mut lit = scene.clone();
    for (i, name) in day.names.iter().enumerate() {
        if LIGHTS.contains(&name.as_str()) {
            lit.colors[i] = day.colors[i];
        }
    }
    Night { scene, lit }
}

/// People at night: a light cool tint over every colour.
pub fn people(day: &Palette) -> Palette {
    let mut p = day.clone();
    for c in &mut p.colors {
        *c = c.lerp(Rgb(0x28, 0x32, 0x6e), 0.22);
    }
    p
}
