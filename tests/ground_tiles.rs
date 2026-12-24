//! The ground is painted a quarter of a tile at a time, copying textures where nothing
//! blends: it must give the very picture that working out every pixel on its own gives.

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, Session, demo, mapdraw, view};
use code2quest::content::Layer;
use code2quest::field::Field;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::render::{Canvas, Sky};
use ratatui::layout::Rect;

#[test]
fn painting_the_ground_by_quarters_gives_every_pixel_as_worked_out_alone() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let g = demo::demo_game(&ctx);
    let mut maps: Vec<&String> = content.maps.keys().collect();
    maps.sort();
    let mut checked = 0;
    for id in maps {
        if content.maps[id].def.generator.is_some() {
            continue;
        }
        let f = Field::enter(id, &g, content);
        // Cameras off every edge and across the middle, at odd offsets, and a canvas that
        // does not end on a tile.
        let (w, h) = (203, 117);
        let spots = [
            (-21, -13),
            (f.width * 16 / 2 - 101, f.height * 16 / 2 - 59),
            (f.width * 16 - 150, f.height * 16 - 70),
            (37, 5),
        ];
        for sky in [Sky::DAY, Sky::at(22 * 60)] {
            let look = art.look(f.biome.as_deref(), sky);
            for frame in [0u64, 7, 33] {
                let night = sky != Sky::DAY;
                let mut p =
                    mapdraw::Painter::new_at(art, content, &f, frame, &look).at_night(night);
                for (cam_x, cam_y) in spots {
                    let (x0, y0) = (cam_x.div_euclid(16), cam_y.div_euclid(16));
                    let (x1, y1) = ((cam_x + w).div_euclid(16), (cam_y + h).div_euclid(16));
                    p.prepare(x0, y0, x1, y1);
                    let mut c = Canvas::new(w as usize, h as usize, code2quest::ui::INK);
                    p.paint_ground(&mut c, cam_x, cam_y);
                    for y in 0..h {
                        for x in 0..w {
                            assert_eq!(
                                c.get(x as usize, y as usize),
                                p.ground_px(x + cam_x, y + cam_y),
                                "{id} frame {frame} night {night} camera {cam_x},{cam_y} at {x},{y}"
                            );
                        }
                    }
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 50, "{checked}");
}

/// Paint `f` at camera `cam` (a `w` by `h` canvas) with `cache`, and without one.
fn paint_both(
    p: &mut mapdraw::Painter,
    cache: &mut mapdraw::GroundCache,
    (w, h): (i32, i32),
    (cam_x, cam_y): (i32, i32),
) -> (Canvas, Canvas) {
    let (x0, y0) = (cam_x.div_euclid(16), cam_y.div_euclid(16));
    let (x1, y1) = ((cam_x + w).div_euclid(16), (cam_y + h).div_euclid(16));
    p.prepare(x0, y0, x1, y1);
    let mut kept = Canvas::new(w as usize, h as usize, code2quest::ui::INK);
    p.paint_ground_with(&mut kept, cam_x, cam_y, cache);
    let mut plain = Canvas::new(w as usize, h as usize, code2quest::ui::INK);
    p.paint_ground(&mut plain, cam_x, cam_y);
    (kept, plain)
}

/// The ground kept from frame to frame (`GroundCache`) gives the very picture worked out
/// afresh, on every map, the first time and after: at different frames (the water's
/// textures and the foam move), by day, in the middle of the change to dusk and at night,
/// with each patch and each patch set laid over the map in turn.
#[test]
fn the_ground_kept_from_frame_to_frame_is_the_ground_worked_out_afresh() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let g = demo::demo_game(&ctx);
    let mut maps: Vec<&String> = content.maps.keys().collect();
    maps.sort();
    let (w, h) = (203, 117);
    let skies = [Sky::DAY, Sky::at(17 * 60 + 45), Sky::at(22 * 60)];
    let (mut checked, mut states) = (0, 0);
    for id in maps {
        let m = &content.maps[id];
        if m.def.generator.is_some() {
            continue;
        }
        let base = Field::enter(id, &g, content);
        // The map as it is, then with each patch, then with each patch set: the cameras
        // across the map, and over the cells that change.
        let mut variants: Vec<(Field, Vec<(i32, i32)>)> = vec![(
            base.clone(),
            vec![
                (-21, -13),
                (base.width * 16 / 2 - 101, base.height * 16 / 2 - 59),
                (base.width * 16 - 150, base.height * 16 - 70),
            ],
        )];
        let laid = |cells: &[((i32, i32), usize)]| {
            let mut f = base.clone();
            for &((x, y), t) in cells {
                if (0..f.width).contains(&x) && (0..f.height).contains(&y) {
                    f.tiles[(y * f.width + x) as usize] = t;
                }
            }
            let (x, y) = cells[0].0;
            (f, vec![(x * 16 - 101, y * 16 - 59)])
        };
        for p in &m.def.patches {
            variants.push(laid(&[(p.at, content.tile_index[&p.tile])]));
        }
        for set in m.sets.iter().filter(|s| !s.is_empty()) {
            variants.push(laid(set));
        }
        for (f, spots) in &variants {
            states += 1;
            for sky in skies {
                let look = art.look(f.biome.as_deref(), sky);
                let night = sky != Sky::DAY;
                // One cache for the frames that follow one another.
                let mut cache = mapdraw::GroundCache::new();
                for frame in [0u64, 7, 33, 50] {
                    let mut p =
                        mapdraw::Painter::new_at(art, content, f, frame, &look).at_night(night);
                    for &cam in spots {
                        let (kept, plain) = paint_both(&mut p, &mut cache, (w, h), cam);
                        assert!(
                            kept.pixels == plain.pixels,
                            "{id} state {states} frame {frame} sky {sky:?} camera {cam:?}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    eprintln!("{checked} pictures over {states} states of the maps");
    assert!(checked > 1000, "{checked}");
}

/// A patch laid by a flag gives the field new tiles and a new generation: the ground kept
/// before is worked out again, the picture the new one. Another map starts afresh too.
#[test]
fn the_ground_kept_is_worked_out_again_when_the_tiles_change() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let mut g = demo::demo_game(&ctx);
    // A patch that a single flag lays, not laid yet, of ground that blends.
    let mut maps: Vec<&String> = content.maps.keys().collect();
    maps.sort();
    let (id, patch) = maps
        .iter()
        .filter(|id| content.maps[**id].def.generator.is_none())
        .find_map(|id| {
            content.maps[*id].def.patches.iter().find_map(|p| {
                let flag = match &p.when[..] {
                    [f] => f.strip_prefix("flag:")?,
                    _ => return None,
                };
                let d = content.tile(content.tile_index[&p.tile]);
                if d.layer != Layer::Ground || !d.blend {
                    return None;
                }
                let f = Field::enter(id, &g, content);
                let under = f.ground_under(content, p.at.0, p.at.1);
                let other = under.is_none_or(|u| content.tile(u).terrain != d.terrain);
                (!g.flags.contains(flag) && other).then(|| (id.to_string(), p.clone()))
            })
        })
        .expect("a patch laid by a flag");
    let mut f = Field::enter(&id, &g, content);
    let before = f.generation;
    f.refresh(&g, content);
    assert_eq!(f.generation, before, "the same tiles keep their generation");
    let (w, h) = (203, 117);
    let cam = (patch.at.0 * 16 - 101, patch.at.1 * 16 - 59);
    let mut cache = mapdraw::GroundCache::new();
    let old = {
        let mut p = mapdraw::Painter::new(art, content, &f, 0);
        let (kept, plain) = paint_both(&mut p, &mut cache, (w, h), cam);
        assert!(kept.pixels == plain.pixels);
        kept
    };
    g.flags
        .insert(patch.when[0].strip_prefix("flag:").unwrap().to_string());
    f.refresh(&g, content);
    assert_ne!(f.generation, before, "{id}: new tiles, a new generation");
    let mut p = mapdraw::Painter::new(art, content, &f, 0);
    let (kept, plain) = paint_both(&mut p, &mut cache, (w, h), cam);
    assert!(kept.pixels == plain.pixels, "{id}: the patch as laid");
    assert!(
        kept.pixels != old.pixels,
        "{id} {:?}: the patch shows",
        patch.at
    );
    // Another map: nothing of the first is kept.
    let other = if id == "coast" { "reedholm" } else { "coast" };
    let f2 = Field::enter(other, &g, content);
    assert_ne!(f2.generation, f.generation);
    let mut fresh = mapdraw::GroundCache::new();
    let mut p = mapdraw::Painter::new(art, content, &f2, 0);
    let (kept, plain) = paint_both(&mut p, &mut cache, (w, h), (37, 5));
    assert!(kept.pixels == plain.pixels, "{other}: after {id}");
    let _ = paint_both(&mut p, &mut fresh, (w, h), (37, 5));
    assert_eq!(
        cache.borders(),
        fresh.borders(),
        "{other}: only its own quarters kept"
    );
    assert!(fresh.borders() > 0, "{other}: some border in view");
}

/// A map can change size from one save to the next (Saltmere grows two columns wider,
/// Thornwick from 60 by 44 to 90 by 60). The same cache, given the map at one size and
/// then at the other, keeps nothing of the first: even with the generation forced equal,
/// the second picture is the one worked out afresh.
#[test]
fn the_ground_kept_is_worked_out_again_when_the_map_changes_size() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let g = demo::demo_game(&ctx);
    let (w, h) = (203, 117);
    for (id, dw, dh) in [("saltmere", 2, 0), ("thornwick", 30, 16)] {
        // The map grown east and south, its last column and row carried on.
        let mut grown = content.clone();
        let m = grown.maps.get_mut(id).expect("map");
        let (ow, oh) = (m.width, m.height);
        let (nw, nh) = (ow + dw, oh + dh);
        m.tiles = (0..nh)
            .flat_map(|y| (0..nw).map(move |x| (x.min(ow - 1), y.min(oh - 1))))
            .map(|(x, y)| m.tiles[(y * ow + x) as usize])
            .collect();
        (m.width, m.height) = (nw, nh);
        let small = Field::enter(id, &g, content);
        let mut big = Field::enter(id, &g, &grown);
        assert_eq!((big.width, big.height), (nw, nh));
        let cams = [
            (-21, -13),
            (ow * 16 / 2 - 101, oh * 16 / 2 - 59),
            (ow * 16 - 150, oh * 16 - 70),
            (nw * 16 - 150, nh * 16 - 70),
        ];
        // Each size after the other on one cache, both ways round.
        for first_small in [true, false] {
            big.generation = small.generation;
            let mut cache = mapdraw::GroundCache::new();
            let order = if first_small {
                [(&small, content), (&big, &grown)]
            } else {
                [(&big, &grown), (&small, content)]
            };
            for (f, c) in order {
                let mut p = mapdraw::Painter::new(art, c, f, 0);
                for cam in cams {
                    let (kept, plain) = paint_both(&mut p, &mut cache, (w, h), cam);
                    assert!(
                        kept.pixels == plain.pixels,
                        "{id} {}x{} camera {cam:?}",
                        f.width,
                        f.height
                    );
                }
            }
        }
    }
}

/// Through the game: the map drawn with the session's cache, then a scene that moves the
/// Vale's mossy boulder (its patch lays a path), then the map drawn again with the same
/// cache. The picture is the one a fresh cache gives, and the path shows.
#[test]
fn the_ground_kept_by_the_game_follows_a_scene_that_changes_the_tiles() {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let mut g = demo::demo_game(&app.ctx);
    g.map = "vale".into();
    (g.x, g.y) = (153, 127);
    g.flags.insert("knows_terra".into());
    app.session = Some(Session::new(g, &app.ctx.content));
    app.stack = vec![Mode::Explore];
    let draw = |app: &App| {
        let s = app.session.as_ref().unwrap();
        view::map_canvas(app, s, Rect::new(0, 0, 80, 30)).pixels
    };
    let before = draw(&app);
    let old = app.session.as_ref().unwrap().field.clone();
    let t = Talk::scene(&mut app, "mossy_boulder");
    app.stack.push(Mode::Talk(Box::new(t)));
    for _ in 0..200 {
        let q = std::mem::take(&mut app.queue);
        app.stack.extend(q);
        if !app.stack.iter().any(|m| matches!(m, Mode::Talk(_))) {
            break;
        }
        app.key(KeyEvent::from(KeyCode::Enter));
        for _ in 0..3 {
            app.tick();
        }
    }
    let s = app.session.as_ref().unwrap();
    assert!(
        s.g.flags.contains("boulder_moved"),
        "the scene moves the boulder"
    );
    assert_ne!(s.field.generation, old.generation, "the path is laid");
    // The patch's own cell, ground alone: the path is not the ground under it before.
    let cell = |f: &Field| {
        let mut p = mapdraw::Painter::new(&app.ctx.art, &app.ctx.content, f, 0);
        let mut cache = mapdraw::GroundCache::new();
        let (kept, plain) = paint_both(&mut p, &mut cache, (16, 16), (153 * 16, 128 * 16));
        assert!(kept.pixels == plain.pixels);
        plain.pixels
    };
    assert!(cell(&s.field) != cell(&old), "the path shows at (153, 128)");
    let kept = draw(&app);
    *app.session.as_ref().unwrap().ground.borrow_mut() = mapdraw::GroundCache::new();
    let fresh = draw(&app);
    assert!(kept == fresh, "the cache follows the new tiles");
    assert!(kept != before, "the picture changes");
}

/// Water a party walks through (`water` and `walk` both: a flooded square) has a lighter,
/// broken foam, and that is all that changes: Reedholm's square flooded with such water
/// is painted with the pool's tile walkable and again with it not, at noon, at dusk and at
/// night, and the two pictures differ only in the quarters of a tile that touch a cell of
/// the pool. The lake, its shores and the canals stay as they were, pixel for pixel.
#[test]
fn foam_on_water_a_party_walks_through_changes_only_round_that_water() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let mut g = demo::demo_game(&ctx);
    let dry = Field::enter("reedholm", &g, content);
    g.flags.insert("reedholm_square_flooded".into());
    let mut f = Field::enter("reedholm", &g, content);
    // The cells the flood covers, laid with the square's flooded cobbles.
    let pool = content.tile_index["cobble_flooded"];
    let cells: Vec<(i32, i32)> = (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let i = (y * f.width + x) as usize;
            f.tiles[i] != dry.tiles[i]
        })
        .collect();
    assert!(cells.len() > 10, "{cells:?}");
    for &(x, y) in &cells {
        f.tiles[(y * f.width + x) as usize] = pool;
    }
    let with = |walk: bool| {
        let mut c = content.clone();
        c.tiles[pool].water = true;
        c.tiles[pool].walk = walk;
        c
    };
    let (wade, swim) = (with(true), with(false));
    let paint = |c: &code2quest::content::Content, sky: Sky, night: bool, frame: u64| {
        let look = art.look(f.biome.as_deref(), sky);
        let mut p = mapdraw::Painter::new_at(art, c, &f, frame, &look).at_night(night);
        p.prepare(0, 0, f.width - 1, f.height - 1);
        let mut canvas = Canvas::new(
            (f.width * 16) as usize,
            (f.height * 16) as usize,
            code2quest::ui::INK,
        );
        p.paint_ground(&mut canvas, 0, 0);
        canvas
    };
    // A pixel lies in the quarter of the corner nearest it, decided by the four cells
    // that meet there.
    let near_pool = |px: i32, py: i32| {
        let (cx, cy) = ((px + 8).div_euclid(16), (py + 8).div_euclid(16));
        [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)]
            .iter()
            .any(|c| cells.contains(c))
    };
    for hour in [12, 18, 22] {
        for frame in [0u64, 33] {
            let a = paint(&wade, Sky::at(hour * 60), hour >= 18, frame);
            let b = paint(&swim, Sky::at(hour * 60), hour >= 18, frame);
            let (mut inside, mut beside) = (0, 0);
            for py in 0..f.height * 16 {
                for px in 0..f.width * 16 {
                    if a.get(px as usize, py as usize) == b.get(px as usize, py as usize) {
                        continue;
                    }
                    assert!(
                        near_pool(px, py),
                        "{hour}:00 frame {frame}: pixel {px},{py} (cell {},{}) changed away from the pool",
                        px / 16,
                        py / 16
                    );
                    if cells.contains(&(px / 16, py / 16)) {
                        inside += 1;
                    } else {
                        beside += 1;
                    }
                }
            }
            println!(
                "{hour}:00 frame {frame}: {} pixels changed, {inside} on the pool's cells, {beside} beside them",
                inside + beside
            );
            assert!(
                inside + beside > 0,
                "{hour}:00 frame {frame}: the foam is the same"
            );
        }
    }
}
