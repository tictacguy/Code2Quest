//! Rendering: palette, text sprites, pixel canvas, image surface and PNG export.
//! Nothing here knows about game rules.

pub mod canvas;
pub mod font;
pub mod palette;
pub mod png;
pub mod sprite;
pub mod surface;
pub mod title;

use crate::assets::Assets;
pub use canvas::{Canvas, DrawOpts, Light};
pub use palette::{Biome, Palette, Rgb};
pub use sprite::{Sprite, SpriteBook};
use std::collections::BTreeMap;

/// Where biome palettes live: one file per biome, named after it.
pub const BIOMES: &str = "assets/palettes/";

/// The palette, the biomes, plus every sprite under `assets/sprites/`.
#[derive(Clone, Debug)]
pub struct Art {
    pub palette: Palette,
    /// By id: `assets/palettes/<id>.toml`.
    pub biomes: BTreeMap<String, Biome>,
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
        let mut biomes = BTreeMap::new();
        for (path, text) in assets.under(BIOMES, ".toml") {
            let id = path[BIOMES.len()..].trim_end_matches(".toml");
            let biome = palette.biome(text).map_err(|e| format!("{path}: {e}"))?;
            biomes.insert(id.to_string(), biome);
        }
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
            biomes,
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

    /// The palette for a map's scenery: its biome's, or the base one.
    pub fn scene_palette(&self, biome: Option<&str>) -> &Palette {
        biome
            .and_then(|b| self.biomes.get(b))
            .map_or(&self.palette, |b| &b.palette)
    }
}
