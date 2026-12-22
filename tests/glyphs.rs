//! Every character the game can show must be in the bitmap font: anything else is drawn as
//! an empty box. These checks cover the text in the code, in the game data and on screen.

use code2quest::app::{Ctx, demo};
use code2quest::assets::Assets;
use code2quest::render::png::drawable;
use code2quest::render::surface::HOLE;
use std::path::Path;

fn missing(text: &str) -> Vec<char> {
    let mut out: Vec<char> = text
        .chars()
        .filter(|c| !c.is_control() && !drawable(*c))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read src") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn text_in_the_code_uses_only_drawable_characters() {
    let mut files = Vec::new();
    rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut problems = Vec::new();
    for f in files {
        if f.file_name().is_some_and(|n| n == "tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&f).expect("read source");
        // Unit tests may feed the game text it must refuse; they are never shown.
        let shown = text.split("#[cfg(test)]").next().unwrap_or("");
        for (n, line) in shown.lines().enumerate() {
            // Comments are never shown; everything else might be.
            let code = line.split("//").next().unwrap_or("");
            let bad = missing(code);
            if !bad.is_empty() {
                problems.push(format!("{}:{}: {bad:?}", f.display(), n + 1));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "characters the font cannot draw:\n{}",
        problems.join("\n")
    );
}

fn strings(v: &toml::Value, out: &mut Vec<String>) {
    match v {
        toml::Value::String(s) => out.push(s.clone()),
        toml::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        toml::Value::Table(t) => t.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

/// Takes every `grid` out of a map, at any depth.
fn drop_grids(v: &mut toml::Value) {
    match v {
        toml::Value::Table(t) => {
            t.remove("grid");
            t.iter_mut().for_each(|(_, x)| drop_grids(x));
        }
        toml::Value::Array(a) => a.iter_mut().for_each(drop_grids),
        _ => {}
    }
}

#[test]
fn text_in_the_data_uses_only_drawable_characters() {
    let assets = Assets::embedded();
    let mut problems = Vec::new();
    let mut checked = 0;
    let mut translations = 0;
    // The translations under data/lang/ are data too.
    for (path, text) in assets.under("data/", ".toml") {
        translations += usize::from(path.starts_with("data/lang/"));
        let mut value: toml::Value = toml::from_str(text).expect("data parses");
        // A map's grids, its own and its patch sets', are layout, one legend key a cell,
        // never drawn as text: the keys may be any character (Greek letters once ASCII runs
        // out). Legend keys are table keys, which `strings` does not collect either.
        if path.starts_with("data/maps/") {
            drop_grids(&mut value);
        }
        let mut all = Vec::new();
        strings(&value, &mut all);
        checked += all.len();
        for s in all {
            let bad = missing(&s);
            if !bad.is_empty() {
                problems.push(format!("{path}: {bad:?} in {s:?}"));
            }
        }
    }
    assert!(checked > 1000, "only {checked} strings found");
    assert!(translations > 0, "no translation checked");
    assert!(
        problems.is_empty(),
        "characters the font cannot draw:\n{}",
        problems.join("\n")
    );
}

#[test]
fn every_demo_screen_draws_only_drawable_characters() {
    let mut problems = Vec::new();
    for name in demo::SCREENS {
        let app = demo::screen(Ctx::boot(None).expect("boot"), name);
        let buf = demo::render(&app, 160, 48);
        for cell in buf.content() {
            let sym = cell.symbol();
            if sym == HOLE {
                continue;
            }
            let bad = missing(sym);
            if !bad.is_empty() {
                problems.push(format!("{name}: {bad:?}"));
            }
        }
    }
    problems.dedup();
    assert!(
        problems.is_empty(),
        "characters the font cannot draw:\n{}",
        problems.join("\n")
    );
}
