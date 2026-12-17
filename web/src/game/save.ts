/**
 * The save file the CLI exports (and the demo ships). It only holds aggregates and structure:
 * no source code, commit messages, emails or author names. It comes from the user, so every
 * field is checked and capped before the game touches it.
 */

export interface SaveFunction {
  name: string;
  file: string;
  complexity: number;
}

export interface SaveFolder {
  path: string;
  files: number;
  functions: SaveFunction[];
}

export interface SaveProject {
  name: string;
  languages: Record<string, number>;
  folders: SaveFolder[];
}

export interface ActivityDay {
  day: string; // YYYY-MM-DD
  commits: number;
  files: number;
  tests_passed: number;
  tests_failed: number;
  prs_merged: number;
  issues_closed: number;
}

export interface Save {
  format: "code2quest-save";
  version: number;
  generated: string; // YYYY-MM-DD
  source: "cli" | "github" | "demo";
  player: { name: string };
  projects: SaveProject[];
  activity: ActivityDay[];
}

import { migrate, NewerVersionError, type Migrations } from "./migrate";

/** The save format this game writes and reads. The CLI must write the same number. */
export const SAVE_VERSION = 1;

/** Upgrades from older save versions, keyed by the version they upgrade from. None yet. */
export const SAVE_MIGRATIONS: Migrations = {};

export const MAX_SAVE_BYTES = 5 * 1024 * 1024;
const MAX_PROJECTS = 50;
const MAX_FOLDERS = 500;
const MAX_FUNCTIONS = 5000;
const MAX_DAYS = 3660;
const MAX_TEXT = 120;
const DAY_RE = /^\d{4}-\d{2}-\d{2}$/;

export class SaveError extends Error {}

type Obj = Record<string, unknown>;

function isObj(value: unknown): value is Obj {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function obj(value: unknown, where: string): Obj {
  if (!isObj(value)) throw new SaveError(`${where} should be an object`);
  return value;
}

function list(value: unknown, where: string, max: number): unknown[] {
  if (!Array.isArray(value)) throw new SaveError(`${where} should be a list`);
  if (value.length > max) throw new SaveError(`${where} has more than ${max} entries`);
  return value;
}

function text(value: unknown, where: string): string {
  if (typeof value !== "string") throw new SaveError(`${where} should be text`);
  // Drop control characters and keep names short enough to fit on screen.
  const clean = value.replace(/[\u0000-\u001f\u007f]/g, "").trim().slice(0, MAX_TEXT);
  if (!clean) throw new SaveError(`${where} is empty`);
  return clean;
}

function count(value: unknown, where: string, fallback?: number): number {
  if (value === undefined && fallback !== undefined) return fallback;
  if (typeof value !== "number" || !Number.isFinite(value) || value < 0) {
    throw new SaveError(`${where} should be a number of zero or more`);
  }
  return Math.min(Math.floor(value), 1_000_000);
}

function day(value: unknown, where: string): string {
  const d = text(value, where);
  if (!DAY_RE.test(d) || Number.isNaN(Date.parse(`${d}T00:00:00Z`))) {
    throw new SaveError(`${where} should be a date like 2026-12-17`);
  }
  return d;
}

export function parseSave(input: unknown, migrations: Migrations = SAVE_MIGRATIONS, latest = SAVE_VERSION): Save {
  let root = obj(input, "The save");
  if (root.format !== "code2quest-save") throw new SaveError("This is not a Code2Quest save file");
  try {
    root = migrate(root, typeof root.version === "number" ? root.version : NaN, latest, migrations);
  } catch (err) {
    if (err instanceof NewerVersionError) {
      throw new SaveError("This save was made by a newer Code2Quest. Reload the page to get the latest game.");
    }
    throw new SaveError(`Save version ${String(root.version)} is not supported`);
  }
  const source = root.source;
  if (source !== "cli" && source !== "github" && source !== "demo") throw new SaveError("Unknown save source");

  let functionBudget = MAX_FUNCTIONS;
  const projects = list(root.projects, "projects", MAX_PROJECTS).map((p, i) => {
    const po = obj(p, `projects[${i}]`);
    const languages: Record<string, number> = {};
    for (const [lang, n] of Object.entries(obj(po.languages ?? {}, `projects[${i}].languages`)).slice(0, 30)) {
      languages[text(lang, "language")] = count(n, `languages.${lang}`);
    }
    const folders = list(po.folders, `projects[${i}].folders`, MAX_FOLDERS).map((f, j) => {
      const fo = obj(f, `folders[${j}]`);
      const functions = list(fo.functions ?? [], `folders[${j}].functions`, MAX_FUNCTIONS).map((fn, k) => {
        const fno = obj(fn, `functions[${k}]`);
        return {
          name: text(fno.name, `functions[${k}].name`),
          file: typeof fno.file === "string" && fno.file.trim() ? text(fno.file, "file") : "",
          complexity: Math.max(1, Math.min(count(fno.complexity, `functions[${k}].complexity`), 99)),
        };
      });
      functionBudget -= functions.length;
      if (functionBudget < 0) throw new SaveError(`The save lists more than ${MAX_FUNCTIONS} functions`);
      return { path: text(fo.path, `folders[${j}].path`), files: count(fo.files, "files", 0), functions };
    });
    return { name: text(po.name, `projects[${i}].name`), languages, folders };
  });
  if (projects.length === 0) throw new SaveError("The save has no projects in it");

  const activity = list(root.activity ?? [], "activity", MAX_DAYS).map((a, i) => {
    const ao = obj(a, `activity[${i}]`);
    return {
      day: day(ao.day, `activity[${i}].day`),
      commits: count(ao.commits, "commits", 0),
      files: count(ao.files, "files", 0),
      tests_passed: count(ao.tests_passed, "tests_passed", 0),
      tests_failed: count(ao.tests_failed, "tests_failed", 0),
      prs_merged: count(ao.prs_merged, "prs_merged", 0),
      issues_closed: count(ao.issues_closed, "issues_closed", 0),
    };
  });

  const player = obj(root.player ?? { name: "Tinker" }, "player");
  return {
    format: "code2quest-save",
    version: SAVE_VERSION,
    generated: day(root.generated, "generated"),
    source,
    player: { name: text(player.name ?? "Tinker", "player.name").slice(0, 24) },
    projects,
    activity,
  };
}

/** Reads a file chosen by the user, entirely in the browser. */
export async function readSaveFile(file: Blob): Promise<Save> {
  if (file.size > MAX_SAVE_BYTES) throw new SaveError("That file is too big to be a save (over 5 MB)");
  let data: unknown;
  try {
    data = JSON.parse(await file.text());
  } catch {
    throw new SaveError("That file is not valid JSON");
  }
  return parseSave(data);
}
