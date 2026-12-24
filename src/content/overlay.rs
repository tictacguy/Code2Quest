//! Translations of the game data: a file under `data/lang/<code>/` mirrors an English file
//! under `data/` and holds only ids and text. It is laid over the English before the file is
//! read, so the rest of the game never knows which language it is in.
//!
//! - Tables are matched by key, lists of tables by `id`, or by position when they have none.
//! - Text (a string or a list of strings) replaces the English whole.
//! - Only the keys in [`TEXT_KEYS`] can be translated; anything else is an error, because it
//!   is an id, a condition or a number the game reads.
//! - `{name}` placeholders must stay the same.

use crate::lang::placeholders;
use toml::Value;

/// Keys whose text the player reads.
pub const TEXT_KEYS: &[&str] = &[
    "name",
    "description",
    "text",
    "say",
    "verb",
    "knows",
    "title",
    "occupation",
    "lore",
    "activity",
    "region",
    "habitat",
    "diet",
    "news",
    "role",
    "goal",
    "lines",
    "bio",
    "leader",
    "greeting",
    "blocked",
    "section",
    "species",
    "label",
    "meaning",
    "text_off",
    "caption",
    "on_buy",
    "on_poor",
    "on_leave",
];

/// A string, or a non-empty list of them (lists nest, as in dialogue pages).
fn is_text(v: &Value) -> bool {
    match v {
        Value::String(_) => true,
        Value::Array(a) => !a.is_empty() && a.iter().all(is_text),
        _ => false,
    }
}

fn strings(v: &Value, out: &mut String) {
    match v {
        Value::String(s) => {
            out.push_str(s);
            out.push('\n');
        }
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        _ => {}
    }
}

fn holes(v: &Value) -> Vec<String> {
    let mut s = String::new();
    strings(v, &mut s);
    placeholders(&s)
}

/// An id or a code word rather than something to read (`physical`, `fire_bolt`).
fn is_code_word(v: &Value) -> bool {
    matches!(v, Value::String(s) if !s.is_empty()
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
}

/// How many texts a file has for the player to read.
pub fn count_texts(v: &Value) -> usize {
    match v {
        Value::Table(t) => t
            .iter()
            .map(|(k, v)| {
                if TEXT_KEYS.contains(&k.as_str()) && is_text(v) && !is_code_word(v) {
                    1
                } else {
                    count_texts(v)
                }
            })
            .sum(),
        Value::Array(a) => a.iter().map(count_texts).sum(),
        _ => 0,
    }
}

/// Lay the translation `over` on the English `base`. Problems are pushed to `errors` prefixed
/// with `path`. Returns how many texts were translated.
pub fn apply(base: &mut Value, over: Value, path: &str, errors: &mut Vec<String>) -> usize {
    let mut done = 0;
    merge(base, over, path, "", errors, &mut done);
    done
}

fn merge(
    base: &mut Value,
    over: Value,
    path: &str,
    at: &str,
    errors: &mut Vec<String>,
    done: &mut usize,
) {
    let (Value::Table(bt), Value::Table(ot)) = (base, over) else {
        errors.push(format!("{path}: {at}: expected a table"));
        return;
    };
    for (k, ov) in ot {
        let here = if at.is_empty() {
            k.clone()
        } else {
            format!("{at}.{k}")
        };
        let Some(bv) = bt.get_mut(&k) else {
            errors.push(format!("{path}: {here}: not in the English file"));
            continue;
        };
        if k == "id" {
            if *bv != ov {
                errors.push(format!("{path}: {here}: the id cannot change"));
            }
            continue;
        }
        match (&mut *bv, ov) {
            (Value::Table(_), ov @ Value::Table(_)) => merge(bv, ov, path, &here, errors, done),
            (Value::Array(ba), Value::Array(oa))
                if oa.iter().all(Value::is_table) && ba.iter().all(Value::is_table) =>
            {
                merge_list(ba, oa, path, &here, errors, done)
            }
            (_, ov) => {
                if !TEXT_KEYS.contains(&k.as_str()) {
                    errors.push(format!("{path}: {here}: only text can be translated"));
                } else if !is_text(bv) || !is_text(&ov) {
                    errors.push(format!("{path}: {here}: expected text, as in English"));
                } else if holes(bv) != holes(&ov) {
                    errors.push(format!(
                        "{path}: {here}: placeholders {:?} differ from the English {:?}",
                        holes(&ov),
                        holes(bv)
                    ));
                } else {
                    *bv = ov;
                    *done += 1;
                }
            }
        }
    }
}

fn merge_list(
    base: &mut [Value],
    over: Vec<Value>,
    path: &str,
    at: &str,
    errors: &mut Vec<String>,
    done: &mut usize,
) {
    for (i, ov) in over.into_iter().enumerate() {
        if i >= base.len() {
            errors.push(format!(
                "{path}: {at}: {} entries in English, more here",
                base.len()
            ));
            break;
        }
        // An empty table keeps its place in the list: that entry stays in English.
        if ov.as_table().is_some_and(|t| t.is_empty()) {
            continue;
        }
        let target = match ov.get("id") {
            Some(id) => {
                let found = base.iter().position(|b| b.get("id") == Some(id));
                if found.is_none() {
                    errors.push(format!("{path}: {at}: no entry with id {id}"));
                }
                found
            }
            None if base.get(i).is_some_and(|b| b.get("id").is_some()) => {
                errors.push(format!("{path}: {at}[{i}]: give the id of the entry"));
                None
            }
            None => Some(i),
        };
        if let Some(j) = target {
            let label = match base[j].get("id").and_then(Value::as_str) {
                Some(id) => format!("{at}[{id}]"),
                None => format!("{at}[{i}]"),
            };
            merge(&mut base[j], ov, path, &label, errors, done);
        }
    }
}
