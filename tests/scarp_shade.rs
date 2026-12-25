//! The shade east of a scarp: one band, seven pixels wide, one darkening of the ground it falls
//! on. It runs down a side from cell to cell without a break, opens aslant under the north
//! corner, and thins out beside the face at the south end. It hangs on the scarp's edge, not on
//! what lies east of it, and where there is no edge there is none.
//!
//! The scarps stand on the Coast's ground, every cell of it replaced.

use code2quest::app::{Ctx, demo, mapdraw};
use code2quest::field::Field;
use code2quest::render::{Canvas, Rgb};
use code2quest::ui::INK;
use std::collections::BTreeSet;

const T: i32 = 16;
const W: i32 = 12;
const H: i32 = 14;
/// The side's column: its wall ends `INSET` pixels before the east edge of the cell.
const SIDE: i32 = 5;
const WALL: i32 = (SIDE + 1) * T - mapdraw::INSET;

/// A level three cells wide: its corner on row 2, its side down to row 6 and its face on row
/// 7, with `cells` set over it.
fn field(ctx: &Ctx, ground: &str, cells: &[(i32, i32, &str)]) -> Field {
    let mut f = Field::enter("coast", &demo::demo_game(ctx), &ctx.content);
    let id = |name: &str| ctx.content.tile_index[name];
    f.tiles.iter_mut().for_each(|t| *t = id(ground));
    let end = if ground == "sand" {
        "scarp_rock_s_e_sand"
    } else {
        "scarp_rock_s_e"
    };
    let mut set = |x: i32, y: i32, name: &str| f.tiles[(y * f.width + x) as usize] = id(name);
    for y in 2..=6 {
        set(SIDE - 2, y, "grass");
        set(SIDE - 1, y, "grass");
        set(
            SIDE,
            y,
            if y == 2 {
                "scarp_rock_ne"
            } else {
                "scarp_rock_e"
            },
        );
    }
    for x in SIDE - 2..SIDE {
        set(x, 7, "scarp_rock_s");
    }
    set(SIDE, 7, end);
    for &(x, y, name) in cells {
        set(x, y, name);
    }
    f
}

/// The pixels in shade, and the board with its shades, before the scarps are drawn over them.
fn shade(ctx: &Ctx, f: &Field) -> (BTreeSet<(i32, i32)>, Canvas) {
    let win = (0, 0, W - 1, H - 1);
    let mut p = mapdraw::Painter::new(&ctx.art, &ctx.content, f, 0);
    p.prepare(win.0, win.1, win.2, win.3);
    let mut c = Canvas::new((W * T) as usize, (H * T) as usize, Rgb(1, 2, 3));
    p.paint_ground(&mut c, 0, 0);
    p.paint_floor(&mut c, 0, 0, win);
    let before = c.pixels.clone();
    p.paint_structures(&mut c, 0, 0, win);
    let mut dark = BTreeSet::new();
    for (i, (was, now)) in before.iter().zip(&c.pixels).enumerate() {
        if was != now {
            assert_eq!(*now, was.lerp(INK, 0.35), "one darkening, everywhere");
            dark.insert((i as i32 % (W * T), i as i32 / (W * T)));
        }
    }
    (dark, c)
}

/// How many pixels of each column from the wall on are in shade, on these rows.
fn columns(dark: &BTreeSet<(i32, i32)>, rows: std::ops::Range<i32>) -> Vec<i32> {
    (0..mapdraw::SCARP_SHADE.len() as i32)
        .map(|d| {
            rows.clone()
                .filter(|&y| dark.contains(&(WALL + d, y)))
                .count() as i32
        })
        .collect()
}

#[test]
fn down_a_side_it_is_one_band_without_a_break() {
    let ctx = Ctx::boot(None).expect("content loads");
    for ground in ["grass", "sand"] {
        let (dark, _) = shade(&ctx, &field(&ctx, ground, &[]));
        // Every cell of the side below the corner has the same: whole columns, then a dither.
        for y in 3..=6 {
            assert_eq!(
                columns(&dark, y * T..(y + 1) * T),
                mapdraw::SCARP_SHADE,
                "{ground}, row {y}"
            );
        }
        // Nothing west of the wall or past the band.
        let band = WALL..WALL + mapdraw::SCARP_SHADE.len() as i32;
        for (x, y) in &dark {
            assert!(band.contains(x), "{ground}: shade at {x},{y}");
        }
    }
}

#[test]
fn it_opens_aslant_under_the_corner_and_thins_out_beside_the_face() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (dark, _) = shade(&ctx, &field(&ctx, "grass", &[]));
    for d in 0..7 {
        let first = dark.iter().filter(|p| p.0 == WALL + d).map(|p| p.1).min();
        let first = first.expect("every column has some");
        let start = 2 * T + 3 + d;
        assert!((start..start + 4).contains(&first), "column {d}: {first}");
        if d < 4 {
            assert_eq!(first, start, "column {d}");
        }
    }
    let rows =
        |from: i32, to: i32| -> i32 { columns(&dark, 7 * T + from..7 * T + to).iter().sum() };
    let (top, middle, foot) = (rows(0, 4), rows(4, 8), rows(8, 13));
    assert!(
        top > middle && middle > foot && foot > 0,
        "{top} {middle} {foot}"
    );
    let below = dark.iter().filter(|p| p.1 >= 7 * T + 13).count();
    assert_eq!(below, 0, "gone by the foot of the face");
}

#[test]
fn it_hangs_on_the_edge_and_not_on_what_lies_east_of_it() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (plain, plain_px) = shade(&ctx, &field(&ctx, "grass", &[]));
    // The old shade's own tile changes nothing, in a cell, in all of them, or on its own.
    let all: Vec<(i32, i32, &str)> = (2..=6).map(|y| (SIDE + 1, y, "scarp_shade_e")).collect();
    for cells in [&all[..], &all[2..3], &[(9, 10, "scarp_shade_e")]] {
        let (dark, px) = shade(&ctx, &field(&ctx, "grass", cells));
        assert_eq!(dark, plain, "{cells:?}");
        assert!(px.pixels == plain_px.pixels, "{cells:?}: the same picture");
    }
    // Under a bush the band goes on.
    let (dark, _) = shade(&ctx, &field(&ctx, "grass", &[(SIDE + 1, 4, "bush")]));
    assert_eq!(columns(&dark, 4 * T..5 * T), mapdraw::SCARP_SHADE);
    // Where nothing is raised nothing is in shade.
    let flat: Vec<(i32, i32, &str)> = (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y, "scarp_shade_e")))
        .collect();
    assert!(shade(&ctx, &field(&ctx, "grass", &flat)).0.is_empty());
}

#[test]
fn it_goes_on_under_a_face_and_never_falls_on_water_or_a_wood() {
    let ctx = Ctx::boot(None).expect("content loads");
    // A face of a higher level ends on the side: the shade beneath it has its own four rows.
    let under = [
        (SIDE + 1, 4, "scarp_shade"),
        (SIDE + 1, 3, "scarp_rock_s_in_w"),
    ];
    let (dark, _) = shade(&ctx, &field(&ctx, "grass", &under));
    assert_eq!(columns(&dark, 4 * T..4 * T + 4), [4, 4, 4, 0, 0, 0, 0]);
    assert_eq!(columns(&dark, 4 * T + 4..5 * T), [12, 12, 12, 12, 9, 6, 3]);
    assert_eq!(columns(&dark, 5 * T..6 * T), mapdraw::SCARP_SHADE);
    for ground in ["water", "canopy"] {
        let (dark, _) = shade(&ctx, &field(&ctx, "grass", &[(SIDE + 1, 4, ground)]));
        assert_eq!(columns(&dark, 4 * T..5 * T), [0; 7], "{ground}");
        assert_eq!(columns(&dark, 5 * T..6 * T), mapdraw::SCARP_SHADE);
    }
}
