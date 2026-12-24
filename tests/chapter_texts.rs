//! Every text of the game data has its Italian: `--check` only warns about the ones still in
//! English, this lists them and fails. (The interface has its own test in tests/lang.rs.)

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::content::overlay::{TEXT_KEYS, apply, count_texts};
use code2quest::lang::Lang;
use code2quest::render::Art;
use toml::{Table, Value};

/// Put in front of every English text: the ones that still have it were not translated.
const MARK: char = '\u{1}';

/// Mark the strings of a text, which may be a list of pages of lines.
fn mark_text(v: &mut Value) {
    match v {
        Value::String(s) => s.insert(0, MARK),
        Value::Array(a) => a.iter_mut().for_each(mark_text),
        _ => {}
    }
}

/// Mark every text the player reads, by the rule that counts them.
fn mark(v: &mut Value) {
    match v {
        Value::Table(t) => {
            for (k, v) in t.iter_mut() {
                let alone = Value::Table(Table::from_iter([(k.clone(), v.clone())]));
                let text =
                    !v.is_table() && !v.as_array().is_some_and(|a| a.iter().any(Value::is_table));
                if TEXT_KEYS.contains(&k.as_str()) && text && count_texts(&alone) == 1 {
                    mark_text(v);
                } else {
                    mark(v);
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(mark),
        _ => {}
    }
}

/// The marked texts left, each with where it is: the ids and keys that lead to it.
fn marked(v: &Value, at: &str, out: &mut Vec<String>) {
    match v {
        Value::String(s) => {
            if let Some(text) = s.strip_prefix(MARK) {
                out.push(format!("{at}: {text}"));
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                let id = x.get("id").and_then(Value::as_str);
                let name = id.map_or(i.to_string(), str::to_string);
                marked(x, &format!("{at}[{name}]"), out);
            }
        }
        Value::Table(t) => {
            for (k, x) in t {
                marked(x, &format!("{at}.{k}"), out);
            }
        }
        _ => {}
    }
}

/// The texts of one file of `data/` with no translation in `over`.
fn missing(path: &str, english: &str, over: Option<&str>) -> Vec<String> {
    let mut base: Value = toml::from_str(english).unwrap_or_else(|e| panic!("{path}: {e}"));
    mark(&mut base);
    if let Some(over) = over {
        let over: Value = toml::from_str(over).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut errors = Vec::new();
        apply(&mut base, over, path, &mut errors);
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }
    let mut out = Vec::new();
    marked(&base, path, &mut out);
    out
}

#[test]
fn every_text_of_the_data_has_its_italian() {
    let assets = Assets::embedded();
    let mut left = Vec::new();
    for (path, english) in assets.under("data/", ".toml") {
        if let Some(name) = path.strip_prefix("data/")
            && !name.starts_with("lang/")
        {
            let over = assets.get(&format!("data/lang/it/{name}"));
            left.extend(missing(path, english, over));
        }
    }
    assert!(
        left.is_empty(),
        "{} texts still in English:\n{}",
        left.len(),
        left.join("\n")
    );

    // The game's own count agrees.
    let art = Art::load(&assets).expect("art loads");
    let c = Content::load_lang(&assets, &art, Lang::It);
    let c = c.unwrap_or_else(|e| panic!("{}", e.join("\n")));
    assert_eq!(c.untranslated, 0);
}

/// A text without its Italian is listed with where it is, whether its entry, its node or the
/// whole file is missing; an id or a code word is not a text.
#[test]
fn a_text_without_its_italian_is_listed() {
    let english = r#"
[[npc]]
id = "ann"
name = "Ann"
species = "human"
[npc.nodes.hello]
say = [["Hello, {hero}.", "Come in."]]
[npc.nodes.bye]
say = [["Goodbye."]]

[[npc]]
id = "bob"
name = "Bob"
"#;
    let italian = r#"
[[npc]]
id = "ann"
name = "Anna"
[npc.nodes.hello]
say = [["Ciao, {hero}.", "Entra."]]
"#;
    let mut some = missing("npcs", english, Some(italian));
    some.sort();
    assert_eq!(
        some,
        [
            "npcs.npc[ann].nodes.bye.say[0][0]: Goodbye.",
            "npcs.npc[bob].name: Bob"
        ]
    );
    assert_eq!(missing("npcs", english, None).len(), 5);
}
