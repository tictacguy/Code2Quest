"""Smoke test for the online version: serve the built site on 127.0.0.1, open it in headless
Chrome, play a few keys and fail on any console error, failed request or blocked resource
(Content Security Policy violations land in the console too). Then open it again as a phone
with a touch screen: the note that the game needs a computer must show, and the game must not
be downloaded.

Usage: python3 tools/web/smoke.py [SITE_DIR]   (default target/site; build it first with
tools/web/build-site.sh). Set CHROME to the browser binary if it is not found on its own.
Only the Python standard library is used, and nothing leaves this machine.
"""

import base64
import functools
import http.server
import json
import os
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request


def chrome_path():
    for c in (os.environ.get("CHROME"), "google-chrome", "chromium", "chromium-browser",
              "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"):
        if c and (shutil.which(c) or os.path.exists(c)):
            return shutil.which(c) or c
    sys.exit("Chrome not found: set CHROME to its path")


class Socket:
    """Just enough of a WebSocket client for the DevTools protocol."""

    def __init__(self, url):
        hostport, path = url[len("ws://"):].split("/", 1)
        host, port = hostport.split(":")
        self.s = socket.create_connection((host, int(port)))
        key = base64.b64encode(os.urandom(16)).decode()
        self.s.sendall((f"GET /{path} HTTP/1.1\r\nHost: {hostport}\r\nUpgrade: websocket\r\n"
                        f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n"
                        "Sec-WebSocket-Version: 13\r\n\r\n").encode())
        head = b""
        while b"\r\n\r\n" not in head:
            head += self.s.recv(1)
        if b" 101 " not in head.split(b"\r\n")[0]:
            sys.exit("DevTools refused the connection")
        self.buf = b""

    def read(self, n):
        while len(self.buf) < n:
            chunk = self.s.recv(1 << 20)
            if not chunk:
                raise EOFError
            self.buf += chunk
        out, self.buf = self.buf[:n], self.buf[n:]
        return out

    def send(self, text):
        data = text.encode()
        n = len(data)
        head = bytes([0x81]) + (bytes([0x80 | n]) if n < 126 else
                                bytes([0x80 | 126]) + struct.pack(">H", n))
        mask = os.urandom(4)
        self.s.sendall(head + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(data)))

    def recv(self):
        msg = b""
        while True:
            b0, b1 = self.read(2)
            n = b1 & 0x7F
            if n == 126:
                n = struct.unpack(">H", self.read(2))[0]
            elif n == 127:
                n = struct.unpack(">Q", self.read(8))[0]
            msg += self.read(n)
            if b0 & 0x80:
                return msg.decode()


TRIES = 3
START_TIMEOUT = 20


def start_chrome():
    """Start headless Chrome on a port it picks itself and wait for its first page.

    Returns (process, page, profile dir). A fresh runner sometimes fails its first
    Chrome start, so this tries TRIES times, START_TIMEOUT seconds each, with a short pause
    between; a Chrome that never starts still ends the check with an error."""
    last = ""
    for attempt in range(TRIES):
        if attempt:
            time.sleep(2 * attempt)
        profile = tempfile.mkdtemp(prefix="c2q-smoke-")
        log = tempfile.TemporaryFile(mode="w+")
        chrome = subprocess.Popen(
            [chrome_path(), "--headless=new", "--remote-debugging-port=0",
             "--remote-debugging-address=127.0.0.1", f"--user-data-dir={profile}",
             "--window-size=1280,800", "--no-first-run", "--no-default-browser-check",
             "--disable-extensions", "--disable-background-networking", "--disable-sync",
             "--disable-component-update", "about:blank"],
            stdout=subprocess.DEVNULL, stderr=log)
        deadline = time.monotonic() + START_TIMEOUT
        port = None
        while time.monotonic() < deadline and chrome.poll() is None:
            if port is None:
                try:
                    with open(os.path.join(profile, "DevToolsActivePort")) as f:
                        port = int(f.readline())
                except (OSError, ValueError):
                    pass
            if port:
                try:
                    with urllib.request.urlopen(f"http://127.0.0.1:{port}/json/list") as r:
                        page = next((t for t in json.load(r) if t["type"] == "page"), None)
                    if page:
                        log.close()
                        return chrome, page, profile
                except OSError:
                    pass
            time.sleep(0.1)
        chrome.terminate()
        try:
            chrome.wait(timeout=5)
        except subprocess.TimeoutExpired:
            chrome.kill()
        log.seek(0)
        last = log.read()[-500:].strip()
        log.close()
        shutil.rmtree(profile, ignore_errors=True)
        print(f"Chrome did not start (try {attempt + 1} of {TRIES})", file=sys.stderr)
    sys.exit(f"Chrome did not start after {TRIES} tries of {START_TIMEOUT} s. "
             f"Its last output: {last or 'none'}")


# The page's tick pacer, fed two minutes of made-up refresh times with jitter. Near 30, 60 or
# 120 Hz every picture stays up for the same number of refreshes and no refresh runs two
# ticks, except within a tick of a refresh that was really missed; at 144 Hz it falls
# back to the clock. Either way the game keeps its 30 ticks a second. Returns what went
# wrong, empty when nothing did.
PACING_CHECK = """(() => {
  if (typeof window.__c2q.pacer !== "function") {
    return "the page has no pacer";
  }
  const wrong = [];
  let seed = 7;
  const rnd = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
  for (const [hz, jitter, every] of [[29.97, 0.2, 1], [30, 0.2, 1], [59.94, 0.1, 2], [60, 0.1, 2],
                                     [60.05, 0.3, 2], [119.88, 0.2, 4], [120, 0.1, 4],
                                     [144, 0.1, 0]]) {
    for (const missed of [false, true]) {
      const due = window.__c2q.pacer(0);
      const count = Math.round(hz * 120);
      const at = [];
      const gap = count >> 1;
      let ticks = 0;
      for (let i = 1; i < count; i++) {
        if (missed && i === gap) {
          continue;
        }
        const n = due(i * 1000 / hz + (rnd() * 2 - 1) * jitter);
        if (n > (missed && i === gap + 1 ? 2 : 1)) {
          wrong.push(`${hz} Hz: ${n} ticks at refresh ${i}`);
        }
        if (n > 0) {
          at.push(i);
        }
        ticks += n;
      }
      const odd = every ? at.filter((i, k) => k > 0 && i > hz && i - at[k - 1] !== every
                                    && !(missed && i > gap && i <= gap + every)).length : 0;
      if (odd) {
        wrong.push(`${hz} Hz${missed ? " with a missed refresh" : ""}: ${odd} pictures not up for ${every} refreshes`);
      }
      const rate = ticks / ((count - 1) / hz);
      if (Math.abs(rate - 30) > 0.6) {
        wrong.push(`${hz} Hz: ${rate.toFixed(2)} ticks a second`);
      }
    }
  }
  // The screen changes rate mid-game, 60 to 30 and back, 40 seconds each. A second after
  // each change the pictures are even again, and over the whole run the game keeps 30.
  const due = window.__c2q.pacer(0);
  let t = 0;
  let ticks = 0;
  for (const [k, hz] of [60, 30, 60].entries()) {
    const every = hz / 30;
    let refresh = 0;
    let last = -1;
    let odd = 0;
    while (t < (k + 1) * 40000 - 1) {
      t += 1000 / hz;
      refresh++;
      const n = due(t + (rnd() * 2 - 1) * 0.2);
      ticks += n;
      if (n > 0 && refresh > hz && (n > 1 || (last >= 0 && refresh - last !== every))) {
        odd++;
      }
      if (n > 0) {
        last = refresh;
      }
    }
    if (odd) {
      wrong.push(`60, 30, 60 Hz: ${odd} odd pictures at ${hz} Hz after its first second`);
    }
  }
  const rate = ticks / (t / 1000);
  if (Math.abs(rate - 30) > 0.6) {
    wrong.push(`60, 30, 60 Hz: ${rate.toFixed(2)} ticks a second`);
  }
  return wrong.join("; ");
})()"""


def main():
    site = sys.argv[1] if len(sys.argv) > 1 else "target/site"

    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *args):
            pass

    handler = functools.partial(Quiet, directory=site)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://127.0.0.1:{server.server_address[1]}/"

    chrome, page, profile = start_chrome()
    problems = []
    try:
        ws = Socket(page["webSocketDebuggerUrl"])
        events = []
        ids = iter(range(1, 1 << 30))

        def call(method, **params):
            me = next(ids)
            ws.send(json.dumps({"id": me, "method": method, "params": params}))
            while True:
                m = json.loads(ws.recv())
                if m.get("id") == me:
                    if "error" in m:
                        raise RuntimeError(f"{method}: {m['error']}")
                    return m.get("result", {})
                events.append(m)

        def js(expr):
            return call("Runtime.evaluate", expression=expr, returnByValue=True)["result"].get("value")

        def tap(key, code, vk, text=""):
            for kind in ("keyDown", "keyUp"):
                params = dict(type=kind, key=key, code=code, windowsVirtualKeyCode=vk)
                if kind == "keyDown" and text:
                    params["text"] = text
                call("Input.dispatchKeyEvent", **params)
                time.sleep(0.05)
            time.sleep(0.25)

        for domain in ("Page", "Runtime", "Log", "Network"):
            call(f"{domain}.enable")
        call("Page.navigate", url=url)
        first = None
        for _ in range(300):
            time.sleep(0.05)
            first = js("window.__c2q && window.__c2q.firstFrame")
            if first:
                break
        if not first:
            problems.append("no frame within 15 seconds")
        pacing = js(PACING_CHECK)
        if pacing:
            problems.append(f"tick pacing: {pacing}")
        if js("document.getElementById('banner').hidden") is not False:
            problems.append("the note about saving is not shown")
        js("document.getElementById('banner-close').click()")
        if js("document.getElementById('banner').hidden") is not True:
            problems.append("the note about saving does not close")
        js("window.__fps=0;(()=>{let n=0,t=performance.now();const f=()=>{n++;"
           "if(performance.now()-t<2000)requestAnimationFrame(f);"
           "else window.__fps=n*1000/(performance.now()-t)};requestAnimationFrame(f)})()")
        for _ in range(16):
            tap("Enter", "Enter", 13, "\r")
        for _ in range(3):
            tap("ArrowRight", "ArrowRight", 39)
        tap("Escape", "Escape", 27)
        time.sleep(0.5)
        stats = js("JSON.stringify(window.__c2q)")
        status = js("document.getElementById('status').innerText")
        if status:
            problems.append(f"status line says: {status}")
        print(f"first frame {first:.0f} ms, {js('window.__fps'):.0f} frames a second, stats {stats}"
              if first else f"stats {stats}")

        # As a phone: touch only, no mouse. The browser's name stays a desktop one, so the
        # touch screen alone has to be enough.
        mark = len(events)
        call("Emulation.setTouchEmulationEnabled", enabled=True, maxTouchPoints=5)
        call("Emulation.setDeviceMetricsOverride", width=390, height=844, deviceScaleFactor=3,
             mobile=True)
        call("Network.setCacheDisabled", cacheDisabled=True)
        call("Page.navigate", url=url)
        note = False
        for _ in range(100):
            time.sleep(0.05)
            note = js("document.readyState === 'complete' && "
                      "!document.getElementById('desktop-only').hidden")
            if note:
                break
        time.sleep(1)
        if not note:
            problems.append("on a phone, the note that the game needs a computer is not shown")
        if js("document.getElementById('banner').hidden") is not True:
            problems.append("on a phone, the note about saving is shown")
        if js("'firstFrame' in window.__c2q"):
            problems.append("on a phone, the game started")
        fetched = [e["params"]["request"]["url"] for e in events[mark:]
                   if e.get("method") == "Network.requestWillBeSent"
                   and e["params"]["request"]["url"].endswith(".wasm")]
        if fetched:
            problems.append("on a phone, the game was downloaded")
        print("phone: note shown" if note else "phone: no note")

        for e in events:
            method, p = e.get("method"), e.get("params", {})
            if method == "Log.entryAdded":
                entry = p["entry"]
                if not (entry.get("url") or "").endswith("/favicon.ico"):
                    problems.append(f"{entry.get('level')}: {entry.get('text')}")
            elif method == "Runtime.consoleAPICalled" and p.get("type") in ("error", "warning"):
                problems.append(f"console {p['type']}: "
                                + " ".join(str(a.get("value", a.get("description"))) for a in p["args"]))
            elif method == "Runtime.exceptionThrown":
                problems.append(f"exception: {p['exceptionDetails'].get('text')}")
            elif method == "Network.loadingFailed":
                problems.append(f"request failed: {p.get('errorText')} {p.get('blockedReason') or ''}")
            elif method == "Network.responseReceived" and p["response"]["url"].endswith(".wasm"):
                if p["response"]["mimeType"] != "application/wasm":
                    problems.append(f"wasm served as {p['response']['mimeType']}")
    finally:
        chrome.terminate()
        chrome.wait(10)
        server.shutdown()
        shutil.rmtree(profile, ignore_errors=True)
    for p in problems:
        print("problem:", p)
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
