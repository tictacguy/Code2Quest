//! The game's own monsters: the five new beasts of the Vale and when they are out, the fifteen
//! rare forms and the bosses' second forms, as the data has them.

use code2quest::content::{Content, EnemyDef, TimeWindow};
use code2quest::field::{Field, rare_forms};
use code2quest::game::{Character, GameState, GameTime};
use std::collections::BTreeSet;

fn content() -> Content {
    let a = code2quest::assets::Assets::embedded();
    let art = code2quest::render::Art::load(&a).unwrap();
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

const NEW: [(&str, TimeWindow); 5] = [
    ("hushmoth", TimeWindow::Night),
    ("peat_hound", TimeWindow::Night),
    ("strawjack", TimeWindow::Day),
    ("flintback", TimeWindow::Day),
    ("cliffkite", TimeWindow::Day),
];

const RARE: [&str; 15] = [
    "bramblehog",
    "gnawer",
    "copperbeak",
    "gloomcap",
    "mire_wisp",
    "thornwolf",
    "mudscrap",
    "rust_sentinel",
    "inkling",
    "burrowtusk",
    "stiltwader",
    "mossback",
    "crag_ram",
    "barkstag",
    "greymane",
];

/// Every table whose groups can bring `id`.
fn tables_with<'c>(c: &'c Content, id: &str) -> Vec<&'c str> {
    c.encounters
        .values()
        .filter(|t| t.groups.iter().any(|g| g.enemies.iter().any(|e| e == id)))
        .map(|t| t.id.as_str())
        .collect()
}

#[test]
fn the_new_beasts_come_out_at_their_hour_in_groups_of_their_own_hour() {
    let c = content();
    for (id, when) in NEW {
        assert_eq!(c.enemy(id).window(), Some(when), "{id}");
        assert!(!tables_with(&c, id).is_empty(), "{id} is met somewhere");
    }
    assert_eq!(c.enemy("mire_wisp").window(), Some(TimeWindow::Night));
    assert!(
        !c.enemy("mire_wisp").night_only,
        "mire_wisp now says time = night"
    );
    // The two night beasts never share a group with something out by day, so their groups
    // do come at night.
    for t in c.encounters.values() {
        for g in &t.groups {
            let night = g
                .enemies
                .iter()
                .any(|e| ["hushmoth", "peat_hound"].contains(&e.as_str()));
            if night {
                assert!(
                    g.enemies.iter().all(|e| c.enemy(e).out(true)),
                    "{}: {:?} has something that is not out at night",
                    t.id,
                    g.enemies
                );
            }
        }
    }
}

fn game(c: &Content, map: &str, at: (i32, i32), hour: u64) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(7, hero, c);
    g.map = map.into();
    (g.x, g.y) = at;
    g.time = GameTime(24 * 60 + hour * 60);
    g
}

/// The enemies met in `rolls` battles on the Vale cells of `table` at `hour`.
fn met(c: &Content, table: &str, hour: u64, rolls: usize) -> BTreeSet<String> {
    let f = Field::enter("vale", &game(c, "vale", (0, 0), hour), c);
    let at = (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .find(|&(x, y)| {
            f.table(c, x, y).is_some_and(|t| t.id == table)
                && f.tile(x, y).is_some_and(|t| c.tile(t).encounter > 0.0)
                && f.walkable(x, y, c, &game(c, "vale", (x, y), hour))
        })
        .unwrap_or_else(|| panic!("no cell of {table}"));
    let mut g = game(c, "vale", at, hour);
    let mut seen = BTreeSet::new();
    let mut battles = 0;
    while battles < rolls {
        if let Some(group) = f.roll_encounter(&mut g, c) {
            seen.extend(group);
            battles += 1;
        }
        g.steps += 1;
    }
    seen
}

#[test]
fn real_battles_bring_the_night_beasts_only_at_night() {
    let c = content();
    for (table, beast) in [("vale_marsh", "peat_hound"), ("vale_heath", "hushmoth")] {
        let night = met(&c, table, 23, 300);
        let day = met(&c, table, 12, 300);
        assert!(
            night.contains(beast),
            "{beast} at night in {table}: {night:?}"
        );
        assert!(!day.contains(beast), "{beast} by day in {table}: {day:?}");
    }
    let day = met(&c, "vale_pasture", 12, 300);
    assert!(day.contains("cliffkite"), "{day:?}");
    assert!(!met(&c, "vale_pasture", 23, 300).contains("cliffkite"));
}

#[test]
fn every_rare_form_is_its_base_made_stronger_and_can_be_met() {
    let c = content();
    let rares: Vec<&EnemyDef> = c.enemies.values().filter(|e| e.rare_of.is_some()).collect();
    assert_eq!(rares.len(), RARE.len());
    for base_id in RARE {
        let base = c.enemy(base_id);
        let rare = c.rare_form(base_id).unwrap_or_else(|| panic!("{base_id}"));
        assert_eq!(rare.id, format!("{base_id}_rare"));
        assert!(!base.boss);
        assert!(
            rare.rare_chance > 0.0 && rare.rare_chance <= 0.25,
            "{}",
            rare.id
        );
        assert!(rare.level > base.level, "{}", rare.id);
        assert!(rare.hp > base.hp && rare.xp > base.xp && rare.gold > base.gold);
        for (r, b) in [
            (rare.attack, base.attack),
            (rare.defense, base.defense),
            (rare.magic, base.magic),
            (rare.spirit, base.spirit),
            (rare.speed, base.speed),
        ] {
            assert!(r >= b, "{}: {r} < {b}", rare.id);
        }
        assert_eq!(
            rare.window(),
            base.window(),
            "{} keeps its base's hour",
            rare.id
        );
        assert!(
            !tables_with(&c, base_id).is_empty(),
            "{base_id} is met somewhere"
        );
        assert!(
            tables_with(&c, &rare.id).is_empty(),
            "{} only by chance",
            rare.id
        );
    }
    assert_eq!(c.rare_form("greymane").unwrap().rare_chance, 0.1);
}

#[test]
fn a_battle_has_at_most_one_rare_form_about_as_often_as_the_data_says() {
    let c = content();
    let n = 20_000u64;
    for base in ["bramblehog", "rust_sentinel", "greymane"] {
        let chance = c.rare_form(base).unwrap().rare_chance;
        let mut rare = 0;
        for step in 0..n {
            let got = rare_forms(vec![base.into(), base.into()], 11, step, &c);
            let count = got.iter().filter(|e| e.ends_with("_rare")).count();
            assert!(count <= 1, "{got:?}");
            rare += count;
        }
        // Two tries a battle, stopping at the first.
        let expected = 1.0 - (1.0 - chance).powi(2);
        let share = rare as f64 / n as f64;
        assert!(
            (share - expected).abs() < 0.01,
            "{base}: {share} against {expected}"
        );
    }
}

#[test]
fn each_story_boss_changes_form_below_two_fifths_of_its_health_and_acts_twice() {
    let c = content();
    for id in ["mudscrap_king", "archive_warden", "rootmother"] {
        let b = c.enemy(id);
        assert_eq!(b.phases.len(), 1, "{id}: one later form, no third");
        let p = &b.phases[0];
        assert_eq!(p.below, 0.4, "{id}: where the old rule doubled its actions");
        assert_eq!(p.sprite, format!("{id}_p2"));
        assert_eq!(p.actions_per_round, 2);
        assert_eq!(p.heal, 0.0, "{id}: no health back");
        assert!(p.say.is_some() && p.name.is_some());
    }
    let skills = |id: &str| -> Vec<String> {
        c.enemy(id).phases[0]
            .actions
            .iter()
            .map(|a| a.skill.clone())
            .collect()
    };
    assert!(!skills("mudscrap_king").contains(&"kings_rally".into()));
    assert!(skills("mudscrap_king").contains(&"pot_hurl".into()));
    assert!(!skills("archive_warden").contains(&"tablet_quake".into()));
    assert!(skills("archive_warden").contains(&"codex_storm".into()));
    assert!(!skills("rootmother").contains(&"sap_mend".into()));
}
