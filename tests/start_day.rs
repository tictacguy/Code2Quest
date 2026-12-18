//! The story may begin on any day of the calendar (`minute` in `data/start.toml`). The world
//! must not live through the days before it when the game starts.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::Art;
use code2quest::render::term::{Caps, ColorMode};

/// Day 1 of Bloom, the second season, at 05:00.
const BLOOM_1: u32 = 28 * 1440 + 300;

fn app(minute: u32) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).unwrap();
    let mut content = Content::load(&a, &art).unwrap();
    content.start.minute = minute;
    let caps = Caps {
        color: ColorMode::TrueColor,
        unicode: true,
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, caps, Settings::default(), keys))
}

#[test]
fn a_game_that_starts_in_bloom_does_not_live_through_the_days_before() {
    let mut app = app(BLOOM_1);
    let g = demo::demo_game(&app.ctx);
    assert_eq!(
        (g.time.day(), g.time.season(), g.time.weekday()),
        (29, "Bloom", "Firstday")
    );
    assert_eq!(g.world.day, 28, "the world is ready for the first day");
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.world.day, 29, "the starting day ran");
    assert!(s.g.world.events.is_empty(), "{:?}", s.g.world.events);
    assert!(
        !s.log.iter().any(|l| l.starts_with("News:")),
        "no news on the first frame: {:?}",
        s.log
    );
}

#[test]
fn the_first_day_of_the_calendar_starts_as_before() {
    let g = demo::demo_game(&app(300).ctx);
    assert_eq!((g.time.day(), g.world.day), (1, 0));
}
