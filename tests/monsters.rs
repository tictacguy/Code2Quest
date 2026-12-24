//! Monsters by the hour, rare forms and the bosses' later forms: what the data may say, what
//! `--check` refuses, and how random battles pick them. The art here is test art; the real
//! sprites come with the content.

use code2quest::app::{App, BATTLE_FADE_OUT_FRAMES, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, EnemyPhase, TimeWindow};
use code2quest::field::{Field, rare_forms};
use code2quest::game::{Character, GameState, Request};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use std::collections::BTreeSet;

/// A test sprite: `w` by `h`, filled, with these frames.
fn sprite(name: &str, (w, h): (usize, usize), frames: &[&str]) -> String {
    let mut out = format!("sprite {name}\nsize {w} {h}\n");
    for f in frames {
        out.push_str(&format!("frame {f}\n"));
        for _ in 0..h {
            out.push_str(&"K".repeat(w));
            out.push('\n');
        }
    }
    out
}

const BEAST: &[&str] = &["idle_0", "idle_1", "act"];
const BOSS: &[&str] = &["idle_0", "idle_1", "act", "hit"];
const CHANGED: &[&str] = &[
    "idle_0",
    "idle_1",
    "act",
    "hit",
    "transform_0",
    "transform_1",
    "transform_2",
    "transform_3",
];

fn sprites() -> String {
    [
        sprite("zz_blob", (8, 8), BEAST),
        sprite("zz_blob_rare", (8, 8), BEAST),
        sprite("zz_small", (4, 4), BEAST),
        sprite("zz_bare", (8, 8), &["idle_0", "idle_1"]),
        sprite("zz_boss", (8, 8), BOSS),
        sprite("zz_boss_p2", (8, 8), CHANGED),
        sprite("zz_boss_p3", (8, 8), CHANGED),
        sprite("zz_boss_wide", (4, 4), CHANGED),
        sprite(
            "zz_boss_half",
            (8, 8),
            &["idle_0", "idle_1", "act", "transform_0"],
        ),
        sprite(
            "zz_boss_long",
            (8, 8),
            &[
                CHANGED,
                &[
                    "transform_4",
                    "transform_5",
                    "transform_6",
                    "transform_7",
                    "transform_8",
                ],
            ]
            .concat(),
        ),
    ]
    .concat()
}

/// A test enemy with plain numbers; the `key = value` lines of `extra` replace or add to
/// them, and anything from its first `[[` on (its phases) follows.
fn enemy(id: &str, sprite: &str, extra: &str) -> String {
    let (head, tail) = match extra.find("[[") {
        Some(i) => extra.split_at(i),
        None => (extra, ""),
    };
    let mut fields: Vec<(String, String)> = [
        ("id", format!("\"{id}\"")),
        ("name", format!("\"{id}\"")),
        ("sprite", format!("\"{sprite}\"")),
        ("level", "3".into()),
        ("hp", "30".into()),
        ("attack", "8".into()),
        ("defense", "5".into()),
        ("magic", "3".into()),
        ("spirit", "3".into()),
        ("speed", "6".into()),
        ("xp", "10".into()),
        ("gold", "5".into()),
        ("behavior", "\"aggressive\"".into()),
        ("species", "\"Test\"".into()),
        ("habitat", "\"Test\"".into()),
        ("description", "\"A test.\"".into()),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    for line in head.lines().filter(|l| !l.trim().is_empty()) {
        let (k, v) = line.split_once(" = ").expect("key = value");
        match fields.iter_mut().find(|(key, _)| key == k) {
            Some(f) => f.1 = v.to_string(),
            None => fields.push((k.to_string(), v.to_string())),
        }
    }
    let body: String = fields.iter().map(|(k, v)| format!("{k} = {v}\n")).collect();
    format!("\n[[enemy]]\n{body}{tail}\n")
}

/// The test bestiary that loads cleanly: beasts by day and by night, one with a rare form,
/// and a boss with a second form.
fn base() -> String {
    [
        enemy("zz_blob", "zz_blob", ""),
        enemy(
            "zz_blob_rare",
            "zz_blob_rare",
            "level = 4\nhp = 40\nxp = 25\nrare_of = \"zz_blob\"\nrare_chance = 0.04",
        ),
        enemy("zz_owl", "zz_blob", "night_only = true"),
        enemy("zz_moth", "zz_blob", "time = \"night\""),
        enemy("zz_lark", "zz_blob", "time = \"day\""),
        enemy(
            "zz_boss",
            "zz_boss",
            "boss = true\nhp = 100\n\n[[enemy.phase]]\nbelow = 0.5\nsprite = \"zz_boss_p2\"\nname = \"Boss Unbound\"\nactions_per_round = 2",
        ),
    ]
    .concat()
}

/// A table of the test beasts, one per group, and one group that mixes day and night.
const TABLE: &str = r#"

[[table]]
id = "zz_time"
steps = 10
groups = [
  { enemies = ["zz_blob"], weight = 1 },
  { enemies = ["zz_owl"], weight = 1 },
  { enemies = ["zz_moth"], weight = 1 },
  { enemies = ["zz_lark"], weight = 1 },
  { enemies = ["zz_lark", "zz_owl"], weight = 1 },
]
"#;

/// The whole Vale under one zone with the test table.
const ZONE: &str = r#"

[[zones]]
id = "zz_all"
name = "Test Field"
encounters = "zz_time"
area = [[0, 0, 255, 191]]
"#;

/// The real game with the test enemies, sprites and table laid over it.
fn assets(enemies: &str, table: &str) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = match p {
                "data/encounters.toml" => format!("{t}{table}"),
                // The Vale's own zones come last in its file: cut them off for the test one.
                "data/maps/vale.toml" => {
                    format!("{}{ZONE}", t.split("\n[[zones]]").next().unwrap())
                }
                _ => t.to_string(),
            };
            (p.to_string(), t)
        })
        .collect();
    files.push(("data/enemies/zz_test.toml".into(), enemies.into()));
    files.push(("assets/sprites/zz_test.sprite".into(), sprites()));
    Assets::from_files(files)
}

fn load_with(enemies: &str, table: &str) -> (Art, Result<Content, Vec<String>>) {
    let a = assets(enemies, table);
    let art = Art::load(&a).unwrap();
    let c = Content::load(&a, &art);
    (art, c)
}

fn content() -> Content {
    load_with(&base(), TABLE).1.unwrap()
}

fn game(c: &Content, at: (i32, i32), hour: u64) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.map = "vale".into();
    (g.x, g.y) = at;
    g.time.advance_to_hour(hour);
    g
}

/// A walkable tile of the Vale where battles can happen.
fn wild(c: &Content) -> (i32, i32) {
    let m = c.map("vale");
    (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .find(|&(x, y)| {
            c.walk_at(|x, y| m.tile_at(x, y), x, y)
                && c.tile(m.tile_at(x, y).unwrap()).encounter > 0.0
        })
        .unwrap()
}

/// The groups that came out of `rolls` rolls at `hour`, each as its enemies' ids.
fn groups_met(c: &Content, hour: u64, rolls: usize) -> BTreeSet<Vec<String>> {
    let mut g = game(c, wild(c), hour);
    let f = Field::enter("vale", &g, c);
    let mut seen = BTreeSet::new();
    for _ in 0..rolls {
        g.steps += 1;
        if let Some(e) = f.roll_encounter(&mut g, c) {
            seen.insert(e);
        }
    }
    seen
}

fn ids(groups: &[&[&str]]) -> BTreeSet<Vec<String>> {
    groups
        .iter()
        .map(|g| g.iter().map(|e| e.to_string()).collect())
        .collect()
}

#[test]
fn night_only_is_time_night() {
    let c = content();
    let (owl, moth, lark) = (
        &c.enemies["zz_owl"],
        &c.enemies["zz_moth"],
        &c.enemies["zz_lark"],
    );
    assert_eq!(owl.window(), Some(TimeWindow::Night));
    assert_eq!(owl.window(), moth.window());
    assert_eq!(lark.window(), Some(TimeWindow::Day));
    assert_eq!(c.enemies["zz_blob"].window(), None);
    for night in [false, true] {
        assert_eq!(owl.out(night), moth.out(night), "night {night}");
        assert_eq!(owl.out(night), night);
        assert_eq!(lark.out(night), !night);
        assert!(c.enemies["zz_blob"].out(night));
    }
}

#[test]
fn a_group_comes_only_when_all_of_it_is_out() {
    let c = content();
    // The rare form is rolled for too: count it as its base.
    let base = |set: BTreeSet<Vec<String>>| -> BTreeSet<Vec<String>> {
        set.into_iter()
            .map(|g| g.into_iter().map(|e| e.replace("_rare", "")).collect())
            .collect()
    };
    assert_eq!(
        base(groups_met(&c, 12, 4000)),
        ids(&[&["zz_blob"], &["zz_lark"]]),
        "by day"
    );
    // Dawn and dusk count as day.
    assert_eq!(
        base(groups_met(&c, 19, 4000)),
        ids(&[&["zz_blob"], &["zz_lark"]]),
        "at dusk"
    );
    assert_eq!(
        base(groups_met(&c, 23, 4000)),
        ids(&[&["zz_blob"], &["zz_owl"], &["zz_moth"]]),
        "by night"
    );
    // The level a table is meant for counts the groups that come by day.
    assert_eq!(c.encounters["zz_time"].level(&c.enemies), 3);
}

#[test]
fn rare_forms_come_about_as_often_as_their_chance_says() {
    let c = content();
    let rare = c.rare_form("zz_blob").unwrap();
    assert_eq!(rare.id, "zz_blob_rare");
    assert!(c.rare_form("zz_blob_rare").is_none());
    assert!(c.rare_form("zz_boss").is_none());
    let n = 50_000;
    let one = (0..n)
        .filter(|&step| rare_forms(vec!["zz_blob".into()], 7, step, &c)[0] == "zz_blob_rare")
        .count();
    // 4% of 50 000 is 2 000, give or take 44.
    assert!((1_850..=2_150).contains(&one), "{one} rare in {n}");
    // Three of a kind: each may turn, but never more than one in a battle.
    let mut turned = 0;
    for step in 0..n {
        let group = rare_forms(vec!["zz_blob".into(); 3], 7, step, &c);
        let rares = group.iter().filter(|e| *e == "zz_blob_rare").count();
        assert!(rares <= 1, "{group:?}");
        turned += rares;
    }
    // 1 - 0.96^3 is 11.5%.
    assert!((5_500..=6_000).contains(&turned), "{turned} rare in {n}");
    // The same seed and step give the same battle.
    for step in 0..100 {
        assert_eq!(
            rare_forms(vec!["zz_blob".into()], 7, step, &c),
            rare_forms(vec!["zz_blob".into()], 7, step, &c)
        );
    }
}

#[test]
fn the_rare_roll_leaves_the_main_dice_alone() {
    // The same game with and without a rare form for the blob: the same battles come at the
    // same steps, and the main random stream ends in the same state, so a game saved before
    // rare forms meets what it would have met.
    let with = content();
    let mut without = with.clone();
    without.enemies.remove("zz_blob_rare");
    let walk = |c: &Content| {
        let mut g = game(c, wild(c), 12);
        let f = Field::enter("vale", &g, c);
        let mut met = Vec::new();
        for _ in 0..3000 {
            g.steps += 1;
            met.push(f.roll_encounter(&mut g, c));
        }
        (met, g.rng)
    };
    let (a, rng_a) = walk(&with);
    let (b, rng_b) = walk(&without);
    assert_eq!(rng_a, rng_b);
    let rares = a
        .iter()
        .flatten()
        .flatten()
        .filter(|e| *e == "zz_blob_rare")
        .count();
    assert!(rares > 0, "some rare form came");
    let a: Vec<Option<Vec<String>>> = a
        .into_iter()
        .map(|m| m.map(|g| g.into_iter().map(|e| e.replace("_rare", "")).collect()))
        .collect();
    assert_eq!(a, b);
}

#[test]
fn story_battles_have_no_rare_forms() {
    let mut c = content();
    // Even when the rare form would come every time in the wild.
    c.enemies.get_mut("zz_blob_rare").unwrap().rare_chance = 1.0;
    assert_eq!(
        rare_forms(vec!["zz_blob".into()], 1, 1, &c),
        vec!["zz_blob_rare".to_string()]
    );
    let mut g = game(&c, wild(&c), 12);
    let out = g.apply_all(&["battle:zz_blob,zz_blob|zz_won".to_string()], &c);
    let Some(Request::Battle { enemies, .. }) = out.first() else {
        panic!("no battle: {out:?}");
    };
    assert_eq!(enemies, &vec!["zz_blob".to_string(); 2]);
    // And the battle that opens is fought against them as written.
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let art = load_with(&base(), TABLE).0;
    let mut app = App::new(Ctx::new(art, c.clone(), Settings::default(), keys));
    app.begin(g, None);
    let map = std::mem::take(&mut app.queue);
    app.stack.extend(map);
    app.start_battle(enemies.clone(), Some("zz_won".into()), None);
    for _ in 0..BATTLE_FADE_OUT_FRAMES {
        app.tick();
    }
    assert!(matches!(app.stack.last(), Some(Mode::Battle(_))));
    let seen = &app.session.as_ref().unwrap().g.bestiary;
    assert_eq!(seen["zz_blob"].seen, 2);
    assert!(!seen.contains_key("zz_blob_rare"));
}

#[test]
fn a_boss_phase_reads_from_the_data() {
    let c = content();
    let boss = &c.enemies["zz_boss"];
    assert_eq!(boss.phases.len(), 1);
    let p = &boss.phases[0];
    assert_eq!((p.below, p.sprite.as_str()), (0.5, "zz_boss_p2"));
    assert_eq!(p.name.as_deref(), Some("Boss Unbound"));
    assert_eq!((p.actions_per_round, p.heal), (2, 0.0));
    assert!(p.actions.is_empty() && p.attack.is_none() && p.weak.is_none());
    // The real bosses have theirs (see tests/monster_data.rs).
    assert_eq!(c.enemies["mudscrap_king"].phases.len(), 1);
}

/// What `--check` says of the test bestiary with `extra` added (and the table with
/// `table` added).
fn errors(extra: &str, table: &str) -> Vec<String> {
    load_with(&format!("{}{extra}", base()), &format!("{TABLE}{table}"))
        .1
        .err()
        .unwrap_or_default()
}

/// A boss with these phases.
fn boss_with(phases: &str) -> String {
    enemy(
        "zz_boss2",
        "zz_boss",
        &format!("boss = true\nhp = 100\n{phases}"),
    )
}

fn phase(below: f64, sprite: &str, more: &str) -> String {
    format!("\n[[enemy.phase]]\nbelow = {below}\nsprite = \"{sprite}\"\n{more}\n")
}

#[test]
fn check_finds_each_broken_rule() {
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "time and night_only",
            enemy("zz_a", "zz_blob", "time = \"night\"\nnight_only = true"),
            "",
            "enemy zz_a: time and night_only both set; keep time",
        ),
        (
            "a chance with no base",
            enemy("zz_a", "zz_blob", "rare_chance = 0.1"),
            "",
            "enemy zz_a: rare_chance without rare_of",
        ),
        (
            "too common",
            enemy("zz_a", "zz_blob", "rare_of = \"zz_owl\"\nrare_chance = 0.3"),
            "",
            "enemy zz_a: rare_chance is above 0 and at most 0.25",
        ),
        (
            "no chance at all",
            enemy("zz_a", "zz_blob", "rare_of = \"zz_owl\""),
            "",
            "enemy zz_a: rare_chance is above 0 and at most 0.25",
        ),
        (
            "an unknown base",
            enemy("zz_a", "zz_blob", "rare_of = \"nobody\"\nrare_chance = 0.1"),
            "",
            "enemy zz_a: rare_of names unknown enemy nobody",
        ),
        (
            "a boss's rare form",
            enemy(
                "zz_a",
                "zz_boss",
                "hp = 200\nrare_of = \"zz_boss\"\nrare_chance = 0.1",
            ),
            "",
            "enemy zz_a: bosses have no rare forms",
        ),
        (
            "a rare form of a rare form",
            enemy(
                "zz_a",
                "zz_blob",
                "level = 5\nhp = 50\nxp = 30\nrare_of = \"zz_blob_rare\"\nrare_chance = 0.1",
            ),
            "",
            "enemy zz_a: rare_of names zz_blob_rare, itself a rare form",
        ),
        (
            "two rare forms",
            enemy(
                "zz_a",
                "zz_blob",
                "rare_of = \"zz_blob\"\nrare_chance = 0.1",
            ),
            "",
            "enemy zz_blob has more than one rare form",
        ),
        (
            "weaker than its base",
            enemy(
                "zz_a",
                "zz_blob",
                "level = 2\nrare_of = \"zz_owl\"\nrare_chance = 0.1",
            ),
            "",
            "enemy zz_a: a rare form has at least the level, hp and xp of zz_owl",
        ),
        (
            "out at another hour",
            enemy(
                "zz_a",
                "zz_blob",
                "time = \"day\"\nrare_of = \"zz_owl\"\nrare_chance = 0.1",
            ),
            "",
            "enemy zz_a: a rare form is out when zz_owl is",
        ),
        (
            "art of another size",
            enemy(
                "zz_a",
                "zz_small",
                "rare_of = \"zz_owl\"\nrare_chance = 0.1",
            ),
            "",
            "enemy zz_a: sprite zz_small is 4x4, not 8x8 as zz_blob",
        ),
        (
            "art with fewer frames",
            enemy("zz_a", "zz_bare", "rare_of = \"zz_owl\"\nrare_chance = 0.1"),
            "",
            "enemy zz_a: sprite zz_bare has no frame act, as zz_blob has",
        ),
        (
            "a rare form in a table",
            String::new(),
            "\n[[table]]\nid = \"zz_t\"\nsteps = 10\ngroups = [{ enemies = [\"zz_blob_rare\"] }]\n",
            "encounters zz_t: zz_blob_rare is a rare form; it comes in place of its base",
        ),
        (
            "phases for a beast",
            enemy("zz_a", "zz_blob", &phase(0.5, "zz_boss_p2", "")),
            "",
            "enemy zz_a: only bosses have phases",
        ),
        (
            "a mark of 1",
            boss_with(&phase(1.0, "zz_boss_p2", "")),
            "",
            "enemy zz_boss2: phase 2: below is between 0 and 1, lower than the phase before",
        ),
        (
            "marks out of order",
            boss_with(&(phase(0.3, "zz_boss_p2", "") + &phase(0.5, "zz_boss_p3", ""))),
            "",
            "enemy zz_boss2: phase 3: below is between 0 and 1, lower than the phase before",
        ),
        (
            "below and alone",
            boss_with("\n[[enemy.phase]]\nbelow = 0.5\nalone = true\n"),
            "",
            "enemy zz_boss2: phase 2: below and alone both set; keep one",
        ),
        (
            "neither below nor alone",
            boss_with("\n[[enemy.phase]]\nattack = 9\n"),
            "",
            "enemy zz_boss2: phase 2: it needs below or alone",
        ),
        (
            "alone, in new art without its change",
            boss_with("\n[[enemy.phase]]\nalone = true\nsprite = \"zz_boss_half\"\n"),
            "",
            "enemy zz_boss2: phase 2: sprite zz_boss_half has no frame transform_1",
        ),
        (
            "four actions a round",
            boss_with(&phase(0.5, "zz_boss_p2", "actions_per_round = 4")),
            "",
            "enemy zz_boss2: phase 2: actions_per_round is 1, 2 or 3",
        ),
        (
            "healing past full",
            boss_with(&phase(0.5, "zz_boss_p2", "heal = 1.5")),
            "",
            "enemy zz_boss2: phase 2: heal is from 0 to 1",
        ),
        (
            "an unknown action",
            boss_with(&phase(
                0.5,
                "zz_boss_p2",
                "actions = [{ skill = \"nothing\" }]",
            )),
            "",
            "enemy zz_boss2: phase 2: unknown action nothing",
        ),
        (
            "no art",
            boss_with(&phase(0.5, "zz_nowhere", "")),
            "",
            "enemy zz_boss2: phase 2: no sprite zz_nowhere",
        ),
        (
            "art of another size",
            boss_with(&phase(0.5, "zz_boss_wide", "")),
            "",
            "enemy zz_boss2: phase 2: sprite zz_boss_wide is 4x4, not 8x8 as zz_boss",
        ),
        (
            "no hit frame",
            boss_with(&phase(0.5, "zz_boss_half", "")),
            "",
            "enemy zz_boss2: phase 2: sprite zz_boss_half has no frame hit",
        ),
        (
            "too short a change",
            boss_with(&phase(0.5, "zz_boss_half", "")),
            "",
            "enemy zz_boss2: phase 2: sprite zz_boss_half has no frame transform_1",
        ),
        (
            "too long a change",
            boss_with(&phase(0.5, "zz_boss_long", "")),
            "",
            "enemy zz_boss2: phase 2: sprite zz_boss_long has more than 8 transform frames",
        ),
    ];
    for (what, extra, table, want) in cases {
        let errs = errors(&extra, table);
        assert!(
            errs.iter().any(|e| e == want),
            "{what}: no {want:?} in {errs:?}"
        );
    }
}

#[test]
fn the_test_bestiary_is_clean() {
    assert_eq!(errors("", ""), Vec::<String>::new());
    // Three phases in order are fine.
    let three = boss_with(&(phase(0.5, "zz_boss_p2", "") + &phase(0.2, "zz_boss_p3", "")));
    assert_eq!(errors(&three, ""), Vec::<String>::new());
    // The same art, named or left out, needs no change to play.
    for art in ["", "sprite = \"zz_boss\"\n"] {
        let alone = boss_with(&format!(
            "\n[[enemy.phase]]\nalone = true\nattack = 9\n{art}"
        ));
        assert_eq!(errors(&alone, ""), Vec::<String>::new(), "{art:?}");
    }
}

/// The bestiary page as text, with the cursor `down` rows into its list.
fn bestiary_text(app: &mut App, down: usize) -> String {
    app.press(Act::Bestiary);
    for _ in 0..down {
        app.press(Act::Down);
    }
    let text = demo::text(&demo::render(app, 160, 45));
    app.press(Act::Cancel);
    text
}

#[test]
fn the_bestiary_shows_a_rare_form_once_met_after_its_base() {
    // The game's own gnawer_rare (Gilded Gnawer) and Skarrow's second form.
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let g = &mut app.session.as_mut().unwrap().g;
    g.bestiary.clear();
    g.saw_enemy("gnawer");
    g.saw_enemy("mudscrap_king");

    // Not met yet: not a word of it.
    let text = bestiary_text(&mut app, 0);
    assert!(text.contains("Gnawer"), "{text}");
    assert!(!text.contains("Gilded"), "{text}");
    // Met: right after its base, marked, and saying what it is a form of.
    let g = &mut app.session.as_mut().unwrap().g;
    g.saw_enemy("gnawer_rare");
    let text = bestiary_text(&mut app, 1);
    let (base, star) = (
        text.find("Gnawer").unwrap(),
        text.find("* Gilded Gnawer").unwrap(),
    );
    assert!(base < star, "{text}");
    assert!(text.contains("Rare form of Gnawer"), "{text}");

    // A boss's second form shows once it has been seen.
    let king = 2;
    let text = bestiary_text(&mut app, king);
    assert!(text.contains("Skarrow"), "{text}");
    assert!(!text.contains("Second form"), "{text}");
    let g = &mut app.session.as_mut().unwrap().g;
    g.bestiary.get_mut("mudscrap_king").unwrap().forms = 1;
    let text = bestiary_text(&mut app, king);
    assert!(text.contains("Second form: Kingless"), "{text}");
}

#[test]
fn a_bosss_whole_bestiary_entry_shows_at_96_and_128() {
    for side in [96, 128] {
        let mut app = demo::village(Ctx::boot(None).expect("content loads"));
        let palette = app.ctx.art.palette.clone();
        let name = format!("zz_boss_{side}");
        app.ctx
            .art
            .sprites
            .add_file("test", &sprite(&name, (side, side), BOSS), &palette)
            .unwrap();
        let king = app.ctx.content.enemies.get_mut("mudscrap_king").unwrap();
        king.sprite = name;
        king.phases = vec![
            toml::from_str::<EnemyPhase>("below = 0.5\nsprite = \"x\"\nname = \"Skarrow Unbound\"")
                .unwrap(),
        ];
        let content = app.ctx.content.clone();
        let g = &mut app.session.as_mut().unwrap().g;
        g.bestiary.clear();
        g.saw_enemy("mudscrap_king");
        g.record_defeat("mudscrap_king", "warren", &content);
        g.study_enemy("mudscrap_king", &content);
        g.bestiary.get_mut("mudscrap_king").unwrap().forms = 1;
        // At 1920x1080: every line of the entry, the last ones too.
        let text = bestiary_text(&mut app, 0);
        for line in [
            "Skarrow   Goblin",
            "Found in",
            "it glowed.",
            "Second form: Skarrow Unbound",
            "Weak to",
            "Eats The best of every sack",
            "Seen 1   Defeated 1",
        ] {
            assert!(text.contains(line), "{side}: no {line:?} in\n{text}");
        }
        // A small terminal: the description is cut short, the last lines still show.
        app.press(Act::Bestiary);
        let small = demo::text(&demo::render(&app, 100, 30));
        app.press(Act::Cancel);
        for line in ["Skarrow", "…", "Seen 1", "Defeated 1"] {
            assert!(
                small.contains(line),
                "{side}: no {line:?} at 100x30 in\n{small}"
            );
        }
    }
}
