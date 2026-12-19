//! Languages: English, the language the game is written in, and Italian.
//!
//! Text from the game data is translated when content loads (`Content::load_lang` lays
//! `data/lang/<code>/…` over the English files). Text written in the code goes through
//! [`tr`] and [`trf`]: the English sentence is its own key, looked up in
//! `data/lang/<code>/ui.toml`, and anything not translated stays in English.
//!
//! The language in use belongs to the thread that runs the game: `App` sets it whenever it
//! ticks, draws or takes a key, so tests running side by side never see each other's choice.

use crate::assets::Assets;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    #[default]
    En,
    It,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::It];

    /// The code used in settings and folder names.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::It => "it",
        }
    }

    /// The language's name, written in that language.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::It => "Italiano",
        }
    }

    pub fn parse(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    /// The language of a locale tag such as `it`, `it-IT` or `it_IT.UTF-8`: Italian when the
    /// tag is Italian, English otherwise.
    pub fn from_locale(tag: &str) -> Lang {
        let primary = tag
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        Lang::parse(&primary).unwrap_or(Lang::En)
    }

    /// The system's language, from the usual environment variables.
    pub fn system() -> Lang {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|v| std::env::var(v).ok())
            .find(|v| !v.is_empty())
            .map(|v| Lang::from_locale(&v))
            .unwrap_or(Lang::En)
    }
}

/// The interface text of one language: English sentence to translation.
#[derive(Debug, Default)]
pub struct Strings {
    map: HashMap<String, &'static str>,
}

impl Strings {
    /// Read a `ui.toml` table of `"English" = "translation"` pairs.
    pub fn parse(text: &str) -> Result<Strings, String> {
        let table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut map = HashMap::new();
        for (k, v) in table {
            let toml::Value::String(s) = v else {
                return Err(format!("{k:?}: the translation must be text"));
            };
            map.insert(k, &*Box::leak(s.into_boxed_str()));
        }
        Ok(Strings { map })
    }

    pub fn get(&self, english: &str) -> Option<&'static str> {
        self.map.get(english).copied()
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.map.keys().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

/// The path of a language's interface text.
pub fn ui_path(lang: Lang) -> String {
    format!("data/lang/{}/ui.toml", lang.code())
}

/// The interface text of `lang`, read once from `assets` and kept for the whole run. English
/// needs none.
pub fn strings(lang: Lang, assets: &Assets) -> &'static Strings {
    static TABLES: [OnceLock<Strings>; 2] = [OnceLock::new(), OnceLock::new()];
    let i = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0);
    TABLES[i].get_or_init(|| match (lang, assets.get(&ui_path(lang))) {
        (Lang::En, _) | (_, None) => Strings::default(),
        (_, Some(text)) => Strings::parse(text).unwrap_or_else(|e| {
            tracing::warn!("{}: {e}", ui_path(lang));
            Strings::default()
        }),
    })
}

/// No translations: the interface text of English.
pub fn english() -> &'static Strings {
    static EMPTY: OnceLock<Strings> = OnceLock::new();
    EMPTY.get_or_init(Strings::default)
}

thread_local! {
    static CURRENT: Cell<(Lang, &'static Strings)> = Cell::new((Lang::En, english()));
}

/// Use `lang` and its interface text on this thread from now on.
pub fn enter(lang: Lang, strings: &'static Strings) {
    CURRENT.with(|c| c.set((lang, strings)));
}

/// The language in use on this thread.
pub fn current() -> Lang {
    CURRENT.with(|c| c.get().0)
}

/// A sentence of the interface in the language in use.
pub fn tr(english: &'static str) -> &'static str {
    CURRENT.with(|c| c.get().1.get(english)).unwrap_or(english)
}

/// [`tr`] with `{name}` placeholders filled in.
pub fn trf(english: &'static str, args: &[(&str, &str)]) -> String {
    fill(tr(english), args)
}

/// Replace each `{name}` with its value.
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// The `{name}` placeholders in a text, sorted, each once.
pub fn placeholders(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('}') else { break };
        let name = &rest[..end];
        if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            out.push(name.to_string());
        }
        rest = &rest[end + 1..];
    }
    out.sort();
    out.dedup();
    out
}
