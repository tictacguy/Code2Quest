//! No saves: the online version runs in a browser tab and keeps nothing. The game never
//! opens a `Store` there, so these only exist for the code that would use one.

use super::{Recovered, SlotInfo};
use crate::game::GameState;
use std::path::PathBuf;

#[derive(Debug)]
pub enum SaveError {
    Off,
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("saving is off in the online version")
    }
}

pub struct Store {
    pub recovered: Option<Recovered>,
}

impl Store {
    pub fn open(_dir: &std::path::Path) -> Result<Store, SaveError> {
        Err(SaveError::Off)
    }

    pub fn list(&self) -> Result<Vec<SlotInfo>, SaveError> {
        Ok(Vec::new())
    }

    pub fn latest(&self) -> Result<Option<SlotInfo>, SaveError> {
        Ok(None)
    }

    pub fn save(&mut self, _slot: i64, _g: &GameState, _location: &str) -> Result<(), SaveError> {
        Err(SaveError::Off)
    }

    pub fn load(&self, _slot: i64) -> Result<Option<GameState>, SaveError> {
        Ok(None)
    }

    pub fn delete(&mut self, _slot: i64) -> Result<(), SaveError> {
        Err(SaveError::Off)
    }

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
