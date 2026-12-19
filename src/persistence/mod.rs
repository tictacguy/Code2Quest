//! Saving and loading games. On a computer saves live in a SQLite file (see `sqlite`). The
//! online version keeps them in memory (see `offline`), and the page keeps them in the
//! browser as one JSON text, the cassette (see `cassette`).

pub mod cassette;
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

/// A damaged save file found at open time: where it was moved, and the backup put in its place.
/// The message is made when it is shown, in the language of the moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Recovered {
    pub aside: String,
    pub backup: Option<String>,
}

impl Recovered {
    pub fn text(&self) -> String {
        use crate::lang::trf;
        match &self.backup {
            Some(b) => trf(
                "The save file was damaged. It was moved to {aside} and the backup from {backup} was restored.",
                &[("aside", &self.aside), ("backup", b)],
            ),
            None => trf(
                "The save file was damaged and moved to {aside}. No backup was available.",
                &[("aside", &self.aside)],
            ),
        }
    }
}

/// Seconds since the Unix epoch.
pub fn now() -> u64 {
    crate::clock::unix_secs()
}
