//! Rendering: palette, text sprites, pixel canvas, image surface and PNG export.
//! Nothing here knows about game rules.

pub mod canvas;
pub mod font;
pub mod palette;
pub mod png;
pub mod sky;
pub mod sprite;
pub mod story;
pub mod surface;
pub mod title;

use crate::assets::Assets;
pub use canvas::{Canvas, DrawOpts, Light};
pub use palette::{Biome, Palette, Rgb};
pub use sky::{Hour, Look, Sky};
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
    /// What each dusk, night and dawn file says, by hour and file id (a biome, or
    /// `default`).
    pub tones: BTreeMap<(Hour, String), sky::Tone>,
    /// Each map palette through the day outdoors: the base palette's under `""`, each
    /// biome's under its id.
    pub skies: BTreeMap<String, sky::Looks>,
    pub sprites: SpriteBook,
    /// The layered title scene, when `assets/title.toml` exists. Checked against the
    /// sprites by `Content::load`.
    pub title: Option<title::TitleDef>,
    /// The story's frames, when `assets/story.toml` exists. Checked against the sprites by
    /// `Content::load`.
    pub story: Option<story::StoryDef>,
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
        let ids: Vec<&str> = biomes.keys().map(String::as_str).collect();
        let tones = sky::load(assets, &palette, &ids)?;
        // Each map palette takes its biome's file for an hour, or the default one.
        let tone = |id: &str, h: Hour| {
            tones
                .get(&(h, id.to_string()))
                .or(tones.get(&(h, sky::DEFAULT.to_string())))
        };
        let mut skies = BTreeMap::new();
        skies.insert(
            String::new(),
            sky::Looks::new(&palette, &palette, |h| tone(sky::DEFAULT, h)),
        );
        for (id, b) in &biomes {
            skies.insert(
                id.clone(),
                sky::Looks::new(&b.palette, &palette, |h| tone(id, h)),
            );
        }
        let mut sprites = SpriteBook::default();
        for (path, text) in assets.under("assets/sprites/", ".sprite") {
            sprites.add_file(path, text, &palette)?;
        }
        let title = match assets.get(title::PATH) {
            Some(text) => Some(title::TitleDef::parse(text)?),
            None => None,
        };
        let story = match assets.get(story::PATH) {
            Some(text) => Some(story::StoryDef::parse(text)?),
            None => None,
        };
        Ok(Art {
            palette,
            biomes,
            tones,
            skies,
            sprites,
            title,
            story,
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

    /// How a map looks outdoors at a moment: its scenery, its lights and its people.
    pub fn look(&self, biome: Option<&str>, sky: Sky) -> Look {
        match biome.and_then(|b| self.skies.get(b)).or(self.skies.get("")) {
            Some(looks) => looks.at(sky),
            None => Look::day(self.scene_palette(biome), &self.palette),
        }
    }
}
