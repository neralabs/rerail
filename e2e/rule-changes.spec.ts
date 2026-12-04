import type { Page } from "@playwright/test";
import { DAY, expect, SEED_NOW, test } from "./dashboard-test.js";

const notice = (page: Page) => page.locator("#content .ov .welcome.changed");

/**
 * The mature scenario holds two rules created by you: one added about eight days before SEED_NOW, one thirty. A browser
 * that last dismissed the notice twenty days ago is owed the newer one alone.
 */
test("a rule created by you that was added since the notice was last dismissed: Overview counts it, asks for nothing, and stays dismissed", async ({ page, rerail }) => {
  const { manifest } = await rerail.scenario("mature");
  // Set once: the dismissal below writes the same key, and a reload must not put the older time back.
  await page.addInitScript(({ key, seen }) => {
    if (localStorage.getItem(key) === null) localStorage.setItem(key, seen);
  }, { key: `rerail-rule-changes-seen:${manifest.primary.repositoryKey}`, seen: String(SEED_NOW - 20 * DAY) });
  await page.goto(await rerail.dashboard("mature"));

  await expect(notice(page)).toContainText("Your rules changed: 1 added.");
  await expect(notice(page)).toContainText("It’s in Created by you, set to Steer.");
  await expect(notice(page)).toContainText("You can delete it from its details.");
  // It asks for nothing: no button but its ✕.
  await expect(notice(page).locator("button")).toHaveCount(1);

  // Dismissed, it stays away over a reload.
  await notice(page).locator('[data-act="dismissrulechanges"]').click();
  await expect(notice(page)).toHaveCount(0);
  await page.reload();
  await expect(page.locator("#content .ov")).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
});
