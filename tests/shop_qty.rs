//! Buying more than one at a time, and seeing each purchase go through. Enter on an item
//! opens the amount: the arrows change it up to what the gold pays for and the bag holds,
//! the card shows the total and the gold left, and every Enter after that buys as many
//! again. Each purchase plays its own confirmation, without holding the keys back.

use code2quest::app::town::{PULSE_FRAMES, Shop};
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::game::state::MAX_STACK;
use code2quest::input::Act;

const SHOP: &str = "pell_provisions";
const ITEM: &str = "herb";

/// The village in Pell's shop, with `gold` and `own` herbs.
fn shop(gold: u32, own: u32) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let s = app.session.as_mut().unwrap();
    s.g.gold = gold;
    s.g.inventory.remove(ITEM);
    if own > 0 {
        s.g.inventory.insert(ITEM.into(), own);
    }
    let shop = Shop::new(&app, SHOP);
    app.stack.push(Mode::Shop(Box::new(shop)));
    app
}

fn the_shop(app: &App) -> &Shop {
    match app.stack.last() {
        Some(Mode::Shop(s)) => s,
        _ => panic!("the shop is open"),
    }
}

/// What a herb costs here.
fn each(app: &App) -> u32 {
    let s = app.session.as_ref().unwrap();
    let price = app.ctx.content.item(ITEM).price;
    s.g.shop_prices(SHOP, &app.ctx.content).buy_price(price)
}

fn gold(app: &App) -> u32 {
    app.session.as_ref().unwrap().g.gold
}

fn herbs(app: &App) -> u32 {
    app.session.as_ref().unwrap().g.count(ITEM)
}

fn screen(app: &App) -> String {
    demo::text(&demo::render(app, 160, 45))
}

#[test]
fn the_amount_goes_up_to_what_the_gold_pays_for() {
    let mut app = shop(100, 0);
    let each = each(&app);
    assert!(each > 0 && 100 / each < MAX_STACK, "the gold is the limit");
    let most = 100 / each;
    assert_eq!(the_shop(&app).most(&app, ITEM), most);

    app.press(Act::Confirm);
    assert!(the_shop(&app).picking(), "Enter opens the amount");
    assert_eq!(gold(&app), 100, "and buys nothing yet");
    for _ in 0..200 {
        app.press(Act::Up);
    }
    assert_eq!(the_shop(&app).qty(), most, "no more than the gold pays for");
    app.press(Act::Left);
    app.press(Act::Down);
    assert_eq!(the_shop(&app).qty(), most - 2, "left and down take one off");
    app.press(Act::Right);
    let qty = most - 1;
    assert_eq!(the_shop(&app).qty(), qty);
    let shown = screen(&app);
    let total = qty * each;
    assert!(
        shown.contains(&format!("{qty} for {total} gold")),
        "the total\n{shown}"
    );
    assert!(
        shown.contains(&format!("You keep {} gold", 100 - total)),
        "the gold left\n{shown}"
    );

    app.press(Act::Confirm);
    assert_eq!(gold(&app), 100 - total);
    assert_eq!(herbs(&app), qty);
    // What is left pays for one more: the amount comes down to it.
    assert_eq!(the_shop(&app).qty(), (100 - total) / each);
}

#[test]
fn the_bag_is_a_limit_too() {
    let mut app = shop(10_000, MAX_STACK - 3);
    assert_eq!(the_shop(&app).most(&app, ITEM), 3);
    app.press(Act::Confirm);
    for _ in 0..10 {
        app.press(Act::Right);
    }
    assert_eq!(the_shop(&app).qty(), 3);
}

#[test]
fn every_enter_buys_again_and_shows_it() {
    let mut app = shop(500, 0);
    let each = each(&app);
    app.press(Act::Confirm);
    assert_eq!(the_shop(&app).confirmations(app.frame), 0);
    for n in 1..=5u32 {
        app.press(Act::Confirm);
        assert_eq!(herbs(&app), n);
        assert_eq!(gold(&app), 500 - n * each);
        assert_eq!(
            the_shop(&app).confirmations(app.frame),
            n as usize,
            "one confirmation for each purchase"
        );
        app.tick();
    }
    // Each plays out in its own time, the newest last.
    for _ in 0..PULSE_FRAMES {
        app.tick();
    }
    assert_eq!(the_shop(&app).confirmations(app.frame), 0);
    assert!(the_shop(&app).picking(), "the amount stays open for more");
}

#[test]
fn when_the_gold_runs_out_the_amount_closes_and_says_why() {
    let mut app = shop(0, 0);
    let each = each(&app);
    app.session.as_mut().unwrap().g.gold = each;
    app.press(Act::Confirm);
    app.press(Act::Confirm);
    assert_eq!((gold(&app), herbs(&app)), (0, 1));
    assert!(!the_shop(&app).picking(), "nothing more to buy");
    app.press(Act::Confirm);
    assert!(!the_shop(&app).picking());
    assert!(screen(&app).contains("You can't afford that."));
}

#[test]
fn esc_steps_back_from_the_amount_then_leaves() {
    let mut app = shop(100, 0);
    app.press(Act::Confirm);
    assert!(the_shop(&app).picking());
    app.press(Act::Cancel);
    assert!(!the_shop(&app).picking(), "back to the list");
    assert_eq!(the_shop(&app).qty(), 1);
    app.press(Act::Cancel);
    assert!(!matches!(app.stack.last(), Some(Mode::Shop(_))), "and out");
}
