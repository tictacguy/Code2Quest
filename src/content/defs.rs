//! Content definitions, read from the TOML files under `data/`. These are authoritative
//! design data: identity, numbers, text. Runtime state lives in `game`.

use crate::lang::tr;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stats {
    #[serde(default)]
    pub str: i32,
    #[serde(default)]
    pub dex: i32,
    #[serde(default)]
    pub con: i32,
    #[serde(default)]
    pub int: i32,
    #[serde(default)]
    pub wis: i32,
    #[serde(default)]
    pub luk: i32,
}

impl std::ops::Add for Stats {
    type Output = Stats;
    fn add(self, o: Stats) -> Stats {
        Stats {
            str: self.str + o.str,
            dex: self.dex + o.dex,
            con: self.con + o.con,
            int: self.int + o.int,
            wis: self.wis + o.wis,
            luk: self.luk + o.luk,
        }
    }
}

impl Stats {
    pub fn get(&self, attr: Attr) -> i32 {
        match attr {
            Attr::Str => self.str,
            Attr::Dex => self.dex,
            Attr::Con => self.con,
            Attr::Int => self.int,
            Attr::Wis => self.wis,
            Attr::Luk => self.luk,
        }
    }

    pub fn get_mut(&mut self, attr: Attr) -> &mut i32 {
        match attr {
            Attr::Str => &mut self.str,
            Attr::Dex => &mut self.dex,
            Attr::Con => &mut self.con,
            Attr::Int => &mut self.int,
            Attr::Wis => &mut self.wis,
            Attr::Luk => &mut self.luk,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Attr {
    Str,
    Dex,
    Con,
    Int,
    Wis,
    Luk,
}

impl Attr {
    pub const ALL: [Attr; 6] = [
        Attr::Str,
        Attr::Dex,
        Attr::Con,
        Attr::Int,
        Attr::Wis,
        Attr::Luk,
    ];
    pub fn short(self) -> &'static str {
        match self {
            Attr::Str => tr("STR"),
            Attr::Dex => tr("DEX"),
            Attr::Con => tr("CON"),
            Attr::Int => tr("INT"),
            Attr::Wis => tr("WIS"),
            Attr::Luk => tr("LUK"),
        }
    }
    pub fn long(self) -> &'static str {
        match self {
            Attr::Str => tr("Strength"),
            Attr::Dex => tr("Dexterity"),
            Attr::Con => tr("Constitution"),
            Attr::Int => tr("Intelligence"),
            Attr::Wis => tr("Wisdom"),
            Attr::Luk => tr("Luck"),
        }
    }
    /// What the attribute does, in the words of the formulas behind it.
    pub fn about(self) -> &'static str {
        match self {
            Attr::Str => tr("Strength: how hard your weapon blows land."),
            Attr::Dex => tr(
                "Dexterity: who acts first, who hits and who dodges. It also helps when running away.",
            ),
            Attr::Con => tr("Constitution: more HP, and less harm from blows."),
            Attr::Int => tr("Intelligence: the force of your spells, and more MP."),
            Attr::Wis => tr("Wisdom: stronger healing, less harm from enemy spells, and more MP."),
            Attr::Luk => tr(
                "Luck: more critical hits, and a better chance to shake off poison, sleep and the like.",
            ),
        }
    }
}

/// Fractional growth per level, e.g. 1.5 = one point every level and another every other level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    #[serde(default)]
    pub str: f32,
    #[serde(default)]
    pub dex: f32,
    #[serde(default)]
    pub con: f32,
    #[serde(default)]
    pub int: f32,
    #[serde(default)]
    pub wis: f32,
    #[serde(default)]
    pub luk: f32,
}

impl Growth {
    pub fn get(&self, attr: Attr) -> f32 {
        match attr {
            Attr::Str => self.str,
            Attr::Dex => self.dex,
            Attr::Con => self.con,
            Attr::Int => self.int,
            Attr::Wis => self.wis,
            Attr::Luk => self.luk,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    pub base: f32,
    pub per_level: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LearnAt {
    pub level: u32,
    pub skill: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassDef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub description: String,
    pub base: Stats,
    pub growth: Growth,
    pub hp: Pool,
    pub mp: Pool,
    /// Weapon kinds this class can wield.
    pub weapons: Vec<String>,
    /// Armour weights this class can wear: cloth, light, heavy, shield.
    pub armor: Vec<String>,
    /// Runes this class can channel into spells.
    #[serde(default)]
    pub runes: Vec<String>,
    #[serde(default)]
    pub skills: Vec<LearnAt>,
    /// Starting equipment item ids.
    #[serde(default)]
    pub starting_gear: Vec<String>,
    /// The hero's sprite in this class; `hero` when not set.
    #[serde(default)]
    pub sprite: Option<String>,
    /// The hero's hair in this class until the player picks their own: the id of a `hair`
    /// entry in appearance.toml. The first hair option when not set.
    #[serde(default)]
    pub hair: Option<String>,
}

/// The hero's sprite for a class without one of its own.
pub const HERO_SPRITE: &str = "hero";

/// The frames every person sprite needs: standing and stepping, facing each way.
pub const PERSON_FRAMES: [&str; 8] = [
    "down_0", "down_1", "up_0", "up_1", "left_0", "left_1", "right_0", "right_1",
];

impl ClassDef {
    /// The sprite a hero of this class wears.
    pub fn hero_sprite(&self) -> &str {
        self.sprite.as_deref().unwrap_or(HERO_SPRITE)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Element {
    None,
    Fire,
    Water,
    Wind,
    Earth,
    Light,
    Dark,
}

impl Element {
    pub fn label(self) -> &'static str {
        match self {
            Element::None => tr("none"),
            Element::Fire => tr("fire"),
            Element::Water => tr("water"),
            Element::Wind => tr("wind"),
            Element::Earth => tr("earth"),
            Element::Light => tr("light"),
            Element::Dark => tr("dark"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Poison,
    Burn,
    Sleep,
    Silence,
    Stun,
    Blind,
}

impl Status {
    pub const ALL: [Status; 6] = [
        Status::Poison,
        Status::Burn,
        Status::Sleep,
        Status::Silence,
        Status::Stun,
        Status::Blind,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Status::Poison => tr("Poisoned"),
            Status::Burn => tr("Burning"),
            Status::Sleep => tr("Asleep"),
            Status::Silence => tr("Silenced"),
            Status::Stun => tr("Stunned"),
            Status::Blind => tr("Blinded"),
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Status::Poison => tr("PSN"),
            Status::Burn => tr("BRN"),
            Status::Sleep => tr("SLP"),
            Status::Silence => tr("SIL"),
            Status::Stun => tr("STN"),
            Status::Blind => tr("BLD"),
        }
    }
    /// Poison stays after battle until cured; the others wear off.
    pub fn persists(self) -> bool {
        matches!(self, Status::Poison)
    }
}

/// Battle stats that buffs and debuffs move in stages (-2..=2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BuffStat {
    Attack,
    Defense,
    Magic,
    Speed,
}

impl BuffStat {
    pub fn label(self) -> &'static str {
        match self {
            BuffStat::Attack => tr("attack"),
            BuffStat::Defense => tr("defence"),
            BuffStat::Magic => tr("magic"),
            BuffStat::Speed => tr("speed"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Enemy,
    AllEnemies,
    Ally,
    AllAllies,
    SelfOnly,
    DeadAlly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillKind {
    /// Weapon-based damage, scaled by `power`.
    Physical,
    /// Spell damage from INT.
    Magical,
    /// Restore HP from WIS.
    Heal,
    /// Bring a fallen ally back with a share of HP.
    Revive,
    /// Change stat stages.
    Buff,
    /// Inflict a status, no damage.
    Inflict,
    /// Remove statuses.
    Cure,
    /// Take an item from an enemy.
    Steal,
    /// Throw gold for damage.
    CoinToss,
    /// Protect an ally: take hits aimed at them this round.
    Cover,
    /// An enemy's: snatch some of the party's gold. It is lost if the thief gets away, and
    /// comes back if it is beaten.
    StealGold,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusChance {
    pub status: Status,
    pub chance: f64,
    #[serde(default = "default_turns")]
    pub turns: u32,
}

fn default_turns() -> u32 {
    3
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuffSpec {
    pub stat: BuffStat,
    /// Stage change, negative for debuffs.
    pub stages: i32,
    #[serde(default = "default_turns")]
    pub turns: u32,
}

/// A skill or a spell. Spells list the runes they are woven from.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillDef {
    pub id: String,
    pub name: String,
    pub kind: SkillKind,
    pub target: Target,
    #[serde(default)]
    pub element: Option<Element>,
    #[serde(default)]
    pub power: f64,
    #[serde(default)]
    pub mp: i32,
    /// Hit chance multiplier (1.0 = normal).
    #[serde(default = "one")]
    pub accuracy: f64,
    #[serde(default)]
    pub hits: Option<(u32, u32)>,
    #[serde(default)]
    pub crit_bonus: f64,
    /// Fraction of defence ignored.
    #[serde(default)]
    pub pierce: f64,
    #[serde(default)]
    pub status: Option<StatusChance>,
    #[serde(default)]
    pub buff: Option<BuffSpec>,
    #[serde(default)]
    pub cures: Vec<Status>,
    /// Rune sequence for spells.
    #[serde(default)]
    pub runes: Vec<String>,
    /// Minimum level to cast a spell (skills are learned per class instead).
    #[serde(default)]
    pub level: u32,
    pub description: String,
    /// Line shown in the battle log; {user} and {target} are filled in.
    #[serde(default)]
    pub verb: Option<String>,
    #[serde(default)]
    pub fx: Option<String>,
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuneDef {
    pub id: String,
    pub name: String,
    pub meaning: String,
    pub element: Element,
    pub lore: String,
}

/// A rune pairing that doesn't make a stable spell: what happens when someone tries it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnstableCombo {
    pub runes: Vec<String>,
    pub outcome: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Weapon,
    Body,
    Head,
    Shield,
    Accessory,
}

impl Slot {
    pub const ALL: [Slot; 5] = [
        Slot::Weapon,
        Slot::Body,
        Slot::Head,
        Slot::Shield,
        Slot::Accessory,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Slot::Weapon => tr("Weapon"),
            Slot::Body => tr("Body"),
            Slot::Head => tr("Head"),
            Slot::Shield => tr("Shield"),
            Slot::Accessory => tr("Charm"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Weapon,
    Armor,
    Consumable,
    Key,
    Collectible,
}

/// How an animal walks about (see `field::Animal`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    pub gait: Gait,
    /// How far from its cell it goes, across and up and down: 1 to 8.
    pub range: i32,
    /// The ground it keeps to, by tile id or terrain; any ground it can walk on if empty.
    #[serde(default)]
    pub on: Vec<String>,
    /// It takes off when the party comes close (`fly_0`, `fly_1`), and lands in its range.
    #[serde(default)]
    pub flies: bool,
}

/// The ways animals go about. Each is fixed in the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gait {
    /// A step, a peck or two, another step.
    Peck,
    /// Slow, and sits a long while.
    Prowl,
    /// Quick, and comes to meet the party.
    Trot,
    /// A step now and then, grazing.
    Graze,
    /// An easy walk.
    Stroll,
    /// Sideways only, and awake at night.
    Scuttle,
    /// Little hops.
    Hop,
}

/// Words that take the place of others while their conditions hold.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextWhen {
    pub when: Vec<String>,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemUse {
    #[serde(default)]
    pub heal_hp: i32,
    #[serde(default)]
    pub heal_mp: i32,
    #[serde(default)]
    pub cures: Vec<Status>,
    #[serde(default)]
    pub revive: f64,
    /// Damage to one enemy (battle only).
    #[serde(default)]
    pub damage: i32,
    #[serde(default)]
    pub element: Option<Element>,
    #[serde(default)]
    pub all: bool,
    /// Escape from battle for sure.
    #[serde(default)]
    pub escape: bool,
    /// Return to the last inn visited (field only).
    #[serde(default)]
    pub warp_home: bool,
    #[serde(default)]
    pub battle_only: bool,
    #[serde(default)]
    pub field_only: bool,
    /// Steps with no random battles (field only). Using another while one works keeps the
    /// longer of the two.
    #[serde(default)]
    pub repel_steps: Option<u32>,
    /// For key items: using it while exploring plays this scene. The item stays in the bag.
    #[serde(default)]
    pub scene: Option<String>,
}

impl ItemUse {
    /// Steps it keeps random battles away for; 0 if it does not.
    pub fn repel(&self) -> u32 {
        self.repel_steps.unwrap_or(0)
    }

    /// Used on the whole party while exploring, with no one to pick.
    pub fn no_target(&self) -> bool {
        self.warp_home || self.repel() > 0 || self.scene.is_some()
    }

    /// Only while exploring, never in battle.
    pub fn only_exploring(&self) -> bool {
        self.field_only || self.no_target()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub kind: ItemKind,
    pub description: String,
    /// Shown in place of `description`: the first whose conditions hold.
    #[serde(default)]
    pub description_when: Vec<TextWhen>,
    #[serde(default)]
    pub price: u32,
    #[serde(default)]
    pub slot: Option<Slot>,
    /// Weapon kind (sword, dagger…) or armour weight (cloth, light, heavy, shield).
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub attack: i32,
    #[serde(default)]
    pub defense: i32,
    #[serde(default)]
    pub magic: i32,
    #[serde(default)]
    pub bonus: Stats,
    #[serde(default)]
    pub crit: f64,
    #[serde(default)]
    pub accuracy: f64,
    #[serde(default)]
    pub element: Option<Element>,
    #[serde(default)]
    pub resist: Vec<Element>,
    #[serde(default)]
    pub ward: Vec<Status>,
    /// Attribute minimums to equip it.
    #[serde(default)]
    pub requires: Stats,
    #[serde(default)]
    pub regen: i32,
    /// A key item that makes the game run this many times faster while the hasten key is
    /// held (an hourglass). 0: none.
    #[serde(default)]
    pub hasten: u32,
    #[serde(default, rename = "use")]
    pub use_effect: Option<ItemUse>,
    /// A little creature that trails the party on the map at dusk and at night while an
    /// active member wears this: the name of its sprite (a firefly). Only for the eye.
    #[serde(default)]
    pub follower: Option<String>,
}

impl ItemDef {
    /// What using it from the bag does: for consumables, and key items that play a scene.
    pub fn bag_use(&self) -> Option<&ItemUse> {
        self.use_effect
            .as_ref()
            .filter(|u| self.kind == ItemKind::Consumable || u.scene.is_some())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Behavior {
    Aggressive,
    Defensive,
    Support,
    Healer,
    Caster,
    Ambusher,
    Opportunistic,
    Tactical,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemyAction {
    /// A skill id, or "attack" / "defend" / "flee".
    pub skill: String,
    #[serde(default = "one")]
    pub weight: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drop {
    pub item: String,
    pub chance: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemyDef {
    pub id: String,
    pub name: String,
    pub sprite: String,
    #[serde(default)]
    pub recolor: Vec<(char, char)>,
    pub level: u32,
    pub hp: i32,
    #[serde(default)]
    pub mp: i32,
    pub attack: i32,
    pub defense: i32,
    pub magic: i32,
    pub spirit: i32,
    pub speed: i32,
    #[serde(default = "five")]
    pub luck: i32,
    pub xp: u32,
    pub gold: u32,
    #[serde(default)]
    pub weak: Vec<Element>,
    #[serde(default)]
    pub resist: Vec<Element>,
    #[serde(default)]
    pub immune: Vec<Element>,
    #[serde(default)]
    pub status_immune: Vec<Status>,
    #[serde(default)]
    pub attack_element: Option<Element>,
    pub behavior: Behavior,
    #[serde(default)]
    pub actions: Vec<EnemyAction>,
    #[serde(default)]
    pub drops: Vec<Drop>,
    #[serde(default)]
    pub steal: Option<String>,
    #[serde(default)]
    pub boss: bool,
    /// Adaptive tactics profile for bosses (see combat::adapt).
    #[serde(default)]
    pub adaptive: bool,
    pub species: String,
    pub habitat: String,
    pub description: String,
    #[serde(default)]
    pub diet: String,
    /// When it is out: by day, by night, or always (absent).
    #[serde(default)]
    pub time: Option<TimeWindow>,
    /// The older way to write `time = "night"`.
    #[serde(default)]
    pub night_only: bool,
    /// A rare form of this enemy: it comes in place of it now and then in random battles.
    #[serde(default)]
    pub rare_of: Option<String>,
    /// How often the rare form takes its base's place, from 0 to 0.25.
    #[serde(default)]
    pub rare_chance: f64,
    /// A boss's later forms, in order: each begins when its health falls below `below`.
    #[serde(default, rename = "phase")]
    pub phases: Vec<EnemyPhase>,
    /// It takes a command from the party at the start of every round.
    #[serde(default)]
    pub steals_commands: bool,
}

impl EnemyDef {
    /// When it is out, from `time` or the older `night_only`.
    pub fn window(&self) -> Option<TimeWindow> {
        self.time.or(self.night_only.then_some(TimeWindow::Night))
    }

    /// Whether it can be met now.
    pub fn out(&self, night: bool) -> bool {
        match self.window() {
            None => true,
            Some(TimeWindow::Night) => night,
            Some(TimeWindow::Day) => !night,
        }
    }
}

/// When an enemy is out. Day is every hour but the night's: dawn, day and dusk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeWindow {
    Day,
    Night,
}

/// A boss's later form. What it leaves out stays as it was. It begins on `below` or on
/// `alone`, one of the two, and only once.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemyPhase {
    /// It begins when health falls below this share of the most, from 0 to 1 (0: not by its
    /// health). Until then a blow brings the boss down to 1 HP and no further.
    #[serde(default)]
    pub below: f64,
    /// It begins when nobody else on its side is left standing. Until then the boss can fall
    /// like anyone, and then the form never comes.
    #[serde(default)]
    pub alone: bool,
    /// Its new art, with the frames of the change (empty: the one before). Without new art
    /// only the numbers and the line said change: statuses and stat changes stay.
    #[serde(default)]
    pub sprite: String,
    #[serde(default)]
    pub name: Option<String>,
    /// A line said as it changes.
    #[serde(default)]
    pub say: Option<String>,
    /// Its actions in this form (empty: the ones before).
    #[serde(default)]
    pub actions: Vec<EnemyAction>,
    #[serde(default = "one_action")]
    pub actions_per_round: u32,
    /// The share of its most health it gets back as it changes.
    #[serde(default)]
    pub heal: f64,
    #[serde(default)]
    pub attack: Option<i32>,
    #[serde(default)]
    pub defense: Option<i32>,
    #[serde(default)]
    pub magic: Option<i32>,
    #[serde(default)]
    pub spirit: Option<i32>,
    #[serde(default)]
    pub speed: Option<i32>,
    #[serde(default)]
    pub weak: Option<Vec<Element>>,
    #[serde(default)]
    pub resist: Option<Vec<Element>>,
    #[serde(default)]
    pub immune: Option<Vec<Element>>,
    #[serde(default)]
    pub attack_element: Option<Element>,
}

fn one_action() -> u32 {
    1
}

fn five() -> i32 {
    5
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncounterGroup {
    pub enemies: Vec<String>,
    #[serde(default = "one")]
    pub weight: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncounterTable {
    pub id: String,
    /// Average steps between battles.
    pub steps: u32,
    pub groups: Vec<EncounterGroup>,
    #[serde(default)]
    pub backdrop: Option<String>,
}

impl EncounterTable {
    /// The party level its battles are meant for: the strongest enemy of each daytime group,
    /// averaged over how often the groups come, rounded. Groups that only come at night are
    /// left out, as they are a risk taken on purpose.
    pub fn level(&self, enemies: &BTreeMap<String, EnemyDef>) -> u32 {
        let (mut sum, mut weight) = (0.0, 0.0);
        for g in &self.groups {
            let defs: Vec<&EnemyDef> = g.enemies.iter().filter_map(|e| enemies.get(e)).collect();
            if defs.is_empty() || defs.iter().any(|e| !e.out(false)) {
                continue;
            }
            let top = defs.iter().map(|e| e.level).max().unwrap_or(1);
            sum += f64::from(top) * g.weight;
            weight += g.weight;
        }
        if weight <= 0.0 {
            return 1;
        }
        ((sum / weight).round() as u32).max(1)
    }
}

/// The trees of a wood (`TileDef::forest`), all numbers in pixels. Each tree stands on the
/// middle of its cell's bottom edge, moved by `shift` on every other row and by its stray.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forest {
    /// The tree sprites; each cell gets one of them by its place.
    pub trees: Vec<String>,
    /// How far right the trees of the odd rows stand, so the rows do not line up.
    #[serde(default)]
    pub shift: i32,
    /// How far a tree may stray from its place, across and down: from -x to x, -y to y.
    #[serde(default)]
    pub jitter: (i32, i32),
    /// On the wood's north edge (the cell above is not wood), the range of the downward
    /// stray instead of `jitter`'s, lowest first, so the edge does not read as a row.
    #[serde(default)]
    pub north_edge: Option<(i32, i32)>,
    /// Low bushes instead of a tree where a tree would hide something (see `Low`).
    #[serde(default)]
    pub low: Option<Low>,
}

/// Where a wood grows low bushes instead of trees, and which (`Forest::low`): on a cell with,
/// within `reach`, something a tree there would hide: a lamp, a person's place, a sign, a
/// chest, a way (`ways`) or an object in the way (any blocking object but those in `hide`).
/// Two neighbouring cells, across or down, never get the same bush in front. The ground under
/// the bushes is the ground around the wood.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Low {
    /// The bushes, one in front on each cell, placed like the trees but never reaching out of
    /// the cell's top.
    pub bushes: Vec<String>,
    /// How far a tree reaches over its neighbours, in cells: across either way, and up (its
    /// own row counts).
    pub reach: (i32, i32),
    /// Ground tiles that are ways.
    #[serde(default)]
    pub ways: Vec<String>,
    /// Blocking objects a tree may hide: other trees, mountains.
    #[serde(default)]
    pub hide: Vec<String>,
    /// How much lower, in pixels, bushes on odd columns stand, so a long row of them
    /// zigzags instead of lining up.
    #[serde(default)]
    pub stagger: i32,
    /// A second bush behind the one in front, a different one.
    #[serde(default)]
    pub behind: Option<Behind>,
}

/// The bush behind the one in front on a cell of low bushes (`Low::behind`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Behind {
    /// Where it stands from the one in front, in pixels: left and up are negative.
    pub offset: (i32, i32),
    /// Bushes never used behind.
    #[serde(default)]
    pub skip: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileDef {
    pub id: String,
    pub sprite: String,
    #[serde(default)]
    pub walk: bool,
    /// The one side it is stepped on and off by, such as the first step of a stair along a
    /// wall: every other side is a wall. None: any side.
    #[serde(default)]
    pub enter_from: Option<Side>,
    /// Encounter rate multiplier on this tile (tall grass > path).
    #[serde(default = "one")]
    pub encounter: f64,
    pub glyph: char,
    pub color: String,
    #[serde(default)]
    pub water: bool,
    /// Blocks sight for the ASCII renderer and lighting; purely cosmetic.
    #[serde(default)]
    pub tall: bool,
    #[serde(default)]
    pub counter: bool,

    // How the tile is drawn (see "Maps in layers" in docs/ART_GUIDE.md).
    #[serde(default)]
    pub layer: Layer,
    /// Ground: the blend group (default: the tile's own id). Tiles of one terrain never show
    /// a border between them.
    #[serde(default)]
    pub terrain: Option<String>,
    /// Ground: higher terrains spread over lower ones where they meet.
    #[serde(default)]
    pub priority: i32,
    /// Ground: meets other blending ground with an organic border (off: a straight edge).
    #[serde(default)]
    pub blend: bool,
    /// Ground: palette key of the thin rim where this terrain lies over a lower one.
    #[serde(default)]
    pub edge: Option<char>,
    /// Ground: a bank built along that rim instead of a line of `edge` (stones round a pond).
    #[serde(default)]
    pub bank: Option<Bank>,
    /// Ground: small details scattered on it, with the chance per tile.
    #[serde(default)]
    pub decals: Vec<(String, f32)>,
    /// Objects and structures: the ground drawn underneath (default: from the neighbours).
    #[serde(default)]
    pub ground: Option<String>,
    /// On the east or west side of raised ground (a scarp's side pieces): the lower ground of
    /// the neighbour on that side comes a few pixels into the cell (`mapdraw::INSET`), in
    /// shade on the east, so the edge stands inside the cell, not on its border.
    #[serde(default)]
    pub inset: Inset,
    /// Objects: other sprites to pick from, so a forest is not one tree repeated.
    #[serde(default)]
    pub alt: Vec<String>,
    /// Objects: nudge each one a little, for a natural look in dense groups.
    #[serde(default)]
    pub jitter: bool,
    /// Objects: a soft shadow at the base (default: when the tile blocks the way).
    #[serde(default)]
    pub shadow: Option<bool>,
    /// Objects (whole buildings): the sprite casts a shadow on the ground, its own shape
    /// moved right and down (see `mapdraw::BUILDING_SHADOW`), in the colour of the shadows of
    /// walls.
    #[serde(default)]
    pub wall_shadow: bool,
    /// Objects: an animal that walks about near its cell instead of standing still.
    #[serde(default)]
    pub moves: Option<Moves>,
    /// Objects: trees that lose leaves to the wind, and the sprite of a leaf (none: they keep
    /// them, as palms do). Only on maps with wind (`MapFile::wind`).
    #[serde(default)]
    pub leaves: Option<String>,
    /// Ground: a wood. Every cell of this tile has a tree standing on it, so the trees stand
    /// close and overlap and the ground shows only between them.
    #[serde(default)]
    pub forest: Option<Forest>,
    /// Structures: how pieces join their neighbours.
    #[serde(default)]
    pub autotile: Option<Autotile>,
    /// Roofs: the bottom row, the eave over the wall.
    #[serde(default)]
    pub eave: bool,
    /// Roofs: the sprite of the chimney drawn on top (none: no chimney).
    #[serde(default)]
    pub chimney: Option<String>,
    /// Gives off light after dark and in dungeons: the radius in pixels.
    #[serde(default)]
    pub glow: Option<u8>,
    /// The colour of that light on dark maps and in dungeons, by palette name as in `color`;
    /// without it, a lantern's amber. Outdoors it changes nothing: there every light glows
    /// in the same two warm colours, so on a street lamp it has no effect.
    #[serde(default)]
    pub glow_color: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    #[default]
    Ground,
    /// Flat and walked on (bridges, docks): drawn over the ground and under everything that
    /// stands, so a character crossing it is never hidden by it.
    Floor,
    Object,
    Structure,
}

/// A side of a cell (`TileDef::enter_from`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// The cell on this side of `at`.
    pub fn of(self, (x, y): (i32, i32)) -> (i32, i32) {
        match self {
            Side::Left => (x - 1, y),
            Side::Right => (x + 1, y),
        }
    }
}

/// Which side of a cell the ground of its neighbour comes into (`TileDef::inset`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Inset {
    #[default]
    None,
    /// The east side, in shade.
    E,
    /// The west side.
    W,
}

/// What a ground's bank is built of (`TileDef::bank`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bank {
    /// Round grey stones set side by side, lit from the top left.
    Stone,
}

/// The pieces of the walls of a room, which a wall's sprite has all or none of. Seen from above:
/// the left and right sides, the wall at the bottom, and the walls that divide the room top to
/// bottom; `_tee` and `tee` are where a wall seen from the front joins them. Then those that show
/// the front of a wall, for one two cells high: `_up` has no skirting, `_low` no cornice.
pub const WALL_PIECES: [&str; 28] = [
    "side_l",
    "side_r",
    "side_l_tee",
    "side_r_tee",
    "bottom",
    "bottom_l",
    "bottom_r",
    "corner_l",
    "corner_r",
    "bottom_tee",
    "v",
    "v_top",
    "v_end",
    "tee",
    "tee_l",
    "tee_r",
    "l_up",
    "c_up",
    "r_up",
    "tee_up",
    "tee_l_up",
    "tee_r_up",
    "l_low",
    "c_low",
    "r_low",
    "tee_low",
    "tee_l_low",
    "tee_r_low",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Autotile {
    /// Frames tl t tr / l c r / bl b br.
    Roof,
    /// Frames l c r, and for the walls of a room, if it has them, `WALL_PIECES`.
    Wall,
    /// Drawn over the wall piece of its neighbours (doors, windows, signs).
    Overlay,
    /// Frames post n e s w.
    Fence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MapKind {
    Town,
    Interior,
    Overworld,
    Dungeon,
}

/// An inn's waking spot: on the inn's own map, or on another one.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum InnReturn {
    Here((i32, i32)),
    Map { map: String, at: (i32, i32) },
}

impl InnReturn {
    /// The map and spot, for an inn on map `here`.
    pub fn place(&self, here: &str) -> (String, i32, i32) {
        match self {
            InnReturn::Here((x, y)) => (here.to_string(), *x, *y),
            InnReturn::Map { map, at } => (map.clone(), at.0, at.1),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warp {
    pub at: (i32, i32),
    pub to: String,
    pub pos: (i32, i32),
    #[serde(default)]
    pub when: Vec<String>,
    #[serde(default)]
    pub blocked: Option<String>,
    /// Who says `blocked`, as the `speaker` of a node. None: it shows with no name.
    #[serde(default)]
    pub blocked_speaker: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub npc: String,
    pub at: (i32, i32),
    #[serde(default)]
    pub when: Vec<String>,
    /// Wander within this many tiles of `at`.
    #[serde(default)]
    pub wander: i32,
    #[serde(default)]
    pub facing: Option<String>,
    /// How they are there: standing (the default) or `fallen`, lying still on the ground in
    /// their sprite's `fallen` frame, and still answering when spoken to.
    #[serde(default)]
    pub pose: Pose,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chest {
    pub id: String,
    pub at: (i32, i32),
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    pub gold: u32,
    /// Hidden chests use the tile underneath and only show once found.
    #[serde(default)]
    pub hidden: bool,
    /// A tile drawn in place of the closed chest (an old pot, a hollow tree): it shows even
    /// while a hidden chest is not found yet.
    #[serde(default)]
    pub look: Option<String>,
    /// The tile drawn once it is opened; the closed look if there is none.
    #[serde(default)]
    pub look_open: Option<String>,
    /// A crate or a barrel to break open: once broken it is gone for good and the cell is
    /// free to walk on. Drawn as the tile of that name unless `look` says otherwise, and
    /// never shown on the minimap.
    #[serde(default)]
    pub breaks: Option<Breaks>,
    /// While these conditions fail the chest is not there: it is not drawn and does not
    /// open.
    #[serde(default)]
    pub when: Vec<String>,
    /// For one that breaks: the scene played once it is broken, in place of the words
    /// that it held nothing.
    #[serde(default)]
    pub scene: Option<String>,
}

/// What a breakable chest is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Breaks {
    Crate,
    Barrel,
}

impl Breaks {
    /// The tile it is drawn as, unless the chest has a `look`.
    pub fn tile(self) -> &'static str {
        match self {
            Breaks::Crate => "crate",
            Breaks::Barrel => "barrel",
        }
    }
}

/// A lever on a drawn map. Pulling it sets `flag`, pushing it back clears it; patches and
/// conditions that name the flag do the rest (a gate, a sluice). Its own tile follows: `off`
/// while the flag is clear, `on` while it is set.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lever {
    pub at: (i32, i32),
    pub flag: String,
    #[serde(default = "lever_off")]
    pub off: String,
    #[serde(default = "lever_on")]
    pub on: String,
    /// Once pulled it stays: it cannot be pushed back.
    #[serde(default)]
    pub once: bool,
    /// Conditions to move it at all (a key, a quest); `blocked` says why not.
    #[serde(default)]
    pub when: Vec<String>,
    #[serde(default)]
    pub blocked: Vec<String>,
    /// Shown when it is pulled, and when it is pushed back. Empty: a line of the game's own.
    #[serde(default)]
    pub text: Vec<String>,
    #[serde(default)]
    pub text_off: Vec<String>,
}

fn lever_off() -> String {
    "lever_up".into()
}

fn lever_on() -> String {
    "lever_down".into()
}

impl Lever {
    pub fn tile(&self, on: bool) -> &str {
        if on { &self.on } else { &self.off }
    }
}

/// A hidden passage on a drawn map: examining the tile at `at` (a wall, a bush) while `when`
/// holds finds it, which sets the flag `secret:<map>:<id>` and turns the tile into `tile` for
/// good. Bound by id, so it stays found when the map is redrawn.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Secret {
    pub id: String,
    pub at: (i32, i32),
    pub tile: String,
    #[serde(default)]
    pub when: Vec<String>,
    /// Shown when it is found. Empty: the lines of a cracked wall in the dungeons.
    #[serde(default)]
    pub text: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sign {
    pub at: (i32, i32),
    /// Shown when there is no scene to play. May be empty if `scene` is set.
    #[serde(default)]
    pub text: Vec<String>,
    /// Dialogue node in `data/scenes/` played on Confirm instead of the text, while `when`
    /// holds. Works on blocked tiles too (walls, shelves), since it is read from the tile in
    /// front of the party.
    #[serde(default)]
    pub scene: Option<String>,
    #[serde(default)]
    pub when: Vec<String>,
    /// A game left in the middle of the scene goes back to before it, and the scene plays
    /// again: until it ends, saving writes the game as it was.
    #[serde(default)]
    pub save_before: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    pub id: String,
    pub at: Vec<(i32, i32)>,
    #[serde(default)]
    pub when: Vec<String>,
    /// Dialogue node in `data/scenes.toml` to play.
    pub scene: String,
    /// Plays every time instead of once.
    #[serde(default)]
    pub repeat: bool,
    /// A game left in the middle of the scene goes back to before it, and the scene plays
    /// again: until it ends, saving writes the game as it was a step before.
    #[serde(default)]
    pub save_before: bool,
}

/// A tile changed by a flag: secret passages, opened doors.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub at: (i32, i32),
    pub tile: String,
    pub when: Vec<String>,
}

/// Many tiles changed by one condition, such as the water of a lake at another level: a
/// grid laid over the map with its top left corner at `at`, in characters of its own
/// `legend`. A space leaves the map's tile as it is. Sets come after the single patches, in
/// order, so a later one wins where two hold.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchSet {
    pub id: String,
    pub when: Vec<String>,
    pub at: (i32, i32),
    pub legend: BTreeMap<String, String>,
    pub grid: String,
}

impl PatchSet {
    /// The rows of the grid: as written, without the blank lines at the end. A row of spaces
    /// in the middle stays, so the rows under it keep their place.
    pub fn rows(&self) -> Vec<&str> {
        let mut rows: Vec<&str> = self.grid.lines().map(str::trim_end).collect();
        while rows.last().is_some_and(|r| r.is_empty()) {
            rows.pop();
        }
        rows
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapFile {
    pub id: String,
    pub name: String,
    pub kind: MapKind,
    pub region: String,
    #[serde(default)]
    pub music: Option<String>,
    pub legend: BTreeMap<String, String>,
    pub grid: String,
    #[serde(default)]
    pub encounters: Option<String>,
    /// How many times more often battles come at night (20:00 to 04:59). None: 1.3.
    #[serde(default)]
    pub night_encounters: Option<f64>,
    #[serde(default)]
    pub warps: Vec<Warp>,
    #[serde(default)]
    pub npcs: Vec<Placement>,
    #[serde(default)]
    pub chests: Vec<Chest>,
    #[serde(default)]
    pub signs: Vec<Sign>,
    #[serde(default)]
    pub triggers: Vec<Trigger>,
    #[serde(default)]
    pub patches: Vec<Patch>,
    /// Groups of tiles changed by one condition each (see `PatchSet`).
    #[serde(default)]
    pub patch_sets: Vec<PatchSet>,
    /// Levers the party can pull, each setting a flag (see `Lever`).
    #[serde(default)]
    pub levers: Vec<Lever>,
    /// Hidden passages found by examining a tile (see `Secret`).
    #[serde(default)]
    pub secrets: Vec<Secret>,
    /// Where you appear when you walk off the edge (towns go back to the overworld).
    #[serde(default)]
    pub exit: Option<Warp>,
    /// Procedural dungeon floors use a generator instead of `grid`.
    #[serde(default)]
    pub generator: Option<DungeonSpec>,
    #[serde(default)]
    pub dark: bool,
    /// Shown wider than other maps: the view aims at thirty tiles by eighteen instead of
    /// twenty by twelve, so everything on it is drawn smaller.
    #[serde(default)]
    pub wide: bool,
    /// A breeze: trees sway (animations with `wind`) and lose leaves (tiles with `leaves`).
    /// None: on under the open sky, in towns and the overworld that are not dark; off
    /// indoors and underground.
    #[serde(default)]
    pub wind: Option<bool>,
    /// Where the party wakes after a defeat once it has slept at this inn: a spot here, or
    /// `{ map = "...", at = [x, y] }` in another map (a room upstairs). None: where it slept.
    #[serde(default)]
    pub inn_return: Option<InnReturn>,
    /// The palette its scenery is drawn with: `assets/palettes/<biome>.toml`. None: the base.
    #[serde(default)]
    pub biome: Option<String>,
    /// The place in `data/places.toml` it belongs to: arriving from a map of another place
    /// (or of none) shows that place's banner. None: no banner.
    #[serde(default)]
    pub place: Option<String>,
    /// Named parts of a drawn map, each with its own battles. A later zone lies over an
    /// earlier one; outside every zone the map's `encounters` hold.
    #[serde(default)]
    pub zones: Vec<Zone>,
}

/// A named part of a map: a meadow, a marsh, the foot of the hills.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub id: String,
    pub name: String,
    /// Its encounter table, whose `backdrop` the battles here use. None: no battles here.
    #[serde(default)]
    pub encounters: Option<String>,
    /// The rectangles it covers, each `[x0, y0, x1, y1]` with both corners inside.
    pub area: Vec<[i32; 4]>,
}

impl Zone {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        self.area
            .iter()
            .any(|&[x0, y0, x1, y1]| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DungeonSpec {
    pub width: i32,
    pub height: i32,
    pub rooms: (u32, u32),
    pub theme: String,
    /// Where the down stairs lead; the up stairs lead to `up`.
    pub down: Warp,
    pub up: Warp,
    #[serde(default)]
    pub chests: u32,
    /// Loot table for generated chests.
    #[serde(default)]
    pub loot: Vec<String>,
    #[serde(default)]
    pub secret: Option<String>,
    pub lore: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Personality {
    #[serde(default = "half")]
    pub courage: f32,
    #[serde(default = "half")]
    pub greed: f32,
    #[serde(default = "half")]
    pub compassion: f32,
    #[serde(default = "half")]
    pub curiosity: f32,
    #[serde(default = "half")]
    pub honesty: f32,
    #[serde(default = "half")]
    pub ambition: f32,
    #[serde(default = "half")]
    pub loyalty: f32,
    #[serde(default = "half")]
    pub aggression: f32,
    #[serde(default = "half")]
    pub sociability: f32,
    #[serde(default = "half")]
    pub caution: f32,
}

fn half() -> f32 {
    0.5
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub text: String,
    #[serde(default)]
    pub go: Option<String>,
    #[serde(default, rename = "do")]
    pub actions: Vec<String>,
    #[serde(default)]
    pub when: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// Played only while these hold; otherwise the whole node is passed over for its `go`
    /// (the talk ends there if it has none). Read on reaching the node.
    #[serde(default)]
    pub when: Vec<String>,
    /// One of these is picked each time (variation); each is a list of lines.
    #[serde(default)]
    pub say: Vec<Vec<String>>,
    #[serde(default)]
    pub choices: Vec<Choice>,
    #[serde(default, rename = "do")]
    pub actions: Vec<String>,
    #[serde(default)]
    pub go: Option<String>,
    /// Who speaks, for scenes with several speakers ("" = narrator).
    #[serde(default)]
    pub speaker: Option<String>,
    /// A frame of `assets/story.toml`, full screen behind every line of the node.
    #[serde(default)]
    pub frame: Option<String>,
    /// Large text in the middle of the frame, such as a date.
    #[serde(default)]
    pub caption: Option<String>,
    /// As the node opens, whoever speaks it hops with this above their head: for now only
    /// "!". The NPC talked to, or in a scene the `speaker`, if they are on the map.
    #[serde(default)]
    pub emote: Option<String>,
    /// Its actions show none of the messages they would ("You receive ..."); the log keeps
    /// them.
    #[serde(default)]
    pub quiet: bool,
    /// Its words are a voice heard, such as one in a shell: with no name, in a box and a
    /// colour of their own, so they are not taken for the narrator's.
    #[serde(default)]
    pub voice: bool,
    /// With `false`, the speaker's name shows over the words but not their face: the hero
    /// as a child, say, before they have the face they grow up with.
    #[serde(default = "yes")]
    pub portrait: bool,
    /// A frame with no words, held this long once it is all there; Enter does not cut it
    /// short.
    #[serde(default)]
    pub hold_ms: Option<u32>,
    /// Once its words are read the box closes, the screen goes dark, its actions happen in
    /// the dark, and the picture comes back before the next node.
    #[serde(default)]
    pub fade: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TalkEntry {
    #[serde(default)]
    pub when: Vec<String>,
    pub node: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleSlot {
    /// Time of day: dawn, day, dusk, night.
    pub time: String,
    pub map: String,
    pub at: (i32, i32),
    pub activity: String,
    /// How they spend the slot at their spot: standing (the default) or asleep.
    #[serde(default)]
    pub pose: Pose,
}

/// How a scheduled NPC spends their time at their spot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pose {
    #[default]
    Stand,
    /// In bed: they keep still, show their `sleep` frame if they have one, and do not talk.
    Sleep,
    /// On the ground: they keep still in their `fallen` frame and still answer. Only for a
    /// placement on a map, not a schedule.
    Fallen,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalDef {
    pub id: String,
    pub description: String,
    #[serde(default = "half")]
    pub priority: f32,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub done_when: Vec<String>,
    #[serde(default)]
    pub fail_when: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcDef {
    pub id: String,
    pub name: String,
    pub sprite: String,
    #[serde(default)]
    pub recolor: Vec<(char, char)>,
    pub species: String,
    pub age: u32,
    pub occupation: String,
    #[serde(default)]
    pub faction: Option<String>,
    #[serde(default)]
    pub personality: Personality,
    #[serde(default)]
    pub schedule: Vec<ScheduleSlot>,
    #[serde(default)]
    pub goals: Vec<GoalDef>,
    /// Short notes the dialogue engine and the AI may use; facts this NPC knows.
    #[serde(default)]
    pub knows: Vec<String>,
    pub talk: Vec<TalkEntry>,
    pub nodes: BTreeMap<String, Node>,
    /// A recruitable companion: which party member they become.
    #[serde(default)]
    pub companion: Option<String>,
    /// Set aside: they appear nowhere. Their `schedule` stays written but nothing reads it,
    /// and no map may place them; take the field away and place them again to bring them
    /// back.
    #[serde(default)]
    pub parked: bool,
}

impl NpcDef {
    /// The schedule they keep: none while parked.
    pub fn kept_schedule(&self) -> impl Iterator<Item = &ScheduleSlot> {
        self.schedule.iter().filter(|_| !self.parked)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanionDef {
    pub id: String,
    pub name: String,
    pub class: String,
    pub sprite: String,
    pub level: u32,
    pub stats: Stats,
    pub gear: Vec<String>,
    pub bio: String,
    /// Shown in place of `bio`: the first whose conditions hold.
    #[serde(default)]
    pub description_when: Vec<TextWhen>,
    #[serde(default)]
    pub personality: Personality,
    /// What they like and dislike, for comments and approval.
    #[serde(default)]
    pub likes: Vec<String>,
    #[serde(default)]
    pub dislikes: Vec<String>,
    #[serde(default)]
    pub quest: Option<String>,
    /// While all of these hold, they can't be moved to the reserve.
    #[serde(default)]
    pub locked_when: Vec<String>,
    /// Nobody makes a memory, a rumour or a remark of their joining, and the model's tales
    /// leave them out.
    #[serde(default)]
    pub untold: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub id: String,
    pub text: String,
    /// flag:X, defeat:ENEMY, item:ITEM, talk:NPC, visit:MAP
    pub done: String,
    #[serde(default = "one_u32")]
    pub count: u32,
    #[serde(default)]
    pub optional: bool,
}

fn one_u32() -> u32 {
    1
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reward {
    #[serde(default)]
    pub xp: u32,
    #[serde(default)]
    pub gold: u32,
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default, rename = "do")]
    pub actions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestDef {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub giver: String,
    pub description: String,
    pub objectives: Vec<Objective>,
    #[serde(default)]
    pub reward: Reward,
    #[serde(default)]
    pub fail_when: Vec<String>,
    /// Game days after acceptance before it expires (0 = never).
    #[serde(default)]
    pub deadline_days: u32,
    /// Can be taken again once finished, failed or expired (bounties).
    #[serde(default)]
    pub repeatable: bool,
    /// Only the journal knows of it: how it ends leaves no memory, rumour, remark or notice
    /// of gratitude, and the model never hears of it.
    #[serde(default)]
    pub untold: bool,
}

impl QuestDef {
    /// A main quest, part of the story: `kind = "main"`. Every other kind is a side quest.
    pub fn is_main(&self) -> bool {
        self.kind == "main"
    }
}

/// A shop. In `items` an entry is an item id, or `{ item = "…", when = [...] }` for one that
/// is only on sale once its conditions hold (better steel after a chapter, say).
#[derive(Clone, Debug, Deserialize)]
#[serde(from = "ShopFile")]
pub struct ShopDef {
    pub id: String,
    pub name: String,
    pub keeper: String,
    /// Every item it can sell, in order.
    pub items: Vec<String>,
    /// The conditions of the items that wait for them.
    pub when: BTreeMap<String, Vec<String>>,
    pub greeting: String,
    /// The share taken off what the party buys at dusk and at night (0.3: 70%). Selling is
    /// not touched.
    pub night_discount: f64,
    /// The keeper's own words after a purchase, when the party can't pay, and as the party
    /// leaves. Empty: the usual messages, and nothing on leaving.
    pub on_buy: String,
    pub on_poor: String,
    pub on_leave: String,
}

impl ShopDef {
    /// The items on sale now, by `check`, which tells whether a list of conditions holds.
    pub fn stock(&self, check: impl Fn(&[String]) -> bool) -> Vec<String> {
        self.items
            .iter()
            .filter(|i| self.when.get(*i).is_none_or(|w| check(w)))
            .cloned()
            .collect()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShopFile {
    id: String,
    name: String,
    keeper: String,
    items: Vec<ShopEntry>,
    #[serde(default)]
    greeting: String,
    #[serde(default)]
    night_discount: f64,
    #[serde(default)]
    on_buy: String,
    #[serde(default)]
    on_poor: String,
    #[serde(default)]
    on_leave: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ShopEntry {
    Item(String),
    Gated(GatedEntry),
}

/// An item on sale once its conditions hold. Its own struct, so a key it does not have is an
/// error (an untagged enum's variants take any keys).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GatedEntry {
    item: String,
    when: Vec<String>,
}

impl From<ShopFile> for ShopDef {
    fn from(f: ShopFile) -> ShopDef {
        let mut items = Vec::new();
        let mut when = BTreeMap::new();
        for e in f.items {
            match e {
                ShopEntry::Item(i) => items.push(i),
                ShopEntry::Gated(GatedEntry { item, when: w }) => {
                    when.insert(item.clone(), w);
                    items.push(item);
                }
            }
        }
        ShopDef {
            id: f.id,
            name: f.name,
            keeper: f.keeper,
            items,
            when,
            night_discount: f.night_discount,
            greeting: f.greeting,
            on_buy: f.on_buy,
            on_poor: f.on_poor,
            on_leave: f.on_leave,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Background {
    pub id: String,
    pub name: String,
    pub description: String,
    pub bonus: Stats,
    #[serde(default)]
    pub item: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    pub id: String,
    pub name: String,
    /// Pairs (from, to) of palette keys.
    pub recolor: Vec<(char, char)>,
    pub part: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoreEntry {
    pub id: String,
    pub section: String,
    pub title: String,
    pub text: String,
    /// confirmed, observation, rumor, incomplete
    #[serde(default = "confirmed")]
    pub certainty: String,
}

fn confirmed() -> String {
    "confirmed".into()
}

/// A faction: who they are, where they live and how they start. Their state over time is
/// simulated in `world::factions`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactionDef {
    pub id: String,
    pub name: String,
    /// What sort of group it is, as an id (`village`, `warband`, ...).
    pub kind: String,
    /// How the game describes it: "Goblin warband".
    pub label: String,
    pub leader: String,
    /// The enemy whose defeat breaks the faction up.
    #[serde(default)]
    pub leader_enemy: Option<String>,
    /// Maps it holds. A map belongs to at most one faction.
    #[serde(default)]
    pub territory: Vec<String>,
    pub goal: String,
    /// Starting stores and strength, 0 to 100.
    pub resources: i32,
    pub strength: i32,
    /// Stores gained and used each day.
    #[serde(default)]
    pub production: i32,
    #[serde(default)]
    pub upkeep: i32,
    /// How it regards other factions, -100 to 100. Friends of 40 or more trade.
    #[serde(default)]
    pub relations: BTreeMap<String, i32>,
    /// Bosses whose defeat it is grateful for.
    #[serde(default)]
    pub foes: Vec<String>,
    /// Set aside: the menu neither lists nor counts it and its events never happen. Its
    /// state stays in the saves.
    #[serde(default)]
    pub parked: bool,
}

/// Something that can happen to a faction on a given day.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldEventDef {
    pub id: String,
    pub title: String,
    pub faction: String,
    #[serde(default)]
    pub when: Vec<String>,
    /// Chance per day while the conditions hold.
    pub chance: f64,
    pub days: u32,
    /// One-off changes when it starts, per faction.
    #[serde(default)]
    pub resources: BTreeMap<String, i32>,
    #[serde(default)]
    pub strength: BTreeMap<String, i32>,
    /// While it lasts, on the faction's land and in its shops.
    #[serde(default = "one")]
    pub encounters: f64,
    #[serde(default = "one")]
    pub prices: f64,
    /// What people say about it, as the end of "Have you heard? ...".
    pub news: String,
}

/// A place with a banner, from `data/places.toml`: shown on arriving there.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceDef {
    pub name: String,
    /// The banner's board: `<frame>_l`, `_m` and `_r` in the `banners` sprite.
    pub frame: BannerFrame,
    /// The place's frame in the `emblems` sprite, 32x32.
    pub emblem: String,
}

/// The kinds of board a place's banner hangs on.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BannerFrame {
    Village,
    Dungeon,
    Castle,
    Wild,
}

impl BannerFrame {
    pub fn key(self) -> &'static str {
        match self {
            BannerFrame::Village => "village",
            BannerFrame::Dungeon => "dungeon",
            BannerFrame::Castle => "castle",
            BannerFrame::Wild => "wild",
        }
    }
}

/// A chapter of the story, from `data/chapters.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterDef {
    pub number: u32,
    pub name: String,
    /// Shown when the chapter begins (not for chapter 1, which `start.toml` opens).
    #[serde(default)]
    pub opening: Option<ChapterOpening>,
    pub ending: ChapterCard,
    /// Conditions that mean the chapter is over, for saves made before chapters were
    /// tracked. Checked once when a game is loaded.
    #[serde(default)]
    pub done_when: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterCard {
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterOpening {
    pub title: String,
    pub lines: Vec<String>,
    /// Played after the card closes (a warp, the first words of the chapter).
    #[serde(default)]
    pub scene: Option<String>,
}
