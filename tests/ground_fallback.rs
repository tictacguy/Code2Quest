//! A save on a generated floor always loads where the party can walk from the stairs it came
//! in by, even when the floor is drawn anew with other data: a cell that is now rock, a
//! column or a pocket shut off from the stairs sends the party to the nearest cell it can
//! walk to. The two sets of floor data are built here, not read from the Archive's files.

use code2quest::content::{Content, DungeonSpec};
use code2quest::field::{Field, secret_flag};
use code2quest::game::{Character, GameState};
use std::collections::VecDeque;

fn content() -> Content {
    let a = code2quest::assets::Assets::embedded();
    let art = code2quest::render::Art::load(&a).unwrap();
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// Floor data with `chests` chests drawing from `loot`, the rest as the Archive has it.
fn spec(chests: u32, loot: &str) -> DungeonSpec {
    toml::from_str(&format!(
        r#"
width = 40
height = 26
rooms = [5, 8]
theme = "archive"
chests = {chests}
loot = {loot}
secret = "kindling_feather"
lore = "Dust and shelves."
up = {{ at = [0, 0], to = "archive_gate", pos = [8, 3] }}
down = {{ at = [0, 0], to = "archive_gate", pos = [8, 3] }}
"#
    ))
    .unwrap()
}

/// Today's floors: three chests.
fn three_chests() -> DungeonSpec {
    spec(
        3,
        r#"["herb", "tonic", "lantern_dew", "bitterroot", "clear_drops", "fire_flask"]"#,
    )
}

/// The floors with five chests, a tonic, a tonic and a herb first in the loot.
fn five_chests() -> DungeonSpec {
    spec(
        5,
        r#"["tonic", "tonic", "herb", "lantern_dew", "bitterroot", "clear_drops", "fire_flask"]"#,
    )
}

/// The game's content with every generated floor drawn from `spec`, and those floors' ids.
fn floors_from(spec: &DungeonSpec) -> (Content, Vec<String>) {
    let mut c = content();
    let ids: Vec<String> = c
        .maps
        .iter()
        .filter(|(_, m)| m.def.generator.is_some())
        .map(|(id, _)| id.clone())
        .collect();
    for id in &ids {
        c.maps.get_mut(id).unwrap().def.generator = Some(spec.clone());
    }
    (c, ids)
}

fn game(c: &Content, seed: u64, map: &str, secret_open: bool) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(seed, hero, c);
    g.map = map.into();
    if secret_open {
        g.flags.insert(secret_flag(map));
    }
    g
}

/// Whether the party can stand on (`x`, `y`): ground, no chest.
fn ground(f: &Field, c: &Content, (x, y): (i32, i32)) -> bool {
    c.walk_at(|x, y| f.tile(x, y), x, y) && f.chest_at(x, y).is_none()
}

/// The cells the party can walk to from the up stairs, chests counted as walls.
fn reach(f: &Field, c: &Content) -> Vec<bool> {
    let from = f.up_stairs().unwrap();
    let mut seen = vec![false; (f.width * f.height) as usize];
    let mut q = VecDeque::from([from]);
    seen[(from.1 * f.width + from.0) as usize] = true;
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if f.tile(nx, ny).is_some()
                && !seen[(ny * f.width + nx) as usize]
                && ground(f, c, (nx, ny))
            {
                seen[(ny * f.width + nx) as usize] = true;
                q.push_back((nx, ny));
            }
        }
    }
    seen
}

fn at(f: &Field, seen: &[bool], (x, y): (i32, i32)) -> bool {
    f.tile(x, y).is_some() && seen[(y * f.width + x) as usize]
}

fn cells(f: &Field) -> impl Iterator<Item = (i32, i32)> + '_ {
    (0..f.height).flat_map(move |y| (0..f.width).map(move |x| (x, y)))
}

fn steps(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

#[test]
fn a_save_in_a_pocket_shut_off_from_the_stairs_loads_on_the_nearest_cell_walked_to() {
    let (c, ids) = floors_from(&three_chests());
    let id = &ids[0];
    let g = game(&c, 7, id, false);
    let mut f = Field::enter(id, &g, &c);
    let (up, down) = (f.up_stairs().unwrap(), f.down_stairs().unwrap());
    let seen = reach(&f, &c);
    // A cell in a room, its four neighbours ground too and none of them stairs.
    let near =
        |p: (i32, i32)| [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dy)| (p.0 + dx, p.1 + dy));
    let pocket = cells(&f)
        .find(|&p| {
            at(&f, &seen, p)
                && ![up, down].contains(&p)
                && near(p)
                    .iter()
                    .all(|&n| at(&f, &seen, n) && ground(&f, &c, n) && ![up, down].contains(&n))
        })
        .expect("a room cell");
    // Walls all round it: still ground, but shut off from the stairs.
    // A field built for the test: no cache sees it before its tiles are set. In the game
    // the tiles change only through `refresh`, which gives them a new generation.
    let wall = f.tiles[0];
    assert!(!c.walk_at(|x, y| f.tile(x, y), 0, 0), "the corner is wall");
    for (x, y) in near(pocket) {
        f.tiles[(y * f.width + x) as usize] = wall;
    }
    assert!(ground(&f, &c, pocket));
    let seen = reach(&f, &c);
    assert!(!at(&f, &seen, pocket), "the pocket is shut off");

    let to = f
        .ground_for_party(&c, pocket)
        .expect("moved out of the pocket");
    assert!(at(&f, &seen, to), "{to:?} is walked to from the stairs");
    let nearest = cells(&f)
        .filter(|&p| at(&f, &seen, p))
        .map(|p| steps(p, pocket))
        .min()
        .unwrap();
    assert_eq!(steps(to, pocket), nearest, "the nearest such cell: {to:?}");
}

#[test]
fn a_save_in_the_old_secret_room_loads_where_the_party_can_walk_when_the_floor_changes() {
    let (old, ids) = floors_from(&three_chests());
    let (new, _) = floors_from(&five_chests());
    let id = &ids[0];
    // The first game seed whose secret room with three chests (the cells walked to only
    // through the opened secret wall) is rock somewhere when drawn with five.
    let (seed, cell) = (0..100u64)
        .find_map(|seed| {
            let open = Field::enter(id, &game(&old, seed, id, true), &old);
            let shut = Field::enter(id, &game(&old, seed, id, false), &old);
            let (with, without) = (reach(&open, &old), reach(&shut, &old));
            let after = Field::enter(id, &game(&new, seed, id, true), &new);
            let rock = cells(&open).find(|&(x, y)| {
                at(&open, &with, (x, y))
                    && !at(&shut, &without, (x, y))
                    && !new.walk_at(|x, y| after.tile(x, y), x, y)
            })?;
            Some((seed, rock))
        })
        .expect("a secret room that moved within 100 seeds");

    let mut g = game(&new, seed, id, true);
    (g.x, g.y) = cell;
    let s = code2quest::app::Session::new(g, &new);
    let to = (s.g.x, s.g.y);
    assert_ne!(to, cell, "seed {seed}: not inside the rock");
    assert!(
        at(&s.field, &reach(&s.field, &new), to),
        "seed {seed}: {to:?} is walked to from the stairs"
    );
}

#[test]
fn every_cell_walked_to_with_three_chests_loads_where_the_party_can_walk_with_five() {
    let (old, ids) = floors_from(&three_chests());
    let (new, _) = floors_from(&five_chests());
    assert!(ids.len() >= 3, "the Sunken Archive's floors: {ids:?}");
    for id in &ids {
        let (mut moved, mut seeds_moved) = (0, 0);
        for seed in 0..100u64 {
            for secret_open in [false, true] {
                let before = Field::enter(id, &game(&old, seed, id, secret_open), &old);
                let after = Field::enter(id, &game(&new, seed, id, secret_open), &new);
                let was = reach(&before, &old);
                let now = reach(&after, &new);
                let mut here = 0;
                for p in cells(&before).filter(|&p| at(&before, &was, p)) {
                    let to = after.ground_for_party(&new, p).unwrap_or(p);
                    assert!(
                        at(&after, &now, to),
                        "{id}, seed {seed}, secret open {secret_open}: saved at {p:?}, loads at \
                         {to:?}, which the stairs do not reach"
                    );
                    here += usize::from(to != p);
                }
                moved += here;
                seeds_moved += usize::from(here > 0 && secret_open);
            }
        }
        // The case is real: most floors have some cell that is no longer walked to.
        assert!(
            seeds_moved > 50,
            "{id}: only {seeds_moved} of 100 seeds moved anyone ({moved} cells)"
        );
    }
}
