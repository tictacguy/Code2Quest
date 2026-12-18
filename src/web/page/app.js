// Code2Quest in the browser: this page only draws the frames the game sends and sends back
// the keys. The game itself, its saves and its settings stay in the program on this computer.
"use strict";

(() => {
  const CW = 6;
  const CH = 12;
  const TOKEN_KEY = "c2q.token";

  // The token arrives once in the address fragment (never sent to a server), moves to this
  // tab's session storage and leaves the address bar, so it is not kept in history.
  const fromUrl = /^#t=([0-9a-f]{32})$/.exec(location.hash);
  if (fromUrl) {
    sessionStorage.setItem(TOKEN_KEY, fromUrl[1]);
    history.replaceState(null, "", location.pathname);
  }
  const token = sessionStorage.getItem(TOKEN_KEY);

  const HOLE = 0xffff;
  const stage = document.getElementById("stage");
  const canvas = document.getElementById("screen");
  const ctx = canvas.getContext("2d");
  // The art under the text, one canvas per image, bottom first.
  const layers = [];
  const status = document.getElementById("status");
  const full = document.getElementById("full");
  const tools = document.getElementById("tools");

  // Text size steps from the automatic size (A- and A+), kept in this browser.
  const SIZE_KEY = "c2q.size";
  const MAX_ADJUST = 4;
  let adjust = Number.parseInt(localStorage.getItem(SIZE_KEY) || "0", 10);
  if (!Number.isInteger(adjust) || Math.abs(adjust) > MAX_ADJUST) {
    adjust = 0;
  }

  // Measurements, read by the automated browser checks.
  const stats = {
    frames: 0, bytes: 0, lastLatency: null, cols: 0, rows: 0, scale: 0, images: 0,
  };
  window.__c2q = stats;

  const glyphs = [];
  let cols = 0;
  let rows = 0;
  let scale = 1;
  let image = null;
  // Rows changed since the last paint.
  let dirtyTop = Infinity;
  let dirtyBottom = -1;
  let ws = null;
  let opened = false;
  let ended = false;
  let seq = 0;
  const sentAt = new Map();

  function show(text) {
    status.textContent = text;
    status.hidden = !text;
  }

  if (!token) {
    show("Open the address printed in the terminal where Code2Quest is running.");
    tools.hidden = true;
    return;
  }

  function send(msg) {
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify(msg));
    }
  }

  function sendSize() {
    const dpr = window.devicePixelRatio || 1;
    send({
      t: "size",
      w: Math.round(innerWidth * dpr),
      h: Math.round(innerHeight * dpr),
      z: Math.round(dpr * 100),
      a: adjust,
    });
  }

  let sizeNote = null;
  function setAdjust(next) {
    adjust = Math.max(-MAX_ADJUST, Math.min(MAX_ADJUST, next));
    localStorage.setItem(SIZE_KEY, String(adjust));
    sendSize();
    show(adjust === 0 ? "Text size: automatic" : `Text size: ${adjust > 0 ? "+" : ""}${adjust}`);
    clearTimeout(sizeNote);
    sizeNote = setTimeout(() => {
      if (ws && ws.readyState === WebSocket.OPEN) {
        show("");
      }
    }, 1200);
  }

  // Show the screen at a whole number of device pixels per pixel, shrinking it only if the
  // window is smaller than the smallest grid. Images are placed in fractions of the screen,
  // so they follow.
  function fit() {
    const dpr = window.devicePixelRatio || 1;
    const w = (canvas.width * scale) / dpr;
    const h = (canvas.height * scale) / dpr;
    const shrink = Math.min(1, innerWidth / w, innerHeight / h);
    stage.style.width = `${w * shrink}px`;
    stage.style.height = `${h * shrink}px`;
  }

  // An image under the cells x, y, w, h: centred in them at `zoom` device pixels per pixel.
  function place(layer, x, y, w, h, pw, ph, zoom) {
    const W = cols * CW * scale;
    const H = rows * CH * scale;
    const left = x * CW * scale + (w * CW * scale - pw * zoom) / 2;
    const top = y * CH * scale + (h * CH * scale - ph * zoom) / 2;
    const s = layer.canvas.style;
    s.left = `${(100 * left) / W}%`;
    s.top = `${(100 * top) / H}%`;
    s.width = `${(100 * pw * zoom) / W}%`;
    s.height = `${(100 * ph * zoom) / H}%`;
  }

  // Read one image from the message at `o`; returns the offset after it.
  function readImage(v, o, i) {
    const x = v.getUint16(o, true), y = v.getUint16(o + 2, true);
    const w = v.getUint16(o + 4, true), h = v.getUint16(o + 6, true);
    const pw = v.getUint16(o + 8, true), ph = v.getUint16(o + 10, true);
    const zoom = v.getUint8(o + 12);
    let bands = v.getUint16(o + 14, true);
    o += 16;
    let layer = layers[i];
    if (!layer) {
      const c = document.createElement("canvas");
      c.setAttribute("aria-hidden", "true");
      stage.insertBefore(c, canvas);
      layer = { canvas: c, ctx: c.getContext("2d", { alpha: false }), image: null, key: "" };
      layers[i] = layer;
    }
    layer.canvas.hidden = false;
    const key = [x, y, w, h, pw, ph, zoom, cols, rows, scale].join(",");
    if (layer.key !== key || !layer.image) {
      layer.key = key;
      layer.canvas.width = pw;
      layer.canvas.height = ph;
      layer.image = layer.ctx.createImageData(pw, ph);
      place(layer, x, y, w, h, pw, ph, zoom);
    }
    const px = layer.image.data;
    let top = Infinity, bottom = -1;
    for (; bands > 0 && o + 4 <= v.byteLength; bands--) {
      const first = v.getUint16(o, true);
      const count = v.getUint16(o + 2, true);
      o += 4;
      const n = Math.min(count * pw, (v.byteLength - o) / 3) | 0;
      let p = first * pw * 4;
      for (let k = 0; k < n && p < px.length; k++, o += 3, p += 4) {
        px[p] = v.getUint8(o);
        px[p + 1] = v.getUint8(o + 1);
        px[p + 2] = v.getUint8(o + 2);
        px[p + 3] = 255;
      }
      top = Math.min(top, first);
      bottom = Math.max(bottom, first + count);
    }
    if (bottom > top) {
      layer.ctx.putImageData(layer.image, 0, 0, 0, top, pw, bottom - top);
    }
    return o;
  }

  function frame(buf) {
    const v = new DataView(buf);
    if (v.byteLength < 14 || v.getUint8(0) !== 1) {
      return;
    }
    const c = v.getUint16(4, true);
    const r = v.getUint16(6, true);
    const sc = v.getUint8(2);
    const ack = v.getUint32(8, true);
    const images = v.getUint8(3);
    let o = 14;
    for (let n = v.getUint16(12, true); n > 0; n--) {
      glyphs[v.getUint16(o, true)] = new Uint8Array(buf.slice(o + 2, o + 2 + CH));
      o += 2 + CH;
    }
    if (c !== cols || r !== rows || sc !== scale || !image) {
      cols = c;
      rows = r;
      scale = sc;
      canvas.width = cols * CW;
      canvas.height = rows * CH;
      image = ctx.createImageData(canvas.width, canvas.height);
      stats.cols = cols;
      stats.rows = rows;
      stats.scale = scale;
      fit();
    }
    for (let i = 0; i < images; i++) {
      o = readImage(v, o, i);
    }
    for (let i = images; i < layers.length; i++) {
      layers[i].canvas.hidden = true;
    }
    stats.images = images;
    const px = image.data;
    const width = cols * CW;
    while (o + 6 <= v.byteLength) {
      const start = v.getUint32(o, true);
      const count = v.getUint16(o + 4, true);
      o += 6;
      for (let i = 0; i < count && o + 8 <= v.byteLength; i++, o += 8) {
        const cell = start + i;
        const id = v.getUint16(o, true);
        const g = glyphs[id];
        if (cell >= cols * rows || (!g && id !== HOLE)) {
          continue;
        }
        const fr = v.getUint8(o + 2), fg = v.getUint8(o + 3), fb = v.getUint8(o + 4);
        const br = v.getUint8(o + 5), bg = v.getUint8(o + 6), bb = v.getUint8(o + 7);
        const row = (cell / cols) | 0;
        const x0 = (cell - row * cols) * CW;
        const y0 = row * CH;
        if (id === HOLE) {
          // Transparent: the image under this cell shows.
          for (let y = 0; y < CH; y++) {
            px.fill(0, ((y0 + y) * width + x0) * 4, ((y0 + y) * width + x0 + CW) * 4);
          }
          dirtyTop = Math.min(dirtyTop, row);
          dirtyBottom = Math.max(dirtyBottom, row);
          continue;
        }
        for (let y = 0; y < CH; y++) {
          const bits = g[y];
          let p = ((y0 + y) * width + x0) * 4;
          for (let bit = 32; bit > 0; bit >>= 1, p += 4) {
            const on = bits & bit;
            px[p] = on ? fr : br;
            px[p + 1] = on ? fg : bg;
            px[p + 2] = on ? fb : bb;
            px[p + 3] = 255;
          }
        }
        dirtyTop = Math.min(dirtyTop, row);
        dirtyBottom = Math.max(dirtyBottom, row);
      }
    }
    stats.frames++;
    stats.bytes += buf.byteLength;
    if (sentAt.has(ack)) {
      stats.lastLatency = performance.now() - sentAt.get(ack);
    }
    for (const s of sentAt.keys()) {
      if (s <= ack) {
        sentAt.delete(s);
      }
    }
  }

  function paint() {
    if (image && dirtyBottom >= 0) {
      const y = dirtyTop * CH;
      ctx.putImageData(image, 0, 0, 0, y, canvas.width, (dirtyBottom + 1) * CH - y);
      dirtyTop = Infinity;
      dirtyBottom = -1;
    }
    requestAnimationFrame(paint);
  }
  requestAnimationFrame(paint);

  function connect() {
    if (ended) {
      return;
    }
    ws = new WebSocket(`ws://${location.host}/ws`, [`c2q.${token}`]);
    ws.binaryType = "arraybuffer";
    ws.onopen = () => {
      opened = true;
      show("");
      sendSize();
    };
    ws.onmessage = (e) => {
      if (e.data instanceof ArrayBuffer) {
        frame(e.data);
      }
    };
    ws.onclose = (e) => {
      ws = null;
      if (e.code === 4001) {
        ended = true;
        show("The game is now open in another tab.");
      } else if (e.code === 1000 && e.reason === "quit") {
        ended = true;
        show("The game has ended. You can close this tab.");
      } else {
        show(
          opened
            ? "Lost the connection to the game. Trying again..."
            : "Cannot reach the game. If you started it again, open the new address it printed."
        );
        setTimeout(connect, 1000);
      }
    };
  }
  connect();

  // Keys go to the game with their kind, so a key held down walks until it comes back up.
  const NAMED = new Set([
    "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Enter", "Escape", "Backspace",
    "Tab", "PageUp", "PageDown", "Home", "End", "Delete", "F1",
  ]);

  function key(type, e) {
    // Cmd or Ctrl with + and - change the text size instead of the browser's zoom.
    if ((e.metaKey || e.ctrlKey) && !e.altKey && ["+", "=", "-", "_", "0"].includes(e.key)) {
      e.preventDefault();
      if (type === "down") {
        setAdjust(e.key === "0" ? 0 : adjust + (e.key === "-" || e.key === "_" ? -1 : 1));
      }
      return;
    }
    // Command shortcuts and browser keys (reload, tabs, zoom) stay the browser's.
    if (e.metaKey || e.isComposing || (e.ctrlKey && e.key.toLowerCase() !== "c")) {
      return;
    }
    if (e.key.length !== 1 && !NAMED.has(e.key)) {
      return;
    }
    e.preventDefault();
    if (!ws || ws.readyState !== WebSocket.OPEN) {
      return;
    }
    seq = (seq + 1) >>> 0;
    sentAt.set(seq, performance.now());
    const m = (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0);
    send({ t: type, k: e.key, m, s: seq });
  }
  addEventListener("keydown", (e) => key(e.repeat ? "repeat" : "down", e));
  addEventListener("keyup", (e) => key("up", e));
  // A key let go in another window never reports its release.
  addEventListener("blur", () => send({ t: "blur" }));
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
      send({ t: "blur" });
    }
  });

  let resizing = null;
  addEventListener("resize", () => {
    clearTimeout(resizing);
    resizing = setTimeout(() => {
      fit();
      sendSize();
    }, 100);
  });

  function toggleFullscreen() {
    const el = document.documentElement;
    if (document.fullscreenElement || document.webkitFullscreenElement) {
      (document.exitFullscreen || document.webkitExitFullscreen).call(document);
    } else if (el.requestFullscreen) {
      el.requestFullscreen().catch(() => {});
    } else if (el.webkitRequestFullscreen) {
      el.webkitRequestFullscreen();
    }
  }
  // The button shows while the mouse moves and fades away so it never covers the game.
  let idle = null;
  const wake = () => {
    tools.classList.add("awake");
    clearTimeout(idle);
    idle = setTimeout(() => tools.classList.remove("awake"), 2500);
  };
  addEventListener("mousemove", wake);
  wake();
  for (const [id, step] of [["smaller", -1], ["larger", 1]]) {
    const b = document.getElementById(id);
    b.addEventListener("click", () => {
      b.blur();
      setAdjust(adjust + step);
    });
  }
  full.addEventListener("click", () => {
    full.blur();
    toggleFullscreen();
  });
  canvas.addEventListener("dblclick", toggleFullscreen);
  const fullChanged = () => {
    const on = Boolean(document.fullscreenElement || document.webkitFullscreenElement);
    full.textContent = on ? "Exit full screen" : "Full screen";
  };
  document.addEventListener("fullscreenchange", fullChanged);
  document.addEventListener("webkitfullscreenchange", fullChanged);
})();
