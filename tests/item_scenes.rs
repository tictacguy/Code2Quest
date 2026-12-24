//! Key items that play a scene when used while exploring (`scene` in their `use`), texts
//! that change with the story (`description_when` of an item and of a companion), and the
//! name over the words of a warp that stays shut (`blocked_speaker`).

use code2quest::app::menu::{Menu, Page};
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, TextWhen};
use code2quest::field::{Field, Step};
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::lang::Lang;
use code2quest::render::Art;

/// A shell that plays a scene, and whose description changes twice.
const SHELL: &str = r#"
[[item]]
id = "test_shell"
name = "Test shell"
kind = "key"
description = "It might be worth something."
description_when = [
  { when = ["flag:test_heard", "flag:test_home"], text = "It is home." },
  { when = ["flag:test_heard"], text = "It was someone." },
]

[item.use]
scene = "test_listen"
"#;

const LISTEN: &str = r#"
[[scene]]
id = "test_listen"
start = "a"

[scene.nodes.a]
say = [["You hold it to your ear."]]
do = ["set:test_heard"]
"#;

/// A yard with a shut way on its right.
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

[[warps]]
at = [5, 1]
to = "yard"
pos = [1, 1]
when = ["flag:test_open"]
blocked = "Nobody goes in."
blocked_speaker = "pell"

[legend]
"." = "grass"
"#;

fn assets(item: &str, scene: &str, yard: &str, italian: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = match p {
                "data/items/keys.toml" => format!("{t}\n{item}"),
                "data/lang/it/items/keys.toml" => format!("{t}\n{italian}"),
                _ => t.to_string(),
            };
            (p.to_string(), t)
        })
        .chain([
            ("data/scenes/test_items.toml".to_string(), scene.to_string()),
            ("data/maps/yard.toml".to_string(), yard.to_string()),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(item: &str, scene: &str, yard: &str) -> Result<Content, Vec<String>> {
    let a = assets(item, scene, yard, "");
    Content::load(&a, &Art::load(&a).expect("art loads"))
}

/// The yard, with the shell in the bag and no other key item.
fn app() -> App {
    let a = assets(SHELL, LISTEN, YARD, "");
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    app.warp("yard", 4, 1);
    let s = app.session.as_mut().unwrap();
    s.g.inventory.clear();
    s.g.add_item("test_shell", 1);
    app
}

/// Opens the bag on its key items.
fn open_keys(app: &mut App) {
    let menu = Menu::open(app, Page::Items);
    app.stack.push(Mode::Menu(Box::new(menu)));
    app.press(Act::Left);
}

fn screen(app: &App) -> String {
    demo::text(&demo::render(app, 160, 45))
}

fn set(app: &mut App, flag: &str) {
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert(flag.to_string());
}

#[test]
fn using_a_key_item_leaves_the_menu_for_its_scene_and_keeps_the_item() {
    let mut app = app();
    open_keys(&mut app);
    assert!(screen(&app).contains("Only while exploring."));
    let depth = app.stack.len();
    for _ in 0..2 {
        app.press(Act::Confirm);
        assert_eq!(app.stack.len(), depth, "the scene in place of the menu");
        assert_eq!(demo::said(&app), "You hold it to your ear.");
        let g = &app.session.as_ref().unwrap().g;
        assert_eq!(g.count("test_shell"), 1, "still in the bag");
        for _ in 0..5 {
            if matches!(app.stack.last(), Some(Mode::Talk(_))) {
                app.press(Act::Confirm);
            }
        }
        assert!(matches!(app.stack.last(), Some(Mode::Explore)));
        assert!(app.session.as_ref().unwrap().g.flags.contains("test_heard"));
        open_keys(&mut app);
    }
}

#[test]
fn a_description_is_the_first_whose_conditions_hold() {
    let mut app = app();
    open_keys(&mut app);
    assert!(screen(&app).contains("It might be worth something."));
    set(&mut app, "test_heard");
    let text = screen(&app);
    assert!(text.contains("It was someone."), "{text}");
    assert!(!text.contains("It might be worth something."), "{text}");
    set(&mut app, "test_home");
    let text = screen(&app);
    assert!(text.contains("It is home."), "{text}");
}

#[test]
fn a_companions_story_changes_too() {
    let mut app = app();
    let g = &mut app.session.as_mut().unwrap().g;
    let id = g.party[1].id.clone();
    let comp = app.ctx.content.companions.get_mut(&id).unwrap();
    comp.bio = "Keeps quiet.".into();
    comp.description_when = vec![TextWhen {
        when: vec!["flag:test_heard".into()],
        text: "Told you everything.".into(),
    }];
    let menu = Menu::open(&app, Page::Status);
    app.stack.push(Mode::Menu(Box::new(menu)));
    app.press(Act::Right);
    assert!(screen(&app).contains("Keeps quiet."), "{}", screen(&app));
    set(&mut app, "test_heard");
    let text = screen(&app);
    assert!(text.contains("Told you everything."), "{text}");
    assert!(!text.contains("Keeps quiet."), "{text}");
}

#[test]
fn the_changing_texts_are_translated() {
    let a = assets(
        SHELL,
        LISTEN,
        YARD,
        r#"
[[item]]
id = "test_shell"
description_when = [{ text = "È a casa." }, { text = "Era qualcuno." }]
"#,
    );
    let art = Art::load(&a).expect("art loads");
    let c = Content::load_lang(&a, &art, Lang::It).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let d = &c.items["test_shell"].description_when;
    assert_eq!(d[0].text, "È a casa.");
    assert_eq!(d[1].text, "Era qualcuno.");
    assert_eq!(d[1].when, ["flag:test_heard"], "conditions as in English");
}

#[test]
fn a_shut_way_says_who_speaks() {
    let mut app = app();
    let c = &app.ctx.content;
    let g = &app.session.as_ref().unwrap().g;
    let Step::WarpRefused(why) = Field::enter("yard", g, c).step(g, Dir::Right, c) else {
        panic!("shut");
    };
    assert_eq!(why.speaker.as_deref(), Some("pell"));
    assert_eq!(why.text, "Nobody goes in.");

    // On the screen: the words, with the name above them.
    let pell = c.npcs["pell"].name.clone();
    app.press(Act::Right);
    assert!(matches!(app.stack.last(), Some(Mode::Talk(_))));
    assert_eq!(demo::said(&app), "Nobody goes in.");
    assert!(screen(&app).contains(&pell), "{}", screen(&app));
}

#[test]
fn the_check_refuses_what_makes_no_sense() {
    let ok = |r: Result<Content, Vec<String>>| r.map(|_| ()).unwrap_or_else(|e| panic!("{e:?}"));
    ok(load(SHELL, LISTEN, YARD));
    let item = |from: &str, to: &str| {
        assert!(SHELL.contains(from));
        load(&SHELL.replace(from, to), LISTEN, YARD).unwrap_err()
    };
    assert_eq!(
        item("\"test_listen\"", "\"test_nothing\""),
        ["item test_shell: unknown scene test_nothing"]
    );
    assert_eq!(
        item("kind = \"key\"", "kind = \"consumable\""),
        ["item test_shell: a scene is only for key items"]
    );
    assert_eq!(
        item("[item.use]", "[item.use]\nheal_hp = 5"),
        ["item test_shell: scene goes with no other use"]
    );
    let bad = item("[\"flag:test_heard\"]", "[\"item:test_none\"]");
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(
        bad[0].starts_with("item test_shell: description_when: "),
        "{bad:?}"
    );

    let yard = |from: &str, to: &str| {
        assert!(YARD.contains(from));
        load(SHELL, LISTEN, &YARD.replace(from, to)).unwrap_err()
    };
    assert_eq!(
        yard("\"pell\"", "\"nobody\""),
        ["map yard: warp at (5, 1): unknown blocked_speaker nobody"]
    );
    assert_eq!(
        yard("blocked = \"Nobody goes in.\"\n", ""),
        ["map yard: warp at (5, 1): blocked_speaker goes with blocked"]
    );
}

#[test]
fn nobody_walks_in_an_items_scene() {
    // A scene with people walking plays from one trigger on a map, and from nothing else.
    let walks = LISTEN.replace("\"set:test_heard\"", "\"appear:grunk:3:1\"");
    assert_ne!(walks, LISTEN);
    let yard = YARD.replace(
        "[legend]",
        "[[triggers]]\nid = \"listen\"\nat = [[8, 1]]\nscene = \"test_listen\"\n\n[legend]",
    );
    let unused = SHELL.replace("[item.use]\nscene = \"test_listen\"\n", "");
    assert_ne!(unused, SHELL);
    if let Err(e) = load(&unused, &walks, &yard) {
        panic!("from the trigger alone: {e:?}");
    }
    assert_eq!(
        load(SHELL, &walks, &yard).unwrap_err(),
        ["scene test_listen has walk or appear; it plays only from one map trigger"],
        "from the trigger and the item"
    );
}
