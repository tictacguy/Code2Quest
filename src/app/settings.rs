//! Player settings, stored as `settings.toml` in the data folder. Defaults come from
//! `config/default.toml`.

use crate::lang::Lang;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub text_speed: String,
    pub battle_speed: String,
    pub effects: bool,
    /// At most this many game days pass while the game is closed (0 turns it off).
    pub days_away: u32,
    /// `auto` (the system's or browser's language), or a language code (`en`, `it`).
    pub language: String,
    /// The first-steps card (which keys walk, talk and open the menu) was read and closed.
    pub guide_seen: bool,
    /// The panel beside the map is shown; hidden, the map takes the whole screen.
    pub panel: bool,
    /// The player's own keys for some actions, by action name (see `input::Keymap::with`);
    /// the others keep the default keys. Last, so `settings.toml` writes it as a table.
    pub keys: BTreeMap<String, Vec<String>>,
}

pub const DEFAULTS: &str = include_str!("../../config/default.toml");

impl Default for Settings {
    fn default() -> Self {
        Settings {
            text_speed: "normal".into(),
            battle_speed: "normal".into(),
            effects: true,
            days_away: 3,
            language: "auto".into(),
            guide_seen: false,
            panel: true,
            keys: BTreeMap::new(),
        }
    }
}

/// The choices offered for each setting, in cycling order.
pub const TEXT_SPEEDS: [&str; 4] = ["slow", "normal", "fast", "instant"];
pub const BATTLE_SPEEDS: [&str; 3] = ["slow", "normal", "fast"];
pub const DAYS_AWAY: [u32; 4] = [0, 1, 3, 7];
pub const LANGUAGES: [&str; 3] = ["auto", "en", "it"];
/// Real time away that counts as one game day of the world moving on.
pub const AWAY_SECONDS_PER_DAY: u64 = 8 * 3600;

impl Settings {
    pub fn load(dir: Option<&Path>) -> Settings {
        let base: Settings = toml::from_str(DEFAULTS).unwrap_or_default();
        let Some(dir) = dir else { return base };
        match std::fs::read_to_string(dir.join("settings.toml")) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                tracing::warn!("settings.toml: {e}; using defaults");
                base
            }),
            Err(_) => base,
        }
        .sanitized()
    }

    pub fn save(&self, dir: Option<&Path>) {
        let Some(dir) = dir else { return };
        match toml::to_string(self) {
            Ok(text) => {
                // Write then rename, so a crash never leaves half a file.
                let tmp = dir.join("settings.toml.tmp");
                if std::fs::write(&tmp, text).is_ok() {
                    let _ = std::fs::rename(&tmp, dir.join("settings.toml"));
                }
            }
            Err(e) => tracing::warn!("could not write settings: {e}"),
        }
    }

    /// These settings with the ones in `over` (a cassette's, see `persistence::cassette`),
    /// taken one at a time: a field of the wrong type or an unknown one is passed over, and a
    /// value that is not offered becomes the default, as in `settings.toml`.
    pub fn merged(&self, over: &serde_json::Map<String, serde_json::Value>) -> Settings {
        let mut out = self.clone();
        for (key, value) in over {
            let Ok(serde_json::Value::Object(mut fields)) = serde_json::to_value(&out) else {
                break;
            };
            if let Some(field) = fields.get_mut(key) {
                *field = value.clone();
                if let Ok(s) = serde_json::from_value(serde_json::Value::Object(fields)) {
                    out = s;
                }
            }
        }
        out.sanitized()
    }

    fn sanitized(mut self) -> Settings {
        fn pick(v: &mut String, allowed: &[&str], default: &str) {
            if !allowed.contains(&v.as_str()) {
                *v = default.into();
            }
        }
        pick(&mut self.text_speed, &TEXT_SPEEDS, "normal");
        pick(&mut self.battle_speed, &BATTLE_SPEEDS, "normal");
        pick(&mut self.language, &LANGUAGES, "auto");
        if !DAYS_AWAY.contains(&self.days_away) {
            self.days_away = 3;
        }
        // Unknown actions and keys are dropped, each key is kept once, and no action has
        // more than `MAX_KEYS`.
        let mut seen = std::collections::BTreeSet::new();
        self.keys
            .retain(|name, _| crate::input::Act::parse(name).is_some());
        for keys in self.keys.values_mut() {
            keys.retain(|k| crate::input::parse_key(k).is_some() && seen.insert(k.clone()));
            keys.truncate(crate::input::MAX_KEYS);
        }
        // An action the game needs never ends up with no key: it goes back to its defaults.
        self.keys.retain(|name, keys| {
            !keys.is_empty() || !crate::input::Act::parse(name).is_some_and(|a| a.essential())
        });
        self
    }

    /// Game days the world moves on after `seconds` of real time away: one per eight hours,
    /// never more than the player allows.
    pub fn days_for(&self, seconds: u64) -> u64 {
        (seconds / AWAY_SECONDS_PER_DAY).min(u64::from(self.days_away))
    }

    /// The language chosen, or `system` when the choice is `auto`.
    pub fn lang(&self, system: Lang) -> Lang {
        Lang::parse(&self.language).unwrap_or(system)
    }

    /// Characters revealed per frame in dialogue.
    pub fn chars_per_frame(&self) -> usize {
        match self.text_speed.as_str() {
            "slow" => 1,
            "fast" => 4,
            "instant" => 10_000,
            _ => 2,
        }
    }

    /// Frames between battle messages.
    pub fn battle_delay(&self) -> u32 {
        match self.battle_speed.as_str() {
            "slow" => 30,
            "fast" => 9,
            _ => 18,
        }
    }
}

/// Next value in a cycle of choices (`dir` is +1 or -1).
pub fn cycle(current: &str, choices: &[&str], dir: i32) -> String {
    let i = choices.iter().position(|c| *c == current).unwrap_or(0) as i32;
    let n = choices.len() as i32;
    choices[((i + dir).rem_euclid(n)) as usize].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_parse_and_round_trip() {
        let s: Settings = toml::from_str(DEFAULTS).unwrap();
        assert_eq!(s, Settings::default());
        let dir = std::env::temp_dir().join(format!("c2q-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut t = s.clone();
        t.text_speed = "fast".into();
        t.save(Some(&dir));
        assert_eq!(Settings::load(Some(&dir)), t);
        std::fs::write(dir.join("settings.toml"), "text_speed = \"warp\"").unwrap();
        assert_eq!(Settings::load(Some(&dir)).text_speed, "normal");
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(cycle("fast", &TEXT_SPEEDS, 1), "instant");
        assert_eq!(cycle("slow", &TEXT_SPEEDS, -1), "instant");
        // Offline progression is bounded by the setting.
        let s = Settings::default();
        assert_eq!(s.days_for(7 * 3600), 0);
        assert_eq!(s.days_for(17 * 3600), 2);
        assert_eq!(s.days_for(400 * 24 * 3600), 3);
        let off = Settings {
            days_away: 0,
            ..Settings::default()
        };
        assert_eq!(off.days_for(400 * 24 * 3600), 0);
    }

    #[test]
    fn old_files_with_terminal_settings_still_load() {
        let dir = std::env::temp_dir().join(format!("c2q-settings-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("settings.toml"),
            "text_speed = \"fast\"\nzoom = \"compact\"\ndisplay = \"256\"\ndays_away = 7\n",
        )
        .unwrap();
        let s = Settings::load(Some(&dir));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(s.text_speed, "fast");
        assert_eq!(s.days_away, 7);
    }
}
