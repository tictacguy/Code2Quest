//! Someone who comes home at nightfall walks into their bed and lies down there, although a
//! bed is not ground anyone walks on.

use code2quest::app::{Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, Pose};
use code2quest::field::Field;
use code2quest::game::GameTime;
use code2quest::input::Keymap;
use code2quest::render::Art;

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
fn coming_home_at_nightfall_they_get_into_bed() {
    let ctx = ctx();
    let c = &ctx.content;
    let mut g = demo::demo_game(&ctx);
    g.time = GameTime(18 * 60);
    let mut f = Field::enter("hesper_house", &g, c);
    assert!(f.npcs.iter().all(|n| n.npc != "hesper"), "out at dusk");
    let was = g.clone();
    g.time = GameTime(22 * 60);
    f.change_phase(&was, &g, c);
    let mut rng = code2quest::rng::Rng::new(7);
    for _ in 0..3000 {
        if f.npcs.iter().any(|n| n.npc == "hesper" && n.asleep) {
            break;
        }
        f.tick_npcs(&mut rng, &[], c);
    }
    let h = f.npcs.iter().find(|n| n.npc == "hesper").expect("home");
    let bed = c.npcs["hesper"]
        .schedule
        .iter()
        .find(|s| s.pose == Pose::Sleep)
        .unwrap()
        .at;
    assert!(
        c.map("hesper_house")
            .tile_at(bed.0, bed.1)
            .is_some_and(|t| !c.tile(t).walk),
        "the bed is not ground to walk on"
    );
    assert!(h.asleep, "Hesper at ({},{}), awake", h.x, h.y);
    assert_eq!((h.x, h.y), bed, "in bed");
}
