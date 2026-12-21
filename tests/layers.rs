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
    // A dock is ground, not a thing: walking along one, the plank ahead used to be drawn over
    // the hero's feet. Saltmere's broken jetty runs out to sea from the beach.
    let mut app = app();
    app.warp("saltmere", 12, 21);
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
            !["dock", "dock_old", "bridge_h", "bridge_v"].contains(&it.sprite.as_str()),
            "{} is drawn among people",
            it.sprite
        );
    }
}

#[test]
fn houses_have_two_wall_rows_and_a_shut_door_is_only_a_door() {
    // A person is a little taller than a tile, so one wall row under a roof looked like a hut:
    // under every eave in Thornwick stand two rows of wall, the lower one with the door. (The
    // top row of a roof stays the way behind the house: roofs.rs walks to every one.)
    let app = app();
    let c = &app.ctx.content;
    let m = c.map("thornwick");
    let open = |x: i32, y: i32| c.walk_at(|x, y| m.tile_at(x, y), x, y);
    let id = |x: i32, y: i32| c.tile(m.tile_at(x, y).unwrap()).id.clone();
    let wall = |x: i32, y: i32, also: &[&str]| {
        let t = id(x, y);
        ["wall", "window"]
            .iter()
            .chain(also)
            .any(|k| t.starts_with(k))
    };
    let (mut eaves, mut huts) = (0, Vec::new());
    for y in 0..m.height - 2 {
        for x in 0..m.width {
            if !id(x, y).starts_with("roof") || id(x, y + 1).starts_with("roof") {
                continue;
            }
            // A low shed rests on a single wall row.
            if id(x, y).starts_with("roof_shed") {
                continue;
            }
            eaves += 1;
            assert!(!open(x, y), "the eave at {x},{y} blocks");
            // The upper row is wall or window, the lower one may also hold the door and the
            // shop sign.
            if !wall(x, y + 1, &[]) || !wall(x, y + 2, &["door", "sign_"]) {
                huts.push(format!(
                    "{x},{y} {} over {} {}",
                    id(x, y),
                    id(x, y + 1),
                    id(x, y + 2)
                ));
            }
        }
    }
    assert!(huts.is_empty(), "one wall row under the eave at {huts:#?}");
    assert!(eaves > 20, "Thornwick has houses ({eaves} eave tiles)");

    // Grandpa's door in the lighthouse stays shut: it is a door to look at, not a way in.
    let m = c.map("lighthouse_upstairs");
    assert_eq!(c.tile(m.tile_at(10, 7).unwrap()).id, "door_gramps");
    assert!(
        !c.walk_at(|x, y| m.tile_at(x, y), 10, 7),
        "a shut door is not a way in"
    );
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
