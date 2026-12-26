<p align="center">
  <img src="docs/images/logo.png" alt="Code2Quest: The Eternal Codex" width="512">
</p>

Code2Quest: The Eternal Codex is a turn-based fantasy RPG with pixel art, played in your browser. Pick a class, gather a party, explore a valley full of people who remember what you did, and find out what the sea is hiding when the tide goes out.

It belongs to the classic console RPG family (towns, inns, a world map, menus, turn-based battles) but its world, characters, monsters and art are all its own.

<p align="center">
  <a href="https://tictacguy.github.io/code2quest/"><b>Play online</b></a> in a desktop browser, with the keyboard. Nothing to install.
</p>

<p align="center">
  <img src="docs/images/title.png" alt="Title screen: the logo over a night sky with northern lights, the lighthouse on its island, a column of green light rising from the sea, and a cloaked traveller watching from a rock" width="720">
</p>

## What it looks like

| | |
|---|---|
| ![Saltmere, the hero's island: the red and white lighthouse on its stepped headland by the sea, with the vegetable garden, the well and the washing line beside it](docs/images/saltmere.png) | ![Creating a hero: a boy flies a kite on the beach at sunset, and below him the class step shows the eight classes with the mage's portrait, stats and runes](docs/images/creator.png) |
| ![Thornwick by day: the village shop with its striped awnings, the hero and Mira by a lamp post on the road, and Grunk the weaponsmith in front of his forge](docs/images/village.png) | ![Thornwick at night: the same corner in cool night colours, with the shop windows and the lamp post lit and the forge fire still glowing](docs/images/night.png) |
| ![A battle in Seashell Cave: the hero and Mira, seen from behind, face a Nessalt made of salt and a spiked Shellvoid beside a glowing pool](docs/images/battle.png) | ![Seashell Cave by lantern light: the hero and Mira beside a glowing teal pool, with shells along the dark walls](docs/images/dungeon.png) |

Every image above is the game itself, drawn by its own art tool exactly as the browser shows it.

## Features

- **Pixel art in the browser.** The game stays sharp at any size, and the text keeps the same share of the screen on a laptop, a large display or a nearly square window. Maps blend grass, paths, sand and water at the pixel level, houses autotile, evenings and mornings outdoors take warm colours of their own, nights turn to cool night colours lit by lamps and windows, and your lantern lights the dark places.
- **A classic party RPG.** Eight classes, each with its own look, companions with their own personalities, gear, levels, shops and inns, and turn-based battles seen from behind the party, with bosses in arenas of their own. One boss changes once her pups are down, and another takes away one of your commands every round.
- **Rune magic.** Runes found in the world, alone or in pairs, become spells. Five of the twelve First Runes can be found so far.
- **A world that remembers.** People remember what you did and talk about it, gossip spreads, companions approve or disapprove, and the chronicle records your deeds.
- **People with lives of their own.** What the villagers say changes as the story goes on, the people of Reedholm's castle work by day and sleep at night, and almost anything you face has something to say when you look at it.
- **A world that moves.** After the first chapter, factions gain and lose stores, raids and blights come and go, and prices follow scarcity and your standing. Close the game and the valley carries on for a few days.
- **Optional AI.** With a local [Ollama](https://ollama.com), or a cloud provider you choose, NPCs get extra lines of small talk, reactions and tales. It is never required, never blocks the game and never changes the rules.
- **English and Italian.** The game starts in your browser's or system's language and can be switched in Settings at any time. The Italian text lives in `data/lang/it`, laid over the English data, and the tests check that nothing is left out.
- **Safe saves.** Every slot lives in one SQLite file written in transactions, with automatic backups and versioned migrations.

## Getting started

### Play online

Open **[tictacguy.github.io/code2quest](https://tictacguy.github.io/code2quest/)** in a desktop browser and play with the keyboard. Nothing to install. Desktop only, played with a keyboard: on phones and tablets the page explains this instead of starting the game. Your saves and settings stay in the browser you play in. To keep a copy, or to carry your game to another computer, use Export saves and Import saves in the game's settings. The optional AI is off online.

### Play on your computer

You need [Rust](https://rustup.rs) 1.91 or newer.

```sh
git clone https://github.com/tictacguy/code2quest.git
cd code2quest
cargo run --release
```

The game opens in your default browser. It still runs in the terminal you started it from, which shows its address; keep that window open while you play. To stop, quit from the game's menu or press Ctrl+C in that terminal: either way the game is saved first.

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

### Where your saves are

- macOS: `~/Library/Application Support/code2quest`
- Linux: `~/.local/share/code2quest` (or `$XDG_DATA_HOME/code2quest`)
- Windows: `%APPDATA%\code2quest`

Set `C2Q_HOME` to use another folder. The log there also records frame times and sizes for each session.

Online, the saves are kept in the browser's storage for the site. Clearing the site's data deletes them, so export them now and then if a game matters to you.

## AI providers

The model is optional and the default is always a local Ollama. A cloud provider is only used after you pick it in **AI Configuration** and agree to a warning.

| Provider | Setting | Key |
|---|---|---|
| Ollama (default) | endpoint and model, `http://localhost:11434` and `qwen2.5:3b` | none |
| OpenAI-compatible | base URL and model. Works with OpenAI, OpenRouter, LM Studio, vLLM, the llama.cpp server and other servers with the chat completions API | `C2Q_OPENAI_API_KEY`, optional for local servers |

Some examples of base URLs: `https://api.openai.com/v1`, `https://openrouter.ai/api/v1`, `http://localhost:1234/v1` (LM Studio), `http://localhost:8000/v1` (vLLM), `http://localhost:8080/v1` (llama.cpp).

**Keys.** Keys are read only from environment variables, when the game starts:

```sh
C2Q_OPENAI_API_KEY=... cargo run --release
```

They are never written to `ai.toml`, saves, the answer cache or logs, and the settings screen only shows whether a key is present. Keeping them in the system keychain is not supported yet; the environment is the only source.

**Privacy.** With a provider that is not on your computer, the context of each request leaves it: who is speaking, what they remember, recent events and your choices. Save files are never sent. The game asks before it uses such a provider, and asks again if you change the provider or its address. A server on `localhost` needs no confirmation. Each provider's own terms and prices apply.

**Limits.** Answers are capped at 300 tokens for cloud providers, and a run makes at most `max_cloud_calls` cloud calls (200 by default, in `ai.toml`). Rate limits and server errors are retried with a short wait (`max_retries` times, once by default), a refused key turns AI off for the session, and every answer goes through the same checks as a local one. On an OpenAI-compatible server the game asks for JSON mode and turns it off by itself if the server does not support it; streaming can be switched on in the settings.

## Status

Chapter 1 is complete and playable, from the prologue on Saltmere to the road east out of Thornwick, with two main quests and two bosses. After it, Reedholm and the Goblin Warren are open to explore. The Sunken Archive, with its generated floors, is shut for now, and the earlier villagers of Thornwick are away with their quests and bounties. The living world, the optional model, factions and regional events are in. Faction diplomacy, quests generated from scratch, sentient artifacts and the rest of the world are still to come. See [GAME_DESIGN.md](GAME_DESIGN.md) for the details.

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

The official game is made by Tommaso G. Bredariol. Bug reports and ideas are welcome through the [issue forms](https://github.com/tictacguy/code2quest/issues/new/choose); its story, characters and art are not open to outside changes.

## License

The code is MIT, see [LICENSE](LICENSE). The content (`data/`, `assets/`, the logo and pictures, the story) is [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), see [LICENSE-CONTENT](LICENSE-CONTENT). Credits are in [CREDITS.md](CREDITS.md).
