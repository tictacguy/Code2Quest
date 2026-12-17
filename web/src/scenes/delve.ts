import { PALETTE } from "../art/palette";
import type { App, Scene } from "../app";
import { drawSprite } from "../engine/atlas";
import { audio, type Sfx } from "../engine/audio";
import type { Action } from "../engine/input";
import { H, W } from "../engine/screen";
import { drawText, textWidth } from "../engine/text";
import { Dialog } from "../engine/ui";
import { FLOOR } from "../game/dungeon";
import { MAX_BANKED_TONICS } from "../game/profile";
import { Run, type Actor, type RunEvent } from "../game/run";
import { CampScene } from "./camp";

const TILE = 16;
const TOP = 12; // HUD height
const STEP_TIME = 0.09; // seconds for a one-tile slide
const KIND_LABEL: Record<string, string> = { mite: "mite", looper: "looper", knot: "knot", boss: "the Tangle" };

interface Floater {
  x: number;
  y: number;
  text: string;
  color: string;
  t: number;
}

interface Slash {
  x: number;
  y: number;
  t: number;
}

const DIRS: Partial<Record<Action, [number, number]>> = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] };

export class DelveScene implements Scene {
  readonly label = "delve";
  private t = 0;
  private anim = 1; // 0..1 progress of the current slide
  private from = new Map<number, { x: number; y: number }>();
  private flash = new Map<number, number>();
  private floaters: Floater[] = [];
  private slashes: Slash[] = [];
  private shake = 0;
  private dialog: Dialog | null = null;
  private endTimer = -1;
  private camera = { x: 0, y: 0 };
  private seen = new Set<number>();

  constructor(
    private app: App,
    private run: Run,
  ) {
    audio.music("vault");
    this.snapCamera();
  }

  private snapCamera(): void {
    this.camera = this.targetCamera();
  }

  private targetCamera(): { x: number; y: number } {
    const { map } = this.run.floor;
    const viewH = H - TOP;
    const cx = this.run.hero.x * TILE + TILE / 2 - W / 2;
    const cy = this.run.hero.y * TILE + TILE / 2 - viewH / 2;
    return {
      x: Math.max(0, Math.min(cx, map.w * TILE - W)),
      y: Math.max(0, Math.min(cy, map.h * TILE - viewH)),
    };
  }

  handle(action: Action): void {
    if (action === "mute") return this.app.toggleMute();
    if (this.dialog) return this.dialog.handle(action);
    if (this.run.state !== "playing" || this.endTimer >= 0) return;
    if (action === "back") return this.pause();
    if (this.anim < 0.6) return; // let the last slide mostly finish

    const dir = DIRS[action];
    const before = this.run.floor.index;
    for (const a of [this.run.hero, ...this.run.floor.actors]) this.from.set(a.id, { x: a.x, y: a.y });
    const events = dir
      ? this.run.act({ type: "move", dx: dir[0], dy: dir[1] })
      : action === "potion"
        ? this.run.act({ type: "potion" })
        : action === "confirm"
          ? this.run.act({ type: "wait" })
          : [];
    if (this.run.floor.index !== before) {
      this.from.clear();
      this.seen.clear();
      this.snapCamera();
    }
    this.anim = 0;
    this.react(events);
  }

  private react(events: RunEvent[]): void {
    const sounds = new Set<Sfx>();
    for (const e of events) {
      switch (e.type) {
        case "step":
          sounds.add("step");
          break;
        case "bump":
          sounds.add("deny");
          break;
        case "hit":
          sounds.add("hit");
          this.flash.set(e.target.id, 0.12);
          this.slashes.push({ x: e.target.x, y: e.target.y, t: 0.16 });
          this.float(e.target, `${e.damage}`, PALETTE[5]);
          break;
        case "hurt":
          sounds.add("hurt");
          this.flash.set(0, 0.12);
          this.shake = 0.15;
          this.float(this.run.hero, `-${e.damage}`, PALETTE[7]);
          break;
        case "kill":
          sounds.add("kill");
          break;
        case "pickup":
          sounds.add("pickup");
          this.float(this.run.hero, e.item.kind === "potion" ? "+tonic" : `+${e.item.value}`, PALETTE[e.item.kind === "potion" ? 12 : 9]);
          break;
        case "chest":
          sounds.add("chest");
          this.float(this.run.hero, `+${e.item.value}`, PALETTE[9]);
          break;
        case "potion":
          sounds.add("potion");
          this.float(this.run.hero, `+${e.healed}`, PALETTE[12]);
          break;
        case "stairs":
          sounds.add("stairs");
          break;
        case "summon":
          sounds.add("boss");
          break;
        case "boss":
          sounds.add("boss");
          audio.music("boss");
          break;
        case "death":
          sounds.add("death");
          audio.music(null);
          this.endTimer = 1.2;
          break;
        case "victory":
          sounds.add("victory");
          audio.music(null);
          this.endTimer = 1.4;
          break;
      }
    }
    // One sound per kind per turn keeps busy turns readable.
    for (const s of sounds) if (!(s === "step" && sounds.size > 1)) audio.sfx(s);
  }

  private float(at: { x: number; y: number }, text: string, color: string): void {
    this.floaters.push({ x: at.x * TILE + TILE / 2, y: at.y * TILE, text, color, t: 0.8 });
  }

  private pause(): void {
    const close = () => (this.dialog = null);
    this.dialog = new Dialog(
      "Paused",
      "",
      [
        { label: "Resume", onSelect: close },
        { label: () => `Sound: ${audio.muted ? "off" : "on"}`, onSelect: () => this.app.toggleMute() },
        {
          label: "Give up the run",
          onSelect: () => {
            this.run.state = "dead";
            this.run.log.push("You head back to camp.");
            audio.music(null);
            this.finish();
          },
        },
      ],
      close,
      150,
    );
  }

  /** Books the run's result on the profile and shows the summary. */
  private finish(): void {
    const { app, run } = this;
    const p = app.profile;
    const won = run.state === "won";
    const kept = won ? run.sparks : Math.floor(run.sparks / 2);
    p.sparks += kept;
    p.tonics = Math.min(MAX_BANKED_TONICS, p.tonics + run.potions);
    p.bestFloor = Math.max(p.bestFloor, run.floor.index + 1);
    if (won) p.wins++;
    app.persist();
    const title = won ? "Vault cleared!" : `You fell on floor ${run.floor.index + 1}`;
    const body = won
      ? `${run.plan.boss.name} is untangled. You bring home ${kept} sparks and ${run.kills} foes' worth of stories.`
      : `You keep half of the sparks you found: ${kept}. Upgrade at the anvil and try again.`;
    this.dialog = new Dialog(title, body, [{ label: "Back to camp", onSelect: () => app.go(new CampScene(app)) }]);
  }

  update(dt: number): void {
    this.t += dt;
    this.anim = Math.min(1, this.anim + dt / STEP_TIME);
    this.shake = Math.max(0, this.shake - dt);
    for (const [id, left] of this.flash) {
      if (left - dt <= 0) this.flash.delete(id);
      else this.flash.set(id, left - dt);
    }
    for (const f of this.floaters) f.t -= dt;
    this.floaters = this.floaters.filter((f) => f.t > 0);
    for (const s of this.slashes) s.t -= dt;
    this.slashes = this.slashes.filter((s) => s.t > 0);
    if (this.endTimer >= 0) {
      this.endTimer -= dt;
      if (this.endTimer < 0) this.finish();
    }
    // The camera eases toward the hero instead of jumping.
    const target = this.targetCamera();
    const k = Math.min(1, dt * 12);
    this.camera.x += (target.x - this.camera.x) * k;
    this.camera.y += (target.y - this.camera.y) * k;
    this.noticeFoes();
  }

  /** Names each foe in the log the first time it comes into view: this is where your functions show up. */
  private noticeFoes(): void {
    for (const a of this.run.floor.actors) {
      if (this.seen.has(a.id) || !this.run.isVisible(a.x, a.y) || a.summoned) continue;
      this.seen.add(a.id);
      if (a.kind === "boss") continue;
      const where = a.file ? ` (${a.file})` : "";
      this.run.log.push(`A ${KIND_LABEL[a.kind]}: ${a.name}${where}`);
    }
  }

  private pos(a: Actor): { x: number; y: number } {
    const from = this.from.get(a.id);
    if (!from || this.anim >= 1) return { x: a.x * TILE, y: a.y * TILE };
    const e = this.anim;
    return { x: (from.x + (a.x - from.x) * e) * TILE, y: (from.y + (a.y - from.y) * e) * TILE };
  }

  render(ctx: CanvasRenderingContext2D): void {
    const { floor, hero } = this.run;
    const { map } = floor;
    ctx.fillStyle = PALETTE[0];
    ctx.fillRect(0, 0, W, H);

    const sx = this.shake > 0 ? Math.round(Math.sin(this.t * 90) * 2) : 0;
    const ox = Math.round(this.camera.x) - sx;
    const oy = Math.round(this.camera.y) - TOP;
    const x0 = Math.max(0, Math.floor(ox / TILE));
    const y0 = Math.max(0, Math.floor((oy + TOP) / TILE));
    const x1 = Math.min(map.w - 1, Math.ceil((ox + W) / TILE));
    const y1 = Math.min(map.h - 1, Math.ceil((oy + H) / TILE));
    const frame = Math.floor(this.t * 2) % 2;

    ctx.save();
    ctx.beginPath();
    ctx.rect(0, TOP, W, H - TOP);
    ctx.clip();
    for (let y = y0; y <= y1; y++) {
      for (let x = x0; x <= x1; x++) {
        const i = y * map.w + x;
        if (!floor.explored[i]) continue;
        const px = x * TILE - ox;
        const py = y * TILE - oy;
        if (map.tiles[i] === FLOOR) {
          drawSprite(ctx, (x * 31 + y * 17) % 7 === 0 ? "floor_1" : "floor_0", px, py);
        } else {
          const below = y + 1 < map.h && map.tiles[i + map.w] === FLOOR;
          drawSprite(ctx, below ? "wall_face" : "wall_top", px, py);
        }
        if (floor.stairs && floor.stairs.x === x && floor.stairs.y === y) drawSprite(ctx, "stairs", px, py);
      }
    }
    for (const item of floor.items) {
      if (!this.run.isVisible(item.x, item.y)) continue;
      const sprite = item.kind === "chest" ? "chest" : item.kind === "potion" ? "potion" : "spark_pickup";
      const bob = item.kind === "spark" ? Math.round(Math.sin(this.t * 4 + item.x) * 1) : 0;
      drawSprite(ctx, sprite, item.x * TILE - ox, item.y * TILE - oy + bob);
    }
    for (const a of floor.actors) {
      if (!this.run.isVisible(a.x, a.y)) continue;
      const p = this.pos(a);
      const flash = this.flash.has(a.id);
      if (a.kind === "boss") {
        drawSprite(ctx, `boss_${frame}`, p.x - ox - 8, p.y - oy - 16, { flip: a.facing > 0, flash });
        this.bar(ctx, p.x - ox - 8, p.y - oy - 19, 32, a.hp / a.maxHp);
      } else {
        drawSprite(ctx, `${a.kind}_${frame}`, p.x - ox, p.y - oy, { flip: a.facing < 0, flash });
        if (a.hp < a.maxHp) this.bar(ctx, p.x - ox + 2, p.y - oy - 2, 12, a.hp / a.maxHp);
      }
    }
    const hp = this.pos(hero);
    if (this.run.state !== "dead" || Math.floor(this.t * 8) % 2 === 0) {
      drawSprite(ctx, `hero_${frame}`, hp.x - ox, hp.y - oy, { flip: hero.facing < 0, flash: this.flash.has(0) });
    }
    for (const s of this.slashes) drawSprite(ctx, s.t > 0.08 ? "slash_0" : "slash_1", s.x * TILE - ox, s.y * TILE - oy);

    // Explored but out of sight: dimmed.
    ctx.fillStyle = "rgba(13, 11, 20, 0.6)";
    for (let y = y0; y <= y1; y++) {
      for (let x = x0; x <= x1; x++) {
        const i = y * map.w + x;
        if (floor.explored[i] && !floor.visible[i]) ctx.fillRect(x * TILE - ox, y * TILE - oy, TILE, TILE);
      }
    }
    for (const f of this.floaters) {
      drawText(ctx, f.text, f.x - ox, f.y - oy - 10 + f.t * 10, { align: "center", color: f.color, shadow: true });
    }
    ctx.restore();

    this.renderHud(ctx);
    this.renderLog(ctx);
    this.dialog?.render(ctx);
  }

  private bar(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, share: number): void {
    ctx.fillStyle = PALETTE[0];
    ctx.fillRect(Math.round(x), Math.round(y), w, 2);
    ctx.fillStyle = PALETTE[7];
    ctx.fillRect(Math.round(x), Math.round(y), Math.max(1, Math.round(w * share)), 2);
  }

  private renderHud(ctx: CanvasRenderingContext2D): void {
    const { hero, floor, potions, sparks } = this.run;
    ctx.fillStyle = PALETTE[0];
    ctx.fillRect(0, 0, W, TOP);
    drawSprite(ctx, hero.hp > 0 ? "heart" : "heart_empty", 3, 2);
    drawText(ctx, `${hero.hp}/${hero.maxHp}`, 13, 3, { color: hero.hp <= hero.maxHp / 3 ? PALETTE[7] : PALETTE[5] });
    drawSprite(ctx, "flask", 58, 2);
    drawText(ctx, String(potions), 68, 3, { color: PALETTE[12] });
    drawSprite(ctx, "spark", 84, 2);
    drawText(ctx, String(sparks), 94, 3, { color: PALETTE[9] });
    let title = `F${floor.index + 1} ${floor.title}`;
    while (title.length > 4 && textWidth(title) > W - 130) title = title.slice(0, -2);
    if (title !== `F${floor.index + 1} ${floor.title}`) title += "..";
    drawText(ctx, title, W - 3, 3, { align: "right", color: PALETTE[4] });
  }

  private renderLog(ctx: CanvasRenderingContext2D): void {
    const lines = this.run.log.slice(-2);
    if (!lines.length || this.dialog) return;
    ctx.fillStyle = "rgba(13, 11, 20, 0.7)";
    ctx.fillRect(0, H - 21, W, 21);
    lines.forEach((line, i) => {
      let text = line;
      while (textWidth(text) > W - 8) text = text.slice(0, -1);
      drawText(ctx, text, 4, H - 19 + i * 10, { color: i === lines.length - 1 ? PALETTE[5] : PALETTE[3] });
    });
  }
}
