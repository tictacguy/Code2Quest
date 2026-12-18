# Contributing

Thanks for your interest. The official Code2Quest is made by one person, Tommaso G. Bredariol, with a small group of invited collaborators. That shapes how you can take part:

- **Bugs:** please report them with the [bug form](https://github.com/tictacguy/Code2Quest/issues/new?template=bug.yml). Say whether you played online or on your computer, which browser, and the steps that lead to the problem.
- **Ideas:** welcome, through the [idea form](https://github.com/tictacguy/Code2Quest/issues/new?template=idea.yml). The story, the characters and the art of the official game are decided by its author, so an idea may be taken in another direction, or not at all.
- **Pull requests:** only from collaborators. Changes to the story, characters or art from outside are not accepted, however good they are.
- **Your own version:** the code and the content are open. If you want a different story, new characters or your own art, make your own version, as described below.

## Make your own version

You can fork or clone Code2Quest and make it your own, within the licenses.

1. **Fork or clone.** Fork the repository on GitHub, or `git clone https://github.com/tictacguy/Code2Quest.git`.
2. **Play it on your computer.** You need [Rust](https://rustup.rs) 1.91 or newer. `cargo run --release` opens the game in your browser; your saves stay on your computer.
3. **Change the content.** The world, maps, characters, dialogue, quests, items and enemies are TOML files under `data/`. After editing, run `cargo run -- --check`: it loads every file and points at the file and the problem. `C2Q_CONTENT_DIR=.` lets the game read your edits without rebuilding.
4. **Change the art.** Sprites are text files under `assets/sprites/`. Read [docs/ART_GUIDE.md](docs/ART_GUIDE.md) first. `cargo run --bin c2q-art -- sheet` renders contact sheets to PNG, and `cargo run --bin c2q-art -- screen all` renders every screen.
5. **Put it online.** The workflow in `.github/workflows/pages.yml` builds the browser version and publishes it with GitHub Pages. In your fork, enable Actions (forks start with them off), then in Settings, Pages, choose "GitHub Actions" as the source. Every push to your `main` publishes the game at `https://<your-name>.github.io/<your-repo>/`. To try it first on your computer: `rustup target add wasm32-unknown-unknown`, then `tools/web/build-site.sh` and `python3 tools/web/smoke.py`.
6. **Give it a name.** Forks may use the code and content under their licenses but must not present themselves as the official game. Change the name, or say clearly that it is an unofficial fork of Code2Quest.
7. **Keep the licenses.** The code is MIT ([LICENSE](LICENSE)). The content (data, art, logo, story) is CC BY-SA 4.0 ([LICENSE-CONTENT](LICENSE-CONTENT)): credit Code2Quest, say what you changed, and share your content under the same license.

Whatever you add must be original too: see [Originality](#originality).

## For collaborators

### Getting started

```sh
cargo run --release          # play in the browser
cargo run -- --check         # load and check every content file, then exit
cargo test                   # all tests; no network, no model
```

Saves go to the platform data folder. Set `C2Q_HOME=/some/folder` to keep a test session apart from your real saves, and `C2Q_AI=off` to play without a model.

### Before you open a pull request

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same three steps. Keep pull requests focused on one change and explain why in the description.

If the change shows on screen, add screenshots of it in the browser (`tools/web/build-site.sh`, then open `target/site`). Keep them on the `screenshots` branch, which shares no history with `main`, in a folder named after the pull request's branch, and link them from the description. Keep them small (compressed PNG, GIFs under 4 MB) and free of personal details such as local paths or file names.

### Where things go

- Game rules belong in `src/game/` and `src/combat/`, never in screens. See `ARCHITECTURE.md`.
- Content is TOML under `data/`; art is text under `assets/sprites/`, following `docs/ART_GUIDE.md`.

## Originality

Code2Quest belongs to a well-loved genre, but everything in it must be original. Do not copy or trace names, characters, monsters, spells, music, maps, sprites or interface from any existing game, and do not submit art generated from someone else's work. If you are not sure, ask in an issue first.

## The optional model

Model calls are never made by the normal test suite. Tests use fake providers. The live tests are `#[ignore]`, need an explicit variable and are described in `ARCHITECTURE.md`. Never commit keys, `.env` files or saves.

## License

The code is under the MIT license in [LICENSE](LICENSE). The content (`data/`, `assets/`, the logo and pictures in `docs/images/`, the story in `GAME_DESIGN.md` and `docs/CHAPTERS.md`) is under CC BY-SA 4.0, see [LICENSE-CONTENT](LICENSE-CONTENT). By contributing you agree that your work is released under the license of the part you change.
