//! Factions, regional events and the economy they drive.
//!
//! Once per game day each faction gains and spends stores, trades with its friends and its
//! strength follows its stores. Then at most one regional event may start (see
//! `data/events.toml`). While an event lasts it can make battles more frequent on the
//! faction's land and goods dearer or cheaper in its shops. What the player does moves how
//! each faction regards the party (its standing), and that changes prices too. Defeating a
//! warband's leader breaks the warband up.
//!
//! Everything is rule-based and deterministic for a given seed and order of days and events.
//! The model may talk about it; it never changes it.

use super::WorldState;
use crate::content::{Content, FactionDef, WorldEventDef};
use crate::lang::tr;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FactionState {
    /// Stores, 0 to 100.
    pub resources: i32,
    /// People who can fight or stand guard, 0 to 100.
    pub strength: i32,
    /// How the faction regards the party, -100 to 100.
    pub standing: i32,
    /// Broken up for good (its leader fell).
    pub broken: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveEvent {
    pub id: String,
    /// The first day it is over.
    pub until: u64,
}

/// At most this many regional events at once, so the world stays easy to follow.
const MAX_EVENTS: usize = 3;

impl FactionState {
    pub fn new(def: &FactionDef) -> FactionState {
        FactionState {
            resources: def.resources,
            strength: def.strength,
            standing: 0,
            broken: false,
        }
    }

    /// One word for the menu.
    pub fn condition(&self) -> &'static str {
        match self.resources {
            _ if self.broken => tr("scattered"),
            r if r < 25 => tr("struggling"),
            r if r > 75 => tr("thriving"),
            _ => tr("steady"),
        }
    }

    /// How the faction regards the party, in a word.
    pub fn regard(&self) -> &'static str {
        match self.standing {
            s if s >= 20 => tr("honoured"),
            s if s >= 10 => tr("friendly"),
            s if s >= 5 => tr("welcoming"),
            s if s > -5 => tr("neutral"),
            s if s > -20 => tr("wary"),
            _ => tr("hostile"),
        }
    }
}

/// Buy and sell multipliers for a shop, from the keeper's faction, and the share of the list
/// price a shop pays (`formulas.sell_ratio`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prices {
    pub buy: f64,
    pub sell: f64,
    pub ratio: f64,
}

impl Prices {
    /// List prices with the default share for selling.
    pub const LIST: Prices = Prices {
        buy: 1.0,
        sell: 1.0,
        ratio: 0.5,
    };

    /// List prices, selling at the content's share.
    pub fn list(content: &Content) -> Prices {
        Prices {
            ratio: content.formulas.sell_ratio,
            ..Prices::LIST
        }
    }

    /// The price of something listed at `list`, when buying.
    pub fn buy_price(&self, list: u32) -> u32 {
        if list == 0 {
            0
        } else {
            ((f64::from(list) * self.buy).round() as u32).max(1)
        }
    }

    /// What a shop pays for something listed at `list`: its share of the list price (half by
    /// default), moved by scarcity. Standing only lowers what you pay, so selling never pays
    /// more than buying costs.
    pub fn sell_price(&self, list: u32) -> u32 {
        ((f64::from(list) * self.ratio).floor() * self.sell).floor() as u32
    }
}

/// Whether `faction` is set aside: its events never happen.
fn parked(faction: &str, content: &Content) -> bool {
    content.factions.get(faction).is_some_and(|f| f.parked)
}

impl WorldState {
    /// Give every faction in the content a state (new games and saves from before factions).
    pub fn ensure_factions(&mut self, content: &Content) {
        for (id, def) in &content.factions {
            self.factions
                .entry(id.clone())
                .or_insert_with(|| FactionState::new(def));
        }
    }

    pub fn faction(&self, id: &str) -> Option<&FactionState> {
        self.factions.get(id)
    }

    pub fn adjust_standing(&mut self, faction: &str, delta: i32) {
        if let Some(f) = self.factions.get_mut(faction) {
            f.standing = (f.standing + delta).clamp(-100, 100);
        }
    }

    pub fn event_active(&self, id: &str) -> bool {
        self.events.iter().any(|e| e.id == id)
    }

    /// The regional events going on, with their definitions. Those of a parked faction do
    /// nothing, even one a save had going.
    pub fn active_events<'a>(&self, content: &'a Content) -> Vec<&'a WorldEventDef> {
        content
            .world_events
            .iter()
            .filter(|d| self.event_active(&d.id) && !parked(&d.faction, content))
            .collect()
    }

    /// Prices in the shops of `faction` (None for a travelling trader, who keeps list prices).
    pub fn prices(&self, faction: Option<&str>, content: &Content) -> Prices {
        let Some(st) = faction.and_then(|f| self.factions.get(f)) else {
            return Prices::list(content);
        };
        let f = faction.unwrap_or_default();
        let scarcity = match st.resources {
            r if r < 25 => 1.2,
            r if r > 75 => 0.9,
            _ => 1.0,
        };
        let events: f64 = self
            .active_events(content)
            .iter()
            .filter(|e| e.faction == f)
            .map(|e| e.prices)
            .product();
        let regard = match st.standing {
            s if s >= 20 => 0.85,
            s if s >= 10 => 0.9,
            s if s >= 5 => 0.95,
            s if s <= -20 => 1.25,
            s if s <= -5 => 1.1,
            _ => 1.0,
        };
        let market = scarcity * events;
        Prices {
            buy: market * regard,
            sell: market,
            ratio: content.formulas.sell_ratio,
        }
    }

    /// How much more often battles start on `map` because of what is going on there.
    pub fn encounter_factor(&self, map: &str, content: &Content) -> f64 {
        let Some(owner) = content.faction_of_map(map) else {
            return 1.0;
        };
        self.active_events(content)
            .iter()
            .filter(|e| e.faction == owner.id)
            .map(|e| e.encounters)
            .product()
    }

    /// React to the party's deeds: standing with quest givers' factions, gratitude for slain
    /// bosses, and the end of a warband whose leader falls.
    pub(super) fn faction_deeds(&mut self, kind: &crate::events::EventKind, content: &Content) {
        use crate::events::EventKind;
        match kind {
            EventKind::QuestCompleted(q) | EventKind::QuestFailed(q) => {
                let done = matches!(kind, EventKind::QuestCompleted(_));
                let faction = content
                    .quests
                    .get(q)
                    .and_then(|d| content.npcs.get(&d.giver))
                    .and_then(|n| n.faction.clone());
                if let Some(f) = faction {
                    self.adjust_standing(&f, if done { 3 } else { -3 });
                }
            }
            EventKind::BossDefeated(e) => {
                for def in content.factions.values() {
                    if def.foes.contains(e) {
                        self.adjust_standing(&def.id, 5);
                    }
                    if def.leader_enemy.as_ref() == Some(e)
                        && let Some(st) = self.factions.get_mut(&def.id)
                    {
                        st.broken = true;
                        st.strength = 0;
                        st.resources /= 2;
                        // Its own events end with it.
                        let ended: Vec<String> = content
                            .world_events
                            .iter()
                            .filter(|w| w.faction == def.id)
                            .map(|w| w.id.clone())
                            .collect();
                        self.events.retain(|a| !ended.contains(&a.id));
                    }
                }
            }
            _ => {}
        }
    }

    /// One day of the faction simulation: events run out, stores are made and used, friends
    /// trade, strength follows stores. Broken factions only dwindle.
    pub fn simulate_factions(&mut self, day: u64, content: &Content) {
        self.ensure_factions(content);
        self.events.retain(|e| e.until > day);
        let before = self.factions.clone();
        for (id, def) in &content.factions {
            let st = self.factions.get_mut(id).expect("ensured above");
            if st.broken {
                st.strength = 0;
                st.resources = (st.resources - 1).max(5);
                continue;
            }
            let trade = def
                .relations
                .iter()
                .filter(|(other, v)| {
                    **v >= 40
                        && before[id].resources >= 20
                        && before
                            .get(*other)
                            .is_some_and(|o| !o.broken && o.resources >= 20)
                })
                .count() as i32;
            st.resources = (st.resources + def.production - def.upkeep + trade).clamp(0, 100);
            let target = st.resources / 2;
            st.strength = (st.strength + (target - st.strength).signum()).clamp(0, 100);
        }
    }

    /// Try to start one regional event today. `eligible` are the events whose conditions hold
    /// (checked by the caller against the whole game state). Returns the one that started.
    pub fn roll_events<'a>(
        &mut self,
        day: u64,
        seed: u64,
        content: &'a Content,
        eligible: &[&str],
        minute: u64,
    ) -> Option<&'a WorldEventDef> {
        if self.events.len() >= MAX_EVENTS {
            return None;
        }
        let mut rng = Rng::derive(seed, &format!("events:{day}"));
        let def = content.world_events.iter().find(|d| {
            eligible.contains(&d.id.as_str())
                && !parked(&d.faction, content)
                && !self.event_active(&d.id)
                && !self.factions.get(&d.faction).is_some_and(|f| f.broken)
                && rng.chance(d.chance)
        })?;
        self.events.push(ActiveEvent {
            id: def.id.clone(),
            until: day + u64::from(def.days),
        });
        for (f, d) in &def.resources {
            if let Some(st) = self.factions.get_mut(f) {
                st.resources = (st.resources + d).clamp(0, 100);
            }
        }
        for (f, d) in &def.strength {
            if let Some(st) = self.factions.get_mut(f) {
                st.strength = (st.strength + d).clamp(0, 100);
            }
        }
        // Two of the faction's people hear first; gossip does the rest.
        let mut people: Vec<&String> = content
            .npcs
            .values()
            .filter(|n| n.faction.as_deref() == Some(def.faction.as_str()) && n.companion.is_none())
            .map(|n| &n.id)
            .collect();
        let map = content
            .factions
            .get(&def.faction)
            .and_then(|f| f.territory.first())
            .cloned()
            .unwrap_or_default();
        for _ in 0..2 {
            if people.is_empty() {
                break;
            }
            let i = rng.below(people.len() as u32) as usize;
            let npc = people.remove(i).clone();
            self.remember(&npc, "news", &def.news, "witnessed", 1.0, 0.7, minute, &map);
        }
        Some(def)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::script::QuestPhase;
    use crate::events::{EventKind, GameEvent};
    use crate::game::time::MINUTES_PER_DAY;
    use crate::game::{Character, GameState};

    /// The game's own content: these rules are about the real factions and events.
    fn real() -> Content {
        let assets = crate::assets::Assets::embedded();
        let art = crate::render::Art::load(&assets).unwrap();
        Content::load(&assets, &art).unwrap_or_else(|e| panic!("{e:#?}"))
    }

    fn game(content: &Content, seed: u64) -> GameState {
        let hero = Character::new(
            "hero",
            "Wren",
            &content.classes[0],
            "hero",
            Default::default(),
            content,
        );
        let mut g = GameState::new(seed, hero, content);
        // Regional events wait for the end of Thornwick's chapter (data/events.toml).
        g.flags.insert("thornwick_done".into());
        g
    }

    fn event(kind: EventKind) -> GameEvent {
        GameEvent {
            minute: 0,
            map: "thornwick".into(),
            kind,
        }
    }

    /// Run the world `days` days forward, one night at a time.
    fn live(g: &mut GameState, content: &Content, days: u64) -> Vec<String> {
        let mut news = Vec::new();
        for _ in 0..days {
            g.time.advance(MINUTES_PER_DAY);
            news.extend(g.pass_days(content));
        }
        news
    }

    #[test]
    fn the_world_moves_on_deterministically_and_within_bounds() {
        let content = real();
        let mut a = game(&content, 7);
        let mut b = game(&content, 7);
        let news = live(&mut a, &content, 60);
        live(&mut b, &content, 60);
        assert_eq!(a.world, b.world, "same seed, same days, same world");
        assert!(!news.is_empty(), "two months without any news");
        for st in a.world.factions.values() {
            assert!((0..=100).contains(&st.resources) && (0..=100).contains(&st.strength));
        }
        assert!(a.world.events.len() <= MAX_EVENTS);
        let mut c = game(&content, 8);
        live(&mut c, &content, 60);
        assert_ne!(a.world, c.world, "another seed, another history");
    }

    #[test]
    fn no_event_happens_before_the_end_of_thornwicks_chapter() {
        let content = real();
        let mut g = game(&content, 7);
        g.flags.remove("thornwick_done");
        let news = live(&mut g, &content, 60);
        assert!(news.is_empty(), "news during the chapter: {news:?}");
        assert!(g.world.events.is_empty(), "{:?}", g.world.events);
    }

    #[test]
    fn a_long_absence_runs_at_most_a_week() {
        let content = real();
        let mut g = game(&content, 3);
        g.time.advance(40 * MINUTES_PER_DAY);
        g.pass_days(&content);
        assert_eq!(g.world.day, g.time.day());
        // Exactly seven daily steps ran: compare with a world that lived only the last week.
        let mut h = game(&content, 3);
        h.world.day = g.time.day() - 7;
        h.time = g.time;
        h.pass_days(&content);
        assert_eq!(g.world.events, h.world.events);
    }

    #[test]
    fn defeating_the_pot_king_breaks_the_warband_for_good() {
        let content = real();
        let mut g = game(&content, 11);
        g.world.observe(
            &[event(EventKind::BossDefeated("mudscrap_king".into()))],
            &content,
            &[],
            &[],
        );
        let m = g.world.faction("mudscrap").unwrap();
        assert!(m.broken && m.strength == 0);
        assert_eq!(m.condition(), "scattered");
        assert_eq!(g.world.faction("thornwick").unwrap().standing, 5);
        live(&mut g, &content, 90);
        assert!(!g.world.event_active("mudscrap_raid"));
        assert!(!g.world.event_active("warband_gathers"));
        assert_eq!(g.world.faction("mudscrap").unwrap().strength, 0);
    }

    #[test]
    fn helping_a_faction_member_raises_its_standing() {
        let content = real();
        let mut g = game(&content, 1);
        let giver = &content.quests["wolves_fold"].giver;
        let faction = content.npcs[giver].faction.clone().unwrap();
        g.world.observe(
            &[event(EventKind::QuestCompleted("wolves_fold".into()))],
            &content,
            &[],
            &[],
        );
        assert_eq!(g.world.faction(&faction).unwrap().standing, 3);
        g.world.observe(
            &[event(EventKind::QuestFailed("wolves_fold".into()))],
            &content,
            &[],
            &[],
        );
        assert_eq!(g.world.faction(&faction).unwrap().standing, 0);
    }

    #[test]
    fn selling_pays_the_share_the_formulas_say() {
        let mut content = real();
        assert_eq!(content.formulas.sell_ratio, 0.5);
        let g = game(&content, 1);
        assert_eq!(
            g.shop_prices("pell_provisions", &content).sell_price(101),
            50
        );
        content.formulas.sell_ratio = 0.25;
        assert_eq!(
            g.shop_prices("pell_provisions", &content).sell_price(101),
            25
        );
        // List prices too: a travelling trader, and what the item menu says it is worth.
        assert_eq!(Prices::list(&content).sell_price(101), 25);
    }

    #[test]
    fn prices_follow_stores_events_and_standing() {
        let content = real();
        let mut g = game(&content, 1);
        let base = g.shop_prices("pell_provisions", &content);
        assert_eq!(base, Prices::LIST);
        g.world.factions.get_mut("thornwick").unwrap().resources = 20;
        assert!((g.shop_prices("pell_provisions", &content).buy - 1.2).abs() < 1e-9);
        g.world.adjust_standing("thornwick", 20);
        let p = g.shop_prices("pell_provisions", &content);
        assert!((p.buy - 1.2 * 0.85).abs() < 1e-9);
        assert!(
            (p.sell - 1.2).abs() < 1e-9,
            "standing does not change what shops pay"
        );
        g.world.events.push(ActiveEvent {
            id: "caravan".into(),
            until: 99,
        });
        let p = g.shop_prices("pell_provisions", &content);
        assert!((p.buy - 1.2 * 0.9 * 0.85).abs() < 1e-9);
        // The travelling trader belongs to no faction and keeps list prices.
        assert_eq!(g.shop_prices("quill_wares", &content), Prices::LIST);
        // Whatever the state, selling never pays more than buying costs.
        for (res, standing) in [(0, -100), (50, 0), (100, 100), (10, 30)] {
            g.world.factions.get_mut("thornwick").unwrap().resources = res;
            g.world.factions.get_mut("thornwick").unwrap().standing = standing;
            let p = g.shop_prices("pell_provisions", &content);
            for item in content.items.values().filter(|i| i.price > 0) {
                assert!(
                    p.sell_price(item.price) <= p.buy_price(item.price),
                    "{}",
                    item.id
                );
            }
        }
    }

    #[test]
    fn events_bring_news_that_people_pass_on() {
        let mut content = real();
        for e in &mut content.world_events {
            e.chance = if e.id == "wolf_pack" { 1.0 } else { 0.0 };
        }
        let mut g = game(&content, 5);
        let news = live(&mut g, &content, 1);
        assert_eq!(
            news,
            vec!["News: A thornwolf pack on the high pasture.".to_string()]
        );
        assert!((g.world.encounter_factor("vale", &content) - 1.4).abs() < 1e-9);
        assert!((g.world.encounter_factor("warren", &content) - 1.0).abs() < 1e-9);
        let heard: Vec<String> = g
            .world
            .npcs
            .iter()
            .filter(|(_, n)| n.memories.iter().any(|m| m.category == "news"))
            .map(|(id, _)| id.clone())
            .collect();
        let first_hand = g
            .world
            .npcs
            .values()
            .flat_map(|n| &n.memories)
            .filter(|m| m.category == "news" && m.source == "witnessed")
            .count();
        assert_eq!(first_hand, 2, "two people hear it first");
        assert!(heard.len() >= 2, "{heard:?}");
        let line = g.world.remark(&heard[0], &content).unwrap();
        assert!(line.starts_with("Have you heard?"), "{line}");
        assert!(g.check("event:wolf_pack", &content));
        // It ends on time and the news goes stale.
        live(&mut g, &content, 6);
        assert!(!g.world.event_active("wolf_pack") || g.world.events.len() == 1);
        assert!(
            g.world
                .npcs
                .values()
                .flat_map(|n| &n.memories)
                .filter(|m| m.category == "news")
                .all(|m| crate::game::GameTime(m.minute).day() + 4 > g.time.day())
        );
    }

    #[test]
    fn a_bounty_ends_its_event_and_can_be_taken_again() {
        let mut content = real();
        // A bounty counts only while whoever gives it is about.
        content.npcs.get_mut("rook").unwrap().parked = false;
        for e in &mut content.world_events {
            e.chance = if e.id == "mudscrap_raid" { 1.0 } else { 0.0 };
        }
        let mut g = game(&content, 2);
        live(&mut g, &content, 1);
        assert!(g.check("event:mudscrap_raid", &content));
        let standing = g.world.faction("thornwick").unwrap().standing;
        for round in 0..2 {
            g.start_quest("bounty_raiders", &content);
            assert_eq!(
                g.quest_phase("bounty_raiders"),
                QuestPhase::Active,
                "round {round}"
            );
            for _ in 0..4 {
                g.record_defeat("mudscrap", "vale", &content);
            }
            assert!(g.check("obj:bounty_raiders.raiders", &content));
            g.complete_quest("bounty_raiders", &content);
            assert!(!g.world.event_active("mudscrap_raid"), "the raid is over");
        }
        assert_eq!(g.world.faction("thornwick").unwrap().standing, standing + 6);
    }

    #[test]
    fn saves_from_before_factions_get_them() {
        let content = real();
        let mut w = WorldState::default();
        assert!(w.factions.is_empty());
        w.simulate_factions(2, &content);
        assert_eq!(w.factions.len(), content.factions.len());
    }
}
