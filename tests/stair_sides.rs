//! A stair along a wall is taken from the side of its first step: `enter_from` on the tile makes
//! every other side a wall, for the party and for the people of the house. Whoever comes from
//! the other floor lands beside that step with the stair at their back.

use code2quest::app::{App, Ctx, FADE_OUT_FRAMES, Session, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::{Field, Step};
use code2quest::game::Dir;
use code2quest::input::Act;
use code2quest::render::Art;

/// The first step of the inn's stair, and the cell at its side.
const FOOT: (i32, i32) = (10, 3);
const MOUTH: (i32, i32) = (9, 3);

fn load(change: impl Fn(&str, &str) -> String) -> Result<Content, Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), change(p, t)))
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn real() -> Content {
    load(|_, t| t.to_string()).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// A game under `c`, in the inn at `at`.
fn in_the_inn(c: Content, at: (i32, i32)) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.ctx.content = c;
    let mut g = app.session.as_ref().unwrap().g.clone();
    (g.map, g.x, g.y) = ("inn".into(), at.0, at.1);
    app.session = Some(Session::new(g, &app.ctx.content));
    app
}

#[test]
fn the_first_step_is_taken_from_its_side_alone() {
    let c = real();
    let app = in_the_inn(real(), MOUTH);
    let mut g = app.session.as_ref().unwrap().g.clone();
    let field = Field::enter("inn", &g, &c);
    let mut from = |at: (i32, i32), d| {
        (g.x, g.y) = at;
        field.step(&g, d, &c)
    };
    assert!(
        matches!(from(MOUTH, Dir::Right), Step::Warp(m, ..) if m == "inn_upstairs"),
        "from its side"
    );
    // Below it is open floor, and above it the stair goes on: no way in from either.
    assert!(matches!(from((10, 4), Dir::Up), Step::Blocked), "below");
    assert!(matches!(from((10, 2), Dir::Down), Step::Blocked), "above");
    assert!(matches!(from((9, 4), Dir::Up), Step::Moved), "to its side");
}

#[test]
fn coming_off_a_stair_the_party_looks_away_from_it() {
    let mut app = in_the_inn(real(), MOUTH);
    for act in [Act::Right, Act::Right] {
        app.press(act);
        for _ in 0..8 + 2 * FADE_OUT_FRAMES {
            app.tick();
        }
    }
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!((g.map.as_str(), g.x, g.y), ("inn", MOUTH.0, MOUTH.1));
    assert_eq!(g.facing, Dir::Left, "the stair behind them");
}

#[test]
fn a_step_two_cells_tall_is_taken_from_either() {
    // Side by side, each cell of the step has its own cell of the rug, and all of them behave
    // the same: in by the side, not from one half of the step to the other, and out facing away.
    let c = real();
    let app = in_the_inn(real(), MOUTH);
    let mut g = app.session.as_ref().unwrap().g.clone();
    let field = Field::enter("inn", &g, &c);
    let mut ends = Vec::new();
    for y in [MOUTH.1 - 1, MOUTH.1] {
        (g.x, g.y) = (MOUTH.0, y);
        let Step::Warp(map, x, y) = field.step(&g, Dir::Right, &c) else {
            panic!("no way in from {:?}", (g.x, g.y));
        };
        ends.push((map, x, y));
        assert_eq!(field.off_a_stair(&c, (g.x, g.y)), Some(Dir::Left));
    }
    assert_eq!(ends[0], ends[1], "one stair");
    let above = (FOOT.0, FOOT.1 - 1);
    assert!(!field.joined(&c, FOOT, above) && !field.joined(&c, above, FOOT));
    assert!(field.joined(&c, MOUTH, (MOUTH.0, MOUTH.1 - 1)), "the rug");
}

#[test]
fn people_take_the_stair_from_its_side_too() {
    // Nobody walks onto a door, so the lower half of the step leads nowhere here: only its upper
    // half is one.
    let c = load(|p, t| match p {
        "data/maps/inn.toml" => t.replacen("at = [10, 3]", "at = [10, 2]", 1),
        _ => t.to_string(),
    })
    .unwrap();
    let app = in_the_inn(real(), (3, 8));
    let g = &app.session.as_ref().unwrap().g;
    let mut field = Field::enter("inn", g, &c);
    let player = [(3, 8)];
    field.appear("hal", (10, 5), &player);
    assert!(field.walk_to("hal", FOOT, &player, &c), "a way");
    let hal = field.npcs.iter().find(|n| n.npc == "hal").expect("Hal");
    let end = &hal.route[hal.route.len() - 2..];
    assert_eq!(end, [MOUTH, FOOT], "round to its side: {:?}", hal.route);
}

#[test]
fn the_side_is_checked() {
    let with = |from: &str, to: &str| {
        load(|p, t| match p {
            "data/tiles.toml" => {
                assert!(t.contains(from), "{from}");
                t.replacen(from, to, 1)
            }
            _ => t.to_string(),
        })
        .expect_err(to)
        .join("\n")
    };
    let foot = "walk = true\nenter_from = \"left\"";
    let shut = with(foot, "walk = false\nenter_from = \"left\"");
    assert!(shut.contains("enter_from without walk"), "{shut}");
    let odd = with(foot, "walk = true\nenter_from = \"below\"");
    assert!(odd.contains("enter_from") || odd.contains("below"), "{odd}");
}
