//! The travelling merchants: where their tents stand and when they move, the way into a camp
//! and back out, what the save keeps, cheaper buying after dark, battles at night by map, and
//! what `--check` refuses in `data/nomads.toml`. The merchants roam a small test map here,
//! so the distances are exact; their sprites and the tent are stand-ins.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::content::nomads::{dist, half_day};
use code2quest::field::{Field, SIGHT, Step};
use code2quest::game::{Character, Dir, GameState, GameTime, NomadVisit};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

const W: i32 = 100;
const H: i32 = 40;

/// Grass all over, and two doors to Thornwick on the left.
fn wild() -> String {
    let row = ".".repeat(W as usize);
    let grid: Vec<String> = (0..H).map(|_| row.clone()).collect();
    format!(
        r#"id = "zz_wild"
name = "Test Wilds"
kind = "overworld"
region = "Test"
grid = """
{}
"""

[legend]
"." = "grass"

[[warps]]
at = [5, 5]
to = "thornwick"
pos = [45, 57]

[[warps]]
at = [5, 34]
to = "thornwick"
pos = [45, 57]
"#,
        grid.join("\n")
    )
}

fn camp(id: &str) -> String {
    let row = ".".repeat(12);
    let grid: Vec<String> = (0..10).map(|_| row.clone()).collect();
    format!(
        r#"id = "{id}"
name = "Test Camp"
kind = "town"
region = "Test"
grid = """
{}
"""

[legend]
"." = "grass"
"#,
        grid.join("\n")
    )
}

const PLAINS: [(i32, i32); 3] = [(30, 10), (70, 10), (90, 30)];
const FOREST: [(i32, i32); 2] = [(50, 30), (30, 30)];

fn nomads(spots: &str) -> String {
    format!(
        r#"map = "zz_wild"
apart = 40
town_apart = 20
ground = ["grass"]

[[merchant]]
id = "zz_nomad_a"
[[merchant]]
id = "zz_nomad_b"

[[camp]]
biome = "plains"
map = "zz_camp_plains"
keeper = [6, 4]
facing = "down"
entry = [6, 8]

[[camp]]
biome = "forest"
map = "zz_camp_forest"
keeper = [5, 3]
entry = [5, 8]
{spots}"#
    )
}

fn spots_toml(groups: &[(&str, &[(i32, i32)])]) -> String {
    groups
        .iter()
        .map(|(biome, at)| {
            let at: Vec<String> = at.iter().map(|(x, y)| format!("[{x}, {y}]")).collect();
            format!(
                "\n[[spots]]\nbiome = \"{biome}\"\nat = [{}]\n",
                at.join(", ")
            )
        })
        .collect()
}

fn good_spots() -> String {
    spots_toml(&[("plains", &PLAINS), ("forest", &FOREST)])
}

const NPCS: &str = r#"
[[npc]]
id = "zz_nomad_a"
name = "Test Trader"
sprite = "gran"
species = "Human"
age = 50
occupation = "Trader"
faction = "thornwick"
talk = [{ node = "hi" }]

[npc.nodes.hi]
say = [["Wares from far away."]]

[[npc]]
id = "zz_nomad_b"
name = "Other Trader"
sprite = "gran"
species = "Human"
age = 40
occupation = "Trader"
talk = [{ node = "hi" }]

[npc.nodes.hi]
say = [["More wares."]]
"#;

const SHOPS: &str = r#"
[[shop]]
id = "zz_nomad_a"
name = "Test Stall"
keeper = "zz_nomad_a"
items = ["herb"]
night_discount = 0.3

[[shop]]
id = "zz_nomad_b"
name = "Other Stall"
keeper = "zz_nomad_b"
items = ["herb"]
"#;

const TENT: &str = r#"
[[tile]]
id = "ow_nomad_tent"
sprite = "ow_village"
walk = true
encounter = 0
glyph = "A"
color = "gold"
layer = "object"
"#;

/// The Vale's file with `night_encounters = 1.6`, in place of its own value if it has one.
fn night_encounters(vale: &str) -> String {
    let lines: Vec<&str> = vale
        .lines()
        .filter(|l| !l.starts_with("night_encounters"))
        .collect();
    lines.join("\n").replacen(
        "encounters = \"vale\"\n",
        "encounters = \"vale\"\nnight_encounters = 1.6\n",
        1,
    ) + "\n"
}

/// The game's files with the test merchants laid over them; `edit` may change any file.
fn assets(nomads_toml: &str, edit: impl Fn(&str, String) -> String) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = match p {
                // The game's own tent once the art has it, else a stand-in.
                "data/tiles.toml" if t.contains("id = \"ow_nomad_tent\"") => t.to_string(),
                "data/tiles.toml" => format!("{t}{TENT}"),
                "data/shops.toml" => format!("{t}{SHOPS}"),
                // The Vale has battles at night 1.6 times as often, whatever its file says.
                "data/maps/vale.toml" => night_encounters(t),
                _ => t.to_string(),
            };
            (p.to_string(), edit(p, t))
        })
        .collect();
    for (p, t) in [
        ("data/maps/zz_wild.toml", wild()),
        ("data/maps/zz_camp_plains.toml", camp("zz_camp_plains")),
        ("data/maps/zz_camp_forest.toml", camp("zz_camp_forest")),
        ("data/npcs/zz_nomads.toml", NPCS.to_string()),
        ("data/nomads.toml", nomads_toml.to_string()),
    ] {
        files.push((p.to_string(), edit(p, t)));
    }
    Assets::from_files(files)
}

fn load_with(
    nomads_toml: &str,
    edit: impl Fn(&str, String) -> String,
) -> Result<Content, Vec<String>> {
    let a = assets(nomads_toml, edit);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art)
}

fn content() -> Content {
    load_with(&nomads(&good_spots()), |_, t| t).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// The errors `--check` gives for these spots, with everything else as in `content`.
fn errors(spots: &str) -> Vec<String> {
    errors_with(&nomads(spots), |_, t| t)
}

fn errors_with(nomads_toml: &str, edit: impl Fn(&str, String) -> String) -> Vec<String> {
    match load_with(nomads_toml, edit) {
        Ok(_) => Vec::new(),
        Err(e) => e,
    }
}

fn has(errors: &[String], text: &str) -> bool {
    errors.iter().any(|e| e.contains(text))
}

/// Minutes from the start at this day (from 1) and hour.
fn at(day: u64, hour: u64) -> u64 {
    (day - 1) * 24 * 60 + hour * 60
}

fn game(c: &Content, seed: u64, map: &str, pos: (i32, i32), minutes: u64) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(seed, hero, c);
    g.map = map.into();
    (g.x, g.y) = pos;
    g.time = GameTime(minutes);
    g
}

fn spots(c: &Content) -> Vec<(i32, i32)> {
    c.nomads
        .as_ref()
        .unwrap()
        .all_spots()
        .iter()
        .map(|s| s.at)
        .collect()
}

/// Where the two merchants are in half day `k`.
fn where_at(c: &Content, seed: u64, k: u64) -> ((i32, i32), (i32, i32)) {
    let (a, b) = c.nomads.as_ref().unwrap().tents(seed, k).unwrap();
    let s = spots(c);
    (s[a], s[b])
}

/// The tents a map shows, as (merchant, cell).
fn shown(f: &Field) -> Vec<(String, (i32, i32))> {
    f.tents
        .iter()
        .flatten()
        .map(|t| (t.merchant.clone(), t.at))
        .collect()
}

/// A cell of the test map with none of the spots in sight.
fn out_of_sight(c: &Content) -> (i32, i32) {
    let s = spots(c);
    (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .find(|&(x, y)| {
            s.iter()
                .all(|&(sx, sy)| (sx - x).abs() > SIGHT.0 || (sy - y).abs() > SIGHT.1)
        })
        .expect("a cell out of sight of every spot")
}

#[test]
fn the_same_seed_and_hour_give_the_same_tents_and_they_move_at_dawn_and_dusk() {
    let c = content();
    let n = c.nomads.as_ref().unwrap();
    for seed in [1, 7, 42] {
        assert_eq!(n.tents(seed, 9), n.tents(seed, 9));
        let f = |m: u64| {
            shown(&Field::enter(
                "zz_wild",
                &game(&c, seed, "zz_wild", (0, 0), m),
                &c,
            ))
        };
        assert_eq!(f(at(3, 9)), f(at(3, 16)), "all day in one place");
        assert_ne!(f(at(3, 17)), f(at(3, 18)), "moved at dusk");
        assert_eq!(f(at(3, 18)), f(at(4, 4)), "all night in one place");
        assert_ne!(f(at(4, 4)), f(at(4, 5)), "moved at dawn");
    }
    assert_eq!(
        half_day(at(1, 2)),
        0,
        "before the first dawn it is the first half day"
    );
}

#[test]
fn the_two_are_always_far_apart_and_both_move_every_half_day() {
    let c = content();
    for seed in [3, 11] {
        let mut was = where_at(&c, seed, 0);
        assert!(dist(was.0, was.1) >= 40.0);
        for k in 1..500 {
            let now = where_at(&c, seed, k);
            assert!(dist(now.0, now.1) >= 40.0, "half day {k}: {now:?}");
            assert!(now.0 != was.0 && now.1 != was.1, "half day {k}: both move");
            was = now;
        }
    }
}

#[test]
fn a_game_loaded_halfway_shows_the_tents_of_one_played_up_to_there() {
    let c = content();
    let mut g = game(&c, 5, "zz_wild", out_of_sight(&c), at(1, 6));
    let mut played = Field::enter("zz_wild", &g, &c);
    for day in 1..=40 {
        for hour in [6, 19] {
            g.time = GameTime(at(day, hour));
            played.refresh(&g, &c);
            let loaded = Field::enter("zz_wild", &g, &c);
            assert_eq!(shown(&played), shown(&loaded), "day {day} at {hour}");
        }
    }
}

#[test]
fn a_tent_in_sight_stays_until_the_hero_walks_away_and_the_map_entered_again_is_up_to_date() {
    let c = content();
    let seed = 9;
    let (a, _) = where_at(&c, seed, 4);
    let (a_next, _) = where_at(&c, seed, 5);
    // Beside the first merchant's tent in the morning of day 3, until night falls.
    let mut g = game(&c, seed, "zz_wild", (a.0, a.1 + 1), at(3, 10));
    let mut f = Field::enter("zz_wild", &g, &c);
    assert_eq!(f.tent_at(a.0, a.1).unwrap().merchant, "zz_nomad_a");
    g.time = GameTime(at(3, 19));
    f.refresh(&g, &c);
    assert!(
        f.tent_at(a.0, a.1).is_some(),
        "it does not vanish before the hero's eyes"
    );
    assert!(!f.move_tents(&g, &c), "nor on the next step");
    // Away from both its places, it goes.
    (g.x, g.y) = out_of_sight(&c);
    assert!(f.move_tents(&g, &c));
    assert!(f.tent_at(a.0, a.1).is_none());
    assert_eq!(
        f.tent_at(a_next.0, a_next.1).unwrap().merchant,
        "zz_nomad_a"
    );
    // Coming back onto the map, everything is where it is pitched now.
    g.time = GameTime(at(5, 12));
    (g.x, g.y) = (a.0, a.1 + 1);
    let back = Field::enter("zz_wild", &g, &c);
    let now = where_at(&c, seed, half_day(g.time.0));
    assert_eq!(
        shown(&back),
        vec![("zz_nomad_a".into(), now.0), ("zz_nomad_b".into(), now.1)]
    );
}

fn app(c: Content, g: GameState) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).unwrap();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        effects: false,
        text_speed: "instant".into(),
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art, c, settings, keys));
    let _ = demo::demo_game(&app.ctx);
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
    app
}

/// Take one step and let it end.
fn step(app: &mut App, act: Act) {
    app.session.as_mut().unwrap().banner = None;
    app.press(act);
    for _ in 0..60 {
        app.tick();
        if app.session.as_ref().unwrap().walk.is_none() {
            break;
        }
    }
}

#[test]
fn into_a_tent_is_the_right_camp_with_the_right_merchant_and_any_edge_leads_back_below_it() {
    let c = content();
    let seed = 2;
    let (_, b) = where_at(&c, seed, 2);
    let biome = c
        .nomads
        .as_ref()
        .unwrap()
        .all_spots()
        .into_iter()
        .find(|s| s.at == b)
        .unwrap()
        .biome;
    let (map, entry, keeper) = if biome == "plains" {
        ("zz_camp_plains", (6, 8), (6, 4))
    } else {
        ("zz_camp_forest", (5, 8), (5, 3))
    };
    for (act, dir) in [
        (Act::Down, Dir::Down),
        (Act::Up, Dir::Up),
        (Act::Left, Dir::Left),
        (Act::Right, Dir::Right),
    ] {
        let g = game(&c, seed, "zz_wild", (b.0, b.1 + 1), at(2, 8));
        let mut app = app(c.clone(), g);
        step(&mut app, Act::Up);
        let s = app.session.as_ref().unwrap();
        assert_eq!((s.g.map.as_str(), s.g.x, s.g.y), (map, entry.0, entry.1));
        assert_eq!(
            s.g.nomad_visit,
            Some(NomadVisit {
                merchant: "zz_nomad_b".into(),
                k: 2
            })
        );
        let keepers: Vec<_> = s
            .field
            .npcs
            .iter()
            .map(|n| (n.npc.as_str(), (n.x, n.y)))
            .collect();
        assert_eq!(
            keepers,
            vec![("zz_nomad_b", keeper)],
            "only the merchant of that tent"
        );
        // A half day goes by in the camp; then out by an edge.
        let s = app.session.as_mut().unwrap();
        s.g.time = GameTime(at(2, 20));
        let edge = match dir {
            Dir::Down => (entry.0, 9),
            Dir::Up => (entry.0, 0),
            Dir::Left => (0, entry.1),
            Dir::Right => (11, entry.1),
        };
        (s.g.x, s.g.y) = edge;
        assert!(matches!(s.field.step(&s.g, dir, &c), Step::Exit(..)));
        step(&mut app, act);
        let s = app.session.as_ref().unwrap();
        assert_eq!(
            (s.g.map.as_str(), s.g.x, s.g.y),
            ("zz_wild", b.0, b.1 + 1),
            "out by {dir:?}: below the tent it went in by"
        );
        assert_eq!(
            s.field.tent_at(b.0, b.1).unwrap().merchant,
            "zz_nomad_b",
            "still there"
        );
        assert_eq!(s.g.nomad_visit, None, "the visit is over");
    }
}

#[test]
fn a_game_saved_in_a_camp_loads_there_with_its_merchant() {
    let c = content();
    let mut g = game(&c, 4, "zz_camp_forest", (5, 7), at(6, 9));
    g.nomad_visit = Some(NomadVisit {
        merchant: "zz_nomad_a".into(),
        k: 9,
    });
    let mut store = code2quest::persistence::Store::memory().unwrap();
    store.save(1, &g, "Test Camp").unwrap();
    let back = store.load(1).unwrap().unwrap();
    assert_eq!(back.nomad_visit, g.nomad_visit);
    let f = Field::enter("zz_camp_forest", &back, &c);
    let keepers: Vec<_> = f
        .npcs
        .iter()
        .map(|n| (n.npc.as_str(), (n.x, n.y)))
        .collect();
    assert_eq!(keepers, vec![("zz_nomad_a", (5, 3))]);
    // Out of it: below where that merchant's tent stood in half day 9.
    let (a, _) = where_at(&c, 4, 9);
    let mut out = back.clone();
    (out.x, out.y) = (5, 9);
    match f.step(&out, Dir::Down, &c) {
        Step::Exit(m, x, y) => assert_eq!((m.as_str(), x, y), ("zz_wild", a.0, a.1 + 1)),
        _ => panic!("no way out of the camp"),
    }
}

#[test]
fn buying_after_dark_is_cheaper_on_top_of_the_faction_and_selling_is_not() {
    let c = content();
    let mut g = game(&c, 1, "zz_wild", (0, 0), at(2, 12));
    if let Some(st) = g.world.factions.get_mut("thornwick") {
        st.standing = 20;
    }
    let day = g.shop_prices("zz_nomad_a", &c);
    assert!(day.buy < 1.0, "the faction's regard counts: {day:?}");
    for hour in [18, 19, 23, 3] {
        g.time = GameTime(at(3, hour));
        let night = g.shop_prices("zz_nomad_a", &c);
        assert!(
            (night.buy - day.buy * 0.7).abs() < 1e-9,
            "{hour}:00 {night:?}"
        );
        assert_eq!(night.sell, day.sell);
    }
    for hour in [5, 6, 7, 17] {
        g.time = GameTime(at(3, hour));
        assert_eq!(g.shop_prices("zz_nomad_a", &c), day, "{hour}:00");
    }
    g.time = GameTime(at(3, 22));
    let other = g.shop_prices("zz_nomad_b", &c);
    g.time = GameTime(at(3, 12));
    assert_eq!(
        other,
        g.shop_prices("zz_nomad_b", &c),
        "no discount, no change"
    );
}

/// How much the encounter meter rises in one step on a grass tile of `map` with battles.
fn meter_step(c: &Content, map: &str, hour: u64) -> f64 {
    let m = c.map(map);
    let f = Field::enter(map, &game(c, 1, map, (0, 0), at(2, hour)), c);
    let at_cell = (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .find(|&(x, y)| {
            f.table(c, x, y).is_some() && f.tile(x, y).is_some_and(|t| c.tile(t).id == "grass")
        })
        .expect("grass with battles");
    let mut g = game(c, 1, map, at_cell, at(2, hour));
    g.encounter_meter = 0.0;
    f.roll_encounter(&mut g, c);
    g.encounter_meter
}

#[test]
fn battles_at_night_follow_the_map_and_default_to_one_and_three_tenths() {
    let c = content();
    assert!(c.map("vale").def.night_encounters == Some(1.6));
    let vale = meter_step(&c, "vale", 23) / meter_step(&c, "vale", 12);
    assert!((vale - 1.6).abs() < 1e-9, "the Vale: {vale}");
    let (other, _) = c
        .maps
        .iter()
        .find(|(id, m)| {
            *id != "vale"
                && m.def.encounters.is_some()
                && m.def.night_encounters.is_none()
                && m.def.generator.is_none()
                && m.tiles.iter().any(|&t| c.tile(t).id == "grass")
        })
        .expect("another map with battles on grass");
    let rate = meter_step(&c, other, 23) / meter_step(&c, other, 12);
    assert!((rate - 1.3).abs() < 1e-9, "{other}: {rate}");
    // Dusk is not night.
    let dusk = meter_step(&c, "vale", 19) / meter_step(&c, "vale", 12);
    assert!((dusk - 1.0).abs() < 1e-9);
}

#[test]
fn the_check_refuses_spots_too_near_a_town_by_its_nearest_door() {
    // Thornwick's doors are at (5, 5) and (5, 34).
    let base = [("plains", &PLAINS[..]), ("forest", &FOREST[..])];
    let with = |extra: (i32, i32)| {
        let mut plains = PLAINS.to_vec();
        plains.push(extra);
        errors(&spots_toml(&[("plains", &plains), base[1]]))
    };
    let e = with((24, 5));
    assert!(
        has(
            &e,
            "spot (24, 5): 19 tiles from town thornwick (town_apart 20)"
        ),
        "{e:?}"
    );
    let e = with((25, 5));
    assert!(!has(&e, "spot (25, 5):"), "20 tiles is far enough: {e:?}");
    // Rounded down: 19.9 tiles is 19.
    let e = with((24, 11));
    assert!(
        has(&e, "spot (24, 11): 19 tiles from town thornwick"),
        "{e:?}"
    );
    // Between the two doors, the nearer counts: 12 from (5, 34), 17 from (5, 5).
    let e = with((5, 22));
    assert!(
        has(&e, "spot (5, 22): 12 tiles from town thornwick"),
        "{e:?}"
    );
    assert!(errors(&spots_toml(&base)).is_empty());
}

#[test]
fn the_check_names_every_mistake_in_the_merchants_file() {
    let good = good_spots();
    let n = |text: &str| nomads(&good).replacen("map = \"zz_wild\"", text, 1);
    let cases: Vec<(Vec<String>, &str)> = vec![
        (
            errors_with(&n("map = \"zz_nowhere\""), |_, t| t),
            "nomads: map zz_nowhere unknown",
        ),
        (
            errors_with(
                &nomads(&good).replace("id = \"zz_nomad_b\"", "id = \"zz_nomad_c\""),
                |_, t| t,
            ),
            "merchant zz_nomad_c: no npc zz_nomad_c",
        ),
        (
            errors_with(
                &nomads(&good).replace("id = \"zz_nomad_b\"", "id = \"zz_nomad_c\""),
                |_, t| t,
            ),
            "merchant zz_nomad_c: no shop zz_nomad_c",
        ),
        (
            errors_with(&nomads(&good), |p, t| {
                if p == "data/maps/zz_camp_plains.toml" {
                    format!("{t}\n[[npcs]]\nnpc = \"zz_nomad_a\"\nat = [2, 2]\n")
                } else {
                    t
                }
            }),
            "merchant zz_nomad_a is placed on map zz_camp_plains; the camp places them",
        ),
        (
            errors_with(
                &nomads(&good).replace("[[merchant]]\nid = \"zz_nomad_b\"\n", ""),
                |_, t| t,
            ),
            "nomads: there must be 2 merchants, not 1",
        ),
        (
            errors(&spots_toml(&[
                ("plains", &PLAINS),
                ("forest", &FOREST),
                ("water", &[(60, 20)]),
            ])),
            "nomads: no camp for biome water",
        ),
        (
            errors_with(
                &nomads(&good).replace("map = \"zz_camp_forest\"", "map = \"zz_camp_lost\""),
                |_, t| t,
            ),
            "nomads: camp forest: map zz_camp_lost unknown",
        ),
        (
            errors_with(
                &nomads(&good).replace("keeper = [6, 4]", "keeper = [20, 4]"),
                |_, t| t,
            ),
            "nomads: camp plains: keeper (20, 4) is not a walkable cell of zz_camp_plains",
        ),
        (
            errors_with(
                &nomads(&good).replace("entry = [5, 8]", "entry = [5, 10]"),
                |_, t| t,
            ),
            "nomads: camp forest: entry (5, 10) is not a walkable cell of zz_camp_forest",
        ),
        (
            errors(&spots_toml(&[
                ("plains", &[(30, 10), (70, 10), (90, 30), (120, 10)]),
                ("forest", &FOREST),
            ])),
            "spot (120, 10): outside zz_wild",
        ),
        (
            errors_with(
                &nomads(&good).replace("ground = [\"grass\"]", "ground = [\"sand\"]"),
                |_, t| t,
            ),
            "spot (30, 10): tile grass is not one of ground",
        ),
        (
            errors_with(&nomads(&good), |p, t| {
                if p == "data/maps/zz_wild.toml" {
                    format!("{t}\n[[warps]]\nat = [70, 10]\nto = \"thornwick\"\npos = [45, 57]\n")
                } else {
                    t
                }
            }),
            "spot (70, 10): a warp is there",
        ),
        (
            errors_with(&nomads(&good), |p, t| {
                if p == "data/maps/zz_wild.toml" {
                    format!("{t}\n[[signs]]\nat = [90, 30]\ntext = [\"A sign.\"]\n")
                } else {
                    t
                }
            }),
            "spot (90, 30): a sign is there",
        ),
        (
            errors(&spots_toml(&[
                ("plains", &[(30, 10), (70, 10), (90, 39)]),
                ("forest", &FOREST),
            ])),
            "spot (90, 39): the cell below is not walkable",
        ),
        (
            errors(&spots_toml(&[
                ("plains", &[(30, 10), (70, 10), (90, 30), (60, 20)]),
                ("forest", &FOREST),
            ])),
            "spot (60, 20) has no other spot at least 40 tiles away",
        ),
        (
            errors_with(&nomads(&good), |p, t| {
                if p == "data/shops.toml" {
                    t.replace("night_discount = 0.3", "night_discount = 0.95")
                } else {
                    t
                }
            }),
            "shop zz_nomad_a: night_discount must be from 0 to 0.9",
        ),
        (
            errors_with(&nomads(&good), |p, t| {
                if p == "data/maps/vale.toml" {
                    t.replace("night_encounters = 1.6", "night_encounters = 5")
                } else {
                    t
                }
            }),
            "map vale: night_encounters must be from 0 to 4",
        ),
        (
            errors_with(&nomads(&good), |p, t| {
                if p == "data/tiles.toml" {
                    t.replace("id = \"ow_nomad_tent\"", "id = \"zz_not_a_tent\"")
                } else {
                    t
                }
            }),
            "nomads: no tile ow_nomad_tent for the tents",
        ),
    ];
    for (e, text) in cases {
        assert!(has(&e, text), "expected {text:?} in {e:#?}");
    }
}

/// With `when`, the merchants travel only once it holds: before, no tent stands anywhere.
#[test]
fn before_their_condition_holds_no_tent_stands() {
    let toml = format!("when = [\"flag:zz_roads_open\"]\n{}", nomads(&good_spots()));
    let c = load_with(&toml, |_, t| t).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let mut g = game(&c, 7, "zz_wild", out_of_sight(&c), at(2, 10));
    assert!(
        shown(&Field::enter("zz_wild", &g, &c)).is_empty(),
        "nobody yet"
    );
    g.flags.insert("zz_roads_open".into());
    assert_eq!(
        shown(&Field::enter("zz_wild", &g, &c)).len(),
        2,
        "both once it holds"
    );

    let bad = format!("when = [\"flagg:zz\"]\n{}", nomads(&good_spots()));
    assert!(
        errors_with(&bad, |_, t| t)
            .iter()
            .any(|e| e.starts_with("nomads: when: ")),
        "the condition is checked"
    );
}
