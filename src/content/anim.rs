//! Scenery that moves: `[anim.<sprite>]` tables in `data/tiles.toml` say which frames of a
//! tile sprite play, how long each holds and whether every copy on the map moves together.
//!
//! ```toml
//! [anim.torch]
//! frames = ["f0", "f1", "f2"]   # default: every frame not listed in `night`
//! ticks = [6, 4, 6]             # a number for all frames, or one per frame; 30 ticks a second
//! phase = "place"               # "place" (default): each copy starts at its own point,
//!                               # from where it stands; "together": all in step
//! night = ["n0", "n1"]          # optional: frames for dusk to dawn
//! night_ticks = 10              # their ticks (default: `ticks`)
//! wind = true                   # optional: plays only on maps with wind (the map's `wind`);
//!                               # elsewhere the first frame of `frames` holds
//! ```
//!
//! With a `frames` list, every frame of the sprite is in it or in `night`: one left out would
//! never show. Animals that walk about (`moves`) are the exception: their walking and
//! startled frames are chosen as they move. A variant chosen by place (a tree leaning east or west) is a sprite of its own,
//! in the tile's `alt`, with a table of its own.
//!
//! Night frames play whenever the street lamps and windows are lit: at dusk, at night and at
//! dawn, the hours the clock darkens the outdoors.
//!
//! Ground and floor sprites always move together, since their textures run across tiles.
//! A sprite without a table keeps the old rule: frames named `f…` play in step, half a second
//! each, and other frames are variants chosen by place.

use crate::content::{Layer, TileDef};
use crate::render::Art;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// Ticks a frame holds when a table gives none: half a second, as the old rule.
const DEFAULT_TICKS: u32 = 15;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimDef {
    #[serde(default)]
    pub frames: Vec<String>,
    #[serde(default)]
    pub ticks: Option<Ticks>,
    #[serde(default)]
    pub phase: Option<Phase>,
    #[serde(default)]
    pub night: Vec<String>,
    #[serde(default)]
    pub night_ticks: Option<Ticks>,
    #[serde(default)]
    pub wind: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Ticks {
    Each(u32),
    List(Vec<u32>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Place,
    Together,
}

/// One run of frames: indices into the sprite's frames and how many ticks each holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cycle {
    frames: Vec<(usize, u32)>,
    total: u64,
}

impl Cycle {
    fn at(&self, tick: u64) -> usize {
        let mut t = tick % self.total;
        for &(f, d) in &self.frames {
            if t < u64::from(d) {
                return f;
            }
            t -= u64::from(d);
        }
        self.frames[self.frames.len() - 1].0
    }
}

/// A sprite's animation on the map, checked against the sprite.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Anim {
    pub day: Cycle,
    pub night: Option<Cycle>,
    /// Every copy in step; otherwise each starts at a point set by where it stands.
    pub together: bool,
    /// Plays only where the wind blows; elsewhere `still` holds.
    pub wind: bool,
}

impl Anim {
    /// The frame (an index into the sprite's frames) at `tick`. `place` gives a stable number
    /// for where the copy stands, its anchor tile, so a sprite larger than a tile moves as one;
    /// it is only asked for when copies do not move together.
    pub fn frame(&self, tick: u64, night: bool, place: impl FnOnce() -> u64) -> usize {
        let cycle = match &self.night {
            Some(n) if night => n,
            _ => &self.day,
        };
        let offset = if self.together {
            0
        } else {
            place() % cycle.total
        };
        cycle.at(tick % cycle.total + offset)
    }

    /// The frame that holds when the animation does not play: the first of the day.
    pub fn still(&self) -> usize {
        self.day.frames[0].0
    }
}

/// Check each table against its sprite and the tiles that use it, and resolve the frames.
pub fn resolve(
    defs: &BTreeMap<String, AnimDef>,
    tiles: &[TileDef],
    art: &Art,
    errors: &mut Vec<String>,
) -> BTreeMap<String, Anim> {
    // Sprites whose texture runs across tiles: these move together.
    let flat: BTreeSet<&str> = tiles
        .iter()
        .filter(|t| matches!(t.layer, Layer::Ground | Layer::Floor))
        .flat_map(|t| std::iter::once(&t.sprite).chain(&t.alt))
        .map(String::as_str)
        .collect();
    // Animals that walk about: their walking and startled frames are chosen as they move,
    // outside the table.
    let walkers: BTreeSet<&str> = tiles
        .iter()
        .filter(|t| t.moves.is_some())
        .flat_map(|t| std::iter::once(&t.sprite).chain(&t.alt))
        .map(String::as_str)
        .collect();
    let mut out = BTreeMap::new();
    for (name, d) in defs {
        let mut err = |e: String| errors.push(format!("data/tiles.toml: anim {name}: {e}"));
        let Some(sp) = art.sprite(name) else {
            err("no such sprite".into());
            continue;
        };
        let index = |f: &String, err: &mut dyn FnMut(String)| {
            let i = sp.frames.iter().position(|x| x.name == *f);
            if i.is_none() {
                err(format!("sprite {name} has no frame {f}"));
            }
            i
        };
        let night: Vec<Option<usize>> = d.night.iter().map(|f| index(f, &mut err)).collect();
        let day: Vec<Option<usize>> = if d.frames.is_empty() {
            (0..sp.frames.len())
                .filter(|&i| !d.night.contains(&sp.frames[i].name))
                .map(Some)
                .collect()
        } else {
            for f in sp
                .frames
                .iter()
                .filter(|_| !walkers.contains(name.as_str()))
            {
                if !d.frames.contains(&f.name) && !d.night.contains(&f.name) {
                    err(format!(
                        "frame {} is in neither frames nor night, so it never shows \
                         (a variant chosen by place is a sprite of its own, in the tile's alt)",
                        f.name
                    ));
                }
            }
            d.frames.iter().map(|f| index(f, &mut err)).collect()
        };
        if day.is_empty() {
            err("no frames left for the day".into());
            continue;
        }
        let flat = flat.contains(name.as_str());
        if flat && d.phase == Some(Phase::Place) {
            err("ground and floor sprites move together; phase \"place\" is not allowed".into());
        }
        if d.night.is_empty() && d.night_ticks.is_some() {
            err("night_ticks without night frames".into());
        }
        let day_ticks = ticks(d.ticks.as_ref(), day.len(), "ticks", &mut err);
        let night_ticks = if night.is_empty() {
            Some(Vec::new())
        } else if d.night_ticks.is_some() {
            ticks(d.night_ticks.as_ref(), night.len(), "night_ticks", &mut err)
        } else {
            let what = "ticks (used for the night frames)";
            ticks(d.ticks.as_ref(), night.len(), what, &mut err)
        };
        let cycle = |frames: Vec<Option<usize>>, ticks: Option<Vec<u32>>| {
            let frames: Vec<(usize, u32)> = frames
                .into_iter()
                .zip(ticks?)
                .map(|(f, t)| f.map(|f| (f, t)))
                .collect::<Option<_>>()?;
            let total = frames.iter().map(|f| u64::from(f.1)).sum();
            Some(Cycle { frames, total })
        };
        let (Some(day), Some(night)) = (cycle(day, day_ticks), cycle(night, night_ticks)) else {
            continue;
        };
        let night = (night.total > 0).then_some(night);
        out.insert(
            name.clone(),
            Anim {
                day,
                night,
                together: flat || d.phase == Some(Phase::Together),
                wind: d.wind,
            },
        );
    }
    out
}

/// The ticks of each of `n` frames, or `None` after reporting what is wrong.
fn ticks(t: Option<&Ticks>, n: usize, what: &str, err: &mut dyn FnMut(String)) -> Option<Vec<u32>> {
    let v = match t {
        None => vec![DEFAULT_TICKS; n],
        Some(Ticks::Each(t)) => vec![*t; n],
        Some(Ticks::List(v)) if v.len() == n => v.clone(),
        Some(Ticks::List(v)) => {
            err(format!("{what} lists {} values for {n} frames", v.len()));
            return None;
        }
    };
    if v.contains(&0) {
        err(format!("{what}: a frame holds for at least 1 tick"));
        return None;
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cycle(frames: &[(usize, u32)]) -> Cycle {
        Cycle {
            frames: frames.to_vec(),
            total: frames.iter().map(|f| u64::from(f.1)).sum(),
        }
    }

    #[test]
    fn each_frame_holds_for_its_ticks() {
        let c = cycle(&[(0, 3), (1, 1), (2, 2)]);
        let seen: Vec<usize> = (0..12).map(|t| c.at(t)).collect();
        assert_eq!(seen, [0, 0, 0, 1, 2, 2, 0, 0, 0, 1, 2, 2]);
    }

    #[test]
    fn place_shifts_the_start_and_together_ignores_it() {
        let mut a = Anim {
            day: cycle(&[(0, 2), (1, 2)]),
            night: None,
            together: false,
            wind: false,
        };
        assert_eq!(a.frame(0, false, || 0), 0);
        assert_eq!(a.frame(0, false, || 2), 1);
        assert_eq!(
            a.frame(0, false, || 6),
            1,
            "the shift wraps round the cycle"
        );
        assert_eq!(
            a.frame(u64::MAX, false, || u64::MAX),
            a.frame(u64::MAX, false, || u64::MAX)
        );
        a.together = true;
        assert_eq!(a.frame(0, false, || 2), 0);
    }

    #[test]
    fn night_frames_play_after_dark_only() {
        let a = Anim {
            day: cycle(&[(0, 1)]),
            night: Some(cycle(&[(3, 1), (4, 1)])),
            together: true,
            wind: false,
        };
        assert_eq!((a.frame(0, false, || 0), a.frame(1, false, || 0)), (0, 0));
        assert_eq!((a.frame(0, true, || 0), a.frame(1, true, || 0)), (3, 4));
    }
}
