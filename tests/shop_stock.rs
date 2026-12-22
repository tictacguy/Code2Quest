//! Shop items that wait for their conditions: better steel once the party has earned it.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::{Character, GameState};
use code2quest::render::Art;

/// The real content with Pell's list replaced.
fn load(items: &str) -> Result<Content, Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/shops.toml" {
                let start = t.find("items = [\"herb\"").unwrap();
                let end = start + t[start..].find('\n').unwrap();
                format!("{}items = {items}{}", &t[..start], &t[end..])
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    Content::load(&a, &Art::load(&a).unwrap())
}

#[test]
fn an_item_waits_for_its_conditions() {
    let c =
        load(r#"["herb", { item = "tonic", when = ["flag:tonic_ready"] }, "bitterroot"]"#).unwrap();
    let shop = &c.shops["pell_provisions"];
    // Every item, gated or not, is still known as sold here.
    assert_eq!(shop.items, ["herb", "tonic", "bitterroot"]);
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, &c);
    let mut g = GameState::new(1, hero, &c);
    let stock = |g: &GameState| shop.stock(|w| g.check_all(w, &c));
    assert_eq!(stock(&g), ["herb", "bitterroot"]);
    g.flags.insert("tonic_ready".into());
    assert_eq!(stock(&g), ["herb", "tonic", "bitterroot"]);
}

#[test]
fn shop_lists_are_checked() {
    let errs = load(
        r#"["herb", "herb", { item = "tonic", when = [] }, { item = "bitterroot", when = ["nonsense:x"] }]"#,
    )
    .unwrap_err()
    .join("\n");
    for want in [
        "shop pell_provisions: herb is listed twice",
        "shop pell_provisions: tonic: an empty when",
        "shop pell_provisions: bitterroot:",
    ] {
        assert!(errs.contains(want), "missing {want:?} in:\n{errs}");
    }
}

#[test]
fn a_wrong_key_in_a_shop_is_an_error() {
    // On the shop: "greting" for "greeting".
    let errs = load("[\"herb\"]\ngreting = \"Hello\"")
        .unwrap_err()
        .join("\n");
    assert!(errs.contains("greting"), "{errs}");
    // On an item waiting for its conditions: "wen" for "when", or a key it does not have.
    for entry in [
        r#"{ item = "tonic", wen = ["flag:tonic_ready"] }"#,
        r#"{ item = "tonic", when = ["flag:tonic_ready"], price = 5 }"#,
    ] {
        let errs = load(&format!("[\"herb\", {entry}]"))
            .unwrap_err()
            .join("\n");
        assert!(errs.contains("shops.toml"), "{entry}: {errs}");
    }
}
