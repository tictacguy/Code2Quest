import { describe, expect, it } from "vitest";
import { FONT, GLYPH_H, GLYPH_W } from "./font";
import { PALETTE } from "./palette";
import { SPRITES } from "./sprites";

const SIZES: Record<string, [number, number]> = {};
const add = (names: string[], w: number, h: number) => names.forEach((n) => (SIZES[n] = [w, h]));

const TILES = ["floor_0", "floor_1", "wall_face", "wall_top", "path", "grass_0", "grass_1"];
add(["hero_0", "hero_1", "mite_0", "mite_1", "looper_0", "looper_1", "knot_0", "knot_1"], 16, 16);
add(["boss_0", "boss_1"], 32, 32);
add(TILES, 16, 16);
add(
  [
    "stairs", "chest", "chest_open", "potion", "spark_pickup", "tree", "rock",
    "campfire_0", "campfire_1", "campfire_2", "ledger", "anvil", "gate", "tent", "sign",
    "slash_0", "slash_1",
  ],
  16,
  16,
);
add(["heart", "heart_empty", "spark", "flask", "cursor"], 8, 8);

describe("sprites", () => {
  it("has every required sprite at its size", () => {
    for (const [name, [w, h]] of Object.entries(SIZES)) {
      const rows = SPRITES[name];
      expect(rows, name).toBeDefined();
      expect(rows.length, `${name} height`).toBe(h);
      for (const row of rows) expect(row.length, `${name} width`).toBe(w);
    }
  });

  it("uses only transparency and palette indices", () => {
    expect(PALETTE.length).toBe(16);
    for (const [name, rows] of Object.entries(SPRITES)) {
      const width = rows[0].length;
      for (const row of rows) {
        expect(row.length, `${name} rows have equal width`).toBe(width);
        expect(row, name).toMatch(/^[.0-9a-f]+$/);
      }
    }
  });

  it("keeps tiles opaque", () => {
    for (const name of TILES) for (const row of SPRITES[name]) expect(row, name).not.toContain(".");
  });

  it("does not leave other sprites fully transparent", () => {
    for (const [name, rows] of Object.entries(SPRITES)) expect(rows.join(""), name).toMatch(/[0-9a-f]/);
  });
});

describe("font", () => {
  const REQUIRED = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,:;!?'\"-+/()[]_%#*<>=&@^|";

  it("has every required glyph", () => {
    for (const ch of REQUIRED) expect(FONT[ch], JSON.stringify(ch)).toBeDefined();
  });

  it("draws every glyph on a 5x7 grid", () => {
    expect([GLYPH_W, GLYPH_H]).toEqual([5, 7]);
    for (const [ch, rows] of Object.entries(FONT)) {
      expect(rows.length, ch).toBe(GLYPH_H);
      for (const row of rows) expect(row, ch).toMatch(/^[.#]{5}$/);
    }
  });

  it("has no lowercase glyphs", () => {
    for (const ch of Object.keys(FONT)) expect(ch).toBe(ch.toUpperCase());
  });
});
