//! The sky outdoors: the scenery changes colour through the day instead of going under a
//! veil. Dusk, night and dawn each have files in the biome format that list the keys they
//! change and go on top of the map's own day palette (its biome's, or the base):
//! `assets/<hour>/<biome>.toml` for maps of that biome, `assets/<hour>/default.toml` for the
//! base palette and for any biome without a file of its own. Keys a file does not list keep
//! their day colour, and an hour with no file at all looks like the day.
//!
//! - Between hours the colours move minute by minute (see [`Sky::at`]), so nothing jumps.
//! - Tiles that give light (windows, lamps, hearths, torches) keep the day's gold, lemon and
//!   flame, since their light is drawn with them; so a file may dim those everywhere else.
//! - People and chests can take a tint, given at the top of a file as
//!   `people = { hex = "#rrggbb", amount = 0.1 }`. At night they take a light cool one
//!   unless the night file says otherwise.
//! - Lamps and windows cast a pool of light from dusk to dawn, strongest at night.

use super::palette::{Palette, Rgb};
use crate::assets::Assets;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The file used for the base palette and for any biome without one of its own.
pub const DEFAULT: &str = "default";

/// The colours lights are drawn with: tiles that give light keep them after dark.
const LIGHTS: &[&str] = &["gold", "lemon", "flame"];

/// The cool colour people are tinted toward at night, and how far.
const COOL: (Rgb, f32) = (Rgb(0x28, 0x32, 0x6e), 0.22);

/// The four tones of the day outdoors. The day is the biome itself; the others have files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hour {
    Day,
    Dusk,
    Night,
    Dawn,
}

impl Hour {
    /// The hours that have files, each in `assets/<name>/`.
    pub const FILED: [Hour; 3] = [Hour::Dusk, Hour::Night, Hour::Dawn];

    pub fn name(self) -> &'static str {
        match self {
            Hour::Day => "day",
            Hour::Dusk => "dusk",
            Hour::Night => "night",
            Hour::Dawn => "dawn",
        }
    }

    /// How strongly lamps and windows light their surroundings.
    fn glow(self) -> f32 {
        match self {
            Hour::Day => 0.0,
            Hour::Dusk => 0.3,
            Hour::Night => 0.6,
            Hour::Dawn => 0.15,
        }
    }
}

/// Where the day stands at a moment: `t` of the way from `from` to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub from: Hour,
    pub to: Hour,
    pub t: f32,
}

/// The day's turning points, by minute: between two of them the colours move from one to
/// the next. Dusk holds from 18:00 to 19:00 and dawn from 5:00 to 6:00; the moves in and
/// out of them fill the half hour or hour around.
const TURNS: [(u64, Hour); 8] = [
    (4 * 60 + 30, Hour::Night),
    (5 * 60, Hour::Dawn),
    (6 * 60, Hour::Dawn),
    (7 * 60, Hour::Day),
    (17 * 60 + 30, Hour::Day),
    (18 * 60, Hour::Dusk),
    (19 * 60, Hour::Dusk),
    (20 * 60, Hour::Night),
];

impl Sky {
    /// Indoors, underground and on dark maps: those have their own light.
    pub const DAY: Sky = Sky::hold(Hour::Day);

    const fn hold(h: Hour) -> Sky {
        Sky {
            from: h,
            to: h,
            t: 0.0,
        }
    }

    /// The sky outdoors at `minute` of the day (0 is midnight).
    pub fn at(minute: u64) -> Sky {
        let minute = minute % (24 * 60);
        for pair in TURNS.windows(2) {
            let ((a, from), (b, to)) = (pair[0], pair[1]);
            if (a..b).contains(&minute) {
                let t = (minute - a) as f32 / (b - a) as f32;
                return if from == to {
                    Sky::hold(from)
                } else {
                    Sky { from, to, t }
                };
            }
        }
        // From the last turn round to the first: night.
        Sky::hold(Hour::Night)
    }
}

/// How one map looks at one moment.
#[derive(Clone, Debug)]
pub struct Look {
    pub scene: Palette,
    /// For tiles that give light: they keep the day's warm colours.
    pub lit: Palette,
    /// For people, chests and the hero.
    pub people: Palette,
    /// How strongly lamps and windows light their surroundings; 0 by day.
    pub glow: f32,
}

impl Look {
    /// The day: everything as the palettes are.
    pub fn day(scene: &Palette, people: &Palette) -> Look {
        Look {
            scene: scene.clone(),
            lit: scene.clone(),
            people: people.clone(),
            glow: 0.0,
        }
    }

    /// `t` of the way from this look to `other`.
    fn toward(&self, other: &Look, t: f32) -> Look {
        let mix = |a: &Palette, b: &Palette| {
            let mut p = a.clone();
            for (c, d) in p.colors.iter_mut().zip(&b.colors) {
                *c = c.lerp(*d, t);
            }
            p
        };
        Look {
            scene: mix(&self.scene, &other.scene),
            lit: mix(&self.lit, &other.lit),
            people: mix(&self.people, &other.people),
            glow: self.glow + (other.glow - self.glow) * t,
        }
    }
}

/// What one file says: the keys it changes, as palette indices and colours, and the tint for
/// people if it gives one.
#[derive(Clone, Debug, Default)]
pub struct Tone {
    pub keys: Vec<(u8, Rgb)>,
    pub people: Option<(Rgb, f32)>,
}

/// One map palette through the day.
#[derive(Clone, Debug)]
pub struct Looks {
    day: Look,
    dusk: Look,
    night: Look,
    dawn: Look,
}

impl Looks {
    /// `day` through the day, with `tone` giving each hour's file (the biome's own, or the
    /// default). `people` is the palette people are drawn with by day.
    pub fn new<'t>(
        day: &Palette,
        people: &Palette,
        tone: impl Fn(Hour) -> Option<&'t Tone>,
    ) -> Looks {
        let look = |h: Hour| {
            let file = tone(h);
            let mut scene = day.clone();
            for &(i, c) in file.map_or(&[][..], |f| &f.keys[..]) {
                scene.colors[i as usize] = c;
            }
            let mut lit = scene.clone();
            for (i, name) in day.names.iter().enumerate() {
                if LIGHTS.contains(&name.as_str()) {
                    lit.colors[i] = day.colors[i];
                }
            }
            let tint = file
                .and_then(|f| f.people)
                .or((h == Hour::Night).then_some(COOL));
            let mut folk = people.clone();
            if let Some((to, amount)) = tint {
                for c in &mut folk.colors {
                    *c = c.lerp(to, amount);
                }
            }
            Look {
                scene,
                lit,
                people: folk,
                glow: h.glow(),
            }
        };
        Looks {
            day: Look::day(day, people),
            dusk: look(Hour::Dusk),
            night: look(Hour::Night),
            dawn: look(Hour::Dawn),
        }
    }

    fn get(&self, h: Hour) -> &Look {
        match h {
            Hour::Day => &self.day,
            Hour::Dusk => &self.dusk,
            Hour::Night => &self.night,
            Hour::Dawn => &self.dawn,
        }
    }

    /// The look at a moment.
    pub fn at(&self, sky: Sky) -> Look {
        let from = self.get(sky.from);
        if sky.from == sky.to || sky.t <= 0.0 {
            return from.clone();
        }
        from.toward(self.get(sky.to), sky.t)
    }
}

/// The whole file, to catch a misspelt `people`; the colours are read by `Palette::biome`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    people: Option<PeopleTint>,
    color: Option<toml::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PeopleTint {
    hex: String,
    amount: f32,
}

/// Read every dusk, night and dawn file, by hour and file id. `base` checks the keys;
/// `biomes` the ids.
pub fn load(
    assets: &Assets,
    base: &Palette,
    biomes: &[&str],
) -> Result<BTreeMap<(Hour, String), Tone>, String> {
    let mut out = BTreeMap::new();
    for hour in Hour::FILED {
        let dir = format!("assets/{}/", hour.name());
        for (path, text) in assets.under(&dir, ".toml") {
            let id = path[dir.len()..].trim_end_matches(".toml");
            if id != DEFAULT && !biomes.contains(&id) {
                return Err(format!(
                    "{path}: no biome {id} ({} files are named after a biome in assets/palettes/, or default)",
                    hour.name()
                ));
            }
            let head: Head = toml::from_str(text).map_err(|e| format!("{path}: {e}"))?;
            // A file may give only the people's tint.
            let keys = match head.color {
                None => Vec::new(),
                Some(_) => {
                    let file = base.biome(text).map_err(|e| format!("{path}: {e}"))?;
                    file.keys
                        .iter()
                        .map(|k| {
                            let i = base.index(*k).expect("checked by biome()");
                            (i, file.palette.colors[i as usize])
                        })
                        .collect()
                }
            };
            let people = match head.people {
                None => None,
                Some(p) => {
                    let c = Rgb::parse(&p.hex)
                        .ok_or_else(|| format!("{path}: people has a bad colour {:?}", p.hex))?;
                    if !(0.0..=1.0).contains(&p.amount) {
                        return Err(format!(
                            "{path}: people amount {} is not between 0 and 1",
                            p.amount
                        ));
                    }
                    Some((c, p.amount))
                }
            };
            out.insert((hour, id.to_string()), Tone { keys, people });
        }
    }
    Ok(out)
}
