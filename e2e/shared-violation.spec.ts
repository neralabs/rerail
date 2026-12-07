import type { Page } from "@playwright/test";
import { expect, test } from "./dashboard-test.js";

/**
 * `shared-violation`: two sessions, each with one violation of its own, and one found in a change both made
 * (attribution `tie`) whose steer reached the newer session only.
 */
const RULE = "typescript-eslint-no-unused-expressions";
const content = (page: Page) => page.locator("#content");
const sharedPath = "src/cart/shared.ts";

test.describe("A violation two sessions share", () => {
  test("counts in each session's row, which says how many are shared, and the caption says why they add up to more", async ({ page, rerail }) => {
    const { manifest } = await rerail.scenario("shared-violation");
    await page.goto(await rerail.dashboard("shared-violation", { hash: "overview" }));

    const rows = content(page).locator(".ovrecent .sesrow");
    await expect(rows).toHaveCount(2);
    for (const id of manifest.sessionIds) {
      const cell = content(page).locator(`.ovrecent .sesrow[data-i="${id}"] .n`);
      await expect(cell.locator("b")).toHaveText("2");
      await expect(cell.locator(".sh")).toHaveText("1 shared");
    }
    await expect(content(page).locator(".ovrecent")).toContainText("A shared violation counts in each session it was shared by.");
  });

  test("History by rule names both sessions under the shared row, and keeps them through a redraw", async ({ page, rerail }) => {
    const { manifest } = await rerail.scenario("shared-violation");
    await page.goto(await rerail.dashboard("shared-violation", { hash: `history?rule=${RULE}` }));

    const shared = content(page).locator(".hist .ev").filter({ hasText: sharedPath });
    const agents = shared.locator(".hclaim .open");
    await expect(shared.locator(":scope > .open")).toHaveText("Shared");
    await expect(agents).toHaveCount(2);
    await expect.poll(() => agents.evaluateAll(buttons => buttons.map(button => button.getAttribute("data-i")))).toEqual(manifest.sessionIds);

    // Another range redraws the same rows: the row's own button must not take over an agent's.
    await content(page).locator('.rangectl button[data-i="30"]').click();
    await content(page).locator('.rangectl button[data-i="7"]').click();
    await expect(agents).toHaveCount(2);
    await expect(agents).not.toContainText(["Shared"]);
    await expect.poll(() => agents.evaluateAll(buttons => buttons.map(button => button.getAttribute("data-i")))).toEqual(manifest.sessionIds);
  });

  test("the session its steer never reached reads Not sent and Rerail found, with Shared by and a shared count", async ({ page, rerail }) => {
    const { manifest } = await rerail.scenario("shared-violation");
    const older = manifest.sessionIds[0]!;
    const url = new URL(await rerail.dashboard("shared-violation", { hash: "sessions" }));
    url.searchParams.set("sessionId", older);
    await page.goto(url.href);

    await expect(content(page).locator(".shead .stats")).toContainText("1 shared");
    const card = content(page).locator(".corr").filter({ hasText: sharedPath });
    await expect(card.locator(".badge.outcome")).toHaveText("Not sent");
    await expect(card.locator(".badge.shared")).toBeVisible();
    await expect(card.locator("dt.nera")).toHaveText("Rerail found");
    await expect(card.locator("dd.shared .open")).toHaveCount(2);

    // Its own violation was steered: its card says what Rerail told the agent.
    const own = content(page).locator(".corr").filter({ hasNotText: sharedPath });
    await expect(own.locator(".badge.outcome")).toHaveText("Steered");
    await expect(own.locator("dt.nera")).toHaveText("Rerail said");
  });
});
