//! A place's banner: arriving in a place from another one (or from none) hangs out its board
//! once the scene is out of black, for about two and a half seconds; the rooms of one place
//! share it. Enter or Esc takes it away, walking goes on under it, and with effects off it
//! hangs still. `--check` refuses places it could not draw and maps of unknown places.

use code2quest::app::banner::{self, BANNER_FRAMES};
use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::BannerFrame;
use code2quest::content::Content;
use code2quest::input::{Act, Keymap};
use code2quest::lang::Lang;
use code2quest::render::{Art, Canvas, Rgb};

/// `rows` rows of `width` copies of `c`.
fn grid(width: usize, rows: usize, c: char) -> String {
    format!("{}\n", c.to_string().repeat(width)).repeat(rows)
}

/// Boards with the sizes the art uses (32x56, the board on rows 16 to 55, chains above) and one
/// emblem, in plain colours.
fn sprites() -> Vec<(String, String)> {
    let frame = |name: &str| format!("frame {name}\n{}{}", grid(32, 16, '.'), grid(32, 40, '2'));
    let boards = format!(
        "sprite banners\nsize 32 56\n{}{}{}",
        frame("village_l"),
        frame("village_m"),
        frame("village_r")
    );
    let emblems = format!(
        "sprite emblems\nsize 32 32\nframe thornwick\n{}",
        grid(32, 32, 'K')
    );
    vec![
        ("assets/sprites/ui/banners.sprite".into(), boards),
        ("assets/sprites/ui/emblems.sprite".into(), emblems),
    ]
}

const PLACES: &str =
    "[thornwick]\nname = \"Thornwick\"\nframe = \"village\"\nemblem = \"thornwick\"\n";

/// The real content with Thornwick and its inn in the place, and `extra` files laid over it.
fn assets(extra: &[(&str, &str)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    files.extend(sprites());
    // Only Thornwick and its inn belong to a place here, whatever the real maps say.
    for (path, text) in files.iter_mut() {
        if path.starts_with("data/maps/") {
            *text = text
                .lines()
                .filter(|l| !l.starts_with("place = "))
                .map(|l| format!("{l}\n"))
                .collect();
        }
    }
    for map in ["thornwick", "inn"] {
        let path = format!("data/maps/{map}.toml");
        let f = files.iter_mut().find(|(p, _)| *p == path).unwrap();
        f.1 = format!("place = \"thornwick\"\n{}", f.1);
    }
    let mut set = |path: &str, text: &str| match files.iter_mut().find(|(p, _)| p == path) {
        Some(f) => f.1 = text.into(),
        None => files.push((path.into(), text.into())),
    };
    set("data/places.toml", PLACES);
    for (path, text) in extra {
        set(path, text);
    }
    Assets::from_files(files)
}

fn load(extra: &[(&str, &str)], lang: Lang) -> Result<Content, Vec<String>> {
    let a = assets(extra);
    let art = Art::load(&a).expect("art loads");
    Content::load_lang(&a, &art, lang)
}

fn app(effects: bool) -> App {
    let a = assets(&[]);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        effects,
        text_speed: "instant".into(),
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    let g = demo::demo_game(&app.ctx);
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
    app
}

fn banner(app: &App) -> Option<String> {
    let s = app.session.as_ref().unwrap();
    s.banner.as_ref().map(|b| b.place.clone())
}

/// Into the Vale and back into Thornwick, past the fade.
fn arrive(app: &mut App) {
    app.warp("vale", 10, 10);
    assert_eq!(banner(app), None, "the Vale has no banner");
    app.warp("thornwick", 45, 56);
}

#[test]
fn arriving_hangs_the_banner_out_after_the_fade_and_takes_it_down() {
    let mut app = app(true);
    arrive(&mut app);
    assert_eq!(banner(&app).as_deref(), Some("thornwick"));
    // Nothing counts while the scene comes out of black (the last frame of it at most).
    while app.darkness().is_some() {
        app.tick();
        assert!(app.session.as_ref().unwrap().banner.as_ref().unwrap().age <= 1);
    }
    for _ in 0..BANNER_FRAMES - 2 {
        app.tick();
    }
    assert!(banner(&app).is_some(), "still there just before the end");
    app.tick();
    assert_eq!(
        banner(&app),
        None,
        "gone after about two and a half seconds"
    );
}

#[test]
fn a_game_begun_in_a_place_shows_no_banner() {
    // A new game and a loaded save both begin a game; only arriving hangs a banner out, and
    // one still showing from the game before goes with it.
    let mut app = app(true);
    arrive(&mut app);
    assert!(banner(&app).is_some());
    let mut g = demo::demo_game(&app.ctx);
    // Where the road from the Vale comes in.
    (g.map, g.x, g.y) = ("thornwick".into(), 45, 57);
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack = q;
    for _ in 0..2 * BANNER_FRAMES {
        assert_eq!(banner(&app), None);
        app.tick();
    }
    assert_eq!(app.session.as_ref().unwrap().g.map, "thornwick");
}

#[test]
fn the_rooms_of_one_place_share_its_banner() {
    let mut app = app(true);
    app.warp("thornwick", 45, 56);
    assert_eq!(banner(&app).as_deref(), Some("thornwick"), "from Saltmere");
    app.warp("inn", 5, 5);
    assert_eq!(banner(&app), None, "from Thornwick into its inn");
    app.warp("thornwick", 45, 56);
    assert_eq!(banner(&app), None, "and back out");
}

#[test]
fn enter_takes_it_away_and_walking_goes_on_under_it() {
    let mut app = app(true);
    arrive(&mut app);
    while app.darkness().is_some() {
        app.tick();
    }
    let at = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        (g.x, g.y)
    };
    let before = at(&app);
    for act in [Act::Up, Act::Up, Act::Left, Act::Right] {
        app.press(act);
        for _ in 0..8 {
            app.tick();
        }
    }
    assert_ne!(at(&app), before, "the party walks");
    assert!(banner(&app).is_some(), "walking leaves the banner be");
    app.press(Act::Confirm);
    assert_eq!(banner(&app), None, "Enter takes it away");
    assert!(
        matches!(app.stack.last(), Some(code2quest::app::Mode::Explore)),
        "and does nothing else"
    );
}

/// The map's top rows with the banner drawn over a plain ground, on `ticks` frames after the
/// fade: how many pixels it covers.
fn covered(app: &mut App, ticks: u32) -> usize {
    while app.darkness().is_some() {
        app.tick();
    }
    for _ in 0..ticks {
        app.tick();
    }
    let ground = Rgb(1, 2, 3);
    let mut c = Canvas::new(400, 240, ground);
    banner::draw(app, &mut c);
    c.pixels.iter().filter(|&&p| p != ground).count()
}

#[test]
fn it_drops_in_with_effects_and_hangs_still_without() {
    let mut moving = app(true);
    arrive(&mut moving);
    let first = covered(&mut moving, 0);
    let landed = covered(&mut moving, 30);
    assert!(landed > 32 * 32, "it hangs there once landed: {landed}");
    assert!(
        first * 10 < landed,
        "with effects it starts above the map: {first}"
    );

    let mut still = app(false);
    arrive(&mut still);
    assert_eq!(
        covered(&mut still, 0),
        landed,
        "without effects it is there at once"
    );
}

#[test]
fn check_refuses_places_it_cannot_show() {
    let cases: [(&str, &str, &str); 4] = [
        (
            "data/maps/vale.toml",
            "place = \"nowhere\"\n",
            "unknown place nowhere",
        ),
        (
            "data/places.toml",
            "[thornwick]\nname = \"Thornwick\"\nframe = \"castle\"\nemblem = \"thornwick\"\n",
            "no frame castle_l",
        ),
        (
            "data/places.toml",
            "[thornwick]\nname = \"Thornwick\"\nframe = \"village\"\nemblem = \"saltmere\"\n",
            "no emblem saltmere",
        ),
        (
            "data/lang/it/places.toml",
            "[saltmere]\nname = \"Saltmere\"\n",
            "not in the English file",
        ),
    ];
    for (path, text, want) in cases {
        let text = if path.starts_with("data/maps/") {
            let base = Assets::embedded().get(path).unwrap().to_string();
            format!("{text}{base}")
        } else {
            text.to_string()
        };
        let errors = load(&[(path, &text)], Lang::It).err().unwrap_or_default();
        assert!(
            errors.iter().any(|e| e.contains(want)),
            "{path}: should fail with {want:?}, got {errors:?}"
        );
    }
    let it = load(
        &[(
            "data/lang/it/places.toml",
            "[thornwick]\nname = \"Borgo Spino\"\n",
        )],
        Lang::It,
    )
    .expect("the Italian name lays over");
    assert_eq!(it.places["thornwick"].name, "Borgo Spino");
}

/// The columns or rows of the pixels in `on`, from the first to after the last, halved: their
/// middle, in half pixels so that it is exact.
fn twice_the_middle(on: impl Iterator<Item = i32> + Clone) -> i32 {
    on.clone().min().expect("something is drawn") + on.max().unwrap() + 1
}

/// Every place's emblem, however its drawing sits in its frame, and its name hang together in
/// the middle of the board, side by side on one line, with names short and long, in both
/// languages. Here the boards are of one plain colour that no emblem has.
#[test]
fn the_emblem_and_the_name_are_in_the_middle_of_the_board() {
    const BOARD: char = '7';
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    let boards = files
        .iter_mut()
        .find(|(p, _)| p == "assets/sprites/ui/banners.sprite")
        .expect("the boards");
    boards.1 = "sprite banners\nsize 32 56\n".into();
    for kind in ["village", "dungeon", "castle", "wild"] {
        for part in ["l", "m", "r"] {
            let board = format!("{}{}", grid(32, 16, '.'), grid(32, 40, BOARD));
            boards.1 += &format!("frame {kind}_{part}\n{board}");
        }
    }
    let assets = Assets::from_files(files);
    let ground = Rgb(1, 2, 3);
    for lang in [Lang::En, Lang::It] {
        let art = Art::load(&assets).expect("art loads");
        let content = Content::load_lang(&assets, &art, lang).expect("content loads");
        let keys = Keymap::parse(Keymap::default_text()).unwrap();
        let settings = Settings {
            effects: false,
            language: if lang == Lang::It { "it" } else { "en" }.into(),
            ..Settings::default()
        };
        let mut app = App::new(Ctx::new(art, content, settings, keys));
        let g = demo::demo_game(&app.ctx);
        app.begin(g, None);
        let q = std::mem::take(&mut app.queue);
        app.stack = q;
        while app.darkness().is_some() {
            app.tick();
        }
        let places: Vec<(String, String)> = {
            let places = &app.ctx.content.places;
            places
                .iter()
                .map(|(id, p)| (id.clone(), p.name.clone()))
                .collect()
        };
        assert!(places.len() >= 6, "the real places");
        for (id, name) in &places {
            let names = [
                name.as_str(),
                "Eb",
                "Seashell Cave",
                "Grotta delle Conchiglie",
                "The Long Way Round the Drowned Moor",
            ];
            for name in names {
                let place = app.ctx.content.places.get_mut(id).unwrap();
                place.name = name.into();
                // The castle's cloth hangs from higher up than the boards.
                let middle = 2 * if place.frame == BannerFrame::Castle {
                    33
                } else {
                    36
                };
                app.session.as_mut().unwrap().banner = Some(banner::Banner::new(id));
                let mut c = Canvas::new(400, 240, ground);
                banner::draw(&app, &mut c);
                let at = |x: i32, y: i32| c.pixels[y as usize * 400 + x as usize];
                let board = at(200, 16);
                let mut drawn: Vec<(i32, i32)> = Vec::new();
                for y in 0..240 {
                    for x in 0..400 {
                        if ![ground, board].contains(&at(x, y)) {
                            drawn.push((x, y));
                        }
                    }
                }
                // The first four empty columns are between the emblem and the name.
                let mut x = drawn.iter().map(|p| p.0).min().expect("an emblem");
                while drawn.iter().any(|p| (x..x + 4).contains(&p.0)) {
                    x += 1;
                }
                let gap = x;
                let which = format!("{lang:?}, {id}, {name:?}");
                let emblem = drawn.iter().filter(|p| p.0 < gap).map(|p| p.1);
                let text = drawn.iter().filter(|p| p.0 >= gap).map(|p| p.1);
                let (emblem, text) = (twice_the_middle(emblem), twice_the_middle(text));
                assert!((emblem - middle).abs() <= 2, "{which}: emblem {emblem}/2");
                assert!((text - middle).abs() <= 2, "{which}: name {text}/2");
                // Both well inside the board, clear of its frame.
                let row = |x: &i32| at(*x, 36) != ground;
                let edges = (0..400).filter(row);
                let (from, to) = (edges.clone().min().unwrap(), edges.max().unwrap());
                let xs = drawn.iter().map(|p| p.0);
                let (first, last) = (xs.clone().min().unwrap(), xs.max().unwrap());
                assert!(
                    first - from >= 8 && to - last >= 8,
                    "{which}: off the board"
                );
                let across = twice_the_middle(drawn.iter().map(|p| p.0));
                assert!((across - 400).abs() <= 2, "{which}: across {across}/2");
            }
        }
    }
}
