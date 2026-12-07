import type { Page } from "@playwright/test";
import { expect, test } from "./dashboard-test.js";

const menu = (page: Page, name: string) => page.locator("#content details.fmenu", { hasText: name });
const pills = (page: Page) => page.locator("#content .fapplied .fpicked");
const sheet = (page: Page) => page.locator("#panel");

test("a filter menu keeps the keyboard on the box ticked, and Esc closes the menu before the sheet", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("mature", { hash: "pack/typescript" }));
  await page.locator('#content [data-act="detail"]').first().click();
  await expect(sheet(page)).toBeVisible();

  await menu(page, "State").locator("summary").click();
  const steer = page.locator('#content [data-f="state:steer"]');
  await steer.focus();
  await page.keyboard.press("Space");
  await expect(steer).toBeChecked();
  // The tick draws the menu again, with new counts: the keyboard stays where it was, so a second box can be ticked.
  await expect(steer).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Space");
  await expect(page.locator('#content [data-f="state:log"]')).toBeChecked();
  await expect(pills(page)).toHaveCount(2);

  await page.keyboard.press("Escape");
  await expect(page.locator("#content details.fmenu[open]")).toHaveCount(0);
  await expect(menu(page, "State").locator("summary")).toBeFocused();
  await expect(sheet(page)).toBeVisible();

  // A menu left open while the keyboard went on to the sheet: Esc closes it and leaves the keyboard where it is.
  await menu(page, "State").locator("summary").click();
  const sheetSwitch = sheet(page).locator('[role="switch"]').first();
  await sheetSwitch.focus();
  await page.keyboard.press("Escape");
  await expect(page.locator("#content details.fmenu[open]")).toHaveCount(0);
  await expect(sheetSwitch).toBeFocused();
  await expect(sheet(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(sheet(page)).toBeHidden();
});

test("“See them” on a language's pack page shows as many rules as its line counts, whatever the page had ticked", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("mature", { hash: "pack/javascript" }));
  const line = page.locator("#content").getByText(/more rules affect JavaScript code/u);
  await expect(line).toBeVisible();
  const counted = Number(/(\d+) more rules/u.exec(await line.innerText())?.[1]);
  expect(counted).toBeGreaterThan(0);

  await menu(page, "State").locator("summary").click();
  await page.locator('#content [data-f="state:off"]').check();
  await page.keyboard.press("Escape");
  await page.locator('#content [data-act="seealso"]').click();

  await expect(page).toHaveURL(/#search$/u);
  await expect(pills(page)).toHaveText(["JavaScript"]);
  // Search lists the language's rules wherever they live: every place but the JavaScript pack holds what the line counted.
  const groups = page.locator("#content .grouprow");
  await expect(groups.first()).toBeVisible();
  const elsewhere = await groups.evaluateAll(rows => rows
    .filter(row => row.querySelector(".grouplink")?.textContent?.trim() !== "JavaScript")
    .reduce((sum, row) => sum + Number(/(\d+) rules?/u.exec(row.querySelector(":scope > span")?.textContent ?? "")?.[1] ?? 0), 0));
  expect(elsewhere).toBe(counted);
});
