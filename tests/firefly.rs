//! A charm with a follower: while an active member wears it, a little creature trails the
//! party on the map at dusk and at night under the open sky, giving a little light. Only for
//! the eye. The sprite here is test art.

use code2quest::app::{App, Ctx, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::GameTime;
use code2quest::input::Keymap;
use code2quest::render::Art;
use ratatui::layout::Rect;

const CHARM: &str = r#"
[[item]]
id = "zz_firefly_charm"
name = "Test Charm"
kind = "armor"
description = "A charm with a light."
slot = "accessory"
class = "any"
follower = "zz_firefly"
"#;

fn firefly() -> String {
    let mut out = String::from("sprite zz_firefly\nsize 6 6\n");
    for f in 0..4 {
        out.push_str(&format!("frame f{f}\n"));
        for _ in 0..6 {
            out.push_str("KKKKKK\n");
        }
    }
    out
}

fn assets(item: &str, sprite: bool) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.push(("data/items/zz_charm.toml".into(), item.into()));
    if sprite {
        files.push(("assets/sprites/zz_firefly.sprite".into(), firefly()));
    }
    Assets::from_files(files)
}

fn load(item: &str, sprite: bool) -> Result<Content, Vec<String>> {
    let a = assets(item, sprite);
    let art = Art::load(&a).unwrap();
    Content::load(&a, &art)
}

fn app() -> App {
    let a = assets(CHARM, true);
    let art = Art::load(&a).unwrap();
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        effects: false,
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    let g = demo::demo_game(&app.ctx);
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
    app
}

/// The map drawn on `map` at `hour`, with the charm worn by the first active member or not.
fn draw(map: &str, at: (i32, i32), hour: u64, worn: bool) -> Vec<code2quest::render::Rgb> {
    let mut app = app();
    app.warp(map, at.0, at.1);
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.time = GameTime(24 * 60 + hour * 60);
    let first = s.g.active[0].clone();
    let member = s.g.party.iter_mut().find(|c| c.id == first).unwrap();
    if worn {
        member
            .equipment
            .slots
            .insert("accessory".into(), "zz_firefly_charm".into());
    } else {
        member.equipment.slots.remove("accessory");
    }
    let s = app.session.as_ref().unwrap();
    view::map_canvas(&app, s, Rect::new(0, 0, 80, 30)).pixels
}

#[test]
fn the_firefly_shows_at_dusk_and_at_night_outdoors_only() {
    // Outside Thornwick.
    let (map, at) = ("vale", (66, 78));
    assert_ne!(
        draw(map, at, 23, true),
        draw(map, at, 23, false),
        "at night"
    );
    assert_ne!(draw(map, at, 18, true), draw(map, at, 18, false), "at dusk");
    assert_eq!(
        draw(map, at, 12, true),
        draw(map, at, 12, false),
        "not by day"
    );
    assert_eq!(
        draw(map, at, 6, true),
        draw(map, at, 6, false),
        "not at dawn"
    );
    // Indoors there is no sky to see it against.
    let inn = draw("hal_house", (6, 4), 23, true);
    assert_eq!(inn, draw("hal_house", (6, 4), 23, false), "not indoors");
}

#[test]
fn the_check_wants_the_follower_sprite_and_a_worn_item() {
    assert!(load(CHARM, true).is_ok());
    let e = load(CHARM, false).unwrap_err();
    assert!(
        e.iter()
            .any(|e| e.contains("item zz_firefly_charm: no sprite zz_firefly for its follower")),
        "{e:?}"
    );
    let loose = CHARM.replace("slot = \"accessory\"\n", "");
    let e = load(&loose, true).unwrap_err();
    assert!(
        e.iter()
            .any(|e| e.contains("item zz_firefly_charm: a follower needs an item that is worn")),
        "{e:?}"
    );
}
