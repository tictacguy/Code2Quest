//! The local server: one static page and one WebSocket, on 127.0.0.1 only.
//!
//! Security, since any web page the player has open could try to reach it:
//! - It listens on the loopback address only.
//! - Every request must carry a `Host` of this server (`127.0.0.1:port` or `localhost:port`),
//!   which stops DNS rebinding.
//! - The page itself is a static shell with no data. The WebSocket, which carries the game
//!   and the keys, needs the run's 128-bit token, sent by the page as its subprotocol, and an
//!   `Origin` of this server. The token is compared in constant time and never logged; it
//!   reaches the page in the URL fragment, which browsers do not send to servers.
//! - One connection at a time: a new one with the token replaces the old one.
//! - Strict headers: a content security policy that allows only this server, no framing, no
//!   referrer, no caching. Messages from the browser are capped in size.
//! - There is no route that reads files, runs commands or reaches the AI settings.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use tungstenite::WebSocket;
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::http::{HeaderValue, StatusCode};
use tungstenite::protocol::WebSocketConfig;

/// Tried first, so the address stays the same between runs when it is free.
pub const DEFAULT_PORT: u16 = 7473;

const INDEX: &str = include_str!("page/index.html");
const SCRIPT: &str = include_str!("page/app.js");
const STYLE: &str = include_str!("page/app.css");

/// Longest request head accepted.
const MAX_HEAD: usize = 8 * 1024;
/// Requests handled at the same time; more are dropped.
const MAX_OPEN: usize = 16;

pub type Socket = WebSocket<TcpStream>;

pub struct Server {
    pub port: u16,
    token: String,
    /// Accepted WebSocket connections, newest last.
    pub conns: Receiver<Socket>,
}

impl Server {
    /// Listen on `port`, or on the default port, or on any free one.
    pub fn bind(port: Option<u16>) -> io::Result<Server> {
        let listener = match port {
            Some(p) => TcpListener::bind((Ipv4Addr::LOCALHOST, p))?,
            None => TcpListener::bind((Ipv4Addr::LOCALHOST, DEFAULT_PORT))
                .or_else(|_| TcpListener::bind((Ipv4Addr::LOCALHOST, 0)))?,
        };
        let port = listener.local_addr()?.port();
        let token = new_token()?;
        let (tx, conns) = channel();
        let gate = Gate {
            port,
            token: token.clone(),
        };
        std::thread::Builder::new()
            .name("c2q-web".into())
            .spawn(move || accept(listener, gate, tx))?;
        tracing::info!("web: listening on 127.0.0.1:{port}");
        Ok(Server { port, token, conns })
    }

    /// The address to open. It holds the token: show it to the player only, never log it.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/#t={}", self.port, self.token)
    }
}

fn new_token() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Equal strings, in time that does not depend on where they differ.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

#[derive(Clone)]
struct Gate {
    port: u16,
    token: String,
}

impl Gate {
    fn host_ok(&self, host: Option<&str>) -> bool {
        host.is_some_and(|h| {
            h == format!("127.0.0.1:{}", self.port) || h == format!("localhost:{}", self.port)
        })
    }

    fn origin_ok(&self, origin: Option<&str>) -> bool {
        origin.is_some_and(|o| {
            o == format!("http://127.0.0.1:{}", self.port)
                || o == format!("http://localhost:{}", self.port)
        })
    }

    /// The subprotocol that carries the token, if one of the offered ones does.
    fn protocol_ok<'a>(&self, offered: Option<&'a str>) -> Option<&'a str> {
        let want = format!("c2q.{}", self.token);
        offered?.split(',').map(str::trim).find(|p| same(p, &want))
    }
}

fn accept(listener: TcpListener, gate: Gate, tx: Sender<Socket>) {
    let open = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        if open.load(Ordering::SeqCst) >= MAX_OPEN {
            continue;
        }
        open.fetch_add(1, Ordering::SeqCst);
        let (gate, tx, open) = (gate.clone(), tx.clone(), open.clone());
        let _ = std::thread::Builder::new()
            .name("c2q-web-conn".into())
            .spawn(move || {
                if let Err(e) = handle(stream, &gate, &tx) {
                    tracing::debug!("web: request dropped: {e}");
                }
                open.fetch_sub(1, Ordering::SeqCst);
            });
    }
}

/// Read the request head without consuming it, so a WebSocket handshake can read it again.
fn peek_head(stream: &TcpStream) -> io::Result<Vec<u8>> {
    let mut buf = vec![0u8; MAX_HEAD];
    let start = Instant::now();
    loop {
        let n = stream.peek(&mut buf)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
            buf.truncate(n);
            return Ok(buf);
        }
        if n == MAX_HEAD || start.elapsed() > Duration::from_secs(5) {
            return Err(io::Error::other("request head too long or too slow"));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn handle(mut stream: TcpStream, gate: &Gate, tx: &Sender<Socket>) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let head = peek_head(&stream)?;
    let mut headers = [httparse::EMPTY_HEADER; 32];
    let mut req = httparse::Request::new(&mut headers);
    if !matches!(req.parse(&head), Ok(httparse::Status::Complete(_))) {
        return reply(&mut stream, 400, "text/plain", "bad request", gate.port);
    }
    let header = |name: &str| {
        req.headers
            .iter()
            .find(|h| h.name.eq_ignore_ascii_case(name))
            .and_then(|h| std::str::from_utf8(h.value).ok())
    };
    if !gate.host_ok(header("host")) {
        return reply(&mut stream, 403, "text/plain", "forbidden", gate.port);
    }
    if req.method != Some("GET") {
        return reply(
            &mut stream,
            405,
            "text/plain",
            "method not allowed",
            gate.port,
        );
    }
    let path = req.path.unwrap_or("/").split('?').next().unwrap_or("/");
    match path {
        "/" | "/index.html" => reply(
            &mut stream,
            200,
            "text/html; charset=utf-8",
            INDEX,
            gate.port,
        ),
        "/app.js" => reply(
            &mut stream,
            200,
            "text/javascript; charset=utf-8",
            SCRIPT,
            gate.port,
        ),
        "/app.css" => reply(
            &mut stream,
            200,
            "text/css; charset=utf-8",
            STYLE,
            gate.port,
        ),
        "/ws" => {
            let ws = upgrade(stream, gate)?;
            ws.get_ref().set_read_timeout(None)?;
            ws.get_ref().set_write_timeout(None)?;
            ws.get_ref().set_nonblocking(true)?;
            let _ = ws.get_ref().set_nodelay(true);
            tx.send(ws)
                .map_err(|_| io::Error::other("the game has stopped"))
        }
        _ => reply(&mut stream, 404, "text/plain", "not found", gate.port),
    }
}

fn upgrade(stream: TcpStream, gate: &Gate) -> io::Result<Socket> {
    let check = |req: &Request, mut resp: Response| -> Result<Response, ErrorResponse> {
        let get = |n: &str| req.headers().get(n).and_then(|v| v.to_str().ok());
        let protocol = gate.protocol_ok(get("sec-websocket-protocol"));
        let ok = req.uri().path() == "/ws"
            && gate.host_ok(get("host"))
            && gate.origin_ok(get("origin"))
            && protocol.is_some();
        match (ok, protocol.and_then(|p| HeaderValue::from_str(p).ok())) {
            (true, Some(p)) => {
                resp.headers_mut().insert("sec-websocket-protocol", p);
                Ok(resp)
            }
            _ => {
                tracing::info!("web: refused a connection (host, origin or token)");
                let mut e = ErrorResponse::new(Some("forbidden".into()));
                *e.status_mut() = StatusCode::FORBIDDEN;
                Err(e)
            }
        }
    };
    let config = WebSocketConfig::default()
        .max_message_size(Some(super::proto::MAX_INPUT * 4))
        .max_frame_size(Some(super::proto::MAX_INPUT * 4));
    tungstenite::accept_hdr_with_config(stream, check, Some(config))
        .map_err(|e| io::Error::other(e.to_string()))
}

fn reply(stream: &mut TcpStream, status: u16, kind: &str, body: &str, port: u16) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Method Not Allowed",
    };
    let csp = format!(
        "default-src 'none'; script-src 'self'; style-src 'self'; \
         connect-src ws://127.0.0.1:{port} ws://localhost:{port}; \
         base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
    );
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: {kind}\r\n\
         Content-Length: {}\r\n\
         Content-Security-Policy: {csp}\r\n\
         X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: DENY\r\n\
         Referrer-Policy: no-referrer\r\n\
         Cross-Origin-Opener-Policy: same-origin\r\n\
         Cross-Origin-Resource-Policy: same-origin\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    // The head was only peeked: read it off before answering, so the socket closes cleanly.
    let mut sink = [0u8; MAX_HEAD];
    let _ = stream.read(&mut sink);
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate() -> Gate {
        Gate {
            port: 7473,
            token: "00112233445566778899aabbccddeeff".into(),
        }
    }

    #[test]
    fn tokens_are_random_and_128_bit() {
        let (a, b) = (new_token().unwrap(), new_token().unwrap());
        assert_eq!(a.len(), 32);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn only_this_server_is_a_valid_host_and_origin() {
        let g = gate();
        assert!(g.host_ok(Some("127.0.0.1:7473")));
        assert!(g.host_ok(Some("localhost:7473")));
        for bad in [
            None,
            Some("127.0.0.1"),
            Some("127.0.0.1:80"),
            Some("evil.example:7473"),
        ] {
            assert!(!g.host_ok(bad), "{bad:?}");
        }
        assert!(g.origin_ok(Some("http://127.0.0.1:7473")));
        for bad in [
            None,
            Some("null"),
            Some("http://127.0.0.1:7474"),
            Some("https://127.0.0.1:7473"),
            Some("http://evil.example"),
        ] {
            assert!(!g.origin_ok(bad), "{bad:?}");
        }
    }

    #[test]
    fn the_token_travels_as_a_subprotocol() {
        let g = gate();
        let good = "c2q.00112233445566778899aabbccddeeff";
        assert_eq!(g.protocol_ok(Some(good)), Some(good));
        assert_eq!(g.protocol_ok(Some(&format!("chat, {good}"))), Some(good));
        assert_eq!(
            g.protocol_ok(Some("c2q.00112233445566778899aabbccddeefe")),
            None
        );
        assert_eq!(g.protocol_ok(Some("c2q.")), None);
        assert_eq!(g.protocol_ok(None), None);
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab"));
    }
}
