//! Saves in the online version: the slots live in memory, on a `Shelf`, and the page keeps
//! them in the browser as a cassette (see `cassette`). The page reads the cassette back when
//! it starts and writes it down each time it changes.

use super::cassette::Shelf;
use super::{Recovered, SlotInfo};
use crate::game::GameState;
use std::path::PathBuf;

/// Nothing goes wrong with saves in memory; the type is here for the code shared with the
/// desktop's store.
#[derive(Debug)]
pub enum SaveError {}

impl std::fmt::Display for SaveError {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {}
    }
}

#[derive(Default)]
pub struct Store {
    pub recovered: Option<Recovered>,
    pub shelf: Shelf,
}

impl Store {
    /// The online version has no folder: this is the same as an empty store.
    pub fn open(_dir: &std::path::Path) -> Result<Store, SaveError> {
        Ok(Store::default())
    }

    pub fn list(&self) -> Result<Vec<SlotInfo>, SaveError> {
        Ok(self.shelf.list())
    }

    pub fn latest(&self) -> Result<Option<SlotInfo>, SaveError> {
        Ok(self.shelf.latest())
    }

    pub fn save(&mut self, slot: i64, g: &GameState, location: &str) -> Result<(), SaveError> {
        self.shelf.save(slot, g, location);
        Ok(())
    }

    pub fn load(&self, slot: i64) -> Result<Option<GameState>, SaveError> {
        Ok(self.shelf.load(slot))
    }

    pub fn delete(&mut self, slot: i64) -> Result<(), SaveError> {
        self.shelf.delete(slot);
        Ok(())
    }

    /// The page keeps the only copy; Export is the player's backup.
    pub fn backup(&mut self, _min_gap: u64) -> Result<Option<PathBuf>, SaveError> {
        Ok(None)
    }

    pub fn cache_get(&self, _key: &str) -> Result<Option<String>, SaveError> {
        Ok(None)
    }

    pub fn cache_put(&self, _key: &str, _value: &str) -> Result<(), SaveError> {
        Ok(())
    }
}
