//! The menu: a list of pages beside the page chosen. Tab opens it on the list, Enter moves
//! into the page and Esc back out; a page's own key opens that page alone. Items show the
//! picture the art gives them, or the one for their kind.

use code2quest::app::menu::{Menu, Page, item_icon};
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

fn menu(app: &App) -> Option<&Menu> {
    match app.stack.last() {
        Some(Mode::Menu(m)) => Some(m),
        _ => None,
    }
}

fn at(app: &App) -> (Page, bool) {
    let m = menu(app).expect("the menu is open");
    (m.page(), m.on_list())
}

#[test]
fn tab_opens_the_list_and_esc_steps_back_out() {
    let mut app = village();
    app.press(Act::Menu);
    assert_eq!(at(&app), (Page::Items, true), "on the list, at Items");
    app.press(Act::Down);
    assert_eq!(at(&app), (Page::Equip, true));
    app.press(Act::Confirm);
    assert_eq!(at(&app), (Page::Equip, false), "into the page");
    app.press(Act::Cancel);
    assert_eq!(at(&app), (Page::Equip, true), "back to the list");
    app.press(Act::Cancel);
    assert!(menu(&app).is_none(), "and closed");
    // Up from the top comes round to the bottom.
    app.press(Act::Menu);
    app.press(Act::Up);
    assert_eq!(at(&app), (Page::Quit, true));
}

#[test]
fn a_pages_key_opens_it_alone_and_jumps_to_it_on_the_list() {
    let mut app = village();
    app.press(Act::Journal);
    assert_eq!(at(&app), (Page::Quests, false), "the quests on their own");
    app.press(Act::Cancel);
    assert!(menu(&app).is_none(), "Esc closes what a key opened");

    // In the menu the key jumps to the page and into it.
    app.press(Act::Menu);
    app.press(Act::Character);
    assert_eq!(at(&app), (Page::Status, false), "a jump into the page");
    app.press(Act::Cancel);
    assert_eq!(at(&app), (Page::Status, true), "Esc goes back to the list");
    // A page with nothing to choose keeps the keys on the list.
    app.press(Act::Help);
    app.press(Act::Confirm);
    assert_eq!(at(&app), (Page::Keys, true));
}

#[test]
fn the_items_page_sorts_the_bag_into_tabs() {
    let mut app = village();
    app.press(Act::Inventory);
    let text = |app: &App| demo::text(&demo::render(app, 160, 45));
    let first = text(&app);
    assert!(first.contains("Consumables"), "{first}");
    assert!(
        !first.contains("Nothing here yet."),
        "the bag has things to use"
    );
    // The demo party carries no spare gear.
    app.press(Act::Right);
    assert!(text(&app).contains("Nothing here yet."));
    app.press(Act::Left);
    assert!(!text(&app).contains("Nothing here yet."));
}

/// A game whose art has an `items` sprite: a frame for the herb, one for consumables.
fn with_items_sprite() -> App {
    let rows = |c: char| format!("{}\n", c.to_string().repeat(16)).repeat(16);
    let sprite = format!(
        "sprite items\nsize 16 16\nframe herb\n{}frame type_consumable\n{}",
        rows('R'),
        rows('Y')
    );
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.push(("assets/sprites/items.sprite".into(), sprite));
    let a = Assets::from_files(files);
    let art = Art::load(&a).unwrap();
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, Settings::default(), keys))
}

#[test]
fn an_item_shows_its_own_picture_or_its_kinds() {
    let bg = code2quest::ui::PANEL;
    let app = with_items_sprite();
    let herb = item_icon(&app, "herb", bg).get(8, 8);
    let tonic = item_icon(&app, "tonic", bg).get(8, 8);
    let sword = item_icon(&app, "short_sword", bg).get(8, 8);
    assert_ne!(herb, tonic, "the herb has its own picture");
    assert_eq!(
        tonic,
        item_icon(&app, "bitterroot", bg).get(8, 8),
        "other consumables share their kind's"
    );
    assert!(
        sword != herb && sword != tonic,
        "no picture for weapons: the bag"
    );
    // Without the sprite every item is the bag.
    let plain = village();
    assert_eq!(
        item_icon(&plain, "herb", bg),
        item_icon(&plain, "short_sword", bg)
    );
}
