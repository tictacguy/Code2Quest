//! The panel right of the map: where and when, the party, the quest, a map of the area and
//! buttons for the main windows, which also answer a click. Its small pixel art (icons, bars,
//! portraits, the map) lies on the text cells at one art pixel per pixel of the font, so an
//! icon or a bar is centred on the text beside it.
//!
//! From the top: a card with the time and the gold, in a zone a card with its name and the
//! level of its monsters, the party (a portrait, the name and the level, then HP and MP as
//! bars with their values), the quest, the map and the buttons at the
//! bottom. A short panel first makes the buttons one row, then drops the section titles, then
//! gives each member two rows; the map shows only when there is room left, and spare rows
//! show the latest messages.

use super::kit::{
    AMBER, CARD, CARD_HI, EDGE, LINE, bar, cap, hp_color, key_cap, on, portrait, style, wrap,
};
use super::view::{current_goal, quest_icon, sky};
use super::{App, Session};
use crate::game::DayPhase;
use crate::input::Act;
use crate::lang::{tr, trf};
use crate::render::png::{CH, CW};
use crate::render::{Canvas, Rgb};
use crate::ui::icons::Icon;
use crate::ui::{DIM, GOLD, GREEN, INK, LEMON, PANEL, RED, RUNE, SKY, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Block, BorderType, Borders, Widget};

/// A tile of the map, in pixels, at least and at most.
const TILE_MIN: i32 = 3;
const TILE_MAX: i32 = 8;
/// The tallest map, in rows, and the shortest worth showing.
const MAP_MAX: u16 = 14;
const MAP_MIN: u16 = 5;
/// Lines of the quest's objective at most.
const GOAL_LINES: usize = 3;
/// Rows of the zone's card, the gap below it included.
const ZONE_ROWS: u16 = 3;

/// How the battles of a zone compare with the party. The panel says it in words as well as
/// in colour.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Danger {
    /// At or below the party's level.
    Easy,
    /// One or two levels above.
    Risky,
    /// Three or more above.
    Deadly,
}

impl Danger {
    fn of(zone: u32, party: u32) -> Danger {
        match zone.saturating_sub(party) {
            0 => Danger::Easy,
            1 | 2 => Danger::Risky,
            _ => Danger::Deadly,
        }
    }

    fn color(self) -> Rgb {
        match self {
            Danger::Easy => GREEN,
            Danger::Risky => AMBER,
            Danger::Deadly => RED,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Danger::Easy => tr("easy"),
            Danger::Risky => tr("risky"),
            Danger::Deadly => tr("dangerous"),
        }
    }
}

/// The party's level, as zones are measured against it: the mean of the members in the
/// line-up, rounded.
fn party_level(g: &crate::game::GameState) -> u32 {
    let members = g.active_members();
    let n = members.len().max(1) as u32;
    let sum: u32 = members.iter().map(|c| c.level).sum();
    (sum + n / 2) / n
}

/// The level of a zone's battles and how they compare with the party; None for a zone
/// without them.
fn zone_danger(
    zone: &crate::content::Zone,
    content: &crate::content::Content,
    party: u32,
) -> Option<(u32, Danger)> {
    let table = content.encounters.get(zone.encounters.as_ref()?)?;
    let level = table.level(&content.enemies);
    Some((level, Danger::of(level, party)))
}

/// The buttons, in order: the action, its icon and its name.
fn buttons() -> [(Act, Icon, &'static str); 4] {
    [
        (Act::Menu, Icon::Bag, tr("Menu")),
        (Act::Map, Icon::Map, tr("Map")),
        (Act::Journal, Icon::Book, tr("Journal")),
        (Act::Help, Icon::Help, tr("Help")),
    ]
}

/// How the panel fits its rows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plan {
    /// Rows per party member: 3 (name, HP, MP) or 2 (name, HP).
    member: u16,
    /// Whether the party, the quest and the map have a title row.
    titles: bool,
    /// Buttons two rows of boxes (6 rows) or one row of small ones.
    big_buttons: bool,
}

impl Plan {
    fn rows(self, members: u16, goal: Option<u16>) -> u16 {
        let t = u16::from(self.titles);
        let header = 3;
        let party = t + members * self.member + 1;
        let quest = goal.map_or(0, |lines| t + 1 + lines + 1);
        let buttons = if self.big_buttons { 6 } else { 1 };
        header + party + quest + buttons
    }

    /// The richest plan that fits `height` rows.
    fn fit(height: u16, members: u16, goal: Option<u16>) -> Plan {
        let plans = [
            Plan {
                member: 3,
                titles: true,
                big_buttons: true,
            },
            Plan {
                member: 3,
                titles: true,
                big_buttons: false,
            },
            Plan {
                member: 3,
                titles: false,
                big_buttons: false,
            },
            Plan {
                member: 2,
                titles: false,
                big_buttons: false,
            },
        ];
        plans
            .into_iter()
            .find(|p| p.rows(members, goal) <= height)
            .unwrap_or(plans[3])
    }
}

pub fn draw(app: &App, s: &Session, buf: &mut Buffer, area: Rect) {
    let t = &app.ctx.theme;
    let g = &s.g;
    let inner = t.frame(buf, area, "");
    if inner.width < 20 || inner.height < 6 {
        return;
    }
    let (x0, w) = (inner.x, inner.width);
    let surface = &app.surface;
    let mut hits = app.hits.borrow_mut();

    // The place on the top edge, after a pin.
    surface.paint_fine(
        buf,
        Rect::new(area.x + 1, area.y, 2, 1),
        &Icon::Pin.canvas(PANEL),
    );
    let name = crate::ui::ellipsize(&s.field.name, usize::from(w) - 4);
    buf.set_string(area.x + 3, area.y, format!(" {name} "), t.title());

    let members = g.active_members();
    let goal = current_goal(app, s);
    let goal_lines = goal.as_ref().map(|goal| {
        let mut l = wrap(&goal.step, usize::from(w) - 2);
        l.truncate(GOAL_LINES);
        l
    });
    let content = &app.ctx.content;
    let zone = s.field.zone(content, g.x, g.y);
    let zone_rows = if zone.is_some() { ZONE_ROWS } else { 0 };
    let plan = Plan::fit(
        inner.height.saturating_sub(zone_rows),
        members.len() as u16,
        goal_lines.as_ref().map(|l| l.len() as u16),
    );
    let bottom = inner.bottom();
    let mut y = inner.y;
    let card = |buf: &mut Buffer, y: u16, rows: u16, bg: Rgb| {
        let r = Rect::new(x0, y, w, rows).intersection(inner);
        buf.set_style(r, on(TEXT, bg));
    };
    let title = |buf: &mut Buffer, y: u16, text: &str| {
        if plan.titles && y < bottom {
            buf.set_string(x0, y, text, style(GOLD));
        }
    };

    // Time and gold.
    card(buf, y, 2, CARD);
    let phase = g.time.phase();
    let sky = match phase {
        DayPhase::Day => Icon::Sun,
        DayPhase::Dawn | DayPhase::Dusk => Icon::Dusk,
        DayPhase::Night => Icon::Moon,
    };
    surface.paint_fine(buf, Rect::new(x0 + 1, y, 2, 1), &sky.canvas(CARD));
    let clock = g.time.clock();
    buf.set_string(x0 + 4, y, &clock, style(TEXT));
    buf.set_string(
        x0 + 5 + clock.chars().count() as u16,
        y,
        phase.name(),
        style(DIM),
    );
    let gold = g.gold.to_string();
    let gx = (x0 + w).saturating_sub(2 + gold.chars().count() as u16);
    buf.set_string(gx, y, &gold, style(LEMON));
    surface.paint_fine(
        buf,
        Rect::new(gx.saturating_sub(3), y, 2, 1),
        &Icon::Coin.canvas(CARD),
    );
    buf.set_stringn(
        x0 + 1,
        y + 1,
        g.time.short(),
        usize::from(w) - 2,
        style(DIM),
    );
    // The hourglass at work: how many times faster, under the gold.
    let hurry = app.hurry();
    if hurry > 1 {
        let text = format!("x{hurry}");
        let hx = (x0 + w).saturating_sub(2 + text.chars().count() as u16);
        buf.set_string(hx.saturating_sub(1), y + 1, " ", style(DIM));
        buf.set_string(hx, y + 1, &text, style(GOLD));
        surface.paint_fine(
            buf,
            Rect::new(hx.saturating_sub(3), y + 1, 2, 1),
            &Icon::Clock.canvas(CARD),
        );
    }
    y += 3;

    // The zone: its name, then the level of its monsters and what that means for this party,
    // in words and in colour.
    if let Some(z) = zone {
        card(buf, y, 2, CARD);
        surface.paint_fine(buf, Rect::new(x0 + 1, y, 2, 1), &Icon::Map.canvas(CARD));
        let zone_name = crate::ui::ellipsize(&z.name, usize::from(w) - 5);
        buf.set_string(x0 + 4, y, zone_name, style(TEXT));
        match zone_danger(z, content, party_level(g)) {
            Some((level, danger)) => {
                let lv = trf("Monsters Lv {level}", &[("level", &level.to_string())]);
                buf.set_stringn(x0 + 4, y + 1, &lv, usize::from(w) - 5, style(DIM));
                let word = danger.word();
                let wx = (x0 + w).saturating_sub(2 + word.chars().count() as u16);
                let after = x0 + 5 + lv.chars().count() as u16;
                if wx >= after {
                    buf.set_string(wx, y + 1, word, style(danger.color()));
                }
            }
            None => {
                let calm = tr("No monsters here");
                buf.set_stringn(x0 + 4, y + 1, calm, usize::from(w) - 5, style(GREEN));
            }
        }
        y += ZONE_ROWS;
    }

    // The party.
    title(buf, y, tr("Party"));
    y += u16::from(plan.titles);
    let art = &app.ctx.art;
    for (i, c) in members.iter().enumerate() {
        let rows = plan.member;
        if y + rows > bottom {
            break;
        }
        let bg = if i == 0 { CARD_HI } else { CARD };
        card(buf, y, rows, bg);
        let d = c.derive(content);
        // A portrait in a small frame, the head and shoulders of the front frame.
        let (pw, ph) = (4 * CW as i32, i32::from(rows) * CH as i32);
        let mut pc = Canvas::new(pw as usize, ph as usize, bg);
        let face = portrait(art, &c.sprite, &c.recolor, bg);
        pc.blit(&face, 0, (ph - 24) / 2);
        surface.paint_fine(buf, Rect::new(x0 + 1, y, 4, rows), &pc);
        // Name, statuses and level.
        let tx = x0 + 6;
        let name_style = style(if i == 0 { LEMON } else { TEXT });
        let lv = trf("Lv {level}", &[("level", &c.level.to_string())]);
        let lx = (x0 + w).saturating_sub(1 + lv.chars().count() as u16);
        let name = crate::ui::ellipsize(&c.name, usize::from(lx.saturating_sub(tx + 1)));
        buf.set_string(tx, y, &name, name_style);
        buf.set_string(lx, y, &lv, style(DIM));
        if !c.statuses.is_empty() {
            let st: Vec<&str> = c.statuses.iter().map(|s| s.short()).collect();
            let sx = tx + name.chars().count() as u16 + 1;
            let room = usize::from(lx.saturating_sub(sx + 1));
            buf.set_stringn(sx, y, st.join(" "), room, style(RED));
        }
        // HP, then MP.
        let gauge =
            |buf: &mut Buffer, y: u16, icon: Icon, cur: i32, max: i32, fill: Rgb, text: Rgb| {
                surface.paint_fine(buf, Rect::new(tx, y, 2, 1), &icon.canvas(bg));
                surface.paint_fine(
                    buf,
                    Rect::new(tx + 2, y, 13, 1),
                    &bar(13, cur, max, fill, bg),
                );
                let v = format!("{cur}/{max}");
                let vx = (x0 + w).saturating_sub(1 + v.chars().count() as u16);
                buf.set_string(vx, y, v, style(text));
            };
        let hp = hp_color(c.hp, d.max_hp);
        let hp_text = if hp == GREEN { TEXT } else { hp };
        gauge(buf, y + 1, Icon::Heart, c.hp, d.max_hp, hp, hp_text);
        if rows >= 3 && d.max_mp > 0 {
            gauge(buf, y + 2, Icon::Drop, c.mp, d.max_mp, SKY, SKY);
        }
        y += rows;
    }
    y += 1;

    // The quest.
    if let (Some(goal), Some(lines)) = (&goal, &goal_lines)
        && y < bottom
    {
        // A main quest's title is gold; a side quest's keeps the colour it had.
        let (heading, fg) = if goal.main {
            (tr("Main quest"), GOLD)
        } else {
            (tr("Side quest"), RUNE)
        };
        let icon = quest_icon(goal.main);
        title(buf, y, heading);
        y += u16::from(plan.titles);
        let rows = 1 + lines.len() as u16;
        card(buf, y, rows, CARD);
        if y < bottom {
            surface.paint_fine(buf, Rect::new(x0 + 1, y, 2, 1), &icon.canvas(CARD));
            let quest = crate::ui::ellipsize(&goal.title, usize::from(w) - 5);
            buf.set_string(x0 + 4, y, quest, style(fg));
        }
        for (k, l) in lines.iter().enumerate() {
            let ly = y + 1 + k as u16;
            if ly < bottom {
                buf.set_stringn(x0 + 1, ly, l, usize::from(w) - 2, style(TEXT));
            }
        }
        y += rows + 1;
    }

    // The buttons along the bottom; they press the same action as their key.
    let button_rows = if plan.big_buttons { 6 } else { 1 };
    let by = bottom.saturating_sub(button_rows);
    if by >= y {
        for (k, (act, icon, label)) in buttons().into_iter().enumerate() {
            let key = cap(&app.ctx.keys.label(act));
            let r = if plan.big_buttons {
                let half = w / 2;
                let r = Rect::new(x0 + (k as u16 % 2) * half, by + (k as u16 / 2) * 3, half, 3);
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(style(EDGE))
                    .style(on(TEXT, CARD_HI))
                    .render(r, buf);
                let my = r.y + 1;
                surface.paint_fine(buf, Rect::new(r.x + 1, my, 2, 1), &icon.canvas(CARD_HI));
                buf.set_string(r.x + 4, my, label, style(TEXT));
                let cap_w = key.chars().count() as u16 + 1;
                let kx = r.right() - 1 - cap_w;
                surface.paint_fine(buf, Rect::new(kx, my, cap_w, 1), &key_cap(&key, CARD_HI));
                r
            } else {
                let slot = w / 4;
                let r = Rect::new(x0 + k as u16 * slot, by, slot, 1);
                buf.set_style(r, on(TEXT, CARD_HI));
                surface.paint_fine(buf, Rect::new(r.x, by, 2, 1), &icon.canvas(CARD_HI));
                let cap_w = (key.chars().count() as u16 + 1).min(slot - 3);
                let name: String = key.chars().take(usize::from(cap_w) - 1).collect();
                surface.paint_fine(
                    buf,
                    Rect::new(r.x + 3, by, cap_w, 1),
                    &key_cap(&name, CARD_HI),
                );
                r
            };
            hits.push((r, act));
        }
    }

    // The map above the buttons, as tall as the room left allows; spare rows above it
    // show the latest messages.
    let room = by.saturating_sub(y);
    let t_rows = u16::from(plan.titles);
    let map_rows = room
        .saturating_sub(t_rows + 1)
        .min(MAP_MAX)
        .min(map_rows_for(s, w));
    let map_rows = if map_rows >= MAP_MIN { map_rows } else { 0 };
    let map_top = by.saturating_sub(1 + map_rows);
    if map_rows > 0 {
        title(buf, map_top - t_rows, tr("Map"));
        let rect = Rect::new(x0, map_top, w, map_rows);
        surface.paint_fine(buf, rect, &minimap(app, s, rect));
    }
    let log_end = if map_rows > 0 {
        map_top - t_rows - 1
    } else {
        by.saturating_sub(1)
    };
    let log_rows = log_end.saturating_sub(y);
    if log_rows > 0 {
        // The newest messages that fit, each wrapped, oldest first.
        let mut lines: Vec<String> = Vec::new();
        for m in s.log.iter().rev() {
            if lines.len() >= usize::from(log_rows) {
                break;
            }
            let mut l = wrap(m, usize::from(w));
            l.append(&mut lines);
            lines = l;
        }
        let skip = lines.len().saturating_sub(usize::from(log_rows));
        for (k, l) in lines[skip..].iter().enumerate() {
            buf.set_stringn(x0, y + k as u16, l, usize::from(w), style(DIM));
        }
    }

    // A small mark on the bottom edge when the optional model is in use (bright) or wanted
    // but away (dim).
    let ai = match app.ai.orch.mode() {
        crate::ai::Mode::Offline => None,
        crate::ai::Mode::Ready { .. } => Some(t.good()),
        _ => Some(t.dim()),
    };
    if let Some(st) = ai {
        buf.set_string(
            area.right().saturating_sub(5),
            area.bottom() - 1,
            format!(" {} ", tr("AI")),
            st,
        );
    }
}

/// Rows the whole map needs at the tile size it gets across `cols` cells, frame included.
fn map_rows_for(s: &Session, cols: u16) -> u16 {
    let f = &s.field;
    let iw = i32::from(cols) * CW as i32 - 6;
    let tile = (iw / f.width.max(1)).clamp(TILE_MIN, TILE_MAX);
    ((f.height * tile + 6 + CH as i32 - 1) / CH as i32) as u16
}

/// The area around the party in a rounded frame, filling the cells of `rect`: each tile a
/// small square of its ground colour, people in yellow, chests in gold and the hero a
/// blinking white square. Tiles are as large as lets the whole map fit, from `TILE_MIN` to
/// `TILE_MAX` pixels, and the frame closes around them; a larger map is centred on the hero.
fn minimap(app: &App, s: &Session, rect: Rect) -> Canvas {
    let content = &app.ctx.content;
    let f = &s.field;
    let g = &s.g;
    let (w, h) = (
        i32::from(rect.width) * CW as i32,
        i32::from(rect.height) * CH as i32,
    );
    let mut c = Canvas::new(w as usize, h as usize, PANEL);
    let (iw, ih) = (w - 6, h - 6);
    let tile = (iw / f.width.max(1))
        .min(ih / f.height.max(1))
        .clamp(TILE_MIN, TILE_MAX);
    // The tiles shown: the whole map, or as much of it as fits.
    let (vw, vh) = ((iw / tile).min(f.width), (ih / tile).min(f.height));
    let start = |pos: i32, size: i32, view: i32| (pos - view / 2).clamp(0, (size - view).max(0));
    let (ox, oy) = (start(g.x, f.width, vw), start(g.y, f.height, vh));
    // A frame three pixels thick with round corners, centred.
    let (fw, fh) = (vw * tile + 6, vh * tile + 6);
    let (fx, fy) = ((w - fw) / 2, (h - fh) / 2);
    c.fill_rect(fx, fy, fw, fh, LINE);
    for (x, y) in [
        (fx, fy),
        (fx + fw - 1, fy),
        (fx, fy + fh - 1),
        (fx + fw - 1, fy + fh - 1),
    ] {
        c.set(x, y, PANEL);
    }
    c.fill_rect(fx + 3, fy + 3, fw - 6, fh - 6, INK);
    let (px, py) = (fx + 3, fy + 3);
    let look = app.ctx.art.look(f.biome.as_deref(), sky(s));
    let scene = &look.scene;
    // Zones harder than the party are tinted, so danger shows before the party walks in.
    let party = party_level(g);
    let dangers: Vec<(&str, Option<Danger>)> = f
        .zones(content)
        .iter()
        .map(|z| {
            let d = zone_danger(z, content, party).map(|(_, d)| d);
            (z.id.as_str(), d)
        })
        .collect();
    let danger_at = |x: i32, y: i32| {
        let z = f.zone(content, x, y)?;
        dangers
            .iter()
            .find(|(id, _)| *id == z.id)
            .and_then(|(_, d)| *d)
    };
    for ty in 0..vh {
        for tx in 0..vw {
            let (mx, my) = (ox + tx, oy + ty);
            let Some(idx) = f.tile(mx, my) else {
                continue;
            };
            let mut col = scene.named(&content.tile(idx).color);
            match danger_at(mx, my) {
                Some(Danger::Risky) => col = col.lerp(AMBER, 0.3),
                Some(Danger::Deadly) => col = col.lerp(RED, 0.45),
                _ => {}
            }
            if f.chest_at(mx, my)
                .is_some_and(|ch| !ch.hidden && ch.breaks.is_none() && !g.chests.contains(&ch.id))
            {
                col = GOLD;
            }
            if f.npc_at(mx, my).is_some() {
                col = LEMON;
            }
            c.fill_rect(px + tx * tile, py + ty * tile, tile, tile, col);
        }
    }
    let (hx, hy) = (px + (g.x - ox) * tile, py + (g.y - oy) * tile);
    if (app.frame / 15).is_multiple_of(2) {
        c.fill_rect(hx - 1, hy - 1, tile + 2, tile + 2, LINE);
        c.fill_rect(hx, hy, tile, tile, Rgb(255, 255, 255));
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_gives_up_extras_before_the_party() {
        // The approved layout at 45 rows (43 inside the frame), four members, two lines of goal.
        let full = Plan::fit(43, 4, Some(2));
        assert!(full.big_buttons && full.titles && full.member == 3);
        assert!(
            43 - full.rows(4, Some(2)) >= MAP_MIN + 2,
            "room for the map"
        );
        // Shorter panels drop the big buttons, then the titles, then the MP rows.
        let short = Plan::fit(26, 4, Some(2));
        assert!(!short.big_buttons && short.titles);
        assert_eq!(Plan::fit(24, 4, Some(2)).member, 3);
        assert_eq!(Plan::fit(20, 4, Some(2)).member, 2);
    }

    #[test]
    fn danger_follows_the_gap_between_zone_and_party() {
        assert_eq!(Danger::of(3, 5), Danger::Easy);
        assert_eq!(Danger::of(5, 5), Danger::Easy);
        assert_eq!(Danger::of(6, 5), Danger::Risky);
        assert_eq!(Danger::of(7, 5), Danger::Risky);
        assert_eq!(Danger::of(8, 5), Danger::Deadly);
        // Each says it in words too, not only in colour.
        let words: std::collections::BTreeSet<&str> = [Danger::Easy, Danger::Risky, Danger::Deadly]
            .map(Danger::word)
            .into();
        assert_eq!(words.len(), 3);
    }
}
