//! `place:<id>` holds while the party is on a map of that place: the square and every house
//! that shares its `place`.

use code2quest::app::{Ctx, demo};

#[test]
fn place_holds_on_every_map_of_it_and_nowhere_else() {
    let ctx = Ctx::boot(None).expect("content loads");
    let c = &ctx.content;
    let mut g = demo::demo_game(&ctx);
    let mut at = |map: &str, cond: &str| {
        assert!(c.maps.contains_key(map), "{map}");
        g.map = map.to_string();
        g.check_all(&[cond.to_string()], c)
    };
    assert!(at("thornwick", "place:thornwick"), "the square");
    assert!(at("thornwick_cottage", "place:thornwick"), "a house");
    assert!(!at("saltmere", "place:thornwick"), "another place");
    for map in ["coast", "vale"] {
        assert_eq!(c.maps[map].def.place, None, "{map} is of no place");
        assert!(!at(map, "place:thornwick"), "{map}");
        assert!(at(map, "!place:thornwick"), "{map}");
    }
    assert!(!at("thornwick", "!place:thornwick"));

    let any = "any:flag:test_never|place:thornwick";
    assert!(at("thornwick_cottage", any));
    assert!(!at("coast", any));
}

#[test]
fn the_check_refuses_an_unknown_place() {
    let ctx = Ctx::boot(None).expect("content loads");
    let c = &ctx.content;
    assert_eq!(c.check_cond("place:thornwick"), Ok(()));
    for cond in [
        "place:nowhere",
        "!place:nowhere",
        "any:place:nowhere|flag:test_never",
    ] {
        assert_eq!(c.check_cond(cond), Err("unknown place nowhere".into()));
    }
    assert!(c.check_cond("place:").is_err(), "a place is named");
}
