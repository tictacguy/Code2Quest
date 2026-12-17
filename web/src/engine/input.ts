import { audio } from "./audio";

export type Action = "up" | "down" | "left" | "right" | "confirm" | "back" | "potion" | "mute";

const KEYS: Record<string, Action> = {
  ArrowUp: "up",
  KeyW: "up",
  KeyK: "up",
  ArrowDown: "down",
  KeyS: "down",
  KeyJ: "down",
  ArrowLeft: "left",
  KeyA: "left",
  KeyH: "left",
  ArrowRight: "right",
  KeyD: "right",
  KeyL: "right",
  Enter: "confirm",
  Space: "confirm",
  KeyZ: "confirm",
  Escape: "back",
  Backspace: "back",
  KeyX: "back",
  KeyQ: "potion",
  KeyE: "potion",
  KeyM: "mute",
};

const DIRECTIONS = new Set<Action>(["up", "down", "left", "right"]);
const REPEAT_DELAY = 220;
const REPEAT_EVERY = 130;

/** Keyboard and on-screen buttons both feed one queue of actions, read once per frame. */
export class Input {
  private queue: Action[] = [];
  private lastRepeat = 0;

  constructor(touchRoot: HTMLElement | null) {
    window.addEventListener("keydown", (e) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      const action = KEYS[e.code];
      if (!action) return;
      e.preventDefault();
      audio.unlock();
      if (e.repeat) {
        // Held keys repeat for walking only, and at a steady pace.
        if (!DIRECTIONS.has(action) || e.timeStamp - this.lastRepeat < REPEAT_EVERY) return;
        this.lastRepeat = e.timeStamp;
      }
      this.push(action);
    });
    window.addEventListener("pointerdown", () => audio.unlock());
    if (touchRoot) this.bindTouch(touchRoot);
  }

  private bindTouch(root: HTMLElement): void {
    const showTouch = () => document.body.classList.add("touch");
    if (window.matchMedia("(pointer: coarse)").matches) showTouch();
    window.addEventListener("touchstart", showTouch, { once: true, passive: true });

    root.querySelectorAll<HTMLElement>("[data-action]").forEach((button) => {
      const action = button.dataset.action as Action;
      let timer = 0;
      const stop = () => {
        window.clearTimeout(timer);
        timer = 0;
        button.classList.remove("down");
      };
      const repeat = () => {
        this.push(action);
        timer = window.setTimeout(repeat, REPEAT_EVERY);
      };
      button.addEventListener("pointerdown", (e) => {
        e.preventDefault();
        button.setPointerCapture?.(e.pointerId);
        button.classList.add("down");
        audio.unlock();
        this.push(action);
        if (DIRECTIONS.has(action)) timer = window.setTimeout(repeat, REPEAT_DELAY);
      });
      for (const end of ["pointerup", "pointercancel", "lostpointercapture"]) button.addEventListener(end, stop);
      button.addEventListener("contextmenu", (e) => e.preventDefault());
    });
  }

  push(action: Action): void {
    if (this.queue.length < 4) this.queue.push(action);
  }

  take(): Action | undefined {
    return this.queue.shift();
  }

  clear(): void {
    this.queue.length = 0;
  }
}
