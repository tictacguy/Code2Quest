//! Woods made of trees: every cell of a wood tile has a tree, and the trees hide no one and
//! nothing a player needs to see.

use code2quest::app::mapdraw::{GHOST_FROM, Item, Painter, TILE, hidden};
use code2quest::app::view::person_item;
use code2quest::assets::Assets;
use code2quest::content::{Content, Layer, MapKind};
use code2quest::field::{Field, LONGEST_BUSH_ROW};
use code2quest::game::{Character, GameState};
use code2quest::render::Art;
use std::collections::BTreeSet;

fn load() -> (Art, Content) {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    (art, content)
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

/// The maps with a wood on them.
fn wooded(content: &Content) -> Vec<String> {
    content
        .maps
        .iter()
        .filter(|(_, m)| m.tiles.iter().any(|&t| content.tile(t).forest.is_some()))
        .map(|(id, _)| id.clone())
        .collect()
}

/// The places on a map a player needs to see, with what is there: where people stand at any
/// hour, chests, signs, levers, triggers and ways out.
fn places(content: &Content, id: &str) -> Vec<((i32, i32), String)> {
    let d = &content.maps[id].def;
    let mut out: Vec<((i32, i32), String)> = Vec::new();
    out.extend(d.npcs.iter().map(|p| (p.at, format!("person {}", p.npc))));
    // A parked NPC's schedule is never read.
    for (nid, n) in content.npcs.iter().filter(|(_, n)| !n.parked) {
        for s in n.schedule.iter().filter(|s| s.map == id) {
            out.push((s.at, format!("person {nid} ({})", s.activity)));
        }
    }
    out.extend(d.chests.iter().map(|c| (c.at, "chest".to_string())));
    out.extend(d.signs.iter().map(|s| (s.at, "sign".to_string())));
    out.extend(d.levers.iter().map(|l| (l.at, "lever".to_string())));
    out.extend(d.warps.iter().map(|w| (w.at, "way out".to_string())));
    for t in &d.triggers {
        out.extend(t.at.iter().map(|&at| (at, "trigger".to_string())));
    }
    out
}

fn whole(f: &Field) -> (i32, i32, i32, i32) {
    (0, 0, f.width - 1, f.height - 1)
}

#[test]
fn the_woods_hide_no_one_and_nothing_to_use() {
    let (art, content) = load();
    let g = game(&content);
    let sprite = content.classes[0].hero_sprite().to_string();
    let mut bad = Vec::new();
    let maps = wooded(&content);
    assert!(maps.len() >= 4, "wooded maps: {maps:?}");
    for id in &maps {
        let f = Field::enter(id, &g, &content);
        let (woods, _) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        for (at, what) in places(&content, id) {
            let who = person_item(
                &art,
                &sprite,
                Vec::new(),
                (at.0 * TILE, at.1 * TILE),
                "down_0".into(),
            );
            let h = hidden(&art, &who, &woods);
            if h > 0.5 {
                bad.push(format!("{id} {at:?} {what}: {:.0}% hidden", h * 100.0));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} hidden by the woods:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn the_woods_hide_nothing_in_the_way() {
    let (art, content) = load();
    let g = game(&content);
    let mut bad = Vec::new();
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        let (woods, objects) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        let hide: BTreeSet<&str> = content
            .tiles
            .iter()
            .filter_map(|t| t.forest.as_ref()?.low.as_ref())
            .flat_map(|l| l.hide.iter().map(String::as_str))
            .collect();
        for o in &objects {
            // What stands in the way, and not one a wood may hide (`Low::hide`: trees,
            // mountains). Its cell is the one under the middle of the sprite's bottom edge.
            let w = art.sprite(&o.sprite).map_or(TILE, |s| s.width as i32);
            let cell = (
                (o.x + w / 2).div_euclid(TILE),
                (o.feet - 1).div_euclid(TILE),
            );
            let Some(t) = f.tile(cell.0, cell.1).map(|t| content.tile(t)) else {
                continue;
            };
            if t.walk || hide.contains(t.id.as_str()) {
                continue;
            }
            let h = hidden(&art, o, &woods);
            if h > GHOST_FROM {
                bad.push(format!("{id} {cell:?} {}: {:.0}% hidden", t.id, h * 100.0));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} objects hidden by the woods:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Rows of bush cells longer than `LONGEST_BUSH_ROW` where a tree would hide something
/// wherever it stood: (map, first cell, why).
const LONG_BUSH_ROWS: &[(&str, (i32, i32), &str)] = &[];

#[test]
fn no_two_neighbouring_bushes_alike_and_no_long_straight_rows() {
    let (art, content) = load();
    let g = game(&content);
    let low: BTreeSet<&str> = content
        .tiles
        .iter()
        .filter_map(|t| t.forest.as_ref())
        .flat_map(|f| {
            f.low
                .iter()
                .flat_map(|l| l.bushes.iter().map(String::as_str))
        })
        .collect();
    let mut cells = 0;
    let (mut wrong, mut long) = (Vec::new(), Vec::new());
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        cells += f.bushes.len();
        // The bush in front never matches the one on its left nor the one above, so there are
        // never more than three alike in a row, across or down (never even two).
        for (&(x, y), &(front, _)) in &f.bushes {
            for n in [(x - 1, y), (x, y - 1)] {
                assert_ne!(
                    f.bushes.get(&n).map(|b| b.0),
                    Some(front),
                    "{id} ({x},{y}) and {n:?}"
                );
            }
        }
        // No row of bush cells longer than `LONGEST_BUSH_ROW`, but those `LONG_BUSH_ROWS`
        // lists, where no tree can stand in it without hiding something.
        let mut run: Vec<(i32, i32)> = Vec::new();
        let mut rows = Vec::new();
        let mut along: Vec<(i32, i32)> = f.bushes.keys().copied().collect();
        along.sort_by_key(|&(x, y)| (y, x));
        for (x, y) in along.into_iter().chain([(i32::MIN, i32::MIN)]) {
            if run.last().is_some_and(|&(px, py)| (px + 1, py) != (x, y)) {
                rows.push(std::mem::take(&mut run));
            }
            run.push((x, y));
        }
        for r in rows.iter().filter(|r| r.len() > LONGEST_BUSH_ROW) {
            let (x, y) = r[0];
            let row = format!("{id} row {y} from x {x}, {} cells", r.len());
            if LONG_BUSH_ROWS
                .iter()
                .any(|&(m, at, _)| m == id && at == (x, y))
            {
                long.push(row);
            } else {
                wrong.push(row);
            }
        }
        // No more than six bushes side by side standing at the same height.
        let (woods, _) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        let mut bushes: Vec<&Item> = woods
            .iter()
            .filter(|o| low.contains(o.sprite.as_str()))
            .collect();
        bushes.sort_by_key(|o| (o.feet, o.x));
        let mut run = 1;
        for w in bushes.windows(2) {
            let (a, b) = (w[0], w[1]);
            run = if a.feet == b.feet && (b.x - a.x - TILE).abs() <= 6 {
                run + 1
            } else {
                1
            };
            assert!(
                run <= 6,
                "{id}: a straight row of bushes ending at x {} y {}",
                b.x,
                b.feet
            );
        }
    }
    assert!(cells > 0, "no bushes anywhere");
    assert!(
        wrong.is_empty(),
        "rows of bushes too long:\n{}",
        wrong.join("\n")
    );
    assert_eq!(
        long.len(),
        LONG_BUSH_ROWS.len(),
        "a long row listed that is no longer there: {long:?}"
    );
}

#[test]
fn a_woods_edge_stands_on_the_ground_around_it() {
    let (_, content) = load();
    let g = game(&content);
    let wood = |f: &Field, x: i32, y: i32| {
        f.tile(x, y)
            .is_none_or(|t| content.tile(t).forest.is_some())
    };
    let mut bad = Vec::new();
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        let (mut inner, mut edge) = (0, 0);
        for y in 0..f.height {
            for x in 0..f.width {
                if !wood(&f, x, y) {
                    continue;
                }
                let ground = f.ground_under(&content, x, y).expect("ground");
                let own = content.tile(ground).forest.is_some();
                // Inside the wood its own ground shows between the trees, at its edge the ground
                // around it. Under low bushes either: the nearest other ground if there is one.
                let inside = wood(&f, x - 1, y)
                    && wood(&f, x + 1, y)
                    && wood(&f, x, y - 1)
                    && wood(&f, x, y + 1);
                if inside && f.bushes.contains_key(&(x, y)) {
                    continue;
                }
                if inside {
                    if !own {
                        bad.push(format!(
                            "{id} ({x},{y}): inside the wood, not its own ground"
                        ));
                    }
                    inner += 1;
                } else {
                    // Next to open ground, that ground. Against mountains or the map's border
                    // with no ground near, the wood's own will do.
                    let open = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                        .into_iter()
                        .filter_map(|(x, y)| f.tile(x, y).map(|t| content.tile(t)))
                        .any(|t| t.layer == Layer::Ground && t.forest.is_none());
                    if own && open {
                        bad.push(format!("{id} ({x},{y}): at the edge, its own ground"));
                    }
                    edge += 1;
                }
            }
        }
        assert!(
            inner > 0 && edge > 0,
            "{id}: {inner} inside, {edge} at the edge"
        );
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn someone_behind_a_tree_shows_through_and_in_front_does_not() {
    let (art, content) = load();
    let sprite = content.classes[0].hero_sprite().to_string();
    let tree = |feet: i32| {
        let sp = art.sprite("tree_c").unwrap();
        Item {
            feet,
            x: 8 - sp.width as i32 / 2 + 8,
            y: feet - sp.height as i32,
            sprite: "tree_c".into(),
            frame: sp.frames[0].name.clone(),
            recolor: Vec::new(),
            shadow: None,
            scenery: true,
            lit: false,
        }
    };
    let who = person_item(&art, &sprite, Vec::new(), (0, 0), "down_0".into());
    // A tree a cell lower stands in front and hides most of them: they show through.
    assert!(hidden(&art, &who, &[tree(who.feet + TILE)]) > GHOST_FROM);
    // The same tree a cell higher stands behind them: nothing to show.
    assert_eq!(hidden(&art, &who, &[tree(who.feet - TILE)]), 0.0);
    // Nothing in the way, nothing hidden.
    assert_eq!(hidden(&art, &who, &[]), 0.0);
}

/// The ground tiles and the declared grounds in the eight cells around (x, y).
fn ring(f: &Field, content: &Content, x: i32, y: i32) -> Vec<(usize, bool)> {
    let mut out = Vec::new();
    for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
        let Some(n) = f.tile(x + dx, y + dy).filter(|_| (dx, dy) != (0, 0)) else {
            continue;
        };
        let t = content.tile(n);
        match (&t.ground, t.layer) {
            (_, Layer::Ground) => out.push((n, true)),
            (Some(id), _) => out.extend(content.tile_index.get(id).map(|&g| (g, false))),
            _ => {}
        }
    }
    out
}

#[test]
fn every_object_outdoors_stands_on_some_ground() {
    // Where a sprite is see-through the ground under it shows; with none it would be ink.
    let (_, content) = load();
    let g = game(&content);
    let mut bad = Vec::new();
    let mut objects = 0;
    for (id, m) in &content.maps {
        if !matches!(m.def.kind, MapKind::Town | MapKind::Overworld) {
            continue;
        }
        let f = Field::enter(id, &g, &content);
        for y in 0..f.height {
            for x in 0..f.width {
                let Some(t) = f.tile(x, y) else { continue };
                if content.tile(t).layer == Layer::Ground {
                    continue;
                }
                objects += 1;
                if f.ground_under(&content, x, y).is_none() {
                    bad.push(format!("{id} ({x},{y}) {}", content.tile(t).id));
                }
            }
        }
    }
    assert!(objects > 1000, "{objects} objects");
    assert!(
        bad.is_empty(),
        "{} with no ground:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn in_the_sea_or_in_a_wood_an_object_takes_their_ground() {
    // A cliff's foot among water stays on the water, whatever ground the cliff's other
    // pieces declare; an object ringed mostly by wood stands in it.
    let (_, content) = load();
    let g = game(&content);
    let (mut sea, mut woods, mut bad) = (0, 0, Vec::new());
    for id in content.maps.keys() {
        let f = Field::enter(id, &g, &content);
        for y in 0..f.height {
            for x in 0..f.width {
                let Some(t) = f.tile(x, y) else { continue };
                let d = content.tile(t);
                if d.layer == Layer::Ground || d.ground.is_some() {
                    continue;
                }
                let around = ring(&f, &content, x, y);
                let count = |p: &dyn Fn(usize) -> bool, real: bool| {
                    around
                        .iter()
                        .filter(|&&(g, r)| p(g) && (r || !real))
                        .count()
                };
                let wood = |g: usize| content.tile(g).forest.is_some();
                let water = |g: usize| content.tile(g).water;
                let tiles = around.iter().filter(|&&(g, r)| r && !wood(g)).count();
                let under = f.ground_under(&content, x, y).map(|g| content.tile(g));
                if 2 * count(&wood, false) > around.len() {
                    woods += 1;
                    if under.is_none_or(|u| u.forest.is_none()) {
                        bad.push(format!("{id} ({x},{y}) {}: in a wood, not on it", d.id));
                    }
                } else if 2 * count(&water, true) > tiles && tiles > 0 {
                    sea += 1;
                    if under.is_none_or(|u| !u.water) {
                        bad.push(format!("{id} ({x},{y}) {}: in water, not on it", d.id));
                    }
                }
            }
        }
    }
    assert!(sea > 10 && woods > 100, "{sea} in water, {woods} in woods");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_trees_of_a_wood_stand_on_the_grid() {
    // As if everything were on a grid: each tree on the middle of its cell's bottom edge,
    // the rows not staggered and no tree strayed, at the north edge either.
    let (_, content) = load();
    let mut woods = 0;
    for d in &content.tiles {
        if let Some(f) = &d.forest {
            woods += 1;
            assert_eq!((f.shift, f.jitter), (0, (0, 0)), "{}", d.id);
            assert_eq!(f.north_edge, None, "{}", d.id);
        }
    }
    assert!(woods > 0);
    for id in ["forest", "forest_b", "pine_b"] {
        let d = content.tile(content.tile_index[id]);
        assert!(!d.jitter, "{id} strays from its cell");
    }
}
