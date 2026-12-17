//! The game palette: about thirty colours, each with a one-character key used in sprite grids.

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

/// Nearest colour in the xterm 256-colour set (indices 16..=255), for terminals without true
/// colour.
pub fn to_ansi256(c: Rgb) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let near = |v: u8| -> usize {
        LEVELS
            .iter()
            .enumerate()
            .min_by_key(|(_, l)| (i32::from(**l) - i32::from(v)).abs())
            .map(|(i, _)| i)
            .unwrap()
    };
    let (ri, gi, bi) = (near(c.0), near(c.1), near(c.2));
    let cube = Rgb(LEVELS[ri], LEVELS[gi], LEVELS[bi]);
    let gray_level = ((c.luma() - 8.0) / 10.0).round().clamp(0.0, 23.0) as u8;
    let gv = 8 + 10 * gray_level;
    let gray = Rgb(gv, gv, gv);
    let dist = |a: Rgb, b: Rgb| {
        let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
        d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)
    };
    if dist(c, gray) < dist(c, cube) {
        232 + gray_level
    } else {
        16 + 36 * ri as u8 + 6 * gi as u8 + bi as u8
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
            (28..=40).contains(&p.colors.len()),
            "about 32 colours, got {}",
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
    fn ansi256_maps_extremes() {
        assert_eq!(to_ansi256(Rgb(255, 0, 0)), 196);
        assert_eq!(to_ansi256(Rgb(0, 0, 0)), 16);
        assert!(to_ansi256(Rgb(128, 128, 128)) >= 232);
    }
}
