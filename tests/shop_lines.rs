//! A shopkeeper's own words (`on_buy`, `on_poor`, `on_leave` in data/shops.toml): they take
//! the place of the usual messages after a purchase and when the gold is short, and the
//! keeper says the last one as the party leaves. A shop without them keeps the usual ones.

use code2quest::app::town::Shop;
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Act;
use code2quest::render::Art;

const SHOP: &str = "pell_provisions";

/// The village in Pell's shop with `gold`, the shop given its keeper's words.
fn shop(gold: u32, words: bool) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    if words {
        let d = app.ctx.content.shops.get_mut(SHOP).unwrap();
        d.on_buy = "Good pick.".into();
        d.on_poor = "Affection is no payment.".into();
        d.on_leave = "Come back when you're hungry.".into();
    }
    let s = app.session.as_mut().unwrap();
    s.g.gold = gold;
    s.g.inventory.remove("herb");
    let shop = Shop::new(&app, SHOP);
    app.stack.push(Mode::Shop(Box::new(shop)));
    app
}

fn screen(app: &App) -> String {
    demo::text(&demo::render(app, 160, 45))
}

#[test]
fn the_keeper_speaks_in_their_own_words() {
    let mut app = shop(100, true);
    app.press(Act::Confirm);
    app.press(Act::Confirm);
    let text = screen(&app);
    assert!(text.contains("Good pick."), "{text}");
    assert!(!text.contains("Thank you kindly"), "{text}");

    app.session.as_mut().unwrap().g.gold = 0;
    app.press(Act::Cancel);
    app.press(Act::Confirm);
    assert!(screen(&app).contains("Affection is no payment."));

    app.press(Act::Cancel);
    assert!(matches!(app.stack.last(), Some(Mode::Talk(_))));
    assert_eq!(demo::said(&app), "Come back when you're hungry.");
    let pell = app.ctx.content.npcs["pell"].name.clone();
    assert!(screen(&app).contains(&pell), "said by the keeper");
}

#[test]
fn without_them_the_usual_messages_stay() {
    let mut app = shop(100, false);
    app.press(Act::Confirm);
    app.press(Act::Confirm);
    assert!(screen(&app).contains("Thank you kindly"));
    app.press(Act::Cancel);
    app.press(Act::Cancel);
    assert!(!matches!(
        app.stack.last(),
        Some(Mode::Shop(_) | Mode::Talk(_))
    ));
}

fn load(keeper: &str) -> Result<Content, Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/shops.toml" {
                t.replacen(
                    "keeper = \"pell\"\n",
                    &format!("keeper = \"{keeper}\"\non_leave = \"Bye.\"\n"),
                    1,
                )
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    Content::load(&a, &Art::load(&a).unwrap())
}

#[test]
fn only_an_npc_keeper_can_say_goodbye() {
    assert!(load("pell").is_ok());
    assert_eq!(
        load("nobody").unwrap_err(),
        ["shop pell_provisions: on_leave is said by its keeper, and nobody is no npc"]
    );
}
