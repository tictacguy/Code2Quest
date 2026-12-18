//! Saving and loading games. On a computer saves live in a SQLite file (see `sqlite`). The
//! online version in the browser does not save (see `offline`): it says so on the title screen.

pub mod paths;

#[cfg(target_arch = "wasm32")]
mod offline;
#[cfg(not(target_arch = "wasm32"))]
mod sqlite;

#[cfg(target_arch = "wasm32")]
pub use offline::*;
#[cfg(not(target_arch = "wasm32"))]
pub use sqlite::*;

/// What the list of saves shows about one slot.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotInfo {
    pub slot: i64,
    pub hero: String,
    pub level: u32,
    pub location: String,
    pub play_seconds: u64,
    pub game_minute: u64,
    pub saved_at: u64,
    pub chapter: u32,
}

/// Seconds since the Unix epoch.
pub fn now() -> u64 {
    crate::clock::unix_secs()
}
