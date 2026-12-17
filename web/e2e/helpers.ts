import { expect, type Page } from "@playwright/test";

export interface Problems {
  errors: string[];
}

/** Collects console errors, page errors and Content-Security-Policy violations for a test. */
export async function watch(page: Page): Promise<Problems> {
  const problems: Problems = { errors: [] };
  page.on("console", (m) => {
    if (m.type() === "error") problems.errors.push(`console: ${m.text()}`);
  });
  page.on("pageerror", (e) => problems.errors.push(`page: ${e.message}`));
  await page.addInitScript(() => {
    document.addEventListener("securitypolicyviolation", (e) => {
      console.error(`CSP violation: ${e.violatedDirective} ${e.blockedURI}`);
    });
  });
  return problems;
}

export async function expectHealthy(page: Page, problems: Problems): Promise<void> {
  expect(problems.errors).toEqual([]);
  await expect(page.locator("#crash")).toBeHidden();
}

/** Presses keys one by one, giving the game a frame or two between them. */
export async function press(page: Page, ...keys: string[]): Promise<void> {
  for (const key of keys) {
    await page.keyboard.press(key);
    await page.waitForTimeout(120);
  }
}

export async function profile(page: Page, id = "demo:Wren"): Promise<Record<string, number> | null> {
  const raw = await page.evaluate((key) => localStorage.getItem(key), `code2quest:v1:profile:${id}`);
  return raw ? JSON.parse(raw) : null;
}

// Paths across the camp, from where the hero stands after the welcome message (x 10, y 7).
export const TO_LEDGER = ["ArrowUp", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowUp", "ArrowLeft"];
// From the ledger (x 5, y 5) to the anvil (x 16, y 5), around the campfire.
export const LEDGER_TO_ANVIL = ["ArrowDown", ...Array(10).fill("ArrowRight"), "ArrowUp", "ArrowRight"];
// From the anvil (x 15, y 5) to the gate (x 10, y 1).
export const ANVIL_TO_GATE = ["ArrowUp", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowUp", "ArrowUp", "ArrowLeft", "ArrowUp"];
