export const W = 320;
export const H = 180;
const TOUCH_SIDE = 172; // px kept free on each side for the d-pad and buttons
const TOUCH_BELOW = 244; // controls plus the menu button above the picture

/** Sets up the low-res canvas and keeps it at the largest whole-number scale that fits the window. */
export function createScreen(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext("2d", { alpha: false })!;
  ctx.imageSmoothingEnabled = false;

  const fit = () => {
    const dpr = window.devicePixelRatio || 1;
    let { innerWidth: w, innerHeight: h } = window;
    // With on-screen controls, keep them beside the picture (landscape) or below it (portrait).
    if (document.body.classList.contains("touch")) {
      if (w > h) w -= 2 * TOUCH_SIDE;
      else h -= TOUCH_BELOW;
    }
    const room = { w: Math.max(w, 1) * dpr, h: Math.max(h, 1) * dpr };
    const exact = Math.min(room.w / W, room.h / H);
    // Whole device pixels per game pixel keep the art crisp; tiny screens fall back to a fraction.
    const scale = exact >= 1 ? Math.floor(exact) : exact;
    canvas.style.width = `${(W * scale) / dpr}px`;
    canvas.style.height = `${(H * scale) / dpr}px`;
  };
  fit();
  window.addEventListener("resize", fit);
  new MutationObserver(fit).observe(document.body, { attributes: true, attributeFilter: ["class"] });
  return ctx;
}
