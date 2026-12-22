//! Reedholm, the town on the lake: every stilt house's stair comes down on a landing of the
//! boardwalk, the walks over the water never run straight for long, and the stones that come
//! up at dusk rise from open water and can be walked to. Tiles are told apart by what the
//! tile data says of them (walkable, over water, water) rather than by a list of names.

use code2quest::assets::Assets;
use code2quest::content::{Content, MapData};
use code2quest::render::Art;
use std::collections::{BTreeSet, VecDeque};

const TOWN: &str = "reedholm";
/// The longest a walk over the water may run straight, in tiles.
const LONGEST_STRAIGHT: usize = 4;

fn content() -> Content {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// The town's tiles in one state of the world: the patch sets whose conditions `holds` all
/// hold are laid over the grid in order, the last one winning, as in the game.
struct Town<'c> {
    c: &'c Content,
    m: &'c MapData,
    tiles: Vec<usize>,
}

impl<'c> Town<'c> {
    fn new(c: &'c Content, holds: impl Fn(&str) -> bool) -> Self {
        let m = c.map(TOWN);
        let mut tiles = m.tiles.clone();
        for (set, cells) in m.def.patch_sets.iter().zip(&m.sets) {
            if set.when.iter().all(|w| holds(w)) {
                for &((x, y), t) in cells {
                    tiles[(y * m.width + x) as usize] = t;
                }
            }
        }
        Town { c, m, tiles }
    }

    fn tile(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.m.width && y < self.m.height)
            .then(|| self.tiles[(y * self.m.width + x) as usize])
    }

    fn id(&self, x: i32, y: i32) -> &'c str {
        self.tile(x, y).map_or("", |t| self.c.tile(t).id.as_str())
    }

    fn walk(&self, x: i32, y: i32) -> bool {
        self.c.walk_at(|x, y| self.tile(x, y), x, y)
    }

    fn water(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_some_and(|t| self.c.tile(t).water)
    }

    /// A plank over the water: walkable, and drawn over water.
    fn walkway(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_some_and(|t| {
            let t = self.c.tile(t);
            t.walk && t.ground.as_deref() == Some("water")
        })
    }

    fn cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.m.height).flat_map(move |y| (0..self.m.width).map(move |x| (x, y)))
    }

    /// Every cell the party can walk to from where it comes into the town.
    fn reach(&self) -> BTreeSet<(i32, i32)> {
        let from = arrival(self.c);
        let mut seen = BTreeSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (x + dx, y + dy);
                if self.walk(n.0, n.1) && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        seen
    }
}

/// Where the way in from the Vale sets the party down.
fn arrival(c: &Content) -> (i32, i32) {
    c.maps
        .iter()
        .filter(|(id, _)| id.as_str() != TOWN)
        .flat_map(|(_, m)| &m.def.warps)
        .find(|w| w.to == TOWN)
        .expect("a way into the town")
        .pos
}

/// Whether a condition holds with the given flags set, at dusk or not, and nothing else.
fn holds(w: &str, flags: &[&str], dusk: bool) -> bool {
    let (not, w) = w.strip_prefix('!').map_or((false, w), |w| (true, w));
    let is = match w.strip_prefix("flag:") {
        Some(f) => flags.contains(&f),
        None => w == "time:dusk" && dusk,
    };
    is != not
}

/// The town by day with every sluice shut: the lake at the flood mark.
fn by_day(c: &Content) -> Town<'_> {
    Town::new(c, |w| holds(w, &[], false))
}

#[test]
fn every_stilt_stair_comes_down_on_a_landing_of_the_walk() {
    let c = content();
    let town = by_day(&c);
    let reach = town.reach();
    let houses: Vec<(i32, i32)> = town
        .cells()
        .filter(|&(x, y)| town.id(x, y).starts_with("stilt_house"))
        .collect();
    assert!(!houses.is_empty(), "the town has houses on piles");
    let mut wrong = Vec::new();
    for (x, y) in houses {
        // The stair is painted on the door's cell and comes down to the bottom of it: the
        // landing is the cell straight below, as wide as the stair and under its middle.
        let landing = town.id(x, y + 1);
        let next = match landing.strip_prefix("stilt_landing_") {
            Some("s") => (x, y + 2),
            Some("w") => (x - 1, y + 1),
            Some("e") => (x + 1, y + 1),
            _ => {
                wrong.push(format!("({x},{y}): the stair comes down on {landing:?}"));
                continue;
            }
        };
        if !town.walk(x, y + 1) || town.water(x, y + 1) {
            wrong.push(format!("({x},{y}): the landing below cannot be stood on"));
        }
        // The walk reaches the landing from its open side, with no water between.
        if !town.walk(next.0, next.1) || town.water(next.0, next.1) {
            wrong.push(format!(
                "({x},{y}): {landing} opens on {:?} at {next:?}",
                town.id(next.0, next.1)
            ));
        }
        if !reach.contains(&(x, y + 1)) {
            wrong.push(format!("({x},{y}): the landing cannot be reached"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_walks_over_the_water_never_run_straight_for_long() {
    let c = content();
    let town = by_day(&c);
    let mut long = Vec::new();
    // Along each row, then down each column: count the planks in a row without a break.
    for (dx, dy, way) in [(1, 0, "across"), (0, 1, "down")] {
        for (x, y) in town.cells() {
            if !town.walkway(x, y) || town.walkway(x - dx, y - dy) {
                continue;
            }
            let mut n = 1;
            while town.walkway(x + dx * n, y + dy * n) {
                n += 1;
            }
            if n as usize > LONGEST_STRAIGHT {
                long.push(format!("{n} {way} from ({x},{y})"));
            }
        }
    }
    assert!(
        long.is_empty(),
        "walks straight for more than {LONGEST_STRAIGHT} tiles:\n{}",
        long.join("\n")
    );
}

#[test]
fn the_dusk_stones_rise_from_open_water_and_can_be_walked_to() {
    let c = content();
    let m = c.map(TOWN);
    // The stones: the walkable cells of the sets that come at dusk.
    let stones: BTreeSet<(i32, i32)> = m
        .def
        .patch_sets
        .iter()
        .zip(&m.sets)
        .filter(|(set, _)| set.when.iter().any(|w| w == "time:dusk"))
        .flat_map(|(_, cells)| cells)
        .filter(|&&(_, t)| c.tile(t).walk)
        .map(|&(at, _)| at)
        .collect();
    assert!(!stones.is_empty(), "stones come up at dusk");
    // Under them, at every level of the lake and by day, there is only water.
    for flags in [
        &[][..],
        &["lake_one_mark"][..],
        &["lake_kings_still"][..],
        &["reedholm_square_flooded"][..],
    ] {
        let day = Town::new(&c, |w| holds(w, flags, false));
        let dry: Vec<_> = stones.iter().filter(|&&(x, y)| !day.water(x, y)).collect();
        assert!(dry.is_empty(), "{flags:?}: stones on no water at {dry:?}");
    }
    // With the lake at the King's Still, at dusk, every stone can be walked to from the town.
    let dusk = Town::new(&c, |w| holds(w, &["lake_kings_still"], true));
    let reach = dusk.reach();
    let cut: Vec<_> = stones.iter().filter(|s| !reach.contains(s)).collect();
    assert!(cut.is_empty(), "stones out of reach: {cut:?}");
}
