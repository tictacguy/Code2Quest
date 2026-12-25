//! A loaded game always stands somewhere real: saves made on an older layout of the maps move
//! with `data/save_moves.toml`, and a place that is gone or blocked falls back to the last inn,
//! then to the start.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::settle;
use code2quest::game::{Character, GameState};
use code2quest::render::Art;

/// The real content with `extra` files added (or replacing real ones).
fn content(extra: &[(&str, &str)]) -> Result<Content, Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .filter(|(p, _)| !extra.iter().any(|(e, _)| e == p))
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain(extra.iter().map(|(p, t)| (p.to_string(), t.to_string())))
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art)
}

/// The layout the maps are in now.
const LAYOUT: u32 = 8;

/// The game's own moves by themselves, without the restart that follows them.
fn moves() -> Content {
    let text = Assets::embedded()
        .under("", "")
        .find(|(p, _)| *p == "data/save_moves.toml")
        .map(|(_, t)| t.split("[restart]").next().unwrap().to_string())
        .unwrap();
    content(&[("data/save_moves.toml", &text)]).unwrap()
}

fn game(c: &Content) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    GameState::new(1, hero, c)
}

fn walkable(c: &Content, map: &str, x: i32, y: i32) -> bool {
    let m = &c.maps[map];
    c.walk_at(|x, y| m.tile_at(x, y), x, y)
}

/// A tile on `map` nobody can stand on.
fn blocked(c: &Content, map: &str) -> (i32, i32) {
    let m = &c.maps[map];
    (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .find(|&(x, y)| !walkable(c, map, x, y))
        .expect("a blocked tile")
}

const MOVES: &str = r#"
layout = 2

[[move]]
map = "lighthouse_upstairs"
from = [1, 2, 3, 4]
to = [5, 4]
"#;

#[test]
fn a_save_on_an_older_layout_moves_with_the_table() {
    let c = content(&[("data/save_moves.toml", MOVES)]).unwrap();
    assert_eq!(c.layout.layout, 2);
    let start = c.start.pos;
    assert_eq!(
        (c.start.map.as_str(), start),
        ("lighthouse_upstairs", (2, 4))
    );

    // Saved on layout 1 inside the rectangle: it moves, and so does its last inn.
    let mut g = game(&c);
    g.layout = 1;
    let notes = settle(&mut g, &c);
    assert_eq!((g.x, g.y), (5, 4), "{notes:?}");
    assert_eq!(g.last_inn, ("lighthouse_upstairs".to_string(), 5, 4));
    assert_eq!(g.layout, 2);

    // A new game is on the current layout already: nothing moves.
    let mut g = game(&c);
    assert!(settle(&mut g, &c).is_empty());
    assert_eq!((g.x, g.y), start);

    // Outside the rectangle it stays where it was, and takes the new layout.
    let mut g = game(&c);
    g.layout = 1;
    (g.x, g.y) = (6, 4);
    g.last_inn = ("lighthouse_upstairs".to_string(), 6, 4);
    assert!(settle(&mut g, &c).is_empty());
    assert_eq!(((g.x, g.y), g.layout), ((6, 4), 2));
}

#[test]
fn a_blocked_or_missing_place_goes_to_the_last_inn_then_the_start() {
    let c = content(&[]).unwrap();
    let start = (c.start.map.clone(), c.start.pos.0, c.start.pos.1);
    let inn = ("saltmere".to_string(), 62, 18);
    assert!(walkable(&c, "saltmere", 62, 18));

    // Inside a wall: back to the last inn.
    let mut g = game(&c);
    g.last_inn = inn.clone();
    (g.x, g.y) = blocked(&c, "saltmere");
    assert!(!settle(&mut g, &c).is_empty());
    assert_eq!((g.map.clone(), g.x, g.y), inn);

    // On a map that is gone: the same.
    let mut g = game(&c);
    g.last_inn = inn.clone();
    g.map = "gone".into();
    settle(&mut g, &c);
    assert_eq!((g.map.clone(), g.x, g.y), inn);

    // The inn is gone too: the start, for the position and the inn alike.
    let mut g = game(&c);
    g.map = "gone".into();
    g.last_inn = ("gone".into(), 1, 1);
    settle(&mut g, &c);
    assert_eq!((g.map.clone(), g.x, g.y), start);
    assert_eq!(g.last_inn, start);

    // What the party has done stays: flags and chests are kept by id.
    let mut g = game(&c);
    g.flags.insert("met_hal".into());
    g.chests.insert("vale:chest0".into());
    g.map = "gone".into();
    settle(&mut g, &c);
    assert!(g.flags.contains("met_hal") && g.chests.contains("vale:chest0"));
}

#[test]
fn the_table_is_checked() {
    for (text, what) in [
        (
            "layout = 2\n[[move]]\nmap = \"nowhere\"\nfrom = [0, 0, 1, 1]\nto = [1, 1]\n",
            "unknown map",
        ),
        (
            "layout = 2\n[[move]]\nmap = \"saltmere\"\nfrom = [5, 5, 1, 1]\nto = [62, 18]\n",
            "wrong way round",
        ),
        (
            "layout = 2\n[[move]]\nmap = \"saltmere\"\nfrom = [0, 0, 1, 1]\nto = [0, 0]\n",
            "not a walkable tile",
        ),
        (
            "layout = 2\n[[move]]\nmap = \"saltmere\"\nfrom = [0, 0, 1, 1]\nto = [62, 18]\nlayout = 3\n",
            "layout 3 is not between 2 and the file's 2",
        ),
        ("layout = 2\nmoves = []\n", "unknown field"),
    ] {
        let errs = content(&[("data/save_moves.toml", text)]).expect_err(text);
        assert!(errs.iter().any(|e| e.contains(what)), "{text}: {errs:?}");
    }
}

#[test]
fn the_escape_bounds_are_checked() {
    for (text, what) in [
        ("escape_min = 1.5\n", "escape_min 1.5"),
        ("escape_min = -0.1\n", "escape_min -0.1"),
        ("escape_max = 1.2\n", "escape_max 1.2"),
        (
            "escape_min = 0.6\nescape_max = 0.5\n",
            "escape_min 0.6 and escape_max 0.5",
        ),
    ] {
        let errs = content(&[("data/formulas.toml", text)]).expect_err(text);
        assert!(errs.iter().any(|e| e.contains(what)), "{text}: {errs:?}");
    }
    content(&[("data/formulas.toml", "escape_min = 0.2\nescape_max = 1.0\n")])
        .expect("a sure escape is allowed");
}

#[test]
fn loading_a_game_that_stood_nowhere_does_not_stop_the_game() {
    let ctx = code2quest::app::Ctx::boot(None).expect("content loads");
    let mut g = code2quest::app::demo::demo_game(&ctx);
    g.map = "gone".into();
    g.last_inn = ("gone".into(), 0, 0);
    let mut app = code2quest::app::App::new(ctx);
    app.begin(g, None);
    let s = app.session.as_ref().expect("playing");
    let start = &app.ctx.content.start;
    assert_eq!(
        (s.g.map.as_str(), s.g.x, s.g.y),
        (start.map.as_str(), start.pos.0, start.pos.1)
    );
    assert_eq!(s.field.map_id, start.map);
}

#[test]
fn a_save_on_the_old_saltmere_wakes_by_the_lighthouse_and_the_old_vale_by_thornwick() {
    let c = moves();
    assert_eq!(c.layout.layout, LAYOUT);
    assert!(walkable(&c, "saltmere", 62, 18));
    // Anywhere on the old 22x14 village, its last inn too, goes to the lighthouse door.
    for (x, y) in [(0, 0), (11, 5), (21, 13)] {
        let mut g = game(&c);
        g.layout = 1;
        g.map = "saltmere".into();
        (g.x, g.y) = (x, y);
        g.last_inn = ("saltmere".into(), x, y);
        assert!(!settle(&mut g, &c).is_empty(), "{x},{y} moves");
        assert_eq!(
            (g.map.as_str(), g.x, g.y, g.layout),
            ("saltmere", 62, 18, LAYOUT)
        );
        assert_eq!(g.last_inn, ("saltmere".to_string(), 62, 18));
    }

    // A party already past the sea, on the old 44x32 Vale, wakes on the road below Thornwick.
    let mut g = game(&c);
    g.layout = 1;
    g.map = "vale".into();
    (g.x, g.y) = (26, 16);
    g.last_inn = ("vale".into(), 26, 16);
    g.flags.insert("woke_in_vale".into());
    assert!(walkable(&c, "vale", 66, 77));
    assert!(!settle(&mut g, &c).is_empty(), "the old Vale moves");
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("vale", 66, 77, LAYOUT)
    );
    assert_eq!(g.last_inn, ("vale".to_string(), 66, 77));
}

#[test]
fn each_move_belongs_to_its_layout() {
    // Layout 3 redrew Thornwick and layout 4 the Vale. Saltmere's move keeps its own number,
    // 2, and Thornwick's 3: a save made after a move is already where it should be and stays
    // there, while one still on an old map wakes on the new one.
    let c = moves();
    assert_eq!(c.layout.layout, LAYOUT);
    let mut g = game(&c);
    g.layout = 2;
    g.map = "saltmere".into();
    (g.x, g.y) = (16, 49);
    g.last_inn = ("saltmere".into(), 16, 49);
    assert!(walkable(&c, "saltmere", 16, 49));
    assert!(
        settle(&mut g, &c).is_empty(),
        "the island is not moved again"
    );
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("saltmere", 16, 49, LAYOUT)
    );

    let mut g = game(&c);
    g.layout = 2;
    g.map = "thornwick".into();
    (g.x, g.y) = (10, 10);
    g.last_inn = ("thornwick".into(), 10, 10);
    assert!(!settle(&mut g, &c).is_empty(), "the old village moves");
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("thornwick", 44, 29, LAYOUT)
    );
    assert_eq!(g.last_inn, ("thornwick".to_string(), 44, 29));

    // Saved on the 60x44 Thornwick of layout 3: its own move is behind it, and only
    // layout 6's takes it to the square of the 90x60 one.
    let mut g = game(&c);
    g.layout = 3;
    g.map = "thornwick".into();
    (g.x, g.y) = (10, 10);
    g.last_inn = ("thornwick".into(), 10, 10);
    assert_eq!(
        settle(&mut g, &c),
        ["thornwick (10, 10) -> (44, 29) (layout 6)"],
        "moved once, by layout 6"
    );
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("thornwick", 44, 29, LAYOUT)
    );

    // Saved on the 90x60 Thornwick: it stays, even inside the old one's rectangle.
    let mut g = game(&c);
    g.layout = 6;
    g.map = "thornwick".into();
    (g.x, g.y) = (10, 10);
    g.last_inn = ("thornwick".into(), 10, 10);
    assert!(walkable(&c, "thornwick", 10, 10));
    assert!(
        settle(&mut g, &c).is_empty(),
        "the new village is not moved again"
    );
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("thornwick", 10, 10, LAYOUT)
    );

    // Saved on the old Vale after Thornwick was redrawn: it moves to the new Vale.
    let mut g = game(&c);
    g.layout = 3;
    g.map = "vale".into();
    (g.x, g.y) = (40, 30);
    g.last_inn = ("vale".into(), 26, 16);
    assert!(!settle(&mut g, &c).is_empty(), "the old Vale moves");
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("vale", 66, 77, LAYOUT)
    );
    assert_eq!(g.last_inn, ("vale".to_string(), 66, 77));

    // Saved on the new Vale: it stays, even inside the old one's rectangle.
    let mut g = game(&c);
    g.layout = 4;
    g.map = "vale".into();
    (g.x, g.y) = (36, 19);
    g.last_inn = ("vale".into(), 36, 19);
    assert!(walkable(&c, "vale", 36, 19));
    assert!(settle(&mut g, &c).is_empty(), "the new Vale is not moved");
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("vale", 36, 19, LAYOUT)
    );
}

#[test]
fn a_save_on_the_old_thornwick_wakes_in_the_square() {
    // Layout 6 redrew Thornwick at 90x60. Anywhere on the old 60x44 village, its last inn
    // too, goes to the square below the statue.
    let c = moves();
    assert_eq!(c.layout.layout, LAYOUT);
    assert!(walkable(&c, "thornwick", 44, 29));
    for (x, y) in [(0, 0), (29, 31), (59, 43)] {
        let mut g = game(&c);
        g.layout = 5;
        g.map = "thornwick".into();
        (g.x, g.y) = (x, y);
        g.last_inn = ("thornwick".into(), x, y);
        assert!(!settle(&mut g, &c).is_empty(), "{x},{y} moves");
        assert_eq!(
            (g.map.as_str(), g.x, g.y, g.layout),
            ("thornwick", 44, 29, LAYOUT)
        );
        assert_eq!(g.last_inn, ("thornwick".to_string(), 44, 29));
    }
}

#[test]
fn a_save_on_the_old_reedholm_wakes_in_the_square() {
    // Layout 6 laid Reedholm out anew on its 64x52 grid. Anywhere on the old town but the
    // shore path, its last inn too, goes to the square beside the Lake King's statue; a save on
    // the new town stays.
    let c = moves();
    assert_eq!(c.layout.layout, LAYOUT);
    assert!(walkable(&c, "reedholm", 33, 19));
    for (x, y) in [(0, 0), (31, 25), (63, 51), (9, 40), (8, 35)] {
        let mut g = game(&c);
        g.layout = 5;
        g.map = "reedholm".into();
        (g.x, g.y) = (x, y);
        g.last_inn = ("reedholm".into(), x, y);
        assert!(!settle(&mut g, &c).is_empty(), "{x},{y} moves");
        assert_eq!(
            (g.map.as_str(), g.x, g.y, g.layout),
            ("reedholm", 33, 19, LAYOUT)
        );
        assert_eq!(g.last_inn, ("reedholm".to_string(), 33, 19));
    }

    let mut g = game(&c);
    g.layout = 6;
    g.map = "reedholm".into();
    (g.x, g.y) = (26, 22);
    g.last_inn = ("reedholm".into(), 26, 22);
    assert!(walkable(&c, "reedholm", 26, 22));
    assert!(settle(&mut g, &c).is_empty(), "the new town is not moved");
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("reedholm", 26, 22, LAYOUT)
    );
}

#[test]
fn a_save_on_the_old_shore_path_of_reedholm_wakes_where_the_party_arrives() {
    // The old shore path (x 0-8, y 36-51) reaches further than the cells before the princess's
    // trigger on the new town: a party there, its last inn too, goes back to where it arrives
    // from the Vale. If it had not met her yet, her scene still waits on the way in; if it
    // had, it does not start again.
    let c = moves();
    assert_eq!(c.layout.layout, LAYOUT);
    assert!(walkable(&c, "reedholm", 1, 44));
    let meets = c.maps["reedholm"]
        .def
        .triggers
        .iter()
        .find(|t| t.id == "ysmay_meets")
        .unwrap();
    assert!(meets.when.iter().any(|w| w == "!flag:met_ysmay"));
    let armed = |g: &GameState| {
        g.check_all(&meets.when, &c) && !g.flags.contains("trigger:reedholm:ysmay_meets")
    };
    for ((x, y), met) in [((3, 44), false), ((0, 39), false), ((3, 44), true)] {
        let mut g = game(&c);
        g.layout = 5;
        g.map = "reedholm".into();
        (g.x, g.y) = (x, y);
        g.last_inn = ("reedholm".into(), x, y);
        if met {
            g.flags.insert("met_ysmay".into());
        }
        assert_eq!(g.flags.contains("met_ysmay"), met);
        assert!(!settle(&mut g, &c).is_empty(), "{x},{y} moves");
        assert_eq!(
            (g.map.as_str(), g.x, g.y, g.layout),
            ("reedholm", 1, 44, LAYOUT)
        );
        assert_eq!(g.last_inn, ("reedholm".to_string(), 1, 44));
        assert_eq!(
            armed(&g),
            !met,
            "{x},{y}: her scene waits only if she was not met"
        );
    }
}

#[test]
fn a_save_in_the_old_warren_wakes_on_its_first_floor() {
    // Layout 5 split the Goblin Warren in two floors: the king's hall is now its own map
    // below. A party in the old hall wakes by the stairs down to it, anyone else in the old
    // warren in the chamber by the entrance, and its last inn moves with it.
    let c = moves();
    assert_eq!(c.layout.layout, LAYOUT);
    assert!(walkable(&c, "warren", 20, 2));
    assert!(walkable(&c, "warren", 18, 21));
    for ((x, y), to) in [
        ((14, 2), (20, 2)),
        ((15, 6), (20, 2)),
        ((4, 16), (18, 21)),
        ((25, 9), (18, 21)),
    ] {
        let mut g = game(&c);
        g.layout = 4;
        g.map = "warren".into();
        (g.x, g.y) = (x, y);
        g.last_inn = ("warren".into(), x, y);
        assert!(!settle(&mut g, &c).is_empty(), "{x},{y} moves");
        assert_eq!(
            (g.map.as_str(), g.x, g.y, g.layout),
            ("warren", to.0, to.1, LAYOUT)
        );
        assert_eq!(g.last_inn, ("warren".to_string(), to.0, to.1));
    }

    // Saved on the new warren: it stays, even inside the old hall's rectangle.
    let mut g = game(&c);
    g.layout = 5;
    g.map = "warren".into();
    (g.x, g.y) = (19, 3);
    g.last_inn = ("warren".into(), 19, 3);
    assert!(walkable(&c, "warren", 19, 3));
    assert!(settle(&mut g, &c).is_empty(), "the new warren is not moved");
    assert_eq!(
        (g.map.as_str(), g.x, g.y, g.layout),
        ("warren", 19, 3, LAYOUT)
    );
}

#[test]
fn a_save_among_the_nets_of_the_boathouse_wakes_inside_its_doors() {
    // Layout 7 laid the boathouse out like its front outside: the nets stand on a cell that
    // was floor. The rest of it stays where it is.
    let c = moves();
    assert_eq!(c.layout.layout, LAYOUT);
    assert!(!walkable(&c, "boathouse", 1, 4));
    assert!(walkable(&c, "boathouse", 5, 8));
    for ((x, y), to) in [((1, 4), (5, 8)), ((5, 4), (5, 4))] {
        let mut g = game(&c);
        g.layout = 6;
        g.map = "boathouse".into();
        (g.x, g.y) = (x, y);
        settle(&mut g, &c);
        assert_eq!(
            (g.map.as_str(), g.x, g.y, g.layout),
            ("boathouse", to.0, to.1, LAYOUT)
        );
    }
}
