//! Languages: Italian laid over the English data, the interface text, the language setting.
//! The translations here are small fixtures laid over the English data alone (the shipped
//! translations are set aside, except the interface text), never shipped.

use code2quest::app::{App, Ctx, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Act;
use code2quest::lang::{self, Lang, Strings, fill, placeholders, tr, trf};
use code2quest::render::Art;
use std::path::Path;

/// The English content, the interface text and extra files.
fn with(extra: &[(&str, &str)]) -> (Assets, Art) {
    let base = Assets::embedded();
    let mut files: Vec<(String, String)> = base
        .under("", "")
        .filter(|(p, _)| !p.starts_with("data/lang/") || p.ends_with("/ui.toml"))
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    for (p, t) in extra {
        files.retain(|(q, _)| q != p);
        files.push((p.to_string(), t.to_string()));
    }
    let assets = Assets::from_files(files);
    let art = Art::load(&assets).expect("art loads");
    (assets, art)
}

fn italian(extra: &[(&str, &str)]) -> Result<Content, Vec<String>> {
    let (assets, art) = with(extra);
    Content::load_lang(&assets, &art, Lang::It)
}

fn errors(extra: &[(&str, &str)]) -> String {
    italian(extra).expect_err("refused").join("\n")
}

const HAL: &str = "data/lang/it/npcs/thornwick.toml";

#[test]
fn locale_tags_name_the_language() {
    for tag in ["it", "it-IT", "it_IT.UTF-8", "IT", "it_CH@euro"] {
        assert_eq!(Lang::from_locale(tag), Lang::It, "{tag}");
    }
    for tag in ["en", "en-GB", "fr_FR.UTF-8", "", "C", "italian"] {
        assert_eq!(Lang::from_locale(tag), Lang::En, "{tag}");
    }
    assert_eq!(Lang::parse("it"), Some(Lang::It));
    assert_eq!(Lang::parse("auto"), None);
}

#[test]
fn placeholders_are_filled_and_compared() {
    assert_eq!(
        fill(
            "{name} hits {target}.",
            &[("name", "Wren"), ("target", "a rat")]
        ),
        "Wren hits a rat."
    );
    assert_eq!(placeholders("{b} and {a}, {a}"), ["a", "b"]);
    assert!(placeholders("{not a name} {}").is_empty());
}

#[test]
fn the_interface_falls_back_to_english() {
    let table: &'static Strings = Box::leak(Box::new(
        Strings::parse("\"New Game\" = \"Nuova partita\"\n\"{n} left\" = \"ne restano {n}\"")
            .unwrap(),
    ));
    lang::enter(Lang::It, table);
    assert_eq!(tr("New Game"), "Nuova partita");
    assert_eq!(tr("Not translated"), "Not translated");
    assert_eq!(trf("{n} left", &[("n", "3")]), "ne restano 3");
    assert_eq!(lang::current(), Lang::It);
    lang::enter(Lang::En, lang::english());
    assert_eq!(tr("New Game"), "New Game");
    assert!(Strings::parse("\"New Game\" = 3").is_err());
}

#[test]
fn a_translation_is_laid_over_the_english() {
    let english = italian(&[]).expect("no translation at all is fine");
    let c = italian(&[(
        HAL,
        r#"
[[npc]]
id = "hal"
name = "Anziano Hal"
schedule = [{ activity = "prepara il tè" }]

[npc.nodes.first]
say = [["Entra, entra."]]
"#,
    )])
    .expect("loads");
    let hal = &c.npcs["hal"];
    // By id, by position in a list without ids, by name in a table.
    assert_eq!(hal.name, "Anziano Hal");
    assert_eq!(hal.schedule[0].activity, "prepara il tè");
    assert_eq!(
        hal.schedule[1].activity,
        english.npcs["hal"].schedule[1].activity
    );
    assert_eq!(
        hal.nodes["first"].say,
        vec![vec!["Entra, entra.".to_string()]]
    );
    // Everything else is the English, ids and conditions included.
    assert_eq!(hal.occupation, english.npcs["hal"].occupation);
    assert_eq!(hal.talk.len(), english.npcs["hal"].talk.len());
    assert_eq!(c.npcs.len(), english.npcs.len());
    assert_eq!(c.lang, Lang::It);
    assert_eq!(c.untranslated, english.untranslated - 3);
}

#[test]
fn an_empty_entry_keeps_the_english_in_its_place() {
    let english = italian(&[]).unwrap();
    let c = italian(&[(
        "data/lang/it/maps/archive_vault.toml",
        "[[warps]]\n\n[[warps]]\nblocked = \"La piastra runica è fredda e spenta.\"\n",
    )])
    .expect("loads");
    let (en, it) = (
        &english.maps["archive_vault"].def.warps,
        &c.maps["archive_vault"].def.warps,
    );
    assert_eq!(it[0].blocked, en[0].blocked);
    assert_eq!(
        it[1].blocked.as_deref(),
        Some("La piastra runica è fredda e spenta.")
    );
}

#[test]
fn english_ignores_the_translations() {
    let (assets, art) = with(&[(HAL, "not toml at all [")]);
    let c = Content::load(&assets, &art).expect("English never reads data/lang");
    assert_eq!(c.lang, Lang::En);
    assert_eq!(c.untranslated, 0);
}

#[test]
fn only_text_can_be_translated() {
    let e = errors(&[(HAL, "[[npc]]\nid = \"hal\"\nsprite = \"guard\"\n")]);
    assert!(
        e.contains("npc[hal].sprite: only text can be translated"),
        "{e}"
    );
    let e = errors(&[(HAL, "[[npc]]\nid = \"hal\"\nage = 30\n")]);
    assert!(e.contains("only text can be translated"), "{e}");
    let e = errors(&[(HAL, "[[npc]]\nid = \"hal\"\nnickname = \"Hal\"\n")]);
    assert!(
        e.contains("npc[hal].nickname: not in the English file"),
        "{e}"
    );
}

#[test]
fn entries_must_exist_in_english() {
    let e = errors(&[(HAL, "[[npc]]\nid = \"nobody\"\nname = \"Nessuno\"\n")]);
    assert!(e.contains("no entry with id \"nobody\""), "{e}");
    let e = errors(&[(HAL, "[[npc]]\nname = \"Senza id\"\n")]);
    assert!(e.contains("give the id of the entry"), "{e}");
    let long = format!(
        "[[npc]]\nid = \"hal\"\nschedule = [{}]\n",
        ["{ activity = \"x\" }"; 9].join(", ")
    );
    let e = errors(&[(HAL, &long)]);
    assert!(e.contains("entries in English, more here"), "{e}");
    let e = errors(&[("data/lang/it/npcs/atlantis.toml", "")]);
    assert!(e.contains("there is no data/npcs/atlantis.toml"), "{e}");
}

#[test]
fn placeholders_must_stay() {
    let e = errors(&[(
        "data/lang/it/skills.toml",
        "[[skill]]\nid = \"heavy_swing\"\nverb = \"Carica un colpo pesante!\"\n",
    )]);
    assert!(e.contains("placeholders"), "{e}");
    italian(&[(
        "data/lang/it/skills.toml",
        "[[skill]]\nid = \"heavy_swing\"\nverb = \"{user} carica un colpo pesante!\"\n",
    )])
    .expect("same placeholders");
}

fn text(app: &App) -> String {
    let buf = demo::render(app, 160, 45);
    buf.content().iter().map(|c| c.symbol()).collect()
}

#[test]
fn the_settings_switch_the_language_at_once() {
    let mut app = App::new(Ctx::boot(None).expect("content loads"));
    assert!(text(&app).contains("New Game"));
    // Title: New Game, Settings, ...
    app.press(Act::Down);
    app.press(Act::Confirm);
    for _ in 0..4 {
        app.press(Act::Down);
    }
    app.press(Act::Right);
    assert_eq!(app.ctx.settings.language, "en");
    assert_eq!(app.ctx.lang, Lang::En);
    app.press(Act::Right);
    assert_eq!(app.ctx.settings.language, "it");
    assert_eq!(app.ctx.lang, Lang::It);
    assert_eq!(app.ctx.content.lang, Lang::It);
    let screen = text(&app);
    assert!(screen.contains("Impostazioni"), "{screen}");
    assert!(screen.contains("Italiano"));
    app.press(Act::Cancel);
    assert!(text(&app).contains("Nuova partita"));
    // Auto follows the system's or the browser's language. The title cursor is still on
    // Settings.
    app.press(Act::Confirm);
    for _ in 0..4 {
        app.press(Act::Down);
    }
    app.press(Act::Right);
    assert_eq!(app.ctx.settings.language, "auto");
    assert_eq!(app.ctx.lang, Lang::En);
    app.ctx.set_system_lang(Lang::It);
    assert_eq!(app.ctx.lang, Lang::It);
    assert!(text(&app).contains("Automatica (Italiano)"));
}

/// The English sentences the code asks to translate: the literals of `tr(` and `trf(`.
fn ui_keys() -> Vec<String> {
    fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut paths = Vec::new();
    files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut paths,
    );
    let mut keys = Vec::new();
    for p in paths {
        let src = std::fs::read_to_string(&p).unwrap();
        for call in ["tr(", "trf("] {
            let mut rest = src.as_str();
            while let Some(i) = rest.find(call) {
                let before = rest[..i].chars().last();
                rest = &rest[i + call.len()..];
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let arg = rest.trim_start();
                let Some(lit) = arg.strip_prefix('"') else {
                    continue;
                };
                let mut s = String::new();
                let mut chars = lit.chars();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some(o) => s.push(o),
                            None => break,
                        },
                        _ => s.push(c),
                    }
                }
                keys.push(s);
            }
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

#[test]
fn every_interface_sentence_has_its_italian() {
    let keys = ui_keys();
    assert!(keys.len() > 50, "only {} sentences found", keys.len());
    let assets = Assets::embedded();
    let text = assets.get(&lang::ui_path(Lang::It)).expect("ui.toml");
    let table = Strings::parse(text).expect("ui.toml parses");
    let mut problems = Vec::new();
    for k in table.keys() {
        if !keys.iter().any(|c| c == k) {
            problems.push(format!("{k:?} is not asked for in the code"));
        } else if placeholders(k) != placeholders(table.get(k).unwrap()) {
            problems.push(format!("{k:?}: the placeholders differ"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    // New interface text comes with its Italian. `C2Q_LANG_KEYS=file cargo test --test lang`
    // writes the sentences still to translate.
    let todo: Vec<String> = keys
        .into_iter()
        .filter(|k| table.get(k).is_none())
        .map(|k| format!("{k:?} = \"\""))
        .collect();
    if let Some(out) = std::env::var_os("C2Q_LANG_KEYS") {
        std::fs::write(out, todo.join("\n") + "\n").unwrap();
    }
    assert!(
        todo.is_empty(),
        "{} sentences have no Italian in data/lang/it/ui.toml:\n{}",
        todo.len(),
        todo.join("\n")
    );
}

/// A translation of every text in the data that only disguises it: "IT:" in front and the case
/// of every letter turned over, placeholders kept ("Shopkeeper" becomes "IT:sHOPKEEPER"). Laid
/// over the English, it changes every name, title and line the game shows, and any rule that
/// compares or searches them stops matching.
fn marked() -> Vec<(String, String)> {
    use code2quest::content::overlay::TEXT_KEYS;
    use toml::Value;
    fn is_code(s: &str) -> bool {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }
    fn is_text(v: &Value) -> bool {
        match v {
            Value::String(_) => true,
            Value::Array(a) => !a.is_empty() && a.iter().all(is_text),
            _ => false,
        }
    }
    fn flip(s: &str) -> String {
        let mut out = String::new();
        let mut hole = false;
        for c in s.chars() {
            hole = (hole || c == '{') && c != '}';
            out.push(match c {
                _ if hole => c,
                'a'..='z' => c.to_ascii_uppercase(),
                'A'..='Z' => c.to_ascii_lowercase(),
                _ => c,
            });
        }
        out
    }
    fn mark(v: &Value) -> Value {
        match v {
            Value::String(s) if !is_code(s) => Value::String(format!("IT:{}", flip(s))),
            Value::Array(a) => Value::Array(a.iter().map(mark).collect()),
            other => other.clone(),
        }
    }
    fn texts(t: &toml::Table) -> toml::Table {
        let mut out = toml::Table::new();
        for (k, v) in t {
            let m = match v {
                Value::Table(inner) => Some(Value::Table(texts(inner))),
                Value::Array(a) if !a.is_empty() && a.iter().all(Value::is_table) => {
                    Some(Value::Array(
                        a.iter()
                            .map(|e| Value::Table(texts(e.as_table().unwrap())))
                            .collect(),
                    ))
                }
                v if TEXT_KEYS.contains(&k.as_str()) && is_text(v) => Some(mark(v)),
                _ => None,
            };
            let empty = match &m {
                Some(Value::Table(t)) => t.is_empty(),
                Some(Value::Array(a)) => {
                    a.iter().all(|e| e.as_table().is_some_and(|t| t.is_empty()))
                }
                _ => m.is_none(),
            };
            if !empty {
                out.insert(k.clone(), m.unwrap());
            }
        }
        if !out.is_empty()
            && let Some(id) = t.get("id")
        {
            out.insert("id".into(), id.clone());
        }
        out
    }
    let assets = Assets::embedded();
    let mut files = Vec::new();
    for (path, text) in assets.under("data/", ".toml") {
        if path.starts_with("data/lang/") {
            continue;
        }
        let value: toml::Table = toml::from_str(text).expect("data parses");
        let over = texts(&value);
        if !over.is_empty() {
            let rel = path.trim_start_matches("data/");
            files.push((
                format!("data/lang/it/{rel}"),
                toml::to_string(&over).unwrap(),
            ));
        }
    }
    files
}

/// Play the same game: a battle with the demo party, purchases and sales in every shop with
/// its keeper standing by, a talk with everyone in the village, ten days of the world. Returns
/// the state, without what is only there to be read and without the time played.
fn play(content: Content, art: Art) -> serde_json::Value {
    use code2quest::app::{Mode, Settings, talk::Talk};
    use code2quest::field::Field;
    use code2quest::input::Keymap;
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let ctx = Ctx::new(art, content, Settings::default(), keys);
    let mut app = demo::screen(ctx, "battle");
    // Read, confirm and fight until the map has the player again.
    let drive = |app: &mut App| {
        for f in 0..20_000 {
            match app.stack.last() {
                Some(Mode::Explore) => return,
                Some(Mode::Shop(_) | Mode::Menu(_)) => app.press(Act::Cancel),
                _ if f % 3 == 0 => app.press(Act::Confirm),
                _ => {}
            }
            app.tick();
        }
        panic!("the game never came back to the map");
    };
    drive(&mut app);
    let shops: Vec<(String, String, String)> = app
        .ctx
        .content
        .shops
        .values()
        .map(|s| (s.id.clone(), s.keeper.clone(), s.items[0].clone()))
        .collect();
    let mut traded = 0;
    for (shop, keeper, item) in shops {
        let content = &app.ctx.content;
        let s = app.session.as_mut().unwrap();
        let map = content
            .maps
            .keys()
            .find(|m| {
                Field::enter(m, &s.g, content)
                    .npcs
                    .iter()
                    .any(|n| n.npc == keeper)
            })
            .cloned();
        // A travelling keeper may be away today.
        let Some(map) = map else { continue };
        traded += 1;
        s.g.map = map.clone();
        s.field = Field::enter(&map, &s.g, content);
        let _ = s.g.buy(&shop, &item, 2, content);
        let _ = s.g.sell(&shop, &item, 1, content);
        app.tick();
    }
    assert!(traded >= 2, "only {traded} shops had their keeper in");
    let town = "thornwick";
    {
        let content = &app.ctx.content;
        let s = app.session.as_mut().unwrap();
        s.g.map = town.into();
        s.field = Field::enter(town, &s.g, content);
    }
    let people: Vec<String> = app
        .session
        .as_ref()
        .unwrap()
        .field
        .npcs
        .iter()
        .map(|n| n.npc.clone())
        .collect();
    for npc in people {
        if let Some(t) = Talk::npc(&mut app, &npc) {
            app.stack.push(Mode::Talk(Box::new(t)));
            drive(&mut app);
        }
    }
    for _ in 0..10 {
        app.session.as_mut().unwrap().g.time.advance(24 * 60);
        app.tick();
        drive(&mut app);
    }
    let g = &app.session.as_ref().unwrap().g;
    let mut v = serde_json::to_value(g).unwrap();
    // Messages, memories, the chronicle and the companions' names are text in the language of
    // the moment.
    v["messages"] = serde_json::Value::Null;
    for c in v["party"].as_array_mut().unwrap() {
        c["name"] = serde_json::Value::Null;
    }
    for n in v["world"]["npcs"].as_object_mut().unwrap().values_mut() {
        for m in n["memories"].as_array_mut().unwrap() {
            m["text"] = serde_json::Value::Null;
        }
    }
    for c in v["world"]["chronicle"].as_array_mut().unwrap() {
        c["text"] = serde_json::Value::Null;
    }
    // Time played follows the frames spent reading, and a longer translation has more pages:
    // it is time, not logic.
    v["play_seconds"] = serde_json::Value::Null;
    v
}

#[test]
fn logic_does_not_depend_on_language() {
    let marked = marked();
    assert!(marked.len() > 20, "only {} files marked", marked.len());
    let extra: Vec<(&str, &str)> = marked
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let (assets, art) = with(&extra);
    let it = Content::load_lang(&assets, &art, Lang::It).expect("the marked translation loads");
    assert_eq!(it.untranslated, 0, "every text is marked");
    let en = Content::load_lang(&assets, &art, Lang::En).unwrap();
    let english = play(en, art.clone());
    let italian = play(it, art.clone());
    // And the Italian that ships, interface text included.
    let shipped = Content::load_lang(&Assets::embedded(), &art, Lang::It).unwrap();
    let shipped = play(shipped, art);
    lang::enter(Lang::En, lang::english());
    assert!(
        english["bestiary"]
            .as_object()
            .is_some_and(|b| !b.is_empty()),
        "a battle was fought"
    );
    let mut differ = Vec::new();
    diff(&english, &italian, "", &mut differ);
    diff(&english, &shipped, "(shipped)", &mut differ);
    assert!(
        differ.is_empty(),
        "the game went differently in Italian:\n{}",
        differ.join("\n")
    );
}

/// Where two states part: flags, gold, inventory, friendship, factions, bestiary, anything.
fn diff(a: &serde_json::Value, b: &serde_json::Value, at: &str, out: &mut Vec<String>) {
    use serde_json::Value;
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) {
                let null = Value::Null;
                diff(
                    x.get(k).unwrap_or(&null),
                    y.get(k).unwrap_or(&null),
                    &format!("{at}.{k}"),
                    out,
                );
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                diff(p, q, &format!("{at}[{i}]"), out);
            }
        }
        _ if a != b => out.push(format!("{at}: {a} in English, {b} in Italian")),
        _ => {}
    }
}

#[test]
fn notes_beside_the_translations_are_not_data() {
    let c = italian(&[("data/lang/it/GLOSSARY.md", "# Glossario\n\n| HP | PV |\n")])
        .expect("a glossary next to the translations is fine");
    assert_eq!(c.lang, Lang::It);
}
