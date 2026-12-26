//! What the lighthouse's furniture says: some of it changes the morning after, when the light
//! words of the day before would be out of place.

mod player;

use player::*;

/// The map and where the stairs leave the hero on it, the furniture's cell, and what it says
/// before and the morning after.
type Piece = (
    &'static str,
    (i32, i32),
    (i32, i32),
    &'static str,
    &'static str,
);

const PIECES: [Piece; 6] = [
    (
        "lighthouse",
        (6, 2),
        (1, 4),
        "each in its place",
        "still in their place",
    ),
    (
        "lighthouse",
        (6, 2),
        (9, 6),
        "First come, first served",
        "Nobody's in it",
    ),
    (
        "lighthouse",
        (6, 2),
        (10, 7),
        "smell it from the stairs",
        "Yesterday's fish",
    ),
    (
        "lighthouse_upstairs",
        (8, 4),
        (2, 7),
        "I should take it down",
        "I never took it down",
    ),
    (
        "lighthouse_parents",
        (8, 4),
        (9, 7),
        "Mum does her mending",
        "The needle is still",
    ),
    (
        "lighthouse_parents",
        (8, 4),
        (10, 7),
        "Most of them are mine",
        "waiting to be darned",
    ),
];

#[test]
fn the_furniture_has_other_words_the_morning_after() {
    for (when, flags) in [
        ("day", &[][..]),
        ("evening", &["bedtime"][..]),
        ("morning", &["bedtime", "massacre", "saw_family"][..]),
    ] {
        let dir = TempDir::new(&format!("furniture-{when}"));
        let mut app = new_game(&dir);
        for f in flags {
            app.session.as_mut().unwrap().g.flags.insert(f.to_string());
        }
        for (map, from, at, before, after) in PIECES {
            app.warp(map, from.0, from.1);
            settle(&mut app);
            // While the name of the place is on screen, Confirm only takes it away.
            app.session.as_mut().unwrap().banner = None;
            face_and_use(&mut app, at);
            // The page is wrapped to its box.
            let said = settle_reading(&mut app, true);
            let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
            let (says, silent) = if when == "morning" {
                (after, before)
            } else {
                (before, after)
            };
            assert!(said.contains(says), "{when}, {map} {at:?}: {said}");
            assert!(!said.contains(silent), "{when}, {map} {at:?}: {said}");
        }
    }
}
