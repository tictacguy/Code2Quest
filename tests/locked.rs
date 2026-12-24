//! A companion with `locked_when`: while all its conditions hold, they stay in the active
//! line-up. Neither moving them to the reserve nor swapping someone from the reserve into
//! their place works; once the conditions stop holding, both work again.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::Art;

fn assets(lock: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/companions.toml" {
                t.replace(
                    "id = \"ilka\"\n",
                    &format!("id = \"ilka\"\nlocked_when = [{lock}]\n"),
                )
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(lock: &str) -> Result<Content, Vec<String>> {
    let a = assets(lock);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

/// The village with Ilka and Oswin in the line-up and Maelis and Corvin in reserve.
fn party() -> App {
    let content = load("\"flag:test_lock\"").unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let art = Art::load(&assets("\"flag:test_lock\"")).expect("art loads");
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.party.truncate(1);
    g.active.truncate(1);
    for id in ["ilka", "oswin", "maelis", "corvin"] {
        g.recruit(id, &content);
    }
    g.active.truncate(3);
    app
}

#[test]
fn a_locked_companion_stays_in_the_line_up_while_the_condition_holds() {
    let mut app = party();
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    let hero = g.party[0].id.clone();
    assert_eq!(g.active, [hero.as_str(), "ilka", "oswin"]);

    // Not locked yet: Ilka can go to the reserve and come back.
    assert!(g.toggle_active("ilka", &content).is_ok());
    assert!(!g.active.contains(&"ilka".to_string()));
    assert!(g.toggle_active("ilka", &content).is_ok());
    assert_eq!(g.active, [hero.as_str(), "oswin", "ilka"]);

    g.flags.insert("test_lock".into());
    assert!(g.locked("ilka", &content));
    assert!(!g.locked("oswin", &content));
    let said = g.toggle_active("ilka", &content).unwrap_err();
    assert_eq!(said, "Ilka won't leave your side.");
    let said = g.replace_active(2, "maelis", &content).unwrap_err();
    assert_eq!(said, "Ilka won't leave your side.");
    assert_eq!(g.active, [hero.as_str(), "oswin", "ilka"]);

    // Others still move, and Ilka can change places inside the line-up.
    assert!(g.replace_active(1, "maelis", &content).is_ok());
    assert!(g.swap_active(1, 2).is_ok());
    assert_eq!(g.active, [hero.as_str(), "ilka", "maelis"]);

    g.flags.remove("test_lock");
    assert!(g.replace_active(1, "corvin", &content).is_ok());
    assert_eq!(g.active, [hero.as_str(), "corvin", "maelis"]);
}

#[test]
fn a_locked_newcomer_takes_the_last_companions_place_in_a_full_line_up() {
    for locked in [true, false] {
        let mut app = party();
        let content = app.ctx.content.clone();
        let g = &mut app.session.as_mut().unwrap().g;
        let hero = g.party[0].id.clone();
        // A full line-up without Ilka, who is yet to join.
        g.party.retain(|c| c.id != "ilka");
        g.active = [hero.as_str(), "oswin", "maelis", "corvin"]
            .map(String::from)
            .into();
        if locked {
            g.flags.insert("test_lock".into());
        }
        // Corvin is no longer as he was when he joined.
        let corvin = g.party.iter_mut().find(|c| c.id == "corvin").unwrap();
        corvin.level += 3;
        assert!(!corvin.equipment.slots.is_empty(), "wearing something");
        let before = corvin.clone();
        g.messages.clear();
        g.recruit("ilka", &content);
        let last = if locked { "ilka" } else { "corvin" };
        assert_eq!(g.active, [hero.as_str(), "oswin", "maelis", last]);
        assert_eq!(g.party.len(), 5, "nobody leaves the party");
        assert_eq!(
            g.member("corvin"),
            Some(&before),
            "the same level and gear, in the line-up or in the reserve"
        );
        let moved = "Corvin moves to the reserve.".to_string();
        assert_eq!(g.messages.contains(&moved), locked, "{:?}", g.messages);
    }
}

#[test]
fn check_reads_the_conditions_of_locked_when() {
    assert!(load("\"party:ilka\"").is_ok());
    let errors = load("\"party:nobody\"").unwrap_err();
    assert_eq!(
        errors,
        ["companion ilka: locked_when: unknown companion nobody"]
    );
}
