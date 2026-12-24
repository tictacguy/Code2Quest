//! Every legend key in the maps (the map's own legend and those of its patch sets) is one character
//! that any editor and font shows the same way: ASCII, one of the Greek letters that look like no
//! Latin letter, one of a few Latin-1 symbols, or one of fourteen box-drawing corners and joins,
//! each one column wide. Greek letters that pass for Latin ones (ο α ε ι κ ν ρ τ υ χ), symbols that
//! pass for a letter or another key (µ, × and ¦), the box-drawing lines that pass for an ASCII key
//! (─ for -, │ and ║ for |, ═ for =, ┼ for +, ╬ for #), the other box-drawing characters (rounded,
//! dashed, heavy or mixed lines), accented letters and Cyrillic are refused, so a grid cannot hold
//! a key that reads as another one. The same goes for every character of the grids themselves, the
//! map's and its patch sets', so a stray look-alike typed straight into a grid is caught too.

use std::path::Path;

/// The Greek letters a legend may use.
const GREEK: &str = "ΓΔΘΛΞΠΣΦΨΩβγδζηθλμξπσφψω";

/// The Latin-1 symbols a legend may use. Not µ (reads as μ), × (reads as x) or ¦ (reads as |).
const LATIN1: &str = "§¶¤±÷°¬¢£¥«»";

/// The box-drawing lines a legend may use: thin and double corners and joins, one column wide,
/// none combining. Not ─, │, ║, ═, ┼ or ╬, which read as -, |, |, =, + and #.
// ┬ └ ┐ ┌ stay: in a monospace font their strokes touch the cell's edge, T, L, 7 and r don't.
const BOX: &str = "┌┐└┘├┤┬┴╔╗╚╝╠╣";

/// The box-drawing block (U+2500 to U+257F): outside `BOX`, never a key, never in a grid.
const BOX_BLOCK: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257f}';

/// Greek letters that pass for Latin ones in most fonts: never a key, never in a grid.
const LOOK_ALIKES: &str = "οαεικνρτυχ";

/// Why `c` cannot stand in a legend or a grid, if it cannot.
fn refuse_char(c: char) -> Option<&'static str> {
    if c.is_ascii_graphic()
        || c == ' '
        || GREEK.contains(c)
        || LATIN1.contains(c)
        || BOX.contains(c)
    {
        None
    } else if BOX_BLOCK.contains(&c) {
        Some("is a box-drawing character outside the allowed lines")
    } else if LOOK_ALIKES.contains(c) {
        Some("is a Greek letter that looks like a Latin one")
    } else if "µ×¦".contains(c) {
        Some("is a symbol that looks like a letter or another key")
    } else {
        Some("is not ASCII or an allowed Greek letter")
    }
}

/// Why `key` cannot be a legend key, if it cannot.
fn refuse(key: &str) -> Option<&'static str> {
    let mut chars = key.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return Some("is not one character");
    };
    refuse_char(c)
}

/// The grids anywhere in a map file (`grid` strings, the map's own and its patch sets'), with
/// where they are.
fn grids<'a>(v: &'a toml::Value, at: &str, out: &mut Vec<(String, &'a str)>) {
    match v {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let here = if at.is_empty() {
                    k.clone()
                } else {
                    format!("{at}.{k}")
                };
                if k == "grid"
                    && let toml::Value::String(s) = v
                {
                    out.push((here.clone(), s));
                }
                grids(v, &here, out);
            }
        }
        toml::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                grids(v, &format!("{at}[{i}]"), out);
            }
        }
        _ => {}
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

/// The map files of `dir`, sorted.
fn map_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .expect("read data/maps")
        .map(|e| e.expect("map file").path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no maps in {}", dir.display());
    files
}

/// Every refused key in the map files of `dir`.
fn check(dir: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    for path in map_files(dir) {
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

/// Every refused character in the grids of the map files of `dir`, with the file, the line of
/// the file and the column.
fn check_grids(dir: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    for path in map_files(dir) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("read map");
        let doc: toml::Value =
            toml::from_str(&text).unwrap_or_else(|e| panic!("map {name}: not valid TOML: {e}"));
        let mut found = Vec::new();
        grids(&doc, "", &mut found);
        for (at, grid) in found {
            // The grid's first line in the file: where its text starts.
            let first = text
                .find(grid.lines().next().unwrap_or(""))
                .map(|i| text[..i].matches('\n').count() + 1);
            for (row, line) in grid.lines().enumerate() {
                for (col, c) in line.chars().enumerate() {
                    if let Some(why) = refuse_char(c) {
                        let line_no = first.map_or("?".to_string(), |f| (f + row).to_string());
                        errors.push(format!(
                            "data/maps/{name}:{line_no}:{} ({at}, row {row}, column {col}): {c:?} (U+{:04X}) {why}",
                            col + 1,
                            c as u32
                        ));
                    }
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
fn map_grids_hold_only_safe_characters() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/maps");
    let errors = check_grids(&dir);
    assert!(
        errors.is_empty(),
        "{} bad grid characters:\n{}",
        errors.len(),
        errors.join("\n")
    );
}

#[test]
fn look_alikes_and_foreign_letters_are_refused() {
    for ok in [
        "#", ".", "~", " ", "Γ", "Ω", "β", "ω", "ζ", "§", "«", "»", "¬",
    ] {
        assert_eq!(refuse(ok), None, "{ok:?} should pass");
    }
    for bad in [
        "ο", "α", "ε", "ι", "κ", "ν", "ρ", "τ", "υ", "χ", "µ", "×", "¦", "é", "à", "д", "Ж", "ab",
        "", "\t",
    ] {
        assert!(refuse(bad).is_some(), "{bad:?} should be refused");
    }
    for c in LOOK_ALIKES.chars() {
        let why = refuse_char(c).expect("look-alike refused");
        assert!(why.contains("looks like a Latin one"), "{c:?}: {why}");
    }
    assert_eq!(
        refuse_char('\u{43a}'),
        Some("is not ASCII or an allowed Greek letter")
    );
    assert_eq!(refuse_char('#'), None);
    assert_eq!(LATIN1.chars().count(), 12);
    for c in LATIN1.chars() {
        assert_eq!(refuse_char(c), None, "{c:?} should pass");
    }
    assert_eq!(
        refuse_char('µ'),
        Some("is a symbol that looks like a letter or another key")
    );
}

#[test]
fn only_the_fourteen_box_drawing_lines_pass() {
    assert_eq!(BOX.chars().count(), 14);
    let mut seen: Vec<char> = BOX.chars().collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 14, "no line twice");
    for c in BOX.chars() {
        assert!(BOX_BLOCK.contains(&c), "{c:?} is in the box-drawing block");
        assert_eq!(refuse(&c.to_string()), None, "{c:?} should pass");
    }
    let refused: Vec<char> = BOX_BLOCK.filter(|c| !BOX.contains(*c)).collect();
    assert_eq!(refused.len(), 128 - 14);
    for c in refused {
        assert_eq!(
            refuse_char(c),
            Some("is a box-drawing character outside the allowed lines"),
            "{c:?} (U+{:04X})",
            c as u32
        );
    }
    // The lines that read as an ASCII key are refused like the rest of the block.
    for (line, key) in [
        ('─', '-'),
        ('│', '|'),
        ('║', '|'),
        ('═', '='),
        ('┼', '+'),
        ('╬', '#'),
    ] {
        assert!(!BOX.contains(line), "{line:?} reads as {key:?}");
        assert_eq!(
            refuse_char(line),
            Some("is a box-drawing character outside the allowed lines"),
            "{line:?}"
        );
    }
    // A map whose legend and grid use a line from the list and one from outside it: only the
    // second is caught.
    let dir = std::env::temp_dir().join(format!("c2q-legend-box-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let map = "grid = \"\"\"\n╔╭\n\"\"\"\n[legend]\n\"╔\" = \"path\"\n\"╭\" = \"grass\"\n";
    std::fs::write(dir.join("boxes.toml"), map).unwrap();
    let keys = check(&dir);
    let cells = check_grids(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(keys.len(), 1, "{keys:?}");
    assert!(keys[0].contains("U+256D"), "{keys:?}");
    assert_eq!(cells.len(), 1, "{cells:?}");
    assert!(cells[0].contains("U+256D"), "{cells:?}");
}
