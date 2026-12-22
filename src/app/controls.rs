//! The controls screen, opened from the settings: every action with its keys, changed one
//! key at a time. Nothing counts until Apply, which saves the keys with the settings; Reset
//! brings back the default keys, to apply in turn.
//!
//! A key taken from another action swaps places: that action gets the key it replaces. An
//! action the game cannot be played without (walking, confirm, back, menu) never loses its
//! last key, so a change that would leave it with none is refused.

use super::kit::{CARD, CARD_HI, EDGE, cap, key_cap, on, style};
use super::menu::PILL;
use super::{App, Flow};
use crate::input::{Act, Keymap, MAX_KEYS, display, key_name};
use crate::key::{KeyCode, KeyEvent};
use crate::lang::{tr, trf};
use crate::render::Canvas;
use crate::render::png::{CH, CW};
use crate::ui::icons::Icon;
use crate::ui::{self, DIM, GOLD, GREEN, LEMON, PANEL, RED, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// Rows: every action, then Reset and Apply.
const ACTS: usize = crate::input::ACTS;
const RESET: usize = ACTS;
const APPLY: usize = ACTS + 1;
const ROWS: usize = ACTS + 2;

/// The width of the page drawn from the title, and the narrowest the panel gets.
const PAGE_W: u16 = 110;
const PANEL_MIN: u16 = 72;

/// What an action does, in the line under the list.
pub fn act_help(a: Act) -> &'static str {
    match a {
        Act::Up => tr("Moves the party north, and up in lists."),
        Act::Down => tr("Moves the party south, and down in lists."),
        Act::Left => tr("Moves the party west, and left in lists."),
        Act::Right => tr("Moves the party east, and right in lists."),
        Act::Confirm => tr("Talks to people, opens doors and chests, and chooses in menus."),
        Act::Cancel => tr("Goes back, or closes what is open. On the map it opens the menu."),
        Act::Menu => tr("Opens the menu with all its pages."),
        Act::Inventory => tr("Opens the menu at the items."),
        Act::Character => tr("Opens the menu at the party's status."),
        Act::Party => tr("Opens the menu at the formation."),
        Act::Map => tr("Opens the menu at the map."),
        Act::Journal => tr("Opens the menu at the quests."),
        Act::Codex => tr("Opens the menu at the codex."),
        Act::Bestiary => tr("Opens the menu at the bestiary."),
        Act::Save => tr("Opens the menu at the saves."),
        Act::Help => tr("Shows every key on one card."),
        Act::Hasten => tr("Held down with an hourglass in the bag, the game runs faster."),
        Act::Panel => {
            tr("Shows or hides the panel beside the map. Hidden, the map takes the whole screen.")
        }
    }
}

/// What an action does, as its row reads.
pub fn act_label(a: Act) -> &'static str {
    match a {
        Act::Up => tr("Walk up"),
        Act::Down => tr("Walk down"),
        Act::Left => tr("Walk left"),
        Act::Right => tr("Walk right"),
        Act::Confirm => tr("Talk, open, confirm"),
        Act::Cancel => tr("Back"),
        Act::Menu => tr("Menu"),
        Act::Inventory => tr("Items"),
        Act::Character => tr("Status"),
        Act::Party => tr("Formation"),
        Act::Map => tr("Map"),
        Act::Journal => tr("Quests"),
        Act::Codex => tr("Codex"),
        Act::Bestiary => tr("Bestiary"),
        Act::Save => tr("Save"),
        Act::Help => tr("Keys"),
        Act::Hasten => tr("Hold to hurry"),
        Act::Panel => tr("Panel"),
    }
}

pub struct Controls {
    /// The keys as changed so far.
    draft: Keymap,
    cursor: usize,
    /// Which of the action's keys: one past the last is the free place for one more.
    slot: usize,
    /// Waiting for the key to put in the chosen place.
    listening: bool,
    /// What the last change did, and whether it was refused.
    note: Option<(String, bool)>,
    /// Back was pressed once with changes not applied: once more leaves without them.
    leaving: bool,
    pub full_screen: bool,
}

impl Controls {
    pub fn new(app: &App, full_screen: bool) -> Controls {
        Controls {
            draft: app.ctx.keys.clone(),
            cursor: 0,
            slot: 0,
            listening: false,
            note: None,
            leaving: false,
            full_screen,
        }
    }

    /// The keys as they would be applied.
    pub fn draft(&self) -> &Keymap {
        &self.draft
    }

    /// Changes not applied yet.
    pub fn changed(&self, app: &App) -> bool {
        self.draft != app.ctx.keys
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_ref().map(|(n, _)| n.as_str())
    }

    pub fn listening(&self) -> bool {
        self.listening
    }

    fn act(&self) -> Option<Act> {
        Act::all().nth(self.cursor)
    }

    /// The last place on the row: the free one if the action has room for one more key.
    fn last_slot(&self) -> usize {
        self.act()
            .map_or(0, |a| self.draft.keys(a).len().min(MAX_KEYS - 1))
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        if self.listening {
            self.listening = false;
            match key.code {
                KeyCode::Esc => self.note = None,
                code => match key_name(code) {
                    Some(name) => self.bind(name),
                    None => self.note = Some((tr("That key cannot be used.").into(), true)),
                },
            }
            return Flow::Stay;
        }
        if !matches!(act, Some(Act::Cancel)) {
            self.leaving = false;
        }
        if key.code == KeyCode::Delete {
            self.clear();
            return Flow::Stay;
        }
        match act {
            Some(Act::Up) => {
                self.cursor = (self.cursor + ROWS - 1) % ROWS;
                self.slot = self.slot.min(self.last_slot());
            }
            Some(Act::Down) => {
                self.cursor = (self.cursor + 1) % ROWS;
                self.slot = self.slot.min(self.last_slot());
            }
            Some(Act::Left) => self.slot = self.slot.saturating_sub(1),
            Some(Act::Right) => self.slot = (self.slot + 1).min(self.last_slot()),
            Some(Act::Confirm) => match self.cursor {
                RESET => self.reset(app),
                APPLY => self.apply(app),
                _ => {
                    self.listening = true;
                    self.note = None;
                }
            },
            Some(Act::Cancel) => {
                if self.changed(app) && !self.leaving {
                    self.leaving = true;
                    self.note = Some((
                        trf(
                            "Changes not applied. {key} again to leave without them.",
                            &[("key", &cap(&app.ctx.keys.label(Act::Cancel)))],
                        ),
                        true,
                    ));
                } else {
                    return Flow::Close;
                }
            }
            _ => {}
        }
        Flow::Stay
    }

    /// Put `name` in the chosen place. A key another action has swaps with the one it
    /// replaces; with no key replaced, the other action just loses it, unless that would
    /// leave an action the game needs with no key at all.
    fn bind(&mut self, name: String) {
        let Some(act) = self.act() else {
            return;
        };
        let mut mine = self.draft.keys(act).to_vec();
        if mine.contains(&name) {
            self.note = Some((
                trf(
                    "{key} is already a key of {action}.",
                    &[("key", &cap(&display(&name))), ("action", act_label(act))],
                ),
                false,
            ));
            return;
        }
        let old = mine.get(self.slot).cloned();
        self.note = None;
        if let Some(other) = self.draft.owner(&name) {
            let mut theirs = self.draft.keys(other).to_vec();
            let at = theirs.iter().position(|k| *k == name).unwrap_or(0);
            let key = cap(&display(&name));
            match &old {
                Some(o) => {
                    theirs[at] = o.clone();
                    self.note = Some((
                        trf(
                            "{key} was a key of {other}: {other} takes {old} instead.",
                            &[
                                ("key", &key),
                                ("other", act_label(other)),
                                ("old", &cap(&display(o))),
                            ],
                        ),
                        false,
                    ));
                }
                None if theirs.len() == 1 && other.essential() => {
                    self.note = Some((
                        trf(
                            "{key} is the only key of {other}, which needs one. Put it in place of another key to swap them.",
                            &[("key", &key), ("other", act_label(other))],
                        ),
                        true,
                    ));
                    return;
                }
                None => {
                    theirs.remove(at);
                    self.note = Some((
                        trf(
                            "{key} moved here from {other}.",
                            &[("key", &key), ("other", act_label(other))],
                        ),
                        false,
                    ));
                }
            }
            self.draft.set(other, theirs);
        }
        if self.slot < mine.len() {
            mine[self.slot] = name;
        } else {
            mine.push(name);
        }
        self.draft.set(act, mine);
    }

    /// Take the chosen key off, unless it is the last key of an action the game needs.
    fn clear(&mut self) {
        let Some(act) = self.act() else {
            return;
        };
        let mut mine = self.draft.keys(act).to_vec();
        if self.slot >= mine.len() {
            return;
        }
        if mine.len() == 1 && act.essential() {
            self.note = Some((
                trf(
                    "{action} needs at least one key.",
                    &[("action", act_label(act))],
                ),
                true,
            ));
            return;
        }
        mine.remove(self.slot);
        self.draft.set(act, mine);
        self.slot = self.slot.min(self.last_slot());
        self.note = None;
    }

    fn reset(&mut self, app: &App) {
        self.draft = app.ctx.default_keys.clone();
        self.slot = 0;
        self.note = Some((
            tr("The default keys are back. Apply to keep them.").into(),
            false,
        ));
    }

    fn apply(&mut self, app: &mut App) {
        let mut s = app.ctx.settings.clone();
        s.keys = self.draft.changes(&app.ctx.default_keys);
        app.set_settings(s);
        self.leaving = false;
        self.note = Some((tr("Keys saved.").into(), false));
    }

    /// A page of the menu: over the game's menu, in place of its settings page, the list of
    /// pages still on the left; from the title, the same page in a window of its own.
    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let (page, foot, big) = if self.full_screen {
            buf.set_style(area, t.base());
            let frame = ui::centered(area, area.width.min(PAGE_W + 6), area.height.min(40));
            super::menu::window(app, buf, frame, Icon::Gear, tr("Settings"));
            let inner = Rect::new(frame.x + 1, frame.y + 1, frame.width - 2, frame.height - 2);
            let foot_y = inner.bottom().saturating_sub(1);
            for x in inner.x..inner.right() {
                buf.set_string(x, foot_y.saturating_sub(1), "─", style(EDGE));
            }
            let page = Rect::new(
                inner.x + 2,
                inner.y + 1,
                inner.width.saturating_sub(4),
                foot_y.saturating_sub(3).saturating_sub(inner.y),
            );
            (page, Rect::new(page.x, foot_y, page.width, 1), false)
        } else {
            let place = super::menu::page_place(area);
            buf.set_style(place.cover, on(TEXT, PANEL));
            for y in place.cover.top()..place.cover.bottom() {
                buf.set_string(
                    place.cover.x,
                    y,
                    " ".repeat(usize::from(place.cover.width)),
                    on(TEXT, PANEL),
                );
            }
            // The line over the keys, under the list too.
            let rule_y = place.foot.y.saturating_sub(1);
            for x in place.cover.x..place.cover.right() {
                buf.set_string(x, rule_y, "─", style(EDGE));
            }
            (place.page, place.foot, place.big)
        };
        let body = super::menu::page_header(
            app,
            buf,
            page,
            big,
            (
                Icon::Keycap,
                tr("Controls"),
                tr("The keys for each action. Enter to change them."),
            ),
        );
        // The panel, centred in the page: the actions and their keys, what the chosen one
        // does, the last change, and the two buttons at its foot.
        let label_w = Act::all()
            .map(|a| act_label(a).chars().count())
            .max()
            .unwrap_or(0) as u16;
        // Room for the longest key name (Backspace) and for the words shown in a place.
        let slot_w = [tr("press a key"), tr("add"), "Backspace"]
            .iter()
            .map(|t| t.chars().count() as u16 + 3)
            .max()
            .unwrap_or(0)
            .max(12);
        let want = 2 + label_w + 4 + slot_w * MAX_KEYS as u16;
        let panel_w = want.max(PANEL_MIN).min(body.width);
        let panel = Rect::new(
            body.x + (body.width - panel_w) / 2,
            body.y,
            panel_w,
            body.height,
        );
        let val_x = panel.x + 2 + label_w + 4;
        let mut y = panel.y;
        for (i, act) in Act::all().enumerate() {
            if y >= panel.bottom() {
                return;
            }
            let here = i == self.cursor;
            let bg = if here { CARD_HI } else { CARD };
            self.row(app, buf, Rect::new(panel.x, y, panel.width, 1), here, bg);
            buf.set_string(
                panel.x + 2,
                y,
                act_label(act),
                on(if here { LEMON } else { TEXT }, bg),
            );
            let keys = self.draft.keys(act);
            for j in 0..MAX_KEYS {
                let x = val_x + j as u16 * slot_w;
                if x + slot_w > panel.right() + 1 {
                    break;
                }
                let chosen = here && j == self.slot;
                let cell = if chosen { EDGE } else { bg };
                if chosen {
                    buf.set_style(Rect::new(x, y, slot_w - 1, 1), on(TEXT, cell));
                }
                if chosen && self.listening {
                    buf.set_stringn(
                        x + 1,
                        y,
                        tr("press a key"),
                        usize::from(slot_w - 2),
                        on(LEMON, cell),
                    );
                } else if let Some(k) = keys.get(j) {
                    let name = cap(&display(k));
                    let w = name.chars().count() as u16 + 1;
                    app.surface.paint_fine(
                        buf,
                        Rect::new(x + 1, y, w.min(slot_w - 2), 1),
                        &key_cap(&name, cell),
                    );
                } else if chosen {
                    buf.set_stringn(x + 1, y, tr("add"), usize::from(slot_w - 2), on(DIM, cell));
                }
            }
            y += 1;
        }
        y += 1;
        // What the chosen row does, in a card.
        let help = match Act::all().nth(self.cursor) {
            Some(a) => act_help(a),
            None if self.cursor == RESET => tr("Puts back the keys the game started with."),
            None => tr("Keeps the keys as they are here."),
        };
        let lines = super::kit::wrap(help, usize::from(panel.width.saturating_sub(6)));
        let box_h = lines.len() as u16 + 2;
        if y + box_h <= panel.bottom() {
            buf.set_style(Rect::new(panel.x, y, panel.width, box_h), on(TEXT, CARD));
            app.surface.paint_fine(
                buf,
                Rect::new(panel.x + 1, y + 1, 2, 1),
                &Icon::Help.canvas(CARD),
            );
            for (k, l) in lines.iter().enumerate() {
                buf.set_string(panel.x + 4, y + 1 + k as u16, l, on(TEXT, CARD));
            }
            y += box_h + 1;
        }
        // The buttons, at the foot of the panel; the last change just above them.
        let buttons_y = panel.bottom().saturating_sub(1).max(y);
        if let Some((note, bad)) = &self.note {
            let lines = super::kit::wrap(note, usize::from(panel.width.saturating_sub(2)));
            let top = buttons_y.saturating_sub(1 + lines.len() as u16).max(y);
            for (k, line) in lines.iter().enumerate() {
                let ly = top + k as u16;
                if ly + 1 < buttons_y {
                    buf.set_string(panel.x + 1, ly, line, style(if *bad { RED } else { GREEN }));
                }
            }
        }
        if buttons_y < panel.bottom() {
            let mut x = panel.x;
            for (row, text) in [(RESET, tr("Reset to defaults")), (APPLY, tr("Apply"))] {
                let here = row == self.cursor;
                let w = text.chars().count() as u16 + 4;
                let bg = if here { EDGE } else { PILL };
                buf.set_style(Rect::new(x, buttons_y, w, 1), on(TEXT, bg));
                buf.set_string(
                    x + 2,
                    buttons_y,
                    text,
                    on(if here { LEMON } else { TEXT }, bg),
                );
                x += w + 2;
            }
            if self.changed(app) {
                buf.set_stringn(
                    x,
                    buttons_y,
                    tr("changes not applied"),
                    usize::from(panel.right().saturating_sub(x)),
                    style(GOLD),
                );
            }
        }
        let k = &app.ctx.keys;
        let items = if self.listening {
            vec![(vec!["Esc".to_string()], tr("Cancel"))]
        } else {
            vec![
                (vec![cap(&k.label(Act::Confirm))], tr("Change")),
                (vec!["◂".to_string(), "▸".to_string()], tr("Which key")),
                (vec![tr("Del").to_string()], tr("Remove")),
                (vec![cap(&k.label(Act::Cancel))], tr("Back")),
            ]
        };
        super::menu::hints(app, buf, foot, &items);
    }

    /// A row's card, with the gold mark of the chosen one.
    fn row(&self, app: &App, buf: &mut Buffer, r: Rect, here: bool, bg: crate::render::Rgb) {
        buf.set_style(r, on(TEXT, bg));
        if here {
            let mut mark = Canvas::new(CW, CH, bg);
            mark.fill_rect(0, 0, 2, CH as i32, GOLD);
            app.surface
                .paint_fine(buf, Rect::new(r.x, r.y, 1, 1), &mark);
        }
    }
}
