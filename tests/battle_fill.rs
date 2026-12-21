//! The battle scene fills the whole screen in the browser, whatever the window, by day and
//! by night: none of the page's black shows, and the scenes have no holes to show it.

use code2quest::app::{App, Ctx, demo};
use code2quest::game::GameTime;
use code2quest::render::{Rgb, png};
use code2quest::web::proto::grid_for;

/// A battle against the largest group of the encounter tables, at `hour`.
fn battle(hour: u64) -> App {
    let mut app = demo::screen(Ctx::boot(None).expect("content"), "field");
    app.session.as_mut().unwrap().g.time = GameTime(hour * 60);
    let enemies = app
        .ctx
        .content
        .encounters
        .values()
        .flat_map(|t| t.groups.iter())
        .max_by_key(|g| g.enemies.len())
        .map(|g| g.enemies.clone())
        .unwrap_or_default();
    app.start_battle(enemies, None, None);
    // Until the battle has faded in.
    for _ in 0..600 {
        if !app.closing() && app.darkness().is_none() {
            break;
        }
        app.tick();
    }
    app
}

#[test]
fn the_scene_reaches_every_edge_of_the_battle_area() {
    for hour in [12, 23] {
        let mut app = battle(hour);
        for (w, h) in [
            (1920, 1080),
            (1080, 1350),
            (1366, 768),
            // Zoom 5: neither side a whole number of art pixels.
            (1610, 1200),
        ] {
            let (cols, rows, scale) = grid_for(w, h, 100, 0);
            let scale = usize::from(scale);
            app.surface
                .set_cell_size(((png::CW * scale) as u32, (png::CH * scale) as u32));
            let buf = demo::render(&app, cols, rows);
            let shot = png::browser_shot(
                &buf,
                &app.surface.take_layers(),
                &app.surface.take_veils(),
                scale,
            );
            // The scene is the whole screen, the boxes lie over it: the page's black shows
            // nowhere.
            let bottom = usize::from(rows) * png::CH * scale;
            for y in 0..bottom {
                for x in 0..shot.width {
                    let p = shot.get(x, y);
                    assert!(
                        p != Rgb(0, 0, 0),
                        "{w}x{h} at {hour}:00: bare pixel {p:?} at ({x}, {y})"
                    );
                }
            }
        }
    }
}

#[test]
fn every_battle_scene_is_whole() {
    let ctx = Ctx::boot(None).expect("content");
    let scenes: Vec<_> = ctx
        .art
        .sprites
        .sprites
        .iter()
        .filter(|(name, _)| name.starts_with("bs_"))
        .collect();
    assert!(!scenes.is_empty());
    for (name, sp) in scenes {
        assert_eq!((sp.width, sp.height), (384, 216), "{name}: the whole stage");
        for frame in &sp.frames {
            assert!(
                frame.pixels.iter().all(|p| p.is_some()),
                "{name} {}: no clear pixel for the page to show through",
                frame.name
            );
        }
    }
}
