//! Walking around: steps with a short animation, talking, opening chests, reading signs,
//! finding secret walls, map triggers, warps and random encounters.

use super::kit::cap;
use super::{App, Card, CardKind, Flow, Mode, Walk, menu, talk::Talk};
use crate::field::{Step, found_flag, secret_flag};
use crate::game::Dir;
use crate::input::{Act, Keymap, display};
use crate::key::{KeyEvent, KeyEventKind};
use crate::lang::{tr, trf};

/// The walking direction of an action, if it is one.
pub fn dir_of(act: Option<Act>) -> Option<Dir> {
    match act {
        Some(Act::Up) => Some(Dir::Up),
        Some(Act::Down) => Some(Dir::Down),
        Some(Act::Left) => Some(Dir::Left),
        Some(Act::Right) => Some(Dir::Right),
        _ => None,
    }
}

pub fn key(app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
    if app.session.is_none() {
        return Flow::Close;
    }
    let dir = dir_of(act);
    // The held key drives walking; its repeats would only queue steps that outlast the key.
    if dir.is_some() && key.kind == KeyEventKind::Repeat {
        return Flow::Stay;
    }
    if let Some(d) = dir {
        let s = app.session.as_mut().unwrap();
        if s.walk.is_some() {
            s.queued = Some(d);
        } else {
            try_move(app, d, true);
        }
        return Flow::Stay;
    }
    if app.session.as_ref().unwrap().walk.is_some() {
        return Flow::Stay;
    }
    // Enter or Esc takes a place's banner away, and does only that.
    if matches!(act, Some(Act::Confirm | Act::Cancel)) {
        let s = app.session.as_mut().unwrap();
        if s.banner.take().is_some() {
            return Flow::Stay;
        }
    }
    let page = match act {
        Some(Act::Confirm) => {
            interact(app);
            return Flow::Stay;
        }
        Some(Act::Menu | Act::Cancel) => {
            let m = menu::Menu::main(app);
            app.queue.push(Mode::Menu(Box::new(m)));
            return Flow::Stay;
        }
        Some(Act::Inventory) => Some(menu::Page::Items),
        Some(Act::Character) => Some(menu::Page::Status),
        Some(Act::Party) => Some(menu::Page::Formation),
        Some(Act::Map) => Some(menu::Page::Map),
        Some(Act::Journal) => Some(menu::Page::Quests),
        Some(Act::Codex) => Some(menu::Page::Codex),
        Some(Act::Bestiary) => Some(menu::Page::Bestiary),
        Some(Act::Save) => Some(menu::Page::Save),
        Some(Act::Help) => {
            app.queue.push(Mode::Card(help_card(app)));
            return Flow::Stay;
        }
        // Kept for the next game too, like any setting.
        Some(Act::Panel) => {
            let mut s = app.ctx.settings.clone();
            s.panel = !s.panel;
            app.set_settings(s);
            return Flow::Stay;
        }
        _ => None,
    };
    if let Some(p) = page {
        app.queue
            .push(Mode::Menu(Box::new(menu::Menu::open(app, p))));
        return Flow::Stay;
    }
    Flow::Stay
}

/// The keys that walk, as the player reads them: "Arrows or WASD" with the default keys.
/// Each set of four keys in the same place of up, left, down and right is one name; with no
/// such set, the first key of each direction.
pub fn walk_keys(k: &Keymap) -> String {
    const DIRS: [Act; 4] = [Act::Up, Act::Left, Act::Down, Act::Right];
    let mut sets = Vec::new();
    for i in 0..crate::input::MAX_KEYS {
        let Some(set) = DIRS
            .iter()
            .map(|a| k.keys(*a).get(i).map(String::as_str))
            .collect::<Option<Vec<&str>>>()
        else {
            continue;
        };
        sets.push(if set == ["up", "left", "down", "right"] {
            tr("Arrows").to_string()
        } else if set
            .iter()
            .all(|n| n.chars().all(|c| c.is_ascii_lowercase()) && n.len() == 1)
        {
            set.concat().to_uppercase()
        } else {
            set.iter().map(|n| display(n)).collect::<Vec<_>>().join(" ")
        });
    }
    if sets.is_empty() {
        return DIRS.map(|a| k.label(a)).join(" ");
    }
    sets.join(&format!(" {} ", tr("or")))
}

/// The card shown once, when a new game reaches the map: the keys to walk, talk, go back
/// and open the menu, and where to change them.
pub fn guide_card(app: &App) -> Card {
    let k = &app.ctx.keys;
    let key = |a: Act| cap(&k.label(a));
    let mut lines = key_rows(vec![
        (walk_keys(k), tr("walk")),
        (key(Act::Confirm), tr("talk, open, confirm")),
        (key(Act::Cancel), tr("back")),
        (key(Act::Menu), tr("menu")),
        (key(Act::Help), tr("all the keys")),
        (key(Act::Panel), tr("show or hide the panel")),
    ]);
    lines.extend([
        String::new(),
        tr("The keys can be changed in Settings, under Controls.").into(),
        String::new(),
        trf("Press {key} to begin.", &[("key", &key(Act::Confirm))]),
    ]);
    Card::new(CardKind::Guide, tr("First steps"), lines)
}

pub fn help_card(app: &App) -> Card {
    let k = &app.ctx.keys;
    let key = |a: Act| cap(&k.label(a));
    Card::new(
        CardKind::Help,
        tr("Keys"),
        key_rows(vec![
            (walk_keys(k), tr("walk")),
            (key(Act::Confirm), tr("talk, open, confirm")),
            (key(Act::Cancel), tr("back")),
            (key(Act::Menu), tr("menu")),
            (key(Act::Inventory), tr("items")),
            (key(Act::Character), tr("status")),
            (key(Act::Party), tr("formation")),
            (key(Act::Map), tr("map")),
            (key(Act::Journal), tr("quests")),
            (key(Act::Codex), tr("codex")),
            (key(Act::Bestiary), tr("bestiary")),
            (key(Act::Save), tr("save")),
            (key(Act::Hasten), tr("hold to hurry, with an hourglass")),
            (key(Act::Panel), tr("show or hide the panel")),
            ("Ctrl+C".into(), tr("save and quit")),
        ]),
    )
}

/// Keys and what they do, in two columns, every row as wide as the widest: a card centres
/// each line, and rows of one width keep the columns lined up.
fn key_rows(rows: Vec<(String, &str)>) -> Vec<String> {
    let keys = rows
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let lines: Vec<String> = rows
        .iter()
        .map(|(k, what)| format!("{k:<keys$}  {what}"))
        .collect();
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    lines.into_iter().map(|l| format!("{l:<width$}")).collect()
}

fn try_move(app: &mut App, dir: Dir, fresh: bool) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    s.g.facing = dir;
    match s.field.step(&s.g, dir, content) {
        Step::Blocked => {}
        Step::Moved => start_walk(s, dir, None, fresh),
        Step::Warp(m, x, y) => start_walk(s, dir, Some((m, x, y)), fresh),
        Step::Exit(m, x, y) => app.walk_to(&m, x, y),
        Step::WarpRefused(why) => match why.speaker {
            Some(who) => {
                let t = Talk::said_by(app, &who, why.text);
                app.queue.push(Mode::Talk(Box::new(t)));
            }
            None => app.show_lines(vec![why.text]),
        },
    }
}

fn start_walk(s: &mut super::Session, dir: Dir, then: Option<(String, i32, i32)>, fresh: bool) {
    let (dx, dy) = dir.delta();
    super::follow::advance(s, (s.g.x, s.g.y));
    s.walk = Some(Walk {
        from: (s.g.x, s.g.y),
        frame: 0,
        then,
        fresh,
        rush: 0,
        back: false,
    });
    s.g.x += dx;
    s.g.y += dy;
    s.g.steps += 1;
}

/// The direction key came up mid-step: the hero stops on the tile it stands on, at once.
/// Early in a step taken while the key was held, it goes back to the tile it left, so
/// letting go never adds a step; a tap, a step past half way or a step into a door ends.
/// Either way it takes at most a town step's frames.
pub fn let_go(s: &mut super::Session) {
    let frames = s.step_frames();
    let Some(w) = s.walk.as_mut() else {
        return;
    };
    if w.rush > 0 {
        return;
    }
    let mut left = frames.saturating_sub(w.frame);
    if !w.fresh && w.then.is_none() && w.frame * 2 < frames {
        let (dx, dy) = s.g.facing.delta();
        w.from = (s.g.x, s.g.y);
        s.g.x -= dx;
        s.g.y -= dy;
        s.g.steps -= 1;
        w.back = true;
        left = w.frame;
        w.frame = frames - left;
    }
    w.rush = left.div_ceil(super::PLACE_STEP_FRAMES).max(1);
    if w.back {
        super::follow::turn_back(s);
    }
}

pub fn tick(app: &mut App) -> Flow {
    let dark = app.darkness().is_some();
    let content = &app.ctx.content;
    let Some(s) = app.session.as_mut() else {
        return Flow::Close;
    };
    s.run_clock(content);
    // The banner counts its time once the scene is out of black.
    if let Some(b) = s.banner.as_mut()
        && !dark
    {
        b.age += 1;
        if b.age >= super::banner::BANNER_FRAMES {
            s.banner = None;
        }
    }
    let player = s.player_tiles();
    s.field.tick_npcs(&mut s.ui_rng, &player, content);
    let night = s.g.time.phase() == crate::game::DayPhase::Night;
    s.field
        .tick_animals(&mut s.ui_rng, &player, (s.g.x, s.g.y), night, content);
    let frames = s.step_frames();
    let Some(w) = s.walk.as_mut() else {
        return Flow::Stay;
    };
    w.frame += w.rush.max(1);
    if w.frame < frames {
        return Flow::Stay;
    }
    let then = w.then.take();
    let back = w.back;
    let from = w.from;
    s.walk = None;
    // Back on the tile it never left: nothing happens there again.
    if !back {
        after_step(app, then, from);
    }
    // Keep walking while a direction is held: a key pressed during the step, or the key
    // still down.
    let s = app.session.as_mut().unwrap();
    let next = s
        .queued
        .take()
        .map(|d| (d, true))
        .or_else(|| app.held_dir().map(|d| (d, false)));
    if let Some((d, fresh)) = next
        && app.queue.is_empty()
        && !app.closing()
    {
        try_move(app, d, fresh);
    }
    Flow::Stay
}

/// The step from `from` ended.
fn after_step(app: &mut App, then: Option<(String, i32, i32)>, from: (i32, i32)) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    s.g.mend_walking(content);
    if let Some((m, x, y)) = then {
        app.walk_to(&m, x, y);
        return;
    }
    // A patch set kept only while the party stood on it goes once they step off; a tent
    // moves once it is out of sight.
    if s.field.sets_held(&s.g, content) {
        s.field.refresh(&s.g, content);
    } else {
        s.field.move_tents(&s.g, content);
    }
    // Map triggers.
    let map = s.field.map_id.clone();
    let here = (s.g.x, s.g.y);
    let trig = content
        .map(&map)
        .def
        .triggers
        .iter()
        .find(|t| {
            t.at.contains(&here)
                && (t.repeat || !s.g.flags.contains(&trigger_flag(&map, &t.id)))
                && s.g.check_all(&t.when, content)
        })
        .cloned();
    if let Some(t) = trig {
        // Left in the middle, the game goes back to the step before.
        let before = (t.save_before || content.scene_walks(&t.scene)).then(|| {
            let mut was = s.g.clone();
            (was.x, was.y) = from;
            was.steps = was.steps.saturating_sub(1);
            was
        });
        if !t.repeat {
            s.g.flags.insert(trigger_flag(&map, &t.id));
        }
        s.queued = None;
        let talk = match before {
            Some(was) => Talk::scene_from(app, &t.scene, was),
            None => Talk::scene(app, &t.scene),
        };
        app.queue.push(Mode::Talk(Box::new(talk)));
        return;
    }
    let s = app.session.as_mut().unwrap();
    if let Some(enemies) = s.field.roll_encounter(&mut s.g, content) {
        s.queued = None;
        app.fight(enemies, None, None);
        return;
    }
    app.autosave(false);
}

/// Read a sign: something to examine plays its scene while its condition holds, and is
/// otherwise read like any sign (or, with nothing written, gives no answer at all).
fn read_sign(app: &mut App, sign: &crate::content::Sign) {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let scene = sign
        .scene
        .clone()
        .filter(|_| s.g.check_all(&sign.when, content));
    let before = sign.save_before.then(|| s.g.clone());
    match scene {
        Some(id) => {
            let talk = match before {
                Some(was) => Talk::scene_from(app, &id, was),
                None => Talk::scene(app, &id),
            };
            app.queue.push(Mode::Talk(Box::new(talk)));
        }
        None => app.show_lines(sign.text.clone()),
    }
}

/// Break a crate or barrel: it says so, gives what it held (or says it held nothing, or
/// plays its scene instead) and is gone from the map for good.
fn break_open(app: &mut App, chest: &crate::field::FieldChest) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let mut lines = vec![match chest.breaks {
        Some(crate::content::Breaks::Barrel) => tr("The barrel breaks.").to_string(),
        _ => tr("The crate breaks.").to_string(),
    }];
    let empty = chest.item.is_none() && chest.gold == 0;
    if empty && chest.scene.is_none() {
        lines.push(tr("There's nothing inside.").into());
    }
    let mut reqs =
        s.g.open_chest(&chest.id, chest.item.as_deref(), chest.gold, content)
            .unwrap_or_default();
    s.field.chests.retain(|c| c.id != chest.id);
    s.g.update_quests(content);
    lines.extend(s.take_messages());
    reqs.extend(chest.scene.clone().map(crate::game::Request::Scene));
    app.run_requests(reqs);
    app.show_lines(lines);
}

pub fn trigger_flag(map: &str, id: &str) -> String {
    format!("trigger:{map}:{id}")
}

/// Confirm on the map: whatever is in front of the party.
fn interact(app: &mut App) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let (dx, dy) = s.g.facing.delta();
    let (fx, fy) = (s.g.x + dx, s.g.y + dy);

    // Someone to talk to, also across a shop counter.
    let mut npc = s.field.npc_at(fx, fy);
    if npc.is_none()
        && s.field
            .tile(fx, fy)
            .is_some_and(|t| content.tile(t).counter)
    {
        npc = s.field.npc_at(fx + dx, fy + dy);
    }
    if let Some(i) = npc {
        if s.field.npcs[i].asleep {
            let name = content
                .npcs
                .get(&s.field.npcs[i].npc)
                .map_or("", |d| d.name.as_str());
            app.show_lines(vec![trf("{name} is fast asleep.", &[("name", name)])]);
            return;
        }
        let facing = s.g.facing.opposite();
        s.field.npcs[i].facing = facing;
        s.field.npcs[i].cooldown = 90;
        let id = s.field.npcs[i].npc.clone();
        if let Some(t) = Talk::npc(app, &id) {
            app.queue.push(Mode::Talk(Box::new(t)));
        }
        return;
    }

    // An animal turns to the party for a moment; there may be something to say about it.
    if let Some(i) = s.field.animal_at(fx, fy) {
        let a = &mut s.field.animals[i];
        if a.step_anim == 0 && a.flight.is_none() {
            a.facing = s.g.facing.opposite();
            a.react = crate::field::REACT_FRAMES;
            a.cooldown = a.cooldown.max(30);
        }
        let (id, start) = (&content.tile(a.tile).id, a.start);
        // What is written for an animal goes with it: the sign of the cell it started from.
        let map = content.map(&s.field.map_id);
        if let Some(sign) = map.def.signs.iter().find(|x| x.at == start).cloned() {
            read_sign(app, &sign);
        } else if let Some(lines) = content.examine.get(id) {
            app.show_lines(lines.clone());
        }
        return;
    }

    // A crate or barrel to break comes before any sign on its cell.
    if let Some(chest) = s.field.chest_at(fx, fy).filter(|c| c.breaks.is_some()) {
        let chest = chest.clone();
        break_open(app, &chest);
        return;
    }

    // Signs. The cell an animal started from says nothing once it has walked off: its sign
    // went with it.
    let map = content.map(&s.field.map_id);
    if let Some(sign) = map.def.signs.iter().find(|x| x.at == (fx, fy)).cloned() {
        if !s.field.animals.iter().any(|a| a.start == (fx, fy)) {
            read_sign(app, &sign);
        }
        return;
    }

    // Chests. Once found, a hidden one is just what it was hidden in.
    if let Some(chest) = s
        .field
        .chest_at(fx, fy)
        .filter(|c| !(c.hidden && s.g.chests.contains(&c.id)))
        .cloned()
    {
        if s.g.chests.contains(&chest.id) {
            app.show_lines(vec![tr("The chest is empty.").into()]);
            return;
        }
        let mut lines = Vec::new();
        if chest.hidden {
            lines.push(tr("You find something tucked away here!").to_string());
        } else {
            lines.push(tr("You open the chest.").to_string());
        }
        if chest.item.is_none() && chest.gold == 0 {
            lines.push(tr("It's empty.").into());
        }
        let reqs =
            s.g.open_chest(&chest.id, chest.item.as_deref(), chest.gold, content)
                .unwrap_or_default();
        s.g.update_quests(content);
        lines.extend(s.take_messages());
        app.run_requests(reqs);
        app.show_lines(lines);
        return;
    }

    // A lever: pulled, it sets its flag; pushed back, it clears it.
    if let Some(lever) = s.field.lever_at(content, fx, fy) {
        let on = s.g.flags.contains(&lever.flag);
        let lines = if on && lever.once {
            vec![tr("The lever will not move back.").to_string()]
        } else if !s.g.check_all(&lever.when, content) {
            if lever.blocked.is_empty() {
                vec![tr("The lever will not move.").to_string()]
            } else {
                lever.blocked.clone()
            }
        } else {
            let text = if on { &lever.text_off } else { &lever.text };
            let mut lines = if !text.is_empty() {
                text.clone()
            } else if on {
                vec![tr("You push the lever back.").to_string()]
            } else {
                vec![tr("You pull the lever.").to_string()]
            };
            if on {
                s.g.flags.remove(&lever.flag);
            } else {
                s.g.flags.insert(lever.flag.clone());
            }
            s.g.update_quests(content);
            s.field.refresh(&s.g, content);
            lines.extend(s.take_messages());
            lines
        };
        app.show_lines(lines);
        return;
    }

    // A hidden passage on a drawn map, while it can be found.
    if let Some(secret) = s.field.secret_at(content, fx, fy)
        && s.g.check_all(&secret.when, content)
        && s.g.flags.insert(found_flag(&s.field.map_id, &secret.id))
    {
        let mut lines = if secret.text.is_empty() {
            vec![
                tr("The cracked stone gives way under your hand.").to_string(),
                tr("A narrow passage opens in the wall!").to_string(),
            ]
        } else {
            secret.text.clone()
        };
        s.g.update_quests(content);
        s.field.refresh(&s.g, content);
        lines.extend(s.take_messages());
        app.show_lines(lines);
        return;
    }

    // A cracked wall on a generated floor.
    if let Some(f) = &s.field.floor
        && f.secret_wall == Some((fx, fy))
    {
        let flag = secret_flag(&s.field.map_id);
        if s.g.flags.insert(flag) {
            s.field.refresh(&s.g, content);
            app.show_lines(vec![
                tr("The cracked stone gives way under your hand.").into(),
                tr("A narrow passage opens in the wall!").into(),
            ]);
            return;
        }
    }

    // Last, what there is to say about this kind of tile, if anything.
    if let Some(lines) = s
        .field
        .tile(fx, fy)
        .and_then(|t| content.examine.get(&content.tile(t).id))
    {
        app.show_lines(lines.clone());
    }
}
