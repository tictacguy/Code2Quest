//! People on the ground (`pose = "fallen"` on a placement): they lie still at their spot,
//! never wander or glance about, and still answer when spoken to. Only a sprite with a
//! `fallen` frame can lie down, and only a placement on a map, not a schedule.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use code2quest::rng::Rng;

/// A yard with someone lying on the ground at (4,1), in a sprite drawn with a fallen frame.
const YARD: &str = r#"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..........
..........
..........
'''

[[npcs]]
npc = "test_lying"
at = [4, 1]
wander = 3
pose = "fallen"

[legend]
"." = "grass"
"#;

const NPCS: &str = r#"
[[npc]]
id = "test_lying"
name = "Lying"
sprite = "mother"
species = "Human"
age = 40
occupation = "Test"
talk = [{ when = ["!flag:test_never"], node = "a" }]

[npc.nodes.a]
say = [["She does not move."]]
"#;

fn assets(yard: &str, npcs: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([
            ("data/maps/yard.toml".to_string(), yard.to_string()),
            ("data/npcs/test_fallen.toml".to_string(), npcs.to_string()),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(yard: &str, npcs: &str) -> Result<Content, Vec<String>> {
    let a = assets(yard, npcs);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

fn yard() -> App {
    let a = assets(YARD, NPCS);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    app.warp("yard", 3, 1);
    for _ in 0..5 {
        app.tick();
    }
    app.session.as_mut().unwrap().banner = None;
    app
}

#[test]
fn someone_fallen_lies_still_and_still_answers() {
    let mut app = yard();
    let content = app.ctx.content.clone();
    let s = app.session.as_mut().unwrap();
    let i = s.field.npc_at(4, 1).expect("lying at their spot");
    let n = &s.field.npcs[i];
    assert!(n.fallen);
    assert_eq!(n.wander, 0, "no wandering on the ground");
    let facing = n.facing;
    let mut rng = Rng::new(3);
    for _ in 0..2000 {
        s.field.tick_npcs(&mut rng, &[(3, 1)], &content);
    }
    let n = &s.field.npcs[i];
    assert_eq!(
        (n.x, n.y, n.facing),
        (4, 1, facing),
        "not a step, not a glance"
    );

    s.g.facing = Dir::Right;
    app.press(Act::Confirm);
    for _ in 0..60 {
        app.tick();
    }
    assert!(matches!(app.stack.last(), Some(Mode::Talk(_))));
    assert!(demo::said(&app).contains("She does not move."));
}

#[test]
fn only_a_sprite_with_a_fallen_frame_lies_down_and_only_on_a_map() {
    assert!(load(YARD, NPCS).is_ok());
    let no_frame = NPCS.replace("sprite = \"mother\"", "sprite = \"child_b\"");
    assert_eq!(
        load(YARD, &no_frame).unwrap_err(),
        ["map yard: npc test_lying: sprite child_b has no fallen frame"]
    );
    let asleep = YARD.replace("pose = \"fallen\"", "pose = \"sleep\"");
    assert_eq!(
        load(&asleep, NPCS).unwrap_err(),
        ["map yard: npc test_lying: sleep is for a schedule, not a place on a map"]
    );
    let scheduled = NPCS.replace(
        "occupation = \"Test\"\n",
        "occupation = \"Test\"\nschedule = [{ time = \"day\", map = \"yard\", at = [6, 1], activity = \"lying\", pose = \"fallen\" }]\n",
    );
    let errors = load(YARD, &scheduled).unwrap_err();
    assert!(
        errors.contains(
            &"npc test_lying: fallen is for a place on a map, not a schedule".to_string()
        ),
        "{errors:?}"
    );
}
