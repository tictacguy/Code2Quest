//! Keyboard input mapped to game actions, configurable through `keybindings.toml`.
//!
//! Movement keys (arrows and WASD) are matched before menu shortcuts, so letters used for
//! walking never open a menu. Letters are case-sensitive: `S` (save) is uppercase so that `s`
//! can walk.

use crate::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Act {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
    Menu,
    Inventory,
    Character,
    Party,
    Map,
    Journal,
    Codex,
    Bestiary,
    Save,
    Help,
    /// Held down, with an hourglass in the bag: the game runs faster.
    Hasten,
    /// Shows or hides the panel beside the map.
    Panel,
}

const ORDER: [(Act, &str); 18] = [
    (Act::Up, "up"),
    (Act::Down, "down"),
    (Act::Left, "left"),
    (Act::Right, "right"),
    (Act::Confirm, "confirm"),
    (Act::Cancel, "cancel"),
    (Act::Menu, "menu"),
    (Act::Inventory, "inventory"),
    (Act::Character, "character"),
    (Act::Party, "party"),
    (Act::Map, "map"),
    (Act::Journal, "journal"),
    (Act::Codex, "codex"),
    (Act::Bestiary, "bestiary"),
    (Act::Save, "save"),
    (Act::Help, "help"),
    (Act::Hasten, "hasten"),
    (Act::Panel, "panel"),
];

/// How many actions there are.
pub const ACTS: usize = ORDER.len();

impl Act {
    /// Every action, in the order of `keybindings.toml`.
    pub fn all() -> impl Iterator<Item = Act> {
        ORDER.iter().map(|(a, _)| *a)
    }

    /// The action's name in `keybindings.toml` and in the settings.
    pub fn name(self) -> &'static str {
        ORDER
            .iter()
            .find(|(a, _)| *a == self)
            .map(|(_, n)| *n)
            .unwrap_or_default()
    }

    pub fn parse(name: &str) -> Option<Act> {
        ORDER.iter().find(|(_, n)| *n == name).map(|(a, _)| *a)
    }

    /// Actions the game cannot be played without: they always keep at least one key.
    pub fn essential(self) -> bool {
        matches!(
            self,
            Act::Up | Act::Down | Act::Left | Act::Right | Act::Confirm | Act::Cancel | Act::Menu
        )
    }
}

/// The most keys one action can have.
pub const MAX_KEYS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Keymap {
    binds: Vec<(Act, Vec<String>)>,
}

#[derive(Deserialize)]
struct KeyFile(BTreeMap<String, Vec<String>>);

impl Keymap {
    pub fn default_text() -> &'static str {
        include_str!("../config/keybindings.toml")
    }

    pub fn parse(text: &str) -> Result<Keymap, String> {
        let file: KeyFile = toml::from_str(text).map_err(|e| format!("keybindings: {e}"))?;
        let mut binds = Vec::new();
        for (act, name) in ORDER {
            let keys = file.0.get(name).cloned().unwrap_or_default();
            for k in &keys {
                if parse_key(k).is_none() {
                    return Err(format!("keybindings: {name}: unknown key {k:?}"));
                }
            }
            binds.push((act, keys));
        }
        for k in file.0.keys() {
            if !ORDER.iter().any(|(_, n)| n == k) {
                return Err(format!("keybindings: unknown action {k:?}"));
            }
        }
        Ok(Keymap { binds })
    }

    pub fn load(dir: &std::path::Path) -> Keymap {
        let default = Keymap::parse(Self::default_text()).expect("built-in keybindings");
        match std::fs::read_to_string(dir.join("keybindings.toml")) {
            Ok(text) => Keymap::parse(&text).unwrap_or_else(|e| {
                tracing::warn!("{e}; using the default keys");
                default
            }),
            Err(_) => default,
        }
    }

    /// The keys of an action, by name.
    pub fn keys(&self, act: Act) -> &[String] {
        self.binds
            .iter()
            .find(|(a, _)| *a == act)
            .map(|(_, k)| k.as_slice())
            .unwrap_or_default()
    }

    pub fn set(&mut self, act: Act, keys: Vec<String>) {
        if let Some((_, k)) = self.binds.iter_mut().find(|(a, _)| *a == act) {
            *k = keys;
        }
    }

    /// The action a key belongs to, by name.
    pub fn owner(&self, key: &str) -> Option<Act> {
        self.binds
            .iter()
            .find(|(_, keys)| keys.iter().any(|k| k == key))
            .map(|(a, _)| *a)
    }

    /// These keys with the player's own for some actions (see `Settings::keys`). Names
    /// that are not actions are passed over.
    pub fn with(&self, own: &BTreeMap<String, Vec<String>>) -> Keymap {
        let mut out = self.clone();
        for (name, keys) in own {
            if let Some(act) = Act::parse(name) {
                out.set(act, keys.clone());
            }
        }
        out
    }

    /// The actions whose keys differ from `base`, with their keys: what the settings keep.
    pub fn changes(&self, base: &Keymap) -> BTreeMap<String, Vec<String>> {
        Act::all()
            .filter(|a| self.keys(*a) != base.keys(*a))
            .map(|a| (a.name().to_string(), self.keys(a).to_vec()))
            .collect()
    }

    /// The action for a key press, if any.
    pub fn action(&self, key: &KeyEvent) -> Option<Act> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        self.binds
            .iter()
            .find(|(_, keys)| keys.iter().any(|k| parse_key(k) == Some(key.code)))
            .map(|(a, _)| *a)
    }

    /// First key bound to an action, for help text.
    pub fn label(&self, act: Act) -> String {
        self.binds
            .iter()
            .find(|(a, _)| *a == act)
            .and_then(|(_, k)| k.first().map(|k| display(k)))
            .unwrap_or_default()
    }
}

/// A key's name as the player reads it: arrows as arrows, Enter and Esc in words, and a
/// capital letter with Shift, since letters are shown as capitals (S walks, Shift+S saves).
pub fn display(name: &str) -> String {
    match name {
        n if n.len() == 1 && n.chars().all(|c| c.is_ascii_uppercase()) => {
            format!("{}+{n}", crate::lang::tr("Shift"))
        }
        "enter" => crate::lang::tr("Enter").into(),
        "esc" => "Esc".into(),
        "space" => crate::lang::tr("Space").into(),
        "up" => "▴".into(),
        "down" => "▾".into(),
        "left" => "◂".into(),
        "right" => "▸".into(),
        other => other.to_string(),
    }
}

/// The name `parse_key` reads for a key, or none for a key that cannot be bound.
pub fn key_name(code: KeyCode) -> Option<String> {
    Some(match code {
        KeyCode::Up => "up".into(),
        KeyCode::Down => "down".into(),
        KeyCode::Left => "left".into(),
        KeyCode::Right => "right".into(),
        KeyCode::Enter => "enter".into(),
        KeyCode::Esc => "esc".into(),
        KeyCode::Char(' ') => "space".into(),
        KeyCode::Backspace => "backspace".into(),
        KeyCode::Tab => "tab".into(),
        KeyCode::PageUp => "pageup".into(),
        KeyCode::PageDown => "pagedown".into(),
        KeyCode::F(1) => "f1".into(),
        KeyCode::Char(c) if !c.is_control() => c.to_string(),
        _ => return None,
    })
}

pub fn parse_key(name: &str) -> Option<KeyCode> {
    Some(match name {
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "enter" => KeyCode::Enter,
        "esc" => KeyCode::Esc,
        "space" => KeyCode::Char(' '),
        "backspace" => KeyCode::Backspace,
        "tab" => KeyCode::Tab,
        "pageup" => KeyCode::PageUp,
        "pagedown" => KeyCode::PageDown,
        "f1" => KeyCode::F(1),
        s if s.chars().count() == 1 => KeyCode::Char(s.chars().next().unwrap()),
        _ => return None,
    })
}

/// Ctrl+C always quits safely, whatever the bindings say.
pub fn is_force_quit(key: &KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::from(code)
    }

    #[test]
    fn default_bindings_work() {
        let k = Keymap::parse(Keymap::default_text()).unwrap();
        assert_eq!(k.action(&key(KeyCode::Up)), Some(Act::Up));
        assert_eq!(k.action(&key(KeyCode::Char('w'))), Some(Act::Up));
        assert_eq!(k.action(&key(KeyCode::Enter)), Some(Act::Confirm));
        assert_eq!(k.action(&key(KeyCode::Char('i'))), Some(Act::Inventory));
        assert_eq!(k.action(&key(KeyCode::Char('k'))), Some(Act::Codex));
        assert_eq!(k.action(&key(KeyCode::Char('j'))), Some(Act::Journal));
        // 's' walks down, 'S' saves.
        assert_eq!(k.action(&key(KeyCode::Char('s'))), Some(Act::Down));
        assert_eq!(k.action(&key(KeyCode::Char('S'))), Some(Act::Save));
    }

    #[test]
    fn rejects_unknown_keys_and_actions() {
        assert!(Keymap::parse("up = [\"hyperspace\"]").is_err());
        assert!(Keymap::parse("teleport = [\"t\"]").is_err());
    }
}
