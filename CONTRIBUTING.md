# Contributing

Thanks for your interest. Code2Quest is a small project, so issues and pull requests are read by a person, usually within a week.

## Getting started

You need Rust 1.91 or newer.

```sh
cargo run --release          # play in the browser
cargo run --release -- --terminal  # play in the terminal
cargo run -- --check         # load and check every content file, then exit
cargo test                   # all tests; no network, no model
```

Saves go to the platform data folder. Set `C2Q_HOME=/some/folder` to keep a test session apart from your real saves, and `C2Q_AI=off` to play without a model.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same three steps. Keep pull requests focused on one change and explain why in the description.

If the change shows on screen, add screenshots of it in the browser (`tools/web/build-site.sh`, then open `target/site`). Maintainers keep theirs on the `screenshots` branch, which shares no history with `main`, in a folder named after the pull request's branch, and link them from the description. Keep them small (compressed PNG, GIFs under 4 MB) and free of personal details such as local paths or file names.

## Where things go

- Game rules belong in `src/game/` and `src/combat/`, never in screens. See `ARCHITECTURE.md`.
- Content (classes, items, enemies, maps, dialogue, quests) is TOML under `data/`. Run `cargo run -- --check` after editing; it points at the file and the problem.
- Art is text under `assets/sprites/`. Read `docs/ART_GUIDE.md` first. `cargo run --bin c2q-art -- sheet` renders contact sheets to PNG, and `C2Q_CONTENT_DIR=.` lets the game read your edits without rebuilding.

## Originality

Code2Quest belongs to a well-loved genre, but everything in it must be original. Do not copy or trace names, characters, monsters, spells, music, maps, sprites or interface from any existing game, and do not submit art generated from someone else's work. If you are not sure, ask in an issue first.

## The optional model

Model calls are never made by the normal test suite. Tests use fake providers. The live tests are `#[ignore]`, need an explicit variable and are described in `ARCHITECTURE.md`. Never commit keys, `.env` files or saves.

## License

By contributing you agree that your work is released under the MIT license of this repository.
