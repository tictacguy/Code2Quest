<p align="center">
  <img src="docs/images/logo.png" alt="Code2Quest: The Eternal Codex" width="512">
</p>

Code2Quest: The Eternal Codex is a turn-based fantasy RPG with pixel art, played in your terminal. Pick a class, gather a party, explore a valley full of people who remember what you did, and fight your way through a sunken library of rune magic.

It belongs to the classic console RPG family (towns, inns, a world map, menus, turn-based battles) but its world, characters, monsters and art are all its own.

<p align="center">
  <img src="docs/images/title.png" alt="Title screen: an island with a lighthouse at night and a column of rune light rising from the sea" width="720">
</p>

## What it looks like

| | |
|---|---|
| ![Thornwick by day](docs/images/village.png) | ![Thornwick at night, lit by lamps and windows](docs/images/night.png) |
| ![A battle against three gnawers](docs/images/battle.png) | ![The Sunken Archive by lantern light](docs/images/dungeon.png) |

Every image above is the game itself, rendered to PNG by its own art tool.

## Features

- **Pixel art in the terminal.** Two pixels per character cell, true colour when available, 256 colours or a plain text mode otherwise. Maps blend grass, paths, sand and water at the pixel level, houses autotile, and nights are lit by lamps, windows and your lantern.
- **A classic party RPG.** Eight classes, four companions with their own personalities, gear, levels, shops, inns and chapels, and front-view turn-based battles. The Archive Warden notices your habits and adapts, and tells you when it does.
- **Rune magic.** Twelve First Runes, found in the world and combined into spells.
- **A world that remembers.** People remember what you did and talk about it, gossip spreads, companions approve or disapprove, and the chronicle records your deeds.
- **A world that moves.** Factions gain and lose stores, raids and blights come and go, prices follow scarcity and your standing, and bounties let you step in. Close the game and the valley carries on for a few days.
- **Generated dungeons** that keep their layout: same seed, same floors, and opened chests stay open.
- **Optional local AI.** With [Ollama](https://ollama.com) running, NPCs get extra lines of small talk, reactions and tales. It is never required, never blocks the game and never changes the rules.
- **Safe saves.** Every slot lives in one SQLite file written in transactions, with automatic backups and versioned migrations.

## Getting started

You need [Rust](https://rustup.rs) 1.91 or newer. The game fits any terminal, but it looks best at 120x40 or larger with true colour.

```sh
git clone https://github.com/tictacguy/Code2Quest.git
cd Code2Quest
cargo run --release
```

### Controls

| Key | Action |
|---|---|
| Arrows or WASD | move, choose |
| Enter, Space or Z | talk, confirm |
| Esc or X | back |
| Tab | menu |
| I, C, P, M, J, K, B | items, character, party, map, journal, codex, bestiary |
| Shift+S | save |
| H or ? | help |

Keys can be changed in `keybindings.toml` in the game's data folder.

### Optional: the local model

Install [Ollama](https://ollama.com), then:

```sh
ollama pull qwen2.5:3b
```

The game finds it on `http://localhost:11434`. Open **AI Configuration** from the main menu to turn it on or off, pick another model, change how long a conversation waits for a line, or switch single features off. Without a model the game uses its written lines and plays the same.

### Where your saves are

- macOS: `~/Library/Application Support/code2quest`
- Linux: `~/.local/share/code2quest` (or `$XDG_DATA_HOME/code2quest`)
- Windows: `%APPDATA%\code2quest`

Set `C2Q_HOME` to use another folder. `C2Q_COLOR=truecolor|256|16|mono` and `C2Q_ASCII=1` force a display mode.

## Status

Chapter 1 is complete and playable from the prologue to the Sunken Archive: five areas, seven quests plus bounties, three bosses. The living world, the optional model, factions and regional events are in. Faction diplomacy, quests generated from scratch, sentient artifacts and the rest of the world are still to come. See [GAME_DESIGN.md](GAME_DESIGN.md) for the details.

## For developers

- [ARCHITECTURE.md](ARCHITECTURE.md): how the game is built and why.
- [GAME_DESIGN.md](GAME_DESIGN.md): what the game is and what is planned.
- [CONTRIBUTING.md](CONTRIBUTING.md): how to build, test and send changes.
- [docs/ART_GUIDE.md](docs/ART_GUIDE.md): the art rules and the sprite format.

```sh
cargo test                                   # everything, offline
cargo run -- --check                         # check all game content
cargo run --bin c2q-art -- screen all        # render every screen to PNG
```

## License

MIT. See [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md).
