//! What must hold around the turns of chapter 1: the only way east goes through the scene that
//! ends the chapter, Mira comes out of the Keeper's hall as she went in, nobody has coins
//! before the pouch, and the morning on the island gives nothing away before the kitchen.

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::assets::Assets;
use code2quest::content::script::{Action, Cond, parse_action, parse_cond};
use code2quest::content::{Content, Node};
use code2quest::field::{Field, Step};
use code2quest::game::{Character, Dir, GameState};
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::lang::Lang;
use code2quest::render::Art;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Cell = (i32, i32);

/// The cell at the far end of the Drownway where the chapter ends.
const FAR_BANK: Cell = (184, 96);
/// Where the party stands in the Vale as it comes out of Thornwick.
const TOWN_GATE: Cell = (66, 77);

fn content(lang: Lang) -> Content {
    let assets = Assets::embedded();
    let art = Art::load(&assets).expect("art loads");
    Content::load_lang(&assets, &art, lang).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

/// A new game with these flags set.
fn with_flags(c: &Content, flags: &[&str]) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.flags.extend(flags.iter().map(|f| f.to_string()));
    g
}

/// Every map the party gets to on foot from `from`, through any door and off any edge that
/// opens for it, without ever standing on the cells in `avoid`. Scenes do not play: only the
/// ground and the conditions of the doors hold it back.
fn maps_on_foot(
    c: &Content,
    g: &GameState,
    from: (&str, Cell),
    avoid: &[(&str, Cell)],
) -> BTreeSet<String> {
    let mut seen: BTreeMap<String, BTreeSet<Cell>> = BTreeMap::new();
    let mut arrivals = VecDeque::from([(from.0.to_string(), from.1)]);
    while let Some((map, at)) = arrivals.pop_front() {
        let walked = seen.entry(map.clone()).or_default();
        if !walked.insert(at) {
            continue;
        }
        let mut g = g.clone();
        g.map = map.clone();
        let field = Field::enter(&map, &g, c);
        let mut cells = VecDeque::from([at]);
        while let Some((x, y)) = cells.pop_front() {
            for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let (dx, dy) = dir.delta();
                let n = (x + dx, y + dy);
                if avoid.contains(&(map.as_str(), n)) {
                    continue;
                }
                (g.x, g.y) = (x, y);
                if let Step::Warp(to, x, y) | Step::Exit(to, x, y) = field.step(&g, dir, c) {
                    arrivals.push_back((to, (x, y)));
                }
                if c.walk_at(|x, y| field.tile(x, y), n.0, n.1) && walked.insert(n) {
                    cells.push_back(n);
                }
            }
        }
    }
    seen.into_keys().collect()
}

/// Once Nilo has been seen nobody turns the hero back on the bridge any more. Whoever walks
/// east then steps on the far bank, where the chapter ends: there is no way to Reedholm around
/// that cell, neither across the Vale nor through any other map, and the scene is there to play.
#[test]
fn nobody_gets_to_reedholm_without_ending_the_chapter() {
    let c = content(Lang::En);
    let mut g = with_flags(&c, &["night_passed", "keeper_down", "nilo_met_after"]);
    g.recruit("mira", &c);

    let from = ("vale", TOWN_GATE);
    let open = maps_on_foot(&c, &g, from, &[]);
    assert!(open.contains("reedholm"), "the road east is shut: {open:?}");
    let around = maps_on_foot(&c, &g, from, &[("vale", FAR_BANK)]);
    assert!(
        !around.contains("reedholm"),
        "Reedholm is reached around {FAR_BANK:?}, where the chapter ends"
    );
    assert!(around.contains("thornwick") && around.contains("coast"));

    let triggers = &c.map("vale").def.triggers;
    let first = triggers
        .iter()
        .find(|t| t.at.contains(&FAR_BANK) && g.check_all(&t.when, &c));
    let first = first.unwrap_or_else(|| panic!("nothing plays on {FAR_BANK:?}"));
    assert_eq!(first.scene, "leaving");
    assert!(first.repeat, "it plays until the chapter is over");
    let ends = c.scenes["leaving"].nodes.values();
    assert!(
        ends.flat_map(|n| &n.actions)
            .any(|a| a == "set:thornwick_done"),
        "the scene ends the chapter"
    );
}

struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Confirm through whatever is on the screen, battles included, until the map has the player.
fn settle(app: &mut App) {
    for turn in 0..4000 {
        let walking = app.session.as_ref().is_some_and(|s| s.walk.is_some());
        match app.stack.last() {
            Some(Mode::Explore) if !walking && !app.closing() && app.queue.is_empty() => return,
            Some(Mode::Explore) => {}
            // The opening asks for the hero: every default, with a real Enter for the name.
            Some(Mode::Create(_)) => app.key(KeyEvent::from(KeyCode::Enter)),
            // The Keeper steals commands, Fight among them: now and then Defend, the fourth.
            Some(Mode::Battle(_)) if turn % 10 == 9 => {
                for _ in 0..3 {
                    app.press(Act::Down);
                }
                app.press(Act::Confirm);
            }
            _ => app.press(Act::Confirm),
        }
        for _ in 0..4 {
            app.tick();
        }
    }
    panic!("the game never handed control back");
}

fn play(app: &mut App, scene: &str) {
    let talk = Talk::scene(app, scene);
    app.queue.push(Mode::Talk(Box::new(talk)));
    for _ in 0..2 {
        app.tick();
    }
    settle(app);
}

/// Mira joins at level 4 with her knife and her jerkin. Whatever she has become by the time
/// she and the hero face the Keeper, she still is afterwards: the same gear on her, no level
/// and no experience lost, and a place at the hero's side.
#[test]
fn mira_keeps_her_level_and_gear_after_the_keeper() {
    let dir = TempDir::new("after-mira");
    let mut app = App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"));
    app.press(Act::Confirm);
    settle(&mut app);
    {
        let content = &app.ctx.content;
        let g = &mut app.session.as_mut().unwrap().g;
        for f in ["wolves_done", "night_passed", "asked_home", "grotto_known"] {
            g.flags.insert(f.into());
        }
        g.recruit("mira", content);
        let mira = g.member("mira").expect("Mira joins");
        assert_eq!((mira.class.as_str(), mira.level), ("thief", 4));
        let worn: BTreeSet<&str> = mira.equipment.items().collect();
        assert_eq!(worn, BTreeSet::from(["copper_dagger", "leather_jerkin"]));

        // The fight is not on trial here: strong enough to win by pressing Confirm.
        g.award_xp(500_000, content);
        g.apply_all(&["heal".to_string()], content);
        g.repel_steps = 100_000;
        g.add_item("shell_nilo", 1);
        // Something she did not come with, to tell her own gear from a fresh start.
        let mira = g.party.iter_mut().find(|m| m.id == "mira").unwrap();
        let slot = content.item("wool_hood").slot.expect("a hood is worn");
        mira.equipment.set(slot, Some("wool_hood".into()));
    }
    let (x, y) = {
        let warps = &app.ctx.content.map("grotto").def.warps;
        let w = warps.iter().find(|w| w.to == "grotto_lair");
        w.expect("the cave leads to the hall").pos
    };
    app.warp("grotto_lair", x, y);
    settle(&mut app);
    let before = app.session.as_ref().unwrap().g.member("mira").cloned();
    let before = before.expect("Mira is in the hall");

    play(&mut app, "keeper");
    let g = &app.session.as_ref().unwrap().g;
    for f in ["keeper_beaten", "keeper_down"] {
        assert!(g.flags.contains(f), "{f} after the fight");
    }
    let after = g.member("mira").expect("Mira stays with the hero");
    assert!(g.active.iter().any(|m| m == "mira"), "not in the reserve");
    assert_eq!(after.equipment, before.equipment, "her gear");
    assert!(after.level >= before.level, "her level");
    assert!(after.xp >= before.xp, "her experience");
    assert_eq!(after.class, before.class);
}

/// What is known of a condition for a party without a pouch, or with one: `None` is anything
/// the story may have settled either way. `flags` are the ones a party can have set without
/// ever holding a pouch, and `settable` all those that some line of the story sets.
struct Purse<'a> {
    pouch: bool,
    flags: &'a BTreeSet<String>,
    settable: &'a BTreeSet<String>,
}

impl Purse<'_> {
    fn cond(&self, c: &Cond) -> Option<bool> {
        match c {
            Cond::Item(i, _) if i == "coin_pouch" => Some(self.pouch),
            Cond::Flag(f) if !self.pouch && self.settable.contains(f) => {
                (!self.flags.contains(f)).then_some(false)
            }
            Cond::Not(c) => self.cond(c).map(|b| !b),
            Cond::Any(need, list) => {
                let known: Vec<Option<bool>> = list.iter().map(|c| self.cond(c)).collect();
                let sure = known.iter().filter(|k| **k == Some(true)).count();
                let may = known.iter().filter(|k| **k != Some(false)).count();
                match () {
                    _ if sure >= *need => Some(true),
                    _ if may < *need => Some(false),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn all(&self, when: &[String]) -> Option<bool> {
        let known: Vec<Option<bool>> = when
            .iter()
            .map(|w| self.cond(&parse_cond(w).unwrap()))
            .collect();
        if known.contains(&Some(false)) {
            Some(false)
        } else if known.iter().all(|k| *k == Some(true)) {
            Some(true)
        } else {
            None
        }
    }
}

/// Whether an action puts coins in the hero's hands, or opens a counter where things are sold.
fn pays(c: &Content, a: &Action) -> bool {
    match a {
        Action::Gold(n) => *n > 0,
        Action::Shop(_) => true,
        Action::QuestDone(q) => c.quests[q].reward.gold > 0,
        _ => false,
    }
}

/// Where a talk may begin for a party without a pouch: the first entry that is sure to hold
/// hides the ones after it.
fn openings<'a>(
    purse: &Purse,
    entries: impl Iterator<Item = (&'a [String], &'a str)>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (when, node) in entries {
        match purse.all(when) {
            Some(false) => {}
            Some(true) => {
                out.push(node.to_string());
                break;
            }
            None => out.push(node.to_string()),
        }
    }
    out
}

/// Every path of a talk from these openings, for a party that begins it without a pouch.
/// Returns the actions that pay before it has one, and the flags set by the talks that end
/// without one (nothing saves the game in the middle of a talk).
fn talk_without_pouch(
    c: &Content,
    nodes: &BTreeMap<String, Node>,
    from: Vec<String>,
    flags: &BTreeSet<String>,
    settable: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut paid, mut set) = (BTreeSet::new(), BTreeSet::new());
    let mut seen = BTreeSet::new();
    let mut open: Vec<(Option<String>, bool, BTreeSet<String>)> = from
        .into_iter()
        .map(|n| (Some(n), false, BTreeSet::new()))
        .collect();
    while let Some((at, pouch, mine)) = open.pop() {
        if !seen.insert((at.clone(), pouch, mine.clone())) {
            continue;
        }
        let Some(at) = at else {
            if !pouch {
                set.extend(mine);
            }
            continue;
        };
        let flags: BTreeSet<String> = flags.union(&mine).cloned().collect();
        let purse = |pouch| Purse {
            pouch,
            flags: &flags,
            settable,
        };
        let mut act = |list: &[String], mut pouch: bool| {
            let mut mine = mine.clone();
            for a in list {
                let parsed = parse_action(a).unwrap();
                match &parsed {
                    Action::Give(i, _) if i == "coin_pouch" => pouch = true,
                    Action::Set(f) | Action::SetFor(f, _) => {
                        mine.insert(f.clone());
                    }
                    Action::Battle {
                        win_flag: Some(f), ..
                    } => {
                        mine.insert(f.clone());
                    }
                    _ if !pouch && pays(c, &parsed) => {
                        paid.insert(format!("{at}: {a}"));
                    }
                    _ => {}
                }
            }
            (pouch, mine)
        };
        let n = &nodes[&at];
        let holds = purse(pouch).all(&n.when);
        if holds != Some(true) {
            open.push((n.go.clone(), pouch, mine.clone()));
        }
        if holds == Some(false) {
            continue;
        }
        let (pouch, after) = act(&n.actions, pouch);
        let mut shown = false;
        for ch in &n.choices {
            let holds = purse(pouch).all(&ch.when);
            if holds != Some(false) {
                let (pouch, mut mine) = act(&ch.actions, pouch);
                mine.extend(after.clone());
                open.push((ch.go.clone(), pouch, mine));
            }
            shown |= holds == Some(true);
        }
        if !shown {
            open.push((n.go.clone(), pouch, after));
        }
    }
    (paid, set)
}

/// Who pays a party that has no pouch, and with which line: each person and each scene of the
/// story. The flags such a party can have grow with every talk, until no more come.
fn paid_without_pouch(c: &Content) -> BTreeMap<String, BTreeSet<String>> {
    let nodes = || {
        let people = c.npcs.values().flat_map(|n| n.nodes.values());
        people.chain(c.scenes.values().flat_map(|s| s.nodes.values()))
    };
    let settable: BTreeSet<String> = nodes()
        .flat_map(|n| {
            let chosen = n.choices.iter().flat_map(|ch| &ch.actions);
            n.actions.iter().chain(chosen)
        })
        .filter_map(|a| match parse_action(a).unwrap() {
            Action::Set(f) | Action::SetFor(f, _) => Some(f),
            Action::Battle { win_flag, .. } => win_flag,
            _ => None,
        })
        .collect();
    let mut flags = BTreeSet::new();
    loop {
        let mut paid = BTreeMap::new();
        let mut more = flags.clone();
        let purse = Purse {
            pouch: false,
            flags: &flags,
            settable: &settable,
        };
        let mut hear = |who: String, nodes: &BTreeMap<String, Node>, from: Vec<String>| {
            let (pay, set) = talk_without_pouch(c, nodes, from, &flags, &settable);
            more.extend(set);
            if !pay.is_empty() {
                paid.insert(who, pay);
            }
        };
        for (id, n) in c.npcs.iter().filter(|(_, n)| !n.parked) {
            let talk = n.talk.iter().map(|t| (&t.when[..], t.node.as_str()));
            hear(format!("npc {id}"), &n.nodes, openings(&purse, talk));
        }
        for (id, s) in &c.scenes {
            let from = match &s.start {
                Some(start) => vec![start.clone()],
                None => {
                    let talk = s.talk.iter().map(|t| (&t.when[..], t.node.as_str()));
                    openings(&purse, talk)
                }
            };
            hear(format!("scene {id}"), &s.nodes, from);
        }
        if more == flags {
            return paid;
        }
        flags = more;
    }
}

/// Everywhere the party can go on the mainland before the chapter is over: on the first day,
/// at the Ebb and once the Keeper is down.
fn maps_of_the_chapter(c: &Content) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for flags in [
        &[][..],
        &["wolves_done", "night_passed", "grotto_known"],
        &["wolves_done", "night_passed", "grotto_known", "keeper_down"],
        &[
            "wolves_done",
            "night_passed",
            "keeper_down",
            "nilo_met_after",
        ],
    ] {
        let mut g = with_flags(c, flags);
        if flags.contains(&"night_passed") {
            g.recruit("mira", c);
        }
        let from = ("vale", TOWN_GATE);
        out.extend(maps_on_foot(c, &g, from, &[("vale", FAR_BANK)]));
    }
    out
}

/// The people and the scenes of these maps who pay a party without a pouch.
fn paid_on(c: &Content, maps: &BTreeSet<String>) -> BTreeMap<String, BTreeSet<String>> {
    let mut here = BTreeSet::new();
    for m in maps {
        let d = &c.map(m).def;
        here.extend(d.npcs.iter().map(|n| format!("npc {}", n.npc)));
        let signs = d.signs.iter().filter_map(|s| s.scene.as_ref());
        let scenes = signs.chain(d.triggers.iter().map(|t| &t.scene));
        here.extend(scenes.map(|s| format!("scene {s}")));
    }
    // What key items play goes with the party anywhere.
    let uses = c.items.values().filter_map(|i| i.use_effect.as_ref());
    let items = uses.filter_map(|u| u.scene.as_ref());
    here.extend(items.map(|s| format!("scene {s}")));
    let mut paid = paid_without_pouch(c);
    paid.retain(|who, _| here.contains(who));
    paid
}

/// Until Skrimpa hands over the pouch the hero gets no coins in the chapter, whatever the order
/// of the visits: no chest holds any, no counter opens to sell at, nobody pays. (What monsters
/// leave waits for the pouch too: tests/play.rs.)
#[test]
fn there_are_no_coins_before_the_pouch() {
    let mut c = content(Lang::En);
    let maps = maps_of_the_chapter(&c);
    for m in [
        "thornwick",
        "shop",
        "ada_house",
        "aldren_house",
        "coast",
        "grotto",
    ] {
        assert!(maps.contains(m), "{m} is part of the chapter: {maps:?}");
    }
    assert!(!maps.contains("reedholm") && !maps.contains("warren"));
    for m in &maps {
        for chest in &c.map(m).def.chests {
            assert_eq!(chest.gold, 0, "{m}: {} has coins", chest.id);
        }
    }
    let paid = paid_on(&c, &maps);
    assert!(paid.is_empty(), "coins without a pouch: {paid:#?}");

    // The smith's counter, open to anyone, is found.
    let smith = c.npcs.get_mut("grunk").unwrap();
    for n in smith.nodes.values_mut() {
        n.choices.iter_mut().for_each(|ch| ch.when.clear());
    }
    let paid = paid_on(&c, &maps);
    assert_eq!(paid.keys().collect::<Vec<_>>(), ["npc grunk"], "{paid:#?}");
}

/// Whoever has never been to Skrimpa's gets the pouch there on the third day, once Nilo has been
/// seen and before the road east, at any time of the day or the night: the shop is open, she is
/// behind her counter, and the pouch comes before anything else. A game that already had coins
/// keeps them.
#[test]
fn skrimpa_gives_the_pouch_at_any_hour_before_the_road_east() {
    let dir = TempDir::new("after-pouch");
    let mut app = App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"));
    app.press(Act::Confirm);
    settle(&mut app);
    for (hour, coins) in [(6, 0), (12, 0), (18, 0), (23, 0), (23, 40)] {
        let case = format!("at {hour}, with {coins} coins");
        let door = {
            let content = &app.ctx.content;
            let g = &mut app.session.as_mut().unwrap().g;
            for f in [
                "wolves_done",
                "night_passed",
                "keeper_down",
                "nilo_met_after",
            ] {
                g.flags.insert(f.into());
            }
            g.flags.remove("skrimpa_prima_1");
            g.take_item("coin_pouch", 1);
            g.recruit("mira", content);
            g.gold = coins;
            g.time.advance_to_hour(hour);
            assert_eq!(g.time.hour(), hour);
            let maps = maps_on_foot(content, g, ("vale", TOWN_GATE), &[]);
            assert!(maps.contains("shop"), "{case}: the shop is shut");
            let warps = &content.map("thornwick").def.warps;
            warps.iter().find(|w| w.to == "shop").expect("a door").pos
        };
        app.warp("shop", door.0, door.1);
        settle(&mut app);
        let here = &app.session.as_ref().unwrap().field.npcs;
        assert!(
            here.iter().any(|n| n.npc == "skrimpa"),
            "{case}: no Skrimpa"
        );
        let talk = Talk::npc(&mut app, "skrimpa").expect("she talks");
        app.queue.push(Mode::Talk(Box::new(talk)));
        for _ in 0..2 {
            app.tick();
        }
        settle(&mut app);
        let g = &app.session.as_ref().unwrap().g;
        assert_eq!(g.count("coin_pouch"), 1, "{case}: no pouch");
        assert_eq!(g.gold, coins, "{case}: the coins change");
    }
}

/// The first time the hero comes back to Skrimpa's with a shell she offers to buy it at once.
/// Her goods are on that menu too, whether the bag holds one shell or more.
#[test]
fn skrimpa_shows_her_goods_when_she_asks_for_the_shells() {
    let menus = [
        (Lang::En, "Show me your goods."),
        (Lang::It, "Fammi vedere la merce"),
    ];
    for (lang, goods) in menus {
        for shells in [&["shell_3"][..], &["shell_3", "shell_5"]] {
            let case = format!("{lang:?}, {shells:?}");
            let dir = TempDir::new("after-goods");
            let mut app = App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"));
            if lang == Lang::It {
                let mut settings = app.ctx.settings.clone();
                settings.language = "it".into();
                app.set_settings(settings);
            }
            app.press(Act::Confirm);
            settle(&mut app);
            let g = &mut app.session.as_mut().unwrap().g;
            g.flags.insert("skrimpa_prima_1".into());
            g.add_item("coin_pouch", 1);
            for shell in shells {
                g.add_item(shell, 1);
            }
            let talk = Talk::npc(&mut app, "skrimpa").expect("she talks");
            app.queue.push(Mode::Talk(Box::new(talk)));
            // Read on to the menu: her goods are its last line.
            for turn in 0.. {
                assert!(turn < 200, "{case}: her goods are not on the menu");
                for _ in 0..4 {
                    app.tick();
                }
                if demo::text(&demo::render(&app, 120, 40)).contains(goods) {
                    break;
                }
                app.press(Act::Confirm);
            }
            app.press(Act::Up);
            app.press(Act::Confirm);
            for _ in 0..20 {
                app.tick();
            }
            assert!(
                matches!(app.stack.last(), Some(Mode::Shop(_))),
                "{case}: the shop does not open"
            );
            let g = &app.session.as_ref().unwrap().g;
            assert!(shells.iter().all(|s| g.count(s) == 1), "{case}: sold");
        }
    }
}

/// The board by the Warren tells of the goblins only once the way in is open: until the chapter
/// ends it says that the entrance has caved in.
#[test]
fn the_board_by_the_warren_sends_nobody_there_while_it_is_shut() {
    const BOARD: Cell = (81, 147);
    let dir = TempDir::new("after-board");
    let mut app = App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"));
    app.press(Act::Confirm);
    settle(&mut app);
    for (over, says, hides) in [
        (false, "The entrance has caved in", "GOBLINS BELOW"),
        (true, "GOBLINS BELOW", "caved in"),
    ] {
        let g = &mut app.session.as_mut().unwrap().g;
        g.repel_steps = 100_000;
        if over {
            g.flags.insert("thornwick_done".into());
        }
        app.warp("vale", BOARD.0, BOARD.1 + 1);
        settle(&mut app);
        app.session.as_mut().unwrap().g.facing = Dir::Up;
        let said = step_and_read(&mut app, Act::Confirm);
        assert!(said.contains(says) && !said.contains(hides), "{said}");
    }
}

/// Press a direction for one step, and return everything said until the map is back.
fn step_and_read(app: &mut App, act: Act) -> String {
    let mut said = String::new();
    app.press(act);
    for _ in 0..2000 {
        for _ in 0..8 {
            app.tick();
        }
        let walking = app.session.as_ref().is_some_and(|s| s.walk.is_some());
        match app.stack.last() {
            Some(Mode::Explore) if !walking && !app.closing() && app.queue.is_empty() => {
                return said;
            }
            Some(Mode::Explore) => {}
            _ => {
                said.push_str(&demo::said(app));
                said.push('\n');
                app.press(Act::Confirm);
            }
        }
    }
    panic!("the game never handed control back");
}

/// On the bridge of the Drownway Mira first wants to see Nilo. Then she turns back whoever has
/// no pouch, as often as they try, and the chapter goes on. With the pouch she says nothing
/// there, and the road leads to the scene that ends the chapter.
#[test]
fn mira_turns_back_a_party_without_the_pouch() {
    const NILO: &str = "I want to see Nilo.";
    const POUCH: &str = "To Skrimpa's.";
    let west: Cell = (180, 96);
    let dir = TempDir::new("after-bridge");
    let mut app = App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"));
    app.press(Act::Confirm);
    settle(&mut app);
    {
        let content = &app.ctx.content;
        let g = &mut app.session.as_mut().unwrap().g;
        for f in ["wolves_done", "night_passed", "keeper_down"] {
            g.flags.insert(f.into());
        }
        g.recruit("mira", content);
        g.repel_steps = 100_000;
    }
    app.warp("vale", west.0, west.1);
    settle(&mut app);
    let at = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        (g.map.clone(), (g.x, g.y))
    };
    let back = ("vale".to_string(), west);

    let said = step_and_read(&mut app, Act::Right);
    assert!(said.contains(NILO) && !said.contains(POUCH), "{said}");
    assert_eq!(at(&app), back);

    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("nilo_met_after".into());
    for _ in 0..2 {
        let said = step_and_read(&mut app, Act::Right);
        assert!(said.contains(POUCH) && !said.contains(NILO), "{said}");
        assert_eq!(at(&app), back);
    }
    let g = &mut app.session.as_mut().unwrap().g;
    assert!(!g.flags.contains("thornwick_done"));

    g.add_item("coin_pouch", 1);
    for x in west.0 + 1..FAR_BANK.0 {
        let said = step_and_read(&mut app, Act::Right);
        assert_eq!(said, "", "nothing to say at {x}");
        assert_eq!(at(&app), ("vale".to_string(), (x, west.1)));
    }
    step_and_read(&mut app, Act::Right);
    let g = &app.session.as_ref().unwrap().g;
    assert!(g.flags.contains("thornwick_done"), "the chapter ends");
}

/// Everything there is to read on these maps for a party in this state: signs, and the scenes
/// of signs and triggers, on every path, except the triggers that play `but`.
fn to_read(c: &Content, g: &GameState, maps: &BTreeSet<String>, but: &str) -> Vec<String> {
    let mut out = Vec::new();
    for m in maps {
        let d = &c.map(m).def;
        let mut scenes = Vec::new();
        for s in &d.signs {
            match &s.scene {
                Some(id) if g.check_all(&s.when, c) => scenes.push(id),
                _ => out.extend(s.text.iter().cloned()),
            }
        }
        let live = d.triggers.iter().filter(|t| g.check_all(&t.when, c));
        scenes.extend(live.map(|t| &t.scene).filter(|s| *s != but));
        for id in scenes {
            let s = &c.scenes[id];
            let Some(start) = s.opening(|when| g.check_all(when, c)) else {
                continue;
            };
            let mut seen = BTreeSet::new();
            let mut open = vec![start.to_string()];
            while let Some(at) = open.pop() {
                if !seen.insert(at.clone()) {
                    continue;
                }
                let n = &s.nodes[&at];
                open.extend(n.go.clone());
                if g.check_all(&n.when, c) {
                    out.extend(n.say.iter().flatten().cloned());
                    open.extend(n.choices.iter().filter_map(|ch| ch.go.clone()));
                }
            }
        }
    }
    out
}

/// Whether a text gives away that the family is dead.
fn tells(text: &str) -> bool {
    const WORDS: [&str; 16] = [
        "dead", "died", "blood", "body", "bodies", "corpse", "kill", "murder", "mort", "morì",
        "sangue", "corpo", "corpi", "cadaver", "uccis", "ammazz",
    ];
    let text = text.to_lowercase();
    let mut words = text.split(|ch: char| !ch.is_alphabetic());
    words.any(|w| WORDS.iter().any(|x| w.starts_with(x)))
        || text.contains("for whom")
        || text.contains("per chi")
}

/// The morning after, until the hero comes down into the kitchen: every room upstairs can be
/// walked and read, in either language, with nobody there and not a word of what has happened.
/// Grandpa's room and the way out of the house wait for the kitchen.
#[test]
fn the_morning_gives_nothing_away_before_the_kitchen() {
    for lang in [Lang::En, Lang::It] {
        let c = content(lang);
        let morning = ["bedtime", "massacre", "clock_still", "plain_clothes"];
        let g = with_flags(&c, &morning);
        let kitchen: Vec<(&str, Cell)> = {
            let triggers = &c.map("lighthouse").def.triggers;
            let t = triggers.iter().find(|t| t.scene == "discovery");
            let t = t.expect("the kitchen has its scene");
            t.at.iter().map(|at| ("lighthouse", *at)).collect()
        };
        let maps = maps_on_foot(&c, &g, (&c.start.map, c.start.pos), &kitchen);
        let house = [
            "lighthouse",
            "lighthouse_gran",
            "lighthouse_parents",
            "lighthouse_upstairs",
        ];
        assert_eq!(maps, house.map(String::from).into(), "before the kitchen");
        for m in &maps {
            let here = c.map(m).def.npcs.iter();
            let here: Vec<&str> = here
                .filter(|n| g.check_all(&n.when, &c))
                .map(|n| n.npc.as_str())
                .collect();
            assert!(here.is_empty(), "{m}: {here:?} the morning after");
        }
        let read = to_read(&c, &g, &maps, "discovery");
        assert!(read.len() > 10, "{read:#?}");
        let told: Vec<&String> = read.iter().filter(|t| tells(t)).collect();
        assert!(told.is_empty(), "{}: {told:#?}", lang.code());

        // Once they have been seen the cold hearth says it, and that is found.
        let mut g = g;
        g.flags.insert("saw_family".into());
        let read = to_read(&c, &g, &maps, "discovery");
        assert!(read.iter().any(|t| tells(t)), "{}: {read:#?}", lang.code());
    }
}
