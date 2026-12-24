//! The travelling merchants of the Vale (`data/nomads.toml`): two merchants who pitch their
//! tents on candidate spots of one map and move every half day, both at once, never near each
//! other or near a town. Where they are follows from the game's seed and the hour alone, so
//! nothing about it is saved: the same seed at the same hour always has the same tents.

use super::{Content, MapKind};
use crate::rng::Rng;
use serde::Deserialize;

/// The tile a tent shows on the map.
pub const TENT: &str = "ow_nomad_tent";

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NomadsDef {
    /// The map they travel.
    pub map: String,
    /// The fewest tiles between the two tents, as the crow flies.
    pub apart: i32,
    /// The fewest tiles between a spot and any door to a town on the map.
    pub town_apart: i32,
    /// Tiles a tent may stand on.
    pub ground: Vec<String>,
    pub merchant: Vec<Merchant>,
    pub camp: Vec<Camp>,
    pub spots: Vec<Spots>,
    /// They travel only while these conditions hold: until then no tent stands anywhere.
    #[serde(default)]
    pub when: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Merchant {
    /// The merchant's NPC and shop.
    pub id: String,
}

/// The camp behind a tent, one per biome: its map, where the merchant stands and where the
/// party arrives.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camp {
    pub biome: String,
    pub map: String,
    pub keeper: (i32, i32),
    #[serde(default)]
    pub facing: Option<String>,
    pub entry: (i32, i32),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spots {
    pub biome: String,
    pub at: Vec<(i32, i32)>,
}

/// A candidate spot: where, and in which biome.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub at: (i32, i32),
    pub biome: String,
}

/// Half days from 05:00 of the first day: the day from 05:00 to 17:59, the night from 18:00
/// to 04:59. Before the first dawn it is 0.
pub fn half_day(minutes: u64) -> u64 {
    let m = minutes as i64 - 5 * 60;
    let day = m.div_euclid(24 * 60);
    let night = m.rem_euclid(24 * 60) >= 13 * 60;
    (day * 2 + i64::from(night)).max(0) as u64
}

impl NomadsDef {
    /// Every spot in file order.
    pub fn all_spots(&self) -> Vec<Spot> {
        self.spots
            .iter()
            .flat_map(|s| {
                s.at.iter().map(|&at| Spot {
                    at,
                    biome: s.biome.clone(),
                })
            })
            .collect()
    }

    pub fn camp(&self, biome: &str) -> Option<&Camp> {
        self.camp.iter().find(|c| c.biome == biome)
    }

    pub fn camp_map(&self, map: &str) -> bool {
        self.camp.iter().any(|c| c.map == map)
    }

    /// Every pair of spots the two merchants may stand on together, by index into
    /// `all_spots`: far enough apart.
    pub fn pairs(&self) -> Vec<(usize, usize)> {
        let spots = self.all_spots();
        let mut out = Vec::new();
        for a in 0..spots.len() {
            for b in 0..spots.len() {
                if a != b && dist(spots[a].at, spots[b].at) >= f64::from(self.apart) {
                    out.push((a, b));
                }
            }
        }
        out
    }

    /// The spots of the two merchants in half day `k`, by index into `all_spots`. The first
    /// half day picks any pair; each one after picks a pair where both move. None if there
    /// is no pair at all (the content check reports it).
    pub fn tents(&self, seed: u64, k: u64) -> Option<(usize, usize)> {
        self.tents_after(seed, None, k)
    }

    /// As `tents`, going on from the pair of an earlier half day if there is one, instead of
    /// from the first.
    pub fn tents_after(
        &self,
        seed: u64,
        known: Option<(u64, (usize, usize))>,
        k: u64,
    ) -> Option<(usize, usize)> {
        let pairs = self.pairs();
        if pairs.is_empty() {
            return None;
        }
        let pick = |options: &[(usize, usize)], k: u64| {
            let mut rng = Rng::derive(seed, &format!("nomads:{k}"));
            options[rng.below(options.len() as u32) as usize]
        };
        let (from, mut now) = match known {
            Some((at, pair)) if at <= k => (at, pair),
            _ => (0, pick(&pairs, 0)),
        };
        for i in from + 1..=k {
            let next: Vec<(usize, usize)> = pairs
                .iter()
                .copied()
                .filter(|&(a, b)| a != now.0 && b != now.1)
                .collect();
            // Never empty: the two swapping places is always a way on.
            now = pick(&next, i);
        }
        Some(now)
    }

    /// Content errors.
    pub fn validate(&self, c: &Content, err: &mut impl FnMut(String)) {
        for cond in &self.when {
            if let Err(e) = c.check_cond(cond) {
                err(format!("nomads: when: {e}"));
            }
        }
        let Some(m) = c.maps.get(&self.map) else {
            err(format!("nomads: map {} unknown", self.map));
            return;
        };
        if self.merchant.len() != 2 {
            err(format!(
                "nomads: there must be 2 merchants, not {}",
                self.merchant.len()
            ));
        }
        if !c.tile_index.contains_key(TENT) {
            err(format!("nomads: no tile {TENT} for the tents"));
        }
        for s in &self.spots {
            if self.camp(&s.biome).is_none() {
                err(format!("nomads: no camp for biome {}", s.biome));
            }
        }
        for g in &self.ground {
            if !c.tile_index.contains_key(g) {
                err(format!("nomads: ground tile {g} unknown"));
            }
        }
        for mc in &self.merchant {
            if !c.npcs.contains_key(&mc.id) {
                err(format!("nomads: merchant {}: no npc {}", mc.id, mc.id));
            }
            if !c.shops.contains_key(&mc.id) {
                err(format!("nomads: merchant {}: no shop {}", mc.id, mc.id));
            }
            for (id, md) in &c.maps {
                if md.def.npcs.iter().any(|p| p.npc == mc.id) {
                    err(format!(
                        "nomads: merchant {} is placed on map {id}; the camp places them",
                        mc.id
                    ));
                }
            }
        }
        for camp in &self.camp {
            let Some(cm) = c.maps.get(&camp.map) else {
                err(format!(
                    "nomads: camp {}: map {} unknown",
                    camp.biome, camp.map
                ));
                continue;
            };
            for (what, at) in [("keeper", camp.keeper), ("entry", camp.entry)] {
                if !c.walk_at(|x, y| cm.tile_at(x, y), at.0, at.1) {
                    err(format!(
                        "nomads: camp {}: {what} {at:?} is not a walkable cell of {}",
                        camp.biome, camp.map
                    ));
                }
            }
        }
        // Doors to towns, for `town_apart`. The camps have none of their own.
        let towns: Vec<((i32, i32), &str)> = m
            .def
            .warps
            .iter()
            .filter(|w| {
                !self.camp_map(&w.to)
                    && c.maps
                        .get(&w.to)
                        .is_some_and(|t| t.def.kind == MapKind::Town)
            })
            .map(|w| (w.at, w.to.as_str()))
            .collect();
        let spots = self.all_spots();
        for s in &spots {
            let (x, y) = s.at;
            let here = format!("nomads: spot ({x}, {y})");
            let Some(t) = m.tile_at(x, y) else {
                err(format!("{here}: outside {}", self.map));
                continue;
            };
            let tile = &c.tile(t).id;
            if !self.ground.contains(tile) {
                err(format!("{here}: tile {tile} is not one of ground"));
            }
            let d = &m.def;
            let taken = [
                ("warp", d.warps.iter().any(|w| w.at == s.at)),
                ("npc", d.npcs.iter().any(|p| p.at == s.at)),
                ("chest", d.chests.iter().any(|ch| ch.at == s.at)),
                ("sign", d.signs.iter().any(|sg| sg.at == s.at)),
                ("trigger", d.triggers.iter().any(|tr| tr.at.contains(&s.at))),
                ("lever", d.levers.iter().any(|l| l.at == s.at)),
                ("secret", d.secrets.iter().any(|sc| sc.at == s.at)),
                (
                    "patch",
                    d.patches.iter().any(|p| p.at == s.at)
                        || m.sets.iter().flatten().any(|(at, _)| *at == s.at),
                ),
            ];
            for (what, there) in taken {
                if there {
                    err(format!("{here}: a {what} is there"));
                }
            }
            if !c.walk_at(|x, y| m.tile_at(x, y), x, y + 1) {
                err(format!("{here}: the cell below is not walkable"));
            }
            if let Some((door, town)) = towns
                .iter()
                .min_by(|a, b| dist(a.0, s.at).total_cmp(&dist(b.0, s.at)))
                && dist(*door, s.at) < f64::from(self.town_apart)
            {
                err(format!(
                    "{here}: {} tiles from town {town} (town_apart {})",
                    dist(*door, s.at).floor() as i32,
                    self.town_apart
                ));
            }
            if !spots
                .iter()
                .any(|o| dist(o.at, s.at) >= f64::from(self.apart))
            {
                err(format!(
                    "{here} has no other spot at least {} tiles away",
                    self.apart
                ));
            }
        }
    }
}

/// Tiles between two cells as the crow flies.
pub fn dist(a: (i32, i32), b: (i32, i32)) -> f64 {
    f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_days_turn_at_dawn_and_at_dusk() {
        let at = |day: u64, h: u64, m: u64| half_day((day - 1) * 24 * 60 + h * 60 + m);
        assert_eq!(at(1, 0, 0), 0, "before the first dawn");
        assert_eq!(at(1, 5, 0), 0);
        assert_eq!(at(1, 17, 59), 0);
        assert_eq!(at(1, 18, 0), 1);
        assert_eq!(at(2, 4, 59), 1);
        assert_eq!(at(2, 5, 0), 2);
        assert_eq!(at(3, 18, 0), 5);
    }
}
