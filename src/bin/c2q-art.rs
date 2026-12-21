//! Art tool: renders sprites, tiles and whole screens to PNG so they can be checked by eye.
//!
//! ```text
//! c2q-art sheet [--filter PREFIX] [--scale N] [--out DIR]   one contact sheet per .sprite file
//! c2q-art sprite NAME [--frame F] [--scale N] [--out FILE]   a single sprite frame
//! c2q-art compose SCENE.txt [--scale N] [--out FILE]          tiles and sprites together
//! c2q-art screen NAME|all [--size WxH] [--out DIR]            real game screens
//!               [--ticks N]     after N frames (1/30 s each) of animation
//! c2q-art walk [--size WxH] [--frames N] [--out DIR]           a walk round the village square
//!               [--map ID --at X,Y --hold up|down|left|right]  or one held direction from a spot
//! c2q-art map ID [--scale N] [--ticks N] [--hero X,Y] [--out FILE]   a whole map, as the game draws it
//! c2q-art story ID|all [--size WxH] [--t MS] [--out DIR]       a frame of assets/story.toml
//!               [--frames N --fps F]  N PNGs from --t on, F a second (for a video)
//! ```
//!
//! `story` draws a story frame as the title is drawn: the 384x216 stage centred on a canvas
//! of `--size` screen pixels (1920x1080 by default) divided by a whole zoom, the screen
//! height over 216, then scaled back up. Layers that repeat fill the sides.
//!
//! `screen` and `walk` draw as the browser does: cells of 6S x 12S pixels with the art as
//! full-resolution images under them, S set by `--browser S` (2 by default). `--night` sets
//! the clock to 22:00 first, as the `night` screen does; `--hour H` sets it to any hour, such
//! as 18 for dusk or 5 for dawn.
//!
//! `--bg NAME` on `sheet` fills the background with a tile instead of a checkerboard.
//!
//! `--biome ID` draws in the colours of `assets/palettes/ID.toml`. On `sheet`, `sprite` and
//! `compose` every sprite takes them; on `screen` and `walk` every map is given that biome,
//! so its scenery takes them and people keep the base palette, as in the game.
//!
//! `--lang en|it` on `screen` and `walk` shows the game in that language (English by default).
//!
//! A scene file:
//!
//! ```text
//! legend
//! g grass
//! t tree
//! w water:f1
//! end
//! grid
//! gggtt
//! gwwgg
//! end
//! place hero down_0 1 0
//! ```
//!
//! `place` puts a sprite on a tile, standing on its bottom edge. For posters (the social
//! preview) a scene can also work in pixels: `canvas W H` sets the size, `at NAME FRAME X Y`
//! draws a sprite with its top left at X,Y, and `backdrop NAME FRAME X Y` draws an opaque
//! sprite whose border pixels continue to the canvas edges, as the title screen does.
//! `tile NAME FRAME Y [X]` repeats a sprite side by side across the whole width, starting
//! at X (default 0). Pixel lines are drawn in file order, after the grid.

use code2quest::assets::Assets;
use code2quest::render::png;
use code2quest::render::{Art, Canvas, DrawOpts, Rgb};
use std::path::PathBuf;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

/// `--night` or `--hour H`: move the game clock to 22:00 or to hour H, so outdoor maps take
/// the colours of that hour and dark maps their lantern. True only when there was a game to
/// change (the title and character creation have none).
fn night(args: &[String], app: &mut code2quest::app::App) -> bool {
    let hour = match arg(args, "--hour") {
        Some(h) => h
            .parse::<u64>()
            .ok()
            .filter(|h| *h < 24)
            .expect("--hour 0..23"),
        None if args.iter().any(|a| a == "--night") => 22,
        None => return false,
    };
    let Some(s) = app.session.as_mut() else {
        return false;
    };
    s.g.time.advance_to_hour(hour);
    true
}

/// `--biome ID`: the biome to draw with, which must have a file in `assets/palettes/`.
fn biome(args: &[String], art: &Art) -> Option<String> {
    let id = arg(args, "--biome")?;
    if !art.biomes.contains_key(&id) {
        let known: Vec<&str> = art.biomes.keys().map(String::as_str).collect();
        eprintln!(
            "error: no biome {id} (assets/palettes/{id}.toml); there are: {}",
            if known.is_empty() {
                "none".to_string()
            } else {
                known.join(", ")
            }
        );
        std::process::exit(1);
    }
    Some(id)
}

/// The game's context in the `--lang` asked for, with every map given the `--biome` if there
/// is one.
fn boot(args: &[String]) -> code2quest::app::Ctx {
    let mut ctx = code2quest::app::Ctx::boot(None).unwrap_or_else(|e| {
        eprintln!("{}", e.join("\n"));
        std::process::exit(1);
    });
    let code = arg(args, "--lang").unwrap_or_else(|| "en".into());
    if code2quest::lang::Lang::parse(&code).is_none() {
        eprintln!("--lang: en or it");
        std::process::exit(1);
    }
    let mut settings = ctx.settings.clone();
    settings.language = code;
    ctx.set_settings(settings);
    if let Some(id) = biome(args, &ctx.art) {
        for m in ctx.content.maps.values_mut() {
            m.def.biome = Some(id.clone());
        }
    }
    ctx
}

fn label(c: &mut Canvas, x: i32, y: i32, text: &str, color: Rgb) {
    let mut cx = x;
    for ch in text.chars() {
        if let Some(rows) = code2quest::render::font::glyph(ch) {
            for (ry, row) in rows.iter().enumerate() {
                for (rx, bit) in row.chars().enumerate() {
                    if bit == '#' {
                        c.set(cx + rx as i32, y + ry as i32, color);
                    }
                }
            }
        }
        cx += 6;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let assets = Assets::load().expect("read content");
    let art = match Art::load(&assets) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    let palette = art.scene_palette(biome(&args, &art).as_deref());
    let scale: usize = arg(&args, "--scale")
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    match args.first().map(String::as_str) {
        Some("screen") => {
            screens(&args);
        }
        Some("walk") => {
            walk(&args);
        }
        Some("map") => {
            whole_map(&args, scale);
        }
        Some("story") => {
            story(&args, &art);
        }
        Some("sheet") => {
            let out = PathBuf::from(arg(&args, "--out").unwrap_or_else(|| "target/art".into()));
            let filter = arg(&args, "--filter").unwrap_or_default();
            let mut groups: std::collections::BTreeMap<String, Vec<&code2quest::render::Sprite>> =
                Default::default();
            for (path, text) in assets.under("assets/sprites/", ".sprite") {
                let names: Vec<String> =
                    code2quest::render::sprite::parse(path, text, &art.palette)
                        .unwrap()
                        .into_iter()
                        .map(|s| s.name)
                        .collect();
                let stem = path
                    .trim_start_matches("assets/sprites/")
                    .trim_end_matches(".sprite")
                    .replace('/', "-");
                if !stem.starts_with(&filter) {
                    continue;
                }
                groups.insert(stem, names.iter().filter_map(|n| art.sprite(n)).collect());
            }
            let checker = [art.color("stone-2"), art.color("stone-1")];
            let bg_tile = arg(&args, "--bg").map(|n| {
                art.sprite(&n)
                    .unwrap_or_else(|| panic!("no sprite {n}"))
                    .clone()
            });
            for (stem, sprites) in groups {
                let pad = 4;
                let label_h = 10;
                let row_h: Vec<usize> = sprites.iter().map(|s| s.height + label_h + pad).collect();
                let width = sprites
                    .iter()
                    .map(|s| pad + s.frames.len() * (s.width + pad))
                    .max()
                    .unwrap_or(16)
                    .max(120);
                let height = row_h.iter().sum::<usize>() + pad;
                let mut canvas = Canvas::new(width, height, checker[0]);
                if let Some(t) = &bg_tile {
                    for ty in (0..height).step_by(t.height) {
                        for tx in (0..width).step_by(t.width) {
                            canvas.draw_frame(
                                palette,
                                t,
                                &t.frames[0],
                                tx as i32,
                                ty as i32,
                                DrawOpts::default(),
                            );
                        }
                    }
                } else {
                    for y in 0..height {
                        for x in 0..width {
                            if ((x / 4) + (y / 4)) % 2 == 1 {
                                canvas.set(x as i32, y as i32, checker[1]);
                            }
                        }
                    }
                }
                let mut y = pad as i32;
                for (s, h) in sprites.iter().zip(row_h) {
                    label(&mut canvas, pad as i32, y, &s.name, art.color("lemon"));
                    let mut x = pad as i32;
                    for f in &s.frames {
                        canvas.draw_frame(
                            palette,
                            s,
                            f,
                            x,
                            y + label_h as i32,
                            DrawOpts::default(),
                        );
                        x += (s.width + pad) as i32;
                    }
                    y += h as i32;
                }
                let path = out.join(format!("{stem}.png"));
                png::save(&canvas.scaled(scale), &path).unwrap();
                println!("{}", path.display());
            }
        }
        Some("sprite") => {
            let name = args.get(1).expect("sprite NAME");
            let s = art
                .sprite(name)
                .unwrap_or_else(|| panic!("no sprite {name}"));
            let frame = arg(&args, "--frame").unwrap_or_else(|| s.frames[0].name.clone());
            let mut canvas = Canvas::new(s.width, s.height, art.color("stone-1"));
            canvas.draw(palette, s, &frame, 0, 0, DrawOpts::default());
            let out = PathBuf::from(
                arg(&args, "--out").unwrap_or_else(|| format!("target/art/{name}-{frame}.png")),
            );
            png::save(&canvas.scaled(scale), &out).unwrap();
            println!("{}", out.display());
        }
        Some("compose") => {
            let file = args.get(1).expect("compose SCENE.txt");
            let text = std::fs::read_to_string(file).expect("read scene");
            // Ground sprites bigger than a tile are sampled by world pixel, as the game draws
            // them, so a wide one does not repeat every tile.
            let ground: std::collections::HashSet<String> =
                code2quest::content::Content::load(&assets, &art)
                    .map(|c| {
                        c.tiles
                            .iter()
                            .filter(|t| t.layer == code2quest::content::Layer::Ground)
                            .map(|t| t.sprite.clone())
                            .collect()
                    })
                    .unwrap_or_default();
            let mut legend = std::collections::HashMap::new();
            let mut grid: Vec<Vec<char>> = Vec::new();
            let mut places = Vec::new();
            let mut size = None;
            let mut backdrop = None;
            // Pixel placements in file order: (repeat sideways, name, frame, x, y).
            let mut ats: Vec<(bool, String, String, i32, i32)> = Vec::new();
            let mut mode = "";
            for line in text.lines() {
                let t = line.trim_end();
                if t.trim().is_empty() || t.trim_start().starts_with('#') {
                    continue;
                }
                match (mode, t.trim()) {
                    (_, "legend") => mode = "legend",
                    (_, "grid") => mode = "grid",
                    (_, "end") => mode = "",
                    ("legend", l) => {
                        let mut it = l.split_whitespace();
                        let key = it.next().unwrap().chars().next().unwrap();
                        legend.insert(
                            key,
                            it.next().expect("legend: KEY sprite[:frame]").to_string(),
                        );
                    }
                    ("grid", l) => grid.push(l.chars().collect()),
                    (_, l) if l.starts_with("place ") => {
                        let w: Vec<&str> = l.split_whitespace().collect();
                        places.push((
                            w[1].to_string(),
                            w[2].to_string(),
                            w[3].parse::<i32>().unwrap(),
                            w[4].parse::<i32>().unwrap(),
                        ));
                    }
                    (_, l) if l.starts_with("canvas ") => {
                        let w: Vec<usize> = l
                            .split_whitespace()
                            .skip(1)
                            .map(|n| n.parse().expect("canvas W H"))
                            .collect();
                        size = Some((w[0], w[1]));
                    }
                    (_, l) if l.starts_with("tile ") => {
                        let w: Vec<&str> = l.split_whitespace().collect();
                        ats.push((
                            true,
                            w[1].to_string(),
                            w[2].to_string(),
                            w.get(4).map_or(0, |x| x.parse().expect("X")),
                            w[3].parse().expect("Y"),
                        ));
                    }
                    (_, l) if l.starts_with("at ") || l.starts_with("backdrop ") => {
                        let w: Vec<&str> = l.split_whitespace().collect();
                        let spec = (
                            w[1].to_string(),
                            w[2].to_string(),
                            w[3].parse::<i32>().expect("X"),
                            w[4].parse::<i32>().expect("Y"),
                        );
                        if w[0] == "at" {
                            ats.push((false, spec.0, spec.1, spec.2, spec.3));
                        } else {
                            backdrop = Some(spec);
                        }
                    }
                    (_, l) => panic!("scene: unexpected line {l:?}"),
                }
            }
            let rows = grid.len();
            let cols = grid.iter().map(Vec::len).max().unwrap_or(0);
            let (cw, ch) = size.unwrap_or((cols * 16, rows * 16));
            let mut canvas = Canvas::new(cw, ch, art.color("ink"));
            if let Some((name, frame, bx, by)) = &backdrop {
                let s = art
                    .sprite(name)
                    .unwrap_or_else(|| panic!("no sprite {name}"));
                let f = s.frame_or_first(frame);
                let (sw, sh) = (s.width as i32, s.height as i32);
                // Edge columns are often dithered, so they continue in pairs to keep the checker.
                let edge = |x: i32| {
                    if x < 0 {
                        x.rem_euclid(2)
                    } else if x >= sw {
                        sw - 2 + (x - sw).rem_euclid(2)
                    } else {
                        x
                    }
                };
                for y in 0..ch as i32 {
                    for x in 0..cw as i32 {
                        let i = ((y - by).clamp(0, sh - 1) * sw + edge(x - bx)) as usize;
                        if let Some(p) = f.pixels[i] {
                            canvas.set(x, y, palette.colors[p as usize]);
                        }
                    }
                }
            }
            for (y, row) in grid.iter().enumerate() {
                for (x, key) in row.iter().enumerate() {
                    let Some(spec) = legend.get(key) else {
                        continue;
                    };
                    let (name, frame) = spec.split_once(':').unwrap_or((spec, ""));
                    let s = art
                        .sprite(name)
                        .unwrap_or_else(|| panic!("no sprite {name}"));
                    if (s.width > 16 || s.height > 16) && ground.contains(name) {
                        let f = s.frame_or_first(frame);
                        for py in 0..16 {
                            for px in 0..16 {
                                let (wx, wy) = (x * 16 + px, y * 16 + py);
                                let i = (wy % s.height) * s.width + wx % s.width;
                                if let Some(p) = f.pixels[i] {
                                    canvas.set(wx as i32, wy as i32, palette.colors[p as usize]);
                                }
                            }
                        }
                        continue;
                    }
                    canvas.draw(
                        palette,
                        s,
                        frame,
                        x as i32 * 16,
                        y as i32 * 16,
                        DrawOpts::default(),
                    );
                }
            }
            for (name, frame, x, y) in places {
                let s = art
                    .sprite(&name)
                    .unwrap_or_else(|| panic!("no sprite {name}"));
                let ox = x * 16 + 8 - s.width as i32 / 2;
                let oy = y * 16 + 16 - s.height as i32;
                canvas.draw(palette, s, &frame, ox, oy, DrawOpts::default());
            }
            for (repeat, name, frame, x, y) in ats {
                let s = art
                    .sprite(&name)
                    .unwrap_or_else(|| panic!("no sprite {name}"));
                let sw = s.width as i32;
                let first = if repeat { x.rem_euclid(sw) - sw } else { x };
                let last = if repeat { cw as i32 } else { x + 1 };
                for ox in (first..last).step_by(sw.max(1) as usize) {
                    canvas.draw(palette, s, &frame, ox, y, DrawOpts::default());
                }
            }
            let stem = std::path::Path::new(file)
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .to_string();
            let out = PathBuf::from(
                arg(&args, "--out").unwrap_or_else(|| format!("target/art/scene-{stem}.png")),
            );
            png::save(&canvas.scaled(scale), &out).unwrap();
            println!("{}", out.display());
        }
        _ => {
            eprintln!("usage: c2q-art sheet|sprite … (see the source header)");
            std::process::exit(2);
        }
    }
}

/// `--browser S`: the scale the browser draws at, cells of 6S x 12S pixels (2 by default).
fn browser_scale(args: &[String], app: &mut code2quest::app::App) -> usize {
    let s = arg(args, "--browser")
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|s| *s > 0)
        .unwrap_or(2);
    app.surface
        .set_cell_size(((png::CW * s) as u32, (png::CH * s) as u32));
    s
}

/// `walk`: a scripted walk round the village square, one PNG per frame, as the browser shows
/// it. With `--map ID --at X,Y --hold DIR` the hero starts there instead and holds one
/// direction.
fn walk(args: &[String]) {
    use code2quest::app::demo;
    use code2quest::input::Act;
    let (w, h) = arg(args, "--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((120u16, 40u16));
    let frames: u32 = arg(args, "--frames")
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let mut app = demo::village(boot(args));
    let mut walker = demo::Walker::default();
    let scale = browser_scale(args, &mut app);
    let default_out = if night(args, &mut app) {
        "target/art/walk-night"
    } else {
        "target/art/walk"
    };
    let out = PathBuf::from(arg(args, "--out").unwrap_or_else(|| default_out.into()));
    std::fs::create_dir_all(&out).expect("create output folder");
    let hold = arg(args, "--map").map(|map| {
        let (x, y) = arg(args, "--at")
            .and_then(|s| {
                let (a, b) = s.split_once(',')?;
                Some((a.parse().ok()?, b.parse().ok()?))
            })
            .expect("--at X,Y");
        app.warp(&map, x, y);
        let act = match arg(args, "--hold").as_deref() {
            Some("up") => Act::Up,
            Some("left") => Act::Left,
            Some("right") => Act::Right,
            _ => Act::Down,
        };
        app.held = vec![act];
        act
    });
    for i in 0..frames {
        let buf = demo::render(&app, w, h);
        let shot = png::browser_shot(
            &buf,
            &app.surface.take_layers(),
            &app.surface.take_veils(),
            scale,
        );
        png::save(&shot, &out.join(format!("{i:03}.png"))).expect("write png");
        match hold {
            Some(act) => {
                if i == 0 {
                    app.press(act);
                }
                app.tick();
            }
            None => walker.step(&mut app),
        }
    }
    println!("{} frames in {}", frames, out.display());
}

/// `map ID`: the whole map at one pixel per art pixel (times `--scale`), drawn by the game's
/// own painter: blended ground and its foam, floors, buildings, objects and roofs sorted by
/// their feet. `--ticks N` moves animations on, `--hero X,Y` stands the hero there.
fn whole_map(args: &[String], scale: usize) {
    use code2quest::app::demo;
    use code2quest::app::mapdraw::{Item, Painter, TILE, paint_items};
    use code2quest::field::Field;
    let id = args.get(1).expect("map ID");
    let app = demo::village(boot(args));
    let (art, content) = (&app.ctx.art, &app.ctx.content);
    let g = &app.session.as_ref().expect("a game in progress").g;
    let f = Field::enter(id, g, content);
    let ticks: u64 = arg(args, "--ticks")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut c = Canvas::new(
        (f.width * TILE) as usize,
        (f.height * TILE) as usize,
        art.color("ink"),
    );
    let win = (0, 0, f.width - 1, f.height - 1);
    let mut painter = Painter::new(art, content, &f, ticks);
    painter.prepare(win.0, win.1, win.2, win.3);
    painter.paint_ground(&mut c, 0, 0);
    painter.paint_decals(&mut c, 0, 0, win);
    painter.paint_floor(&mut c, 0, 0, win);
    painter.paint_structures(&mut c, 0, 0, win);
    let mut items = painter.objects(win);
    items.extend(painter.roofs(win));
    if let Some((x, y)) = arg(args, "--hero").and_then(|s| {
        let (a, b) = s.split_once(',')?;
        Some((a.parse::<i32>().ok()?, b.parse::<i32>().ok()?))
    }) && let Some(sp) = art.sprite(&g.hero().sprite)
    {
        let feet = y * TILE + TILE;
        items.push(Item {
            feet,
            x: x * TILE + TILE / 2 - sp.width as i32 / 2,
            y: feet - sp.height as i32,
            sprite: sp.name.clone(),
            frame: "down_0".into(),
            recolor: Vec::new(),
            shadow: Some((x * TILE + TILE / 2, feet - 2, 6)),
            scenery: false,
            lit: false,
        });
    }
    paint_items(
        &mut c,
        art,
        painter.palettes(&art.palette),
        &mut items,
        0,
        0,
    );
    let out =
        PathBuf::from(arg(args, "--out").unwrap_or_else(|| format!("target/art/map-{id}.png")));
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).expect("create output folder");
    }
    png::save(&c.scaled(scale), &out).expect("write png");
    println!("{}", out.display());
}

/// Render real game screens as the browser shows them and save them as PNG (and text).
fn screens(args: &[String]) {
    use code2quest::app::demo;
    let which = args.get(1).cloned().unwrap_or_else(|| "all".into());
    let (w, h) = arg(args, "--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((160u16, 48u16));
    let out = PathBuf::from(arg(args, "--out").unwrap_or_else(|| "target/art/screens".into()));
    std::fs::create_dir_all(&out).expect("create output folder");
    let names: Vec<&str> = if which == "all" {
        demo::SCREENS.to_vec()
    } else {
        vec![which.as_str()]
    };
    for name in names {
        let mut app = demo::screen(boot(args), name);
        let dark = night(args, &mut app);
        // `--ticks N`: let the screen run N frames first (animations, the title's intro).
        for _ in 0..arg(args, "--ticks")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0)
        {
            app.tick();
        }
        let scale = browser_scale(args, &mut app);
        let buf = demo::render(&app, w, h);
        let shot = png::browser_shot(
            &buf,
            &app.surface.take_layers(),
            &app.surface.take_veils(),
            scale,
        );
        let suffix = if dark { "-night" } else { "" };
        let file = out.join(format!("{name}{suffix}.png"));
        png::save(&shot, &file).expect("write png");
        std::fs::write(out.join(format!("{name}{suffix}.txt")), demo::text(&buf))
            .expect("write text");
        println!("{}", file.display());
    }
}

/// `assets/story.toml`: the story's frames, each a list of layers like the title's.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct StoryDef {
    #[serde(default, rename = "frame")]
    frames: Vec<StoryFrame>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct StoryFrame {
    id: String,
    #[serde(default, rename = "layer")]
    layers: Vec<code2quest::render::title::Layer>,
}

const STORY_W: i32 = 384;
const STORY_H: i32 = 216;

/// The frame of a layer's cycle `t` ms in, as the title picks it.
fn story_frame_at<'a>(
    sp: &'a code2quest::render::Sprite,
    l: &'a code2quest::render::title::Layer,
    t: u64,
) -> &'a str {
    let names: Vec<&str> = if l.frames.is_empty() {
        sp.frames.iter().map(|f| f.name.as_str()).collect()
    } else {
        l.frames.iter().map(String::as_str).collect()
    };
    let first = names.first().copied().unwrap_or("base");
    if l.frame_ms == 0 || names.len() < 2 {
        return first;
    }
    let cycle = u64::from(l.pause_ms) + u64::from(l.frame_ms) * names.len() as u64;
    let pos = t % cycle;
    if pos < u64::from(l.pause_ms) {
        return first;
    }
    names[(((pos - u64::from(l.pause_ms)) / u64::from(l.frame_ms)) as usize).min(names.len() - 1)]
}

/// `story`: draw frames of `assets/story.toml` to PNG, at one moment or as a run for a video.
fn story(args: &[String], art: &Art) {
    let assets = Assets::load().expect("read content");
    let text = assets.get("assets/story.toml").expect("assets/story.toml");
    let def: StoryDef = toml::from_str(text).unwrap_or_else(|e| {
        eprintln!("assets/story.toml: {e}");
        std::process::exit(1);
    });
    let mut bad = false;
    for f in &def.frames {
        for l in &f.layers {
            match art.sprite(&l.sprite) {
                None => {
                    eprintln!("story {}: unknown sprite {}", f.id, l.sprite);
                    bad = true;
                }
                Some(sp) => {
                    for name in &l.frames {
                        if sp.frame(name).is_none() {
                            eprintln!("story {}: sprite {} has no frame {name}", f.id, l.sprite);
                            bad = true;
                        }
                    }
                }
            }
            if l.drift != 0.0 && !l.repeat_x {
                eprintln!("story {}: {} drifts without repeat_x", f.id, l.sprite);
                bad = true;
            }
        }
    }
    if bad {
        std::process::exit(1);
    }
    let which = args.get(1).cloned().unwrap_or_else(|| "all".into());
    let (w, h) = arg(args, "--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse::<i32>().ok()?, b.parse::<i32>().ok()?))
        })
        .unwrap_or((1920, 1080));
    let zoom = (h / STORY_H).max(1);
    let (cw, ch) = (w / zoom, h / zoom);
    let t0: u64 = arg(args, "--t").and_then(|s| s.parse().ok()).unwrap_or(0);
    let count: u64 = arg(args, "--frames")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let fps: u64 = arg(args, "--fps")
        .and_then(|s| s.parse().ok())
        .unwrap_or(30)
        .max(1);
    let out = PathBuf::from(arg(args, "--out").unwrap_or_else(|| "target/art/story".into()));
    std::fs::create_dir_all(&out).expect("create output folder");
    for f in def
        .frames
        .iter()
        .filter(|f| which == "all" || f.id == which)
    {
        for n in 0..count {
            let t = t0 + n * 1000 / fps;
            let mut c = Canvas::new(cw as usize, ch as usize, art.color("ink"));
            let (sx, sy) = ((cw - STORY_W) / 2, (ch - STORY_H) / 2);
            if let Some(first) = f.layers.first()
                && let Some(sp) = art.sprite(&first.sprite)
                && let Some(Some(i)) = sp.frames[0].pixels.first()
            {
                c.fill_rect(0, 0, cw, sy.max(0) + 1, art.palette.colors[*i as usize]);
            }
            for l in &f.layers {
                let Some(sp) = art.sprite(&l.sprite) else {
                    continue;
                };
                let frame = story_frame_at(sp, l, t);
                let y = sy + l.y;
                if l.repeat_x {
                    let sw = sp.width as i32;
                    let moved = (l.drift * t as f32 / 1000.0).floor() as i32;
                    let mut x = (sx + l.x + moved).rem_euclid(sw) - sw;
                    while x < cw {
                        c.draw(&art.palette, sp, frame, x, y, DrawOpts::default());
                        x += sw;
                    }
                } else {
                    c.draw(&art.palette, sp, frame, sx + l.x, y, DrawOpts::default());
                }
            }
            let file = if count == 1 {
                out.join(format!("{}.png", f.id))
            } else {
                out.join(format!("{}-{n:04}.png", f.id))
            };
            png::save(&c.scaled(zoom as usize), &file).expect("write png");
            if count == 1 {
                println!("{}", file.display());
            }
        }
        if count > 1 {
            println!("{count} frames of {} in {}", f.id, out.display());
        }
    }
}
