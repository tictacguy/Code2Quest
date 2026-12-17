import { FONT, GLYPH_H, GLYPH_W } from "../art/font";
import { PALETTE } from "../art/palette";

export const LINE_H = GLYPH_H + 2;
const ADVANCE = GLYPH_W + 1;
const CHARS = Object.keys(FONT);
const INDEX = new Map(CHARS.map((c, i) => [c, i]));
const sheets = new Map<string, HTMLCanvasElement>();

/** One strip of every glyph per colour, built the first time that colour is used. */
function sheet(color: string): HTMLCanvasElement {
  let canvas = sheets.get(color);
  if (!canvas) {
    canvas = document.createElement("canvas");
    canvas.width = CHARS.length * GLYPH_W;
    canvas.height = GLYPH_H;
    const ctx = canvas.getContext("2d")!;
    ctx.fillStyle = color;
    CHARS.forEach((ch, i) => {
      FONT[ch].forEach((row, y) => {
        for (let x = 0; x < row.length; x++) if (row[x] === "#") ctx.fillRect(i * GLYPH_W + x, y, 1, 1);
      });
    });
    sheets.set(color, canvas);
  }
  return canvas;
}

export function normalize(text: string): string {
  return text.toUpperCase().replace(/[^\n]/g, (c) => (INDEX.has(c) ? c : "?"));
}

export function textWidth(text: string, scale = 1): number {
  const longest = Math.max(...normalize(text).split("\n").map((l) => l.length));
  return Math.max(0, longest * ADVANCE - 1) * scale;
}

export interface TextOptions {
  color?: string;
  align?: "left" | "center" | "right";
  scale?: number;
  shadow?: boolean;
}

export function drawText(ctx: CanvasRenderingContext2D, text: string, x: number, y: number, opts: TextOptions = {}): void {
  const { color = PALETTE[5], align = "left", scale = 1, shadow = false } = opts;
  if (shadow) drawText(ctx, text, x + scale, y + scale, { ...opts, color: PALETTE[0], shadow: false });
  const img = sheet(color);
  normalize(text)
    .split("\n")
    .forEach((line, row) => {
      const w = textWidth(line, scale);
      let cx = Math.round(align === "center" ? x - w / 2 : align === "right" ? x - w : x);
      const cy = Math.round(y + row * LINE_H * scale);
      for (const ch of line) {
        const i = INDEX.get(ch);
        if (i !== undefined && ch !== " ") {
          ctx.drawImage(img, i * GLYPH_W, 0, GLYPH_W, GLYPH_H, cx, cy, GLYPH_W * scale, GLYPH_H * scale);
        }
        cx += ADVANCE * scale;
      }
    });
}

/** Breaks text into lines of at most `width` pixels, on spaces where possible. */
export function wrap(text: string, width: number): string[] {
  const max = Math.max(1, Math.floor((width + 1) / ADVANCE));
  const lines: string[] = [];
  for (const paragraph of text.split("\n")) {
    let line = "";
    for (let word of paragraph.split(" ")) {
      while (word.length > max) {
        if (line) lines.push(line);
        lines.push(word.slice(0, max));
        word = word.slice(max);
        line = "";
      }
      const next = line ? `${line} ${word}` : word;
      if (next.length > max) {
        lines.push(line);
        line = word;
      } else {
        line = next;
      }
    }
    lines.push(line);
  }
  return lines;
}
