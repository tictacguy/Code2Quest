//! The ground is painted a quarter of a tile at a time, copying textures where nothing
//! blends: it must give the very picture that working out every pixel on its own gives.

use code2quest::app::{Ctx, demo, mapdraw};
use code2quest::field::Field;
use code2quest::render::{Canvas, Sky};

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
