//! Whoever sleeps lies in a bed: every schedule slot with `pose = "sleep"` is on a bed cell,
//! whatever the map's patches and patch sets do to it. Parked NPCs are left out.

use code2quest::app::{Ctx, Settings};
use code2quest::assets::Assets;
use code2quest::content::{Content, Pose};
use code2quest::input::Keymap;
use code2quest::render::Art;

/// Where someone lies asleep: the head of a bed two cells long, with the pillow.
const BEDS: &[&str] = &["bed_head", "keep_bed_head", "keep_cot_head"];

fn ctx() -> Ctx {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    Ctx::new(art, content, Settings::default(), keys)
}

#[test]
fn every_sleeper_lies_in_a_bed() {
    let c = ctx().content;
    let mut wrong = Vec::new();
    let mut sleepers = 0;
    // A parked NPC appears nowhere, so their schedule is never read.
    for (id, npc) in c.npcs.iter().filter(|(_, n)| !n.parked) {
        for s in npc.schedule.iter().filter(|s| s.pose == Pose::Sleep) {
            sleepers += 1;
            let m = c.map(&s.map);
            let (x, y) = s.at;
            // The grid's tile, and whatever a patch or a patch set puts there for any flags.
            let mut under: Vec<&str> = m
                .tile_at(x, y)
                .map(|t| c.tile(t).id.as_str())
                .into_iter()
                .collect();
            under.extend(
                m.def
                    .patches
                    .iter()
                    .filter(|p| p.at == s.at)
                    .map(|p| p.tile.as_str()),
            );
            under.extend(
                m.sets
                    .iter()
                    .flatten()
                    .filter(|(at, _)| *at == s.at)
                    .map(|&(_, t)| c.tile(t).id.as_str()),
            );
            if under.is_empty() || !under.iter().all(|t| BEDS.contains(t)) {
                wrong.push(format!(
                    "{id} at {} on {} ({x},{y}): {under:?}",
                    s.time, s.map
                ));
            }
        }
    }
    assert!(sleepers > 0, "nobody sleeps");
    assert!(wrong.is_empty(), "asleep out of bed:\n{}", wrong.join("\n"));
}
