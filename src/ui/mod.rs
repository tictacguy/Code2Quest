//! Look and feel of the interface: colours taken from the game palette, window frames,
//! gauges, list rows and small text helpers. Screens in `app` build on these so every window
//! looks the same.

use crate::render::font;
use crate::render::term::{ColorMode, to_color};
use crate::render::{Canvas, Rgb};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::border;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Widget};

pub const INK: Rgb = Rgb(0x14, 0x10, 0x1c);
pub const PANEL: Rgb = Rgb(0x1d, 0x17, 0x2a);
pub const TEXT: Rgb = Rgb(0xe2, 0xdf, 0xe8);
pub const DIM: Rgb = Rgb(0x7c, 0x78, 0x91);
pub const GOLD: Rgb = Rgb(0xd6, 0x9a, 0x2a);
pub const LEMON: Rgb = Rgb(0xf7, 0xe0, 0x7a);
pub const RUNE: Rgb = Rgb(0x47, 0xb8, 0xa6);
pub const RED: Rgb = Rgb(0xe0, 0x57, 0x3a);
pub const GREEN: Rgb = Rgb(0x5a, 0xa0, 0x43);
pub const SKY: Rgb = Rgb(0x4c, 0x8f, 0xd6);
pub const VIOLET: Rgb = Rgb(0xb5, 0x7a, 0xd6);
pub const NIGHT: Rgb = Rgb(0x17, 0x22, 0x4a);

/// Colours and frames for the current terminal.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub mode: ColorMode,
    /// No Unicode: ASCII borders and bars.
    pub ascii: bool,
}

const ASCII_BORDER: border::Set = border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

impl Theme {
    pub fn color(&self, c: Rgb) -> Color {
        to_color(c, self.mode)
    }

    fn fg(&self, c: Rgb) -> Style {
        if self.mode == ColorMode::Mono {
            Style::default()
        } else {
            Style::default().fg(self.color(c))
        }
    }

    pub fn base(&self) -> Style {
        if self.mode == ColorMode::Mono {
            Style::default()
        } else {
            Style::default().fg(self.color(TEXT)).bg(self.color(PANEL))
        }
    }
    pub fn text(&self) -> Style {
        self.fg(TEXT)
    }
    pub fn dim(&self) -> Style {
        if self.mode == ColorMode::Mono {
            Style::default().add_modifier(Modifier::DIM)
        } else {
            self.fg(DIM)
        }
    }
    pub fn title(&self) -> Style {
        self.fg(LEMON).add_modifier(Modifier::BOLD)
    }
    pub fn gold(&self) -> Style {
        self.fg(LEMON)
    }
    pub fn accent(&self) -> Style {
        self.fg(RUNE).add_modifier(Modifier::BOLD)
    }
    pub fn bad(&self) -> Style {
        self.fg(RED)
    }
    pub fn good(&self) -> Style {
        self.fg(GREEN)
    }
    pub fn mp(&self) -> Style {
        self.fg(SKY)
    }
    pub fn magic(&self) -> Style {
        self.fg(VIOLET)
    }
    pub fn selected(&self) -> Style {
        if self.mode == ColorMode::Mono {
            Style::default().add_modifier(Modifier::REVERSED)
        } else {
            self.fg(LEMON).add_modifier(Modifier::BOLD)
        }
    }

    pub fn cursor(&self) -> &'static str {
        if self.ascii { ">" } else { "▸" }
    }

    /// The game's window: rounded gold frame on a dark panel, title in the top edge.
    pub fn window<'a>(&self, title: &'a str) -> Block<'a> {
        let mut b = Block::default()
            .borders(Borders::ALL)
            .style(self.base())
            .border_style(self.fg(GOLD));
        b = if self.ascii {
            b.border_set(ASCII_BORDER)
        } else {
            b.border_type(BorderType::Rounded)
        };
        if !title.is_empty() {
            b = b.title(Span::styled(format!(" {title} "), self.title()));
        }
        b
    }

    /// Clear an area and draw a window there; returns the inner area.
    pub fn frame(&self, buf: &mut Buffer, area: Rect, title: &str) -> Rect {
        Clear.render(area, buf);
        let block = self.window(title);
        let inner = block.inner(area);
        block.render(area, buf);
        inner
    }

    /// A bar like `▰▰▰▱▱` (or `###--`).
    pub fn gauge(&self, cur: i32, max: i32, width: usize, style: Style) -> Span<'static> {
        let filled = if max <= 0 {
            0
        } else {
            ((cur.max(0) as f64 / max as f64) * width as f64).ceil() as usize
        }
        .min(width);
        let (on, off) = if self.ascii {
            ("#", "-")
        } else {
            ("▰", "▱")
        };
        Span::styled(
            format!("{}{}", on.repeat(filled), off.repeat(width - filled)),
            style,
        )
    }

    /// HP style that turns yellow and red as it drops.
    pub fn hp_style(&self, cur: i32, max: i32) -> Style {
        if cur <= 0 {
            self.bad().add_modifier(Modifier::DIM)
        } else if cur * 4 <= max {
            self.bad()
        } else if cur * 2 <= max {
            self.gold()
        } else {
            self.good()
        }
    }

    /// A menu row with the cursor when selected.
    pub fn row(&self, text: impl Into<String>, selected: bool, enabled: bool) -> Line<'static> {
        let mark = if selected {
            format!("{} ", self.cursor())
        } else {
            "  ".into()
        };
        let style = if !enabled {
            self.dim()
        } else if selected {
            self.selected()
        } else {
            self.text()
        };
        Line::from(vec![
            Span::styled(mark, self.accent()),
            Span::styled(text.into(), style),
        ])
    }
}

/// A rectangle of the given size centred in `area` (clamped to it).
pub fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

/// First index to show so that `cursor` stays visible in a list of `rows` rows.
pub fn scroll(cursor: usize, rows: usize) -> usize {
    if rows == 0 {
        0
    } else {
        cursor.saturating_sub(rows - 1)
    }
}

/// Draw text into a canvas with the 5x8 pixel font and a dark outline (damage numbers,
/// labels on pixel scenes).
pub fn canvas_text(canvas: &mut Canvas, x: i32, y: i32, text: &str, color: Rgb, outline: Rgb) {
    let step = font::GLYPH_W as i32 + 1;
    for pass in 0..2 {
        for (i, ch) in text.chars().enumerate() {
            let Some(rows) = font::glyph(ch) else {
                continue;
            };
            let gx = x + i as i32 * step;
            for (ry, row) in rows.iter().enumerate() {
                for (rx, c) in row.chars().enumerate() {
                    if c == '.' || c == ' ' {
                        continue;
                    }
                    let (px, py) = (gx + rx as i32, y + ry as i32);
                    if pass == 0 {
                        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            canvas.set(px + dx, py + dy, outline);
                        }
                    } else {
                        canvas.set(px, py, color);
                    }
                }
            }
        }
    }
}

/// Pixel width of a string in the canvas font.
pub fn canvas_text_width(text: &str) -> i32 {
    text.chars().count() as i32 * (font::GLYPH_W as i32 + 1) - 1
}

/// Fill {hero} and {gold} in dialogue text.
pub fn fill(text: &str, hero: &str, gold: u32) -> String {
    text.replace("{hero}", hero)
        .replace("{gold}", &gold.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(
            centered(Rect::new(0, 0, 10, 10), 4, 2),
            Rect::new(3, 4, 4, 2)
        );
        assert_eq!(scroll(0, 5), 0);
        assert_eq!(scroll(7, 5), 3);
        assert_eq!(fill("Hi {hero}, {gold}g", "Ada", 5), "Hi Ada, 5g");
        let t = Theme {
            mode: ColorMode::Mono,
            ascii: true,
        };
        assert_eq!(t.gauge(5, 10, 4, Style::default()).content, "##--");
        assert_eq!(t.gauge(0, 10, 4, Style::default()).content, "----");
    }
}
