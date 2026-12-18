//! Drawing the exploration screen: the map as pixel art (or as text on simple terminals), the
//! party and NPCs, day and night light, and the sidebar.

use super::mapdraw::Item;
use super::{App, STEP_FRAMES, Session};
use crate::content::MapKind;
use crate::game::{DayPhase, Dir};
use crate::render::Light;
use crate::render::term::paint;
use crate::render::{Art, Canvas, DrawOpts, Rgb};
use crate::ui::{self, INK, NIGHT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};

pub const TILE: i32 = 16;

/// Palette-key recolour pairs as palette indices for the canvas.
pub fn recolor_map(art: &Art, pairs: &[(char, char)]) -> Vec<(u8, u8)> {
    pairs
        .iter()
        .filter_map(|(a, b)| Some((art.palette.index(*a)?, art.palette.index(*b)?)))
        .collect()
}

pub fn dir_frame(dir: Dir, step: bool) -> String {
    format!("{}_{}", dir.name(), if step { 1 } else { 0 })
}

/// Whether the map is drawn with 16 px tiles (else 8 px). The browser always shows them.
pub fn large_tiles(app: &App, area: Rect) -> bool {
    if app.surface.images() {
        return true;
    }
    match app.ctx.settings.zoom.as_str() {
        "large" => true,
        "compact" => false,
        _ => area.width >= 13 * 16 && area.height * 2 >= 9 * 16,
    }
}

/// The map and, on wide screens, the sidebar to its right; narrow screens have a status line
/// under the map instead. Windows opened over the map stay inside the map, so the sidebar
/// keeps showing whole.
pub fn layout(area: Rect) -> (Rect, Option<Rect>) {
    if area.width >= 100 && area.height >= 20 {
        let sw = 32;
        (
            Rect::new(area.x, area.y, area.width - sw, area.height),
            Some(Rect::new(area.right() - sw, area.y, sw, area.height)),
        )
    } else {
        (
            Rect::new(area.x, area.y, area.width, area.height.saturating_sub(2)),
            None,
        )
    }
}

pub fn draw_explore(app: &App, buf: &mut Buffer, area: Rect) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let t = &app.ctx.theme;
    let (map_area, side) = layout(area);
    if app.ctx.caps.pixels() {
        let canvas = map_canvas(app, s, map_area);
        app.surface
            .paint(buf, map_area, &canvas, app.ctx.caps.color);
    } else {
        draw_ascii(app, s, buf, map_area);
    }
    match side {
        Some(r) => sidebar(app, s, buf, r),
        None => {
            let line = Rect::new(area.x, area.bottom().saturating_sub(2), area.width, 2);
            let g = &s.g;
            let hero = g.hero();
            let d = hero.derive(&app.ctx.content);
            let text = vec![
                Line::from(vec![
                    Span::styled(format!(" {} ", s.field.name), t.title()),
                    Span::styled(format!(" {} ", g.time.clock()), t.dim()),
                    Span::styled(format!(" {}g ", g.gold), t.gold()),
                    Span::styled(
                        format!(" HP {}/{} ", hero.hp, d.max_hp),
                        t.hp_style(hero.hp, d.max_hp),
                    ),
                ]),
                Line::styled(s.log.back().cloned().unwrap_or_default(), t.dim()),
            ];
            Paragraph::new(text).style(t.base()).render(line, buf);
        }
    }
}

/// Pixel position offset of something stepping (moved this many frames ago).
fn step_offset(dir: Dir, left: u32, total: u32) -> (i32, i32) {
    let (dx, dy) = dir.delta();
    let k = (left as i32 * TILE) / total.max(1) as i32;
    (-dx * k, -dy * k)
}

/// Render the visible part of the map into a canvas of `app.surface.size(area)` pixels.
pub fn map_canvas(app: &App, s: &Session, area: Rect) -> Canvas {
    let art = &app.ctx.art;
    let content = &app.ctx.content;
    let large = large_tiles(app, area);
    // Work at 16 px per tile and halve at the end for the compact zoom.
    let scale = if large { 1 } else { 2 };
    let (w, h) = app.surface.size(area);
    let cw = w * scale;
    let ch = h * scale;
    let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);
    let f = &s.field;
    let g = &s.g;
    // The compact zoom halves the canvas in 2x2 blocks. Keeping the camera and everything
    // that moves on even pixels makes every block cover the same art pixels from frame to
    // frame; otherwise outlines and sprites change shape as the camera scrolls.
    let snap = |v: i32| if large { v } else { v - v.rem_euclid(2) };

    // Player pixel position, including a step in progress.
    let (mut px, mut py) = (g.x * TILE, g.y * TILE);
    let walking = s.walk.as_ref();
    if let Some(w) = walking {
        let left = STEP_FRAMES.saturating_sub(w.frame);
        let (ox, oy) = step_offset(g.facing, left, STEP_FRAMES);
        px += ox;
        py += oy;
    }
    let (px, py) = (snap(px), snap(py));
    let map_w = f.width * TILE;
    let map_h = f.height * TILE;
    let cam_x = snap(if map_w <= cw {
        -(cw - map_w) / 2
    } else {
        (px + TILE / 2 - cw / 2).clamp(0, map_w - cw)
    });
    let cam_y = snap(if map_h <= ch {
        -(ch - map_h) / 2
    } else {
        (py + TILE / 2 - ch / 2).clamp(0, map_h - ch)
    });

    let x0 = cam_x.div_euclid(TILE);
    let y0 = cam_y.div_euclid(TILE);
    let x1 = (cam_x + cw).div_euclid(TILE);
    let y1 = (cam_y + ch).div_euclid(TILE);
    let win = (x0, y0, x1, y1);
    let mut painter = super::mapdraw::Painter::new(art, content, f, app.frame);
    painter.prepare(x0, y0, x1, y1);
    painter.paint_ground(&mut c, cam_x, cam_y);
    painter.paint_decals(&mut c, cam_x, cam_y, win);
    painter.paint_floor(&mut c, cam_x, cam_y, win);
    painter.paint_structures(&mut c, cam_x, cam_y, win);

    // Objects, roofs, chests and people, sorted by their feet so nearer ones overlap.
    let mut items = painter.objects(win);
    items.extend(painter.roofs(win));
    for chest in &f.chests {
        let opened = g.chests.contains(&chest.id);
        if chest.hidden && !opened {
            continue;
        }
        let name = if opened { "chest_open" } else { "chest_closed" };
        if let Some(sp) = art.sprite(name) {
            let feet = chest.at.1 * TILE + TILE;
            items.push(Item {
                feet,
                x: chest.at.0 * TILE + TILE / 2 - sp.width as i32 / 2,
                y: feet - sp.height as i32,
                sprite: name.into(),
                frame: "base".into(),
                recolor: Vec::new(),
                shadow: Some((chest.at.0 * TILE + TILE / 2, feet - 2, 6)),
            });
        }
    }
    let person = |sprite: &str, recolor: Vec<(u8, u8)>, x: i32, y: i32, frame: String| Item {
        feet: y + TILE,
        x,
        y,
        sprite: sprite.to_string(),
        frame,
        recolor,
        shadow: Some((x + TILE / 2, y + TILE - 1, 5)),
    };
    for n in &f.npcs {
        let Some(def) = content.npcs.get(&n.npc) else {
            continue;
        };
        let (ox, oy) = step_offset(n.facing, n.step_anim, 6);
        let stepping = n.step_anim > 0 && n.step_anim < 4;
        let idle_bob = n.wander == 0 && (app.frame / 24 + n.home.0 as u64).is_multiple_of(4);
        items.push(person(
            &def.sprite,
            recolor_map(art, &def.recolor),
            snap(n.x * TILE + ox),
            snap(n.y * TILE + oy),
            dir_frame(n.facing, stepping || idle_bob),
        ));
    }
    let hero = g.hero();
    let alt = walking.is_some() && g.steps % 2 == 1;
    // Roofs and treetops in front of the hero hide it, as they would anything else.
    items.push(person(
        &hero.sprite,
        recolor_map(art, &hero.recolor),
        px,
        py,
        dir_frame(g.facing, alt),
    ));
    super::mapdraw::paint_items(&mut c, art, &mut items, cam_x, cam_y);

    // Light: dark maps get a lantern circle around the party, lit by torches too; outdoors
    // follows the clock, and after dark lamps and windows glow.
    let (lx, ly) = (px - cam_x + TILE / 2, py - cam_y + TILE / 2);
    let warm = Some(ui::LEMON);
    let mut lights: Vec<Light> = Vec::new();
    for ty in (y0 - 2)..=(y1 + 2) {
        for tx in (x0 - 2)..=(x1 + 2) {
            if let Some(r) = f.tile(tx, ty).and_then(|i| content.tile(i).glow) {
                lights.push(Light {
                    x: tx * TILE + TILE / 2 - cam_x,
                    y: ty * TILE + TILE / 2 - cam_y,
                    radius: f32::from(r),
                    warm,
                });
            }
        }
    }
    let lantern = |r: f32| Light {
        x: lx,
        y: ly,
        radius: r,
        warm: None,
    };
    if f.dark {
        lights.push(lantern(44.0));
        c.lit(INK, 0.9, &lights);
    } else if matches!(f.kind, MapKind::Overworld | MapKind::Town) {
        let dark = g.time.darkness();
        if dark > 0.0 {
            c.lit(NIGHT, dark * 0.8, &lights);
            if g.time.phase() == DayPhase::Night {
                lights.push(lantern(56.0));
                c.lit(INK, 0.5, &lights);
            }
        }
    } else if f.kind == MapKind::Dungeon {
        lights.push(lantern(64.0));
        c.lit(INK, 0.6, &lights);
    }
    // Indoors there is nothing past the walls: the room sits in black.
    if f.kind == MapKind::Interior {
        let black = crate::render::Rgb(0, 0, 0);
        for y in 0..c.height as i32 {
            for x in 0..c.width as i32 {
                let (wx, wy) = (x + cam_x, y + cam_y);
                if wx < 0 || wy < 0 || wx >= map_w || wy >= map_h {
                    c.set(x, y, black);
                }
            }
        }
    }
    if large { c } else { c.half() }
}

fn draw_ascii(app: &App, s: &Session, buf: &mut Buffer, area: Rect) {
    let content = &app.ctx.content;
    let t = &app.ctx.theme;
    let f = &s.field;
    let g = &s.g;
    // Two columns per tile keeps the map roughly square.
    let cols = (area.width / 2) as i32;
    let rows = area.height as i32;
    let cam_x = (g.x - cols / 2).clamp(0, (f.width - cols).max(0));
    let cam_y = (g.y - rows / 2).clamp(0, (f.height - rows).max(0));
    for ry in 0..rows {
        for rx in 0..cols {
            let (tx, ty) = (cam_x + rx, cam_y + ry);
            let Some(idx) = f.tile(tx, ty) else {
                continue;
            };
            let def = content.tile(idx);
            let mut glyph = def.glyph.to_string();
            let mut color = app.ctx.art.color(&def.color);
            if let Some(ch) = f.chest_at(tx, ty)
                && (!ch.hidden || g.chests.contains(&ch.id))
            {
                glyph = "=".into();
                color = ui::LEMON;
            }
            if let Some(n) = f.npc_at(tx, ty) {
                let name = content
                    .npcs
                    .get(&f.npcs[n].npc)
                    .map(|d| d.name.chars().next().unwrap_or('N'))
                    .unwrap_or('N');
                glyph = name.to_string();
                color = ui::LEMON;
            }
            if (tx, ty) == (g.x, g.y) {
                glyph = "@".into();
                color = Rgb(255, 255, 255);
            }
            let style = if t.mode == crate::render::term::ColorMode::Mono {
                Style::default()
            } else {
                Style::default().fg(t.color(color))
            };
            let x = area.x + (rx * 2) as u16;
            let y = area.y + ry as u16;
            buf.set_string(x, y, &glyph, style);
        }
    }
}

/// Rows of the sidebar's minimap: only with pixels and when the panel has room to spare
/// after the party, the goal and a few messages.
fn minimap_rows(app: &App, s: &Session, inner: Rect, used: u16) -> u16 {
    if !app.ctx.caps.pixels() {
        return 0;
    }
    let free = inner.height.saturating_sub(used + 1 + 6);
    // Two tiles per row; no taller than the map or a third of the panel.
    let want = (s.field.height as u16)
        .div_ceil(2)
        .min(inner.height / 3)
        .min(14);
    if free >= want && want >= 4 { want } else { 0 }
}

/// One pixel per tile around the party: the ground's colour, people in yellow, chests in
/// gold and the hero blinking white.
fn minimap(app: &App, s: &Session, buf: &mut Buffer, rect: Rect) {
    let content = &app.ctx.content;
    let f = &s.field;
    let g = &s.g;
    let (w, h) = (rect.width as i32, rect.height as i32 * 2);
    let mut c = Canvas::new(w as usize, h as usize, INK);
    // Centre on the hero, or the whole map when it fits.
    let start = |pos: i32, size: i32, view: i32| {
        if size <= view {
            -(view - size) / 2
        } else {
            (pos - view / 2).clamp(0, size - view)
        }
    };
    let (ox, oy) = (start(g.x, f.width, w), start(g.y, f.height, h));
    for y in 0..h {
        for x in 0..w {
            let (tx, ty) = (ox + x, oy + y);
            let Some(idx) = f.tile(tx, ty) else {
                continue;
            };
            let mut col = app.ctx.art.color(&content.tile(idx).color);
            if f.chest_at(tx, ty)
                .is_some_and(|ch| !ch.hidden && !g.chests.contains(&ch.id))
            {
                col = ui::GOLD;
            }
            if f.npc_at(tx, ty).is_some() {
                col = ui::LEMON;
            }
            c.set(x, y, col);
        }
    }
    if (app.frame / 15).is_multiple_of(2) {
        c.set(g.x - ox, g.y - oy, Rgb(255, 255, 255));
    }
    paint(buf, rect, &c, app.ctx.caps.color);
}

fn sidebar(app: &App, s: &Session, buf: &mut Buffer, area: Rect) {
    let t = &app.ctx.theme;
    let content = &app.ctx.content;
    let g = &s.g;
    let inner = t.frame(buf, area, &s.field.name);
    let mut lines: Vec<Line> = vec![
        Line::from(vec![
            Span::styled(g.time.clock(), t.text()),
            Span::styled(format!("  {}", g.time.phase().label()), t.dim()),
        ]),
        Line::styled(g.time.long(), t.dim()),
        Line::from(vec![
            Span::styled("Gold ", t.dim()),
            Span::styled(g.gold.to_string(), t.gold()),
        ]),
        Line::from(""),
    ];
    for c in g.active_members() {
        let d = c.derive(content);
        lines.push(Line::from(vec![
            Span::styled(format!("{:<10}", c.name), t.title()),
            Span::styled(format!("Lv{:>2}", c.level), t.dim()),
        ]));
        lines.push(Line::from(vec![
            Span::styled("HP ", t.dim()),
            t.gauge(c.hp, d.max_hp, 8, t.hp_style(c.hp, d.max_hp)),
            Span::styled(format!(" {:>3}/{:<3}", c.hp, d.max_hp), t.text()),
        ]));
        if d.max_mp > 0 {
            lines.push(Line::from(vec![
                Span::styled("MP ", t.dim()),
                t.gauge(c.mp, d.max_mp, 8, t.mp()),
                Span::styled(format!(" {:>3}/{:<3}", c.mp, d.max_mp), t.text()),
            ]));
        }
        if !c.statuses.is_empty() {
            let st: Vec<&str> = c.statuses.iter().map(|s| s.short()).collect();
            lines.push(Line::styled(st.join(" "), t.bad()));
        }
    }
    lines.push(Line::from(""));
    if let Some((q, obj)) = current_goal(app, s) {
        lines.push(Line::styled(q, t.accent()));
        lines.push(Line::styled(obj, t.text()));
        lines.push(Line::from(""));
    }
    // A map of the area around the party fills a tall panel, above the help line.
    let used = lines.len() as u16;
    let map_rows = minimap_rows(app, s, inner, used);
    if map_rows > 0 {
        let rect = Rect::new(
            inner.x,
            inner.bottom().saturating_sub(map_rows + 2),
            inner.width,
            map_rows,
        );
        minimap(app, s, buf, rect);
    }
    let room = inner
        .height
        .saturating_sub(used + 1 + map_rows + u16::from(map_rows > 0)) as usize;
    if room > 0 {
        let recent: Vec<&String> = s.log.iter().rev().take(room).collect();
        for m in recent.into_iter().rev() {
            lines.push(Line::styled(m.clone(), t.dim()));
        }
    }
    Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .render(inner, buf);
    let help = format!(
        "{} menu  {} help",
        app.ctx.keys.label(crate::input::Act::Menu),
        app.ctx.keys.label(crate::input::Act::Help)
    );
    buf.set_stringn(
        inner.x,
        inner.bottom().saturating_sub(1),
        help,
        inner.width as usize,
        t.dim(),
    );
    // A small mark when the optional model is in use (bright) or wanted but away (dim).
    let ai = match app.ai.orch.mode() {
        crate::ai::Mode::Offline => None,
        crate::ai::Mode::Ready { .. } => Some(t.good()),
        _ => Some(t.dim()),
    };
    if let Some(style) = ai
        && inner.width > 24
    {
        buf.set_string(
            inner.right() - 2,
            inner.bottom().saturating_sub(1),
            "AI",
            style,
        );
    }
}

/// The first unfinished objective of the most recent active quest.
pub fn current_goal(app: &App, s: &Session) -> Option<(String, String)> {
    let content = &app.ctx.content;
    let g = &s.g;
    let (id, _) = g
        .quests
        .iter()
        .filter(|(_, q)| q.phase == Some(crate::content::script::QuestPhase::Active))
        .max_by_key(|(_, q)| q.started)?;
    let def = content.quests.get(id)?;
    let obj = def
        .objectives
        .iter()
        .find(|o| !o.optional && !g.objective_done(id, &o.id, content))
        .map(|o| {
            let have = g.quests[id].progress.get(&o.id).copied().unwrap_or(0);
            if o.count > 1 {
                format!("{} ({have}/{})", o.text, o.count)
            } else {
                o.text.clone()
            }
        })
        .unwrap_or_else(|| format!("Report back to {}.", giver_name(app, &def.giver)));
    Some((def.title.clone(), obj))
}

fn giver_name(app: &App, giver: &str) -> String {
    app.ctx
        .content
        .npcs
        .get(giver)
        .map(|n| n.name.clone())
        .unwrap_or_else(|| giver.to_string())
}

/// A sprite frame on its own canvas (menus, bestiary, creation preview).
pub fn sprite_canvas(
    app: &App,
    sprite: &str,
    frame: &str,
    recolor: &[(char, char)],
    bg: Rgb,
) -> Option<Canvas> {
    let art = &app.ctx.art;
    let sp = art.sprite(sprite)?;
    let mut c = Canvas::new(sp.width, sp.height, bg);
    let map = recolor_map(art, recolor);
    c.draw(
        &art.palette,
        sp,
        frame,
        0,
        0,
        DrawOpts {
            recolor: Some(&map),
            ..Default::default()
        },
    );
    Some(c)
}
