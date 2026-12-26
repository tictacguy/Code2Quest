//! The menu: a list of pages beside the page chosen. Tab opens it on the list, Enter moves
//! into the page and Esc back out; a page's own key opens that page alone. Items show the
//! picture the art gives them, or the one for their kind.

use code2quest::app::menu::{Menu, Page, item_frame, item_icon};
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, ItemKind};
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

/// A game whose art has, in place of the real `items` sprite, the one given (if any).
fn with_items(sprite: Option<String>) -> App {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .filter(|(p, _)| !p.ends_with("/items.sprite"))
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    if let Some(sprite) = sprite {
        files.push(("assets/sprites/items.sprite".into(), sprite));
    }
    let a = Assets::from_files(files);
    let art = Art::load(&a).unwrap();
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, Settings::default(), keys))
}

/// A game whose art has an `items` sprite: a frame for the herb, one for consumables.
fn with_items_sprite() -> App {
    let rows = |c: char| format!("{}\n", c.to_string().repeat(16)).repeat(16);
    with_items(Some(format!(
        "sprite items\nsize 16 16\nframe herb\n{}frame type_consumable\n{}",
        rows('R'),
        rows('Y')
    )))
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
    let plain = with_items(None);
    assert_eq!(
        item_icon(&plain, "herb", bg),
        item_icon(&plain, "short_sword", bg)
    );
}

#[test]
fn the_art_pictures_every_item_and_every_kind() {
    let app = village();
    for id in app.ctx.content.items.keys() {
        assert_eq!(
            item_frame(&app, id),
            Some(id.as_str()),
            "{id} has its own picture"
        );
    }
    let items = app.ctx.art.sprite("items").expect("the items sprite");
    for kind in [
        "type_weapon",
        "type_body",
        "type_head",
        "type_shield",
        "type_accessory",
        "type_consumable",
        "type_key",
        "type_collectible",
    ] {
        assert!(items.frame(kind).is_some(), "a picture for {kind}");
    }
}

#[test]
fn the_world_behind_the_menu_and_the_shop_darkens_and_the_side_panel_does_not() {
    use code2quest::app::{DIM_BEHIND, town};
    use code2quest::render::{Rgb, png};
    let mut app = village();
    app.surface.set_cell_size((png::CW as u32, png::CH as u32));
    let shot = |app: &App| {
        let buf = demo::render(app, 227, 64);
        png::browser_shot(
            &buf,
            &app.surface.take_layers(),
            &app.surface.take_veils(),
            1,
        )
    };
    let before = shot(&app);
    // The map's top left corner lies outside both windows; the side panel is on the right.
    let (map, side) = ((2, 2), (before.width - 40, 300));
    let dark = |c: Rgb| c.lerp(Rgb(0, 0, 0), DIM_BEHIND);
    app.press(Act::Menu);
    let open = shot(&app);
    assert_eq!(
        open.get(map.0, map.1),
        dark(before.get(map.0, map.1)),
        "the map behind the menu"
    );
    assert_eq!(
        open.get(side.0, side.1),
        before.get(side.0, side.1),
        "the side panel"
    );
    app.press(Act::Cancel);
    assert!(menu(&app).is_none(), "the menu is closed");
    let sh = town::Shop::new(&app, "brannock_forge");
    app.stack.push(Mode::Shop(Box::new(sh)));
    let shop = shot(&app);
    assert_eq!(
        shop.get(map.0, map.1),
        dark(before.get(map.0, map.1)),
        "the map behind the shop"
    );
    assert_eq!(shop.get(side.0, side.1), before.get(side.0, side.1));
}

/// A game just begun, as the title's "new game" starts it, past its opening scene, with
/// nobody met and nothing in the codex or the chronicle.
fn new_game(lang: &str) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    let mut settings = ctx.settings.clone();
    settings.language = lang.into();
    ctx.set_settings(settings);
    let mut app = App::new(ctx);
    let c = code2quest::app::title::Create::new(&app);
    app.stack = vec![Mode::Create(Box::new(c))];
    let enter = code2quest::key::KeyEvent::from(code2quest::key::KeyCode::Enter);
    for _ in 0..40 {
        if app.session.is_some() {
            break;
        }
        app.key(enter);
        for _ in 0..5 {
            app.tick();
        }
    }
    assert!(app.session.is_some(), "the game starts");
    for _ in 0..400 {
        let q = std::mem::take(&mut app.queue);
        app.stack.extend(q);
        if !app.stack.iter().any(|m| matches!(m, Mode::Talk(_))) {
            break;
        }
        app.press(Act::Confirm);
        for _ in 0..3 {
            app.tick();
        }
    }
    // In the opening frames the family speaks, Gran teaches three runes and the codex and the
    // chronicle of deeds fill up: forget them all, for a game where nobody has been met and
    // nothing recorded yet.
    let s = app.session.as_mut().unwrap();
    s.g.runes.clear();
    s.g.lore.clear();
    s.g.world.chronicle.clear();
    for n in s.g.world.npcs.values_mut() {
        n.met = false;
    }
    app
}

#[test]
fn an_empty_list_says_so_inside_its_own_column() {
    use ratatui::style::Color;
    // The card beside the list (`kit::CARD`): with nothing met it holds no words at all.
    let card = Color::Rgb(0x27, 0x20, 0x38);
    for lang in ["en", "it"] {
        for page in [Page::Bestiary, Page::People, Page::Codex] {
            let (first, last) = match (page, lang) {
                (Page::Bestiary, "en") => ("No creatures", "yet."),
                (Page::Bestiary, _) => ("Ancora nessuna", "incontrata."),
                (Page::People, "en") => ("You haven't", "yet."),
                (Page::People, _) => ("Non hai", "nessuno."),
                (_, "en") => ("Nothing recorded", "yet."),
                _ => ("Ancora niente", "annotato."),
            };
            let mut app = new_game(lang);
            app.stack.push(Mode::Menu(Box::new(Menu::open(&app, page))));
            for (w, h) in [(227, 64), (160, 45), (100, 30)] {
                let at = format!("{lang} {page:?} {w}x{h}");
                let buf = demo::render(&app, w, h);
                let row = |y: u16| -> Vec<char> {
                    (0..w)
                        .map(|x| buf[(x, y)].symbol().chars().next().unwrap_or(' '))
                        .collect()
                };
                // Where the note begins, and the rows it may take.
                let (x0, y0) = (0..h)
                    .find_map(|y| {
                        let r: String = row(y).into_iter().collect();
                        r.find(first).map(|i| (r[..i].chars().count() as u16, y))
                    })
                    .unwrap_or_else(|| panic!("{at}: no note\n{}", demo::text(&buf)));
                let mut whole = String::new();
                for y in y0..(y0 + 3).min(h) {
                    // From the note to the menu's own right edge.
                    for x in x0..w {
                        let c = &buf[(x, y)];
                        if c.symbol() == "│" {
                            break;
                        }
                        assert!(
                            c.bg != card || c.symbol().trim().is_empty(),
                            "{at}: {:?} under the card at {x},{y}",
                            c.symbol()
                        );
                        whole.push_str(c.symbol());
                    }
                    whole.push(' ');
                }
                assert!(whole.contains(last), "{at}: the note is whole: {whole:?}");
            }
        }
    }
}

#[test]
fn a_carousel_shows_a_long_text_in_turn_and_comes_round_again() {
    use code2quest::ui::marquee;
    assert_eq!(marquee("Herb", 10, 0), "Herb");
    assert_eq!(marquee("Herb", 10, 977), "Herb", "what fits stays still");
    let text = "abcdefghij";
    assert_eq!(marquee(text, 4, 0), "abcd", "it starts on the start");
    assert_eq!(marquee(text, 4, 44), "abcd", "and rests there");
    assert_eq!(
        marquee(text, 4, 50),
        "bcde",
        "then moves a character at a time"
    );
    assert_eq!(marquee(text, 4, 85), "ij  ", "past the end comes a gap");
    assert_eq!(marquee(text, 4, 105), "  ab", "then the start again");
    assert_eq!(marquee(text, 4, 115), "abcd", "and the lap begins anew");
    for f in 0..115 {
        assert_eq!(
            marquee(text, 4, f).chars().count(),
            4,
            "frame {f}: never wider than its room"
        );
    }
}

/// The village, with every item given a name too long for its row.
fn long_names() -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    for d in ctx.content.items.values_mut() {
        d.name = format!(
            "{} from the far side of the salt marsh, past the mill and the drowned bell tower",
            d.name
        );
    }
    demo::village(ctx)
}

#[test]
fn the_chosen_item_runs_its_whole_name_and_the_others_end_in_an_ellipsis() {
    let mut app = long_names();
    app.press(Act::Inventory);
    let rows = |app: &App| -> Vec<String> {
        demo::text(&demo::render(app, 227, 64))
            .lines()
            .filter(|l| l.contains("salt") || l.contains("from the"))
            .map(str::to_string)
            .collect()
    };
    let still = rows(&app);
    let cut = still.iter().filter(|l| l.contains('…')).count();
    assert!(cut >= 2, "the other rows end in an ellipsis: {still:#?}");
    for _ in 0..100 {
        app.tick();
    }
    let later = rows(&app);
    let moved: Vec<_> = still.iter().zip(&later).filter(|(a, b)| a != b).collect();
    assert!(!moved.is_empty(), "the chosen row moves on");
    assert!(
        moved.iter().all(|(a, _)| !a.contains('…')),
        "only the chosen one moves: {moved:#?}"
    );
}

#[test]
fn enter_on_gear_leaves_its_description_on_the_card_alone() {
    let mut app = village();
    let gear = app
        .ctx
        .content
        .items
        .values()
        .find(|d| d.kind == code2quest::content::ItemKind::Weapon && d.description.len() > 60)
        .map(|d| (d.id.clone(), d.description.clone()))
        .expect("a weapon with a long description");
    app.session.as_mut().unwrap().g.add_item(&gear.0, 1);
    app.press(Act::Inventory);
    app.press(Act::Right);
    let before = demo::text(&demo::render(&app, 160, 45));
    app.press(Act::Confirm);
    let after = demo::text(&demo::render(&app, 160, 45));
    assert_eq!(
        before, after,
        "Enter changes nothing on screen: the card already says it"
    );
}

#[test]
fn the_world_while_away_says_what_moves_on_and_how_fast() {
    // The line runs on to a second one in the box, so it is looked for in two parts.
    for (lang, head, tail) in [
        (
            "en",
            "While the game is closed, a day passes for every 8 hours away, up to this many:",
            "spread.",
        ),
        (
            "it",
            "Mentre il gioco è chiuso passa un giorno ogni 8 ore di assenza, fino a questo numero:",
            "girano.",
        ),
    ] {
        let mut ctx = Ctx::boot(None).expect("content loads");
        let mut settings = ctx.settings.clone();
        settings.language = lang.into();
        ctx.set_settings(settings);
        let mut app = demo::village(ctx);
        app.stack
            .push(Mode::Menu(Box::new(Menu::open(&app, Page::Settings))));
        // Text speed, battle speed, effects, then the world while away.
        for _ in 0..3 {
            app.press(Act::Down);
        }
        let text = demo::text(&demo::render(&app, 227, 64));
        assert!(text.contains(head) && text.contains(tail), "{lang}\n{text}");
    }
}

#[test]
fn the_journey_counts_the_tidewrights_pages_and_no_other_find() {
    let pages = |app: &mut App| {
        app.stack
            .push(Mode::Menu(Box::new(Menu::open(app, Page::Items))));
        let text = demo::text(&demo::render(app, 227, 64));
        app.stack.pop();
        let (_, after) = text.split_once("Tidewright's Pages").expect("the card");
        let word = after.split_whitespace().next().expect("a number");
        word.to_string()
    };
    let mut app = village();
    let c = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.inventory
        .retain(|id, _| c.items[id].kind != ItemKind::Collectible);
    for id in ["copper_feather", "thorn_pelt", "gloomcap_cap"] {
        assert_eq!(c.items[id].kind, ItemKind::Collectible, "{id}");
        g.add_item(id, 3);
    }
    assert_eq!(pages(&mut app), "0", "feathers and pelts are no pages");
    let g = &mut app.session.as_mut().unwrap().g;
    g.add_item("tidewright_page_2", 1);
    g.add_item("tidewright_page_5", 1);
    assert_eq!(pages(&mut app), "2");
}
