//! A breeze on the maps under the open sky: trees whose animation asks for `wind` sway only
//! where the map has it, and trees with `leaves` let a leaf go now and then, never more than
//! `LEAVES` on screen at once. The Vale has none, indoors and underground neither.

use code2quest::app::mapdraw::{LEAF_BLOCK, LEAF_LIFE, LEAVES, Leaf, Painter, TILE};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet};

/// A small tree and a palm, each with a still frame and one bent by the wind, and a leaf.
const SPRITES: &str = "\
sprite test_tree
size 16 24
frame base
................
......mmmm......
....mmmmmmmm....
...mmmmmmmmmm...
...mmmmmmmmmm...
....mmmmmmmm....
......mmmm......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
frame w1
................
.......mmmm.....
.....mmmmmmmm...
....mmmmmmmmmm..
....mmmmmmmmmm..
.....mmmmmmmm...
.......mmmm.....
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......

sprite test_palm
size 16 24
frame base
................
...mmmmmmmmmm...
..mm...mm...mm..
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
frame w1
................
....mmmmmmmmmm..
...mm...mm...mm.
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......
.......mm.......

sprite test_leaf
size 3 3
frame f0
.m.
mmm
.m.
frame f1
m..
.m.
..m
";

const TILES: &str = r#"
[[tile]]
id = "test_tree"
sprite = "test_tree"
walk = false
encounter = 0
glyph = "T"
color = "red"
tall = true
layer = "object"
leaves = "test_leaf"

[[tile]]
id = "test_palm"
sprite = "test_palm"
walk = false
encounter = 0
glyph = "P"
color = "red"
tall = true
layer = "object"

[anim.test_tree]
frames = ["base", "w1"]
ticks = [10, 10]
wind = true

[anim.test_palm]
frames = ["base", "w1"]
ticks = [10, 10]
wind = true
"#;

/// The maps are this big, in tiles: two blocks of leaves by two (`LEAF_BLOCK`), as many as
/// a screen at the usual zoom can touch.
const W: usize = 48;
const H: usize = 32;

/// A map `W` by `H` of `fill` on sand, with `extra` lines after its kind.
fn map(id: &str, kind: &str, extra: &str, fill: impl Fn(usize, usize) -> char) -> String {
    let mut grid = String::new();
    for y in 0..H {
        grid.extend((0..W).map(|x| fill(x, y)));
        grid.push('\n');
    }
    format!(
        "id = \"{id}\"\nname = \"{id}\"\nkind = \"{kind}\"\n{extra}region = \"Test\"\n\
         grid = '''\n{grid}'''\n\n[legend]\n\".\" = \"sand\"\n\"T\" = \"test_tree\"\n\
         \"P\" = \"test_palm\"\n"
    )
}

/// Trees on every other cell of every other row.
fn grove(x: usize, y: usize) -> char {
    if x.is_multiple_of(2) && y % 2 == 1 {
        'T'
    } else {
        '.'
    }
}

fn load(tiles: &str, sprites: &str) -> Result<(Art, Content), Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                format!("{t}\n{tiles}")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            (
                "assets/sprites/tiles/test_wind.sprite".into(),
                sprites.into(),
            ),
            // A town takes the wind by default; this one turns it off.
            (
                "data/maps/windy.toml".into(),
                map("windy", "town", "", grove),
            ),
            (
                "data/maps/calm.toml".into(),
                map("calm", "town", "wind = false\n", grove),
            ),
            (
                "data/maps/palms.toml".into(),
                map("palms", "town", "", |x, y| {
                    if grove(x, y) == 'T' { 'P' } else { '.' }
                }),
            ),
            (
                "data/maps/lone.toml".into(),
                map("lone", "town", "", |x, y| {
                    if (x, y) == (W - 2, H - 2) { 'T' } else { '.' }
                }),
            ),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art)?;
    Ok((art, content))
}

fn game(content: &Content) -> GameState {
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        content,
    );
    GameState::new(1, hero, content)
}

/// The whole map in view.
const ALL: (i32, i32, i32, i32) = (0, 0, W as i32 - 1, H as i32 - 1);

/// Each tree in the window and the frame it shows at `frame`.
fn trees(art: &Art, content: &Content, field: &Field, frame: u64) -> Vec<(i32, i32, String)> {
    Painter::new(art, content, field, frame)
        .objects(ALL)
        .into_iter()
        .map(|i| (i.x, i.y, i.frame))
        .collect()
}

fn leaves(art: &Art, content: &Content, field: &Field, frame: u64) -> Vec<Leaf> {
    Painter::new(art, content, field, frame).leaves(ALL)
}

/// The leaves in the air in a window, by tree, with their age.
fn flying(
    art: &Art,
    content: &Content,
    field: &Field,
    frame: u64,
    win: (i32, i32, i32, i32),
) -> BTreeMap<(i32, i32), i64> {
    Painter::new(art, content, field, frame)
        .leaves(win)
        .into_iter()
        .map(|l| (l.tree, l.age))
        .collect()
}

#[test]
fn the_vale_and_the_maps_under_a_roof_have_no_wind() {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    let g = game(&content);
    let wind = |id: &str| Field::enter(id, &g, &content).wind;
    assert!(!wind("vale"), "the Vale is still");
    for id in ["saltmere", "coast", "thornwick"] {
        assert!(wind(id), "{id} is under the open sky and has wind");
    }
    for id in ["inn", "lighthouse", "archive_1", "warren"] {
        assert!(!wind(id), "{id} is under a roof or underground");
    }
}

#[test]
fn trees_sway_only_where_the_wind_blows() {
    let (art, content) = load(TILES, SPRITES).expect("content loads");
    let g = game(&content);
    let windy = Field::enter("windy", &g, &content);
    let calm = Field::enter("calm", &g, &content);
    assert!(windy.wind && !calm.wind);
    let frames = |f: &Field| -> std::collections::BTreeSet<String> {
        (0..40)
            .flat_map(|t| trees(&art, &content, f, t))
            .map(|t| t.2)
            .collect()
    };
    assert_eq!(frames(&windy), ["base".to_string(), "w1".into()].into());
    assert_eq!(
        frames(&calm),
        ["base".to_string()].into(),
        "still at the first frame"
    );
}

#[test]
fn a_tree_far_from_the_hero_but_in_view_sways() {
    let (art, content) = load(TILES, SPRITES).expect("content loads");
    let g = game(&content);
    let field = Field::enter("lone", &g, &content);
    // The hero is nowhere near the one tree, in the far corner of the window: what sways is
    // what is on screen, not what is near the party.
    let shown: std::collections::BTreeSet<String> = (0..40)
        .flat_map(|t| trees(&art, &content, &field, t))
        .map(|t| t.2)
        .collect();
    assert_eq!(shown.len(), 2, "{shown:?}");
}

#[test]
fn the_same_place_and_tick_give_the_same_frame() {
    let (art, content) = load(TILES, SPRITES).expect("content loads");
    let g = game(&content);
    let field = Field::enter("windy", &g, &content);
    for t in [0, 7, 13, 1234, u64::MAX / 2] {
        assert_eq!(
            trees(&art, &content, &field, t),
            trees(&art, &content, &field, t)
        );
        let a: Vec<_> = leaves(&art, &content, &field, t)
            .into_iter()
            .map(|l| (l.item.x, l.item.y, l.item.frame))
            .collect();
        let b: Vec<_> = leaves(&art, &content, &field, t)
            .into_iter()
            .map(|l| (l.item.x, l.item.y, l.item.frame))
            .collect();
        assert_eq!(a, b);
    }
    // Each tree starts at its own point, so the grove does not sway as one.
    let at_once = trees(&art, &content, &field, 0);
    assert!(at_once.iter().any(|t| t.2 == "base") && at_once.iter().any(|t| t.2 == "w1"));
}

#[test]
fn never_more_leaves_on_screen_than_the_cap() {
    let (art, content) = load(TILES, SPRITES).expect("content loads");
    let g = game(&content);
    let field = Field::enter("windy", &g, &content);
    // At most one leaf in the air per block of the map, so never more than the cap on screen,
    // and a grove this big has several in the air at once.
    let mut most = 0;
    for t in (0..6000).step_by(5) {
        let now = leaves(&art, &content, &field, t);
        let blocks: BTreeSet<(i32, i32)> = now
            .iter()
            .map(|l| {
                (
                    l.tree.0.div_euclid(LEAF_BLOCK.0),
                    l.tree.1.div_euclid(LEAF_BLOCK.1),
                )
            })
            .collect();
        assert_eq!(
            blocks.len(),
            now.len(),
            "frame {t}: two leaves from one block"
        );
        assert!(now.len() <= LEAVES, "frame {t}");
        most = most.max(now.len());
    }
    assert!(most >= 2, "at most {most} leaves at once");
    // A lone tree lets a leaf go now and then, and most of the time keeps them all.
    let lone = Field::enter("lone", &g, &content);
    let one: Vec<usize> = (0..6000)
        .step_by(5)
        .map(|t| leaves(&art, &content, &lone, t).len())
        .collect();
    assert!(one.contains(&1) && one.iter().all(|&n| n <= 1));
    assert!(one.iter().filter(|&&n| n == 0).count() > one.len() / 2);
    // A leaf drifts down and away with the wind, and is drawn in front of everything.
    let first = leaves(&art, &content, &field, 1000);
    assert!(first.iter().all(|l| l.item.feet == i32::MAX
        && l.item.sprite == "test_leaf"
        && l.item.shadow.is_none()));
}

#[test]
fn no_leaves_from_palms_nor_without_wind() {
    let (art, content) = load(TILES, SPRITES).expect("content loads");
    let g = game(&content);
    for id in ["palms", "calm"] {
        let field = Field::enter(id, &g, &content);
        assert!(
            (0..6000)
                .step_by(5)
                .all(|t| leaves(&art, &content, &field, t).is_empty()),
            "{id}"
        );
    }
}

#[test]
fn an_anim_table_shows_every_frame_and_leaves_are_for_trees() {
    // A frame in neither list would never show: a variant belongs in a sprite of its own.
    let partial = TILES.replace(
        "[anim.test_palm]\nframes = [\"base\", \"w1\"]",
        "[anim.test_palm]\nframes = [\"base\"]",
    );
    let Err(errors) = load(&partial, SPRITES) else {
        panic!("the content is refused");
    };
    assert!(
        errors.iter().any(|e| e.starts_with(
            "data/tiles.toml: anim test_palm: frame w1 is in neither frames nor night"
        )),
        "{errors:?}"
    );
    let ground = format!(
        "{TILES}\n[[tile]]\nid = \"test_leafy_sand\"\nsprite = \"sand\"\nwalk = true\n\
         glyph = \"~\"\ncolor = \"red\"\nleaves = \"test_leaf\"\n\n[[tile]]\nid = \"test_bare\"\n\
         sprite = \"test_tree\"\nwalk = false\nglyph = \"%\"\ncolor = \"red\"\nlayer = \"object\"\n\
         leaves = \"no_such_leaf\"\n"
    );
    let Err(errors) = load(&ground, SPRITES) else {
        panic!("the content is refused");
    };
    for want in [
        "tile test_leafy_sand: leaves are only for objects (layer = \"object\")",
        "tile test_bare: no leaf sprite no_such_leaf",
    ] {
        assert!(errors.iter().any(|e| e == want), "{want}: {errors:?}");
    }
}

#[test]
fn no_leaf_appears_or_vanishes_in_mid_air() {
    let (art, content) = load(TILES, SPRITES).expect("content loads");
    let g = game(&content);
    let field = Field::enter("windy", &g, &content);
    let mut prev = flying(&art, &content, &field, 0, ALL);
    let (mut started, mut crowded) = (0, 0);
    for t in 1..4000 {
        let now = flying(&art, &content, &field, t, ALL);
        crowded += usize::from(now.len() >= 2);
        for (tree, &age) in &now {
            if age == 0 {
                started += 1;
            } else {
                assert_eq!(
                    prev.get(tree),
                    Some(&(age - 1)),
                    "frame {t}: the leaf of {tree:?} appeared at age {age}"
                );
            }
        }
        for (tree, &age) in &prev {
            if age < LEAF_LIFE - 1 {
                assert_eq!(
                    now.get(tree),
                    Some(&(age + 1)),
                    "frame {t}: the leaf of {tree:?} vanished at age {age}"
                );
            }
        }
        prev = now;
    }
    // The grove is dense enough that leaves keep leaving, often more than one at a time.
    assert!(
        started >= 10 && crowded > 100,
        "{started} leaves left, {crowded} frames with two or more in the air"
    );
}

#[test]
fn whether_a_leaf_flies_does_not_depend_on_the_view() {
    let (art, content) = load(TILES, SPRITES).expect("content loads");
    let g = game(&content);
    let field = Field::enter("windy", &g, &content);
    // A view in the middle of the grove, with trees on every side of it.
    let view = (12, 8, 35, 23);
    let (left, top) = (view.0 * TILE, view.1 * TILE);
    let (right, bottom) = ((view.2 + 1) * TILE, (view.3 + 1) * TILE);
    let key = |l: &Leaf| (l.tree, l.age, l.item.x, l.item.y);
    for t in 0..3000 {
        let all: BTreeSet<_> = leaves(&art, &content, &field, t).iter().map(key).collect();
        let part: BTreeSet<_> = Painter::new(&art, &content, &field, t)
            .leaves(view)
            .iter()
            .map(key)
            .collect();
        // Every leaf drawn for the view is the leaf of the whole map, and every leaf of the
        // whole map that shows in the view is drawn for it, wherever its tree is.
        assert!(part.is_subset(&all), "frame {t}");
        for l in &all {
            let sp = art.sprite("test_leaf").unwrap();
            let (x, y) = (l.2, l.3);
            let shows =
                x + sp.width as i32 > left && x < right && y + sp.height as i32 > top && y < bottom;
            assert!(
                !shows || part.contains(l),
                "frame {t}: the leaf of {:?} is missing",
                l.0
            );
        }
    }
}
