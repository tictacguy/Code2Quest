//! Sprites as text.
//!
//! A `.sprite` file holds one or more sprites. Each pixel is one palette key, `.` is transparent:
//!
//! ```text
//! # comment
//! sprite hero
//! size 16 16
//! frame down_0
//! ......KKKK......
//! ...  (16 rows of 16 keys)
//! frame right_0 = mirror left_0
//! ```
//!
//! `= mirror <frame>` flips an earlier frame horizontally and `= copy <frame>` repeats it.
//! Everything is checked when the file is parsed: sizes, keys, duplicate names.

use super::palette::{Palette, TRANSPARENT};
use std::collections::BTreeMap;

/// The widest and tallest a sprite can be: room for a whole battle backdrop (384x216).
pub const MAX_SIZE: usize = 512;

/// How many rows at the bottom of a sprite are its feet.
const FEET_ROWS: usize = 4;

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub name: String,
    /// Row-major palette indices; None is transparent.
    pub pixels: Vec<Option<u8>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub frames: Vec<Frame>,
    /// The first and last opaque columns of the bottom `FEET_ROWS` rows of the frame it
    /// stands still in (`down_0`, or else the first): a person's feet. None if those rows are
    /// empty. Worked out once, when the sprite is read.
    pub feet: Option<(usize, usize)>,
}

impl Sprite {
    pub fn frame(&self, name: &str) -> Option<&Frame> {
        self.frames.iter().find(|f| f.name == name)
    }

    /// The named frame, or the first one.
    pub fn frame_or_first(&self, name: &str) -> &Frame {
        self.frame(name).unwrap_or(&self.frames[0])
    }

    /// The name of the first of `names` this sprite has: an optional frame followed by the
    /// ones to fall back on.
    pub fn first_of<'a>(&self, names: &[&'a str]) -> Option<&'a str> {
        names.iter().copied().find(|n| self.frame(n).is_some())
    }

    pub fn pixel(&self, frame: &Frame, x: usize, y: usize) -> Option<u8> {
        frame.pixels[y * self.width + x]
    }

    /// Bounding box of the opaque pixels of a frame: (x, y, w, h).
    pub fn bounds(&self, frame: &Frame) -> Option<(usize, usize, usize, usize)> {
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.pixel(frame, x, y).is_some() {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        (x0 != usize::MAX).then(|| (x0, y0, x1 - x0 + 1, y1 - y0 + 1))
    }
}

#[derive(Clone, Debug, Default)]
pub struct SpriteBook {
    pub sprites: BTreeMap<String, Sprite>,
}

impl SpriteBook {
    pub fn get(&self, name: &str) -> Option<&Sprite> {
        self.sprites.get(name)
    }

    /// Parse a file and add its sprites. `origin` names the file in error messages.
    pub fn add_file(&mut self, origin: &str, text: &str, palette: &Palette) -> Result<(), String> {
        for sprite in parse(origin, text, palette)? {
            if self.sprites.contains_key(&sprite.name) {
                return Err(format!("{origin}: sprite {} is defined twice", sprite.name));
            }
            self.sprites.insert(sprite.name.clone(), sprite);
        }
        Ok(())
    }
}

pub fn parse(origin: &str, text: &str, palette: &Palette) -> Result<Vec<Sprite>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut sprites: Vec<Sprite> = Vec::new();
    let mut current: Option<Sprite> = None;
    let mut i = 0;
    let err = |line: usize, msg: String| format!("{origin}:{}: {msg}", line + 1);

    while i < lines.len() {
        let line = lines[i].trim_end();
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            i += 1;
            continue;
        }
        let mut words = trimmed.split_whitespace();
        match words.next() {
            Some("sprite") => {
                if let Some(done) = current.take() {
                    sprites.push(finish(origin, done)?);
                }
                let name = words
                    .next()
                    .ok_or_else(|| err(i, "sprite needs a name".into()))?;
                current = Some(Sprite {
                    name: name.to_string(),
                    width: 0,
                    height: 0,
                    frames: Vec::new(),
                    feet: None,
                });
            }
            Some("size") => {
                let s = current
                    .as_mut()
                    .ok_or_else(|| err(i, "size before sprite".into()))?;
                let w: usize = words.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let h: usize = words.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                if !(1..=MAX_SIZE).contains(&w) || !(1..=MAX_SIZE).contains(&h) {
                    return Err(err(
                        i,
                        format!("size must be two numbers from 1 to {MAX_SIZE}"),
                    ));
                }
                s.width = w;
                s.height = h;
            }
            Some("frame") => {
                let s = current
                    .as_mut()
                    .ok_or_else(|| err(i, "frame before sprite".into()))?;
                if s.width == 0 {
                    return Err(err(i, format!("{}: size must come before frames", s.name)));
                }
                let name = words
                    .next()
                    .ok_or_else(|| err(i, "frame needs a name".into()))?;
                if s.frame(name).is_some() {
                    return Err(err(i, format!("{}: frame {name} is defined twice", s.name)));
                }
                if let Some(eq) = words.next() {
                    if eq != "=" {
                        return Err(err(
                            i,
                            "expected '= mirror <frame>' or '= copy <frame>'".into(),
                        ));
                    }
                    let op = words.next().unwrap_or("");
                    let src_name = words.next().unwrap_or("");
                    let src = s.frame(src_name).ok_or_else(|| {
                        err(i, format!("{}: no earlier frame {src_name:?}", s.name))
                    })?;
                    let pixels = match op {
                        "copy" => src.pixels.clone(),
                        "mirror" => {
                            let mut out = Vec::with_capacity(src.pixels.len());
                            for y in 0..s.height {
                                for x in (0..s.width).rev() {
                                    out.push(src.pixels[y * s.width + x]);
                                }
                            }
                            out
                        }
                        _ => return Err(err(i, format!("unknown frame operation {op:?}"))),
                    };
                    s.frames.push(Frame {
                        name: name.to_string(),
                        pixels,
                    });
                    i += 1;
                    continue;
                }
                let mut pixels = Vec::with_capacity(s.width * s.height);
                for row in 0..s.height {
                    let at = i + 1 + row;
                    let Some(raw) = lines.get(at) else {
                        return Err(err(
                            at,
                            format!("{}/{name}: expected {} rows", s.name, s.height),
                        ));
                    };
                    let raw = raw.trim();
                    let count = raw.chars().count();
                    if count != s.width {
                        return Err(err(
                            at,
                            format!(
                                "{}/{name}: row has {count} pixels, expected {}",
                                s.name, s.width
                            ),
                        ));
                    }
                    for ch in raw.chars() {
                        if ch == TRANSPARENT {
                            pixels.push(None);
                        } else {
                            let idx = palette.index(ch).ok_or_else(|| {
                                err(
                                    at,
                                    format!("{}/{name}: {ch:?} is not in the palette", s.name),
                                )
                            })?;
                            pixels.push(Some(idx));
                        }
                    }
                }
                s.frames.push(Frame {
                    name: name.to_string(),
                    pixels,
                });
                i += s.height + 1;
                continue;
            }
            Some(other) => return Err(err(i, format!("unexpected {other:?}"))),
            None => {}
        }
        i += 1;
    }
    if let Some(done) = current.take() {
        sprites.push(finish(origin, done)?);
    }
    Ok(sprites)
}

fn finish(origin: &str, mut sprite: Sprite) -> Result<Sprite, String> {
    if sprite.frames.is_empty() {
        return Err(format!("{origin}: sprite {} has no frames", sprite.name));
    }
    let still = sprite.frame_or_first("down_0");
    let rows = sprite.height.saturating_sub(FEET_ROWS)..sprite.height;
    let opaque: Vec<usize> = (0..sprite.width)
        .filter(|&x| rows.clone().any(|y| sprite.pixel(still, x, y).is_some()))
        .collect();
    sprite.feet = opaque.first().zip(opaque.last()).map(|(&a, &b)| (a, b));
    Ok(sprite)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        Palette::parse("[[color]]\nkey='K'\nname='ink'\nhex='#000000'\n[[color]]\nkey='W'\nname='w'\nhex='#ffffff'").unwrap()
    }

    #[test]
    fn parses_frames_and_mirrors() {
        let text = "sprite s\nsize 3 2\nframe a\nK..\nKW.\nframe b = mirror a\nframe c = copy a\n";
        let s = &parse("t", text, &palette()).unwrap()[0];
        assert_eq!(s.frames.len(), 3);
        assert_eq!(
            s.frame("b").unwrap().pixels,
            vec![None, None, Some(0), None, Some(1), Some(0)]
        );
        assert_eq!(s.frame("c").unwrap().pixels, s.frame("a").unwrap().pixels);
        assert_eq!(s.bounds(s.frame("a").unwrap()), Some((0, 0, 2, 2)));
    }

    #[test]
    fn reports_bad_rows_keys_and_names() {
        let p = palette();
        assert!(
            parse("t", "sprite s\nsize 2 1\nframe a\nKKK\n", &p)
                .unwrap_err()
                .contains("3 pixels")
        );
        assert!(
            parse("t", "sprite s\nsize 2 1\nframe a\nKZ\n", &p)
                .unwrap_err()
                .contains("not in the palette")
        );
        assert!(
            parse("t", "sprite s\nsize 1 1\nframe a\nK\nframe a\nK\n", &p)
                .unwrap_err()
                .contains("twice")
        );
        assert!(
            parse("t", "sprite s\nsize 1 1\n", &p)
                .unwrap_err()
                .contains("no frames")
        );
        assert!(
            parse("t", "sprite s\nsize 1 1\nframe b = mirror a\n", &p)
                .unwrap_err()
                .contains("no earlier frame")
        );
        assert!(
            parse("t", "sprite s\nsize 2 2\nframe a\nKK\n", &p)
                .unwrap_err()
                .contains("expected 2 rows")
        );
        assert!(
            parse("t", "sprite s\nsize 513 1\nframe a\n", &p)
                .unwrap_err()
                .contains("1 to 512")
        );
    }

    #[test]
    fn big_sprites_and_fallback_frames() {
        let p = palette();
        let row = "K".repeat(384);
        let text = format!("sprite field\nsize 384 2\nframe base\n{row}\n{row}\n");
        let s = &parse("t", &text, &p).unwrap()[0];
        assert_eq!((s.width, s.height), (384, 2));
        assert_eq!(s.first_of(&["attack", "base"]), Some("base"));
        assert_eq!(s.first_of(&["base", "attack"]), Some("base"));
        assert_eq!(s.first_of(&["attack", "hurt"]), None);
    }
}
