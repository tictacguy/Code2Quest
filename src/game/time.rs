//! Game time. The world runs on game minutes: walking, resting and travel advance it.
//! Nothing waits on the real clock except the bounded offline catch-up (see `world`).

use crate::lang::{tr, trf};
use serde::{Deserialize, Serialize};

pub const MINUTES_PER_DAY: u64 = 24 * 60;
pub const DAYS_PER_SEASON: u64 = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DayPhase {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl DayPhase {
    /// The part of the day as the player reads it.
    pub fn name(self) -> &'static str {
        match self {
            DayPhase::Dawn => tr("Dawn"),
            DayPhase::Day => tr("Day"),
            DayPhase::Dusk => tr("Dusk"),
            DayPhase::Night => tr("Night"),
        }
    }

    /// The id that conditions and the AI use.
    pub fn label(self) -> &'static str {
        match self {
            DayPhase::Dawn => "dawn",
            DayPhase::Day => "day",
            DayPhase::Dusk => "dusk",
            DayPhase::Night => "night",
        }
    }

    /// The part of the day a label names: "dawn", "day", "dusk" or "night".
    pub fn from_label(label: &str) -> Option<DayPhase> {
        [
            DayPhase::Dawn,
            DayPhase::Day,
            DayPhase::Dusk,
            DayPhase::Night,
        ]
        .into_iter()
        .find(|p| p.label() == label)
    }

    /// The hour it begins.
    pub fn start_hour(self) -> u64 {
        match self {
            DayPhase::Dawn => 5,
            DayPhase::Day => 7,
            DayPhase::Dusk => 18,
            DayPhase::Night => 20,
        }
    }
}

/// The days of the week and the seasons, in the language in use.
fn weekdays() -> [&'static str; 7] {
    [
        tr("Firstday"),
        tr("Tideday"),
        tr("Hearthday"),
        tr("Marketday"),
        tr("Windday"),
        tr("Lanternday"),
        tr("Restday"),
    ]
}

fn seasons() -> [&'static str; 4] {
    [tr("Thaw"), tr("Bloom"), tr("Harvest"), tr("Frost")]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GameTime(pub u64);

impl GameTime {
    pub fn day(self) -> u64 {
        self.0 / MINUTES_PER_DAY + 1
    }
    pub fn hour(self) -> u64 {
        (self.0 % MINUTES_PER_DAY) / 60
    }
    pub fn minute(self) -> u64 {
        self.0 % 60
    }
    /// Minutes since midnight.
    pub fn of_day(self) -> u64 {
        self.0 % MINUTES_PER_DAY
    }
    pub fn phase(self) -> DayPhase {
        match self.hour() {
            5..=6 => DayPhase::Dawn,
            7..=17 => DayPhase::Day,
            18..=19 => DayPhase::Dusk,
            _ => DayPhase::Night,
        }
    }
    pub fn weekday(self) -> &'static str {
        weekdays()[((self.day() - 1) % 7) as usize]
    }
    pub fn season(self) -> &'static str {
        seasons()[(((self.day() - 1) / DAYS_PER_SEASON) % 4) as usize]
    }
    pub fn advance(&mut self, minutes: u64) {
        self.0 += minutes;
    }
    /// Advance to the next given hour (e.g. 7 for "the next morning").
    pub fn advance_to_hour(&mut self, hour: u64) {
        let now = self.0 % MINUTES_PER_DAY;
        let target = hour * 60;
        let wait = if target > now {
            target - now
        } else {
            MINUTES_PER_DAY - now + target
        };
        self.0 += wait;
    }
    /// Let time pass until `phase` next begins: today if it is still to come, else tomorrow.
    pub fn wait_for(&mut self, phase: DayPhase) {
        self.advance_to_hour(phase.start_hour());
    }
    /// Dawn of the day `days` after this one, in minutes.
    pub fn dawn_after(self, days: u64) -> u64 {
        (self.0 / MINUTES_PER_DAY + days) * MINUTES_PER_DAY + DayPhase::Dawn.start_hour() * 60
    }
    /// Sleep through the night: the next day of the calendar, at `hour`:00.
    pub fn wake(&mut self, hour: u64) {
        self.0 = (self.0 / MINUTES_PER_DAY + 1) * MINUTES_PER_DAY + hour * 60;
    }
    /// How dark the world looks, 0 (noon) to 1 (midnight), in coarse steps.
    pub fn darkness(self) -> f32 {
        match self.phase() {
            DayPhase::Day => 0.0,
            DayPhase::Dawn => 0.25,
            DayPhase::Dusk => 0.3,
            DayPhase::Night => 0.55,
        }
    }
    pub fn clock(self) -> String {
        format!("{:02}:{:02}", self.hour(), self.minute())
    }
    pub fn long(self) -> String {
        trf(
            "{weekday}, day {day} of {season}",
            &[
                ("weekday", self.weekday()),
                ("day", &((self.day() - 1) % DAYS_PER_SEASON + 1).to_string()),
                ("season", self.season()),
            ],
        )
    }

    /// The date in a few words, for the side panel: "Firstday 1 Bloom".
    pub fn short(self) -> String {
        trf(
            "{weekday} {day} {season}",
            &[
                ("weekday", self.weekday()),
                ("day", &((self.day() - 1) % DAYS_PER_SEASON + 1).to_string()),
                ("season", self.season()),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_and_calendar() {
        let t = GameTime(8 * 60);
        assert_eq!(t.day(), 1);
        assert_eq!(t.phase(), DayPhase::Day);
        assert_eq!(GameTime(22 * 60).phase(), DayPhase::Night);
        assert_eq!(GameTime(5 * 60).phase(), DayPhase::Dawn);
        assert_eq!(GameTime(MINUTES_PER_DAY * 7).weekday(), "Firstday");
        assert_eq!(GameTime(MINUTES_PER_DAY * 28).season(), "Bloom");
    }

    #[test]
    fn advance_to_next_morning() {
        let mut t = GameTime(22 * 60);
        t.advance_to_hour(7);
        assert_eq!(t.day(), 2);
        assert_eq!(t.hour(), 7);
        let mut t = GameTime(6 * 60);
        t.advance_to_hour(7);
        assert_eq!((t.day(), t.hour()), (1, 7));
    }
}
