//! Objects taller or wider than the usual tree reach into view from tiles outside it: the
//! map shows every one whose sprite crosses the view, however far away its own tile is, and
//! nothing of one that lies wholly outside.

use code2quest::app::mapdraw::{Painter, TILE, paint_items};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Rgb};

const MAGENTA: Rgb = Rgb(0xff, 0x00, 0xff);
/// The test tower: 18 tiles wide and 16 tall, solid, larger than any object in the game.
const TOWER_W: i32 = 288;
const TOWER_H: i32 = 256;
/// Where it stands on the meadow.
const AT: (i32, i32) = (30, 30);
/// The view, in pixels: the size the map is drawn at.
const VIEW: (i32, i32) = (320, 192);

fn tower_sprite() -> String {
    let mut s = format!("sprite test_tower\nsize {TOWER_W} {TOWER_H}\nframe base\n");
    for _ in 0..TOWER_H {
        s.push_str(&"m".repeat(TOWER_W as usize));
        s.push('\n');
    }
    s
}

const TOWER_TILE: &str = r#"
[[tile]]
id = "test_tower"
sprite = "test_tower"
walk = false
encounter = 0
glyph = "I"
color = "red"
tall = true
layer = "object"
shadow = false
"#;

/// A meadow of 64 x 64 tiles with the tower in it.
fn meadow() -> String {
    let mut grid = String::new();
    for y in 0..64 {
        for x in 0..64 {
            grid.push(if (x, y) == AT { 'I' } else { 'G' });
        }
        grid.push('\n');
    }
    format!(
        "id = \"meadow\"\nname = \"Meadow\"\nkind = \"town\"\nregion = \"Test\"\n\
         grid = '''\n{grid}'''\n\n[legend]\n\"G\" = \"grass\"\n\"I\" = \"test_tower\"\n"
    )
}

fn load() -> (Art, Content) {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                format!("{t}\n{TOWER_TILE}")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            (
                "assets/sprites/tiles/test_tower.sprite".to_string(),
                tower_sprite(),
            ),
            ("data/maps/meadow.toml".to_string(), meadow()),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    (art, content)
}

/// Whether anything of the tower shows in the view with its top left corner at `cam`.
fn shows(art: &Art, content: &Content, field: &Field, cam: (i32, i32)) -> bool {
    let (cam_x, cam_y) = cam;
    let win = (
        cam_x.div_euclid(TILE),
        cam_y.div_euclid(TILE),
        (cam_x + VIEW.0).div_euclid(TILE),
        (cam_y + VIEW.1).div_euclid(TILE),
    );
    let painter = Painter::new(art, content, field, 0);
    let mut items = painter.objects(win);
    let mut c = Canvas::new(VIEW.0 as usize, VIEW.1 as usize, MAGENTA);
    paint_items(
        &mut c,
        art,
        painter.palettes(&art.palette),
        &mut items,
        cam_x,
        cam_y,
    );
    (0..c.height).any(|y| (0..c.width).any(|x| c.get(x, y) != MAGENTA))
}

/// Whether the tower's sprite crosses the view, worked out from where it stands.
fn crosses(cam: (i32, i32)) -> bool {
    let left = AT.0 * TILE + TILE / 2 - TOWER_W / 2;
    let bottom = AT.1 * TILE + TILE;
    let top = bottom - TOWER_H;
    left < cam.0 + VIEW.0 && cam.0 < left + TOWER_W && top < cam.1 + VIEW.1 && cam.1 < bottom
}

#[test]
fn a_tall_wide_object_shows_while_any_of_it_is_in_view_and_only_then() {
    let (art, content) = load();
    assert_eq!(
        content.object_size,
        (TOWER_W as usize, TOWER_H as usize),
        "the tower is the largest object"
    );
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
    let field = Field::enter("meadow", &g, &content);

    let left = AT.0 * TILE + TILE / 2 - TOWER_W / 2;
    let bottom = AT.1 * TILE + TILE;
    let top = bottom - TOWER_H;
    let mid_x = left + TOWER_W / 2 - VIEW.0 / 2;
    let mid_y = top + TOWER_H / 2 - VIEW.1 / 2;
    // From above the top to below the feet, and from left of it to right of it, a pixel at
    // a time across each edge.
    let ys = (top - VIEW.1 - 20)..(bottom + 20);
    let xs = (left - VIEW.0 - 20)..(left + TOWER_W + 20);
    let mut shown = 0;
    let mut hidden = 0;
    for cam in ys.map(|y| (mid_x, y)).chain(xs.map(|x| (x, mid_y))).chain([
        (left - VIEW.0 + 1, top - VIEW.1 + 1),
        (left + TOWER_W - 1, bottom - 1),
    ]) {
        let want = crosses(cam);
        assert_eq!(
            shows(&art, &content, &field, cam),
            want,
            "view at {cam:?}: the tower {}",
            if want { "crosses it" } else { "is outside it" }
        );
        if want {
            shown += 1;
        } else {
            hidden += 1;
        }
    }
    assert!(shown > 100 && hidden > 20, "{shown} shown, {hidden} hidden");
}
