//! Rendering: palette, text sprites, pixel canvas, image surface and PNG export.
//! Nothing here knows about game rules.

pub mod canvas;
pub mod font;
pub mod night;
pub mod palette;
pub mod png;
pub mod sprite;
pub mod surface;
pub mod title;

use crate::assets::Assets;
pub use canvas::{Canvas, DrawOpts, Light};
pub use night::Daylight;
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
    /// The keys each night file in `assets/night/` changes, by file id (a biome, or
    /// `default`).
    pub nights: BTreeMap<String, night::NightKeys>,
    /// Scenery after dark outdoors: the base palette's under `""`, each biome's under its id.
    pub after_dark: BTreeMap<String, night::AfterDark>,
    /// People, chests and the hero at twilight and at night outdoors.
    pub people_after_dark: (Palette, Palette),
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
        let ids: Vec<&str> = biomes.keys().map(String::as_str).collect();
        let nights = night::load(&palette, assets.under(night::DIR, ".toml"), &ids)?;
        // Each map palette takes its own night, or the default one.
        let keys_for = |id: &str| {
            nights
                .get(id)
                .or(nights.get(night::DEFAULT))
                .map_or(&[][..], |k| &k[..])
        };
        let mut after_dark = BTreeMap::new();
        after_dark.insert(
            String::new(),
            night::after_dark(&palette, keys_for(night::DEFAULT)),
        );
        for (id, b) in &biomes {
            after_dark.insert(id.clone(), night::after_dark(&b.palette, keys_for(id)));
        }
        let people_after_dark = night::people(&palette);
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
            nights,
            after_dark,
            people_after_dark,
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

    /// The palettes for a map's scenery and for its tiles that give light, at a time of day
    /// outdoors (indoors and underground it is always `Day`).
    pub fn scene_palettes(&self, biome: Option<&str>, light: Daylight) -> (&Palette, &Palette) {
        let dark = biome
            .and_then(|b| self.after_dark.get(b))
            .or(self.after_dark.get(""));
        let scene = match (light, dark) {
            (Daylight::Twilight, Some(d)) => &d.twilight,
            (Daylight::Night, Some(d)) => &d.night,
            _ => {
                let p = self.scene_palette(biome);
                return (p, p);
            }
        };
        (&scene.scene, &scene.lit)
    }

    /// The palette for people, chests and the hero.
    pub fn people_palette(&self, light: Daylight) -> &Palette {
        match light {
            Daylight::Day => &self.palette,
            Daylight::Twilight => &self.people_after_dark.0,
            Daylight::Night => &self.people_after_dark.1,
        }
    }
}
