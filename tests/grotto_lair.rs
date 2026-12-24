//! The hall under the grotto, `grotto_lair`: what the party can look at before the fight, and that
//! nobody gets to the heap of stones, or past the fight, without stepping into the circle.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::render::Art;
use std::collections::{BTreeSet, VecDeque};

type Cell = (i32, i32);

const MAP: &str = "grotto_lair";
/// Where the party comes in, in front of the way out.
const ARRIVAL: Cell = (7, 11);
const WAY_OUT: Cell = (7, 12);
/// The heap of stones, the table and the books, as they stand on the map.
const HEAP: [Cell; 3] = [(6, 5), (7, 5), (8, 5)];
const TABLE: [Cell; 3] = [(6, 8), (7, 8), (8, 8)];
const NICHES: [[Cell; 3]; 2] = [[(2, 2), (3, 2), (4, 2)], [(10, 2), (11, 2), (12, 2)]];

/// The circle in the floor, the heap's own cells left out.
fn circle() -> BTreeSet<Cell> {
    (3..=7)
        .flat_map(|y| (5..=9).map(move |x| (x, y)))
        .filter(|at| !HEAP.contains(at))
        .collect()
}

fn beside((x, y): Cell) -> [Cell; 4] {
    [(x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)]
}

fn content() -> Content {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn open(c: &Content, (x, y): Cell) -> bool {
    let map = c.map(MAP);
    c.walk_at(|x, y| map.tile_at(x, y), x, y)
}

/// Every cell the party walks to from its arrival without setting foot on `shut`.
fn walk(c: &Content, shut: &BTreeSet<Cell>) -> BTreeSet<Cell> {
    let mut seen = BTreeSet::from([ARRIVAL]);
    let mut queue = VecDeque::from([ARRIVAL]);
    while let Some(at) = queue.pop_front() {
        for next in beside(at) {
            if open(c, next) && !shut.contains(&next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}

#[test]
fn the_books_the_table_and_the_circle_are_seen_before_the_circle_is_entered() {
    let c = content();
    let aisles = walk(&c, &circle());
    let faced = |cells: &[Cell]| {
        cells
            .iter()
            .any(|&at| beside(at).iter().any(|b| aisles.contains(b)))
    };
    for niche in &NICHES {
        assert!(faced(niche), "the books at {niche:?} are out of reach");
    }
    for at in TABLE {
        assert!(!open(&c, at), "nothing stands at {at:?}, the table's cell");
        assert!(faced(&[at]), "the table at {at:?} is out of reach");
    }
    let circle: Vec<Cell> = circle().into_iter().collect();
    assert!(
        faced(&circle),
        "the circle cannot be looked at from outside"
    );
    assert!(
        beside(ARRIVAL).contains(&WAY_OUT) && aisles.contains(&WAY_OUT),
        "the way out is shut before the fight"
    );
}

#[test]
fn every_way_to_the_heap_of_stones_crosses_the_circle() {
    let c = content();
    for at in HEAP {
        assert!(!open(&c, at), "the heap at {at:?} can be walked on");
    }
    for at in circle() {
        assert!(open(&c, at), "the circle at {at:?} cannot be entered");
    }
    let aisles = walk(&c, &circle());
    for at in HEAP {
        for next in beside(at) {
            assert!(
                !aisles.contains(&next),
                "the heap is reached from {next:?} without crossing the circle"
            );
        }
    }
    // The fight starts on the whole circle and nowhere else.
    for t in &c.map(MAP).def.triggers {
        if t.scene == "keeper" {
            assert_eq!(t.at.iter().copied().collect::<BTreeSet<_>>(), circle());
        }
    }
}

#[test]
fn nothing_past_the_table_leads_out_of_the_hall() {
    let c = content();
    let map = c.map(MAP);
    for w in &map.def.warps {
        assert_eq!(w.at, WAY_OUT, "a way to {} that skips the fight", w.to);
    }
    assert!(map.def.exit.is_none(), "the hall has no edge to walk off");
    // The floor is closed all round, but for the way in.
    for (x, y) in walk(&c, &BTreeSet::new()) {
        for (nx, ny) in beside((x, y)) {
            assert!(
                map.tile_at(nx, ny).is_some() || (x, y) == WAY_OUT,
                "the hall is open at ({x}, {y})"
            );
        }
    }
}
