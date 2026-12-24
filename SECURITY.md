# Security policy

## Reporting a vulnerability

Please report security problems privately, not in a public issue. Use **Report a vulnerability** on the repository's [Security tab](https://github.com/tictacguy/code2quest/security/advisories/new). Include what you found, how to reproduce it and what an attacker could do with it.

You should get a first answer within a week. Once a fix is out, the report is credited in the advisory unless you prefer otherwise.

## Scope

- The `code2quest` game binary: reading content, saves and settings, and talking to a model server.
- The online version at tictacguy.github.io/code2quest, built from `wasm/` and `src/web/page/`.
- The GitHub Actions workflows in this repository.

Issues in third-party dependencies are best reported upstream. Tell us too if they affect Code2Quest.

## Design notes

- The game makes no network calls unless the optional model is on. By default it talks only to a local Ollama server at `http://localhost:11434`. A cloud provider (any OpenAI-compatible server) is only used after the player picks it and agrees to a warning that conversation context leaves the computer. There is no telemetry.
- Model answers are untrusted input. They are parsed as JSON, cleaned, length-capped and only ever shown as text; they never change game state. Facts sent to the model sit in a data block the prompt treats as data, not instructions.
- HTTP uses rustls with certificate verification always on, explicit connect and total timeouts and a cap on response size.
- Saves are a local SQLite file written in transactions. Settings files are checked on load; a broken one falls back to defaults with a warning.
- Browser mode serves the game only on `127.0.0.1`, checks `Host` and `Origin`, and needs a random 128-bit token per run for the WebSocket (details in ARCHITECTURE.md, "Browser mode"). Known limit: to open the browser, the address with the token is passed for a moment as an argument to `open`, `xdg-open` or `start`, where another user of the same computer could see it in the process list. On a single-user computer this does not matter; on a shared one, start with `--no-browser` and open the printed address yourself.
- The online version is static files on GitHub Pages. It keeps saves and settings only in the browser's own storage and in files the player exports, makes no requests beyond its own files (`connect-src 'self'`), has no AI provider and no keys, and refuses to start inside a frame. Its content security policy allows no inline code; `'wasm-unsafe-eval'` is there only to compile the game's own WebAssembly. A file the player imports is treated as untrusted: anything over 5 MB is refused before it is read, and every slot in it is checked against the game's content (party, classes, skills, items, bestiary) before it is kept. The browser's storage belongs to the whole `tictacguy.github.io` origin, so every page published there could read the saves; today all of them are this account's own projects.
- Keys for cloud providers are read only from environment variables. They are never written to settings, saves, the answer cache or logs, and are redacted from debug output.

## Supported versions

Only the latest release gets security fixes.
