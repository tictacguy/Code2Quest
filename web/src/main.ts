import { App, errorText } from "./app";
import { Input } from "./engine/input";
import { createScreen } from "./engine/screen";
import { crashReport, issueLink } from "./engine/crash";
import { readSaveFile } from "./game/save";
import { CampScene } from "./scenes/camp";
import { DelveScene } from "./scenes/delve";
import { TitleScene } from "./scenes/title";
import "./style.css";

const canvas = document.getElementById("screen") as HTMLCanvasElement;
const ctx = createScreen(canvas);
const input = new Input(document.getElementById("touch"));
const app = new App(document.getElementById("save-file") as HTMLInputElement);
app.setScenes({ camp: (a) => new CampScene(a), title: (a) => new TitleScene(a) });
app.onTitle = (scene) => scene instanceof TitleScene;
app.toTitle();
// Lets the browser tests in development drive the game; stripped from production builds.
if (import.meta.env.DEV) Object.assign(window, { __app: app });

// Dropping a save file anywhere on the page loads it, still without leaving the browser.
window.addEventListener("dragover", (e) => e.preventDefault());
window.addEventListener("drop", (e) => {
  e.preventDefault();
  const file = e.dataTransfer?.files[0];
  // Mid-run, a stray drop must not throw the run away.
  if (!file || app.scene instanceof DelveScene) return;
  readSaveFile(file).then(
    (save) => app.play(save),
    (err) => {
      const title = new TitleScene(app);
      title.showError(errorText(err));
      app.go(title);
    },
  );
});

let crashed = false;

function safeNames(): string[] {
  try {
    return app.privateNames();
  } catch {
    return [];
  }
}

/** Stops the game and shows what went wrong, instead of leaving a frozen picture. */
function crash(error: unknown): void {
  if (crashed) return;
  crashed = true;
  app.persist();
  input.clear();
  const report = crashReport(error, {
    version: __APP_VERSION__,
    scene: app.scene?.label ?? "none",
    userAgent: navigator.userAgent,
  }, safeNames());
  const el = (id: string) => document.getElementById(id)!;
  el("crash-message").textContent = report.message;
  el("crash-details").textContent = report.details;
  (el("crash-report") as HTMLAnchorElement).href = issueLink(report);
  el("crash-copy").onclick = () => {
    navigator.clipboard?.writeText(report.details).then(
      () => (el("crash-copy").textContent = "Copied"),
      () => (el("crash-copy").textContent = "Select the text above to copy it"),
    );
  };
  el("crash-restart").onclick = () => window.location.reload();
  el("crash").hidden = false;
  el("crash-restart").focus();
}

window.addEventListener("error", (e) => crash(e.error ?? e.message));
window.addEventListener("unhandledrejection", (e) => crash(e.reason));

let last = performance.now();
function frame(now: number) {
  if (crashed) return;
  const dt = Math.min(0.1, (now - last) / 1000);
  last = now;
  try {
    for (let action = input.take(); action; action = input.take()) app.scene.handle(action);
    app.scene.update?.(dt);
    app.scene.render(ctx);
  } catch (error) {
    crash(error);
    return;
  }
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
