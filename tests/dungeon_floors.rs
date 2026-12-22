//! Generated dungeon floors never shut the party in: a chest blocks the way even once opened,
//! so with every chest counted as a wall all the floor stays reachable from the up stairs
//! (through the secret wall at most), on every generated floor and a thousand saves each.
//! A save made beyond a chest that used to cut the floor loads where it was and can walk out.

use code2quest::content::Content;
use code2quest::dungeon::{Cell, Floor, floor_seed, generate};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use std::collections::VecDeque;

fn content() -> Content {
    let a = code2quest::assets::Assets::embedded();
    let art = code2quest::render::Art::load(&a).unwrap();
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// Floor cells reachable from `from`, stepping only where `open` says.
fn reach(w: i32, h: i32, from: (i32, i32), open: impl Fn(i32, i32) -> bool) -> Vec<bool> {
    let mut seen = vec![false; (w * h) as usize];
    let mut q = VecDeque::from([from]);
    seen[(from.1 * w + from.0) as usize] = true;
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0
                && ny >= 0
                && nx < w
                && ny < h
                && !seen[(ny * w + nx) as usize]
                && open(nx, ny)
            {
                seen[(ny * w + nx) as usize] = true;
                q.push_back((nx, ny));
            }
        }
    }
    seen
}

/// Floor cells cut off from the up stairs, chests counted as walls.
fn cut_off(f: &Floor) -> Vec<(i32, i32)> {
    let chest = |x: i32, y: i32| f.chests.iter().any(|c| c.at == (x, y));
    let seen = reach(f.width, f.height, f.up, |x, y| {
        (f.cell(x, y) == Cell::Floor && !chest(x, y)) || Some((x, y)) == f.secret_wall
    });
    (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            f.cell(x, y) == Cell::Floor && !chest(x, y) && !seen[(y * f.width + x) as usize]
        })
        .collect()
}

#[test]
fn no_chest_cuts_any_generated_floor_in_a_thousand_saves() {
    let content = content();
    let generated: Vec<&String> = content
        .maps
        .keys()
        .filter(|id| content.map(id).def.generator.is_some())
        .collect();
    assert!(
        generated.len() >= 3,
        "the Sunken Archive's floors: {generated:?}"
    );
    for id in generated {
        let spec = content.map(id).def.generator.as_ref().unwrap();
        let mut chests = 0;
        for game_seed in 0..1000u64 {
            let f = generate(spec, id, floor_seed(game_seed, id), &content);
            let cut = cut_off(&f);
            assert!(
                cut.is_empty(),
                "{id}, game seed {game_seed}: {} cells cut off, first {:?}",
                cut.len(),
                cut[0]
            );
            chests += f.chests.len();
        }
        // Chests are only taken away where they cut the floor: most floors keep them all.
        assert!(
            chests > 3 * 1000,
            "{id}: only {chests} chests in 1000 floors"
        );
    }
}

#[test]
fn a_save_beyond_a_chest_that_cut_the_floor_loads_and_walks_out() {
    // Game seed 3: on the first floor a chest stood where a corridor meets a room, so the
    // down stairs could not be reached from the up stairs.
    let content = content();
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        &content,
    );
    let mut g = GameState::new(3, hero, &content);
    let floor = generate(
        content.map("archive_1").def.generator.as_ref().unwrap(),
        "archive_1",
        floor_seed(3, "archive_1"),
        &content,
    );
    // Saved on the down stairs, the far side of where the chest stood.
    g.map = "archive_1".into();
    (g.x, g.y) = floor.down;
    let mut store = code2quest::persistence::Store::memory().unwrap();
    store.save(1, &g, "Sunken Archive").unwrap();
    let g = store.load(1).unwrap().unwrap();
    assert_eq!(
        (g.map.as_str(), g.x, g.y),
        ("archive_1", floor.down.0, floor.down.1)
    );

    let field = Field::enter("archive_1", &g, &content);
    assert!(
        content.walk_at(|x, y| field.tile(x, y), g.x, g.y),
        "the saved cell is still floor"
    );
    let up = field.up_stairs().unwrap();
    let seen = reach(field.width, field.height, (g.x, g.y), |x, y| {
        field.walkable(x, y, &content, &g) || (x, y) == up
    });
    assert!(
        seen[(up.1 * field.width + up.0) as usize],
        "the party walks from where it was saved to the up stairs"
    );
}

#[test]
fn the_chest_that_cut_the_floor_moves_and_keeps_its_name() {
    // Game seed 3, first floor: chest2 stood at (4, 5), where the corridor from the up stairs
    // meets the room. It moves to the nearest cell of the room that cuts nothing.
    let content = content();
    let spec = content.map("archive_1").def.generator.as_ref().unwrap();
    let f = generate(spec, "archive_1", floor_seed(3, "archive_1"), &content);
    let ids: Vec<&str> = f.chests.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "archive_1:chest0",
            "archive_1:chest2",
            "archive_1:chest3",
            "archive_1:chest4",
            "archive_1:secret"
        ]
    );
    let moved = f
        .chests
        .iter()
        .find(|c| c.id == "archive_1:chest2")
        .unwrap();
    assert_eq!(moved.at, (4, 4));
    assert!(f.chests.iter().all(|c| c.at != (4, 5)));
}

#[test]
fn a_save_standing_where_a_chest_moved_loads_beside_it() {
    let content = content();
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        &content,
    );
    let mut g = GameState::new(3, hero, &content);
    g.map = "archive_1".into();
    (g.x, g.y) = (4, 4);
    let s = code2quest::app::Session::new(g, &content);
    let at = (s.g.x, s.g.y);
    assert_ne!(at, (4, 4), "not inside the chest");
    assert!(s.field.walkable(at.0, at.1, &content, &s.g), "{at:?}");
    assert_eq!(
        (at.0 - 4).abs() + (at.1 - 4).abs(),
        1,
        "right beside it: {at:?}"
    );
}
