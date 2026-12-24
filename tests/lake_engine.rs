//! What a lake town asks of the maps and the clock: groups of tiles changed by one condition
//! (`[[patch_sets]]`), flags that clear by themselves after a while (`set:flag:12h`,
//! `set:flag:1d`), waiting for a part of the day (`wait:dusk`), and patches that follow the
//! hour (`time:dusk`), which already worked.

use code2quest::app::{App, Ctx, Session, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::content::script::{Action, Lasting, parse_action};
use code2quest::field::{Field, NpcInst};
use code2quest::game::{Character, Dir, GameState, GameTime};
use code2quest::input::Keymap;
use code2quest::persistence::Store;
use code2quest::render::Art;

/// Grass round a pond, with patch sets over the water: a low level that bares a sand rim
/// (its middle row has spaces, which leave the water), stones of a ford that show at dusk,
/// a high level written after the low one, and a plain patch that shows at night.
const POND: &str = r##"
id = "pond"
name = "Pond"
kind = "town"
region = "Test"
grid = '''
............
............
...~~~~~....
...~~~~~....
............
'''

[legend]
"." = "grass"
"~" = "water"

[[patches]]
at = [11, 0]
tile = "floor_stone"
when = ["time:night"]

[[patch_sets]]
id = "low"
when = ["flag:zz_low"]
at = [3, 2]
legend = { "s" = "sand" }
grid = '''
sssss
s   s
'''

[[patch_sets]]
id = "ford"
when = ["time:dusk"]
at = [3, 3]
legend = { "o" = "floor_stone" }
grid = '''
 o o
'''

[[patch_sets]]
id = "high"
when = ["flag:zz_high"]
at = [3, 2]
legend = { "~" = "water" }
grid = '''
~
'''
"##;

/// A town with more people placed in it than Thornwick, who never show.
fn big_town() -> String {
    let mut s = String::from(
        "id = \"bigtown\"\nname = \"Big Town\"\nkind = \"town\"\nregion = \"Test\"\n\
         grid = '''\n....\n....\n'''\n\n[legend]\n\".\" = \"grass\"\n",
    );
    for _ in 0..40 {
        s.push_str("\n[[npcs]]\nnpc = \"grunk\"\nat = [1, 1]\nwhen = [\"flag:zz_never\"]\n");
    }
    s
}

fn assets(pond: &str, extra: &[(&str, String)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.push(("data/maps/pond.toml".into(), pond.into()));
    for (p, t) in extra {
        files.push(((*p).into(), t.clone()));
    }
    Assets::from_files(files)
}

fn load(pond: &str, extra: &[(&str, String)]) -> (Art, Result<Content, Vec<String>>) {
    let a = assets(pond, extra);
    let art = Art::load(&a).expect("art loads");
    let c = Content::load(&a, &art);
    (art, c)
}

fn content() -> Content {
    match load(POND, &[]).1 {
        Ok(c) => c,
        Err(e) => panic!("{}", e.join("\n")),
    }
}

fn errors(pond: &str, extra: &[(&str, String)]) -> String {
    load(pond, extra).1.err().unwrap_or_default().join("\n")
}

fn app_with(extra: &[(&str, String)]) -> App {
    let (art, c) = load(POND, extra);
    let content = c.unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    demo::village(Ctx::new(art, content, settings, keys))
}

/// A game on the pond at `hour` on the first day, standing at `at`.
fn game(c: &Content, hour: u64, at: (i32, i32)) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.map = "pond".into();
    (g.x, g.y) = at;
    g.time = GameTime(hour * 60);
    g
}

fn tile(f: &Field, c: &Content, at: (i32, i32)) -> String {
    c.tile(f.tile(at.0, at.1).unwrap()).id.clone()
}

fn apply(g: &mut GameState, c: &Content, action: &str) {
    let reqs = g.apply_all(&[action.to_string()], c);
    assert!(reqs.is_empty(), "{action} asked for a screen");
}

// --- The actions -----------------------------------------------------------------------

#[test]
fn durations_and_waits_read_as_written() {
    let set_for = |text: &str| match parse_action(text) {
        Ok(Action::SetFor(f, l)) => Some((f, l)),
        _ => None,
    };
    assert_eq!(
        set_for("set:flooded:12h"),
        Some(("flooded".into(), Lasting::Hours(12)))
    );
    assert_eq!(
        set_for("set:flooded:1d"),
        Some(("flooded".into(), Lasting::Days(1)))
    );
    assert_eq!(set_for("set:x:72h"), Some(("x".into(), Lasting::Hours(72))));
    assert_eq!(set_for("set:x:30d"), Some(("x".into(), Lasting::Days(30))));
    assert_eq!(parse_action("set:x"), Ok(Action::Set("x".into())));
    for bad in [
        "set:x:0h",
        "set:x:73h",
        "set:x:31d",
        "set:x:3w",
        "set:x:h",
        "set:x:",
    ] {
        let e = parse_action(bad).unwrap_err();
        assert!(
            e.contains("a duration is 1h to 72h or 1d to 30d"),
            "{bad}: {e}"
        );
    }
    assert!(parse_action("set:x:1d:more").is_err());

    assert_eq!(parse_action("wait:dusk"), Ok(Action::Wait("dusk".into())));
    for p in ["dawn", "day", "night"] {
        assert_eq!(
            parse_action(&format!("wait:{p}")),
            Ok(Action::Wait(p.into()))
        );
    }
    for bad in ["wait", "wait:noon", "wait:dusk:2"] {
        let e = parse_action(bad).unwrap_err();
        assert!(
            e.contains("wait for dawn, day, dusk or night"),
            "{bad}: {e}"
        );
    }
}

#[test]
fn check_names_a_bad_duration_or_wait_in_the_data() {
    let scene = |action: &str| {
        format!(
            "[[scene]]\nid = \"zz_lake\"\nstart = \"a\"\n\n[scene.nodes.a]\n\
             say = [[\"Hm.\"]]\ndo = [\"{action}\"]\n"
        )
    };
    let e = errors(
        POND,
        &[("data/scenes/zz_lake.toml", scene("set:flooded:3w"))],
    );
    assert!(e.contains("a duration is 1h to 72h or 1d to 30d"), "{e}");
    let e = errors(POND, &[("data/scenes/zz_lake.toml", scene("wait:noon"))]);
    assert!(e.contains("wait for dawn, day, dusk or night"), "{e}");
    let ok = load(
        POND,
        &[(
            "data/scenes/zz_lake.toml",
            scene("set:flooded:1d\", \"set:shut:12h\", \"wait:dusk"),
        )],
    );
    assert!(ok.1.is_ok(), "{:?}", ok.1.err());
}

// --- Flags that clear ------------------------------------------------------------------

#[test]
fn a_flag_for_a_day_holds_until_the_next_dawn() {
    let c = content();
    let mut g = game(&c, 10, (0, 0));
    apply(&mut g, &c, "set:flooded:1d");
    assert!(g.flags.contains("flooded"));
    // Dawn of the next day: 05:00.
    let dawn = GameTime(24 * 60 + 5 * 60);
    g.time = GameTime(dawn.0 - 1);
    assert!(!g.flags_due());
    g.expire_flags();
    assert!(g.flags.contains("flooded"), "still the night before");
    g.time = dawn;
    assert!(g.flags_due());
    g.expire_flags();
    assert!(!g.flags.contains("flooded"));
    assert!(g.flag_expiry.is_empty());

    // Two days, from late at night: the second dawn after.
    let mut g = game(&c, 23, (0, 0));
    apply(&mut g, &c, "set:flooded:2d");
    assert_eq!(g.flag_expiry["flooded"], 2 * 24 * 60 + 5 * 60);
}

#[test]
fn a_flag_for_hours_clears_that_many_hours_later() {
    let c = content();
    let mut g = game(&c, 10, (0, 0));
    apply(&mut g, &c, "set:shut:12h");
    g.time = GameTime(22 * 60 - 1);
    g.expire_flags();
    assert!(g.flags.contains("shut"));
    g.time = GameTime(22 * 60);
    g.expire_flags();
    assert!(!g.flags.contains("shut"));
}

#[test]
fn set_and_clear_take_the_time_limit_away_and_a_new_duration_replaces_it() {
    let c = content();
    let mut g = game(&c, 10, (0, 0));
    apply(&mut g, &c, "set:a:2h");
    apply(&mut g, &c, "set:a");
    assert!(g.flag_expiry.is_empty(), "set for good");
    g.time = GameTime(30 * 24 * 60);
    g.expire_flags();
    assert!(g.flags.contains("a"));

    apply(&mut g, &c, "set:b:2h");
    apply(&mut g, &c, "clear:b");
    assert!(!g.flags.contains("b") && g.flag_expiry.is_empty());

    apply(&mut g, &c, "set:d:2h");
    apply(&mut g, &c, "set:d:5h");
    assert_eq!(g.flag_expiry["d"], g.time.0 + 5 * 60);
}

#[test]
fn a_night_at_the_inn_clears_a_flag_that_ran_out_meanwhile() {
    let c = content();
    let mut g = game(&c, 20, (0, 0));
    apply(&mut g, &c, "set:flooded:1d");
    apply(&mut g, &c, "wake:7");
    assert!(g.flags_due(), "woken after dawn");
    g.expire_flags();
    assert!(!g.flags.contains("flooded"));
}

#[test]
fn the_time_left_on_a_flag_is_saved_and_old_saves_have_none() {
    let c = content();
    let mut g = game(&c, 10, (0, 0));
    apply(&mut g, &c, "set:flooded:1d");
    apply(&mut g, &c, "set:shut:12h");
    let dir = std::env::temp_dir().join(format!("c2q-lake-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut store = Store::open(&dir).unwrap();
        store.save(1, &g, "Pond").unwrap();
        let back = store.load(1).unwrap().unwrap();
        assert_eq!(back.flag_expiry, g.flag_expiry);
        assert!(back.flags.contains("flooded") && back.flags.contains("shut"));
    }
    let _ = std::fs::remove_dir_all(&dir);

    // A game written before flags could clear (the browser keeps whole games as JSON).
    let mut v = serde_json::to_value(&g).unwrap();
    v.as_object_mut().unwrap().remove("flag_expiry");
    let old: GameState = serde_json::from_value(v).unwrap();
    assert!(old.flag_expiry.is_empty());
}

#[test]
fn on_the_map_a_flag_that_runs_out_takes_its_patches_with_it() {
    let mut app = app_with(&[]);
    app.warp("pond", 0, 0);
    let content = app.ctx.content.clone();
    let s = app.session.as_mut().unwrap();
    s.g.time = GameTime(10 * 60);
    apply(&mut s.g, &content, "set:zz_low:2h");
    s.field.refresh(&s.g, &content);
    assert_eq!(tile(&s.field, &content, (3, 2)), "sand");
    s.g.time = GameTime(12 * 60);
    app.tick();
    let s = app.session.as_ref().unwrap();
    assert!(!s.g.flags.contains("zz_low"));
    assert_eq!(tile(&s.field, &content, (3, 2)), "water");
}

#[test]
fn a_game_loaded_after_its_flag_ran_out_starts_without_it() {
    let c = content();
    let mut g = game(&c, 10, (0, 0));
    apply(&mut g, &c, "set:zz_low:2h");
    g.time = GameTime(13 * 60);
    let s = Session::new(g, &c);
    assert!(!s.g.flags.contains("zz_low"));
    assert_eq!(tile(&s.field, &c, (3, 2)), "water");
}

// --- Waiting ---------------------------------------------------------------------------

#[test]
fn wait_goes_to_the_next_start_of_that_part_of_the_day() {
    let c = content();
    let at = |day: u64, h: u64, m: u64| GameTime((day - 1) * 24 * 60 + h * 60 + m);
    let cases = [
        (at(1, 10, 0), "dusk", at(1, 18, 0)),
        (at(1, 18, 30), "dusk", at(2, 18, 0)),
        (at(1, 18, 0), "dusk", at(2, 18, 0)),
        (at(1, 22, 0), "dawn", at(2, 5, 0)),
        (at(1, 3, 0), "dawn", at(1, 5, 0)),
        (at(1, 10, 0), "night", at(1, 20, 0)),
        (at(1, 19, 0), "day", at(2, 7, 0)),
    ];
    for (from, phase, to) in cases {
        let mut g = game(&c, 0, (0, 0));
        g.time = from;
        apply(&mut g, &c, &format!("wait:{phase}"));
        assert_eq!(g.time, to, "wait:{phase} from {from:?}");
        assert_eq!(g.time.phase().label(), phase);
    }
}

#[test]
fn waiting_past_the_end_of_a_flag_clears_it() {
    let c = content();
    let mut g = game(&c, 10, (0, 0));
    apply(&mut g, &c, "set:shut:2h");
    apply(&mut g, &c, "wait:dusk");
    assert!(g.flags_due());
    g.expire_flags();
    assert!(!g.flags.contains("shut"));
}

// --- Patch sets ------------------------------------------------------------------------

#[test]
fn a_patch_set_lays_its_grid_over_the_map_and_spaces_leave_it() {
    let c = content();
    let g = game(&c, 10, (0, 0));
    let f = Field::enter("pond", &g, &c);
    assert_eq!(tile(&f, &c, (3, 2)), "water", "flag not set");
    let mut g = g;
    g.flags.insert("zz_low".into());
    let f = Field::enter("pond", &g, &c);
    for x in 3..=7 {
        assert_eq!(tile(&f, &c, (x, 2)), "sand", "({x}, 2)");
    }
    assert_eq!(tile(&f, &c, (3, 3)), "sand");
    assert_eq!(tile(&f, &c, (7, 3)), "sand");
    for x in 4..=6 {
        assert_eq!(tile(&f, &c, (x, 3)), "water", "a space leaves ({x}, 3)");
    }
    assert_eq!(tile(&f, &c, (8, 2)), "grass", "outside the grid");
    assert_eq!(f.sets_on, vec!["low".to_string()]);
}

#[test]
fn where_two_sets_hold_the_later_one_wins() {
    let c = content();
    let mut g = game(&c, 10, (0, 0));
    g.flags.insert("zz_low".into());
    g.flags.insert("zz_high".into());
    let f = Field::enter("pond", &g, &c);
    assert_eq!(tile(&f, &c, (3, 2)), "water", "high comes after low");
    assert_eq!(tile(&f, &c, (4, 2)), "sand", "high leaves the rest");
}

#[test]
fn patches_and_patch_sets_follow_the_hour() {
    let c = content();
    for (hour, ford, night) in [(10, false, false), (18, true, false), (19, true, false)]
        .into_iter()
        .chain([(20, false, true), (23, false, true), (6, false, false)])
    {
        let g = game(&c, hour, (0, 0));
        let f = Field::enter("pond", &g, &c);
        let stone = |at| tile(&f, &c, at) == "floor_stone";
        assert_eq!(stone((4, 3)) && stone((6, 3)), ford, "ford at {hour}:00");
        assert_eq!(
            tile(&f, &c, (5, 3)),
            "water",
            "between the stones at {hour}:00"
        );
        assert_eq!(stone((11, 0)), night, "the plain patch at {hour}:00");
    }
}

#[test]
fn at_the_end_of_dusk_the_stones_stay_under_the_party_until_it_steps_off() {
    let c = content();
    let mut g = game(&c, 19, (4, 3));
    let mut f = Field::enter("pond", &g, &c);
    assert_eq!(tile(&f, &c, (4, 3)), "floor_stone");
    // The clock turns to night with the party on a stone.
    let was = g.clone();
    g.time = GameTime(20 * 60);
    f.change_phase(&was, &g, &c);
    assert_eq!(
        tile(&f, &c, (4, 3)),
        "floor_stone",
        "not from under their feet"
    );
    assert_eq!(tile(&f, &c, (6, 3)), "floor_stone", "the whole set stays");
    assert!(f.sets_held(&g, &c));
    // Still on it at the next refresh: it stays.
    f.refresh(&g, &c);
    assert_eq!(tile(&f, &c, (4, 3)), "floor_stone");
    // A step off, onto the grass: gone.
    (g.x, g.y) = (4, 4);
    f.refresh(&g, &c);
    assert_eq!(tile(&f, &c, (4, 3)), "water");
    assert!(!f.sets_held(&g, &c));
}

#[test]
fn the_step_off_the_stones_takes_them_away_in_play() {
    let mut app = app_with(&[]);
    app.warp("pond", 4, 4);
    let content = app.ctx.content.clone();
    {
        let s = app.session.as_mut().unwrap();
        s.g.time = GameTime(19 * 60 + 59);
        s.field.refresh(&s.g, &content);
        // On the first stone at the last minute of dusk.
        (s.g.x, s.g.y) = (4, 3);
        s.field.refresh(&s.g, &content);
        s.g.time = GameTime(20 * 60);
    }
    for _ in 0..5 {
        app.tick();
    }
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.time.phase().label(), "night");
    assert_eq!(tile(&s.field, &content, (4, 3)), "floor_stone");
    app.press(code2quest::input::Act::Down);
    for _ in 0..30 {
        app.tick();
    }
    let s = app.session.as_ref().unwrap();
    assert_eq!((s.g.x, s.g.y), (4, 4), "stepped off");
    assert_eq!(tile(&s.field, &content, (4, 3)), "water");
}

#[test]
fn a_game_saved_on_the_stones_and_loaded_at_night_starts_on_dry_ground() {
    let c = content();
    let g = game(&c, 22, (4, 3));
    let s = Session::new(g, &c);
    assert_eq!((s.g.x, s.g.y), (4, 4), "the nearest cell to stand on");
    // On the map's own ground nothing moves, even where it cannot be walked.
    let g = game(&c, 22, (5, 0));
    let s = Session::new(g, &c);
    assert_eq!((s.g.x, s.g.y), (5, 0));
}

#[test]
fn someone_whose_way_goes_under_water_finds_another_way() {
    let c = content();
    let mut g = game(&c, 10, (11, 4));
    g.flags.insert("zz_low".into());
    let mut f = Field::enter("pond", &g, &c);
    f.npcs.clear();
    f.npcs.push(NpcInst {
        npc: "pell".into(),
        x: 2,
        y: 2,
        home: (8, 2),
        wander: 0,
        facing: Dir::Right,
        cooldown: 0,
        step_anim: 0,
        goal: None,
        rest: Dir::Down,
        asleep: false,
        fallen: false,
        route: (3..=8).map(|x| (x, 2)).collect(),
        leaving: false,
        bed: false,
        stuck: 0,
        behind: false,
    });
    // The water rises over the sand before they set off.
    g.flags.remove("zz_low");
    let npcs = f.npcs.clone();
    f.refresh(&g, &c);
    f.npcs = npcs;
    assert_eq!(tile(&f, &c, (3, 2)), "water");
    let mut rng = code2quest::rng::Rng::new(3);
    for _ in 0..2000 {
        f.tick_npcs(&mut rng, &[], &c);
        let n = &f.npcs[0];
        let here = c.tile(f.tile(n.x, n.y).unwrap());
        assert!(here.walk, "on {} at ({}, {})", here.id, n.x, n.y);
        if (n.x, n.y) == (8, 2) && n.route.is_empty() {
            return;
        }
    }
    panic!("never got there: {:?}", (f.npcs[0].x, f.npcs[0].y));
}

#[test]
fn check_finds_each_broken_patch_set() {
    let with = |set: &str| format!("{POND}\n{set}");
    let cases = [
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = [\"flag:x\"]\nat = [0, 0]\nlegend = { \"s\" = \"sand\", \"g\" = \"grass\" }\ngrid = '''\ns\n'''",
            "patch set a: legend key 'g' unused",
        ),
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = [\"flag:x\"]\nat = [0, 0]\nlegend = { \"s\" = \"sand\" }\ngrid = '''\nsx\n'''",
            "patch set a: 'x' is not in its legend",
        ),
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = [\"flag:x\"]\nat = [10, 4]\nlegend = { \"s\" = \"sand\" }\ngrid = '''\nsss\n'''",
            "patch set a: the grid goes outside the map",
        ),
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = [\"flag:x\"]\nat = [0, 0]\nlegend = { \"s\" = \"zz_nothing\" }\ngrid = '''\ns\n'''",
            "patch set a: legend tile zz_nothing unknown",
        ),
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = [\"flag:x\"]\nat = [0, 0]\nlegend = { \"ss\" = \"sand\" }\ngrid = '''\ns\n'''",
            "patch set a: legend key \"ss\" must be one character",
        ),
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = [\"flag:x\"]\nat = [0, 0]\nlegend = { \" \" = \"sand\" }\ngrid = '''\ns\n'''",
            "patch set a: a space leaves the map as it is; it has no tile",
        ),
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = []\nat = [0, 0]\nlegend = { \"s\" = \"sand\" }\ngrid = '''\ns\n'''",
            "map pond: patch set a has no when",
        ),
        (
            "[[patch_sets]]\nid = \"low\"\nwhen = [\"flag:x\"]\nat = [0, 0]\nlegend = { \"s\" = \"sand\" }\ngrid = '''\ns\n'''",
            "map pond: patch set low is there twice",
        ),
        (
            "[[patch_sets]]\nid = \"a\"\nwhen = [\"flug:x\"]\nat = [0, 0]\nlegend = { \"s\" = \"sand\" }\ngrid = '''\ns\n'''",
            "map pond: patch set a: bad condition",
        ),
    ];
    for (set, want) in cases {
        let e = errors(&with(set), &[]);
        assert!(e.contains(want), "want {want:?} in:\n{e}");
    }
    // A row of spaces in the middle keeps the rows under it in place.
    let c = match load(
        &with(
            "[[patch_sets]]\nid = \"gap\"\nwhen = [\"flag:zz_gap\"]\nat = [0, 0]\nlegend = { \"s\" = \"sand\" }\ngrid = '''\ns\n \ns\n'''",
        ),
        &[],
    )
    .1
    {
        Ok(c) => c,
        Err(e) => panic!("{}", e.join("\n")),
    };
    let mut g = game(&c, 10, (11, 4));
    g.flags.insert("zz_gap".into());
    let f = Field::enter("pond", &g, &c);
    assert_eq!(tile(&f, &c, (0, 0)), "sand");
    assert_eq!(tile(&f, &c, (0, 1)), "grass");
    assert_eq!(tile(&f, &c, (0, 2)), "sand");
}

// --- The demo's village ------------------------------------------------------------------

#[test]
fn the_demo_village_is_thornwick_even_beside_a_town_with_more_people() {
    let app = app_with(&[("data/maps/bigtown.toml", big_town())]);
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.map, "thornwick");
}
