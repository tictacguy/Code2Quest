# Security policy

## Reporting a vulnerability

Please report security problems privately, not in a public issue. Use **Report a vulnerability** on the repository's [Security tab](https://github.com/tictacguy/Code2Quest/security/advisories/new). Include what you found, how to reproduce it and what an attacker could do with it.

You should get a first answer within a week. Once a fix is out, the report is credited in the advisory unless you prefer otherwise.

## Scope

- The `code2quest` command line tool: reading your project and git history, and writing the save file.
- The web game at https://tictacguy.github.io/Code2Quest/, in particular how it reads save files and what it stores in the browser.
- The GitHub Actions workflows in this repository.

Issues in third-party dependencies are best reported upstream. Tell us too if they affect Code2Quest.

## Design notes

- The CLI makes no network calls. The save file holds counts and names, never source code, commit messages or email addresses.
- The game is a static page with a strict Content-Security-Policy. Save files are read in the browser and treated as untrusted input: every field is checked and capped. Nothing is uploaded and there is no telemetry.

## Supported versions

Only the latest release of the CLI and the live version of the game get security fixes.
