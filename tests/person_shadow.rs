//! A person's shadow lies under their feet: it spans the opaque columns of the bottom rows of
//! the frame they stand still in, and a little past them, within the sprite. Something held
//! out wide, a fishing rod or a staff, does not widen it, and today's people, 20 by 22, keep
//! the shadow they had when it was worked out from the sprite's width.

use code2quest::app::mapdraw::TILE;
use code2quest::app::view::person_item;
use code2quest::assets::Assets;
use code2quest::render::Art;

/// Where the person stands: the tile at (3, 4).
const AT: (i32, i32) = (3 * TILE, 4 * TILE);

/// The shadow as it was: centred on the tile, its radius 5/16 of the sprite's width.
fn old_shadow(width: i32) -> (i32, i32, i32) {
    (AT.0 + TILE / 2, AT.1 + TILE - 1, (width * 5 / 16).max(3))
}

#[test]
fn todays_people_keep_their_shadow() {
    let art = Art::load(&Assets::embedded()).expect("art loads");
    let people: Vec<_> = art
        .sprites
        .sprites
        .values()
        .filter(|s| (s.width, s.height) == (20, 22) && s.frame("down_0").is_some())
        .collect();
    assert!(people.len() >= 50, "{} people", people.len());
    for s in people {
        let item = person_item(&art, &s.name, Vec::new(), AT, "down_0".into());
        assert_eq!(item.shadow, Some(old_shadow(20)), "{}", s.name);
    }
}

/// A sprite 52 wide: a person's feet, 10 columns from `at`, and a thin rod held out across
/// the top, from one edge to the other.
fn fisher(at: usize) -> String {
    let mut s = String::from("sprite test_fisher\nsize 52 22\nframe down_0\n");
    for y in 0..22 {
        let row: String = (0..52)
            .map(|x| {
                let rod = y == 2;
                let body = y >= 6 && (at..at + 10).contains(&x);
                if rod || body { 'K' } else { '.' }
            })
            .collect();
        s.push_str(&row);
        s.push('\n');
    }
    s
}

fn with(sprite: String) -> Art {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([(
            "assets/sprites/characters/test_fisher.sprite".into(),
            sprite,
        )])
        .collect::<Vec<(String, String)>>();
    Art::load(&Assets::from_files(files)).expect("art loads")
}

#[test]
fn a_wide_sprite_with_a_rod_casts_a_persons_shadow() {
    // Feet in the middle: the shadow of anyone 20 wide, on the tile.
    let art = with(fisher(21));
    let item = person_item(&art, "test_fisher", Vec::new(), AT, "down_0".into());
    assert_eq!(item.shadow, Some(old_shadow(20)));

    // Feet off to the right of the sprite, the rod to the left: the shadow stays the size of
    // a person's and lies under the feet, not under the middle of the sprite.
    let art = with(fisher(30));
    let item = person_item(&art, "test_fisher", Vec::new(), AT, "down_0".into());
    let (cx, cy, r) = item.shadow.expect("a shadow");
    assert_eq!((cy, r), (AT.1 + TILE - 1, 6));
    let feet = (item.x + 30)..(item.x + 40);
    assert!(feet.contains(&cx), "centre {cx}, feet {feet:?}");
}
