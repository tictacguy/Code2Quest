//! The living world: NPC runtime state, relationships, memories, reputation and history.
//! (Phase 2 builds on this; see docs/ROADMAP.md.)

use crate::content::Content;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub id: u64,
    pub minute: u64,
    pub category: String,
    pub text: String,
    pub source: String,
    pub confidence: f32,
    pub importance: f32,
    pub map: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NpcState {
    pub met: bool,
    pub talks: u32,
    pub toward_player: Relationship,
    pub memories: Vec<Memory>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldState {
    pub reputation: i32,
    pub npcs: BTreeMap<String, NpcState>,
    pub next_memory: u64,
}

impl WorldState {
    pub fn new(_seed: u64, _content: &Content) -> WorldState {
        WorldState::default()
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

    pub fn remember_player(&mut self, npc: &str, what: &str, minute: u64, map: &str) {
        self.next_memory += 1;
        let id = self.next_memory;
        let n = self.npcs.entry(npc.to_string()).or_default();
        n.memories.push(Memory {
            id,
            minute,
            category: "player".into(),
            text: what.to_string(),
            source: "witnessed".into(),
            confidence: 1.0,
            importance: 0.6,
            map: map.to_string(),
        });
    }
}
