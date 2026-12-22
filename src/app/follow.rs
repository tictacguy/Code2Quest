//! The party walking in a line behind the hero: each member steps onto the tile the one in
//! front of them has just left. Only for the eye: they block nothing, nobody talks to them,
//! and the line is not saved; after a door, a warp or a load it starts again from the
//! hero's tile.

use super::Session;
use crate::content::Content;
use crate::game::{Character, Dir, GameState};

/// One member behind the hero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Follower {
    /// The tile they stand on, or are stepping onto.
    pub at: (i32, i32),
    /// The tile they are stepping from; `at` when they stand still.
    pub from: (i32, i32),
    pub facing: Dir,
}

/// The active members behind the hero, in formation order.
pub fn members(g: &GameState) -> Vec<&Character> {
    let hero = &g.hero().id;
    g.active_members()
        .into_iter()
        .filter(|c| &c.id != hero)
        .collect()
}

/// The sprite of the little creature that trails the line (`follower` on an item), if an
/// active member wears one: the first in formation order.
pub fn trailer<'c>(g: &GameState, content: &'c Content) -> Option<&'c str> {
    g.active_members().into_iter().find_map(|c| {
        c.equipment
            .slots
            .values()
            .find_map(|i| content.items.get(i)?.follower.as_deref())
    })
}

/// Whether the line still hangs together behind `lead`: one follower per member, each on
/// the tile of the one in front of them or next to it.
fn holds(line: &[Follower], lead: (i32, i32), count: usize) -> bool {
    line.len() == count
        && line
            .iter()
            .scan(lead, |front, f| {
                let near = (f.at.0 - front.0).abs() + (f.at.1 - front.1).abs() <= 1;
                *front = f.at;
                Some(near)
            })
            .all(|near| near)
}

/// Everyone on the hero's tile, behind them, facing their way.
pub fn regroup(s: &mut Session) {
    let at = (s.g.x, s.g.y);
    let facing = s.g.facing;
    s.line = vec![
        Follower {
            at,
            from: at,
            facing
        };
        members(&s.g).len()
    ];
}

/// The hero has set off from `left`: each member steps onto the tile in front of them.
pub fn advance(s: &mut Session, left: (i32, i32)) {
    let count = members(&s.g).len();
    if !holds(&s.line, left, count) {
        s.line = vec![
            Follower {
                at: left,
                from: left,
                facing: s.g.facing,
            };
            count
        ];
    }
    let mut front = left;
    for f in &mut s.line {
        f.from = f.at;
        if front != f.at {
            f.facing = Dir::toward(f.at, front).unwrap_or(f.facing);
        }
        std::mem::swap(&mut f.at, &mut front);
    }
}

/// The hero turned back to the tile they left: everyone goes back to theirs too, still
/// facing the way they were.
pub fn turn_back(s: &mut Session) {
    for f in &mut s.line {
        std::mem::swap(&mut f.at, &mut f.from);
    }
}

/// The line as it stands now. Mid-step, and back on their tiles, it hangs from the hero's
/// tile; if something moved the hero without a step (a scene, a load), the members gather
/// on the hero's tile until the next step.
pub fn line(s: &Session) -> Vec<Follower> {
    let here = (s.g.x, s.g.y);
    let count = members(&s.g).len();
    if !holds(&s.line, here, count) {
        return vec![
            Follower {
                at: here,
                from: here,
                facing: s.g.facing,
            };
            count
        ];
    }
    let walking = s.walk.is_some();
    s.line
        .iter()
        .map(|f| Follower {
            from: if walking { f.from } else { f.at },
            ..f.clone()
        })
        .collect()
}

/// Every tile the line stands on or is stepping into, for the people walking around it.
pub fn tiles(s: &Session) -> Vec<(i32, i32)> {
    line(s).iter().flat_map(|f| [f.at, f.from]).collect()
}
