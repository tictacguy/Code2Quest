import { PALETTE } from "../art/palette";
import type { App, Scene } from "../app";
import { errorText } from "../app";
import { drawSprite } from "../engine/atlas";
import { audio } from "../engine/audio";
import type { Action } from "../engine/input";
import { H, W } from "../engine/screen";
import { drawText } from "../engine/text";
import { Dialog, type MenuItem } from "../engine/ui";
import {
  claimLedger,
  emberLevel,
  heroStats,
  isFromNewerGame,
  MAX_UPGRADE,
  pendingLedger,
  profileId,
  streak,
  upgradeCost,
} from "../game/profile";
import { hashString } from "../game/rng";
import { Run } from "../game/run";
import { planVault } from "../game/world";
import { DelveScene } from "./delve";
import { HelpScene } from "./help";

const COLS = 20;
const ROWS = 10;
const TOP = 20; // HUD height

type Thing = "tree" | "rock" | "tent" | "ledger" | "anvil" | "sign" | "campfire" | "gate";

const THINGS: [Thing, number, number][] = [
  ["gate", 10, 1],
  ["campfire", 10, 5],
  ["tent", 6, 3],
  ["ledger", 4, 5],
  ["anvil", 16, 5],
  ["sign", 13, 8],
  ["rock", 3, 8],
  ["rock", 17, 8],
  ["tree", 2, 2],
  ["tree", 17, 2],
  ["tree", 15, 3],
  ["tree", 5, 8],
];

const HINTS: Partial<Record<Thing, string>> = {
  ledger: "Ledger: claim your real work",
  anvil: "Anvil: spend sparks on upgrades",
  gate: "Gate: enter a vault",
  campfire: "Campfire: your streak",
  tent: "Tent: settings",
  sign: "Notice board: load another save",
};

function isPath(x: number, y: number): boolean {
  return (x === 10 && y >= 2 && y <= 8) || (y === 5 && x >= 5 && x <= 15);
}

export class CampScene implements Scene {
  private hero = { x: 10, y: 7, facing: 1 as 1 | -1 };
  private dialog: Dialog | null = null;
  private t = 0;
  private things = new Map<string, Thing>();

  constructor(private app: App) {
    audio.music("camp");
    for (const [thing, x, y] of THINGS) this.things.set(`${x},${y}`, thing);
    for (let x = 0; x < COLS; x++) {
      this.things.set(`${x},0`, "tree");
      this.things.set(`${x},${ROWS - 1}`, "tree");
    }
    for (let y = 0; y < ROWS; y++) {
      this.things.set(`0,${y}`, "tree");
      this.things.set(`${COLS - 1},${y}`, "tree");
    }
    if (isFromNewerGame(app.profile)) {
      this.dialog = this.message(
        "Progress from a newer version",
        "This browser holds progress saved by a newer Code2Quest. Reload the page to get it back. Until then, nothing you do here is saved.",
      );
    } else if (pendingLedger(app.profile, app.save).days > 0) {
      this.dialog = this.message(
        `Welcome, ${app.save.player.name}`,
        "The ledger by the path is glowing: there is work of yours waiting to be claimed. Walk into it.",
      );
    }
  }

  private message(title: string, body: string): Dialog {
    const close = () => (this.dialog = null);
    return new Dialog(title, body, [{ label: "OK", onSelect: close }], close);
  }

  private thingAt(x: number, y: number): Thing | undefined {
    return this.things.get(`${x},${y}`);
  }

  private nearby(): Thing | undefined {
    for (const [dx, dy] of [[0, -1], [1, 0], [-1, 0], [0, 1]]) {
      const thing = this.thingAt(this.hero.x + dx, this.hero.y + dy);
      if (thing && HINTS[thing]) return thing;
    }
    return undefined;
  }

  handle(action: Action): void {
    if (action === "mute") return this.app.toggleMute();
    if (this.dialog) return this.dialog.handle(action);
    const dirs: Partial<Record<Action, [number, number]>> = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] };
    const dir = dirs[action];
    if (dir) {
      const [dx, dy] = dir;
      if (dx) this.hero.facing = dx > 0 ? 1 : -1;
      const nx = this.hero.x + dx;
      const ny = this.hero.y + dy;
      const thing = this.thingAt(nx, ny);
      if (thing) {
        this.interact(thing);
      } else {
        this.hero.x = nx;
        this.hero.y = ny;
        audio.sfx("step");
      }
    } else if (action === "confirm") {
      const thing = this.nearby();
      if (thing) this.interact(thing);
    } else if (action === "back") {
      this.interact("tent");
    }
  }

  private interact(thing: Thing): void {
    const app = this.app;
    const close = () => (this.dialog = null);
    switch (thing) {
      case "ledger": {
        const pending = pendingLedger(app.profile, app.save);
        if (!pending.days) {
          const how =
            app.save.source === "demo"
              ? "All of Wren's work has been claimed. Load your own save to play with your projects."
              : "Nothing new since your last visit. Write some code, export a fresh save with the CLI and load it.";
          this.dialog = this.message("The ledger is quiet", how);
          return;
        }
        const tonics = pending.tonics > 0 ? ` and ${pending.tonics} tonic${pending.tonics > 1 ? "s" : ""}` : "";
        this.dialog = new Dialog(
          "The ledger",
          `${pending.days} days of work, ${pending.commits} commits, ${pending.testDays} days with green tests. Worth ${pending.sparks} sparks${tonics}.`,
          [
            {
              label: "Claim",
              onSelect: () => {
                claimLedger(app.profile, app.save);
                app.persist();
                audio.sfx("levelup");
                close();
              },
            },
            { label: "Later", onSelect: close },
          ],
          close,
        );
        return;
      }
      case "anvil": {
        const p = app.profile;
        const item = (kind: "blade" | "ward"): MenuItem => ({
          label: () => {
            const lv = p[kind];
            if (lv >= MAX_UPGRADE) return `${kind === "blade" ? "Blade" : "Ward"} maxed`;
            return `${kind === "blade" ? "Sharpen blade" : "Thicken ward"} ${lv + 1}/${MAX_UPGRADE}: ${upgradeCost(lv)} sparks`;
          },
          disabled: () => p[kind] >= MAX_UPGRADE || p.sparks < upgradeCost(p[kind]),
          onSelect: () => {
            p.sparks -= upgradeCost(p[kind]);
            p[kind]++;
            app.persist();
            audio.sfx("levelup");
          },
        });
        this.dialog = new Dialog(
          "The anvil",
          "Blade: +1 attack. Ward: +6 health.",
          [item("blade"), item("ward"), { label: "Leave", onSelect: close }],
          close,
          230,
        );
        return;
      }
      case "gate": {
        const projects = app.save.projects;
        const choose = (i: number) => {
          const plan = planVault(projects[i], 0);
          this.dialog = new Dialog(
            `Vault of ${projects[i].name}`,
            `Three floors. At the bottom waits ${plan.boss.name}, complexity ${plan.boss.complexity}. You carry ${app.profile.tonics} tonics.`,
            [
              { label: "Enter", onSelect: () => this.enter(i) },
              { label: "Not yet", onSelect: close },
            ],
            close,
          );
        };
        if (projects.length === 1) return choose(0);
        this.dialog = new Dialog(
          "Which vault?",
          "",
          [...projects.slice(0, 8).map((p, i) => ({ label: p.name, onSelect: () => choose(i) })), { label: "Not yet", onSelect: close }],
          close,
        );
        return;
      }
      case "campfire": {
        const days = streak(app.save);
        const level = emberLevel(app.save);
        this.dialog = this.message(
          `The fire burns at level ${level}`,
          `Streak: ${days} active days. Every level adds 2 health on your next run. Two days off in a row won't put it out; three will.`,
        );
        return;
      }
      case "tent":
        this.dialog = new Dialog(
          "Rest",
          "",
          [
            { label: () => `Sound: ${audio.muted ? "off" : "on"}`, onSelect: () => app.toggleMute() },
            { label: "How to play", onSelect: () => app.go(new HelpScene(app, this)) },
            { label: "Back to title", onSelect: () => app.toTitle() },
            { label: "Close", onSelect: close },
          ],
          close,
          150,
        );
        return;
      case "sign":
        this.dialog = new Dialog(
          "Notice board",
          "Load a save file written by the Code2Quest CLI. It is read in this browser and never uploaded.",
          [
            {
              label: "Load a save file",
              onSelect: () =>
                app.pickSaveFile().then(
                  (save) => app.play(save),
                  (err) => (this.dialog = this.message("Could not load the save", errorText(err))),
                ),
            },
            { label: "Close", onSelect: close },
          ],
          close,
        );
        return;
      default:
        return;
    }
  }

  private enter(projectIndex: number): void {
    const app = this.app;
    const project = app.save.projects[projectIndex];
    const seed = hashString(`${profileId(app.save)}:${project.name}:${app.profile.runs}`);
    const stats = heroStats(app.profile, app.save);
    const run = new Run(planVault(project, seed), seed, { ...stats, potions: app.profile.tonics }, app.save.player.name);
    app.profile.tonics = 0;
    app.profile.runs++;
    app.persist();
    audio.sfx("stairs");
    app.go(new DelveScene(app, run));
  }

  update(dt: number): void {
    this.t += dt;
  }

  render(ctx: CanvasRenderingContext2D): void {
    const frame = Math.floor(this.t * 2) % 2;
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const tile = isPath(x, y) ? "path" : (x * 7 + y * 13) % 5 === 0 ? "grass_1" : "grass_0";
        drawSprite(ctx, tile, x * 16, TOP + y * 16);
      }
    }
    for (const [key, thing] of this.things) {
      const [x, y] = key.split(",").map(Number);
      const name = thing === "campfire" ? `campfire_${Math.floor(this.t * 8) % 3}` : thing;
      drawSprite(ctx, name, x * 16, TOP + y * 16);
    }
    if (pendingLedger(this.app.profile, this.app.save).days > 0) {
      const bob = Math.round(Math.sin(this.t * 5) * 2);
      drawText(ctx, "!", 4 * 16 + 6, TOP + 5 * 16 - 9 + bob, { color: PALETTE[9], shadow: true });
    }
    drawSprite(ctx, `hero_${frame}`, this.hero.x * 16, TOP + this.hero.y * 16, { flip: this.hero.facing < 0 });

    this.renderHud(ctx);
    const near = this.nearby();
    if (near && !this.dialog) {
      ctx.fillStyle = "rgba(13, 11, 20, 0.75)";
      ctx.fillRect(0, H - 13, W, 13);
      drawText(ctx, `${HINTS[near]}  (confirm)`, W / 2, H - 10, { align: "center", color: PALETTE[5] });
    }
    this.dialog?.render(ctx);
  }

  private renderHud(ctx: CanvasRenderingContext2D): void {
    const { profile, save } = this.app;
    const stats = heroStats(profile, save);
    ctx.fillStyle = PALETTE[0];
    ctx.fillRect(0, 0, W, TOP);
    drawText(ctx, save.player.name, 4, 7, { color: PALETTE[5] });
    drawSprite(ctx, "spark", 92, 6);
    drawText(ctx, String(profile.sparks), 102, 7, { color: PALETTE[9] });
    drawSprite(ctx, "flask", 138, 6);
    drawText(ctx, String(profile.tonics), 148, 7, { color: PALETTE[12] });
    drawText(ctx, `ATK ${stats.atk}  HP ${stats.maxHp}  FIRE ${emberLevel(save)}`, W - 4, 7, { align: "right", color: PALETTE[4] });
  }
}
