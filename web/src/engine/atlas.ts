import { PALETTE } from "../art/palette";
import { SPRITES } from "../art/sprites";

interface Sprite {
  w: number;
  h: number;
  normal: HTMLCanvasElement;
  flipped: HTMLCanvasElement;
  white: HTMLCanvasElement; // solid silhouette, for the hit flash
}

const cache = new Map<string, Sprite>();

function paint(rows: string[], flip: boolean, solid: string | null): HTMLCanvasElement {
  const h = rows.length;
  const w = rows[0]?.length ?? 0;
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d")!;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const c = rows[y][x];
      if (c === ".") continue;
      ctx.fillStyle = solid ?? PALETTE[parseInt(c, 16)];
      ctx.fillRect(flip ? w - 1 - x : x, y, 1, 1);
    }
  }
  return canvas;
}

function sprite(name: string): Sprite | null {
  let s = cache.get(name);
  if (!s) {
    const rows = SPRITES[name];
    if (!rows) return null;
    s = {
      w: rows[0].length,
      h: rows.length,
      normal: paint(rows, false, null),
      flipped: paint(rows, true, null),
      white: paint(rows, false, PALETTE[5]),
    };
    cache.set(name, s);
  }
  return s;
}

export function spriteSize(name: string): { w: number; h: number } {
  const s = sprite(name);
  return s ? { w: s.w, h: s.h } : { w: 0, h: 0 };
}

export function drawSprite(
  ctx: CanvasRenderingContext2D,
  name: string,
  x: number,
  y: number,
  opts: { flip?: boolean; flash?: boolean; scale?: number } = {},
): void {
  const s = sprite(name);
  if (!s) return;
  const img = opts.flash ? s.white : opts.flip ? s.flipped : s.normal;
  const k = opts.scale ?? 1;
  ctx.drawImage(img, Math.round(x), Math.round(y), s.w * k, s.h * k);
}
