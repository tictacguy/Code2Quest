//! `code2quest --bench`: plays a scripted walk through the village in the real terminal and
//! reports frame times and how much is written per frame. Nothing is saved.
//!
//! The walk holds a direction the way a keyboard does (a repeat every other frame), so the
//! camera scrolls as it does in play. Frame time includes building the frame, writing it and
//! the terminal accepting it, which is where a slow terminal shows up.

use super::{Ctx, FPS, demo, frame_writer};
use crate::input::Act;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Counts the bytes that go to the terminal.
pub struct Counting<W> {
    inner: W,
    bytes: Arc<AtomicU64>,
    writes: Arc<AtomicU64>,
}

impl<W: Write> Write for Counting<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.bytes.fetch_add(n as u64, Ordering::Relaxed);
        self.writes.fetch_add(1, Ordering::Relaxed);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub cols: u16,
    pub rows: u16,
    /// Milliseconds spent on each frame: draw, write and tick.
    pub frame_ms: Vec<f64>,
    pub bytes: Vec<u64>,
    /// Separate writes the terminal received per frame.
    pub writes: Vec<u64>,
    pub seconds: f64,
    /// Tiles walked, to show the camera really moved.
    pub steps: u64,
}

fn pct(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

impl Report {
    pub fn summary(&self) -> String {
        let mut ms = self.frame_ms.clone();
        ms.sort_by(f64::total_cmp);
        let n = ms.len().max(1) as f64;
        let avg = ms.iter().sum::<f64>() / n;
        let bytes = self.bytes.iter().sum::<u64>() as f64 / n;
        let max_bytes = self.bytes.iter().copied().max().unwrap_or(0);
        let late = ms.iter().filter(|m| **m > 1000.0 / FPS as f64).count();
        format!(
            "terminal {}x{}, {} frames in {:.1} s ({:.1} fps, target {FPS})\n\
             frame time ms: avg {avg:.1}, p50 {:.1}, p95 {:.1}, max {:.1}; over budget: {late}\n\
             written per frame: avg {:.0} KiB, max {:.0} KiB, in {:.1} writes on average; tiles walked: {}",
            self.cols,
            self.rows,
            ms.len(),
            self.seconds,
            ms.len() as f64 / self.seconds.max(0.001),
            pct(&ms, 0.5),
            pct(&ms, 0.95),
            pct(&ms, 1.0),
            bytes / 1024.0,
            max_bytes as f64 / 1024.0,
            self.writes.iter().sum::<u64>() as f64 / n,
            self.steps,
        )
    }
}

/// The scripted walk: a loop around the village square.
const ROUTE: [(Act, u32); 4] = [
    (Act::Right, 6),
    (Act::Down, 3),
    (Act::Left, 6),
    (Act::Up, 3),
];

/// The village with the demo party, ready for `Walker`.
pub fn village(ctx: Ctx) -> super::App {
    demo::screen(ctx, "village")
}

/// Holds a direction the way a keyboard does: a repeat every other frame, and the next
/// direction of the route after one tile's worth of frames.
#[derive(Default)]
pub struct Walker {
    frame: u32,
}

impl Walker {
    /// Feed this frame's input and advance the game by one frame.
    pub fn step(&mut self, app: &mut super::App) {
        let tile = (self.frame / super::STEP_FRAMES) as usize;
        let mut k = tile;
        let act = ROUTE
            .iter()
            .cycle()
            .find_map(|(a, n)| {
                if k < *n as usize {
                    Some(*a)
                } else {
                    k -= *n as usize;
                    None
                }
            })
            .unwrap_or(Act::Right);
        if self.frame.is_multiple_of(2) {
            app.press(act);
        }
        self.frame += 1;
        app.tick();
    }
}

/// Play `seconds` of walking on `out`, a terminal of `size` cells, at the game's frame rate.
pub fn run<W: Write>(ctx: Ctx, out: W, size: (u16, u16), seconds: f64) -> io::Result<Report> {
    let mut app = village(ctx);
    let written = Arc::new(AtomicU64::new(0));
    let writes = Arc::new(AtomicU64::new(0));
    // Counted below the frame buffer, so `writes` is what the terminal receives.
    let backend = CrosstermBackend::new(frame_writer(Counting {
        inner: out,
        bytes: written.clone(),
        writes: writes.clone(),
    }));
    let mut term = Terminal::with_options(
        backend,
        ratatui::TerminalOptions {
            viewport: ratatui::Viewport::Fixed(ratatui::layout::Rect::new(0, 0, size.0, size.1)),
        },
    )?;
    let frame = Duration::from_millis(1000 / FPS);
    let steps_at = |app: &super::App| app.session.as_ref().map_or(0, |s| s.g.steps);
    let first = steps_at(&app);
    let start = Instant::now();
    let mut next = start;
    let mut report = Report {
        cols: size.0,
        rows: size.1,
        ..Report::default()
    };
    let mut walker = Walker::default();
    while start.elapsed().as_secs_f64() < seconds {
        let t = Instant::now();
        let before = written.load(Ordering::Relaxed);
        let before_writes = writes.load(Ordering::Relaxed);
        app.draw_to(&mut term)?;
        walker.step(&mut app);
        report.frame_ms.push(t.elapsed().as_secs_f64() * 1000.0);
        report.bytes.push(written.load(Ordering::Relaxed) - before);
        report
            .writes
            .push(writes.load(Ordering::Relaxed) - before_writes);
        next += frame;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else {
            next = now;
        }
    }
    report.seconds = start.elapsed().as_secs_f64();
    report.steps = steps_at(&app) - first;
    Ok(report)
}
