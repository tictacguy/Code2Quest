//! The quest to follow and main quests against side quests. Enter on a quest in progress in
//! the journal makes the panel beside the map show it; Enter again lets the panel go back to
//! the quest taken on last. A main quest has a star, a gold title and "Main quest"; a side
//! quest a scroll and "Side quest"; the journal lists main quests first.

use code2quest::app::menu::Page;
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::content::script::QuestPhase;
use code2quest::game::state::QuestState;
use code2quest::input::Act;

const MAIN: &str = "sunken_archive";
const SIDE: &str = "rook_remedy";
const OVER: &str = "bounty_pack";

/// The village with the main quest taken on first, the side quest after it, and a bounty
/// already done.
fn village() -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let s = app.session.as_mut().unwrap();
    s.g.quests.clear();
    s.g.apply_all(&[format!("quest:start:{MAIN}")], &app.ctx.content);
    s.g.time.advance(30);
    s.g.apply_all(&[format!("quest:start:{SIDE}")], &app.ctx.content);
    s.g.quests.insert(
        OVER.into(),
        QuestState {
            phase: Some(QuestPhase::Done),
            ..QuestState::default()
        },
    );
    for q in [MAIN, SIDE] {
        assert_eq!(s.g.quest_phase(q), QuestPhase::Active, "{q} is in progress");
    }
    app
}

fn title(app: &App, id: &str) -> String {
    app.ctx.content.quests[id].title.clone()
}

/// What the panel beside the map shows, at a common screen size.
fn panel(app: &App) -> String {
    demo::text(&demo::render(app, 160, 45))
        .lines()
        .map(|l| l.chars().skip(128).collect::<String>() + "\n")
        .collect()
}

fn screen(app: &App) -> String {
    demo::text(&demo::render(app, 160, 45))
}

fn page(app: &App) -> Option<Page> {
    match app.stack.last() {
        Some(Mode::Menu(m)) => Some(m.page()),
        _ => None,
    }
}

#[test]
fn the_panel_shows_the_quest_followed_and_otherwise_the_latest() {
    let mut app = village();
    let side = panel(&app);
    assert!(
        side.contains(&title(&app, SIDE)),
        "the latest first\n{side}"
    );
    assert!(side.contains("Side quest"), "{side}");

    // The journal lists the main quest first: Enter follows it.
    app.press(Act::Journal);
    assert_eq!(page(&app), Some(Page::Quests));
    assert!(screen(&app).contains("Follow"), "the key says what it does");
    app.press(Act::Confirm);
    assert_eq!(
        app.session.as_ref().unwrap().g.followed.as_deref(),
        Some(MAIN)
    );
    let shown = screen(&app);
    assert!(shown.contains("followed"), "the row says so\n{shown}");
    assert!(shown.contains("Stop following"), "{shown}");
    app.press(Act::Cancel);
    assert!(page(&app).is_none(), "the journal closes");
    let side = panel(&app);
    assert!(side.contains(&title(&app, MAIN)), "{side}");
    assert!(side.contains("Main quest"), "{side}");
    assert!(!side.contains(&title(&app, SIDE)), "{side}");

    // Enter again lets it go: the panel shows the latest quest again.
    app.press(Act::Journal);
    app.press(Act::Confirm);
    assert_eq!(app.session.as_ref().unwrap().g.followed, None);
    app.press(Act::Cancel);
    assert!(panel(&app).contains(&title(&app, SIDE)));
}

#[test]
fn only_a_quest_in_progress_can_be_followed() {
    let mut app = village();
    app.press(Act::Journal);
    // Main in progress, side in progress, then the bounty that is over.
    app.press(Act::Down);
    app.press(Act::Down);
    app.press(Act::Confirm);
    assert_eq!(app.session.as_ref().unwrap().g.followed, None);
    assert!(screen(&app).contains("Only a quest in progress can be followed."));
}

#[test]
fn a_quest_followed_that_ends_hands_the_panel_back() {
    let mut app = village();
    let g = &mut app.session.as_mut().unwrap().g;
    assert!(g.toggle_follow(MAIN));
    assert_eq!(g.followed_quest(), Some(MAIN));
    g.quests.get_mut(MAIN).unwrap().phase = Some(QuestPhase::Done);
    assert_eq!(g.followed_quest(), Some(SIDE), "the latest in progress");
    assert!(!g.follows(MAIN));
    assert!(
        !g.toggle_follow(OVER),
        "one that is over cannot be followed"
    );
    assert_eq!(g.followed_quest(), Some(SIDE));
}

#[test]
fn the_journal_marks_main_and_side_quests() {
    let mut app = village();
    app.press(Act::Journal);
    let shown = screen(&app);
    assert!(
        shown.contains("Main quest"),
        "on the main quest's card\n{shown}"
    );
    app.press(Act::Down);
    let shown = screen(&app);
    assert!(
        shown.contains("Side quest"),
        "on the side quest's card\n{shown}"
    );
    assert!(app.ctx.content.quests[MAIN].is_main());
    assert!(!app.ctx.content.quests[SIDE].is_main());
}
