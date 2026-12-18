//! Where the game keeps saves, settings and logs. `C2Q_HOME` overrides everything.

use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("C2Q_HOME") {
        return PathBuf::from(home);
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    if cfg!(target_os = "macos") {
        if let Some(h) = home {
            return h.join("Library/Application Support/code2quest");
        }
    } else if cfg!(windows) {
        if let Some(app) = std::env::var_os("APPDATA") {
            return PathBuf::from(app).join("code2quest");
        }
    } else {
        if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(x).join("code2quest");
        }
        if let Some(h) = home {
            return h.join(".local/share/code2quest");
        }
    }
    PathBuf::from(".code2quest")
}
