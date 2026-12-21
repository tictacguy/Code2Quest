//! Prices in a shop: the number after a coin, as the party's gold above the list, with no
//! letters for the currency in either language, and the coins in one column.

use code2quest::app::town::Shop;
use code2quest::app::{App, Ctx, Mode, demo};
/// A cell left to the picture under it (`render::surface::HOLE`).
const HOLE: char = '\u{E000}';

fn shop(lang: &str) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    let mut settings = ctx.settings.clone();
    settings.language = lang.into();
    ctx.set_settings(settings);
    let mut app = demo::village(ctx);
    let id = app
        .ctx
        .content
        .shops
        .keys()
        .next()
        .cloned()
        .expect("a shop");
    let s = Shop::new(&app, &id);
    app.stack.push(Mode::Shop(Box::new(s)));
    app
}

#[test]
fn each_price_is_a_number_after_a_coin() {
    for lang in ["en", "it"] {
        let app = shop(lang);
        for (w, h) in [(227, 64), (160, 45)] {
            let buf = demo::render(&app, w, h);
            let names: Vec<String> = app
                .ctx
                .content
                .items
                .values()
                .map(|d| d.name.clone())
                .collect();
            let mut rows = 0;
            let mut coins = Vec::new();
            for y in 0..h {
                let cells: Vec<char> = (0..w)
                    .map(|x| buf[(x, y)].symbol().chars().next().unwrap_or(' '))
                    .collect();
                let line: String = cells.iter().collect();
                let Some((at, name)) = names
                    .iter()
                    .filter_map(|n| {
                        line.find(n.as_str())
                            .map(|i| (line[..i].chars().count(), n))
                    })
                    .max_by_key(|(_, n)| n.len())
                else {
                    continue;
                };
                // A row of the list: a number after the name, before the list's edge. (The
                // card beside it names the item too, with no price on that line.)
                let from = at + name.chars().count();
                let Some(start) = (from..cells.len())
                    .take_while(|&x| cells[x] != '│')
                    .find(|&x| cells[x].is_ascii_digit())
                else {
                    continue;
                };
                let end = (start..cells.len())
                    .take_while(|&x| cells[x].is_ascii_digit())
                    .last()
                    .unwrap();
                assert!(
                    !cells[end + 1].is_alphabetic(),
                    "{lang} {w}x{h}: no letters after the price: {line:?}"
                );
                // Spaces back to the coin.
                let gap = (0..start).rev().take_while(|&x| cells[x] == ' ').count();
                assert!(
                    gap >= 1,
                    "{lang} {w}x{h}: a space before the price: {line:?}"
                );
                let coin = start - gap - 2;
                assert_eq!(
                    (cells[coin], cells[coin + 1]),
                    (HOLE, HOLE),
                    "{lang} {w}x{h}: a coin before the price: {line:?}"
                );
                coins.push(coin);
                rows += 1;
            }
            assert!(rows >= 2, "{lang} {w}x{h}: the list has prices");
            coins.dedup();
            assert_eq!(
                coins.len(),
                1,
                "{lang} {w}x{h}: the coins stand in one column"
            );
        }
    }
}
