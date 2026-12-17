//! Keyboard input mapped to game actions, configurable through `keybindings.toml`.
//!
//! Movement keys (arrows and WASD) are matched before menu shortcuts, so letters used for
//! walking never open a menu. Letters are case-sensitive: `S` (save) is uppercase so that `s`
//! can walk.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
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
}

const ORDER: [(Act, &str); 16] = [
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
];

#[derive(Clone, Debug)]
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
            .and_then(|(_, k)| k.first().cloned())
            .map(|k| match k.as_str() {
                "enter" => "Enter".into(),
                "esc" => "Esc".into(),
                other => other.to_string(),
            })
            .unwrap_or_default()
    }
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
    use ratatui::crossterm::event::KeyEventState;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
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
