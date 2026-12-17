import { describe, expect, it } from "vitest";
import { audio, type Sfx } from "./audio";
import { midiToNote, noteToMidi, parseChannel, parseTrack, STEPS_PER_BAR, TRACKS, type TrackName } from "./music";

describe("note parsing", () => {
  it("converts note names to MIDI and back", () => {
    expect(noteToMidi("C4")).toBe(60);
    expect(noteToMidi("A4")).toBe(69);
    expect(noteToMidi("Bb2")).toBe(46);
    expect(noteToMidi("F#3")).toBe(54);
    expect(midiToNote(61)).toBe("C#4");
    expect(() => noteToMidi("H2")).toThrow();
  });

  it("handles holds, rests and bar lines", () => {
    const { steps, events } = parseChannel("C4 - - . | E4 - . -", false);
    expect(steps).toBe(8);
    expect(events).toEqual([
      { step: 0, length: 3, midi: 60 },
      { step: 4, length: 2, midi: 64 },
    ]);
  });

  it("rejects unknown drum tokens", () => {
    expect(() => parseChannel("k s h x", true)).toThrow();
  });
});

describe("tracks", () => {
  const names = Object.keys(TRACKS) as TrackName[];

  it("has the four tracks the game uses", () => {
    expect(names.sort()).toEqual(["boss", "camp", "title", "vault"]);
  });

  for (const name of names) {
    it(`${name} parses into whole bars with all channels the same length`, () => {
      const track = parseTrack(TRACKS[name]);
      expect(track.channels.length).toBeGreaterThanOrEqual(3);
      expect(track.steps % STEPS_PER_BAR).toBe(0);
      const bars = track.steps / STEPS_PER_BAR;
      expect(bars).toBeGreaterThanOrEqual(8);
      expect(bars).toBeLessThanOrEqual(16);
      for (const ch of track.channels) {
        expect(ch.steps).toBe(track.steps);
        expect(ch.events.length).toBeGreaterThan(0);
        for (const ev of ch.events) {
          expect(ev.step + ev.length).toBeLessThanOrEqual(track.steps);
          if (ev.midi !== undefined) {
            // E1 to C7: audible on small speakers, never shrill.
            expect(ev.midi).toBeGreaterThanOrEqual(28);
            expect(ev.midi).toBeLessThanOrEqual(96);
          }
        }
      }
    });
  }
});

describe("audio without Web Audio", () => {
  it("never throws", () => {
    const all: Sfx[] = [
      "step", "hit", "hurt", "kill", "pickup", "stairs", "select", "confirm",
      "deny", "potion", "boss", "levelup", "death", "victory", "chest",
    ];
    expect(() => {
      audio.music("camp");
      audio.unlock();
      for (const s of all) audio.sfx(s);
      audio.music("vault");
      audio.music("vault");
      audio.setMuted(true);
      audio.setVolume(0.3);
      audio.setVolume(Number.NaN);
      audio.music(null);
      audio.setMuted(false);
    }).not.toThrow();
    expect(audio.muted).toBe(false);
  });
});
