//! Shops, the inn and the chapel, plus the small yes/no prompts the game asks.

use super::kit::{CARD, CARD_HI, EDGE, LINE, SEA, cap, on, style, wrap};
use super::menu;
use super::{App, Flow, Mode, talk::Talk};
use crate::content::{ItemKind, ShopDef};
use crate::game::state::MAX_STACK;
use crate::input::Act;
use crate::lang::{tr, trf};
use crate::render::png::{CH, CW};
use crate::render::{Canvas, Rgb};
use crate::ui::icons::Icon;
use crate::ui::{self, DIM, GOLD, GREEN, INK, LEMON, PANEL, RED, RUNE, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget, Wrap};

#[derive(Clone, Debug, PartialEq)]
pub enum PromptKind {
    Inn(u32),
    Chapel(u32),
    Overwrite(i64),
    QuitTitle,
}

pub struct Prompt {
    pub title: String,
    pub text: Vec<String>,
    pub options: Vec<String>,
    pub cursor: usize,
    pub kind: PromptKind,
    /// The option that waits for evening at the inn, if offered.
    wait: Option<usize>,
}

fn wait_for_evening(app: &mut App) -> Flow {
    let content = &app.ctx.content;
    let Some(s) = app.session.as_mut() else {
        return Flow::Close;
    };
    s.g.time.advance_to_hour(19);
    s.field.refresh(&s.g, content);
    let line = tr("You sit by the fire until the windows go dark.").to_string();
    Flow::Swap(Mode::Talk(Box::new(Talk::lines(vec![line]))))
}

impl Prompt {
    pub fn yes_no(kind: PromptKind, title: &str, text: Vec<String>, yes: &str) -> Prompt {
        Prompt {
            title: title.into(),
            text,
            options: vec![yes.into(), tr("No").into()],
            cursor: 0,
            kind,
            wait: None,
        }
    }

    pub fn inn(app: &App, price: u32) -> Prompt {
        let gold = app.session.as_ref().map(|s| s.g.gold).unwrap_or(0);
        let mut p = Prompt::yes_no(
            PromptKind::Inn(price),
            tr("Inn"),
            vec![
                trf(
                    "A room for the night is {price} gold.",
                    &[("price", &price.to_string())],
                ),
                trf("You have {gold} gold.", &[("gold", &gold.to_string())]),
            ],
            tr("Stay the night"),
        );
        // Some things only stir after dark; the common room is free to sit in until then.
        if app
            .session
            .as_ref()
            .is_some_and(|s| (5..19).contains(&s.g.time.hour()))
        {
            p.options.insert(1, tr("Wait for evening").into());
            p.wait = Some(1);
        }
        p
    }

    pub fn chapel(app: &App, price: u32) -> Prompt {
        let cost = app
            .session
            .as_ref()
            .map(|s| s.g.chapel_cost(price))
            .unwrap_or(0);
        let text = if cost == 0 {
            vec![tr("Nobody in your party has fallen today.").into()]
        } else {
            vec![
                tr("The fallen can be brought back, and poison drawn out.").into(),
                trf(
                    "The offering is {cost} gold.",
                    &[("cost", &cost.to_string())],
                ),
            ]
        };
        Prompt::yes_no(
            PromptKind::Chapel(price),
            tr("Baths"),
            text,
            tr("Bring back the fallen"),
        )
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        match act {
            Some(Act::Up | Act::Left) => {
                self.cursor = (self.cursor + self.options.len() - 1) % self.options.len()
            }
            Some(Act::Down | Act::Right) => self.cursor = (self.cursor + 1) % self.options.len(),
            Some(Act::Cancel) => return Flow::Close,
            Some(Act::Confirm) => {
                if self.wait == Some(self.cursor) {
                    return wait_for_evening(app);
                }
                if self.cursor != 0 {
                    return Flow::Close;
                }
                return self.accept(app);
            }
            _ => {}
        }
        Flow::Stay
    }

    fn accept(&mut self, app: &mut App) -> Flow {
        let content = &app.ctx.content;
        match self.kind.clone() {
            PromptKind::Inn(price) => {
                let Some(s) = app.session.as_mut() else {
                    return Flow::Close;
                };
                let here = &s.field.map_id;
                let at = match &content.map(here).def.inn_return {
                    Some(r) => r.place(here),
                    None => (here.clone(), s.g.x, s.g.y),
                };
                let msg = s.g.rest(price, at, content);
                let ok = msg.is_ok();
                s.field.refresh(&s.g, content);
                let line = msg.unwrap_or_else(|e| e);
                if ok {
                    app.autosave(true);
                }
                // Two companions in the party talk over supper.
                let pair: Vec<String> = app
                    .session
                    .as_ref()
                    .map(|s| {
                        let mut c: Vec<String> =
                            s.g.active
                                .iter()
                                .filter(|id| app.ctx.content.companions.contains_key(*id))
                                .cloned()
                                .collect();
                        if !c.is_empty() {
                            let n = c.len();
                            c.rotate_left((s.g.time.day() as usize) % n);
                        }
                        c
                    })
                    .unwrap_or_default();
                let talk = match (ok, pair.as_slice()) {
                    (true, [a, b, ..]) => {
                        let (a, b) = (a.clone(), b.clone());
                        Talk::banter(app, vec![line], &a, &b)
                    }
                    _ => Talk::lines(vec![line]),
                };
                Flow::Swap(Mode::Talk(Box::new(talk)))
            }
            PromptKind::Chapel(price) => {
                let Some(s) = app.session.as_mut() else {
                    return Flow::Close;
                };
                let line = s.g.chapel(price, content).unwrap_or_else(|e| e);
                Flow::Swap(Mode::Talk(Box::new(Talk::lines(vec![line]))))
            }
            PromptKind::Overwrite(slot) => {
                super::menu::save_to(app, slot);
                Flow::Close
            }
            PromptKind::QuitTitle => {
                app.autosave(true);
                app.to_title();
                Flow::Close
            }
        }
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let w = self
            .text
            .iter()
            .map(|l| l.chars().count())
            .chain(self.options.iter().map(|o| o.chars().count() + 4))
            .max()
            .unwrap_or(20) as u16
            + 6;
        let h = (self.text.len() + self.options.len()) as u16 + 4;
        let rect = ui::centered(area, w.min(area.width), h);
        let inner = t.frame(buf, rect, &self.title);
        let mut lines: Vec<Line> = self
            .text
            .iter()
            .map(|l| Line::styled(l.clone(), t.text()))
            .collect();
        lines.push(Line::from(""));
        for (i, o) in self.options.iter().enumerate() {
            lines.push(t.row(o.clone(), i == self.cursor, true));
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(inner, buf);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Buy,
    Sell,
}

pub struct Shop {
    id: String,
    tab: Tab,
    cursor: usize,
    qty: u32,
    note: String,
    /// Choosing how many of the item under the cursor: the arrows change it, Enter trades.
    picking: bool,
    /// One for each trade still playing its confirmation, oldest first.
    pulses: Vec<Pulse>,
}

/// A trade's confirmation: the item's picture hops and its frame lights up, a number rises
/// over it and fades, the count in the list lights up and the gold flashes the way it went.
/// Each trade starts it again, and the number counts every trade still playing, so trading
/// again and again shows each one: +1, +2, +3.
struct Pulse {
    start: u64,
    item: String,
    /// How many changed hands.
    n: u32,
    bought: bool,
}

/// How long a trade's confirmation plays, in frames.
pub const PULSE_FRAMES: u64 = 18;

/// How far a confirmation has played on `frame`, from 0 to 1, or `None` once it is over.
fn pulse_age(p: &Pulse, frame: u64) -> Option<f32> {
    let age = frame.saturating_sub(p.start);
    (age < PULSE_FRAMES).then(|| age as f32 / PULSE_FRAMES as f32)
}

impl Shop {
    pub fn new(app: &App, id: &str) -> Shop {
        let greeting = app
            .ctx
            .content
            .shops
            .get(id)
            .map(|s| s.greeting.clone())
            .unwrap_or_default();
        Shop {
            id: id.into(),
            tab: Tab::Buy,
            cursor: 0,
            qty: 1,
            note: greeting,
            picking: false,
            pulses: Vec::new(),
        }
    }

    /// The most of `item` this trade can take: what the gold pays for and the bag holds
    /// when buying, what the party has when selling.
    pub fn most(&self, app: &App, item: &str) -> u32 {
        let content = &app.ctx.content;
        let Some(s) = app.session.as_ref() else {
            return 0;
        };
        match self.tab {
            Tab::Buy => {
                let each =
                    s.g.shop_prices(&self.id, content)
                        .buy_price(content.item(item).price);
                let room = MAX_STACK.saturating_sub(s.g.count(item));
                if each == 0 {
                    room
                } else {
                    room.min(s.g.gold / each)
                }
            }
            Tab::Sell => s.g.count(item),
        }
    }

    /// Why none of `item` can be traded now.
    fn none_because(&self, app: &App, item: &str) -> String {
        let s = app.session.as_ref();
        match self.tab {
            Tab::Buy if s.is_some_and(|s| s.g.count(item) >= MAX_STACK) => {
                tr("Your bag can't hold any more of those.").into()
            }
            Tab::Buy => self.poor(app),
            Tab::Sell => tr("You don't have any.").into(),
        }
    }

    /// This shop's keeper, if the shop is known.
    fn def<'a>(&self, app: &'a App) -> Option<&'a ShopDef> {
        app.ctx.content.shops.get(&self.id)
    }

    /// What the keeper says when the party can't pay.
    fn poor(&self, app: &App) -> String {
        match self.def(app) {
            Some(d) if !d.on_poor.is_empty() => d.on_poor.clone(),
            _ => tr("You can't afford that.").into(),
        }
    }

    /// Whether the amount is being chosen.
    pub fn picking(&self) -> bool {
        self.picking
    }

    /// How many to trade.
    pub fn qty(&self) -> u32 {
        self.qty
    }

    /// The trade confirmations still playing on `frame`, one per trade.
    pub fn confirmations(&self, frame: u64) -> usize {
        self.pulses
            .iter()
            .filter(|p| pulse_age(p, frame).is_some())
            .count()
    }

    fn switch_tab(&mut self) {
        self.tab = if self.tab == Tab::Buy {
            Tab::Sell
        } else {
            Tab::Buy
        };
        self.cursor = 0;
        self.qty = 1;
    }

    fn rows(&self, app: &App) -> Vec<String> {
        let content = &app.ctx.content;
        match self.tab {
            Tab::Buy => match (content.shops.get(&self.id), app.session.as_ref()) {
                (Some(shop), Some(s)) => shop.stock(|w| s.g.check_all(w, content)),
                _ => Vec::new(),
            },
            Tab::Sell => app
                .session
                .as_ref()
                .map(|s| {
                    s.g.inventory
                        .keys()
                        .filter(|i| {
                            let d = content.item(i);
                            d.price > 0 && !matches!(d.kind, ItemKind::Key | ItemKind::Collectible)
                        })
                        .cloned()
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        // A run of trades is kept until its last confirmation has played: it counts them all.
        if self
            .pulses
            .last()
            .is_some_and(|p| pulse_age(p, app.frame).is_none())
        {
            self.pulses.clear();
        }
        let rows = self.rows(app);
        if self.picking {
            let Some(item) = rows.get(self.cursor).cloned() else {
                self.picking = false;
                return Flow::Stay;
            };
            let most = self.most(app, &item).max(1);
            match act {
                Some(Act::Cancel) => {
                    self.picking = false;
                    self.qty = 1;
                }
                Some(Act::Up | Act::Right) => self.qty = (self.qty + 1).min(most),
                Some(Act::Down | Act::Left) => self.qty = self.qty.saturating_sub(1).max(1),
                Some(Act::Confirm) => {
                    self.trade(app, &item);
                    // Enter again trades as many again, as long as there is any to trade.
                    let most = self.most(app, &item);
                    let still = self.rows(app).contains(&item);
                    if most == 0 || !still {
                        self.picking = false;
                        self.qty = 1;
                    } else {
                        self.qty = self.qty.min(most);
                    }
                }
                _ => {}
            }
        } else {
            match act {
                Some(Act::Cancel) => {
                    return match self.def(app) {
                        Some(d) if !d.on_leave.is_empty() => Flow::Swap(Mode::Talk(Box::new(
                            Talk::said_by(app, &d.keeper, d.on_leave.clone()),
                        ))),
                        _ => Flow::Close,
                    };
                }
                Some(Act::Up) if !rows.is_empty() => {
                    self.cursor = (self.cursor + rows.len() - 1) % rows.len();
                }
                Some(Act::Down) if !rows.is_empty() => {
                    self.cursor = (self.cursor + 1) % rows.len();
                }
                Some(Act::Left | Act::Right | Act::Menu) => self.switch_tab(),
                Some(Act::Confirm) => {
                    if let Some(item) = rows.get(self.cursor) {
                        if self.most(app, item) == 0 {
                            self.note = self.none_because(app, item);
                        } else {
                            self.picking = true;
                            self.qty = 1;
                        }
                    }
                }
                _ => {}
            }
        }
        let n = self.rows(app).len();
        if self.cursor >= n {
            self.cursor = n.saturating_sub(1);
        }
        Flow::Stay
    }

    fn trade(&mut self, app: &mut App, item: &str) {
        let content = &app.ctx.content;
        let Some(s) = app.session.as_mut() else {
            return;
        };
        let before = s.g.count(item);
        let result = match self.tab {
            Tab::Buy => s.g.buy(&self.id, item, self.qty, content),
            Tab::Sell => s.g.sell(&self.id, item, self.qty, content),
        };
        if result.is_ok() {
            let n = s.g.count(item).abs_diff(before);
            let bought = self.tab == Tab::Buy;
            self.pulses.push(Pulse {
                start: app.frame,
                item: item.to_string(),
                n,
                bought,
            });
        }
        let def = content.shops.get(&self.id);
        self.note = match (result, def) {
            (Ok(_), Some(d)) if self.tab == Tab::Buy && !d.on_buy.is_empty() => d.on_buy.clone(),
            (Err(e), Some(d)) if e == tr("You can't afford that.") && !d.on_poor.is_empty() => {
                d.on_poor.clone()
            }
            (r, _) => r.unwrap_or_else(|e| e),
        };
        s.g.update_quests(content);
    }

    /// The latest trade's confirmation over the item's picture, while it plays.
    fn draw_pulses(&self, app: &App, buf: &mut Buffer, card: Rect, item: &str) {
        let Some(last) = self.pulses.last().filter(|p| p.item == item) else {
            return;
        };
        let Some(t) = pulse_age(last, app.frame) else {
            return;
        };
        // The whole run of trades of this item, the same way, each made before the one ahead
        // of it had finished playing.
        let mut n = 0;
        let mut next = last.start;
        for p in self.pulses.iter().rev() {
            if p.item != item || p.bought != last.bought || next - p.start >= PULSE_FRAMES {
                break;
            }
            n += p.n;
            next = p.start;
        }
        let text = format!("{}{n}", if last.bought { '+' } else { '-' });
        // Up three pixels and back down within the first half.
        let hop = (std::f32::consts::PI * (t * 2.0).min(1.0)).sin();
        let lift = (3.0 * hop).round() as i32;
        let mut pic = menu::item_picture(app, item, lift, GOLD.lerp(LINE, t));
        let fade = (t * 1.6 - 0.6).max(0.0);
        let fg = (if last.bought { GREEN } else { LEMON }).lerp(CARD_HI, fade);
        let y = 26 - (t * 22.0) as i32;
        let x = 34 - ui::canvas_text_width(&text);
        ui::canvas_text(&mut pic, x, y, &text, fg, INK.lerp(CARD_HI, fade));
        app.surface
            .paint_fine(buf, menu::item_picture_at(card), &pic);
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let Some(s) = app.session.as_ref() else {
            return;
        };
        let Some(shop) = content.shops.get(&self.id) else {
            return;
        };
        let prices = s.g.shop_prices(&self.id, content);
        let title = match prices.buy {
            b if b > 1.02 => trf("{shop} (prices up)", &[("shop", &shop.name)]),
            b if b < 0.98 => trf("{shop} (prices down)", &[("shop", &shop.name)]),
            _ => shop.name.clone(),
        };
        let frame = ui::centered(area, area.width.min(128), area.height.min(40));
        menu::window(app, buf, frame, Icon::Coin, &title);
        let inner = Rect::new(
            frame.x + 2,
            frame.y + 1,
            frame.width.saturating_sub(4),
            frame.height.saturating_sub(2),
        );
        if inner.height < 8 || inner.width < 30 {
            return;
        }
        // Buy and Sell as tabs, the gold on the right.
        let mut x = inner.x;
        for (tab, label) in [(Tab::Buy, tr("Buy")), (Tab::Sell, tr("Sell"))] {
            let w = label.chars().count() as u16 + 2;
            let here = tab == self.tab;
            let bg = if here { CARD_HI } else { PANEL };
            buf.set_style(Rect::new(x, inner.y, w, 1), on(TEXT, bg));
            buf.set_string(
                x + 1,
                inner.y,
                label,
                on(if here { LEMON } else { DIM }, bg),
            );
            if here {
                let mut line = Canvas::new(usize::from(w) * CW, CH, PANEL);
                line.fill_rect(0, 0, i32::from(w) * CW as i32, 2, GOLD);
                app.surface
                    .paint_fine(buf, Rect::new(x, inner.y + 1, w, 1), &line);
            }
            x += w + 1;
        }
        // The gold flashes red as it is spent and green as it comes in, then turns back.
        let gold_fg = match self.pulses.last() {
            Some(p) => match pulse_age(p, app.frame) {
                Some(t) => (if p.bought { RED } else { GREEN }).lerp(GOLD, t),
                None => GOLD,
            },
            None => GOLD,
        };
        let gold = s.g.gold.to_string();
        let gx = inner.right().saturating_sub(gold.len() as u16 + 3);
        app.surface
            .paint_fine(buf, Rect::new(gx, inner.y, 2, 1), &Icon::Coin.canvas(PANEL));
        buf.set_string(gx + 3, inner.y, &gold, style(gold_fg));
        // The keys along the bottom, under a rule.
        let foot_y = inner.bottom() - 1;
        for x in inner.x..inner.right() {
            buf.set_string(x, foot_y - 1, "─", style(EDGE));
        }
        let k = &app.ctx.keys;
        let deal = if self.tab == Tab::Buy {
            tr("Buy")
        } else {
            tr("Sell")
        };
        let keys = if self.picking {
            vec![
                (vec![cap(&k.label(Act::Confirm))], deal),
                (
                    vec!["◂".into(), "▸".into(), "▴".into(), "▾".into()],
                    tr("How many"),
                ),
                (vec![cap(&k.label(Act::Cancel))], tr("Back")),
            ]
        } else {
            vec![
                (vec![cap(&k.label(Act::Confirm))], deal),
                (
                    vec!["◂".into(), "▸".into(), cap(&k.label(Act::Menu))],
                    tr("Buy or sell"),
                ),
                (vec![cap(&k.label(Act::Cancel))], tr("Leave")),
            ]
        };
        menu::hints(app, buf, Rect::new(inner.x, foot_y, inner.width, 1), &keys);
        // The list, two lines an item.
        let rows = self.rows(app);
        let members = s.g.active_members();
        let list_w = (inner.width * 9 / 20).clamp(30, 58).min(inner.width);
        let list = Rect::new(
            inner.x,
            inner.y + 3,
            list_w,
            (foot_y - 1).saturating_sub(inner.y + 4),
        );
        if rows.is_empty() {
            buf.set_string(list.x + 1, list.y, tr("Nothing to trade."), style(DIM));
        }
        let step = menu::item_step(rows.len(), list.height);
        let shown = usize::from(list.height / step).max(1);
        let start = ui::scroll(self.cursor, shown);
        let price_of = |item: &str| {
            let p = content.item(item).price;
            if self.tab == Tab::Buy {
                prices.buy_price(p)
            } else {
                prices.sell_price(p)
            }
        };
        let widest = rows
            .iter()
            .skip(start)
            .take(shown)
            .map(|i| price_of(i).to_string().len() as u16)
            .max()
            .unwrap_or(0);
        let coin_x = list.right().saturating_sub(4 + widest);
        for (k, item) in rows.iter().enumerate().skip(start).take(shown) {
            let y = list.y + step * (k - start) as u16;
            let here = k == self.cursor;
            let pic = menu::item_icon(app, item, CARD_HI);
            let bg = menu::item_band(app, buf, Rect::new(list.x, y, list.width, 2), here, &pic);
            let d = content.item(item);
            // The price after a coin, as the gold above the list; the coins in one column.
            let price = price_of(item).to_string();
            let px = list.right() - 1 - price.len() as u16;
            let room = usize::from(list.width.saturating_sub(widest + 7));
            buf.set_string(
                list.x + 4,
                y,
                menu::row_text(&d.name, room, here, app.frame),
                on(if here { LEMON } else { TEXT }, bg),
            );
            app.surface
                .paint_fine(buf, Rect::new(coin_x, y, 2, 1), &Icon::Coin.canvas(bg));
            buf.set_string(px, y, &price, on(GOLD, bg));
            // How many the party has lights up as a trade changes it, and fades back.
            let own_fg = match self.pulses.last() {
                Some(p) if p.item == *item => match pulse_age(p, app.frame) {
                    Some(t) => (if p.bought { GREEN } else { LEMON }).lerp(DIM, t),
                    None => DIM,
                },
                _ => DIM,
            };
            let own = format!("{} {}", tr("own"), s.g.count(item));
            buf.set_string(list.x + 4, y + 1, &own, on(own_fg, bg));
            // Who could wear it: a letter per member, dim if they can't.
            if d.slot.is_some() {
                let mut mx = list.right().saturating_sub(1 + members.len() as u16);
                for m in &members {
                    let ok = m.cannot_equip(item, content).is_none();
                    let ch = m.name.chars().next().unwrap_or('?').to_string();
                    buf.set_string(mx, y + 1, ch, on(if ok { SEA } else { LINE }, bg));
                    mx += 1;
                }
            }
        }
        // The chosen item on a card.
        let card_x = list.right() + 3;
        if card_x + 24 > inner.right() {
            return;
        }
        let card = Rect::new(
            card_x,
            inner.y + 3,
            inner.right() - card_x,
            (foot_y - 1).saturating_sub(inner.y + 4),
        );
        let Some(item) = rows.get(self.cursor) else {
            return;
        };
        let d = content.item(item);
        let (each, total) = if self.tab == Tab::Buy {
            let p = prices.buy_price(d.price);
            (trf("{n} gold each", &[("n", &p.to_string())]), p * self.qty)
        } else {
            let p = prices.sell_price(d.price);
            (trf("Pays {n} gold", &[("n", &p.to_string())]), p * self.qty)
        };
        menu::item_head(app, buf, card, item, Some(&each));
        self.draw_pulses(app, buf, card, item);
        let width = usize::from(card.width.saturating_sub(4));
        let words = s.g.text_now(&d.description, &d.description_when, content);
        let mut lines: Vec<(String, Rgb)> =
            wrap(words, width).into_iter().map(|l| (l, TEXT)).collect();
        let mut stats = Vec::new();
        for (n, v) in [
            (tr("ATK"), d.attack),
            (tr("DEF"), d.defense),
            (tr("MAG"), d.magic),
        ] {
            if v != 0 {
                stats.push(format!("{n} {v:+}"));
            }
        }
        if !stats.is_empty() {
            lines.push((String::new(), TEXT));
            lines.push((stats.join("  "), RUNE));
        }
        let mut y = card.y + 5;
        for (l, fg) in lines {
            if y >= card.bottom() {
                break;
            }
            buf.set_stringn(card.x + 2, y, l, width, on(fg, CARD));
            y += 1;
        }
        // For gear, what it would change for each member against what they wear now.
        if let Some(slot) = d.slot
            && y + 3 < card.bottom().saturating_sub(3)
        {
            y += 1;
            {
                buf.set_string(
                    card.x + 2,
                    y,
                    tr("Against what they wear now"),
                    on(GOLD, CARD),
                );
                y += 1;
            }
            for m in &members {
                if y >= card.bottom().saturating_sub(3) {
                    break;
                }
                buf.set_stringn(card.x + 2, y, &m.name, 10, on(TEXT, CARD));
                let mut x = card.x + 13;
                if m.cannot_equip(item, content).is_some() {
                    buf.set_string(x, y, tr("cannot use it"), on(DIM, CARD));
                } else {
                    let now = m.derive(content);
                    let mut probe = (*m).clone();
                    probe.equipment.set(slot, Some(item.clone()));
                    let then = probe.derive(content);
                    let mut any = false;
                    for (n, a, b) in [
                        (tr("ATK"), now.attack, then.attack),
                        (tr("DEF"), now.defense, then.defense),
                        (tr("MAG"), now.magic, then.magic),
                        (tr("SPD"), now.speed, then.speed),
                    ] {
                        if a == b {
                            continue;
                        }
                        any = true;
                        let text = format!("{n} {:+}", b - a);
                        let w = text.chars().count() as u16;
                        if x + w > card.right() - 1 {
                            break;
                        }
                        buf.set_string(x, y, &text, on(if b > a { GREEN } else { RED }, CARD));
                        x += w + 2;
                    }
                    if !any {
                        buf.set_string(x, y, tr("no change"), on(DIM, CARD));
                    }
                }
                y += 1;
            }
        }
        // How many, what it comes to and the gold after it, and the keeper's last word at the
        // bottom. While the amount is chosen its arrows light up.
        let bottom = card.bottom();
        let arrows = if self.picking { LEMON } else { DIM };
        let deal_line = trf(
            "{qty} for {gold} gold",
            &[("qty", &self.qty.to_string()), ("gold", &total.to_string())],
        );
        let (after, after_fg) = match self.tab {
            Tab::Buy if total > s.g.gold => (tr("You can't afford that.").to_string(), RED),
            Tab::Buy => (
                trf(
                    "You keep {gold} gold",
                    &[("gold", &(s.g.gold - total).to_string())],
                ),
                DIM,
            ),
            Tab::Sell => (
                trf(
                    "You will have {gold} gold",
                    &[("gold", &s.g.gold.saturating_add(total).to_string())],
                ),
                DIM,
            ),
        };
        let note: Vec<String> = wrap(&self.note, width).into_iter().take(2).collect();
        let deal_y = bottom.saturating_sub(note.len() as u16 + 4);
        if deal_y > y {
            let label = tr("How many");
            let lw = label.chars().count() as u16;
            buf.set_stringn(card.x + 2, deal_y, label, width, on(TEXT, CARD));
            let qx = card.x + 3 + lw;
            buf.set_string(qx, deal_y, "◂", on(arrows, CARD));
            let qty = self.qty.to_string();
            buf.set_string(qx + 2, deal_y, &qty, on(LEMON, CARD));
            buf.set_string(qx + 3 + qty.len() as u16, deal_y, "▸", on(arrows, CARD));
            buf.set_stringn(card.x + 2, deal_y + 1, deal_line, width, on(TEXT, CARD));
            buf.set_stringn(card.x + 2, deal_y + 2, after, width, on(after_fg, CARD));
            for (k, l) in note.iter().enumerate() {
                buf.set_stringn(card.x + 2, deal_y + 4 + k as u16, l, width, on(LEMON, CARD));
            }
        }
    }
}
