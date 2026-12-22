//! Every legend key in the maps (the map's own legend and those of its patch sets) is one
//! character that any editor and font shows the same way: ASCII, or one of the Greek letters
//! that look like no Latin letter. Greek letters that pass for Latin ones (ο α ε ι κ ν ρ τ υ χ),
//! accented letters and Cyrillic are refused, so a grid cannot hold a key that reads as
//! another one.

use std::path::Path;

/// The Greek letters a legend may use.
const GREEK: &str = "ΓΔΘΛΞΠΣΦΨΩβγδζηθλμξπσφψω";

/// Why `key` cannot be a legend key, if it cannot.
fn refuse(key: &str) -> Option<&'static str> {
    let mut chars = key.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return Some("is not one character");
    };
    if c.is_ascii_graphic() || c == ' ' || GREEK.contains(c) {
        None
    } else {
        Some("is not ASCII or an allowed Greek letter")
    }
}

/// The legend tables anywhere in a map file, with where they are.
fn legends<'a>(v: &'a toml::Value, at: &str, out: &mut Vec<(String, &'a toml::Table)>) {
    match v {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let here = if at.is_empty() {
                    k.clone()
                } else {
                    format!("{at}.{k}")
                };
                if k == "legend"
                    && let toml::Value::Table(l) = v
                {
                    out.push((here.clone(), l));
                }
                legends(v, &here, out);
            }
        }
        toml::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                legends(v, &format!("{at}[{i}]"), out);
            }
        }
        _ => {}
    }
}

/// Every refused key in the map files of `dir`.
fn check(dir: &Path) -> Vec<String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .expect("read data/maps")
        .map(|e| e.expect("map file").path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no maps in {}", dir.display());
    let mut errors = Vec::new();
    for path in files {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("read map");
        let doc: toml::Value =
            toml::from_str(&text).unwrap_or_else(|e| panic!("map {name}: not valid TOML: {e}"));
        let mut found = Vec::new();
        legends(&doc, "", &mut found);
        for (at, legend) in found {
            for key in legend.keys() {
                if let Some(why) = refuse(key) {
                    let codes: Vec<String> =
                        key.chars().map(|c| format!("U+{:04X}", c as u32)).collect();
                    errors.push(format!(
                        "map {name}, {at}: key {key:?} ({}) {why}",
                        codes.join(" ")
                    ));
                }
            }
        }
    }
    errors
}

#[test]
fn map_legend_keys_are_safe_characters() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/maps");
    let errors = check(&dir);
    assert!(
        errors.is_empty(),
        "{} bad legend keys:\n{}",
        errors.len(),
        errors.join("\n")
    );
}

#[test]
fn look_alikes_and_foreign_letters_are_refused() {
    for ok in ["#", ".", "~", " ", "Γ", "Ω", "β", "ω", "ζ"] {
        assert_eq!(refuse(ok), None, "{ok:?} should pass");
    }
    for bad in [
        "ο", "α", "ε", "ι", "κ", "ν", "ρ", "τ", "υ", "χ", "é", "à", "д", "Ж", "ab", "", "\t",
    ] {
        assert!(refuse(bad).is_some(), "{bad:?} should be refused");
    }
}
