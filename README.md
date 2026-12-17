# Code2Quest

A small pixel art dungeon crawler built from your own code. Each project becomes a vault, each folder a floor and each function a creature as tough as the function is tangled. Your most complex function waits at the bottom. Real work keeps your hero going: commits and merged pull requests pay for upgrades, and days with green tests fill your pack with tonics.

**[Play it in your browser](https://tictacguy.github.io/Code2Quest/)**. The demo needs no account and no install.

![Gameplay: the camp, then a vault where foes carry the names of real functions](docs/media/gameplay.gif)

## How to play

You start at camp.

- **Ledger:** turns your activity into sparks and tonics. Each day of work pays out once.
- **Anvil:** spend sparks on a sharper blade (attack) or a thicker ward (health).
- **Campfire:** grows with your streak and adds health on your next run. Two days off in a row won't put it out; three will.
- **Gate:** enter the vault of one of your projects.

In the vault the game is turn-based: every step you take, the creatures take one too.

- **Fighting:** walk into a creature to strike it. Mites are weak and wander, loopers chase you, and knots hit hard but are slow, so hit them and step back.
- **The boss:** the boss is your most complex function. It pulls loose threads free while you fight it.
- **Falling:** if you fall, you keep half the sparks you found.

| Action | Keyboard | Touch |
|---|---|---|
| Move or attack | Arrows, WASD or HJKL | D-pad |
| Confirm, or wait a turn | Space or Enter | A |
| Drink a tonic | Q | Q |
| Menu | Esc | Menu |
| Sound on or off | M | in the menu |

## Play with your own projects

The game reads a save file written by the Code2Quest command line tool. It needs Python 3.10 or newer and `git`.

```bash
pip install git+https://github.com/tictacguy/Code2Quest.git
cd your-project
code2quest init --player Ada        # optional: name your hero
code2quest export                    # writes code2quest-save.json
```

Then open the game, choose **Load my save file** and pick `code2quest-save.json` (or drop it on the page). Export again whenever you have done more work, and claim it at the ledger.

`export` options:

- `code2quest export ../api ../web`: put several projects in one save, one vault each.
- `--tests "pytest -q"`: run your tests first. Days when every run passes give tonics.
- `--anonymize`: swap project, folder and function names for made-up ones.
- `--all-authors`: count everyone's commits, not only the ones made with your git email.

### What the save contains, and where it goes

The save holds folder paths, function names with their complexity, and per-day totals of commits, changed files and test runs. It never contains your source code, commit messages, email addresses or anyone's name.

The CLI makes no network calls. The game is a static page: the file is read in your browser, progress is kept in your browser's local storage, and nothing is uploaded. There is no tracking of any kind. "Forget my save" on the title screen removes it.

## The CLI on its own

The command line tool also works as a small game in the terminal:

```bash
code2quest scan [PATH]        # every function as a quest, hardest first
code2quest status [PATH]      # level, streak and the hardest quests left
code2quest git-stats [PATH]   # XP and streak from your commits
code2quest daily              # today's challenge, the same for everyone on a given day
```

## Development

```bash
pip install -e ".[dev]" && pytest          # the CLI
cd web && npm ci && npm run dev            # the game, with live reload
cd web && npm test && npm run build        # the game's tests and production build
```

The game is TypeScript on a plain canvas, with no runtime dependencies. All art, music and sound effects are generated in code: see [CREDITS.md](CREDITS.md). The rules live in `web/src/game/` and are tested without a browser.

Coming next: a mode that builds vaults from a GitHub username using public data only, bounties that reward real refactoring, and more creatures and floors.

## License

MIT
