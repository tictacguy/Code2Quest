import { PALETTE } from "../art/palette";
import { drawSprite } from "./atlas";
import type { Action } from "./input";
import { audio } from "./audio";
import { drawText, LINE_H, wrap } from "./text";

export function drawPanel(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number): void {
  ctx.fillStyle = PALETTE[0];
  ctx.fillRect(x - 1, y - 1, w + 2, h + 2);
  ctx.fillStyle = PALETTE[13];
  ctx.fillRect(x, y, w, h);
  ctx.strokeStyle = PALETTE[3];
  ctx.lineWidth = 1;
  ctx.strokeRect(x + 1.5, y + 1.5, w - 3, h - 3);
}

export interface MenuItem {
  label: string | (() => string);
  onSelect: () => void;
  disabled?: () => boolean;
}

/** A boxed dialog: wrapped body text and a list of choices picked with up, down and confirm. */
export class Dialog {
  cursor = 0;

  constructor(
    public title: string,
    public body: string,
    public items: MenuItem[],
    public onBack: (() => void) | null = null,
    public width = 220,
  ) {}

  handle(action: Action): void {
    if (action === "up" || action === "down") {
      if (this.items.length > 1) {
        this.cursor = (this.cursor + (action === "up" ? -1 : 1) + this.items.length) % this.items.length;
        audio.sfx("select");
      }
    } else if (action === "confirm") {
      const item = this.items[this.cursor];
      if (!item) {
        this.onBack?.();
      } else if (item.disabled?.()) {
        audio.sfx("deny");
      } else {
        audio.sfx("confirm");
        item.onSelect();
      }
    } else if (action === "back" && this.onBack) {
      audio.sfx("select");
      this.onBack();
    }
  }

  render(ctx: CanvasRenderingContext2D, cx = 160, cy = 92): void {
    const inner = this.width - 16;
    const lines = this.body ? wrap(this.body, inner) : [];
    const h = 12 + (this.title ? LINE_H + 4 : 0) + lines.length * LINE_H + (lines.length ? 4 : 0) + this.items.length * (LINE_H + 2) + 4;
    const x = Math.round(cx - this.width / 2);
    let y = Math.round(cy - h / 2);
    drawPanel(ctx, x, y, this.width, h);
    y += 7;
    if (this.title) {
      drawText(ctx, this.title, cx, y, { color: PALETTE[9], align: "center" });
      y += LINE_H + 4;
    }
    for (const line of lines) {
      drawText(ctx, line, x + 8, y, { color: PALETTE[4] });
      y += LINE_H;
    }
    if (lines.length) y += 4;
    this.items.forEach((item, i) => {
      const label = typeof item.label === "function" ? item.label() : item.label;
      const off = item.disabled?.() ?? false;
      if (i === this.cursor) drawSprite(ctx, "cursor", x + 8, y);
      drawText(ctx, label, x + 18, y, { color: off ? PALETTE[3] : i === this.cursor ? PALETTE[5] : PALETTE[4] });
      y += LINE_H + 2;
    });
  }
}
