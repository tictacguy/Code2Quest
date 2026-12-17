import { PALETTE } from "../art/palette";
import { App, DEMO_SAVE, errorText, type Scene } from "../app";
import { drawSprite } from "../engine/atlas";
import { audio } from "../engine/audio";
import type { Action } from "../engine/input";
import { H, W } from "../engine/screen";
import { drawText } from "../engine/text";
import { Dialog, type MenuItem } from "../engine/ui";
import { HelpScene } from "./help";

interface Mote {
  x: number;
  y: number;
  speed: number;
  phase: number;
}

export class TitleScene implements Scene {
  readonly label = "title";
  private menu: Dialog;
  private popup: Dialog | null = null;
  private t = 0;
  private motes: Mote[] = Array.from({ length: 28 }, (_, i) => ({
    x: (i * 53) % W,
    y: (i * 97) % H,
    speed: 4 + (i % 5) * 2,
    phase: i,
  }));

  constructor(private app: App) {
    audio.music("title");
    const stored = app.storedSave();
    const items: MenuItem[] = [];
    if (stored) items.push({ label: `Continue as ${stored.player.name}`, onSelect: () => app.play(stored) });
    items.push(
      { label: "Play the demo", onSelect: () => app.play(DEMO_SAVE) },
      { label: "Load my save file", onSelect: () => this.load() },
      { label: "How to play", onSelect: () => app.go(new HelpScene(app, this)) },
      { label: () => `Sound: ${audio.muted ? "off" : "on"}`, onSelect: () => app.toggleMute() },
    );
    if (stored) {
      items.push({
        label: "Forget my save",
        onSelect: () => {
          app.forgetStoredSave();
          app.toTitle();
        },
      });
    }
    this.menu = new Dialog("", "", items, null, 150);
  }

  private load(): void {
    this.app.pickSaveFile().then(
      (save) => this.app.play(save),
      (err) => this.showError(errorText(err)),
    );
  }

  showError(message: string): void {
    const close = () => (this.popup = null);
    this.popup = new Dialog("Could not load the save", message, [{ label: "OK", onSelect: close }], close);
  }

  handle(action: Action): void {
    if (action === "mute") return this.app.toggleMute();
    (this.popup ?? this.menu).handle(action);
  }

  update(dt: number): void {
    this.t += dt;
    for (const m of this.motes) {
      m.y -= m.speed * dt;
      if (m.y < -4) {
        m.y = H + 4;
        m.x = (m.x + 89) % W;
      }
    }
  }

  render(ctx: CanvasRenderingContext2D): void {
    ctx.fillStyle = PALETTE[0];
    ctx.fillRect(0, 0, W, H);
    for (const m of this.motes) {
      ctx.fillStyle = PALETTE[Math.sin(this.t * 3 + m.phase) > 0 ? 9 : 8];
      ctx.fillRect(Math.round(m.x + Math.sin(this.t + m.phase) * 3), Math.round(m.y), 1, 1);
    }
    drawText(ctx, "CODE2QUEST", W / 2, 18, { scale: 3, align: "center", color: PALETTE[9], shadow: true });
    drawText(ctx, "Your code is the dungeon", W / 2, 46, { align: "center", color: PALETTE[4] });
    drawSprite(ctx, `campfire_${Math.floor(this.t * 6) % 3}`, W / 2 - 8, 58);
    drawSprite(ctx, `hero_${Math.floor(this.t * 2) % 2}`, W / 2 - 30, 58);
    drawSprite(ctx, `looper_${Math.floor(this.t * 2) % 2}`, W / 2 + 14, 58, { flip: true });
    this.menu.render(ctx, W / 2, 118);
    drawText(ctx, "Nothing you load leaves this browser", W / 2, H - 10, { align: "center", color: PALETTE[3] });
    this.popup?.render(ctx);
  }
}
