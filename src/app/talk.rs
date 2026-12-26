//! Dialogue: NPC conversations, scenes, signs and plain messages, with a typewriter box,
//! portraits and choices. Actions in nodes go through `GameState::apply_all`; whatever they
//! ask for (a battle, a shop) opens on top and the conversation waits for it.

use super::kit::big_text;
use super::{App, Flow};
use crate::content::{Choice, Node, Prelude, script};
use crate::game::GameState;
use crate::input::Act;
use crate::render::{Art, Canvas, Rgb, story};
use crate::ui;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use std::cell::Cell;
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq)]
pub struct Speaker {
    pub name: String,
    pub sprite: Option<String>,
    pub recolor: Vec<(char, char)>,
}

#[derive(Clone, Debug)]
enum Src {
    Npc(String),
    Scene(String),
    Plain,
}

/// How the lines of a scene's node are shown: its frame full screen behind them, a caption
/// in the middle (a date), and whether they are a voice heard.
#[derive(Clone, Debug, Default, PartialEq)]
struct Stage {
    frame: Option<String>,
    caption: Option<String>,
    voice: bool,
}

impl Stage {
    /// The colour of the words.
    fn ink(&self) -> crate::render::Rgb {
        if self.voice { ui::VOICE } else { ui::TEXT }
    }
}

#[derive(Clone, Debug)]
enum Beat {
    Line(Option<Speaker>, String),
    /// The node whose lines follow is shown this way.
    Stage(Stage),
    /// A node's actions, or a choice's; quiet ones show no messages of their own.
    Actions(Vec<String>, bool),
    Choices(Vec<Choice>),
    Go(String),
    /// Wait a little for the model; show its answer, or the written fallback instead.
    Ai(AiBeat),
    /// Hold the frame, with no words, this many frames once it is all there (`hold_ms`).
    Hold(u64),
    /// The box closes and the screen goes dark (`fade`); the actions after run in the dark.
    Dark,
    /// The picture comes back out of black.
    Light,
    /// Another scene takes this one's place, from the frame on screen.
    Swap(String),
}

/// What the talk waits on before it goes on; the keys do nothing meanwhile.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pause {
    /// The frame alone for this many frames, counted from when it is all there.
    Hold { frames: u64, from: Option<u64> },
    /// Going dark since this frame, then dark.
    Dark(u64),
    /// Coming out of black since this frame.
    Light(u64),
}

#[derive(Clone, Debug)]
struct AiBeat {
    ticket: crate::ai::Ticket,
    /// Who says the answer (a single line), or `None` for banter, whose lines name speakers.
    speaker: Option<Speaker>,
    /// The two companions of a banter, by id.
    pair: Vec<String>,
    fallback: Vec<Beat>,
    frames: u32,
}

/// Someone on the map hopping with a "!" above their head, since the given frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emote {
    pub npc: String,
    pub since: u64,
}

/// Frames the "!" shows: half a second.
pub const EMOTE_FRAMES: u64 = 15;
/// Frames of the hop at its start, and how high it goes in pixels.
pub const HOP_FRAMES: u64 = 8;
pub const HOP_PIXELS: i32 = 4;

impl Emote {
    /// How high above the ground they are now, and whether the "!" still shows; None once
    /// it is over.
    pub fn at(&self, frame: u64) -> Option<i32> {
        let age = frame.checked_sub(self.since)?;
        if age >= EMOTE_FRAMES {
            return None;
        }
        let hop = if age < HOP_FRAMES {
            let (a, h) = (age as i32, HOP_FRAMES as i32);
            4 * HOP_PIXELS * a * (h - a) / (h * h)
        } else {
            0
        };
        Some(hop)
    }
}

/// A new game's prelude playing before the scene's first words (`content::Prelude`),
/// counted in ticks so it keeps the same pace wherever the game runs.
#[derive(Clone, Debug)]
struct Opening {
    lines: Vec<String>,
    /// Ticks played so far.
    age: u64,
    /// The ticks at which the lines start coming up, are all there, start going and are
    /// gone, then at which the scene starts coming out of black and is all there.
    marks: [u64; 6],
}

impl Opening {
    fn new(p: &Prelude) -> Opening {
        let ticks = |ms: u32| (u64::from(ms) * super::FPS + 500) / 1000;
        let mut at = 0;
        let marks = [
            p.black_ms,
            p.text_in_ms,
            p.text_ms,
            p.text_out_ms,
            p.after_ms,
            p.rise_ms,
        ]
        .map(|ms| {
            at += ticks(ms);
            at
        });
        Opening {
            lines: p.lines.clone(),
            age: 0,
            marks,
        }
    }

    /// Black, with or without the lines: nothing of the scene shows yet.
    fn dark(&self) -> bool {
        self.age < self.marks[4]
    }

    /// How much the lines show, from 0 to 1. With effects off they are simply there.
    fn text(&self, smooth: bool) -> f32 {
        let [from, full, fade, gone, ..] = self.marks;
        let a = self.age;
        let part = |a: u64, from: u64, to: u64| (a - from) as f32 / (to - from) as f32;
        if a < from || a >= gone {
            0.0
        } else if !smooth || (full..fade).contains(&a) {
            1.0
        } else if a < full {
            super::ease(part(a, from, full))
        } else {
            1.0 - super::ease(part(a, fade, gone))
        }
    }

    /// How dark the scene still is as it comes out of black, from 1 to 0.
    fn darkness(&self) -> f32 {
        let [.., from, end] = self.marks;
        if self.age < from {
            1.0
        } else if self.age >= end {
            0.0
        } else {
            1.0 - super::ease((self.age - from) as f32 / (end - from) as f32)
        }
    }

    /// Played through. With effects off the scene shows at once, with no coming out of black.
    fn over(&self, smooth: bool) -> bool {
        let [.., from, end] = self.marks;
        self.age >= if smooth { end } else { from }
    }
}

pub struct Talk {
    src: Src,
    beats: VecDeque<Beat>,
    /// The line on screen, whole, and where in it (a byte offset) the step on screen
    /// starts: a box that changes width makes its steps again from there.
    line: Option<(Option<Speaker>, String)>,
    from: usize,
    /// Characters on a line of the box, as it was last drawn: the line's steps are made to
    /// fill it.
    cols: Cell<usize>,
    shown: usize,
    choices: Vec<Choice>,
    cursor: usize,
    /// Waiting for a screen opened by an action to close.
    resume: bool,
    /// Waiting for the model.
    waiting: Option<AiBeat>,
    stage: Stage,
    /// The frame the stage's frame came on, and the frame before it with the frame it
    /// came on, while the one dissolves into the other.
    since: u64,
    before: Option<(String, u64)>,
    /// People in the scene are walking on the map (`walk:`, `appear:`): the box is hidden
    /// and the scene goes on once they have all got there.
    walking: bool,
    /// A new game's prelude, while it plays: the scene waits under it.
    opening: Option<Opening>,
    pause: Option<Pause>,
    /// The screen is black, between going dark and coming back.
    dark: bool,
    /// The game from before this scene is kept for the autosave (`Session::scene_save`) until
    /// it ends. A scene that opens over it leaves that alone.
    guarded: bool,
}

impl Talk {
    fn empty(src: Src) -> Talk {
        Talk {
            src,
            beats: VecDeque::new(),
            line: None,
            from: 0,
            cols: Cell::new(PAGE_CHARS),
            shown: 0,
            choices: Vec::new(),
            cursor: 0,
            resume: false,
            waiting: None,
            stage: Stage::default(),
            since: 0,
            before: None,
            walking: false,
            opening: None,
            pause: None,
            dark: false,
            guarded: false,
        }
    }

    /// Narrator lines (messages, signs).
    pub fn lines(lines: Vec<String>) -> Talk {
        let mut t = Talk::empty(Src::Plain);
        t.beats = lines.into_iter().map(|l| Beat::Line(None, l)).collect();
        t.next_line();
        t
    }

    /// One line said by someone, such as a shopkeeper as the party leaves.
    pub fn said_by(app: &App, who: &str, line: String) -> Talk {
        let mut t = Talk::empty(Src::Plain);
        let speaker = t.speaker(app, Some(who));
        t.beats.push_back(Beat::Line(speaker, line));
        t.next_line();
        t
    }

    /// Talk to an NPC: the first entry whose conditions hold.
    pub fn npc(app: &mut App, npc: &str) -> Option<Talk> {
        let content = &app.ctx.content;
        let s = app.session.as_ref()?;
        let def = content.npcs.get(npc)?;
        let entry = def.talk.iter().find(|e| s.g.check_all(&e.when, content))?;
        let node = entry.node.clone();
        // Small talk is where people bring up what they remember about you.
        let chatter = entry.when.is_empty();
        let mut t = Talk::empty(Src::Npc(npc.to_string()));
        let mut remark = None;
        if let Some(s) = app.session.as_mut() {
            s.g.note("talk", npc, content);
            s.g.emit(crate::events::EventKind::NpcTalked(npc.to_string()));
            if chatter {
                remark = s.g.world.remark(npc, content);
            }
        }
        t.enter(app, &node);
        if chatter && app.ai.cfg.tasks.npc_dialogue {
            t.ask_line(app, npc);
        }
        if let Some(line) = remark {
            let speaker = t.speaker(app, None);
            t.beats.push_front(Beat::Line(speaker, line));
        }
        t.advance(app);
        Some(t)
    }

    /// Ask the model for one more line of small talk, to follow the written ones. The written
    /// lines are read meanwhile; if the answer is late or wrong, the talk simply ends.
    fn ask_line(&mut self, app: &mut App, npc: &str) {
        let said: Vec<String> = self
            .beats
            .iter()
            .filter_map(|b| match b {
                Beat::Line(_, l) => Some(l.clone()),
                _ => None,
            })
            .collect();
        let Some(s) = app.session.as_ref() else {
            return;
        };
        let place = s.field.name.clone();
        let Some(prompt) = crate::ai::tasks::npc_line(&s.g, &app.ctx.content, npc, &place, &said)
        else {
            return;
        };
        let Some(ticket) = app.ai.ask(
            app.ctx.store.as_ref(),
            "line",
            crate::ai::orchestrator::PRIORITY_PLAYER,
            prompt,
            crate::ai::tasks::valid_line,
            super::ai::Purpose::Talk,
        ) else {
            return;
        };
        let at = self
            .beats
            .iter()
            .rposition(|b| matches!(b, Beat::Line(..)))
            .map(|i| i + 1)
            .unwrap_or(0);
        let speaker = self.speaker(app, None);
        let frames = app.ai.cfg.dialogue_wait_seconds as u32 * super::FPS as u32;
        self.beats.insert(
            at,
            Beat::Ai(AiBeat {
                ticket,
                speaker,
                pair: Vec::new(),
                fallback: Vec::new(),
                frames,
            }),
        );
    }

    /// Two companions talking at the inn after the given line: the model's exchange if it
    /// comes in time, written banter otherwise.
    pub fn banter(app: &mut App, first: Vec<String>, a: &str, b: &str) -> Talk {
        let mut t = Talk::empty(Src::Plain);
        t.beats = first.into_iter().map(|l| Beat::Line(None, l)).collect();
        let (Some(sa), Some(sb)) = (t.speaker(app, Some(a)), t.speaker(app, Some(b))) else {
            t.next_line();
            return t;
        };
        let day = app.session.as_ref().map(|s| s.g.time.day()).unwrap_or(1);
        let fallback: Vec<Beat> = crate::ai::tasks::fallback_banter(&sa.name, &sb.name, day)
            .into_iter()
            .map(|(who, text)| {
                let sp = if who == sa.name { &sa } else { &sb };
                Beat::Line(Some(sp.clone()), text)
            })
            .collect();
        let prompt = app
            .session
            .as_ref()
            .and_then(|s| crate::ai::tasks::banter(&s.g, &app.ctx.content, a, b));
        let ticket = match prompt {
            Some(p) if app.ai.cfg.tasks.party_interactions => app.ai.ask(
                app.ctx.store.as_ref(),
                "banter",
                crate::ai::orchestrator::PRIORITY_COMPANION,
                p,
                crate::ai::tasks::valid_banter,
                super::ai::Purpose::Talk,
            ),
            _ => None,
        };
        match ticket {
            Some(ticket) => t.beats.push_back(Beat::Ai(AiBeat {
                ticket,
                speaker: None,
                pair: vec![a.to_string(), b.to_string()],
                fallback,
                frames: app.ai.cfg.dialogue_wait_seconds as u32 * super::FPS as u32,
            })),
            None => t.beats.extend(fallback),
        }
        t.advance(app);
        t
    }

    /// The model's answer as beats: one line, or banter lines "Name: text".
    fn answer_beats(&self, app: &App, w: &AiBeat, text: &str) -> Vec<Beat> {
        if w.pair.is_empty() {
            return vec![Beat::Line(w.speaker.clone(), text.to_string())];
        }
        let speakers: Vec<Speaker> = w
            .pair
            .iter()
            .filter_map(|id| self.speaker(app, Some(id)))
            .collect();
        text.lines()
            .filter_map(|l| {
                let (who, said) = l.split_once(": ")?;
                // Only the two companions may speak; anything else is dropped.
                let sp = speakers.iter().find(|s| s.name == who)?;
                Some(Beat::Line(Some(sp.clone()), said.to_string()))
            })
            .collect()
    }

    /// Stop waiting: the answer's beats, or the fallback.
    fn resolve_wait(&mut self, app: &mut App, answer: Option<String>) {
        let Some(w) = self.waiting.take() else {
            return;
        };
        let mut beats = answer
            .map(|a| self.answer_beats(app, &w, &a))
            .unwrap_or_default();
        if beats.is_empty() {
            app.ai.forget(w.ticket);
            beats = w.fallback.clone();
        }
        for b in beats.into_iter().rev() {
            self.beats.push_front(b);
        }
        self.advance(app);
    }

    /// A scene, from its `start` or from the first of its `talk` entries that holds.
    pub fn scene(app: &mut App, id: &str) -> Talk {
        Talk::play_scene(app, id, false)
    }

    /// A scene that a game left in the middle of plays again from the start: until it ends,
    /// saving writes `before`.
    pub fn scene_from(app: &mut App, id: &str, before: GameState) -> Talk {
        if let Some(s) = app.session.as_mut() {
            s.scene_save = Some(before);
        }
        Talk::play_scene(app, id, true)
    }

    fn play_scene(app: &mut App, id: &str, guarded: bool) -> Talk {
        let mut t = Talk::empty(Src::Scene(id.to_string()));
        t.guarded = guarded;
        t.enter_scene(app, id);
        t.advance(app);
        t
    }

    /// Queue the scene's opening node.
    fn enter_scene(&mut self, app: &mut App, id: &str) {
        self.src = Src::Scene(id.to_string());
        let content = &app.ctx.content;
        let start = content.scenes.get(id).and_then(|sc| {
            let g = app.session.as_ref().map(|s| &s.g);
            sc.opening(|when| g.is_none_or(|g| g.check_all(when, content)))
                .map(str::to_string)
        });
        if let Some(start) = start {
            self.enter(app, &start);
        }
    }

    /// A game that opens with this scene has no map on screen to go dark from: its first
    /// frame is there at once.
    pub fn open_at_once(&mut self, app: &mut App) {
        while matches!(self.pause, Some(Pause::Dark(_) | Pause::Light(_))) {
            self.go_on(app);
        }
    }

    /// Play the scene's prelude first, if it has one: a new game opening with it.
    pub fn open_with_prelude(&mut self, app: &App) {
        if let Src::Scene(id) = &self.src {
            let prelude = app
                .ctx
                .content
                .scenes
                .get(id)
                .and_then(|s| s.prelude.as_ref());
            self.opening = prelude.map(Opening::new);
        }
    }

    /// The prelude is playing: the scene waits, and its first words have not started.
    pub fn in_prelude(&self) -> bool {
        self.opening.is_some()
    }

    /// Go straight to the scene, as it would be once the prelude had played through.
    pub fn skip_prelude(&mut self) {
        self.opening = None;
    }

    fn node<'a>(&self, app: &'a App, id: &str) -> Option<&'a Node> {
        let c = &app.ctx.content;
        match &self.src {
            Src::Npc(n) => c.npcs.get(n)?.nodes.get(id),
            Src::Scene(s) => c.scenes.get(s)?.nodes.get(id),
            Src::Plain => None,
        }
    }

    fn speaker(&self, app: &App, who: Option<&str>) -> Option<Speaker> {
        let c = &app.ctx.content;
        let id = match (who, &self.src) {
            (None, Src::Npc(n)) => n.as_str(),
            (None, _) | (Some(""), _) => return None,
            (Some(id), _) => id,
        };
        if id == "hero" {
            let h = app.session.as_ref()?.g.hero();
            return Some(Speaker {
                name: h.name.clone(),
                sprite: Some(h.sprite.clone()),
                recolor: h.recolor.clone(),
            });
        }
        if let Some(n) = c.npcs.get(id) {
            return Some(Speaker {
                name: n.name.clone(),
                sprite: Some(n.sprite.clone()),
                recolor: n.recolor.clone(),
            });
        }
        if let Some(m) = c.companions.get(id) {
            return Some(Speaker {
                name: m.name.clone(),
                sprite: Some(m.sprite.clone()),
                recolor: Vec::new(),
            });
        }
        // An enemy that speaks has a name and no face.
        let name = c.enemies.get(id).map_or(id, |e| e.name.as_str());
        Some(Speaker {
            name: name.to_string(),
            sprite: None,
            recolor: Vec::new(),
        })
    }

    /// The node to play on reaching `id`: past every node whose `when` does not hold, along
    /// their `go`. None once one with no `go` is passed over, or the way comes round again.
    fn playable<'a>(&self, app: &'a App, id: &str) -> Option<&'a Node> {
        let content = &app.ctx.content;
        let g = app.session.as_ref().map(|s| &s.g);
        let mut id = id.to_string();
        let mut passed = std::collections::BTreeSet::new();
        loop {
            let Some(node) = self.node(app, &id) else {
                tracing::error!("dialogue node {id} not found");
                return None;
            };
            if g.is_none_or(|g| g.check_all(&node.when, content)) {
                return Some(node);
            }
            if !passed.insert(id) {
                return None;
            }
            id = node.go.clone()?;
        }
    }

    /// Queue a node's beats in front of what is left: the first one that plays from `id`.
    fn enter(&mut self, app: &mut App, id: &str) {
        let Some(node) = self.playable(app, id).cloned() else {
            return;
        };
        let speaker = self
            .speaker(app, node.speaker.as_deref())
            .map(|sp| Speaker {
                sprite: sp.sprite.filter(|_| node.portrait),
                ..sp
            });
        if node.emote.is_some() {
            let who = match (node.speaker.as_deref(), &self.src) {
                (Some(id), _) if !id.is_empty() => Some(id.to_string()),
                (None, Src::Npc(n)) => Some(n.clone()),
                _ => None,
            };
            let since = app.frame;
            if let (Some(npc), Some(s)) = (who, app.session.as_mut())
                && s.field.npcs.iter().any(|n| n.npc == npc)
            {
                s.emote = Some(Emote { npc, since });
            }
        }
        let (hero, gold) = app
            .session
            .as_ref()
            .map(|s| (s.g.hero().name.clone(), s.g.gold))
            .unwrap_or_default();
        let variant = if node.say.is_empty() {
            Vec::new()
        } else {
            let i = app
                .session
                .as_mut()
                .map(|s| s.ui_rng.below(node.say.len() as u32) as usize)
                .unwrap_or(0);
            node.say[i].clone()
        };
        let mut beats = vec![Beat::Stage(Stage {
            frame: node.frame.clone(),
            caption: node.caption.as_ref().map(|c| ui::fill(c, &hero, gold)),
            voice: node.voice,
        })];
        if let Some(ms) = node.hold_ms {
            beats.push(Beat::Hold(u64::from(ms) * super::FPS / 1000));
        }
        beats.extend(
            variant
                .iter()
                .map(|l| Beat::Line(speaker.clone(), ui::fill(l, &hero, gold))),
        );
        if node.fade {
            beats.push(Beat::Dark);
        }
        if !node.actions.is_empty() {
            beats.push(Beat::Actions(node.actions.clone(), node.quiet));
        }
        if node.fade {
            beats.push(Beat::Light);
        }
        if !node.choices.is_empty() {
            beats.push(Beat::Choices(node.choices.clone()));
        } else if let Some(go) = &node.go {
            beats.push(Beat::Go(go.clone()));
        }
        for b in beats.into_iter().rev() {
            self.beats.push_front(b);
        }
    }

    fn next_line(&mut self) -> bool {
        if let Some(Beat::Line(..)) = self.beats.front()
            && let Some(Beat::Line(s, l)) = self.beats.pop_front()
        {
            self.show(s, &l);
            return true;
        }
        false
    }

    /// Show a line in short steps, as wide as the box: its first one now, the others each
    /// on Enter.
    fn show(&mut self, speaker: Option<Speaker>, line: &str) {
        self.line = Some((speaker, line.to_string()));
        self.from = 0;
        self.shown = 0;
    }

    /// What is left of the line from the step on screen.
    fn rest(&self) -> &str {
        self.line
            .as_ref()
            .and_then(|(_, l)| l.get(self.from..))
            .unwrap_or("")
    }

    /// The step on screen in a box `cols` characters wide, its lines joined with `\n`.
    fn step_text(&self, cols: usize) -> String {
        pages(self.rest(), cols)
            .into_iter()
            .next()
            .unwrap_or_default()
    }

    /// Another step of the line on Enter, if it has one: from just after the letters of the
    /// step on screen, whatever width the box has now.
    fn next_step(&mut self) -> bool {
        let rest = self.rest();
        let mut letters = self
            .step_text(self.cols.get())
            .chars()
            .filter(|c| !c.is_whitespace())
            .count();
        let mut at = rest.len();
        for (i, c) in rest.char_indices() {
            if letters == 0 && !c.is_whitespace() {
                at = i;
                break;
            }
            if !c.is_whitespace() {
                letters -= 1;
            }
        }
        if at >= rest.len() {
            return false;
        }
        self.from += at;
        self.shown = 0;
        true
    }

    /// Run beats until a line or choice needs the player, or the talk ends.
    fn advance(&mut self, app: &mut App) {
        self.line = None;
        while let Some(beat) = self.beats.pop_front() {
            match beat {
                Beat::Line(s, l) => {
                    self.show(s, &l);
                    return;
                }
                Beat::Stage(stage) => {
                    // Between the map and a frame the screen goes through black.
                    if stage.frame.is_some() != self.stage.frame.is_some()
                        && app.ctx.settings.effects
                        && !self.dark
                    {
                        self.beats.push_front(Beat::Light);
                        self.beats.push_front(Beat::Stage(stage));
                        self.beats.push_front(Beat::Dark);
                    } else if self.set_stage(app, stage) {
                        // The words wait for the new frame to be all there.
                        self.pause = Some(Pause::Hold {
                            frames: 0,
                            from: None,
                        });
                        return;
                    }
                }
                Beat::Swap(id) => {
                    app.scene_over(std::mem::take(&mut self.guarded));
                    self.enter_scene(app, &id);
                }
                Beat::Actions(mut actions, quiet) => {
                    let next = self.takes_over(&actions);
                    if next.is_some() {
                        actions.pop();
                    }
                    let content = &app.ctx.content;
                    let Some(s) = app.session.as_mut() else {
                        continue;
                    };
                    let reqs = s.g.apply_all(&actions, content);
                    s.g.update_quests(content);
                    s.field.refresh(&s.g, content);
                    // Kept in the log either way.
                    let msgs = s.take_messages();
                    // In the dark they wait for the picture to come back.
                    let at = usize::from(matches!(self.beats.front(), Some(Beat::Light)));
                    for m in msgs.into_iter().rev().filter(|_| !quiet) {
                        self.beats.insert(at, Beat::Line(None, m));
                    }
                    if let Some(id) = next {
                        self.beats.push_back(Beat::Swap(id));
                    }
                    let blocking = app.run_requests(reqs);
                    if self.stage.frame.is_some() || self.dark {
                        // The map changed out of sight: it has no black of its own.
                        app.drop_fade_in();
                    }
                    if blocking {
                        self.resume = true;
                        return;
                    }
                    if app.session.as_ref().is_some_and(|s| s.field.walking()) {
                        self.walking = true;
                        return;
                    }
                }
                Beat::Choices(list) => {
                    let content = &app.ctx.content;
                    let open: Vec<Choice> = match app.session.as_ref() {
                        Some(s) => list
                            .into_iter()
                            .filter(|c| s.g.check_all(&c.when, content))
                            .collect(),
                        None => list,
                    };
                    if !open.is_empty() {
                        self.choices = open;
                        self.cursor = 0;
                        return;
                    }
                }
                Beat::Go(id) => self.enter(app, &id),
                Beat::Hold(frames) => {
                    self.pause = Some(Pause::Hold { frames, from: None });
                    return;
                }
                // With effects off the change is a plain cut.
                Beat::Dark | Beat::Light if !app.ctx.settings.effects => {}
                Beat::Dark => {
                    self.pause = Some(Pause::Dark(app.frame));
                    return;
                }
                Beat::Light => {
                    if self.dark && self.change_in_the_dark(app) {
                        self.beats.push_front(Beat::Light);
                        continue;
                    }
                    self.dark = false;
                    self.pause = Some(Pause::Light(app.frame));
                    return;
                }
                Beat::Ai(w) => {
                    if let Some(r) = app.ai.take(w.ticket) {
                        // Already there (a cached answer): no waiting at all.
                        self.waiting = Some(w);
                        self.resolve_wait(app, r.ok());
                        return;
                    }
                    self.show(w.speaker.clone(), "...");
                    self.shown = 3;
                    self.waiting = Some(w);
                    return;
                }
            }
        }
    }

    /// The scene that a scene's last action opens, with nothing left to play after it: it
    /// takes this one's place rather than opening over it.
    fn takes_over(&self, actions: &[String]) -> Option<String> {
        if !matches!(self.src, Src::Scene(_))
            || !self.beats.iter().all(|b| matches!(b, Beat::Light))
        {
            return None;
        }
        match script::parse_action(actions.last()?) {
            Ok(script::Action::Scene(id)) => Some(id),
            _ => None,
        }
    }

    /// With the screen black, go on to what comes next if that is a frame after the map, or
    /// the map after a frame, so one black does for both. Whether anything changed.
    fn change_in_the_dark(&mut self, app: &mut App) -> bool {
        let framed = self.stage.frame.is_some();
        match self.beats.front().cloned() {
            Some(Beat::Go(id))
                if self
                    .playable(app, &id)
                    .is_some_and(|n| n.frame.is_some() != framed) =>
            {
                self.beats.pop_front();
                self.enter(app, &id);
            }
            Some(Beat::Swap(id)) => {
                self.beats.pop_front();
                app.scene_over(std::mem::take(&mut self.guarded));
                self.enter_scene(app, &id);
            }
            None if framed => {
                self.set_stage(app, Stage::default());
                return true;
            }
            _ => return false,
        }
        if let Some(Beat::Stage(_)) = self.beats.front()
            && let Some(Beat::Stage(stage)) = self.beats.pop_front()
        {
            self.set_stage(app, stage);
        }
        true
    }

    /// Show the next node this way. A new frame dissolves in from the one before; whether
    /// one does.
    fn set_stage(&mut self, app: &App, stage: Stage) -> bool {
        let mut dissolves = false;
        if stage.frame != self.stage.frame {
            self.before = self
                .stage
                .frame
                .clone()
                .filter(|_| app.ctx.settings.effects && !self.dark && stage.frame.is_some())
                .map(|f| (f, self.since));
            self.since = app.frame;
            dissolves = self.before.is_some();
        }
        self.stage = stage;
        dissolves
    }

    /// Whether a frame fills the screen, or the black of a prelude: nothing of the map shows.
    pub fn full_screen(&self) -> bool {
        self.stage.frame.is_some() || self.opening.as_ref().is_some_and(Opening::dark)
    }

    /// The frame on screen, if any.
    pub fn frame(&self) -> Option<&str> {
        self.stage.frame.as_deref()
    }

    /// The step on screen, its lines joined with spaces.
    pub fn page(&self) -> String {
        self.step_text(self.cols.get()).replace('\n', " ")
    }

    /// People in the scene are walking, with the box hidden.
    pub fn walking(&self) -> bool {
        self.walking
    }

    /// Waiting for the model's answer.
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    fn finished(&self) -> bool {
        self.pause.is_none()
            && self.line.is_none()
            && self.choices.is_empty()
            && self.beats.is_empty()
            && !self.resume
            && self.waiting.is_none()
            && !self.walking
    }

    /// Close if there is nothing left; a scene that closes sends its people on their way.
    fn close_if_done(&mut self, app: &mut App) -> Flow {
        if self.finished() {
            self.leave_frame(app);
        }
        if !self.finished() {
            return Flow::Stay;
        }
        if let Src::Scene(id) = &self.src {
            app.scene_over(std::mem::take(&mut self.guarded));
            app.battle_after_scene(id);
        }
        Flow::Close
    }

    /// A talk that ends on a frame goes back to the map through black before it closes.
    fn leave_frame(&mut self, app: &mut App) {
        if self.stage.frame.is_some() && app.ctx.settings.effects {
            self.beats.push_back(Beat::Stage(Stage::default()));
            self.advance(app);
        }
    }

    /// People walking in the scene: they take a step a frame, the rest of the map with them
    /// (the clock stands still); once all are there the scene goes on. Confirm has them all
    /// there at once.
    fn walk_on(&mut self, app: &mut App, skip: bool) {
        let content = &app.ctx.content;
        let Some(s) = app.session.as_mut() else {
            self.walking = false;
            return;
        };
        let player = s.player_tiles();
        if skip {
            s.field.arrive_all(&player);
        } else {
            s.field.tick_npcs(&mut s.ui_rng, &player, content);
            let night = s.g.time.phase() == crate::game::DayPhase::Night;
            s.field
                .tick_animals(&mut s.ui_rng, &player, (s.g.x, s.g.y), night, content);
        }
        if !s.field.walking() {
            self.walking = false;
            self.advance(app);
        }
    }

    fn line_len(&self) -> usize {
        self.step_text(self.cols.get()).chars().count()
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        if self.walking {
            if act == Some(Act::Confirm) {
                self.walk_on(app, true);
            }
            return self.close_if_done(app);
        }
        // A held frame and a fade play out whatever is pressed, and nothing pressed meanwhile
        // counts for the next line.
        if self.pause.is_some() {
            return Flow::Stay;
        }
        if !self.choices.is_empty() && self.shown >= self.line_len() {
            match act {
                Some(Act::Up) => {
                    self.cursor = (self.cursor + self.choices.len() - 1) % self.choices.len()
                }
                Some(Act::Down) => self.cursor = (self.cursor + 1) % self.choices.len(),
                Some(Act::Confirm) => {
                    let c = self.choices[self.cursor].clone();
                    self.choices.clear();
                    if let Some(go) = &c.go {
                        self.beats.push_front(Beat::Go(go.clone()));
                    }
                    if !c.actions.is_empty() {
                        self.beats
                            .push_front(Beat::Actions(c.actions.clone(), false));
                    }
                    self.advance(app);
                }
                _ => {}
            }
        } else if act == Some(Act::Confirm) {
            if self.waiting.is_some() {
                // Nobody has to wait for the model.
                self.resolve_wait(app, None);
            } else if self.shown < self.line_len() {
                self.shown = self.line_len();
            } else if self.choices.is_empty() && !self.next_step() {
                self.advance(app);
            }
        }
        self.close_if_done(app)
    }

    pub fn tick(&mut self, app: &mut App) -> Flow {
        // Under the prelude nothing moves on; the words start on the tick after it ends.
        if let Some(o) = self.opening.as_mut() {
            o.age += 1;
            if o.over(app.ctx.settings.effects) {
                self.opening = None;
            }
            return Flow::Stay;
        }
        if let Some(p) = self.pause {
            if !self.pause_over(app, p) {
                return Flow::Stay;
            }
            self.go_on(app);
            return self.close_if_done(app);
        }
        if self.resume {
            self.resume = false;
            self.advance(app);
        }
        if self.walking {
            self.walk_on(app, false);
            return self.close_if_done(app);
        }
        if let Some(w) = self.waiting.as_mut() {
            let ticket = w.ticket;
            w.frames = w.frames.saturating_sub(1);
            let late = w.frames == 0;
            match app.ai.take(ticket) {
                Some(r) => self.resolve_wait(app, r.ok()),
                None if late => self.resolve_wait(app, None),
                None => {
                    // A quiet "thinking" pulse while waiting.
                    if let Some((_, l)) = self.line.as_mut() {
                        *l = ".".repeat(1 + (app.frame / 10 % 3) as usize);
                        self.from = 0;
                        self.shown = l.len();
                    }
                    return Flow::Stay;
                }
            }
        }
        self.shown = (self.shown + app.ctx.settings.chars_per_frame()).min(self.line_len());
        self.close_if_done(app)
    }

    /// The pause is over: on to what comes after it.
    fn go_on(&mut self, app: &mut App) {
        if let Some(Pause::Dark(_)) = self.pause.take() {
            self.dark = true;
        }
        self.advance(app);
    }

    /// Whether the talk can go on from `p`: the frame held long enough once it was all
    /// there, the screen dark, or the picture back.
    fn pause_over(&mut self, app: &App, p: Pause) -> bool {
        let gone = |since: u64| app.frame.saturating_sub(since);
        match p {
            Pause::Hold { frames, from } => {
                let from = from.or_else(|| self.frame_all_there(app).then_some(app.frame));
                self.pause = Some(Pause::Hold { frames, from });
                from.is_some_and(|f| gone(f) >= frames)
            }
            Pause::Dark(since) => gone(since) >= u64::from(super::FADE_OUT_FRAMES),
            Pause::Light(since) => gone(since) >= u64::from(super::FADE_IN_FRAMES),
        }
    }

    /// The frame on screen is all there: no longer dissolving in from the one before.
    fn frame_all_there(&self, app: &App) -> bool {
        self.before.is_none() || app.frame.saturating_sub(self.since) >= DISSOLVE
    }

    /// How dark a fade has the screen, from 0 to 1, while one plays: into black and out of it,
    /// for a node's `fade` and between the map and a frame.
    pub fn darkness(&self, app: &App) -> Option<f32> {
        let k = |since: u64, frames: u32| {
            super::ease((app.frame.saturating_sub(since) as f32 / frames as f32).min(1.0))
        };
        match self.pause {
            Some(Pause::Dark(since)) => Some(k(since, super::FADE_OUT_FRAMES)),
            Some(Pause::Light(since)) => Some(1.0 - k(since, super::FADE_IN_FRAMES)),
            _ => self.dark.then_some(1.0),
        }
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        if self.walking {
            return;
        }
        if let Some(o) = &self.opening {
            self.draw_prelude(app, buf, area, o);
            return;
        }
        if let Some(frame) = &self.stage.frame
            && let Some(def) = app.ctx.art.story.as_ref().and_then(|s| s.frame(frame))
        {
            self.draw_stage(app, buf, area, def);
            return;
        }
        // The box is closed while the screen goes dark and comes back.
        if self.darkness(app).is_some() {
            return;
        }
        let t = &app.ctx.theme;
        let tall = area.height >= 30;
        let h = if tall { 10 } else { 7 }.min(area.height);
        let w = area.width.min(96);
        let rect = Rect::new(
            area.x + (area.width - w) / 2,
            area.bottom().saturating_sub(h),
            w,
            h,
        );
        let speaker = self.line.as_ref().and_then(|(s, _)| s.clone());
        let title = speaker.as_ref().map(|s| s.name.as_str()).unwrap_or("");
        let inner = if self.stage.voice {
            t.voice_frame(buf, rect)
        } else {
            t.frame(buf, rect, title)
        };
        let mut text_area = inner;
        if let Some(sp) = &speaker
            && let Some(sprite) = &sp.sprite
        {
            let pw = if tall { 16 } else { 8 };
            if inner.width > pw + 20 {
                let portrait =
                    super::view::portrait_canvas(&app.ctx.art, sprite, &sp.recolor, ui::PANEL);
                let prect = Rect::new(inner.x + 1, inner.y, pw, inner.height.min(pw / 2));
                app.surface.paint_fit(buf, prect, &portrait);
                text_area = Rect::new(
                    inner.x + pw + 3,
                    inner.y,
                    inner.width - pw - 3,
                    inner.height,
                );
            }
        }
        if self.line.is_some() {
            // Twice the size where three lines of it fit and a line holds enough words, a
            // cell in from either edge (the mark sits below the third line); else as text.
            let wide = usize::from(text_area.width.saturating_sub(2)) / 2;
            let big = wide >= PAGE_CHARS && text_area.height > 2 * PAGE_LINES as u16;
            let cols = if big {
                wide
            } else {
                usize::from(text_area.width.saturating_sub(1))
            };
            self.cols.set(cols);
            let shown: String = self.step_text(cols).chars().take(self.shown).collect();
            let more = self.shown >= self.line_len()
                && self.choices.is_empty()
                && (app.frame / 12).is_multiple_of(2);
            if big {
                // Twice the size of the interface text, in the box's own colours, a cell in from its edge.
                let (cw, ch) = (
                    i32::from(text_area.width) * CW,
                    i32::from(text_area.height) * CH,
                );
                let mut c = Canvas::new(cw as usize, ch as usize, ui::PANEL);
                for (k, l) in shown.split('\n').enumerate() {
                    big_text(&mut c, CW, 2 + k as i32 * 2 * CH, l, self.stage.ink(), 2);
                }
                if more {
                    // As large as the words: two cells wide, a cell in from the corner.
                    let (x, y) = (cw - 3 * CW, ch - CH - CH / 2);
                    for r in 0..CW {
                        c.fill_rect(x + r, y + r, 2 * (CW - r), 1, ui::LEMON);
                    }
                }
                app.surface.paint_fine(buf, text_area, &c);
            } else {
                let mut p: Vec<Line> = shown
                    .split('\n')
                    .map(|l| Line::styled(l.to_string(), t.text().fg(t.color(self.stage.ink()))))
                    .collect();
                if more {
                    p.push(Line::styled("▾", t.accent()).right_aligned());
                }
                Paragraph::new(p)
                    .wrap(Wrap { trim: true })
                    .render(text_area, buf);
            }
        }
        self.draw_choices(app, buf, area, rect);
        let _ = Span::raw("");
    }

    /// The prelude: black with its lines near the top, then the scene coming out of black
    /// without its words. A click anywhere goes straight to the scene, as a key does.
    fn draw_prelude(&self, app: &App, buf: &mut Buffer, area: Rect, o: &Opening) {
        app.hits.borrow_mut().push((area, Act::Confirm));
        let frame = self.stage.frame.as_ref();
        let def = frame.and_then(|f| app.ctx.art.story.as_ref()?.frame(f));
        if !o.dark() {
            match def {
                Some(def) => {
                    let (zoom, mut c, _) =
                        self.stage_canvas(app, area, def, 0, |_| BOX_Y, BOX_DARK);
                    c.tint(ui::INK, o.darkness());
                    app.surface.paint_at(buf, area, zoom, &c);
                }
                // No frame: the map under the box comes out of black instead.
                None => {
                    app.surface.dim(area, o.darkness());
                    ui::dim_cells(buf, area, o.darkness());
                }
            }
            return;
        }
        // Black over the whole screen, past its edges as a frame would be.
        let (zoom, (w, h)) = app.surface.cover(area, story::STAGE_H as u32);
        let black = Canvas::new(w.max(1) as usize, h.max(1) as usize, ui::INK);
        app.surface.paint_at(buf, area, zoom, &black);
        let k = o.text(app.ctx.settings.effects);
        if k <= 0.0 {
            return;
        }
        // The lines centred near the top, coming up out of the black and going back into it:
        // at twice the font's size where they fit, each wrapped on its own if need be.
        let top = area.height / 6;
        let width = area.width.saturating_sub(4);
        let (cols, rows) = (usize::from(width), usize::from(area.height / 3));
        let wrapped = |k: usize| -> Vec<String> {
            o.lines
                .iter()
                .flat_map(|l| super::kit::wrap(l, cols / k))
                .collect()
        };
        let (scale, lines) = [2, 1]
            .into_iter()
            .map(|k| (k, wrapped(k)))
            .find(|(k, ls)| ls.len() * k * 3 / 2 <= rows)
            .unwrap_or_else(|| (1, wrapped(1)));
        let scale = scale as i32;
        let step = scale * CH * 3 / 2;
        let height = (lines.len() as i32 * step + CH - 1) / CH;
        let height = height as u16;
        let rect = Rect::new(area.x + 2, area.y + top, width, height).intersection(area);
        if rect.is_empty() {
            return;
        }
        let mut c = Canvas::new(
            usize::from(rect.width) * CW as usize,
            usize::from(rect.height) * CH as usize,
            ui::INK,
        );
        let colour = ui::INK.lerp(ui::TEXT, k);
        for (i, l) in lines.iter().enumerate() {
            let x = (c.width as i32 - l.chars().count() as i32 * CW * scale) / 2;
            big_text(&mut c, x, i as i32 * step, l, colour, scale);
        }
        app.surface.paint_fine(buf, rect, &c);
    }

    /// The open choices, in a box above the right end of `rect`.
    fn draw_choices(&self, app: &App, buf: &mut Buffer, area: Rect, rect: Rect) {
        let t = &app.ctx.theme;
        if !self.choices.is_empty() && self.shown >= self.line_len() {
            let cw = self
                .choices
                .iter()
                .map(|c| c.text.chars().count())
                .max()
                .unwrap_or(4) as u16
                + 6;
            let ch = self.choices.len() as u16 + 2;
            let crect = Rect::new(
                rect.right().saturating_sub(cw + 1).max(area.x),
                rect.y.saturating_sub(ch),
                cw.min(area.width),
                ch,
            );
            let ci = t.frame(buf, crect, "");
            let rows: Vec<Line> = self
                .choices
                .iter()
                .enumerate()
                .map(|(i, c)| t.row(c.text.clone(), i == self.cursor, true))
                .collect();
            Paragraph::new(rows).render(ci, buf);
        }
    }

    /// Paint the frame on screen as the stage of this scene, with the band of the scene's
    /// words, darkened by `dark`, for a window drawn over it (the hero's making). The stage is
    /// lifted if need be so that what stands down to its row `stand` shows above the band,
    /// which never moves. None if the scene shows no frame now.
    pub fn paint_stage(
        &self,
        app: &App,
        buf: &mut Buffer,
        area: Rect,
        stand: Option<i32>,
        dark: f32,
    ) -> Option<Backdrop> {
        let id = self.stage.frame.as_ref()?;
        let frame = app.ctx.art.story.as_ref()?.frame(id)?;
        // A band over figures standing down to row `stand` of the stage lifts it, the sky cut
        // at the top, so they stay clear of the band with a row of air.
        let (zoom, size) = app.surface.cover(area, story::STAGE_H as u32);
        let still = Fit::new(app, area, zoom, size);
        let air = (still.cell.1 + still.zoom - 1) / still.zoom;
        let lift = stand.map_or(0, |y| (y + air - BOX_Y).max(0));
        let (zoom, c, fit) = self.stage_canvas(app, area, frame, lift, |_| BOX_Y + lift, dark);
        app.surface.paint_at(buf, area, zoom, &c);
        // The whole rows from the band's top to the bottom of the screen.
        let top = still
            .cells(0, BOX_Y, story::STAGE_W, story::STAGE_H - BOX_Y)
            .y;
        let band = Rect::new(area.x, top, area.width, area.bottom() - top);
        Some(Backdrop {
            canvas: c,
            fit,
            band,
        })
    }

    /// The frame drawn for `area` with the stage `lift` rows higher than centred, the one
    /// before dissolving out of it, and the stage from `band_y` down darkened by `dark`.
    fn stage_canvas(
        &self,
        app: &App,
        area: Rect,
        frame: &story::Frame,
        lift: i32,
        band_y: impl FnOnce(&Fit) -> i32,
        dark: f32,
    ) -> (u32, Canvas, Fit) {
        let art = &app.ctx.art;
        let still = !app.ctx.settings.effects;
        let (zoom, (w, h)) = app.surface.cover(area, story::STAGE_H as u32);
        let (w, h) = (w.max(1), h.max(1));
        let ms = |since: u64| app.frame.saturating_sub(since) * 1000 / super::FPS;
        let draw = |f: &story::Frame, t: u64| lifted(art, f, (w, h), lift, t, still);
        let mut c = draw(frame, ms(self.since));
        let into = app.frame.saturating_sub(self.since);
        if let Some((id, since)) = &self.before
            && into < DISSOLVE
            && let Some(old) = art.story.as_ref().and_then(|s| s.frame(id))
        {
            let b = draw(old, ms(*since));
            let k = into as f32 / DISSOLVE as f32;
            for (p, q) in c.pixels.iter_mut().zip(&b.pixels) {
                *p = q.lerp(*p, k);
            }
        }
        let mut fit = Fit::new(app, area, zoom, (w, h));
        fit.sy = lifted_top(h, lift);
        // The band, from its top on the stage to the bottom of the screen.
        let top = (fit.sy + band_y(&fit)).max(0) as usize;
        for p in c.pixels.iter_mut().skip(top * c.width) {
            *p = p.lerp(Rgb(0, 0, 0), dark);
        }
        (zoom, c, fit)
    }

    /// A scene's node over its frame: the frame full screen (dissolving in from the one
    /// before), a dark see-through band along the bottom of the stage with the speaker's
    /// face as in any dialogue, their name and the large words, and the caption in the
    /// middle.
    fn draw_stage(&self, app: &App, buf: &mut Buffer, area: Rect, frame: &story::Frame) {
        let art = &app.ctx.art;
        // In a fade the frame is alone: the band, the words and the caption are not there.
        let fading = self.darkness(app).is_some();
        let band = if fading { 0.0 } else { BOX_DARK };
        let (zoom, c, fit) = self.stage_canvas(app, area, frame, 0, |_| BOX_Y, band);
        let speaking = self.line.as_ref().and_then(|(s, _)| s.as_ref());
        app.surface.paint_at(buf, area, zoom, &c);
        if fading {
            return;
        }

        // The words: on cells over the band, on a copy of the band at the font's resolution,
        // after the speaker's face at the size it has in any dialogue.
        let mut rect = fit.cells(
            TEXT_X,
            BOX_Y + 2,
            story::STAGE_W - 2 * TEXT_X,
            story::STAGE_H - BOX_Y - 4,
        );
        if let Some(sprite) = speaking.and_then(|sp| sp.sprite.as_ref()) {
            let pw = if area.height >= 30 { 16 } else { 8 };
            if rect.width > pw + 20 {
                let face = super::view::portrait_canvas(
                    art,
                    sprite,
                    &speaking.map(|s| s.recolor.clone()).unwrap_or_default(),
                    ui::PANEL,
                );
                let prect = Rect::new(rect.x, rect.y, pw, rect.height.min(pw / 2));
                app.surface.paint_fit(buf, prect, &face);
                rect = Rect::new(rect.x + pw + 3, rect.y, rect.width - pw - 3, rect.height);
            }
        }
        if self.line.is_some() && !rect.is_empty() {
            let mut t = fit.backdrop(&c, rect);
            let mut y = 1;
            if let Some(sp) = speaking {
                big_text(&mut t, 0, y, &sp.name, ui::LEMON, 1);
                y += CH + CH / 2;
            }
            let cols = (t.width as i32 / CW) as usize;
            let rows = ((t.height as i32 - y) / CH).max(0) as usize;
            // Steps as wide as the band, at the size their lines will have, clear of the mark.
            let fill = if rows >= 2 * PAGE_LINES {
                cols.saturating_sub(2) / 2
            } else {
                cols.saturating_sub(2)
            };
            self.cols.set(fill);
            let line = self.step_text(fill);
            let (scale, lines) = stage_words(&line, self.shown, cols, rows);
            for (k, l) in lines.iter().enumerate() {
                big_text(
                    &mut t,
                    0,
                    y + k as i32 * scale * CH,
                    l,
                    self.stage.ink(),
                    scale,
                );
            }
            let more = self.shown >= self.line_len()
                && self.choices.is_empty()
                && (app.frame / 12).is_multiple_of(2);
            if more {
                let (x, y) = (t.width as i32 - 2 * CW, t.height as i32 - CH - CH / 2);
                for r in 0..CW {
                    t.fill_rect(x + r, y + r, 2 * (CW - r), 1, ui::LEMON);
                }
            }
            app.surface.paint_fine(buf, rect, &t);
        }
        if let Some(text) = &self.stage.caption {
            let scale = 3;
            let tw = text.chars().count() as i32 * CW * scale;
            let rect = fit.cells(0, CAPTION_Y, story::STAGE_W, CAPTION_H);
            if !rect.is_empty() {
                let mut t = fit.backdrop(&c, rect);
                let x = (t.width as i32 - tw) / 2;
                let y = (t.height as i32 - CH * scale) / 2;
                big_text(&mut t, x + scale, y + scale, text, ui::INK, scale);
                big_text(&mut t, x, y, text, ui::TEXT, scale);
                app.surface.paint_fine(buf, rect, &t);
            }
        }
        let band = fit.cells(0, BOX_Y, story::STAGE_W, story::STAGE_H - BOX_Y);
        self.draw_choices(app, buf, area, band);
    }
}

/// A story frame painted on screen as a scene's stage, to write on.
pub struct Backdrop {
    canvas: Canvas,
    fit: Fit,
    band: Rect,
}

impl Backdrop {
    /// The whole rows of cells of the band along the bottom of the screen.
    pub fn band(&self) -> Rect {
        self.band
    }

    /// What the stage shows under the cells of `rect`, at the font's resolution, to draw
    /// words on and paint with `paint_fine`.
    pub fn under(&self, rect: Rect) -> Canvas {
        self.fit.backdrop(&self.canvas, rect)
    }
}

/// Ticks a new frame takes to dissolve in from the one before.
const DISSOLVE: u64 = 15;
/// The band under the words: from this row of the stage down, darkened this much.
const BOX_Y: i32 = 160;
const BOX_DARK: f32 = 0.62;
/// The words, and the speaker's face before them, keep this far in from the stage's sides,
/// so they are seen on every screen.
const TEXT_X: i32 = 64;
/// The caption's band on the stage.
const CAPTION_Y: i32 = 80;
const CAPTION_H: i32 = 48;

/// `frame` on a canvas of `w` x `h` with the stage `lift` rows higher than centred: drawn
/// on a canvas taller by twice that and cut at the top. Below the stage, if it shows, the
/// colour of its last row on average goes on down.
fn lifted(
    art: &Art,
    frame: &story::Frame,
    (w, h): (i32, i32),
    lift: i32,
    t: u64,
    still: bool,
) -> Canvas {
    let (w, h, cut) = (w as usize, h as usize, 2 * lift.max(0) as usize);
    let mut c = Canvas::new(w, h + cut, ui::INK);
    frame.draw(art, &mut c, t, still);
    c.pixels.drain(..cut * w);
    c.height = h;
    let end = lifted_top(h as i32, lift) + story::STAGE_H;
    if lift > 0 && end > 0 && (end as usize) < h {
        let end = end as usize;
        let last = &c.pixels[(end - 1) * w..end * w];
        let sum = last.iter().fold([0usize; 3], |[r, g, b], p| {
            [
                r + usize::from(p.0),
                g + usize::from(p.1),
                b + usize::from(p.2),
            ]
        });
        let [r, g, b] = sum.map(|v| (v / w) as u8);
        c.pixels[end * w..].fill(Rgb(r, g, b));
    }
    c
}

/// The stage's top row on a canvas `h` tall drawn by `lifted` (as `Frame::draw` centres it).
fn lifted_top(h: i32, lift: i32) -> i32 {
    let cut = 2 * lift.max(0);
    (h + cut - story::STAGE_H) / 2 - cut
}

/// Where the stage lies on the screen, for a canvas painted over `area` at `zoom`, centred:
/// the stage's top left on the canvas, and the canvas's top left in device pixels from the
/// area's.
struct Fit {
    zoom: i32,
    sx: i32,
    sy: i32,
    ox: i32,
    oy: i32,
    cell: (i32, i32),
    area: Rect,
}

impl Fit {
    fn new(app: &App, area: Rect, zoom: u32, (w, h): (i32, i32)) -> Fit {
        let (cw, ch) = app.surface.cell();
        let (cw, ch) = (cw as i32, ch as i32);
        let zoom = zoom as i32;
        Fit {
            zoom,
            sx: (w - story::STAGE_W) / 2,
            sy: lifted_top(h, 0),
            ox: (i32::from(area.width) * cw - w * zoom) / 2,
            oy: (i32::from(area.height) * ch - h * zoom) / 2,
            cell: (cw, ch),
            area,
        }
    }

    /// The whole cells inside a rectangle of the stage, cut to the screen.
    fn cells(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        let (cw, ch) = self.cell;
        let px = |v: i32, o: i32, s: i32| o + (s + v) * self.zoom;
        let (x0, y0) = (px(x, self.ox, self.sx), px(y, self.oy, self.sy));
        let (x1, y1) = (px(x + w, self.ox, self.sx), px(y + h, self.oy, self.sy));
        let c0 = (x0.div_euclid(cw) + i32::from(x0.rem_euclid(cw) > 0)).max(0);
        let r0 = (y0.div_euclid(ch) + i32::from(y0.rem_euclid(ch) > 0)).max(0);
        let c1 = x1.div_euclid(cw).min(i32::from(self.area.width));
        let r1 = y1.div_euclid(ch).min(i32::from(self.area.height));
        if c1 <= c0 || r1 <= r0 {
            return Rect::new(self.area.x, self.area.y, 0, 0);
        }
        Rect::new(
            self.area.x + c0 as u16,
            self.area.y + r0 as u16,
            (c1 - c0) as u16,
            (r1 - r0) as u16,
        )
    }

    /// What the painted canvas shows under the cells of `rect`, at the font's resolution
    /// (`paint_fine`): words drawn on it sit on the picture as if on the band itself.
    fn backdrop(&self, c: &Canvas, rect: Rect) -> Canvas {
        let (cw, ch) = self.cell;
        let fine = (cw / CW).max(1);
        let (w, h) = (i32::from(rect.width) * CW, i32::from(rect.height) * CH);
        let mut t = Canvas::new(w as usize, h as usize, ui::INK);
        let x0 = i32::from(rect.x - self.area.x) * cw - self.ox;
        let y0 = i32::from(rect.y - self.area.y) * ch - self.oy;
        for y in 0..h {
            let ay = ((y0 + y * fine) / self.zoom).clamp(0, c.height as i32 - 1) as usize;
            for x in 0..w {
                let ax = ((x0 + x * fine) / self.zoom).clamp(0, c.width as i32 - 1) as usize;
                t.pixels[(y * w + x) as usize] = c.get(ax, ay);
            }
        }
        t
    }
}

/// The fewest characters a line of the box holds at twice the size (with fewer the words are
/// plain text), and a line until the box is drawn and its lines fill it; lines in one step,
/// few enough to read at a glance.
pub const PAGE_CHARS: usize = 36;
pub const PAGE_LINES: usize = 3;
const CW: i32 = crate::render::png::CW as i32;
const CH: i32 = crate::render::png::CH as i32;

/// The words of a scene's page, `shown` characters of it so far, in a box `cols` characters
/// wide and `rows` lines tall at the font's size: the page's own lines at twice the size if
/// they fit, else the words wrapped again to the width at twice the size, else at the font's
/// size. A narrow screen (100x30) so never cuts a word at the right edge. The scale, and the
/// lines with as many letters as are shown.
pub fn stage_words(page: &str, shown: usize, cols: usize, rows: usize) -> (i32, Vec<String>) {
    let own: Vec<String> = page.split('\n').map(String::from).collect();
    let fits = |lines: &[String], k: usize| {
        lines.len() * k <= rows && lines.iter().all(|l| l.chars().count() * k <= cols)
    };
    let words = page.split_whitespace().collect::<Vec<_>>().join(" ");
    let (scale, lines) = if fits(&own, 2) {
        (2, own)
    } else {
        let again = super::kit::wrap(&words, cols / 2);
        if fits(&again, 2) {
            (2, again)
        } else {
            (1, super::kit::wrap(&words, cols))
        }
    };
    // As many letters as the typing has reached, whatever the lines' breaks.
    let mut left = page
        .chars()
        .take(shown)
        .filter(|c| !c.is_whitespace())
        .count();
    let mut out = Vec::new();
    for l in lines {
        if left == 0 {
            break;
        }
        let mut cut = String::new();
        for c in l.chars() {
            if !c.is_whitespace() {
                if left == 0 {
                    break;
                }
                left -= 1;
            }
            cut.push(c);
        }
        out.push(cut);
    }
    (scale, out)
}

/// A line of dialogue in steps of at most `PAGE_LINES` lines of `cols` characters, broken
/// between words (a word longer than a line is cut). Lines are joined with `\n`.
pub fn pages(text: &str, cols: usize) -> Vec<String> {
    let cols = cols.max(1);
    let mut lines: Vec<String> = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let mut word = word.to_string();
            while word.chars().count() > cols {
                if !cur.is_empty() {
                    lines.push(std::mem::take(&mut cur));
                }
                let head: String = word.chars().take(cols).collect();
                word = word.chars().skip(cols).collect();
                lines.push(head);
            }
            let len = cur.chars().count();
            if len > 0 && len + 1 + word.chars().count() > cols {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(&word);
        }
        if !cur.is_empty() || lines.is_empty() {
            lines.push(cur);
        }
    }
    lines.chunks(PAGE_LINES).map(|c| c.join("\n")).collect()
}
