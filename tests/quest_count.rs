//! A quest that asks for things to gather counts what the bag holds: two gloomcap caps of
//! three read 2/3 on the side panel and in the journal, and the count goes down again if
//! one is sold or used.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::{App, Ctx, Mode, demo};

fn with_caps(n: u32) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    // The quest shows while whoever gives it is about.
    ctx.content.npcs.get_mut("rook").unwrap().parked = false;
    let mut app = demo::village(ctx);
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(&["quest:start:rook_remedy".to_string()], &content);
    // The newest quest is the one the side panel follows.
    g.add_item("gloomcap_cap", n);
    app
}

fn side_panel(app: &App) -> String {
    demo::text(&demo::render(app, 227, 64))
}

fn journal(app: &mut App) -> String {
    app.stack
        .push(Mode::Menu(Box::new(Menu::open(app, Page::Quests))));
    let text = demo::text(&demo::render(app, 227, 64));
    app.stack.pop();
    text
}

#[test]
fn gathered_caps_count_on_the_side_panel_and_in_the_journal() {
    for (n, want) in [(0, "(0/3)"), (2, "(2/3)")] {
        let mut app = with_caps(n);
        let side = side_panel(&app);
        assert!(side.contains(want), "{n} caps: side panel\n{side}");
        let quests = journal(&mut app);
        assert!(quests.contains(want), "{n} caps: journal\n{quests}");
    }
}

#[test]
fn the_count_follows_the_bag_down_as_well() {
    let mut app = with_caps(2);
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(&["take:gloomcap_cap:1".to_string()], &content);
    assert!(side_panel(&app).contains("(1/3)"));
}
