# Notes for coding agents

This repository is often worked on by coding agents. These are the rules they follow; they apply to people too.

1. Read `ARCHITECTURE.md` and `GAME_DESIGN.md` before changing anything structural. The design spec the project grew from is long; the two files above say what is actually built.
2. Game rules live in `game/` and `combat/`. Screens in `app/` ask, they never decide. The model in `ai/` only ever produces text to show.
3. All randomness goes through `rng::Rng`. No `rand`, no time-based seeds in game logic.
4. Content is data. Add classes, items, enemies, maps, NPCs and quests in `data/`, not in code, and keep `cargo run -- --check` passing.
5. Every change keeps `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` green. Add a test for any rule you add or bug you fix. Play tests in `tests/play.rs` drive the real app; use them for anything a player would notice.
6. Tests must not touch the network or write outside a temporary folder (`tests/sandbox.rs` checks the second). Live model tests stay `#[ignore]` behind an explicit variable.
7. Art is checked by eye. Render it with `c2q-art` and look at the PNG before committing. Follow `docs/ART_GUIDE.md`.
8. Everything must be original: no names, characters, monsters, spells, sprites, music, maps or interface copied or traced from existing games.
9. TLS stays on rustls with certificate verification. No option disables it, in tests either.
10. No secrets in the repository, in logs or in test output.
