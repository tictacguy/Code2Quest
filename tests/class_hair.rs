//! Each class gives the new hero its own hair colour until the player picks one in the Look
//! step. A colour the player picked stays, whichever class follows, even the first option.

use code2quest::app::{App, Ctx, Mode, Settings, title};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::render::Art;

fn app() -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, Settings::default(), keys))
}

/// The creator, past the name, on the Look step with the cursor on the hair.
fn creator(app: &mut App) {
    let c = title::Create::new(app);
    app.stack = vec![Mode::Create(Box::new(c))];
    app.key(KeyEvent::from(KeyCode::Enter));
    let first = &app.ctx.content.appearances[0].part;
    assert_eq!(first, "hair", "the hair is the first part of the look");
}

/// Confirms every step left, so the hero is made and the game begins.
fn finish(app: &mut App) {
    for _ in 0..10 {
        if !matches!(app.stack.last(), Some(Mode::Create(_))) {
            return;
        }
        app.press(Act::Confirm);
    }
    panic!("the creator did not finish");
}

/// The hero's look with the given hair option and every other part at its default.
fn look_with_hair(app: &App, hair: &str) -> Vec<(char, char)> {
    let c = &app.ctx.content;
    let pick = c
        .appearances
        .iter()
        .filter(|a| a.part == "hair")
        .position(|a| a.id == hair)
        .unwrap_or_else(|| panic!("{hair} is a hair colour"));
    c.look(|part| if part == "hair" { pick } else { 0 })
}

fn hero(app: &App) -> (String, Vec<(char, char)>) {
    let h = app.session.as_ref().expect("the game began").g.hero();
    (h.class.clone(), h.recolor.clone())
}

#[test]
fn every_class_gives_its_own_hair_while_the_player_has_not_picked_one() {
    let classes: Vec<(String, String)> = app()
        .ctx
        .content
        .classes
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                c.hair.clone().expect("every class has a hair"),
            )
        })
        .collect();
    assert_eq!(classes.len(), 8);
    for (k, (class, hair)) in classes.iter().enumerate() {
        let mut app = app();
        creator(&mut app);
        app.press(Act::Confirm);
        for _ in 0..k {
            app.press(Act::Down);
        }
        finish(&mut app);
        assert_eq!(
            hero(&app),
            (class.clone(), look_with_hair(&app, hair)),
            "{class}"
        );
    }
}

#[test]
fn going_back_and_changing_class_without_picking_the_hair_changes_it_too() {
    let mut app = app();
    creator(&mut app);
    app.press(Act::Confirm);
    // The warrior, then back to the Look step without touching anything, then the mage.
    app.press(Act::Cancel);
    app.press(Act::Confirm);
    app.press(Act::Down);
    // On to the background, back again, and one more class down: the priest.
    app.press(Act::Confirm);
    app.press(Act::Cancel);
    app.press(Act::Down);
    finish(&mut app);
    assert_eq!(
        hero(&app),
        ("priest".to_string(), look_with_hair(&app, "hair_silver"))
    );
}

#[test]
fn the_hair_the_player_picked_stays_even_when_it_is_the_first_option() {
    // Plum, one step left of Brown: the paladin's Straw does not replace it.
    let mut app = app();
    creator(&mut app);
    app.press(Act::Left);
    app.press(Act::Confirm);
    for _ in 0..7 {
        app.press(Act::Down);
    }
    finish(&mut app);
    assert_eq!(
        hero(&app),
        ("paladin".to_string(), look_with_hair(&app, "hair_plum"))
    );

    // Brown on purpose, right and back left: the warrior's Black does not replace it.
    let mut app = self::app();
    creator(&mut app);
    app.press(Act::Right);
    app.press(Act::Left);
    app.press(Act::Confirm);
    finish(&mut app);
    assert_eq!(
        hero(&app),
        ("warrior".to_string(), look_with_hair(&app, "hair_brown"))
    );
}

#[test]
fn check_refuses_a_class_hair_that_is_not_a_hair_colour() {
    let cases = [
        ("hair_nowhere", "unknown hair hair_nowhere"),
        ("tunic_blue", "tunic_blue is not a hair colour"),
    ];
    for (hair, want) in cases {
        let files: Vec<(String, String)> = Assets::embedded()
            .under("", "")
            .map(|(p, t)| {
                let t = if p == "data/classes.toml" {
                    t.replacen("hair = \"hair_black\"", &format!("hair = \"{hair}\""), 1)
                } else {
                    t.to_string()
                };
                (p.to_string(), t)
            })
            .collect();
        let a = Assets::from_files(files);
        let art = Art::load(&a).expect("art loads");
        let errors = Content::load(&a, &art).err().unwrap_or_default();
        assert!(
            errors
                .iter()
                .any(|e| e == &format!("class warrior: {want}")),
            "{hair} should fail with {want:?}, got {errors:?}"
        );
    }
}
