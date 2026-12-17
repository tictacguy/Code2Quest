import { describe, expect, it } from "vitest";
import { crashReport, issueLink } from "./crash";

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
