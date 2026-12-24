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

/// A later form for the test boss.
fn form(below: f64) -> EnemyPhase {
    EnemyPhase {
        below,
        alone: false,
        sprite: format!("blob_{below}"),
        name: None,
        say: None,
        actions: Vec::new(),
        actions_per_round: 1,
        heal: 0.0,
        attack: None,
        defense: None,
        magic: None,
        spirit: None,
        speed: None,
        weak: None,
        resist: None,
        immune: None,
        attack_element: None,
    }
}

/// The hero against the test boss with these later forms; it only braces, so rounds stay
/// predictable. The boss is unit 1.
fn boss_with(content: &Content, phases: Vec<EnemyPhase>) -> Battle {
    let mut def = content.enemy("boss").clone();
    def.adaptive = false;
    def.actions = vec![EnemyAction {
        skill: "defend".into(),
        weight: 1.0,
    }];
    def.phases = phases;
    let h = hero(content);
    let party = vec![Unit::from_character(&h, content, &BTreeSet::new())];
    Battle::new(party, &[&def], Rng::new(3))
}

fn changes(ev: &[Ev]) -> Vec<(usize, u32)> {
    ev.iter()
        .filter_map(|e| match e {
            Ev::Transform { target, form, .. } => Some((*target, *form)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_killing_blow_leaves_a_boss_with_a_form_to_come_at_1_hp_and_it_changes() {
    let (content, _) = fixture();
    let mut p = form(0.5);
    p.name = Some("Boss Unbound".into());
    p.say = Some("It rises!".into());
    p.attack = Some(30);
    p.weak = Some(Vec::new());
    p.actions_per_round = 2;
    p.heal = 0.25;
    let mut b = boss_with(&content, vec![p]);
    b.units[1].statuses.insert(Status::Poison, 3);
    b.units[1].stages.insert(BuffStat::Defense, (-1, 3));
    let mut ev = Vec::new();
    b.deal(1, 10_000, false, false, false, &mut ev, &content);
    assert_eq!(b.units[1].hp, 1);
    assert!(b.units[1].alive());
    assert!(!ev.iter().any(|e| matches!(e, Ev::Down { .. })), "{ev:?}");
    b.change_forms(&mut ev);
    assert!(ev.contains(&Ev::Transform {
        target: 1,
        form: 1,
        hp: 1,
        sprite: "blob_0.5".into(),
        name: "Boss Unbound".into(),
        say: Some("It rises!".into()),
    }));
    // A quarter of 400 back.
    assert!(ev.contains(&Ev::Heal {
        target: 1,
        amount: 100,
        mp: false
    }));
    let u = &b.units[1];
    assert_eq!((u.hp, u.form, u.sprite.as_str()), (101, 1, "blob_0.5"));
    assert_eq!(
        (u.attack, u.defense),
        (30, 10),
        "what the form leaves out stays"
    );
    assert!(u.weak.is_empty());
    assert!(u.statuses.is_empty() && u.stages.is_empty());
    assert_eq!(u.actions_this_round(), 2);
    // In its last form a killing blow kills.
    let mut ev = Vec::new();
    b.deal(1, 10_000, false, false, false, &mut ev, &content);
    assert_eq!(b.units[1].hp, 0);
    assert!(ev.contains(&Ev::Down { target: 1 }));
}

#[test]
fn a_boss_changes_in_the_round_it_falls_below_the_mark() {
    let (content, _) = fixture();
    let mut b = boss_with(&content, vec![form(0.5)]);
    // Just above half: the hero's next hit brings it down past the mark.
    b.units[1].hp = 201;
    let mut inv = BTreeMap::new();
    for _ in 0..20 {
        let ev = b.resolve_round(&[(0, Command::Attack(1))], &content, &mut inv);
        if let Some(at) = ev.iter().position(|e| matches!(e, Ev::Transform { .. })) {
            assert!(
                matches!(ev[at - 1], Ev::Damage { target: 1, .. }),
                "right after the blow: {ev:?}"
            );
            assert_eq!(changes(&ev), vec![(1, 1)]);
            assert!(b.units[1].alive() && b.outcome.is_none());
            return;
        }
    }
    panic!("the boss never changed");
}

#[test]
fn a_guard_takes_the_share_of_a_blow_the_formulas_say() {
    let (mut content, _) = fixture();
    for (mult, lost) in [(0.5, 50), (0.2, 20)] {
        content.formulas.defend_mult = mult;
        let mut b = boss_with(&content, Vec::new());
        b.units[1].defending = true;
        let hp = b.units[1].hp;
        b.deal(1, 100, false, false, false, &mut Vec::new(), &content);
        assert_eq!(hp - b.units[1].hp, lost, "defend_mult {mult}");
    }
}

#[test]
fn a_blow_past_two_marks_brings_one_form_at_a_time() {
    let (content, _) = fixture();
    let mut b = boss_with(&content, vec![form(0.5), form(0.25)]);
    let mut ev = Vec::new();
    // From 400 to 50: below both 200 and 100.
    b.deal(1, 350, false, false, false, &mut ev, &content);
    b.change_forms(&mut ev);
    assert_eq!(changes(&ev), vec![(1, 1)]);
    assert_eq!(b.units[1].sprite, "blob_0.5");
    // The next form comes after the next action.
    let ev = b.resolve_round(&[(0, Command::Defend)], &content, &mut BTreeMap::new());
    let at = ev
        .iter()
        .position(|e| matches!(e, Ev::Transform { .. }))
        .unwrap();
    assert!(matches!(ev[at - 1], Ev::Act { .. }), "{ev:?}");
    assert_eq!(changes(&ev), vec![(1, 2)]);
    assert_eq!(
        (b.units[1].form, b.units[1].sprite.as_str()),
        (2, "blob_0.25")
    );
    assert!(b.units[1].phases.is_empty());
}

#[test]
fn how_many_actions_a_boss_takes() {
    let (content, _) = fixture();
    // No forms: twice a round below 40%, as before.
    let mut b = boss_with(&content, Vec::new());
    b.units[1].hp = 170;
    assert_eq!(b.units[1].actions_this_round(), 1);
    b.units[1].hp = 150;
    assert_eq!(b.units[1].actions_this_round(), 2);
    // With forms: what the form says, once at first.
    let mut p = form(0.2);
    p.actions_per_round = 3;
    let mut b = boss_with(&content, vec![p]);
    b.units[1].hp = 100;
    assert_eq!(b.units[1].actions_this_round(), 1);
    b.units[1].hp = 70;
    b.change_forms(&mut Vec::new());
    assert_eq!(b.units[1].actions_this_round(), 3);
}

/// The hero and a second member against the test boss, which steals commands. The boss is
/// unit 2.
fn thief(content: &Content) -> Battle {
    let mut def = content.enemy("boss").clone();
    def.adaptive = false;
    def.steals_commands = true;
    let h = hero(content);
    let mut second = Unit::from_character(&h, content, &BTreeSet::new());
    second.id = "mira".into();
    second.name = "Mira".into();
    let party = vec![Unit::from_character(&h, content, &BTreeSet::new()), second];
    Battle::new(party, &[&def], Rng::new(5))
}

#[test]
fn a_thief_takes_a_command_each_round_the_leader_gets_theirs_back_the_others_never() {
    let (c, _) = fixture();
    let mut b = thief(&c);
    let hero = b.units[0].name.clone();
    let mut hero_had = None;
    let mut mira_lost = 0;
    for round in 0..40 {
        let said = b.steal_commands();
        let (last, before) = said.split_last().expect("a command is taken every round");
        assert!(last.contains("steals the"), "round {round}: {said:?}");
        // What the hero lost the round before comes back first, said once per command.
        match hero_had {
            Some(cmd) => assert_eq!(
                before,
                [format!("{hero} remembers the {} command!", Cmd::name(cmd))]
            ),
            None => assert!(before.is_empty(), "{said:?}"),
        }
        let hero_taken = b.taken.get(&0).cloned().unwrap_or_default();
        assert!(hero_taken.len() <= 1, "the hero loses one at a time");
        hero_had = hero_taken.first().copied();
        let mira = b.taken.get(&1).cloned().unwrap_or_default();
        assert!(mira.len() >= mira_lost, "Mira gets nothing back");
        mira_lost = mira.len();
        for u in [0, 1] {
            assert!(
                b.allowed(u, Cmd::Fight) || b.allowed(u, Cmd::Defend),
                "always a useful move left"
            );
        }
    }
    assert_eq!(mira_lost, 3, "in the end Mira keeps a single command");
}

#[test]
fn a_taken_command_does_nothing_and_without_a_thief_nothing_is_taken() {
    let (c, _) = fixture();
    let mut b = thief(&c);
    b.taken.entry(1).or_default().insert(Cmd::Fight);
    let mut inv = BTreeMap::new();
    let ev = b.resolve_round(
        &[(0, Command::Defend), (1, Command::Attack(2))],
        &c,
        &mut inv,
    );
    assert!(
        !ev.iter().any(|e| matches!(e, Ev::Act { actor: 1, .. })),
        "{ev:?}"
    );

    // A downed member loses nothing; with the thief down, nobody does.
    let mut b = thief(&c);
    b.units[1].hp = 0;
    for _ in 0..10 {
        b.steal_commands();
        assert!(!b.taken.contains_key(&1));
    }
    let mut b = thief(&c);
    b.units[2].hp = 0;
    assert!(b.steal_commands().is_empty());
    assert!(b.taken.is_empty());
    let mut b = boss_with(&c, Vec::new());
    assert!(b.steal_commands().is_empty());
}

/// The hero against a blob that snatches gold; the party has `gold`. The blob is unit 1.
fn snatcher(gold: u32) -> (Content, Battle) {
    let (mut c, _) = fixture();
    let mut sk = c.skill("bash").clone();
    sk.id = "snatch".into();
    sk.mp = 0;
    sk.kind = SkillKind::StealGold;
    c.skills.insert("snatch".into(), sk);
    let mut b = battle(&c, &["blob"], 4);
    b.purse = gold;
    (c, b)
}

fn snatch(c: &Content, b: &mut Battle) -> Vec<Ev> {
    let mut ev = Vec::new();
    let cmd = Command::Skill("snatch".into(), Aim::One(0));
    b.perform(1, &cmd, c, &mut BTreeMap::new(), &mut ev);
    ev
}

#[test]
fn a_thief_snatches_3_to_8_gold_never_more_than_the_party_has() {
    // Enough for 200 of the most it takes.
    let (c, mut b) = snatcher(2000);
    let mut seen = BTreeSet::new();
    for _ in 0..200 {
        let before = b.units[1].pocket;
        snatch(&c, &mut b);
        seen.insert(b.units[1].pocket - before);
    }
    assert_eq!(seen, (3..=8).collect(), "from 3 to 8 each time");
    assert_eq!(b.purse + b.units[1].pocket, 2000);

    let (c, mut b) = snatcher(2);
    let ev = snatch(&c, &mut b);
    assert_eq!((b.purse, b.units[1].pocket), (0, 2), "all there was");
    assert!(
        ev.contains(&Ev::Note("Blob snatches 2 gold!".into())),
        "{ev:?}"
    );
    let ev = snatch(&c, &mut b);
    assert_eq!(b.units[1].pocket, 2);
    assert!(
        ev.contains(&Ev::Note("Blob finds no gold to take.".into())),
        "{ev:?}"
    );
}

#[test]
fn gold_a_thief_runs_off_with_is_lost_and_comes_back_if_it_is_beaten() {
    let (c, mut b) = snatcher(50);
    snatch(&c, &mut b);
    let took = b.units[1].pocket;
    assert!(took > 0);
    assert_eq!(
        (b.gold_carried_off(), b.gold_recovered()),
        (took, 0),
        "still holding it"
    );
    b.units[1].hp = 0;
    assert_eq!(
        (b.gold_carried_off(), b.gold_recovered()),
        (0, took),
        "beaten"
    );

    let (c, mut b) = snatcher(50);
    snatch(&c, &mut b);
    let took = b.units[1].pocket;
    let mut ev = Vec::new();
    b.perform(1, &Command::Escape, &c, &mut BTreeMap::new(), &mut ev);
    assert!(
        ev.contains(&Ev::Note(format!("Blob got away with {took} gold."))),
        "{ev:?}"
    );
    assert_eq!(
        (b.gold_carried_off(), b.gold_recovered()),
        (took, 0),
        "gone"
    );
}

/// The hero against the test boss, with a form for when it is alone, and `cubs` blobs at its
/// side. Everyone only braces. The boss is unit 1, the blobs from 2.
fn with_cubs(content: &Content, cubs: usize) -> Battle {
    let mut p = form(0.0);
    p.alone = true;
    p.sprite = String::new();
    p.say = Some("It howls!".into());
    p.attack = Some(40);
    p.defense = Some(4);
    let brace = vec![EnemyAction {
        skill: "defend".into(),
        weight: 1.0,
    }];
    let mut boss = content.enemy("boss").clone();
    boss.adaptive = false;
    boss.actions = brace.clone();
    boss.phases = vec![p];
    let mut cub = content.enemy("blob").clone();
    cub.actions = brace;
    let mut foes = vec![&boss];
    foes.extend(std::iter::repeat_n(&cub, cubs));
    let party = vec![Unit::from_character(
        &hero(content),
        content,
        &BTreeSet::new(),
    )];
    Battle::new(party, &foes, Rng::new(3))
}

fn a_quiet_round(b: &mut Battle, content: &Content) -> Vec<Ev> {
    b.resolve_round(&[(0, Command::Defend)], content, &mut BTreeMap::new())
}

#[test]
fn a_form_for_when_it_is_alone_waits_for_the_last_companion_to_fall() {
    let (c, _) = fixture();
    let mut b = with_cubs(&c, 2);
    let sprite = b.units[1].sprite.clone();
    assert!(changes(&a_quiet_round(&mut b, &c)).is_empty());
    b.units[2].hp = 0;
    assert!(
        changes(&a_quiet_round(&mut b, &c)).is_empty(),
        "one of the two is still up"
    );
    assert_eq!((b.units[1].attack, b.units[1].defense), (14, 10));

    b.units[1].statuses.insert(Status::Poison, 9);
    b.units[1].stages.insert(BuffStat::Defense, (-1, 9));
    b.units[3].hp = 0;
    let ev = a_quiet_round(&mut b, &c);
    assert_eq!(changes(&ev), vec![(1, 1)]);
    assert!(
        ev.iter()
            .any(|e| matches!(e, Ev::Transform { say: Some(s), .. } if s == "It howls!")),
        "{ev:?}"
    );
    let u = &b.units[1];
    assert_eq!((u.attack, u.defense), (40, 4));
    assert_eq!(u.sprite, sprite, "the same art");
    assert!(
        u.has(Status::Poison) && u.stage(BuffStat::Defense) == -1,
        "without new art it keeps what it had on it"
    );
    for _ in 0..3 {
        assert!(changes(&a_quiet_round(&mut b, &c)).is_empty(), "only once");
    }
}

#[test]
fn a_companion_who_ran_off_leaves_it_alone_too_and_alone_from_the_start_it_begins_at_once() {
    let (c, _) = fixture();
    let mut b = with_cubs(&c, 1);
    b.units[2].fled = true;
    assert_eq!(changes(&a_quiet_round(&mut b, &c)), vec![(1, 1)]);

    let mut b = with_cubs(&c, 0);
    let ev = a_quiet_round(&mut b, &c);
    let at = ev.iter().position(|e| matches!(e, Ev::Transform { .. }));
    let turn = ev.iter().position(|e| matches!(e, Ev::Turn { .. }));
    assert!(at.is_some() && at < turn, "before anyone moves: {ev:?}");
}

#[test]
fn it_dies_without_the_form_if_it_falls_first_or_together_with_the_last() {
    let (c, _) = fixture();
    let mut b = with_cubs(&c, 1);
    let mut ev = Vec::new();
    b.deal(1, 10_000, false, false, false, &mut ev, &c);
    b.change_forms(&mut ev);
    assert_eq!(b.units[1].hp, 0, "no last stand at 1 HP");
    assert!(ev.contains(&Ev::Down { target: 1 }));
    assert!(changes(&ev).is_empty());
    assert!(b.units[2].alive() && b.outcome.is_none());

    // One blow for everybody, boss and last companion.
    let mut b = with_cubs(&c, 1);
    b.units[0].attack = 100_000;
    b.units[0].mp = 99;
    let mut ev = Vec::new();
    for _ in 0..20 {
        let cmd = Command::Skill("cleave".into(), Aim::AllEnemies);
        b.units[1].hp = b.units[1].hp.min(1);
        b.units[2].hp = b.units[2].hp.min(1);
        ev.clear();
        let mut both = b.clone();
        both.perform(0, &cmd, &c, &mut BTreeMap::new(), &mut ev);
        b.rng = both.rng.clone();
        // A miss on either: throw again.
        if both.units[1].hp == 0 && both.units[2].hp == 0 {
            both.change_forms(&mut ev);
            both.check_end(&mut ev);
            assert!(changes(&ev).is_empty(), "{ev:?}");
            assert_eq!(both.outcome, Some(Outcome::Won));
            return;
        }
    }
    panic!("the blow never took both");
}

#[test]
fn a_form_by_health_and_one_for_when_it_is_alone_do_not_wait_for_each_other() {
    let (c, _) = fixture();
    let mut b = with_cubs(&c, 1);
    b.units[1].phases.push(form(0.5));
    let mut ev = Vec::new();
    b.deal(1, 10_000, false, false, false, &mut ev, &c);
    b.change_forms(&mut ev);
    assert_eq!(b.units[1].hp, 1, "a form by its health still holds it up");
    assert_eq!(b.units[1].sprite, "blob_0.5");
    assert_eq!(b.units[1].phases.len(), 1, "the other still waits");
}
