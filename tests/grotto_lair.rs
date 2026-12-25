//! The hall under the grotto, `grotto_lair`: what the party can look at before the fight, and that
//! nobody gets past the stone table, to the heap of stones or the niches, without the fight.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::render::Art;
use std::collections::{BTreeSet, VecDeque};

type Cell = (i32, i32);

const MAP: &str = "grotto_lair";
/// Where the party comes in, in front of the way out.
const ARRIVAL: Cell = (7, 11);
const WAY_OUT: Cell = (7, 12);
/// The heap of stones, the wheel, the table and the books, as they stand on the map.
const HEAP: [Cell; 3] = [(6, 5), (7, 5), (8, 5)];
const WHEEL: [Cell; 3] = [(6, 2), (7, 2), (8, 2)];
const TABLE: [Cell; 3] = [(6, 8), (7, 8), (8, 8)];
const NICHES: [[Cell; 3]; 2] = [[(2, 2), (3, 2), (4, 2)], [(10, 2), (11, 2), (12, 2)]];
/// The piles of books by the table, and the damp one.
const PILES: [Cell; 2] = [(2, 8), (12, 8)];
const DAMP_PILE: Cell = (3, 10);

/// The first row past the table, from wall to wall: walking onto it starts the fight.
fn line() -> BTreeSet<Cell> {
    (2..=12).map(|x| (x, 7)).collect()
}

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

/// Whether one of these cells can be looked at from one of `from`.
fn faced(from: &BTreeSet<Cell>, cells: &[Cell]) -> bool {
    cells
        .iter()
        .any(|&at| beside(at).iter().any(|b| from.contains(b)))
}

#[test]
fn the_books_the_table_and_the_circle_are_seen_before_the_fight() {
    let c = content();
    let near = walk(&c, &line());
    let signs = &c.map(MAP).def.signs;
    let scene_at = |at: Cell| {
        let s = signs.iter().find(|s| s.at == at);
        s.unwrap_or_else(|| panic!("nothing to read at {at:?}"))
            .scene
            .as_deref()
    };
    for at in PILES {
        assert!(!open(&c, at), "no books stand at {at:?}");
        assert!(faced(&near, &[at]), "the books at {at:?} are out of reach");
        assert_eq!(scene_at(at), Some("lair_books"), "{at:?}");
    }
    assert!(!open(&c, DAMP_PILE) && faced(&near, &[DAMP_PILE]));
    assert_eq!(scene_at(DAMP_PILE), None, "the damp pile has its own text");
    for at in TABLE {
        assert!(!open(&c, at), "nothing stands at {at:?}, the table's cell");
        assert!(faced(&near, &[at]), "the table at {at:?} is out of reach");
        assert_eq!(scene_at(at), Some("lair_table"), "{at:?}");
    }
    // The circle, on either side of the table.
    for at in [(5, 7), (9, 7)] {
        assert!(circle().contains(&at));
        assert!(
            faced(&near, &[at]),
            "the circle at {at:?} cannot be looked at before the fight"
        );
        assert_eq!(scene_at(at), None, "the circle at {at:?} has its own text");
    }
    assert!(
        beside(ARRIVAL).contains(&WAY_OUT) && near.contains(&WAY_OUT),
        "the way out is shut before the fight"
    );
}

#[test]
fn every_way_past_the_table_starts_the_fight() {
    let c = content();
    for at in HEAP {
        assert!(!open(&c, at), "the heap at {at:?} can be walked on");
    }
    for at in circle().into_iter().chain(line()) {
        assert!(open(&c, at), "{at:?} cannot be walked on");
    }
    let near = walk(&c, &line());
    let [west, east] = NICHES;
    for (what, cells) in [
        ("heap", HEAP),
        ("wheel", WHEEL),
        ("west niche", west),
        ("east niche", east),
    ] {
        assert!(
            !faced(&near, &cells),
            "the {what} is reached without the fight"
        );
    }
    assert!(
        near.iter().all(|at| at.1 > 7),
        "a way round the fight: {near:?}"
    );
    // The fight starts on the whole row and nowhere else, until the Keeper is beaten.
    let triggers = &c.map(MAP).def.triggers;
    let fights: Vec<_> = triggers.iter().filter(|t| t.scene == "keeper").collect();
    assert_eq!(fights.len(), 1, "one trigger starts the fight");
    let t = fights[0];
    assert_eq!(t.at.iter().copied().collect::<BTreeSet<_>>(), line());
    assert!(t.repeat && t.save_before);
    // After it, the niches can be read.
    let all = walk(&c, &BTreeSet::new());
    for niche in &NICHES {
        assert!(
            faced(&all, niche),
            "the books at {niche:?} are out of reach"
        );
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
