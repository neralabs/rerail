import type { Page } from "@playwright/test";
import { expect, test } from "./dashboard-test.js";

/** The rule `pack-rule-not-running` installs as the complexity pack published for an earlier Rerail wrote it. */
const NOT_RUNNING = "complexity-cyclomatic-python";
/** A rule of the same pack that runs. */
const RUNNING = "complexity-cyclomatic-typescript";
/** Why the rule does not run; the pack's version, which the sentence names, is left out. */
const REASON = /This Rerail no longer runs the rule as Function complexity \S+ writes it: it tests a token that parsed files now leave out\. The pack's next version runs it again\./u;

const row = (page: Page, id: string) => page.locator(`#content .row[data-i="${id}"]`);
const sheet = (page: Page) => page.locator("#panel");

test("a pack rule this Rerail no longer runs says so in its row, with why in its hover, its switch held off", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("pack-rule-not-running", { hash: "pack/complexity" }));

  // Its enforcement tag says why it does nothing; its switch reads off and can't be turned until it runs again.
  const tag = row(page, NOT_RUNNING).locator(".enftag");
  await expect(tag).toHaveClass(/\bnone\b/u);
  await expect(tag).toHaveText("Needs pack update");
  await expect(tag).toHaveAttribute("title", REASON);
  const toggle = row(page, NOT_RUNNING).locator('[role="switch"]');
  await expect(toggle).toHaveAttribute("aria-checked", "false");
  await expect(toggle).toHaveAttribute("aria-disabled", "true");
  await expect(row(page, NOT_RUNNING)).not.toHaveClass(/\boff\b/u);

  // The pack's other rules run.
  await expect(row(page, RUNNING).locator(".enftag")).not.toHaveClass(/\bnone\b/u);
  await expect(row(page, RUNNING).locator('[role="switch"]')).not.toHaveAttribute("aria-disabled", "true");
});

test("its sheet says why it isn't running, holds Off, and keeps Rerail's reason under Details", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("pack-rule-not-running", { hash: `rule/${NOT_RUNNING}` }));

  const notice = sheet(page).locator(".enfsay .welcome.nrbanner");
  await expect(notice).toContainText("Not running in this version of Rerail.");
  await expect(notice).toContainText("rerail update");
  await expect(notice.locator("details.said")).toContainText(REASON);
  await expect(sheet(page).locator('.enfctl [data-i="off"]')).toHaveAttribute("aria-pressed", "true");
  await expect(sheet(page).locator('.enfctl [data-i="steer"]')).toHaveAttribute("aria-disabled", "true");
});

test("a pack rule that runs has no such notice in its sheet", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("pack-rule-not-running", { hash: `rule/${RUNNING}` }));

  await expect(sheet(page)).toContainText(RUNNING);
  await expect(sheet(page).locator(".welcome.nrbanner")).toHaveCount(0);
});
