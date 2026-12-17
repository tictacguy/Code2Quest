import { App, errorText } from "./app";
import { Input } from "./engine/input";
import { createScreen } from "./engine/screen";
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

let last = performance.now();
function frame(now: number) {
  const dt = Math.min(0.1, (now - last) / 1000);
  last = now;
  for (let action = input.take(); action; action = input.take()) app.scene.handle(action);
  app.scene.update?.(dt);
  app.scene.render(ctx);
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
