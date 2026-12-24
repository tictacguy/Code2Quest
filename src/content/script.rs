//! The small condition/action language used by dialogue, maps and quests.
//!
//! Content writes them as strings ("flag:met_hal", "give:herb:2", "quest:start:way_home").
//! They are parsed once at load time, so a typo is a startup error with the file and the text,
//! never a silent no-op in game. The engine is the only thing that executes actions; nothing
//! else (in particular the AI) can produce them.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestPhase {
    Available,
    Active,
    Done,
    Failed,
    Expired,
    Cancelled,
}

impl QuestPhase {
    pub fn parse(s: &str) -> Option<QuestPhase> {
        Some(match s {
            "available" => QuestPhase::Available,
            "active" => QuestPhase::Active,
            "done" => QuestPhase::Done,
            "failed" => QuestPhase::Failed,
            "expired" => QuestPhase::Expired,
            "cancelled" => QuestPhase::Cancelled,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    Flag(String),
    Quest(String, QuestPhase),
    Objective(String, String),
    Item(String, u32),
    Party(String),
    /// `place:thornwick`: the party is on a map of that place (`place` in the map's file).
    Place(String),
    Time(String),
    Gold(u32),
    Level(u32),
    Reputation(i32),
    Trust(String, f32),
    /// `faction:mudscrap.strength>=30`
    Faction(String, FactionStat, i32),
    /// `standing:thornwick>=10`: how the faction regards the party.
    Standing(String, i32),
    /// `event:wolf_pack`: a regional event is going on.
    Event(String),
    Chance(f64),
    Not(Box<Cond>),
    /// `any:flag:a|flag:b` holds when at least one of the listed conditions does, and
    /// `any2:item:a|item:b|item:c` when at least two do: this many, of these.
    Any(usize, Vec<Cond>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactionStat {
    Resources,
    Strength,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Set(String),
    /// `set:flag:12h`, `set:flag:1d`: the flag holds for a while, then clears by itself.
    SetFor(String, Lasting),
    Clear(String),
    Give(String, u32),
    Take(String, u32),
    Gold(i64),
    Xp(u32),
    QuestStart(String),
    QuestDone(String),
    QuestFail(String),
    ObjectiveDone(String, String),
    Recruit(String),
    Leave(String),
    Shop(String),
    Inn(u32),
    Heal,
    Chapel(u32),
    Battle {
        enemies: Vec<String>,
        win_flag: Option<String>,
        backdrop: Option<String>,
    },
    Rune(String),
    Codex(String),
    Warp(String, i32, i32),
    /// Where the party wakes after a defeat, until they next rest at an inn.
    Respawn(String, i32, i32),
    Scene(String),
    Reputation(i32),
    Trust(String, f32),
    /// `standing:thornwick:+3`
    Standing(String, i32),
    /// `end_event:wolf_pack`: the party put an end to a regional event.
    EndEvent(String),
    Remember(String, String),
    /// `end_chapter:1`: the chapter with this number ends.
    EndChapter(u32),
    /// `wake:6`: the night passes; it is the next day at this hour.
    Wake(u32),
    /// `wait:dusk`: time passes until the next start of that part of the day (dawn, day,
    /// dusk or night).
    Wait(String),
    /// `create:name`, `create:look`, `create:class`: the player makes that part of the hero
    /// now, over the scene (the class comes with its origin and talents).
    Create(String),
    /// `appear:ysmay:30:21`: in a scene on the map, someone shows at this cell (a door, the
    /// edge of the map), or out of it as soon as it is free.
    Appear(String, i32, i32),
    /// `walk:ysmay:30:12` or `walk:ysmay:front:2:1`: in a scene on the map, someone walks to
    /// a cell; the scene goes on once everyone walking has got there.
    Walk(String, Spot),
}

/// Where someone in a scene walks to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    At(i32, i32),
    /// Counted from the hero: `ahead` cells the way they face, `side` cells to their right
    /// (to their left if negative).
    Front {
        ahead: i32,
        side: i32,
    },
}

/// How long a flag set with a duration holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lasting {
    /// This many game hours.
    Hours(u32),
    /// Until dawn of this many days later: `1d` is until the next morning.
    Days(u32),
}

impl Lasting {
    /// `12h` (1 to 72 hours) or `2d` (1 to 30 days).
    pub fn parse(text: &str) -> Option<Lasting> {
        let (n, unit) = text.split_at(text.len().checked_sub(1)?);
        let n: u32 = n.parse().ok()?;
        match unit {
            "h" if (1..=72).contains(&n) => Some(Lasting::Hours(n)),
            "d" if (1..=30).contains(&n) => Some(Lasting::Days(n)),
            _ => None,
        }
    }
}

pub fn parse_cond(text: &str) -> Result<Cond, String> {
    let t = text.trim();
    if let Some(rest) = t.strip_prefix('!') {
        return Ok(Cond::Not(Box::new(parse_cond(rest)?)));
    }
    let (head, rest) = t.split_once(':').unwrap_or((t, ""));
    let bad = || format!("bad condition {text:?}");
    if let Some(need) = match head {
        "any" => Some(1),
        "any2" => Some(2),
        _ => None,
    } {
        // Split on every |, so an any: inside another is one condition alone, and fails.
        let list = rest
            .split('|')
            .map(parse_cond)
            .collect::<Result<Vec<_>, _>>()?;
        // With only as many as it needs, every one must hold: separate conditions say that.
        if list.len() <= need {
            return Err(format!(
                "{text:?}: {head}: lists at least {} conditions, split by |",
                need + 1
            ));
        }
        return Ok(Cond::Any(need, list));
    }
    let num = |s: &str| s.trim().parse::<u32>().map_err(|_| bad());
    Ok(match head {
        "flag" if !rest.is_empty() => Cond::Flag(rest.into()),
        "quest" => {
            let (id, phase) = rest.split_once('=').ok_or_else(bad)?;
            Cond::Quest(id.into(), QuestPhase::parse(phase).ok_or_else(bad)?)
        }
        "obj" => {
            let (q, o) = rest.split_once('.').ok_or_else(bad)?;
            Cond::Objective(q.into(), o.into())
        }
        "item" => match rest.split_once(">=") {
            Some((id, n)) => Cond::Item(id.into(), num(n)?),
            None if !rest.is_empty() => Cond::Item(rest.into(), 1),
            None => return Err(bad()),
        },
        "party" if !rest.is_empty() => Cond::Party(rest.into()),
        "place" if !rest.is_empty() => Cond::Place(rest.into()),
        "time" if matches!(rest, "dawn" | "day" | "dusk" | "night") => Cond::Time(rest.into()),
        "gold" => Cond::Gold(num(rest.trim_start_matches(">="))?),
        "level" => Cond::Level(num(rest.trim_start_matches(">="))?),
        "rep" => Cond::Reputation(rest.trim_start_matches(">=").parse().map_err(|_| bad())?),
        "trust" => {
            let (npc, v) = rest.split_once(">=").ok_or_else(bad)?;
            Cond::Trust(npc.into(), v.parse().map_err(|_| bad())?)
        }
        "faction" => {
            let (what, v) = rest.split_once(">=").ok_or_else(bad)?;
            let (id, stat) = what.split_once('.').ok_or_else(bad)?;
            let stat = match stat {
                "resources" => FactionStat::Resources,
                "strength" => FactionStat::Strength,
                _ => return Err(bad()),
            };
            Cond::Faction(id.into(), stat, v.parse().map_err(|_| bad())?)
        }
        "standing" => {
            let (id, v) = rest.split_once(">=").ok_or_else(bad)?;
            Cond::Standing(id.into(), v.parse().map_err(|_| bad())?)
        }
        "event" if !rest.is_empty() => Cond::Event(rest.into()),
        "chance" => Cond::Chance(rest.parse().map_err(|_| bad())?),
        _ => return Err(bad()),
    })
}

pub fn parse_action(text: &str) -> Result<Action, String> {
    let t = text.trim();
    let bad = || format!("bad action {text:?}");
    let parts: Vec<&str> = t.split(':').collect();
    let count = |i: usize| -> Result<u32, String> {
        parts
            .get(i)
            .map(|n| n.parse::<u32>().map_err(|_| bad()))
            .unwrap_or(Ok(1))
    };
    let arg = |i: usize| -> Result<String, String> {
        parts
            .get(i)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .ok_or_else(bad)
    };
    Ok(match parts[0] {
        "set" => match parts.get(2) {
            None => Action::Set(arg(1)?),
            Some(d) if parts.len() == 3 => Action::SetFor(
                arg(1)?,
                Lasting::parse(d).ok_or_else(|| {
                    format!("bad action {text:?}: a duration is 1h to 72h or 1d to 30d")
                })?,
            ),
            Some(_) => return Err(bad()),
        },
        "clear" => Action::Clear(arg(1)?),
        "give" => Action::Give(arg(1)?, count(2)?),
        "take" => Action::Take(arg(1)?, count(2)?),
        "gold" => Action::Gold(arg(1)?.trim_start_matches('+').parse().map_err(|_| bad())?),
        "xp" => Action::Xp(arg(1)?.parse().map_err(|_| bad())?),
        "quest" => match arg(1)?.as_str() {
            "start" => Action::QuestStart(arg(2)?),
            "done" => Action::QuestDone(arg(2)?),
            "fail" => Action::QuestFail(arg(2)?),
            _ => return Err(bad()),
        },
        "obj" => {
            let rest = arg(1)?;
            let (q, o) = rest.split_once('.').ok_or_else(bad)?;
            Action::ObjectiveDone(q.into(), o.into())
        }
        "recruit" => Action::Recruit(arg(1)?),
        "leave" => Action::Leave(arg(1)?),
        "shop" => Action::Shop(arg(1)?),
        "inn" => Action::Inn(arg(1)?.parse().map_err(|_| bad())?),
        "heal" => Action::Heal,
        "chapel" => Action::Chapel(arg(1)?.parse().map_err(|_| bad())?),
        "battle" => {
            // battle:enemy,enemy[|win_flag][@backdrop]
            let spec = t.strip_prefix("battle:").ok_or_else(bad)?;
            let (spec, backdrop) = match spec.split_once('@') {
                Some((s, b)) => (s, Some(b.to_string())),
                None => (spec, None),
            };
            let (list, flag) = match spec.split_once('|') {
                Some((l, f)) => (l, Some(f.to_string())),
                None => (spec, None),
            };
            let enemies: Vec<String> = list
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if enemies.is_empty() || enemies.len() > 6 {
                return Err(bad());
            }
            Action::Battle {
                enemies,
                win_flag: flag,
                backdrop,
            }
        }
        "rune" => Action::Rune(arg(1)?),
        "codex" => Action::Codex(arg(1)?),
        "warp" => Action::Warp(
            arg(1)?,
            arg(2)?.parse().map_err(|_| bad())?,
            arg(3)?.parse().map_err(|_| bad())?,
        ),
        "respawn" => Action::Respawn(
            arg(1)?,
            arg(2)?.parse().map_err(|_| bad())?,
            arg(3)?.parse().map_err(|_| bad())?,
        ),
        "scene" => Action::Scene(arg(1)?),
        "appear" if parts.len() == 4 => Action::Appear(
            arg(1)?,
            arg(2)?.parse().map_err(|_| bad())?,
            arg(3)?.parse().map_err(|_| bad())?,
        ),
        "walk" if parts.get(2) == Some(&"front") && (4..=5).contains(&parts.len()) => Action::Walk(
            arg(1)?,
            Spot::Front {
                ahead: arg(3)?.parse().map_err(|_| bad())?,
                side: match parts.get(4) {
                    Some(n) => n.trim_start_matches('+').parse().map_err(|_| bad())?,
                    None => 0,
                },
            },
        ),
        "walk" if parts.len() == 4 => Action::Walk(
            arg(1)?,
            Spot::At(
                arg(2)?.parse().map_err(|_| bad())?,
                arg(3)?.parse().map_err(|_| bad())?,
            ),
        ),
        "wait" => match parts.get(1).copied() {
            Some(p @ ("dawn" | "day" | "dusk" | "night")) if parts.len() == 2 => {
                Action::Wait(p.into())
            }
            _ => {
                return Err(format!(
                    "bad action {text:?}: wait for dawn, day, dusk or night"
                ));
            }
        },
        "rep" => Action::Reputation(arg(1)?.trim_start_matches('+').parse().map_err(|_| bad())?),
        "trust" => Action::Trust(
            arg(1)?,
            arg(2)?.trim_start_matches('+').parse().map_err(|_| bad())?,
        ),
        "standing" => Action::Standing(
            arg(1)?,
            arg(2)?.trim_start_matches('+').parse().map_err(|_| bad())?,
        ),
        "end_event" => Action::EndEvent(arg(1)?),
        "remember" => Action::Remember(arg(1)?, arg(2)?),
        "end_chapter" => match parts.get(1) {
            Some(n) => Action::EndChapter(n.parse().map_err(|_| bad())?),
            None => {
                return Err(format!(
                    "{text:?} needs the chapter it ends, as in end_chapter:1"
                ));
            }
        },
        "create" => match parts.get(1).copied() {
            Some(what @ ("name" | "look" | "class")) => Action::Create(what.into()),
            _ => {
                return Err(format!(
                    "{text:?} must be create:name, create:look or create:class"
                ));
            }
        },
        "wake" => match parts.get(1).map(|h| h.parse::<u32>()) {
            Some(Ok(h)) if h < 24 => Action::Wake(h),
            _ => return Err(format!("{text:?} needs an hour from 0 to 23, as in wake:6")),
        },
        _ => return Err(bad()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_conditions() {
        assert_eq!(parse_cond("flag:a").unwrap(), Cond::Flag("a".into()));
        assert_eq!(
            parse_cond("!flag:a").unwrap(),
            Cond::Not(Box::new(Cond::Flag("a".into())))
        );
        assert_eq!(
            parse_cond("quest:q=active").unwrap(),
            Cond::Quest("q".into(), QuestPhase::Active)
        );
        assert_eq!(
            parse_cond("item:herb>=3").unwrap(),
            Cond::Item("herb".into(), 3)
        );
        assert_eq!(
            parse_cond("time:night").unwrap(),
            Cond::Time("night".into())
        );
        assert_eq!(
            parse_cond("faction:mudscrap.strength>=30").unwrap(),
            Cond::Faction("mudscrap".into(), FactionStat::Strength, 30)
        );
        assert_eq!(
            parse_cond("standing:thornwick>=-5").unwrap(),
            Cond::Standing("thornwick".into(), -5)
        );
        assert_eq!(
            parse_cond("event:wolf_pack").unwrap(),
            Cond::Event("wolf_pack".into())
        );
        assert!(parse_cond("faction:mudscrap.gold>=3").is_err());
        assert!(parse_cond("time:noon").is_err());
        assert!(parse_cond("flagg:a").is_err());
        assert!(parse_cond("quest:q=maybe").is_err());
    }

    #[test]
    fn parses_any_of_a_list() {
        let flag = |f: &str| Cond::Flag(f.into());
        assert_eq!(
            parse_cond("any:flag:a|!flag:b").unwrap(),
            Cond::Any(1, vec![flag("a"), Cond::Not(Box::new(flag("b")))])
        );
        assert_eq!(
            parse_cond("any2:item:x|item:y|item:z>=2").unwrap(),
            Cond::Any(
                2,
                vec![
                    Cond::Item("x".into(), 1),
                    Cond::Item("y".into(), 1),
                    Cond::Item("z".into(), 2)
                ]
            )
        );
        assert_eq!(
            parse_cond("!any:flag:a|flag:b").unwrap(),
            Cond::Not(Box::new(Cond::Any(1, vec![flag("a"), flag("b")])))
        );
        for bad in ["any:flag:a", "any2:flag:a|flag:b", "any:", "any:flag:a|"] {
            assert!(parse_cond(bad).is_err(), "{bad}");
        }
        assert!(parse_cond("any:flag:a|flag:b|flagg:c").is_err());
        assert!(parse_cond("any:flag:a|any:flag:b|flag:c").is_err());
    }

    #[test]
    fn parses_actions() {
        assert_eq!(
            parse_action("give:herb:2").unwrap(),
            Action::Give("herb".into(), 2)
        );
        assert_eq!(parse_action("gold:-30").unwrap(), Action::Gold(-30));
        assert_eq!(
            parse_action("end_chapter:2").unwrap(),
            Action::EndChapter(2)
        );
        assert!(
            parse_action("end_chapter")
                .unwrap_err()
                .contains("end_chapter:1")
        );
        assert_eq!(parse_action("gold:+30").unwrap(), Action::Gold(30));
        assert_eq!(
            parse_action("battle:rat,rat|rats_gone@bd_ruins").unwrap(),
            Action::Battle {
                enemies: vec!["rat".into(), "rat".into()],
                win_flag: Some("rats_gone".into()),
                backdrop: Some("bd_ruins".into())
            }
        );
        assert_eq!(
            parse_action("warp:town:3:4").unwrap(),
            Action::Warp("town".into(), 3, 4)
        );
        assert_eq!(
            parse_action("standing:chapel:+3").unwrap(),
            Action::Standing("chapel".into(), 3)
        );
        assert_eq!(parse_action("wake:6").unwrap(), Action::Wake(6));
        assert_eq!(
            parse_action("create:look").unwrap(),
            Action::Create("look".into())
        );
        for bad in ["create", "create:hair", "create:"] {
            assert!(
                parse_action(bad).unwrap_err().contains("create:name"),
                "{bad}"
            );
        }
        for bad in ["wake", "wake:24", "wake:dawn"] {
            assert!(parse_action(bad).unwrap_err().contains("wake:6"), "{bad}");
        }
        assert!(parse_action("give").is_err());
        assert!(parse_action("explode:all").is_err());
        assert!(parse_action("battle:").is_err());
    }
}
