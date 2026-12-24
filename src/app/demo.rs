//! Scripted screens for screenshots and layout tests. They drive the real `App` with the
//! real content and render into a plain cell buffer, the same one the browser gets.

use super::{App, Ctx, Mode, menu, talk::Talk};
use crate::game::{Character, GameState};
use crate::input::Act;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

pub const SCREENS: [&str; 10] = [
    "title", "create", "village", "night", "dialogue", "field", "dungeon", "battle", "boss", "menu",
];

/// A mid-game party: the hero with every companion, some gear and items, a quest running.
pub fn demo_game(ctx: &Ctx) -> GameState {
    let c = &ctx.content;
    let class = c
        .classes
        .iter()
        .find(|k| k.id == "warrior")
        .unwrap_or(&c.classes[0]);
    let mut hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    // A new hero's look, as the creator starts it, with the second hair colour.
    hero.recolor = c.look(|part| usize::from(part == "hair"));
    let mut g = GameState::new(42, hero, c);
    let ids: Vec<String> = c.companions.keys().cloned().collect();
    for id in ids {
        g.recruit(&id, c);
    }
    g.award_xp(c.formulas.xp_for_level(6), c);
    for item in c
        .items
        .values()
        .filter(|i| i.kind == crate::content::ItemKind::Consumable)
        .take(4)
    {
        g.add_item(&item.id, 3);
    }
    g.gold = 340;
    // One the journal and the panel show.
    let mut shown = c.quests.keys().filter(|q| !c.quest_parked(q));
    if let Some(q) = shown
        .clone()
        .find(|q| *q == "fallen_crate")
        .or_else(|| shown.next())
    {
        g.start_quest(q, c);
    }
    for r in c.runes.iter().take(4) {
        g.runes.insert(r.id.clone());
    }
    g.time.advance_to_hour(10);
    // A test game goes straight into its battles, without the first battle's scene.
    g.flags.insert(super::FIRST_BATTLE_SEEN.to_string());
    g.messages.clear();
    g
}

/// The town the demo's village screens show.
const VILLAGE: &str = "thornwick";

fn first_map(ctx: &Ctx, kind: crate::content::MapKind) -> Option<String> {
    let mut maps: Vec<_> = ctx
        .content
        .maps
        .values()
        .filter(|m| m.def.kind == kind)
        .collect();
    // The village of the demo is Thornwick, while it is there: a bigger town with more people
    // later in the game does not take its place.
    if kind == crate::content::MapKind::Town && maps.iter().any(|m| m.def.id == VILLAGE) {
        return Some(VILLAGE.to_string());
    }
    // Otherwise generated floors first (dungeons), then, for a town, the one with the most people (the
    // village is where people are, not the largest island), then the largest map.
    let people = |m: &crate::content::MapData| match kind {
        crate::content::MapKind::Town => m.def.npcs.len(),
        _ => 0,
    };
    maps.sort_by_key(|m| {
        (
            m.def.generator.is_none(),
            std::cmp::Reverse(people(m)),
            std::cmp::Reverse(m.width * m.height),
            m.def.id.clone(),
        )
    });
    maps.first().map(|m| m.def.id.clone())
}

/// Put the party on a map where a screenshot has the most to show: the walkable tile whose
/// surroundings hold the most kinds of tile and the most people, nearest the middle on ties.
fn place(app: &mut App, map: &str) {
    let content = &app.ctx.content;
    let Some(s) = app.session.as_mut() else {
        return;
    };
    s.g.map = map.to_string();
    s.field = crate::field::Field::enter(map, &s.g, content);
    let f = &s.field;
    let (cx, cy) = (f.width / 2, f.height / 2);
    let (rx, ry) = (5, 4);
    let mut best = (s.g.x, s.g.y);
    let mut best_key = (i32::MIN, i32::MIN);
    for y in 0..f.height {
        for x in 0..f.width {
            if !f.walkable(x, y, content, &s.g) {
                continue;
            }
            let mut kinds = std::collections::BTreeSet::new();
            for ty in (y - ry)..=(y + ry) {
                for tx in (x - rx)..=(x + rx) {
                    if let Some(t) = f.tile(tx, ty) {
                        kinds.insert(t);
                    }
                }
            }
            let people = f
                .npcs
                .iter()
                .filter(|n| (n.x - x).abs() <= rx && (n.y - y).abs() <= ry)
                .count() as i32;
            let key = (
                kinds.len() as i32 + 2 * people,
                -((x - cx).abs() + (y - cy).abs()),
            );
            if key > best_key {
                best_key = key;
                best = (x, y);
            }
        }
    }
    s.g.x = best.0;
    s.g.y = best.1;
}

/// Build the app in the state a screen shows.
pub fn screen(ctx: Ctx, name: &str) -> App {
    let mut app = App::new(ctx);
    let ticks = |app: &mut App, n: u32| {
        for _ in 0..n {
            app.tick();
        }
    };
    match name {
        "title" => ticks(&mut app, 3),
        "create" => {
            let c = super::title::Create::new(&app);
            app.stack = vec![Mode::Create(Box::new(c))];
            let enter = crate::key::KeyEvent::from(crate::key::KeyCode::Enter);
            app.key(enter);
            app.press(Act::Confirm);
            app.press(Act::Down);
            ticks(&mut app, 20);
        }
        _ => {
            let g = demo_game(&app.ctx);
            app.begin(g, None);
            // Windows opened below go on top of the map, so the map must be on the stack.
            // (The game does this after the title's key handler; ticking with an empty stack
            // would end the game.)
            let q = std::mem::take(&mut app.queue);
            app.stack.extend(q);
            app.tick();
            let town = first_map(&app.ctx, crate::content::MapKind::Town);
            let field = first_map(&app.ctx, crate::content::MapKind::Overworld);
            let dungeon = first_map(&app.ctx, crate::content::MapKind::Dungeon);
            match name {
                "village" | "dialogue" => {
                    if let Some(m) = town {
                        place(&mut app, &m);
                    }
                    if name == "dialogue" {
                        let npc = app
                            .session
                            .as_ref()
                            .and_then(|s| s.field.npcs.first().map(|n| n.npc.clone()));
                        if let Some(n) = npc
                            && let Some(t) = Talk::npc(&mut app, &n)
                        {
                            app.stack.push(Mode::Talk(Box::new(t)));
                            // Let the typewriter finish the line.
                            ticks(&mut app, 90);
                        }
                    }
                }
                "night" => {
                    if let Some(m) = town {
                        place(&mut app, &m);
                    }
                    if let Some(s) = app.session.as_mut() {
                        s.g.time.advance_to_hour(22);
                    }
                }
                "field" => {
                    if let Some(m) = field {
                        place(&mut app, &m);
                    }
                }
                "dungeon" => {
                    if let Some(m) = dungeon {
                        place(&mut app, &m);
                    }
                }
                "battle" | "boss" => {
                    if let Some(m) = field {
                        place(&mut app, &m);
                    }
                    let enemies: Vec<String> = if name == "boss" {
                        app.ctx
                            .content
                            .enemies
                            .values()
                            .filter(|e| e.boss)
                            .max_by_key(|e| e.level)
                            .map(|e| vec![e.id.clone()])
                            .unwrap_or_default()
                    } else {
                        app.ctx
                            .content
                            .encounters
                            .values()
                            .flat_map(|t| t.groups.iter())
                            .max_by_key(|g| g.enemies.len())
                            .map(|g| g.enemies.clone())
                            .unwrap_or_default()
                    };
                    app.start_battle(enemies, None, None);
                    // Past the map going dark; with effects off the battle is queued.
                    while app.closing() {
                        app.tick();
                    }
                    let q = std::mem::take(&mut app.queue);
                    app.stack.extend(q);
                    ticks(&mut app, 30);
                    app.press(Act::Confirm);
                    ticks(&mut app, 2);
                }
                "menu" => {
                    if let Some(m) = town {
                        place(&mut app, &m);
                    }
                    let m = menu::Menu::main(&app);
                    app.stack.push(Mode::Menu(Box::new(m)));
                }
                _ => {}
            }
            ticks(&mut app, 3);
        }
    }
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app
}

/// Render the app into a buffer of the given size.
pub fn render(app: &App, width: u16, height: u16) -> Buffer {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    app.render(&mut buf, area);
    buf
}

/// The buffer as plain text, one line per row (for layout snapshots).
/// What a conversation on top says right now. On large screens the box draws its words as
/// an image, so they are not in the cells that `text` reads.
pub fn said(app: &App) -> String {
    match app.stack.last() {
        Some(Mode::Talk(t)) => t.page(),
        _ => String::new(),
    }
}

pub fn text(buf: &Buffer) -> String {
    let area = buf.area;
    let mut out = String::new();
    for y in 0..area.height {
        let mut line = String::new();
        for x in 0..area.width {
            line.push_str(buf[(x, y)].symbol());
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

/// The scripted walk: a loop around the village square.
const ROUTE: [(Act, u32); 4] = [
    (Act::Right, 6),
    (Act::Down, 3),
    (Act::Left, 6),
    (Act::Up, 3),
];

/// The village with the demo party, ready for `Walker`.
pub fn village(ctx: Ctx) -> App {
    screen(ctx, "village")
}

/// Holds a direction the way a keyboard does: a repeat every other frame, and the next
/// direction of the route after one tile's worth of frames.
#[derive(Default)]
pub struct Walker {
    frame: u32,
}

impl Walker {
    /// Feed this frame's input and advance the game by one frame.
    pub fn step(&mut self, app: &mut App) {
        let pace = app
            .session
            .as_ref()
            .expect("the walk needs a game")
            .step_frames();
        let tile = (self.frame / pace) as usize;
        let mut k = tile;
        let act = ROUTE
            .iter()
            .cycle()
            .find_map(|(a, n)| {
                if k < *n as usize {
                    Some(*a)
                } else {
                    k -= *n as usize;
                    None
                }
            })
            .unwrap_or(Act::Right);
        if self.frame.is_multiple_of(2) {
            app.press(act);
        }
        self.frame += 1;
        app.tick();
    }
}
