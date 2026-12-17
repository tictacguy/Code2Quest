import { describe, expect, it } from "vitest";
import { crashReport, issueLink, redact } from "./crash";

const context = { version: "0.1.0", scene: "DelveScene", userAgent: "TestBrowser/1.0" };

describe("crash report", () => {
  it("describes an Error with its stack", () => {
    const report = crashReport(new TypeError("x is undefined"), context);
    expect(report.message).toBe("TypeError: x is undefined");
    expect(report.details).toContain("Code2Quest 0.1.0");
    expect(report.details).toContain("Scene: DelveScene");
    expect(report.details).toContain("at ");
    expect(report.details.split("TypeError: x is undefined").length).toBe(2); // once, not twice
  });

  it("handles thrown values that are not errors and trims long stacks", () => {
    expect(crashReport("boom", context).message).toBe("boom");
    const err = new Error("deep");
    err.stack = "x".repeat(10_000);
    expect(crashReport(err, context).details.length).toBeLessThan(2000);
  });

  it("builds a prefilled issue link that stays a sensible length", () => {
    const link = issueLink(crashReport(new Error("y".repeat(5000)), context));
    expect(link.startsWith("https://github.com/tictacguy/Code2Quest/issues/new?")).toBe(true);
    expect(link.length).toBeLessThan(8000);
    expect(new URL(link).searchParams.get("title")).toMatch(/^Crash: Error: y+$/);
  });
});

describe("privacy of crash reports", () => {
  it("redacts every name from the save, longest first", () => {
    expect(redact("parse_config failed in lantern/core", ["lantern", "lantern/core", "parse_config"])).toBe(
      "[redacted] failed in [redacted]",
    );
  });

  it("keeps save data out of the details and the issue link", () => {
    const err = new Error("Cannot read 'x' of resolve_links in lantern/core/links.py for Wren");
    err.stack = `Error: ${err.message}\n    at frame (main.js:1:1)`;
    const names = ["Wren", "lantern", "lantern/core", "resolve_links", "lantern/core/links.py"];
    const report = crashReport(err, context, names);
    const link = decodeURIComponent(issueLink(report));
    for (const name of names) {
      expect(report.details).not.toContain(name);
      expect(link).not.toContain(name);
    }
    expect(report.details).toContain("main.js:1:1");
  });
});
