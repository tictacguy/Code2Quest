//! The title screen as data: `assets/title.toml` lists the layers of the night scene, the
//! intro and the logo. The format is described at the top of that file. This module reads
//! and checks it, and draws it at a given moment.

use super::{Art, Canvas, DrawOpts, Sprite};
use serde::Deserialize;

pub const PATH: &str = "assets/title.toml";
/// The scene is drawn on a stage of this size, centred horizontally and standing on the
/// bottom edge of the canvas.
pub const STAGE_W: i32 = 256;
pub const STAGE_H: i32 = 112;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleDef {
    #[serde(default)]
    pub stage: Stage,
    #[serde(default)]
    pub intro: Intro,
    #[serde(default, rename = "layer")]
    pub layers: Vec<Layer>,
    pub logo: Logo,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    /// Rows at the top of the stage where the logo may go.
    #[serde(default)]
    pub calm: i32,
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
        if !range(self.stage.calm.into(), 0, STAGE_H.into()) {
            err("stage", format!("calm must be 0 to {STAGE_H}"));
        }
        if !range(self.intro.rise.into(), 0, 128) {
            err("intro", "rise must be 0 to 128".into());
        }
        if self.intro.ms > 5000 {
            err("intro", "ms must be at most 5000".into());
        }
        for (i, l) in self.layers.iter().enumerate() {
            let what = format!("layer {} ({})", i + 1, l.sprite);
            if !range(l.x.into(), -256, 512) || !range(l.y.into(), -256, 512) {
                err(&what, "x and y must be -256 to 512".into());
            }
            if l.drift != 0.0 && !l.repeat_x {
                err(&what, "drift needs repeat_x = true".into());
            }
            if !l.drift.is_finite() || l.drift.abs() > 60.0 {
                err(&what, "drift must be -60 to 60 px/s".into());
            }
            if !l.parallax.is_finite() || !(0.0..=3.0).contains(&l.parallax) {
                err(&what, "parallax must be 0 to 3".into());
            }
            for e in check_cycle(art, &l.sprite, &l.frames, l.frame_ms, l.pause_ms) {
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

    /// The logo sprite for a canvas this many pixels high: the big one when it fits above the
    /// stage and its calm rows, otherwise the small one.
    pub fn logo_for<'a>(&'a self, art: &Art, canvas_h: i32) -> &'a str {
        let stage_top = canvas_h - STAGE_H;
        let big_h = art
            .sprite(&self.logo.sprite)
            .map_or(i32::MAX, |s| s.height as i32);
        if self.logo.y + big_h <= stage_top + self.stage.calm {
            &self.logo.sprite
        } else {
            &self.logo.small
        }
    }
}

impl TitleDef {
    /// Top of a logo `logo_h` px tall: on tall canvases it comes down to end where the calm
    /// rows end, so it stays with the scene instead of floating at the top; never above `y`.
    fn logo_y(&self, logo_h: i32, canvas_h: i32) -> i32 {
        self.logo
            .y
            .max(canvas_h - STAGE_H + self.stage.calm - logo_h)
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
    /// centred and stands on the bottom edge, repeating layers fill the width, and the sky's
    /// top colour fills whatever is above the stage. The logo sits just above the end of the
    /// calm rows, never higher than `y` from the top. `still` (reduced animations) keeps
    /// every layer on its first frame, with no drift and no intro.
    pub fn draw(&self, art: &Art, c: &mut Canvas, t: u64, still: bool) {
        let (cw, ch) = (c.width as i32, c.height as i32);
        let (sx, sy) = ((cw - STAGE_W) / 2, ch - STAGE_H);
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
            let Some(sp) = art.sprite(&l.sprite) else {
                continue;
            };
            let frame = if still {
                l.frames
                    .first()
                    .map_or(sp.frames[0].name.as_str(), String::as_str)
            } else {
                frame_at(sp, &l.frames, l.frame_ms, l.pause_ms, t)
            };
            let y = sy + l.y + (rise * l.parallax) as i32;
            if l.repeat_x {
                let sw = sp.width as i32;
                let moved = (l.drift * t as f32 / 1000.0).floor() as i32;
                let mut x = (sx + l.x + moved).rem_euclid(sw) - sw;
                while x < cw {
                    c.draw(&art.palette, sp, frame, x, y, DrawOpts::default());
                    x += sw;
                }
            } else {
                c.draw(&art.palette, sp, frame, sx + l.x, y, DrawOpts::default());
            }
        }
        let name = self.logo_for(art, ch);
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
            let y = self.logo_y(sp.height as i32, ch);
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
[stage]
calm = 44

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
        assert_eq!(
            (minimal.logo.y, minimal.stage.calm, minimal.intro.rise),
            (2, 0, 0)
        );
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
        let unknown = TitleDef::parse(&GOOD.replace("calm = 44", "calm = 44\nanchor = 1"));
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
    fn the_big_logo_needs_room_above_the_stage() {
        let t = TitleDef::parse(GOOD).unwrap();
        let a = art();
        // The big logo (48 px at y 2) fits when 2 + 48 <= canvas - 112 + 44.
        assert_eq!(t.logo_for(&a, 118), "t_logo");
        assert_eq!(t.logo_for(&a, 117), "t_logo_small");
        assert_eq!(t.logo_for(&a, 300), "t_logo");
        assert_eq!(t.logo_for(&a, 60), "t_logo_small");
    }

    #[test]
    fn the_logo_rests_on_the_calm_rows_of_a_tall_canvas() {
        let t = TitleDef::parse(GOOD).unwrap();
        // Just tall enough: the logo is at y and ends at the calm rows.
        assert_eq!(t.logo_y(48, 118), 2);
        // Taller: it comes down with the stage, still ending at the calm rows.
        assert_eq!(t.logo_y(48, 300), 300 - 112 + 44 - 48);
        // Too short for it: it never goes above y.
        assert_eq!(t.logo_y(48, 60), 2);
    }
}
