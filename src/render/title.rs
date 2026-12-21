//! The title screen as data: `assets/title.toml` lists the layers of the night scene, the
//! intro and the logo. The format is described at the top of that file. This module reads
//! and checks it, and draws it at a given moment.

use super::{Art, Canvas, DrawOpts, Sprite};
use serde::Deserialize;

pub const PATH: &str = "assets/title.toml";
/// The scene is drawn on a stage of this size, centred on the canvas. The title fills the
/// screen like `object-fit: cover`: the canvas is about as tall as the stage, cut at the top
/// and bottom on wide screens, and its sides are filled by the layers that repeat.
pub const STAGE_W: i32 = 256;
pub const STAGE_H: i32 = 216;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleDef {
    #[serde(default)]
    pub intro: Intro,
    #[serde(default, rename = "layer")]
    pub layers: Vec<Layer>,
    pub logo: Logo,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intro {
    #[serde(default)]
    pub rise: i32,
    #[serde(default)]
    pub ms: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub sprite: String,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub repeat_x: bool,
    #[serde(default)]
    pub drift: f32,
    #[serde(default = "one")]
    pub parallax: f32,
    /// Frame names in order; empty means every frame of the sprite.
    #[serde(default)]
    pub frames: Vec<String>,
    #[serde(default)]
    pub frame_ms: u32,
    #[serde(default)]
    pub pause_ms: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Logo {
    pub sprite: String,
    pub small: String,
    #[serde(default = "two")]
    pub y: i32,
    #[serde(default)]
    pub frames: Vec<String>,
    #[serde(default)]
    pub frame_ms: u32,
    #[serde(default)]
    pub pause_ms: u32,
}

impl Layer {
    /// What would draw wrongly or not at all, one message each.
    pub fn check(&self, art: &Art) -> Vec<String> {
        let mut errors = Vec::new();
        let range = |v: i32| (-256..=512).contains(&v);
        if !range(self.x) || !range(self.y) {
            errors.push("x and y must be -256 to 512".into());
        }
        if self.drift != 0.0 && !self.repeat_x {
            errors.push("drift needs repeat_x = true".into());
        }
        if !self.drift.is_finite() || self.drift.abs() > 60.0 {
            errors.push("drift must be -60 to 60 px/s".into());
        }
        if !self.parallax.is_finite() || !(0.0..=3.0).contains(&self.parallax) {
            errors.push("parallax must be 0 to 3".into());
        }
        errors.extend(check_cycle(
            art,
            &self.sprite,
            &self.frames,
            self.frame_ms,
            self.pause_ms,
        ));
        errors
    }

    /// Whether it moves: it cycles frames or drifts.
    pub fn animated(&self) -> bool {
        self.frame_ms > 0 || self.drift != 0.0
    }

    /// Draw it `t` ms in, on a stage whose top left is at (`sx`, `y` + its own y) on the
    /// canvas: repeating across the whole width when it repeats. `still` keeps it on its
    /// first frame, where it starts.
    pub fn draw(&self, art: &Art, c: &mut Canvas, sx: i32, y: i32, t: u64, still: bool) {
        let Some(sp) = art.sprite(&self.sprite) else {
            return;
        };
        let t = if still { 0 } else { t };
        let frame = if still {
            self.frames
                .first()
                .map_or(sp.frames[0].name.as_str(), String::as_str)
        } else {
            frame_at(sp, &self.frames, self.frame_ms, self.pause_ms, t)
        };
        let y = y + self.y;
        if self.repeat_x {
            let sw = sp.width as i32;
            let moved = (self.drift * t as f32 / 1000.0).floor() as i32;
            let mut x = (sx + self.x + moved).rem_euclid(sw) - sw;
            while x < c.width as i32 {
                c.draw(&art.palette, sp, frame, x, y, DrawOpts::default());
                x += sw;
            }
        } else {
            c.draw(&art.palette, sp, frame, sx + self.x, y, DrawOpts::default());
        }
    }
}

fn one() -> f32 {
    1.0
}

fn two() -> i32 {
    2
}

impl TitleDef {
    pub fn parse(text: &str) -> Result<TitleDef, String> {
        toml::from_str(text).map_err(|e| format!("{PATH}: {e}"))
    }

    /// Everything that would draw wrongly or not at all, one message each.
    pub fn check(&self, art: &Art) -> Vec<String> {
        let mut errors = Vec::new();
        let mut err = |what: &str, msg: String| errors.push(format!("{PATH}: {what}: {msg}"));
        let range = |v: i64, lo: i64, hi: i64| (lo..=hi).contains(&v);
        if !range(self.intro.rise.into(), 0, 128) {
            err("intro", "rise must be 0 to 128".into());
        }
        if self.intro.ms > 5000 {
            err("intro", "ms must be at most 5000".into());
        }
        for (i, l) in self.layers.iter().enumerate() {
            let what = format!("layer {} ({})", i + 1, l.sprite);
            for e in l.check(art) {
                err(&what, e);
            }
        }
        for name in [&self.logo.sprite, &self.logo.small] {
            let l = &self.logo;
            for e in check_cycle(art, name, &l.frames, l.frame_ms, l.pause_ms) {
                err("logo", e);
            }
        }
        errors
    }

    /// The logo sprite for a canvas this many pixels wide: the big one when it fits with a
    /// few pixels to spare, otherwise the small one.
    pub fn logo_for<'a>(&'a self, art: &Art, canvas_w: i32) -> &'a str {
        let big_w = art
            .sprite(&self.logo.sprite)
            .map_or(i32::MAX, |s| s.width as i32);
        if big_w + 8 <= canvas_w {
            &self.logo.sprite
        } else {
            &self.logo.small
        }
    }
}

/// The frame shown `t` ms into a cycle of `frames` (all of the sprite's when empty), each
/// `frame_ms` long, the first held `pause_ms` longer.
fn frame_at<'a>(
    sp: &'a Sprite,
    frames: &'a [String],
    frame_ms: u32,
    pause_ms: u32,
    t: u64,
) -> &'a str {
    let names: Vec<&str> = if frames.is_empty() {
        sp.frames.iter().map(|f| f.name.as_str()).collect()
    } else {
        frames.iter().map(String::as_str).collect()
    };
    let first = names.first().copied().unwrap_or("base");
    if frame_ms == 0 || names.len() < 2 {
        return first;
    }
    let cycle = u64::from(pause_ms) + u64::from(frame_ms) * names.len() as u64;
    let pos = t % cycle;
    if pos < u64::from(pause_ms) {
        return first;
    }
    let i = ((pos - u64::from(pause_ms)) / u64::from(frame_ms)) as usize;
    names[i.min(names.len() - 1)]
}

impl TitleDef {
    /// Draw the scene `t` ms after the title opened, on a canvas of any size: the stage is
    /// centred both ways, repeating layers fill the width, and the sky's top colour fills
    /// whatever is above the stage. The logo is at `y` on the stage, never closer than 2 px
    /// to the top of the canvas. `still` (reduced animations) keeps every layer on its first
    /// frame, with no drift and no intro.
    pub fn draw(&self, art: &Art, c: &mut Canvas, t: u64, still: bool) {
        let (cw, ch) = (c.width as i32, c.height as i32);
        let (sx, sy) = ((cw - STAGE_W) / 2, (ch - STAGE_H) / 2);
        let t = if still { 0 } else { t };
        // The camera comes down from the sky, easing out.
        let rise = if still || self.intro.ms == 0 {
            0.0
        } else {
            let p = (t as f32 / self.intro.ms as f32).min(1.0);
            self.intro.rise as f32 * (1.0 - p).powi(3)
        };
        // Above the stage: the colour at the top of the first layer.
        if let Some(first) = self.layers.first()
            && let Some(sp) = art.sprite(&first.sprite)
            && let Some(Some(i)) = sp.frames[0].pixels.first()
        {
            c.fill_rect(0, 0, cw, sy.max(0) + 1, art.palette.colors[*i as usize]);
        }
        for l in &self.layers {
            l.draw(art, c, sx, sy + (rise * l.parallax) as i32, t, still);
        }
        let name = self.logo_for(art, cw);
        if let Some(sp) = art.sprite(name) {
            let lo = &self.logo;
            let frame = if still {
                "base"
            } else {
                frame_at(sp, &lo.frames, lo.frame_ms, lo.pause_ms, t)
            };
            let frame = if sp.frame(frame).is_some() {
                frame
            } else {
                sp.frames[0].name.as_str()
            };
            let y = (sy + self.logo.y).max(2);
            c.draw(
                &art.palette,
                sp,
                frame,
                (cw - sp.width as i32) / 2,
                y,
                DrawOpts::default(),
            );
        }
    }
}

/// A sprite and the frames it cycles through must exist. Frames may be fully transparent (a
/// meteor waiting off screen); they simply draw nothing.
fn check_cycle(
    art: &Art,
    sprite: &str,
    frames: &[String],
    frame_ms: u32,
    pause_ms: u32,
) -> Vec<String> {
    let mut errors = Vec::new();
    match art.sprite(sprite) {
        None => errors.push(format!("unknown sprite {sprite}")),
        Some(sp) => {
            for f in frames {
                if sp.frame(f).is_none() {
                    errors.push(format!("sprite {sprite} has no frame {f}"));
                }
            }
        }
    }
    if frame_ms > 10_000 {
        errors.push("frame_ms must be at most 10000".into());
    }
    if pause_ms > 60_000 {
        errors.push("pause_ms must be at most 60000".into());
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;

    /// A palette from the game and three small sprites: a sky with an empty frame, a big
    /// logo 48 px high and a small one.
    fn art() -> Art {
        let palette = Assets::embedded()
            .get("assets/palette.toml")
            .unwrap()
            .to_string();
        let sprites = "\
sprite t_sky
size 2 1
frame f0
KK
frame f1
..

sprite t_logo
size 4 48
frame base
"
        .to_string()
            + &"KKKK\n".repeat(48)
            + "frame shine_0\n"
            + &"KKKK\n".repeat(48)
            + "\nsprite t_logo_small\nsize 2 1\nframe base\nKK\nframe shine_0\nKK\n";
        Art::load(&Assets::from_files([
            ("assets/palette.toml", palette),
            ("assets/sprites/t.sprite", sprites),
        ]))
        .unwrap()
    }

    const GOOD: &str = r#"
[intro]
rise = 48
ms = 2000

[[layer]]
sprite = "t_sky"
repeat_x = true
drift = -1.5
parallax = 0.2
frames = ["f0", "f1"]
frame_ms = 700
pause_ms = 6000

[logo]
sprite = "t_logo"
small = "t_logo_small"
frames = ["base", "shine_0"]
frame_ms = 80
"#;

    fn errors(text: &str) -> Vec<String> {
        TitleDef::parse(text).unwrap().check(&art())
    }

    #[test]
    fn a_good_file_passes_with_defaults_filled_in() {
        let t = TitleDef::parse(GOOD).unwrap();
        assert!(t.check(&art()).is_empty(), "{:?}", t.check(&art()));
        let minimal = TitleDef::parse(
            "[[layer]]\nsprite = \"t_sky\"\n[logo]\nsprite = \"t_logo\"\nsmall = \"t_logo_small\"\n",
        )
        .unwrap();
        let l = &minimal.layers[0];
        assert_eq!(
            (l.x, l.y, l.repeat_x, l.drift, l.parallax),
            (0, 0, false, 0.0, 1.0)
        );
        assert!(l.frames.is_empty() && l.frame_ms == 0 && l.pause_ms == 0);
        assert_eq!((minimal.logo.y, minimal.intro.rise), (2, 0));
        assert!(minimal.check(&art()).is_empty());
    }

    #[test]
    fn drift_only_on_repeating_layers() {
        let e = errors(&GOOD.replace("repeat_x = true", "repeat_x = false"));
        assert!(
            e.iter()
                .any(|m| m.contains("layer 1 (t_sky): drift needs repeat_x")),
            "{e:?}"
        );
    }

    #[test]
    fn empty_frames_are_fine() {
        // t_sky's f1 is fully transparent.
        assert!(errors(GOOD).is_empty());
    }

    #[test]
    fn out_of_range_and_unknown_names_are_refused() {
        let cases = [
            ("drift = -1.5", "drift = 61.0", "drift must be"),
            ("parallax = 0.2", "parallax = 3.5", "parallax must be"),
            ("frame_ms = 700", "frame_ms = 10001", "frame_ms must be"),
            ("pause_ms = 6000", "pause_ms = 60001", "pause_ms must be"),
            ("rise = 48", "rise = 129", "rise must be"),
            ("ms = 2000", "ms = 5001", "ms must be"),
            (
                "sprite = \"t_sky\"",
                "sprite = \"t_nope\"",
                "unknown sprite t_nope",
            ),
            ("\"f0\", \"f1\"", "\"f0\", \"f9\"", "has no frame f9"),
            (
                "small = \"t_logo_small\"",
                "small = \"t_x\"",
                "logo: unknown sprite t_x",
            ),
            (
                "repeat_x = true",
                "repeat_x = true\nx = 600",
                "x and y must be",
            ),
        ];
        for (from, to, want) in cases {
            assert!(GOOD.contains(from), "{from}");
            let e = errors(&GOOD.replace(from, to));
            assert!(e.iter().any(|m| m.contains(want)), "{to}: {e:?}");
        }
        let unknown = TitleDef::parse(&GOOD.replace("rise = 48", "rise = 48\nanchor = 1"));
        assert!(unknown.unwrap_err().contains("unknown field"));
    }

    #[test]
    fn frames_cycle_with_a_pause_on_the_first() {
        let a = art();
        let sky = a.sprite("t_sky").unwrap();
        let both = vec!["f0".to_string(), "f1".to_string()];
        // 700 ms per frame, the first held 6 s longer: a cycle of 7.4 s.
        assert_eq!(frame_at(sky, &both, 700, 6000, 0), "f0");
        assert_eq!(frame_at(sky, &both, 700, 6000, 6650), "f0");
        assert_eq!(frame_at(sky, &both, 700, 6000, 6750), "f1");
        assert_eq!(frame_at(sky, &both, 700, 6000, 7450), "f0");
        // No time per frame, or no list, keeps the first frame of the sprite.
        assert_eq!(frame_at(sky, &both, 0, 0, 5000), "f0");
        assert_eq!(frame_at(sky, &[], 100, 0, 150), "f1");
    }

    #[test]
    fn draws_on_any_canvas_and_holds_still_when_asked() {
        let a = art();
        let t = TitleDef::parse(GOOD).unwrap();
        for (w, h) in [(1, 1), (40, 20), (256, 112), (500, 300)] {
            let mut c = Canvas::new(w, h, crate::ui::INK);
            t.draw(&a, &mut c, 1234, false);
        }
        // Reduced animations: the same picture at any time, the intro already done.
        let shot = |ms| {
            let mut c = Canvas::new(300, 200, crate::ui::INK);
            t.draw(&a, &mut c, ms, true);
            c
        };
        assert!(shot(0) == shot(99_999));
    }

    #[test]
    fn the_big_logo_needs_the_width() {
        let t = TitleDef::parse(GOOD).unwrap();
        let a = art();
        // The big logo is 4 px wide: it needs 8 more.
        assert_eq!(t.logo_for(&a, 12), "t_logo");
        assert_eq!(t.logo_for(&a, 11), "t_logo_small");
    }

    #[test]
    fn the_stage_is_centred_and_the_logo_stays_on_the_canvas() {
        let a = art();
        // No layers, so the only ink is the logo's.
        let t = TitleDef::parse("[logo]\nsprite = \"t_logo\"\nsmall = \"t_logo_small\"\ny = 30\n")
            .unwrap();
        let top_of_logo = |h: usize| {
            let mut c = Canvas::new(40, h, crate::render::Rgb(1, 1, 1));
            t.draw(&a, &mut c, 0, true);
            (0..h)
                .find(|&y| c.get(20, y) == a.palette.colors[0])
                .unwrap()
        };
        // A canvas as tall as the stage shows the logo at its y.
        assert_eq!(top_of_logo(STAGE_H as usize), 30);
        // Shorter: the stage is cut evenly at both ends and the logo moves up with it.
        assert_eq!(top_of_logo(STAGE_H as usize - 40), 10);
        // Much shorter: never closer than 2 px to the top.
        assert_eq!(top_of_logo(STAGE_H as usize - 100), 2);
    }
}
