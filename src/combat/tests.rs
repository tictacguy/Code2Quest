use super::*;
use crate::assets::Assets;
use crate::content::Content;
use crate::game::Character;
use crate::render::Art;

pub(crate) fn fixture() -> (Content, Art) {
    let palette = Assets::embedded()
        .get("assets/palette.toml")
        .unwrap()
        .to_string();
    let assets = Assets::from_files([
        ("assets/palette.toml", palette.as_str()),
        (
            "assets/sprites/t.sprite",
            "sprite blob\nsize 2 2\nframe idle_0\nKK\nKK\nsprite guy\nsize 2 2\nframe down_0\nKK\nKK\n",
        ),
        (
            "data/classes.toml",
            r#"
[[class]]
id = "fighter"
name = "Fighter"
role = "front"
description = "hits things"
base = { str = 14, dex = 10, con = 12, int = 6, wis = 8, luk = 8 }
growth = { str = 2.0, dex = 1.0, con = 1.5, int = 0.5, wis = 0.5, luk = 0.5 }
hp = { base = 40.0, per_level = 8.0 }
mp = { base = 10.0, per_level = 2.0 }
weapons = ["sword"]
armor = ["light"]
runes = ["ignis", "vita"]
skills = [{ level = 1, skill = "bash" }, { level = 3, skill = "cleave" }]
starting_gear = ["sword"]
"#,
        ),
        (
            "data/runes.toml",
            r#"
[[rune]]
id = "ignis"
name = "IGNIS"
meaning = "fire"
element = "fire"
lore = "x"
[[rune]]
id = "vita"
name = "VITA"
meaning = "life"
element = "none"
lore = "x"
"#,
        ),
        (
            "data/skills.toml",
            r#"
[[skill]]
id = "bash"
name = "Bash"
kind = "physical"
target = "enemy"
power = 1.5
mp = 2
description = "x"
[[skill]]
id = "cleave"
name = "Cleave"
kind = "physical"
target = "all_enemies"
power = 0.8
mp = 4
description = "x"
[[skill]]
id = "ember"
name = "Ember"
kind = "magical"
target = "enemy"
element = "fire"
power = 14
mp = 3
runes = ["ignis"]
description = "x"
[[skill]]
id = "mend"
name = "Mend"
kind = "heal"
target = "ally"
power = 20
mp = 3
runes = ["vita"]
description = "x"
[[skill]]
id = "spores"
name = "Spores"
kind = "inflict"
target = "enemy"
status = { status = "sleep", chance = 1.0, turns = 2 }
description = "x"
"#,
        ),
        (
            "data/items.toml",
            r#"
[[item]]
id = "sword"
name = "Sword"
kind = "weapon"
slot = "weapon"
class = "sword"
attack = 8
description = "x"
[[item]]
id = "herb"
name = "Herb"
kind = "consumable"
description = "x"
use = { heal_hp = 30 }
[[item]]
id = "smoke"
name = "Smoke"
kind = "consumable"
description = "x"
use = { escape = true, battle_only = true }
"#,
        ),
        (
            "data/enemies/test.toml",
            r#"
[[enemy]]
id = "blob"
name = "Blob"
sprite = "blob"
level = 1
hp = 30
attack = 10
defense = 4
magic = 4
spirit = 4
speed = 6
xp = 10
gold = 5
weak = ["fire"]
behavior = "aggressive"
actions = [{ skill = "attack" }]
drops = [{ item = "herb", chance = 1.0 }]
species = "blob"
habitat = "test"
description = "x"
[[enemy]]
id = "sleeper"
name = "Sleeper"
sprite = "blob"
level = 1
hp = 20
attack = 6
defense = 2
magic = 4
spirit = 4
speed = 99
xp = 5
gold = 1
behavior = "tactical"
actions = [{ skill = "spores", weight = 10.0 }]
species = "fungus"
habitat = "test"
description = "x"
[[enemy]]
id = "boss"
name = "Boss"
sprite = "blob"
level = 5
hp = 400
attack = 14
defense = 10
magic = 10
spirit = 10
speed = 5
xp = 100
gold = 100
behavior = "tactical"
boss = true
adaptive = true
species = "construct"
habitat = "test"
description = "x"
"#,
        ),
    ]);
    let art = Art::load(&assets).unwrap();
    let content = Content::load(&assets, &art).unwrap_or_else(|e| panic!("{e:#?}"));
    (content, art)
}

fn hero(content: &Content) -> Character {
    let class = content.class("fighter").unwrap();
    Character::new("hero", "Ada", class, "guy", class.base, content)
}

fn battle(content: &Content, enemies: &[&str], seed: u64) -> Battle {
    let h = hero(content);
    let runes = ["ignis".to_string(), "vita".to_string()]
        .into_iter()
        .collect();
    let party = vec![Unit::from_character(&h, content, &runes)];
    let defs: Vec<&EnemyDef> = enemies.iter().map(|e| content.enemy(e)).collect();
    Battle::new(party, &defs, Rng::new(seed))
}

#[test]
fn same_seed_same_battle() {
    let (c, _) = fixture();
    let run = |seed| {
        let mut b = battle(&c, &["blob", "blob"], seed);
        let mut inv = BTreeMap::new();
        let mut all = Vec::new();
        while b.outcome.is_none() && b.round < 50 {
            let target = b.living(Side::Enemy)[0];
            all.extend(b.resolve_round(&[(0, Command::Attack(target))], &c, &mut inv));
        }
        (all, b.outcome)
    };
    assert_eq!(run(7), run(7));
    assert_ne!(run(7).0, run(8).0);
}

#[test]
fn damage_varies_within_bounds() {
    let (c, _) = fixture();
    let b = battle(&c, &["blob"], 1);
    let base = b.physical_base(0, 1, 1.0, 0.0, &c);
    let v = c.formulas.variance;
    let mut seen = BTreeSet::new();
    for seed in 0..300 {
        let mut b = battle(&c, &["blob"], seed);
        b.units[1].hp = 9999;
        b.units[1].max_hp = 9999;
        let mut inv = BTreeMap::new();
        let ev = b.resolve_round(&[(0, Command::Attack(1))], &c, &mut inv);
        for e in ev {
            if let Ev::Damage {
                target: 1,
                amount,
                crit,
                ..
            } = e
            {
                let mult = if crit { c.formulas.crit_mult } else { 1.0 };
                assert!(f64::from(amount) <= (base * (1.0 + v) * mult).round() + 1.0);
                if !crit {
                    assert!(f64::from(amount) >= (base * (1.0 - v)).round() - 1.0);
                }
                seen.insert(amount);
            }
        }
    }
    assert!(seen.len() >= 3, "damage should vary: {seen:?}");
}

#[test]
fn crits_and_misses_happen() {
    let (c, _) = fixture();
    let (mut crits, mut misses) = (0, 0);
    for seed in 0..400 {
        let mut b = battle(&c, &["blob"], seed);
        b.units[1].hp = 9999;
        let mut inv = BTreeMap::new();
        for e in b.resolve_round(&[(0, Command::Attack(1))], &c, &mut inv) {
            match e {
                Ev::Damage {
                    target: 1,
                    crit: true,
                    ..
                } => crits += 1,
                Ev::Miss { target: 1 } => misses += 1,
                _ => {}
            }
        }
    }
    assert!(crits > 0, "no critical hits in 400 tries");
    assert!(misses > 0, "no misses in 400 tries");
}

#[test]
fn weakness_raises_spell_damage() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["blob"], 3);
    b.units[1].hp = 9999;
    let mut inv = BTreeMap::new();
    let ev = b.resolve_round(
        &[(0, Command::Skill("ember".into(), Aim::One(1)))],
        &c,
        &mut inv,
    );
    assert!(
        ev.iter().any(|e| matches!(
            e,
            Ev::Damage {
                target: 1,
                weak: true,
                ..
            }
        )),
        "{ev:?}"
    );
    assert!(b.units[0].mp < b.units[0].max_mp);
}

#[test]
fn sleep_skips_turns_and_wears_off() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["sleeper"], 5);
    b.units[1].hp = 9999;
    let mut inv = BTreeMap::new();
    let ev = b.resolve_round(&[(0, Command::Defend)], &c, &mut inv);
    assert!(
        ev.iter().any(|e| matches!(
            e,
            Ev::StatusOn {
                target: 0,
                status: Status::Sleep
            }
        )),
        "{ev:?}"
    );
    assert!(b.units[0].has(Status::Sleep));
    let ev = b.resolve_round(&[(0, Command::Attack(1))], &c, &mut inv);
    assert!(
        ev.iter()
            .any(|e| matches!(e, Ev::Note(t) if t.contains("asleep")))
    );
}

#[test]
fn items_heal_and_are_consumed() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["blob"], 11);
    b.units[0].hp = 5;
    let mut inv: BTreeMap<String, u32> = [("herb".to_string(), 1)].into_iter().collect();
    let ev = b.resolve_round(
        &[(0, Command::Item("herb".into(), Aim::One(0)))],
        &c,
        &mut inv,
    );
    assert!(ev.iter().any(|e| matches!(e, Ev::Heal { target: 0, .. })));
    assert!(!inv.contains_key("herb"));
}

#[test]
fn escape_min_keeps_a_way_out_from_fast_enemies() {
    let (mut c, _) = fixture();
    // First tries out of 200 battles against an enemy far faster than the party.
    let fled = |c: &Content| {
        (0..200)
            .filter(|&seed| {
                let mut b = battle(c, &["blob"], seed);
                b.units[1].speed = 500;
                let mut inv = BTreeMap::new();
                b.resolve_round(&[(0, Command::Escape)], c, &mut inv);
                b.outcome == Some(Outcome::Fled)
            })
            .count()
    };
    let at_default = fled(&c);
    assert!((5..=40).contains(&at_default), "10%: {at_default}");
    c.formulas.escape_min = 0.6;
    let raised = fled(&c);
    assert!((95..=145).contains(&raised), "60%: {raised}");
}

#[test]
fn escape_max_keeps_a_slow_enemy_from_letting_everyone_go() {
    let (mut c, _) = fixture();
    // First tries out of 200 battles against an enemy far slower than the party.
    let fled = |c: &Content| {
        (0..200)
            .filter(|&seed| {
                let mut b = battle(c, &["blob"], seed);
                b.units[1].speed = 0;
                b.units[0].speed = 500;
                let mut inv = BTreeMap::new();
                b.resolve_round(&[(0, Command::Escape)], c, &mut inv);
                b.outcome == Some(Outcome::Fled)
            })
            .count()
    };
    let at_default = fled(&c);
    assert!((180..=199).contains(&at_default), "95%: {at_default}");
    c.formulas.escape_max = 0.5;
    let capped = fled(&c);
    assert!((75..=125).contains(&capped), "50%: {capped}");
    c.formulas.escape_max = 1.0;
    assert_eq!(fled(&c), 200, "sure at 1");
}

#[test]
fn smoke_escapes_but_not_from_bosses() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["blob"], 2);
    let mut inv: BTreeMap<String, u32> = [("smoke".to_string(), 2)].into_iter().collect();
    b.resolve_round(
        &[(0, Command::Item("smoke".into(), Aim::One(0)))],
        &c,
        &mut inv,
    );
    assert_eq!(b.outcome, Some(Outcome::Fled));
    let mut b = battle(&c, &["boss"], 2);
    b.resolve_round(
        &[(0, Command::Item("smoke".into(), Aim::One(0)))],
        &c,
        &mut inv,
    );
    assert_eq!(b.outcome, None);
}

#[test]
fn winning_pays_out_and_writes_back() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["blob"], 4);
    let mut inv = BTreeMap::new();
    while b.outcome.is_none() {
        b.resolve_round(&[(0, Command::Attack(1))], &c, &mut inv);
    }
    assert_eq!(b.outcome, Some(Outcome::Won));
    let s = b.spoils();
    assert_eq!((s.xp, s.gold), (10, 5));
    assert_eq!(s.items, vec!["herb".to_string()]);
    let mut party = vec![hero(&c)];
    b.write_back(&mut party);
    assert_eq!(party[0].hp, b.units[0].hp);
}

#[test]
fn boss_adapts_to_a_favourite_element_and_says_so() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["boss"], 9);
    b.units[0].mp = 999;
    b.units[0].hp = 9999;
    b.units[0].max_hp = 9999;
    let mut inv = BTreeMap::new();
    let mut telegraphed = false;
    for _ in 0..6 {
        let ev = b.resolve_round(
            &[(0, Command::Skill("ember".into(), Aim::One(1)))],
            &c,
            &mut inv,
        );
        telegraphed |= ev
            .iter()
            .any(|e| matches!(e, Ev::Note(t) if t.contains("against fire")));
    }
    assert!(telegraphed, "the boss should announce its ward");
    assert!(!b.adapt.log.is_empty());
}

#[test]
fn level_up_grows_stats_and_teaches_skills() {
    let (c, _) = fixture();
    let mut h = hero(&c);
    let mut rng = Rng::new(1);
    let before = h.derive(&c).max_hp;
    let ups = h.gain_xp(c.formulas.xp_for_level(3), &c, &mut rng);
    assert_eq!(h.level, 3);
    assert_eq!(ups.len(), 2);
    assert!(h.derive(&c).max_hp > before);
    assert!(h.skills.contains(&"cleave".to_string()));
}

#[test]
fn a_monster_that_runs_leaves_alone_and_drops_nothing() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["blob", "blob"], 4);
    let runner = b.side(Side::Enemy)[0];
    let mut inv = BTreeMap::new();
    let mut ev = Vec::new();
    b.perform(runner, &Command::Escape, &c, &mut inv, &mut ev);
    assert!(matches!(ev[..], [Ev::RanAway { actor }] if actor == runner));
    assert_eq!(b.outcome, None, "the fight goes on");
    let other = b.side(Side::Enemy)[1];
    b.units[other].hp = 0;
    b.check_end(&mut ev);
    assert_eq!(b.outcome, Some(Outcome::Won));
    let spoils = b.spoils();
    assert_eq!(spoils.defeated.len(), 1, "the runner is not counted");
}

fn turns(ev: &[Ev]) -> Vec<usize> {
    ev.iter()
        .filter_map(|e| match e {
            Ev::Turn { actor } => Some(*actor),
            _ => None,
        })
        .collect()
}

#[test]
fn the_upcoming_order_is_the_order_the_round_follows() {
    let (c, _) = fixture();
    let mut orders = BTreeSet::new();
    let mut rerolled = false;
    for seed in 0..30 {
        let mut b = battle(&c, &["blob", "blob", "blob"], seed);
        for u in &mut b.units {
            u.hp = 9999;
        }
        let mut inv = BTreeMap::new();
        let first = b.upcoming(&c);
        for _ in 0..5 {
            let plan = b.upcoming(&c);
            rerolled |= plan != first;
            assert_eq!(plan.len(), 4, "everyone alive is in it");
            let ev = b.resolve_round(&[(0, Command::Defend)], &c, &mut inv);
            assert_eq!(turns(&ev), plan, "seed {seed}");
            orders.insert(plan);
        }
    }
    assert!(orders.len() > 1, "the order is rolled, not fixed");
    assert!(rerolled, "and rolled again for every round");
}

#[test]
fn a_sleeper_still_takes_its_turn() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["blob"], 3);
    b.units[1].hp = 9999;
    b.units[1].statuses.insert(Status::Sleep, 3);
    let mut inv = BTreeMap::new();
    let ev = b.resolve_round(&[(0, Command::Defend)], &c, &mut inv);
    let at = ev
        .iter()
        .position(|e| matches!(e, Ev::Turn { actor: 1 }))
        .expect("the sleeper's turn comes");
    assert!(
        matches!(&ev[at + 1], Ev::Note(t) if t.contains("asleep")),
        "{ev:?}"
    );
}

#[test]
fn the_forecast_follows_effective_speed() {
    let (c, _) = fixture();
    let mut b = battle(&c, &["blob", "blob"], 1);
    b.units[0].speed = 5;
    b.units[1].speed = 9;
    b.units[2].speed = 5;
    assert_eq!(b.forecast(&c), vec![1, 0, 2], "ties go by index");
    b.units[2].stages.insert(BuffStat::Speed, (2, 3));
    let f = b.forecast(&c);
    let pos = |i| f.iter().position(|x| *x == i).unwrap();
    assert!(pos(2) < pos(0), "a Speed buff moves it up: {f:?}");
    b.units[1].hp = 0;
    assert!(!b.forecast(&c).contains(&1), "the fallen are left out");
}
