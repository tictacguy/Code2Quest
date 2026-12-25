//! The pause menu and its pages, plus the settings screen. Every change goes through a
//! `GameState` method; the menu only chooses and shows the result.

use super::kit::{
    AMBER, CARD, CARD_HI, EDGE, LINE, SEA, bar, big_text, cap, hp_color, key_cap, on, portrait,
    style, wrap,
};
use super::settings::{self, BATTLE_SPEEDS, TEXT_SPEEDS};
use super::talk::Talk;
use super::town::{Prompt, PromptKind};
use super::{App, Flow, Mode, view};
use crate::content::script::QuestPhase;
use crate::content::{ItemKind, SkillKind, Slot, Target};
use crate::input::Act;
use crate::lang::{Lang, tr, trf};
use crate::render::png::{CH, CW};
use crate::render::{Canvas, Rgb};
use crate::ui::icons::{Icon, ink as icon_ink};
use crate::ui::{self, DIM, GOLD, GREEN, INK, LEMON, PANEL, RED, RUNE, SKY, TEXT, VIOLET};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear};
use ratatui::widgets::{Paragraph, Widget, Wrap};

/// A page of the menu. The list on the left shows them all in three groups; the page of the
/// entry chosen there shows on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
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
    Settings,
    Keys,
    Quit,
}

/// The pages in the order of the list, and where each group starts.
const PAGES: [Page; 15] = [
    Page::Items,
    Page::Equip,
    Page::Skills,
    Page::Status,
    Page::Formation,
    Page::Quests,
    Page::Codex,
    Page::Bestiary,
    Page::People,
    Page::World,
    Page::Map,
    Page::Save,
    Page::Settings,
    Page::Keys,
    Page::Quit,
];
const GROUP_STARTS: [usize; 3] = [0, 5, 11];

fn group_title(k: usize) -> &'static str {
    match k {
        0 => tr("Party"),
        1 => tr("Journal"),
        _ => tr("Game"),
    }
}

impl Page {
    fn label(self) -> &'static str {
        match self {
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
            Page::Settings => tr("Settings"),
            Page::Keys => tr("Keys"),
            Page::Quit => tr("Quit to title"),
        }
    }

    /// One line under the page's title: what the page is for.
    fn subtitle(self) -> &'static str {
        match self {
            Page::Items => tr("What the party carries. Choose one to use it, or to read about it."),
            Page::Equip => tr("What each companion wears and wields."),
            Page::Skills => {
                tr("What each companion has learned. Healing works outside battle too.")
            }
            Page::Status => tr("Who your companions are and how they have grown."),
            Page::Formation => tr("Who walks in front, and who waits in reserve."),
            Page::Quests => tr("What you have taken on, and how it ended."),
            Page::Codex => tr("What you have read and heard on your way."),
            Page::Bestiary => tr("The creatures you have met, and what fighting them taught you."),
            Page::People => tr("The people you have met, and how things stand with them."),
            Page::World => tr("The powers of the land, and where you stand with each."),
            Page::Map => tr("Where you are, and what lies around you."),
            Page::Save => tr("Choose a slot. Saving over a full slot asks first."),
            Page::Settings => {
                tr("Changes are saved at once, and they stay the same in every save.")
            }
            Page::Keys => tr("What each key does."),
            Page::Quit => tr("Back to the title screen."),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Items => Icon::Bag,
            Page::Equip => Icon::Sword,
            Page::Skills => Icon::Spark,
            Page::Status => Icon::Person,
            Page::Formation => Icon::Flag,
            Page::Quests => Icon::Scroll,
            Page::Codex => Icon::Book,
            Page::Bestiary => Icon::Paw,
            Page::People => Icon::People,
            Page::World => Icon::Globe,
            Page::Map => Icon::Map,
            Page::Save => Icon::Quill,
            Page::Settings => Icon::Gear,
            Page::Keys => Icon::Keycap,
            Page::Quit => Icon::Door,
        }
    }

    /// The key that opens the page straight from the map, if there is one.
    fn shortcut(self) -> Option<Act> {
        match self {
            Page::Items => Some(Act::Inventory),
            Page::Status => Some(Act::Character),
            Page::Formation => Some(Act::Party),
            Page::Quests => Some(Act::Journal),
            Page::Codex => Some(Act::Codex),
            Page::Bestiary => Some(Act::Bestiary),
            Page::Map => Some(Act::Map),
            Page::Save => Some(Act::Save),
            Page::Keys => Some(Act::Help),
            _ => None,
        }
    }

    /// Whether the page has something to choose, so Enter on the list moves into it.
    fn interactive(self) -> bool {
        !matches!(self, Page::Map | Page::Keys | Page::Quit)
    }
}

/// The tabs of the Items page: what each shows.
const ITEM_TABS: usize = 3;

fn item_tab(kind: ItemKind) -> usize {
    match kind {
        ItemKind::Consumable => 0,
        ItemKind::Weapon | ItemKind::Armor => 1,
        ItemKind::Key | ItemKind::Collectible => 2,
    }
}

fn item_tab_label(tab: usize) -> &'static str {
    match tab {
        0 => tr("Consumables"),
        1 => tr("Gear"),
        _ => tr("Key items"),
    }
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
    /// Whether the keys move along the list of pages rather than inside the page.
    nav: bool,
    cursor: usize,
    member: usize,
    /// The Items page's tab.
    tab: usize,
    sub: Sub,
    note: String,
    /// Opened with a shortcut: Esc closes instead of going back to the list.
    direct: bool,
    settings: SettingsUi,
}

impl Menu {
    /// The menu, its list in hand, on its first page.
    pub fn main(app: &App) -> Menu {
        let mut m = Menu::open(app, Page::Items);
        m.nav = true;
        m.direct = false;
        m
    }

    /// The menu open on `page`, from its shortcut: the keys work inside the page.
    pub fn open(_app: &App, page: Page) -> Menu {
        Menu {
            page,
            nav: !page.interactive(),
            cursor: 0,
            member: 0,
            tab: 0,
            sub: Sub::None,
            note: String::new(),
            direct: true,
            settings: SettingsUi::new(false),
        }
    }

    /// The page shown.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Whether the keys move along the list of pages, not inside the page.
    pub fn on_list(&self) -> bool {
        self.nav
    }

    fn back(&mut self) -> Flow {
        if self.sub != Sub::None {
            self.sub = Sub::None;
            return Flow::Stay;
        }
        if self.nav || self.direct {
            return Flow::Close;
        }
        self.nav = true;
        self.note.clear();
        Flow::Stay
    }

    /// Show `page`, its list at the top.
    fn show(&mut self, page: Page) {
        self.page = page;
        self.cursor = 0;
        self.tab = 0;
        self.note.clear();
        self.settings = SettingsUi::new(false);
    }

    fn nav_key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        let at = PAGES.iter().position(|p| *p == self.page).unwrap_or(0);
        let n = PAGES.len();
        match act {
            Some(Act::Cancel | Act::Menu) => return Flow::Close,
            Some(Act::Up) => self.show(PAGES[(at + n - 1) % n]),
            Some(Act::Down) => self.show(PAGES[(at + 1) % n]),
            Some(Act::Confirm | Act::Right) => match self.page {
                Page::Quit if act == Some(Act::Confirm) => {
                    app.queue.push(Mode::Prompt(Prompt::yes_no(
                        PromptKind::QuitTitle,
                        tr("Quit"),
                        vec![
                            tr("Return to the title screen?").into(),
                            tr("The game is saved to the autosave slot first.").into(),
                        ],
                        tr("Quit to title"),
                    )))
                }
                p if p.interactive() => self.nav = false,
                _ => {}
            },
            Some(a) => {
                // A page's own key jumps to it.
                if let Some(p) = PAGES.iter().find(|p| p.shortcut() == Some(a)) {
                    self.show(*p);
                    self.nav = !p.interactive();
                }
            }
            None => {}
        }
        Flow::Stay
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        if app.session.is_none() {
            return Flow::Close;
        }
        if self.nav {
            return self.nav_key(app, act);
        }
        if matches!(act, Some(Act::Cancel)) {
            return self.back();
        }
        if matches!(act, Some(Act::Menu)) && self.sub == Sub::None {
            return Flow::Close;
        }
        if self.page == Page::Settings {
            self.settings.key(app, act);
            return Flow::Stay;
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
            Page::Items if matches!(act, Some(Act::Left | Act::Right)) => {
                let d = if act == Some(Act::Left) {
                    ITEM_TABS - 1
                } else {
                    1
                };
                self.tab = (self.tab + d) % ITEM_TABS;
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
            Page::Items => tab_items(app, self.tab).len(),
            Page::Equip => Slot::ALL.len(),
            Page::Skills => skills(app, self.member).len(),
            Page::Formation => s.g.party.len(),
            Page::Quests => quests(app).len(),
            Page::Codex => codex(app).len(),
            Page::Bestiary => bestiary(app).len(),
            Page::People => people(app).len(),
            Page::World => listed_factions(&app.ctx.content).count(),
            Page::Save => 5,
            _ => 0,
        }
    }

    fn confirm(&mut self, app: &mut App) -> Flow {
        let content = &app.ctx.content;
        match self.page {
            Page::Items => {
                let list = tab_items(app, self.tab);
                let Some(id) = list.get(self.cursor) else {
                    return Flow::Stay;
                };
                let d = content.item(id);
                // Gear, most keys and keepsakes: what they are is on the card beside the list.
                if let Some(u) = d.bag_use() {
                    if let Some(scene) = &u.scene {
                        // Out of the menu and into the scene, the item still in the bag.
                        let scene = scene.clone();
                        let t = Talk::scene(app, &scene);
                        app.queue.push(Mode::Talk(Box::new(t)));
                        return Flow::Close;
                    } else if u.battle_only || u.damage > 0 || u.escape {
                        self.note = trf("{item} is for battle.", &[("item", &d.name)]);
                    } else if u.all || u.no_target() {
                        self.apply_use(app, &Use::Item(id.clone()), 0);
                    } else {
                        self.sub = Sub::Target {
                            what: Use::Item(id.clone()),
                            cursor: 0,
                        };
                    }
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
                            _ if first == pick => {
                                s.g.toggle_active(a, content).unwrap_or_else(|e| e)
                            }
                            (Some(x), Some(y)) => s.g.swap_active(x, y).unwrap_or_else(|e| e),
                            (Some(x), None) | (None, Some(x)) => {
                                let outside = if ia.is_some() { b } else { a };
                                s.g.replace_active(x, &outside.clone(), content)
                                    .unwrap_or_else(|e| e)
                            }
                            (None, None) => tr("Both are in reserve.").into(),
                        };
                    }
                    _ => self.sub = Sub::Picked(pick),
                }
            }
            Page::Quests => {
                let list = quests(app);
                let Some((id, phase)) = list.get(self.cursor) else {
                    return Flow::Stay;
                };
                if *phase == QuestPhase::Active {
                    app.session.as_mut().unwrap().g.toggle_follow(id);
                    self.note.clear();
                } else {
                    self.note = tr("Only a quest in progress can be followed.").into();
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
        let frame = ui::centered(area, area.width.min(FRAME_W), area.height.min(FRAME_H));
        window(app, buf, frame, Icon::Bag, tr("Menu"));
        let shape = Shape::of(frame);
        let foot = Rect::new(shape.page.x, shape.foot_y, shape.page.width, 1);
        // The line between the list and the page, and the one over the keys.
        for y in shape.page.y..shape.foot_y.saturating_sub(1) {
            buf.set_string(shape.divider, y, "│", style(EDGE));
        }
        let rule_y = shape.foot_y.saturating_sub(1);
        for x in shape.inner.x..shape.inner.right() {
            buf.set_string(x, rule_y, "─", style(EDGE));
        }
        self.draw_nav(app, buf, &shape);
        let body = self.draw_header(app, buf, &shape);
        match self.page {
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
            Page::Settings => self.settings.draw_page(app, buf, body, !self.nav),
            Page::Keys => draw_keys(app, buf, body),
            Page::Quit => {
                buf.set_stringn(
                    body.x,
                    body.y,
                    tr("The game is saved to the autosave slot first."),
                    usize::from(body.width),
                    t.text(),
                );
            }
        }
        if self.note.is_empty() {
            hints(app, buf, foot, &self.hints(app));
        } else {
            buf.set_stringn(
                foot.x,
                foot.y,
                &self.note,
                usize::from(foot.width),
                t.gold(),
            );
        }
        // On the Items page the party to choose from is on the item's card.
        if let Sub::Target { cursor, .. } = &self.sub
            && self.page != Page::Items
        {
            self.draw_target(app, buf, frame, *cursor);
        }
        if let Sub::Gear {
            options, cursor, ..
        } = &self.sub
        {
            self.draw_gear(app, buf, frame, options, *cursor);
        }
    }

    /// The keys that work now, for the bar along the bottom.
    fn hints(&self, app: &App) -> Vec<(Vec<String>, &'static str)> {
        let k = &app.ctx.keys;
        let enter = vec![cap(&k.label(Act::Confirm))];
        let esc = vec![cap(&k.label(Act::Cancel))];
        let sides = vec!["◂".to_string(), "▸".to_string()];
        if self.nav {
            let mut v = Vec::new();
            match self.page {
                Page::Quit => v.push((enter, tr("Quit to title"))),
                p if p.interactive() => v.push((enter, tr("Open"))),
                _ => {}
            }
            v.push((esc, tr("Close")));
            return v;
        }
        let back = (esc, tr("Back"));
        match self.page {
            Page::Items => vec![(enter, tr("Use")), (sides, tr("Tab")), back],
            Page::Equip => vec![(enter, tr("Change")), (sides, tr("Party member")), back],
            Page::Skills => vec![(enter, tr("Use")), (sides, tr("Party member")), back],
            Page::Status => vec![(sides, tr("Party member")), back],
            Page::Formation => vec![(enter, tr("Pick")), back],
            Page::Quests => match quests(app).get(self.cursor) {
                Some((id, QuestPhase::Active)) => {
                    let s = app.session.as_ref().unwrap();
                    let what = if s.g.follows(id) {
                        tr("Stop following")
                    } else {
                        tr("Follow")
                    };
                    vec![(enter, what), back]
                }
                _ => vec![back],
            },
            Page::Save => vec![(enter, tr("Save here")), back],
            Page::Settings => vec![(sides, tr("Change")), back],
            _ => vec![back],
        }
    }

    /// The list of pages in three groups, and the journey so far under it.
    fn draw_nav(&self, app: &App, buf: &mut Buffer, shape: &Shape) {
        let rail = shape.rail;
        let surface = &app.surface;
        // Where the whole list does not fit, the group titles go and the list scrolls to
        // keep the chosen page in view.
        let groups = GROUP_STARTS.len() as u16;
        let full = groups * (1 + shape.gap) + PAGES.len() as u16 * shape.step;
        let titled = full <= rail.height;
        let at = PAGES.iter().position(|p| *p == self.page).unwrap_or(0);
        let skip = if titled {
            0
        } else {
            ui::scroll(at, usize::from(rail.height))
        };
        let mut y = rail.y;
        for (g, &start) in GROUP_STARTS.iter().enumerate() {
            let end = GROUP_STARTS.get(g + 1).copied().unwrap_or(PAGES.len());
            if y >= rail.bottom() {
                break;
            }
            if titled {
                buf.set_string(rail.x, y, group_title(g), style(GOLD));
                y += 1;
            }
            for &p in PAGES.iter().take(end).skip(start.max(skip)) {
                if y >= rail.bottom() {
                    break;
                }
                let here = p == self.page;
                let bg = if here { CARD_HI } else { PANEL };
                let row = Rect::new(rail.x, y, rail.width, 1);
                buf.set_style(row, on(TEXT, bg));
                // The gold mark of the chosen entry, then its icon.
                let mut c = Canvas::new(3 * CW, CH, bg);
                if here {
                    c.fill_rect(0, 0, 2, CH as i32, if self.nav { GOLD } else { EDGE });
                }
                p.icon().draw(&mut c, 4, 0);
                surface.paint_fine(buf, Rect::new(rail.x, y, 3, 1), &c);
                let label_w = rail.width.saturating_sub(5);
                buf.set_stringn(
                    rail.x + 4,
                    y,
                    p.label(),
                    usize::from(label_w),
                    style(if here { LEMON } else { TEXT }),
                );
                if shape.caps
                    && let Some(a) = p.shortcut()
                {
                    let key = cap(&app.ctx.keys.label(a));
                    let w = key.chars().count() as u16 + 1;
                    if w <= 5 {
                        let x = rail.right() - 1 - w;
                        surface.paint_fine(buf, Rect::new(x, y, w, 1), &key_cap(&key, bg));
                    }
                }
                y += if titled { shape.step } else { 1 };
            }
            if titled {
                y += shape.gap;
            }
        }
        if shape.journey {
            self.draw_journey(
                app,
                buf,
                Rect::new(rail.x, rail.bottom() - 9, rail.width, 9),
            );
        }
    }

    /// Gold, time played, runes found and pages gathered, on a card.
    fn draw_journey(&self, app: &App, buf: &mut Buffer, r: Rect) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let g = &s.g;
        buf.set_string(r.x, r.y, tr("Journey"), style(GOLD));
        let card = Rect::new(r.x, r.y + 1, r.width, r.height - 1);
        buf.set_style(card, on(TEXT, CARD));
        let pages: u32 = content
            .items
            .values()
            .filter(|i| i.id.starts_with("tidewright_page_"))
            .map(|i| g.count(&i.id))
            .sum();
        let facts = [
            (Icon::Coin, tr("Gold"), g.gold.to_string(), LEMON),
            (Icon::Clock, tr("Played"), play_time(g.play_seconds), TEXT),
            (
                Icon::Rune,
                tr("Runes"),
                format!("{} / {}", g.runes.len(), content.runes.len()),
                RUNE,
            ),
            (
                Icon::Page,
                tr("Tidewright's Pages"),
                pages.to_string(),
                TEXT,
            ),
        ];
        for (k, (icon, label, value, col)) in facts.into_iter().enumerate() {
            let y = card.y + 2 * k as u16;
            app.surface
                .paint_fine(buf, Rect::new(card.x + 1, y, 2, 1), &icon.canvas(CARD));
            let vw = value.chars().count() as u16;
            let room = card.width.saturating_sub(vw + 6);
            buf.set_stringn(card.x + 4, y, label, usize::from(room), on(DIM, CARD));
            buf.set_string(card.right() - 1 - vw, y, &value, on(col, CARD));
        }
    }

    /// The page's icon and title, large when there is room, the line saying what the page
    /// is for and a rule under them. Returns the rest of the page.
    fn draw_header(&self, app: &App, buf: &mut Buffer, shape: &Shape) -> Rect {
        let page = (self.page.icon(), self.page.label(), self.page.subtitle());
        page_header(app, buf, shape.page, shape.big_header, page)
    }

    fn split(area: Rect, left: u16) -> (Rect, Rect) {
        let left = left.min(area.width / 2);
        (
            Rect::new(area.x, area.y, left, area.height),
            Rect::new(
                area.x + left + 2,
                area.y,
                area.width.saturating_sub(left + 2),
                area.height,
            ),
        )
    }

    /// A page's list, a row every other line when there is room, the chosen one as a band.
    fn list(
        &self,
        app: &App,
        buf: &mut Buffer,
        area: Rect,
        rows: &[(String, String, bool)],
        cursor: usize,
    ) {
        self.list_icons(app, buf, area, rows, &[], cursor);
    }

    /// A list with an icon before each row: `icons[k]` for row `k`, none past its end.
    fn list_icons(
        &self,
        app: &App,
        buf: &mut Buffer,
        area: Rect,
        rows: &[(String, String, bool)],
        icons: &[Icon],
        cursor: usize,
    ) {
        let step = if area.height >= 16 { 2 } else { 1 };
        let n = usize::from(area.height.div_ceil(step));
        let start = ui::scroll(cursor, n);
        for (k, (label, right, ok)) in rows.iter().enumerate().skip(start).take(n) {
            let width = area.width as usize;
            let room = width.saturating_sub(right.chars().count() + 6);
            // A label too long for its room ends in "…" and keeps a space before the right
            // column, so the two never run together.
            let gap = usize::from(!right.is_empty());
            let shown: String = if label.chars().count() + gap <= room {
                label.clone()
            } else {
                let keep = room.saturating_sub(gap + 1);
                label.chars().take(keep).chain(['…']).collect()
            };
            let y = area.y + (k - start) as u16 * step;
            let here = k == cursor && !self.nav;
            let bg = if here { CARD_HI } else { PANEL };
            self.list_row(
                app,
                buf,
                Rect::new(area.x, y, area.width, 1),
                here,
                icons.get(k).map(|i| i.canvas(bg)),
                &shown,
                right,
                if *ok { TEXT } else { DIM },
            );
        }
    }

    fn draw_items(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let all = items(app);
        // The tabs, each with how many kinds of thing it holds.
        let mut x = area.x;
        for tab in 0..ITEM_TABS {
            let label = item_tab_label(tab);
            let n = all
                .iter()
                .filter(|i| item_tab(content.item(i).kind) == tab)
                .count()
                .to_string();
            let w = (label.chars().count() + n.len() + 3) as u16;
            if x + w > area.right() {
                break;
            }
            let here = tab == self.tab;
            let bg = if here { CARD_HI } else { PANEL };
            buf.set_style(Rect::new(x, area.y, w, 1), on(TEXT, bg));
            buf.set_string(x + 1, area.y, label, on(if here { LEMON } else { DIM }, bg));
            buf.set_string(
                x + 2 + label.chars().count() as u16,
                area.y,
                &n,
                on(if here { TEXT } else { DIM }, bg),
            );
            if here {
                // A gold line under the chosen tab.
                let mut line = Canvas::new(usize::from(w) * CW, CH, PANEL);
                line.fill_rect(0, 0, i32::from(w) * CW as i32, 2, GOLD);
                app.surface
                    .paint_fine(buf, Rect::new(x, area.y + 1, w, 1), &line);
            }
            x += w + 1;
        }
        let list = tab_items(app, self.tab);
        let list_w = (area.width * 9 / 20).clamp(30, 58).min(area.width);
        let rows = Rect::new(area.x, area.y + 3, list_w, area.height.saturating_sub(3));
        if list.is_empty() {
            buf.set_string(rows.x + 1, rows.y, tr("Nothing here yet."), style(DIM));
        }
        let step = item_step(list.len(), rows.height);
        let shown = usize::from(rows.height / step);
        let start = ui::scroll(self.cursor, shown.max(1));
        for (k, id) in list.iter().enumerate().skip(start).take(shown) {
            let y = rows.y + (k - start) as u16 * step;
            let here = k == self.cursor && !self.nav;
            let band = Rect::new(rows.x, y, rows.width, 2);
            let bg = item_band(app, buf, band, here, &item_icon(app, id, CARD_HI));
            let d = content.item(id);
            let q = format!("x{}", s.g.count(id));
            let room = usize::from(rows.width.saturating_sub(q.len() as u16 + 6));
            buf.set_string(
                rows.x + 4,
                y,
                row_text(&d.name, room, here, app.frame),
                on(if here { LEMON } else { TEXT }, bg),
            );
            let kind = row_text(&item_kind_line(d), room, here, app.frame);
            buf.set_string(rows.x + 4, y + 1, kind, on(DIM, bg));
            buf.set_string(
                rows.right() - 1 - q.len() as u16,
                y,
                &q,
                on(if here { TEXT } else { DIM }, bg),
            );
        }
        // The chosen item on a card.
        let card_x = rows.right() + 3;
        if card_x + 20 > area.right() {
            return;
        }
        // Below the tabs where they run past the list.
        let top = if x > card_x { rows.y } else { area.y };
        let card = Rect::new(card_x, top, area.right() - card_x, area.bottom() - top);
        if let Some(id) = list.get(self.cursor) {
            self.item_card(app, buf, card, id);
        }
    }

    /// The item's picture, name, what it is and does, and for something to use on a member
    /// the party with what it would do for each.
    fn item_card(&self, app: &App, buf: &mut Buffer, card: Rect, id: &str) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let d = content.item(id);
        let worth = (d.price > 0).then(|| {
            let n = crate::world::Prices::list(content).sell_price(d.price);
            trf("Worth {n} gold", &[("n", &n.to_string())])
        });
        item_head(app, buf, card, id, worth.as_deref());
        let width = usize::from(card.width.saturating_sub(4));
        let mut y = card.y + 5;
        let words = s.g.text_now(&d.description, &d.description_when, content);
        for l in wrap(words, width) {
            if y >= card.bottom() {
                return;
            }
            buf.set_string(card.x + 2, y, &l, on(TEXT, CARD));
            y += 1;
        }
        y += 1;
        let Some(u) = d.bag_use() else {
            // Gear: what it adds.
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
            if !stats.is_empty() && y < card.bottom() {
                buf.set_stringn(card.x + 2, y, stats.join("  "), width, on(RUNE, CARD));
                y += 1;
            }
            if !d.resist.is_empty() && y < card.bottom() {
                let r: Vec<&str> = d.resist.iter().map(|e| e.label()).collect();
                let text = trf("Resists {elements}", &[("elements", &r.join(", "))]);
                buf.set_stringn(card.x + 2, y, text, width, on(SEA, CARD));
            }
            return;
        };
        let when = if u.battle_only || u.damage > 0 || u.escape {
            tr("Only in battle.")
        } else if u.only_exploring() {
            tr("Only while exploring.")
        } else {
            tr("Works in battle and while exploring.")
        };
        if y >= card.bottom() {
            return;
        }
        buf.set_stringn(card.x + 2, y, when, width, on(RUNE, CARD));
        y += 1;
        if u.repel() > 0 && y < card.bottom() {
            let steps = trf(
                "No battles for {steps} steps.",
                &[("steps", &u.repel().to_string())],
            );
            buf.set_stringn(card.x + 2, y, steps, width, on(RUNE, CARD));
            y += 1;
        }
        let on_members = !(u.battle_only || u.damage > 0 || u.escape || u.no_target());
        if !on_members || y + 1 >= card.bottom() {
            return;
        }
        buf.set_string(card.x + 2, y, tr("Use on"), on(GOLD, CARD));
        y += 2;
        let picking = match &self.sub {
            Sub::Target { cursor, .. } => Some(*cursor),
            _ => None,
        };
        for (k, c) in s.g.active_members().iter().enumerate() {
            if y + 2 > card.bottom() {
                break;
            }
            let here = picking == Some(k) || (u.all && picking.is_some());
            let bg = if here { CARD_HI } else { CARD };
            let band = Rect::new(card.x + 1, y, card.width.saturating_sub(2), 2);
            buf.set_style(band, on(TEXT, bg));
            let mut face = Canvas::new(4 * CW, 2 * CH, bg);
            if here {
                face.fill_rect(0, 0, 2, 2 * CH as i32, GOLD);
            }
            face.blit(&portrait(&app.ctx.art, &c.sprite, &c.recolor, bg), 2, 0);
            app.surface
                .paint_fine(buf, Rect::new(band.x, y, 4, 2), &face);
            let dd = c.derive(content);
            let gain = if c.hp > 0 || u.revive > 0.0 {
                (u.heal_hp.max(if c.hp == 0 {
                    (f64::from(dd.max_hp) * u.revive) as i32
                } else {
                    0
                }))
                .min(dd.max_hp - c.hp)
                .max(0)
            } else {
                0
            };
            buf.set_string(
                band.x + 5,
                y,
                &c.name,
                on(if here { LEMON } else { TEXT }, bg),
            );
            if here && gain > 0 {
                let g = format!("+{gain}");
                buf.set_string(band.right() - 1 - g.len() as u16, y, &g, on(GREEN, bg));
            }
            app.surface.paint_fine(
                buf,
                Rect::new(band.x + 5, y + 1, 2, 1),
                &Icon::Heart.canvas(bg),
            );
            let v = format!("{}/{}", c.hp, dd.max_hp);
            let bar_cols = band.width.saturating_sub(10 + v.len() as u16 + 2);
            let hp = if here { c.hp + gain } else { c.hp };
            app.surface.paint_fine(
                buf,
                Rect::new(band.x + 8, y + 1, bar_cols, 1),
                &bar(bar_cols, hp, dd.max_hp, hp_color(hp, dd.max_hp), bg),
            );
            buf.set_string(band.right() - 1 - v.len() as u16, y + 1, &v, on(TEXT, bg));
            y += 3;
        }
    }

    /// The party as tabs along the top of the page, a portrait and the name and class on
    /// each, the shown member lit. Returns the page under them.
    fn party_tabs(&self, app: &App, buf: &mut Buffer, area: Rect) -> Rect {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let mut x = area.x;
        for (k, c) in s.g.party.iter().enumerate() {
            let class = &c.class_def(content).name;
            let w = 5 + c.name.chars().count().max(class.chars().count()) as u16 + 2;
            if x + w > area.right() || area.height < 3 {
                break;
            }
            let here = k == self.member;
            let bg = if here { CARD_HI } else { CARD };
            buf.set_style(Rect::new(x, area.y, w, 2), on(TEXT, bg));
            app.surface
                .paint_fine(buf, Rect::new(x + 1, area.y, 4, 2), &face_tile(app, c, bg));
            buf.set_string(
                x + 5,
                area.y,
                &c.name,
                on(if here { LEMON } else { TEXT }, bg),
            );
            buf.set_string(x + 5, area.y + 1, class, on(DIM, bg));
            if here {
                let mut line = Canvas::new(usize::from(w) * CW, CH, PANEL);
                line.fill_rect(0, 0, i32::from(w) * CW as i32, 2, GOLD);
                app.surface
                    .paint_fine(buf, Rect::new(x, area.y + 2, w, 1), &line);
            }
            x += w + 1;
        }
        let top = 4.min(area.height);
        Rect::new(area.x, area.y + top, area.width, area.height - top)
    }

    /// A row of a list in the page: a band when chosen, with the gold mark, `pic` (two or
    /// three cells) and the label, and `right` at the end.
    #[allow(clippy::too_many_arguments)]
    fn list_row(
        &self,
        app: &App,
        buf: &mut Buffer,
        r: Rect,
        here: bool,
        pic: Option<Canvas>,
        label: &str,
        right: &str,
        fg: Rgb,
    ) {
        let bg = if here { CARD_HI } else { PANEL };
        buf.set_style(r, on(TEXT, bg));
        let mut c = Canvas::new(3 * CW, CH, bg);
        if here {
            c.fill_rect(0, 0, 2, CH as i32, GOLD);
        }
        if let Some(p) = &pic {
            c.blit(p, 2, 0);
        }
        app.surface.paint_fine(buf, Rect::new(r.x, r.y, 3, 1), &c);
        let rw = right.chars().count() as u16;
        let room = usize::from(r.width.saturating_sub(rw + 5));
        buf.set_stringn(
            r.x + 4,
            r.y,
            label,
            room,
            on(if here { LEMON } else { fg }, bg),
        );
        buf.set_string(
            r.right().saturating_sub(1 + rw),
            r.y,
            right,
            on(if here { TEXT } else { DIM }, bg),
        );
    }

    fn draw_equip(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let rest = self.party_tabs(app, buf, area);
        let c = &s.g.party[self.member];
        let list_w = (rest.width * 9 / 20).clamp(30, 58).min(rest.width);
        let step = item_step(Slot::ALL.len(), rest.height);
        let shown = usize::from(rest.height / step).max(1);
        let start = ui::scroll(self.cursor, shown);
        for (k, slot) in Slot::ALL.iter().enumerate().skip(start).take(shown) {
            let y = rest.y + step * (k - start) as u16;
            let here = k == self.cursor && !self.nav;
            let item = c.equipment.get(*slot);
            let pic = match item {
                Some(i) => item_icon(app, i, CARD_HI),
                None => {
                    let mut p = Canvas::new(16, 16, CARD_HI);
                    slot_icon(*slot).draw(&mut p, 2, 2);
                    p
                }
            };
            let bg = item_band(app, buf, Rect::new(rest.x, y, list_w, 2), here, &pic);
            let name = item
                .map(|i| content.item(i).name.clone())
                .unwrap_or_else(|| tr("(nothing)").into());
            let room = usize::from(list_w.saturating_sub(5));
            let fg = match (here, item.is_some()) {
                (true, _) => LEMON,
                (false, true) => TEXT,
                (false, false) => DIM,
            };
            buf.set_string(
                rest.x + 4,
                y,
                row_text(&name, room, here, app.frame),
                on(fg, bg),
            );
            let label = row_text(slot.label(), room, here, app.frame);
            buf.set_string(rest.x + 4, y + 1, label, on(DIM, bg));
        }
        let card_x = rest.x + list_w + 3;
        if card_x + 20 <= rest.right()
            && let Some(i) = c.equipment.get(Slot::ALL[self.cursor])
        {
            self.item_card(
                app,
                buf,
                Rect::new(card_x, rest.y, rest.right() - card_x, rest.height),
                i,
            );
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
        let content = &app.ctx.content;
        let rest = self.party_tabs(app, buf, area);
        let list = skills(app, self.member);
        let list_w = (rest.width * 9 / 20).clamp(30, 58).min(rest.width);
        if list.is_empty() {
            buf.set_string(rest.x + 4, rest.y, tr("No skills yet."), on(DIM, PANEL));
        }
        let top = self
            .cursor
            .saturating_sub(usize::from(rest.height / 2).saturating_sub(1));
        for (k, id) in list.iter().enumerate().skip(top) {
            let y = rest.y + 2 * (k - top) as u16;
            if y >= rest.bottom() {
                break;
            }
            let sk = content.skill(id);
            let here = k == self.cursor && !self.nav;
            let bg = if here { CARD_HI } else { PANEL };
            let mp = if sk.mp > 0 {
                format!("{} {}", sk.mp, tr("MP"))
            } else {
                String::new()
            };
            self.list_row(
                app,
                buf,
                Rect::new(rest.x, y, list_w, 1),
                here,
                Some(Icon::Spark.canvas(bg)),
                &sk.name,
                &mp,
                TEXT,
            );
        }
        let card_x = rest.x + list_w + 3;
        let Some(id) = list.get(self.cursor) else {
            return;
        };
        if card_x + 20 > rest.right() {
            return;
        }
        let card = Rect::new(card_x, rest.y, rest.right() - card_x, rest.height);
        let sk = content.skill(id);
        buf.set_style(card, on(TEXT, CARD));
        let width = usize::from(card.width.saturating_sub(4));
        buf.set_stringn(card.x + 2, card.y + 1, &sk.name, width, on(LEMON, CARD));
        let field = matches!(
            sk.kind,
            SkillKind::Heal | SkillKind::Revive | SkillKind::Cure
        );
        let kind = if field {
            tr("Works in battle and while exploring.")
        } else {
            tr("Only in battle.")
        };
        buf.set_stringn(card.x + 2, card.y + 2, kind, width, on(DIM, CARD));
        let mut y = card.y + 4;
        let mut lines: Vec<(String, Rgb)> = wrap(&sk.description, width)
            .into_iter()
            .map(|l| (l, TEXT))
            .collect();
        lines.push((String::new(), TEXT));
        if sk.mp > 0 {
            lines.push((trf("Costs {n} MP", &[("n", &sk.mp.to_string())]), SEA));
        }
        if !sk.runes.is_empty() {
            let names: Vec<String> = sk
                .runes
                .iter()
                .filter_map(|r| content.rune(r))
                .map(|r| r.name.clone())
                .collect();
            lines.push((
                trf("Runes: {runes}", &[("runes", &names.join(" + "))]),
                RUNE,
            ));
        }
        if let Some(e) = sk.element
            && e != crate::content::Element::None
        {
            lines.push((trf("Element: {element}", &[("element", e.label())]), AMBER));
        }
        for (l, fg) in lines {
            if y >= card.bottom() {
                break;
            }
            buf.set_stringn(card.x + 2, y, l, width, on(fg, CARD));
            y += 1;
        }
    }

    fn draw_status(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let art = &app.ctx.art;
        let s = app.session.as_ref().unwrap();
        let put = |buf: &mut Buffer, x: u16, y: u16, text: &str, st| {
            if y < area.bottom() && x < area.right() {
                buf.set_stringn(x, y, text, usize::from(area.right() - x), st);
            }
        };
        // The party as tabs, a portrait and the name and class on each.
        let mut x = area.x;
        for (k, c) in s.g.party.iter().enumerate() {
            let class = &c.class_def(content).name;
            let w = 5 + c.name.chars().count().max(class.chars().count()) as u16 + 2;
            if x + w > area.right() {
                break;
            }
            let here = k == self.member;
            let bg = if here { CARD_HI } else { CARD };
            buf.set_style(Rect::new(x, area.y, w, 2), on(TEXT, bg));
            app.surface
                .paint_fine(buf, Rect::new(x + 1, area.y, 4, 2), &face_tile(app, c, bg));
            put(
                buf,
                x + 5,
                area.y,
                &c.name,
                on(if here { LEMON } else { TEXT }, bg),
            );
            put(buf, x + 5, area.y + 1, class, on(DIM, bg));
            if here {
                let mut line = Canvas::new(usize::from(w) * CW, CH, PANEL);
                line.fill_rect(0, 0, i32::from(w) * CW as i32, 2, GOLD);
                app.surface
                    .paint_fine(buf, Rect::new(x, area.y + 2, w, 1), &line);
            }
            x += w + 1;
        }
        let c = &s.g.party[self.member];
        let d = c.derive(content);
        let class = c.class_def(content);
        let top = area.y + 4;
        let left_w = (area.width * 2 / 5).clamp(36, 50).min(area.width);
        let left = Rect::new(area.x, top, left_w, area.bottom().saturating_sub(top));
        buf.set_style(left, on(TEXT, CARD));
        // The figure, three times its size.
        let mut fig = Canvas::new(11 * CW, 6 * CH, CARD);
        fig.fill_rect(0, 0, 64, 72, LINE);
        fig.fill_rect(1, 1, 62, 70, SEA);
        if let Some(sp) = art.sprite(&c.sprite) {
            let map = super::view::recolor_map(art, &c.recolor);
            let mut small = Canvas::new(sp.width, sp.height, SEA);
            small.draw(
                &art.palette,
                sp,
                "down_0",
                0,
                0,
                crate::render::DrawOpts {
                    recolor: Some(&map),
                    ..Default::default()
                },
            );
            let ox = (62 - 3 * sp.width as i32) / 2 + 1;
            let oy = (70 - 3 * sp.height as i32) / 2 + 1;
            for y in 0..small.height {
                for x in 0..small.width {
                    fig.fill_rect(ox + 3 * x as i32, oy + 3 * y as i32, 3, 3, small.get(x, y));
                }
            }
        }
        app.surface
            .paint_fine(buf, Rect::new(left.x + 2, top + 1, 11, 6), &fig);
        let tx = left.x + 14;
        put(buf, tx, top + 1, &c.name, on(LEMON, CARD));
        let place = if s.g.active.contains(&c.id) {
            tr("In the line-up")
        } else {
            tr("In reserve")
        };
        put(
            buf,
            tx,
            top + 2,
            &format!("{} · {place}", class.name),
            on(DIM, CARD),
        );
        put(
            buf,
            tx,
            top + 4,
            &trf("Level {n}", &[("n", &c.level.to_string())]),
            on(TEXT, CARD),
        );
        // HP, MP and experience as bars.
        let f = &content.formulas;
        let (from, to) = (f.xp_for_level(c.level), f.xp_for_level(c.level + 1));
        let xp_in = c.xp.saturating_sub(from) as i32;
        let xp_span = to.saturating_sub(from).max(1) as i32;
        let bars = [
            (
                Icon::Heart,
                tr("HP"),
                c.hp,
                d.max_hp,
                hp_color(c.hp, d.max_hp),
                format!("{}/{}", c.hp, d.max_hp),
            ),
            (
                Icon::Drop,
                tr("MP"),
                c.mp,
                d.max_mp,
                SKY,
                format!("{}/{}", c.mp, d.max_mp),
            ),
            (
                Icon::Star,
                tr("XP"),
                xp_in,
                xp_span,
                VIOLET,
                c.xp.to_string(),
            ),
        ];
        let mut y = top + 8;
        for (icon, label, cur, max, col, value) in bars {
            if y >= left.bottom() || max <= 0 {
                y += 2;
                continue;
            }
            app.surface
                .paint_fine(buf, Rect::new(left.x + 2, y, 2, 1), &icon.canvas(CARD));
            put(buf, left.x + 5, y, label, on(DIM, CARD));
            let vw = value.chars().count() as u16;
            let cols = left.width.saturating_sub(12 + vw + 2);
            app.surface.paint_fine(
                buf,
                Rect::new(left.x + 9, y, cols, 1),
                &bar(cols, cur, max, col, CARD),
            );
            put(
                buf,
                left.right() - 2 - vw,
                y,
                &value,
                on(if icon == Icon::Heart { TEXT } else { col }, CARD),
            );
            y += 2;
        }
        let next = c
            .xp_to_next(content)
            .map(|n| trf("Next level in {n}", &[("n", &n.to_string())]))
            .unwrap_or_else(|| tr("The highest level.").to_string());
        put(buf, left.x + 9, y - 1, &next, on(DIM, CARD));
        y += 2;
        let width = usize::from(left.width.saturating_sub(4));
        let section = |buf: &mut Buffer, y: &mut u16, title: &str, text: &str, st| {
            put(buf, left.x + 2, *y, title, on(GOLD, CARD));
            *y += 1;
            for l in wrap(text, width) {
                put(buf, left.x + 2, *y, &l, st);
                *y += 1;
            }
            *y += 1;
        };
        section(
            buf,
            &mut y,
            tr("The class"),
            &class.description,
            on(TEXT, CARD),
        );
        if let Some(comp) = content.companions.get(&c.id) {
            let bio = s.g.text_now(&comp.bio, &comp.description_when, content);
            section(buf, &mut y, tr("Their story"), bio, on(TEXT, CARD));
        }
        let effects: Vec<&str> = c.statuses.iter().map(|s| s.label()).collect();
        if effects.is_empty() {
            section(
                buf,
                &mut y,
                tr("Status effects"),
                tr("None."),
                on(DIM, CARD),
            );
        } else {
            section(
                buf,
                &mut y,
                tr("Status effects"),
                &effects.join(", "),
                on(RED, CARD),
            );
        }

        // Right: attributes, the numbers of battle, and the gear.
        let gx = left.right() + 2;
        if gx + 30 > area.right() {
            return;
        }
        let right = Rect::new(gx, top, area.right() - gx, left.height);
        put(buf, gx, top, tr("Attributes"), style(GOLD));
        buf.set_style(
            Rect::new(gx, top + 1, right.width, 7).intersection(area),
            on(TEXT, CARD),
        );
        let half = right.width / 2;
        for (k, a) in crate::content::Attr::ALL.iter().enumerate() {
            let cx = gx + 1 + (k as u16 / 3) * half;
            let ry = top + 2 + (k as u16 % 3) * 2;
            let v = d.stats.get(*a);
            put(buf, cx, ry, a.long(), on(TEXT, CARD));
            put(buf, cx + 15, ry, &format!("{v:>2}"), on(LEMON, CARD));
            let cols = half.saturating_sub(21);
            if ry < area.bottom() && cols > 2 {
                app.surface.paint_fine(
                    buf,
                    Rect::new(cx + 18, ry, cols, 1),
                    &bar(cols, v, 25, GOLD, CARD),
                );
            }
        }
        let fy = top + 9;
        put(buf, gx, fy, tr("In battle"), style(GOLD));
        let fight = [
            (tr("Attack"), d.attack.to_string()),
            (tr("Defence"), d.defense.to_string()),
            (tr("Magic"), d.magic.to_string()),
            (tr("Spirit"), d.spirit.to_string()),
            (tr("Speed"), d.speed.to_string()),
            (tr("Critical hit"), format!("{:.0}%", d.crit * 100.0)),
        ];
        let third = right.width / 3;
        for (k, (label, value)) in fight.iter().enumerate() {
            let cx = gx + (k as u16 % 3) * third;
            let ry = fy + 1 + (k as u16 / 3) * 3;
            if ry + 1 < area.bottom() {
                buf.set_style(
                    Rect::new(cx, ry, third.saturating_sub(1), 2),
                    on(TEXT, CARD),
                );
            }
            put(buf, cx + 1, ry, label, on(DIM, CARD));
            put(buf, cx + 1, ry + 1, value, on(TEXT, CARD));
        }
        let ey = fy + 8;
        put(buf, gx, ey, tr("Equipment"), style(GOLD));
        for (k, slot) in Slot::ALL.iter().enumerate() {
            let ry = ey + 1 + k as u16 * 2;
            if ry >= area.bottom() {
                break;
            }
            buf.set_style(Rect::new(gx, ry, right.width, 1), on(TEXT, CARD));
            let item = c.equipment.get(*slot);
            let pic = match item {
                Some(i) => {
                    let mut p = Canvas::new(3 * CW, CH, CARD);
                    p.blit(&item_icon(app, i, CARD), 1, -2);
                    p
                }
                None => slot_icon(*slot).canvas(CARD),
            };
            let pw = if item.is_some() { 3 } else { 2 };
            app.surface
                .paint_fine(buf, Rect::new(gx + 1, ry, pw, 1), &pic);
            put(buf, gx + 5, ry, slot.label(), on(DIM, CARD));
            match item {
                Some(i) => {
                    let def = content.item(i);
                    put(buf, gx + 16, ry, &def.name, on(TEXT, CARD));
                    let plus = def.attack + def.defense + def.magic;
                    if plus != 0 {
                        let v = format!("{plus:+}");
                        put(
                            buf,
                            right.right() - 1 - v.len() as u16,
                            ry,
                            &v,
                            on(GREEN, CARD),
                        );
                    }
                }
                None => put(buf, gx + 16, ry, tr("none"), on(DIM, CARD)),
            }
        }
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
        let r = card(buf, r);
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
        let r = card(buf, r);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|(id, phase)| {
                (
                    content.quests[id].title.clone(),
                    match phase {
                        QuestPhase::Active if s.g.follows(id) => tr("followed"),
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
            empty_note(buf, l, tr("No quests yet."), t.dim());
        }
        let icons: Vec<Icon> = list
            .iter()
            .map(|(id, _)| view::quest_icon(content.quests[id].is_main()))
            .collect();
        self.list_icons(app, buf, l, &rows, &icons, self.cursor);
        if let Some((id, _)) = list.get(self.cursor) {
            let q = &content.quests[id];
            let giver = content
                .npcs
                .get(&q.giver)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| q.giver.clone());
            let kind = if q.is_main() {
                Line::styled(tr("Main quest"), t.gold())
            } else {
                Line::styled(tr("Side quest"), t.dim())
            };
            let mut lines = vec![
                Line::styled(q.title.clone(), t.title()),
                kind,
                Line::styled(trf("From {giver}", &[("giver", &giver)]), t.dim()),
                Line::styled(q.description.clone(), t.text()),
                Line::from(""),
            ];
            for o in &q.objectives {
                let done = s.g.objective_done(id, &o.id, content);
                let have = s.g.objective_progress(id, &o.id, content);
                let mark = if done { "✓" } else { "·" };
                let count = if o.count > 1 {
                    format!(" ({have}/{})", o.count)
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
        let r = card(buf, r);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|(title, section, _)| (title.clone(), section.clone(), true))
            .collect();
        if rows.is_empty() {
            empty_note(buf, l, tr("Nothing recorded yet."), t.dim());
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
        let r = card(buf, r);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|id| {
                let e = &s.g.bestiary[id];
                let def = content.enemy(id);
                (
                    if def.rare_of.is_some() {
                        format!("* {}", def.name)
                    } else {
                        def.name.clone()
                    },
                    format!("{}", e.defeated),
                    e.defeated > 0,
                )
            })
            .collect();
        if rows.is_empty() {
            empty_note(buf, l, tr("No creatures met yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        let Some(id) = list.get(self.cursor) else {
            return;
        };
        let def = content.enemy(id);
        let entry = &s.g.bestiary[id];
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
        ];
        if let Some(base) = def.rare_of.as_deref().and_then(|b| content.enemies.get(b)) {
            lines.push(Line::styled(
                trf("Rare form of {base}", &[("base", &base.name)]),
                t.good(),
            ));
        }
        let desc_at = lines.len();
        lines.push(Line::styled(def.description.clone(), t.text()));
        // A phase with neither new art nor a name is the same creature: no form to list.
        let forms = def.phases.iter().enumerate().take(entry.forms as usize);
        for (n, p) in forms.filter(|(_, p)| !p.sprite.is_empty() || p.name.is_some()) {
            let name = p.name.as_deref().unwrap_or(&def.name);
            lines.push(Line::styled(
                match n {
                    0 => trf("Second form: {name}", &[("name", name)]),
                    1 => trf("Third form: {name}", &[("name", name)]),
                    _ => trf(
                        "Form {n}: {name}",
                        &[("n", &(n + 2).to_string()), ("name", name)],
                    ),
                },
                t.dim(),
            ));
        }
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
        // The whole entry always shows, its last lines too. The picture above it is half size
        // when taller than half the card, and smaller still to leave the text the rows it
        // needs; when even a small picture leaves too few, there is none, and on a card too
        // short for the text alone the description is cut short.
        let mut text = Paragraph::new(lines.clone()).wrap(Wrap { trim: true });
        let needed = text_rows(&text, r.width);
        if needed > r.height {
            text = Paragraph::new(shorten(lines, desc_at, r)).wrap(Wrap { trim: true });
        }
        let room = r.height.saturating_sub(needed + 1);
        let mut text_area = r;
        let picture = view::sprite_canvas(app, &def.sprite, "idle_0", &def.recolor, CARD)
            .map(|c| {
                if c.height as u16 / 2 > r.height / 2 {
                    c.half()
                } else {
                    c
                }
            })
            .map(|c| {
                if (c.height as u16).div_ceil(2) > room {
                    c.shrink(usize::from(room) * 2)
                } else {
                    c
                }
            })
            .filter(|c| c.height >= 16);
        if let Some(c) = picture {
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
        text.render(text_area, buf);
    }

    /// Factions, how they fare and how they see the party, and what is going on.
    fn draw_world(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let w = &app.session.as_ref().unwrap().g.world;
        let (l, r) = Self::split(area, 30);
        let r = card(buf, r);
        let rows: Vec<(String, String, bool)> = listed_factions(content)
            .map(|f| {
                let cond = w.faction(&f.id).map_or("", |s| s.condition());
                (f.name.clone(), cond.to_string(), true)
            })
            .collect();
        self.list(app, buf, l, &rows, self.cursor);
        let mut lines = Vec::new();
        if let Some(f) = listed_factions(content).nth(self.cursor) {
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
        let r = card(buf, r);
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
            empty_note(buf, l, tr("You haven't met anyone yet."), t.dim());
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
            let bio = s.g.text_now(&c.bio, &c.description_when, content);
            lines.push(Line::styled(bio.to_string(), t.dim()));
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
        let colour = |x: i32, y: i32| f.tile(x, y).map(|i| scene.named(&content.tile(i).color));
        // The whole map, a pixel to a tile, at the largest whole zoom the page allows. A map
        // too large even at one device pixel a tile shrinks instead: each pixel stands for a
        // square of tiles and takes the colour most of them have.
        let (cw, ch) = app.surface.cell();
        let (aw, ah) = (
            (u32::from(area.width) * cw).max(1),
            (u32::from(area.height) * ch).max(1),
        );
        let (fw, fh) = (f.width.max(1) as u32, f.height.max(1) as u32);
        let n = fw.div_ceil(aw).max(fh.div_ceil(ah)).max(1);
        let (mw, mh) = (fw.div_ceil(n), fh.div_ceil(n));
        let zoom = (aw / mw).min(ah / mh).max(1);
        let (n, mw, mh) = (n as i32, mw as i32, mh as i32);
        // Rounded up, so the picture covers the page to its edges.
        let (pw, ph) = (aw.div_ceil(zoom) as i32, ah.div_ceil(zoom) as i32);
        let mut c = Canvas::new(pw as usize, ph as usize, INK);
        let (ox, oy) = ((pw - mw) / 2, (ph - mh) / 2);
        for my in 0..mh {
            for mx in 0..mw {
                let mut seen: Vec<(Rgb, u32)> = Vec::new();
                for y in my * n..(my * n + n).min(f.height) {
                    for x in mx * n..(mx * n + n).min(f.width) {
                        if let Some(col) = colour(x, y) {
                            match seen.iter_mut().find(|(c, _)| *c == col) {
                                Some((_, k)) => *k += 1,
                                None => seen.push((col, 1)),
                            }
                        }
                    }
                }
                if let Some((col, _)) = seen.iter().max_by_key(|(_, k)| *k) {
                    c.set(ox + mx, oy + my, *col);
                }
            }
        }
        // The party, blinking: a light square about a dozen device pixels across, ringed
        // dark when it covers more than one tile.
        if (app.frame / 10).is_multiple_of(2) {
            let m = (12 / zoom as i32).max(1) | 1;
            let (hx, hy) = (ox + s.g.x / n - m / 2, oy + s.g.y / n - m / 2);
            if m > 1 {
                c.fill_rect(hx - 1, hy - 1, m + 2, m + 2, INK);
            }
            c.fill_rect(hx, hy, m, m, Rgb(0xfb, 0xf6, 0xe9));
        }
        app.surface.paint_at(buf, area, zoom, &c);
    }

    fn draw_save(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let infos = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.list().ok())
            .unwrap_or_default();
        // Cards of five rows when there is room, else of three.
        let card_h: u16 = if area.height >= 40 { 5 } else { 3 };
        let mut y = area.y;
        buf.set_string(area.x, y, tr("Saved by the game"), style(GOLD));
        y += 1;
        let auto = infos.iter().find(|i| i.slot == 0);
        self.slot_card(
            app,
            buf,
            Rect::new(area.x, y, area.width, card_h),
            tr("Auto"),
            auto,
            false,
        );
        y += card_h + 1;
        buf.set_string(area.x, y, tr("Your slots"), style(GOLD));
        y += 1;
        for slot in 1..=5 {
            if y + card_h > area.bottom() {
                break;
            }
            let info = infos.iter().find(|i| i.slot == slot);
            let here = !self.nav && self.cursor + 1 == slot as usize;
            self.slot_card(
                app,
                buf,
                Rect::new(area.x, y, area.width, card_h),
                &slot.to_string(),
                info,
                here,
            );
            y += card_h + 1;
        }
        if cfg!(target_arch = "wasm32") && y < area.bottom() {
            let ny = area.bottom() - 1;
            app.surface
                .paint_fine(buf, Rect::new(area.x, ny, 2, 1), &Icon::Help.canvas(PANEL));
            buf.set_stringn(
                area.x + 3,
                ny,
                tr("In the browser your saves stay on this device. To keep a copy, export them from Settings."),
                usize::from(area.width.saturating_sub(3)),
                style(DIM),
            );
        }
    }

    /// One save on a card: its number, who and where, the chapter, the time played and when
    /// it was saved. An empty slot is an outline.
    #[allow(clippy::too_many_arguments)]
    fn slot_card(
        &self,
        app: &App,
        buf: &mut Buffer,
        r: Rect,
        name: &str,
        info: Option<&crate::persistence::SlotInfo>,
        here: bool,
    ) {
        let r = r.intersection(buf.area);
        if r.height == 0 {
            return;
        }
        let bg = if here { CARD_HI } else { CARD };
        match info {
            Some(_) => buf.set_style(r, on(TEXT, bg)),
            None => Block::default()
                .borders(Borders::ALL)
                .border_style(style(if here { GOLD } else { EDGE }))
                .style(on(TEXT, PANEL))
                .render(r, buf),
        }
        let bg = if info.is_some() { bg } else { PANEL };
        if here {
            let mut mark = Canvas::new(CW, usize::from(r.height) * CH, bg);
            mark.fill_rect(0, 0, 2, i32::from(r.height) * CH as i32, GOLD);
            app.surface
                .paint_fine(buf, Rect::new(r.x, r.y, 1, r.height), &mark);
        }
        // The number in a small box.
        let mid = r.y + r.height / 2;
        let bh = if r.height >= 5 { 3 } else { 1 };
        let boxr = Rect::new(r.x + 2, mid - bh / 2, 6, bh);
        buf.set_style(boxr, on(TEXT, LINE));
        let nw = name.chars().count() as u16;
        buf.set_string(
            boxr.x + (6u16.saturating_sub(nw)) / 2,
            mid,
            name,
            on(if info.is_some() { LEMON } else { DIM }, LINE),
        );
        let x = r.x + 10;
        let Some(i) = info else {
            buf.set_string(x, mid, tr("Empty"), on(DIM, bg));
            return;
        };
        let top = if r.height >= 5 { r.y + 1 } else { r.y };
        buf.set_string(
            x,
            top,
            format!("{}   {} {}", i.hero, tr("Lv"), i.level),
            on(if here { LEMON } else { TEXT }, bg),
        );
        app.surface
            .paint_fine(buf, Rect::new(x, top + 1, 2, 1), &Icon::Pin.canvas(bg));
        let right_w = 26;
        let room = usize::from(r.width.saturating_sub(10 + 3 + right_w + 2));
        buf.set_stringn(x + 3, top + 1, &i.location, room, on(TEXT, bg));
        let chapter = match app.ctx.content.chapter(i.chapter) {
            Some(c) if i.chapter > 0 => format!(
                "{} · {}",
                trf("Chapter {n}", &[("n", &i.chapter.to_string())]),
                c.name
            ),
            _ => tr("Prologue").to_string(),
        };
        buf.set_stringn(x, top + 2, &chapter, room + 3, on(DIM, bg));
        let rx = r.right().saturating_sub(right_w);
        app.surface
            .paint_fine(buf, Rect::new(rx, top, 2, 1), &Icon::Clock.canvas(bg));
        buf.set_string(
            rx + 3,
            top,
            trf("Played {time}", &[("time", &play_time(i.play_seconds))]),
            on(TEXT, bg),
        );
        buf.set_string(
            rx + 3,
            top + 1,
            saved_ago(crate::persistence::now().saturating_sub(i.saved_at)),
            on(DIM, bg),
        );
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

/// The menu at its fullest, in cells: what the approved layout was drawn for.
const FRAME_W: u16 = 166;
const FRAME_H: u16 = 56;
/// A chosen option among others.
pub(super) const PILL: Rgb = Rgb(0x45, 0x3a, 0x60);

/// Where the parts of the menu go inside its frame, and how much of the list fits.
struct Shape {
    inner: Rect,
    /// The list of pages, and the journey under it.
    rail: Rect,
    divider: u16,
    page: Rect,
    /// The row of keys along the bottom.
    foot_y: u16,
    /// Rows from one entry of the list to the next, and between groups.
    step: u16,
    gap: u16,
    /// Room for the keys beside the entries, the journey and the large title.
    caps: bool,
    journey: bool,
    big_header: bool,
}

impl Shape {
    fn of(frame: Rect) -> Shape {
        let inner = Rect::new(
            frame.x + 1,
            frame.y + 1,
            frame.width.saturating_sub(2),
            frame.height.saturating_sub(2),
        );
        let rail_w = if inner.width >= 140 {
            31
        } else if inner.width >= 100 {
            24
        } else {
            20
        };
        let foot_y = inner.bottom().saturating_sub(1);
        let top = inner.y + 1;
        let bottom = foot_y.saturating_sub(2).max(top);
        let rail = Rect::new(inner.x + 1, top, rail_w, bottom - top);
        let divider = rail.right() + 1;
        let page_x = divider + 2;
        let page = Rect::new(
            page_x,
            top,
            inner.right().saturating_sub(1).saturating_sub(page_x),
            bottom - top,
        );
        let groups = GROUP_STARTS.len() as u16;
        let entries = PAGES.len() as u16;
        let journey_rows = 10;
        let (step, gap, journey) = if rail.height >= groups + 2 * entries + 2 + journey_rows {
            (2, 1, true)
        } else if rail.height >= groups + entries + 2 + journey_rows {
            (1, 1, true)
        } else if rail.height >= groups + entries + 2 {
            (1, 1, false)
        } else {
            (1, 0, false)
        };
        Shape {
            inner,
            rail,
            divider,
            page,
            foot_y,
            step,
            gap,
            caps: rail_w >= 24,
            journey,
            big_header: page.height >= 30 && page.width >= 60,
        }
    }
}

/// Keys as key caps, each followed by what it does, along `r`.
pub(super) fn hints(app: &App, buf: &mut Buffer, r: Rect, items: &[(Vec<String>, &str)]) {
    let mut x = r.x;
    for (keys, label) in items {
        for k in keys {
            let w = k.chars().count() as u16 + 1;
            if x + w > r.right() {
                return;
            }
            app.surface
                .paint_fine(buf, Rect::new(x, r.y, w, 1), &key_cap(k, PANEL));
            x += w + 1;
        }
        let lw = label.chars().count() as u16;
        if x + lw > r.right() {
            return;
        }
        buf.set_string(x, r.y, *label, style(DIM));
        x += lw + 4;
    }
}

/// The keys and what they do, as the help card lists them.
fn draw_keys(app: &App, buf: &mut Buffer, area: Rect) {
    let card = super::explore::help_card(app);
    for (k, line) in card.lines.iter().enumerate().take(usize::from(area.height)) {
        buf.set_stringn(
            area.x,
            area.y + k as u16,
            line,
            usize::from(area.width),
            style(TEXT),
        );
    }
}

/// The items in the bag that the Items page's tab `tab` shows.
fn tab_items(app: &App, tab: usize) -> Vec<String> {
    let content = &app.ctx.content;
    items(app)
        .into_iter()
        .filter(|i| item_tab(content.item(i).kind) == tab)
        .collect()
}

/// What an item is, in a few words: its kind and, for something to use, what it does.
/// A page's title over `p`, the page area: its icon and name (twice the size when `big`), the
/// line under them, and under that the body, which it gives back.
pub(super) fn page_header(
    app: &App,
    buf: &mut Buffer,
    p: Rect,
    big: bool,
    (icon, title, subtitle): (Icon, &str, &str),
) -> Rect {
    if big {
        let cols = ((30 + 12 * title.chars().count()) as u16).div_ceil(CW as u16);
        let cols = cols.min(p.width);
        let mut c = Canvas::new(usize::from(cols) * CW, 2 * CH, PANEL);
        // The icon at twice its size, then the title at twice the font.
        let rows = icon.rows();
        for (j, row) in rows.iter().enumerate() {
            for (i, k) in row.chars().enumerate() {
                if let Some(col) = icon_ink(k) {
                    c.fill_rect(i as i32 * 2, 1 + j as i32 * 2, 2, 2, col);
                }
            }
        }
        big_text(&mut c, 30, 3, title, LEMON, 2);
        app.surface
            .paint_fine(buf, Rect::new(p.x, p.y, cols, 2), &c);
        buf.set_stringn(p.x, p.y + 2, subtitle, usize::from(p.width), style(DIM));
        for x in p.x..p.right() {
            buf.set_string(x, p.y + 3, "─", style(EDGE));
        }
        Rect::new(p.x, p.y + 5, p.width, p.height.saturating_sub(5))
    } else {
        app.surface
            .paint_fine(buf, Rect::new(p.x, p.y, 2, 1), &icon.canvas(PANEL));
        buf.set_stringn(p.x + 3, p.y, title, usize::from(p.width) - 3, style(LEMON));
        for x in p.x..p.right() {
            buf.set_string(x, p.y + 1, "─", style(EDGE));
        }
        Rect::new(p.x, p.y + 2, p.width, p.height.saturating_sub(2))
    }
}

/// Where a page goes in the menu drawn over `area`: the page area, the row of keys at the
/// bottom, all of the menu right of the list (to draw another page over it), and whether the
/// title is large.
pub(super) struct PagePlace {
    pub page: Rect,
    pub foot: Rect,
    pub cover: Rect,
    pub big: bool,
}

pub(super) fn page_place(area: Rect) -> PagePlace {
    let frame = ui::centered(area, area.width.min(FRAME_W), area.height.min(FRAME_H));
    let shape = Shape::of(frame);
    let x = shape.divider + 1;
    PagePlace {
        page: shape.page,
        foot: Rect::new(shape.page.x, shape.foot_y, shape.page.width, 1),
        cover: Rect::new(
            x,
            shape.page.y,
            shape.inner.right().saturating_sub(x),
            (shape.foot_y + 1).saturating_sub(shape.page.y),
        ),
        big: shape.big_header,
    }
}

/// A window in the menu's style: the plain gold frame on the panel, `icon` and `title` on
/// its top edge, like the place on the side panel.
pub(super) fn window(app: &App, buf: &mut Buffer, frame: Rect, icon: Icon, title: &str) {
    Clear.render(frame, buf);
    buf.set_style(frame, on(TEXT, PANEL));
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(style(GOLD))
        .style(on(TEXT, PANEL))
        .render(frame, buf);
    app.surface.paint_fine(
        buf,
        Rect::new(frame.x + 1, frame.y, 2, 1),
        &icon.canvas(PANEL),
    );
    buf.set_string(frame.x + 3, frame.y, format!(" {title} "), style(LEMON));
}

/// Lines from one item of a list to the next: three, a gap between them, when all of
/// `n` fit in `height`, else two.
pub(super) fn item_step(n: usize, height: u16) -> u16 {
    if n * 3 <= usize::from(height) { 3 } else { 2 }
}

/// A row of an item list, two lines high: a band when chosen, with the gold mark, and the
/// 16x16 picture whole, the text from four cells in. `pic` is drawn on CARD_HI, which
/// gives way to the band's colour. Gives that colour, for the text.
pub(super) fn item_band(app: &App, buf: &mut Buffer, r: Rect, here: bool, pic: &Canvas) -> Rgb {
    let bg = if here { CARD_HI } else { PANEL };
    buf.set_style(r, on(TEXT, bg));
    let mut c = Canvas::new(3 * CW, 2 * CH, bg);
    if here {
        c.fill_rect(0, 0, 2, 2 * CH as i32, GOLD);
    }
    for y in 0..pic.height {
        for x in 0..pic.width {
            let px = pic.get(x, y);
            if px != CARD_HI {
                c.fill_rect(2 + x as i32, 4 + y as i32, 1, 1, px);
            }
        }
    }
    app.surface
        .paint_fine(buf, Rect::new(r.x, r.y, 3, r.height.min(2)), &c);
    bg
}

/// The item's picture at twice its size in a small frame, for the top of its card: 7 by 3
/// cells. `lift` raises the picture inside the frame by that many pixels; `border` is the
/// frame's colour.
pub(super) fn item_picture(app: &App, id: &str, lift: i32, border: Rgb) -> Canvas {
    let mut pic = Canvas::new(7 * CW, 3 * CH, CARD);
    pic.fill_rect(0, 0, 36, 36, border);
    pic.fill_rect(1, 1, 34, 34, CARD_HI);
    let icon = item_icon(app, id, CARD_HI);
    for y in 0..icon.height {
        for x in 0..icon.width {
            let py = 2 + 2 * y as i32 - lift;
            if py >= 1 && py + 2 <= 35 {
                pic.fill_rect(2 + 2 * x as i32, py, 2, 2, icon.get(x, y));
            }
        }
    }
    pic
}

/// Where [`item_picture`] goes on a card.
pub(super) fn item_picture_at(card: Rect) -> Rect {
    Rect::new(card.x + 2, card.y + 1, 7, 3)
}

/// The top of an item's card: the card's ground, the picture at twice its size in a small
/// frame, the name, what it is, and `third` after a coin when given.
pub(super) fn item_head(app: &App, buf: &mut Buffer, card: Rect, id: &str, third: Option<&str>) {
    let d = app.ctx.content.item(id);
    buf.set_style(card, on(TEXT, CARD));
    let pic = item_picture(app, id, 0, LINE);
    app.surface.paint_fine(buf, item_picture_at(card), &pic);
    let tx = card.x + 10;
    let tw = usize::from(card.right().saturating_sub(tx + 1));
    let name = ui::marquee(&d.name, tw, app.frame);
    buf.set_string(tx, card.y + 1, name, on(LEMON, CARD));
    let kind = ui::marquee(&item_kind_line(d), tw, app.frame);
    buf.set_string(tx, card.y + 2, kind, on(DIM, CARD));
    if let Some(text) = third {
        app.surface.paint_fine(
            buf,
            Rect::new(tx, card.y + 3, 2, 1),
            &Icon::Coin.canvas(CARD),
        );
        buf.set_stringn(
            tx + 3,
            card.y + 3,
            text,
            tw.saturating_sub(3),
            on(DIM, CARD),
        );
    }
}

/// A row's text in `room` characters: on the chosen row a carousel that shows all of it in
/// turn, on the others cut short with "…".
pub(super) fn row_text(text: &str, room: usize, here: bool, frame: u64) -> String {
    if here {
        ui::marquee(text, room, frame)
    } else {
        ui::ellipsize(text, room)
    }
}

pub(super) fn item_kind_line(d: &crate::content::ItemDef) -> String {
    let kind = match d.kind {
        ItemKind::Consumable => tr("Consumable"),
        ItemKind::Weapon | ItemKind::Armor => d.slot.map_or(tr("Gear"), |s| s.label()),
        ItemKind::Key => tr("Key item"),
        ItemKind::Collectible => tr("Keepsake"),
    };
    let Some(u) = d
        .use_effect
        .as_ref()
        .filter(|_| d.kind == ItemKind::Consumable)
    else {
        return kind.to_string();
    };
    let does = if u.damage > 0 {
        tr("hurts an enemy")
    } else if u.escape {
        tr("ends a battle")
    } else if u.warp_home {
        tr("takes the party back to the inn")
    } else if u.repel() > 0 {
        tr("keeps battles away")
    } else if u.all {
        tr("helps the whole party")
    } else {
        tr("helps one ally")
    };
    format!("{kind} · {does}")
}

/// The frame of the `items` sprite that pictures an item: its own, else the one for its
/// kind (`type_weapon`, `type_consumable`, ...). None when the art has neither.
pub fn item_frame<'a>(app: &'a App, id: &str) -> Option<&'a str> {
    let d = app.ctx.content.item(id);
    let kind = match (d.kind, d.slot) {
        (_, Some(Slot::Weapon)) | (ItemKind::Weapon, None) => "type_weapon",
        (_, Some(Slot::Body)) | (ItemKind::Armor, None) => "type_body",
        (_, Some(Slot::Head)) => "type_head",
        (_, Some(Slot::Shield)) => "type_shield",
        (_, Some(Slot::Accessory)) => "type_accessory",
        (ItemKind::Consumable, None) => "type_consumable",
        (ItemKind::Key, None) => "type_key",
        (ItemKind::Collectible, None) => "type_collectible",
    };
    let sp = app.ctx.art.sprite("items")?;
    sp.frame(id)
        .or_else(|| sp.frame(kind))
        .map(|f| f.name.as_str())
}

/// An item's picture, 16 pixels square: its frame of the `items` sprite, else the bag.
pub fn item_icon(app: &App, id: &str, bg: Rgb) -> Canvas {
    let mut c = Canvas::new(16, 16, bg);
    let art = &app.ctx.art;
    match art.sprite("items").zip(item_frame(app, id)) {
        Some((sp, f)) => c.draw(
            &art.palette,
            sp,
            f,
            (16 - sp.width as i32) / 2,
            (16 - sp.height as i32) / 2,
            crate::render::DrawOpts::default(),
        ),
        None => Icon::Bag.draw(&mut c, -1, 2),
    }
    c
}

/// A member's head and shoulders, on a tile of four cells by two.
fn face_tile(app: &App, c: &crate::game::Character, bg: Rgb) -> Canvas {
    let mut t = Canvas::new(4 * CW, 2 * CH, bg);
    t.blit(&portrait(&app.ctx.art, &c.sprite, &c.recolor, bg), 0, 0);
    t
}

/// The small icon of an empty equipment slot.
fn slot_icon(slot: Slot) -> Icon {
    match slot {
        Slot::Weapon => Icon::Sword,
        Slot::Body | Slot::Head => Icon::Person,
        Slot::Shield => Icon::Flag,
        Slot::Accessory => Icon::Rune,
    }
}

/// How long ago a save was made, in words.
fn saved_ago(secs: u64) -> String {
    let n = |v: u64| v.to_string();
    match secs {
        0..60 => tr("just now").to_string(),
        60..3600 => trf("{n} min ago", &[("n", &n(secs / 60))]),
        3600..86_400 => trf("{n} h ago", &[("n", &n(secs / 3600))]),
        86_400..172_800 => tr("a day ago").to_string(),
        _ => trf("{n} days ago", &[("n", &n(secs / 86_400))]),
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

/// The page's details as a card beside its list: fills `r` and gives the room inside.
fn card(buf: &mut Buffer, r: Rect) -> Rect {
    buf.set_style(r, on(TEXT, CARD));
    Rect::new(
        r.x + 2,
        r.y + 1,
        r.width.saturating_sub(4),
        r.height.saturating_sub(2),
    )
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

/// The factions the World page lists and counts: all but the parked ones.
fn listed_factions(
    content: &crate::content::Content,
) -> impl Iterator<Item = &crate::content::FactionDef> {
    content.factions.values().filter(|f| !f.parked)
}

fn quests(app: &App) -> Vec<(String, QuestPhase)> {
    let s = app.session.as_ref().unwrap();
    let content = &app.ctx.content;
    let mut list: Vec<(String, QuestPhase, u64)> =
        s.g.quests
            .iter()
            .filter_map(|(id, q)| q.phase.map(|p| (id.clone(), p, q.started)))
            .filter(|(id, p, _)| *p != QuestPhase::Available && !content.quest_parked(id))
            .collect();
    // In progress first, main quests before side quests, the latest first.
    list.sort_by_key(|(id, p, started)| {
        (
            *p != QuestPhase::Active,
            !content.quests[id].is_main(),
            u64::MAX - started,
        )
    });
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
/// What an empty list says, broken between words inside the list's own column so it never
/// runs on under the card beside it.
fn empty_note(buf: &mut Buffer, list: Rect, text: &str, style: ratatui::style::Style) {
    let r = Rect::new(
        list.x + 2,
        list.y,
        list.width.saturating_sub(2),
        list.height,
    );
    Paragraph::new(text)
        .style(style)
        .wrap(Wrap { trim: true })
        .render(r, buf);
}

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

/// The lines with the one at `at` (a description) cut to the words that still let them all
/// fit in `area`, and an ellipsis.
fn shorten<'a>(mut lines: Vec<Line<'a>>, at: usize, area: Rect) -> Vec<Line<'a>> {
    let full: String = lines[at].spans.iter().map(|s| s.content.as_ref()).collect();
    let (style, span) = (
        lines[at].style,
        lines[at].spans.first().map(|s| s.style).unwrap_or_default(),
    );
    let words: Vec<&str> = full.split_whitespace().collect();
    for n in (0..=words.len()).rev() {
        let cut = if n == words.len() {
            full.clone()
        } else {
            let kept = words[..n].join(" ");
            format!("{}…", kept.trim_end_matches(['.', ',', ':', ';']))
        };
        lines[at] = Line::from(Span::styled(cut, span)).style(style);
        let rows = text_rows(
            &Paragraph::new(lines.clone()).wrap(Wrap { trim: true }),
            area.width,
        );
        if rows <= area.height || n == 0 {
            break;
        }
    }
    lines
}

/// How many rows a wrapped paragraph takes at this width: drawn on a scratch buffer, so it
/// wraps exactly as it will on screen.
fn text_rows(text: &Paragraph, width: u16) -> u16 {
    let area = Rect::new(0, 0, width, 200);
    let mut scratch = Buffer::empty(area);
    text.clone().render(area, &mut scratch);
    (0..area.height)
        .rev()
        .find(|&y| (0..width).any(|x| !scratch[(x, y)].symbol().trim().is_empty()))
        .map_or(0, |y| y + 1)
}

/// The creatures met, each rare form right after its base.
fn bestiary(app: &App) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let seen = |id: &str| s.g.bestiary.get(id).is_some_and(|b| b.seen > 0);
    let mut list = Vec::new();
    for e in content.enemies.values().filter(|e| e.rare_of.is_none()) {
        if seen(&e.id) {
            list.push(e.id.clone());
        }
        if let Some(r) = content.rare_form(&e.id).filter(|r| seen(&r.id)) {
            list.push(r.id.clone());
        }
    }
    list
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
    Controls,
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
            Controls,
        ]
    } else {
        &[
            TextSpeed,
            BattleSpeed,
            Effects,
            Away,
            Language,
            Ai,
            Controls,
        ]
    }
}

impl Row {
    /// What the setting does, in a line or two.
    fn help(self) -> String {
        let text = match self {
            Row::TextSpeed => tr(
                "How fast the words of a conversation appear. Enter always shows the rest of a line at once.",
            ),
            Row::BattleSpeed => tr("How long each move of a battle stays on screen."),
            Row::Effects => {
                tr("Fades between scenes, flashes and shaking. Off makes every change immediate.")
            }
            Row::Away => {
                let hours = settings::AWAY_SECONDS_PER_DAY / 3600;
                return trf(
                    "While the game is closed, a day passes for every {hours} hours away, up to this many: factions trade, prices change and rumours spread.",
                    &[("hours", &hours.to_string())],
                );
            }
            Row::Language => tr("The game's language. Auto follows your system or browser."),
            Row::Ai => tr(
                "An optional language model that gives people their own words. Enter to set it up.",
            ),
            Row::Export => {
                tr("Every save in a file, to keep a copy or to play in another browser.")
            }
            Row::Import => tr("Saves from a file exported before."),
            Row::Controls => tr("The keys for each action. Enter to change them."),
        };
        text.into()
    }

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
            Row::Controls => tr("Controls"),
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
                    Row::Controls => {
                        let c = super::controls::Controls::new(app, self.full_screen);
                        app.queue.push(Mode::Controls(Box::new(c)));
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
        if self.full_screen {
            buf.set_style(area, t.base());
        }
        let rect = ui::centered(area, area.width.min(96), area.height.min(34));
        let inner = t.frame(buf, rect, tr("Settings"));
        let inner = Rect::new(
            inner.x + 1,
            inner.y + 1,
            inner.width.saturating_sub(2),
            inner.height.saturating_sub(1),
        );
        self.draw_page(app, buf, inner, true);
    }

    /// The settings in their groups: choices side by side, values between arrows, buttons;
    /// under them, what the chosen setting does. `focused`: the keys are on this page.
    pub fn draw_page(&self, app: &App, buf: &mut Buffer, area: Rect, focused: bool) {
        let s = &app.ctx.settings;
        let rows = settings_rows();
        let groups: Vec<(&str, Vec<Row>)> = [
            (
                tr("Game"),
                vec![Row::TextSpeed, Row::BattleSpeed, Row::Effects],
            ),
            (tr("World"), vec![Row::Away]),
            (tr("Language"), vec![Row::Language, Row::Ai]),
            (tr("Saves"), vec![Row::Export, Row::Import]),
            (tr("Keyboard"), vec![Row::Controls]),
        ]
        .into_iter()
        .map(|(g, rs)| {
            (
                g,
                rs.into_iter()
                    .filter(|r| rows.contains(r))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, rs)| !rs.is_empty())
        .collect();
        let tall = groups.len() * 2 + rows.len() * 2 + 4;
        let step: u16 = if usize::from(area.height) >= tall {
            2
        } else {
            1
        };
        let label_w = rows
            .iter()
            .map(|r| r.label().chars().count())
            .max()
            .unwrap_or(0) as u16;
        let val_x = area.x + 2 + (label_w + 4).max(24).min(area.width / 2);
        let language = match Lang::parse(&s.language) {
            Some(l) => l.name().to_string(),
            None => trf(
                "Auto ({language})",
                &[("language", app.ctx.system_lang.name())],
            ),
        };
        let mut y = area.y;
        for (title, group) in &groups {
            if y >= area.bottom() {
                return;
            }
            buf.set_string(area.x, y, *title, style(GOLD));
            y += 1;
            let card =
                Rect::new(area.x, y, area.width, group.len() as u16 * step).intersection(area);
            buf.set_style(card, on(TEXT, CARD));
            for row in group {
                if y >= area.bottom() {
                    return;
                }
                let k = rows.iter().position(|r| r == row).unwrap_or(0);
                let here = focused && k == self.cursor;
                let bg = if here { CARD_HI } else { CARD };
                if here {
                    buf.set_style(Rect::new(area.x, y, area.width, 1), on(TEXT, bg));
                    let mut mark = Canvas::new(CW, CH, bg);
                    mark.fill_rect(0, 0, 2, CH as i32, GOLD);
                    app.surface
                        .paint_fine(buf, Rect::new(area.x, y, 1, 1), &mark);
                }
                buf.set_string(
                    area.x + 2,
                    y,
                    row.label(),
                    on(if here { LEMON } else { TEXT }, bg),
                );
                let choices = |buf: &mut Buffer, opts: &[(&str, bool)]| {
                    let mut x = val_x;
                    for (name, on_it) in opts {
                        let text = format!(" {name} ");
                        let w = text.chars().count() as u16;
                        if x + w > area.right() {
                            break;
                        }
                        let st = if *on_it {
                            on(LEMON, PILL)
                        } else {
                            on(DIM, LINE)
                        };
                        buf.set_string(x, y, &text, st);
                        x += w + 1;
                    }
                };
                let arrows = |buf: &mut Buffer, value: &str| {
                    buf.set_stringn(
                        val_x,
                        y,
                        format!("◂ {value} ▸"),
                        usize::from(area.right().saturating_sub(val_x)),
                        on(RUNE, bg),
                    );
                };
                match row {
                    Row::TextSpeed => choices(
                        buf,
                        &TEXT_SPEEDS.map(|v| (speed_name(v), v == s.text_speed)),
                    ),
                    Row::BattleSpeed => choices(
                        buf,
                        &BATTLE_SPEEDS.map(|v| (speed_name(v), v == s.battle_speed)),
                    ),
                    Row::Effects => choices(buf, &[(tr("on"), s.effects), (tr("off"), !s.effects)]),
                    Row::Away => arrows(
                        buf,
                        &match s.days_away {
                            0 => tr("off").to_string(),
                            1 => tr("up to 1 day").to_string(),
                            n => trf("up to {n} days", &[("n", &n.to_string())]),
                        },
                    ),
                    Row::Language => arrows(buf, &language),
                    Row::Ai => arrows(buf, &app.ai.status()),
                    Row::Export | Row::Import | Row::Controls => {
                        let (text, icon) = match row {
                            Row::Export => (tr("to a file"), Icon::Scroll),
                            Row::Import => (tr("from a file"), Icon::Scroll),
                            _ => (tr("change keys"), Icon::Keycap),
                        };
                        let w = text.chars().count() as u16 + 5;
                        buf.set_style(Rect::new(val_x, y, w, 1), on(TEXT, PILL));
                        app.surface
                            .paint_fine(buf, Rect::new(val_x, y, 2, 1), &icon.canvas(PILL));
                        buf.set_string(val_x + 3, y, text, on(TEXT, PILL));
                    }
                }
                y += step;
            }
            y += 1;
        }
        // What the chosen setting does.
        let help = rows[self.cursor.min(rows.len() - 1)].help();
        let lines = wrap(&help, usize::from(area.width.saturating_sub(6)));
        let box_h = lines.len() as u16 + 2;
        if focused && y + box_h <= area.bottom() {
            buf.set_style(Rect::new(area.x, y, area.width, box_h), on(TEXT, CARD));
            app.surface.paint_fine(
                buf,
                Rect::new(area.x + 1, y + 1, 2, 1),
                &Icon::Help.canvas(CARD),
            );
            for (k, l) in lines.iter().enumerate() {
                buf.set_string(area.x + 4, y + 1 + k as u16, l, on(TEXT, CARD));
            }
        }
    }
}
