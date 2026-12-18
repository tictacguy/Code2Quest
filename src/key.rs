//! Keys as the game sees them, whatever sent them: a terminal or a browser page.

use std::ops::{BitOr, BitOrAssign};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyCode {
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    Delete,
    Esc,
    F(u8),
    Char(char),
    /// No key: a tick that only lets held keys act.
    Null,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KeyModifiers(u8);

impl KeyModifiers {
    pub const NONE: KeyModifiers = KeyModifiers(0);
    pub const SHIFT: KeyModifiers = KeyModifiers(1);
    pub const CONTROL: KeyModifiers = KeyModifiers(2);
    pub const ALT: KeyModifiers = KeyModifiers(4);

    pub fn contains(self, other: KeyModifiers) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for KeyModifiers {
    type Output = KeyModifiers;
    fn bitor(self, rhs: KeyModifiers) -> KeyModifiers {
        KeyModifiers(self.0 | rhs.0)
    }
}

impl BitOrAssign for KeyModifiers {
    fn bitor_assign(&mut self, rhs: KeyModifiers) {
        self.0 |= rhs.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyEventKind {
    Press,
    Repeat,
    Release,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyEvent {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
    pub kind: KeyEventKind,
}

impl KeyEvent {
    pub fn new(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new_with_kind(code, modifiers, KeyEventKind::Press)
    }

    pub fn new_with_kind(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind,
        }
    }
}

impl From<KeyCode> for KeyEvent {
    fn from(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }
}

/// A terminal key, as far as the game knows it; keys it has no use for become `Null`.
#[cfg(not(target_arch = "wasm32"))]
impl From<ratatui::crossterm::event::KeyEvent> for KeyEvent {
    fn from(k: ratatui::crossterm::event::KeyEvent) -> KeyEvent {
        use ratatui::crossterm::event::{KeyCode as C, KeyEventKind as K, KeyModifiers as M};
        let code = match k.code {
            C::Backspace => KeyCode::Backspace,
            C::Enter => KeyCode::Enter,
            C::Left => KeyCode::Left,
            C::Right => KeyCode::Right,
            C::Up => KeyCode::Up,
            C::Down => KeyCode::Down,
            C::Home => KeyCode::Home,
            C::End => KeyCode::End,
            C::PageUp => KeyCode::PageUp,
            C::PageDown => KeyCode::PageDown,
            C::Tab => KeyCode::Tab,
            C::Delete => KeyCode::Delete,
            C::Esc => KeyCode::Esc,
            C::F(n) => KeyCode::F(n),
            C::Char(c) => KeyCode::Char(c),
            _ => KeyCode::Null,
        };
        let mut modifiers = KeyModifiers::NONE;
        for (from, to) in [
            (M::SHIFT, KeyModifiers::SHIFT),
            (M::CONTROL, KeyModifiers::CONTROL),
            (M::ALT, KeyModifiers::ALT),
        ] {
            if k.modifiers.contains(from) {
                modifiers |= to;
            }
        }
        let kind = match k.kind {
            K::Press => KeyEventKind::Press,
            K::Repeat => KeyEventKind::Repeat,
            K::Release => KeyEventKind::Release,
        };
        KeyEvent::new_with_kind(code, modifiers, kind)
    }
}
