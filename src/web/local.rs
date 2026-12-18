//! The local server loop: the game runs in this process and a browser on the same computer
//! shows it. The loop runs at the game's fixed tick (`FPS`) while a browser is connected and
//! has said how big its window is; with no browser the game waits, paused.

use super::Screen;
use super::proto::parse_input;
use super::server::{Server, Socket};
use crate::app::{App, FPS};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tungstenite::Message;
use tungstenite::protocol::CloseFrame;
use tungstenite::protocol::frame::coding::CloseCode;

/// Messages read from the browser in one frame at most; the rest wait for the next one.
const MAX_INPUTS_PER_FRAME: usize = 64;

/// Open `url` in the default browser, without waiting for it. The address holds the token,
/// so it is never logged or shown in an error.
pub fn open_browser(url: &str) -> io::Result<()> {
    use std::process::{Command, Stdio};
    let mut cmd = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", ""]);
        c
    } else {
        Command::new("xdg-open")
    };
    let mut child = cmd
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Play until the game quits, serving frames to whichever browser connected last. Setting
/// `stop` (Ctrl+C in the terminal, for example) saves the game and ends it as if the player
/// had quit.
pub fn play(mut app: App, server: &Server, stop: &AtomicBool) -> io::Result<()> {
    app.releases = true;
    let frame = Duration::from_millis(1000 / FPS);
    let mut link: Option<Link> = None;
    let mut next = Instant::now();
    while !app.quit {
        if stop.load(Ordering::SeqCst) {
            tracing::info!("web: asked to stop; saving");
            app.save_and_quit();
            break;
        }
        if link.is_none() {
            // Nothing to show: wait for a browser without spinning.
            match server.conns.recv_timeout(Duration::from_millis(250)) {
                Ok(ws) => link = Some(Link::new(ws)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return Err(io::Error::other("the web server stopped")),
            }
            next = Instant::now();
        }
        // A newer tab with the token takes over; the old one is told why.
        while let Ok(ws) = server.conns.try_recv() {
            if let Some(old) = link.take() {
                old.close(CloseCode::Library(4001), "replaced");
            }
            app.keys_lost();
            link = Some(Link::new(ws));
        }
        let Some(l) = link.as_mut() else { continue };
        let alive = l.read(&mut app).and_then(|()| {
            if l.screen.ready() && !app.quit {
                app.tick();
                l.send(&app)
            } else {
                Ok(())
            }
        });
        if let Err(e) = alive {
            tracing::info!("web: browser gone ({e}); {}", l.stats.summary());
            link = None;
            app.keys_lost();
            continue;
        }
        next += frame;
        let now = Instant::now();
        if next < now {
            next = now;
        }
        std::thread::sleep(next - now);
    }
    if let Some(l) = link {
        tracing::info!("web: game over; {}", l.stats.summary());
        l.close(CloseCode::Normal, "quit");
    }
    Ok(())
}

/// What the loop measures, for the log and `--bench`-style comparisons.
#[derive(Default)]
pub struct Stats {
    pub frames: u64,
    pub bytes: u64,
    /// Frames skipped because the browser had not taken the previous one yet.
    pub skipped: u64,
    /// Time to tick, render and encode, in total and at worst.
    pub busy: Duration,
    pub worst: Duration,
}

impl Stats {
    pub fn summary(&self) -> String {
        let n = self.frames.max(1);
        format!(
            "{} frames, {:.1} KiB per frame, {:.2} ms average and {:.2} ms worst to render and \
             encode, {} skipped",
            self.frames,
            self.bytes as f64 / n as f64 / 1024.0,
            self.busy.as_secs_f64() * 1000.0 / n as f64,
            self.worst.as_secs_f64() * 1000.0,
            self.skipped
        )
    }
}

struct Link {
    ws: Socket,
    screen: Screen,
    stats: Stats,
}

fn would_block(e: &tungstenite::Error) -> bool {
    matches!(e, tungstenite::Error::Io(e) if e.kind() == io::ErrorKind::WouldBlock)
}

impl Link {
    fn new(ws: Socket) -> Link {
        tracing::info!("web: browser connected");
        Link {
            ws,
            screen: Screen::new(),
            stats: Stats::default(),
        }
    }

    /// Handle what the browser has sent since the last frame.
    fn read(&mut self, app: &mut App) -> Result<(), tungstenite::Error> {
        for _ in 0..MAX_INPUTS_PER_FRAME {
            let msg = match self.ws.read() {
                Ok(m) => m,
                Err(e) if would_block(&e) => return Ok(()),
                Err(e) => return Err(e),
            };
            let Message::Text(text) = msg else {
                // Pings are answered by tungstenite; a close ends with an error on the next read.
                continue;
            };
            if let Some(input) = parse_input(text.as_str()) {
                self.screen.input(app, input);
            }
            if app.quit {
                break;
            }
        }
        Ok(())
    }

    /// Render and send a frame, unless the browser is still busy with the last one.
    fn send(&mut self, app: &App) -> Result<(), tungstenite::Error> {
        match self.ws.flush() {
            Ok(()) => {}
            Err(e) if would_block(&e) => {
                self.stats.skipped += 1;
                return Ok(());
            }
            Err(e) => return Err(e),
        }
        if !self.screen.ready() {
            return Ok(());
        }
        let start = Instant::now();
        let msg = self.screen.frame(app);
        let took = start.elapsed();
        self.stats.busy += took;
        self.stats.worst = self.stats.worst.max(took);
        self.stats.frames += 1;
        let Some(msg) = msg else { return Ok(()) };
        self.stats.bytes += msg.len() as u64;
        match self.ws.send(Message::binary(msg)) {
            Ok(()) => Ok(()),
            // Queued; the next frame's flush sends the rest.
            Err(e) if would_block(&e) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Say goodbye with a reason the page shows, waiting a little for it to go out.
    fn close(mut self, code: CloseCode, reason: &'static str) {
        let _ = self.ws.close(Some(CloseFrame {
            code,
            reason: reason.into(),
        }));
        let until = Instant::now() + Duration::from_millis(500);
        while Instant::now() < until {
            match self.ws.flush() {
                Err(e) if would_block(&e) => std::thread::sleep(Duration::from_millis(5)),
                _ => break,
            }
        }
    }
}
