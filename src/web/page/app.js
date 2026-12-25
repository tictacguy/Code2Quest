// Code2Quest in the browser: this page only draws the frames the game gives it and hands
// back the keys. On a computer the game runs in the program that served this page, with its
// saves and settings, and talks over a WebSocket. Online (`data-mode="online"`) the game runs
// in this page as WebAssembly, and its saves and settings stay in this browser.
"use strict";

(() => {
  const CW = 6;
  const CH = 12;
  const TOKEN_KEY = "c2q.token";
  const online = document.body.dataset.mode === "online";

  // Online, the saves and settings are one JSON text, the cassette, kept in this browser's
  // local storage (see below).
  const SAVES_KEY = "c2q.saves";

  // The page's own notes follow the language of the game: the one chosen in this browser's
  // saved settings, or else the browser's own.
  function pageItalian() {
    let chosen = null;
    try {
      const settings = JSON.parse(localStorage.getItem(SAVES_KEY) || "{}").settings;
      chosen = settings && settings.language;
    } catch {
      chosen = null;
    }
    if (chosen === "it" || chosen === "en") {
      return chosen === "it";
    }
    const tag = (navigator.languages && navigator.languages[0]) || navigator.language || "";
    return tag.toLowerCase().startsWith("it");
  }
  const italianNotes = online && pageItalian();
  const say = (en, it) => (italianNotes ? it : en);

  // The token arrives once in the address fragment (never sent to a server), moves to this
  // tab's session storage and leaves the address bar, so it is not kept in history.
  const fromUrl = online ? null : /^#t=([0-9a-f]{32})$/.exec(location.hash);
  if (fromUrl) {
    sessionStorage.setItem(TOKEN_KEY, fromUrl[1]);
    history.replaceState(null, "", location.pathname);
  }
  const token = online ? null : sessionStorage.getItem(TOKEN_KEY);

  const HOLE = 0xffff;
  // A glyph id with this bit lies on a veil: its background lets the art show through, at
  // VEIL_ALPHA out of 255 (the same numbers as src/web/proto.rs and src/render/surface.rs).
  const VEIL_BIT = 0x8000;
  const VEIL_ALPHA = 184;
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
  // The areas that can be clicked, in cells: [x, y, w, h] each.
  let hits = [];
  let image = null;
  // Rows changed since the last paint.
  let dirtyTop = Infinity;
  let dirtyBottom = -1;
  let ws = null;
  let opened = false;
  let ended = false;
  let seq = 0;
  const sentAt = new Map();

  function touchOnly() {
    const media = (q) => window.matchMedia(q).matches;
    if (media("(any-pointer: fine)")) {
      return false;
    }
    if (media("(pointer: coarse)") && media("(hover: none)")) {
      return true;
    }
    return /iPhone|iPad|iPod|Android/.test(navigator.userAgent);
  }

  // A note that must stay on screen; clearing the status brings it back.
  let standing = "";
  function show(text) {
    status.textContent = text || standing;
    status.hidden = !status.textContent;
  }

  // Shown inside another site's frame, the page would take keys meant for that site.
  if (window.top !== window.self) {
    show("Code2Quest only runs in its own tab.");
    tools.hidden = true;
    return;
  }

  // Online, phones and tablets get a note instead of the game, before anything is
  // downloaded: it needs a keyboard. A touch screen with no mouse or trackpad is the signal,
  // whatever the window size; the browser's name only helps when it reports no pointer.
  // A tablet with a trackpad (any-pointer: fine) can play.
  if (online && touchOnly()) {
    show("");
    tools.hidden = true;
    document.getElementById("banner").hidden = true;
    document.getElementById("desktop-only").hidden = false;
    return;
  }

  if (!online && !token) {
    show("Open the address printed in the terminal where Code2Quest is running.");
    tools.hidden = true;
    return;
  }

  // The game online: the WebAssembly module and its exports, once loaded.
  let game = null;
  const encoder = new TextEncoder();

  function ready() {
    return online ? game !== null && !ended : ws !== null && ws.readyState === WebSocket.OPEN;
  }

  function send(msg) {
    if (!ready()) {
      return;
    }
    const text = JSON.stringify(msg);
    if (online) {
      const bytes = encoder.encode(text);
      if (bytes.length > 256) {
        return;
      }
      new Uint8Array(game.memory.buffer, game.c2q_inbox(), bytes.length).set(bytes);
      game.c2q_input(bytes.length);
      answer(game.c2q_request());
    } else {
      ws.send(text);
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
    const step = `${adjust > 0 ? "+" : ""}${adjust}`;
    show(adjust === 0
      ? say("Text size: automatic", "Dimensione del testo: automatica")
      : say(`Text size: ${step}`, `Dimensione del testo: ${step}`));
    clearTimeout(sizeNote);
    sizeNote = setTimeout(() => {
      if (ready()) {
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
    const flags = v.getUint8(1);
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
    if (flags & 1) {
      hits = [];
    }
    if (flags & 2 && o < v.byteLength) {
      hits = [];
      for (let n = v.getUint8(o++); n > 0 && o + 8 <= v.byteLength; n--, o += 8) {
        hits.push([0, 2, 4, 6].map((k) => v.getUint16(o + k, true)));
      }
      canvas.style.cursor = "";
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
        const veiled = id !== HOLE && (id & VEIL_BIT) !== 0;
        const g = glyphs[id & ~VEIL_BIT];
        const back = veiled ? VEIL_ALPHA : 255;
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
            px[p + 3] = on ? 255 : back;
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
  // The cassette: the game reads it when it starts and hands out a new one when something
  // changed; the player can export it to a file and import one from the settings.
  // A cassette the game could not read when it started, kept aside instead of written over.
  const UNREADABLE_KEY = "c2q.saves.unreadable";
  const MAX_CASSETTE = 5 * 1024 * 1024;
  const decoder = new TextDecoder();
  let kept = null;
  // True when the browser holds a cassette the game cannot read and there was no room to set
  // it aside: it is left in place, and this visit saves only to exported files.
  let frozen = false;

  // Write `text` where the game reads a cassette and return its length, or -2 when it is too
  // big to be one.
  function handOver(text) {
    const bytes = encoder.encode(text);
    const at = bytes.length > MAX_CASSETTE ? 0 : game.c2q_reserve(bytes.length);
    if (at === 0) {
      return -2;
    }
    new Uint8Array(game.memory.buffer, at, bytes.length).set(bytes);
    return bytes.length;
  }

  // The browser's own cassette, when the game starts: how many slots it brought, or -1 for
  // something that is not a cassette and -2 for one too big; those change nothing.
  function restore(text) {
    const len = handOver(text);
    return len < 0 ? len : game.c2q_restore(len);
  }

  function keepSaves() {
    const n = game.c2q_saved();
    if (n === 0) {
      return;
    }
    const at = game.c2q_out_ptr();
    kept = decoder.decode(new Uint8Array(game.memory.buffer, at, n));
    if (frozen) {
      return;
    }
    try {
      localStorage.setItem(SAVES_KEY, kept);
    } catch {
      show(say(
        "This browser has no room left to save. Export your saves from the settings to keep them.",
        "Questo browser non ha più spazio per salvare. Esporta i salvataggi dalle Impostazioni per tenerli."
      ));
    }
  }

  function exportSaves() {
    if (!kept) {
      return;
    }
    const day = new Date().toISOString().slice(0, 10);
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([kept], { type: "application/json" }));
    a.download = `code2quest-saves-${day}.json`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }

  const picker = document.createElement("input");
  picker.type = "file";
  picker.accept = ".json,application/json";
  picker.addEventListener("change", async () => {
    const file = picker.files && picker.files[0];
    picker.value = "";
    if (!file || !game) {
      return;
    }
    if (file.size > MAX_CASSETTE) {
      game.c2q_imported(-2);
      return;
    }
    let text = null;
    try {
      text = await file.text();
    } catch {
      game.c2q_imported(-1);
      return;
    }
    // The game reads the file and tells the player what it took and what it left out.
    const len = handOver(text);
    if (len < 0) {
      game.c2q_imported(len);
    } else {
      game.c2q_import(len);
    }
  });

  // Closing or leaving the tab writes the game down in the autosave slot first, where the
  // game allows saving (not in a battle or a conversation). Local storage is synchronous, so
  // it is written before the page goes.
  function saveOnLeave() {
    if (game && !ended) {
      game.c2q_autosave();
      keepSaves();
    }
  }
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
      saveOnLeave();
    }
  });
  addEventListener("pagehide", saveOnLeave);

  // What the player asked of the page from the game's settings. Called right after the key
  // or click, so the browser lets the page open the file picker.
  function answer(ask) {
    if (ask === 1) {
      exportSaves();
    } else if (ask === 2) {
      picker.click();
    }
  }

  // Online: load the game, then tick it at its own rate (30 times a second) and draw what it
  // returns, at most once per screen refresh.
  const TICK_MS = 1000 / 30;

  // How many ticks fall due at a refresh drawn at `now`. On a screen whose refresh goes into
  // a tick a whole number of times, give or take 2% (30, 60, 90 or 120 Hz, and 29.97, 59.94
  // or 119.88), a tick comes every that many refreshes, so each picture stays up just as
  // long as the last. Timed by the clock instead, a tick due right on a refresh is tipped
  // back and forth between it and the next by the jitter of the timestamps, sometimes for
  // seconds: one picture shown for one refresh and the next for three (at 30 Hz, two ticks
  // on one refresh and none on the next), and the walk stutters. A late refresh counts as
  // the ones it covers. Other screens (75 or 144 Hz) tick on the refresh nearest to when a
  // tick falls due. Either way at most four ticks are made up after a pause.
  function pacer(start) {
    let last = start;
    let period = 1000 / 60;
    let samples = 0;
    let owed = 0;
    let refreshes = 0;
    return (now) => {
      const gap = now - last;
      last = now;
      if (gap <= 0) {
        return 0;
      }
      // The refresh period: the mean of the gaps so far, then a slow running mean. A long gap
      // is the refreshes it covers (one was missed, or the page was hidden).
      const covered = Math.max(1, Math.round(gap / period));
      samples = Math.min(samples + 1, 20);
      period += (gap / covered - period) / samples;
      const ratio = TICK_MS / period;
      const every = Math.round(ratio);
      let ticks = 0;
      if (every >= 1 && Math.abs(ratio - every) <= 0.02 * every) {
        owed = 0;
        refreshes = Math.min(refreshes + covered, every * 4);
        for (; refreshes >= every; refreshes -= every) {
          ticks++;
        }
      } else {
        refreshes = 0;
        owed = Math.min(owed + gap, TICK_MS * 4);
        const slack = Math.min(gap, TICK_MS) / 2;
        for (; owed >= TICK_MS - slack; owed -= TICK_MS) {
          ticks++;
        }
      }
      return ticks;
    };
  }
  // The browser checks feed it made-up refresh times.
  stats.pacer = pacer;

  async function start() {
    show("Loading the game...");
    let note = "";
    try {
      const imports = { env: { c2q_now_ms: () => Date.now() } };
      const { instance } = await WebAssembly.instantiateStreaming(fetch("code2quest.wasm"), imports);
      const g = instance.exports;
      const tag = (navigator.languages && navigator.languages[0]) || navigator.language || "";
      const italian = tag.toLowerCase().startsWith("it") ? 1 : 0;
      if (g.c2q_start(italian) !== 1) {
        throw new Error("the game content did not load");
      }
      game = g;
      let stored = null;
      try {
        stored = localStorage.getItem(SAVES_KEY);
      } catch {
        stored = null;
      }
      if (stored) {
        kept = stored;
        if (restore(stored) < 0) {
          // Keep it aside, so the next save does not write over a game that may still be
          // read by a later version.
          kept = null;
          try {
            localStorage.setItem(UNREADABLE_KEY, stored);
          } catch {
            // No room for the copy: leave the original where it is and save nothing here.
            frozen = true;
            note = say(
              "The saves in this browser could not be read, and there is no room to keep a copy. They are left untouched, so this visit does not save here: export your game from the settings to keep it.",
              "I salvataggi di questo browser non si possono leggere e non c'è spazio per tenerne una copia. Restano intatti, quindi questa visita non salva qui: esporta la partita dalle Impostazioni per tenerla."
            );
          }
        }
      }
    } catch (e) {
      show(`The game could not start in this browser (${e.message}).`);
      return;
    }
    standing = note;
    show("");
    stats.firstFrame = null;
    sendSize();
    const due = pacer(performance.now());
    const step = (now) => {
      if (ended) {
        return;
      }
      let ticked = false;
      for (let n = due(now); n > 0; n--) {
        ticked = true;
        if (game.c2q_tick() === 1) {
          ended = true;
          show("The game has ended. Reload the page to play again.");
          return;
        }
      }
      if (ticked) {
        keepSaves();
        const n = game.c2q_frame();
        if (n > 0) {
          frame(game.memory.buffer.slice(game.c2q_frame_ptr(), game.c2q_frame_ptr() + n));
          if (stats.firstFrame === null) {
            stats.firstFrame = performance.now();
          }
        }
      }
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }

  if (online) {
    start();
  } else {
    connect();
  }

  // Online, a note on where the saves are kept, on every visit: until it is closed, or until
  // the player starts on the title's menu, before the game's own notes show in its place.
  const banner = document.getElementById("banner");
  if (banner) {
    for (const p of banner.querySelectorAll("p[lang]")) {
      p.hidden = (p.lang === "it") !== italianNotes;
    }
    if (italianNotes) {
      const label = (id, title, aria) => {
        const b = document.getElementById(id);
        b.title = title;
        if (aria) {
          b.setAttribute("aria-label", aria);
        }
      };
      label("smaller", "Testo più piccolo (Cmd o Ctrl e -)", "Testo più piccolo");
      label("larger", "Testo più grande (Cmd o Ctrl e +; 0 per la dimensione automatica)", "Testo più grande");
      label("full", "Schermo intero (funziona anche il doppio clic)");
      full.textContent = "Schermo intero";
      const close = document.getElementById("banner-close");
      close.setAttribute("aria-label", "Chiudi la nota");
      close.title = "Chiudi";
    }
    document.getElementById("banner-close").addEventListener("click", (e) => {
      e.currentTarget.blur();
      banner.hidden = true;
    });
  }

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
    if (!ready()) {
      return;
    }
    if (banner && type === "down" && !e.key.startsWith("Arrow")) {
      banner.hidden = true;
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
  // The cell under the mouse, and the clickable area there if there is one.
  function cellAt(e) {
    const r = canvas.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) {
      return null;
    }
    const x = Math.floor(((e.clientX - r.left) * cols) / r.width);
    const y = Math.floor(((e.clientY - r.top) * rows) / r.height);
    return { x, y };
  }
  function hitAt(e) {
    const c = cellAt(e);
    return c && hits.some(([x, y, w, h]) => c.x >= x && c.x < x + w && c.y >= y && c.y < y + h)
      ? c
      : null;
  }
  canvas.addEventListener("mousemove", (e) => {
    canvas.style.cursor = hitAt(e) ? "pointer" : "";
  });
  // A click on a button of the game does what its key does. Only those clicks are sent.
  canvas.addEventListener("click", (e) => {
    const c = hitAt(e);
    if (c) {
      if (banner) {
        banner.hidden = true;
      }
      send({ t: "click", x: c.x, y: c.y });
    }
  });
  // A double click toggles full screen, except on a button: two quick clicks there are two
  // presses of it.
  canvas.addEventListener("dblclick", (e) => {
    if (!hitAt(e)) {
      toggleFullscreen();
    }
  });
  const fullChanged = () => {
    const on = Boolean(document.fullscreenElement || document.webkitFullscreenElement);
    full.textContent = on
      ? say("Exit full screen", "Esci da schermo intero")
      : say("Full screen", "Schermo intero");
  };
  document.addEventListener("fullscreenchange", fullChanged);
  document.addEventListener("webkitfullscreenchange", fullChanged);
})();
