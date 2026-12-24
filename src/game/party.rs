//! Party rules outside battle: items and healing spells used from the menu, equipment,
//! formation, inns, chapels and what happens after a wipe. The menus call these; they never
//! change the state themselves.

use super::state::{GameState, PARTY_SIZE, Request};
use crate::content::{Content, ItemKind, SkillKind, Slot, Status, Target};
use crate::events::EventKind;
use crate::lang::{tr, trf};

/// What the menu should say after an action.
pub type Outcome = Result<String, String>;

/// Steps on the map between two mendings by gear that mends as its bearer walks (an item's
/// `regen`): with rootheart's 2, about 25 HP every hundred steps, enough to matter on a long
/// road and too slow to stand in for an inn.
pub const REGEN_STEPS: u64 = 8;

impl GameState {
    /// The party took a step on the map: every `REGEN_STEPS` steps, each member still
    /// standing mends what its gear mends, up to its maximum. The fallen stay down.
    pub fn mend_walking(&mut self, content: &Content) {
        if self.steps == 0 || !self.steps.is_multiple_of(REGEN_STEPS) {
            return;
        }
        for c in self.party.iter_mut().filter(|c| c.alive()) {
            let regen = c.regen(content);
            if regen > 0 {
                c.hp = (c.hp + regen).min(c.derive(content).max_hp);
            }
        }
    }

    /// Use a consumable outside battle on a party member (or the whole party for `all` items).
    pub fn use_item(&mut self, item: &str, target: &str, content: &Content) -> Outcome {
        let def = content.item(item);
        let Some(u) = def.use_effect.clone() else {
            return Err(trf("{item} can't be used.", &[("item", &def.name)]));
        };
        if self.count(item) == 0 {
            return Err(trf("You have no {item} left.", &[("item", &def.name)]));
        }
        if u.battle_only || u.damage > 0 || u.escape {
            return Err(trf("{item} is for battle.", &[("item", &def.name)]));
        }
        if u.warp_home {
            let (map, x, y) = self.last_inn.clone();
            self.take_item(item, 1);
            self.map = map;
            self.x = x;
            self.y = y;
            return Ok(trf(
                "The {item} glows. You are back where you last rested.",
                &[("item", &def.name)],
            ));
        }
        if u.repel() > 0 {
            self.take_item(item, 1);
            self.repel_steps = self.repel_steps.max(u.repel());
            return Ok(trf(
                "The {item} keeps the monsters away for {steps} steps.",
                &[
                    ("item", &def.name),
                    ("steps", &self.repel_steps.to_string()),
                ],
            ));
        }
        let ids: Vec<String> = if u.all {
            self.active.clone()
        } else {
            vec![target.to_string()]
        };
        let mut lines = Vec::new();
        for id in &ids {
            let Some(c) = self.party.iter_mut().find(|c| &c.id == id) else {
                continue;
            };
            let d = c.derive(content);
            if u.revive > 0.0 {
                if c.hp == 0 {
                    c.hp = ((f64::from(d.max_hp) * u.revive).round() as i32).max(1);
                    lines.push(trf("{name} is back on their feet.", &[("name", &c.name)]));
                }
                continue;
            }
            if !c.alive() {
                continue;
            }
            if u.heal_hp > 0 && c.hp < d.max_hp {
                let h = u.heal_hp.min(d.max_hp - c.hp);
                c.hp += h;
                lines.push(trf(
                    "{name} recovers {amount} {what}.",
                    &[
                        ("name", &c.name),
                        ("amount", &h.to_string()),
                        ("what", tr("HP")),
                    ],
                ));
            }
            if u.heal_mp > 0 && c.mp < d.max_mp {
                let h = u.heal_mp.min(d.max_mp - c.mp);
                c.mp += h;
                lines.push(trf(
                    "{name} recovers {amount} {what}.",
                    &[
                        ("name", &c.name),
                        ("amount", &h.to_string()),
                        ("what", tr("MP")),
                    ],
                ));
            }
            let before = c.statuses.len();
            c.statuses.retain(|s| !u.cures.contains(s));
            if c.statuses.len() < before {
                lines.push(trf("{name} feels better.", &[("name", &c.name)]));
            }
        }
        if lines.is_empty() {
            return Err(tr("It would have no effect.").into());
        }
        self.take_item(item, 1);
        Ok(lines.join(" "))
    }

    /// Cast a healing, curing or reviving skill from the menu.
    pub fn cast_field(
        &mut self,
        caster: &str,
        skill: &str,
        target: &str,
        content: &Content,
    ) -> Outcome {
        let s = content.skill(skill);
        if !matches!(
            s.kind,
            SkillKind::Heal | SkillKind::Revive | SkillKind::Cure
        ) {
            return Err(trf(
                "{skill} can only be used in battle.",
                &[("skill", &s.name)],
            ));
        }
        let Some(c) = self.member(caster) else {
            return Err(tr("Nobody to cast it.").into());
        };
        if !c.alive() {
            return Err(trf(
                "{name} can't do anything right now.",
                &[("name", &c.name)],
            ));
        }
        if c.mp < s.mp {
            return Err(trf("{name} doesn't have enough MP.", &[("name", &c.name)]));
        }
        let spirit = c.derive(content).spirit;
        let ids: Vec<String> = match s.target {
            Target::AllAllies => self.active.clone(),
            Target::SelfOnly => vec![caster.to_string()],
            _ => vec![target.to_string()],
        };
        let mut lines = Vec::new();
        let spread = if ids.len() > 1 { 0.7 } else { 1.0 };
        for id in &ids {
            let Some(t) = self.party.iter_mut().find(|c| &c.id == id) else {
                continue;
            };
            let d = t.derive(content);
            match s.kind {
                SkillKind::Heal if t.alive() && t.hp < d.max_hp => {
                    let amount = (content.formulas.heal(s.power, spirit) * spread).round() as i32;
                    let h = amount.min(d.max_hp - t.hp);
                    t.hp += h;
                    lines.push(trf(
                        "{name} recovers {amount} {what}.",
                        &[
                            ("name", &t.name),
                            ("amount", &h.to_string()),
                            ("what", tr("HP")),
                        ],
                    ));
                }
                SkillKind::Revive if t.hp == 0 => {
                    t.hp = ((f64::from(d.max_hp) * s.power).round() as i32).max(1);
                    lines.push(trf("{name} is back on their feet.", &[("name", &t.name)]));
                }
                _ => {}
            }
            if t.alive() {
                let before = t.statuses.len();
                t.statuses.retain(|x| !s.cures.contains(x));
                if t.statuses.len() < before {
                    lines.push(trf("{name} feels better.", &[("name", &t.name)]));
                }
            }
        }
        if lines.is_empty() {
            return Err(tr("It would have no effect.").into());
        }
        if let Some(c) = self.member_mut(caster) {
            c.mp -= s.mp;
        }
        Ok(lines.join(" "))
    }

    /// Put an item from the bag on a member, or take off what is in a slot (`item` = None).
    /// The old piece goes back to the bag.
    pub fn equip(
        &mut self,
        member: &str,
        slot: Slot,
        item: Option<&str>,
        content: &Content,
    ) -> Outcome {
        let Some(c) = self.member(member) else {
            return Err(tr("No such party member.").into());
        };
        if let Some(i) = item {
            if let Some(why) = c.cannot_equip(i, content) {
                return Err(why);
            }
            if content.item(i).slot != Some(slot) {
                return Err(tr("That doesn't go there.").into());
            }
            if self.count(i) == 0 {
                return Err(tr("You don't have it.").into());
            }
        }
        let name = c.name.clone();
        if let Some(i) = item {
            self.take_item(i, 1);
        }
        let c = self.member_mut(member).expect("checked above");
        let old = c.equipment.set(slot, item.map(str::to_string));
        c.clamp(content);
        if let Some(o) = &old {
            self.add_item(o, 1);
        }
        Ok(match (item, old) {
            (Some(i), _) => trf(
                "{name} equips the {item}.",
                &[("name", &name), ("item", &content.item(i).name)],
            ),
            (None, Some(o)) => trf(
                "{name} takes off the {item}.",
                &[("name", &name), ("item", &content.item(&o).name)],
            ),
            (None, None) => String::new(),
        })
    }

    /// Whether a companion's `locked_when` holds, so they can't go to the reserve.
    pub fn locked(&self, member: &str, content: &Content) -> bool {
        content
            .companions
            .get(member)
            .is_some_and(|d| !d.locked_when.is_empty() && self.check_all(&d.locked_when, content))
    }

    /// Who makes room in a full line-up for a newcomer whose `locked_when` holds: the last
    /// companion free to go to the reserve, never the hero. None if the newcomer can wait.
    pub(super) fn gives_way(&self, newcomer: &str, content: &Content) -> Option<usize> {
        if !self.locked(newcomer, content) {
            return None;
        }
        let hero = &self.party[0].id;
        self.active
            .iter()
            .rposition(|a| a != hero && !self.locked(a, content))
    }

    /// Why a member can't leave the active line-up, if they can't.
    fn stays_active(&self, member: &str, content: &Content) -> Result<(), String> {
        if member == self.party[0].id {
            return Err(trf(
                "{name} always leads the party.",
                &[("name", &self.party[0].name)],
            ));
        }
        if self.locked(member, content) {
            let name = self.member(member).map_or(member, |c| c.name.as_str());
            return Err(trf("{name} won't leave your side.", &[("name", name)]));
        }
        Ok(())
    }

    /// Move a member between the active line-up and the reserve.
    pub fn toggle_active(&mut self, member: &str, content: &Content) -> Outcome {
        if let Some(pos) = self.active.iter().position(|a| a == member) {
            self.stays_active(member, content)?;
            self.active.remove(pos);
            return Ok(tr("Moved to the reserve.").into());
        }
        if member == self.party[0].id {
            return Err(trf(
                "{name} always leads the party.",
                &[("name", &self.party[0].name)],
            ));
        }
        if self.active.len() >= PARTY_SIZE {
            return Err(trf(
                "Only {n} can travel together.",
                &[("n", &PARTY_SIZE.to_string())],
            ));
        }
        if self.member(member).is_none() {
            return Err(tr("No such party member.").into());
        }
        self.active.push(member.to_string());
        Ok(tr("Joined the line-up.").into())
    }

    /// Put a member of the reserve in place `at` of the active line-up; who stood there goes
    /// to the reserve.
    pub fn replace_active(&mut self, at: usize, member: &str, content: &Content) -> Outcome {
        let Some(inside) = self.active.get(at) else {
            return Err(tr("Nobody there.").into());
        };
        self.stays_active(&inside.clone(), content)?;
        self.active[at] = member.to_string();
        Ok(tr("The line-up changes.").into())
    }

    /// Swap two places in the active line-up (the leader stays first).
    pub fn swap_active(&mut self, a: usize, b: usize) -> Outcome {
        if a == 0 || b == 0 {
            return Err(trf(
                "{name} always leads the party.",
                &[("name", &self.party[0].name)],
            ));
        }
        if a >= self.active.len() || b >= self.active.len() {
            return Err(tr("Nobody there.").into());
        }
        self.active.swap(a, b);
        Ok(tr("The marching order changes.").into())
    }

    /// Rest at an inn: pay, heal everyone, wake up the next morning.
    pub fn rest(&mut self, price: u32, at: (String, i32, i32), content: &Content) -> Outcome {
        if self.gold < price {
            return Err(tr("You can't afford a room.").into());
        }
        self.gold -= price;
        for c in &mut self.party {
            c.restore(content);
        }
        self.time.advance_to_hour(6);
        self.emit(EventKind::Rested { map: at.0.clone() });
        self.last_inn = at;
        Ok(tr("You sleep soundly. Everyone wakes rested and whole.").into())
    }

    /// What a chapel asks to bring fallen members back and cure poison.
    pub fn chapel_cost(&self, price_per_level: u32) -> u32 {
        self.party
            .iter()
            .filter(|c| !c.alive())
            .map(|c| c.level * price_per_level)
            .sum::<u32>()
            + self
                .party
                .iter()
                .filter(|c| c.alive() && c.statuses.contains(&Status::Poison))
                .count() as u32
                * price_per_level
    }

    pub fn chapel(&mut self, price_per_level: u32, content: &Content) -> Outcome {
        let cost = self.chapel_cost(price_per_level);
        if cost == 0 {
            return Err(tr("Nobody here needs tending.").into());
        }
        if self.gold < cost {
            return Err(trf(
                "The offering is {cost} gold, and you are short.",
                &[("cost", &cost.to_string())],
            ));
        }
        self.gold -= cost;
        for c in &mut self.party {
            if c.hp == 0 {
                c.hp = (c.derive(content).max_hp / 2).max(1);
            }
            c.statuses.retain(|s| *s != Status::Poison);
        }
        Ok(tr("The hot spring does its work. Everyone stands whole again.").into())
    }

    /// After the whole party falls: wake at the last inn with half the gold.
    pub fn wake_after_defeat(&mut self, content: &Content) -> String {
        let lost = self.gold / 2;
        self.gold -= lost;
        self.emit(EventKind::PartyDefeated);
        for c in &mut self.party {
            c.restore(content);
        }
        let (map, x, y) = self.last_inn.clone();
        self.map = map;
        self.x = x;
        self.y = y;
        self.encounter_meter = 0.0;
        // While the story holds the clock still, the night of the defeat does not pass.
        if self.clock_runs(content) {
            self.time.advance(8 * 60);
        }
        // The gold lost is told only when there was some to lose.
        if lost == 0 {
            return tr("You wake up where you last rested.").into();
        }
        trf(
            "You wake up where you last rested. {lost} gold is gone.",
            &[("lost", &lost.to_string())],
        )
    }

    /// Buy `qty` of an item at the shop's price; returns how many were bought.
    pub fn buy(&mut self, shop: &str, item: &str, qty: u32, content: &Content) -> Outcome {
        let def = content.item(item);
        let each = self.shop_prices(shop, content).buy_price(def.price);
        if self.gold < each * qty {
            return Err(tr("You can't afford that.").into());
        }
        let fit = self.add_item(item, qty);
        if fit == 0 {
            return Err(tr("Your bag can't hold any more of those.").into());
        }
        let price = each * fit;
        self.gold -= price;
        self.emit(EventKind::ItemPurchased {
            item: item.to_string(),
            price,
        });
        Ok(trf(
            "Bought {item} x{n}. Thank you kindly!",
            &[("item", &def.name), ("n", &fit.to_string())],
        ))
    }

    /// Sell up to `qty` for what the shop pays (about half the list price). Key items and
    /// collectibles can't be sold.
    pub fn sell(&mut self, shop: &str, item: &str, qty: u32, content: &Content) -> Outcome {
        let def = content.item(item);
        if def.price == 0 || matches!(def.kind, ItemKind::Key | ItemKind::Collectible) {
            return Err(trf(
                "Nobody here would buy the {item}.",
                &[("item", &def.name)],
            ));
        }
        let n = qty.min(self.count(item));
        if n == 0 {
            return Err(tr("You don't have any.").into());
        }
        self.take_item(item, n);
        let price = self.shop_prices(shop, content).sell_price(def.price) * n;
        self.gold = self.gold.saturating_add(price);
        self.emit(EventKind::ItemSold {
            item: item.to_string(),
            price,
        });
        Ok(trf(
            "Sold {item} x{n} for {price} gold.",
            &[
                ("item", &def.name),
                ("n", &n.to_string()),
                ("price", &price.to_string()),
            ],
        ))
    }

    /// Open a chest once: its item and gold go to the party. Returns the requests of the
    /// resulting actions (none today) for symmetry with other actions.
    pub fn open_chest(
        &mut self,
        id: &str,
        item: Option<&str>,
        gold: u32,
        content: &Content,
    ) -> Option<Vec<Request>> {
        if !self.chests.insert(id.to_string()) {
            return None;
        }
        let mut actions = Vec::new();
        if let Some(i) = item {
            actions.push(format!("give:{i}"));
        }
        if gold > 0 {
            actions.push(format!("gold:{gold}"));
        }
        self.emit(EventKind::ChestOpened(id.to_string()));
        Some(self.apply_all(&actions, content))
    }

    /// Count a sighting for the bestiary.
    pub fn saw_enemy(&mut self, enemy: &str) {
        let minute = self.time.0;
        let e = self.bestiary.entry(enemy.to_string()).or_default();
        if e.seen == 0 {
            e.first_seen = minute;
        }
        e.seen += 1;
    }

    /// After a win the party knows what the creature is weak to and shrugs off.
    pub fn study_enemy(&mut self, enemy: &str, content: &Content) {
        let def = content.enemy(enemy);
        let e = self.bestiary.entry(enemy.to_string()).or_default();
        e.weaknesses.extend(def.weak.iter().copied());
        e.resistances.extend(def.resist.iter().copied());
        e.resistances.extend(def.immune.iter().copied());
    }

    /// Items that fit a slot and that this member could wear, from the bag.
    pub fn equippable(&self, member: &str, slot: Slot, content: &Content) -> Vec<String> {
        let Some(c) = self.member(member) else {
            return Vec::new();
        };
        self.inventory
            .keys()
            .filter(|i| {
                let d = content.item(i);
                matches!(d.kind, ItemKind::Weapon | ItemKind::Armor)
                    && d.slot == Some(slot)
                    && c.cannot_equip(i, content).is_none()
            })
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::combat::tests::fixture;
    use crate::content::Slot;
    use crate::game::{Character, GameState};

    fn game() -> (GameState, crate::content::Content) {
        let (content, _) = fixture();
        let class = content.class("fighter").unwrap().clone();
        let hero = Character::new("hero", "Ada", &class, "hero", class.base, &content);
        (GameState::new(7, hero, &content), content)
    }

    #[test]
    fn herbs_heal_and_are_spent() {
        let (mut g, content) = game();
        g.add_item("herb", 2);
        assert!(g.use_item("herb", "hero", &content).is_err(), "full HP");
        g.party[0].hp = 1;
        let msg = g.use_item("herb", "hero", &content).unwrap();
        assert!(msg.contains("recovers"));
        assert_eq!(g.count("herb"), 1);
    }

    #[test]
    fn equipping_swaps_with_the_bag() {
        let (mut g, content) = game();
        let before = g.party[0].equipment.get(Slot::Weapon).map(str::to_string);
        g.add_item("sword", 1);
        g.equip("hero", Slot::Weapon, Some("sword"), &content)
            .unwrap();
        assert_eq!(g.party[0].equipment.get(Slot::Weapon), Some("sword"));
        if let Some(b) = before {
            assert_eq!(g.count(&b), 1);
        }
        let in_bag = g.count("sword");
        g.equip("hero", Slot::Weapon, None, &content).unwrap();
        assert_eq!(g.count("sword"), in_bag + 1);
        assert_eq!(g.party[0].equipment.get(Slot::Weapon), None);
        assert!(
            g.equip("hero", Slot::Body, Some("sword"), &content)
                .is_err()
        );
    }

    #[test]
    fn defeat_costs_half_the_gold_and_heals() {
        let (mut g, content) = game();
        g.gold = 101;
        g.party[0].hp = 0;
        g.wake_after_defeat(&content);
        assert_eq!(g.gold, 51);
        assert!(g.party[0].alive());
        assert_eq!(g.map, g.last_inn.0);
    }

    #[test]
    fn a_defeat_tells_of_gold_only_when_some_is_lost() {
        let (mut g, content) = game();
        g.gold = 1;
        let said = g.wake_after_defeat(&content);
        assert_eq!(g.gold, 1, "half of one is nothing");
        assert_eq!(said, "You wake up where you last rested.");
        g.gold = 10;
        let said = g.wake_after_defeat(&content);
        assert_eq!(said, "You wake up where you last rested. 5 gold is gone.");
    }

    #[test]
    fn inn_and_chapel() {
        let (mut g, content) = game();
        g.gold = 30;
        g.party[0].hp = 0;
        assert_eq!(g.chapel_cost(5), 5);
        g.chapel(5, &content).unwrap();
        assert!(g.party[0].alive());
        assert_eq!(g.gold, 25);
        assert!(g.rest(100, ("x".into(), 1, 1), &content).is_err());
        g.rest(10, ("x".into(), 1, 1), &content).unwrap();
        assert_eq!(g.gold, 15);
        assert_eq!(g.time.hour(), 6);
        assert_eq!(g.last_inn.0, "x");
    }
}
