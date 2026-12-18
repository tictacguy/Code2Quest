# Credits

Code2Quest: The Eternal Codex is made by Tommaso G. Bredariol. The code is released under the MIT license (LICENSE) and the content, meaning data, art, logo and story, under CC BY-SA 4.0 (LICENSE-CONTENT).

## Art, writing and music

All sprites, tiles, backdrops, the logo, the 5x8 font used for screenshots, the world, its characters and its text were made for this project. Nothing is taken from other games.

## Libraries

Built with [Ratatui](https://ratatui.rs) and Crossterm for the terminal, [rusqlite](https://github.com/rusqlite/rusqlite) with SQLite for saves, [Serde](https://serde.rs) and [toml](https://github.com/toml-rs/toml) for data, [ureq](https://github.com/algesten/ureq) with [rustls](https://github.com/rustls/rustls) for HTTP, [png](https://github.com/image-rs/image-png) for screenshots and [tracing](https://github.com/tokio-rs/tracing) for logs. Their licenses are in their own repositories.

## Model

The optional local model runs through [Ollama](https://ollama.com). The default is Qwen2.5 3B by the Qwen team, under its own license; it is not shipped with the game.
