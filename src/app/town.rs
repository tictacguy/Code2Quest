//! Shops, the inn and the chapel, plus the small yes/no prompts the game asks.

use super::{App, Flow, Mode, talk::Talk};
use crate::content::{ItemKind, Slot};
use crate::input::Act;
use crate::lang::{tr, trf};
use crate::ui;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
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
            vec![tr("Nobody in your party needs tending today.").into()]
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
            tr("Ask for healing"),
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
        }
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
        let rows = self.rows(app);
        match act {
            Some(Act::Cancel) => return Flow::Close,
            Some(Act::Up) if !rows.is_empty() => {
                self.cursor = (self.cursor + rows.len() - 1) % rows.len();
                self.qty = 1;
            }
            Some(Act::Down) if !rows.is_empty() => {
                self.cursor = (self.cursor + 1) % rows.len();
                self.qty = 1;
            }
            Some(Act::Right) => self.qty = (self.qty + 1).min(99),
            Some(Act::Left) => {
                if self.qty > 1 {
                    self.qty -= 1;
                } else {
                    self.tab = if self.tab == Tab::Buy {
                        Tab::Sell
                    } else {
                        Tab::Buy
                    };
                    self.cursor = 0;
                }
            }
            Some(Act::Menu) => {
                self.tab = if self.tab == Tab::Buy {
                    Tab::Sell
                } else {
                    Tab::Buy
                };
                self.cursor = 0;
                self.qty = 1;
            }
            Some(Act::Confirm) => {
                if let Some(item) = rows.get(self.cursor) {
                    self.trade(app, item);
                }
            }
            _ => {}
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
        let result = match self.tab {
            Tab::Buy => s.g.buy(&self.id, item, self.qty, content),
            Tab::Sell => s.g.sell(&self.id, item, self.qty, content),
        };
        if result.is_ok() && self.tab == Tab::Sell {
            self.qty = 1;
        }
        self.note = result.unwrap_or_else(|e| e);
        s.g.update_quests(content);
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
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
        let w = area.width.min(84);
        let h = area.height.min(22);
        let rect = ui::centered(area, w, h);
        let inner = t.frame(buf, rect, &title);
        let rows = self.rows(app);
        let list_h = inner.height.saturating_sub(6);
        let header = Line::from(vec![
            Span::styled(
                format!(" {} ", tr("Buy")),
                if self.tab == Tab::Buy {
                    t.selected()
                } else {
                    t.dim()
                },
            ),
            Span::styled(
                format!(" {} ", tr("Sell")),
                if self.tab == Tab::Sell {
                    t.selected()
                } else {
                    t.dim()
                },
            ),
            Span::styled(format!("   {} {}", tr("Gold"), s.g.gold), t.gold()),
        ]);
        buf.set_line(inner.x, inner.y, &header, inner.width);
        let start = ui::scroll(self.cursor, list_h as usize);
        let members = s.g.active_members();
        for (row, (i, item)) in rows
            .iter()
            .enumerate()
            .skip(start)
            .take(list_h as usize)
            .enumerate()
        {
            let d = content.item(item);
            let price = if self.tab == Tab::Buy {
                prices.buy_price(d.price)
            } else {
                prices.sell_price(d.price)
            };
            // Who could wear it: a letter per member, dim if they can't.
            let mut marks: Vec<Span> = Vec::new();
            if d.slot.is_some() {
                for m in &members {
                    let ok = m.cannot_equip(item, content).is_none();
                    let ch = m.name.chars().next().unwrap_or('?').to_string();
                    marks.push(Span::styled(ch, if ok { t.accent() } else { t.dim() }));
                }
            }
            let sel = i == self.cursor;
            let mut line = t.row(format!("   {:<22}", d.name), sel, true);
            line.spans
                .push(Span::styled(format!("{price:>6}{} ", tr("g")), t.gold()));
            line.spans.push(Span::styled(
                format!(" {} {:>2}  ", tr("own"), s.g.count(item)),
                t.dim(),
            ));
            line.spans.extend(marks);
            let y = inner.y + 2 + row as u16;
            buf.set_line(inner.x, y, &line, inner.width);
            app.surface.paint_fine(
                buf,
                Rect::new(inner.x + 2, y, 2, 1),
                &super::menu::item_cell(app, item, ui::PANEL),
            );
        }
        if rows.is_empty() {
            buf.set_string(inner.x + 2, inner.y + 2, tr("Nothing to trade."), t.dim());
        }
        // Details of the selected item.
        let foot = Rect::new(inner.x, inner.bottom().saturating_sub(4), inner.width, 4);
        let mut lines = Vec::new();
        if let Some(item) = rows.get(self.cursor) {
            let d = content.item(item);
            let mut stats = Vec::new();
            if d.attack != 0 {
                stats.push(format!("{} {:+}", tr("ATK"), d.attack));
            }
            if d.defense != 0 {
                stats.push(format!("{} {:+}", tr("DEF"), d.defense));
            }
            if d.magic != 0 {
                stats.push(format!("{} {:+}", tr("MAG"), d.magic));
            }
            if let (Some(slot), Some(m)) = (d.slot, members.first())
                && (slot == Slot::Weapon || d.defense != 0)
            {
                let cur = m
                    .equipment
                    .get(slot)
                    .map(|c| content.item(c))
                    .map(|c| (c.attack, c.defense))
                    .unwrap_or((0, 0));
                let delta = if slot == Slot::Weapon {
                    d.attack - cur.0
                } else {
                    d.defense - cur.1
                };
                stats.push(format!("({} {delta:+})", m.name));
            }
            lines.push(Line::styled(d.description.clone(), t.text()));
            if !stats.is_empty() {
                lines.push(Line::styled(stats.join("  "), t.accent()));
            }
            lines.push(Line::styled(
                {
                    let args = [
                        ("qty", self.qty.to_string()),
                        (
                            "gold",
                            if self.tab == Tab::Buy {
                                prices.buy_price(d.price) * self.qty
                            } else {
                                prices.sell_price(d.price) * self.qty
                            }
                            .to_string(),
                        ),
                        ("key", app.ctx.keys.label(Act::Menu)),
                    ];
                    let args: Vec<(&str, &str)> =
                        args.iter().map(|(k, v)| (*k, v.as_str())).collect();
                    if self.tab == Tab::Buy {
                        trf("Quantity {qty}   Total {gold}   {key} switch", &args)
                    } else {
                        trf("Quantity {qty}   Get {gold}   {key} switch", &args)
                    }
                },
                t.dim(),
            ));
        }
        lines.push(Line::styled(self.note.clone(), t.gold()));
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(foot, buf);
    }
}
