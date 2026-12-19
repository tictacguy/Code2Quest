//! Saves as one JSON text, the cassette. The online version keeps its slots and settings in
//! the browser this way, and Export and Import move the same text in and out of the game.
//!
//! ```json
//! { "c2q": 1, "settings": { … }, "slots": { "0": { "saved_at": …, "location": …, "game": { … } } } }
//! ```
//!
//! `c2q` is the cassette's own version, apart from `SAVE_VERSION` (the game state's). A
//! cassette is never trusted: a slot that does not read, comes from a newer game or names
//! things the content does not have is left out, and the others still load. Where a loaded
//! game stands is checked again when it starts (`field::settle`). A slot left out of the
//! browser's own cassette is still written back as it was, so a game from a newer version
//! of the page is not lost by opening an older one.

use super::SlotInfo;
use crate::content::Content;
use crate::game::GameState;
use crate::game::state::SAVE_VERSION;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The cassette's version.
pub const CASSETTE: u64 = 1;
/// The longest cassette read, in bytes. Six slots of a long game take far less.
pub const MAX_CASSETTE: usize = 5 * 1024 * 1024;
/// Slot 0 is the autosave; 1 to 5 are the player's.
pub const SLOTS: std::ops::RangeInclusive<i64> = 0..=5;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry {
    saved_at: u64,
    location: String,
    game: GameState,
}

/// The slots in memory, and whether they changed since the page last wrote them down.
#[derive(Clone, Debug, Default)]
pub struct Shelf {
    slots: BTreeMap<i64, Entry>,
    /// Slots that did not read, kept as they were until the player saves over them.
    kept: BTreeMap<i64, Value>,
    dirty: bool,
}

/// What a cassette held: its slots, its settings as written, and how many slots were left out.
#[derive(Debug)]
pub struct Restored {
    pub shelf: Shelf,
    pub settings: Option<Map<String, Value>>,
    pub skipped: usize,
}

impl Restored {
    /// For a file the player imports: the slots that did not read are dropped, not kept. Kept
    /// slots are for the browser's own cassette (a game from a newer page); from a file they
    /// would stay in the browser for good, unseen.
    pub fn for_import(mut self) -> Restored {
        self.shelf.kept.clear();
        self
    }
}

impl Shelf {
    pub fn list(&self) -> Vec<SlotInfo> {
        self.slots
            .iter()
            .map(|(&slot, e)| {
                let g = &e.game;
                SlotInfo {
                    slot,
                    hero: g.hero().name.clone(),
                    level: g.hero().level,
                    location: e.location.clone(),
                    play_seconds: g.play_seconds,
                    game_minute: g.time.0,
                    saved_at: e.saved_at,
                    chapter: g.chapter,
                }
            })
            .collect()
    }

    pub fn latest(&self) -> Option<SlotInfo> {
        self.list().into_iter().max_by_key(|s| (s.saved_at, s.slot))
    }

    pub fn save(&mut self, slot: i64, g: &GameState, location: &str) {
        self.kept.remove(&slot);
        let mut game = g.clone();
        game.version = SAVE_VERSION;
        self.slots.insert(
            slot,
            Entry {
                saved_at: super::now(),
                location: location.to_string(),
                game,
            },
        );
        self.dirty = true;
    }

    pub fn load(&self, slot: i64) -> Option<GameState> {
        self.slots.get(&slot).map(|e| e.game.clone())
    }

    pub fn delete(&mut self, slot: i64) {
        self.dirty |= self.slots.remove(&slot).is_some();
    }

    /// Put the slots of `other` over these (the ones it does not have stay) and return how
    /// many it brought.
    pub fn merge(&mut self, other: Shelf) -> usize {
        let n = other.slots.len();
        for (k, e) in other.slots {
            self.kept.remove(&k);
            self.slots.insert(k, e);
        }
        for (k, v) in other.kept {
            if !self.slots.contains_key(&k) {
                self.kept.insert(k, v);
            }
        }
        self.dirty = true;
        n
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Whether the slots changed since the last call.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// The cassette with these slots and `settings`.
    pub fn write(&self, settings: &impl Serialize) -> String {
        let mut slots: BTreeMap<String, Value> = self
            .kept
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();
        for (k, e) in &self.slots {
            let v = serde_json::to_value(e).expect("a game state always turns into JSON");
            slots.insert(k.to_string(), v);
        }
        serde_json::json!({ "c2q": CASSETTE, "settings": settings, "slots": slots }).to_string()
    }

    /// Read a cassette. Only a text that is not a cassette at all is an error; a slot that
    /// does not fit `content` is left out and counted.
    pub fn read(text: &str, content: &Content) -> Result<Restored, String> {
        if text.len() > MAX_CASSETTE {
            return Err(format!("longer than {MAX_CASSETTE} bytes"));
        }
        let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let Value::Object(mut top) = value else {
            return Err("not a JSON object".into());
        };
        match top.get("c2q").and_then(Value::as_u64) {
            Some(CASSETTE) => {}
            Some(v) => return Err(format!("cassette version {v} is not known")),
            None => return Err("not a Code2Quest cassette".into()),
        }
        let settings = match top.remove("settings") {
            Some(Value::Object(m)) => Some(m),
            _ => None,
        };
        let mut shelf = Shelf::default();
        let mut skipped = 0;
        if let Some(Value::Object(slots)) = top.remove("slots") {
            for (key, value) in slots {
                let Some(k) = key.parse::<i64>().ok().filter(|k| SLOTS.contains(k)) else {
                    tracing::warn!("cassette: no slot {key:?}");
                    skipped += 1;
                    continue;
                };
                let entry = serde_json::from_value::<Entry>(value.clone())
                    .map_err(|e| e.to_string())
                    .and_then(|e| fits(&e.game, content).map(|()| e));
                match entry {
                    Ok(mut e) => {
                        e.game.version = SAVE_VERSION;
                        shelf.slots.insert(k, e);
                    }
                    Err(e) => {
                        tracing::warn!("cassette: slot {key} left out: {e}");
                        shelf.kept.insert(k, value);
                        skipped += 1;
                    }
                }
            }
        }
        Ok(Restored {
            shelf,
            settings,
            skipped,
        })
    }
}

/// Whether a game from outside can be played with `content`: a newer game's state, or one
/// that names a class, item, skill or enemy the content does not have, would stop the game
/// later, at the first look-up.
fn fits(g: &GameState, content: &Content) -> Result<(), String> {
    if g.version > SAVE_VERSION {
        return Err(format!("saved by a newer game (version {})", g.version));
    }
    if g.party.is_empty() || g.active.is_empty() {
        return Err("no party".into());
    }
    for id in &g.active {
        if !g.party.iter().any(|c| c.id == *id) {
            return Err(format!("active member {id} is not in the party"));
        }
    }
    let item = |id: &str| {
        content
            .items
            .contains_key(id)
            .then_some(())
            .ok_or(format!("unknown item {id}"))
    };
    for c in &g.party {
        content
            .class(&c.class)
            .ok_or(format!("unknown class {}", c.class))?;
        for s in &c.skills {
            if !content.skills.contains_key(s) {
                return Err(format!("unknown skill {s}"));
            }
        }
        for id in c.equipment.slots.values() {
            item(id)?;
        }
    }
    for id in g.inventory.keys() {
        item(id)?;
    }
    for id in g.bestiary.keys() {
        if !content.enemies.contains_key(id) {
            return Err(format!("unknown enemy {id}"));
        }
    }
    Ok(())
}
