//! Terminal capabilities and the half-block painter.
//!
//! One terminal cell shows two vertical pixels: the upper one as the foreground of `▀` and the
//! lower one as the background. With true colour that is exact; with 256 colours each pixel is
//! quantized to the xterm palette. Terminals without Unicode or with fewer colours get the ASCII
//! renderer, which draws each tile as a character instead (see `ui::ascii`).

use super::canvas::Canvas;
use super::palette::{Rgb, to_ansi256};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    TrueColor,
    Ansi256,
    Basic16,
    Mono,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    pub color: ColorMode,
    pub unicode: bool,
}

impl Caps {
    /// Whether the pixel renderer can be used; otherwise the ASCII renderer is.
    pub fn pixels(&self) -> bool {
        self.unicode && matches!(self.color, ColorMode::TrueColor | ColorMode::Ansi256)
    }

    pub fn label(&self) -> &'static str {
        match (self.pixels(), self.color) {
            (true, ColorMode::TrueColor) => "pixels, true colour",
            (true, _) => "pixels, 256 colours",
            (false, ColorMode::Mono) => "text, no colour",
            (false, _) => "text, basic colours",
        }
    }

    /// Detect from the environment. `C2Q_COLOR` (truecolor, 256, 16, mono) and `C2Q_ASCII=1`
    /// override the guess.
    pub fn detect() -> Caps {
        Self::from_env(|k| std::env::var(k).ok())
    }

    pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Caps {
        let lower = |k: &str| get(k).map(|v| v.to_ascii_lowercase()).unwrap_or_default();
        let color = match lower("C2Q_COLOR").as_str() {
            "truecolor" | "24bit" => ColorMode::TrueColor,
            "256" => ColorMode::Ansi256,
            "16" => ColorMode::Basic16,
            "mono" | "none" => ColorMode::Mono,
            _ => {
                let term = lower("TERM");
                let colorterm = lower("COLORTERM");
                let program = lower("TERM_PROGRAM");
                if get("NO_COLOR").is_some_and(|v| !v.is_empty()) || term == "dumb" {
                    ColorMode::Mono
                } else if colorterm.contains("truecolor")
                    || colorterm.contains("24bit")
                    || [
                        "iterm.app",
                        "wezterm",
                        "vscode",
                        "ghostty",
                        "kitty",
                        "alacritty",
                        "warpterminal",
                    ]
                    .contains(&program.as_str())
                    || term.contains("kitty")
                    || term.contains("direct")
                {
                    ColorMode::TrueColor
                } else if term.contains("256")
                    || program == "apple_terminal"
                    || term.starts_with("tmux")
                {
                    ColorMode::Ansi256
                } else if get("WT_SESSION").is_some() {
                    ColorMode::TrueColor
                } else {
                    ColorMode::Basic16
                }
            }
        };
        let locale = format!(
            "{} {} {}",
            lower("LC_ALL"),
            lower("LC_CTYPE"),
            lower("LANG")
        );
        let unicode = !matches!(lower("C2Q_ASCII").as_str(), "1" | "true" | "yes")
            && (locale.contains("utf-8")
                || locale.contains("utf8")
                || cfg!(windows)
                || get("WT_SESSION").is_some());
        Caps { color, unicode }
    }
}

pub fn to_color(c: Rgb, mode: ColorMode) -> Color {
    match mode {
        ColorMode::TrueColor => Color::Rgb(c.0, c.1, c.2),
        ColorMode::Ansi256 => Color::Indexed(to_ansi256(c)),
        ColorMode::Basic16 => basic16(c),
        ColorMode::Mono => Color::Reset,
    }
}

fn basic16(c: Rgb) -> Color {
    let table: [(Rgb, Color); 16] = [
        (Rgb(0, 0, 0), Color::Black),
        (Rgb(170, 0, 0), Color::Red),
        (Rgb(0, 170, 0), Color::Green),
        (Rgb(170, 85, 0), Color::Yellow),
        (Rgb(0, 0, 170), Color::Blue),
        (Rgb(170, 0, 170), Color::Magenta),
        (Rgb(0, 170, 170), Color::Cyan),
        (Rgb(170, 170, 170), Color::Gray),
        (Rgb(85, 85, 85), Color::DarkGray),
        (Rgb(255, 85, 85), Color::LightRed),
        (Rgb(85, 255, 85), Color::LightGreen),
        (Rgb(255, 255, 85), Color::LightYellow),
        (Rgb(85, 85, 255), Color::LightBlue),
        (Rgb(255, 85, 255), Color::LightMagenta),
        (Rgb(85, 255, 255), Color::LightCyan),
        (Rgb(255, 255, 255), Color::White),
    ];
    let d = |a: Rgb, b: Rgb| {
        let f = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
        f(a.0, b.0) + f(a.1, b.1) + f(a.2, b.2)
    };
    table
        .iter()
        .min_by_key(|(rgb, _)| d(c, *rgb))
        .map(|(_, col)| *col)
        .unwrap()
}

/// Paint a canvas into a buffer area with half blocks. The canvas should be
/// `area.width` pixels wide and `area.height * 2` pixels tall; anything outside is clipped.
pub fn paint(buf: &mut Buffer, area: Rect, canvas: &Canvas, mode: ColorMode) {
    let rows = (canvas.height / 2).min(area.height as usize);
    let cols = canvas.width.min(area.width as usize);
    for cy in 0..rows {
        for cx in 0..cols {
            let top = canvas.get(cx, cy * 2);
            let bottom = canvas.get(cx, cy * 2 + 1);
            let pos = (area.x + cx as u16, area.y + cy as u16);
            if let Some(cell) = buf.cell_mut(pos) {
                if top == bottom {
                    // Only the background shows. A neutral foreground spares the terminal a
                    // colour change it would never see (about a tenth of the bytes of a
                    // scrolling frame).
                    cell.set_symbol(" ")
                        .set_bg(to_color(bottom, mode))
                        .set_fg(Color::Reset);
                } else {
                    cell.set_symbol("▀")
                        .set_fg(to_color(top, mode))
                        .set_bg(to_color(bottom, mode));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn detects_common_terminals() {
        let tc = Caps::from_env(env(&[("COLORTERM", "truecolor"), ("LANG", "en_US.UTF-8")]));
        assert_eq!(
            tc,
            Caps {
                color: ColorMode::TrueColor,
                unicode: true
            }
        );
        assert!(tc.pixels());
        let apple = Caps::from_env(env(&[
            ("TERM_PROGRAM", "Apple_Terminal"),
            ("LANG", "it_IT.UTF-8"),
        ]));
        assert_eq!(apple.color, ColorMode::Ansi256);
        let dumb = Caps::from_env(env(&[("TERM", "dumb")]));
        assert_eq!(dumb.color, ColorMode::Mono);
        assert!(!dumb.pixels());
        let no_color = Caps::from_env(env(&[("NO_COLOR", "1"), ("COLORTERM", "truecolor")]));
        assert_eq!(no_color.color, ColorMode::Mono);
    }

    #[test]
    fn overrides_win() {
        let caps = Caps::from_env(env(&[
            ("C2Q_COLOR", "256"),
            ("COLORTERM", "truecolor"),
            ("LANG", "C.UTF-8"),
            ("C2Q_ASCII", "1"),
        ]));
        assert_eq!(caps.color, ColorMode::Ansi256);
        assert!(!caps.unicode);
    }

    #[test]
    fn paints_half_blocks() {
        let mut canvas = Canvas::new(2, 2, Rgb(0, 0, 0));
        canvas.set(0, 0, Rgb(255, 0, 0));
        let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
        paint(
            &mut buf,
            Rect::new(0, 0, 2, 1),
            &canvas,
            ColorMode::TrueColor,
        );
        assert_eq!(buf[(0, 0)].symbol(), "▀");
        assert_eq!(buf[(0, 0)].fg, Color::Rgb(255, 0, 0));
        assert_eq!(buf[(1, 0)].symbol(), " ");
    }
}
