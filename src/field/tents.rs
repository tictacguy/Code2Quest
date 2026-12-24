//! The travelling merchants on the map they roam: their tents, the way into a camp and the
//! way back out (see `content::nomads`).

use super::{Field, Step};
use crate::content::nomads::{Camp, NomadsDef, TENT, half_day};
use crate::content::{Content, Placement, Warp};
use crate::game::GameState;
use std::cell::Cell;

/// How far from the hero a tent counts as in sight, in columns and rows: the widest view
/// the map has at a whole zoom (under 40 by 24 tiles) and a tile more, whatever the screen.
pub const SIGHT: (i32, i32) = (21, 13);

/// A merchant's tent: where it stands, the biome of its spot and the half day it was
/// pitched for.
#[derive(Clone, Debug, PartialEq)]
pub struct Tent {
    pub merchant: String,
    pub at: (i32, i32),
    pub biome: String,
    pub k: u64,
}

/// Where every merchant pitches in half day `k`, in merchant order. `known` keeps the last
/// half day worked out, so that each one is walked to once.
fn pitched(
    n: &NomadsDef,
    seed: u64,
    k: u64,
    known: &Cell<Option<(u64, (usize, usize))>>,
) -> Vec<Tent> {
    let Some((a, b)) = n.tents_after(seed, known.get(), k) else {
        return Vec::new();
    };
    if known.get().is_none_or(|(at, _)| at <= k) {
        known.set(Some((k, (a, b))));
    }
    let spots = n.all_spots();
    n.merchant
        .iter()
        .zip([a, b])
        .map(|(m, i)| Tent {
            merchant: m.id.clone(),
            at: spots[i].at,
            biome: spots[i].biome.clone(),
            k,
        })
        .collect()
}

impl Field {
    /// The tents this map shows now, against those it showed (`self.tents`). On a fresh
    /// map every tent stands where it is pitched now, but for the one the party just came
    /// out of, which stays where it was. After that a tent moves only while neither where
    /// it stands nor where it goes is in sight of the hero, and never onto another.
    pub(super) fn next_tents(&self, g: &GameState, content: &Content) -> Vec<Option<Tent>> {
        let Some(n) = content.nomads.as_ref().filter(|n| n.map == self.map_id) else {
            return Vec::new();
        };
        // Before their conditions hold, nobody comes.
        if !g.check_all(&n.when, content) {
            return Vec::new();
        }
        let now = pitched(n, g.seed, half_day(g.time.0), &self.tents_known);
        if self.tents.is_empty() {
            let mut out: Vec<Option<Tent>> = now.into_iter().map(Some).collect();
            if let Some(v) = &g.nomad_visit
                && let Some(i) = out
                    .iter()
                    .position(|t| t.as_ref().is_some_and(|t| t.merchant == v.merchant))
                && let Some(left) = pitched(n, g.seed, v.k, &Cell::new(None)).into_iter().nth(i)
            {
                for (j, t) in out.iter_mut().enumerate() {
                    if j != i && t.as_ref().is_some_and(|t| t.at == left.at) {
                        *t = None;
                    }
                }
                out[i] = Some(left);
            }
            return out;
        }
        let hero = (g.map == self.map_id).then_some((g.x, g.y));
        let in_sight = |at: (i32, i32)| {
            hero.is_some_and(|h| (at.0 - h.0).abs() <= SIGHT.0 && (at.1 - h.1).abs() <= SIGHT.1)
        };
        let mut was: Vec<Option<Tent>> = self.tents.clone();
        was.resize(now.len(), None);
        // Each tent goes where it is pitched now if neither place is in sight...
        let mut out: Vec<Option<Tent>> = was
            .iter()
            .zip(now)
            .map(|(w, t)| match w {
                Some(w) if w.at == t.at => Some(t),
                Some(w) if in_sight(w.at) || in_sight(t.at) => Some(w.clone()),
                None if in_sight(t.at) => None,
                _ => Some(t),
            })
            .collect();
        // ...but not onto one that stays: then it stays too (and so on, for a tent that
        // was to take its place).
        loop {
            let stuck = (0..out.len()).find(|&i| {
                out[i] != was[i]
                    && out[i].as_ref().is_some_and(|t| {
                        (0..out.len())
                            .any(|j| j != i && out[j].as_ref().is_some_and(|o| o.at == t.at))
                    })
            });
            match stuck {
                Some(i) => out[i] = was[i].clone(),
                None => break,
            }
        }
        out
    }

    /// Lay the tents worked out by `next_tents` over the map's tiles.
    pub(super) fn pitch_tents(&mut self, g: &GameState, content: &Content) {
        self.tents = self.next_tents(g, content);
        let tile = content.tile_index.get(TENT).copied();
        for t in self.tents.iter().flatten() {
            if let Some(tile) = tile
                && let Some(i) = self.try_index(t.at)
            {
                self.tiles[i] = tile;
            }
        }
    }

    /// After a step on the map the merchants roam: put back the tents that may move now.
    /// True if any did.
    pub fn move_tents(&mut self, g: &GameState, content: &Content) -> bool {
        if self.tents.is_empty() || self.next_tents(g, content) == self.tents {
            return false;
        }
        self.refresh(g, content);
        true
    }

    /// The tent at a cell, if one stands there.
    pub fn tent_at(&self, x: i32, y: i32) -> Option<&Tent> {
        self.tents.iter().flatten().find(|t| t.at == (x, y))
    }

    /// The way into the camp of the tent at a cell.
    pub(super) fn tent_warp(&self, x: i32, y: i32, content: &Content) -> Option<Warp> {
        let t = self.tent_at(x, y)?;
        let camp = content.nomads.as_ref()?.camp(&t.biome)?;
        Some(Warp {
            at: (x, y),
            to: camp.map.clone(),
            pos: camp.entry,
            when: Vec::new(),
            blocked: None,
            blocked_speaker: None,
        })
    }

    /// The camp this map is, if it is one.
    fn camp<'c>(&self, content: &'c Content) -> Option<&'c Camp> {
        let n = content.nomads.as_ref()?;
        n.camp.iter().find(|c| c.map == self.map_id)
    }

    /// The merchant the party came to see, at their place in the camp.
    pub(super) fn keeper(&self, g: &GameState, content: &Content) -> Option<Placement> {
        let camp = self.camp(content)?;
        let v = g.nomad_visit.as_ref()?;
        content.npcs.contains_key(&v.merchant).then(|| Placement {
            npc: v.merchant.clone(),
            at: camp.keeper,
            when: Vec::new(),
            wander: 0,
            facing: camp.facing.clone(),
            pose: Default::default(),
        })
    }

    /// Off any edge of a camp: back to the cell below the tent the party came in by. With
    /// no visit on record, below the first spot of the camp's biome.
    pub(super) fn camp_exit(&self, g: &GameState, content: &Content) -> Option<Step> {
        let camp = self.camp(content)?;
        let n = content.nomads.as_ref()?;
        let tent = g.nomad_visit.as_ref().and_then(|v| {
            pitched(n, g.seed, v.k, &Cell::new(None))
                .into_iter()
                .find(|t| t.merchant == v.merchant)
                .map(|t| t.at)
        });
        let at = tent.or_else(|| {
            n.all_spots()
                .into_iter()
                .find(|s| s.biome == camp.biome)
                .map(|s| s.at)
        })?;
        Some(Step::Exit(n.map.clone(), at.0, at.1 + 1))
    }
}
