//! Story spots: a map placement whose condition holds puts that NPC there, on every map and
//! whatever their schedule says. Placements without a condition still give way to the
//! schedule, as before.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{GameState, GameTime};
use code2quest::input::Keymap;
use code2quest::render::Art;

/// Elder Hal's schedule keeps him at home at dawn, by day and at night.
const AT_THE_WELL: &str = r#"
[[npcs]]
npc = "hal"
at = [49, 30]
when = ["flag:hal_at_well"]
"#;

/// A second story spot that holds together with the first one.
const BY_THE_DOOR: &str = r#"
[[npcs]]
npc = "hal"
at = [2, 2]
when = ["flag:hal_at_well"]
"#;

fn content(extra: &[(&str, &str)]) -> Content {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    for (path, text) in extra {
        let f = files.iter_mut().find(|(p, _)| p == path).unwrap();
        f.1.push_str(text);
    }
    let a = Assets::from_files(files);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art).expect("content loads")
}

/// A game at 10:00 on the first day, when Hal's schedule says he is at home.
fn game(content: Content) -> (App, GameState) {
    let art = Art::load(&Assets::embedded()).unwrap();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let app = App::new(Ctx::new(art, content, Settings::default(), keys));
    let mut g = demo::demo_game(&app.ctx);
    g.time = GameTime(10 * 60);
    (app, g)
}

/// Where Hal stands on a map, if he is there.
fn hal(app: &App, g: &GameState, map: &str) -> Option<(i32, i32)> {
    let f = Field::enter(map, g, &app.ctx.content);
    let mut found = f.npcs.iter().filter(|n| n.npc == "hal");
    let at = found.next().map(|n| n.home);
    assert!(found.next().is_none(), "Hal stands twice on {map}");
    at
}

#[test]
fn the_schedule_holds_until_the_story_spot_does() {
    let (app, mut g) = game(content(&[("data/maps/thornwick.toml", AT_THE_WELL)]));
    assert_eq!(
        hal(&app, &g, "hal_house"),
        Some((5, 3)),
        "at home, as scheduled"
    );
    assert_eq!(hal(&app, &g, "thornwick"), None);

    g.flags.insert("hal_at_well".into());
    assert_eq!(
        hal(&app, &g, "thornwick"),
        Some((49, 30)),
        "the story moves him"
    );
    assert_eq!(
        hal(&app, &g, "hal_house"),
        None,
        "and he is not at home too"
    );

    // At any time of day.
    g.time = GameTime(23 * 60);
    assert_eq!(hal(&app, &g, "thornwick"), Some((49, 30)));
    assert_eq!(hal(&app, &g, "hal_house"), None);
}

#[test]
fn two_story_spots_at_once_take_the_first_in_map_order() {
    let (app, mut g) = game(content(&[
        ("data/maps/thornwick.toml", AT_THE_WELL),
        ("data/maps/hal_house.toml", BY_THE_DOOR),
    ]));
    g.flags.insert("hal_at_well".into());
    // hal_house comes before thornwick.
    assert_eq!(hal(&app, &g, "hal_house"), Some((2, 2)));
    assert_eq!(hal(&app, &g, "thornwick"), None);
}

/// Every map an NPC stands on, with their spot.
fn everywhere(app: &App, g: &GameState, npc: &str) -> Vec<(String, (i32, i32))> {
    let c = &app.ctx.content;
    c.maps
        .iter()
        .filter(|(_, m)| m.def.generator.is_none())
        .flat_map(|(id, _)| {
            Field::enter(id, g, c)
                .npcs
                .into_iter()
                .filter(|n| n.npc == npc)
                .map(|n| (id.clone(), n.home))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn time_of_day_placements_in_the_real_game_stay_where_they_were() {
    // The shipped maps place Tamsin, Kit, Rook and Wynne with time conditions that agree
    // with their schedules. Those placements are story spots now; nobody may move. Off the
    // night watch, Wynne's schedule takes her home.
    let (app, mut g) = game(content(&[]));
    let at = |m: &str, x: i32, y: i32| vec![(m.to_string(), (x, y))];
    // Dawn, day and dusk are "not night".
    for hour in [6, 10, 19] {
        g.time = GameTime(hour * 60);
        assert_eq!(
            everywhere(&app, &g, "tamsin"),
            at("thornwick", 42, 28),
            "{hour}:00"
        );
        assert_eq!(
            everywhere(&app, &g, "kit"),
            at("thornwick", 47, 29),
            "{hour}:00"
        );
        assert_eq!(
            everywhere(&app, &g, "rook"),
            at("thornwick", 43, 55),
            "{hour}:00"
        );
        // Wynne sleeps at home after the night watch, and eats there at dusk before it.
        let home = if hour == 19 { (4, 3) } else { (2, 2) };
        assert_eq!(
            everywhere(&app, &g, "wynne"),
            at("wynne_house", home.0, home.1),
            "{hour}:00"
        );
    }
    g.time = GameTime(23 * 60);
    assert_eq!(everywhere(&app, &g, "tamsin"), at("inn", 9, 7));
    // At night Kit and Rook are asleep at home.
    assert_eq!(everywhere(&app, &g, "kit"), at("ada_house", 2, 2));
    assert_eq!(everywhere(&app, &g, "rook"), at("rook_house", 2, 2));
    assert_eq!(everywhere(&app, &g, "wynne"), at("thornwick", 47, 54));
    // Hal has no story spot: his schedule keeps him at home.
    assert_eq!(everywhere(&app, &g, "hal"), at("hal_house", 9, 5));
}
