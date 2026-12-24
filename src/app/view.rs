//! Drawing the exploration screen: the map as pixel art, the party and NPCs, day and night
//! light, and the sidebar.

use super::mapdraw::Item;
use super::{App, Session};
use crate::content::MapKind;
use crate::field::NPC_STEP_FRAMES;
use crate::game::{DayPhase, Dir};
use crate::lang::{tr, trf};
use crate::render::Light;
use crate::render::{Art, Canvas, DrawOpts, Rgb, Sky, Sprite};
use crate::ui::INK;
use crate::ui::icons::Icon;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

pub const TILE: i32 = 16;

/// The colour torches, runes and the merchants' cart lamp tint what they light: amber, warmer
/// than the text's lemon.
const LANTERN: Rgb = Rgb(0xf7, 0xc0, 0x6a);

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
/// The sprite a chest is drawn with. One with a look is that tile (an old pot, a hollow
/// tree), found or not, and never a chest; one without is a chest, and a hidden one shows
/// only once found (None until then).
pub fn chest_sprite<'c>(
    content: &'c crate::content::Content,
    chest: &crate::field::FieldChest,
    opened: bool,
) -> Option<&'c str> {
    match &chest.look {
        Some(look) => {
            let tile = if opened {
                chest.look_open.as_ref().unwrap_or(look)
            } else {
                look
            };
            let t = *content.tile_index.get(tile)?;
            Some(&content.tile(t).sprite)
        }
        None if chest.hidden && !opened => None,
        None if opened => Some("chest_open"),
        None => Some("chest_closed"),
    }
}

/// The bubble with a "!" in it, drawn by the art (assets/sprites/ui/emotes.sprite). Without
/// it the hop shows on its own.
const EMOTE_SPRITE: &str = "emote_bang";

/// How far a person's shadow reaches past their feet on each side, in pixels.
const SHADOW_PAST_FEET: i32 = 5;

fn person_width(art: &Art, sprite: &str) -> i32 {
    art.sprite(sprite).map_or(TILE, |s| s.width as i32)
}

pub fn person_item(
    art: &Art,
    sprite: &str,
    recolor: Vec<(u8, u8)>,
    (x, y): (i32, i32),
    frame: String,
) -> Item {
    let sp = art.sprite(sprite);
    let (w, h) = sp.map_or((TILE, TILE), |s| (s.width as i32, s.height as i32));
    let feet = y + TILE;
    let left = x + TILE / 2 - w / 2;
    // The shadow lies under the feet and a little past them, within the sprite: a rod or a
    // staff held out wide does not widen it. For a sprite of a person's usual width it
    // spans the whole sprite.
    let (lo, hi) = sp.and_then(|s| s.feet).map_or((0, w - 1), |(a, b)| {
        (
            (a as i32 - SHADOW_PAST_FEET).max(0),
            (b as i32 + SHADOW_PAST_FEET).min(w - 1),
        )
    });
    Item {
        feet,
        x: left,
        y: feet - h,
        sprite: sprite.to_string(),
        frame,
        recolor,
        shadow: Some((
            left + (lo + hi + 1) / 2,
            feet - 1,
            ((hi - lo + 1) * 5 / 16).max(3),
        )),
        scenery: false,
        lit: false,
    }
}

/// The map and, on wide screens, the sidebar to its right; narrow screens have a status line
/// under the map instead. With the panel hidden (`panel` false) there is neither: the map
/// takes the whole area. Windows opened over the map stay inside the map, so the sidebar
/// keeps showing whole.
pub fn layout(area: Rect, panel: bool) -> (Rect, Option<Rect>) {
    if !panel {
        return (area, None);
    }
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
    let panel = app.ctx.settings.panel;
    let (map_area, side) = layout(area, panel);
    let mut canvas = map_canvas(app, s, map_area);
    super::banner::draw(app, &mut canvas);
    app.fade_scene(&mut canvas);
    app.surface.paint(buf, map_area, aim(&s.field), &canvas);
    match side {
        Some(r) => super::sidebar::draw(app, s, buf, r),
        None if !panel => {}
        None => {
            let line = Rect::new(area.x, area.bottom().saturating_sub(2), area.width, 2);
            let g = &s.g;
            let hero = g.hero();
            let d = hero.derive(&app.ctx.content);
            let text = vec![
                Line::from(vec![
                    Span::styled(format!(" {} ", s.field.name), t.title()),
                    Span::styled(format!(" {} ", g.time.clock()), t.dim()),
                    Span::styled(format!(" {}{} ", g.gold, tr("g")), t.gold()),
                    Span::styled(
                        format!(" {} {}/{} ", tr("HP"), hero.hp, d.max_hp),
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

/// The sky as the map shows it: outdoors it follows the clock minute by minute.
pub fn sky(s: &Session) -> Sky {
    if s.field.open_sky() {
        Sky::at(s.g.time.of_day())
    } else {
        Sky::DAY
    }
}

/// How much of a map the view aims to show: more of a wide one, drawn smaller.
pub fn aim(f: &crate::field::Field) -> (u32, u32) {
    if f.wide {
        crate::render::surface::AIM_WIDE
    } else {
        crate::render::surface::AIM
    }
}

/// Render the visible part of the map into a canvas of `app.surface.size(area, aim)` pixels.
pub fn map_canvas(app: &App, s: &Session, area: Rect) -> Canvas {
    let art = &app.ctx.art;
    let content = &app.ctx.content;
    let (cw, ch) = app.surface.size(area, aim(&s.field));
    let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);
    let f = &s.field;
    let g = &s.g;
    // The scene's clock, still while the screen goes dark.
    let clock = app.scene_frame();

    // Player pixel position, including a step in progress.
    let (mut px, mut py) = (g.x * TILE, g.y * TILE);
    let walking = s.walk.as_ref();
    let frames = s.step_frames();
    if let Some(w) = walking {
        let left = frames.saturating_sub(w.frame);
        let (ox, oy) = step_offset(g.facing, left, frames);
        // Going back, the hero faces the same way and comes back toward its tile.
        let k = if w.back { -1 } else { 1 };
        px += k * ox;
        py += k * oy;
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
    let look = art.look(f.biome.as_deref(), sky(s));
    // Moonlight, sparkles and fireflies: the night proper, outdoors.
    let night = f.open_sky() && g.time.phase() == DayPhase::Night;
    let view = super::night::View {
        cam_x,
        cam_y,
        win,
        frame: clock,
    };
    let mut painter = super::mapdraw::Painter::new_at(art, content, f, clock, &look)
        .at_night(g.time.darkness() > 0.0);
    painter.prepare(x0, y0, x1, y1);
    painter.paint_ground_with(&mut c, cam_x, cam_y, &mut s.ground.borrow_mut());
    painter.paint_decals(&mut c, cam_x, cam_y, win);
    painter.paint_floor(&mut c, cam_x, cam_y, win);
    if night {
        super::night::moonlight(&mut c, cam_x, cam_y);
        super::night::sparkles(&mut c, f, content, view);
    }
    painter.paint_structures(&mut c, cam_x, cam_y, win);

    // Objects, roofs, chests and people, sorted by their feet so nearer ones overlap.
    let mut items = painter.objects(win);
    // What can hide the party enough to show them through it: what stands on the map, the
    // trees above all, not roofs or people.
    let standing = items.len();
    items.extend(painter.animals(win));
    items.extend(painter.roofs(win));
    for chest in &f.chests {
        let opened = g.chests.contains(&chest.id);
        let Some(name) = chest_sprite(content, chest, opened) else {
            continue;
        };
        if let Some(sp) = art.sprite(name) {
            let feet = chest.at.1 * TILE + TILE;
            // A look is drawn like its tile on the map: moving with its `[anim]` table, and
            // with a shadow only where the tile has one. A chest stays still, shadow and all.
            let look = chest
                .look
                .as_ref()
                .and_then(|l| content.tile_index.get(l))
                .map(|&t| content.tile(t));
            let frame = look
                .and_then(|_| painter.anim_frame(sp, chest.at.0, chest.at.1))
                .or_else(|| sp.frame("base"))
                .unwrap_or(&sp.frames[0])
                .name
                .clone();
            let shadowed = look.is_none_or(|t| t.shadow.unwrap_or(!t.walk));
            let half = if chest.look.is_some() {
                (sp.width as i32 * 2 / 5).clamp(4, 12)
            } else {
                6
            };
            items.push(Item {
                feet,
                x: chest.at.0 * TILE + TILE / 2 - sp.width as i32 / 2,
                y: feet - sp.height as i32,
                sprite: name.into(),
                frame,
                recolor: Vec::new(),
                shadow: shadowed.then_some((chest.at.0 * TILE + TILE / 2, feet - 2, half)),
                scenery: chest.look.is_some(),
                lit: false,
            });
        }
    }
    for n in f.npcs.iter().filter(|n| !n.behind) {
        let Some(def) = content.npcs.get(&n.npc) else {
            continue;
        };
        let (ox, oy) = step_offset(n.facing, n.step_anim, NPC_STEP_FRAMES);
        let beat = clock / 24 + n.home.0 as u64;
        let motion = if n.step_anim > 0 {
            // The tile's parity changes with every step, so it tells the two steps of a cycle
            // apart; the second half of a step is the step frame.
            let second_half = n.step_anim <= NPC_STEP_FRAMES / 2;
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
        let sprite = art.sprite(&def.sprite);
        // On the ground in the `fallen` frame, in bed in the `sleep` one (or standing still).
        let fallen = sprite
            .and_then(|sp| sp.first_of(&["fallen"]))
            .filter(|_| n.fallen);
        let sleep = sprite.and_then(|sp| sp.first_of(&["sleep"]));
        let frame = match (fallen, sleep) {
            (Some(f), _) => f.to_string(),
            (_, Some(f)) if n.asleep => f.to_string(),
            _ if n.asleep => person_frame(
                sprite,
                n.facing,
                Motion::Still {
                    bob: false,
                    beat: 0,
                },
            ),
            _ => person_frame(sprite, n.facing, motion),
        };
        let mut person = person_item(
            art,
            &def.sprite,
            recolor_map(art, &def.recolor),
            (n.x * TILE + ox, n.y * TILE + oy),
            frame,
        );
        // A hop with a "!" above the head, the shadow staying on the ground.
        let emote = s
            .emote
            .as_ref()
            .filter(|e| e.npc == n.npc)
            .and_then(|e| e.at(clock));
        if let Some(hop) = emote {
            person.y -= hop;
        }
        let (head, centre, feet) = (
            person.y,
            person.x + person_width(art, &def.sprite) / 2,
            person.feet,
        );
        items.push(person);
        if emote.is_some()
            && let Some(sp) = art.sprite(EMOTE_SPRITE)
        {
            let (w, h) = (sp.width as i32, sp.height as i32);
            items.push(Item {
                feet,
                x: centre - w / 2,
                y: head - h - 1,
                sprite: EMOTE_SPRITE.into(),
                frame: "base".into(),
                recolor: Vec::new(),
                shadow: None,
                scenery: false,
                lit: false,
            });
        }
    }
    // The party in a line behind the hero, the last of them first, so on one tile the one
    // in front is drawn over the one behind.
    let members = super::follow::members(g);
    let party = items.len();
    let left = walking.map_or(0, |w| frames.saturating_sub(w.frame));
    for (i, (f, c)) in super::follow::line(s)
        .iter()
        .zip(&members)
        .enumerate()
        .rev()
    {
        let moving = f.from != f.at;
        let k = left as i32 * TILE / frames.max(1) as i32;
        let pos = (
            f.at.0 * TILE + (f.from.0 - f.at.0) * k,
            f.at.1 * TILE + (f.from.1 - f.at.1) * k,
        );
        let motion = if moving {
            let step = (g.steps + i as u64 + 1) % 2 == 1;
            Motion::Walk {
                step,
                quarter: 2 * u32::from(step) + u32::from(left * 2 <= frames),
            }
        } else {
            Motion::Still {
                bob: false,
                beat: clock / 24 + i as u64 + 1,
            }
        };
        items.push(person_item(
            art,
            &c.sprite,
            recolor_map(art, &c.recolor),
            pos,
            person_frame(art.sprite(&c.sprite), f.facing, motion),
        ));
    }
    let hero = g.hero();
    let motion = match walking {
        Some(w) => Motion::Walk {
            step: g.steps % 2 == 1,
            quarter: 2 * (g.steps % 2) as u32 + u32::from(w.frame * 2 >= frames),
        },
        None => Motion::Still {
            bob: false,
            beat: clock / 24,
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
    let ghosts: Vec<Item> = items[party..]
        .iter()
        .filter(|p| super::mapdraw::hidden(art, p, &items[..standing]) > super::mapdraw::GHOST_FROM)
        .cloned()
        .collect();
    // A firefly charm: its creature hovers behind the last of the line, from dusk to dawn
    // under the open sky, and gives a little light.
    let mut trailer_light = None;
    if f.open_sky()
        && matches!(g.time.phase(), DayPhase::Dusk | DayPhase::Night)
        && let Some(name) = super::follow::trailer(g, content)
        && let Some(sp) = art.sprite(name)
    {
        let k = left as i32 * TILE / frames.max(1) as i32;
        let ((tx, ty), facing) = super::follow::line(s)
            .last()
            .map_or(((px, py), g.facing), |f| {
                (
                    (
                        f.at.0 * TILE + (f.from.0 - f.at.0) * k,
                        f.at.1 * TILE + (f.from.1 - f.at.1) * k,
                    ),
                    f.facing,
                )
            });
        let (dx, dy) = facing.delta();
        let t = clock as f32 / 24.0;
        let cx = tx + TILE / 2 - dx * 7 + (t.sin() * 4.0).round() as i32;
        let cy = ty - 2 - dy * 5 + ((t * 1.7).cos() * 2.0).round() as i32;
        let (w, h) = (sp.width as i32, sp.height as i32);
        let frame = &sp.frames[(clock / 8) as usize % sp.frames.len().max(1)];
        items.push(Item {
            feet: ty + TILE + TILE / 2,
            x: cx - w / 2,
            y: cy - h / 2,
            sprite: name.into(),
            frame: frame.name.clone(),
            recolor: Vec::new(),
            shadow: None,
            scenery: true,
            lit: true,
        });
        trailer_light = Some(Light {
            x: cx - cam_x,
            y: cy - cam_y,
            radius: 14.0,
            warm: Some(LANTERN),
        });
    }
    // Leaves on the wind, over everything that stands.
    items.extend(painter.leaves(win).into_iter().map(|l| l.item));
    let pals = painter.palettes(&look.people);
    super::mapdraw::paint_items(&mut c, art, pals, &mut items, cam_x, cam_y);
    super::mapdraw::paint_ghosts(&mut c, art, pals, &ghosts, cam_x, cam_y);
    if night {
        super::night::fireflies(&mut c, f, content, view);
    }

    // Light: dark maps get a lantern circle around the party, lit by torches too; outdoors
    // follows the clock, and after dark lamps and windows glow.
    let (lx, ly) = (px - cam_x + TILE / 2, py - cam_y + TILE / 2);
    let mut lights: Vec<Light> = trailer_light.into_iter().collect();
    for ty in (y0 - 2)..=(y1 + 2) {
        for tx in (x0 - 2)..=(x1 + 2) {
            let Some(t) = f.tile(tx, ty).map(|i| content.tile(i)) else {
                continue;
            };
            if let Some(r) = t.glow {
                lights.push(Light {
                    x: tx * TILE + TILE / 2 - cam_x,
                    y: ty * TILE + TILE / 2 - cam_y,
                    radius: f32::from(r),
                    warm: Some(t.glow_color.as_deref().map_or(LANTERN, |c| art.color(c))),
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
    } else if look.glow > 0.0 {
        // Outdoors from dusk to dawn only fixed sources give light: no lantern follows the
        // party.
        c.glow(&lights, art.color("lemon"), art.color("flame"), look.glow);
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

/// A star for a main quest, a scroll for a side quest, in the panel and the journal alike.
pub fn quest_icon(main: bool) -> Icon {
    if main { Icon::Star } else { Icon::Scroll }
}

/// The quest the panel beside the map shows, and what to do next in it.
pub struct Goal {
    pub title: String,
    pub step: String,
    pub main: bool,
}

/// The first unfinished objective of the quest followed (see `GameState::followed_quest`).
pub fn current_goal(app: &App, s: &Session) -> Option<Goal> {
    let content = &app.ctx.content;
    let g = &s.g;
    let id = g.followed_quest(content)?;
    let def = content.quests.get(id)?;
    let obj = def
        .objectives
        .iter()
        .find(|o| !o.optional && !g.objective_done(id, &o.id, content))
        .map(|o| {
            let have = g.objective_progress(id, &o.id, content);
            if o.count > 1 {
                format!("{} ({have}/{})", o.text, o.count)
            } else {
                o.text.clone()
            }
        })
        .unwrap_or_else(|| {
            trf(
                "Report back to {giver}.",
                &[("giver", &giver_name(app, &def.giver))],
            )
        });
    Some(Goal {
        title: def.title.clone(),
        step: obj,
        main: def.is_main(),
    })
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
            palette,
            biomes: Default::default(),
            tones: Default::default(),
            skies: Default::default(),
            sprites: book,
            title: None,
            story: None,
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

    #[test]
    fn a_step_slides_the_same_distance_every_frame() {
        for kind in [MapKind::Overworld, MapKind::Town] {
            let frames = super::super::step_frames(kind);
            let offsets: Vec<i32> = (0..=frames)
                .map(|frame| step_offset(Dir::Right, frames - frame, frames).0)
                .collect();
            assert_eq!(offsets.first(), Some(&-TILE));
            assert_eq!(offsets.last(), Some(&0));
            let moves: Vec<i32> = offsets.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(
                moves.iter().all(|&m| m == TILE / frames as i32),
                "uneven slide on {kind:?}: {offsets:?}"
            );
        }
    }
}
