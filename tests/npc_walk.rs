//! People in town: whoever may wander takes short walks near home at an easy pace and rests
//! between them; whoever is kept to one spot stays at their work, glancing around now and
//! then. All of it comes from the random stream, so the same stream gives the same day.

use code2quest::app::{App, Ctx, demo};
use code2quest::field::{Field, NPC_STEP_FRAMES};
use code2quest::rng::Rng;

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

/// Every NPC's place and facing, frame by frame, for `frames` frames with `player` standing
/// at one spot.
fn run(app: &App, seed: u64, frames: usize, player: (i32, i32)) -> (Field, Vec<Vec<(i32, i32)>>) {
    let mut field = app.session.as_ref().unwrap().field.clone();
    let mut rng = Rng::new(seed);
    let mut trail = vec![Vec::new(); field.npcs.len()];
    for _ in 0..frames {
        field.tick_npcs(&mut rng, &[player], &app.ctx.content);
        for (k, n) in field.npcs.iter().enumerate() {
            trail[k].push((n.x, n.y));
        }
    }
    (field, trail)
}

/// A place in town no one stands on, for the party.
fn out_of_the_way(app: &App) -> (i32, i32) {
    let s = app.session.as_ref().unwrap();
    (s.g.x, s.g.y)
}

#[test]
fn the_same_stream_gives_the_same_day() {
    let app = village();
    let p = out_of_the_way(&app);
    assert_eq!(run(&app, 5, 3000, p).1, run(&app, 5, 3000, p).1);
    assert_ne!(run(&app, 5, 3000, p).1, run(&app, 6, 3000, p).1);
}

#[test]
fn walkers_take_short_walks_and_rest_between_them() {
    let app = village();
    let p = out_of_the_way(&app);
    let (field, trail) = run(&app, 11, 9000, p);
    let mut walks = 0;
    for (k, n) in field.npcs.iter().enumerate() {
        let path = &trail[k];
        // Never farther from home than they may go, and never where the party stands.
        for &(x, y) in path {
            assert!((x - n.home.0).abs() <= n.wander && (y - n.home.1).abs() <= n.wander);
            assert_ne!((x, y), p, "{} walked into the party", n.npc);
        }
        // When each step was taken.
        let steps: Vec<usize> = (1..path.len())
            .filter(|&f| path[f] != path[f - 1])
            .collect();
        if n.wander == 0 {
            assert!(steps.is_empty(), "{} keeps to their work", n.npc);
            continue;
        }
        assert!(!steps.is_empty(), "{} goes somewhere", n.npc);
        // A step takes its time, and there are rests: they are still most of the day.
        for w in steps.windows(2) {
            assert!(w[1] - w[0] > NPC_STEP_FRAMES as usize, "{} hurries", n.npc);
        }
        let walking = steps.len() * NPC_STEP_FRAMES as usize;
        assert!(walking * 2 < path.len(), "{} never rests", n.npc);
        // Steps one straight after another make a walk.
        walks += steps
            .windows(2)
            .filter(|w| w[1] - w[0] == NPC_STEP_FRAMES as usize + 1)
            .count();
    }
    assert!(walks > 0, "somebody walks two steps in a row");
}

#[test]
fn someone_at_work_looks_around_and_turns_back_to_it() {
    let app = village();
    let p = out_of_the_way(&app);
    let mut field = app.session.as_ref().unwrap().field.clone();
    let worker = field
        .npcs
        .iter()
        .position(|n| n.wander == 0 && !n.asleep)
        .expect("someone in town keeps to one spot");
    let rest = field.npcs[worker].rest;
    let mut rng = Rng::new(3);
    let (mut away, mut back) = (0, 0);
    for _ in 0..6000 {
        let before = field.npcs[worker].facing;
        field.tick_npcs(&mut rng, &[p], &app.ctx.content);
        let now = field.npcs[worker].facing;
        if now != before {
            if now == rest {
                back += 1;
            } else {
                away += 1;
            }
        }
    }
    assert!(away > 0 && back > 0, "glances {away}, back to work {back}");
    assert!(away <= back + 1, "every glance ends back at work");
}
