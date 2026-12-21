//! Map layers: what a character walks on is drawn under the character.

use code2quest::app::mapdraw::Painter;
use code2quest::app::{App, Ctx, demo};
use code2quest::content::Layer;

fn app() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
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

#[test]
fn saltmere_houses_have_two_wall_rows_and_a_way_behind() {
    // Each house is a roof on rows 1-2 and a wall on rows 3-4 with a shut door: a person is a
    // little taller than a tile, so one wall row looked like a hut. The top row of a roof is
    // still the way behind the house, and a shut door is only a door.
    let app = app();
    let c = &app.ctx.content;
    let m = c.map("saltmere");
    let open = |x: i32, y: i32| c.walk_at(|x, y| m.tile_at(x, y), x, y);
    let id = |x: i32, y: i32| c.tile(m.tile_at(x, y).unwrap()).id.clone();
    for x in 4..=17 {
        assert!(open(x, 1), "the row behind the houses is open at {x},1");
    }
    for (x0, door) in [(7, 9), (13, 14)] {
        for x in x0..x0 + 4 {
            assert!(!open(x, 2), "the eave at {x},2 blocks");
            assert!(!open(x, 3) && !open(x, 4), "the wall at {x},3-4 blocks");
            assert!(id(x, 3).starts_with("wall"), "two wall rows at {x}");
        }
        assert_eq!(id(door, 4), "door_shut");
        assert!(!open(door, 4), "a shut door is not a way in");
    }
}

#[test]
fn lighthouse_pieces_block_on_the_wall() {
    let app = app();
    let c = &app.ctx.content;
    let walk = |id: &str| c.tiles.iter().find(|t| t.id == id).expect(id).walk;
    for id in [
        "lh_living_top",
        "lh_sleep_top",
        "lh_attic_top",
        "lh_sleep_low",
        "lh_attic_low",
    ] {
        assert!(!walk(id), "{id} sits on a wall cell: it must block");
    }
    assert!(walk("lh_living_low"), "lh_living_low sits on the door");
}
