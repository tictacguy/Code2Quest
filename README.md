# code2quest

A small Python CLI that turns coding into a game. The idea: read a Python project, turn each function into a "quest", give you XP for your git commits and hand out a daily challenge.

This is an unfinished prototype from 2025. Only `daily` works end to end. `status` prints a fixed placeholder, and `init`, `scan` and `git-stats` stop with an error because parts of the engine were never written (`GameEngine._has_git` and `CodeAnalyzer.run_scan`).

## Install

```bash
pip install -e .
pip install gitpython   # used by the git integration
```

## Commands

```bash
code2quest daily              # today's challenge (the same for everyone on a given day)
code2quest status             # placeholder
code2quest init <path>        # not working yet
code2quest scan <path>        # not working yet
code2quest git-stats          # not working yet
```

## How the game is meant to work

- Every function found by the parser becomes a quest named after it (`load_data` becomes "Load Data Quest").
- Git commits give 10 XP per changed file, plus a bonus of 50 XP times the streak for commits on consecutive days.
- You level up when your XP reaches 1000 times your current level.
- The daily challenge is picked at random from a short list, seeded with the date.

## License

MIT
