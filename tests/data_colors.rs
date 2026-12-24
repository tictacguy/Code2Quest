//! Colours written in the data are in the palette: a tile's `color`, which the maps are drawn
//! with, and the keys of a `recolor`.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::render::Art;

/// The game's data with `file` changed by `edit`.
fn load(file: &str, edit: impl Fn(&str) -> String) -> Result<Content, Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == file { edit(t) } else { t.to_string() };
            (p.to_string(), t)
        })
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    Content::load(&a, &Art::load(&a).expect("art loads"))
}

#[test]
fn a_tiles_color_is_in_the_palette() {
    let tile = |t: &str, color: &str| {
        format!(
            "{t}\n[[tile]]\nid = \"test_tile\"\nsprite = \"rune_pillar\"\nwalk = false\nencounter = 0.0\nglyph = \"O\"\ncolor = \"{color}\"\nlayer = \"object\"\n"
        )
    };
    assert!(load("data/tiles.toml", |t| tile(t, "rune")).is_ok());
    assert_eq!(
        load("data/tiles.toml", |t| tile(t, "runne")).unwrap_err(),
        ["tile test_tile: color: no colour runne"]
    );
}

#[test]
fn recolor_keys_are_in_the_palette() {
    let npc = |t: &str, to: &str| {
        format!(
            "{t}\n[[npc]]\nid = \"test_dyed\"\nname = \"Dyed\"\nsprite = \"child_b\"\nrecolor = [[\"K\", \"{to}\"]]\nspecies = \"Human\"\nage = 30\noccupation = \"Test\"\ntalk = [{{ node = \"a\" }}]\n\n[npc.nodes.a]\nsay = [[\"Hello.\"]]\n"
        )
    };
    let file = "data/npcs/thornwick.toml";
    assert!(load(file, |t| npc(t, "K")).is_ok());
    assert_eq!(
        load(file, |t| npc(t, "§")).unwrap_err(),
        ["npc test_dyed: colour keys must be in the palette"]
    );
}

#[test]
fn an_enemys_recolor_keys_are_too() {
    let foe = |to: &str| {
        let all = Assets::embedded();
        let bosses = all.get("data/enemies/bosses.toml").unwrap();
        let line = bosses.lines().find(|l| l.starts_with("recolor = "));
        let dyed = format!("recolor = [[\"K\", \"{to}\"]]");
        bosses.replacen(line.expect("a recoloured boss"), &dyed, 1)
    };
    assert!(load("data/enemies/bosses.toml", |_| foe("K")).is_ok());
    let errors = load("data/enemies/bosses.toml", |_| foe("§")).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("enemy "), "{errors:?}");
    assert!(errors[0].ends_with(": colour keys must be in the palette"));
}
