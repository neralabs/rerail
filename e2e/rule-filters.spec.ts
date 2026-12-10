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

test("“See them” on a language's pack page opens the language's page, with as many rules as its line counts, whatever the page had ticked", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("mature", { hash: "pack/javascript" }));
  const line = page.locator("#content").getByText(/more rules affect JavaScript and TypeScript code/u);
  await expect(line).toBeVisible();
  const counted = Number(/(\d+) more rules/u.exec(await line.innerText())?.[1]);
  expect(counted).toBeGreaterThan(0);

  await menu(page, "State").locator("summary").click();
  await page.locator('#content [data-f="state:off"]').check();
  await page.keyboard.press("Escape");
  await page.locator('#content [data-act="seealso"]').click();

  await expect(page).toHaveURL(/#language\/javascript$/u);
  // The language's page starts with no filter: the pack page's tick stayed behind.
  await expect(pills(page)).toHaveCount(0);
  // It lists the language's rules wherever they live: every place but the JavaScript pack holds what the line counted.
  // A place's heading counts all its rules, then how many are listed here when that is fewer ("2 shown").
  const groups = page.locator("#content .grouprow");
  await expect(groups.first()).toBeVisible();
  const elsewhere = await groups.evaluateAll(rows => rows
    .filter(row => row.querySelector(".gname")?.textContent?.trim() !== "JavaScript")
    .reduce((sum, row) => {
      const meta = (row.querySelector(".gmeta")?.textContent ?? "").replaceAll(",", "");
      return sum + Number((/(\d+) shown/u.exec(meta) ?? /of (\d+) rules?/u.exec(meta))?.[1] ?? 0);
    }, 0));
  expect(elsewhere).toBe(counted);
});

test("the Tag filter names each pack tag in words, the applied line says the same name, and a rule's details list its tags so", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("mature", { hash: "pack/typescript" }));
  await menu(page, "Tag").locator("summary").click();
  const types = page.locator('#content [data-f="tag:types"]');
  await expect(types.locator("xpath=..")).toContainText("Types");
  await types.click();
  await expect(types).toBeChecked();
  await expect(pills(page)).toHaveCount(1);
  await expect(pills(page).first()).toContainText("Types");
  await page.keyboard.press("Escape");

  await page.locator('#content [data-act="detail"]').first().click();
  await expect(sheet(page)).toContainText(/Tags\s*(?:[A-Z][a-z ]+, )*Types/u);
});
