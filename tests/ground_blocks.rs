//! Ground drawn in blocks: where two kinds of ground meet, the border lies on the edge of the
//! cells and turns only at right angles. The higher ground spills a few pixels over the lower,
//! raggedly, never less than up to its own edge; its outer corners are rounded off and its
//! inner corners filled in a little. A pond is ringed with a bank of stones.
//!
//! The shapes are drawn on the Coast's ground, every cell of it replaced: sand with blocks of
//! grass, and grass with a path and a pond.

use code2quest::app::{Ctx, demo, mapdraw};
use code2quest::content::{Bank, Content};
use code2quest::field::Field;
use code2quest::render::{Art, Canvas, Rgb, Sky};
use std::time::Instant;

const T: i32 = 16;

/// The Coast with every cell `base`, then the cells of `shapes` set to their tiles.
fn board(ctx: &Ctx, base: &str, shapes: &[(&str, &[(i32, i32)])]) -> Field {
    let content = &ctx.content;
    let mut f = Field::enter("coast", &demo::demo_game(ctx), content);
    let id = |name: &str| content.tile_index[name];
    f.tiles.iter_mut().for_each(|t| *t = id(base));
    for (name, cells) in shapes {
        for &(x, y) in *cells {
            f.tiles[(y * f.width + x) as usize] = id(name);
        }
    }
    f
}

/// The ground's colour at every pixel of cell (`x`, `y`), row by row.
fn cell_px(art: &Art, content: &Content, f: &Field, (x, y): (i32, i32)) -> Vec<Rgb> {
    let mut p = mapdraw::Painter::new(art, content, f, 0);
    p.prepare(x - 1, y - 1, x + 1, y + 1);
    (0..T * T)
        .map(|i| p.ground_px(x * T + i % T, y * T + i / T))
        .collect()
}

/// How far the middle of pixel (`wx`, `wy`) lies from cell (`x`, `y`): 0 inside it.
fn dist((wx, wy): (i32, i32), (x, y): (i32, i32)) -> f32 {
    let (px, py) = (wx as f32 + 0.5, wy as f32 + 0.5);
    let gap = |p: f32, a: i32| {
        (a as f32 * 16.0 - p)
            .max(p - (a as f32 + 1.0) * 16.0)
            .max(0.0)
    };
    gap(px, x).hypot(gap(py, y))
}

fn rect(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    (y0..=y1)
        .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
        .collect()
}

/// Lone cells, corners with a notch (three cells round one), and a long straight band: the
/// grass on sand.
fn grass_shapes() -> Vec<(i32, i32)> {
    let mut g: Vec<(i32, i32)> = (0..6).map(|i| (4 + 6 * i, 4)).collect();
    for i in 0..4 {
        let (x, y) = (4 + 8 * i, 10);
        g.extend([(x, y), (x + 1, y), (x, y + 1)]);
        g.extend([(x + 4, y + 1), (x + 5, y + 1), (x + 5, y)]);
    }
    g.extend(rect(4, 16, 35, 17));
    g
}

/// A cell, then the colours of its pixels row by row as painted, on all-sand ground and on
/// all-grass ground.
type Painted = ((i32, i32), Vec<Rgb>, Vec<Rgb>, Vec<Rgb>);

/// The grass on sand, with every pixel of the cells round it painted on it, on all-sand and
/// on all-grass ground.
struct Grass {
    shapes: Vec<(i32, i32)>,
    edge: Rgb,
    /// Each cell checked.
    cells: Vec<Painted>,
}

fn grass() -> Grass {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let shapes = grass_shapes();
    let mixed = board(&ctx, "sand", &[("grass", &shapes)]);
    let (sand, all_grass) = (board(&ctx, "sand", &[]), board(&ctx, "grass", &[]));
    let mut near: Vec<(i32, i32)> = shapes
        .iter()
        .flat_map(|&(x, y)| rect(x - 1, y - 1, x + 1, y + 1))
        .collect();
    near.sort();
    near.dedup();
    let cells = near
        .into_iter()
        .map(|c| {
            (
                c,
                cell_px(art, content, &mixed, c),
                cell_px(art, content, &sand, c),
                cell_px(art, content, &all_grass, c),
            )
        })
        .collect();
    let edge_key = content
        .tile(content.tile_index["grass"])
        .edge
        .expect("grass has a rim");
    let edge = art.palette.colors[art.palette.index(edge_key).unwrap() as usize];
    Grass {
        shapes,
        edge,
        cells,
    }
}

impl Grass {
    /// Every pixel checked: where it is, its cell, and its colour painted, on sand, on grass.
    fn pixels(&self) -> impl Iterator<Item = ((i32, i32), (i32, i32), Rgb, Rgb, Rgb)> + '_ {
        self.cells.iter().flat_map(|(c, px, sand, grass)| {
            (0..(T * T) as usize).map(move |i| {
                let at = (c.0 * T + i as i32 % T, c.1 * T + i as i32 / T);
                (at, *c, px[i], sand[i], grass[i])
            })
        })
    }

    fn is_grass(&self, cell: (i32, i32)) -> bool {
        self.shapes.contains(&cell)
    }

    /// How far a pixel lies from the nearest cell of grass, or of sand.
    fn from(&self, at: (i32, i32), grass: bool) -> f32 {
        let (x, y) = (at.0.div_euclid(T), at.1.div_euclid(T));
        rect(x - 1, y - 1, x + 1, y + 1)
            .into_iter()
            .filter(|&c| self.is_grass(c) == grass)
            .map(|c| dist(at, c))
            .fold(f32::MAX, f32::min)
    }
}

#[test]
fn the_border_lies_on_the_edge_of_the_cells_and_turns_at_right_angles() {
    let g = grass();
    let mut spilt = 0;
    for (at, cell, px, sand, grass) in g.pixels() {
        assert!(
            px == sand || px == grass || px == g.edge,
            "{at:?}: only the two grounds and the grass's rim"
        );
        if g.is_grass(cell) {
            // The grass covers its own cells up to the edge, but for a rim along it and the
            // rounded corners.
            if g.from(at, false) >= 3.0 {
                assert_eq!(px, grass, "{at:?} in the grass");
            }
        } else {
            // Over the sand it reaches a few pixels at most.
            if g.from(at, true) >= 4.0 {
                assert_eq!(
                    px,
                    sand,
                    "{at:?} in the sand, {} from the grass",
                    g.from(at, true)
                );
            }
            spilt += usize::from(px != sand);
        }
    }
    assert!(
        spilt > 1000,
        "the grass spills over the sand: {spilt} pixels"
    );
}

#[test]
fn outer_corners_are_rounded_off_and_inner_corners_filled_in() {
    let g = grass();
    let px = |at: (i32, i32)| {
        g.pixels()
            .find(|p| p.0 == at)
            .map(|p| (p.2 != p.3, p.2 == p.4))
            .unwrap()
    };
    // A lone cell: in the four by four pixels across each of its corners, the grass reaches
    // at most the one at the corner (spilling as far as it does, up to 3 pixels, a square
    // corner would fill nine of them, a sharp one six).
    for &(x, y) in g.shapes.iter().filter(|&&(x, y)| y == 4 && x < 40) {
        for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (cx, cy) = (
                if sx < 0 { x * T } else { (x + 1) * T },
                if sy < 0 { y * T } else { (y + 1) * T },
            );
            let reached = (0..4)
                .flat_map(|i| (0..4).map(move |j| (i, j)))
                .filter(|&(i, j)| {
                    let at = (
                        if sx < 0 { cx - 1 - i } else { cx + i },
                        if sy < 0 { cy - 1 - j } else { cy + j },
                    );
                    px(at).0
                })
                .count();
            assert!(
                reached <= 1,
                "cell {x},{y}, corner {sx},{sy}: {reached} pixels"
            );
        }
    }
    // Three cells round a sand cell: the sand cell's pixel at their corner is grass.
    for i in 0..4 {
        let (x, y) = (4 + 8 * i, 10);
        for at in [
            ((x + 1) * T, (y + 1) * T),
            ((x + 5) * T - 1, (y + 1) * T - 1),
        ] {
            assert!(px(at).0, "the notch at {at:?} is filled");
        }
    }
}

#[test]
fn a_long_straight_edge_spills_raggedly_and_stays_put() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let band = rect(4, 16, 35, 17);
    let f = board(&ctx, "sand", &[("grass", &band)]);
    let sand = board(&ctx, "sand", &[]);
    let (mut p, mut q, mut later) = (
        mapdraw::Painter::new(art, content, &f, 0),
        mapdraw::Painter::new(art, content, &sand, 0),
        mapdraw::Painter::new(art, content, &f, 77),
    );
    for painter in [&mut p, &mut q, &mut later] {
        painter.prepare(0, 0, f.width - 1, f.height - 1);
    }
    // Down each column of the sand cells above the band, how far the grass reaches.
    let depths: Vec<i32> = (5 * T..35 * T)
        .map(|wx| {
            (1..=T)
                .take_while(|d| {
                    let wy = 16 * T - d;
                    p.ground_px(wx, wy) != q.ground_px(wx, wy)
                })
                .count() as i32
        })
        .collect();
    let (lo, hi) = (*depths.iter().min().unwrap(), *depths.iter().max().unwrap());
    let mut kinds = depths.clone();
    kinds.sort();
    kinds.dedup();
    eprintln!("depths {lo}..{hi}, {} kinds", kinds.len());
    assert!(hi <= 3 && hi - lo >= 3 && kinds.len() >= 4, "{depths:?}");
    // From one cell to the next the depth changes, so the edge reads ragged from afar.
    let means: Vec<f32> = depths
        .chunks(T as usize)
        .map(|c| c.iter().sum::<i32>() as f32 / T as f32)
        .collect();
    let spread = means.iter().cloned().fold(f32::MIN, f32::max)
        - means.iter().cloned().fold(f32::MAX, f32::min);
    eprintln!("cell means {means:?}");
    assert!(spread >= 1.0, "{means:?}");
    // The same at any time.
    for wx in 5 * T..35 * T {
        for wy in 15 * T..18 * T {
            assert_eq!(p.ground_px(wx, wy), later.ground_px(wx, wy), "{wx},{wy}");
        }
    }
}

/// A cell of sand with grass above it and a path along its side: neither covers three of the
/// four cells round the corner between them, so the two together round off the sand's corner
/// there, about as much as one ground all round it would: the three by three pixels at the tip
/// of the corner never stay sand.
#[test]
fn a_corner_between_two_higher_grounds_is_rounded_off_too() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let spots: Vec<(i32, i32)> = (0..12)
        .flat_map(|i| [(4 + 5 * i, 6), (4 + 5 * i, 20)])
        .collect();
    let side: Vec<(i32, i32)> = spots
        .iter()
        .flat_map(|&(x, y)| [(x + 1, y), (x + 1, y + 1)])
        .collect();
    let above: Vec<(i32, i32)> = spots.clone();
    let two = board(&ctx, "sand", &[("grass", &above), ("path", &side)]);
    let one = board(&ctx, "sand", &[("path", &above), ("path", &side)]);
    let sand = board(&ctx, "sand", &[]);
    let (w, h) = (sand.width - 1, sand.height - 1);
    let mut two = mapdraw::Painter::new(art, content, &two, 0);
    let mut one = mapdraw::Painter::new(art, content, &one, 0);
    let mut sand = mapdraw::Painter::new(art, content, &sand, 0);
    for p in [&mut two, &mut one, &mut sand] {
        p.prepare(0, 0, w, h);
    }
    // The sand left in the `n` by `n` pixels of its cell nearest the corner.
    let left = |p: &mapdraw::Painter, n: i32| -> usize {
        spots
            .iter()
            .map(|&(x, y)| {
                let (cx, cy) = ((x + 1) * T, (y + 1) * T);
                rect(cx - n, cy, cx - 1, cy + n - 1)
                    .into_iter()
                    .filter(|&(wx, wy)| p.ground_px(wx, wy) == sand.ground_px(wx, wy))
                    .count()
            })
            .sum()
    };
    assert_eq!(
        (left(&two, 3), left(&one, 3)),
        (0, 0),
        "the tip of a corner stayed"
    );
    let (two, one) = (left(&two, 4), left(&one, 4));
    eprintln!(
        "sand left: between two grounds {two}, round one {one}, of {}",
        16 * spots.len()
    );
    assert!(two <= one + spots.len(), "two {two}, one {one}");
}

/// A river's mouth on the sea is one water: no foam, shore or rim between them, each pixel
/// one water or the other. Sand on the same sea still has its foam.
#[test]
fn water_meets_water_without_a_shore() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let (mouth, sand) = (rect(10, 10, 13, 13), rect(30, 10, 33, 13));
    let f = board(&ctx, "water", &[("river_mouth", &mouth), ("sand", &sand)]);
    let (sea, all_mouth) = (board(&ctx, "water", &[]), board(&ctx, "river_mouth", &[]));
    let (w, h) = (f.width - 1, f.height - 1);
    let mut p = mapdraw::Painter::new(art, content, &f, 0);
    let mut q = mapdraw::Painter::new(art, content, &sea, 0);
    let mut r = mapdraw::Painter::new(art, content, &all_mouth, 0);
    for x in [&mut p, &mut q, &mut r] {
        x.prepare(0, 0, w, h);
    }
    let foam = art.palette.named("cream");
    let mut mixed = 0;
    for (x, y) in rect(9, 9, 14, 14) {
        for i in 0..T * T {
            let (wx, wy) = (x * T + i % T, y * T + i / T);
            let px = p.ground_px(wx, wy);
            let (a, b) = (q.ground_px(wx, wy), r.ground_px(wx, wy));
            assert!(px == a || px == b, "{wx},{wy}: neither water");
            mixed += usize::from(a != b && px == a);
        }
    }
    let foamed = rect(29, 9, 34, 14)
        .into_iter()
        .flat_map(|(x, y)| (0..T * T).map(move |i| (x * T + i % T, y * T + i / T)))
        .filter(|&(wx, wy)| p.ground_px(wx, wy) == foam)
        .count();
    eprintln!("sea in the mouth's cells and round them {mixed}, foam round the sand {foamed}");
    assert!(mixed > 0 && foamed > 100, "mixed {mixed}, foamed {foamed}");
}

#[test]
fn a_path_one_cell_wide_reads_one_cell_wide() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    // A path that runs east, turns south and turns east again.
    let mut path = rect(4, 10, 20, 10);
    path.extend(rect(20, 11, 20, 16));
    path.extend(rect(21, 16, 36, 16));
    let f = board(&ctx, "grass", &[("path", &path)]);
    let all = board(&ctx, "path", &[]);
    let (mut p, mut q) = (
        mapdraw::Painter::new(art, content, &f, 0),
        mapdraw::Painter::new(art, content, &all, 0),
    );
    p.prepare(0, 0, f.width - 1, f.height - 1);
    q.prepare(0, 0, f.width - 1, f.height - 1);
    let is_path = |wx: i32, wy: i32| p.ground_px(wx, wy) == q.ground_px(wx, wy);
    // Across the straight stretches, never wider than its cells, rarely much narrower.
    let mut widths = Vec::new();
    for wx in 5 * T..19 * T {
        widths.push((9 * T..12 * T).filter(|&wy| is_path(wx, wy)).count());
        assert!(
            (9 * T..10 * T)
                .chain(11 * T..12 * T)
                .all(|wy| !is_path(wx, wy))
        );
    }
    for wy in 12 * T..15 * T {
        widths.push((19 * T..22 * T).filter(|&wx| is_path(wx, wy)).count());
    }
    let mean = widths.iter().sum::<usize>() as f32 / widths.len() as f32;
    let narrowest = *widths.iter().min().unwrap();
    eprintln!("path mean {mean}, narrowest {narrowest}");
    assert!(
        mean >= 11.0 && narrowest >= 10,
        "mean {mean}, narrowest {narrowest}"
    );
}

#[test]
fn a_pond_is_ringed_with_stones() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let pond = content.tile(content.tile_index["pond"]);
    assert_eq!(pond.bank, Some(Bank::Stone), "the pond has a bank");
    assert_eq!(
        content.tile(content.tile_index["river"]).bank,
        None,
        "the river has none"
    );
    let cells = rect(10, 10, 15, 14);
    let f = board(&ctx, "grass", &[("pond", &cells)]);
    let (grass, water) = (board(&ctx, "grass", &[]), board(&ctx, "pond", &[]));
    let mut p = mapdraw::Painter::new(art, content, &f, 0);
    let mut on_grass = mapdraw::Painter::new(art, content, &grass, 0);
    let mut on_water = mapdraw::Painter::new(art, content, &water, 0);
    for painter in [&mut p, &mut on_grass, &mut on_water] {
        painter.prepare(0, 0, f.width - 1, f.height - 1);
    }
    let stones: Vec<Rgb> = ["stone-2", "stone-3", "stone-4", "stone-5"]
        .iter()
        .map(|n| p.palette().named(n))
        .collect();
    let (mut on_edge, mut stone) = (0, 0);
    for wy in 8 * T..17 * T {
        for wx in 8 * T..18 * T {
            let d = cells
                .iter()
                .map(|&c| dist((wx, wy), c))
                .fold(f32::MAX, f32::min);
            let inside = cells.contains(&(wx.div_euclid(T), wy.div_euclid(T)));
            let edge = if inside {
                [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .map(|&(sx, sy)| {
                        let (x, y) = (wx.div_euclid(T) + sx, wy.div_euclid(T) + sy);
                        if cells.contains(&(x, y)) {
                            f32::MAX
                        } else {
                            dist((wx, wy), (x, y))
                        }
                    })
                    .fold(f32::MAX, f32::min)
            } else {
                d
            };
            let px = p.ground_px(wx, wy);
            if !inside && d >= 3.0 {
                assert_eq!(px, on_grass.ground_px(wx, wy), "{wx},{wy}: grass");
            } else if inside && edge >= 7.0 {
                assert_eq!(px, on_water.ground_px(wx, wy), "{wx},{wy}: water");
            } else if edge < 3.0 {
                on_edge += 1;
                stone += usize::from(stones.contains(&px));
            }
        }
    }
    // The ground on either side shows between the stones.
    eprintln!("stone {stone} of {on_edge}");
    assert!(
        stone * 3 > on_edge,
        "{stone} of {on_edge} pixels by the edge are stone"
    );
}

/// How long the ground of a screen takes, and of a whole map, on the outdoor maps. Not a test
/// of anything: run it in release, on a quiet machine, to compare two versions.
/// `cargo test --release --test ground_blocks -- --ignored --nocapture`
#[test]
#[ignore]
fn time_the_ground() {
    let ctx = Ctx::boot(None).expect("content loads");
    let (art, content) = (&ctx.art, &ctx.content);
    let g = demo::demo_game(&ctx);
    let (w, h) = (480, 288);
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    for (id, (vx, vy)) in [
        ("coast", (24, 21)),
        ("vale", (178, 67)),
        ("reedholm", (14, 29)),
        ("thornwick", (-1, -1)),
        ("saltmere", (-1, -1)),
    ] {
        let f = Field::enter(id, &g, content);
        let (vx, vy) = if vx < 0 {
            (f.width / 2, f.height / 2)
        } else {
            (vx, vy)
        };
        let look = art.look(f.biome.as_deref(), Sky::DAY);
        let (cam_x, cam_y) = (vx * 16 - w / 2, vy * 16 - h / 2);
        let screen = |frame: u64| {
            let t = Instant::now();
            let mut p = mapdraw::Painter::new_at(art, content, &f, frame, &look);
            p.prepare(
                cam_x.div_euclid(16),
                cam_y.div_euclid(16),
                (cam_x + w).div_euclid(16),
                (cam_y + h).div_euclid(16),
            );
            let mut c = Canvas::new(w as usize, h as usize, code2quest::ui::INK);
            p.paint_ground(&mut c, cam_x, cam_y);
            t.elapsed().as_secs_f64() * 1000.0
        };
        let first = screen(0);
        let runs = median((1..=31).map(screen).collect());
        let whole = median(
            (0..5)
                .map(|frame| {
                    let t = Instant::now();
                    let mut p = mapdraw::Painter::new_at(art, content, &f, frame, &look);
                    p.prepare(0, 0, f.width - 1, f.height - 1);
                    let mut c = Canvas::new(
                        (f.width * 16) as usize,
                        (f.height * 16) as usize,
                        code2quest::ui::INK,
                    );
                    p.paint_ground(&mut c, 0, 0);
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .collect(),
        );
        println!(
            "{id:10} screen {w}x{h}: first {first:.2} ms, median {runs:.2} ms; whole map {}x{}: median {whole:.1} ms",
            f.width * 16,
            f.height * 16
        );
    }
}
