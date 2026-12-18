# Security policy

## Reporting a vulnerability

Please report security problems privately, not in a public issue. Use **Report a vulnerability** on the repository's [Security tab](https://github.com/tictacguy/Code2Quest/security/advisories/new). Include what you found, how to reproduce it and what an attacker could do with it.

You should get a first answer within a week. Once a fix is out, the report is credited in the advisory unless you prefer otherwise.

## Scope

- The `code2quest` game binary: reading content, saves and settings, and talking to a model server.
- The GitHub Actions workflows in this repository.

Issues in third-party dependencies are best reported upstream. Tell us too if they affect Code2Quest.

## Design notes

- The game makes no network calls unless the optional model is on. By default it talks only to a local Ollama server at `http://localhost:11434`. There is no telemetry.
- Model answers are untrusted input. They are parsed as JSON, cleaned, length-capped and only ever shown as text; they never change game state. Facts sent to the model sit in a data block the prompt treats as data, not instructions.
- HTTP uses rustls with certificate verification always on, explicit connect and total timeouts and a cap on response size.
- Saves are a local SQLite file written in transactions. Settings files are checked on load; a broken one falls back to defaults with a warning.
- Keys for optional providers are read from environment variables, never from files in the repository.

## Supported versions

Only the latest release gets security fixes.
