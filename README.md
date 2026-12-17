# Code2Quest

A small command line tool that turns coding into a game. It reads a Python project, turns each function into a quest rated by how tangled it is, gives you XP for your git commits and hands out a daily challenge.

A pixel art game that runs in the browser and plays on top of this data is in the works. Until then, the CLI is the whole thing.

## Install

Requires Python 3.10 or newer and `git` on your PATH.

```bash
git clone https://github.com/tictacguy/Code2Quest.git
cd Code2Quest
pip install -e .
```

## Commands

Every command that takes a path defaults to the current folder.

```bash
code2quest init [PATH] --player Ada   # name your hero; settings go in .code2quest/, ignored by git
code2quest scan [PATH] --top 20       # list the quests found in the code, hardest first
code2quest git-stats [PATH]           # XP and streak from your commits
code2quest status [PATH]              # level, streak and the hardest quests left
code2quest daily                      # today's challenge, the same for everyone on a given day
```

`git-stats` and `status` only count commits made with the email in your git config. Add `--all-authors` to count everyone's.

## How it scores

- Every function and method becomes a quest named after it (`load_data` becomes "Load Data Quest"). Its tier and XP come from its cyclomatic complexity: easy up to 5, medium up to 10, hard up to 20, boss above that.
- Each commit gives 10 XP per changed file, up to 100 XP. Merge commits don't count.
- Each day that extends a streak of consecutive commit days adds 50 XP per day of streak so far, up to 500.
- Every 1000 XP is a level.

Everything runs locally. The CLI makes no network calls and never sends your code anywhere.

## Development

```bash
pip install -e ".[dev]"
pytest
```

## License

MIT
