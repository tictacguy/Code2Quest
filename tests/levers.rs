//! Levers and hidden passages on drawn maps: puzzles made of data, with flags and patches.

use code2quest::app::{App, Ctx, Mode, Settings};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::found_flag;
use code2quest::game::{Character, Dir, GameState};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

fn files(extra: &[(&str, String)]) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let more = extra
                .iter()
                .filter(|(e, _)| *e == p)
                .map(|(_, x)| x.as_str())
                .collect::<String>();
            (p.to_string(), format!("{t}{more}"))
        })
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(vale: &str) -> (Art, Result<Content, Vec<String>>) {
    let a = files(&[("data/maps/vale.toml", vale.to_string())]);
    let art = Art::load(&a).unwrap();
    let c = Content::load(&a, &art);
    (art, c)
}

/// Places on the Vale: a walkable tile with a walkable tile to its right (the lever goes
/// there), one beside a blocked tile to its right (the secret goes there), and a third tile
/// for the gate the lever opens.
struct Spots {
    stand: (i32, i32),
    lever: (i32, i32),
    by_wall: (i32, i32),
    wall: (i32, i32),
    gate: (i32, i32),
    ground: String,
}

fn spots() -> Spots {
    let a = Assets::embedded();
    let c = Content::load(&a, &Art::load(&a).unwrap()).unwrap();
    let m = c.map("vale");
    let walk = |x: i32, y: i32| c.walk_at(|x, y| m.tile_at(x, y), x, y);
    let all: Vec<(i32, i32)> = (1..m.height - 1)
        .flat_map(|y| (1..m.width - 1).map(move |x| (x, y)))
        .collect();
    let taken = |p: (i32, i32)| {
        m.def.signs.iter().any(|s| s.at == p) || m.def.chests.iter().any(|ch| ch.at == p)
    };
    let stand = *all
        .iter()
        .find(|&&(x, y)| walk(x, y) && walk(x + 1, y) && !taken((x + 1, y)))
        .unwrap();
    let by_wall = *all
        .iter()
        .rev()
        .find(|&&(x, y)| walk(x, y) && !walk(x + 1, y) && !taken((x + 1, y)))
        .unwrap();
    let gate = *all
        .iter()
        .find(|&&p| p != stand && p != (stand.0 + 1, stand.1) && p.1 > stand.1 + 2)
        .unwrap();
    let ground = c.tiles[m.tile_at(stand.0, stand.1).unwrap()].id.clone();
    Spots {
        stand,
        lever: (stand.0 + 1, stand.1),
        by_wall,
        wall: (by_wall.0 + 1, by_wall.1),
        gate,
        ground,
    }
}

/// An app on the Vale at `at`, facing right.
fn play(art: &Art, c: &Content, at: (i32, i32)) -> App {
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        text_speed: "instant".into(),
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art.clone(), c.clone(), settings, keys));
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.map = "vale".into();
    (g.x, g.y) = at;
    g.facing = Dir::Right;
    app.begin(g, None);
    let pending = std::mem::take(&mut app.queue);
    app.stack.extend(pending);
    app.stack.truncate(1);
    app
}

/// Press Confirm on what is in front, and return the lines shown (closing them).
fn confirm(app: &mut App) -> String {
    app.press(Act::Confirm);
    let pending = std::mem::take(&mut app.queue);
    app.stack.extend(pending);
    let text = match app.stack.last() {
        Some(Mode::Talk(_)) => {
            for _ in 0..5 {
                app.tick();
            }
            let buf = code2quest::app::demo::render(app, 160, 45);
            let shown = buf.content().iter().map(|c| c.symbol()).collect::<String>();
            format!("{shown}{}", code2quest::app::demo::said(app))
        }
        _ => String::new(),
    };
    app.stack.truncate(1);
    text
}

fn tile(app: &App, at: (i32, i32)) -> String {
    let s = app.session.as_ref().unwrap();
    let t = s.field.tile(at.0, at.1).unwrap();
    app.ctx.content.tiles[t].id.clone()
}

fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

#[test]
fn a_lever_sets_its_flag_and_the_map_follows() {
    let sp = spots();
    let vale = format!(
        r#"

[[patches]]
at = [{gx}, {gy}]
tile = "glowstones"
when = ["flag:sluice_open"]

[[levers]]
at = [{lx}, {ly}]
flag = "sluice_open"
text = ["The sluice grinds open."]
"#,
        gx = sp.gate.0,
        gy = sp.gate.1,
        lx = sp.lever.0,
        ly = sp.lever.1,
    );
    let (art, c) = load(&vale);
    let c = c.unwrap();
    let mut app = play(&art, &c, sp.stand);
    let gate_before = tile(&app, sp.gate);
    assert_eq!(tile(&app, sp.lever), "lever_up");

    assert!(confirm(&mut app).contains("The sluice grinds open."));
    assert!(flag(&app, "sluice_open"));
    assert_eq!(tile(&app, sp.lever), "lever_down");
    assert_eq!(tile(&app, sp.gate), "glowstones");

    // Pushed back, with the game's own line, and the gate closes again.
    assert!(confirm(&mut app).contains("You push the lever back."));
    assert!(!flag(&app, "sluice_open"));
    assert_eq!(tile(&app, sp.lever), "lever_up");
    assert_eq!(tile(&app, sp.gate), gate_before);
}

#[test]
fn a_lever_can_wait_for_a_key_and_stay_down() {
    let sp = spots();
    let vale = format!(
        r#"

[[levers]]
at = [{lx}, {ly}]
flag = "vault_open"
once = true
when = ["flag:has_crank"]
blocked = ["The lever has no handle."]
"#,
        lx = sp.lever.0,
        ly = sp.lever.1,
    );
    let (art, c) = load(&vale);
    let c = c.unwrap();
    let mut app = play(&art, &c, sp.stand);
    assert!(confirm(&mut app).contains("The lever has no handle."));
    assert!(!flag(&app, "vault_open"));
    app.session
        .as_mut()
        .unwrap()
        .g
        .flags
        .insert("has_crank".into());
    assert!(confirm(&mut app).contains("You pull the lever."));
    assert!(flag(&app, "vault_open"));
    assert!(confirm(&mut app).contains("The lever will not move back."));
    assert!(flag(&app, "vault_open"));
}

#[test]
fn a_secret_is_found_once_and_stays_found_by_its_id() {
    let sp = spots();
    let vale = format!(
        r#"

[[secrets]]
id = "hollow"
at = [{wx}, {wy}]
tile = "{ground}"
when = ["flag:has_lantern"]
"#,
        wx = sp.wall.0,
        wy = sp.wall.1,
        ground = sp.ground,
    );
    let (art, c) = load(&vale);
    let c = c.unwrap();
    let mut app = play(&art, &c, sp.by_wall);
    let wall = tile(&app, sp.wall);
    // Not yet: without its condition it is only a wall, and reads like one.
    assert!(!confirm(&mut app).contains("The cracked stone gives way"));
    assert_eq!(tile(&app, sp.wall), wall);
    app.session
        .as_mut()
        .unwrap()
        .g
        .flags
        .insert("has_lantern".into());
    assert!(confirm(&mut app).contains("The cracked stone gives way"));
    assert!(flag(&app, &found_flag("vale", "hollow")));
    assert_eq!(tile(&app, sp.wall), sp.ground);
    let s = app.session.as_ref().unwrap();
    assert!(s.field.walkable(sp.wall.0, sp.wall.1, &c, &s.g));
    // Found once: examining it again says nothing more.
    assert_eq!(confirm(&mut app), "");
    // A game that comes back finds it open.
    let g = app.session.as_ref().unwrap().g.clone();
    let f = code2quest::field::Field::enter("vale", &g, &c);
    assert_eq!(c.tiles[f.tile(sp.wall.0, sp.wall.1).unwrap()].id, sp.ground);
}

#[test]
fn levers_and_secrets_are_checked() {
    let sp = spots();
    let sign = c_sign();
    let vale = format!(
        r#"

[[levers]]
at = [{lx}, {ly}]
flag = " "
on = "nowhere_tile"
when = ["nonsense:x"]

[[levers]]
at = [{sx}, {sy}]
flag = "on_a_sign"

[[secrets]]
id = "a"
at = [{lx}, {ly}]
tile = "nowhere_tile"

[[secrets]]
id = "a"
at = [500, 500]
tile = "glowstones"
"#,
        lx = sp.lever.0,
        ly = sp.lever.1,
        sx = sign.0,
        sy = sign.1,
    );
    let (_, c) = load(&vale);
    let errs = c.unwrap_err().join("\n");
    for want in [
        "has no flag",
        "unknown tile nowhere_tile",
        "lever on_a_sign at",
        "shares its tile with something else",
        "secret a: unknown tile nowhere_tile",
        "secret a appears twice",
        "secret a at (500, 500) is outside the map",
    ] {
        assert!(errs.contains(want), "missing {want:?} in:\n{errs}");
    }
    // The bad condition is reported too.
    assert!(errs.contains("nonsense"), "{errs}");
}

/// Where a sign stands on the Vale.
fn c_sign() -> (i32, i32) {
    let a = Assets::embedded();
    let c = Content::load(&a, &Art::load(&a).unwrap()).unwrap();
    c.map("vale").def.signs[0].at
}

#[test]
fn lever_lines_can_be_translated() {
    let sp = spots();
    let vale = format!(
        "\n[[levers]]\nat = [{}, {}]\nflag = \"f\"\ntext = [\"Up it goes.\"]\ntext_off = [\"Down it goes.\"]\n",
        sp.lever.0, sp.lever.1
    );
    let a = files(&[
        ("data/maps/vale.toml", vale),
        (
            "data/lang/it/maps/vale.toml",
            "\n[[levers]]\ntext = [\"Su.\"]\ntext_off = [\"Giù.\"]\n".into(),
        ),
    ]);
    let art = Art::load(&a).unwrap();
    let it = Content::load_lang(&a, &art, code2quest::lang::Lang::It).unwrap();
    let l = &it.map("vale").def.levers[0];
    assert_eq!(
        (l.text[0].as_str(), l.text_off[0].as_str()),
        ("Su.", "Giù.")
    );
}
