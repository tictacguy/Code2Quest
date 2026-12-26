//! Code2Quest: The Eternal Codex. A turn-based fantasy RPG that runs in the browser.
//!
//! See ARCHITECTURE.md for how the modules fit together.

pub mod ai;
pub mod app;
pub mod assets;
pub mod clock;
pub mod combat;
pub mod content;
pub mod dungeon;
pub mod events;
pub mod field;
pub mod game;
pub mod input;
pub mod key;
pub mod lang;
pub mod persistence;
pub mod render;
pub mod rng;
pub mod ui;
pub mod web;
pub mod world;

/// The version the game shows: on the title and for `--version`. It starts with Cargo's own
/// version, and is kept here because it may have a fourth number, which that one cannot carry.
pub const GAME_VERSION: &str = "0.1.3.1";
