//! The story's frames as data: `assets/story.toml` lists scenes made of layers, like the
//! title's, shown full screen behind the narration of a scene's nodes (`frame = "<id>"`).
//! This module reads and checks the file, and draws a frame at a given moment.

use super::title::Layer;
use super::{Art, Canvas};
use serde::Deserialize;

pub const PATH: &str = "assets/story.toml";
/// Every frame is drawn on a stage of this size, like the battle scenes: five times smaller
/// than a 1920x1080 screen, centred and cut evenly on other shapes.
pub const STAGE_W: i32 = 384;
pub const STAGE_H: i32 = 216;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryDef {
    #[serde(default, rename = "frame")]
    pub frames: Vec<Frame>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub id: String,
    /// Drawn in order, back to front, with the fields of the title's layers. `parallax` has
    /// no effect: a frame has no intro.
    #[serde(default, rename = "layer")]
    pub layers: Vec<Layer>,
}

impl StoryDef {
    pub fn parse(text: &str) -> Result<StoryDef, String> {
        toml::from_str(text).map_err(|e| format!("{PATH}: {e}"))
    }

    pub fn frame(&self, id: &str) -> Option<&Frame> {
        self.frames.iter().find(|f| f.id == id)
    }

    /// Everything that would draw wrongly or not at all, one message each. A frame must move:
    /// at least one of its layers cycles frames or drifts.
    pub fn check(&self, art: &Art) -> Vec<String> {
        let mut errors = Vec::new();
        for (i, f) in self.frames.iter().enumerate() {
            let at = format!("{PATH}: frame {}", f.id);
            if self.frames[..i].iter().any(|g| g.id == f.id) {
                errors.push(format!("{at}: appears twice"));
            }
            if !f.layers.iter().any(Layer::animated) {
                errors.push(format!(
                    "{at}: nothing moves; give a layer frame_ms or drift"
                ));
            }
            for (k, l) in f.layers.iter().enumerate() {
                for e in l.check(art) {
                    errors.push(format!("{at}: layer {} ({}): {e}", k + 1, l.sprite));
                }
            }
        }
        errors
    }
}

impl Frame {
    /// Draw the frame `t` ms after it came on, its stage centred on a canvas of any size.
    /// `still` (reduced animations) keeps every layer on its first frame, with no drift.
    pub fn draw(&self, art: &Art, c: &mut Canvas, t: u64, still: bool) {
        let (sx, sy) = (
            (c.width as i32 - STAGE_W) / 2,
            (c.height as i32 - STAGE_H) / 2,
        );
        for l in &self.layers {
            l.draw(art, c, sx, sy, t, still);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;

    /// The game's palette and one small sprite with two frames.
    fn art() -> Art {
        let palette = Assets::embedded()
            .get("assets/palette.toml")
            .unwrap()
            .to_string();
        let sprites = "sprite s_sea\nsize 2 1\nframe f0\nKK\nframe f1\n..\n".to_string();
        Art::load(&Assets::from_files([
            ("assets/palette.toml", palette),
            ("assets/sprites/s.sprite", sprites),
        ]))
        .unwrap()
    }

    const GOOD: &str = r#"
[[frame]]
id = "beach"

[[frame.layer]]
sprite = "s_sea"
repeat_x = true

[[frame.layer]]
sprite = "s_sea"
y = 100
frame_ms = 500
"#;

    fn errors(text: &str) -> Vec<String> {
        StoryDef::parse(text).unwrap().check(&art())
    }

    #[test]
    fn a_good_file_passes() {
        let s = StoryDef::parse(GOOD).unwrap();
        assert!(s.check(&art()).is_empty(), "{:?}", s.check(&art()));
        assert_eq!(s.frame("beach").unwrap().layers.len(), 2);
        assert!(s.frame("dune").is_none());
    }

    #[test]
    fn a_frame_where_nothing_moves_is_refused() {
        let e = errors(&GOOD.replace("frame_ms = 500", ""));
        assert!(
            e.iter().any(|m| m
                == "assets/story.toml: frame beach: nothing moves; give a layer frame_ms or drift"),
            "{e:?}"
        );
        // Drifting is moving too.
        assert!(
            errors(
                &GOOD
                    .replace("frame_ms = 500", "")
                    .replace("repeat_x = true", "repeat_x = true\ndrift = -2")
            )
            .is_empty()
        );
    }

    #[test]
    fn layers_are_checked_as_on_the_title() {
        let e = errors(&GOOD.replace(
            "sprite = \"s_sea\"\ny = 100",
            "sprite = \"s_nope\"\ny = 100",
        ));
        assert!(
            e.iter()
                .any(|m| m.contains("frame beach: layer 2 (s_nope): unknown sprite s_nope")),
            "{e:?}"
        );
        let e = errors(&GOOD.replace("repeat_x = true", "drift = 3"));
        assert!(
            e.iter().any(|m| m.contains("drift needs repeat_x")),
            "{e:?}"
        );
        let twice = format!("{GOOD}{GOOD}");
        assert!(
            errors(&twice)
                .iter()
                .any(|m| m.ends_with("frame beach: appears twice"))
        );
        assert!(
            StoryDef::parse(&GOOD.replace("id = \"beach\"", "id = \"beach\"\nmood = 1"))
                .unwrap_err()
                .contains("unknown field")
        );
    }

    #[test]
    fn a_frame_is_centred_and_holds_still_when_asked() {
        let a = art();
        let s = StoryDef::parse(GOOD).unwrap();
        let f = s.frame("beach").unwrap();
        let shot = |ms, still| {
            let mut c = Canvas::new(
                STAGE_W as usize,
                STAGE_H as usize,
                crate::render::Rgb(1, 1, 1),
            );
            f.draw(&a, &mut c, ms, still);
            c
        };
        // The second layer at y 100, two pixels wide at the stage's left edge, blinks.
        let k = a.palette.colors[0];
        assert_eq!(shot(0, false).get(0, 100), k);
        assert_ne!(
            shot(600, false).get(0, 100),
            k,
            "its empty frame after 500 ms"
        );
        assert!(
            shot(0, true) == shot(600, true),
            "reduced animations hold still"
        );
        // On a canvas 40 px wider, the stage starts 20 px in.
        let mut c = Canvas::new(
            STAGE_W as usize + 40,
            STAGE_H as usize,
            crate::render::Rgb(1, 1, 1),
        );
        f.draw(&a, &mut c, 0, true);
        assert_eq!(c.get(20, 100), k);
        assert_ne!(c.get(19, 100), k);
    }
}
