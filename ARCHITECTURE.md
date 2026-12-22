# Architecture

Code2Quest is a single Rust binary. It draws pixel art in the browser, keeps the whole game in one process and saves to one SQLite file. A local language model can add flavour text, but the game is complete without it and never waits for it.

This file explains how the pieces fit, where the project departs from the recommendations in the design spec, and why.

## Layout

```text
src/
  main.rs          entry point: options, the local browser mode
  web/             browser mode: the local server, the frame and key protocol, the page
                   (index.html for the local server, online.html for the online version)
  key.rs, clock.rs key events and wall-clock time, the same on every platform
  app/             screens (title, explore, talk, town, battle, menus, AI settings) and the
                   painter that turns the app state into a pixel canvas
  render/          palette, text sprites, pixel canvas, lights, image surface, PNG export
  ui/              window frames, gauges, list rows
  input.rs         keys to actions, configurable through keybindings.toml
  content/         loads and checks every TOML file under data/
  game/            the authoritative game state: party, characters, inventory, quests, time
  world/           NPC memories, trust, gossip, reputation, companion approval, chronicle,
                   factions, regional events and prices
  field/           the map the party stands on: tiles, NPCs, chests, warps, encounters
  dungeon/         procedural floors
  combat/          turn-based battles, enemy tactics, adaptive bosses
  persistence/     SQLite saves, migrations, the data folder; online, offline.rs and the cassette
  ai/              optional model: providers, orchestrator, prompts and answer checks
  events.rs        facts about what happened, handed to the systems that care
  lang.rs          languages: the one in use and the interface text in it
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
- **Examining a kind of tile.** `data/examine.toml` gives a kind of tile its text on Enter, one `[tiles.<id>]` table with its lines. A sign at that spot comes first. `--check` refuses a table for a tile that does not exist or with no lines, and an Italian table with no English one.
- **Places.** A map joins a place with `place = "<id>"`, and `data/places.toml` gives each place its name, its board (`village`, `dungeon`, `castle` or `wild`, from `banners.sprite`) and its emblem (a frame of `emblems.sprite`). Arriving from a map of another place, or of none, shows the place's banner once the scene is out of black, for `BANNER_FRAMES` (`app::banner`). Starting a game or loading one shows none.
- **Chapters.** `data/chapters.toml` lists the chapters from 1, each with an `ending` card, an optional `opening` card and scene (not for chapter 1, which `start.toml` opens) and `done_when` conditions. A scene ends a chapter with `end_chapter:N`: `GameState` moves to chapter N + 1 (ending the same chapter twice does nothing) and the app shows the ending card, then the credits if chapter N + 1 is not written yet. The game remembers which chapter it last opened, so the next opening plays once the party is back on the map, also when that chapter is added after the save finished the one before. Saves made before chapters were tracked load as chapter 1 and move on while the chapter's `done_when` holds.
- **Opening of a new game.** The scene that opens a new game can have a `[scene.prelude]` table: its `lines` and how long each part lasts, in milliseconds (`black_ms`, `text_in_ms`, `text_ms`, `text_out_ms`, `after_ms`, `rise_ms`). The screen stays black, the lines fade in near the top and out again, then the scene's first frame rises out of black, and only then do its words start (`app::talk`). Any key or a click skips to that moment. Loading a game never shows it, and the time played does not count it. `--check` refuses a prelude with no lines, an empty line, or longer than 20 seconds.
- **Drawing is a pure function of state.** The same code renders to the browser, to a plain cell buffer in tests and to PNG.

## The frame loop

The game runs at 30 frames per second (`web::play` locally, `c2q_tick` online). Each frame it reads pending keys, gives them to the screen on top of the mode stack, advances that screen by one tick, drains the event queue, polls the AI orchestrator without blocking, and draws. Screens below the top one keep their state untouched, so closing a menu returns to exactly where the player was.

**Holding a direction.** The page reports key presses, repeats and releases. `App::held` lists the direction keys that are down, and a step that ends starts the next one at once while a direction is held, so walking keeps the game's pace (one tile every 5 frames) and stops when the key goes up, without an extra tile. Repeats of a direction key are ignored, so they never queue a step that outlasts the key. Losing focus clears it.

## Rendering

Scenes draw into an RGB `Canvas`, which `render::surface` sends to the browser as an image under the text (see [Browser mode](#browser-mode)). The map and the battle scene fill their area at the largest whole zoom; small art (portraits, the hero in the character creator, the bestiary and the title scene) uses square pixels half a cell tall. The interface's own small art (the side panel's icons, bars, portraits and map) is drawn at one art pixel per pixel of the font (`Surface::paint_fine`), so an icon or a bar sits on the same rows as the capitals of the text beside it.

**People of any size.** A person takes one tile on the map, whatever the size of its sprite: it stands centred on the tile with its feet on the tile's bottom edge, collides on that tile only, and is sorted by its feet, so a taller sprite reaches into the tile above and a wider one spills over both sides without blocking anything. Every person sprite has `<dir>_0` and `<dir>_1`; `<dir>_2` and `<dir>_3` (a four-frame walk, one frame per half tile) and `<dir>_idle_0` and `<dir>_idle_1` are optional, and a sprite without them moves as before. Portraits are the top of `down_0`, as tall as the sprite is wide, and portraits, the menu figure and the creator preview are drawn with `Surface::paint_fit` at the largest whole zoom that fits their box. A class may name the hero's sprite (`sprite` in `classes.toml`, `hero` by default): `--check` refuses one that is missing or lacks a frame and warns when an appearance choice would change nothing on it, and a game saved in the generic sprite moves to its class's own when loaded.

**Measuring.** The log records frame times and sizes for each session. `c2q-art walk` records a scripted walk round the village square (`app::demo::Walker`), or one held direction from any spot, as PNG frames drawn as the browser shows them.

Sprites are text files in `assets/sprites/`: a grid of palette letters per frame. There are no binary images in the repository except the screenshots under `docs/`.

Maps are drawn in four layers (the contract is in `docs/ART_GUIDE.md`, "Maps in layers"):

1. **Ground**, pixel by pixel on a dual grid. At each pixel the four nearest tile centres are blended with a little value noise, and the terrain with the higher priority wins where its weight is above one half. That gives organic borders between grass, path, sand, swamp and water, with a thin rim on the higher terrain and animated foam on the water. Variants are picked by a hash of the tile position, so a field never repeats visibly and never flickers.
2. **Floors** (bridges, docks) lie flat on the ground and are walked on. They are drawn before anything that stands, so a character crossing them is never hidden by the next plank.
3. **Structures** (roofs, walls, fences) autotile from their neighbours: roof corners and edges, a chimney, walls with doors and windows on top, and short shadows on the ground next to them.
4. **Objects** (trees, rocks, barrels, lamps) stand on the ground of their neighbours, with an oval shadow, and are sorted by their feet together with NPCs, the hero and chests. Roofs and treetops in front of the hero hide it, as they hide anything else: that is what gives the map its depth. Roof tiles are walkable and join the sort standing at the foot of their walls, so the party can walk behind a house and disappear under its roof; only walls, doors and windows block. Only the top row of a roof can be walked on; `Content::walk_at` holds the rule. Wandering NPCs stay off roofs. `tests/roofs.rs` checks that every roof can be reached on foot and that the row behind every house can too. Indoors, everything outside the room is black.

**Biomes.** A map may name a biome (`biome = "autumn"` in its file). Each biome is a file, `assets/palettes/<id>.toml`, in the format of `palette.toml` but listing only the keys it recolours. Keys, indices and names stay those of the base palette, so a tile drawn once works in every biome, and adding a biome needs no code.
The biome colours everything that comes from `tiles.toml`: ground, decals, floors, structures, objects and roofs, plus the minimaps. People, chests and the interface always use the base palette (after dark outdoors with a light cool tint), so the hero and the appearance choices look the same everywhere (`Item::scenery`).
The scene is drawn in the biome first; outdoors at dusk, night and dawn the colours from `assets/dusk/`, `assets/night/` and `assets/dawn/` go on top of it, and lights come last.
`--check` refuses a map whose biome has no file, and a biome file with a key missing from the base, a key listed twice or a bad colour. It warns when a biome recolours a key that no tile uses.
A battle can read the biome of the map it starts on from `Field::biome`, and get the colours with `Art::scene_palette`.

Outdoors, the time of day is a change of colour, not a veil. Dusk, night and dawn each have files in `assets/dusk/`, `assets/night/` and `assets/dawn/` (`<biome>.toml`, or `default.toml` for the base palette and any biome without its own) that list the keys that change, in the biome format, and go on top of the map's day palette: first the biome, then the hour. Keys a file does not list keep their day colour, and an hour with no file at all looks like the day. Dusk holds from 18:00 to 19:00 and dawn from 5:00 to 6:00, and the colours move minute by minute between day, dusk, night and dawn, so nothing jumps (`render::sky`). Tiles that give light (windows, lamps, hearths, torches) keep the day's gold, lemon and flame, so those files may change them elsewhere, and from dusk to dawn each of them casts an amber pool that fades out in three dithered steps, strongest at night. A file may also tint people and chests (`people = { hex, amount }`); at night they take a light cool tint unless the night file says otherwise. Moonlight, fireflies and sparkles on water are drawn at night only (`app::night`). Dark maps and dungeons still darken towards ink, with warm light around each source and around the party's lantern, in a four-step falloff.

## Languages

The game is written in English and can also be played in Italian, chosen in the settings (`auto` follows the system's language on a computer and the browser's online). Data and code are translated separately:

- **Data.** `data/lang/it/` mirrors `data/` with only ids and text: `data/lang/it/npcs/thornwick.toml` translates `data/npcs/thornwick.toml`. `Content::load_lang` lays each translation over its English file before reading it (`content::overlay`): tables match by key, lists of tables by `id` or else by position, and a string or a list of strings replaces the English. Only the keys in `overlay::TEXT_KEYS` can be translated, ids never change and `{placeholders}` must stay, so a translation cannot alter how the game plays. Whatever is missing stays in English, and `--check` loads every language and says how many texts are left.
- **Code.** A sentence in the code goes through `lang::tr("New Game")`, or `lang::trf` when it has `{placeholders}`, written with the literal at the call so the tests can find it. The English is its own key in `data/lang/it/ui.toml`. A test fails when a sentence in the code has no Italian there, or when that file translates a sentence the code no longer asks for; `C2Q_LANG_KEYS=file cargo test --test lang` writes the ones still missing.

The language in use belongs to the thread that runs the game: `App` sets it each time it ticks, draws or takes a key. Changing it in the settings reloads the content in the new language at once and renames the map on screen; the game in progress keeps going, since it refers to content by id. Messages, memories and the chronicle are kept as written, in the language of the moment. When the language is Italian, the optional model is asked to write in Italian too.

The rules never read a text: they compare ids (a shop's `keeper`, a faction's `kind`, the map an enemy was beaten on), and a word shown to the player comes from an id at the moment it is drawn (`Status::label`, `Element::label`, why saving is off). `logic_does_not_depend_on_language` in `tests/lang.rs` holds to this: it disguises every text of the data, plays the same battle, purchases, talks and ten days of the world in both languages, and compares the two game states.

## The daily step

Most of the living world runs once per game day, in `GameState::pass_days`. For each day that began since it last ran (at most seven, so a long jump stays bounded) it lets memories fade and gossip spread, runs one day of the faction simulation, and tries to start one regional event whose conditions hold. Each step draws from its own random stream derived from the seed and the day, so the same seed and the same days give the same world, whatever else happened in between.

Offline progression uses the same step. Loading a save advances the clock by one game day per eight hours of real time away, up to the player's limit, and the next frame catches up day by day. Only the number of days depends on the real clock.

Prices are a pure function of the world: `WorldState::prices` combines the keeper's faction stores, the events going on and the party's standing, and both the shop screen and `GameState::buy`/`sell` use it, so what you see is what you pay.

## Saves

All slots live in one SQLite database in the data folder (`~/Library/Application Support/code2quest` on macOS, `$XDG_DATA_HOME/code2quest` or `~/.local/share/code2quest` on Linux, `%APPDATA%\code2quest` on Windows, or `C2Q_HOME`). Slot 0 is the autosave.

- Each save is one transaction that replaces the slot's rows. The database uses WAL journaling with full sync, so a crash or a killed process leaves the old save or the new one, never a mix.
- The schema is versioned with `PRAGMA user_version` and upgraded by ordered migrations in a transaction. A test loads a fixture written by the first schema. Version 2 added the chapter to the list of saves.
- The game state carries its own version, `SAVE_VERSION`, and a game refuses a save newer than itself instead of loading it wrongly. Version 2 records the maps' layout each save was made on.
- A loaded game always stands somewhere real (`field::settle`). When maps are redrawn, `data/save_moves.toml` raises `layout` and lists where a party saved inside a rectangle of the old map lands, so older saves move with it, their last inn too. A position on a map that is gone or on a tile that cannot be walked goes to the last inn, and failing that to the start. Flags and opened chests are kept by id, so they survive both.
- The data folder is resolved in one place, `persistence::paths::data_dir`, called only from `main.rs`. A test fails if the game writes anywhere else while the test suite runs.
- Online the slots live in memory (`persistence::offline`) and the page keeps them in the browser's `localStorage` as one JSON text, the cassette (`persistence::cassette`): its own version (`c2q`, apart from `SAVE_VERSION`), every setting, and slots 0 to 5 with the whole game state. Export and Import, in the game's settings, move the same text as a file. A cassette is never trusted: a text over 5 MiB is not read, a slot that does not read, comes from a newer game or names a class, skill, item or enemy the content lacks is left out while the others load, settings are taken one at a time, and the list of saves is made from the games, not from the file. A slot left out of the browser's own cassette is written back as it was, so opening an older page does not lose a newer game; from an imported file it is dropped, and the player is told how many were left out. When the tab is hidden or closed, the game is written to the autosave slot if the player could save from the menu at that moment.

## The optional model

The design spec puts a local model at the centre of the living world but also requires the game to be fully playable without it. Code2Quest takes the second requirement as the hard one: the model adds lines of NPC small talk, short reactions to quests, summaries of what an NPC remembers about the player, tales for the chronicle and companion banter. It never decides anything.

```text
 screen ──ask(purpose, prompt)──▶ AiHost ──cache hit──▶ text
                                    │
                                    ▼ miss
                           Orchestrator (bounded priority queue)
                                    │ worker thread(s)
                                    ▼
                  Provider: Ollama (local) │ OpenAI-compatible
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
- **Settings.** The AI Configuration screen (from the main menu or Settings) switches the model on and off, chooses the provider, model and endpoint, shows whether the provider's key is set, and sets output length, creativity, wait time and each task. It also tests the connection. Choices are saved to `ai.toml` in the data folder; `C2Q_AI`, `C2Q_AI_PROVIDER`, `C2Q_AI_MODEL` and `C2Q_AI_URL` override them.

### Providers

Both sit behind the same `Provider` trait (`health`, `generate`) and the same orchestrator, so queueing, merging, timeouts, cache, validation and fallback do not depend on the provider.

- **Ollama** is the default: `http://localhost:11434`, model `qwen2.5:3b`. Only `http` and `https` endpoints are accepted.
- **OpenAI-compatible** servers: `GET {base}/models` for health (a server without it is taken at its word), `POST {base}/chat/completions` for answers. JSON mode (`response_format: json_object`) is asked for by default; a 400 that names `response_format` turns it off for the rest of the run and the request is sent again once. With `stream` on, the server-sent events are read to the end and joined before validation, so a half answer is never shown.

An `ai.toml` that names a provider the game no longer offers still loads: AI goes off with Ollama chosen, any cloud consent is cleared, a warning goes to the log, and the next save drops the old settings (`AiConfig::known_provider`).

**Keys.** An OpenAI-compatible provider reads its key from the environment variable named in `ai.toml` (`C2Q_OPENAI_API_KEY`) when it is built, trims spaces and quotes, and keeps it only in memory. `Debug` prints it as `<redacted>`, it is never logged, saved, cached or written to `ai.toml`, and the settings screen only reads whether it is set. The system keychain would be the only acceptable place to persist one; it is not implemented.

**Consent.** `AiConfig::leaves_machine` is true when the endpoint's host is not loopback (`localhost`, `*.localhost`, `127.0.0.0/8`, `::1`). Such a provider only starts when `cloud_consent` is true; otherwise `ai::start` returns a refused orchestrator in fallback mode and nothing is sent. Only the settings screen sets `cloud_consent`, after showing what leaves the computer, and it clears it whenever the provider or its endpoint changes. The default configuration is Ollama with consent off, and restoring defaults goes back to it.

**Budget and caps.** Cloud providers share one per-run counter: a call is counted before it is sent, and once `max_cloud_calls` (200 by default, at most 1000) is reached every request fails with `Budget` without touching the network. Output is capped at 300 tokens whatever the settings say.

### Live tests

Unit and integration tests use fake providers and a fake HTTP server on `127.0.0.1` and never reach a model. For OpenAI-compatible servers they cover a normal answer (key header, model, JSON mode, token cap), no key for a local server, a refused key at health and on a request, rate limits retried a limited number of times, invalid answers, timeouts, streaming, a server without JSON mode, the budget and the consent gate. One test talks to a real one; it is `#[ignore]` and also needs an explicit variable, so `cargo test` and CI never run it:

```sh
C2Q_LIVE_OLLAMA=1 cargo test --lib live_ollama -- --ignored --nocapture
```

`live_ollama` passes against a local `qwen2.5:3b`.

## Browser mode

`code2quest` with no options starts a small server on `127.0.0.1` and opens the default browser on it (`open`, `xdg-open` or `start`). The game runs in the Rust process; the browser is only a screen and a keyboard.

**Frames.** Every tick the app renders into a Ratatui `Buffer` of the grid the page asked for, and `web::proto::Encoder` sends only what changed: runs of cells, each a glyph id and two RGB colours, in one binary WebSocket message. A glyph is the 6x12 pixel mask that `render::png` draws for a character (the same 5x8 bitmap font, block and box drawing as the PNG screenshots), sent once per session. The page writes cells straight into an `ImageData` the size of the grid in pixels and shows it scaled by a whole number with `image-rendering: pixelated`, so the picture is the PNG export, sharp at any size, and never depends on a font. The grid follows the window. The automatic size is the largest whole scale, from one cell pixel per CSS pixel up, that still leaves 160x36 cells (room for the map and the side panel), so text grows on large windows. The page's A- and A+ (also Cmd or Ctrl with - and +) move a few steps from there, kept in `localStorage`. The grid never drops below 80x24 cells.

**Art as images.** The cells carry only the text. Pixel art (the map and the battle scene) goes through `render::surface`: it is drawn at full resolution with 16 px tiles, whatever the text size, and sent as an image under the cells it covers. Those cells are sent as holes (a glyph id of 0xFFFF) and the page leaves them transparent, so menus and dialogue boxes drawn over the map stay on top. The zoom is the largest whole number of device pixels per art pixel that still shows twenty tiles by twelve, so the art is always sharp. Each image is sent whole when its place or size changes and otherwise as the bands of rows that changed. A frame whose cells did not change but which acknowledges a new key is sent as a 14-byte header; the page uses that sequence number to measure input latency.

**Keys.** The page sends `keydown` (with its repeat flag), `keyup` and `blur` as small JSON messages, so held keys, releases and lost focus are known exactly. Browser shortcuts (Cmd, Ctrl other than Ctrl+C) stay with the browser, except Cmd or Ctrl with +, - and 0, which change the text size instead of the page zoom.

**Clicks.** While drawing, a screen records which cells can be clicked and the action each one presses (`App::hits`; today the side panel's buttons). A frame lists those areas whenever they change, so the page shows a pointer over them, sends `{"t":"click","x":col,"y":row}` only for a click inside one, and lets a double click there count as two presses instead of toggling full screen. The game looks the cell up in the screen it last drew and presses that action, exactly as its key would.

**Stopping.** Ctrl+C in the terminal the game was started from, closing it (SIGHUP) or a shutdown (SIGTERM) raise a flag through `signal-hook` (only its safe flag API is used). The loop then saves the game as Ctrl+C in the game does, tells the page it has ended and exits. A second Ctrl+C while saving stops at once. On Windows a console Ctrl+C still stops at once, without the last save.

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

The same game runs in the browser without a server: `wasm/` builds the library for `wasm32-unknown-unknown` (profile `web`: size-optimized, LTO, abort on panic) and exports plain functions: `c2q_start`, `c2q_inbox`, `c2q_input`, `c2q_tick`, `c2q_frame` and `c2q_frame_ptr` to play, and `c2q_reserve`, `c2q_restore`, `c2q_import`, `c2q_imported`, `c2q_saved`, `c2q_out_ptr`, `c2q_autosave` and `c2q_request` for the saves (see Saves). There is no generated glue: `online.html` loads `app.js`, which instantiates the module with one import (`env.c2q_now_ms`, the clock), writes key, click and size messages into the inbox as JSON, ticks the game 30 times a second from `requestAnimationFrame` and draws the frames with the same decoder as the local mode. `web::Screen` holds what both modes share: reading those messages and encoding frames.

What the browser cannot do is left out at compile time, not switched off at run time. Native-only dependencies (`rusqlite`, `ureq`, `tungstenite`, `httparse`, `getrandom`, `signal-hook`, `tracing-subscriber`) sit under `cfg(not(target_arch = "wasm32"))`, the local server is not built, saves go to `persistence::offline` and the page keeps them, and there is no AI provider, so the game runs with the AI off.

The page's content security policy is `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'`, with no inline script or style. GitHub Pages cannot send headers, so the policy is a `<meta>` tag and framing is refused by the script: inside a frame the page says so and never loads the game. A note on every visit says that the saves stay in this browser, that exporting them keeps a copy, and links to the instructions for playing locally; it closes with its X. Like the page's own messages and the tooltips of its buttons, it follows the language saved in the cassette, or else the browser's. The page keeps the cassette in `localStorage` under `c2q.saves` and hands it to `c2q_restore` before the first tick; a cassette the game cannot read is moved to `c2q.saves.unreadable` instead of being written over, and if there is no room for that copy it stays where it is and the visit saves only to exported files. A file to import is refused by size before it is read.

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
