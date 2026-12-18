<p align="center">
  <img src="docs/images/logo.png" alt="Code2Quest: The Eternal Codex" width="512">
</p>

Code2Quest: The Eternal Codex is a turn-based fantasy RPG with pixel art, played in your browser or in your terminal. Pick a class, gather a party, explore a valley full of people who remember what you did, and fight your way through a sunken library of rune magic.

It belongs to the classic console RPG family (towns, inns, a world map, menus, turn-based battles) but its world, characters, monsters and art are all its own.

<p align="center">
  <img src="docs/images/title.png" alt="Title screen: an island with a lighthouse at night and a column of rune light rising from the sea" width="720">
</p>

## What it looks like

| | |
|---|---|
| ![Thornwick by day](docs/images/village.png) | ![Thornwick at night, lit by lamps and windows](docs/images/night.png) |
| ![A battle against three gnawers](docs/images/battle.png) | ![The Sunken Archive by lantern light](docs/images/dungeon.png) |

Every image above is the game itself, rendered to PNG by its own art tool. Below, the same village in the browser:

<p align="center">
  <img src="docs/images/browser.png" alt="The village of Saltmere in a browser window: houses, a large tree, a lamp post and the party sidebar" width="720">
</p>

<p align="center">
  <img src="docs/images/browser-walk.gif" alt="Walking around Saltmere in the browser" width="720">
</p>

## Features

- **Pixel art in the browser or the terminal.** The browser shows the game sharp at any size; the terminal draws two pixels per character cell, in true colour when available, 256 colours or a plain text mode otherwise. Maps blend grass, paths, sand and water at the pixel level, houses autotile, and nights are lit by lamps, windows and your lantern.
- **A classic party RPG.** Eight classes, four companions with their own personalities, gear, levels, shops, inns and chapels, and front-view turn-based battles. The Archive Warden notices your habits and adapts, and tells you when it does.
- **Rune magic.** Twelve First Runes, found in the world and combined into spells.
- **A world that remembers.** People remember what you did and talk about it, gossip spreads, companions approve or disapprove, and the chronicle records your deeds.
- **A world that moves.** Factions gain and lose stores, raids and blights come and go, prices follow scarcity and your standing, and bounties let you step in. Close the game and the valley carries on for a few days.
- **Generated dungeons** that keep their layout: same seed, same floors, and opened chests stay open.
- **Optional AI.** With a local [Ollama](https://ollama.com), or a cloud provider you choose, NPCs get extra lines of small talk, reactions and tales. It is never required, never blocks the game and never changes the rules.
- **Safe saves.** Every slot lives in one SQLite file written in transactions, with automatic backups and versioned migrations.

## Getting started

### Play online

Open **[tictacguy.github.io/Code2Quest](https://tictacguy.github.io/Code2Quest/)** in a desktop browser and play with the keyboard. Nothing to install. Desktop only, played with a keyboard: on phones and tablets the page explains this instead of starting the game. The online version can't save, so a game lasts until you close the tab, and the optional AI is off there. To keep your progress, play on your computer as described below.

### Play on your computer

You need [Rust](https://rustup.rs) 1.91 or newer.

```sh
git clone https://github.com/tictacguy/Code2Quest.git
cd Code2Quest
cargo run --release
```

The game opens in your default browser. It still runs in the terminal you started it from, which shows its address; keep that window open while you play. To stop, quit from the game's menu or press Ctrl+C in that terminal: either way the game is saved first.

- `cargo run --release -- --terminal` plays in the terminal instead (see [Terminals](#terminals)).
- `--no-browser` only prints the address, to open it in the browser you like; `--port N` picks the port (7473, or a free one, by default).
- **A-** and **A+** at the top right (or Cmd or Ctrl with - and +, and 0 to go back to automatic) make the text and the picture smaller or larger. Smaller shows more of the map, and on a large screen in full screen its finest tiles. The choice is kept in the browser.
- The **Full screen** button (or a double-click) gives the largest view.

### Browser mode and privacy

The page is served by the game itself, only to this computer (`127.0.0.1`), and only shows what the game sends. The game, your saves, your settings and any AI provider keys stay in the program; the browser never receives them. Each run creates a new random key that the page needs before it can connect: it is part of the address the game opens and prints, never written to the log, and removed from the address bar once the page has loaded. Other websites open in your browser cannot connect to the game.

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

The game finds it on `http://localhost:11434`. Open **AI Configuration** from the main menu to turn it on or off, pick another model, change how long a conversation waits for a line, or switch single features off. Without a model the game uses its written lines and plays the same. Other providers are described in [AI providers](#ai-providers).

### Terminals

With `--terminal`, any terminal works. It needs at least 80x24 characters (smaller windows show a notice, and Enter plays anyway) and looks best at 120x40 or larger with true colour. The pixels are sharpest in one that draws block characters itself instead of taking them from the font, for example Ghostty, kitty, WezTerm or Alacritty. In the VS Code terminal keep `terminal.integrated.gpuAcceleration` on `auto` or `on`: with `off` the font draws the blocks and the picture shows thin stripes and rows shifted by a pixel.

Holding a direction walks smoothly in terminals with the kitty keyboard protocol (kitty, WezTerm, Ghostty, Alacritty and recent VS Code, for example). Elsewhere walking follows the key repeat, and keeps going between repeats while they keep coming; on macOS letter keys may not repeat in some apps, so use the arrow keys there. In the browser holding a key always works.

`code2quest --bench` walks around the village for ten seconds and reports frame times for your terminal. In browser mode the log in the data folder records frame times and sizes for each session.

### Where your saves are

- macOS: `~/Library/Application Support/code2quest`
- Linux: `~/.local/share/code2quest` (or `$XDG_DATA_HOME/code2quest`)
- Windows: `%APPDATA%\code2quest`

Set `C2Q_HOME` to use another folder. In the terminal, `C2Q_COLOR=truecolor|256|16|mono` and `C2Q_ASCII=1` force a display mode.

## AI providers

The model is optional and the default is always a local Ollama. A cloud provider is only used after you pick it in **AI Configuration** and agree to a warning.

| Provider | Setting | Key |
|---|---|---|
| Ollama (default) | endpoint and model, `http://localhost:11434` and `qwen2.5:3b` | none |
| OpenAI-compatible | base URL and model. Works with OpenAI, OpenRouter, LM Studio, vLLM, the llama.cpp server and other servers with the chat completions API | `C2Q_OPENAI_API_KEY`, optional for local servers |
| Amazon Bedrock | region and model, Converse API | `C2Q_BEDROCK_API_KEY`, a Bedrock API key |

Some examples of base URLs: `https://api.openai.com/v1`, `https://openrouter.ai/api/v1`, `http://localhost:1234/v1` (LM Studio), `http://localhost:8000/v1` (vLLM), `http://localhost:8080/v1` (llama.cpp).

**Keys.** Keys are read only from environment variables, when the game starts:

```sh
C2Q_OPENAI_API_KEY=... cargo run --release
```

They are never written to `ai.toml`, saves, the answer cache or logs, and the settings screen only shows whether a key is present. Keeping them in the system keychain is not supported yet; the environment is the only source.

**Privacy.** With a provider that is not on your computer, the context of each request leaves it: who is speaking, what they remember, recent events and your choices. Save files are never sent. The game asks before it uses such a provider, and asks again if you change the provider or its address. A server on `localhost` needs no confirmation. Each provider's own terms and prices apply.

**Limits.** Answers are capped at 300 tokens for cloud providers, and a run makes at most `max_cloud_calls` cloud calls (200 by default, in `ai.toml`). Rate limits and server errors are retried with a short wait (`max_retries` times, once by default), a refused key turns AI off for the session, and every answer goes through the same checks as a local one. On an OpenAI-compatible server the game asks for JSON mode and turns it off by itself if the server does not support it; streaming can be switched on in the settings.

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
tools/web/build-site.sh                      # build the online version into target/site
python3 tools/web/smoke.py                   # play it in headless Chrome and check for errors
```

Building the online version needs the WebAssembly target once: `rustup target add wasm32-unknown-unknown`.

## Make your own version

The code and the content are open, and you are welcome to build on them: fork the repository, change the world in `data/` and the art in `assets/`, and publish your version on GitHub Pages with the workflow that comes with it. [CONTRIBUTING.md](CONTRIBUTING.md#make-your-own-version) explains each step.

Forks may use the code and content under their licenses but must not present themselves as the official game. Change the name, or say clearly that it is an unofficial fork of Code2Quest.

The official game is made by Tommaso G. Bredariol. Bug reports and ideas are welcome through the [issue forms](https://github.com/tictacguy/Code2Quest/issues/new/choose); its story, characters and art are not open to outside changes.

## License

The code is MIT, see [LICENSE](LICENSE). The content (`data/`, `assets/`, the logo and pictures, the story) is [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), see [LICENSE-CONTENT](LICENSE-CONTENT). Credits are in [CREDITS.md](CREDITS.md).
