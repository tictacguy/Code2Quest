//! Map layers: what a character walks on is drawn under the character.

use code2quest::app::mapdraw::Painter;
use code2quest::app::{App, Ctx, bench};
use code2quest::content::Layer;
use code2quest::render::term::{Caps, ColorMode};

fn app() -> App {
    let caps = Caps {
        color: ColorMode::TrueColor,
        unicode: true,
    };
    bench::village(Ctx::boot(caps, None).expect("content loads"))
}

#[test]
fn walkable_tiles_over_water_are_floors() {
    let app = app();
    let c = &app.ctx.content;
    let wet = |id: &str| id == "swamp" || c.tiles.iter().any(|t| t.id == id && t.water);
    for t in &c.tiles {
        let over_water = t.ground.as_deref().is_some_and(wet);
        if t.walk && over_water {
            assert_eq!(
                t.layer,
                Layer::Floor,
                "tile {} is walked on over water: it must be a floor",
                t.id
            );
        }
    }
    for id in ["bridge_h", "bridge_v", "dock"] {
        let t = c.tiles.iter().find(|t| t.id == id).expect(id);
        assert_eq!(t.layer, Layer::Floor, "{id}");
    }
}

#[test]
fn docks_are_never_sorted_with_people() {
    // Saltmere's dock runs north to south: walking along it, the plank ahead used to be
    // drawn over the hero's feet.
    let mut app = app();
    app.warp("saltmere", 8, 11);
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.field.map_id, "saltmere");
    let painter = Painter::new(&app.ctx.art, &app.ctx.content, &s.field, 0);
    let win = (0, 0, s.field.width, s.field.height);
    let items = painter.objects(win);
    assert!(
        !items.is_empty(),
        "the island has barrels, crates and trees"
    );
    for it in &items {
        assert!(
            !["dock", "bridge_h", "bridge_v"].contains(&it.sprite.as_str()),
            "{} is drawn among people",
            it.sprite
        );
    }
}
