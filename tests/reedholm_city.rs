//! Reedholm, the town on the lake: its walks over the water turn every few planks and never
//! run straight for long. A plank is any tile the data marks walkable and drawn over water.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::render::Art;

/// The longest a walk over the water may run straight, in tiles: four straight planks and the
/// corner, the junction or the end where it turns or stops, which reads in the same line.
const LONGEST_STRAIGHT: i32 = 5;

#[test]
fn the_walks_over_the_water_never_run_straight_for_long() {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let m = c.map("reedholm");
    let plank = |x: i32, y: i32| {
        m.tile_at(x, y).is_some_and(|t| {
            let t = c.tile(t);
            t.walk && t.ground.as_deref() == Some("water")
        })
    };
    let mut long = Vec::new();
    // Along each row, then down each column: count the planks in a line without a break.
    for (dx, dy, way) in [(1, 0, "across"), (0, 1, "down")] {
        for y in 0..m.height {
            for x in 0..m.width {
                if !plank(x, y) || plank(x - dx, y - dy) {
                    continue;
                }
                let mut n = 1;
                while plank(x + dx * n, y + dy * n) {
                    n += 1;
                }
                if n > LONGEST_STRAIGHT {
                    long.push(format!("{n} {way} from ({x},{y})"));
                }
            }
        }
    }
    assert!(
        long.is_empty(),
        "walks straight for more than {LONGEST_STRAIGHT} tiles:\n{}",
        long.join("\n")
    );
}
