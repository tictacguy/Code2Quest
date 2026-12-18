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
    /// Scenery at night outdoors: the base palette's under `""`, each biome's under its id.
    pub night_scenes: BTreeMap<String, night::Night>,
    /// People, chests and the hero at night outdoors.
    pub night_people: Palette,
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
        // Hand-picked night colours go on top of the computed ones, for every biome alike.
        let fixed: Vec<(u8, Rgb)> = match assets.get(night::PATH) {
            Some(text) => {
                let n = palette
                    .biome(text)
                    .map_err(|e| format!("{}: {e}", night::PATH))?;
                n.keys
                    .iter()
                    .map(|k| {
                        let i = palette.index(*k).expect("checked by biome()");
                        (i, n.palette.colors[i as usize])
                    })
                    .collect()
            }
            None => Vec::new(),
        };
        let mut night_scenes = BTreeMap::new();
        night_scenes.insert(String::new(), night::night(&palette, &fixed));
        for (id, b) in &biomes {
            night_scenes.insert(id.clone(), night::night(&b.palette, &fixed));
        }
        let night_people = night::people(&palette);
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
            night_scenes,
            night_people,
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

    /// The palettes for a map's scenery and for its tiles that give light, at night outdoors
    /// or not.
    pub fn scene_palettes(&self, biome: Option<&str>, night: bool) -> (&Palette, &Palette) {
        if !night {
            let p = self.scene_palette(biome);
            return (p, p);
        }
        let n = biome
            .and_then(|b| self.night_scenes.get(b))
            .unwrap_or(&self.night_scenes[""]);
        (&n.scene, &n.lit)
    }

    /// The palette for people, chests and the hero.
    pub fn people_palette(&self, night: bool) -> &Palette {
        if night {
            &self.night_people
        } else {
            &self.palette
        }
    }
}
