//! Walking around: steps with a short animation, talking, opening chests, reading signs,
//! finding secret walls, map triggers, warps and random encounters.

use super::{App, Card, CardKind, Flow, Mode, STEP_FRAMES, Walk, menu, talk::Talk};
use crate::content::MapKind;
use crate::field::{Step, secret_flag};
use crate::game::Dir;
use crate::input::Act;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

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
    // With key releases reported, the held key drives walking; its repeats would only queue
    // steps that outlast the key.
    if dir.is_some() && app.releases && key.kind == KeyEventKind::Repeat {
        return Flow::Stay;
    }
    if let Some(d) = dir {
        let s = app.session.as_mut().unwrap();
        if s.walk.is_some() {
            s.queued = Some(d);
        } else {
            try_move(app, d);
        }
        return Flow::Stay;
    }
    if app.session.as_ref().unwrap().walk.is_some() {
        return Flow::Stay;
    }
    let page = match act {
        Some(Act::Confirm) => {
            interact(app);
            return Flow::Stay;
        }
        Some(Act::Menu | Act::Cancel) => Some(menu::Page::Main),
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
        _ => None,
    };
    if let Some(p) = page {
        app.queue
            .push(Mode::Menu(Box::new(menu::Menu::open(app, p))));
        return Flow::Stay;
    }
    // Zoom without a menu trip.
    if let KeyCode::Char(c @ ('+' | '-')) = key.code {
        let mut s = app.ctx.settings.clone();
        s.zoom = if c == '+' { "large" } else { "compact" }.into();
        app.ctx.set_settings(s);
    }
    Flow::Stay
}

pub fn help_card(app: &App) -> Card {
    let k = &app.ctx.keys;
    let row = |a: Act, what: &str| format!("{:<10} {what}", k.label(a));
    Card::new(
        CardKind::Help,
        "Keys",
        vec![
            "Arrows or WASD  walk".into(),
            row(Act::Confirm, "talk, open, confirm"),
            row(Act::Cancel, "back"),
            row(Act::Menu, "menu"),
            row(Act::Inventory, "items"),
            row(Act::Character, "status"),
            row(Act::Party, "formation"),
            row(Act::Map, "map"),
            row(Act::Journal, "quests"),
            row(Act::Codex, "codex"),
            row(Act::Bestiary, "bestiary"),
            row(Act::Save, "save"),
            "+ / -      zoom".into(),
            "Ctrl+C     save and quit".into(),
        ],
    )
}

fn try_move(app: &mut App, dir: Dir) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    s.g.facing = dir;
    match s.field.step(&s.g, dir, content) {
        Step::Blocked => {}
        Step::Moved => start_walk(s, dir, None),
        Step::Warp(m, x, y) => start_walk(s, dir, Some((m, x, y))),
        Step::Exit(m, x, y) => app.warp(&m, x, y),
        Step::WarpRefused(text) => app.show_lines(vec![text]),
    }
}

fn start_walk(s: &mut super::Session, dir: Dir, then: Option<(String, i32, i32)>) {
    let (dx, dy) = dir.delta();
    s.walk = Some(Walk {
        from: (s.g.x, s.g.y),
        frame: 0,
        then,
    });
    s.g.x += dx;
    s.g.y += dy;
    s.g.steps += 1;
}

pub fn tick(app: &mut App) -> Flow {
    let content = &app.ctx.content;
    let Some(s) = app.session.as_mut() else {
        return Flow::Close;
    };
    let player = (s.g.x, s.g.y);
    s.field.tick_npcs(&mut s.ui_rng, player, content);
    let Some(w) = s.walk.as_mut() else {
        return Flow::Stay;
    };
    w.frame += 1;
    if w.frame < STEP_FRAMES {
        return Flow::Stay;
    }
    let then = w.then.take();
    s.walk = None;
    after_step(app, then);
    // Keep walking while a direction is held: a key pressed during the step, or the key
    // still down when the terminal reports releases.
    let s = app.session.as_mut().unwrap();
    let next = s.queued.take().or_else(|| app.held_dir());
    if let Some(d) = next
        && app.queue.is_empty()
    {
        try_move(app, d);
    }
    Flow::Stay
}

fn after_step(app: &mut App, then: Option<(String, i32, i32)>) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let minutes = if s.field.kind == MapKind::Overworld {
        4
    } else {
        1
    };
    s.g.time.advance(minutes);
    if let Some((m, x, y)) = then {
        app.warp(&m, x, y);
        return;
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
        if !t.repeat {
            s.g.flags.insert(trigger_flag(&map, &t.id));
        }
        s.queued = None;
        let talk = Talk::scene(app, &t.scene);
        app.queue.push(Mode::Talk(Box::new(talk)));
        return;
    }
    let s = app.session.as_mut().unwrap();
    if let Some(enemies) = s.field.roll_encounter(&mut s.g, content) {
        s.queued = None;
        app.start_battle(enemies, None, None);
        return;
    }
    app.autosave(false);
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
        let facing = s.g.facing.opposite();
        s.field.npcs[i].facing = facing;
        s.field.npcs[i].cooldown = 90;
        let id = s.field.npcs[i].npc.clone();
        if let Some(t) = Talk::npc(app, &id) {
            app.queue.push(Mode::Talk(Box::new(t)));
        }
        return;
    }

    // Signs.
    let map = content.map(&s.field.map_id);
    if let Some(sign) = map.def.signs.iter().find(|x| x.at == (fx, fy)) {
        // Something to examine plays its scene while its condition holds, and is otherwise
        // read like any sign (or, with nothing written, gives no answer at all).
        let scene = sign
            .scene
            .clone()
            .filter(|_| s.g.check_all(&sign.when, content));
        let lines = sign.text.clone();
        match scene {
            Some(id) => {
                let talk = Talk::scene(app, &id);
                app.queue.push(Mode::Talk(Box::new(talk)));
            }
            None => app.show_lines(lines),
        }
        return;
    }

    // Chests.
    if let Some(chest) = s.field.chest_at(fx, fy).cloned() {
        if s.g.chests.contains(&chest.id) {
            if !chest.hidden {
                app.show_lines(vec!["The chest is empty.".into()]);
            }
            return;
        }
        let mut lines = Vec::new();
        if chest.hidden {
            lines.push("You find something tucked away here!".to_string());
        } else {
            lines.push("You open the chest.".to_string());
        }
        if chest.item.is_none() && chest.gold == 0 {
            lines.push("It's empty.".into());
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

    // A cracked wall on a generated floor.
    if let Some(f) = &s.field.floor
        && f.secret_wall == Some((fx, fy))
    {
        let flag = secret_flag(&s.field.map_id);
        if s.g.flags.insert(flag) {
            s.field.refresh(&s.g, content);
            app.show_lines(vec![
                "The cracked stone gives way under your hand.".into(),
                "A narrow passage opens in the wall!".into(),
            ]);
        }
    }
}
