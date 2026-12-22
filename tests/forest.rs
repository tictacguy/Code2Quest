//! Woods made of trees: every cell of a wood tile has a tree, and the trees hide no one and
//! nothing a player needs to see.

use code2quest::app::mapdraw::{GHOST_FROM, Item, Painter, TILE, hidden};
use code2quest::app::view::person_item;
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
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
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, content);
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
    for (nid, n) in &content.npcs {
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
            let who = person_item(&art, &sprite, Vec::new(), (at.0 * TILE, at.1 * TILE), "down_0".into());
            let h = hidden(&art, &who, &woods);
            if h > 0.5 {
                bad.push(format!("{id} {at:?} {what}: {:.0}% hidden", h * 100.0));
            }
        }
    }
    assert!(bad.is_empty(), "{} hidden by the woods:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn the_woods_hide_no_object() {
    let (art, content) = load();
    let g = game(&content);
    let mut bad = Vec::new();
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        let (woods, objects) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        for o in &objects {
            let h = hidden(&art, o, &woods);
            if h > 0.5 {
                let cell = ((o.x + 8).div_euclid(TILE), (o.feet - 1).div_euclid(TILE));
                bad.push(format!("{id} {cell:?} {}: {:.0}% hidden", o.sprite, h * 100.0));
            }
        }
    }
    assert!(bad.is_empty(), "{} objects hidden by the woods:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn no_more_than_three_bushes_alike_in_a_row() {
    let (art, content) = load();
    let g = game(&content);
    let low: BTreeSet<&str> = content
        .tiles
        .iter()
        .filter_map(|t| t.forest.as_ref())
        .flat_map(|f| f.low.iter().map(String::as_str))
        .collect();
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        let (woods, _) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        let mut bushes: Vec<&Item> = woods.iter().filter(|o| low.contains(o.sprite.as_str())).collect();
        bushes.sort_by_key(|o| (o.feet, o.x));
        let mut run = 1;
        for w in bushes.windows(2) {
            let (a, b) = (w[0], w[1]);
            let alike = a.feet == b.feet && a.sprite == b.sprite && a.frame == b.frame;
            run = if alike && (b.x - a.x - TILE).abs() <= 6 { run + 1 } else { 1 };
            assert!(run <= 3, "{id}: four bushes alike in a row, ending at x {} y {}", b.x, b.feet);
        }
    }
}

#[test]
fn a_woods_edge_stands_on_the_ground_around_it() {
    let (_, content) = load();
    let g = game(&content);
    let wood = |f: &Field, x: i32, y: i32| f.tile(x, y).is_none_or(|t| content.tile(t).forest.is_some());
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
                if wood(&f, x - 1, y) && wood(&f, x + 1, y) && wood(&f, x, y - 1) && wood(&f, x, y + 1) {
                    assert!(own, "{id} ({x},{y}): inside the wood, its own ground");
                    inner += 1;
                } else {
                    assert!(!own, "{id} ({x},{y}): at the edge, the ground around it");
                    edge += 1;
                }
            }
        }
        assert!(inner > 0 && edge > 0, "{id}: {inner} inside, {edge} at the edge");
    }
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
