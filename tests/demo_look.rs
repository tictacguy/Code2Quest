//! The demo game behind `c2q-art` and the README pictures dresses its hero as a new game
//! does: the first option of every appearance part, except for its hair.

use code2quest::app::{Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::Art;

/// The real content, with the default tunic (Sea Blue) made red: its whole `recolor` line
/// is replaced, whatever colours it has today.
fn red_by_default() -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/appearance.toml" {
                make_red(t)
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn make_red(text: &str) -> String {
    let start = text
        .find("id = \"tunic_blue\"")
        .expect("appearance.toml has the tunic_blue entry");
    let end = text[start..]
        .find("[[appearance]]")
        .map_or(text.len(), |e| start + e);
    let line = text[start..end]
        .lines()
        .find(|l| l.starts_with("recolor"))
        .expect("tunic_blue has a recolor line");
    let at = start + text[start..end].find(line).unwrap();
    let red = format!(
        "{}recolor = [[\"b\", \"r\"]]{}",
        &text[..at],
        &text[at + line.len()..]
    );
    assert_ne!(red, text, "the default tunic was changed");
    red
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
