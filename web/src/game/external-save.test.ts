/// <reference types="node" />
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { parseSave } from "./save";
import { planVault } from "./world";
import { Run } from "./run";

// CI exports a save with the Python CLI and points SAVE_FILE at it, so the two sides can't drift apart.
const file = process.env.SAVE_FILE;

describe.skipIf(!file)("save written by the CLI", () => {
  it("is accepted by the game and builds a playable vault", () => {
    const save = parseSave(JSON.parse(readFileSync(file!, "utf8")));
    expect(save.source).toBe("cli");
    expect(save.projects.length).toBeGreaterThan(0);
    for (const project of save.projects) {
      const plan = planVault(project, 1);
      const run = new Run(plan, 1, { maxHp: 24, atk: 3, potions: 0 });
      expect(run.floor.actors.length).toBeGreaterThan(0);
    }
  });
});
