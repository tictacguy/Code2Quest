import { PALETTE } from "../art/palette";
import type { App, Scene } from "../app";
import type { Action } from "../engine/input";
import { H, W } from "../engine/screen";
import { drawText, wrap } from "../engine/text";
import { drawPanel } from "../engine/ui";

const PAGES = [
  [
    "HOW IT WORKS",
    "Your project becomes a vault. Each folder is a floor and each function is a creature, as tough as the function is tangled. The most complex function waits at the bottom.",
    "Real work pays: commits and merged pull requests give sparks, days with green tests give tonics, and a steady streak keeps the campfire high.",
  ],
  [
    "CONTROLS",
    "Move: arrows, WASD or HJKL. Walk into a creature to strike it.",
    "Confirm or wait a turn: Space or Enter. Drink a tonic: Q. Menu: Esc. Sound: M.",
    "On a phone, use the buttons on screen.",
  ],
  [
    "AT CAMP",
    "Read the ledger to claim your work. Spend sparks at the anvil. Enter the vault through the gate.",
    "Knots and the Tangle are slow: hit them, then step back. If you fall, you keep half the sparks you found.",
  ],
  [
    "YOUR OWN DATA",
    "Install the Code2Quest command line tool, run it in your project and load the file it writes.",
    "The file holds counts and function names only, never your code. It stays in this browser.",
  ],
];

export class HelpScene implements Scene {
  readonly label = "help";
  private page = 0;

  constructor(
    private app: App,
    private back: Scene,
  ) {}

  handle(action: Action): void {
    if (action === "back" || (action === "confirm" && this.page === PAGES.length - 1)) {
      this.app.go(this.back);
    } else if (action === "right" || action === "down" || action === "confirm") {
      this.page = Math.min(this.page + 1, PAGES.length - 1);
    } else if (action === "left" || action === "up") {
      this.page = Math.max(this.page - 1, 0);
    }
  }

  render(ctx: CanvasRenderingContext2D): void {
    ctx.fillStyle = PALETTE[0];
    ctx.fillRect(0, 0, W, H);
    drawPanel(ctx, 16, 12, W - 32, H - 24);
    const [title, ...paragraphs] = PAGES[this.page];
    drawText(ctx, title, W / 2, 22, { align: "center", color: PALETTE[9] });
    let y = 38;
    for (const p of paragraphs) {
      for (const line of wrap(p, W - 56)) {
        drawText(ctx, line, 28, y, { color: PALETTE[4] });
        y += 10;
      }
      y += 6;
    }
    const nav = this.page === PAGES.length - 1 ? "Confirm: back" : "Right or confirm: next page";
    drawText(ctx, `${this.page + 1}/${PAGES.length}   ${nav}`, W / 2, H - 24, { align: "center", color: PALETTE[3] });
  }
}
