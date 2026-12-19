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
        let seed = g.rng.next_u64();
        let b = Battle::new(party, &defs, Rng::new(seed));
        let night = g.time.phase() == crate::game::DayPhase::Night;
        let table_bd = s
            .field
            .table(content, g.x, g.y)
            .and_then(|t| t.backdrop.clone());
        let backdrop = backdrop.or(table_bd).unwrap_or_else(|| {
            match s.field.kind {
                crate::content::MapKind::Dungeon => "bd_ruins",
                _ => "bd_vale",
            }
            .into()
        });
        let backdrop = if night {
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
        app.reveal_scene(&mut c);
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

    /// Where each unit stands on the scene canvas (top-left), and its size.
    fn layout(&self, app: &App, cw: i32, ch: i32) -> Vec<(i32, i32, i32, i32)> {
        let art = &app.ctx.art;
        let enemies = self.b.side(Side::Enemy);
        let party = self.b.side(Side::Party);
        let mut out = vec![(0, 0, 0, 0); self.b.units.len()];
        let (horizon, ground) = stage(ch);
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
        let (w, h) = app.surface.size(area);
        let scale = if h >= tallest + 14 { 1 } else { 2 };
        let (cw, ch) = (w * scale, h * scale);
        let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);

        // Backdrop: tiled across and lifted, so its own ground texture can be repeated
        // below it into a field deep enough to stand a party on. The sky extends above.
        if let Some(bd) = art.sprite(&self.backdrop) {
            let frame = bd.frame_or_first("base");
            let (bw, bh) = (bd.width, bd.height as i32);
            let by = ch - bh - ground_extra(ch);
            let px = |sx: usize, sy: i32| {
                frame.pixels[sy as usize * bw + sx]
                    .map(|i| art.palette.colors[i as usize])
                    .unwrap_or(INK)
            };
            for x in 0..cw {
                let sx = (x as usize) % bw;
                for y in 0..by.max(0) {
                    c.set(x, y, px(sx, 0));
                }
                // Ground rows: a band of the backdrop's lowest rows, repeated.
                for y in (by + bh - 2)..ch {
                    let sy = if y >= ch - 2 {
                        bh - (ch - y)
                    } else {
                        bh - 9 + (y - (by + bh - 2)).rem_euclid(7)
                    };
                    c.set(x, y, px(sx, sy));
                }
            }
            let mut x = 0;
            while x < cw {
                c.draw_frame(&art.palette, bd, frame, x, by, DrawOpts::default());
                x += bw as i32;
            }
            // Redraw the repeated band over the backdrop's own last rows.
            for x in 0..cw {
                let sx = (x as usize) % bw;
                for y in (by + bh - 2)..(ch - 2) {
                    c.set(x, y, px(sx, bh - 9 + (y - (by + bh - 2)).rem_euclid(7)));
                }
            }
        }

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
        for i in order {
            let u = &self.b.units[i];
            let Some(sp) = art.sprite(&u.sprite) else {
                continue;
            };
            let mut x = pos[i].0;
            let fading = self.fading.iter().find(|f| f.0 == i).map(|f| f.1);
            if u.side == Side::Enemy && self.gone[i] && fading.is_none() {
                continue;
            }
            let acting = self.acting == Some(i) && self.phase == Phase::Play;
            let choosing = self.phase == Phase::Command && self.actor() == Some(i);
            let frame = if u.side == Side::Enemy {
                if acting {
                    "act".to_string()
                } else if (self.age / 20 + i as u64).is_multiple_of(2) {
                    "idle_0".into()
                } else {
                    "idle_1".into()
                }
            } else if self.shown_hp[i] <= 0 {
                "down_0".into()
            } else if acting || choosing {
                format!("left_{}", (self.age / 6) % 2)
            } else {
                "left_0".into()
            };
            if u.side == Side::Party && (acting || choosing) {
                x -= 10;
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
            } else if u.side == Side::Enemy && pos[i].1 + pos[i].3 < stage(ch).1 - 10 {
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
                ..Default::default()
            };
            c.draw(&art.palette, sp, &frame, x, pos[i].1, opts);
            if target == Some(i) {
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
                y - 2 - rise,
                &p.text,
                p.color,
                INK,
            );
        }
        if scale == 2 { c.half() } else { c }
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
fn ground_extra(ch: i32) -> i32 {
    (ch / 3).clamp(8, 24)
}

/// The far edge of the walkable field and the line the nearest figures stand on.
fn stage(ch: i32) -> (i32, i32) {
    (ch - 9 - ground_extra(ch), ch - 2)
}
