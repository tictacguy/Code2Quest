//! After dark outdoors there is no veil over the screen: the scenery changes colour. A night
//! file in `assets/night/` lists the keys that change, in the biome format, and goes on top of
//! the map's own palette (its biome's, or the base): `<biome>.toml` for maps of that biome,
//! `default.toml` for the base palette and for any biome without a night of its own. Keys a
//! night does not list keep their day colour.
//!
//! - At night the scenery takes those colours. Dusk and dawn sit two thirds of the way from day to night.
//! - Tiles that give light (windows, lamps, hearths, torches) keep the day's gold, lemon and
//!   flame, since their light is drawn with them; so a night may dim those everywhere else.
//! - People and chests take a light cool tint, so they do not look lit by the sun.

use super::palette::{Palette, Rgb};
use std::collections::BTreeMap;

/// Where night files live: `<biome>.toml`, and `default.toml` for everything else.
pub const DIR: &str = "assets/night/";
pub const DEFAULT: &str = "default";

/// The colours lights are drawn with: tiles that give light keep them after dark.
const LIGHTS: &[&str] = &["gold", "lemon", "flame"];

/// The cool colour people are tinted toward after dark.
const COOL: Rgb = Rgb(0x28, 0x32, 0x6e);

/// How far toward night the clock is, outdoors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Daylight {
    Day,
    /// Dusk and dawn: two thirds of the way to night.
    Twilight,
    Night,
}

/// The palettes scenery is drawn with at one time of day.
#[derive(Clone, Debug)]
pub struct Scene {
    pub scene: Palette,
    /// For tiles that give light.
    pub lit: Palette,
}

/// A map palette's twilight and night.
#[derive(Clone, Debug)]
pub struct AfterDark {
    pub twilight: Scene,
    pub night: Scene,
}

/// The night's colours, as palette indices and colours.
pub type NightKeys = Vec<(u8, Rgb)>;

/// How far dusk and dawn go from day towards night.
pub const TWILIGHT: f32 = 0.65;

/// `day` after dark, with `keys` on top for the night and [`TWILIGHT`] of the way there for
/// dusk and dawn.
pub fn after_dark(day: &Palette, keys: &[(u8, Rgb)]) -> AfterDark {
    let mut night = day.clone();
    for &(i, c) in keys {
        night.colors[i as usize] = c;
    }
    let mut twilight = day.clone();
    for (t, n) in twilight.colors.iter_mut().zip(&night.colors) {
        *t = t.lerp(*n, TWILIGHT);
    }
    let lit = |p: &Palette| {
        let mut lit = p.clone();
        for (i, name) in day.names.iter().enumerate() {
            if LIGHTS.contains(&name.as_str()) {
                lit.colors[i] = day.colors[i];
            }
        }
        Scene {
            lit,
            scene: p.clone(),
        }
    };
    AfterDark {
        twilight: lit(&twilight),
        night: lit(&night),
    }
}

/// People's palettes for twilight and night: a light cool tint, half as much at twilight.
pub fn people(day: &Palette) -> (Palette, Palette) {
    let tint = |amount: f32| {
        let mut p = day.clone();
        for c in &mut p.colors {
            *c = c.lerp(COOL, amount);
        }
        p
    };
    (tint(0.11), tint(0.22))
}

/// Read the night files: their keys by file id. `base` checks the keys; `biomes` the ids.
pub fn load<'a>(
    base: &Palette,
    files: impl Iterator<Item = (&'a str, &'a str)>,
    biomes: &[&str],
) -> Result<BTreeMap<String, NightKeys>, String> {
    let mut out = BTreeMap::new();
    for (path, text) in files {
        let id = path[DIR.len()..].trim_end_matches(".toml");
        if id != DEFAULT && !biomes.contains(&id) {
            return Err(format!(
                "{path}: no biome {id} (night files are named after a biome in assets/palettes/, or default)"
            ));
        }
        let night = base.biome(text).map_err(|e| format!("{path}: {e}"))?;
        let keys = night
            .keys
            .iter()
            .map(|k| {
                let i = base.index(*k).expect("checked by biome()");
                (i, night.palette.colors[i as usize])
            })
            .collect();
        out.insert(id.to_string(), keys);
    }
    Ok(out)
}
