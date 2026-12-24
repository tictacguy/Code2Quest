//! Chapter 1 played in the orders a player may choose, from the landing on the Coast to the
//! far end of the Drownway: the wolves before anyone, the pay the day after, shells sold or
//! never picked up, Aldren met late, defeats in a row, and the game closed along the way.
//! Every order ends the same.

mod player;

use code2quest::app::{App, demo};
use code2quest::game::Character;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::persistence::cassette::Shelf;
use player::*;

/// Saved, closed and opened again: the same place, the same story, the same party.
fn again(mut app: App, dir: &TempDir) -> App {
    settle(&mut app);
    let state = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        let party: Vec<(String, u32)> = g.party.iter().map(|c| (c.id.clone(), c.level)).collect();
        let bag = g.inventory.clone();
        (
            g.map.clone(),
            (g.x, g.y),
            g.flags.clone(),
            party,
            bag,
            g.gold,
        )
    };
    let was = state(&app);
    app.autosave(true);
    let app = reopen(app, dir, 0);
    assert_eq!(state(&app), was, "the game comes back as it was");
    app
}

/// Whether a condition of the content holds now.
fn holds(app: &App, cond: &str) -> bool {
    app.session
        .as_ref()
        .unwrap()
        .g
        .check(cond, &app.ctx.content)
}

/// From the Coast into Thornwick.
fn to_town(app: &mut App) {
    go_out(app, Dir::Up, "vale");
    enter(app, "thornwick");
}

/// From Thornwick to the Coast.
fn to_the_coast(app: &mut App) {
    go_out(app, Dir::Down, "vale");
    enter(app, "coast");
}

/// Into a house of Thornwick, a word with who is there, and out again.
fn visit(app: &mut App, house: &str, npc: &str) {
    enter(app, house);
    talk_to(app, npc);
    go_out(app, Dir::Down, "thornwick");
}

/// To the old mill from Thornwick or the Vale, and the wolves beaten.
fn beat_the_wolves(app: &mut App) {
    if map_id(app) == "thornwick" {
        go_out(app, Dir::Down, "vale");
    }
    set_off(app, "mill_wolves");
    assert!(flag(app, "wolves_done"), "the wolves are beaten");
}

/// Burpina's bed, from the square and back to it the morning after.
fn sleep_at_the_tavern(app: &mut App) {
    enter(app, "inn");
    talk_to(app, "burpina");
    assert!(flag(app, "night_passed"), "the night");
    enter(app, "inn");
    go_out(app, Dir::Down, "thornwick");
}

/// Nilo's whistle, once someone at his house was asked about him: his sister joins.
fn call_mira(app: &mut App) {
    assert!(flag(app, "asked_home"), "asked at his house");
    use_key_item(app, "whistle_nilo");
    assert!(with_mira(app), "Mira joins");
    toughen(app);
}

/// Nilo's shell, from the sand of the Coast.
fn pick_up_nilos_shell(app: &mut App) {
    let glint = signs_for(app, "shell_small_found");
    use_at(app, *glint.first().expect("a new glint on the Coast"));
    assert!(flag(app, "heard_nilo") || has(app, "shell_small"));
}

/// Grumbolt knows which cave drips. From Thornwick and back to it.
fn ask_grumbolt(app: &mut App) {
    assert!(flag(app, "heard_cave"), "Mira has heard the shell");
    visit(app, "rook_house", "grumbolt");
    assert!(flag(app, "grotto_known") && has(app, "grumbolt_rope"));
}

/// Down to the hall of the Keeper, from the Coast.
fn to_the_lair(app: &mut App) {
    enter(app, "grotto");
    enter(app, "grotto_lair");
}

/// The Keeper beaten, from the Coast and back to it.
fn beat_the_keeper(app: &mut App) {
    to_the_lair(app);
    set_off(app, "keeper");
    assert!(flag(app, "keeper_beaten") && flag(app, "keeper_down"));
    assert_eq!(map_id(app), "coast");
}

/// Nilo, back in the square, does not know his sister. From the Coast to the Vale.
fn meet_nilo_again(app: &mut App) {
    to_town(app);
    talk_to(app, "nilo");
    assert!(flag(app, "nilo_met_after"));
    go_out(app, Dir::Down, "vale");
}

/// Where every order arrives.
fn cross_the_drownway(app: &mut App, order: &str) {
    assert!(
        flag(app, "clock_still"),
        "{order}: the story holds the clock"
    );
    set_off(app, "leaving");
    assert!(flag(app, "thornwick_done"), "{order}: the chapter is over");
    assert!(!flag(app, "clock_still"), "{order}: time runs again");
    assert!(with_mira(app), "{order}: Mira comes along");
    assert!(has(app, "whistle_raw"), "{order}: Nilo's second whistle");
    assert!(
        !has(app, "shell_nilo") && !has(app, "shell_small"),
        "{order}: Nilo's voice is his again"
    );
    for quest in ["mill_wolves", "where_is_nilo"] {
        assert!(
            holds(app, &format!("quest:{quest}=done")),
            "{order}: {quest}"
        );
    }
    assert_eq!(top(app), "explore", "{order}: the road is the player's");
    assert_eq!(map_id(app), "vale", "{order}");
}

/// Sell a shell to Skrimpa from the menu she opens with.
fn sell_one_more(app: &mut App) {
    face_someone(app, "skrimpa");
    for _ in 0..200 {
        if demo::text(&demo::render(app, 120, 40)).contains("Goodbye.") {
            // Goods, Sell, Goodbye.
            app.press(Act::Down);
            ticks(app, 2);
            app.press(Act::Confirm);
            ticks(app, 2);
            settle(app);
            return;
        }
        app.press(Act::Confirm);
        ticks(app, 2);
    }
    panic!("Skrimpa never offers to buy");
}

/// Walk up to someone and open the talk, leaving it running.
fn face_someone(app: &mut App, npc: &str) {
    for _ in 0..20 {
        settle(app);
        let at = {
            let s = app.session.as_ref().unwrap();
            let n = s.field.npcs.iter().find(|n| n.npc == npc);
            n.map(|n| (n.x, n.y)).expect("they are here")
        };
        let spots = spots_to_talk(app, at);
        let goals: Vec<(i32, i32)> = spots.iter().map(|(p, _)| *p).collect();
        if walk_to(app, &goals) {
            let here = pos(app);
            if let Some((_, d)) = spots.iter().find(|(p, _)| *p == here) {
                app.press(act_for(*d));
                ticks(app, 2);
                app.press(Act::Confirm);
                ticks(app, 2);
                if top(app) == "talk" {
                    return;
                }
            }
        }
        ticks(app, 30);
    }
    panic!("could not reach {npc}");
}

/// The wolves first of all, then Nilo in the evening, and Aldren, who cannot pay a hero with
/// no pouch. No shell is ever picked up but Nilo's, and that one with Mira already along.
#[test]
fn the_wolves_come_before_everyone_and_no_shell_is_picked_up() {
    let dir = TempDir::new("orders-wolves");
    let mut app = landed(&dir);
    go_out(&mut app, Dir::Up, "vale");
    beat_the_wolves(&mut app);
    let mut app = again(app, &dir);

    enter(&mut app, "thornwick");
    talk_to(&mut app, "nilo");
    talk_to(&mut app, "nilo");
    assert!(has(&app, "whistle_nilo") && flag(&app, "nilo_promise"));
    visit(&mut app, "aldren_house", "aldren");
    assert!(!flag(&app, "wolves_paid"), "nowhere to put the coins");
    assert_eq!(gold(&app), 0);
    visit(&mut app, "shop", "skrimpa");
    visit(&mut app, "aldren_house", "aldren");
    assert!(flag(&app, "wolves_paid"));
    assert_eq!(gold(&app), 60, "Aldren's pay");
    assert!(holds(&app, "quest:mill_wolves=done"));
    visit(&mut app, "aldren_house", "aldren");
    assert_eq!(gold(&app), 60, "he pays once");
    sleep_at_the_tavern(&mut app);
    let mut app = again(app, &dir);

    visit(&mut app, "thornwick_cottage", "ommelda");
    call_mira(&mut app);
    let mut app = again(app, &dir);
    to_the_coast(&mut app);
    pick_up_nilos_shell(&mut app);
    assert!(flag(&app, "heard_cave"), "with Mira it is heard at once");
    to_town(&mut app);
    ask_grumbolt(&mut app);
    let mut app = again(app, &dir);
    to_the_coast(&mut app);
    beat_the_keeper(&mut app);
    let mut app = again(app, &dir);
    meet_nilo_again(&mut app);
    let mut app = again(app, &dir);
    for n in 1..=7 {
        assert!(!flag(&app, &format!("shell_{n}_taken")), "shell {n}");
    }
    cross_the_drownway(&mut app, "wolves first");
}

/// All seven shells are picked up and sold, the pay waits for the day after, and Nilo's shell
/// is found and heard before his sister is.
#[test]
fn every_shell_is_sold_and_the_pay_waits_for_the_morning() {
    let dir = TempDir::new("orders-sold");
    let mut app = landed(&dir);
    for n in 1..=7 {
        let at = signs_for(&app, &format!("shell_pick_{n}"));
        use_at(&mut app, *at.first().expect("a shell on the Coast"));
        assert!(has(&app, &format!("shell_{n}")), "shell {n}");
    }
    to_town(&mut app);
    talk_to(&mut app, "nilo");
    enter(&mut app, "shop");
    talk_to(&mut app, "skrimpa");
    assert!(has(&app, "coin_pouch"));
    // She asks for the first by herself.
    talk_to(&mut app, "skrimpa");
    assert_eq!(gold(&app), 15);
    for _ in 2..=7 {
        sell_one_more(&mut app);
    }
    assert_eq!(gold(&app), 7 * 15, "fifteen coins apiece");
    for n in 1..=7 {
        assert!(flag(&app, &format!("shell_{n}_sold")), "shell {n}");
        assert!(!has(&app, &format!("shell_{n}")), "shell {n}");
    }
    go_out(&mut app, Dir::Down, "thornwick");
    visit(&mut app, "aldren_house", "aldren");
    assert!(holds(&app, "quest:mill_wolves=active"));
    talk_to(&mut app, "nilo");
    assert!(flag(&app, "nilo_promise"));
    beat_the_wolves(&mut app);
    let mut app = again(app, &dir);
    enter(&mut app, "thornwick");
    sleep_at_the_tavern(&mut app);
    let mut app = again(app, &dir);

    assert!(!flag(&app, "wolves_paid"));
    let had = gold(&app);
    visit(&mut app, "aldren_house", "aldren");
    assert!(flag(&app, "wolves_paid"), "paid the morning after");
    assert_eq!(gold(&app), had + 60);
    to_the_coast(&mut app);
    pick_up_nilos_shell(&mut app);
    use_key_item(&mut app, "shell_small");
    assert!(has(&app, "shell_nilo") && flag(&app, "heard_nilo"));
    assert!(!flag(&app, "heard_cave"), "not before Mira hears it");
    to_town(&mut app);
    visit(&mut app, "thornwick_cottage", "ommelda");
    call_mira(&mut app);
    assert!(flag(&app, "heard_cave"));
    let mut app = again(app, &dir);
    set_off(&mut app, "shells_sold");
    assert!(flag(&app, "trigger:thornwick:shells_sold"), "Mira is told");
    ask_grumbolt(&mut app);
    let mut app = again(app, &dir);
    to_the_coast(&mut app);
    beat_the_keeper(&mut app);
    let mut app = again(app, &dir);
    meet_nilo_again(&mut app);
    let mut app = again(app, &dir);
    cross_the_drownway(&mut app, "all sold");
}

/// Aldren is met for the first time on the second day, with the wolves long gone. Nilo's shell
/// is in the bag, not heard yet, when the whistle is blown in his own house.
#[test]
fn aldren_is_met_only_after_the_night() {
    let dir = TempDir::new("orders-late");
    let app = landed(&dir);
    aldren_late(app, &dir, "Aldren late");
}

/// A party of five from an old save, four of them active, plays the whole chapter: Mira finds
/// her place, and none of the others is lost.
#[test]
fn an_old_party_of_five_plays_the_chapter() {
    let dir = TempDir::new("orders-old");
    let mut app = boot(&dir);
    let text = include_str!("fixtures/saves_0.1.2.1/reedholm.json");
    let shelf = Shelf::read(text, &app.ctx.content)
        .expect("a cassette")
        .shelf;
    let was = shelf.load(1).expect("slot 1");
    assert_eq!((was.party.len(), was.active.len()), (5, 4));
    app.ctx.store.as_mut().unwrap().save(1, &was, "").unwrap();
    let mut app = reopen(app, &dir, 1);
    toughen(&mut app);
    let app = aldren_late(app, &dir, "an old party");
    let g = &app.session.as_ref().unwrap().g;
    let mut ids: Vec<&str> = g.party.iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["corvin", "hero", "ilka", "maelis", "mira", "oswin"]);
    assert!(g.active.iter().any(|a| a == "mira"), "{:?}", g.active);
    for (quest, state) in &was.quests {
        assert_eq!(g.quests[quest].phase, state.phase, "{quest} waits");
    }
}

/// Aldren met on the second day, from the landing to the end.
fn aldren_late(mut app: App, dir: &TempDir, order: &str) -> App {
    to_town(&mut app);
    talk_to(&mut app, "nilo");
    beat_the_wolves(&mut app);
    let mut app = again(app, dir);
    enter(&mut app, "thornwick");
    talk_to(&mut app, "nilo");
    assert!(flag(&app, "nilo_promise"));
    sleep_at_the_tavern(&mut app);
    let mut app = again(app, dir);

    assert!(!flag(&app, "aldren_prima_1"), "not met yet");
    visit(&mut app, "shop", "skrimpa");
    let had = gold(&app);
    visit(&mut app, "aldren_house", "aldren");
    assert!(flag(&app, "aldren_prima_1") && flag(&app, "wolves_paid"));
    assert_eq!(gold(&app), had + 60, "met and paid in one talk");
    to_the_coast(&mut app);
    pick_up_nilos_shell(&mut app);
    assert!(has(&app, "shell_small") && !flag(&app, "heard_nilo"));
    to_town(&mut app);
    enter(&mut app, "thornwick_cottage");
    talk_to(&mut app, "ommelda");
    call_mira(&mut app);
    assert!(has(&app, "shell_nilo") && flag(&app, "heard_cave"));
    go_out(&mut app, Dir::Down, "thornwick");
    let mut app = again(app, dir);
    ask_grumbolt(&mut app);
    let mut app = again(app, dir);
    to_the_coast(&mut app);
    beat_the_keeper(&mut app);
    let mut app = again(app, dir);
    meet_nilo_again(&mut app);
    let mut app = again(app, dir);
    cross_the_drownway(&mut app, order);
    app
}

/// Lose the fight a scene leads to: a hero as new as the first day, everyone on their last
/// legs. They wake at the last inn, and are given their strength back.
fn lose(app: &mut App, scene: &str, won: &str, weak: &Character) {
    let (inn, minutes, strong) = {
        let g = &mut app.session.as_mut().unwrap().g;
        let strong = g.party.clone();
        g.party[0] = weak.clone();
        for c in &mut g.party {
            c.hp = 1;
        }
        (g.last_inn.clone(), g.time.0, strong)
    };
    set_off(app, scene);
    settle(app);
    let g = &mut app.session.as_mut().unwrap().g;
    assert!(!g.flags.contains(won), "{scene}: the fight is lost");
    assert_eq!((g.map.clone(), g.x, g.y), inn, "{scene}: at the last inn");
    assert_eq!(g.time.0, minutes, "{scene}: a defeat takes no time");
    assert!(g.party.iter().all(|c| c.hp > 1), "{scene}: rested");
    g.party = strong;
}

/// Close the game in the middle of a scene, on a screen of that kind, and open it again: back
/// before the scene, with nothing of it done.
fn close_inside(mut app: App, dir: &TempDir, scene: &str, screen: &str, leaves: &str) -> App {
    settle(&mut app);
    let map = map_id(&app).to_string();
    let cells = triggers_for(&app, scene);
    // Up to a cell beside the trigger, on foot, and then one step.
    let near: Vec<(i32, i32)> = cells
        .iter()
        .flat_map(|&(x, y)| [(x, y + 1), (x, y - 1), (x - 1, y), (x + 1, y)])
        .filter(|p| !cells.contains(p))
        .collect();
    assert!(walk_around(&mut app, &near, &cells), "no way near {scene}");
    let at = pos(&app);
    let d = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
        .into_iter()
        .find(|d| cells.contains(&(at.0 + d.delta().0, at.1 + d.delta().1)))
        .unwrap();
    app.press(act_for(d));
    let mut waited = 0;
    while top(&app) != screen {
        assert!(waited < 3000, "{scene} never shows a {screen}");
        if waited % 4 == 3 && top(&app) == "talk" {
            app.press(Act::Confirm);
        }
        app.tick();
        waited += 1;
    }
    ticks(&mut app, 4);
    assert_eq!(top(&app), screen, "{scene}: in the middle of it");
    app.autosave(true);
    let app = reopen(app, dir, 0);
    assert_eq!((map_id(&app), pos(&app)), (map.as_str(), at), "{scene}");
    assert!(!flag(&app, leaves), "{scene}: nothing of it is done");
    app
}

/// Three defeats in a row by the wolves and three by the Keeper cost nothing of the story,
/// and neither does closing the game in the middle of either fight or on the last bridge.
#[test]
fn defeats_in_a_row_and_scenes_closed_in_the_middle_never_stop_the_story() {
    let dir = TempDir::new("orders-lost");
    let mut app = new_game(&dir);
    let weak = app.session.as_ref().unwrap().g.party[0].clone();
    drop(app);
    app = landed(&dir);
    to_town(&mut app);
    talk_to(&mut app, "nilo");
    visit(&mut app, "shop", "skrimpa");
    visit(&mut app, "aldren_house", "aldren");
    talk_to(&mut app, "nilo");
    assert!(flag(&app, "nilo_promise"));
    go_out(&mut app, Dir::Down, "vale");
    for _ in 0..3 {
        lose(&mut app, "mill_wolves", "wolves_done", &weak);
        go_out(&mut app, Dir::Up, "vale");
    }
    let mut app = close_inside(app, &dir, "mill_wolves", "battle", "wolves_done");
    beat_the_wolves(&mut app);
    enter(&mut app, "thornwick");
    visit(&mut app, "aldren_house", "aldren");
    assert!(flag(&app, "wolves_paid"));
    sleep_at_the_tavern(&mut app);
    visit(&mut app, "thornwick_cottage", "ommelda");
    call_mira(&mut app);
    to_the_coast(&mut app);
    pick_up_nilos_shell(&mut app);
    to_town(&mut app);
    ask_grumbolt(&mut app);
    to_the_coast(&mut app);

    to_the_lair(&mut app);
    let mut app = close_inside(app, &dir, "keeper", "talk", "keeper_met");
    for _ in 0..3 {
        lose(&mut app, "keeper", "keeper_beaten", &weak);
        assert!(flag(&app, "keeper_met"), "he remembers the hero");
        assert!(with_mira(&app));
        to_the_lair(&mut app);
    }
    let mut app = close_inside(app, &dir, "keeper", "battle", "keeper_beaten");
    set_off(&mut app, "keeper");
    assert!(flag(&app, "keeper_down"));
    meet_nilo_again(&mut app);
    let mut app = close_inside(app, &dir, "leaving", "talk", "thornwick_done");
    cross_the_drownway(&mut app, "defeats");
}
