//! Adaptive bosses: bounded tactical adaptation to what the party keeps doing.
//!
//! The tracker counts the party's habits during one battle (elements used, who heals, how often
//! they defend, physical attacks). Before each round a boss may adopt at most one counter, each
//! with an explicit rule, a duration and a cooldown, and always announced in the log so the
//! player can read it and change tactics. The boss never sees the commands chosen for the
//! round it is reacting in.

use super::{Battle, Ev, Side};
use crate::content::{BuffStat, Content, Element};
use crate::lang::trf;
use std::collections::BTreeMap;

const WARD_AFTER: u32 = 3;
const HEALER_AFTER: u32 = 2;
const DEFEND_AFTER: u32 = 3;
const PHYSICAL_AFTER: u32 = 5;
const DURATION: u32 = 3;
const COOLDOWN: u32 = 4;

#[derive(Clone, Debug, Default)]
pub struct Tracker {
    pub elements: BTreeMap<Element, u32>,
    pub heals: BTreeMap<usize, u32>,
    pub defends: u32,
    pub physical: u32,
    pub targets: BTreeMap<usize, u32>,
    /// Active counters: element wards on a unit, (unit, element) -> rounds left.
    pub wards: BTreeMap<(usize, Element), u32>,
    /// (boss, party member) -> rounds left.
    pub focus: BTreeMap<usize, (usize, u32)>,
    pub pierce_next: bool,
    pub cooldown: u32,
    pub log: Vec<String>,
}

impl Tracker {
    pub fn note_element(&mut self, _actor: usize, el: Element, side: Side) {
        if side == Side::Party && el != Element::None {
            *self.elements.entry(el).or_insert(0) += 1;
        }
    }
    pub fn note_heal(&mut self, actor: usize, side: Side) {
        if side == Side::Party {
            *self.heals.entry(actor).or_insert(0) += 1;
        }
    }
    pub fn note_defend(&mut self, _actor: usize, side: Side) {
        if side == Side::Party {
            self.defends += 1;
        }
    }
    pub fn note_attack(&mut self, _actor: usize, target: usize, side: Side) {
        if side == Side::Party {
            self.physical += 1;
            *self.targets.entry(target).or_insert(0) += 1;
        }
    }
    pub fn wards(&self, unit: usize, el: Element) -> bool {
        self.wards.contains_key(&(unit, el))
    }
    pub fn focus_target(&self, boss: usize) -> Option<usize> {
        self.focus.get(&boss).map(|(t, _)| *t)
    }
    pub fn tick(&mut self) {
        self.wards.retain(|_, n| {
            *n -= 1;
            *n > 0
        });
        self.focus.retain(|_, (_, n)| {
            *n -= 1;
            *n > 0
        });
        self.cooldown = self.cooldown.saturating_sub(1);
        self.pierce_next = false;
    }
}

/// Decide this round's adaptation for every adaptive boss. Returns the telegraph lines.
pub fn plan(b: &mut Battle, _content: &Content) -> Vec<Ev> {
    let mut out = Vec::new();
    if b.adapt.cooldown > 0 {
        return out;
    }
    let bosses: Vec<usize> = (0..b.units.len())
        .filter(|i| b.units[*i].adaptive && b.units[*i].alive())
        .collect();
    for boss in bosses {
        let name = b.units[boss].name.clone();
        // 1. An element the party leans on: ward against it.
        let favourite = b
            .adapt
            .elements
            .iter()
            .filter(|(_, n)| **n >= WARD_AFTER)
            .max_by_key(|(_, n)| **n)
            .map(|(e, _)| *e);
        if let Some(el) = favourite
            && !b.units[boss].immune.contains(&el)
            && !b.units[boss].resist.contains(&el)
            && !b.adapt.wards(boss, el)
        {
            b.adapt.wards.insert((boss, el), DURATION);
            b.adapt.elements.insert(el, 0);
            b.adapt.cooldown = COOLDOWN;
            let line = trf(
                "{name}'s glyphs flare and harden against {element}!",
                &[("name", &name), ("element", el.label())],
            );
            b.adapt.log.push(line.clone());
            out.push(Ev::Note(line));
            continue;
        }
        // 2. A dedicated healer: fix on them for a few rounds.
        let healer = b
            .adapt
            .heals
            .iter()
            .filter(|(_, n)| **n >= HEALER_AFTER)
            .max_by_key(|(_, n)| **n)
            .map(|(u, _)| *u);
        if let Some(h) = healer
            && b.units[h].alive()
        {
            b.adapt.focus.insert(boss, (h, DURATION));
            b.adapt.heals.insert(h, 0);
            b.adapt.cooldown = COOLDOWN;
            let line = trf(
                "{name}'s eye turns toward {target}.",
                &[("name", &name), ("target", &b.units[h].name)],
            );
            b.adapt.log.push(line.clone());
            out.push(Ev::Note(line));
            continue;
        }
        // 3. Turtling: the next strikes pierce guards.
        if b.adapt.defends >= DEFEND_AFTER {
            b.adapt.defends = 0;
            b.adapt.cooldown = COOLDOWN;
            b.adapt.pierce_next = true;
            let line = trf(
                "{name} grinds its plates into a wedge, ready to break any guard.",
                &[("name", &name)],
            );
            b.adapt.log.push(line.clone());
            out.push(Ev::Note(line));
            continue;
        }
        // 4. Lots of weapon hits: harden.
        if b.adapt.physical >= PHYSICAL_AFTER && b.units[boss].stage(BuffStat::Defense) < 1 {
            b.adapt.physical = 0;
            b.adapt.cooldown = COOLDOWN;
            b.units[boss]
                .stages
                .insert(BuffStat::Defense, (1, DURATION));
            let line = trf(
                "{name} locks its stone tablets together.",
                &[("name", &name)],
            );
            b.adapt.log.push(line.clone());
            out.push(Ev::Note(line));
            out.push(Ev::Buff {
                target: boss,
                stat: BuffStat::Defense,
                stages: 1,
            });
        }
    }
    out
}
