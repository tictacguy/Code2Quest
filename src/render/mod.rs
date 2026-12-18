//! Rendering: palette, text sprites, pixel canvas, terminal painter and PNG export.
//! Nothing here knows about game rules.

pub mod canvas;
pub mod font;
pub mod palette;
pub mod png;
pub mod sprite;
pub mod surface;
pub mod term;
pub mod title;

use crate::assets::Assets;
pub use canvas::{Canvas, DrawOpts, Light};
pub use palette::{Palette, Rgb};
pub use sprite::{Sprite, SpriteBook};

/// The palette plus every sprite under `assets/sprites/`.
#[derive(Clone, Debug)]
pub struct Art {
    pub palette: Palette,
    pub sprites: SpriteBook,
    /// The layered title scene, when `assets/title.toml` exists. Checked against the
    /// sprites by `Content::load`.
    pub title: Option<title::TitleDef>,
}

impl Art {
    pub fn load(assets: &Assets) -> Result<Art, String> {
        let palette = Palette::parse(
            assets
                .get("assets/palette.toml")
                .ok_or("assets/palette.toml is missing")?,
        )?;
        let mut sprites = SpriteBook::default();
        for (path, text) in assets.under("assets/sprites/", ".sprite") {
            sprites.add_file(path, text, &palette)?;
        }
        let title = match assets.get(title::PATH) {
            Some(text) => Some(title::TitleDef::parse(text)?),
            None => None,
        };
        Ok(Art {
            palette,
            sprites,
            title,
        })
    }

    pub fn sprite(&self, name: &str) -> Option<&Sprite> {
        self.sprites.get(name)
    }

    pub fn color(&self, name: &str) -> Rgb {
        self.palette.named(name)
    }
}
