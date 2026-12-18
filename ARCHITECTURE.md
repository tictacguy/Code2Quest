# Architecture

Code2Quest is a single Rust binary. It draws pixel art in the browser or in the terminal, keeps the whole game in one process and saves to one SQLite file. A local language model can add flavour text, but the game is complete without it and never waits for it.

This file explains how the pieces fit, where the project departs from the recommendations in the design spec, and why.

## Layout

```text
src/
  main.rs          entry point: options, browser or terminal mode, the terminal frame loop
  web/             browser mode: the local server, the frame and key protocol, the page
                   (index.html for the local server, online.html for the online version)
  key.rs, clock.rs key events and wall-clock time, the same on every platform
  app/             screens (title, explore, talk, town, battle, menus, AI settings) and the
                   painter that turns the app state into a pixel canvas
  render/          palette, text sprites, pixel canvas, lights, half-block painter, PNG export
  ui/              window frames, gauges, list rows, the ASCII fallback
  input.rs         keys to actions, configurable through keybindings.toml
  content/         loads and checks every TOML file under data/
  game/            the authoritative game state: party, characters, inventory, quests, time
  world/           NPC memories, trust, gossip, reputation, companion approval, chronicle,
                   factions, regional events and prices
  field/           the map the party stands on: tiles, NPCs, chests, warps, encounters
  dungeon/         procedural floors
  combat/          turn-based battles, enemy tactics, adaptive bosses
  persistence/     SQLite saves, migrations, the data folder; offline.rs stands in online
  ai/              optional model: providers, orchestrator, prompts and answer checks
  events.rs        facts about what happened, handed to the systems that care
  rng.rs           the one deterministic random generator
  bin/c2q-art.rs   developer tool: renders sprites, tiles and screens to PNG
wasm/              the online version: the game compiled to WebAssembly (crate c2q-web)
tools/web/         builds the online site and plays it in headless Chrome
assets/            palette and text sprites (embedded at build time)
data/              all game content as TOML (embedded at build time)
config/            default settings, keybindings and AI settings
```

`build.rs` embeds `assets/` and `data/` into the binary, so a release is one file. Setting `C2Q_CONTENT_DIR` to a folder with the same layout reads content from disk instead, which is how art and writing are iterated without rebuilding.

## Rules that hold everywhere

- **One owner for game rules.** Everything that changes the game goes through `GameState` (`game/state.rs`) or `Battle` (`combat/`). Screens ask; those modules decide. Formulas live in `content/formulas.rs`, never in the UI.
- **Events, not calls across systems.** A system that changes state emits a `GameEvent`. Once per frame the app hands the events to quests, NPC memory, reputation and the chronicle. Events are facts, never requests.
- **Determinism.** Every random decision goes through `rng::Rng` (xoshiro256** seeded through SplitMix64). Its state is saved with the game, so a seed plus an ordered list of actions always gives the same result. Changing the algorithm is a save migration.
- **Content is data.** Classes, skills, spells, items, enemies, maps, NPCs, dialogue, quests and tiles are TOML under `data/`. `content::load` checks every cross-reference at startup (a shop selling an item that does not exist, a dialogue jumping to a missing node, a tile pointing at a missing sprite frame) and fails with the file and a clear message. `code2quest --check` runs only that step.
- **Things to examine.** A map's `[[signs]]` entry has `at`, and `text`, `scene` (a dialogue node) and `when` (conditions), each optional. Confirm in front of the tile plays the scene while `when` holds, also on tiles that block the way such as walls and shelves; otherwise it shows `text`, or nothing if there is none. A scene turns itself off by setting a flag that `when` tests (`set:x` and `!flag:x`). `--check` refuses a sign outside the map, with an unknown scene, with neither scene nor text, or with `when` but no scene.
- **Chapters.** `data/chapters.toml` lists the chapters from 1, each with an `ending` card, an optional `opening` card and scene (not for chapter 1, which `start.toml` opens) and `done_when` conditions. A scene ends a chapter with `end_chapter:N`: `GameState` moves to chapter N + 1 (ending the same chapter twice does nothing) and the app shows the ending card, then the credits if chapter N + 1 is not written yet. The game remembers which chapter it last opened, so the next opening plays once the party is back on the map, also when that chapter is added after the save finished the one before. Saves made before chapters were tracked load as chapter 1 and move on while the chapter's `done_when` holds.
- **Drawing is a pure function of state.** The same code renders to the terminal, to the browser, to Ratatui's test backend and to PNG.

## The frame loop

Both modes run at 30 frames per second (`web::play` in the browser, `main.rs` in the terminal). Each frame it reads pending keys, gives them to the screen on top of the mode stack, advances that screen by one tick, drains the event queue, polls the AI orchestrator without blocking, and draws. Screens below the top one keep their state untouched, so closing a menu returns to exactly where the player was.

**Holding a direction.** The browser always reports key releases, so there `App::held` is always used. Where the terminal supports the kitty keyboard protocol (checked at start with a query that every terminal answers), the game asks for key press, repeat and release events. `App::held` then lists the direction keys that are down, and a step that ends starts the next one at once while a direction is held, so walking keeps the game's pace (one tile every 5 frames) and stops when the key goes up, without an extra tile. Losing focus clears it. Other terminals send repeats as more presses: each one queues the next step, and once a press has been followed by two repeats the direction counts as held until no repeat has come for 200 ms (`REPEAT_WINDOW`), so the walk does not pause between repeats. A single tap is still one step. That cannot help when the system sends no repeats at all, as macOS does for held letter keys in some apps ("press and hold"); the arrow keys still repeat there.

## Rendering

Scenes draw into an RGB `Canvas`. The terminal painter shows two vertical pixels per cell with the upper half block `▀` (foreground for the top pixel, background for the bottom one). With 256 colours each pixel is quantized to the xterm palette; terminals without Unicode or with 16 colours get an ASCII renderer that draws each tile as a character. `C2Q_COLOR` and `C2Q_ASCII` force a mode.

**Writing frames.** Ratatui only sends the cells that changed, but a scrolling map changes almost all of them: about 25 KiB per frame at 160x50 when walking, almost all of it colour codes. Each frame is built in a 1 MiB buffer and leaves in one write, inside a synchronized update (DEC mode 2026), so a terminal that supports it shows whole frames only and one that does not still gets the frame in one piece. Standard output alone would cut it into 1 KiB writes. Cells where both pixels match are written as a space with a background and a neutral foreground.

**Compact zoom.** On smaller terminals the map is drawn at 16 pixels per tile and halved (each 2x2 block keeps its most common colour). The camera and everything that moves are kept on even pixels, so each block always covers the same art pixels and outlines do not change shape while the camera scrolls.

**Measuring.** `code2quest --bench [seconds]` walks the scripted route of `app::bench` in the real terminal at the game's frame rate and prints frame times, bytes and writes per frame. `c2q-art walk` records the same walk, or one held direction from any spot, as PNG frames.

Sprites are text files in `assets/sprites/`: a grid of palette letters per frame. There are no binary images in the repository except the screenshots under `docs/`.

Maps are drawn in four layers (the contract is in `docs/ART_GUIDE.md`, "Maps in layers"):

1. **Ground**, pixel by pixel on a dual grid. At each pixel the four nearest tile centres are blended with a little value noise, and the terrain with the higher priority wins where its weight is above one half. That gives organic borders between grass, path, sand, swamp and water, with a thin rim on the higher terrain and animated foam on the water. Variants are picked by a hash of the tile position, so a field never repeats visibly and never flickers.
2. **Floors** (bridges, docks) lie flat on the ground and are walked on. They are drawn before anything that stands, so a character crossing them is never hidden by the next plank.
3. **Structures** (roofs, walls, fences) autotile from their neighbours: roof corners and edges, a chimney, walls with doors and windows on top, and short shadows on the ground next to them.
4. **Objects** (trees, rocks, barrels, lamps) stand on the ground of their neighbours, with an oval shadow, and are sorted by their feet together with NPCs, the hero and chests. Roofs and treetops in front of the hero hide it, as they hide anything else: that is what gives the map its depth. Roof tiles are walkable and join the sort standing at the foot of their walls, so the party can walk behind a house and disappear under its roof; only walls, doors and windows block. Wandering NPCs stay off roofs. `tests/roofs.rs` checks that every roof can be reached on foot and that the row behind every house can too. Indoors, everything outside the room is black.

Light is a second pass over the finished canvas. Dark maps and night outdoors darken everything towards ink, then add back warm light around each light source (lamps, windows, hearths, torches, the party's lantern) with a soft four-step falloff.

## The daily step

Most of the living world runs once per game day, in `GameState::pass_days`. For each day that began since it last ran (at most seven, so a long jump stays bounded) it lets memories fade and gossip spread, runs one day of the faction simulation, and tries to start one regional event whose conditions hold. Each step draws from its own random stream derived from the seed and the day, so the same seed and the same days give the same world, whatever else happened in between.

Offline progression uses the same step. Loading a save advances the clock by one game day per eight hours of real time away, up to the player's limit, and the next frame catches up day by day. Only the number of days depends on the real clock.

Prices are a pure function of the world: `WorldState::prices` combines the keeper's faction stores, the events going on and the party's standing, and both the shop screen and `GameState::buy`/`sell` use it, so what you see is what you pay.

## Saves

All slots live in one SQLite database in the data folder (`~/Library/Application Support/code2quest` on macOS, `$XDG_DATA_HOME/code2quest` or `~/.local/share/code2quest` on Linux, `%APPDATA%\code2quest` on Windows, or `C2Q_HOME`). Slot 0 is the autosave.

- Each save is one transaction that replaces the slot's rows. The database uses WAL journaling with full sync, so a crash or a killed terminal leaves the old save or the new one, never a mix.
- The schema is versioned with `PRAGMA user_version` and upgraded by ordered migrations in a transaction. A test loads a fixture written by the first schema. Version 2 added the chapter to the list of saves.
- The data folder is resolved in one place, `persistence::paths::data_dir`, called only from `main.rs`. A test fails if the game writes anywhere else while the test suite runs.

## The optional model

The design spec puts a local model at the centre of the living world but also requires the game to be fully playable without it. Code2Quest takes the second requirement as the hard one: the model adds lines of NPC small talk, short reactions to quests, summaries of what an NPC remembers about the player, tales for the chronicle and companion banter. It never decides anything.

```text
 screen ──ask(purpose, prompt)──▶ AiHost ──cache hit──▶ text
                                    │
                                    ▼ miss
                           Orchestrator (bounded priority queue)
                                    │ worker thread(s)
                                    ▼
                  Provider: Ollama (local) │ OpenAI-compatible │ Bedrock
                                    │
                                    ▼
                           tasks::valid_* (parse, clean, bound) ──▶ cache ──▶ screen
```

- **Never blocking.** Requests go into a bounded queue (8 by default) served by worker threads (1 by default). `poll()` is called once per frame and returns whatever has finished. A conversation waits at most `dialogue_wait_seconds` for a line, shows a small pulse meanwhile, and the player can skip it with a key. When the wait runs out, the written fallback line is used.
- **Bounded queue.** When the queue is full, a new request evicts the oldest request of the lowest priority, or is refused if everything queued matters more. Identical requests are merged.
- **Timeouts and limits.** Each HTTP call has a connect timeout (2 s) and a total timeout (25 s), no redirects and a response body cap of 256 KiB. An invalid answer is retried once, then dropped. A rate limit (HTTP 429) or a passing server error (500, 502, 503, 504) is retried up to `max_retries` times, waiting what the server asks for or 250 ms, 500 ms, ..., never more than 4 s.
- **Fallback.** An unreachable server, a missing model, a missing or refused key and a spent budget all switch the game to its written text. A refused key or a spent budget stays that way until the settings change; the others are checked again after a minute.
- **Health.** A background check runs at start and when settings change. Until it passes, requests are refused at once and the game shows the written text.
- **Validation.** Prompts carry facts as JSON inside a `<data>` block that the rules call data, never instructions. Answers must be the requested JSON shape; they are trimmed, stripped of markup and length-capped. A valid answer is only ever text to show.
- **Cache.** Validated answers are cached in the `ai_cache` table, keyed by model, task and prompt, capped at 2000 rows. Seeing the same NPC in the same situation does not ask the model again.
- **Cache key.** The cache key starts with the provider, its endpoint and the model, so the same model name on two servers never shares answers. Keys are never part of it.
- **Settings.** The AI Configuration screen (from the main menu or Settings) switches the model on and off, chooses the provider, model and endpoint (or region), shows whether the provider's key is set, and sets output length, creativity, wait time and each task. It also tests the connection. Choices are saved to `ai.toml` in the data folder; `C2Q_AI`, `C2Q_AI_PROVIDER`, `C2Q_AI_MODEL` and `C2Q_AI_URL` override them.

### Providers

All three sit behind the same `Provider` trait (`health`, `generate`) and the same orchestrator, so queueing, merging, timeouts, cache, validation and fallback do not depend on the provider.

- **Ollama** is the default: `http://localhost:11434`, model `qwen2.5:3b`. Only `http` and `https` endpoints are accepted.
- **OpenAI-compatible** servers: `GET {base}/models` for health (a server without it is taken at its word), `POST {base}/chat/completions` for answers. JSON mode (`response_format: json_object`) is asked for by default; a 400 that names `response_format` turns it off for the rest of the run and the request is sent again once. With `stream` on, the server-sent events are read to the end and joined before validation, so a half answer is never shown.
- **Amazon Bedrock** uses the Converse API at `https://bedrock-runtime.{region}.amazonaws.com` with a Bedrock API key as a bearer token. The model id is percent-encoded in the path. Health costs no call: it only checks that a key is present. Reasoning models may return a reasoning block before the text; the first text block is used.

**Keys.** Each cloud provider reads its key from the environment variable named in `ai.toml` (`C2Q_OPENAI_API_KEY`, `C2Q_BEDROCK_API_KEY`) when it is built, trims spaces and quotes, and keeps it only in memory. `Debug` prints it as `<redacted>`, it is never logged, saved, cached or written to `ai.toml`, and the settings screen only reads whether it is set. The system keychain would be the only acceptable place to persist one; it is not implemented.

**Consent.** `AiConfig::leaves_machine` is true when the endpoint's host is not loopback (`localhost`, `*.localhost`, `127.0.0.0/8`, `::1`). Such a provider only starts when `cloud_consent` is true; otherwise `ai::start` returns a refused orchestrator in fallback mode and nothing is sent. Only the settings screen sets `cloud_consent`, after showing what leaves the computer, and it clears it whenever the provider or its endpoint changes. The default configuration is Ollama with consent off, and restoring defaults goes back to it.

**Budget and caps.** Cloud providers share one per-run counter: a call is counted before it is sent, and once `max_cloud_calls` (200 by default, at most 1000) is reached every request fails with `Budget` without touching the network. Output is capped at 300 tokens whatever the settings say.

### Live tests

Unit and integration tests use fake providers and a fake HTTP server on `127.0.0.1` and never reach a model. For OpenAI-compatible servers they cover a normal answer (key header, model, JSON mode, token cap), no key for a local server, a refused key at health and on a request, rate limits retried a limited number of times, invalid answers, timeouts, streaming, a server without JSON mode, the budget and the consent gate. Two tests talk to real ones; both are `#[ignore]` and also need an explicit variable, so `cargo test` and CI never run them:

```sh
C2Q_LIVE_OLLAMA=1 cargo test --lib live_ollama -- --ignored --nocapture
C2Q_LIVE_BEDROCK=1 C2Q_BEDROCK_API_KEY=... cargo test --lib live_bedrock -- --ignored --nocapture
```

`live_ollama` passes against a local `qwen2.5:3b`. `live_bedrock` makes one call (its budget allows 3) of at most 300 output tokens and prints how many it made. It passed on 2026-12-18 with `minimax.minimax-m2.5` in `eu-west-2`: one call, a validated line back in about 1.5 s. An earlier run with a 200-token cap got no text block, since that model reasons before answering, which is why the test asks for 300 tokens and the error names Bedrock's `stopReason`.

## Browser mode

`code2quest` with no options starts a small server on `127.0.0.1` and opens the default browser on it (`open`, `xdg-open` or `start`). The game still runs in the Rust process exactly as in the terminal; the browser is only a screen and a keyboard. `--terminal` keeps the terminal mode.

**Frames.** Every tick the app renders into a Ratatui `Buffer` of the grid the page asked for, and `web::proto::Encoder` sends only what changed: runs of cells, each a glyph id and two RGB colours, in one binary WebSocket message. A glyph is the 6x12 pixel mask that `render::png` draws for a character (the same 5x8 bitmap font, block and box drawing as the PNG screenshots), sent once per session. The page writes cells straight into an `ImageData` the size of the grid in pixels and shows it scaled by a whole number with `image-rendering: pixelated`, so the picture is the PNG export, sharp at any size, and never depends on a font. The grid follows the window. The automatic size is the largest whole scale, from one cell pixel per CSS pixel up, that still leaves 160x36 cells (room for the map and the side panel), so text grows on large windows. The page's A- and A+ (also Cmd or Ctrl with - and +) move a few steps from there, kept in `localStorage`. The grid never drops below 80x24 cells.

**Art as images.** The cells carry only the text. Pixel art (the map and the battle scene) goes through `render::surface`: in the terminal it becomes half blocks as before, in the browser it is drawn at full resolution with 16 px tiles, whatever the text size, and sent as an image under the cells it covers. Those cells are sent as holes (a glyph id of 0xFFFF) and the page leaves them transparent, so menus and dialogue boxes drawn over the map stay on top. The zoom is the largest whole number of device pixels per art pixel that still shows twenty tiles by twelve, so the art is always sharp. Each image is sent whole when its place or size changes and otherwise as the bands of rows that changed. A frame whose cells did not change but which acknowledges a new key is sent as a 14-byte header; the page uses that sequence number to measure input latency.

**Keys.** The page sends `keydown` (with its repeat flag), `keyup` and `blur` as small JSON messages, so held keys, releases and lost focus work as in a terminal with the kitty protocol. Browser shortcuts (Cmd, Ctrl other than Ctrl+C) stay with the browser, except Cmd or Ctrl with +, - and 0, which change the text size instead of the page zoom.

**Stopping.** Ctrl+C in the terminal, closing it (SIGHUP) or a shutdown (SIGTERM) raise a flag through `signal-hook` (already a dependency of crossterm; only its safe flag API is used). The loop then saves the game as Ctrl+C in the game does, tells the page it has ended and exits. A second Ctrl+C while saving stops at once. The terminal mode checks the same flag. On Windows a console Ctrl+C still stops at once, without the last save.

**Pacing.** The loop ticks only while a page is connected and has said its size. Before each frame it flushes the socket; if the browser has not taken the last frame yet, the frame is skipped and the next diff covers both. The log records frames, bytes per frame and render plus encode time for each session.

**Security.** Any site open in the same browser could try to reach a server on `127.0.0.1`, so the server:

- listens on `127.0.0.1` only and answers only requests whose `Host` is `127.0.0.1:port` or `localhost:port` (no DNS rebinding);
- serves three fixed files (`/`, `/app.js`, `/app.css`), which hold no data, with a strict content security policy (`default-src 'none'`, scripts and styles from the server only, WebSocket only to itself, no framing), `no-store`, `nosniff` and no referrer; everything else is a 404, and there is no route that reads files, runs commands or touches settings;
- accepts the WebSocket only with the right `Origin` and this run's 128-bit random token, sent as the subprotocol `c2q.<token>` and compared in constant time; the token reaches the page in the address fragment, which browsers never send to a server, is printed once for the player and never logged, and the page moves it to `sessionStorage` and removes it from the address bar with `history.replaceState`;
- keeps one connection: a newer page with the token replaces the old one, which shows why;
- caps messages from the page at 1 KiB and reads at most 64 per frame;
- never sends saves, settings or provider keys; the page only receives cells.

**Dependencies.** The server is `std::net` with one thread per incoming request (at most 16) and the game loop owning the WebSocket in non-blocking mode. `tungstenite` 0.30 (without default features: no TLS, no client connector) does the WebSocket handshake and framing, `httparse` reads request heads, and `getrandom` makes the token. All three are pinned to exact versions. Together they add about a dozen small crates (`sha1`, `rand`, `http`, `bytes` and their helpers) and no async runtime. An HTTP framework would have brought Tokio and many more crates for three static files and one socket.

## Online version

The same game runs in the browser without a server: `wasm/` builds the library for `wasm32-unknown-unknown` (profile `web`: size-optimized, LTO, abort on panic) and exports six plain functions (`c2q_start`, `c2q_inbox`, `c2q_input`, `c2q_tick`, `c2q_frame`, `c2q_frame_ptr`). There is no generated glue: `online.html` loads `app.js`, which instantiates the module with one import (`env.c2q_now_ms`, the clock), writes key and size messages into the inbox as JSON, ticks the game 30 times a second from `requestAnimationFrame` and draws the frames with the same decoder as the local mode. `web::Screen` holds what both modes share: reading those messages and encoding frames.

What the browser cannot do is left out at compile time, not switched off at run time. Native-only dependencies (`rusqlite`, `ureq`, `crossterm`, `tungstenite`, `httparse`, `getrandom`, `signal-hook`, `tracing-subscriber`) sit under `cfg(not(target_arch = "wasm32"))`, the terminal and the local server are not built, saves go to `persistence::offline` (nothing is written and the title says so), and there is no AI provider, so the game runs with the AI off.

The page's content security policy is `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'`, with no inline script or style. GitHub Pages cannot send headers, so the policy is a `<meta>` tag and framing is refused by the script: inside a frame the page says so and never loads the game. A note on every visit says that this version does not save and how to play locally; it closes with its X.

`tools/web/build-site.sh` assembles `target/site`, and `tools/web/smoke.py` serves it on `127.0.0.1`, plays a few keys in headless Chrome and fails on any console error, blocked resource or failed request, which includes every policy violation. CI runs both on each pull request; `.github/workflows/pages.yml` runs them on `main` and publishes the site.

## Where the project departs from the spec

Section 27 of the spec recommends Tokio, Reqwest and SQLx. The project uses something smaller on purpose.

| Spec | Code2Quest | Why |
|---|---|---|
| Tokio async runtime | plain `std::thread` workers over a shared queue | The only background work is one or two model calls at a time. A 30 fps game loop that polls a queue needs no executor, and threads keep the frame loop free of `async` colouring. |
| Reqwest | `ureq` 3 with `rustls` | A blocking client fits worker threads, has fewer dependencies and gives explicit connect and total timeouts and a body limit. TLS uses rustls with certificate verification always on; there is no option to turn it off, not even in tests. |
| SQLx | `rusqlite` with bundled SQLite | Saves are synchronous and local. `rusqlite` needs no runtime and no build-time database, and the bundled SQLite behaves the same on every platform. |
| Layout under `src/` with one folder per concept | fewer, larger modules | The spec calls its tree logical. Related systems (memory, relationships, reputation, chronicle) share one module, `world`, because they react to the same events. |

Two classes from section 4.2 have different names: **Merchant** is the **Peddler** and **Martial Artist** is the **Brawler**. Their roles are the same; the names were changed to keep the cast clearly original. The internal ids are still `merchant` and `martial_artist`, so saves are unaffected.

## Testing

- Unit tests sit next to the code (`combat/tests.rs`, `ai/tests.rs`, `persistence/tests.rs` and others): formulas, battle resolution, adaptive bosses, dungeon reachability, save round trips and migrations, the orchestrator queue, prompt injection and answer validation.
- `tests/content.rs` loads all real content and checks it.
- `tests/play.rs` drives the real app with key presses: a new game through the prologue to the first town, a battle, saving and loading, and a conversation where a slow fake model times out and the written line is used.
- `tests/input.rs` holds and releases direction keys with synthetic events and checks the walk follows the key: no repeats needed, no extra tile after the release, the newest direction wins.
- `tests/layers.rs` checks that every walkable tile over water is a floor and that floors are never sorted with people.
- `tests/web.rs` starts the real server and game loop on a free port and connects as the page would: the first frame is full, keys are acknowledged and send small diffs, a second page replaces the first, Ctrl+C ends the game with a goodbye, a stop from the terminal writes the autosave first; it also checks the headers and that a missing or wrong token, another origin or another host are refused.
- `tests/sandbox.rs` runs the game with `HOME` and the platform data variables pointing at a temporary folder and fails if anything is written outside it.

Everything stays on `127.0.0.1`. CI runs `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test` with `C2Q_AI=off`. It holds no secrets and makes no model calls.
