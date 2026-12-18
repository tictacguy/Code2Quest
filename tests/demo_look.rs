//! The demo game behind `c2q-art` and the README pictures dresses its hero as a new game
//! does: the first option of every appearance part, except for its hair.

use code2quest::app::{Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::Art;

/// The real content, with the default tunic made red.
fn red_by_default() -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/appearance.toml" {
                t.replacen(
                    "id = \"tunic_blue\"\nname = \"Sea Blue\"\npart = \"tunic\"\nrecolor = []",
                    "id = \"tunic_blue\"\nname = \"Sea Blue\"\npart = \"tunic\"\nrecolor = [[\"b\", \"r\"]]",
                    1,
                )
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

#[test]
fn the_demo_hero_wears_the_default_look() {
    let a = red_by_default();
    let art = Art::load(&a).unwrap();
    let content = Content::load(&a, &art).unwrap();
    let defaults = content.look(|_| 0);
    assert!(defaults.contains(&('b', 'r')), "the edit took");
    let hair: Vec<(char, char)> = content
        .appearances
        .iter()
        .filter(|x| x.part == "hair")
        .nth(1)
        .unwrap()
        .recolor
        .clone();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let ctx = Ctx::new(art, content, Settings::default(), keys);
    let g = demo::demo_game(&ctx);
    let worn = &g.hero().recolor;
    assert!(worn.contains(&('b', 'r')), "the default tunic: {worn:?}");
    for pair in &hair {
        assert!(worn.contains(pair), "the demo's own hair: {worn:?}");
    }
}
