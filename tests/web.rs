//! Browser mode end to end: the real server on a free port, the real game loop, and a
//! WebSocket client standing in for the page. Everything stays on 127.0.0.1.

use code2quest::app::{App, Ctx, demo};
use code2quest::web;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::{Message, WebSocket};

struct Game {
    port: u16,
    token: String,
    thread: std::thread::JoinHandle<std::io::Result<()>>,
}

fn start() -> Game {
    start_with(demo::village(Ctx::boot(None).expect("content loads")))
}

fn start_with(app: App) -> Game {
    let server = web::server::Server::bind(Some(0)).expect("a free port");
    let port = server.port;
    let url = server.url();
    let token = url.split("#t=").nth(1).unwrap().to_string();
    assert_eq!(url, format!("http://127.0.0.1:{port}/#t={token}"));
    let thread = std::thread::spawn(move || web::play(app, &server, &AtomicBool::new(false)));
    Game {
        port,
        token,
        thread,
    }
}

/// The village with the hero near a corner of the map, on open ground with open ground to
/// the right and nobody who could walk there. Within five tiles of two edges the view rests
/// against the map's edge, so a step to the right moves the hero and not the view.
fn at_a_corner() -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let f = &s.field;
    let (w, h) = (f.width, f.height);
    let near_edge = |v: i32, len: i32| v <= 5 || v >= len - 6;
    let warps = &content.map(&f.map_id).def.warps;
    let open = |x: i32, y: i32| {
        content.walk_at(|x, y| f.tile(x, y), x, y)
            && !warps.iter().any(|wp| wp.at == (x, y))
            && !f.npcs.iter().any(|n| {
                (x - n.home.0).abs() <= n.wander.max(1) && (y - n.home.1).abs() <= n.wander.max(1)
            })
    };
    let spot = (0..h)
        .flat_map(|y| (0..w - 1).map(move |x| (x, y)))
        .find(|&(x, y)| {
            near_edge(x, w)
                && near_edge(x + 1, w)
                && near_edge(y, h)
                && open(x, y)
                && open(x + 1, y)
        })
        .expect("open ground in a corner of the village");
    (s.g.x, s.g.y) = spot;
    // The trees hold still, so a frame's diff is the step and nothing else.
    s.field.wind = false;
    app
}

/// A plain HTTP request; returns the status code and the whole response.
fn http(port: u16, head: &str) -> (u16, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    s.write_all(head.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let code = out[9..12].parse().unwrap();
    (code, out)
}

type Ws = WebSocket<TcpStream>;

fn ws(port: u16, origin: Option<&str>, protocol: Option<&str>) -> Result<Ws, String> {
    let mut req = format!("ws://127.0.0.1:{port}/ws")
        .into_client_request()
        .unwrap();
    if let Some(o) = origin {
        req.headers_mut()
            .insert("origin", HeaderValue::from_str(o).unwrap());
    }
    if let Some(p) = protocol {
        req.headers_mut()
            .insert("sec-websocket-protocol", HeaderValue::from_str(p).unwrap());
    }
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    tungstenite::client::client(req, stream)
        .map(|(ws, _)| ws)
        .map_err(|e| e.to_string())
}

fn good(g: &Game) -> Ws {
    ws(
        g.port,
        Some(&format!("http://127.0.0.1:{}", g.port)),
        Some(&format!("c2q.{}", g.token)),
    )
    .expect("the page's connection is accepted")
}

/// The next frame: (flags, cols, rows, ack, length).
fn next_frame(s: &mut Ws) -> (u8, u16, u16, u32, usize) {
    loop {
        match s.read().expect("a frame") {
            Message::Binary(m) => {
                let u16_at = |i: usize| u16::from_le_bytes([m[i], m[i + 1]]);
                assert_eq!(m[0], 1, "frame kind");
                return (
                    m[1],
                    u16_at(4),
                    u16_at(6),
                    u32::from_le_bytes([m[8], m[9], m[10], m[11]]),
                    m.len(),
                );
            }
            Message::Ping(_) | Message::Pong(_) => {}
            other => panic!("unexpected {other:?}"),
        }
    }
}

fn close_code(s: &mut Ws) -> (CloseCode, String) {
    loop {
        match s.read() {
            Ok(Message::Close(Some(f))) => return (f.code, f.reason.to_string()),
            Ok(_) => {}
            Err(e) => panic!("no close frame: {e}"),
        }
    }
}

#[test]
fn the_page_is_served_with_strict_headers_and_only_to_this_host() {
    let g = start();
    let p = g.port;
    let (code, page) = http(p, &format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\n\r\n"));
    assert_eq!(code, 200);
    let lower = page.to_ascii_lowercase();
    assert!(lower.contains(&format!(
        "content-security-policy: default-src 'none'; script-src 'self'; style-src 'self'; \
         connect-src ws://127.0.0.1:{p} ws://localhost:{p};"
    )));
    assert!(lower.contains("frame-ancestors 'none'"));
    assert!(lower.contains("x-content-type-options: nosniff"));
    assert!(lower.contains("cache-control: no-store"));
    assert!(page.contains("<canvas id=\"screen\""));
    assert!(!page.contains(&g.token), "the page holds no secret");
    let (code, _) = http(
        p,
        &format!("GET /app.js HTTP/1.1\r\nHost: localhost:{p}\r\n\r\n"),
    );
    assert_eq!(code, 200);
    // DNS rebinding: another name pointing at 127.0.0.1.
    let (code, _) = http(
        p,
        &format!("GET / HTTP/1.1\r\nHost: evil.example:{p}\r\n\r\n"),
    );
    assert_eq!(code, 403);
    let (code, _) = http(p, "GET / HTTP/1.1\r\n\r\n");
    assert_eq!(code, 403, "no Host");
    let (code, _) = http(
        p,
        &format!("GET /../Cargo.toml HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\n\r\n"),
    );
    assert_eq!(code, 404);
    let (code, _) = http(
        p,
        &format!("POST / HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\n\r\n"),
    );
    assert_eq!(code, 405);
}

#[test]
fn connections_without_the_token_or_from_another_origin_are_refused() {
    let g = start();
    let p = g.port;
    let origin = format!("http://127.0.0.1:{p}");
    let token = format!("c2q.{}", g.token);
    let wrong = format!("c2q.{}", "0".repeat(32));
    for (why, o, t) in [
        ("no token", Some(origin.as_str()), None),
        ("wrong token", Some(origin.as_str()), Some(wrong.as_str())),
        (
            "other site",
            Some("http://evil.example"),
            Some(token.as_str()),
        ),
        (
            "other port",
            Some("http://127.0.0.1:1"),
            Some(token.as_str()),
        ),
        ("no origin", None, Some(token.as_str())),
    ] {
        let err = ws(p, o, t)
            .err()
            .unwrap_or_else(|| panic!("{why}: accepted"));
        assert!(err.contains("403"), "{why}: {err}");
    }
}

#[test]
fn the_game_streams_frames_takes_keys_and_says_goodbye() {
    let g = start_with(at_a_corner());
    let mut a = good(&g);
    // Nothing is drawn until the page says how big it is.
    a.send(Message::text(r#"{"t":"size","w":1920,"h":1080}"#))
        .unwrap();
    let (flags, cols, rows, _, len) = next_frame(&mut a);
    assert_eq!(
        (cols, rows),
        (
            web::proto::grid_for(1920, 1080, 100, 0).0,
            web::proto::grid_for(1920, 1080, 100, 0).1
        )
    );
    assert_eq!(flags & 1, 1, "the first frame is full");
    assert!(len > cols as usize * rows as usize * 8, "every cell");
    // A key comes back as the acknowledged sequence, and a step that leaves the view where
    // it is sends a small diff.
    a.send(Message::text(r#"{"t":"down","k":"d","s":41}"#))
        .unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    let mut acked = false;
    while Instant::now() < until && !acked {
        let (flags, _, _, ack, len) = next_frame(&mut a);
        if ack == 41 {
            acked = true;
            assert_eq!(flags & 1, 0, "a diff, not a full frame");
            assert!(len < cols as usize * rows as usize * 8);
        }
    }
    assert!(acked, "the key was handled");
    a.send(Message::text(r#"{"t":"up","k":"d","s":42}"#))
        .unwrap();

    // A second tab takes over; the first is told why.
    let mut b = good(&g);
    assert_eq!(
        close_code(&mut a),
        (CloseCode::Library(4001), "replaced".into())
    );
    b.send(Message::text(r#"{"t":"size","w":800,"h":600}"#))
        .unwrap();
    let (flags, ..) = next_frame(&mut b);
    assert_eq!(flags & 1, 1);

    // Ctrl+C saves (nothing here: no data folder) and quits; the page hears it.
    b.send(Message::text(r#"{"t":"down","k":"c","m":2,"s":43}"#))
        .unwrap();
    assert_eq!(close_code(&mut b), (CloseCode::Normal, "quit".into()));
    g.thread.join().unwrap().expect("the game ends cleanly");
}

#[test]
fn a_stop_from_the_terminal_saves_the_game_and_tells_the_page() {
    // What Ctrl+C in the terminal does: the signal raises the flag, the loop saves and quits.
    let dir = std::env::temp_dir().join(format!("c2q-web-stop-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let app = demo::village(Ctx::boot(Some(dir.clone())).expect("content loads"));
    let server = web::server::Server::bind(Some(0)).unwrap();
    let port = server.port;
    let token = server.url().split("#t=").nth(1).unwrap().to_string();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let thread = std::thread::spawn(move || web::play(app, &server, &flag));
    let g = Game {
        port,
        token,
        thread,
    };
    let mut page = good(&g);
    page.send(Message::text(r#"{"t":"size","w":800,"h":600}"#))
        .unwrap();
    next_frame(&mut page);
    let store = code2quest::persistence::Store::open(&dir).unwrap();
    assert!(store.load(0).unwrap().is_none(), "nothing saved yet");
    stop.store(true, Ordering::SeqCst);
    assert_eq!(close_code(&mut page), (CloseCode::Normal, "quit".into()));
    g.thread.join().unwrap().expect("the game ends cleanly");
    assert!(
        store.load(0).unwrap().is_some(),
        "the autosave slot was written"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
