import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { ANVIL_TO_GATE, expectHealthy, LEDGER_TO_ANVIL, press, profile, TO_LEDGER, watch } from "./helpers";

const demo = JSON.parse(readFileSync(new URL("../src/data/demo-save.json", import.meta.url), "utf8"));

test.describe("desktop", () => {
  test.skip(({ isMobile }) => isMobile, "keyboard flows");

  test("@smoke title screen loads under the CSP with no errors", async ({ page }) => {
    const problems = await watch(page);
    await page.goto("./");
    await expect(page.locator("#screen")).toBeVisible();
    await expect(page).toHaveTitle("Code2Quest");
    const csp = await page.locator('meta[http-equiv="Content-Security-Policy"]').getAttribute("content");
    expect(csp).toContain("default-src 'none'");
    expect(csp).toContain("connect-src 'self'");
    await page.waitForTimeout(500);
    await expectHealthy(page, problems);
  });

  test("demo: claim the ledger, upgrade, enter the vault and come back", async ({ page }) => {
    const problems = await watch(page);
    await page.goto("./");
    await press(page, "Enter", "Enter"); // play the demo, close the welcome
    await press(page, ...TO_LEDGER, "Enter"); // claim
    const claimed = await profile(page);
    expect(claimed?.sparks).toBeGreaterThan(100);
    expect(claimed?.credited).not.toHaveLength(0);

    await press(page, ...LEDGER_TO_ANVIL, "Enter", "ArrowDown", "Enter", "Escape"); // one blade, one ward
    const upgraded = await profile(page);
    expect(upgraded?.blade).toBe(1);
    expect(upgraded?.ward).toBe(1);
    expect(upgraded?.sparks).toBe(claimed!.sparks - 80);

    await press(page, ...ANVIL_TO_GATE, "Enter", "Enter"); // the demo has two projects: pick the first, enter
    expect((await profile(page))?.runs).toBe(1);
    for (const key of ["ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp", "Space", "ArrowRight"]) await press(page, key);
    await page.waitForTimeout(300);
    await press(page, "Escape", "ArrowDown", "ArrowDown", "Enter"); // pause, give up
    await page.waitForTimeout(300);
    await press(page, "Enter"); // back to camp
    const after = await profile(page);
    expect(after?.bestFloor).toBe(1);
    expect(after?.sparks).toBeGreaterThanOrEqual(upgraded!.sparks);
    await expectHealthy(page, problems);
  });

  test("loading save files", async ({ page }) => {
    const problems = await watch(page);
    await page.goto("./");
    // Opens the file picker from the focused menu entry and hands it a file.
    const pick = async (name: string, contents: string) => {
      const chooser = page.waitForEvent("filechooser");
      await press(page, "Enter");
      await (await chooser).setFiles({ name, mimeType: "application/json", buffer: Buffer.from(contents) });
      await page.waitForTimeout(300);
    };
    await press(page, "ArrowDown"); // "Load my save file"
    await pick("notes.json", "this is not json");
    await press(page, "Enter"); // close the error
    await pick("other.json", JSON.stringify({ format: "something-else" }));
    await press(page, "Enter");
    expect(await page.evaluate(() => localStorage.getItem("code2quest:v1:save"))).toBeNull();

    await pick("code2quest-save.json", JSON.stringify({ ...demo, source: "cli", player: { name: "Ada" } }));
    const stored = await page.evaluate(() => localStorage.getItem("code2quest:v1:save"));
    expect(JSON.parse(stored!).player.name).toBe("Ada");

    await page.reload();
    await press(page, "Enter", "Enter"); // "Continue as Ada" is now first; close the welcome
    await press(page, ...TO_LEDGER, "Enter");
    expect((await profile(page, "cli:Ada"))?.sparks).toBeGreaterThan(0);
    await expectHealthy(page, problems);
  });
});

test.describe("phone", () => {
  test.skip(({ isMobile }) => !isMobile, "touch flows");

  test("touch controls play the game", async ({ page }) => {
    const problems = await watch(page);
    await page.goto("./");
    const tap = async (action: string, times = 1) => {
      for (let i = 0; i < times; i++) {
        await page.locator(`#touch [data-action="${action}"]`).tap();
        await page.waitForTimeout(150);
      }
    };
    await expect(page.locator('#touch [data-action="confirm"]')).toBeVisible();
    await tap("confirm", 2);
    await tap("up");
    await tap("left", 5);
    await tap("up");
    await tap("left");
    await tap("confirm");
    expect((await profile(page))?.sparks).toBeGreaterThan(100);
    // The picture and the d-pad must not overlap.
    const screen = await page.locator("#screen").boundingBox();
    const pad = await page.locator('#touch [data-action="left"]').boundingBox();
    expect(screen && pad && (pad.y >= screen.y + screen.height || pad.x + pad.width <= screen.x)).toBeTruthy();
    await expectHealthy(page, problems);
  });
});
