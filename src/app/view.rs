//! Drawing the exploration screen: the map as pixel art, the party and NPCs, day and night
//! light, and the sidebar.

use super::mapdraw::Item;
use super::{App, STEP_FRAMES, Session};
use crate::content::MapKind;
use crate::game::{DayPhase, Dir};
use crate::render::Light;
use crate::render::{Art, Canvas, Daylight, DrawOpts, Rgb, Sprite};
use crate::ui::{self, INK};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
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

/// How a person is moving, for picking a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Standing. `bob` shows the step frame for a moment (people with only two frames per
    /// direction); `beat` counts the idle animation's beats.
    Still { bob: bool, beat: u64 },
    /// Walking. `step` is the two-frame pose (the step frame on every other tile); `quarter`
    /// is the place in a two-tile cycle, 0 to 3, for people with four frames per direction.
    Walk { step: bool, quarter: u32 },
}

/// The frame a person shows. Every person has `<dir>_0` and `<dir>_1`; `<dir>_2` and `<dir>_3`
/// (a four-frame walk, `_3` falling back to `_1`) and `<dir>_idle_0` and `<dir>_idle_1` (an
/// idle animation) are optional, and without them the person moves as before.
pub fn person_frame(sp: Option<&Sprite>, dir: Dir, motion: Motion) -> String {
    let d = dir.name();
    let has = |f: &str| sp.is_some_and(|s| s.frame(f).is_some());
    match motion {
        Motion::Walk { quarter, .. } if has(&format!("{d}_2")) => {
            let q = quarter % 4;
            let want = format!("{d}_{q}");
            if has(&want) {
                want
            } else {
                format!("{d}_{}", q % 2)
            }
        }
        Motion::Walk { step, .. } => dir_frame(dir, step),
        Motion::Still { beat, .. } if has(&format!("{d}_idle_0")) => {
            let second = format!("{d}_idle_1");
            if beat % 2 == 1 && has(&second) {
                second
            } else {
                format!("{d}_idle_0")
            }
        }
        Motion::Still { bob, .. } => dir_frame(dir, bob),
    }
}

/// A person whose tile has its top left at world pixel (`x`, `y`), step offset included. The
/// sprite stands centred on the tile with its feet on the tile's bottom edge, whatever its
/// size: a taller one reaches up into the tile above and a wider one spills over both sides,
/// without taking more room on the map. It is sorted by its feet like everything else.
pub fn person_item(
    art: &Art,
    sprite: &str,
    recolor: Vec<(u8, u8)>,
    (x, y): (i32, i32),
    frame: String,
) -> Item {
    let (w, h) = art
        .sprite(sprite)
        .map_or((TILE, TILE), |s| (s.width as i32, s.height as i32));
    let feet = y + TILE;
    Item {
        feet,
        x: x + TILE / 2 - w / 2,
        y: feet - h,
        sprite: sprite.to_string(),
        frame,
        recolor,
        shadow: Some((x + TILE / 2, feet - 1, (w * 5 / 16).max(3))),
        scenery: false,
        lit: false,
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
    let canvas = map_canvas(app, s, map_area);
    app.surface.paint(buf, map_area, &canvas);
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

/// The time of day as the map shows it. Outdoors the scenery takes its twilight colours at
/// dusk and dawn and its night colours at night, with no veil over it. Indoors, underground
/// and on dark maps it is always day: those have their own light.
pub fn daylight(s: &Session) -> Daylight {
    let f = &s.field;
    if !matches!(f.kind, MapKind::Overworld | MapKind::Town) || f.dark {
        return Daylight::Day;
    }
    match s.g.time.phase() {
        DayPhase::Day => Daylight::Day,
        DayPhase::Dawn | DayPhase::Dusk => Daylight::Twilight,
        DayPhase::Night => Daylight::Night,
    }
}

/// Render the visible part of the map into a canvas of `app.surface.size(area)` pixels.
pub fn map_canvas(app: &App, s: &Session, area: Rect) -> Canvas {
    let art = &app.ctx.art;
    let content = &app.ctx.content;
    let (cw, ch) = app.surface.size(area);
    let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);
    let f = &s.field;
    let g = &s.g;

    // Player pixel position, including a step in progress.
    let (mut px, mut py) = (g.x * TILE, g.y * TILE);
    let walking = s.walk.as_ref();
    if let Some(w) = walking {
        let left = STEP_FRAMES.saturating_sub(w.frame);
        let (ox, oy) = step_offset(g.facing, left, STEP_FRAMES);
        px += ox;
        py += oy;
    }
    let map_w = f.width * TILE;
    let map_h = f.height * TILE;
    let cam_x = if map_w <= cw {
        -(cw - map_w) / 2
    } else {
        (px + TILE / 2 - cw / 2).clamp(0, map_w - cw)
    };
    let cam_y = if map_h <= ch {
        -(ch - map_h) / 2
    } else {
        (py + TILE / 2 - ch / 2).clamp(0, map_h - ch)
    };

    let x0 = cam_x.div_euclid(TILE);
    let y0 = cam_y.div_euclid(TILE);
    let x1 = (cam_x + cw).div_euclid(TILE);
    let y1 = (cam_y + ch).div_euclid(TILE);
    let win = (x0, y0, x1, y1);
    let light = daylight(s);
    let night = light == Daylight::Night;
    let view = super::night::View {
        cam_x,
        cam_y,
        win,
        frame: app.frame,
    };
    let mut painter = super::mapdraw::Painter::new_at(art, content, f, app.frame, light)
        .at_night(g.time.darkness() > 0.0);
    painter.prepare(x0, y0, x1, y1);
    painter.paint_ground(&mut c, cam_x, cam_y);
    painter.paint_decals(&mut c, cam_x, cam_y, win);
    painter.paint_floor(&mut c, cam_x, cam_y, win);
    if night {
        super::night::moonlight(&mut c, cam_x, cam_y);
        super::night::sparkles(&mut c, f, content, view);
    }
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
                scenery: false,
                lit: false,
            });
        }
    }
    for n in &f.npcs {
        let Some(def) = content.npcs.get(&n.npc) else {
            continue;
        };
        let (ox, oy) = step_offset(n.facing, n.step_anim, 6);
        let beat = app.frame / 24 + n.home.0 as u64;
        let motion = if n.step_anim > 0 {
            // The tile's parity changes with every step, so it tells the two steps of a cycle
            // apart; the second half of a step is the step frame.
            let second_half = n.step_anim < 4;
            Motion::Walk {
                step: second_half,
                quarter: 2 * (n.x + n.y).rem_euclid(2) as u32 + u32::from(second_half),
            }
        } else {
            Motion::Still {
                bob: n.wander == 0 && beat.is_multiple_of(4),
                beat,
            }
        };
        items.push(person_item(
            art,
            &def.sprite,
            recolor_map(art, &def.recolor),
            (n.x * TILE + ox, n.y * TILE + oy),
            person_frame(art.sprite(&def.sprite), n.facing, motion),
        ));
    }
    let hero = g.hero();
    let motion = match walking {
        Some(w) => Motion::Walk {
            step: g.steps % 2 == 1,
            quarter: 2 * (g.steps % 2) as u32 + u32::from(w.frame * 2 >= STEP_FRAMES),
        },
        None => Motion::Still {
            bob: false,
            beat: app.frame / 24,
        },
    };
    // Roofs and treetops in front of the hero hide it, as they would anything else.
    items.push(person_item(
        art,
        &hero.sprite,
        recolor_map(art, &hero.recolor),
        (px, py),
        person_frame(art.sprite(&hero.sprite), g.facing, motion),
    ));
    let pals = painter.palettes(art.people_palette(light));
    super::mapdraw::paint_items(&mut c, art, pals, &mut items, cam_x, cam_y);
    if night {
        super::night::fireflies(&mut c, f, content, view);
    }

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
    } else if light != Daylight::Day {
        // Outdoors after dark only fixed sources give light: no lantern follows the party.
        let strength = if night { 0.6 } else { 0.35 };
        c.glow(&lights, art.color("lemon"), art.color("flame"), strength);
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
    c
}

/// Rows of the sidebar's minimap: only when the panel has room to spare after the party,
/// the goal and a few messages.
fn minimap_rows(s: &Session, inner: Rect, used: u16) -> u16 {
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
    let (scene, _) = app.ctx.art.scene_palettes(f.biome.as_deref(), daylight(s));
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
            let mut col = scene.named(&content.tile(idx).color);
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
    app.surface.paint_small(buf, rect, &c);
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
    let map_rows = minimap_rows(s, inner, used);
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

/// A face for dialogue: the top of the front-facing frame, as tall as the sprite is wide (the
/// whole of a 16 x 16 sprite, head and shoulders of a taller one), on `bg`. A missing sprite
/// gives an empty 16 x 16 square.
pub fn portrait_canvas(art: &Art, sprite: &str, recolor: &[(char, char)], bg: Rgb) -> Canvas {
    let Some(sp) = art.sprite(sprite) else {
        return Canvas::new(16, 16, bg);
    };
    let mut c = Canvas::new(sp.width, sp.width.min(sp.height), bg);
    let map = recolor_map(art, recolor);
    c.draw(
        &art.palette,
        sp,
        "down_0",
        0,
        0,
        DrawOpts {
            recolor: Some(&map),
            ..Default::default()
        },
    );
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Palette, SpriteBook};

    /// A sprite of `w` x `h` with the given frames, all filled with ink.
    fn sprite_text(name: &str, w: usize, h: usize, frames: &[&str]) -> String {
        let mut t = format!("sprite {name}\nsize {w} {h}\n");
        for f in frames {
            t.push_str(&format!("frame {f}\n"));
            for _ in 0..h {
                t.push_str(&"K".repeat(w));
                t.push('\n');
            }
        }
        t
    }

    fn art(sprites: &[String]) -> Art {
        let palette = Palette::parse("[[color]]\nkey='K'\nname='ink'\nhex='#000000'").unwrap();
        let mut book = SpriteBook::default();
        for (i, s) in sprites.iter().enumerate() {
            book.add_file(&format!("t{i}"), s, &palette).unwrap();
        }
        Art {
            people_after_dark: (palette.clone(), palette.clone()),
            palette,
            biomes: Default::default(),
            nights: Default::default(),
            after_dark: Default::default(),
            sprites: book,
            title: None,
        }
    }

    #[test]
    fn people_stand_on_their_tile_whatever_their_size() {
        let a = art(&[
            sprite_text("small", 16, 16, &["down_0"]),
            sprite_text("tall", 24, 26, &["down_0"]),
            sprite_text("big", 32, 48, &["down_0"]),
        ]);
        // The tile at (2, 3): top left (32, 48), bottom edge at 64, centre x 40.
        let at = (32, 48);
        let small = person_item(&a, "small", Vec::new(), at, "down_0".into());
        assert_eq!((small.x, small.y, small.feet), (32, 48, 64), "as before");
        assert_eq!(small.shadow, Some((40, 63, 5)));
        let tall = person_item(&a, "tall", Vec::new(), at, "down_0".into());
        assert_eq!((tall.x, tall.y, tall.feet), (28, 38, 64));
        let big = person_item(&a, "big", Vec::new(), at, "down_0".into());
        assert_eq!((big.x, big.y, big.feet), (24, 16, 64));
        assert_eq!(big.shadow, Some((40, 63, 10)));
        // Sorted by the feet: a tall person one row down is drawn over a short one above.
        let below = person_item(&a, "big", Vec::new(), (32, 64), "down_0".into());
        assert!(below.feet > small.feet);
    }

    #[test]
    fn optional_frames_fall_back_to_the_two_frame_walk() {
        let a = art(&[
            sprite_text("two", 16, 16, &["down_0", "down_1"]),
            sprite_text("four", 16, 16, &["down_0", "down_1", "down_2", "down_3"]),
            sprite_text("three", 16, 16, &["down_0", "down_1", "down_2"]),
            sprite_text(
                "idle",
                16,
                16,
                &["down_0", "down_1", "down_idle_0", "down_idle_1"],
            ),
        ]);
        let walk = |step, quarter| Motion::Walk { step, quarter };
        let still = |bob, beat| Motion::Still { bob, beat };
        let f = |name: &str, m| person_frame(a.sprite(name), Dir::Down, m);
        // Two frames: exactly as before, whatever the quarter.
        assert_eq!(f("two", walk(false, 3)), "down_0");
        assert_eq!(f("two", walk(true, 0)), "down_1");
        assert_eq!(f("two", still(true, 1)), "down_1");
        assert_eq!(f("two", still(false, 1)), "down_0");
        // Four frames: one per quarter of the cycle.
        for q in 0..4 {
            assert_eq!(f("four", walk(q % 2 == 1, q)), format!("down_{q}"));
        }
        // A missing third step frame falls back to the first.
        assert_eq!(f("three", walk(true, 3)), "down_1");
        // Idle frames take over from the bob.
        assert_eq!(f("idle", still(true, 0)), "down_idle_0");
        assert_eq!(f("idle", still(false, 1)), "down_idle_1");
        // An unknown sprite still names a frame.
        assert_eq!(f("missing", walk(true, 2)), "down_1");
    }

    #[test]
    fn portraits_are_the_top_of_the_front_frame() {
        let bg = Rgb(9, 9, 9);
        let a = art(&[
            sprite_text("small", 16, 16, &["down_0"]),
            sprite_text("tall", 24, 26, &["down_0"]),
            sprite_text("big", 32, 48, &["down_0"]),
        ]);
        let size = |n| {
            let c = portrait_canvas(&a, n, &[], bg);
            (c.width, c.height, c.get(0, 0))
        };
        let ink = Rgb(0, 0, 0);
        assert_eq!(size("small"), (16, 16, ink));
        assert_eq!(size("tall"), (24, 24, ink));
        assert_eq!(size("big"), (32, 32, ink));
        assert_eq!(size("missing"), (16, 16, bg));
    }
}
