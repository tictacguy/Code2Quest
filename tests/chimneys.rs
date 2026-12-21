//! Roofs draw the chimney their tile names in data/tiles.toml, and none when it names none.

use code2quest::app::mapdraw::Painter;
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::Art;

/// A test hamlet with two houses in tiles, so there are roofs to draw whatever the real maps
/// are built from.
const HAMLET: &str = r#"
id = "hamlet"
name = "Hamlet"
kind = "town"
region = "Test"
grid = '''
............
.QQQQQ......
.QQQQQ.XXXX.
.qqqqq.XXXX.
.PPPPP.ZZZZ.
.......WWWW.
............
'''

[legend]
"." = "grass"
"Q" = "roof_thatch"
"q" = "roof_thatch_edge"
"X" = "roof_red_gable"
"Z" = "roof_red_gable_edge"
"P" = "wall_plaster"
"W" = "wall_wood"
"#;

/// The chimneys drawn on the test hamlet's roofs, by sprite name.
fn chimneys(edit: impl Fn(&mut Option<String>)) -> Vec<String> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([("data/maps/hamlet.toml".to_string(), HAMLET.to_string())])
        .collect::<Vec<(String, String)>>();
    let assets = Assets::from_files(files);
    let art = Art::load(&assets).unwrap();
    let mut content = Content::load(&assets, &art).unwrap();
    let roofs: Vec<String> = content
        .tiles
        .iter()
        .filter(|t| t.chimney.is_some())
        .map(|t| t.id.clone())
        .collect();
    assert!(!roofs.is_empty(), "some roof names a chimney");
    for t in content.tiles.iter_mut().filter(|t| roofs.contains(&t.id)) {
        edit(&mut t.chimney);
    }
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        &content,
    );
    let g = GameState::new(1, hero, &content);
    let f = Field::enter("hamlet", &g, &content);
    let names: Vec<String> = chimney_sprites(&art);
    Painter::new(&art, &content, &f, 0)
        .roofs((0, 0, f.width, f.height))
        .into_iter()
        .map(|i| i.sprite)
        .filter(|s| names.contains(s))
        .collect()
}

fn chimney_sprites(art: &code2quest::render::Art) -> Vec<String> {
    ["chimney", "chimney_stone", "chimney_brick", "chimney_pipe"]
        .iter()
        .filter(|n| art.sprite(n).is_some())
        .map(|n| n.to_string())
        .collect()
}

#[test]
fn a_roof_draws_the_chimney_its_tile_names() {
    let today = chimneys(|_| {});
    assert!(!today.is_empty(), "the hamlet has chimneys");
    assert!(today.iter().all(|c| c == "chimney"));
    let brick = chimneys(|c| *c = Some("chimney_brick".into()));
    assert_eq!(brick.len(), today.len(), "the same roofs, another chimney");
    assert!(brick.iter().all(|c| c == "chimney_brick"));
    assert!(
        chimneys(|c| *c = None).is_empty(),
        "no chimney named, none drawn"
    );
}

#[test]
fn check_reports_a_chimney_sprite_that_does_not_exist() {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                t.replacen(
                    "id = \"roof_red\"\n",
                    "id = \"roof_red\"\nchimney = \"chimney_nowhere\"\n",
                    1,
                )
                .replacen(
                    "autotile = \"roof\"\nchimney = \"chimney\"\n",
                    "autotile = \"roof\"\n",
                    1,
                )
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect::<Vec<(String, String)>>();
    let assets = Assets::from_files(files);
    let art = Art::load(&assets).unwrap();
    let errors = Content::load(&assets, &art).err().unwrap_or_default();
    assert!(
        errors
            .iter()
            .any(|e| e == "tile roof_red: no chimney sprite chimney_nowhere"),
        "{errors:?}"
    );
}
