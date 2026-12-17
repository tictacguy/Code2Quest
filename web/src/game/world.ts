import { Rng } from "./rng";
import type { SaveProject } from "./save";

export type EnemyKind = "mite" | "looper" | "knot";

export interface Foe {
  kind: EnemyKind;
  name: string;
  file: string;
  complexity: number;
}

export interface FloorPlan {
  title: string;
  foes: Foe[];
}

export interface VaultPlan {
  project: string;
  floors: FloorPlan[]; // the last floor holds the boss
  boss: Foe;
}

export const FLOORS_PER_VAULT = 3;
const FOES_PER_FLOOR = [4, 6, 7];

export function kindFor(complexity: number): EnemyKind {
  if (complexity <= 5) return "mite";
  if (complexity <= 10) return "looper";
  return "knot";
}

const FILLER_NAMES = ["stray_thread", "lost_pointer", "loose_end", "off_by_one", "dangling_ref", "silent_catch"];

/**
 * Turns a project into a three-floor vault: folders become floors (simplest first), functions become
 * foes, and the most complex function in the whole project waits at the bottom as the boss.
 */
export function planVault(project: SaveProject, seed: number): VaultPlan {
  const rng = new Rng(seed);
  const all = project.folders.flatMap((folder) =>
    folder.functions.map((fn) => ({ folder: folder.path, foe: { kind: kindFor(fn.complexity), ...fn } })),
  );
  all.sort((a, b) => b.foe.complexity - a.foe.complexity || a.foe.name.localeCompare(b.foe.name));
  const boss: Foe = all.length
    ? { ...all[0].foe }
    : { kind: "knot", name: `${project.name}_main`, file: "", complexity: 12 };
  const pool = all.slice(1);

  // Folders ordered from gentlest to toughest by average complexity.
  const byFolder = new Map<string, Foe[]>();
  for (const { folder, foe } of pool) byFolder.set(folder, [...(byFolder.get(folder) ?? []), foe]);
  const folders = [...byFolder.entries()]
    .map(([path, foes]) => ({ path, foes, avg: foes.reduce((s, f) => s + f.complexity, 0) / foes.length }))
    .sort((a, b) => a.avg - b.avg || a.path.localeCompare(b.path));

  const floors: FloorPlan[] = [];
  for (let i = 0; i < FLOORS_PER_VAULT; i++) {
    // Spread folders over the floors; reuse the last ones if there are fewer folders than floors.
    const chunk = folders.filter((_, j) => Math.min(Math.floor((j * FLOORS_PER_VAULT) / folders.length), 2) === i);
    const source = chunk.length ? chunk : folders.slice(-1);
    const candidates = rng.shuffle(source.flatMap((f) => f.foes));
    const foes = candidates.slice(0, FOES_PER_FLOOR[i]);
    while (foes.length < FOES_PER_FLOOR[i]) {
      const complexity = 1 + i * 3 + rng.int(0, 3);
      foes.push({ kind: kindFor(complexity), name: rng.pick(FILLER_NAMES), file: "", complexity });
    }
    const title = source.length ? source.map((f) => f.path).join(", ") : project.name;
    floors.push({ title, foes });
  }
  return { project: project.name, floors, boss };
}
