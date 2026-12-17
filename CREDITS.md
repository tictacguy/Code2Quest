# Credits

Everything you see and hear in the game was made for Code2Quest and is covered by the project's MIT license:

- Pixel art: every sprite, tile and the 5x7 font are drawn in code in `web/src/art/`, using the game's own 16-colour palette.
- Music and sound effects: synthesized live in the browser with the Web Audio API from note patterns in `web/src/engine/music.ts`. There are no audio files.
- The demo save describes a made-up developer and made-up projects.

No third-party art, music or fonts are used. If that ever changes, they will be listed here with their licenses (CC0 or compatible only).

## Tools

- [TypeScript](https://www.typescriptlang.org/) (Apache-2.0), [Vite](https://vite.dev/) (MIT) and [Vitest](https://vitest.dev/) (MIT) build and test the web game. None of them ship in the game itself.
- The command line tool uses [Click](https://click.palletsprojects.com/) (BSD-3-Clause) and [Rich](https://github.com/Textualize/rich) (MIT).
