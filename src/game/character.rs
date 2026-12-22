//! Party members: attributes, equipment, derived battle stats, levels.

use crate::content::{Attr, ClassDef, Content, ItemKind, Slot, Stats, Status};
use crate::lang::{tr, trf};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    pub slots: BTreeMap<String, String>,
}

impl Equipment {
    fn key(slot: Slot) -> &'static str {
        match slot {
            Slot::Weapon => "weapon",
            Slot::Body => "body",
            Slot::Head => "head",
            Slot::Shield => "shield",
            Slot::Accessory => "accessory",
        }
    }
    pub fn get(&self, slot: Slot) -> Option<&str> {
        self.slots.get(Self::key(slot)).map(String::as_str)
    }
    pub fn set(&mut self, slot: Slot, item: Option<String>) -> Option<String> {
        match item {
            Some(i) => self.slots.insert(Self::key(slot).to_string(), i),
            None => self.slots.remove(Self::key(slot)),
        }
    }
    pub fn items(&self) -> impl Iterator<Item = &str> {
        self.slots.values().map(String::as_str)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub id: String,
    pub name: String,
    pub class: String,
    pub sprite: String,
    #[serde(default)]
    pub recolor: Vec<(char, char)>,
    pub level: u32,
    pub xp: u64,
    /// Attributes without equipment.
    pub base: Stats,
    pub hp: i32,
    pub mp: i32,
    pub equipment: Equipment,
    /// Statuses that last outside battle (poison).
    #[serde(default)]
    pub statuses: Vec<Status>,
    #[serde(default)]
    pub skills: Vec<String>,
}

/// Battle-ready numbers derived from class, level, attributes and gear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Derived {
    pub stats: Stats,
    pub max_hp: i32,
    pub max_mp: i32,
    pub attack: i32,
    pub defense: i32,
    pub magic: i32,
    pub spirit: i32,
    pub speed: i32,
    pub crit: f64,
    pub accuracy: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelUp {
    pub level: u32,
    pub gains: Stats,
    pub hp: i32,
    pub mp: i32,
    pub skills: Vec<String>,
}

impl Character {
    pub fn new(
        id: &str,
        name: &str,
        class: &ClassDef,
        sprite: &str,
        base: Stats,
        content: &Content,
    ) -> Character {
        let mut c = Character {
            id: id.into(),
            name: name.into(),
            class: class.id.clone(),
            sprite: sprite.into(),
            recolor: Vec::new(),
            level: 1,
            xp: 0,
            base,
            hp: 1,
            mp: 0,
            equipment: Equipment::default(),
            statuses: Vec::new(),
            skills: class
                .skills
                .iter()
                .filter(|l| l.level <= 1)
                .map(|l| l.skill.clone())
                .collect(),
        };
        for g in &class.starting_gear {
            if let Some(slot) = content.items.get(g).and_then(|i| i.slot) {
                c.equipment.set(slot, Some(g.clone()));
            }
        }
        c.restore(content);
        c
    }

    pub fn class_def<'a>(&self, content: &'a Content) -> &'a ClassDef {
        content.class(&self.class).expect("validated class")
    }

    pub fn alive(&self) -> bool {
        self.hp > 0
    }

    pub fn derive(&self, content: &Content) -> Derived {
        let f = &content.formulas;
        let class = self.class_def(content);
        let mut stats = self.base;
        let (mut atk, mut def, mut mag, mut crit, mut acc) = (0, 0, 0, 0.0, 0.0);
        for id in self.equipment.items() {
            if let Some(item) = content.items.get(id) {
                stats = stats + item.bonus;
                atk += item.attack;
                def += item.defense;
                mag += item.magic;
                crit += item.crit;
                acc += item.accuracy;
            }
        }
        let lv = (self.level.max(1) - 1) as f32;
        let max_hp =
            (class.hp.base + class.hp.per_level * lv) as f64 + f64::from(stats.con) * f.hp_per_con;
        let caster = class.mp.base > 0.0 || class.mp.per_level > 0.0;
        let max_mp = if caster {
            (class.mp.base + class.mp.per_level * lv) as f64
                + f64::from(stats.wis) * f.mp_per_wis
                + f64::from(stats.int) * f.mp_per_int
        } else {
            0.0
        };
        Derived {
            stats,
            max_hp: max_hp.round().max(1.0) as i32,
            max_mp: max_mp.round().max(0.0) as i32,
            attack: stats.str + atk,
            defense: (f64::from(stats.con) * f.defense_per_con).round() as i32 + def,
            magic: stats.int + mag,
            spirit: stats.wis,
            speed: (f64::from(stats.dex) * f.speed_per_dex).round() as i32,
            crit,
            accuracy: acc,
        }
    }

    /// Full HP and MP, statuses cleared.
    pub fn restore(&mut self, content: &Content) {
        let d = self.derive(content);
        self.hp = d.max_hp;
        self.mp = d.max_mp;
        self.statuses.clear();
    }

    /// HP the gear it wears mends every `REGEN_STEPS` steps on the map.
    pub fn regen(&self, content: &Content) -> i32 {
        self.equipment
            .items()
            .filter_map(|i| content.items.get(i))
            .map(|i| i.regen)
            .sum()
    }

    /// Keep HP/MP within the current maximums (after changing gear).
    pub fn clamp(&mut self, content: &Content) {
        let d = self.derive(content);
        self.hp = self.hp.min(d.max_hp);
        self.mp = self.mp.min(d.max_mp).max(0);
    }

    pub fn xp_to_next(&self, content: &Content) -> Option<u64> {
        let f = &content.formulas;
        (self.level < f.max_level).then(|| f.xp_for_level(self.level + 1).saturating_sub(self.xp))
    }

    /// Add XP and apply any level ups. Growth is the class average with a random rounding of
    /// the fraction, so two playthroughs differ a little but never wildly.
    pub fn gain_xp(&mut self, amount: u64, content: &Content, rng: &mut Rng) -> Vec<LevelUp> {
        let f = &content.formulas;
        self.xp += amount;
        let mut ups = Vec::new();
        while self.level < f.max_level && self.xp >= f.xp_for_level(self.level + 1) {
            let before = self.derive(content);
            self.level += 1;
            let class = self.class_def(content);
            let mut gains = Stats::default();
            for attr in Attr::ALL {
                let g = class.growth.get(attr);
                let whole = g.floor();
                let extra = if rng.chance(f64::from(g - whole)) {
                    1
                } else {
                    0
                };
                let n = whole as i32 + extra;
                *gains.get_mut(attr) += n;
                *self.base.get_mut(attr) += n;
            }
            let new_skills: Vec<String> = class
                .skills
                .iter()
                .filter(|l| l.level == self.level && !self.skills.contains(&l.skill))
                .map(|l| l.skill.clone())
                .collect();
            self.skills.extend(new_skills.iter().cloned());
            let after = self.derive(content);
            let hp = after.max_hp - before.max_hp;
            let mp = after.max_mp - before.max_mp;
            if self.alive() {
                self.hp += hp.max(0);
            }
            self.mp += mp.max(0);
            ups.push(LevelUp {
                level: self.level,
                gains,
                hp,
                mp,
                skills: new_skills,
            });
        }
        ups
    }

    /// Why this character cannot use an item as equipment, or None if they can.
    pub fn cannot_equip(&self, item_id: &str, content: &Content) -> Option<String> {
        let item = content.items.get(item_id)?;
        let class = self.class_def(content);
        let kind = item.class.as_deref().unwrap_or("");
        match item.kind {
            ItemKind::Weapon => {
                if !class.weapons.iter().any(|w| w == kind) {
                    return Some(trf(
                        "{class}s can't use a {kind}",
                        &[("class", &class.name), ("kind", gear_word(kind))],
                    ));
                }
            }
            ItemKind::Armor => {
                if kind != "any" && !class.armor.iter().any(|a| a == kind) {
                    return Some(trf(
                        "{class}s don't wear {kind}",
                        &[("class", &class.name), ("kind", gear_word(kind))],
                    ));
                }
            }
            _ => return Some(tr("That isn't equipment").into()),
        }
        for attr in Attr::ALL {
            let need = item.requires.get(attr);
            if need > 0 && self.base.get(attr) < need {
                return Some(trf(
                    "Needs {attr} {n}",
                    &[("attr", attr.short()), ("n", &need.to_string())],
                ));
            }
        }
        None
    }

    /// Spells this character can cast now: class rune access, runes the party has found,
    /// and level.
    pub fn spells<'a>(
        &self,
        content: &'a Content,
        known_runes: &std::collections::BTreeSet<String>,
    ) -> Vec<&'a crate::content::SkillDef> {
        let class = self.class_def(content);
        let mut list: Vec<_> = content
            .skills
            .values()
            .filter(|s| {
                !s.runes.is_empty()
                    && s.level <= self.level
                    && s.runes
                        .iter()
                        .all(|r| class.runes.contains(r) && known_runes.contains(r))
            })
            .collect();
        list.sort_by_key(|s| (s.level, s.mp, s.id.clone()));
        list
    }
}
/// A kind of weapon or armour (`sword`, `heavy`) as the player reads it.
fn gear_word(kind: &str) -> &str {
    match kind {
        "axe" => tr("axe"),
        "bow" => tr("bow"),
        "dagger" => tr("dagger"),
        "fist" => tr("fist"),
        "mace" => tr("mace"),
        "spear" => tr("spear"),
        "staff" => tr("staff"),
        "sword" => tr("sword"),
        "cloth" => tr("cloth"),
        "light" => tr("light armour"),
        "heavy" => tr("heavy armour"),
        "shield" => tr("shields"),
        _ => kind,
    }
}
