// Code2Quest's music, written for this project, plus the parser that turns it into note events.
// Pure data and functions: no Web Audio here, so it can be tested in node.
//
// Notation, one token per step (a step is an eighth note, 8 steps to a 4/4 bar):
//   C4, F#3, Bb2   play a note (C4 = middle C, MIDI 60)
//   -              hold the previous note one more step
//   .              silence
//   k s h          drum channels only: kick, snare, hi-hat
//   |              bar line, ignored (just for reading)

export type TrackName = "title" | "camp" | "vault" | "boss";
export type Wave = "pulse12" | "pulse25" | "square" | "triangle" | "noise";
export type Drum = "k" | "s" | "h";

export interface Envelope {
  attack: number; // seconds
  decay: number; // seconds to fall to sustain
  sustain: number; // 0..1 of the peak
  release: number; // seconds after the note ends
}

export interface ChannelDef {
  wave: Wave;
  volume: number;
  envelope: Envelope;
  notes: string;
}

export interface TrackDef {
  bpm: number;
  channels: ChannelDef[];
}

export interface NoteEvent {
  step: number;
  length: number; // in steps
  midi?: number;
  drum?: Drum;
}

export interface ParsedChannel {
  wave: Wave;
  volume: number;
  envelope: Envelope;
  steps: number;
  events: NoteEvent[];
}

export interface ParsedTrack {
  bpm: number;
  stepSeconds: number;
  steps: number;
  channels: ParsedChannel[];
}

export const STEPS_PER_BEAT = 2;
export const STEPS_PER_BAR = 8;

const PITCH: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };
const NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const NOTE_RE = /^([A-G])(#|b)?(-?\d)$/;

export function noteToMidi(token: string): number {
  const m = NOTE_RE.exec(token);
  if (!m) throw new Error(`Not a note: "${token}"`);
  const accidental = m[2] === "#" ? 1 : m[2] === "b" ? -1 : 0;
  return (Number(m[3]) + 1) * 12 + PITCH[m[1]] + accidental;
}

export function midiToNote(midi: number): string {
  return `${NAMES[midi % 12]}${Math.floor(midi / 12) - 1}`;
}

export function midiToFreq(midi: number): number {
  return 440 * 2 ** ((midi - 69) / 12);
}

export function parseChannel(source: string, drums: boolean): { steps: number; events: NoteEvent[] } {
  const events: NoteEvent[] = [];
  let step = 0;
  let current: NoteEvent | null = null;
  for (const token of source.split(/\s+/)) {
    if (token === "" || token === "|") continue;
    if (token === "-") {
      if (current) current.length += 1;
    } else if (token === ".") {
      current = null;
    } else if (drums) {
      if (token !== "k" && token !== "s" && token !== "h") throw new Error(`Not a drum: "${token}"`);
      current = { step, length: 1, drum: token };
      events.push(current);
    } else {
      current = { step, length: 1, midi: noteToMidi(token) };
      events.push(current);
    }
    step += 1;
  }
  return { steps: step, events };
}

export function parseTrack(def: TrackDef): ParsedTrack {
  const channels = def.channels.map((c) => ({
    wave: c.wave,
    volume: c.volume,
    envelope: c.envelope,
    ...parseChannel(c.notes, c.wave === "noise"),
  }));
  const steps = Math.max(...channels.map((c) => c.steps));
  return { bpm: def.bpm, stepSeconds: 60 / def.bpm / STEPS_PER_BEAT, steps, channels };
}

// ---- Harmony helpers: bass and accompaniment are generated from the chord progression,
// so they always agree with each other and with the melody written on top.

interface Chord {
  root: number; // pitch class
  third: number; // 3 or 4
}

function chord(name: string): Chord {
  const m = /^([A-G])(#|b)?(m?)$/.exec(name);
  if (!m) throw new Error(`Not a chord: "${name}"`);
  const accidental = m[2] === "#" ? 1 : m[2] === "b" ? -1 : 0;
  return { root: (PITCH[m[1]] + accidental + 12) % 12, third: m[3] ? 3 : 4 };
}

/** Lowest MIDI note with this pitch class at or above `floor`. */
function above(pitchClass: number, floor: number): number {
  return floor + ((pitchClass - floor) % 12 + 12) % 12;
}

/**
 * Builds one bar per chord. `pattern` has 8 entries: "R" bass root, "O" root an octave up,
 * "F" fifth (above the bass root), "1" "3" "5" triad tones in the accompaniment register,
 * "8" the triad root an octave up, "L" the fifth an octave below the triad root,
 * "-" hold, "." rest.
 */
function voice(progression: string[], pattern: string, bassFloor = 40, triadFloor = 55): string {
  const slots = pattern.split(" ");
  if (slots.length !== STEPS_PER_BAR) throw new Error(`Pattern needs ${STEPS_PER_BAR} slots: "${pattern}"`);
  return progression
    .map((name) => {
      const c = chord(name);
      const bass = above(c.root, bassFloor);
      const root = above(c.root, triadFloor);
      const notes: Record<string, number> = {
        R: bass,
        O: bass + 12,
        F: bass + 7,
        "1": root,
        "3": root + c.third,
        "5": root + 7,
        "8": root + 12,
        L: root - 5,
      };
      return slots.map((s) => (s in notes ? midiToNote(notes[s]) : s)).join(" ");
    })
    .join(" | ");
}

const bars = (...b: string[]) => b.join(" | ");
const repeat = (bar: string, times: number) => Array.from({ length: times }, () => bar).join(" | ");

const LEAD: Envelope = { attack: 0.005, decay: 0.12, sustain: 0.55, release: 0.06 };
const PLUCK: Envelope = { attack: 0.003, decay: 0.09, sustain: 0.25, release: 0.04 };
const BASS: Envelope = { attack: 0.004, decay: 0.05, sustain: 0.85, release: 0.03 };
const DRUM: Envelope = { attack: 0, decay: 0, sustain: 1, release: 0 };

// ---- Title: C major, 112 BPM. C G Am F C G F G. Bright and welcoming, bouncing octave bass.
const TITLE_PROG = ["C", "G", "Am", "F", "C", "G", "F", "G"];
const title: TrackDef = {
  bpm: 112,
  channels: [
    {
      wave: "pulse25",
      volume: 0.12,
      envelope: LEAD,
      notes: bars(
        "G4 - C5 - E5 - D5 C5",
        "D5 - - - B4 - G4 -",
        "C5 - - B4 A4 - E5 -",
        "F5 - E5 - C5 - A4 -",
        "G4 - C5 - E5 - G5 -",
        "F5 - - E5 D5 - B4 -",
        "A4 - C5 - F5 - E5 -",
        "D5 - - - - - . .",
      ),
    },
    { wave: "pulse12", volume: 0.05, envelope: PLUCK, notes: voice(TITLE_PROG, "1 3 5 3 1 3 5 3") },
    { wave: "triangle", volume: 0.17, envelope: BASS, notes: voice(TITLE_PROG, "R . O . R . O .") },
    {
      wave: "noise",
      volume: 0.1,
      envelope: DRUM,
      notes: bars(repeat("k . h . s . h .", 3), "k . h k s . h h", repeat("k . h . s . h .", 3), "k . h k s . s s"),
    },
  ],
};

// ---- Camp: F major, 84 BPM, 16 bars. F Am Bb F Dm Bb Gm C, twice with a new melody.
// Slow broken chords and a soft pulse, like sitting by a fire.
const CAMP_PROG = ["F", "Am", "Bb", "F", "Dm", "Bb", "Gm", "C"];
const camp: TrackDef = {
  bpm: 84,
  channels: [
    {
      wave: "pulse25",
      volume: 0.1,
      envelope: LEAD,
      notes: bars(
        "A4 - - C5 - - A4 G4",
        "E5 - - D5 C5 - - -",
        "D5 - - C5 Bb4 - D5 -",
        "C5 - - - - - . .",
        "A4 - - F4 A4 - D5 -",
        "D5 - C5 - Bb4 - F4 -",
        "G4 - Bb4 - D5 - - C5",
        "E5 - D5 - C5 - Bb4 -",
        "C5 - - A4 F4 - A4 -",
        "C5 - - - E5 - - -",
        "F5 - - D5 - - C5 -",
        "A4 - - - - - . .",
        "F4 - A4 - D5 - - E5",
        "F5 - - - D5 - Bb4 -",
        "D5 - - C5 Bb4 - G4 -",
        "C5 - - - E4 - G4 -",
      ),
    },
    { wave: "pulse12", volume: 0.045, envelope: PLUCK, notes: voice([...CAMP_PROG, ...CAMP_PROG], "1 - 3 - 5 - 3 -", 40, 53) },
    { wave: "triangle", volume: 0.15, envelope: BASS, notes: voice([...CAMP_PROG, ...CAMP_PROG], "R - - - F - - -", 41) },
    { wave: "noise", volume: 0.05, envelope: DRUM, notes: repeat("k . h . . . h .", 16) },
  ],
};

// ---- Vault: D minor, 96 BPM, 16 bars. Dm Dm Bb A Dm Gm Bb A, then Dm Dm Gm A Bb Gm A A.
// A sparse melody over a heartbeat bass; A major (with C#) gives the harmonic-minor pull.
const VAULT_PROG = ["Dm", "Dm", "Bb", "A", "Dm", "Gm", "Bb", "A", "Dm", "Dm", "Gm", "A", "Bb", "Gm", "A", "A"];
const vault: TrackDef = {
  bpm: 96,
  channels: [
    {
      wave: "pulse25",
      volume: 0.09,
      envelope: LEAD,
      notes: bars(
        "D5 - - - . . E5 F5",
        "A5 - - - G5 - F5 E5",
        "F5 - - - D5 - - .",
        "C#5 - - - E5 - - .",
        "D5 - - - . . A4 -",
        "Bb4 - - - D5 - G5 -",
        "F5 - - - D5 - Bb4 -",
        "C#5 - - - - - . .",
        "F5 - - - E5 - D5 -",
        "A4 - - - - - . .",
        "Bb4 - - - D5 - - .",
        "E5 - - - C#5 - A4 -",
        "D5 - - - F5 - - .",
        "G5 - - - F5 - D5 -",
        "E5 - - - - - C#5 -",
        "A4 - - - - - . .",
      ),
    },
    { wave: "pulse12", volume: 0.04, envelope: PLUCK, notes: voice(VAULT_PROG, "L . 1 . 3 . 1 .") },
    { wave: "triangle", volume: 0.17, envelope: BASS, notes: voice(VAULT_PROG, "R - - R . . O .", 38) },
    {
      wave: "noise",
      volume: 0.07,
      envelope: DRUM,
      notes: repeat(bars("k . . . . . h .", "k . . k . . h .", "k . . . . . h .", "k . . k . . s ."), 4),
    },
  ],
};

// ---- Boss: E minor, 144 BPM, 16 bars. Em C D B twice, then Em C D B Am C B B.
// Driving octave bass and a busy arpeggio; B major (D#) keeps pulling back to Em.
const BOSS_PROG = ["Em", "C", "D", "B", "Em", "C", "Am", "B", "Em", "C", "D", "B", "Am", "C", "B", "B"];
const boss: TrackDef = {
  bpm: 144,
  channels: [
    {
      wave: "square",
      volume: 0.085,
      envelope: LEAD,
      notes: bars(
        "E5 - - B4 E5 - G5 -",
        "G5 - E5 - C5 - E5 -",
        "F#5 - - D5 A4 - D5 -",
        "D#5 - - - F#5 - B5 -",
        "G5 - F#5 - E5 - B4 -",
        "C5 - E5 - G5 - E5 -",
        "A5 - G5 - E5 - C5 -",
        "B4 - D#5 - F#5 - D#5 -",
        "B5 - - G5 E5 - B4 -",
        "C5 - E5 - G5 - - E5",
        "F#5 - - A5 - F#5 D5 -",
        "D#5 - - B4 F#5 - - -",
        "E5 - - - C5 - A4 -",
        "G5 - - - E5 - C5 -",
        "F#5 - - - D#5 - B4 -",
        "D#5 - F#5 - A5 - B5 -",
      ),
    },
    { wave: "pulse25", volume: 0.04, envelope: PLUCK, notes: voice(BOSS_PROG, "1 3 5 3 8 5 3 5") },
    { wave: "triangle", volume: 0.18, envelope: BASS, notes: voice(BOSS_PROG, "R O R O R O R O") },
    {
      wave: "noise",
      volume: 0.1,
      envelope: DRUM,
      notes: repeat(bars("k h s h k k s h", "k h s h k k s h", "k h s h k k s h", "k h s h k s s s"), 4),
    },
  ],
};

export const TRACKS: Record<TrackName, TrackDef> = { title, camp, vault, boss };
