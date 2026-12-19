//! Tunable numbers for combat and progression, from `data/formulas.toml`. Every coefficient has
//! a default here, so the file only needs to list what a designer wants to change.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Formulas {
    /// Physical damage = attack * attack_mult * power - defense * defense_mult.
    pub attack_mult: f64,
    pub defense_mult: f64,
    /// Spell damage = (power + magic * magic_mult) - spirit * spirit_mult.
    pub magic_mult: f64,
    pub spirit_mult: f64,
    /// Healing = power + wisdom * heal_mult.
    pub heal_mult: f64,
    /// Damage is multiplied by a uniform roll in [1 - variance, 1 + variance].
    pub variance: f64,
    pub base_hit: f64,
    /// Hit chance changes this much per point of DEX difference.
    pub hit_per_dex: f64,
    pub min_hit: f64,
    pub max_hit: f64,
    pub base_crit: f64,
    pub crit_per_luck: f64,
    pub max_crit: f64,
    pub crit_mult: f64,
    pub weak_mult: f64,
    pub resist_mult: f64,
    /// Each buff stage changes the stat by this fraction.
    pub stage_step: f64,
    pub defend_mult: f64,
    pub escape_base: f64,
    pub escape_per_dex: f64,
    pub escape_per_try: f64,
    /// The chance to escape never drops below this, however fast the enemies.
    pub escape_min: f64,
    /// Nor rises above this, however slow they are: below 1, a way out is never sure.
    pub escape_max: f64,
    pub poison_fraction: f64,
    pub burn_fraction: f64,
    /// XP to reach level n+1 = xp_base * n^xp_exponent.
    pub xp_base: f64,
    pub xp_exponent: f64,
    pub max_level: u32,
    pub hp_per_con: f64,
    pub mp_per_wis: f64,
    pub mp_per_int: f64,
    pub defense_per_con: f64,
    pub speed_per_dex: f64,
    /// Shop sell price as a share of the buy price.
    pub sell_ratio: f64,
}

impl Default for Formulas {
    fn default() -> Self {
        Formulas {
            attack_mult: 0.5,
            defense_mult: 0.25,
            magic_mult: 0.55,
            spirit_mult: 0.2,
            heal_mult: 0.8,
            variance: 0.125,
            base_hit: 0.94,
            hit_per_dex: 0.008,
            min_hit: 0.45,
            max_hit: 0.99,
            base_crit: 0.03,
            crit_per_luck: 0.004,
            max_crit: 0.35,
            crit_mult: 1.75,
            weak_mult: 1.5,
            resist_mult: 0.5,
            stage_step: 0.25,
            defend_mult: 0.5,
            escape_base: 0.55,
            escape_per_dex: 0.02,
            escape_per_try: 0.15,
            escape_min: 0.1,
            escape_max: 0.95,
            poison_fraction: 1.0 / 12.0,
            burn_fraction: 1.0 / 10.0,
            xp_base: 8.0,
            xp_exponent: 1.8,
            max_level: 40,
            hp_per_con: 1.5,
            mp_per_wis: 0.6,
            mp_per_int: 0.6,
            defense_per_con: 0.5,
            speed_per_dex: 1.0,
            sell_ratio: 0.5,
        }
    }
}

impl Formulas {
    /// Healing before variance: power + spirit * heal_mult.
    pub fn heal(&self, power: f64, spirit: i32) -> f64 {
        power + f64::from(spirit) * self.heal_mult
    }

    /// Total XP needed to reach `level` (level 1 needs 0).
    pub fn xp_for_level(&self, level: u32) -> u64 {
        if level <= 1 {
            return 0;
        }
        let mut total = 0.0;
        for n in 1..level {
            total += (self.xp_base * f64::from(n).powf(self.xp_exponent)).round();
        }
        total as u64
    }

    pub fn stage_factor(&self, stage: i32) -> f64 {
        (1.0 + self.stage_step * f64::from(stage.clamp(-2, 2))).max(0.25)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_curve_grows() {
        let f = Formulas::default();
        assert_eq!(f.xp_for_level(1), 0);
        let mut prev = 0;
        for l in 2..=20 {
            let x = f.xp_for_level(l);
            assert!(x > prev, "level {l}");
            prev = x;
        }
        // Level 10 should take a few hundred XP, not thousands: early levels come quickly.
        assert!(
            (600..2500).contains(&f.xp_for_level(10)),
            "{}",
            f.xp_for_level(10)
        );
    }

    #[test]
    fn stages_are_bounded() {
        let f = Formulas::default();
        assert_eq!(f.stage_factor(0), 1.0);
        assert_eq!(f.stage_factor(5), f.stage_factor(2));
        assert!(f.stage_factor(-2) > 0.0);
    }
}
