//! The game palette: up to 64 colours, each with a one-character key used in sprite grids.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn parse(hex: &str) -> Option<Rgb> {
        let h = hex.strip_prefix('#')?;
        if h.len() != 6 {
            return None;
        }
        let v = u32::from_str_radix(h, 16).ok()?;
        Some(Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }

    pub fn lerp(self, other: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
        Rgb(
            mix(self.0, other.0),
            mix(self.1, other.1),
            mix(self.2, other.2),
        )
    }

    pub fn luma(self) -> f32 {
        0.299 * f32::from(self.0) + 0.587 * f32::from(self.1) + 0.114 * f32::from(self.2)
    }
}

#[derive(Debug, Deserialize)]
struct PaletteFile {
    color: Vec<ColorEntry>,
}

#[derive(Debug, Deserialize)]
struct ColorEntry {
    key: String,
    name: String,
    hex: String,
}

#[derive(Clone, Debug)]
pub struct Palette {
    pub colors: Vec<Rgb>,
    pub names: Vec<String>,
    keys: HashMap<char, u8>,
}

pub const TRANSPARENT: char = '.';

/// A biome: the base palette with some colours changed. Maps that choose it draw their tiles
/// with it; people and the interface keep the base.
#[derive(Clone, Debug)]
pub struct Biome {
    pub palette: Palette,
    /// The keys it recolours, in file order.
    pub keys: Vec<char>,
}

impl Palette {
    pub fn parse(text: &str) -> Result<Palette, String> {
        let file: PaletteFile = toml::from_str(text).map_err(|e| format!("palette: {e}"))?;
        let mut palette = Palette {
            colors: Vec::new(),
            names: Vec::new(),
            keys: HashMap::new(),
        };
        if file.color.len() > 64 {
            return Err("palette: more than 64 colours".into());
        }
        for entry in file.color {
            let mut chars = entry.key.chars();
            let (Some(key), None) = (chars.next(), chars.next()) else {
                return Err(format!(
                    "palette: key {:?} must be one character",
                    entry.key
                ));
            };
            if key == TRANSPARENT || key.is_whitespace() {
                return Err(format!("palette: key {key:?} is reserved"));
            }
            let rgb = Rgb::parse(&entry.hex).ok_or_else(|| {
                format!("palette: {} has a bad colour {:?}", entry.name, entry.hex)
            })?;
            if palette
                .keys
                .insert(key, palette.colors.len() as u8)
                .is_some()
            {
                return Err(format!("palette: key {key:?} is used twice"));
            }
            palette.colors.push(rgb);
            palette.names.push(entry.name);
        }
        Ok(palette)
    }

    /// A biome from a file in the palette's own format that lists only the keys it recolours.
    /// Keys, indices and names stay those of this palette, so every sprite works with it.
    pub fn biome(&self, text: &str) -> Result<Biome, String> {
        let file: PaletteFile = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut palette = self.clone();
        let mut keys = Vec::new();
        for entry in file.color {
            let mut chars = entry.key.chars();
            let (Some(key), None) = (chars.next(), chars.next()) else {
                return Err(format!("key {:?} must be one character", entry.key));
            };
            let i = self
                .index(key)
                .ok_or_else(|| format!("key {key:?} is not in the base palette"))?;
            if keys.contains(&key) {
                return Err(format!("key {key:?} is used twice"));
            }
            palette.colors[i as usize] = Rgb::parse(&entry.hex)
                .ok_or_else(|| format!("{} has a bad colour {:?}", entry.name, entry.hex))?;
            keys.push(key);
        }
        Ok(Biome { palette, keys })
    }

    pub fn index(&self, key: char) -> Option<u8> {
        self.keys.get(&key).copied()
    }

    pub fn by_name(&self, name: &str) -> Option<Rgb> {
        self.names
            .iter()
            .position(|n| n == name)
            .map(|i| self.colors[i])
    }

    /// Colour by name; panics on a typo, so use it only with names from this crate.
    pub fn named(&self, name: &str) -> Rgb {
        self.by_name(name)
            .unwrap_or_else(|| panic!("palette has no colour named {name}"))
    }

    pub fn key_of(&self, index: u8) -> char {
        self.keys
            .iter()
            .find(|(_, i)| **i == index)
            .map(|(k, _)| *k)
            .unwrap_or('?')
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;

    fn game_palette() -> Palette {
        Palette::parse(Assets::embedded().get("assets/palette.toml").unwrap()).unwrap()
    }

    #[test]
    fn game_palette_is_valid() {
        let p = game_palette();
        assert!(
            (28..=64).contains(&p.colors.len()),
            "between 28 and 64 colours, got {}",
            p.colors.len()
        );
        assert_eq!(p.index('K'), Some(0));
        assert!(p.by_name("rune").is_some());
    }

    #[test]
    fn rejects_bad_palettes() {
        assert!(Palette::parse("[[color]]\nkey='.'\nname='x'\nhex='#000000'").is_err());
        assert!(Palette::parse("[[color]]\nkey='ab'\nname='x'\nhex='#000000'").is_err());
        assert!(Palette::parse("[[color]]\nkey='a'\nname='x'\nhex='000000'").is_err());
        let dup = "[[color]]\nkey='a'\nname='x'\nhex='#000000'\n[[color]]\nkey='a'\nname='y'\nhex='#ffffff'";
        assert!(Palette::parse(dup).is_err());
    }

    #[test]
    fn a_biome_recolours_keys_of_the_base() {
        let base = Palette::parse(
            "[[color]]\nkey='K'\nname='ink'\nhex='#000000'\n[[color]]\nkey='g'\nname='foliage-1'\nhex='#00ff00'",
        )
        .unwrap();
        let b = base
            .biome("[[color]]\nkey='g'\nname='autumn-foliage-1'\nhex='#aa6600'")
            .unwrap();
        assert_eq!(b.keys, vec!['g']);
        assert_eq!(
            b.palette.index('g'),
            base.index('g'),
            "same keys, same indices"
        );
        assert_eq!(b.palette.named("foliage-1"), Rgb(0xaa, 0x66, 0x00));
        assert_eq!(b.palette.named("ink"), base.named("ink"), "the rest stays");
        let one = |k: &str, hex: &str| format!("[[color]]\nkey='{k}'\nname='x'\nhex='{hex}'\n");
        let err = |t: &str| base.biome(t).unwrap_err();
        assert!(err(&one("q", "#ffffff")).contains("not in the base"));
        assert!(err(&one("g", "ffffff")).contains("bad colour"));
        assert!(err(&(one("g", "#ffffff") + &one("g", "#000000"))).contains("twice"));
    }
}
