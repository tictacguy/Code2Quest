//! What data/start.toml may hold back until the story is ready: the clock (`clock`, time
//! stands still until its condition holds) and the class's clothes (`outfits`, the plain
//! hero sprite until then). `wake:<hour>` ends a night: the next day, at that hour.

use code2quest::app::{App, Ctx, DAY_SECONDS, FPS, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, HERO_SPRITE};
use code2quest::game::GameTime;
use code2quest::input::Keymap;
use code2quest::render::Art;

/// Frames of one game hour on the map.
const HOUR: u64 = DAY_SECONDS * FPS / 24;

fn ctx(clock: &str, outfits: &str) -> Ctx {
    let a = Assets::embedded();
    let art = Art::load(&a).unwrap();
    let mut content = Content::load(&a, &art).unwrap();
    content.start.clock = clock.into();
    content.start.outfits = outfits.into();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    Ctx::new(art, content, Settings::default(), keys)
}

fn minutes(app: &App) -> u64 {
    app.session.as_ref().unwrap().g.time.0
}

fn ticks(app: &mut App, n: u64) {
    for _ in 0..n {
        app.tick();
    }
}

fn act(app: &mut App, actions: &[&str]) {
    let s = app.session.as_mut().unwrap();
    let actions: Vec<String> = actions.iter().map(|a| a.to_string()).collect();
    s.g.apply_all(&actions, &app.ctx.content);
}

#[test]
fn the_clock_stands_still_until_its_condition_holds() {
    let mut app = demo::village(ctx("flag:bedtime", ""));
    let t0 = minutes(&app);
    ticks(&mut app, 2 * HOUR);
    assert_eq!(minutes(&app), t0, "two hours on the map, and no time");
    act(&mut app, &["set:bedtime"]);
    ticks(&mut app, HOUR);
    assert_eq!(minutes(&app) - t0, 60, "an hour once it is bedtime");
    // With no condition the clock runs as it always has.
    let mut app = demo::village(ctx("", ""));
    let t0 = minutes(&app);
    ticks(&mut app, HOUR);
    assert_eq!(minutes(&app) - t0, 60);
}

#[test]
fn waking_is_the_next_day_at_the_hour_given() {
    let mut app = demo::village(ctx("", ""));
    // 05:00 on day 29, the first morning of Bloom, and 23:30 the same day.
    for start in [28 * 1440 + 300, 28 * 1440 + 23 * 60 + 30] {
        app.session.as_mut().unwrap().g.time = GameTime(start);
        act(&mut app, &["wake:6"]);
        let t = app.session.as_ref().unwrap().g.time;
        assert_eq!((t.day(), t.hour(), t.minute()), (30, 6, 0), "from {start}");
    }
}

#[test]
fn the_class_clothes_wait_for_their_condition() {
    let c = ctx("", "flag:grandpa_clothes");
    let g = demo::demo_game(&c);
    let class = c
        .content
        .class(&g.hero().class)
        .unwrap()
        .hero_sprite()
        .to_string();
    assert_ne!(
        class, HERO_SPRITE,
        "the demo hero's class has clothes of its own"
    );
    assert_eq!(g.hero().sprite, HERO_SPRITE, "plain clothes at the start");
    let mut app = App::new(c);
    app.begin(g, None);
    assert_eq!(
        app.session.as_ref().unwrap().g.hero().sprite,
        HERO_SPRITE,
        "still plain once the game begins"
    );
    act(&mut app, &["set:something_else"]);
    assert_eq!(app.session.as_ref().unwrap().g.hero().sprite, HERO_SPRITE);
    act(&mut app, &["set:grandpa_clothes"]);
    assert_eq!(app.session.as_ref().unwrap().g.hero().sprite, class);
    // With no condition, the class's clothes from the first frame.
    let c = ctx("", "");
    assert_eq!(demo::demo_game(&c).hero().sprite, class);
}

#[test]
fn check_reports_a_bad_condition_or_hour() {
    let edit = |from: &str, to: &str| {
        let files = Assets::embedded()
            .under("", "")
            .map(|(p, t)| {
                let t = match p {
                    "data/start.toml" => {
                        // In place of the start's own clock and outfits.
                        let t: String = t
                            .lines()
                            .filter(|l| !l.starts_with("clock =") && !l.starts_with("outfits ="))
                            .map(|l| format!("{l}\n"))
                            .collect();
                        format!("{t}\nclock = \"flag:\"\noutfits = \"quest:nowhere=done\"\n")
                    }
                    _ if p.starts_with("data/scenes/") => t.replacen(from, to, 1),
                    _ => t.to_string(),
                };
                (p.to_string(), t)
            })
            .collect::<Vec<(String, String)>>();
        let assets = Assets::from_files(files);
        let art = Art::load(&assets).unwrap();
        Content::load(&assets, &art).err().unwrap_or_default()
    };
    let errors = edit("do = [\"set:", "do = [\"wake:25\", \"set:");
    for want in [
        "start: clock: bad condition \"flag:\"",
        "start: outfits: unknown quest nowhere",
        "needs an hour from 0 to 23",
    ] {
        assert!(
            errors.iter().any(|e| e.contains(want)),
            "{want}: {errors:?}"
        );
    }
}
