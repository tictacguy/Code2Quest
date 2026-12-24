//! Grandpa's last page, which Vaedris keeps in the Hollow Wood: whoever beats her gets it, before
//! the end of Thornwick's chapter or after, and gets it once.

use code2quest::app::{App, Ctx, Mode, Session, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

const PAGE: &str = "tidewright_page_6";

/// A game in the Hollow Wood with Vaedris beaten, one step below the cells where she speaks.
fn wood(flags: &[&str]) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        text_speed: "instant".into(),
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    let mut g = demo::demo_game(&app.ctx);
    g.map = "rootmother_hollow".into();
    (g.x, g.y) = (7, 6);
    g.repel_steps = 1000;
    g.flags.remove("thornwick_done");
    g.flags.insert("rootmother_down".into());
    g.flags.extend(flags.iter().map(|f| f.to_string()));
    assert_eq!(g.count(PAGE), 0, "the game starts without the page");
    app.session = Some(Session::new(g, &app.ctx.content));
    app.stack = vec![Mode::Explore];
    app
}

/// Step up to where Vaedris speaks and back, reading whatever she says; true if she spoke.
fn visit(app: &mut App) -> bool {
    let mut spoke = false;
    for (act, y) in [(Act::Up, 5), (Act::Down, 6)] {
        app.press(act);
        for _ in 0..200 {
            app.tick();
            if matches!(app.stack.last(), Some(Mode::Talk(_))) {
                spoke = true;
                app.press(Act::Confirm);
            }
        }
        let g = &app.session.as_ref().unwrap().g;
        assert!(matches!(app.stack.last(), Some(Mode::Explore)));
        assert_eq!((g.x, g.y), (7, y), "the step was not taken");
    }
    spoke
}

fn has(app: &App, item: &str) -> u32 {
    app.session.as_ref().unwrap().g.count(item)
}

fn end_the_chapter(app: &mut App) {
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("thornwick_done".into());
}

#[test]
fn beaten_before_the_chapter_ends_she_gives_the_page_after_it_once() {
    let mut app = wood(&[]);
    assert!(visit(&mut app), "the gift");
    assert_eq!((has(&app, "rootheart"), has(&app, PAGE)), (1, 0));
    assert!(!visit(&mut app), "nothing more until the chapter is over");

    end_the_chapter(&mut app);
    assert!(visit(&mut app), "the page");
    assert_eq!((has(&app, "rootheart"), has(&app, PAGE)), (1, 1));
    assert!(!visit(&mut app), "the page comes once");
    assert_eq!(has(&app, PAGE), 1);
}

#[test]
fn beaten_after_the_chapter_she_gives_the_page_with_the_gift_once() {
    let mut app = wood(&["thornwick_done"]);
    assert!(visit(&mut app), "the gift");
    assert_eq!((has(&app, "rootheart"), has(&app, PAGE)), (1, 1));
    assert!(!visit(&mut app), "the page comes once");
    assert_eq!(has(&app, PAGE), 1);
}

#[test]
fn whoever_has_handed_the_pages_in_is_not_given_the_last_one_again() {
    let mut app = wood(&["thornwick_done"]);
    assert!(visit(&mut app), "the gift, with the page");
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(
        &[
            "quest:start:tidewright_pages".to_string(),
            "quest:done:tidewright_pages".to_string(),
        ],
        &content,
    );
    assert!(g.check("quest:tidewright_pages=done", &content));
    assert!(!visit(&mut app), "she has nothing left to give");
    assert_eq!(has(&app, PAGE), 1);
}
