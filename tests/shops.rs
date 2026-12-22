//! The shops of Reedholm, the king's city: nothing sold in Thornwick, and in each kind of
//! gear something better than any other shop sells.

use code2quest::assets::Assets;
use code2quest::content::{Content, ItemKind};
use code2quest::render::Art;
use std::collections::BTreeSet;

const CITY: [&str; 3] = [
    "reedholm_apothecary",
    "reedholm_armoury",
    "reedholm_boatwright",
];

fn content() -> Content {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn wares<'c>(c: &'c Content, shops: &[&str]) -> BTreeSet<&'c str> {
    shops
        .iter()
        .flat_map(|s| c.shops[*s].items.iter().map(String::as_str))
        .collect()
}

#[test]
fn the_city_sells_nothing_from_thornwick_and_only_one_thing_quill_has() {
    let c = content();
    let city = wares(&c, &CITY);
    let thornwick = wares(&c, &["pell_provisions", "brannock_forge"]);
    assert!(
        city.is_disjoint(&thornwick),
        "{:?}",
        city.intersection(&thornwick)
    );
    // Feathers to bring the fallen back: nobody should have to walk back to the Archive.
    let quill = wares(&c, &["quill_wares"]);
    assert_eq!(
        city.intersection(&quill).copied().collect::<Vec<_>>(),
        ["kindling_feather"]
    );
}

#[test]
fn the_armoury_beats_every_other_shop_in_each_kind_of_gear() {
    let c = content();
    // The travelling merchants' shops are left out, read from the nomads' data: they sell
    // elemental pieces meant to sit above the city's armoury, as rare wares from the road.
    let nomads: Vec<&str> = c
        .nomads
        .iter()
        .flat_map(|n| n.merchant.iter().map(|m| m.id.as_str()))
        .collect();
    let elsewhere: BTreeSet<&str> = c
        .shops
        .keys()
        .filter(|s| !CITY.contains(&s.as_str()) && !nomads.contains(&s.as_str()))
        .flat_map(|s| c.shops[s].items.iter().map(String::as_str))
        .collect();
    for id in &c.shops["reedholm_armoury"].items {
        let it = &c.items[id];
        // The same kind: a weapon of the same class, or armour for the same slot and weight.
        let same = |o: &&&str| {
            let o = &c.items[**o];
            o.kind == it.kind && o.class == it.class && o.slot == it.slot
        };
        let best = elsewhere
            .iter()
            .filter(same)
            .map(|o| {
                let o = &c.items[*o];
                match it.kind {
                    ItemKind::Weapon => o.attack.max(o.magic),
                    _ => o.defense,
                }
            })
            .max()
            .unwrap_or(0);
        let ours = match it.kind {
            ItemKind::Weapon => it.attack.max(it.magic),
            _ => it.defense,
        };
        assert!(
            ours > best,
            "{id}: {ours} is no better than {best} elsewhere"
        );
    }
}
