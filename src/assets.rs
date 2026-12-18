//! Access to the game's text content: palette, sprites, maps and data files.
//!
//! By default everything comes from the copy embedded at build time. Setting `C2Q_CONTENT_DIR`
//! to a folder with the same layout (`assets/…`, `data/…`) reads from disk instead, which is
//! handy when editing content without rebuilding.

use std::collections::BTreeMap;
use std::path::PathBuf;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
}

#[derive(Clone, Debug)]
pub struct Assets {
    files: BTreeMap<String, String>,
}

impl Assets {
    /// The content compiled into the binary.
    pub fn embedded() -> Self {
        let files = embedded::FILES
            .iter()
            .map(|(path, text)| ((*path).to_string(), (*text).to_string()))
            .collect();
        Assets { files }
    }

    /// The embedded content, or a folder on disk if `C2Q_CONTENT_DIR` is set.
    pub fn load() -> std::io::Result<Self> {
        match std::env::var_os("C2Q_CONTENT_DIR") {
            Some(dir) => Self::from_dir(PathBuf::from(dir)),
            None => Ok(Self::embedded()),
        }
    }

    pub fn from_dir(root: PathBuf) -> std::io::Result<Self> {
        fn walk(
            root: &PathBuf,
            dir: PathBuf,
            files: &mut BTreeMap<String, String>,
        ) -> std::io::Result<()> {
            for entry in std::fs::read_dir(&dir)? {
                let path = entry?.path();
                if path.is_dir() {
                    walk(root, path, files)?;
                } else if matches!(
                    path.extension().and_then(|e| e.to_str()),
                    Some("toml" | "sprite" | "map" | "txt")
                ) {
                    let rel = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    files.insert(rel, std::fs::read_to_string(&path)?);
                }
            }
            Ok(())
        }
        let mut files = BTreeMap::new();
        for top in ["assets", "data"] {
            let dir = root.join(top);
            if dir.is_dir() {
                walk(&root, dir, &mut files)?;
            }
        }
        Ok(Assets { files })
    }

    /// Build a set from explicit files, for tests.
    pub fn from_files<I, P, T>(files: I) -> Self
    where
        I: IntoIterator<Item = (P, T)>,
        P: Into<String>,
        T: Into<String>,
    {
        Assets {
            files: files
                .into_iter()
                .map(|(p, t)| (p.into(), t.into()))
                .collect(),
        }
    }

    pub fn get(&self, path: &str) -> Option<&str> {
        self.files.get(path).map(String::as_str)
    }

    /// Files under a folder prefix with a given extension, in path order.
    pub fn under<'a>(
        &'a self,
        prefix: &'a str,
        ext: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.files
            .iter()
            .filter(move |(p, _)| p.starts_with(prefix) && p.ends_with(ext))
            .map(|(p, t)| (p.as_str(), t.as_str()))
    }
}
