//! The battle screen. The party chooses commands, `Battle::resolve_round` decides everything,
//! and this screen plays the returned events back one by one with numbers, flashes and
//! effects. No combat rule lives here.

use super::{App, Card, CardKind, Flow, Mode};
use crate::combat::{Aim, Battle, Cmd, Command, Ev, Outcome, Side, Unit};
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
    /// The scene behind the battle, a `bs_*` picture of the whole stage.
    scene: String,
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
    /// The art and name each unit shows: a boss keeps its old ones while the events before
    /// its change play back.
    shown_sprite: Vec<String>,
    shown_name: Vec<String>,
    /// A boss changing form: who, for how long so far, and into what art.
    changing: Option<(usize, u32, String)>,
    shake: u32,
    result: Vec<String>,
    age: u64,
    /// All commands are in; resolve on the next chance.
    resolve_pending: bool,
    /// Who acts this round, first to last, as the turn order shows it.
    order: Vec<usize>,
    /// Whose turn is being played back.
    turn: Option<usize>,
    /// When a line was said while the party chooses (no skills yet, not enough MP): it
    /// shows in the banner for a while before the prompt.
    said_choosing: Option<u64>,
    /// What was said as the round began (a boss taking a command), shown one line after the
    /// other from `said_choosing` on.
    opening: Vec<String>,
}

impl BattleUi {
    /// The scene behind the battle.
    pub fn backdrop(&self) -> &str {
        &self.scene
    }

    /// The enemies it began with, by id, and the flag a win sets.
    pub fn foes(&self) -> (Vec<&str>, Option<&str>) {
        let ids = self.b.units.iter().filter(|u| u.side == Side::Enemy);
        (
            ids.map(|u| u.id.as_str()).collect(),
            self.win_flag.as_deref(),
        )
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
        let mut b = Battle::new(party, &defs, Rng::new(seed));
        b.purse = g.gold;
        let night = g.time.phase() == crate::game::DayPhase::Night;
        let table_bd = s
            .field
            .table(content, g.x, g.y)
            .and_then(|t| t.backdrop.clone());
        let art = &app.ctx.art;
        // A boss fights in its own arena, `bs_<its sprite>`, by day and by night, whatever
        // the place; failing that, so does any enemy of the group that has one. Otherwise the
        // scene asked for, the place's, or a field or a hall.
        let arena = defs
            .iter()
            .filter(|d| d.boss)
            .chain(defs.iter().filter(|d| !d.boss))
            .map(|d| format!("bs_{}", d.sprite))
            .find(|id| art.sprite(id).is_some());
        let scene = match arena {
            Some(arena) => arena,
            None => {
                let day = backdrop.or(table_bd).unwrap_or_else(|| {
                    match s.field.kind {
                        crate::content::MapKind::Dungeon => "bs_ruins",
                        _ => "bs_vale",
                    }
                    .into()
                });
                if night { night_scene(day, art) } else { day }
            }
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
            shown_sprite: b.units.iter().map(|u| u.sprite.clone()).collect(),
            shown_name: b.units.iter().map(|u| u.name.clone()).collect(),
            changing: None,
            gone: vec![false; n],
            b,
            scene,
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
            order: Vec::new(),
            turn: None,
            said_choosing: None,
            opening: Vec::new(),
        };
        ui.say(intro);
        if let Some(rare) = defs.iter().find(|d| d.rare_of.is_some()) {
            ui.say(trf("A rare {name} appears!", &[("name", &rare.name)]));
        }
        Some(ui)
    }

    fn say(&mut self, text: impl Into<String>) {
        if self.phase == Phase::Command {
            self.said_choosing = Some(self.age);
            self.opening.clear();
        }
        self.log.push_back(text.into());
        while self.log.len() > 30 {
            self.log.pop_front();
        }
    }

    fn name(&self, i: usize) -> String {
        self.shown_name[i].clone()
    }

    fn begin_round(&mut self, content: &crate::content::Content) {
        self.order = self.b.upcoming(content);
        self.turn = None;
        self.said_choosing = None;
        self.opening.clear();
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
        let opening = self.b.steal_commands();
        for line in &opening {
            self.say(line.clone());
        }
        self.opening = opening;
        if self.actors.is_empty() {
            self.resolve_pending = true;
        }
    }

    /// Whether the command in row `row` of the menu can be chosen by `actor`: Run while
    /// running away is allowed, the others while no boss has taken them.
    fn open(&self, actor: usize, row: usize) -> bool {
        match Cmd::ALL.get(row) {
            Some(&cmd) => self.b.allowed(actor, cmd),
            None => self.b.can_escape,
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
                    && d.use_effect.as_ref().is_some_and(|u| !u.only_exploring())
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
                    self.begin_round(&app.ctx.content);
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
                // A command a boss took stays in the menu, dimmed, and does nothing.
                Some(Act::Confirm) if c < Cmd::ALL.len() && !self.open(actor, c) => {}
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
        if let Some((i, age, sprite)) = &mut self.changing {
            *age += 1;
            if *age >= transform_steps(&app.ctx.art, sprite) * TRANSFORM_TICKS {
                let (i, sprite) = (*i, sprite.clone());
                self.shown_sprite[i] = sprite;
                self.flash.push((i, 12));
                self.changing = None;
            }
        }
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
                    self.begin_round(&app.ctx.content);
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
            Ev::Turn { actor } => {
                self.turn = Some(actor);
                self.wait = 0;
            }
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
            Ev::Transform {
                target,
                form,
                hp,
                sprite,
                name,
                say,
            } => {
                self.shown_hp[target] = hp;
                if let Some(line) = say {
                    self.say(line);
                }
                let old = self.name(target);
                let new_art = sprite != self.shown_sprite[target];
                if name != old {
                    self.say(trf(
                        "{old} becomes {name}!",
                        &[("old", &old), ("name", &name)],
                    ));
                } else if new_art {
                    self.say(trf("{name} changes form!", &[("name", &old)]));
                }
                self.shown_name[target] = name;
                if let Some(s) = app.session.as_mut() {
                    let e =
                        s.g.bestiary
                            .entry(self.b.units[target].id.clone())
                            .or_default();
                    e.forms = e.forms.max(form);
                }
                let steps = transform_steps(&app.ctx.art, &sprite);
                if new_art && effects && steps > 0 {
                    self.wait = steps * TRANSFORM_TICKS + 12;
                    self.changing = Some((target, 0, sprite));
                } else {
                    self.shown_sprite[target] = sprite;
                    self.flash.push((target, 12));
                }
            }
        }
    }

    fn end_of_events(&mut self, app: &mut App) {
        self.changing = None;
        for (i, u) in self.b.units.iter().enumerate() {
            self.shown_hp[i] = u.hp;
            self.shown_mp[i] = u.mp;
            self.shown_sprite[i].clone_from(&u.sprite);
            self.shown_name[i].clone_from(&u.name);
            if u.side == Side::Enemy && !u.alive() && !self.fading.iter().any(|f| f.0 == i) {
                self.gone[i] = true;
            }
        }
        self.acting = None;
        // Whatever thieves got away with, or still hold, is gone however the battle ends.
        if self.b.outcome.is_some()
            && let Some(s) = app.session.as_mut()
        {
            s.g.gold = s.g.gold.saturating_sub(self.b.gold_carried_off());
        }
        match self.b.outcome {
            None => self.begin_round(&app.ctx.content),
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
                // Thieves who ran off said so themselves; one left behind keeps its take.
                let foes = self.b.living(Side::Enemy);
                for u in foes.into_iter().map(|i| &self.b.units[i]) {
                    if u.pocket > 0 {
                        self.result.push(trf(
                            "{name} keeps {n} gold.",
                            &[("name", &u.name), ("n", &u.pocket.to_string())],
                        ));
                    }
                }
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
        // Before the story's condition holds there is no gold, and no word of it.
        if spoils.gold > 0 && s.g.spoils_gold(content) {
            s.g.gold = s.g.gold.saturating_add(spoils.gold);
            lines.push(trf(
                "You pick up {gold} gold.",
                &[("gold", &spoils.gold.to_string())],
            ));
        }
        let back = self.b.gold_recovered();
        if back > 0 {
            lines.push(trf(
                "You get back {gold} stolen gold.",
                &[("gold", &back.to_string())],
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
        let v = View::new(app, area);
        let boxes = self.boxes(app, &v);
        let pos = self.places(app, &v, &boxes);
        let mut c = self.scene_canvas(app, &v, &pos, &boxes);
        app.fade_scene(&mut c);
        app.surface.paint_at(buf, area, v.zoom as u32, &c);

        if let Some((rect, text)) = self.banner(app, &v, &boxes) {
            super::title::veiled(app, buf, rect);
            Paragraph::new(Line::styled(text, t.text()).centered())
                .wrap(Wrap { trim: true })
                .render(rect.inner(ratatui::layout::Margin::new(1, 0)), buf);
        }
        if self.phase == Phase::Command {
            self.draw_commands(app, buf, &boxes);
            if let Some((rect, name)) = self.tag(app, &v, &pos, &boxes) {
                super::title::veiled(app, buf, rect);
                buf.set_stringn(
                    rect.x + 1,
                    rect.y,
                    &name,
                    usize::from(rect.width.saturating_sub(2)),
                    t.selected(),
                );
            }
        }
        self.draw_party(app, buf, boxes.party);
        if matches!(self.phase, Phase::Won) && !self.result.is_empty() {
            let w = self
                .result
                .iter()
                .map(|l| l.chars().count())
                .max()
                .unwrap_or(10) as u16
                + 6;
            let h = self.result.len() as u16 + 2;
            let rect = ui::centered(area, w.min(area.width), h.min(area.height));
            super::title::veiled(app, buf, rect);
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

    /// Whoever the screen points at as acting: the one choosing, or the one whose turn it is.
    fn current(&self) -> Option<usize> {
        match self.phase {
            Phase::Command => self.actor(),
            Phase::Play => self.acting.or(self.turn),
            _ => None,
        }
    }

    /// The boxes over the scene, in cells: commands at the bottom left, a list above them
    /// while one is open, and the party's health at the bottom right.
    fn boxes(&self, app: &App, v: &View) -> Boxes {
        let area = v.area;
        let members = self.b.side(Side::Party).len() as u16;
        let party_w = PARTY_BOX_W.min(area.width.saturating_sub(2));
        let party_h = (members + 2).min(area.height);
        let party = Rect::new(
            area.right().saturating_sub(party_w + 1),
            area.bottom().saturating_sub(party_h + 1),
            party_w,
            party_h,
        );
        let cmd_w = 14.min(area.width);
        let cmd_h = 7.min(area.height);
        let left = v.cells((COMMANDS_X, 0, 1, 1)).x.max(area.x + 1);
        let commands = Rect::new(left, party.bottom().saturating_sub(cmd_h), cmd_w, cmd_h);
        let list = match &self.menu {
            Menu::List { entries, .. } if self.phase == Phase::Command => {
                let content = &app.ctx.content;
                let skills = matches!(&self.menu, Menu::List { skills: true, .. });
                let widest = entries
                    .iter()
                    .map(|id| {
                        if skills {
                            content.skill(id).name.chars().count()
                        } else {
                            content.item(id).name.chars().count()
                        }
                    })
                    .max()
                    .unwrap_or(0) as u16;
                let w = (widest.max(19) + 10).min(LIST_W).min(area.width - 2);
                let top = self.banner_rows(v).1 + 1;
                let room = commands.y.saturating_sub(top);
                let h = (entries.len() as u16 + 3).min(room);
                Rect::new(area.x + 1, commands.y.saturating_sub(h), w, h)
            }
            _ => Rect::default(),
        };
        Boxes {
            commands,
            list,
            party,
        }
    }

    /// The rows the banner may use: from the top of the screen down to where the enemies'
    /// heads could be.
    fn banner_rows(&self, v: &View) -> (u16, u16) {
        let top = v.cells((0, BANNER_Y, 1, 1)).y.max(v.area.y + 1);
        (top, top + 1)
    }

    /// The banner across the top: what is happening, or what to do next. One line, or two
    /// when it does not fit; centred, clear of the turn order on the right.
    fn banner(&self, app: &App, v: &View, b: &Boxes) -> Option<(Rect, String)> {
        let text = self.banner_text(app)?;
        let area = v.area;
        let column = v.cells(self.column(v, b).0).x;
        let mid = area.x + area.width / 2;
        let half = column
            .saturating_sub(mid)
            .saturating_sub(2)
            .min(mid - area.x);
        let room = (half * 2).max(10);
        let len = text.chars().count() as u16 + 4;
        let (w, h) = if len <= room { (len, 1) } else { (room, 2) };
        let (top, _) = self.banner_rows(v);
        Some((Rect::new(mid - w / 2, top, w, h), text))
    }

    /// What the banner says: the latest line while the battle plays out; while the party
    /// chooses, whose turn it is and what to choose, or for a while a line just said (no
    /// skills yet, not enough MP).
    fn banner_text(&self, app: &App) -> Option<String> {
        let last = self.log.back().cloned();
        match self.phase {
            Phase::Intro | Phase::Play | Phase::Lost => last,
            Phase::Won => None,
            Phase::Command => {
                let hold = u64::from(app.ctx.settings.battle_delay()) * 3;
                if let Some(at) = self.said_choosing {
                    let k = ((self.age - at) / hold) as usize;
                    if let Some(line) = self.opening.get(k) {
                        return Some(line.clone());
                    }
                    if k == 0 && last.is_some() {
                        return last;
                    }
                }
                let name = self.name(self.actor()?);
                let name = [("name", name.as_str())];
                Some(match &self.menu {
                    Menu::Top(_) => trf("{name}: choose a command", &name),
                    Menu::List { skills: true, .. } => trf("{name}: choose a skill", &name),
                    Menu::List { .. } => trf("{name}: choose an item", &name),
                    Menu::Target { .. } => trf("{name}: choose a target", &name),
                })
            }
        }
    }

    /// The name of the unit being aimed at, in a box over the marker above its head.
    fn tag(
        &self,
        app: &App,
        v: &View,
        pos: &[(i32, i32, i32, i32)],
        b: &Boxes,
    ) -> Option<(Rect, String)> {
        let _ = app;
        let i = self.targeted()?;
        let name = self.name(i);
        let (x, y, w, _) = pos[i];
        let w_cells = name.chars().count() as u16 + 2;
        let at = v.cells((x + w / 2, y - MARK_ROOM, 1, 1));
        let row = at.y.saturating_sub(1).max(self.banner_rows(v).1 + 1);
        let min_x = if self.b.units[i].side == Side::Party {
            b.commands.right()
        } else {
            v.area.x
        };
        let left =
            at.x.saturating_sub(w_cells / 2)
                .max(min_x)
                .min(v.area.right().saturating_sub(w_cells));
        Some((Rect::new(left, row, w_cells, 1), name))
    }

    /// Where each unit stands on the stage (top left and size). The enemies stand in a line
    /// across the middle of the clearing, a boss in the middle and nearer, at the size of its
    /// art like everyone else. The party stands in front, seen from behind, spread between
    /// the commands and its own box.
    fn places(&self, app: &App, v: &View, b: &Boxes) -> Vec<(i32, i32, i32, i32)> {
        let art = &app.ctx.art;
        let size = |i: usize, or: (i32, i32)| {
            art.sprite(&self.shown_sprite[i])
                .map_or(or, |s| (s.width as i32, s.height as i32))
        };
        let mut out = vec![(0, 0, 0, 0); self.b.units.len()];
        let enemies = self.b.side(Side::Enemy);
        let boss = enemies.iter().copied().find(|&i| self.b.units[i].boss);
        // The line from left to right: a boss in the middle, the others in turn on its left
        // and right.
        let mut line: Vec<usize> = enemies
            .iter()
            .copied()
            .filter(|&i| Some(i) != boss)
            .collect();
        if let Some(boss) = boss {
            let left: Vec<usize> = line.iter().copied().step_by(2).collect();
            let right: Vec<usize> = line.iter().copied().skip(1).step_by(2).collect();
            line = left.into_iter().rev().chain([boss]).chain(right).collect();
        }
        let widths: Vec<i32> = line.iter().map(|&i| size(i, (32, 32)).0).collect();
        let total = widths.iter().sum::<i32>() + ENEMY_GAP * (line.len() as i32 - 1).max(0);
        // Centred on the boss when there is one, else on the line.
        let mut x = match boss.and_then(|bi| line.iter().position(|&i| i == bi)) {
            Some(k) => {
                STAGE_W / 2 - widths[k] / 2 - widths[..k].iter().sum::<i32>() - ENEMY_GAP * k as i32
            }
            None => STAGE_W / 2 - total / 2,
        };
        for (&i, &w) in line.iter().zip(&widths) {
            let (_, h) = size(i, (32, 32));
            // A boss taller than 96 stands nearer still, its head clear of the banner.
            let feet = if Some(i) == boss {
                BOSS_FEET.max(BOSS_TOP + h)
            } else {
                ENEMY_FEET
            };
            out[i] = (x, feet - h, w, h);
            x += w + ENEMY_GAP;
        }
        // The party between the commands and its box, evenly, at most PARTY_STEP apart.
        let party = self.b.side(Side::Party);
        let lo = v.stage(b.commands).0 + v.stage(b.commands).2 + 4;
        let hi = v.stage(b.party).0 - 4;
        let n = party.len().max(1) as i32;
        let step = ((hi - lo) / n).clamp(PARTY_MIN_STEP, PARTY_STEP);
        let start = lo + ((hi - lo) - step * n) / 2;
        for (k, &i) in party.iter().enumerate() {
            let (w, h) = size(i, (20, 22));
            let cx = start + step * k as i32 + step / 2;
            out[i] = (cx - w / 2, PARTY_FEET - h, w, h);
        }
        out
    }

    /// The turn order down the right edge: where it starts on the stage (one portrait's
    /// box), and how many portraits fit above the party's box.
    fn column(&self, v: &View, b: &Boxes) -> ((i32, i32, i32, i32), usize) {
        let seen = v.seen();
        let x = seen.0 + seen.2 - FACE - 6;
        let top = seen.1 + 6;
        let bottom = v.stage(b.party).1 - 4;
        let fit = ((bottom - top + 2) / FACE_STEP).max(0) as usize;
        ((x, top, FACE + 2, FACE + 2), fit)
    }

    /// The portraits in the turn order: this round's, first to last, then after a gap as many
    /// of the next round's as fit. The one acting or choosing is lit, those who have had
    /// their turn this round are dimmed, and so is the next round.
    fn faces(&self, app: &App, fit: usize) -> Vec<(usize, Face)> {
        let mut out: Vec<(usize, Face)> = Vec::new();
        let now = self.current();
        let done_until = match self.phase {
            Phase::Play => self
                .turn
                .and_then(|t| self.order.iter().position(|&i| i == t)),
            _ => None,
        };
        for (k, &i) in self.order.iter().enumerate() {
            if !self.b.units[i].alive() && self.b.units[i].side == Side::Enemy {
                continue;
            }
            let face = if now == Some(i) {
                Face::Now
            } else if done_until.is_some_and(|d| k < d) {
                Face::Done
            } else {
                Face::Waiting
            };
            out.push((i, face));
        }
        out.truncate(fit);
        if out.len() + 1 < fit {
            for i in self.b.forecast(&app.ctx.content) {
                if out.len() + 1 >= fit {
                    break;
                }
                out.push((i, Face::Next));
            }
        }
        out
    }

    fn scene_canvas(&self, app: &App, v: &View, pos: &[(i32, i32, i32, i32)], b: &Boxes) -> Canvas {
        let art = &app.ctx.art;
        let mut c = Canvas::new(v.w.max(1) as usize, v.h.max(1) as usize, INK);
        // The scene, centred; a screen wider or taller than it carries its edges on.
        if let Some(sp) = art.sprite(&self.scene) {
            let frame = sp.frame_or_first("base");
            let (sw, sh) = (sp.width as i32, sp.height as i32);
            for y in 0..v.h {
                let sy = (y - v.oy).clamp(0, sh - 1);
                for x in 0..v.w {
                    let sx = (x - v.ox).clamp(0, sw - 1);
                    if let Some(k) = frame.pixels[(sy * sw + sx) as usize] {
                        c.set(x, y, art.palette.colors[k as usize]);
                    }
                }
            }
        }
        let at = |(x, y, w, h): (i32, i32, i32, i32)| (x + v.ox, y + v.oy, w, h);
        let target = self.targeted();
        let current = self.current();
        let pulse = (self.age / 6).is_multiple_of(2);
        let shake = if self.shake > 0 {
            if self.shake.is_multiple_of(2) { 2 } else { -2 }
        } else {
            0
        };
        let shown = |i: usize| {
            self.b.units[i].side == Side::Party
                || !self.gone[i]
                || self.fading.iter().any(|f| f.0 == i)
        };
        // Soft shadows on the ground first.
        for i in (0..self.b.units.len()).filter(|&i| shown(i)) {
            let (x, y, w, h) = at(pos[i]);
            ellipse(
                &mut c,
                (x + w / 2, y + h - 1, w * 2 / 5, 2),
                false,
                |c, px, py| {
                    if px >= 0 && py >= 0 && (px as usize) < c.width && (py as usize) < c.height {
                        let p = c.get(px as usize, py as usize);
                        c.set(px, py, p.lerp(INK, 0.4));
                    }
                },
            );
        }
        // Far things first, so nearer figures overlap them.
        let mut order: Vec<usize> = (0..self.b.units.len()).filter(|&i| shown(i)).collect();
        order.sort_by_key(|&i| pos[i].1 + pos[i].3);
        for i in order {
            let u = &self.b.units[i];
            let change = self.changing.as_ref().filter(|c| c.0 == i);
            let shown = change.map_or(&self.shown_sprite[i], |c| &c.2);
            let Some(sp) = art.sprite(shown) else {
                continue;
            };
            let (mut x, mut y, w, h) = at(pos[i]);
            let fading = self.fading.iter().find(|f| f.0 == i).map(|f| f.1);
            let acting = self.acting == Some(i) && self.phase == Phase::Play;
            let choosing = self.phase == Phase::Command && self.actor() == Some(i);
            let has = |f: &str| sp.frame(f).is_some();
            let beat = (self.age / 20 + i as u64) % 2;
            let frame = if u.side == Side::Enemy {
                // Art with more frames (the bosses) recoils when struck, swings in two steps,
                // and shows its last stand below 35% of its health.
                let struck = self.flash.iter().any(|f| f.0 == i);
                if let Some(c) = change {
                    format!("transform_{}", c.1 / TRANSFORM_TICKS)
                } else if struck && has("hit") {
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
            } else if (acting || choosing) && self.shown_hp[i] > 0 {
                // Seen from behind, stepping on the spot.
                format!("up_{}", (self.age / 6) % 2)
            } else {
                "up_0".into()
            };
            if u.side == Side::Party {
                if (acting || choosing) && self.shown_hp[i] > 0 {
                    // A step towards the enemies.
                    y -= 4;
                }
                x += shake;
            }
            let flash = self
                .flash
                .iter()
                .any(|f| f.0 == i && f.1 % 4 < 2)
                .then_some(Rgb(0xfb, 0xf6, 0xe9));
            let map = super::view::recolor_map(art, &u.recolor);
            let blend = if target == Some(i) && pulse {
                Some((Rgb(0xfb, 0xf6, 0xe9), 0.35))
            } else if u.side == Side::Party && self.shown_hp[i] <= 0 {
                Some((INK, 0.55))
            } else if u.has(Status::Sleep) || u.has(Status::Stun) {
                Some((ui::VIOLET, 0.25))
            } else if u.has(Status::Poison) {
                Some((ui::GREEN, 0.2))
            } else {
                None
            };
            let opts = DrawOpts {
                flash,
                recolor: Some(&map),
                blend,
                dither: fading.is_some_and(|f| f % 4 < 2)
                    || (u.side == Side::Party && self.shown_hp[i] <= 0),
                ..Default::default()
            };
            c.draw(&art.palette, sp, &frame, x, y, opts);
            if target == Some(i) {
                // A ring on the ground round the target, and a marker over its head.
                ellipse(
                    &mut c,
                    (x + w / 2, y + h - 1, w / 2 + 2, 3 + i32::from(pulse)),
                    true,
                    |c, px, py| c.set(px, py, ui::LEMON),
                );
                arrow(
                    &mut c,
                    x + w / 2,
                    y - MARK_ROOM + 2 + i32::from(pulse),
                    ui::LEMON,
                );
            } else if current == Some(i) {
                arrow(
                    &mut c,
                    x + w / 2,
                    (y - 8).max(1) + i32::from(pulse),
                    ui::GOLD,
                );
            }
            // The health of a standing enemy, under its feet.
            if u.side == Side::Enemy && !self.gone[i] && fading.is_none() {
                let bw = (w * 2 / 3).clamp(20, 48);
                let (bx, by) = (x + w / 2 - bw / 2, y + h + 3);
                c.fill_rect(bx - 1, by - 1, bw + 2, 4, INK);
                c.fill_rect(bx, by, bw, 2, Rgb(0x4a, 0x1c, 0x22));
                let left = bw * self.shown_hp[i].clamp(0, u.max_hp) / u.max_hp.max(1);
                c.fill_rect(bx, by, left, 2, ui::RED);
            }
        }
        // Effects and numbers on top.
        if let Some((u, fx, age)) = &self.fx
            && let Some(sp) = art.sprite(fx)
        {
            let (x, y, w, h) = at(pos[*u]);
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
            let (x, y, w, _) = at(pos[p.unit]);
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
        // The turn order, down the right edge.
        let ((cx, cy, _, _), fit) = self.column(v, b);
        let mut y = cy + v.oy;
        let mut last = None;
        for (i, face) in self.faces(app, fit) {
            if face == Face::Next && last != Some(Face::Next) {
                // A gap before the next round.
                y += 3;
            }
            self.portrait(app, &mut c, i, face, cx + v.ox, y);
            y += FACE_STEP;
            last = Some(face);
        }
        c
    }

    /// A unit's face in the turn order at (`x`, `y`), in a frame of its side's colour.
    fn portrait(&self, app: &App, c: &mut Canvas, i: usize, face: Face, x: i32, y: i32) {
        let u = &self.b.units[i];
        let frame = match (face, u.side) {
            (Face::Now, _) => ui::LEMON,
            (_, Side::Party) => ui::RUNE,
            (_, Side::Enemy) => ui::RED,
        };
        c.fill_rect(x, y, FACE + 2, FACE + 2, frame);
        let mut f = head(&app.ctx.art, u);
        match face {
            Face::Done | Face::Next => f.tint(INK, 0.5),
            _ if u.side == Side::Party && !u.alive() => f.tint(INK, 0.6),
            _ => {}
        }
        c.blit(&f, x + 1, y + 1);
    }

    /// Commands at the bottom left, under the name of who chooses, and the open list of
    /// skills or items above them.
    fn draw_commands(&self, app: &App, buf: &mut Buffer, b: &Boxes) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let Some(actor) = self.actor() else { return };
        super::title::veiled(app, buf, b.commands);
        let inner = t.frame(buf, b.commands, &self.name(actor));
        let top = match &self.menu {
            Menu::Top(c) => Some(*c),
            Menu::List { skills, .. } => Some(if *skills { 1 } else { 2 }),
            Menu::Target { .. } => None,
        };
        for (i, c) in commands().iter().enumerate() {
            let enabled = self.open(actor, i);
            let line = t.row(*c, top == Some(i), enabled);
            buf.set_line(inner.x, inner.y + i as u16, &line, inner.width);
        }
        let Menu::List {
            skills,
            entries,
            cursor,
        } = &self.menu
        else {
            return;
        };
        if b.list.is_empty() {
            return;
        }
        super::title::veiled(app, buf, b.list);
        let inner = t.frame(
            buf,
            b.list,
            if *skills { tr("Skills") } else { tr("Items") },
        );
        let rows = inner.height.saturating_sub(1) as usize;
        let start = ui::scroll(*cursor, rows);
        let u = &self.b.units[actor];
        let w = usize::from(inner.width.saturating_sub(7));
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
            let label = super::menu::row_text(&label, w, k == *cursor, app.frame);
            let mut line = t.row(format!("{label:<w$}"), k == *cursor, ok);
            line.spans.push(Span::styled(right, t.mp()));
            buf.set_line(inner.x, inner.y + (k - start) as u16, &line, inner.width);
        }
        if let Some(id) = entries.get(*cursor) {
            let desc = if *skills {
                content.skill(id).description.clone()
            } else {
                let d = content.item(id);
                app.session
                    .as_ref()
                    .map_or(d.description.as_str(), |s| {
                        s.g.text_now(&d.description, &d.description_when, content)
                    })
                    .to_string()
            };
            buf.set_string(
                inner.x,
                inner.bottom().saturating_sub(1),
                ui::marquee(&desc, inner.width as usize, app.frame),
                t.dim(),
            );
        }
    }

    /// The party's health and magic, one member a row, at the bottom right.
    fn draw_party(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        super::title::veiled(app, buf, area);
        let inner = t.frame(buf, area, "");
        let current = self.current();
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
                    format!("{:<8.8} ", u.name),
                    if current == Some(i) {
                        t.selected()
                    } else {
                        t.text()
                    },
                ),
                Span::styled(format!("{} ", tr("HP")), t.bad()),
                t.gauge(hp, u.max_hp, 7, t.hp_style(hp, u.max_hp)),
                Span::styled(format!(" {hp:>3}"), t.hp_style(hp, u.max_hp)),
                Span::styled(format!("/{:<3}", u.max_hp), t.dim()),
            ];
            if u.max_mp > 0 {
                spans.push(Span::styled(format!(" {} ", tr("MP")), t.mp()));
                spans.push(t.gauge(mp, u.max_mp, 5, t.mp()));
                spans.push(Span::styled(format!(" {mp:>3}"), t.mp()));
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
}

/// The battle stage, like the `bs_*` scenes: 384 x 216 art pixels, five device pixels each
/// on a 1920x1080 screen. Other screens take the smallest whole zoom that fills the height,
/// cut evenly at the edges, so keep what matters within x 64..319.
const STAGE_W: i32 = 384;
const STAGE_H: i32 = 216;
/// Where the enemies stand (their feet), a boss a little nearer, and the party in front.
const ENEMY_FEET: i32 = 120;
const BOSS_FEET: i32 = 138;
/// The highest a boss's head may reach: room for the banner and the marker over it. A 96
/// pixel boss stands at BOSS_FEET; a 128 one comes nearer to keep its head here.
const BOSS_TOP: i32 = 28;
const PARTY_FEET: i32 = 192;
/// Space between enemies side by side.
const ENEMY_GAP: i32 = 14;
/// The party's spacing: at most this far apart, and never closer than this.
const PARTY_STEP: i32 = 52;
const PARTY_MIN_STEP: i32 = 24;
/// The commands' left edge on the stage.
const COMMANDS_X: i32 = 56;
/// The banner's top on the stage.
const BANNER_Y: i32 = 8;
/// Room above a unit's head for the marker over it.
const MARK_ROOM: i32 = 8;
/// Cells of the party's box, and the widest list of skills or items.
const PARTY_BOX_W: u16 = 44;
const LIST_W: u16 = 34;
/// The turn order: faces 16 pixels square in a frame, one under the other.
const FACE: i32 = 16;
const FACE_STEP: i32 = FACE + 3;

/// How a face in the turn order shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    /// Acting, or choosing, now.
    Now,
    /// Still to act this round.
    Waiting,
    /// Has acted this round.
    Done,
    /// In the next round.
    Next,
}

/// The boxes over the scene, in cells.
struct Boxes {
    commands: Rect,
    list: Rect,
    party: Rect,
}

/// The battle canvas on the screen: its zoom and size, where the stage lies on it, and how
/// its pixels meet the cells.
#[derive(Clone, Copy, Debug)]
struct View {
    zoom: i32,
    /// The canvas, in art pixels.
    w: i32,
    h: i32,
    /// The stage's top left on the canvas (negative where the screen cuts it).
    ox: i32,
    oy: i32,
    area: Rect,
    /// Device pixels per cell.
    cell: (i32, i32),
}

impl View {
    fn new(app: &App, area: Rect) -> View {
        let (zoom, (w, h)) = app.surface.cover(area, STAGE_H as u32);
        let (cw, ch) = app.surface.cell();
        View {
            zoom: zoom as i32,
            w,
            h,
            ox: (w - STAGE_W) / 2,
            oy: (h - STAGE_H) / 2,
            area,
            cell: (cw as i32, ch as i32),
        }
    }

    /// Device pixels from the area's top left to the canvas's: the canvas is centred on it.
    fn shift(&self) -> (i32, i32) {
        let aw = i32::from(self.area.width) * self.cell.0;
        let ah = i32::from(self.area.height) * self.cell.1;
        ((aw - self.w * self.zoom) / 2, (ah - self.h * self.zoom) / 2)
    }

    /// The cells over a rectangle of the stage, within the area.
    fn cells(&self, (x, y, w, h): (i32, i32, i32, i32)) -> Rect {
        let (sx, sy) = self.shift();
        let z = self.zoom;
        let (l, t) = (sx + (self.ox + x) * z, sy + (self.oy + y) * z);
        let (r, b) = (l + w.max(1) * z, t + h.max(1) * z);
        let cols = i32::from(self.area.width);
        let rows = i32::from(self.area.height);
        let c0 = l.div_euclid(self.cell.0).clamp(0, cols);
        let c1 = ((r - 1).div_euclid(self.cell.0) + 1).clamp(c0, cols);
        let r0 = t.div_euclid(self.cell.1).clamp(0, rows);
        let r1 = ((b - 1).div_euclid(self.cell.1) + 1).clamp(r0, rows);
        Rect::new(
            self.area.x + c0 as u16,
            self.area.y + r0 as u16,
            (c1 - c0) as u16,
            (r1 - r0) as u16,
        )
    }

    /// The rectangle of the stage under some cells.
    fn stage(&self, r: Rect) -> (i32, i32, i32, i32) {
        let (sx, sy) = self.shift();
        let z = self.zoom;
        let l = i32::from(r.x - self.area.x) * self.cell.0 - sx;
        let t = i32::from(r.y - self.area.y) * self.cell.1 - sy;
        let rr = l + i32::from(r.width) * self.cell.0;
        let b = t + i32::from(r.height) * self.cell.1;
        let (x0, y0) = (l.div_euclid(z) - self.ox, t.div_euclid(z) - self.oy);
        let (x1, y1) = (
            (rr + z - 1).div_euclid(z) - self.ox,
            (b + z - 1).div_euclid(z) - self.oy,
        );
        (x0, y0, x1 - x0, y1 - y0)
    }

    /// The part of the stage the screen shows.
    fn seen(&self) -> (i32, i32, i32, i32) {
        self.stage(self.area)
    }
}

/// How long each frame of a boss's change shows, in ticks.
const TRANSFORM_TICKS: u32 = 5;

/// How many frames a boss's change has in its new art: `transform_0`, `transform_1`, …
fn transform_steps(art: &crate::render::Art, sprite: &str) -> u32 {
    art.sprite(sprite).map_or(0, |sp| {
        (0..)
            .take_while(|i| sp.frame(&format!("transform_{i}")).is_some())
            .count() as u32
    })
}

/// A face for the turn order, 16 pixels square: the head and shoulders of a party member
/// (as in dialogue, from the top of its front frame), or the head of an enemy: the top of
/// its art, a square half as wide as the sprite around its middle, brought down to 16.
fn head(art: &crate::render::Art, u: &Unit) -> Canvas {
    let bg = Rgb(0x27, 0x20, 0x38);
    let mut out = Canvas::new(FACE as usize, FACE as usize, bg);
    if u.side == Side::Party {
        let p = super::view::portrait_canvas(art, &u.sprite, &u.recolor, bg);
        let (dx, dy) = ((p.width as i32 - FACE) / 2, 1);
        for y in 0..FACE {
            for x in 0..FACE {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && py >= 0 && (px as usize) < p.width && (py as usize) < p.height {
                    out.set(x, y, p.get(px as usize, py as usize));
                }
            }
        }
        return out;
    }
    let Some(sp) = art.sprite(&u.sprite) else {
        return out;
    };
    let frame = sp.frame_or_first("idle_0");
    let (w, h) = (sp.width as i32, sp.height as i32);
    let opaque = |x: i32, y: i32| frame.pixels[(y * w + x) as usize].is_some();
    let side = (w / 2).max(FACE);
    let top = (0..h).find(|&y| (0..w).any(|x| opaque(x, y))).unwrap_or(0);
    // Centred on the art in the rows the square takes.
    let cols: Vec<i32> = (0..w)
        .filter(|&x| (top..(top + side).min(h)).any(|y| opaque(x, y)))
        .collect();
    let mid = cols
        .first()
        .zip(cols.last())
        .map_or(w / 2, |(a, b)| (a + b) / 2);
    let x0 = (mid - side / 2).clamp(0, (w - side).max(0));
    let y0 = (top - 1).max(0);
    let step = side / FACE;
    for y in 0..FACE {
        for x in 0..FACE {
            let (sx, sy) = (x0 + x * step, y0 + y * step);
            if sx < w
                && sy < h
                && let Some(k) = frame.pixels[(sy * w + sx) as usize]
            {
                out.set(x, y, art.palette.colors[k as usize]);
            }
        }
    }
    out
}

/// A small marker pointing down at (`x`, `y`), its tip four rows lower.
fn arrow(c: &mut Canvas, x: i32, y: i32, colour: Rgb) {
    for (dy, half) in [(0, 3), (1, 2), (2, 1), (3, 0)] {
        for dx in -half..=half {
            c.set(x + dx, y + dy, colour);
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

/// The scene of a battle at night: `<name>_night` when the art has one. The Vale's own
/// night is `bs_night`.
fn night_scene(day: String, art: &crate::render::Art) -> String {
    let night = format!("{day}_night");
    if art.sprite(&night).is_some() {
        night
    } else if day == "bs_vale" {
        "bs_night".into()
    } else {
        day
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Ctx, Session, demo};
    use crate::game::GameTime;

    /// 1366x768 and 1920x1080 in the browser: cells and their size in device pixels.
    const SCREENS: [((u16, u16), (u32, u32)); 2] = [((227, 64), (6, 12)), ((160, 45), (12, 24))];

    /// The demo party in a battle against `foes`, at `hour`.
    fn battle(foes: &[&str], hour: u64) -> (App, BattleUi) {
        let mut app = App::new(Ctx::boot(None).unwrap());
        let mut g = demo::demo_game(&app.ctx);
        g.time = GameTime(hour * 60);
        app.session = Some(Session::new(g, &app.ctx.content));
        let foes: Vec<String> = foes.iter().map(|f| f.to_string()).collect();
        let b = BattleUi::new(&mut app, &foes, None, None).unwrap();
        (app, b)
    }

    fn view(app: &mut App, (cells, px): ((u16, u16), (u32, u32))) -> View {
        app.surface.set_cell_size(px);
        View::new(app, Rect::new(0, 0, cells.0, cells.1))
    }

    #[test]
    fn the_stage_is_the_scene_at_five_to_one_on_a_1920_screen() {
        let (mut app, _) = battle(&["gnawer"], 12);
        let v = view(&mut app, SCREENS[1]);
        assert_eq!(v.zoom, 5);
        // Every pixel of the stage, and at most part of one more where the cells end.
        let (x, y, w, h) = v.seen();
        assert!(x == 0 && y == 0 && (STAGE_W..=STAGE_W + 1).contains(&w) && h == STAGE_H);
        // 1366x768: zoom 4, the stage cut evenly at the edges.
        let v = view(&mut app, SCREENS[0]);
        assert_eq!(v.zoom, 4);
        let (x, y, w, h) = v.seen();
        assert!((x - (STAGE_W - x - w)).abs() <= 1 && (y - (STAGE_H - y - h)).abs() <= 1);
        assert!(
            x <= 64 && x + w >= 320,
            "what matters is seen: {:?}",
            v.seen()
        );
    }

    #[test]
    fn battles_take_their_scene_and_bosses_their_arena() {
        let (_, b) = battle(&["gnawer"], 12);
        assert_eq!(b.backdrop(), "bs_vale");
        let (_, b) = battle(&["gnawer"], 23);
        assert_eq!(b.backdrop(), "bs_night");
        // Every boss fights in its arena, which wins over any scene asked for, by night as by
        // day.
        let (app, _) = battle(&["gnawer"], 12);
        let bosses: Vec<(String, String)> = app
            .ctx
            .content
            .enemies
            .values()
            .filter(|d| d.boss)
            .map(|d| (d.id.clone(), d.sprite.clone()))
            .collect();
        assert_eq!(bosses.len(), 5, "{bosses:?}");
        for (id, sprite) in bosses {
            let arena = format!("bs_{sprite}");
            assert!(app.ctx.art.sprite(&arena).is_some(), "{id}: no {arena}");
            for (hour, asked) in [
                (12, None),
                (23, None),
                (12, Some("bs_ruins")),
                (23, Some("bs_vale")),
            ] {
                let (mut app, _) = battle(&["gnawer"], hour);
                let foes = [id.clone()];
                let b = BattleUi::new(&mut app, &foes, None, asked.map(String::from)).unwrap();
                assert_eq!(b.backdrop(), arena, "{id} at {hour}:00, asked {asked:?}");
            }
        }
    }

    #[test]
    fn an_enemy_with_its_own_scene_fights_there_after_a_boss() {
        let (app, _) = battle(&["gnawer"], 12);
        let sprite = &app.ctx.content.enemies["greymane"].sprite;
        assert!(!app.ctx.content.enemies["greymane"].boss);
        let own = format!("bs_{sprite}");
        assert!(app.ctx.art.sprite(&own).is_some(), "no {own}");
        let king = format!("bs_{}", app.ctx.content.enemies["mudscrap_king"].sprite);
        let cases: [(&[&str], u64, Option<&str>, &str); 6] = [
            // Its scene, by day and by night, whatever scene is asked for.
            (&["greymane"], 12, None, &own),
            (&["greymane"], 23, None, &own),
            (&["greymane"], 12, Some("bs_ruins"), &own),
            (&["gnawer", "greymane"], 23, Some("bs_hills"), &own),
            // A boss's arena comes first.
            (&["greymane", "mudscrap_king"], 12, None, &king),
            // With no scene of their own, the scene asked for.
            (&["gnawer", "gnawer"], 12, Some("bs_ruins"), "bs_ruins"),
        ];
        for (foes, hour, asked, want) in cases {
            let (mut app, _) = battle(&["gnawer"], hour);
            let foes: Vec<String> = foes.iter().map(|f| f.to_string()).collect();
            let b = BattleUi::new(&mut app, &foes, None, asked.map(String::from)).unwrap();
            assert_eq!(b.backdrop(), want, "{foes:?} at {hour}:00, asked {asked:?}");
        }
    }

    #[test]
    fn the_party_stands_in_front_seen_from_behind_one_tile_tall() {
        let (mut app, b) = battle(&["gnawer", "gnawer", "gnawer"], 12);
        for screen in SCREENS {
            let v = view(&mut app, screen);
            let boxes = b.boxes(&app, &v);
            let pos = b.places(&app, &v, &boxes);
            let party = b.b.side(Side::Party);
            for (k, &i) in party.iter().enumerate() {
                let sp = app.ctx.art.sprite(&b.b.units[i].sprite).unwrap();
                assert!(sp.frame("up_0").is_some(), "a frame from behind");
                let (x, y, w, h) = pos[i];
                assert_eq!(
                    (w, h),
                    (sp.width as i32, sp.height as i32),
                    "at its own size"
                );
                assert!(h <= 24, "about a tile tall");
                assert_eq!(y + h, PARTY_FEET);
                if k > 0 {
                    let prev = pos[party[k - 1]];
                    assert!(x >= prev.0 + prev.2 + 2, "side by side, apart");
                }
            }
            for &i in &b.b.side(Side::Enemy) {
                assert_eq!(pos[i].1 + pos[i].3, ENEMY_FEET);
            }
        }
    }

    /// Give the boss of a battle test art `side` pixels square, as if it were drawn so.
    fn boss_art(app: &mut App, b: &mut BattleUi, side: usize) {
        let name = format!("zz_boss_{side}");
        let mut text = format!("sprite {name}\nsize {side} {side}\n");
        for f in ["idle_0", "idle_1"] {
            text.push_str(&format!("frame {f}\n"));
            text.push_str(&format!("{}\n", "K".repeat(side)).repeat(side));
        }
        let palette = app.ctx.art.palette.clone();
        app.ctx
            .art
            .sprites
            .add_file("test", &text, &palette)
            .unwrap();
        let boss = b.b.side(Side::Enemy)[0];
        b.b.units[boss].sprite.clone_from(&name);
        b.shown_sprite[boss] = name;
    }

    #[test]
    fn a_boss_stands_in_the_middle_larger_with_its_followers_at_their_size() {
        // Story bosses are 128 pixels square; the others stay 96.
        for side in [96, 128] {
            let (mut app, mut b) = battle(&["mudscrap_king", "mudscrap", "mudscrap"], 12);
            boss_art(&mut app, &mut b, side);
            a_boss_in_the_middle(&mut app, &b, side as i32);
        }
    }

    fn a_boss_in_the_middle(app: &mut App, b: &BattleUi, side: i32) {
        for screen in SCREENS {
            let v = view(app, screen);
            let pos = b.places(app, &v, &b.boxes(app, &v));
            let enemies = b.b.side(Side::Enemy);
            let boss = pos[enemies[0]];
            assert_eq!((boss.2, boss.3), (side, side), "the boss at its own size");
            assert_eq!(boss.0 + boss.2 / 2, STAGE_W / 2, "in the middle");
            if side == 96 {
                assert_eq!(boss.1 + boss.3, BOSS_FEET, "where it always stood");
            } else {
                assert_eq!(boss.1, BOSS_TOP, "its head clear of the banner");
            }
            let party_top =
                b.b.side(Side::Party)
                    .iter()
                    .map(|&i| pos[i].1)
                    .min()
                    .unwrap();
            assert!(boss.1 + boss.3 < party_top, "behind the party, not over it");
            let (a, c) = (pos[enemies[1]], pos[enemies[2]]);
            for m in [a, c] {
                assert_eq!((m.2, m.3), (32, 32), "followers at their own size");
                assert!(
                    m.0 + m.2 <= boss.0 || m.0 >= boss.0 + boss.2,
                    "beside the boss"
                );
            }
            assert!(a.0 < boss.0 && c.0 > boss.0, "one on each side");
        }
    }

    /// Cells of the boxes and labels over the scene.
    fn overlays(app: &App, b: &BattleUi, v: &View) -> Vec<(&'static str, Rect)> {
        let boxes = b.boxes(app, v);
        let pos = b.places(app, v, &boxes);
        let mut out = vec![
            ("commands", boxes.commands),
            ("list", boxes.list),
            ("party box", boxes.party),
            ("turn order", {
                let ((x, y, w, _), fit) = b.column(v, &boxes);
                v.cells((x, y, w, FACE_STEP * fit as i32))
            }),
        ];
        if let Some((r, _)) = b.banner(app, v, &boxes) {
            out.push(("banner", r));
        }
        if let Some((r, _)) = b.tag(app, v, &pos, &boxes) {
            out.push(("target's name", r));
        }
        out
    }

    #[test]
    fn nothing_over_the_scene_covers_the_enemies_or_the_party() {
        // The fights, and the side of the boss's art when it is not its own (a boss drawn at
        // 128 pixels).
        let fights: [(&[&str], usize); 6] = [
            (&["gnawer", "gnawer", "gnawer"], 0),
            (
                &["gnawer", "bramblehog", "copperbeak", "gnawer", "thornwolf"],
                0,
            ),
            (&["mudscrap_king", "mudscrap", "mudscrap"], 0),
            (&["rootmother"], 0),
            (&["mudscrap_king", "mudscrap", "mudscrap"], 128),
            (&["rootmother"], 128),
        ];
        for (foes, side) in fights {
            let (mut app, mut b) = battle(foes, 12);
            if side > 0 {
                boss_art(&mut app, &mut b, side);
            }
            b.begin_round(&app.ctx.content);
            let actor = b.actor().unwrap();
            let skills = b.b.units[actor].skills.clone();
            let enemies = b.b.living(Side::Enemy);
            let menus = [
                Menu::Top(0),
                Menu::List {
                    skills: true,
                    entries: if skills.is_empty() {
                        vec!["fire".into()]
                    } else {
                        skills
                    },
                    cursor: 0,
                },
                Menu::Target {
                    pending: Pending::Attack,
                    list: enemies.clone(),
                    cursor: 0,
                    back: Box::new(Menu::Top(0)),
                },
                Menu::Target {
                    pending: Pending::Attack,
                    list: enemies.clone(),
                    cursor: enemies.len() - 1,
                    back: Box::new(Menu::Top(0)),
                },
            ];
            for screen in SCREENS {
                let v = view(&mut app, screen);
                for menu in &menus {
                    b.menu = menu.clone();
                    let boxes = b.boxes(&app, &v);
                    let pos = b.places(&app, &v, &boxes);
                    for (what, r) in overlays(&app, &b, &v) {
                        for (i, &p) in pos.iter().enumerate() {
                            let unit = v.cells(p);
                            assert!(
                                r.intersection(unit).is_empty(),
                                "{what} {r:?} covers {} {unit:?} on {screen:?}, {foes:?}, {menu:?}",
                                b.b.units[i].name
                            );
                        }
                    }
                }
            }
        }
    }

    /// The banner, tick by tick, while `events` play out.
    fn banners(app: &mut App, b: &mut BattleUi, events: Vec<Ev>) -> Vec<String> {
        b.events = events.into();
        b.phase = Phase::Play;
        b.wait = 0;
        let mut seen = Vec::new();
        for _ in 0..600 {
            b.tick(app);
            seen.push(b.banner_text(app).unwrap_or_default());
            if b.events.is_empty() && b.wait == 0 {
                break;
            }
        }
        seen
    }

    #[test]
    fn the_banner_holds_every_line_for_the_battle_speed() {
        for speed in ["slow", "normal", "fast"] {
            let (mut app, mut b) = battle(&["gnawer", "gnawer"], 12);
            app.ctx.settings.battle_speed = speed.into();
            let delay = app.ctx.settings.battle_delay() as usize;
            let hero = b.b.side(Side::Party)[0];
            let foe = b.b.side(Side::Enemy)[0];
            let events = vec![
                Ev::Turn { actor: hero },
                Ev::Act {
                    actor: hero,
                    text: "Wren looks for a way out...".into(),
                },
                Ev::EscapeFailed,
                Ev::StatusOn {
                    target: foe,
                    status: Status::Poison,
                },
                Ev::StatusOn {
                    target: hero,
                    status: Status::Sleep,
                },
                Ev::Damage {
                    target: hero,
                    amount: 7,
                    crit: true,
                    weak: false,
                    resisted: false,
                },
                Ev::StatusOff {
                    target: hero,
                    status: Status::Sleep,
                },
            ];
            let wanted = [
                "Wren looks for a way out...".to_string(),
                tr("There's no way out yet!").to_string(),
                trf(
                    "{name} is {status}.",
                    &[
                        ("name", &b.name(foe)),
                        ("status", &Status::Poison.label().to_lowercase()),
                    ],
                ),
                trf(
                    "{name} is {status}.",
                    &[
                        ("name", &b.name(hero)),
                        ("status", &Status::Sleep.label().to_lowercase()),
                    ],
                ),
                format!(
                    "{} {}",
                    tr("A critical blow!"),
                    trf(
                        "{name} takes {amount} damage.",
                        &[("name", &b.name(hero)), ("amount", "7")]
                    )
                ),
                trf(
                    "{name} is no longer {status}.",
                    &[
                        ("name", &b.name(hero)),
                        ("status", &Status::Sleep.label().to_lowercase()),
                    ],
                ),
            ];
            let seen = banners(&mut app, &mut b, events);
            for line in wanted {
                let ticks = seen.iter().filter(|s| **s == line).count();
                assert!(
                    ticks >= delay,
                    "{speed}: \"{line}\" shown {ticks} ticks, under {delay}: {seen:?}"
                );
            }
        }
    }

    #[test]
    fn a_line_said_while_choosing_shows_before_the_prompt() {
        let (mut app, mut b) = battle(&["gnawer"], 12);
        b.begin_round(&app.ctx.content);
        let name = b.name(b.actor().unwrap());
        assert_eq!(
            b.banner_text(&app).unwrap(),
            trf("{name}: choose a command", &[("name", &name)])
        );
        b.say(tr("You have nothing to use."));
        assert_eq!(b.banner_text(&app).unwrap(), tr("You have nothing to use."));
        for _ in 0..app.ctx.settings.battle_delay() * 3 {
            b.tick(&mut app);
        }
        assert_eq!(
            b.banner_text(&app).unwrap(),
            trf("{name}: choose a command", &[("name", &name)])
        );
    }

    #[test]
    fn a_command_a_boss_took_stays_in_the_menu_and_does_nothing() {
        let (mut app, mut b) = battle(&["gnawer"], 12);
        let gnawer = b.b.side(Side::Enemy)[0];
        b.b.units[gnawer].steals_commands = true;
        b.begin_round(&app.ctx.content);
        let said = b.banner_text(&app).unwrap();
        assert!(said.contains("steals the"), "{said}");
        let actor = b.actor().unwrap();
        // Take the hero's Fight whatever was taken, and try it.
        b.b.taken.entry(actor).or_default().insert(Cmd::Fight);
        assert!(!b.open(actor, 0));
        b.menu = Menu::Top(0);
        b.command_key(&mut app, Some(Act::Confirm));
        assert_eq!(b.menu, Menu::Top(0), "nothing opens");
        assert!(b.cmds.is_empty(), "nothing chosen");
    }

    #[test]
    fn what_a_boss_takes_and_what_comes_back_show_one_after_the_other() {
        let (mut app, mut b) = battle(&["gnawer"], 12);
        let gnawer = b.b.side(Side::Enemy)[0];
        b.b.units[gnawer].steals_commands = true;
        let leader = b.b.side(Side::Party)[0];
        b.b.taken.entry(leader).or_default().insert(Cmd::Items);
        b.begin_round(&app.ctx.content);
        let hold = app.ctx.settings.battle_delay() * 3;
        let mut seen = Vec::new();
        for _ in 0..hold * 3 {
            let said = b.banner_text(&app).unwrap();
            if seen.last() != Some(&said) {
                seen.push(said);
            }
            b.tick(&mut app);
        }
        assert_eq!(seen.len(), 3, "{seen:?}");
        assert!(seen[0].contains("remembers the Items command"), "{seen:?}");
        assert!(seen[1].contains("steals the"), "{seen:?}");
        assert!(seen[2].contains("choose a command"), "{seen:?}");
    }

    #[test]
    fn a_thief_left_behind_keeps_the_gold_and_the_party_is_told() {
        let (mut app, mut b) = battle(&["gnawer"], 12);
        app.session.as_mut().unwrap().g.gold = 40;
        let thief = b.b.side(Side::Enemy)[0];
        b.b.units[thief].pocket = 5;
        b.b.outcome = Some(Outcome::Fled);
        let keeps = trf(
            "{name} keeps {n} gold.",
            &[("name", &b.name(thief)), ("n", "5")],
        );
        b.end_of_events(&mut app);
        assert_eq!(app.session.as_ref().unwrap().g.gold, 35);
        assert!(b.result.contains(&keeps), "{:?}", b.result);

        // Defeat says no more than it did.
        let (mut app, mut b) = battle(&["gnawer"], 12);
        b.b.units[thief].pocket = 5;
        b.b.outcome = Some(Outcome::Lost);
        b.end_of_events(&mut app);
        assert!(b.result.is_empty() && !b.log.contains(&keeps));
    }

    #[test]
    fn snatched_gold_is_lost_unless_the_thief_is_beaten() {
        let gold = |app: &App| app.session.as_ref().unwrap().g.gold;
        for beaten in [false, true] {
            let (mut app, mut b) = battle(&["gnawer"], 12);
            app.session.as_mut().unwrap().g.gold = 40;
            let thief = b.b.side(Side::Enemy)[0];
            b.b.units[thief].pocket = 5;
            b.b.units[thief].fled = !beaten;
            b.b.units[thief].hp = 0;
            b.b.outcome = Some(if beaten { Outcome::Won } else { Outcome::Fled });
            b.end_of_events(&mut app);
            if beaten {
                assert!(gold(&app) >= 40, "nothing lost");
                assert!(b.result.iter().any(|l| l == "You get back 5 stolen gold."));
            } else {
                assert_eq!(gold(&app), 35, "gone with the thief");
            }
        }
    }

    #[test]
    fn the_spoils_are_all_listed_when_the_battle_is_won() {
        let (mut app, mut b) = battle(&["gnawer"], 12);
        app.surface.set_cell_size((6, 12));
        b.phase = Phase::Won;
        b.result = vec![
            tr("Victory!").to_string(),
            trf("Found {item}!", &[("item", "Potion")]),
            "Wren reaches level 7!".to_string(),
        ];
        let area = Rect::new(0, 0, 227, 64);
        let mut buf = Buffer::empty(area);
        b.draw(&app, &mut buf, area);
        let text: String = buf.content.iter().map(|c| c.symbol()).collect();
        for line in &b.result {
            assert!(text.contains(line.as_str()), "{line} on screen");
        }
    }

    #[test]
    fn the_turn_order_lists_this_round_then_the_next() {
        let (mut app, mut b) = battle(&["gnawer", "gnawer"], 12);
        b.begin_round(&app.ctx.content);
        let v = view(&mut app, SCREENS[1]);
        let (_, fit) = b.column(&v, &b.boxes(&app, &v));
        let faces = b.faces(&app, fit);
        let round: Vec<usize> = faces
            .iter()
            .filter(|f| f.1 != Face::Next)
            .map(|f| f.0)
            .collect();
        assert_eq!(round, b.order, "this round's order first");
        assert!(faces.len() <= fit);
        let now = faces.iter().find(|f| f.1 == Face::Now).map(|f| f.0);
        assert_eq!(now, b.actor(), "whoever chooses is lit");
        assert!(
            faces.iter().any(|f| f.1 == Face::Next),
            "then the next round"
        );
    }

    /// A boss's new art: its own size, with `steps` frames of change.
    fn new_form(app: &mut App, name: &str, (w, h): (usize, usize), steps: u32) {
        let mut text = format!("sprite {name}\nsize {w} {h}\n");
        let frames = ["idle_0", "idle_1", "act", "hit"]
            .map(String::from)
            .into_iter()
            .chain((0..steps).map(|i| format!("transform_{i}")));
        for f in frames {
            text.push_str(&format!("frame {f}\n"));
            text.push_str(&format!("{}\n", "K".repeat(w)).repeat(h));
        }
        let palette = app.ctx.art.palette.clone();
        app.ctx
            .art
            .sprites
            .add_file("test", &text, &palette)
            .unwrap();
    }

    #[test]
    fn a_form_in_the_same_art_and_name_only_says_its_line() {
        let (mut app, mut b) = battle(&["mudscrap_king"], 12);
        app.ctx.settings.effects = true;
        let boss = b.b.side(Side::Enemy)[0];
        let (sprite, name) = (b.shown_sprite[boss].clone(), b.name(boss));
        b.events = vec![Ev::Transform {
            target: boss,
            form: 1,
            hp: 90,
            sprite: sprite.clone(),
            name: name.clone(),
            say: Some("Enough!".into()),
        }]
        .into();
        b.phase = Phase::Play;
        b.wait = 0;
        b.tick(&mut app);
        assert!(b.log.iter().any(|l| l == "Enough!"));
        let change = trf("{name} changes form!", &[("name", &name)]);
        assert!(!b.log.contains(&change), "{:?}", b.log);
        assert!(b.changing.is_none());
        assert_eq!(b.shown_sprite[boss], sprite);
    }

    #[test]
    fn a_boss_plays_its_change_then_shows_its_new_form() {
        for (steps, effects) in [(4, true), (0, true), (4, false)] {
            let (mut app, mut b) = battle(&["mudscrap_king"], 12);
            app.ctx.settings.effects = effects;
            let boss = b.b.side(Side::Enemy)[0];
            let old = b.b.units[boss].sprite.clone();
            let (w, h) = {
                let sp = app.ctx.art.sprite(&old).unwrap();
                (sp.width, sp.height)
            };
            new_form(&mut app, "zz_king_p2", (w, h), steps);
            // The battle has moved on already; the screen catches up event by event.
            b.b.units[boss].sprite = "zz_king_p2".into();
            b.b.units[boss].name = "Skarrow Unbound".into();
            b.b.units[boss].hp = 90;
            let event = Ev::Transform {
                target: boss,
                form: 1,
                hp: 90,
                sprite: "zz_king_p2".into(),
                name: "Skarrow Unbound".into(),
                say: Some("Enough!".into()),
            };
            b.events = vec![event].into();
            b.phase = Phase::Play;
            b.wait = 0;
            b.tick(&mut app);
            let at = format!("{steps} frames, effects {effects}");
            assert_eq!(b.shown_hp[boss], 90, "{at}");
            assert!(b.log.iter().any(|l| l == "Enough!"), "{at}");
            assert!(
                b.log
                    .iter()
                    .any(|l| l == "Skarrow becomes Skarrow Unbound!"),
                "{at}: {:?}",
                b.log
            );
            assert_eq!(
                app.session.as_ref().unwrap().g.bestiary["mudscrap_king"].forms,
                1,
                "{at}: the bestiary knows its second form"
            );
            if steps == 0 || !effects {
                assert_eq!(b.shown_sprite[boss], "zz_king_p2", "{at}: at once");
                continue;
            }
            // Its old art stays while the change plays, a frame every few ticks.
            assert_eq!(b.shown_sprite[boss], old, "{at}");
            for _ in 1..steps * TRANSFORM_TICKS {
                assert!(b.changing.is_some(), "{at}");
                b.tick(&mut app);
            }
            b.tick(&mut app);
            assert!(b.changing.is_none(), "{at}");
            assert_eq!(b.shown_sprite[boss], "zz_king_p2", "{at}");
            assert!(
                b.flash.iter().any(|f| f.0 == boss),
                "{at}: a flash as it ends"
            );
        }
    }
}
