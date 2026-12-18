//! Art tool: renders sprites, tiles and whole screens to PNG so they can be checked by eye.
//!
//! ```text
//! c2q-art sheet [--filter PREFIX] [--scale N] [--out DIR]   one contact sheet per .sprite file
//! c2q-art sprite NAME [--frame F] [--scale N] [--out FILE]   a single sprite frame
//! c2q-art compose SCENE.txt [--scale N] [--out FILE]          tiles and sprites together
//! c2q-art screen NAME|all [--size WxH] [--text] [--out DIR]    real game screens
//!               [--browser S]   as the browser draws them, cells of 6S x 12S pixels
//!               [--ticks N]     after N frames (1/30 s each) of animation
//! c2q-art walk [--size WxH] [--frames N] [--out DIR]           the --bench walk, frame by frame
//!               [--map ID --at X,Y --hold up|down|left|right]  or one held direction from a spot
//! ```
//!
//! `--night` on `screen` and `walk` sets the clock to 22:00 first, as the `night` screen does.
//!
//! `--bg NAME` on `sheet` fills the background with a tile instead of a checkerboard.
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

/// `--night`: move the game clock to 22:00, so maps are drawn dark with their lights.
/// True only when there was a game to darken (the title and character creation have none).
fn night(args: &[String], app: &mut code2quest::app::App) -> bool {
    if !args.iter().any(|a| a == "--night") {
        return false;
    }
    let Some(s) = app.session.as_mut() else {
        return false;
    };
    s.g.time.advance_to_hour(22);
    true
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
                                &art.palette,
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
                            &art.palette,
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
            canvas.draw(&art.palette, s, &frame, 0, 0, DrawOpts::default());
            let out = PathBuf::from(
                arg(&args, "--out").unwrap_or_else(|| format!("target/art/{name}-{frame}.png")),
            );
            png::save(&canvas.scaled(scale), &out).unwrap();
            println!("{}", out.display());
        }
        Some("compose") => {
            let file = args.get(1).expect("compose SCENE.txt");
            let text = std::fs::read_to_string(file).expect("read scene");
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
                            canvas.set(x, y, art.palette.colors[p as usize]);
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
                    canvas.draw(
                        &art.palette,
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
                canvas.draw(&art.palette, s, &frame, ox, oy, DrawOpts::default());
            }
            for (repeat, name, frame, x, y) in ats {
                let s = art
                    .sprite(&name)
                    .unwrap_or_else(|| panic!("no sprite {name}"));
                let sw = s.width as i32;
                let first = if repeat { x.rem_euclid(sw) - sw } else { x };
                let last = if repeat { cw as i32 } else { x + 1 };
                for ox in (first..last).step_by(sw.max(1) as usize) {
                    canvas.draw(&art.palette, s, &frame, ox, y, DrawOpts::default());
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

/// `walk`: the scripted walk of `code2quest --bench`, one PNG per frame, as an ideal
/// terminal would show it. With `--map ID --at X,Y --hold DIR` the hero starts there instead
/// and holds one direction.
fn walk(args: &[String]) {
    use code2quest::app::{Ctx, bench, demo};
    use code2quest::input::Act;
    use code2quest::render::term::{Caps, ColorMode};
    let (w, h) = arg(args, "--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((120u16, 40u16));
    let frames: u32 = arg(args, "--frames")
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let caps = Caps {
        color: ColorMode::TrueColor,
        unicode: true,
    };
    let ctx = Ctx::boot(caps, None).unwrap_or_else(|e| {
        eprintln!("{}", e.join("\n"));
        std::process::exit(1);
    });
    let mut app = bench::village(ctx);
    let mut walker = bench::Walker::default();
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
        app.releases = true;
        app.held = vec![act];
        act
    });
    for i in 0..frames {
        let buf = demo::render(&app, w, h);
        png::save(&png::screenshot(&buf), &out.join(format!("{i:03}.png"))).expect("write png");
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

/// Render real game screens through the test backend and save them as PNG (and text).
fn screens(args: &[String]) {
    use code2quest::app::{Ctx, demo};
    use code2quest::render::term::{Caps, ColorMode};
    let which = args.get(1).cloned().unwrap_or_else(|| "all".into());
    let (w, h) = arg(args, "--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((160u16, 48u16));
    let text = args.iter().any(|a| a == "--text");
    let out = PathBuf::from(arg(args, "--out").unwrap_or_else(|| "target/art/screens".into()));
    std::fs::create_dir_all(&out).expect("create output folder");
    let caps = if text {
        Caps {
            color: ColorMode::Basic16,
            unicode: false,
        }
    } else {
        Caps {
            color: ColorMode::TrueColor,
            unicode: true,
        }
    };
    let names: Vec<&str> = if which == "all" {
        demo::SCREENS.to_vec()
    } else {
        vec![which.as_str()]
    };
    for name in names {
        let ctx = match Ctx::boot(caps, None) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{}", e.join("\n"));
                std::process::exit(1);
            }
        };
        let mut app = demo::screen(ctx, name);
        let dark = night(args, &mut app);
        // `--browser S`: draw as the browser does, with cells of 6S x 12S pixels and the art
        // as full-resolution images.
        // `--ticks N`: let the screen run N frames first (animations, the title's intro).
        for _ in 0..arg(args, "--ticks")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0)
        {
            app.tick();
        }
        let browser = arg(args, "--browser").and_then(|s| s.parse::<usize>().ok());
        if let Some(s) = browser {
            app.surface
                .set_cell_size(Some(((png::CW * s) as u32, (png::CH * s) as u32)));
        }
        let buf = demo::render(&app, w, h);
        let shot = match browser {
            Some(s) => png::browser_shot(&buf, &app.surface.take_layers(), s),
            None => png::screenshot(&buf),
        };
        let suffix = match (dark, text) {
            (true, true) => "-night-text",
            (true, false) => "-night",
            (false, true) => "-text",
            (false, false) => "",
        };
        let file = out.join(format!("{name}{suffix}.png"));
        png::save(&shot, &file).expect("write png");
        std::fs::write(out.join(format!("{name}{suffix}.txt")), demo::text(&buf))
            .expect("write text");
        println!("{}", file.display());
    }
}
