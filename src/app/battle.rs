//! The battle screen. The party chooses commands, `Battle::resolve_round` decides everything,
//! and this screen plays the returned events back one by one with numbers, flashes and
//! effects. No combat rule lives here.

use super::{App, Card, CardKind, Flow, Mode};
use crate::combat::{Aim, Battle, Command, Ev, Outcome, Side, Unit};
use crate::content::{ItemKind, SkillKind, Status, Target};
use crate::input::Act;
use crate::lang::{tr, trf};
use crate::render::{Canvas, DrawOpts, Rgb};
use crate::rng::Rng;
use crate::ui::{self, INK};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use std::collections::VecDeque;

/// The commands, in order.
fn commands() -> [&'static str; 5] {
    [
        tr("Fight"),
        tr("Skills"),
        tr("Items"),
        tr("Defend"),
        tr("Run"),
    ]
}

#[derive(Clone, Debug, PartialEq)]
enum Pending {
    Attack,
    Skill(String),
    Item(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Menu {
    Top(usize),
    List {
        skills: bool,
        entries: Vec<String>,
        cursor: usize,
    },
    Target {
        pending: Pending,
        list: Vec<usize>,
        cursor: usize,
        back: Box<Menu>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Intro,
    Command,
    Play,
    Won,
    Lost,
}

struct Popup {
    unit: usize,
    text: String,
    color: Rgb,
    age: u32,
}

pub struct BattleUi {
    b: Battle,
    backdrop: String,
    win_flag: Option<String>,
    phase: Phase,
    log: VecDeque<String>,
    actors: Vec<usize>,
    cur: usize,
    cmds: Vec<(usize, Command)>,
    menu: Menu,
    events: VecDeque<Ev>,
    wait: u32,
    acting: Option<usize>,
    flash: Vec<(usize, u32)>,
    popups: Vec<Popup>,
    fx: Option<(usize, String, u32)>,
    gone: Vec<bool>,
    fading: Vec<(usize, u32)>,
    shown_hp: Vec<i32>,
    shown_mp: Vec<i32>,
    shake: u32,
    result: Vec<String>,
    age: u64,
    /// All commands are in; resolve on the next chance.
    resolve_pending: bool,
    /// Each unit's sprite from behind (`back_<class>`), for party members whose class has
    /// one. When the whole party has them, the battle is laid out with the party in front.
    backs: Vec<Option<String>>,
    /// A boss is among the enemies: seen from behind, the party stands in a line at the
    /// bottom middle and the boss, enlarged, above it.
    boss_fight: bool,
}

impl BattleUi {
    /// The picture behind the battle.
    pub fn backdrop(&self) -> &str {
        &self.backdrop
    }

    pub fn new(
        app: &mut App,
        enemies: &[String],
        win_flag: Option<String>,
        backdrop: Option<String>,
    ) -> Option<BattleUi> {
        let content = &app.ctx.content;
        let s = app.session.as_mut()?;
        let g = &mut s.g;
        let party: Vec<Unit> = g
            .active
            .iter()
            .filter_map(|id| g.party.iter().find(|c| &c.id == id))
            .map(|c| Unit::from_character(c, content, &g.runes))
            .collect();
        let defs: Vec<&crate::content::EnemyDef> = enemies
            .iter()
            .filter_map(|e| content.enemies.get(e))
            .collect();
        if defs.is_empty() || party.is_empty() {
            return None;
        }
        for e in enemies {
            g.saw_enemy(e);
        }
        let art = &app.ctx.art;
        // Each member's own sprite from behind, `back_<id>`, else their class's.
        let backs: Vec<Option<String>> = party
            .iter()
            .map(|u| {
                let class = &g.party.iter().find(|c| c.id == u.id)?.class;
                [format!("back_{}", u.id), format!("back_{class}")]
                    .into_iter()
                    .find(|id| art.sprite(id).is_some())
            })
            .collect();
        let seed = g.rng.next_u64();
        let b = Battle::new(party, &defs, Rng::new(seed));
        let night = g.time.phase() == crate::game::DayPhase::Night;
        let table_bd = s
            .field
            .table(content, g.x, g.y)
            .and_then(|t| t.backdrop.clone());
        let boss_fight = defs.iter().any(|d| d.boss);
        // A boss fights in its own arena, `bd_<its sprite>`, by day and by night.
        let arena = defs
            .iter()
            .filter(|d| d.boss)
            .map(|d| format!("bd_{}", d.sprite))
            .find(|id| app.ctx.art.sprite(id).is_some());
        let backdrop = backdrop.or(arena.clone()).or(table_bd).unwrap_or_else(|| {
            match s.field.kind {
                crate::content::MapKind::Dungeon => "bd_ruins",
                _ => "bd_vale",
            }
            .into()
        });
        let backdrop = if night && arena.as_ref() != Some(&backdrop) {
            night_backdrop(backdrop, &app.ctx.art)
        } else {
            backdrop
        };
        let names: Vec<String> = b
            .side(Side::Enemy)
            .iter()
            .map(|i| b.units[*i].name.clone())
            .collect();
        let intro = if names.len() == 1 {
            trf("{name} blocks the way!", &[("name", &names[0])])
        } else {
            trf("{names} draw near!", &[("names", &join_names(&names))])
        };
        let n = b.units.len();
        let backs = (0..n)
            .map(|i| match b.units[i].side {
                Side::Party => backs.get(i).cloned().flatten(),
                Side::Enemy => None,
            })
            .collect();
        let mut ui = BattleUi {
            shown_hp: b.units.iter().map(|u| u.hp).collect(),
            shown_mp: b.units.iter().map(|u| u.mp).collect(),
            gone: vec![false; n],
            b,
            backdrop,
            win_flag,
            phase: Phase::Intro,
            log: VecDeque::new(),
            actors: Vec::new(),
            cur: 0,
            cmds: Vec::new(),
            menu: Menu::Top(0),
            events: VecDeque::new(),
            wait: 24,
            acting: None,
            flash: Vec::new(),
            popups: Vec::new(),
            fx: None,
            fading: Vec::new(),
            shake: 0,
            result: Vec::new(),
            age: 0,
            resolve_pending: false,
            backs,
            boss_fight,
        };
        ui.say(intro);
        Some(ui)
    }

    fn say(&mut self, text: impl Into<String>) {
        self.log.push_back(text.into());
        while self.log.len() > 30 {
            self.log.pop_front();
        }
    }

    fn name(&self, i: usize) -> String {
        self.b.units[i].name.clone()
    }

    fn begin_round(&mut self) {
        self.actors = self
            .b
            .side(Side::Party)
            .into_iter()
            .filter(|i| {
                let u = &self.b.units[*i];
                u.alive() && !u.has(Status::Sleep) && !u.has(Status::Stun)
            })
            .collect();
        self.cur = 0;
        self.cmds.clear();
        self.menu = Menu::Top(0);
        self.acting = None;
        self.phase = Phase::Command;
        if self.actors.is_empty() {
            self.resolve_pending = true;
        }
    }

    fn actor(&self) -> Option<usize> {
        self.actors.get(self.cur).copied()
    }

    /// Items still in the bag after the commands already chosen this round.
    fn available(&self, app: &App, item: &str) -> u32 {
        let have = app.session.as_ref().map(|s| s.g.count(item)).unwrap_or(0);
        let used = self
            .cmds
            .iter()
            .filter(|(_, c)| matches!(c, Command::Item(i, _) if i == item))
            .count() as u32;
        have.saturating_sub(used)
    }

    fn usable_items(&self, app: &App) -> Vec<String> {
        let content = &app.ctx.content;
        let Some(s) = app.session.as_ref() else {
            return Vec::new();
        };
        s.g.inventory
            .keys()
            .filter(|i| {
                let d = content.item(i);
                d.kind == ItemKind::Consumable
                    && d.use_effect
                        .as_ref()
                        .is_some_and(|u| !u.field_only && !u.warp_home)
                    && self.available(app, i) > 0
            })
            .cloned()
            .collect()
    }

    fn push_command(&mut self, cmd: Command) {
        let Some(a) = self.actor() else { return };
        self.cmds.retain(|(i, _)| *i != a);
        let escape = cmd == Command::Escape;
        self.cmds.push((a, cmd));
        self.cur += 1;
        self.menu = Menu::Top(0);
        if escape || self.cur >= self.actors.len() {
            self.resolve_pending = true;
        }
    }

    fn resolve(&mut self, app: &mut App) {
        self.resolve_pending = false;
        let content = &app.ctx.content;
        let Some(s) = app.session.as_mut() else {
            return;
        };
        for (i, u) in self.b.units.iter().enumerate() {
            self.shown_hp[i] = u.hp;
            self.shown_mp[i] = u.mp;
        }
        let ev = self
            .b
            .resolve_round(&self.cmds, content, &mut s.g.inventory);
        self.events = ev.into();
        self.phase = Phase::Play;
        self.wait = 2;
    }

    /// Targets for a pending command, or None when it needs no choice.
    fn targets_for(&self, app: &App, p: &Pending) -> Result<Option<Vec<usize>>, Aim> {
        let content = &app.ctx.content;
        let actor = self.actor().unwrap_or(0);
        let enemies = self.b.living(Side::Enemy);
        let allies = self.b.living(Side::Party);
        let fallen: Vec<usize> = self
            .b
            .side(Side::Party)
            .into_iter()
            .filter(|i| !self.b.units[*i].alive())
            .collect();
        let target = match p {
            Pending::Attack => Target::Enemy,
            Pending::Skill(id) => content.skill(id).target,
            Pending::Item(id) => {
                let u = content.item(id).use_effect.clone().unwrap_or_default();
                if u.escape {
                    Target::SelfOnly
                } else if u.damage > 0 {
                    if u.all {
                        Target::AllEnemies
                    } else {
                        Target::Enemy
                    }
                } else if u.revive > 0.0 {
                    Target::DeadAlly
                } else if u.all {
                    Target::AllAllies
                } else {
                    Target::Ally
                }
            }
        };
        match target {
            Target::Enemy => Ok(Some(enemies)),
            Target::Ally => Ok(Some(allies)),
            Target::DeadAlly => Ok(Some(fallen)),
            Target::AllEnemies => Err(Aim::AllEnemies),
            Target::AllAllies => Err(Aim::AllAllies),
            Target::SelfOnly => Err(Aim::One(actor)),
        }
    }

    fn choose(&mut self, app: &App, p: Pending, back: Menu) {
        match self.targets_for(app, &p) {
            Ok(Some(list)) if !list.is_empty() => {
                // Healing starts on the most hurt ally.
                let cursor = if matches!(p, Pending::Attack) {
                    0
                } else {
                    list.iter()
                        .enumerate()
                        .min_by_key(|(_, i)| {
                            let u = &self.b.units[**i];
                            if u.side == Side::Party && u.max_hp > 0 {
                                u.hp * 100 / u.max_hp
                            } else {
                                0
                            }
                        })
                        .map(|(k, _)| k)
                        .unwrap_or(0)
                };
                self.menu = Menu::Target {
                    pending: p,
                    list,
                    cursor,
                    back: Box::new(back),
                };
            }
            Ok(_) => self.say(tr("There's no one to target.")),
            Err(aim) => self.finish(p, aim),
        }
    }

    fn finish(&mut self, p: Pending, aim: Aim) {
        let cmd = match (p, aim) {
            (Pending::Attack, Aim::One(t)) => Command::Attack(t),
            (Pending::Attack, _) => return,
            (Pending::Skill(s), a) => Command::Skill(s, a),
            (Pending::Item(i), a) => Command::Item(i, a),
        };
        self.push_command(cmd);
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        match self.phase {
            Phase::Intro => {
                if matches!(act, Some(Act::Confirm | Act::Cancel)) {
                    self.begin_round();
                }
            }
            Phase::Play => {
                // Confirm speeds playback up.
                if matches!(act, Some(Act::Confirm)) {
                    self.wait = self.wait.min(2);
                }
            }
            Phase::Won => {
                if matches!(act, Some(Act::Confirm | Act::Cancel)) && self.age > 20 {
                    app.autosave(false);
                    return Flow::Close;
                }
            }
            Phase::Lost => {
                if matches!(act, Some(Act::Confirm | Act::Cancel)) {
                    return defeat();
                }
            }
            Phase::Command => self.command_key(app, act),
        }
        if self.resolve_pending {
            self.resolve(app);
        }
        Flow::Stay
    }

    fn command_key(&mut self, app: &mut App, act: Option<Act>) {
        let content = &app.ctx.content;
        let Some(actor) = self.actor() else { return };
        let menu = self.menu.clone();
        match menu {
            Menu::Top(c) => match act {
                Some(Act::Up) => self.menu = Menu::Top((c + 4) % 5),
                Some(Act::Down) => self.menu = Menu::Top((c + 1) % 5),
                Some(Act::Cancel) => {
                    if self.cur > 0 {
                        self.cur -= 1;
                        let prev = self.actors[self.cur];
                        self.cmds.retain(|(i, _)| *i != prev);
                    }
                }
                Some(Act::Confirm) => match c {
                    0 => self.choose(app, Pending::Attack, Menu::Top(0)),
                    1 => {
                        let entries = self.b.units[actor].skills.clone();
                        if entries.is_empty() {
                            self.say(trf(
                                "{name} has no skills yet.",
                                &[("name", &self.name(actor))],
                            ));
                        } else {
                            self.menu = Menu::List {
                                skills: true,
                                entries,
                                cursor: 0,
                            };
                        }
                    }
                    2 => {
                        let entries = self.usable_items(app);
                        if entries.is_empty() {
                            self.say(tr("You have nothing to use."));
                        } else {
                            self.menu = Menu::List {
                                skills: false,
                                entries,
                                cursor: 0,
                            };
                        }
                    }
                    3 => self.push_command(Command::Defend),
                    _ => self.push_command(Command::Escape),
                },
                _ => {}
            },
            Menu::List {
                skills,
                entries,
                cursor,
            } => match act {
                Some(Act::Up) => {
                    self.menu = Menu::List {
                        skills,
                        cursor: (cursor + entries.len() - 1) % entries.len(),
                        entries,
                    }
                }
                Some(Act::Down) => {
                    self.menu = Menu::List {
                        skills,
                        cursor: (cursor + 1) % entries.len(),
                        entries,
                    }
                }
                Some(Act::Cancel) => self.menu = Menu::Top(if skills { 1 } else { 2 }),
                Some(Act::Confirm) => {
                    let id = entries[cursor].clone();
                    let back = Menu::List {
                        skills,
                        entries: entries.clone(),
                        cursor,
                    };
                    if skills {
                        let sk = content.skill(&id);
                        let u = &self.b.units[actor];
                        if u.mp < sk.mp {
                            self.say(trf("{name} doesn't have enough MP.", &[("name", &u.name)]));
                        } else if !sk.runes.is_empty() && u.has(Status::Silence) {
                            self.say(trf("{name} can't speak the runes!", &[("name", &u.name)]));
                        } else if sk.kind == SkillKind::CoinToss
                            && app.session.as_ref().is_some_and(|s| s.g.gold == 0)
                        {
                            self.say(tr("Your purse is empty."));
                        } else {
                            self.choose(app, Pending::Skill(id), back);
                        }
                    } else {
                        self.choose(app, Pending::Item(id), back);
                    }
                }
                _ => {}
            },
            Menu::Target {
                pending,
                list,
                cursor,
                back,
            } => match act {
                Some(Act::Left | Act::Up) => {
                    self.menu = Menu::Target {
                        pending,
                        cursor: (cursor + list.len() - 1) % list.len(),
                        list,
                        back,
                    }
                }
                Some(Act::Right | Act::Down) => {
                    self.menu = Menu::Target {
                        pending,
                        cursor: (cursor + 1) % list.len(),
                        list,
                        back,
                    }
                }
                Some(Act::Cancel) => self.menu = *back,
                Some(Act::Confirm) => self.finish(pending, Aim::One(list[cursor])),
                _ => {}
            },
        }
    }

    pub fn tick(&mut self, app: &mut App) -> Flow {
        self.age += 1;
        for f in &mut self.flash {
            f.1 = f.1.saturating_sub(1);
        }
        self.flash.retain(|f| f.1 > 0);
        for p in &mut self.popups {
            p.age += 1;
        }
        self.popups.retain(|p| p.age < 26);
        if let Some(fx) = &mut self.fx {
            fx.2 += 1;
            if fx.2 >= 12 {
                self.fx = None;
            }
        }
        for f in &mut self.fading {
            f.1 = f.1.saturating_sub(1);
            if f.1 == 0 {
                self.gone[f.0] = true;
            }
        }
        self.fading.retain(|f| f.1 > 0);
        self.shake = self.shake.saturating_sub(1);
        match self.phase {
            Phase::Intro => {
                if self.wait > 0 {
                    self.wait -= 1;
                } else {
                    self.begin_round();
                }
            }
            Phase::Play => self.play(app),
            _ => {}
        }
        if self.resolve_pending && self.phase == Phase::Command {
            self.resolve(app);
        }
        Flow::Stay
    }

    fn play(&mut self, app: &mut App) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        let delay = app.ctx.settings.battle_delay();
        let effects = app.ctx.settings.effects;
        let Some(ev) = self.events.pop_front() else {
            self.end_of_events(app);
            return;
        };
        self.wait = delay;
        match ev {
            Ev::Turn { .. } => self.wait = 0,
            Ev::Act { actor, text } => {
                self.acting = Some(actor);
                self.shown_mp[actor] = self.b.units[actor].mp;
                self.say(text);
            }
            Ev::Damage {
                target,
                amount,
                crit,
                weak,
                resisted,
            } => {
                self.shown_hp[target] = (self.shown_hp[target] - amount).max(0);
                let party = self.b.units[target].side == Side::Party;
                self.popups.push(Popup {
                    unit: target,
                    text: amount.to_string(),
                    color: if party {
                        ui::RED
                    } else {
                        Rgb(0xfb, 0xf6, 0xe9)
                    },
                    age: 0,
                });
                self.flash.push((target, 8));
                if party && effects {
                    self.shake = if crit { 8 } else { 5 };
                }
                let mut line = String::new();
                if crit {
                    line.push_str(tr("A critical blow!"));
                    line.push(' ');
                }
                if weak {
                    line.push_str(tr("It hits a weak spot!"));
                    line.push(' ');
                }
                if resisted {
                    line.push_str(tr("It barely bites."));
                    line.push(' ');
                }
                line.push_str(&trf(
                    "{name} takes {amount} damage.",
                    &[
                        ("name", &self.name(target)),
                        ("amount", &amount.to_string()),
                    ],
                ));
                self.say(line);
            }
            Ev::Heal { target, amount, mp } => {
                if mp {
                    self.shown_mp[target] += amount;
                } else {
                    self.shown_hp[target] += amount;
                }
                self.popups.push(Popup {
                    unit: target,
                    text: format!("+{amount}"),
                    color: if mp { ui::SKY } else { Rgb(0xa6, 0xd6, 0x5a) },
                    age: 0,
                });
                let what = if mp { tr("MP") } else { tr("HP") };
                self.say(trf(
                    "{name} recovers {amount} {what}.",
                    &[
                        ("name", &self.name(target)),
                        ("amount", &amount.to_string()),
                        ("what", what),
                    ],
                ));
            }
            Ev::Miss { target } => {
                self.popups.push(Popup {
                    unit: target,
                    text: tr("miss").into(),
                    color: ui::DIM,
                    age: 0,
                });
                self.say(trf("It misses {name}.", &[("name", &self.name(target))]));
            }
            Ev::Immune { target } => {
                self.popups.push(Popup {
                    unit: target,
                    text: tr("immune").into(),
                    color: ui::DIM,
                    age: 0,
                });
                self.say(trf(
                    "{name} is unaffected.",
                    &[("name", &self.name(target))],
                ));
            }
            Ev::StatusOn { target, status } => {
                self.popups.push(Popup {
                    unit: target,
                    text: status.short().to_lowercase(),
                    color: ui::VIOLET,
                    age: 0,
                });
                self.say(trf(
                    "{name} is {status}.",
                    &[
                        ("name", &self.name(target)),
                        ("status", &status.label().to_lowercase()),
                    ],
                ));
            }
            Ev::StatusOff { target, status } => {
                self.wait = delay / 2;
                self.say(trf(
                    "{name} is no longer {status}.",
                    &[
                        ("name", &self.name(target)),
                        ("status", &status.label().to_lowercase()),
                    ],
                ));
            }
            Ev::Buff {
                target,
                stat,
                stages,
            } => {
                let up = stages > 0;
                self.fx = Some((target, if up { "fx_buff" } else { "fx_debuff" }.into(), 0));
                let name = self.name(target);
                let args = [("name", name.as_str()), ("stat", stat.label())];
                self.say(if up {
                    trf("{name}'s {stat} rises.", &args)
                } else {
                    trf("{name}'s {stat} falls.", &args)
                });
            }
            Ev::Fx { target, fx } => {
                if effects {
                    self.fx = Some((target, fx, 0));
                    self.wait = 8;
                } else {
                    self.wait = 0;
                }
            }
            Ev::Down { target } => {
                self.shown_hp[target] = 0;
                if self.b.units[target].side == Side::Enemy {
                    self.fading.push((target, 14));
                    self.say(trf("{name} is defeated!", &[("name", &self.name(target))]));
                } else {
                    self.say(trf("{name} falls!", &[("name", &self.name(target))]));
                }
            }
            Ev::Revived { target } => {
                self.shown_hp[target] = self.b.units[target].hp;
                self.gone[target] = false;
                self.say(trf(
                    "{name} is back on their feet!",
                    &[("name", &self.name(target))],
                ));
            }
            Ev::Note(text) => self.say(text),
            Ev::RanAway { actor } => {
                self.fading.push((actor, 14));
                self.say(trf("{name} runs away!", &[("name", &self.name(actor))]));
            }
            Ev::Fled => self.say(tr("You slip away!")),
            Ev::EscapeFailed => self.say(tr("There's no way out yet!")),
            Ev::Won | Ev::Lost => self.wait = 4,
        }
    }

    fn end_of_events(&mut self, app: &mut App) {
        for (i, u) in self.b.units.iter().enumerate() {
            self.shown_hp[i] = u.hp;
            self.shown_mp[i] = u.mp;
            if u.side == Side::Enemy && !u.alive() && !self.fading.iter().any(|f| f.0 == i) {
                self.gone[i] = true;
            }
        }
        self.acting = None;
        match self.b.outcome {
            None => self.begin_round(),
            Some(Outcome::Won) => self.win(app),
            Some(Outcome::Lost) => {
                self.say(tr("The party has fallen..."));
                self.phase = Phase::Lost;
            }
            Some(Outcome::Fled) => {
                if let Some(s) = app.session.as_mut() {
                    self.b.write_back(&mut s.g.party);
                    s.g.emit(crate::events::EventKind::BattleFled);
                }
                self.phase = Phase::Won;
                self.result = vec![tr("You got away safely.").into()];
                self.age = 0;
            }
        }
    }

    fn win(&mut self, app: &mut App) {
        let content = &app.ctx.content;
        let Some(s) = app.session.as_mut() else {
            return;
        };
        let spoils = self.b.spoils();
        self.b.write_back(&mut s.g.party);
        let map = s.field.map_id.clone();
        for e in &spoils.defeated {
            s.g.record_defeat(e, &map, content);
            s.g.study_enemy(e, content);
        }
        let mut lines = vec![tr("Victory!").to_string()];
        if spoils.xp > 0 {
            lines.push(trf(
                "Each fighter gains {xp} experience.",
                &[("xp", &spoils.xp.to_string())],
            ));
        }
        if spoils.gold > 0 {
            s.g.gold = s.g.gold.saturating_add(spoils.gold);
            lines.push(trf(
                "You pick up {gold} gold.",
                &[("gold", &spoils.gold.to_string())],
            ));
        }
        for i in &spoils.items {
            if s.g.add_item(i, 1) > 0 {
                lines.push(trf("Found {item}!", &[("item", &content.item(i).name)]));
            }
        }
        s.g.award_xp(u64::from(spoils.xp), content);
        if let Some(f) = &self.win_flag {
            s.g.flags.insert(f.clone());
        }
        s.g.update_quests(content);
        s.field.refresh(&s.g, content);
        lines.extend(s.take_messages());
        self.result = lines;
        self.phase = Phase::Won;
        self.age = 0;
    }

    // ---------------------------------------------------------------- drawing

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let panel_h = if area.height >= 26 { 8 } else { 7 };
        let scene = Rect::new(
            area.x,
            area.y,
            area.width,
            area.height.saturating_sub(panel_h),
        );
        let panel = Rect::new(area.x, scene.bottom(), area.width, panel_h.min(area.height));
        let mut c = self.scene_canvas(app, scene);
        app.fade_scene(&mut c);
        app.surface.paint(buf, scene, &c);
        let party_w = 44.min(area.width / 2);
        let left = Rect::new(panel.x, panel.y, panel.width - party_w, panel.height);
        let right = Rect::new(panel.right() - party_w, panel.y, party_w, panel.height);
        self.draw_party(app, buf, right);
        self.draw_left(app, buf, left);
        if matches!(self.phase, Phase::Won) && !self.result.is_empty() {
            let w = self
                .result
                .iter()
                .map(|l| l.chars().count())
                .max()
                .unwrap_or(10) as u16
                + 6;
            let h = self.result.len() as u16 + 2;
            let rect = ui::centered(scene, w.min(scene.width), h.min(scene.height));
            let inner = t.frame(buf, rect, "");
            let lines: Vec<Line> = self
                .result
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    if i == 0 {
                        Line::styled(l.clone(), t.title()).centered()
                    } else {
                        Line::styled(l.clone(), t.text())
                    }
                })
                .collect();
            Paragraph::new(lines).render(inner, buf);
        }
    }

    fn targeted(&self) -> Option<usize> {
        match &self.menu {
            Menu::Target { list, cursor, .. } if self.phase == Phase::Command => {
                list.get(*cursor).copied()
            }
            _ => None,
        }
    }

    /// The party is seen from behind, in front: every member has a sprite from behind.
    fn seen_from_behind(&self) -> bool {
        self.b
            .side(Side::Party)
            .iter()
            .all(|i| self.backs[*i].is_some())
    }

    /// Screen art pixels per scene pixel when the party is seen from behind: the backdrop
    /// and every figure share it, so they keep their sizes to each other. 1 up to a scene
    /// 400 pixels tall (1366x768 and 1920x1080 both give about 224) or 720 wide, more only
    /// when there is room both ways, so a tall narrow window keeps the field wide enough
    /// for a line of enemies.
    fn behind_zoom(w: i32, h: i32) -> i32 {
        (h / 200).min(w / 360).max(1)
    }

    /// Where each unit stands on the scene canvas (top-left), and its size.
    fn layout(&self, app: &App, cw: i32, ch: i32) -> Vec<(i32, i32, i32, i32)> {
        if self.seen_from_behind() {
            return if self.boss_fight {
                self.layout_boss(app, cw, ch)
            } else {
                self.layout_from_behind(app, cw, ch)
            };
        }
        let art = &app.ctx.art;
        let enemies = self.b.side(Side::Enemy);
        let party = self.b.side(Side::Party);
        let mut out = vec![(0, 0, 0, 0); self.b.units.len()];
        let (horizon, ground) = stage(ch, false);
        let size = |i: usize, or: (i32, i32)| {
            art.sprite(&self.b.units[i].sprite)
                .map_or(or, |s| (s.width as i32, s.height as i32))
        };
        // The party stands in a slanting file on the right, the leader furthest back and
        // leftmost. Each member has a band of its own, wide enough that stepping forward to
        // act (10 pixels) never reaches the next one.
        let pn = party.len().max(1) as i32;
        let widest = party
            .iter()
            .map(|i| size(*i, (16, 16)).0)
            .max()
            .unwrap_or(16);
        let band = widest + 12;
        let file = band * (pn - 1) + widest + 4;
        // Enemies share the rest of the field; when they crowd, every other one steps back.
        let region = cw - file - 4;
        let n = enemies.len().max(1) as i32;
        let slot = region / n;
        for (k, i) in enemies.iter().enumerate() {
            let (w, h) = size(*i, (32, 32));
            let cx = 4 + slot * k as i32 + slot / 2;
            // Crowded lines stand in two ranks: every other enemy a clear step back.
            let back = slot < w && k % 2 == 1;
            let feet = if back { ground - 16 } else { ground - 3 };
            out[*i] = (cx - w / 2, feet - h, w, h);
        }
        let depth = ground - horizon - 3;
        for (k, i) in party.iter().enumerate() {
            let k = k as i32;
            let (w, h) = size(*i, (16, 16));
            let feet = if pn == 1 {
                ground
            } else {
                horizon + 3 + depth * k / (pn - 1)
            };
            // Centred in its band; the front member's band ends 4 pixels from the edge.
            let x = cw - file + band * k + (widest - w) / 2;
            out[*i] = (x, feet - h, w, h);
        }
        out
    }

    /// A boss fight seen from behind: the party in a line at the bottom middle, and each
    /// enemy above it with its feet just behind their heads. A boss takes the largest whole
    /// zoom that keeps it at most 55% of the scene wide, clear of the top edge and within
    /// its share of the width; never below 1.
    fn layout_boss(&self, app: &App, cw: i32, ch: i32) -> Vec<(i32, i32, i32, i32)> {
        const GAP: i32 = 5;
        const ROOM_ABOVE: i32 = 2;
        let art = &app.ctx.art;
        let mut out = vec![(0, 0, 0, 0); self.b.units.len()];
        let party = self.b.side(Side::Party);
        let sizes: Vec<(i32, i32)> = party
            .iter()
            .map(|i| {
                self.backs[*i]
                    .as_deref()
                    .and_then(|b| art.sprite(b))
                    .map_or((24, 40), |s| (s.width as i32, s.height as i32))
            })
            .collect();
        let line = sizes.iter().map(|s| s.0).sum::<i32>() + GAP * (sizes.len() as i32 - 1).max(0);
        let tallest = sizes.iter().map(|s| s.1).max().unwrap_or(40);
        // The nearest row dips just below the edge, as the front member does otherwise.
        let feet = ch + 3;
        let mut x = (cw - line) / 2;
        for (i, (w, h)) in party.iter().zip(&sizes) {
            out[*i] = (x, feet - h, *w, *h);
            x += w + GAP;
        }
        let party_top = feet - tallest;
        let enemies = self.b.side(Side::Enemy);
        let n = enemies.len().max(1) as i32;
        let slot = (cw - 8) / n;
        for (k, i) in enemies.iter().enumerate() {
            let (w, h) = art
                .sprite(&self.b.units[*i].sprite)
                .map_or((32, 32), |s| (s.width as i32, s.height as i32));
            let cx = 4 + slot * k as i32 + slot / 2;
            // Feet a quarter of the way down the party's heads, behind them.
            let bottom = party_top + tallest / 4;
            let fits = |z: i32| bottom - h * z >= ROOM_ABOVE && w * z <= slot;
            let most = (cw * 55 / 100 / w.max(1)).max(1);
            let z = (1..=most).rev().find(|&z| fits(z)).unwrap_or(1);
            out[*i] = (cx - w * z / 2, bottom - h * z, w * z, h * z);
        }
        out
    }

    /// The battle seen from behind the party: the party in front at the bottom left, a
    /// little staggered, and the enemies across the field to the right, in two ranks when
    /// they crowd.
    fn layout_from_behind(&self, app: &App, cw: i32, ch: i32) -> Vec<(i32, i32, i32, i32)> {
        let art = &app.ctx.art;
        let mut out = vec![(0, 0, 0, 0); self.b.units.len()];
        let (horizon, ground) = stage(ch, true);
        let party = self.b.side(Side::Party);
        let mut right = 4;
        for (k, i) in party.iter().enumerate() {
            let (w, h) = self.backs[*i]
                .as_deref()
                .and_then(|b| art.sprite(b))
                .map_or((24, 40), |s| (s.width as i32, s.height as i32));
            // A diagonal from the front at the bottom left, each a clear 5 pixels from the
            // last and a little further back; the nearest dips just below the edge.
            let k = k as i32;
            let feet = ch + 3 - k * 5;
            let x = right + if k == 0 { 0 } else { 5 };
            out[*i] = (x, feet - h, w, h);
            right = x + w;
        }
        let enemies = self.b.side(Side::Enemy);
        let n = enemies.len().max(1) as i32;
        let left = right + 8;
        let slot = (cw - 4 - left).max(1) / n;
        let front = horizon + (ground - horizon) * 3 / 5;
        for (k, i) in enemies.iter().enumerate() {
            let (w, h) = art
                .sprite(&self.b.units[*i].sprite)
                .map_or((32, 32), |s| (s.width as i32, s.height as i32));
            // One alone (a boss) stands in the middle of the scene, clear of the party.
            let cx = if n == 1 {
                (cw / 2).max(left + w / 2)
            } else {
                left + slot * k as i32 + slot / 2
            };
            // Four or more, or too many for one line, stand in two ranks.
            let back = (n >= 4 || slot < w) && k % 2 == 1;
            let feet = if back { front - 16 } else { front };
            out[*i] = (cx - w / 2, feet - h, w, h);
        }
        out
    }

    fn scene_canvas(&self, app: &App, area: Rect) -> Canvas {
        let art = &app.ctx.art;
        let tallest = self
            .b
            .side(Side::Enemy)
            .iter()
            .filter_map(|i| art.sprite(&self.b.units[*i].sprite))
            .map(|s| s.height as i32)
            .max()
            .unwrap_or(32);
        // Rounded up, so the scene reaches every edge of its area.
        let (w, h) = app.surface.size_covering(area);
        let behind = self.seen_from_behind();
        let scale = if h >= tallest + 14 { 1 } else { 2 };
        let zoom = Self::behind_zoom(w, h);
        let (cw, ch) = if behind {
            ((w + zoom - 1) / zoom, (h + zoom - 1) / zoom)
        } else {
            (w * scale, h * scale)
        };
        let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);

        // Backdrop: tiled across and lifted, so its own ground texture can be repeated
        // below it into a field deep enough to stand a party on. The sky extends above.
        if let Some(bd) = art.sprite(&self.backdrop) {
            let frame = bd.frame_or_first("base");
            let (bw, bh) = (bd.width, bd.height as i32);
            let by = ch - bh - ground_extra(ch, behind);
            let px = |sx: usize, sy: i32| {
                frame.pixels[sy as usize * bw + sx]
                    .map(|i| art.palette.colors[i as usize])
                    .unwrap_or(INK)
            };
            // Seen from behind, each repeat of the ground band is shifted by its own amount
            // (a hash of the repeat), so the grass does not line up in columns.
            let band_x = |x: i32, y: i32| {
                let shift = if behind {
                    let k = (y - (by + bh - 2)).div_euclid(7) as u32;
                    (k.wrapping_mul(2_654_435_761) >> 16) as i32
                } else {
                    0
                };
                (x + shift).rem_euclid(bw as i32) as usize
            };
            for x in 0..cw {
                let sx = (x as usize) % bw;
                // Ground rows: a band of the backdrop's lowest rows, repeated.
                for y in (by + bh - 2)..ch {
                    let sy = if y >= ch - 2 {
                        bh - (ch - y)
                    } else {
                        bh - 9 + (y - (by + bh - 2)).rem_euclid(7)
                    };
                    let sx = if y >= ch - 2 { sx } else { band_x(x, y) };
                    c.set(x, y, px(sx, sy));
                }
            }
            let mut x = 0;
            while x < cw {
                c.draw_frame(&art.palette, bd, frame, x, by, DrawOpts::default());
                x += bw as i32;
            }
            // Sky above the backdrop. A dark band across the art's top is the sky deepening
            // upwards: it moves to the top of the screen and the sky below it, the light
            // colour under the band, rises into it in a dithered gradient. The art's lone
            // dots in that light sky (stars) carry on all the way up.
            if by > 0 {
                let band = sky_band(&px, bw, bh);
                let top = by + band.map_or(0, |b| b.rows);
                for x in 0..cw {
                    let sx = (x as usize) % bw;
                    let (light, dark) = match band {
                        Some(b) => (b.light, b.dark),
                        None => (px(sx, 0), px(sx, 0).lerp(NIGHT_SKY, 0.64)),
                    };
                    for y in 0..top {
                        let dot = band.and_then(|b| b.star(&px, bw, bh, x, top - 1 - y));
                        let sky = deep_sky(light, dark, x, y, top);
                        c.set(x, y, dot.unwrap_or(sky));
                    }
                }
            }
            // Redraw the repeated band over the backdrop's own last rows.
            for x in 0..cw {
                for y in (by + bh - 2)..(ch - 2) {
                    c.set(
                        x,
                        y,
                        px(band_x(x, y), bh - 9 + (y - (by + bh - 2)).rem_euclid(7)),
                    );
                }
            }
        }

        unflatten_sky(&mut c, stage(ch, behind).0);

        let pos = self.layout(app, cw, ch);
        let target = self.targeted();
        let pulse = (self.age / 6).is_multiple_of(2);
        let shake = if self.shake > 0 {
            if self.shake.is_multiple_of(2) { 2 } else { -2 }
        } else {
            0
        };
        // Far things first, so nearer figures overlap them.
        let mut order: Vec<usize> = (0..self.b.units.len()).collect();
        order.sort_by_key(|&i| pos[i].1 + pos[i].3);
        if behind {
            // Shadows on the ground under the enemies.
            for i in self.b.side(Side::Enemy) {
                if self.gone[i] && !self.fading.iter().any(|f| f.0 == i) {
                    continue;
                }
                let (x, y, w, h) = pos[i];
                ellipse(
                    &mut c,
                    (x + w / 2, y + h, w * 2 / 5, 2),
                    false,
                    |c, px, py| {
                        if px >= 0 && py >= 0 && (px as usize) < c.width && (py as usize) < c.height
                        {
                            let p = c.get(px as usize, py as usize);
                            c.set(px, py, p.lerp(INK, 0.45));
                        }
                    },
                );
            }
        }
        for i in order {
            let u = &self.b.units[i];
            let back = self.backs[i].as_deref().filter(|_| behind);
            let Some(sp) = art.sprite(back.unwrap_or(&u.sprite)) else {
                continue;
            };
            let mut x = pos[i].0;
            let fading = self.fading.iter().find(|f| f.0 == i).map(|f| f.1);
            if u.side == Side::Enemy && self.gone[i] && fading.is_none() {
                continue;
            }
            let acting = self.acting == Some(i) && self.phase == Phase::Play;
            let choosing = self.phase == Phase::Command && self.actor() == Some(i);
            let frame = if back.is_some() {
                let has = |f: &str| sp.frame(f).is_some();
                if self.shown_hp[i] <= 0 && has("down") {
                    "down".into()
                } else if acting && has("act") {
                    "act".into()
                } else {
                    format!("idle_{}", (self.age / 20 + i as u64) % 2)
                }
            } else if u.side == Side::Enemy {
                // Art with more frames (the bosses) recoils when struck, swings in two steps,
                // and shows its last stand below 35% of its health.
                let has = |f: &str| sp.frame(f).is_some();
                let beat = (self.age / 20 + i as u64) % 2;
                let struck = self.flash.iter().any(|f| f.0 == i);
                if struck && has("hit") {
                    "hit".into()
                } else if acting && has("act_0") && has("act_1") {
                    format!("act_{}", (self.age / 8) % 2)
                } else if acting {
                    "act".to_string()
                } else if self.shown_hp[i] * 100 < u.max_hp * 35 && has("final_0") {
                    format!("final_{}", if has("final_1") { beat } else { 0 })
                } else {
                    format!("idle_{beat}")
                }
            } else if self.shown_hp[i] <= 0 {
                "down_0".into()
            } else if acting || choosing {
                format!("left_{}", (self.age / 6) % 2)
            } else {
                "left_0".into()
            };
            let mut y = pos[i].1;
            if u.side == Side::Party && (acting || choosing) {
                // A step towards the enemies: up the screen from behind, left from the side.
                if behind {
                    y -= 6;
                } else {
                    x -= 10;
                }
            }
            if u.side == Side::Party {
                x += shake;
            }
            let flash = self
                .flash
                .iter()
                .any(|f| f.0 == i && f.1 % 4 < 2)
                .then_some(Rgb(0xfb, 0xf6, 0xe9));
            let map = super::view::recolor_map(art, &u.recolor);
            let mut blend = None;
            if target == Some(i) && pulse {
                blend = Some((Rgb(0xfb, 0xf6, 0xe9), 0.35));
            } else if u.side == Side::Party && self.shown_hp[i] <= 0 {
                blend = Some((INK, 0.55));
            } else if u.side == Side::Enemy
                && pos[i].1 + pos[i].3
                    < if behind {
                        stage(ch, true).0 + (stage(ch, true).1 - stage(ch, true).0) * 2 / 3 - 4
                    } else {
                        stage(ch, false).1 - 10
                    }
            {
                // The back rank sits a little in the haze.
                blend = Some((INK, 0.18));
            } else if u.has(Status::Sleep) || u.has(Status::Stun) {
                blend = Some((ui::VIOLET, 0.25));
            } else if u.has(Status::Poison) {
                blend = Some((ui::GREEN, 0.2));
            }
            let opts = DrawOpts {
                flash,
                recolor: Some(&map),
                blend,
                dither: fading.is_some_and(|f| f % 4 < 2)
                    || (u.side == Side::Party && self.shown_hp[i] <= 0),
                // An enlarged boss: its place is drawn at a whole multiple of its size.
                zoom: (pos[i].2 / sp.width.max(1) as i32).max(1) as u32,
                ..Default::default()
            };
            c.draw(&art.palette, sp, &frame, x, y, opts);
            if behind {
                let (_, _, w, h) = pos[i];
                if target == Some(i) {
                    // A ring on the ground round the target.
                    let ring = |c: &mut Canvas, px: i32, py: i32| c.set(px, py, ui::RUNE);
                    ellipse(
                        &mut c,
                        (x + w / 2, y + h, w / 2 + 2, 3 + i32::from(pulse)),
                        true,
                        ring,
                    );
                }
                if acting || choosing {
                    // An arrow over whoever acts, on either side.
                    // Kept on the canvas over a boss that reaches the top.
                    let (mx, my) = (x + w / 2, (y - 9).max(1) + i32::from(pulse));
                    for (dy, half) in [(0, 3), (1, 2), (2, 1), (3, 0)] {
                        for dx in -half..=half {
                            c.set(mx + dx, my + dy, ui::GOLD);
                        }
                    }
                }
            } else if target == Some(i) {
                // A small rune-coloured marker above the target.
                let mx = x + pos[i].2 / 2;
                let my = pos[i].1 - 5 + if pulse { 0 } else { 1 };
                for (dy, half) in [(0, 2), (1, 1), (2, 0)] {
                    for dx in -half..=half {
                        c.set(mx + dx, my + dy, ui::RUNE);
                    }
                }
            }
        }
        // Effects and numbers on top.
        if let Some((u, fx, age)) = &self.fx
            && let Some(sp) = art.sprite(fx)
        {
            let (x, y, w, h) = pos[*u];
            let f = ["f0", "f1", "f2"][(*age / 4).min(2) as usize];
            c.draw(
                &art.palette,
                sp,
                f,
                x + w / 2 - sp.width as i32 / 2,
                y + h / 2 - sp.height as i32 / 2,
                DrawOpts::default(),
            );
        }
        for p in &self.popups {
            let (x, y, w, _) = pos[p.unit];
            let tw = ui::canvas_text_width(&p.text);
            let rise = (p.age.min(10) as i32) / 2;
            ui::canvas_text(
                &mut c,
                x + w / 2 - tw / 2,
                (y - 2 - rise).max(1),
                &p.text,
                p.color,
                INK,
            );
        }
        let horizon = stage(ch, behind).0;
        let mut out = if behind && zoom > 1 {
            let mut out = Canvas::new(w.max(1) as usize, h.max(1) as usize, INK);
            out.blit(&c.scaled(zoom as usize), 0, 0);
            out
        } else if !behind && scale == 2 {
            c.half()
        } else {
            c
        };
        // Halving evens out the dots: break up again whatever sky came out flat.
        let sky = horizon * out.height as i32 / ch.max(1);
        unflatten_sky(&mut out, sky);
        out
    }

    fn draw_party(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let inner = t.frame(buf, area, tr("Party"));
        let current = if self.phase == Phase::Command {
            self.actor()
        } else {
            None
        };
        let target = self.targeted();
        for (row, i) in self.b.side(Side::Party).into_iter().enumerate() {
            if row as u16 >= inner.height {
                break;
            }
            let u = &self.b.units[i];
            let hp = self.shown_hp[i].clamp(0, u.max_hp);
            let mp = self.shown_mp[i].clamp(0, u.max_mp);
            let mark = if current == Some(i) || target == Some(i) {
                t.cursor()
            } else {
                " "
            };
            let mut spans = vec![
                Span::styled(mark.to_string(), t.accent()),
                Span::styled(
                    format!("{:<8.8}", u.name),
                    if current == Some(i) {
                        t.selected()
                    } else {
                        t.text()
                    },
                ),
                Span::styled(format!("{hp:>4}"), t.hp_style(hp, u.max_hp)),
                Span::styled(format!("/{:<4}", u.max_hp), t.dim()),
                t.gauge(hp, u.max_hp, 6, t.hp_style(hp, u.max_hp)),
            ];
            if u.max_mp > 0 {
                spans.push(Span::styled(format!(" {mp:>3}",), t.mp()));
                spans.push(Span::styled(format!(" {}", tr("MP")), t.dim()));
            }
            let st: Vec<&str> = u.statuses.keys().map(|s| s.short()).collect();
            if !st.is_empty() {
                spans.push(Span::styled(format!(" {}", st.join(" ")), t.bad()));
            }
            buf.set_line(
                inner.x,
                inner.y + row as u16,
                &Line::from(spans),
                inner.width,
            );
        }
    }

    fn draw_left(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        if self.phase != Phase::Command {
            let inner = t.frame(buf, area, "");
            let n = inner.height as usize;
            let lines: Vec<Line> = self
                .log
                .iter()
                .rev()
                .take(n)
                .rev()
                .map(|l| Line::styled(l.clone(), t.text()))
                .collect();
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .render(inner, buf);
            return;
        }
        let Some(actor) = self.actor() else { return };
        let cmd_w = 14.min(area.width);
        let cmd_rect = Rect::new(area.x, area.y, cmd_w, area.height);
        let rest = Rect::new(area.x + cmd_w, area.y, area.width - cmd_w, area.height);
        let name = self.name(actor);
        let inner = t.frame(buf, cmd_rect, &name);
        let top = match &self.menu {
            Menu::Top(c) => Some(*c),
            Menu::List { skills, .. } => Some(if *skills { 1 } else { 2 }),
            Menu::Target { .. } => None,
        };
        for (i, c) in commands().iter().enumerate() {
            let enabled = i != 4 || self.b.can_escape;
            let line = t.row(*c, top == Some(i), enabled);
            buf.set_line(inner.x, inner.y + i as u16, &line, inner.width);
        }
        match &self.menu {
            Menu::Top(_) => {
                let inner = t.frame(buf, rest, "");
                let n = inner.height as usize;
                let lines: Vec<Line> = self
                    .log
                    .iter()
                    .rev()
                    .take(n)
                    .rev()
                    .map(|l| Line::styled(l.clone(), t.text()))
                    .collect();
                Paragraph::new(lines)
                    .wrap(Wrap { trim: true })
                    .render(inner, buf);
            }
            Menu::List {
                skills,
                entries,
                cursor,
            } => {
                let inner = t.frame(buf, rest, if *skills { tr("Skills") } else { tr("Items") });
                let rows = inner.height.saturating_sub(1) as usize;
                let start = ui::scroll(*cursor, rows);
                let u = &self.b.units[actor];
                // Names line up on the longest one, so long translations keep a gap.
                let w = entries
                    .iter()
                    .map(|id| {
                        if *skills {
                            content.skill(id).name.chars().count()
                        } else {
                            content.item(id).name.chars().count()
                        }
                    })
                    .max()
                    .unwrap_or(0)
                    .max(19)
                    + 1;
                for (k, id) in entries.iter().enumerate().skip(start).take(rows) {
                    let (label, right, ok) = if *skills {
                        let s = content.skill(id);
                        (
                            s.name.clone(),
                            if s.mp > 0 {
                                format!("{} {}", s.mp, tr("MP"))
                            } else {
                                String::new()
                            },
                            u.mp >= s.mp,
                        )
                    } else {
                        (
                            content.item(id).name.clone(),
                            format!("x{}", self.available(app, id)),
                            true,
                        )
                    };
                    let mut line = t.row(format!("{label:<w$}"), k == *cursor, ok);
                    line.spans.push(Span::styled(right, t.mp()));
                    buf.set_line(inner.x, inner.y + (k - start) as u16, &line, inner.width);
                }
                if let Some(id) = entries.get(*cursor) {
                    let desc = if *skills {
                        content.skill(id).description.clone()
                    } else {
                        content.item(id).description.clone()
                    };
                    buf.set_stringn(
                        inner.x,
                        inner.bottom().saturating_sub(1),
                        desc,
                        inner.width as usize,
                        t.dim(),
                    );
                }
            }
            Menu::Target { list, cursor, .. } => {
                let inner = t.frame(buf, rest, tr("Target"));
                let who = list.get(*cursor).map(|i| self.name(*i)).unwrap_or_default();
                let lines = vec![
                    Line::from(vec![
                        Span::styled(format!("{} ", t.cursor()), t.accent()),
                        Span::styled(who, t.selected()),
                    ]),
                    Line::styled(
                        tr("Arrows to choose, Enter to confirm, Esc to go back."),
                        t.dim(),
                    ),
                ];
                Paragraph::new(lines)
                    .wrap(Wrap { trim: true })
                    .render(inner, buf);
            }
        }
    }
}

fn defeat() -> Flow {
    Flow::Swap(Mode::Card(Card::new(
        CardKind::Defeat,
        tr("Fallen"),
        vec![
            tr("The world goes dark around you.").into(),
            "".into(),
            tr("But this is not where the journey ends.").into(),
        ],
    )))
}

fn join_names(names: &[String]) -> String {
    match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        _ => trf(
            "{names} and {last}",
            &[
                ("names", &names[..names.len() - 1].join(", ")),
                ("last", &names[names.len() - 1]),
            ],
        ),
    }
}

/// The backdrop of a battle at night: `<name>_night` when the art has one. The Vale's own
/// night picture is still called `bd_night`.
fn night_backdrop(day: String, art: &crate::render::Art) -> String {
    let night = format!("{day}_night");
    if art.sprite(&night).is_some() {
        night
    } else if day == "bd_vale" {
        "bd_night".into()
    } else {
        day
    }
}

/// Extra ground below the backdrop, in canvas pixels.
fn ground_extra(ch: i32, behind: bool) -> i32 {
    if behind {
        // Seen from behind, the field runs deep: the horizon two fifths of the way down.
        (ch * 3 / 5 - 9).max(24)
    } else {
        (ch / 3).clamp(8, 24)
    }
}

/// The far edge of the walkable field and the line the nearest figures stand on.
fn stage(ch: i32, behind: bool) -> (i32, i32) {
    (ch - 9 - ground_extra(ch, behind), ch - 2)
}

/// Visit the points of an ellipse centred on (`cx`, `cy`) with half-axes `rx` and `ry`: all
/// of them, or with `hollow` only those near its edge.
fn ellipse(
    c: &mut Canvas,
    (cx, cy, rx, ry): (i32, i32, i32, i32),
    hollow: bool,
    mut f: impl FnMut(&mut Canvas, i32, i32),
) {
    let (rx, ry) = (rx.max(1), ry.max(1));
    for dy in -ry..=ry {
        for dx in -rx..=rx {
            let d = (dx * dx * ry * ry + dy * dy * rx * rx) as f32 / (rx * rx * ry * ry) as f32;
            if d <= 1.0 && (!hollow || d >= 0.55) {
                f(c, cx + dx, cy + dy);
            }
        }
    }
}

const BAYER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// No row of sky stands flat. Each run of rows above `horizon` that are all one colour (a
/// band of the backdrop's own sky, or the top of the gradient) is broken up by an ordered
/// dither toward the colour above it, or below it, nearer the edge it is closer to: thickest
/// at the edges, thinnest in the middle, never none.
fn unflatten_sky(c: &mut Canvas, horizon: i32) {
    let rows = (horizon.max(0) as usize).min(c.height);
    if c.width < 2 {
        return;
    }
    let flat: Vec<Option<Rgb>> = (0..rows)
        .map(|y| {
            let first = c.get(0, y);
            (0..c.width).all(|x| c.get(x, y) == first).then_some(first)
        })
        .collect();
    // A colour a little off `c`: darker toward the night, or lighter if it is that already.
    let near = |c: Rgb, by: f32| {
        let darker = c.lerp(NIGHT_SKY, by);
        if darker != c {
            darker
        } else {
            c.lerp(Rgb(0x3a, 0x44, 0x70), by)
        }
    };
    // The neighbours as they were, before any band took dots from them.
    let orig = c.clone();
    let mut y0 = 0;
    while y0 < rows {
        let Some(colour) = flat[y0] else {
            y0 += 1;
            continue;
        };
        let mut y1 = y0 + 1;
        while y1 < rows && flat[y1] == Some(colour) {
            y1 += 1;
        }
        let band = (y1 - y0) as f32;
        let above: Vec<Rgb> = (0..c.width)
            .map(|x| {
                if y0 > 0 {
                    orig.get(x, y0 - 1)
                } else {
                    near(colour, 0.2)
                }
            })
            .collect();
        let below: Vec<Rgb> = (0..c.width)
            .map(|x| {
                if y1 < c.height {
                    orig.get(x, y1)
                } else {
                    near(colour, 0.2)
                }
            })
            .collect();
        for y in y0..y1 {
            let p = (y - y0) as f32 / band.max(1.0);
            let (toward, amount) = if p < 0.5 {
                (&above, 0.5 - p)
            } else {
                (&below, p - 0.5 + 1.0 / band.max(1.0))
            };
            // At least one dot in every four, whichever row of the pattern this is.
            let least = BAYER[y % 4].iter().min().copied().unwrap_or(0) + 1;
            let level = ((amount * 16.0) as i32).max(least);
            for x in 0..c.width {
                let other = if toward[x] == colour {
                    near(colour, 0.12)
                } else {
                    toward[x]
                };
                if BAYER[y % 4][x % 4] < level {
                    c.set(x as i32, y as i32, other);
                }
            }
        }
        y0 = y1;
    }
}

/// The deep blue a sky darkens toward when its art gives no darker colour of its own.
const NIGHT_SKY: Rgb = Rgb(0x0c, 0x10, 0x26);

/// The sky above a backdrop, from `light` where it meets the art (row `top`) to `dark` at
/// the top of the screen, in eight steps blended by a 4x4 ordered dither.
fn deep_sky(light: Rgb, dark: Rgb, x: i32, y: i32, top: i32) -> Rgb {
    const STEPS: i32 = 8;
    let up = 16 * STEPS * (top - y).max(0) / top.max(1);
    let step =
        up / 16 + i32::from(up % 16 > BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize]);
    light.lerp(dark, step.min(STEPS) as f32 / STEPS as f32)
}

/// A band of one dark colour across the top of a backdrop, over a lighter sky.
#[derive(Clone, Copy)]
struct SkyBand {
    /// Rows from the top through the last one still a quarter or more `dark`.
    rows: i32,
    dark: Rgb,
    /// The most common colour of the first row below the band.
    light: Rgb,
}

impl SkyBand {
    /// Rows of the light sky under the band that repeat upwards, for their stars.
    const REPEAT: i32 = 16;

    /// The art's star to show `up` rows above the band's lower edge in column `x`, if the
    /// repeated light sky has one there: a single bright pixel with plain sky on its four sides.
    /// Each repeat is shifted across by its own amount, so the stars do not line up.
    fn star(
        &self,
        px: &dyn Fn(usize, i32) -> Rgb,
        bw: usize,
        bh: i32,
        x: i32,
        up: i32,
    ) -> Option<Rgb> {
        let repeat = Self::REPEAT.min(bh - self.rows - 1);
        if repeat < 3 {
            return None;
        }
        let k = up.div_euclid(repeat) as u32;
        let shift = (k.wrapping_mul(2_654_435_761) >> 16) as i32;
        let sx = (x + shift).rem_euclid(bw as i32);
        let sy = self.rows + 1 + up.rem_euclid(repeat - 2);
        let at = |dx: i32, dy: i32| px((sx + dx).rem_euclid(bw as i32) as usize, sy + dy);
        let dot = at(0, 0);
        let sum = |c: Rgb| u32::from(c.0) + u32::from(c.1) + u32::from(c.2);
        // Bright, so a star: not a fleck of haze or of a hilltop's dither.
        (sum(dot) >= sum(self.light) + 300
            && [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .all(|&(dx, dy)| at(dx, dy) == self.light))
        .then_some(dot)
    }
}

/// The dark band across the top of a backdrop, if it has one: a top row nearly all one colour,
/// over a sky that is lighter, within the art's top third.
fn sky_band(px: &dyn Fn(usize, i32) -> Rgb, bw: usize, bh: i32) -> Option<SkyBand> {
    let share = |y: i32, colour: Rgb| (0..bw).filter(|&x| px(x, y) == colour).count();
    // The most common colour of a row.
    let common = |y: i32| {
        let mut counts: Vec<(Rgb, usize)> = Vec::new();
        for x in 0..bw {
            let c = px(x, y);
            match counts.iter_mut().find(|(k, _)| *k == c) {
                Some((_, n)) => *n += 1,
                None => counts.push((c, 1)),
            }
        }
        counts.into_iter().max_by_key(|(_, n)| *n).map(|(c, _)| c)
    };
    let dark = common(0)?;
    if share(0, dark) * 10 < bw * 9 {
        return None;
    }
    let rows = (0..bh).find(|&y| share(y, dark) * 4 < bw)?;
    if rows == 0 || rows > bh / 3 {
        return None;
    }
    let light = common(rows)?;
    let sum = |c: Rgb| u32::from(c.0) + u32::from(c.1) + u32::from(c.2);
    (sum(light) > sum(dark)).then_some(SkyBand { rows, dark, light })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Ctx, Session, Settings, demo};
    use crate::assets::Assets;
    use crate::content::Content;
    use crate::input::Keymap;
    use crate::render::Art;

    /// The demo party in a battle with `n` gnawers, seen from behind with the art's own
    /// backs when `backs` holds, else from the side as without them.
    fn battle(backs: bool, n: usize) -> (App, BattleUi) {
        battle_with(backs, n, None)
    }

    /// As `battle`, with one more sprite file in the art.
    fn battle_with(backs: bool, n: usize, extra: Option<String>) -> (App, BattleUi) {
        let mut files: Vec<(String, String)> = Assets::embedded()
            .under("", "")
            .filter(|(_, t)| backs || !t.contains("\nsprite back_"))
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .collect();
        if let Some(sprite) = extra {
            files.push(("assets/sprites/extra.sprite".into(), sprite));
        }
        let a = Assets::from_files(files);
        let art = Art::load(&a).unwrap();
        let content = Content::load(&a, &art).unwrap();
        let keys = Keymap::parse(Keymap::default_text()).unwrap();
        let mut app = App::new(Ctx::new(art, content, Settings::default(), keys));
        let g = demo::demo_game(&app.ctx);
        app.session = Some(Session::new(g, &app.ctx.content));
        let foes = vec!["gnawer".to_string(); n];
        let b = BattleUi::new(&mut app, &foes, None, None).unwrap();
        (app, b)
    }

    #[test]
    fn a_boss_fights_in_its_own_arena_above_the_party_in_the_middle() {
        let (mut app, _) = battle(true, 1);
        let b = BattleUi::new(&mut app, &["rootmother".to_string()], None, None).unwrap();
        assert_eq!(b.backdrop(), "bd_rootmother");
        // 1366x768, 1920x1080, 1080x1350 and 80x24 in the browser.
        for (cw, ch, big) in [
            (454, 224, true),
            (480, 222, true),
            (360, 416, true),
            (480, 204, false),
        ] {
            let pos = b.layout(&app, cw, ch);
            let party = b.b.side(Side::Party);
            let left = party.iter().map(|i| pos[*i].0).min().unwrap();
            let right = party.iter().map(|i| pos[*i].0 + pos[*i].2).max().unwrap();
            assert!(
                ((left + right) / 2 - cw / 2).abs() <= 3,
                "{cw}x{ch}: party centred"
            );
            let boss = pos[b.b.side(Side::Enemy)[0]];
            assert!(
                (boss.0 + boss.2 / 2 - cw / 2).abs() <= 3,
                "{cw}x{ch}: boss centred"
            );
            assert!(
                boss.0 >= 0 && boss.1 >= 0 && boss.0 + boss.2 <= cw,
                "{cw}x{ch}: on screen"
            );
            let party_top = party.iter().map(|i| pos[*i].1).min().unwrap();
            assert!(
                (boss.1 + boss.3 - party_top).abs() <= 10,
                "{cw}x{ch}: feet just behind the party's heads"
            );
            if big {
                assert!(
                    boss.2 * 4 >= cw,
                    "{cw}x{ch}: a quarter of the width or more"
                );
            }
        }
    }

    #[test]
    fn a_member_with_their_own_back_uses_it_and_the_rest_their_class() {
        // Each member's back as the art has it: their own, else their class's.
        let expected = |app: &App, id: &str| {
            let g = &app.session.as_ref().unwrap().g;
            let c = g.party.iter().find(|c| c.id == id).unwrap();
            let own = format!("back_{id}");
            if app.ctx.art.sprite(&own).is_some() {
                own
            } else {
                format!("back_{}", c.class)
            }
        };
        let backs = |b: &BattleUi| -> Vec<(String, Option<String>)> {
            b.b.side(Side::Party)
                .into_iter()
                .map(|u| (b.b.units[u].id.clone(), b.backs[u].clone()))
                .collect()
        };
        // Today's art, whichever members it gives a back of their own.
        let (app, b) = battle(true, 1);
        for (id, back) in backs(&b) {
            assert_eq!(back, Some(expected(&app, &id)), "{id}");
        }
        // With a `back_hero` added, the hero's back is that one; the others keep theirs.
        assert!(
            app.ctx.art.sprite("back_hero").is_none(),
            "the hero has none yet"
        );
        let rows = format!("{}\n", "W".repeat(24)).repeat(40);
        let sprite =
            format!("sprite back_hero\nsize 24 40\nframe idle_0\n{rows}frame idle_1\n{rows}");
        let (app, b) = battle_with(true, 1, Some(sprite));
        let party = backs(&b);
        assert!(party.iter().any(|(id, _)| id == "hero"), "the hero fights");
        for (id, back) in party {
            let want = if id == "hero" {
                "back_hero".to_string()
            } else {
                expected(&app, &id)
            };
            assert_eq!(back, Some(want), "{id}");
        }
    }

    fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
        a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
    }

    #[test]
    fn from_behind_the_party_stands_in_front_and_the_enemies_across_the_field() {
        let (app, b) = battle(true, 3);
        assert!(b.seen_from_behind());
        // The scene at 1366x768 and 1920x1080 (about 454x224 and 480x222 either way), and a
        // small terminal: one scale for everything, the sprites' own.
        for (cw, ch) in [(454, 224), (480, 222), (200, 110)] {
            let pos = b.layout(&app, cw, ch);
            let party = b.b.side(Side::Party);
            let enemies = b.b.side(Side::Enemy);
            for (k, i) in party.iter().enumerate() {
                let (x, y, w, h) = pos[*i];
                assert_eq!((w, h), (24, 40), "at its own size on {cw}x{ch}");
                assert!(
                    x >= 0 && y > 0 && y + h <= ch + 4,
                    "the party fits on {cw}x{ch}"
                );
                if k > 0 {
                    let prev = pos[party[k - 1]];
                    assert!(x - (prev.0 + prev.2) >= 4, "members apart on {cw}x{ch}");
                    assert!(y < prev.1, "each a little further back on {cw}x{ch}");
                }
            }
            let right = party.iter().map(|i| pos[*i].0 + pos[*i].2).max().unwrap();
            if cw >= 400 {
                assert!(
                    right * 100 <= cw * 35,
                    "the party keeps to the left: {right}/{cw}"
                );
            }
            for (k, i) in enemies.iter().enumerate() {
                let (x, y, w, h) = pos[*i];
                assert!(
                    x > right && x + w <= cw,
                    "enemy {k} on the field, {cw}x{ch}"
                );
                assert!(y + h > stage(ch, true).0, "enemy {k} stands on the ground");
                assert!(h < 40, "smaller than the party");
                // In one rank nobody overlaps; a crowd's back rank may peek out behind.
                for j in &enemies[k + 1..] {
                    let same_rank = pos[*i].1 + pos[*i].3 == pos[*j].1 + pos[*j].3;
                    assert!(
                        !same_rank || !overlap(pos[*i], pos[*j]),
                        "enemies overlap on {cw}x{ch}"
                    );
                }
            }
        }
    }

    /// The sky never stands flat: by day and by night, from behind and from the side, on
    /// wide, tall and small screens, every row of the scene above the horizon has more than
    /// one colour, up to the top edge.
    #[test]
    fn no_row_of_sky_is_a_single_colour() {
        // Cells for 1366x768, 1920x1080, a tall 1080x1350 window, and 80x24.
        let screens = [(227, 64), (320, 90), (180, 112), (80, 24)];
        for backs in [true, false] {
            for hour in [12, 23] {
                let (mut app, _) = battle(backs, 3);
                app.session.as_mut().unwrap().g.time = crate::game::GameTime(hour * 60);
                let foes = vec!["gnawer".to_string(); 3];
                let b = BattleUi::new(&mut app, &foes, None, None).unwrap();
                app.surface.set_cell_size((6, 12));
                for (w, h) in screens {
                    let c = b.scene_canvas(&app, Rect::new(0, 0, w, h));
                    let horizon = stage(c.height as i32, b.seen_from_behind()).0;
                    for y in 0..horizon.max(0) as usize {
                        let first = c.get(0, y);
                        let flat = (0..c.width).all(|x| c.get(x, y) == first);
                        assert!(
                            !flat,
                            "row {y} flat at {w}x{h}, hour {hour}, from behind {backs}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_horizon_lies_two_fifths_down_from_behind() {
        assert_eq!(stage(224, true).0, 90);
        assert_eq!(stage(222, true).0, 89);
    }

    #[test]
    fn a_crowd_stands_in_two_ranks_seen_from_behind() {
        // Five in the room a small screen leaves them.
        let (app, b) = battle(true, 5);
        let pos = b.layout(&app, 200, 110);
        let feet: Vec<i32> =
            b.b.side(Side::Enemy)
                .iter()
                .map(|i| pos[*i].1 + pos[*i].3)
                .collect();
        assert_eq!(feet[0] - feet[1], 16, "every other one a step back");
        assert_eq!(feet[0], feet[2]);
    }

    #[test]
    fn without_sprites_from_behind_the_party_stands_on_the_right_as_before() {
        let (app, b) = battle(false, 3);
        assert!(!b.seen_from_behind());
        let pos = b.layout(&app, 454, 224);
        let leftmost =
            b.b.side(Side::Party)
                .iter()
                .map(|i| pos[*i].0)
                .min()
                .unwrap();
        let rightmost =
            b.b.side(Side::Enemy)
                .iter()
                .map(|i| pos[*i].0 + pos[*i].2)
                .max()
                .unwrap();
        assert!(leftmost > rightmost);
        let lead = b.b.side(Side::Party)[0];
        let side = app.ctx.art.sprite(&b.b.units[lead].sprite).unwrap();
        assert_eq!(
            pos[lead].3, side.height as i32,
            "the side sprite, at its size"
        );
    }
}
