//! The pause menu and its pages, plus the settings screen. Every change goes through a
//! `GameState` method; the menu only chooses and shows the result.

use super::settings::{self, BATTLE_SPEEDS, TEXT_SPEEDS};
use super::town::{Prompt, PromptKind};
use super::{App, Flow, Mode, view};
use crate::content::script::QuestPhase;
use crate::content::{ItemKind, SkillKind, Slot, Target};
use crate::input::Act;
use crate::lang::{Lang, tr, trf};
use crate::render::{Canvas, Rgb};
use crate::ui::{self, INK, PANEL};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    Items,
    Equip,
    Skills,
    Status,
    Formation,
    Quests,
    Codex,
    Bestiary,
    People,
    World,
    Map,
    Save,
}

/// The main menu: what each entry is (the English word), its label and its page.
const MAIN_LEN: usize = 15;

fn main_entries() -> [(&'static str, &'static str, Option<Page>); MAIN_LEN] {
    [
        ("Items", tr("Items"), Some(Page::Items)),
        ("Equipment", tr("Equipment"), Some(Page::Equip)),
        ("Skills", tr("Skills"), Some(Page::Skills)),
        ("Status", tr("Status"), Some(Page::Status)),
        ("Formation", tr("Formation"), Some(Page::Formation)),
        ("Quests", tr("Quests"), Some(Page::Quests)),
        ("Codex", tr("Codex"), Some(Page::Codex)),
        ("Bestiary", tr("Bestiary"), Some(Page::Bestiary)),
        ("People", tr("People"), Some(Page::People)),
        ("World", tr("World"), Some(Page::World)),
        ("Map", tr("Map"), Some(Page::Map)),
        ("Save", tr("Save"), Some(Page::Save)),
        ("Settings", tr("Settings"), None),
        ("Keys", tr("Keys"), None),
        ("Quit to title", tr("Quit to title"), None),
    ]
}

/// A second choice inside a page (who gets the herb, which piece of gear).
#[derive(Clone, Debug, PartialEq)]
enum Sub {
    None,
    /// Choose a party member to use an item or a skill on.
    Target {
        what: Use,
        cursor: usize,
    },
    /// Choose a piece of gear for a slot.
    Gear {
        slot: Slot,
        options: Vec<Option<String>>,
        cursor: usize,
    },
    /// First member picked in Formation.
    Picked(usize),
}

#[derive(Clone, Debug, PartialEq)]
enum Use {
    Item(String),
    Skill(String),
}

pub struct Menu {
    page: Page,
    main_cursor: usize,
    cursor: usize,
    member: usize,
    sub: Sub,
    note: String,
    /// Opened with a shortcut: Esc closes instead of going back to the main list.
    direct: bool,
}

impl Menu {
    pub fn open(_app: &App, page: Page) -> Menu {
        Menu {
            page,
            main_cursor: main_entries()
                .iter()
                .position(|(_, _, p)| *p == Some(page))
                .unwrap_or(0),
            cursor: 0,
            member: 0,
            sub: Sub::None,
            note: String::new(),
            direct: page != Page::Main,
        }
    }

    fn back(&mut self) -> Flow {
        if self.sub != Sub::None {
            self.sub = Sub::None;
            return Flow::Stay;
        }
        if self.page == Page::Main || self.direct {
            return Flow::Close;
        }
        self.page = Page::Main;
        self.note.clear();
        Flow::Stay
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        if app.session.is_none() {
            return Flow::Close;
        }
        if matches!(act, Some(Act::Cancel)) {
            return self.back();
        }
        if matches!(act, Some(Act::Menu)) && self.sub == Sub::None {
            return Flow::Close;
        }
        // Sub-choices first.
        match self.sub.clone() {
            Sub::Target { what, cursor } => {
                let n = app.session.as_ref().unwrap().g.active.len();
                match act {
                    Some(Act::Up) => {
                        self.sub = Sub::Target {
                            what,
                            cursor: (cursor + n - 1) % n,
                        }
                    }
                    Some(Act::Down) => {
                        self.sub = Sub::Target {
                            what,
                            cursor: (cursor + 1) % n,
                        }
                    }
                    Some(Act::Confirm) => {
                        self.apply_use(app, &what, cursor);
                        self.sub = Sub::None;
                    }
                    _ => {}
                }
                return Flow::Stay;
            }
            Sub::Gear {
                slot,
                options,
                cursor,
            } => {
                let n = options.len();
                match act {
                    Some(Act::Up) => {
                        self.sub = Sub::Gear {
                            slot,
                            options,
                            cursor: (cursor + n - 1) % n,
                        }
                    }
                    Some(Act::Down) => {
                        self.sub = Sub::Gear {
                            slot,
                            options,
                            cursor: (cursor + 1) % n,
                        }
                    }
                    Some(Act::Confirm) => {
                        let content = &app.ctx.content;
                        let s = app.session.as_mut().unwrap();
                        let id = s.g.party[self.member].id.clone();
                        self.note =
                            s.g.equip(&id, slot, options[cursor].as_deref(), content)
                                .unwrap_or_else(|e| e);
                        self.sub = Sub::None;
                    }
                    _ => {}
                }
                return Flow::Stay;
            }
            _ => {}
        }
        let party_n = app.session.as_ref().unwrap().g.party.len();
        match self.page {
            Page::Main => match act {
                Some(Act::Up) => self.main_cursor = (self.main_cursor + MAIN_LEN - 1) % MAIN_LEN,
                Some(Act::Down) => self.main_cursor = (self.main_cursor + 1) % MAIN_LEN,
                Some(Act::Confirm) => {
                    let (label, _, page) = main_entries()[self.main_cursor];
                    if let Some(p) = page {
                        self.page = p;
                        self.cursor = 0;
                        self.note.clear();
                    } else {
                        match label {
                            "Settings" => app.queue.push(Mode::Settings(SettingsUi::new(false))),
                            "Keys" => app.queue.push(Mode::Card(super::explore::help_card(app))),
                            _ => app.queue.push(Mode::Prompt(Prompt::yes_no(
                                PromptKind::QuitTitle,
                                tr("Quit"),
                                vec![
                                    tr("Return to the title screen?").into(),
                                    tr("The game is saved to the autosave slot first.").into(),
                                ],
                                tr("Quit to title"),
                            ))),
                        }
                    }
                }
                _ => {}
            },
            Page::Equip | Page::Skills | Page::Status
                if matches!(act, Some(Act::Left | Act::Right)) =>
            {
                let d = if act == Some(Act::Left) {
                    party_n - 1
                } else {
                    1
                };
                self.member = (self.member + d) % party_n;
                self.cursor = 0;
                self.note.clear();
            }
            _ => {
                let n = self.rows(app);
                match act {
                    Some(Act::Up) if n > 0 => self.cursor = (self.cursor + n - 1) % n,
                    Some(Act::Down) if n > 0 => self.cursor = (self.cursor + 1) % n,
                    Some(Act::Confirm) => return self.confirm(app),
                    _ => {}
                }
            }
        }
        Flow::Stay
    }

    /// How many rows the current page lists.
    fn rows(&self, app: &App) -> usize {
        let s = app.session.as_ref().unwrap();
        match self.page {
            Page::Items => items(app).len(),
            Page::Equip => Slot::ALL.len(),
            Page::Skills => skills(app, self.member).len(),
            Page::Formation => s.g.party.len(),
            Page::Quests => quests(app).len(),
            Page::Codex => codex(app).len(),
            Page::Bestiary => bestiary(app).len(),
            Page::People => people(app).len(),
            Page::World => app.ctx.content.factions.len(),
            Page::Save => 5,
            _ => 0,
        }
    }

    fn confirm(&mut self, app: &mut App) -> Flow {
        let content = &app.ctx.content;
        match self.page {
            Page::Items => {
                let list = items(app);
                let Some(id) = list.get(self.cursor) else {
                    return Flow::Stay;
                };
                let d = content.item(id);
                match &d.use_effect {
                    Some(u) if d.kind == ItemKind::Consumable => {
                        if u.battle_only || u.damage > 0 || u.escape {
                            self.note = trf("{item} is for battle.", &[("item", &d.name)]);
                        } else if u.all || u.warp_home {
                            self.apply_use(app, &Use::Item(id.clone()), 0);
                        } else {
                            self.sub = Sub::Target {
                                what: Use::Item(id.clone()),
                                cursor: 0,
                            };
                        }
                    }
                    _ => self.note = d.description.clone(),
                }
            }
            Page::Equip => {
                let s = app.session.as_ref().unwrap();
                let slot = Slot::ALL[self.cursor];
                let id = &s.g.party[self.member].id;
                let mut options: Vec<Option<String>> =
                    s.g.equippable(id, slot, content)
                        .into_iter()
                        .map(Some)
                        .collect();
                if s.g.party[self.member].equipment.get(slot).is_some() {
                    options.push(None);
                }
                if options.is_empty() {
                    self.note = tr("Nothing in the bag fits there.").into();
                } else {
                    self.sub = Sub::Gear {
                        slot,
                        options,
                        cursor: 0,
                    };
                }
            }
            Page::Skills => {
                let list = skills(app, self.member);
                let Some(id) = list.get(self.cursor) else {
                    return Flow::Stay;
                };
                let sk = content.skill(id);
                if !matches!(
                    sk.kind,
                    SkillKind::Heal | SkillKind::Revive | SkillKind::Cure
                ) {
                    self.note = trf("{skill} is used in battle.", &[("skill", &sk.name)]);
                } else if matches!(sk.target, Target::AllAllies | Target::SelfOnly) {
                    self.apply_use(app, &Use::Skill(id.clone()), 0);
                } else {
                    self.sub = Sub::Target {
                        what: Use::Skill(id.clone()),
                        cursor: 0,
                    };
                }
            }
            Page::Formation => {
                let s = app.session.as_mut().unwrap();
                let order = formation_order(&s.g);
                let pick = self.cursor;
                match self.sub {
                    Sub::Picked(first) => {
                        self.sub = Sub::None;
                        let a = &order[first];
                        let b = &order[pick];
                        let ia = s.g.active.iter().position(|x| x == a);
                        let ib = s.g.active.iter().position(|x| x == b);
                        self.note = match (ia, ib) {
                            _ if first == pick => s.g.toggle_active(a).unwrap_or_else(|e| e),
                            (Some(x), Some(y)) => s.g.swap_active(x, y).unwrap_or_else(|e| e),
                            (Some(x), None) | (None, Some(x)) => {
                                let (inside, outside) = if ia.is_some() { (a, b) } else { (b, a) };
                                if x == 0 {
                                    trf(
                                        "{name} always leads the party.",
                                        &[("name", &s.g.party[0].name)],
                                    )
                                } else {
                                    let outside = outside.clone();
                                    let _ = inside;
                                    s.g.active[x] = outside;
                                    tr("The line-up changes.").into()
                                }
                            }
                            (None, None) => tr("Both are in reserve.").into(),
                        };
                    }
                    _ => self.sub = Sub::Picked(pick),
                }
            }
            Page::Save => {
                let slot = self.cursor as i64 + 1;
                let used = app
                    .ctx
                    .store
                    .as_ref()
                    .and_then(|st| st.list().ok())
                    .is_some_and(|l| l.iter().any(|i| i.slot == slot));
                if app.ctx.store.is_none() {
                    self.note = app
                        .ctx
                        .store_error
                        .as_ref()
                        .map(|e| e.text())
                        .unwrap_or_else(|| tr("Saving is not available.").into());
                } else if used {
                    app.queue.push(Mode::Prompt(Prompt::yes_no(
                        PromptKind::Overwrite(slot),
                        tr("Save"),
                        vec![trf("Overwrite slot {n}?", &[("n", &slot.to_string())])],
                        tr("Overwrite"),
                    )));
                } else {
                    save_to(app, slot);
                }
            }
            _ => {}
        }
        Flow::Stay
    }

    fn apply_use(&mut self, app: &mut App, what: &Use, target: usize) {
        let content = &app.ctx.content;
        let s = app.session.as_mut().unwrap();
        let target_id =
            s.g.active
                .get(target)
                .cloned()
                .unwrap_or_else(|| s.g.party[0].id.clone());
        let before = s.g.map.clone();
        let result = match what {
            Use::Item(i) => s.g.use_item(i, &target_id, content),
            Use::Skill(k) => {
                let caster = s.g.party[self.member].id.clone();
                s.g.cast_field(&caster, k, &target_id, content)
            }
        };
        self.note = result.unwrap_or_else(|e| e);
        // A return charm moved the party: rebuild the map.
        if s.g.map != before || s.field.map_id != s.g.map {
            let (m, x, y) = (s.g.map.clone(), s.g.x, s.g.y);
            app.warp(&m, x, y);
        }
    }

    // ------------------------------------------------------------------ drawing

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let w = area.width.min(100);
        let h = area.height.min(32);
        let rect = ui::centered(area, w, h);
        let title = match self.page {
            Page::Main => tr("Menu"),
            Page::Items => tr("Items"),
            Page::Equip => tr("Equipment"),
            Page::Skills => tr("Skills"),
            Page::Status => tr("Status"),
            Page::Formation => tr("Formation"),
            Page::Quests => tr("Quests"),
            Page::Codex => tr("Codex"),
            Page::Bestiary => tr("Bestiary"),
            Page::People => tr("People"),
            Page::World => tr("World"),
            Page::Map => tr("Map"),
            Page::Save => tr("Save"),
        };
        let inner = t.frame(buf, rect, title);
        let body = Rect::new(
            inner.x,
            inner.y,
            inner.width,
            inner.height.saturating_sub(1),
        );
        let foot = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1);
        match self.page {
            Page::Main => self.draw_main(app, buf, body),
            Page::Items => self.draw_items(app, buf, body),
            Page::Equip => self.draw_equip(app, buf, body),
            Page::Skills => self.draw_skills(app, buf, body),
            Page::Status => self.draw_status(app, buf, body),
            Page::Formation => self.draw_formation(app, buf, body),
            Page::Quests => self.draw_quests(app, buf, body),
            Page::Codex => self.draw_codex(app, buf, body),
            Page::Bestiary => self.draw_bestiary(app, buf, body),
            Page::People => self.draw_people(app, buf, body),
            Page::World => self.draw_world(app, buf, body),
            Page::Map => self.draw_map(app, buf, body),
            Page::Save => self.draw_save(app, buf, body),
        }
        let hint = if self.note.is_empty() {
            match self.page {
                Page::Equip | Page::Skills | Page::Status => {
                    tr("Left/Right: party member   Esc: back").to_string()
                }
                _ => tr("Enter: choose   Esc: back").to_string(),
            }
        } else {
            self.note.clone()
        };
        buf.set_stringn(
            foot.x,
            foot.y,
            hint,
            foot.width as usize,
            if self.note.is_empty() {
                t.dim()
            } else {
                t.gold()
            },
        );
        if let Sub::Target { cursor, .. } = &self.sub {
            self.draw_target(app, buf, rect, *cursor);
        }
        if let Sub::Gear {
            options, cursor, ..
        } = &self.sub
        {
            self.draw_gear(app, buf, rect, options, *cursor);
        }
    }

    fn split(area: Rect, left: u16) -> (Rect, Rect) {
        let left = left.min(area.width / 2);
        (
            Rect::new(area.x, area.y, left, area.height),
            Rect::new(
                area.x + left + 1,
                area.y,
                area.width - left - 1,
                area.height,
            ),
        )
    }

    fn list(
        &self,
        app: &App,
        buf: &mut Buffer,
        area: Rect,
        rows: &[(String, String, bool)],
        cursor: usize,
    ) {
        let t = &app.ctx.theme;
        let n = area.height as usize;
        let start = ui::scroll(cursor, n);
        for (k, (label, right, ok)) in rows.iter().enumerate().skip(start).take(n) {
            let width = area.width as usize;
            let room = width.saturating_sub(right.chars().count() + 3);
            // A label too long for its room ends in "…" and keeps a space before the right
            // column, so the two never run together.
            let gap = usize::from(!right.is_empty());
            let shown: String = if label.chars().count() + gap <= room {
                label.clone()
            } else {
                let keep = room.saturating_sub(gap + 1);
                label.chars().take(keep).chain(['…']).collect()
            };
            let mut line = t.row(format!("{shown:<room$}"), k == cursor, *ok);
            line.spans.push(Span::styled(right.clone(), t.dim()));
            buf.set_line(area.x, area.y + (k - start) as u16, &line, area.width);
        }
    }

    fn draw_main(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let (l, r) = Self::split(area, 20);
        let rows: Vec<(String, String, bool)> = main_entries()
            .iter()
            .map(|(_, n, _)| (n.to_string(), String::new(), true))
            .collect();
        self.list(app, buf, l, &rows, self.main_cursor);
        let mut lines = vec![];
        for c in s.g.active_members() {
            let d = c.derive(content);
            let class = c.class_def(content);
            lines.push(Line::from(vec![
                Span::styled(format!("{:<10}", c.name), t.title()),
                Span::styled(format!("{:<14}", class.name), t.dim()),
                Span::styled(format!("{} {}", tr("Lv"), c.level), t.text()),
            ]));
            lines.push(Line::from(vec![
                Span::styled(format!("  {} ", tr("HP")), t.dim()),
                t.gauge(c.hp, d.max_hp, 10, t.hp_style(c.hp, d.max_hp)),
                Span::styled(format!(" {}/{}", c.hp, d.max_hp), t.text()),
                Span::styled(
                    if d.max_mp > 0 {
                        format!("   {} {}/{}", tr("MP"), c.mp, d.max_mp)
                    } else {
                        String::new()
                    },
                    t.mp(),
                ),
            ]));
        }
        let reserve = s.g.reserve();
        if !reserve.is_empty() {
            let names: Vec<&str> = reserve.iter().map(|c| c.name.as_str()).collect();
            lines.push(Line::styled(
                trf("Reserve: {names}", &[("names", &names.join(", "))]),
                t.dim(),
            ));
        }
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(format!("{} ", tr("Gold")), t.dim()),
            Span::styled(s.g.gold.to_string(), t.gold()),
            Span::styled(format!("   {} ", tr("Played")), t.dim()),
            Span::styled(play_time(s.g.play_seconds), t.text()),
        ]));
        lines.push(Line::styled(
            format!("{}  {}", s.g.time.long(), s.g.time.clock()),
            t.dim(),
        ));
        lines.push(Line::from(vec![
            Span::styled(format!("{} ", tr("Runes")), t.dim()),
            Span::styled(s.g.runes.len().to_string(), t.accent()),
            Span::styled(format!("   {} ", tr("Tidewright's Pages")), t.dim()),
            Span::styled(
                content
                    .items
                    .values()
                    .filter(|i| i.kind == ItemKind::Collectible)
                    .map(|i| s.g.count(&i.id))
                    .sum::<u32>()
                    .to_string(),
                t.gold(),
            ),
        ]));
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(r, buf);
    }

    fn draw_items(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let list = items(app);
        let (l, r) = Self::split(area, 34);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|i| {
                let d = content.item(i);
                (
                    d.name.clone(),
                    format!("x{}", s.g.count(i)),
                    d.kind == ItemKind::Consumable,
                )
            })
            .collect();
        if rows.is_empty() {
            buf.set_string(l.x + 2, l.y, tr("The bag is empty."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        if let Some(id) = list.get(self.cursor) {
            item_details(app, buf, r, id);
        }
    }

    fn member_header(&self, app: &App, buf: &mut Buffer, area: Rect) -> Rect {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let c = &s.g.party[self.member];
        let class = c.class_def(content);
        let mut x = area.x;
        if let Some(canvas) = view::sprite_canvas(app, &c.sprite, "down_0", &c.recolor, PANEL) {
            app.surface
                .paint_fit(buf, Rect::new(area.x, area.y, 16, 8), &canvas);
            x += 18;
        }
        let line = Line::from(vec![
            Span::styled("◂ ", t.accent()),
            Span::styled(c.name.clone(), t.title()),
            Span::styled(" ▸", t.accent()),
            Span::styled(
                format!("   {} {} {}", class.name, tr("Lv"), c.level),
                t.dim(),
            ),
        ]);
        buf.set_line(x, area.y, &line, area.width - (x - area.x));
        let d = c.derive(content);
        let line2 = Line::from(vec![
            Span::styled(
                format!("{} {}/{}  ", tr("HP"), c.hp, d.max_hp),
                t.hp_style(c.hp, d.max_hp),
            ),
            Span::styled(
                if d.max_mp > 0 {
                    format!("{} {}/{}", tr("MP"), c.mp, d.max_mp)
                } else {
                    String::new()
                },
                t.mp(),
            ),
        ]);
        buf.set_line(x, area.y + 1, &line2, area.width - (x - area.x));
        let line3 = Line::from(vec![Span::styled(
            format!(
                "{} {}  {} {}  {} {}  {} {}  {} {}",
                tr("ATK"),
                d.attack,
                tr("DEF"),
                d.defense,
                tr("MAG"),
                d.magic,
                tr("SPI"),
                d.spirit,
                tr("SPD"),
                d.speed
            ),
            t.text(),
        )]);
        buf.set_line(x, area.y + 2, &line3, area.width - (x - area.x));
        let top = 9;
        Rect::new(
            area.x,
            area.y + top,
            area.width,
            area.height.saturating_sub(top),
        )
    }

    fn draw_equip(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let rest = self.member_header(app, buf, area);
        let c = &s.g.party[self.member];
        let rows: Vec<(String, String, bool)> = Slot::ALL
            .iter()
            .map(|slot| {
                let name = c
                    .equipment
                    .get(*slot)
                    .map(|i| content.item(i).name.clone())
                    .unwrap_or_else(|| tr("(nothing)").into());
                (format!("{:<8}{name}", slot.label()), String::new(), true)
            })
            .collect();
        let (l, r) = Self::split(rest, 40);
        self.list(app, buf, l, &rows, self.cursor);
        if let Some(i) = c.equipment.get(Slot::ALL[self.cursor]) {
            item_details(app, buf, r, i);
        }
    }

    fn draw_gear(
        &self,
        app: &App,
        buf: &mut Buffer,
        rect: Rect,
        options: &[Option<String>],
        cursor: usize,
    ) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let c = &s.g.party[self.member];
        let now = c.derive(content);
        let w = 56.min(rect.width);
        let h = (options.len() as u16 + 5).min(rect.height);
        let r = Rect::new(rect.right() - w - 1, rect.y + 2, w, h);
        let inner = t.frame(buf, r, tr("Equip"));
        for (k, o) in options.iter().enumerate().take(inner.height as usize - 2) {
            let label = o
                .as_ref()
                .map(|i| content.item(i).name.clone())
                .unwrap_or_else(|| tr("(take off)").into());
            buf.set_line(
                inner.x,
                inner.y + k as u16,
                &t.row(label, k == cursor, true),
                inner.width,
            );
        }
        // Preview the change.
        let mut probe = c.clone();
        if let Sub::Gear { slot, .. } = &self.sub {
            probe.equipment.set(*slot, options[cursor].clone());
        }
        let then = probe.derive(content);
        let diff = |a: i32, b: i32| {
            let st = if b > a {
                t.good()
            } else if b < a {
                t.bad()
            } else {
                t.dim()
            };
            Span::styled(format!("{a}>{b} "), st)
        };
        let line = Line::from(vec![
            Span::styled(format!("{} ", tr("ATK")), t.dim()),
            diff(now.attack, then.attack),
            Span::styled(format!("{} ", tr("DEF")), t.dim()),
            diff(now.defense, then.defense),
            Span::styled(format!("{} ", tr("MAG")), t.dim()),
            diff(now.magic, then.magic),
            Span::styled(format!("{} ", tr("SPD")), t.dim()),
            diff(now.speed, then.speed),
        ]);
        buf.set_line(
            inner.x,
            inner.bottom().saturating_sub(1),
            &line,
            inner.width,
        );
    }

    fn draw_skills(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let rest = self.member_header(app, buf, area);
        let list = skills(app, self.member);
        let (l, r) = Self::split(rest, 36);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|id| {
                let s = content.skill(id);
                let field = matches!(
                    s.kind,
                    SkillKind::Heal | SkillKind::Revive | SkillKind::Cure
                );
                (
                    s.name.clone(),
                    if s.mp > 0 {
                        format!("{} {}", s.mp, tr("MP"))
                    } else {
                        String::new()
                    },
                    field,
                )
            })
            .collect();
        if rows.is_empty() {
            buf.set_string(l.x + 2, l.y, tr("No skills yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        if let Some(id) = list.get(self.cursor) {
            let s = content.skill(id);
            let mut lines = vec![
                Line::styled(s.name.clone(), t.title()),
                Line::styled(s.description.clone(), t.text()),
            ];
            if !s.runes.is_empty() {
                let names: Vec<String> = s
                    .runes
                    .iter()
                    .filter_map(|r| content.rune(r))
                    .map(|r| r.name.clone())
                    .collect();
                lines.push(Line::styled(
                    trf("Runes: {runes}", &[("runes", &names.join(" + "))]),
                    t.accent(),
                ));
            }
            if let Some(e) = s.element
                && e != crate::content::Element::None
            {
                lines.push(Line::styled(
                    trf("Element: {element}", &[("element", e.label())]),
                    t.magic(),
                ));
            }
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .render(r, buf);
        }
    }

    fn draw_status(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let rest = self.member_header(app, buf, area);
        let c = &s.g.party[self.member];
        let d = c.derive(content);
        let class = c.class_def(content);
        let mut lines = vec![
            Line::styled(class.description.clone(), t.dim()),
            Line::from(""),
        ];
        for a in crate::content::Attr::ALL {
            lines.push(Line::from(vec![
                Span::styled(format!("{:<14}", a.long()), t.dim()),
                Span::styled(format!("{:>3}", d.stats.get(a)), t.text()),
            ]));
        }
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(format!("{:<14}", tr("Experience")), t.dim()),
            Span::styled(c.xp.to_string(), t.text()),
            Span::styled(
                c.xp_to_next(content)
                    .map(|n| format!("   {}", trf("next level in {n}", &[("n", &n.to_string())])))
                    .unwrap_or_else(|| format!("   {}", tr("(highest level)"))),
                t.dim(),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled(format!("{:<14}", tr("Critical")), t.dim()),
            Span::styled(format!("{:.0}%", d.crit * 100.0), t.text()),
        ]));
        if !c.statuses.is_empty() {
            let st: Vec<&str> = c.statuses.iter().map(|s| s.label()).collect();
            lines.push(Line::styled(st.join(", "), t.bad()));
        }
        if let Some(comp) = content.companions.get(&c.id) {
            lines.push(Line::from(""));
            lines.push(Line::styled(comp.bio.clone(), t.text()));
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(rest, buf);
    }

    fn draw_formation(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let order = formation_order(&s.g);
        let rows: Vec<(String, String, bool)> = order
            .iter()
            .enumerate()
            .map(|(k, id)| {
                let c = s.g.member(id).unwrap();
                let active = s.g.active.contains(id);
                let picked = self.sub == Sub::Picked(k);
                (
                    format!(
                        "{}{:<10} {}",
                        if picked { "* " } else { "" },
                        c.name,
                        c.class_def(content).name
                    ),
                    if active {
                        format!("#{}", s.g.active.iter().position(|a| a == id).unwrap() + 1)
                    } else {
                        "reserve".into()
                    },
                    true,
                )
            })
            .collect();
        let (l, r) = Self::split(area, 40);
        self.list(app, buf, l, &rows, self.cursor);
        let lines = vec![
            Line::styled(tr("Pick one member, then another to swap them."), t.text()),
            Line::styled(
                tr("Pick the same member twice to move them between the line-up and the reserve."),
                t.text(),
            ),
            Line::from(""),
            Line::styled(tr("Members in front are attacked more often."), t.dim()),
        ];
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(r, buf);
    }

    fn draw_quests(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let list = quests(app);
        let (l, r) = Self::split(area, 34);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|(id, phase)| {
                (
                    content.quests[id].title.clone(),
                    match phase {
                        QuestPhase::Active => "",
                        QuestPhase::Done => tr("done"),
                        QuestPhase::Failed => tr("failed"),
                        QuestPhase::Expired => tr("expired"),
                        _ => "",
                    }
                    .into(),
                    *phase == QuestPhase::Active,
                )
            })
            .collect();
        if rows.is_empty() {
            buf.set_string(l.x + 2, l.y, tr("No quests yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        if let Some((id, _)) = list.get(self.cursor) {
            let q = &content.quests[id];
            let giver = content
                .npcs
                .get(&q.giver)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| q.giver.clone());
            let mut lines = vec![
                Line::styled(q.title.clone(), t.title()),
                Line::styled(trf("From {giver}", &[("giver", &giver)]), t.dim()),
                Line::styled(q.description.clone(), t.text()),
                Line::from(""),
            ];
            for o in &q.objectives {
                let done = s.g.objective_done(id, &o.id, content);
                let have = s.g.quests[id].progress.get(&o.id).copied().unwrap_or(0);
                let mark = if done { "✓" } else { "·" };
                let count = if o.count > 1 {
                    format!(" ({}/{})", have.min(o.count), o.count)
                } else {
                    String::new()
                };
                let opt = if o.optional {
                    format!(" {}", tr("(optional)"))
                } else {
                    String::new()
                };
                lines.push(Line::from(vec![
                    Span::styled(format!("{mark} "), if done { t.good() } else { t.accent() }),
                    Span::styled(
                        format!("{}{count}{opt}", o.text),
                        if done { t.dim() } else { t.text() },
                    ),
                ]));
            }
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .render(r, buf);
        }
    }

    fn draw_codex(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let list = codex(app);
        let (l, r) = Self::split(area, 32);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|(title, section, _)| (title.clone(), section.clone(), true))
            .collect();
        if rows.is_empty() {
            buf.set_string(l.x + 2, l.y, tr("Nothing recorded yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        if let Some((title, _, text)) = list.get(self.cursor) {
            Paragraph::new(vec![
                Line::styled(title.clone(), t.title()),
                Line::from(""),
                Line::styled(text.clone(), t.text()),
            ])
            .wrap(Wrap { trim: true })
            .render(r, buf);
        }
    }

    fn draw_bestiary(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let list = bestiary(app);
        let (l, r) = Self::split(area, 28);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|id| {
                let e = &s.g.bestiary[id];
                (
                    content.enemy(id).name.clone(),
                    format!("{}", e.defeated),
                    e.defeated > 0,
                )
            })
            .collect();
        if rows.is_empty() {
            buf.set_string(l.x + 2, l.y, tr("No creatures met yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        let Some(id) = list.get(self.cursor) else {
            return;
        };
        let def = content.enemy(id);
        let entry = &s.g.bestiary[id];
        let mut text_area = r;
        if let Some(c) = view::sprite_canvas(app, &def.sprite, "idle_0", &def.recolor, PANEL) {
            let c = if c.height as u16 / 2 > r.height / 2 {
                c.half()
            } else {
                c
            };
            let rows = (c.height as u16).div_ceil(2);
            app.surface
                .paint_small(buf, Rect::new(r.x, r.y, c.width as u16, rows), &c);
            text_area = Rect::new(
                r.x,
                r.y + rows + 1,
                r.width,
                r.height.saturating_sub(rows + 1),
            );
        }
        let list_or = |v: Vec<&str>| {
            if v.is_empty() {
                tr("unknown").to_string()
            } else {
                v.join(", ")
            }
        };
        let mut lines = vec![
            Line::from(vec![
                Span::styled(def.name.clone(), t.title()),
                Span::styled(format!("   {}", def.species), t.dim()),
            ]),
            Line::styled(trf("Found in {place}", &[("place", &def.habitat)]), t.dim()),
            Line::styled(def.description.clone(), t.text()),
        ];
        if entry.defeated > 0 {
            lines.push(Line::from(vec![
                Span::styled(format!("{} ", tr("Weak to")), t.dim()),
                Span::styled(
                    list_or(entry.weaknesses.iter().map(|e| e.label()).collect()),
                    t.good(),
                ),
                Span::styled(format!("   {} ", tr("Resists")), t.dim()),
                Span::styled(
                    list_or(entry.resistances.iter().map(|e| e.label()).collect()),
                    t.bad(),
                ),
            ]));
            if !def.diet.is_empty() {
                lines.push(Line::styled(
                    trf("Eats {food}", &[("food", &def.diet)]),
                    t.dim(),
                ));
            }
        } else {
            lines.push(Line::styled(tr("Defeat one to learn more."), t.dim()));
        }
        lines.push(Line::styled(
            trf(
                "Seen {seen}   Defeated {defeated}",
                &[
                    ("seen", &entry.seen.to_string()),
                    ("defeated", &entry.defeated.to_string()),
                ],
            ),
            t.dim(),
        ));
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(text_area, buf);
    }

    /// Factions, how they fare and how they see the party, and what is going on.
    fn draw_world(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let w = &app.session.as_ref().unwrap().g.world;
        let (l, r) = Self::split(area, 30);
        let rows: Vec<(String, String, bool)> = content
            .factions
            .values()
            .map(|f| {
                let cond = w.faction(&f.id).map_or("", |s| s.condition());
                (f.name.clone(), cond.to_string(), true)
            })
            .collect();
        self.list(app, buf, l, &rows, self.cursor);
        let mut lines = Vec::new();
        if let Some(f) = content.factions.values().nth(self.cursor) {
            let st = w.faction(&f.id).cloned().unwrap_or_default();
            lines.push(Line::from(vec![
                Span::styled(f.name.clone(), t.title()),
                Span::styled(
                    format!(
                        "   {}",
                        trf(
                            "{label}, led by {leader}",
                            &[("label", &f.label), ("leader", &f.leader)]
                        )
                    ),
                    t.dim(),
                ),
            ]));
            lines.push(Line::styled(f.goal.clone(), t.text()));
            lines.push(Line::default());
            let labels = [tr("Stores"), tr("Strength")];
            let w = labels.iter().map(|l| l.chars().count()).max().unwrap_or(0) + 1;
            for (label, v) in labels.into_iter().zip([st.resources, st.strength]) {
                lines.push(Line::from(vec![
                    Span::styled(format!("{label:<w$}"), t.dim()),
                    t.gauge(v, 100, 12, t.accent()),
                ]));
            }
            lines.push(Line::from(vec![
                Span::styled(format!("{} ", tr("Toward you")), t.dim()),
                Span::styled(st.regard(), t.gold()),
            ]));
        }
        lines.push(Line::default());
        lines.push(Line::styled(tr("News"), t.title()));
        let news = w.active_events(content);
        if news.is_empty() {
            lines.push(Line::styled(tr("Nothing out of the ordinary."), t.dim()));
        }
        for e in news {
            let who = content
                .factions
                .get(&e.faction)
                .map_or("", |f| f.name.as_str());
            lines.push(Line::from(vec![
                Span::styled(e.title.clone(), t.text()),
                Span::styled(format!("  ({who})"), t.dim()),
            ]));
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(r, buf);
    }

    fn draw_people(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let w = &s.g.world;
        let list = people(app);
        let (l, r) = Self::split(area, 30);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|id| {
                let name = content
                    .npcs
                    .get(id)
                    .map(|n| n.name.clone())
                    .or_else(|| content.companions.get(id).map(|c| c.name.clone()))
                    .unwrap_or_else(|| id.clone());
                (name, w.npcs[id].toward_player.describe().into(), true)
            })
            .collect();
        let header = Line::from(vec![
            Span::styled(format!("{} ", tr("Standing:")), t.dim()),
            Span::styled(w.standing(), t.gold()),
            Span::styled(format!(" ({})", w.reputation), t.dim()),
        ]);
        buf.set_line(l.x, l.y, &header, l.width);
        let l = Rect::new(l.x, l.y + 2, l.width, l.height.saturating_sub(2));
        if rows.is_empty() {
            buf.set_string(l.x + 2, l.y, tr("You haven't met anyone yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        let Some(id) = list.get(self.cursor) else {
            let lines: Vec<Line> = w
                .chronicle
                .iter()
                .rev()
                .take(r.height as usize)
                .flat_map(|c| {
                    let mut l = vec![Line::styled(c.text.clone(), t.text())];
                    if let Some(tale) = app.ai.tales.get(&super::ai::entry_key(c)) {
                        l.push(Line::styled(format!("  {tale}"), t.dim()));
                    }
                    l
                })
                .collect();
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .render(r, buf);
            return;
        };
        let st = &w.npcs[id];
        let mut lines = Vec::new();
        if let Some(n) = content.npcs.get(id) {
            lines.push(Line::from(vec![
                Span::styled(n.name.clone(), t.title()),
                Span::styled(format!("   {}, {}", n.occupation, n.age), t.dim()),
            ]));
        } else if let Some(c) = content.companions.get(id) {
            lines.push(Line::styled(c.name.clone(), t.title()));
            lines.push(Line::styled(c.bio.clone(), t.dim()));
        }
        let rel = &st.toward_player;
        // The labels line up after the longest one in the language of the moment.
        let w = [tr("Friendship"), tr("Trust"), tr("Respect"), tr("Approval")]
            .iter()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0)
            + 1;
        let bar = |label: &str, v: f32| {
            Line::from(vec![
                Span::styled(format!("{label:<w$}"), t.dim()),
                t.gauge(
                    ((v + 1.0) * 50.0) as i32,
                    100,
                    10,
                    if v >= 0.0 { t.good() } else { t.bad() },
                ),
            ])
        };
        lines.push(Line::from(""));
        lines.push(bar(tr("Friendship"), rel.friendship));
        lines.push(bar(tr("Trust"), rel.trust));
        lines.push(bar(tr("Respect"), rel.respect));
        if content.companions.contains_key(id) {
            lines.push(bar(tr("Approval"), rel.affection));
        }
        lines.push(Line::styled(
            trf("Talked {n} times", &[("n", &st.talks.to_string())]),
            t.dim(),
        ));
        let source = super::summary_source(st);
        if !source.is_empty() {
            let name = content
                .npcs
                .get(id)
                .map(|n| n.name.clone())
                .or_else(|| content.companions.get(id).map(|c| c.name.clone()))
                .unwrap_or_default();
            let summary = app
                .ai
                .summaries
                .get(id)
                .cloned()
                .unwrap_or_else(|| crate::ai::tasks::fallback_summary(&name, &source));
            lines.push(Line::from(""));
            lines.push(Line::styled(summary, t.text()));
        }
        let mems: Vec<&crate::world::Memory> = st
            .memories
            .iter()
            .filter(|m| m.category == "player")
            .rev()
            .take(4)
            .collect();
        if !mems.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::styled(tr("Remembers that you..."), t.accent()));
            for m in mems {
                let how = if m.source == "rumor" {
                    format!(" {}", tr("(heard it)"))
                } else {
                    String::new()
                };
                lines.push(Line::styled(format!("  {}{how}", m.text), t.text()));
            }
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(r, buf);
    }

    fn draw_map(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let f = &s.field;
        buf.set_string(area.x, area.y, &f.name, t.title());
        let area = Rect::new(
            area.x,
            area.y + 1,
            area.width,
            area.height.saturating_sub(1),
        );
        let scene = app.ctx.art.scene_palette(f.biome.as_deref());
        // One pixel block per tile, scaled up to fit.
        let k = ((area.width as i32 / f.width.max(1))
            .min(area.height as i32 * 2 / f.height.max(1)))
        .clamp(1, 4);
        let mut c = Canvas::new(area.width as usize, area.height as usize * 2, INK);
        let ox = (area.width as i32 - f.width * k) / 2;
        let oy = (area.height as i32 * 2 - f.height * k) / 2;
        for y in 0..f.height {
            for x in 0..f.width {
                let Some(idx) = f.tile(x, y) else { continue };
                let col = scene.named(&content.tile(idx).color);
                c.fill_rect(ox + x * k, oy + y * k, k, k, col);
            }
        }
        if (app.frame / 10).is_multiple_of(2) {
            c.fill_rect(ox + s.g.x * k, oy + s.g.y * k, k, k, Rgb(0xfb, 0xf6, 0xe9));
        }
        app.surface.paint_small(buf, area, &c);
    }

    fn draw_save(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let infos = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.list().ok())
            .unwrap_or_default();
        let mut rows = Vec::new();
        for slot in 1..=5 {
            let label = match infos.iter().find(|i| i.slot == slot) {
                Some(i) => slot_label(i),
                None => trf("Slot {n}   (empty)", &[("n", &slot.to_string())]),
            };
            rows.push((label, String::new(), true));
        }
        self.list(app, buf, area, &rows, self.cursor);
        if let Some(a) = infos.iter().find(|i| i.slot == 0) {
            buf.set_stringn(
                area.x + 2,
                area.y + 6,
                trf("Autosave: {slot}", &[("slot", &slot_label(a))]),
                area.width as usize,
                t.dim(),
            );
        }
    }

    fn draw_target(&self, app: &App, buf: &mut Buffer, rect: Rect, cursor: usize) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let n = s.g.active.len() as u16;
        let r = Rect::new(
            rect.right().saturating_sub(42),
            rect.y + 2,
            40.min(rect.width),
            n + 2,
        );
        let inner = t.frame(buf, r, tr("On whom?"));
        for (k, c) in s.g.active_members().iter().enumerate() {
            let d = c.derive(content);
            let mut line = t.row(format!("{:<10}", c.name), k == cursor, true);
            line.spans.push(Span::styled(
                format!("{} {}/{}", tr("HP"), c.hp, d.max_hp),
                t.hp_style(c.hp, d.max_hp),
            ));
            if d.max_mp > 0 {
                line.spans
                    .push(Span::styled(format!("  {} {}", tr("MP"), c.mp), t.mp()));
            }
            buf.set_line(inner.x, inner.y + k as u16, &line, inner.width);
        }
    }
}

pub fn slot_label(i: &crate::persistence::SlotInfo) -> String {
    format!(
        "{:<6} {:<10} {}{:<3} {}{:<2} {:<18} {}",
        if i.slot == 0 {
            tr("Auto").to_string()
        } else {
            trf("Slot {n}", &[("n", &i.slot.to_string())])
        },
        i.hero,
        tr("Lv"),
        i.level,
        tr("Ch"),
        i.chapter,
        i.location.chars().take(18).collect::<String>(),
        play_time(i.play_seconds)
    )
}

pub fn play_time(secs: u64) -> String {
    format!("{}:{:02}", secs / 3600, secs / 60 % 60)
}

/// Write a manual save.
pub fn save_to(app: &mut App, slot: i64) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let Some(store) = app.ctx.store.as_mut() else {
        return;
    };
    let loc = s.field.name.clone();
    match store.save(slot, &s.g, &loc) {
        Ok(()) => {
            let _ = store.backup(0);
            app.toast(trf("Saved to slot {n}.", &[("n", &slot.to_string())]));
        }
        Err(e) => app.toast(trf("Save failed: {error}", &[("error", &e.to_string())])),
    }
}

fn item_details(app: &App, buf: &mut Buffer, area: Rect, id: &str) {
    let t = &app.ctx.theme;
    let d = app.ctx.content.item(id);
    let mut lines = vec![
        Line::styled(d.name.clone(), t.title()),
        Line::styled(d.description.clone(), t.text()),
    ];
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
    for a in crate::content::Attr::ALL {
        let v = d.bonus.get(a);
        if v != 0 {
            stats.push(format!("{} {v:+}", a.short()));
        }
    }
    if !stats.is_empty() {
        lines.push(Line::styled(stats.join("  "), t.accent()));
    }
    if !d.resist.is_empty() {
        let r: Vec<&str> = d.resist.iter().map(|e| e.label()).collect();
        lines.push(Line::styled(
            trf("Resists {elements}", &[("elements", &r.join(", "))]),
            t.good(),
        ));
    }
    if d.price > 0 {
        lines.push(Line::styled(
            trf("Worth {n} gold", &[("n", &(d.price / 2).to_string())]),
            t.dim(),
        ));
    }
    Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .render(area, buf);
}

fn items(app: &App) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let mut list: Vec<String> = s.g.inventory.keys().cloned().collect();
    list.sort_by_key(|i| {
        let d = content.item(i);
        let k = match d.kind {
            ItemKind::Consumable => 0,
            ItemKind::Weapon => 1,
            ItemKind::Armor => 2,
            ItemKind::Collectible => 3,
            ItemKind::Key => 4,
        };
        (k, d.name.clone())
    });
    list
}

fn skills(app: &App, member: usize) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let Some(c) = s.g.party.get(member) else {
        return Vec::new();
    };
    let mut list = c.skills.clone();
    list.extend(
        c.spells(content, &s.g.runes)
            .into_iter()
            .map(|k| k.id.clone()),
    );
    list
}

fn formation_order(g: &crate::game::GameState) -> Vec<String> {
    let mut order = g.active.clone();
    for c in &g.party {
        if !order.contains(&c.id) {
            order.push(c.id.clone());
        }
    }
    order
}

fn quests(app: &App) -> Vec<(String, QuestPhase)> {
    let s = app.session.as_ref().unwrap();
    let mut list: Vec<(String, QuestPhase, u64)> =
        s.g.quests
            .iter()
            .filter_map(|(id, q)| q.phase.map(|p| (id.clone(), p, q.started)))
            .filter(|(_, p, _)| *p != QuestPhase::Available)
            .collect();
    list.sort_by_key(|(_, p, started)| (*p != QuestPhase::Active, u64::MAX - started));
    list.into_iter().map(|(a, b, _)| (a, b)).collect()
}

/// Runes, then lore entries: (title, section, text).
fn codex(app: &App) -> Vec<(String, String, String)> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let mut out = Vec::new();
    for r in &content.runes {
        if s.g.runes.contains(&r.id) {
            out.push((
                format!("{} ({})", r.name, r.meaning),
                tr("rune").into(),
                r.lore.clone(),
            ));
        }
    }
    for id in &s.g.lore {
        if let Some(l) = content.lore.get(id) {
            let note = match l.certainty.as_str() {
                "rumor" => tr("(A rumour. It may not be true.)"),
                "incomplete" => tr("(Pages are missing here.)"),
                "observation" => tr("(Your own notes.)"),
                _ => "",
            };
            let note = if note.is_empty() {
                String::new()
            } else {
                format!("\n\n{note}")
            };
            out.push((
                l.title.clone(),
                l.section.clone(),
                format!("{}{note}", l.text),
            ));
        }
    }
    out
}

/// People met (and companions), most talked-to first.
fn people(app: &App) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let mut list: Vec<(&String, u32)> =
        s.g.world
            .npcs
            .iter()
            .filter(|(id, n)| {
                (n.met || content.companions.contains_key(*id))
                    && (content.npcs.contains_key(*id) || content.companions.contains_key(*id))
            })
            .map(|(id, n)| (id, n.talks))
            .collect();
    list.sort_by_key(|(id, talks)| (std::cmp::Reverse(*talks), (*id).clone()));
    list.into_iter().map(|(id, _)| id.clone()).collect()
}

fn bestiary(app: &App) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    content
        .enemies
        .values()
        .filter(|e| s.g.bestiary.get(&e.id).is_some_and(|b| b.seen > 0))
        .map(|e| e.id.clone())
        .collect()
}

/// A speed setting as the player reads it.
fn speed_name(speed: &str) -> &'static str {
    match speed {
        "slow" => tr("slow"),
        "fast" => tr("fast"),
        "instant" => tr("instant"),
        _ => tr("normal"),
    }
}

/// The settings screen.
pub struct SettingsUi {
    cursor: usize,
    pub full_screen: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    TextSpeed,
    BattleSpeed,
    Effects,
    Away,
    Language,
    Ai,
    Export,
    Import,
}

/// The rows of the settings screen. The online version has no AI yet, and its saves go in and
/// out of the browser as files.
fn settings_rows() -> &'static [Row] {
    use Row::*;
    if cfg!(target_arch = "wasm32") {
        &[
            TextSpeed,
            BattleSpeed,
            Effects,
            Away,
            Language,
            Export,
            Import,
        ]
    } else {
        &[TextSpeed, BattleSpeed, Effects, Away, Language, Ai]
    }
}

impl Row {
    fn label(self) -> &'static str {
        match self {
            Row::TextSpeed => tr("Text speed"),
            Row::BattleSpeed => tr("Battle speed"),
            Row::Effects => tr("Effects"),
            Row::Away => tr("World while away"),
            Row::Language => tr("Language"),
            Row::Ai => tr("AI"),
            Row::Export => tr("Export saves"),
            Row::Import => tr("Import saves"),
        }
    }
}

impl SettingsUi {
    pub fn new(full_screen: bool) -> SettingsUi {
        SettingsUi {
            cursor: 0,
            full_screen,
        }
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        let rows = settings_rows();
        let n = rows.len();
        match act {
            Some(Act::Cancel | Act::Menu) => return Flow::Close,
            Some(Act::Up) => self.cursor = (self.cursor + n - 1) % n,
            Some(Act::Down) => self.cursor = (self.cursor + 1) % n,
            Some(Act::Left | Act::Right | Act::Confirm) => {
                let d = if act == Some(Act::Left) { -1 } else { 1 };
                let mut s = app.ctx.settings.clone();
                match rows[self.cursor] {
                    Row::TextSpeed => {
                        s.text_speed = settings::cycle(&s.text_speed, &TEXT_SPEEDS, d)
                    }
                    Row::BattleSpeed => {
                        s.battle_speed = settings::cycle(&s.battle_speed, &BATTLE_SPEEDS, d)
                    }
                    Row::Effects => s.effects = !s.effects,
                    Row::Language => {
                        s.language = settings::cycle(&s.language, &settings::LANGUAGES, d)
                    }
                    Row::Away => {
                        let i = settings::DAYS_AWAY
                            .iter()
                            .position(|v| *v == s.days_away)
                            .unwrap_or(0) as i32;
                        let n = settings::DAYS_AWAY.len() as i32;
                        s.days_away = settings::DAYS_AWAY[(i + d).rem_euclid(n) as usize];
                    }
                    Row::Ai => {
                        app.queue
                            .push(Mode::AiSettings(super::aisettings::AiSettings::new(
                                self.full_screen,
                            )));
                        return Flow::Stay;
                    }
                    Row::Export => {
                        let any = app
                            .ctx
                            .store
                            .as_ref()
                            .and_then(|st| st.latest().ok().flatten())
                            .is_some();
                        if any {
                            app.page_ask = Some(super::PageAsk::Export);
                        } else {
                            app.toast(tr("No saves to export yet."));
                        }
                        return Flow::Stay;
                    }
                    Row::Import => {
                        app.page_ask = Some(super::PageAsk::Import);
                        return Flow::Stay;
                    }
                }
                app.set_settings(s);
            }
            _ => {}
        }
        Flow::Stay
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let s = &app.ctx.settings;
        if self.full_screen {
            buf.set_style(area, t.base());
        }
        let rect = ui::centered(area, 60, settings_rows().len() as u16 + 4);
        let inner = t.frame(buf, rect, tr("Settings"));
        let language = match Lang::parse(&s.language) {
            Some(l) => l.name().to_string(),
            None => trf(
                "Auto ({language})",
                &[("language", app.ctx.system_lang.name())],
            ),
        };
        let rows = settings_rows();
        let w = rows
            .iter()
            .map(|r| r.label().chars().count())
            .max()
            .unwrap_or(0)
            + 2;
        for (k, row) in rows.iter().enumerate() {
            let value = match row {
                Row::TextSpeed => speed_name(&s.text_speed).to_string(),
                Row::BattleSpeed => speed_name(&s.battle_speed).to_string(),
                Row::Effects => if s.effects { tr("on") } else { tr("off") }.to_string(),
                Row::Away => match s.days_away {
                    0 => tr("off").to_string(),
                    1 => tr("up to 1 day").to_string(),
                    n => trf("up to {n} days", &[("n", &n.to_string())]),
                },
                Row::Language => language.clone(),
                Row::Ai => app.ai.status(),
                Row::Export => tr("to a file").to_string(),
                Row::Import => tr("from a file").to_string(),
            };
            let label = row.label();
            let mut line = t.row(format!("{label:<w$}"), k == self.cursor, true);
            line.spans
                .push(Span::styled(format!("◂ {value} ▸"), t.accent()));
            buf.set_line(inner.x, inner.y + k as u16, &line, inner.width);
        }
        buf.set_stringn(
            inner.x,
            inner.y + rows.len() as u16 + 1,
            tr("Left/Right to change. Saved automatically."),
            inner.width as usize,
            t.dim(),
        );
    }
}
