//! The living world: what NPCs think of the player, what they remember and pass on, the
//! party's reputation, companion approval and a chronicle of important deeds.
//!
//! Everything here reacts to [`GameEvent`]s after the fact and is deterministic for a given
//! seed and event sequence. It never changes the game state outside `WorldState`; dialogue
//! reads it through conditions (`trust:`, `rep>=`) and through remarks NPCs make about their
//! memories.

mod factions;

pub use factions::{ActiveEvent, FactionState, Prices};

use crate::content::{Content, Personality};
use crate::events::{EventKind, GameEvent};
use crate::lang::{tr, trf};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Relationship {
    pub friendship: f32,
    pub trust: f32,
    pub respect: f32,
    pub fear: f32,
    pub rivalry: f32,
    pub affection: f32,
    pub hostility: f32,
    pub loyalty: f32,
}

impl Relationship {
    /// One word for the menu.
    pub fn describe(&self) -> &'static str {
        let warmth = self.friendship + self.affection * 0.5 + self.trust * 0.5;
        if self.hostility > 0.4 {
            tr("hostile")
        } else if self.fear > 0.4 {
            tr("afraid of you")
        } else if warmth > 0.8 {
            tr("devoted")
        } else if warmth > 0.45 {
            tr("warm")
        } else if warmth > 0.15 {
            tr("friendly")
        } else if warmth < -0.3 {
            tr("cold")
        } else if self.respect > 0.3 {
            tr("respectful")
        } else {
            tr("neutral")
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub id: u64,
    pub minute: u64,
    pub category: String,
    pub text: String,
    /// "witnessed", "rumor" (heard from someone) or "told".
    pub source: String,
    pub confidence: f32,
    pub importance: f32,
    pub map: String,
    /// Already brought up in conversation.
    #[serde(default)]
    pub mentioned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NpcState {
    pub met: bool,
    pub talks: u32,
    pub toward_player: Relationship,
    pub memories: Vec<Memory>,
    /// -1 (miserable) to 1 (cheerful); drifts back to 0 each day.
    pub mood: f32,
    /// Last game hour a companion remarked on something (rate limit).
    pub last_remark: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chronicle {
    pub minute: u64,
    pub map: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldState {
    pub reputation: i32,
    pub npcs: BTreeMap<String, NpcState>,
    pub next_memory: u64,
    pub chronicle: Vec<Chronicle>,
    /// Last game day the daily step ran.
    pub day: u64,
    pub factions: BTreeMap<String, FactionState>,
    /// Regional events going on.
    pub events: Vec<ActiveEvent>,
}

const MAX_MEMORIES: usize = 24;
const MAX_CHRONICLE: usize = 120;

impl WorldState {
    pub fn new(_seed: u64, content: &Content) -> WorldState {
        let mut w = WorldState::default();
        w.ensure_factions(content);
        w
    }

    pub fn trust_of(&self, npc: &str) -> f32 {
        self.npcs
            .get(npc)
            .map(|n| n.toward_player.trust)
            .unwrap_or(0.0)
    }

    pub fn adjust_trust(&mut self, npc: &str, delta: f32) {
        let n = self.npcs.entry(npc.to_string()).or_default();
        n.toward_player.trust = (n.toward_player.trust + delta).clamp(-1.0, 1.0);
    }

    fn relation(&mut self, npc: &str) -> &mut Relationship {
        &mut self.npcs.entry(npc.to_string()).or_default().toward_player
    }

    pub fn remember_player(&mut self, npc: &str, what: &str, minute: u64, map: &str) {
        self.remember(npc, "player", what, "witnessed", 1.0, 0.6, minute, map);
    }

    #[allow(clippy::too_many_arguments)]
    fn remember(
        &mut self,
        npc: &str,
        category: &str,
        text: &str,
        source: &str,
        confidence: f32,
        importance: f32,
        minute: u64,
        map: &str,
    ) {
        let n = self.npcs.entry(npc.to_string()).or_default();
        // The same story twice only strengthens it.
        if let Some(m) = n.memories.iter_mut().find(|m| m.text == text) {
            m.confidence = m.confidence.max(confidence);
            m.importance = m.importance.max(importance);
            return;
        }
        self.next_memory += 1;
        n.memories.push(Memory {
            id: self.next_memory,
            minute,
            category: category.into(),
            text: text.into(),
            source: source.into(),
            confidence,
            importance,
            map: map.into(),
            mentioned: false,
        });
        if n.memories.len() > MAX_MEMORIES {
            // Forget the least important, oldest first.
            let (i, _) = n
                .memories
                .iter()
                .enumerate()
                .min_by(|a, b| {
                    a.1.importance
                        .partial_cmp(&b.1.importance)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then(a.1.minute.cmp(&b.1.minute))
                })
                .unwrap();
            n.memories.remove(i);
        }
    }

    /// React to what happened. `present` are the NPCs on the map where it happened;
    /// `party` the companions travelling with the player.
    pub fn observe(
        &mut self,
        events: &[GameEvent],
        content: &Content,
        present: &[String],
        party: &[String],
    ) -> Vec<String> {
        let mut remarks = Vec::new();
        for ev in events {
            let imp = ev.kind.importance();
            let untold = untold(&ev.kind, content);
            let deed = if untold {
                None
            } else {
                deed(&ev.kind, content)
            };
            self.faction_deeds(&ev.kind, content);
            match &ev.kind {
                EventKind::QuestCompleted(q) => {
                    self.reputation += 2;
                    if let Some(def) = content.quests.get(q) {
                        let p = personality(content, &def.giver);
                        let r = self.relation(&def.giver);
                        r.friendship = (r.friendship + 0.15 + 0.1 * p.compassion).min(1.0);
                        r.trust = (r.trust + 0.2 * (0.5 + p.honesty)).min(1.0);
                        r.respect = (r.respect + 0.1).min(1.0);
                    }
                }
                EventKind::QuestFailed(q) => {
                    self.reputation -= 1;
                    if let Some(def) = content.quests.get(q) {
                        let r = self.relation(&def.giver);
                        r.trust = (r.trust - 0.25).max(-1.0);
                    }
                }
                EventKind::BossDefeated(_) => self.reputation += 5,
                EventKind::NpcTalked(npc) => {
                    let p = personality(content, npc);
                    let n = self.npcs.entry(npc.clone()).or_default();
                    n.met = true;
                    n.talks += 1;
                    // Chatting warms people up a little, the sociable ones more.
                    if n.talks <= 12 {
                        n.toward_player.friendship =
                            (n.toward_player.friendship + 0.01 + 0.02 * p.sociability).min(1.0);
                    }
                }
                EventKind::ItemPurchased { .. } | EventKind::ItemSold { .. } => {
                    for npc in present {
                        // Shopkeepers like a customer.
                        if content.shops.values().any(|s| s.keeper == *npc) {
                            let r = self.relation(npc);
                            r.friendship = (r.friendship + 0.01).min(1.0);
                        }
                    }
                }
                _ => {}
            }
            // Witnesses remember notable deeds; the chronicle keeps the big ones.
            if let Some(text) = &deed {
                if imp >= 0.3 {
                    for npc in present {
                        self.remember(
                            npc,
                            "player",
                            text,
                            "witnessed",
                            1.0,
                            imp,
                            ev.minute,
                            &ev.map,
                        );
                    }
                }
                if imp >= 0.7 {
                    self.chronicle.push(Chronicle {
                        minute: ev.minute,
                        map: ev.map.clone(),
                        text: capitalize(text),
                    });
                    if self.chronicle.len() > MAX_CHRONICLE {
                        self.chronicle.remove(0);
                    }
                    // Important news reaches the quest giver and companions too.
                    for c in party {
                        self.remember(c, "player", text, "witnessed", 1.0, imp, ev.minute, &ev.map);
                    }
                }
            }
            if untold {
                continue;
            }
            // Companions react to what they care about.
            let tags = tags(&ev.kind);
            for c in party {
                let Some(def) = content.companions.get(c) else {
                    continue;
                };
                let liked = def.likes.iter().any(|l| tags.contains(&l.as_str()));
                let disliked = def.dislikes.iter().any(|l| tags.contains(&l.as_str()));
                if !liked && !disliked {
                    continue;
                }
                let hour = ev.minute / 60;
                let n = self.npcs.entry(c.clone()).or_default();
                let r = &mut n.toward_player;
                if liked {
                    r.affection = (r.affection + 0.03).min(1.0);
                    r.loyalty = (r.loyalty + 0.02).min(1.0);
                } else {
                    r.affection = (r.affection - 0.03).max(-1.0);
                }
                if hour >= n.last_remark + 3 || n.last_remark == 0 {
                    n.last_remark = hour.max(1);
                    remarks.push(if liked {
                        trf("{name} looks pleased.", &[("name", &def.name)])
                    } else {
                        trf("{name} frowns.", &[("name", &def.name)])
                    });
                }
            }
        }
        remarks
    }

    /// Once per game day: memories fade, moods settle, and news travels between people of the
    /// same place.
    pub fn daily(&mut self, day: u64, seed: u64, content: &Content) {
        if day <= self.day {
            return;
        }
        self.day = day;
        let mut rng = Rng::derive(seed, &format!("gossip:{day}"));
        for n in self.npcs.values_mut() {
            n.mood *= 0.5;
            for m in &mut n.memories {
                m.importance *= 0.97;
            }
            // News goes stale after a few days; the rest fades with importance.
            n.memories.retain(|m| {
                if m.category == "news" {
                    crate::game::GameTime(m.minute).day() + 4 > day
                } else {
                    m.importance >= 0.12 || m.category == "player" && m.importance >= 0.08
                }
            });
        }
        // Gossip: each talker passes their freshest important story to one neighbour.
        let ids: Vec<String> = self.npcs.keys().cloned().collect();
        let mut shared: Vec<(String, Memory)> = Vec::new();
        for id in &ids {
            let Some(def) = content.npcs.get(id) else {
                continue;
            };
            if !rng.chance(f64::from(0.3 + 0.6 * def.personality.sociability)) {
                continue;
            }
            let Some(story) = self.npcs[id]
                .memories
                .iter()
                .filter(|m| m.importance >= 0.5 && m.confidence >= 0.5)
                .max_by_key(|m| m.minute)
                .cloned()
            else {
                continue;
            };
            let neighbours: Vec<&String> = content
                .npcs
                .values()
                .filter(|o| o.id != *id && o.faction == def.faction && o.companion.is_none())
                .map(|o| &o.id)
                .collect();
            if let Some(to) = rng.pick(&neighbours) {
                shared.push(((*to).clone(), story));
            }
        }
        for (to, m) in shared {
            self.remember(
                &to,
                &m.category,
                &m.text,
                "rumor",
                m.confidence * 0.7,
                m.importance * 0.8,
                m.minute,
                &m.map,
            );
        }
    }

    /// Something an NPC brings up, once per memory: what they remember about the player, or
    /// else the latest news.
    pub fn remark(&mut self, npc: &str, content: &Content) -> Option<String> {
        let def = content.npcs.get(npc)?;
        let n = self.npcs.get_mut(npc)?;
        let warmth = n.toward_player.friendship + n.toward_player.trust * 0.5;
        let about_player = n
            .memories
            .iter()
            .any(|m| m.category == "player" && !m.mentioned && m.importance >= 0.5);
        if !about_player {
            let news = n
                .memories
                .iter_mut()
                .filter(|m| m.category == "news" && !m.mentioned)
                .max_by_key(|m| m.minute)?;
            news.mentioned = true;
            let mut text = news.text.clone();
            if let Some(first) = text.get(..1) {
                text = first.to_uppercase() + &text[1..];
            }
            return Some(if news.source == "rumor" {
                crate::lang::trf("Have you heard? They say {news}.", &[("news", &news.text)])
            } else {
                crate::lang::trf("Have you heard? {news}.", &[("news", &text)])
            });
        }
        let m = n
            .memories
            .iter_mut()
            .filter(|m| m.category == "player" && !m.mentioned && m.importance >= 0.5)
            .max_by(|a, b| {
                a.importance
                    .partial_cmp(&b.importance)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })?;
        m.mentioned = true;
        let p = &def.personality;
        let line = match (m.source.as_str(), warmth > 0.3) {
            ("rumor", _) if p.honesty > 0.6 => trf(
                "Word around the Vale is that you {deed}. Is it true?",
                &[("deed", &m.text)],
            ),
            ("rumor", _) => trf(
                "I heard you {deed}. Folk can't stop talking about it.",
                &[("deed", &m.text)],
            ),
            (_, true) => trf(
                "I haven't forgotten that you {deed}. Thank you.",
                &[("deed", &m.text)],
            ),
            _ if p.caution > 0.6 => trf(
                "I saw that you {deed}. I'm keeping an eye on you.",
                &[("deed", &m.text)],
            ),
            _ => trf("So you're the one who {deed}.", &[("deed", &m.text)]),
        };
        Some(line)
    }

    /// The party's standing in a word.
    pub fn standing(&self) -> &'static str {
        match self.reputation {
            r if r >= 20 => tr("Hero of the Vale"),
            r if r >= 10 => tr("Trusted"),
            r if r >= 4 => tr("Known"),
            r if r >= 0 => tr("Stranger"),
            _ => tr("Distrusted"),
        }
    }
}

fn personality(content: &Content, npc: &str) -> Personality {
    content
        .npcs
        .get(npc)
        .map(|n| n.personality.clone())
        .or_else(|| content.companions.get(npc).map(|c| c.personality.clone()))
        .unwrap_or_default()
}

/// Whether the story keeps this to itself (`untold` on the companion or the quest).
fn untold(kind: &EventKind, content: &Content) -> bool {
    match kind {
        EventKind::QuestCompleted(q) | EventKind::QuestFailed(q) => {
            content.quests.get(q).is_some_and(|d| d.untold)
        }
        EventKind::CompanionJoined(c) => content.companions.get(c).is_some_and(|d| d.untold),
        _ => false,
    }
}

/// A past-tense phrase for a deed people would talk about, as "you {deed}" goes on.
fn deed(kind: &EventKind, content: &Content) -> Option<String> {
    let quest = |q: &str| {
        content
            .quests
            .get(q)
            .map(|d| d.title.clone())
            .unwrap_or_else(|| q.to_string())
    };
    Some(match kind {
        EventKind::QuestCompleted(q) => trf("saw \"{quest}\" through", &[("quest", &quest(q))]),
        EventKind::BossDefeated(e) => trf(
            "brought down the {enemy}",
            &[(
                "enemy",
                content.enemies.get(e).map(|d| d.name.as_str()).unwrap_or(e),
            )],
        ),
        EventKind::CompanionJoined(c) => trf(
            "travel with {name} now",
            &[(
                "name",
                content
                    .companions
                    .get(c)
                    .map(|d| d.name.as_str())
                    .unwrap_or(c),
            )],
        ),
        EventKind::RuneDiscovered(r) => trf(
            "learned the rune {rune}",
            &[(
                "rune",
                content.rune(r).map(|d| d.name.as_str()).unwrap_or(r),
            )],
        ),
        EventKind::SecretFound(s) => trf("found a hidden way in {place}", &[("place", s)]),
        EventKind::QuestFailed(q) => trf("gave up on \"{quest}\"", &[("quest", &quest(q))]),
        EventKind::PartyDefeated => tr("were carried back half dead").into(),
        _ => return None,
    })
}

/// Words companions' likes and dislikes refer to.
fn tags(kind: &EventKind) -> Vec<&'static str> {
    match kind {
        EventKind::QuestCompleted(_) => vec!["quest", "helping"],
        EventKind::QuestFailed(_) => vec!["failure"],
        EventKind::BossDefeated(_) => vec!["boss", "glory", "fighting"],
        EventKind::EnemyDefeated { .. } => vec!["fighting"],
        EventKind::BattleFled => vec!["fleeing", "caution"],
        EventKind::ChestOpened(_) => vec!["treasure"],
        EventKind::SecretFound(_) => vec!["secrets", "treasure"],
        EventKind::RuneDiscovered(_) | EventKind::SpellDiscovered(_) => vec!["runes", "lore"],
        EventKind::ItemPurchased { .. } => vec!["shopping"],
        EventKind::ItemSold { .. } => vec!["haggling"],
        EventKind::Rested { .. } => vec!["rest"],
        EventKind::PartyDefeated => vec!["defeat"],
        _ => vec![],
    }
}

/// A deed as a sentence for the chronicle: "You saw it through."
fn capitalize(text: &str) -> String {
    let s = trf("You {deed}.", &[("deed", text)]);
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{NpcDef, QuestDef};

    fn npc(id: &str, faction: &str) -> NpcDef {
        toml::from_str(&format!(
            "id = \"{id}\"\nname = \"{id}\"\nsprite = \"x\"\nspecies = \"human\"\nage = 30\n\
             occupation = \"farmer\"\nfaction = \"{faction}\"\ntalk = []\n\
             [personality]\nsociability = 1.0\nhonesty = 0.9\n[nodes]\n"
        ))
        .unwrap()
    }

    fn content() -> Content {
        let mut c = Content::default();
        c.npcs.insert("ana".into(), npc("ana", "vale"));
        c.npcs.insert("bo".into(), npc("bo", "vale"));
        let q: QuestDef = toml::from_str(
            "id = \"q\"\ntitle = \"Thorns\"\nkind = \"side\"\ngiver = \"ana\"\n\
             description = \"d\"\nobjectives = []\n",
        )
        .unwrap();
        c.quests.insert("q".into(), q);
        c
    }

    fn ev(kind: EventKind) -> GameEvent {
        GameEvent {
            minute: 600,
            map: "town".into(),
            kind,
        }
    }

    #[test]
    fn quests_build_trust_reputation_and_memories() {
        let c = content();
        let mut w = WorldState::default();
        w.observe(
            &[ev(EventKind::QuestCompleted("q".into()))],
            &c,
            &["ana".into()],
            &[],
        );
        assert_eq!(w.reputation, 2);
        assert!(w.trust_of("ana") > 0.2);
        assert_eq!(w.chronicle.len(), 1);
        let line = w.remark("ana", &c).unwrap();
        assert!(line.contains("Thorns"), "{line}");
        assert!(w.remark("ana", &c).is_none(), "said only once");
    }

    #[test]
    fn gossip_spreads_and_is_deterministic() {
        let c = content();
        let run = || {
            let mut w = WorldState::default();
            w.observe(
                &[ev(EventKind::QuestCompleted("q".into()))],
                &c,
                &["ana".into()],
                &[],
            );
            w.npcs.entry("bo".into()).or_default();
            for d in 2..6 {
                w.daily(d, 9, &c);
            }
            w
        };
        let a = run();
        assert_eq!(a, run());
        let bo = &a.npcs["bo"];
        assert!(bo.memories.iter().any(|m| m.source == "rumor"));
        let mut a = a;
        let line = a.remark("bo", &c).unwrap();
        assert!(
            line.contains("Word around") || line.contains("heard"),
            "{line}"
        );
    }

    #[test]
    fn old_saves_without_new_fields_still_load() {
        let w: WorldState =
            serde_json::from_str(r#"{"reputation":3,"npcs":{},"next_memory":0}"#).unwrap();
        assert_eq!(w.reputation, 3);
        assert!(w.chronicle.is_empty());
    }
}
