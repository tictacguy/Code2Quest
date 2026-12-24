//! A map can be shown wide (`wide = true`): the view aims at thirty tiles by eighteen, so
//! everything on it is drawn smaller; any other map looks as before. The menu's map page
//! shows a map whole, however large, with the party on it.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::{App, Ctx, Mode, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::surface::Layer;
use code2quest::render::{Art, Rgb};
use code2quest::web::proto::grid_for;
use ratatui::layout::Rect;

const VALE: &str = "data/maps/vale.toml";
const MARK: Rgb = Rgb(0xfb, 0xf6, 0xe9);

/// The Vale's grid repeated to `w` x `h` tiles, ringed by its mountains.
fn bigger(text: &str, w: usize, h: usize) -> String {
    let open = "grid = '''\n";
    let a = text.find(open).unwrap() + open.len();
    let b = a + text[a..].find("'''").unwrap();
    let rows: Vec<&str> = text[a..b].lines().filter(|r| !r.is_empty()).collect();
    let inner: Vec<Vec<char>> = rows[2..rows.len() - 2]
        .iter()
        .map(|r| {
            let r: Vec<char> = r.chars().collect();
            r[2..r.len() - 2].to_vec()
        })
        .collect();
    let mut grid = String::new();
    for y in 0..h {
        for x in 0..w {
            let c = if x < 2 || y < 2 || x >= w - 2 || y >= h - 2 {
                '^'
            } else {
                let row = &inner[(y - 2) % inner.len()];
                row[(x - 2) % row.len()]
            };
            grid.push(c);
        }
        grid.push('\n');
    }
    format!("{}{grid}{}", &text[..a], &text[b..])
}

/// The game on the Vale, with `edit` applied to its map file.
fn on_vale(edit: impl Fn(String) -> String) -> App {
    let files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == VALE {
                edit(t.to_string())
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let app = demo::screen(Ctx::new(art, content, Settings::default(), keys), "field");
    assert_eq!(app.session.as_ref().unwrap().field.map_id, "vale");
    app
}

fn wide(t: String) -> String {
    t.replacen(
        "kind = \"overworld\"",
        "kind = \"overworld\"\nwide = true",
        1,
    )
}

/// Draw at `w` x `h` the way the page does: the grid, the cell size and the pictures.
fn layers(app: &mut App, w: u32, h: u32) -> (Rect, (u32, u32), Vec<Layer>) {
    let (cols, rows, scale) = grid_for(w, h, 100, 0);
    let s = u32::from(scale);
    let cell = (6 * s, 12 * s);
    app.surface.set_cell_size(cell);
    let _ = demo::render(app, cols, rows);
    (Rect::new(0, 0, cols, rows), cell, app.surface.take_layers())
}

fn map_layer(app: &mut App, w: u32, h: u32) -> Layer {
    let (screen, _, ls) = layers(app, w, h);
    let area = view::layout(screen, true).0;
    ls.into_iter()
        .find(|l| l.area == area)
        .expect("the map fills its area")
}

#[test]
fn a_wide_map_is_drawn_smaller_and_any_other_as_before() {
    // Zoom and canvas, as the view drew them before maps could be wide, then wide.
    let screens = [
        (1920, 1080, 4, (384, 270), 3, (512, 360)),
        (1366, 768, 3, (390, 256), 2, (585, 384)),
    ];
    let mut plain = on_vale(|t| t);
    let mut said = on_vale(|t| {
        t.replacen(
            "kind = \"overworld\"",
            "kind = \"overworld\"\nwide = false",
            1,
        )
    });
    let mut wide = on_vale(wide);
    for (w, h, zoom, size, wide_zoom, wide_size) in screens {
        let p = map_layer(&mut plain, w, h);
        assert_eq!(p.zoom, zoom, "{w}");
        assert_eq!((p.canvas.width, p.canvas.height), size, "{w}");
        // Saying `wide = false` is the same as saying nothing, to the pixel.
        assert!(map_layer(&mut said, w, h) == p, "{w}");
        let l = map_layer(&mut wide, w, h);
        assert_eq!(l.zoom, wide_zoom, "{w}");
        assert_eq!((l.canvas.width, l.canvas.height), wide_size, "{w}");
        // At least thirty tiles by eighteen in view.
        assert!(
            l.canvas.width >= 30 * 16 && l.canvas.height >= 18 * 16,
            "{w}"
        );
    }
    // Towns stay as they were.
    let mut town = demo::screen(Ctx::boot(None).unwrap(), "village");
    assert!(!town.session.as_ref().unwrap().field.wide);
    assert_eq!(map_layer(&mut town, 1920, 1080).zoom, 4);
}

/// The menu's map page on `app` at `w` x `h`: its picture, the device pixels it has, and
/// where in the picture the map's corners and the party's mark fall.
struct MapPage {
    layer: Layer,
    room: (u32, u32),
    map: (i32, i32, i32, i32),
    mark: Option<(i32, i32)>,
}

fn map_page(app: &mut App, w: u32, h: u32) -> MapPage {
    if !matches!(app.stack.last(), Some(Mode::Menu(_))) {
        app.stack
            .push(Mode::Menu(Box::new(Menu::open(app, Page::Map))));
    }
    // The party's mark blinks: draw while it shows.
    while !(app.frame / 10).is_multiple_of(2) {
        app.tick();
    }
    let (_, cell, ls) = layers(app, w, h);
    let layer = ls
        .into_iter()
        .rev()
        .find(|l| {
            (0..l.canvas.height).any(|y| (0..l.canvas.width).any(|x| l.canvas.get(x, y) == MARK))
        })
        .expect("a picture with the party's mark");
    let c = &layer.canvas;
    let ink = c.get(0, 0);
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, -1, -1);
    let mut mark: Option<(i32, i32, i32, i32)> = None;
    for y in 0..c.height {
        for x in 0..c.width {
            let p = c.get(x, y);
            let (x, y) = (x as i32, y as i32);
            if p != ink {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
            if p == MARK {
                let m = mark.get_or_insert((x, y, x, y));
                *m = (m.0.min(x), m.1.min(y), m.2.max(x), m.3.max(y));
            }
        }
    }
    let room = (
        u32::from(layer.area.width) * cell.0,
        u32::from(layer.area.height) * cell.1,
    );
    MapPage {
        layer,
        room,
        map: (x0, y0, x1 + 1, y1 + 1),
        mark: mark.map(|m| ((m.0 + m.2) / 2, (m.1 + m.3) / 2)),
    }
}

/// The page's picture covers it to the edges, with less than an art pixel to spare, so no
/// strip of the world shows beside it.
fn covers(p: &MapPage, at: &str) {
    let l = &p.layer;
    let (w, h) = (
        l.canvas.width as u32 * l.zoom,
        l.canvas.height as u32 * l.zoom,
    );
    assert!(
        w >= p.room.0 && w < p.room.0 + l.zoom && h >= p.room.1 && h < p.room.1 + l.zoom,
        "{at}: {w}x{h} over {:?}",
        p.room
    );
}

#[test]
fn the_map_page_shows_a_large_map_whole_with_the_party_on_it() {
    let mut app = on_vale(|t| bigger(&t, 256, 192));
    let (hx, hy) = {
        let s = app.session.as_ref().unwrap();
        assert_eq!((s.field.width, s.field.height), (256, 192));
        (s.g.x, s.g.y)
    };
    for (w, h, zoom) in [(1920, 1080, 4), (1366, 768, 2), (640, 360, 1)] {
        let p = map_page(&mut app, w, h);
        let l = &p.layer;
        assert_eq!(
            l.zoom, zoom,
            "{w}: a pixel a tile, {zoom} device pixels each"
        );
        covers(&p, &format!("{w}"));
        let (x0, y0, x1, y1) = p.map;
        assert_eq!((x1 - x0, y1 - y0), (256, 192), "{w}: the whole map");
        assert_eq!(
            p.mark,
            Some((x0 + hx, y0 + hy)),
            "{w}: the party where it stands"
        );
    }
}

#[test]
fn the_map_page_covers_its_room_for_a_small_map_too() {
    let mut app = on_vale(|t| t);
    for (w, h) in [(1920, 1080), (1366, 768), (640, 360)] {
        let p = map_page(&mut app, w, h);
        covers(&p, &format!("{w}"));
        let (x0, y0, x1, y1) = p.map;
        let f = &app.session.as_ref().unwrap().field;
        assert_eq!(
            (x1 - x0, y1 - y0),
            (f.width, f.height),
            "{w}: the whole map"
        );
    }
}

#[test]
fn a_map_too_large_for_the_page_shrinks_and_still_shows_whole() {
    // Twice the Vale's size in tiles, in a small window.
    let (fw, fh) = (512, 384);
    let mut app = on_vale(|t| bigger(&t, fw as usize, fh as usize));
    let (hx, hy) = {
        let s = app.session.as_ref().unwrap();
        (s.g.x, s.g.y)
    };
    let p = map_page(&mut app, 640, 360);
    assert!(
        p.room.0 < fw as u32 || p.room.1 < fh as u32,
        "the page is too small for a pixel a tile: {:?}",
        p.room
    );
    let l = &p.layer;
    assert_eq!(l.zoom, 1);
    covers(&p, "small");
    let n = (fw as u32)
        .div_ceil(p.room.0)
        .max((fh as u32).div_ceil(p.room.1)) as i32;
    assert!(n > 1);
    let (x0, y0, x1, y1) = p.map;
    assert_eq!(
        (x1 - x0, y1 - y0),
        ((fw + n - 1) / n, (fh + n - 1) / n),
        "the whole map, a pixel for {n}x{n} tiles"
    );
    let (mx, my) = p.mark.expect("the party shows");
    assert_eq!((mx, my), (x0 + hx / n, y0 + hy / n));
    assert!(mx >= x0 && mx < x1 && my >= y0 && my < y1, "inside the map");
}
