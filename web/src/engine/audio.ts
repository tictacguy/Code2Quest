// All sound is synthesised with Web Audio: no files to load. Every entry point is safe to call
// when Web Audio is missing (tests, old browsers): it simply stays silent.

import { midiToFreq, parseTrack, TRACKS, type Envelope, type ParsedTrack, type TrackName, type Wave } from "./music";

export type Sfx =
  | "step"
  | "hit"
  | "hurt"
  | "kill"
  | "pickup"
  | "stairs"
  | "select"
  | "confirm"
  | "deny"
  | "potion"
  | "boss"
  | "levelup"
  | "death"
  | "victory"
  | "chest";
export type Track = TrackName;

// ---- Sound effects as data: each effect is one or more voices started together.

interface Voice {
  wave: Wave;
  freq: number; // Hz; for noise, the filter frequency
  to?: number; // slide to this frequency by the end
  dur: number; // seconds
  vol: number;
  delay?: number;
  arp?: number[]; // semitone offsets, one every `rate` seconds
  rate?: number;
  filter?: BiquadFilterType; // noise only
}

const SFX: Record<Sfx, Voice[]> = {
  step: [{ wave: "noise", freq: 900, filter: "bandpass", dur: 0.035, vol: 0.05 }],
  select: [{ wave: "pulse25", freq: 1320, dur: 0.035, vol: 0.1 }],
  confirm: [{ wave: "pulse25", freq: 988, arp: [0, 7], rate: 0.05, dur: 0.11, vol: 0.14 }],
  deny: [
    { wave: "square", freq: 196, to: 165, dur: 0.08, vol: 0.12 },
    { wave: "square", freq: 165, to: 139, dur: 0.1, vol: 0.12, delay: 0.09 },
  ],
  hit: [
    { wave: "square", freq: 520, to: 180, dur: 0.08, vol: 0.16 },
    { wave: "noise", freq: 2400, filter: "bandpass", dur: 0.05, vol: 0.18 },
  ],
  hurt: [
    { wave: "square", freq: 330, to: 110, dur: 0.16, vol: 0.16 },
    { wave: "noise", freq: 1200, filter: "lowpass", dur: 0.1, vol: 0.18 },
  ],
  kill: [
    { wave: "pulse25", freq: 660, to: 90, dur: 0.18, vol: 0.16 },
    { wave: "noise", freq: 1800, to: 300, filter: "lowpass", dur: 0.22, vol: 0.2 },
  ],
  pickup: [{ wave: "pulse25", freq: 880, arp: [0, 4, 7, 12], rate: 0.04, dur: 0.17, vol: 0.13 }],
  chest: [
    { wave: "triangle", freq: 523, arp: [0, 4, 7, 12, 16], rate: 0.05, dur: 0.3, vol: 0.22 },
    { wave: "pulse12", freq: 1047, arp: [0, 4, 7, 12, 16], rate: 0.05, dur: 0.3, vol: 0.06, delay: 0.025 },
  ],
  potion: [
    { wave: "triangle", freq: 330, to: 990, dur: 0.28, vol: 0.2 },
    { wave: "pulse12", freq: 660, arp: [0, 5, 3, 8, 7, 12], rate: 0.045, dur: 0.27, vol: 0.05 },
  ],
  stairs: [{ wave: "triangle", freq: 392, arp: [12, 7, 4, 0, -5], rate: 0.07, dur: 0.38, vol: 0.24 }],
  levelup: [
    { wave: "pulse25", freq: 523, arp: [0, 4, 7, 12, 16, 19, 24], rate: 0.06, dur: 0.48, vol: 0.13 },
    { wave: "triangle", freq: 131, arp: [0, 7, 12], rate: 0.16, dur: 0.48, vol: 0.2 },
  ],
  boss: [
    { wave: "square", freq: 110, to: 55, dur: 0.8, vol: 0.13 },
    { wave: "noise", freq: 400, to: 120, filter: "lowpass", dur: 0.7, vol: 0.25 },
  ],
  death: [
    { wave: "triangle", freq: 440, to: 55, dur: 0.9, vol: 0.24 },
    { wave: "pulse25", freq: 494, arp: [0, -1, -3, -5, -8, -12], rate: 0.12, dur: 0.75, vol: 0.08 },
  ],
  victory: [
    { wave: "pulse25", freq: 523, arp: [0, 4, 7, 12, 7, 12, 16, 24], rate: 0.09, dur: 0.85, vol: 0.13 },
    { wave: "triangle", freq: 131, arp: [0, 7, 12, 7], rate: 0.18, dur: 0.85, vol: 0.2 },
  ],
};

// ---- Levels: SFX sit a little above the music, and the music is kept well back.
const MUSIC_LEVEL = 0.45;
const SFX_LEVEL = 0.9;
const LOOKAHEAD = 0.15; // seconds of music scheduled ahead of the clock
const WAKE_MS = 30;
const FADE = 0.15;

type Ctx = AudioContext;

let ctx: Ctx | null = null;
let master: GainNode | null = null;
let musicBus: GainNode | null = null;
let sfxBus: GainNode | null = null;
let noiseBuffer: AudioBuffer | null = null;
const waves = new Map<Wave, PeriodicWave>();

let muted = false;
let volume = 0.7;
let wanted: Track | null = null;
let unlocked = false;

interface Playback {
  name: Track;
  track: ParsedTrack;
  gain: GainNode;
  step: number;
  nextTime: number;
  timer: ReturnType<typeof setInterval>;
}
let playing: Playback | null = null;

const parsed = new Map<Track, ParsedTrack>();
function getTrack(name: Track): ParsedTrack {
  let t = parsed.get(name);
  if (!t) {
    t = parseTrack(TRACKS[name]);
    parsed.set(name, t);
  }
  return t;
}

function createContext(): Ctx | null {
  const g = globalThis as unknown as { AudioContext?: typeof AudioContext; webkitAudioContext?: typeof AudioContext };
  const Ctor = g.AudioContext ?? g.webkitAudioContext;
  if (!Ctor) return null;
  try {
    const c = new Ctor();
    master = c.createGain();
    master.gain.value = muted ? 0 : volume;
    master.connect(c.destination);
    musicBus = c.createGain();
    musicBus.gain.value = MUSIC_LEVEL;
    musicBus.connect(master);
    sfxBus = c.createGain();
    sfxBus.gain.value = SFX_LEVEL;
    sfxBus.connect(master);
    noiseBuffer = c.createBuffer(1, c.sampleRate, c.sampleRate);
    const data = noiseBuffer.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    waves.set("pulse12", pulseWave(c, 0.125));
    waves.set("pulse25", pulseWave(c, 0.25));
    return c;
  } catch {
    return null;
  }
}

/** Band-limited pulse wave with the given duty cycle, from its Fourier series. */
function pulseWave(c: Ctx, duty: number): PeriodicWave {
  const n = 48;
  const real = new Float32Array(n);
  const imag = new Float32Array(n);
  for (let k = 1; k < n; k++) {
    const amp = (2 / (k * Math.PI)) * Math.sin(k * Math.PI * duty);
    real[k] = amp * Math.cos(k * Math.PI * duty);
    imag[k] = amp * Math.sin(k * Math.PI * duty);
  }
  return c.createPeriodicWave(real, imag);
}

/** An oscillator (or filtered noise) whose frequency is an AudioParam, wired into `out`. */
function source(c: Ctx, wave: Wave, out: AudioNode, filter?: BiquadFilterType): { node: AudioScheduledSourceNode; freq: AudioParam } {
  if (wave === "noise") {
    const src = c.createBufferSource();
    src.buffer = noiseBuffer;
    src.loop = true;
    const f = c.createBiquadFilter();
    f.type = filter ?? "highpass";
    src.connect(f).connect(out);
    return { node: src, freq: f.frequency };
  }
  const osc = c.createOscillator();
  const custom = waves.get(wave);
  if (custom) osc.setPeriodicWave(custom);
  else osc.type = wave as OscillatorType;
  osc.connect(out);
  return { node: osc, freq: osc.frequency };
}

function playVoice(c: Ctx, v: Voice, at: number): void {
  const t = at + (v.delay ?? 0);
  const g = c.createGain();
  g.gain.setValueAtTime(0.0001, t);
  g.gain.linearRampToValueAtTime(v.vol, t + 0.004);
  g.gain.exponentialRampToValueAtTime(0.0001, t + v.dur);
  g.connect(sfxBus!);
  const { node, freq } = source(c, v.wave, g, v.filter);
  freq.setValueAtTime(v.freq, t);
  if (v.arp) {
    const rate = v.rate ?? 0.05;
    v.arp.forEach((semi, i) => freq.setValueAtTime(v.freq * 2 ** (semi / 12), t + i * rate));
  } else if (v.to) {
    freq.exponentialRampToValueAtTime(v.to, t + v.dur);
  }
  node.start(t);
  node.stop(t + v.dur + 0.02);
  node.onended = () => g.disconnect();
}

// ---- Music sequencer

function playNote(c: Ctx, out: AudioNode, ch: ParsedTrack["channels"][number], midi: number, t: number, len: number): void {
  const env: Envelope = ch.envelope;
  const peak = ch.volume;
  const end = t + len * 0.92;
  const g = c.createGain();
  g.gain.setValueAtTime(0.0001, t);
  g.gain.linearRampToValueAtTime(peak, t + Math.max(env.attack, 0.002));
  g.gain.linearRampToValueAtTime(peak * env.sustain + 0.0001, t + env.attack + env.decay);
  g.gain.setValueAtTime(peak * env.sustain + 0.0001, end);
  g.gain.exponentialRampToValueAtTime(0.0001, end + env.release + 0.01);
  g.connect(out);
  const { node, freq } = source(c, ch.wave, g);
  freq.setValueAtTime(midiToFreq(midi), t);
  node.start(t);
  node.stop(end + env.release + 0.03);
  node.onended = () => g.disconnect();
}

function playDrum(c: Ctx, out: AudioNode, volume: number, drum: string, t: number): void {
  const g = c.createGain();
  g.connect(out);
  if (drum === "k") {
    // A short pitch drop on a triangle reads as a kick on a chip.
    const { node, freq } = source(c, "triangle", g);
    freq.setValueAtTime(160, t);
    freq.exponentialRampToValueAtTime(42, t + 0.11);
    g.gain.setValueAtTime(volume * 2.2, t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + 0.14);
    node.start(t);
    node.stop(t + 0.16);
    node.onended = () => g.disconnect();
    return;
  }
  const snare = drum === "s";
  const { node, freq } = source(c, "noise", g, snare ? "bandpass" : "highpass");
  freq.setValueAtTime(snare ? 1800 : 7000, t);
  const dur = snare ? 0.13 : 0.035;
  g.gain.setValueAtTime(volume * (snare ? 1.3 : 0.6), t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  node.start(t);
  node.stop(t + dur + 0.02);
  node.onended = () => g.disconnect();
}

function scheduleAhead(p: Playback): void {
  const c = ctx!;
  // If the page was throttled and we fell behind, skip ahead instead of firing a burst of notes.
  if (p.nextTime < c.currentTime) p.nextTime = c.currentTime + 0.05;
  const { track } = p;
  while (p.nextTime < c.currentTime + LOOKAHEAD) {
    for (const ch of track.channels) {
      for (const ev of ch.events) {
        if (ev.step !== p.step) continue;
        if (ev.drum) playDrum(c, p.gain, ch.volume, ev.drum, p.nextTime);
        else if (ev.midi !== undefined) playNote(c, p.gain, ch, ev.midi, p.nextTime, ev.length * track.stepSeconds);
      }
    }
    p.nextTime += track.stepSeconds;
    p.step = (p.step + 1) % track.steps;
  }
}

function startTrack(name: Track): void {
  if (!ctx || !musicBus) return;
  const track = getTrack(name);
  const gain = ctx.createGain();
  gain.gain.setValueAtTime(0.0001, ctx.currentTime);
  gain.gain.exponentialRampToValueAtTime(1, ctx.currentTime + FADE);
  gain.connect(musicBus);
  const p: Playback = { name, track, gain, step: 0, nextTime: ctx.currentTime + 0.06, timer: 0 as unknown as ReturnType<typeof setInterval> };
  p.timer = setInterval(() => scheduleAhead(p), WAKE_MS);
  playing = p;
  scheduleAhead(p);
}

function stopTrack(): void {
  const p = playing;
  playing = null;
  if (!p || !ctx) return;
  clearInterval(p.timer);
  const now = ctx.currentTime;
  p.gain.gain.cancelScheduledValues(now);
  p.gain.gain.setValueAtTime(Math.max(p.gain.gain.value, 0.0001), now);
  p.gain.gain.exponentialRampToValueAtTime(0.0001, now + FADE);
  // Notes already queued keep playing into a silent gain, then the gain is dropped.
  setTimeout(() => p.gain.disconnect(), (FADE + LOOKAHEAD + 1) * 1000);
}

function applyMaster(): void {
  if (!ctx || !master) return;
  const now = ctx.currentTime;
  master.gain.cancelScheduledValues(now);
  master.gain.setValueAtTime(muted ? 0 : volume, now);
}

// Pause the clock while the tab is hidden so the music doesn't stutter on return.
if (typeof document !== "undefined" && typeof document.addEventListener === "function") {
  document.addEventListener("visibilitychange", () => {
    if (!ctx || !unlocked) return;
    if (document.hidden) void ctx.suspend().catch(() => {});
    else void ctx.resume().catch(() => {});
  });
}

export const audio = {
  unlock(): void {
    try {
      if (!ctx) ctx = createContext();
      if (!ctx) return;
      if (ctx.state !== "running") void ctx.resume().catch(() => {});
      if (!unlocked) {
        unlocked = true;
        // A silent one-sample buffer completes the unlock on iOS Safari.
        const b = ctx.createBufferSource();
        b.buffer = ctx.createBuffer(1, 1, ctx.sampleRate);
        b.connect(ctx.destination);
        b.start();
        if (wanted && !playing) startTrack(wanted);
      }
    } catch {
      // Audio is optional; the game works without it.
    }
  },

  sfx(name: Sfx): void {
    if (!ctx || !unlocked || muted || !sfxBus) return;
    try {
      const t = ctx.currentTime + 0.005;
      for (const v of SFX[name]) playVoice(ctx, v, t);
    } catch {
      // ignore
    }
  },

  music(track: Track | null): void {
    wanted = track;
    if (playing?.name === track) return;
    try {
      stopTrack();
      if (track && ctx && unlocked) startTrack(track);
    } catch {
      // ignore
    }
  },

  setMuted(value: boolean): void {
    muted = value;
    applyMaster();
  },

  get muted(): boolean {
    return muted;
  },

  setVolume(v: number): void {
    volume = Math.min(1, Math.max(0, Number.isFinite(v) ? v : 0));
    applyMaster();
  },
};
