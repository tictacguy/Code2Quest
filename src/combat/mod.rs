//! Turn-based battles. Deterministic given the random state: the UI collects commands, calls
//! [`Battle::resolve_round`] and plays back the returned events. No formula lives in the UI.

pub mod adapt;
pub mod ai;

use crate::content::{
    Behavior, BuffStat, Content, Drop, Element, EnemyAction, EnemyDef, EnemyPhase, ItemKind,
    SkillDef, SkillKind, Status, Target,
};
use crate::game::Character;
use crate::lang::{tr, trf};
use crate::rng::Rng;
use std::collections::{BTreeMap, BTreeSet};

/// The least and the most gold a thief snatches at a time, never more than the party has.
pub const GOLD_SNATCH: (u32, u32) = (3, 8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Party,
    Enemy,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub side: Side,
    /// Character id or enemy id.
    pub id: String,
    pub name: String,
    pub sprite: String,
    pub recolor: Vec<(char, char)>,
    pub level: u32,
    pub max_hp: i32,
    pub hp: i32,
    pub max_mp: i32,
    pub mp: i32,
    pub attack: i32,
    pub defense: i32,
    pub magic: i32,
    pub spirit: i32,
    pub speed: i32,
    pub luck: i32,
    pub dex: i32,
    pub crit: f64,
    pub accuracy: f64,
    pub weak: Vec<Element>,
    pub resist: Vec<Element>,
    pub immune: Vec<Element>,
    pub status_immune: Vec<Status>,
    pub attack_element: Option<Element>,
    pub statuses: BTreeMap<Status, u32>,
    pub stages: BTreeMap<BuffStat, (i32, u32)>,
    pub defending: bool,
    pub covered_by: Option<usize>,
    pub behavior: Option<Behavior>,
    pub actions: Vec<EnemyAction>,
    pub skills: Vec<String>,
    pub boss: bool,
    pub adaptive: bool,
    pub xp: u32,
    pub gold: u32,
    pub drops: Vec<Drop>,
    pub steal: Option<String>,
    pub fled: bool,
    /// A boss's forms still to come, the next first.
    pub phases: Vec<EnemyPhase>,
    /// How many times it has changed form (0: its first).
    pub form: u32,
    /// Actions a round in its current form, once it has changed (see `actions_this_round`).
    pub actions_per_round: u32,
    /// Takes a command from the party at the start of every round (see
    /// [`Battle::steal_commands`]).
    pub steals_commands: bool,
    /// The party's gold it has snatched.
    pub pocket: u32,
}

impl Unit {
    pub fn alive(&self) -> bool {
        self.hp > 0 && !self.fled
    }
    pub fn has(&self, s: Status) -> bool {
        self.statuses.contains_key(&s)
    }
    pub fn stage(&self, s: BuffStat) -> i32 {
        self.stages.get(&s).map(|v| v.0).unwrap_or(0)
    }

    /// Whether it has a form still to come by its health, so a blow can bring it down to
    /// 1 HP but no further.
    pub fn changes_later(&self) -> bool {
        self.side == Side::Enemy && self.phases.iter().any(|p| !p.alone)
    }

    /// How many actions it takes this round. A boss with forms takes what its form says; one
    /// without them acts twice below 40% of its health.
    fn actions_this_round(&self) -> u32 {
        if self.form > 0 || !self.phases.is_empty() {
            self.actions_per_round
        } else if self.boss && self.hp * 10 < self.max_hp * 4 {
            2
        } else {
            1
        }
    }

    pub fn from_character(c: &Character, content: &Content, runes: &BTreeSet<String>) -> Unit {
        let d = c.derive(content);
        let mut resist = Vec::new();
        let mut status_immune = Vec::new();
        let mut attack_element = None;
        for id in c.equipment.items() {
            if let Some(item) = content.items.get(id) {
                resist.extend(item.resist.iter().copied());
                status_immune.extend(item.ward.iter().copied());
                if item.kind == ItemKind::Weapon {
                    attack_element = item.element;
                }
            }
        }
        let mut skills = c.skills.clone();
        skills.extend(c.spells(content, runes).into_iter().map(|s| s.id.clone()));
        Unit {
            side: Side::Party,
            id: c.id.clone(),
            name: c.name.clone(),
            sprite: c.sprite.clone(),
            recolor: c.recolor.clone(),
            level: c.level,
            max_hp: d.max_hp,
            hp: c.hp.min(d.max_hp),
            max_mp: d.max_mp,
            mp: c.mp.min(d.max_mp),
            attack: d.attack,
            defense: d.defense,
            magic: d.magic,
            spirit: d.spirit,
            speed: d.speed,
            luck: d.stats.luk,
            dex: d.stats.dex,
            crit: d.crit,
            accuracy: d.accuracy,
            weak: Vec::new(),
            resist,
            immune: Vec::new(),
            status_immune,
            attack_element,
            statuses: c.statuses.iter().map(|s| (*s, 99)).collect(),
            stages: BTreeMap::new(),
            defending: false,
            covered_by: None,
            behavior: None,
            actions: Vec::new(),
            skills,
            boss: false,
            adaptive: false,
            xp: 0,
            gold: 0,
            drops: Vec::new(),
            steal: None,
            fled: false,
            phases: Vec::new(),
            form: 0,
            actions_per_round: 1,
            steals_commands: false,
            pocket: 0,
        }
    }

    pub fn from_enemy(e: &EnemyDef, name: String) -> Unit {
        Unit {
            side: Side::Enemy,
            id: e.id.clone(),
            name,
            sprite: e.sprite.clone(),
            recolor: e.recolor.clone(),
            level: e.level,
            max_hp: e.hp,
            hp: e.hp,
            max_mp: e.mp,
            mp: e.mp,
            attack: e.attack,
            defense: e.defense,
            magic: e.magic,
            spirit: e.spirit,
            speed: e.speed,
            luck: e.luck,
            dex: e.speed,
            crit: 0.0,
            accuracy: 0.0,
            weak: e.weak.clone(),
            resist: e.resist.clone(),
            immune: e.immune.clone(),
            status_immune: e.status_immune.clone(),
            attack_element: e.attack_element,
            statuses: BTreeMap::new(),
            stages: BTreeMap::new(),
            defending: false,
            covered_by: None,
            behavior: Some(e.behavior),
            actions: e.actions.clone(),
            skills: Vec::new(),
            boss: e.boss,
            adaptive: e.adaptive,
            xp: e.xp,
            gold: e.gold,
            drops: e.drops.clone(),
            steal: e.steal.clone(),
            fled: false,
            phases: e.phases.clone(),
            form: 0,
            actions_per_round: 1,
            steals_commands: e.steals_commands,
            pocket: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Aim {
    One(usize),
    AllEnemies,
    AllAllies,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Attack(usize),
    Skill(String, Aim),
    Item(String, Aim),
    Defend,
    Escape,
}

/// The commands of the battle menu that can be taken away. Run never is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cmd {
    Fight,
    Skills,
    Items,
    Defend,
}

impl Cmd {
    pub const ALL: [Cmd; 4] = [Cmd::Fight, Cmd::Skills, Cmd::Items, Cmd::Defend];

    /// The kind of a chosen command; None for Run.
    pub fn of(c: &Command) -> Option<Cmd> {
        match c {
            Command::Attack(_) => Some(Cmd::Fight),
            Command::Skill(..) => Some(Cmd::Skills),
            Command::Item(..) => Some(Cmd::Items),
            Command::Defend => Some(Cmd::Defend),
            Command::Escape => None,
        }
    }

    /// Its name in the battle menu.
    pub fn name(self) -> &'static str {
        match self {
            Cmd::Fight => tr("Fight"),
            Cmd::Skills => tr("Skills"),
            Cmd::Items => tr("Items"),
            Cmd::Defend => tr("Defend"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    /// Someone's turn starts, also when they then sleep or can't move: a timeline moves on.
    Turn {
        actor: usize,
    },
    /// Someone starts an action (the UI highlights them).
    Act {
        actor: usize,
        text: String,
    },
    Damage {
        target: usize,
        amount: i32,
        crit: bool,
        weak: bool,
        resisted: bool,
    },
    Heal {
        target: usize,
        amount: i32,
        mp: bool,
    },
    Miss {
        target: usize,
    },
    Immune {
        target: usize,
    },
    StatusOn {
        target: usize,
        status: Status,
    },
    StatusOff {
        target: usize,
        status: Status,
    },
    Buff {
        target: usize,
        stat: BuffStat,
        stages: i32,
    },
    Fx {
        target: usize,
        fx: String,
    },
    Down {
        target: usize,
    },
    Revived {
        target: usize,
    },
    Note(String),
    /// A boss changes into its next form (`form` from 1) with `hp` left: play its change,
    /// then show `sprite` under `name`.
    Transform {
        target: usize,
        form: u32,
        hp: i32,
        sprite: String,
        name: String,
        say: Option<String>,
    },
    /// An enemy ran off on its own.
    RanAway {
        actor: usize,
    },
    Fled,
    EscapeFailed,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
    Fled,
}

#[derive(Clone, Debug, Default)]
pub struct Spoils {
    pub xp: u32,
    pub gold: u32,
    pub items: Vec<String>,
    pub defeated: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Battle {
    pub units: Vec<Unit>,
    pub round: u32,
    pub rng: Rng,
    pub escape_tries: u32,
    pub can_escape: bool,
    pub outcome: Option<Outcome>,
    pub adapt: adapt::Tracker,
    pub stolen: Vec<String>,
    /// The commands taken from each member of the party by a boss that steals them.
    pub taken: BTreeMap<usize, BTreeSet<Cmd>>,
    /// The party's gold still within a thief's reach: what it had when the battle began,
    /// less what was snatched. Set by whoever starts the battle.
    pub purse: u32,
    /// The dice of the coming round's turn order: one roll per unit alive when they were
    /// thrown, in index order. They are thrown when the battle starts and right after each
    /// round, the same draws at the same point of the rng sequence as throwing them when the
    /// round starts, so the order can be shown while the party chooses.
    rolls: Vec<(usize, f64)>,
}

fn letter_names(enemies: &[&EnemyDef]) -> Vec<String> {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let totals: BTreeMap<&str, usize> = enemies.iter().fold(BTreeMap::new(), |mut m, e| {
        *m.entry(e.id.as_str()).or_insert(0) += 1;
        m
    });
    enemies
        .iter()
        .map(|e| {
            let n = seen.entry(e.id.as_str()).or_insert(0);
            *n += 1;
            if totals[e.id.as_str()] > 1 {
                format!("{} {}", e.name, (b'A' + (*n as u8) - 1) as char)
            } else {
                e.name.clone()
            }
        })
        .collect()
}

impl Battle {
    pub fn new(party: Vec<Unit>, enemies: &[&EnemyDef], rng: Rng) -> Battle {
        let names = letter_names(enemies);
        let mut units = party;
        for (e, n) in enemies.iter().zip(names) {
            units.push(Unit::from_enemy(e, n));
        }
        let can_escape = !enemies.iter().any(|e| e.boss);
        let mut b = Battle {
            units,
            round: 0,
            rng,
            escape_tries: 0,
            can_escape,
            outcome: None,
            adapt: adapt::Tracker::default(),
            stolen: Vec::new(),
            taken: BTreeMap::new(),
            purse: 0,
            rolls: Vec::new(),
        };
        b.roll();
        b
    }

    pub fn side(&self, side: Side) -> Vec<usize> {
        (0..self.units.len())
            .filter(|i| self.units[*i].side == side)
            .collect()
    }
    pub fn living(&self, side: Side) -> Vec<usize> {
        self.side(side)
            .into_iter()
            .filter(|i| self.units[*i].alive())
            .collect()
    }

    fn eff(&self, i: usize, stat: BuffStat, base: i32, content: &Content) -> f64 {
        f64::from(base) * content.formulas.stage_factor(self.units[i].stage(stat))
    }

    fn element_mult(
        &self,
        target: usize,
        el: Option<Element>,
        content: &Content,
    ) -> (f64, bool, bool) {
        let Some(el) = el else {
            return (1.0, false, false);
        };
        if el == Element::None {
            return (1.0, false, false);
        }
        let t = &self.units[target];
        let f = &content.formulas;
        if t.immune.contains(&el) {
            (0.0, false, true)
        } else if t.resist.contains(&el) || self.adapt.wards(target, el) {
            (f.resist_mult, false, true)
        } else if t.weak.contains(&el) {
            (f.weak_mult, true, false)
        } else {
            (1.0, false, false)
        }
    }

    fn roll_variance(&mut self, content: &Content) -> f64 {
        let v = content.formulas.variance;
        1.0 - v + self.rng.unit() * 2.0 * v
    }

    /// Chance to hit, from DEX difference, blindness and accuracy bonuses.
    pub fn hit_chance(&self, user: usize, target: usize, accuracy: f64, content: &Content) -> f64 {
        let f = &content.formulas;
        let u = &self.units[user];
        let t = &self.units[target];
        if t.has(Status::Sleep) || t.has(Status::Stun) {
            return 1.0;
        }
        let mut p = f.base_hit + f64::from(u.dex - t.dex) * f.hit_per_dex + u.accuracy;
        p *= accuracy;
        if u.has(Status::Blind) {
            p *= 0.55;
        }
        let speed_edge = f64::from(self.units[target].stage(BuffStat::Speed)) * 0.04;
        (p - speed_edge).clamp(f.min_hit, f.max_hit)
    }

    pub fn crit_chance(&self, user: usize, bonus: f64, content: &Content) -> f64 {
        let f = &content.formulas;
        let u = &self.units[user];
        (f.base_crit + f64::from(u.luck) * f.crit_per_luck + u.crit + bonus).clamp(0.0, f.max_crit)
    }

    /// Physical damage before randomness; exposed for tests and the help screen.
    pub fn physical_base(
        &self,
        user: usize,
        target: usize,
        power: f64,
        pierce: f64,
        content: &Content,
    ) -> f64 {
        let f = &content.formulas;
        let atk = self.eff(user, BuffStat::Attack, self.units[user].attack, content);
        let def = self.eff(
            target,
            BuffStat::Defense,
            self.units[target].defense,
            content,
        ) * (1.0 - pierce);
        (atk * f.attack_mult * power - def * f.defense_mult).max(0.0)
    }

    pub fn magic_base(&self, user: usize, target: usize, power: f64, content: &Content) -> f64 {
        let f = &content.formulas;
        let mag = self.eff(user, BuffStat::Magic, self.units[user].magic, content);
        let spr = f64::from(self.units[target].spirit);
        (power + mag * f.magic_mult - spr * f.spirit_mult).max(1.0)
    }

    #[allow(clippy::too_many_arguments)]
    fn deal(
        &mut self,
        target: usize,
        amount: i32,
        crit: bool,
        weak: bool,
        resisted: bool,
        ev: &mut Vec<Ev>,
        content: &Content,
    ) {
        let mut target = target;
        if let Some(c) = self.units[target].covered_by
            && self.units[c].alive()
            && c != target
        {
            ev.push(Ev::Note(trf(
                "{name} steps in front of {target}!",
                &[
                    ("name", &self.units[c].name),
                    ("target", &self.units[target].name),
                ],
            )));
            target = c;
        }
        let mut amount = amount.max(0);
        if self.units[target].defending {
            amount = (f64::from(amount) * content.formulas.defend_mult).round() as i32;
        }
        let t = &mut self.units[target];
        let floor = i32::from(t.changes_later());
        t.hp = (t.hp - amount).max(floor);
        ev.push(Ev::Damage {
            target,
            amount,
            crit,
            weak,
            resisted,
        });
        if amount > 0 && t.has(Status::Sleep) && self.rng.chance(0.5) {
            self.units[target].statuses.remove(&Status::Sleep);
            ev.push(Ev::StatusOff {
                target,
                status: Status::Sleep,
            });
        }
        if self.units[target].hp == 0 {
            let t = &mut self.units[target];
            t.statuses.clear();
            t.stages.clear();
            ev.push(Ev::Down { target });
        }
    }

    fn try_status(
        &mut self,
        target: usize,
        status: Status,
        chance: f64,
        turns: u32,
        ev: &mut Vec<Ev>,
    ) {
        let t = &self.units[target];
        if !t.alive() || t.status_immune.contains(&status) {
            ev.push(Ev::Immune { target });
            return;
        }
        let boss_resist = if t.boss { 0.4 } else { 1.0 };
        let luck_edge = (f64::from(10 - t.luck) * 0.01).clamp(-0.15, 0.15);
        if self.rng.chance((chance + luck_edge) * boss_resist) {
            let turns = if status.persists() { 99 } else { turns };
            self.units[target].statuses.insert(status, turns);
            ev.push(Ev::StatusOn { target, status });
        } else {
            ev.push(Ev::Miss { target });
        }
    }

    fn targets(&self, user: usize, aim: &Aim, target_kind: Target) -> Vec<usize> {
        let mine = self.units[user].side;
        let other = if mine == Side::Party {
            Side::Enemy
        } else {
            Side::Party
        };
        match (aim, target_kind) {
            (_, Target::SelfOnly) => vec![user],
            (Aim::AllEnemies, _) | (_, Target::AllEnemies) => self.living(other),
            (Aim::AllAllies, _) | (_, Target::AllAllies) => self.living(mine),
            (Aim::One(i), Target::DeadAlly) => {
                if self.units[*i].side == mine && !self.units[*i].alive() && !self.units[*i].fled {
                    vec![*i]
                } else {
                    vec![]
                }
            }
            (Aim::One(i), _) => {
                let i = *i;
                if self.units[i].alive() {
                    vec![i]
                } else {
                    // Retarget to the next living unit on the same side, as players expect.
                    let side = self.units[i].side;
                    self.living(side).into_iter().take(1).collect()
                }
            }
        }
    }

    /// Whether `unit` may still use a kind of command.
    pub fn allowed(&self, unit: usize, cmd: Cmd) -> bool {
        !self.taken.get(&unit).is_some_and(|t| t.contains(&cmd))
    }

    /// Whether a command may be taken from `unit`: what is left always has Fight or Defend,
    /// so nobody is left without a useful move.
    fn may_take(&self, unit: usize, cmd: Cmd) -> bool {
        self.allowed(unit, cmd)
            && Cmd::ALL.iter().any(|&k| {
                k != cmd && matches!(k, Cmd::Fight | Cmd::Defend) && self.allowed(unit, k)
            })
    }

    /// The start of a round with a boss that steals commands still standing: the party's
    /// leader remembers what was taken from them, then the boss takes one command from
    /// someone standing, picked at random. The others get theirs back only when the battle
    /// ends. Returns the lines to show.
    pub fn steal_commands(&mut self) -> Vec<String> {
        let mut said = Vec::new();
        if self.outcome.is_some() {
            return said;
        }
        let Some(thief) = self
            .units
            .iter()
            .position(|u| u.side == Side::Enemy && u.alive() && u.steals_commands)
        else {
            return said;
        };
        let party = self.side(Side::Party);
        if let Some(&leader) = party.first()
            && let Some(back) = self.taken.remove(&leader)
            && self.units[leader].alive()
        {
            for cmd in back {
                said.push(trf(
                    "{name} remembers the {cmd} command!",
                    &[("name", &self.units[leader].name), ("cmd", cmd.name())],
                ));
            }
        }
        let open: Vec<(usize, Vec<Cmd>)> = party
            .into_iter()
            .filter(|&i| self.units[i].alive())
            .map(|i| {
                let cmds = Cmd::ALL.into_iter().filter(|&c| self.may_take(i, c));
                (i, cmds.collect::<Vec<Cmd>>())
            })
            .filter(|(_, cmds)| !cmds.is_empty())
            .collect();
        if open.is_empty() {
            return said;
        }
        let (unit, cmds) = &open[self.rng.below(open.len() as u32) as usize];
        let cmd = cmds[self.rng.below(cmds.len() as u32) as usize];
        self.taken.entry(*unit).or_default().insert(cmd);
        said.push(trf(
            "The {name} steals the {cmd} command!",
            &[("name", &self.units[thief].name), ("cmd", cmd.name())],
        ));
        said
    }

    fn roll(&mut self) {
        self.rolls.clear();
        for i in 0..self.units.len() {
            if self.units[i].alive() {
                let r = self.rng.unit();
                self.rolls.push((i, r));
            }
        }
    }

    fn speed(&self, i: usize, content: &Content) -> f64 {
        self.eff(i, BuffStat::Speed, self.units[i].speed, content)
    }

    /// Who acts in the coming round, first to last: effective Speed plus a roll of up to
    /// Speed/3 + 3, thrown already. This is the order `resolve_round` follows, so a timeline
    /// can show it while the party chooses; once the round is resolved it gives the next one.
    pub fn upcoming(&self, content: &Content) -> Vec<usize> {
        let mut order: Vec<(f64, usize)> = self
            .rolls
            .iter()
            .filter(|(i, _)| self.units[*i].alive())
            .map(|&(i, r)| {
                let spd = self.speed(i, content);
                (spd + r * (spd / 3.0 + 3.0), i)
            })
            .collect();
        order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        order.into_iter().map(|(_, i)| i).collect()
    }

    /// A guess at the round after the coming one, without dice: the living by effective
    /// Speed, ties by index. The real roll can swap units whose Speed is close, so a
    /// timeline should show it as a forecast.
    pub fn forecast(&self, content: &Content) -> Vec<usize> {
        let mut order: Vec<(f64, usize)> = (0..self.units.len())
            .filter(|i| self.units[*i].alive())
            .map(|i| (self.speed(i, content), i))
            .collect();
        order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        order.into_iter().map(|(_, i)| i).collect()
    }

    /// Resolve one round. `commands` holds the party's choices (unit index, command); enemies
    /// decide for themselves. `inventory` pays for items used.
    pub fn resolve_round(
        &mut self,
        commands: &[(usize, Command)],
        content: &Content,
        inventory: &mut BTreeMap<String, u32>,
    ) -> Vec<Ev> {
        let mut ev = Vec::new();
        if self.outcome.is_some() {
            return ev;
        }
        self.round += 1;
        for u in &mut self.units {
            u.defending = false;
            u.covered_by = None;
        }
        // Defend and Cover take effect before anyone moves.
        for (i, c) in commands {
            match c {
                Command::Defend => self.units[*i].defending = true,
                Command::Skill(id, Aim::One(t))
                    if content
                        .skills
                        .get(id)
                        .is_some_and(|s| s.kind == SkillKind::Cover) =>
                {
                    if self.units[*i].alive() && self.units[*i].mp >= content.skill(id).mp {
                        self.units[*t].covered_by = Some(*i);
                    }
                }
                _ => {}
            }
        }
        let adaptation = if self.units.iter().any(|u| u.adaptive && u.alive()) {
            adapt::plan(self, content)
        } else {
            Vec::new()
        };
        ev.extend(adaptation);

        let order = self.upcoming(content);
        // A boss that began the battle on its own is alone from the start.
        self.change_forms_if(&mut ev, |_, p, alone| p.alone && alone);
        for actor in order {
            if self.outcome.is_some() {
                break;
            }
            if !self.units[actor].alive() {
                continue;
            }
            ev.push(Ev::Turn { actor });
            if self.units[actor].has(Status::Sleep) {
                ev.push(Ev::Note(trf(
                    "{name} is fast asleep.",
                    &[("name", &self.units[actor].name)],
                )));
                continue;
            }
            if self.units[actor].has(Status::Stun) {
                ev.push(Ev::Note(trf(
                    "{name} can't move!",
                    &[("name", &self.units[actor].name)],
                )));
                self.units[actor].statuses.remove(&Status::Stun);
                ev.push(Ev::StatusOff {
                    target: actor,
                    status: Status::Stun,
                });
                continue;
            }
            let actions = if self.units[actor].side == Side::Party {
                commands
                    .iter()
                    .find(|(i, _)| *i == actor)
                    .filter(|(_, c)| Cmd::of(c).is_none_or(|k| self.allowed(actor, k)))
                    .map(|(_, c)| vec![c.clone()])
                    .unwrap_or_default()
            } else {
                let n = self.units[actor].actions_this_round();
                (0..n).map(|_| ai::choose(self, actor, content)).collect()
            };
            for cmd in actions {
                if !self.units[actor].alive() || self.outcome.is_some() {
                    break;
                }
                self.perform(actor, &cmd, content, inventory, &mut ev);
                self.change_forms(&mut ev);
                self.check_end(&mut ev);
            }
        }
        if self.outcome.is_none() {
            self.end_of_round(content, &mut ev);
            self.change_forms(&mut ev);
            self.check_end(&mut ev);
        }
        if self.outcome.is_none() {
            self.roll();
        }
        ev
    }

    /// Bosses whose health fell below their next form's mark, or who are the last of their
    /// side when a form waits for that, change into it, one form at a time: a blow past two
    /// marks brings the second at the next look, after the next action. Changing takes the
    /// form's numbers, and with new art sheds statuses and stat changes.
    fn change_forms(&mut self, ev: &mut Vec<Ev>) {
        self.change_forms_if(ev, |u, p, alone| {
            if p.alone {
                alone
            } else {
                f64::from(u.hp) < p.below * f64::from(u.max_hp) || u.hp <= 1
            }
        });
    }

    fn change_forms_if(
        &mut self,
        ev: &mut Vec<Ev>,
        due: impl Fn(&Unit, &EnemyPhase, bool) -> bool,
    ) {
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if !u.alive() || u.phases.is_empty() {
                continue;
            }
            let alone = self.living(u.side) == [i];
            let Some(next) = u.phases.iter().position(|p| due(u, p, alone)) else {
                continue;
            };
            let u = &mut self.units[i];
            let p = u.phases.remove(next);
            u.form += 1;
            let new_art = !p.sprite.is_empty() && p.sprite != u.sprite;
            if new_art {
                u.sprite = p.sprite.clone();
            }
            if let Some(n) = &p.name {
                u.name = n.clone();
            }
            if !p.actions.is_empty() {
                u.actions = p.actions.clone();
            }
            u.actions_per_round = p.actions_per_round;
            for (stat, v) in [
                (&mut u.attack, p.attack),
                (&mut u.defense, p.defense),
                (&mut u.magic, p.magic),
                (&mut u.spirit, p.spirit),
                (&mut u.speed, p.speed),
            ] {
                if let Some(v) = v {
                    *stat = v;
                }
            }
            for (list, v) in [
                (&mut u.weak, &p.weak),
                (&mut u.resist, &p.resist),
                (&mut u.immune, &p.immune),
            ] {
                if let Some(v) = v {
                    *list = v.clone();
                }
            }
            if p.attack_element.is_some() {
                u.attack_element = p.attack_element;
            }
            if new_art {
                u.statuses.clear();
                u.stages.clear();
            }
            ev.push(Ev::Transform {
                target: i,
                form: u.form,
                hp: u.hp,
                sprite: u.sprite.clone(),
                name: u.name.clone(),
                say: p.say.clone(),
            });
            let heal = ((f64::from(u.max_hp) * p.heal).round() as i32).min(u.max_hp - u.hp);
            if heal > 0 {
                u.hp += heal;
                ev.push(Ev::Heal {
                    target: i,
                    amount: heal,
                    mp: false,
                });
            }
        }
    }

    fn check_end(&mut self, ev: &mut Vec<Ev>) {
        if self.outcome.is_some() {
            return;
        }
        if self.living(Side::Enemy).is_empty() {
            self.outcome = Some(Outcome::Won);
            ev.push(Ev::Won);
        } else if self.living(Side::Party).is_empty() {
            self.outcome = Some(Outcome::Lost);
            ev.push(Ev::Lost);
        }
    }

    fn end_of_round(&mut self, content: &Content, ev: &mut Vec<Ev>) {
        let f = content.formulas.clone();
        for i in 0..self.units.len() {
            if !self.units[i].alive() {
                continue;
            }
            for (status, frac) in [
                (Status::Poison, f.poison_fraction),
                (Status::Burn, f.burn_fraction),
            ] {
                if self.units[i].has(status) && self.units[i].alive() {
                    let dmg = ((f64::from(self.units[i].max_hp) * frac).round() as i32).max(1);
                    let dmg = if self.units[i].boss { dmg.min(12) } else { dmg };
                    let who = [("name", self.units[i].name.as_str())];
                    ev.push(Ev::Note(if status == Status::Poison {
                        trf("{name} suffers from poison.", &who)
                    } else {
                        trf("{name} is burning!", &who)
                    }));
                    self.deal(i, dmg, false, false, false, ev, content);
                }
            }
            let mut expired = Vec::new();
            for (s, turns) in self.units[i].statuses.iter_mut() {
                if *turns < 99 {
                    *turns = turns.saturating_sub(1);
                    if *turns == 0 {
                        expired.push(*s);
                    }
                }
            }
            for s in expired {
                self.units[i].statuses.remove(&s);
                ev.push(Ev::StatusOff {
                    target: i,
                    status: s,
                });
            }
            let mut faded = Vec::new();
            for (stat, (_, turns)) in self.units[i].stages.iter_mut() {
                *turns = turns.saturating_sub(1);
                if *turns == 0 {
                    faded.push(*stat);
                }
            }
            for s in faded {
                self.units[i].stages.remove(&s);
                ev.push(Ev::Note(trf(
                    "{name}'s {stat} returns to normal.",
                    &[("name", &self.units[i].name), ("stat", s.label())],
                )));
            }
        }
        self.adapt.tick();
    }

    fn perform(
        &mut self,
        actor: usize,
        cmd: &Command,
        content: &Content,
        inventory: &mut BTreeMap<String, u32>,
        ev: &mut Vec<Ev>,
    ) {
        let name = self.units[actor].name.clone();
        match cmd {
            Command::Defend => {
                ev.push(Ev::Act {
                    actor,
                    text: trf("{name} braces for attacks.", &[("name", &name)]),
                });
                self.adapt.note_defend(actor, self.units[actor].side);
            }
            Command::Escape if self.units[actor].side == Side::Enemy => {
                // A monster that runs leaves the fight alone; the battle goes on, and it
                // gives no spoils.
                self.units[actor].fled = true;
                ev.push(Ev::RanAway { actor });
                let n = self.units[actor].pocket;
                if n > 0 {
                    ev.push(Ev::Note(trf(
                        "{name} got away with {n} gold.",
                        &[("name", &name), ("n", &n.to_string())],
                    )));
                }
            }
            Command::Escape => {
                ev.push(Ev::Act {
                    actor,
                    text: trf("{name} looks for a way out...", &[("name", &name)]),
                });
                if !self.can_escape {
                    ev.push(Ev::Note(tr("There's no escaping this fight!").into()));
                    return;
                }
                let f = &content.formulas;
                let avg = |s: Side, b: &Battle| {
                    let l = b.living(s);
                    l.iter().map(|i| f64::from(b.units[*i].speed)).sum::<f64>()
                        / l.len().max(1) as f64
                };
                let p = f.escape_base
                    + (avg(Side::Party, self) - avg(Side::Enemy, self)) * f.escape_per_dex
                    + f64::from(self.escape_tries) * f.escape_per_try;
                self.escape_tries += 1;
                if self.rng.chance(p.max(f.escape_min).min(f.escape_max)) {
                    self.outcome = Some(Outcome::Fled);
                    ev.push(Ev::Fled);
                } else {
                    ev.push(Ev::EscapeFailed);
                }
            }
            Command::Attack(t) => {
                let targets = self.targets(actor, &Aim::One(*t), Target::Enemy);
                let Some(&target) = targets.first() else {
                    return;
                };
                ev.push(Ev::Act {
                    actor,
                    text: trf("{name} attacks!", &[("name", &name)]),
                });
                self.adapt
                    .note_attack(actor, target, self.units[actor].side);
                let el = self.units[actor].attack_element;
                self.strike(actor, target, 1.0, 1.0, 0.0, 0.0, el, ev, content);
            }
            Command::Item(item_id, aim) => {
                self.use_item(actor, item_id, aim, content, inventory, ev)
            }
            Command::Skill(id, aim) => {
                let Some(skill) = content.skills.get(id).cloned() else {
                    return;
                };
                if self.units[actor].mp < skill.mp {
                    ev.push(Ev::Act {
                        actor,
                        text: trf(
                            "{name} tries {skill} but lacks the MP.",
                            &[("name", &name), ("skill", &skill.name)],
                        ),
                    });
                    return;
                }
                if !skill.runes.is_empty() && self.units[actor].has(Status::Silence) {
                    ev.push(Ev::Act {
                        actor,
                        text: trf("{name} can't voice the runes!", &[("name", &name)]),
                    });
                    return;
                }
                self.units[actor].mp -= skill.mp;
                self.use_skill(actor, &skill, aim, content, ev);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn strike(
        &mut self,
        actor: usize,
        target: usize,
        power: f64,
        accuracy: f64,
        crit_bonus: f64,
        pierce: f64,
        el: Option<Element>,
        ev: &mut Vec<Ev>,
        content: &Content,
    ) -> bool {
        let p = self.hit_chance(actor, target, accuracy, content);
        if !self.rng.chance(p) {
            ev.push(Ev::Miss { target });
            return false;
        }
        let crit = self
            .rng
            .chance(self.crit_chance(actor, crit_bonus, content));
        let base = self.physical_base(
            actor,
            target,
            power,
            if crit { 0.5_f64.max(pierce) } else { pierce },
            content,
        );
        let (mult, weak, resisted) = self.element_mult(target, el, content);
        let var = self.roll_variance(content);
        let mut dmg = base * var * mult;
        if crit {
            dmg *= content.formulas.crit_mult;
        }
        // Weak hits can still scratch: 0 or 1 at random, the classic way.
        let mut amount = dmg.round() as i32;
        if amount <= 0 && mult > 0.0 {
            amount = self.rng.below(2) as i32;
        }
        if let Some(e) = el {
            ev.push(Ev::Fx {
                target,
                fx: fx_for(e),
            });
        } else {
            ev.push(Ev::Fx {
                target,
                fx: "fx_slash".into(),
            });
        }
        if mult == 0.0 {
            ev.push(Ev::Immune { target });
            return true;
        }
        if self.adapt.pierce_next && self.units[actor].adaptive && self.units[target].defending {
            // The boss announced this last round: guards don't hold against it now.
            self.units[target].defending = false;
            ev.push(Ev::Note(trf(
                "{name}'s guard is broken!",
                &[("name", &self.units[target].name)],
            )));
        }
        self.deal(target, amount, crit, weak, resisted, ev, content);
        true
    }

    fn use_skill(
        &mut self,
        actor: usize,
        skill: &SkillDef,
        aim: &Aim,
        content: &Content,
        ev: &mut Vec<Ev>,
    ) {
        let name = self.units[actor].name.clone();
        let verb = skill
            .verb
            .clone()
            .unwrap_or_else(|| trf("{user} uses {skill}!", &[("skill", &skill.name)]));
        let targets = self.targets(actor, aim, skill.target);
        let first = targets
            .first()
            .map(|t| self.units[*t].name.clone())
            .unwrap_or_default();
        ev.push(Ev::Act {
            actor,
            text: verb.replace("{user}", &name).replace("{target}", &first),
        });
        if targets.is_empty() {
            ev.push(Ev::Note(tr("But there's no one to target.").into()));
            return;
        }
        let side = self.units[actor].side;
        if let Some(el) = skill.element {
            self.adapt.note_element(actor, el, side);
        }
        for &t in &targets {
            if let Some(fx) = &skill.fx {
                ev.push(Ev::Fx {
                    target: t,
                    fx: fx.clone(),
                });
            }
            match skill.kind {
                SkillKind::Physical => {
                    self.adapt.note_attack(actor, t, side);
                    let (lo, hi) = skill.hits.unwrap_or((1, 1));
                    let hits = self.rng.range(lo as i32, hi as i32).max(1);
                    for _ in 0..hits {
                        if !self.units[t].alive() {
                            break;
                        }
                        let el = skill.element.or(self.units[actor].attack_element);
                        let hit = self.strike(
                            actor,
                            t,
                            skill.power,
                            skill.accuracy,
                            skill.crit_bonus,
                            skill.pierce,
                            el,
                            ev,
                            content,
                        );
                        if hit
                            && let Some(sc) = &skill.status
                            && self.units[t].alive()
                        {
                            self.try_status(t, sc.status, sc.chance, sc.turns, ev);
                        }
                    }
                }
                SkillKind::Magical => {
                    let base = self.magic_base(actor, t, skill.power, content);
                    let (mult, weak, resisted) = self.element_mult(t, skill.element, content);
                    let var = self.roll_variance(content);
                    let spread = if targets.len() > 1 { 0.75 } else { 1.0 };
                    if mult == 0.0 {
                        ev.push(Ev::Immune { target: t });
                    } else {
                        let amount = (base * var * mult * spread).round().max(1.0) as i32;
                        self.deal(t, amount, false, weak, resisted, ev, content);
                    }
                    if let Some(sc) = &skill.status
                        && self.units[t].alive()
                    {
                        self.try_status(t, sc.status, sc.chance, sc.turns, ev);
                    }
                }
                SkillKind::Heal => {
                    if !self.units[t].alive() {
                        continue;
                    }
                    let var = self.roll_variance(content);
                    let spread = if targets.len() > 1 { 0.7 } else { 1.0 };
                    let amount = (content.formulas.heal(skill.power, self.units[actor].spirit)
                        * var
                        * spread)
                        .round() as i32;
                    let u = &mut self.units[t];
                    let healed = amount.min(u.max_hp - u.hp);
                    u.hp += healed;
                    ev.push(Ev::Heal {
                        target: t,
                        amount: healed,
                        mp: false,
                    });
                    self.adapt.note_heal(actor, side);
                    for s in &skill.cures {
                        if self.units[t].statuses.remove(s).is_some() {
                            ev.push(Ev::StatusOff {
                                target: t,
                                status: *s,
                            });
                        }
                    }
                }
                SkillKind::Revive => {
                    let u = &mut self.units[t];
                    if u.hp == 0 && !u.fled {
                        u.hp = ((f64::from(u.max_hp) * skill.power).round() as i32).max(1);
                        ev.push(Ev::Revived { target: t });
                        self.adapt.note_heal(actor, side);
                    }
                }
                SkillKind::Buff => {
                    if let Some(b) = &skill.buff {
                        let u = &mut self.units[t];
                        let entry = u.stages.entry(b.stat).or_insert((0, 0));
                        let before = entry.0;
                        entry.0 = (entry.0 + b.stages).clamp(-2, 2);
                        entry.1 = b.turns;
                        let moved = entry.0 - before;
                        if moved == 0 {
                            ev.push(Ev::Note(trf(
                                "{name}'s {stat} won't go any further.",
                                &[("name", &u.name), ("stat", b.stat.label())],
                            )));
                        } else {
                            ev.push(Ev::Buff {
                                target: t,
                                stat: b.stat,
                                stages: moved,
                            });
                        }
                    }
                    if let Some(sc) = &skill.status {
                        self.try_status(t, sc.status, sc.chance, sc.turns, ev);
                    }
                }
                SkillKind::Inflict => {
                    if let Some(sc) = &skill.status {
                        let p = self.hit_chance(actor, t, skill.accuracy, content);
                        if self.rng.chance(p) {
                            self.try_status(t, sc.status, sc.chance, sc.turns, ev);
                        } else {
                            ev.push(Ev::Miss { target: t });
                        }
                    }
                }
                SkillKind::Cure => {
                    for s in &skill.cures {
                        if self.units[t].statuses.remove(s).is_some() {
                            ev.push(Ev::StatusOff {
                                target: t,
                                status: *s,
                            });
                        }
                    }
                }
                SkillKind::Steal => {
                    let thief_luck = f64::from(self.units[actor].luck + self.units[actor].dex);
                    let chance = (0.35 + thief_luck * 0.01).min(0.85);
                    match self.units[t].steal.clone() {
                        Some(item) if self.rng.chance(chance) => {
                            self.units[t].steal = None;
                            self.stolen.push(item.clone());
                            ev.push(Ev::Note(trf(
                                "{name} pinched a {item}!",
                                &[("name", &name), ("item", &content.item(&item).name)],
                            )));
                        }
                        Some(_) => ev.push(Ev::Note(trf(
                            "{name} couldn't get a grip on anything.",
                            &[("name", &name)],
                        ))),
                        None => ev.push(Ev::Note(trf(
                            "{name} has nothing worth taking.",
                            &[("name", &self.units[t].name)],
                        ))),
                    }
                }
                SkillKind::CoinToss => {
                    // The merchant flings weighted trade tokens: damage ignores defence and
                    // scales with luck instead of strength.
                    let var = self.roll_variance(content);
                    let luck = f64::from(self.units[actor].luck);
                    let amount = ((skill.power + luck * 1.5) * var).round() as i32;
                    self.deal(t, amount, false, false, false, ev, content);
                }
                SkillKind::Cover => {
                    ev.push(Ev::Note(trf(
                        "{name} guards {target}.",
                        &[("name", &name), ("target", &self.units[t].name)],
                    )));
                }
                SkillKind::StealGold => {
                    let n = (GOLD_SNATCH.0 + self.rng.below(GOLD_SNATCH.1 - GOLD_SNATCH.0 + 1))
                        .min(self.purse);
                    if n == 0 || self.units[actor].side != Side::Enemy {
                        ev.push(Ev::Note(trf(
                            "{name} finds no gold to take.",
                            &[("name", &name)],
                        )));
                    } else {
                        self.purse -= n;
                        self.units[actor].pocket += n;
                        ev.push(Ev::Note(trf(
                            "{name} snatches {n} gold!",
                            &[("name", &name), ("n", &n.to_string())],
                        )));
                    }
                }
            }
        }
    }

    fn use_item(
        &mut self,
        actor: usize,
        item_id: &str,
        aim: &Aim,
        content: &Content,
        inventory: &mut BTreeMap<String, u32>,
        ev: &mut Vec<Ev>,
    ) {
        let name = self.units[actor].name.clone();
        let have = inventory.get(item_id).copied().unwrap_or(0);
        let Some(item) = content.items.get(item_id) else {
            return;
        };
        if have == 0 {
            ev.push(Ev::Act {
                actor,
                text: trf(
                    "{name} reaches for a {item}, but there are none left.",
                    &[("name", &name), ("item", &item.name)],
                ),
            });
            return;
        }
        let Some(u) = item.use_effect.clone() else {
            return;
        };
        if have == 1 {
            inventory.remove(item_id);
        } else {
            inventory.insert(item_id.to_string(), have - 1);
        }
        ev.push(Ev::Act {
            actor,
            text: trf(
                "{name} uses a {item}.",
                &[("name", &name), ("item", &item.name)],
            ),
        });
        let side = self.units[actor].side;
        if u.escape {
            if self.can_escape {
                self.outcome = Some(Outcome::Fled);
                ev.push(Ev::Fled);
            } else {
                ev.push(Ev::Note(
                    tr("The smoke clears. There's no escaping this fight!").into(),
                ));
            }
            return;
        }
        let kind = if u.damage > 0 {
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
        };
        let targets = self.targets(actor, aim, kind);
        for t in targets {
            if u.damage > 0 {
                let (mult, weak, resisted) = self.element_mult(t, u.element, content);
                let var = self.roll_variance(content);
                if let Some(e) = u.element {
                    ev.push(Ev::Fx {
                        target: t,
                        fx: fx_for(e),
                    });
                }
                self.deal(
                    t,
                    (f64::from(u.damage) * var * mult).round() as i32,
                    false,
                    weak,
                    resisted,
                    ev,
                    content,
                );
                continue;
            }
            if u.revive > 0.0 {
                let x = &mut self.units[t];
                if x.hp == 0 {
                    x.hp = ((f64::from(x.max_hp) * u.revive).round() as i32).max(1);
                    ev.push(Ev::Revived { target: t });
                }
                continue;
            }
            if !self.units[t].alive() {
                continue;
            }
            if u.heal_hp > 0 {
                let x = &mut self.units[t];
                let h = u.heal_hp.min(x.max_hp - x.hp);
                x.hp += h;
                ev.push(Ev::Fx {
                    target: t,
                    fx: "fx_heal".into(),
                });
                ev.push(Ev::Heal {
                    target: t,
                    amount: h,
                    mp: false,
                });
                self.adapt.note_heal(actor, side);
            }
            if u.heal_mp > 0 {
                let x = &mut self.units[t];
                let h = u.heal_mp.min(x.max_mp - x.mp);
                x.mp += h;
                ev.push(Ev::Heal {
                    target: t,
                    amount: h,
                    mp: true,
                });
            }
            for s in &u.cures {
                if self.units[t].statuses.remove(s).is_some() {
                    ev.push(Ev::StatusOff {
                        target: t,
                        status: *s,
                    });
                }
            }
        }
    }

    /// Gold snatched by thieves who got away or are still standing: lost for good. What
    /// beaten thieves took comes back.
    pub fn gold_carried_off(&self) -> u32 {
        self.side(Side::Enemy)
            .into_iter()
            .map(|i| &self.units[i])
            .filter(|u| u.fled || u.alive())
            .map(|u| u.pocket)
            .sum()
    }

    /// Gold beaten thieves had snatched, back with the party.
    pub fn gold_recovered(&self) -> u32 {
        self.side(Side::Enemy)
            .into_iter()
            .map(|i| &self.units[i])
            .filter(|u| !u.fled && !u.alive())
            .map(|u| u.pocket)
            .sum()
    }

    /// XP, gold and drops for a won battle.
    pub fn spoils(&mut self) -> Spoils {
        let mut s = Spoils::default();
        for i in self.side(Side::Enemy) {
            let u = &self.units[i];
            if u.fled {
                continue;
            }
            s.xp += u.xp;
            s.gold += u.gold;
            s.defeated.push(u.id.clone());
            let drops = u.drops.clone();
            for d in drops {
                if self.rng.chance(d.chance) {
                    s.items.push(d.item.clone());
                }
            }
        }
        s.items.append(&mut self.stolen);
        s
    }

    /// Write HP, MP and lasting statuses back to the party after the battle.
    pub fn write_back(&self, party: &mut [Character]) {
        for u in self.units.iter().filter(|u| u.side == Side::Party) {
            if let Some(c) = party.iter_mut().find(|c| c.id == u.id) {
                c.hp = u.hp.max(0);
                c.mp = u.mp.max(0);
                c.statuses = u
                    .statuses
                    .keys()
                    .copied()
                    .filter(|s| s.persists())
                    .collect();
                if c.hp == 0 {
                    c.statuses.clear();
                }
            }
        }
    }
}

pub fn fx_for(e: Element) -> String {
    match e {
        Element::Fire => "fx_fire",
        Element::Water => "fx_water",
        Element::Wind => "fx_wind",
        Element::Earth => "fx_earth",
        Element::Light => "fx_light",
        Element::Dark => "fx_dark",
        Element::None => "fx_slash",
    }
    .into()
}

#[cfg(test)]
pub(crate) mod tests;
