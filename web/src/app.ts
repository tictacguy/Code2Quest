import demo from "./data/demo-save.json";
import { audio } from "./engine/audio";
import type { Action } from "./engine/input";
import {
  loadProfile,
  loadValue,
  profileId,
  saveProfile,
  storeValue,
  type Profile,
  type Store,
} from "./game/profile";
import { parseSave, readSaveFile, SaveError, type Save } from "./game/save";

export interface Scene {
  /** Short name for crash reports (class names are minified in production). */
  readonly label: string;
  update?(dt: number): void;
  render(ctx: CanvasRenderingContext2D): void;
  handle(action: Action): void;
}

export const DEMO_SAVE: Save = parseSave(demo);

/** Shared state: the save being played, the matching profile, settings and the current scene. */
export class App {
  scene!: Scene;
  save: Save = DEMO_SAVE;
  profile: Profile;
  readonly store: Store;
  private sceneFactory: { camp: (app: App) => Scene; title: (app: App) => Scene } | null = null;

  constructor(private fileInput: HTMLInputElement) {
    this.store = browserStore();
    this.profile = loadProfile(this.store, profileId(this.save));
    audio.setMuted(loadValue(this.store, "muted") === "1");
  }

  setScenes(factory: { camp: (app: App) => Scene; title: (app: App) => Scene }): void {
    this.sceneFactory = factory;
  }

  go(scene: Scene): void {
    this.scene = scene;
    document.body.classList.toggle("on-title", this.onTitle?.(scene) ?? false);
  }

  /** Set by main.ts: tells whether a scene is the title screen, where the page footer shows. */
  onTitle: ((scene: Scene) => boolean) | null = null;

  toTitle(): void {
    this.go(this.sceneFactory!.title(this));
  }

  play(save: Save): void {
    this.save = save;
    this.profile = loadProfile(this.store, profileId(save));
    // Real saves are remembered on this device only, so "continue" works next time.
    if (save.source !== "demo") storeValue(this.store, "save", JSON.stringify(save));
    this.go(this.sceneFactory!.camp(this));
  }

  storedSave(): Save | null {
    const raw = loadValue(this.store, "save");
    if (!raw) return null;
    try {
      return parseSave(JSON.parse(raw));
    } catch {
      return null;
    }
  }

  forgetStoredSave(): void {
    const save = this.storedSave();
    try {
      this.store.setItem("code2quest:v1:save", "");
      if (save) this.store.setItem(`code2quest:v1:profile:${profileId(save)}`, "");
    } catch {
      // nothing stored to forget
    }
  }

  /** Every name the current save holds, so crash reports can leave them out. */
  privateNames(): string[] {
    const s = this.save;
    return [
      s.player.name,
      ...s.projects.flatMap((p) => [
        p.name,
        ...p.folders.flatMap((f) => [f.path, ...f.path.split("/"), ...f.functions.flatMap((fn) => [fn.name, fn.file])]),
      ]),
    ].filter(Boolean);
  }

  persist(): void {
    saveProfile(this.store, this.profile);
  }

  toggleMute(): void {
    audio.setMuted(!audio.muted);
    storeValue(this.store, "muted", audio.muted ? "1" : "0");
  }

  /** Opens the browser's file picker. The file is read here and never sent anywhere. */
  pickSaveFile(): Promise<Save> {
    return new Promise((resolve, reject) => {
      const input = this.fileInput;
      input.value = "";
      input.onchange = () => {
        const file = input.files?.[0];
        if (!file) return reject(new SaveError("No file chosen"));
        readSaveFile(file).then(resolve, reject);
      };
      input.click();
    });
  }
}

function browserStore(): Store {
  try {
    const ls = window.localStorage;
    ls.getItem("code2quest:v1:probe");
    return ls;
  } catch {
    return memoryStore(); // storage blocked: play without remembering
  }
}

function memoryStore(): Store {
  const m = new Map<string, string>();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => void m.set(k, v) };
}

export function errorText(err: unknown): string {
  return err instanceof SaveError ? err.message : "Something went wrong while reading that file.";
}
