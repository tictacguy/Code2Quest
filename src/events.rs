//! Game events. Systems that change state emit events; the app hands them to the systems that
//! care (quests, NPC memory, world history) once per frame. Events are facts about what
//! happened, never requests.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    PlayerMoved { from: String, to: String },
    NpcTalked(String),
    ItemGained(String),
    ItemPurchased { item: String, price: u32 },
    ItemSold { item: String, price: u32 },
    ChestOpened(String),
    EnemyDefeated { enemy: String, count: u32 },
    BossDefeated(String),
    BattleFled,
    PartyDefeated,
    QuestStarted(String),
    QuestCompleted(String),
    QuestFailed(String),
    RuneDiscovered(String),
    SpellDiscovered(String),
    CompanionJoined(String),
    CompanionLeft(String),
    FlagSet(String),
    Rested { map: String },
    SecretFound(String),
}

impl EventKind {
    /// How much this matters to the world's memory, 0..1.
    pub fn importance(&self) -> f32 {
        match self {
            EventKind::BossDefeated(_) => 1.0,
            EventKind::QuestCompleted(_)
            | EventKind::CompanionJoined(_)
            | EventKind::CompanionLeft(_) => 0.8,
            EventKind::RuneDiscovered(_)
            | EventKind::SecretFound(_)
            | EventKind::QuestFailed(_) => 0.7,
            EventKind::QuestStarted(_) | EventKind::PartyDefeated => 0.5,
            EventKind::EnemyDefeated { .. }
            | EventKind::ChestOpened(_)
            | EventKind::SpellDiscovered(_) => 0.3,
            EventKind::ItemPurchased { .. }
            | EventKind::ItemSold { .. }
            | EventKind::NpcTalked(_)
            | EventKind::Rested { .. } => 0.15,
            _ => 0.05,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameEvent {
    pub minute: u64,
    pub map: String,
    pub kind: EventKind,
}
