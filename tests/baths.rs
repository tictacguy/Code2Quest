//! Fenn at the baths does not heal: he brings fallen companions back and draws poison out. His
//! box says so, in both languages, whether anyone has fallen or not.

use code2quest::app::town::Prompt;
use code2quest::app::{App, Ctx, Mode, demo};

fn baths(lang: &str, fallen: bool) -> String {
    let mut ctx = Ctx::boot(None).expect("content loads");
    let mut settings = ctx.settings.clone();
    settings.language = lang.into();
    ctx.set_settings(settings);
    let mut app: App = demo::village(ctx);
    if fallen {
        app.session.as_mut().unwrap().g.party[1].hp = 0;
    }
    let p = Prompt::chapel(&app, 10);
    app.stack.push(Mode::Prompt(p));
    demo::text(&demo::render(&app, 227, 64))
}

#[test]
fn the_baths_offer_to_bring_back_the_fallen() {
    for (lang, title, button, nobody, fallen) in [
        (
            "en",
            "Baths",
            "Bring back the fallen",
            "Nobody in your party has fallen today.",
            "The fallen can be brought back, and poison drawn out.",
        ),
        (
            "it",
            "Fonte",
            "Riporta in piedi i caduti",
            "Oggi nessuno del gruppo è caduto.",
            "Chi è caduto può tornare in piedi, e il veleno si può estrarre.",
        ),
    ] {
        let calm = baths(lang, false);
        assert!(calm.contains(title), "{lang}: the title stays\n{calm}");
        assert!(calm.contains(nobody), "{lang}: nobody has fallen\n{calm}");
        assert!(calm.contains(button), "{lang}: the button\n{calm}");
        let after_a_fight = baths(lang, true);
        assert!(after_a_fight.contains(fallen), "{lang}\n{after_a_fight}");
        assert!(after_a_fight.contains(button), "{lang}\n{after_a_fight}");
    }
    for old in [
        "Ask for healing",
        "needs tending today",
        "Fatti curare",
        "ha bisogno di cure",
    ] {
        assert!(
            !baths("en", false).contains(old) && !baths("it", false).contains(old),
            "{old}"
        );
    }
}
