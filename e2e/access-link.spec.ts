import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { expect, test } from "./dashboard-test.js";
import { oneTimeLink, type RunningScenario, scenarioDashboardUrl, seedScenarioFolder, startScenarioDaemon } from "./support/scenario-daemon.js";

/** A rule of a pack the `mature` scenario has added. */
const RULE = "eslint-no-console";

/** The poll reads every 5 s: a page recovers, or loses access, on the next read. */
const NEXT_POLL = { timeout: 15_000 };

/** The page that asks to connect this browser, with the rest of the frame hidden. */
async function expectConnectPage(page: Page, label: string): Promise<void> {
  await expect(page.locator("#content .access"), label).toContainText("Connect this browser to Rerail");
  await expect(page.locator("#content .access .cmd code"), label).toHaveText("rerail manage");
  for (const part of ["#sidenav", "#repopick", "#status", "#navToggle"]) await expect(page.locator(part), `${label}: ${part}`).toBeHidden();
}

// A browser that never opened the dashboard link: no capability in its storage, as after a bookmark or in a new
// profile. It gets the page and is told what to do; the link then admits it, and leaves the address clean.
test("a fresh browser needs the dashboard link once, which leaves no capability in the address", async ({ browser, rerail }) => {
  const { origin, accessToken } = await rerail.scenario("mature");
  const dashboard = await rerail.dashboard("mature", { hash: "settings" });
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    await page.goto(dashboard);
    // The page's own files load, but no data: no repository is listed, and the page says what to run.
    await expectConnectPage(page, "settings");
    await expect(page.locator("#content [data-repo]")).toHaveCount(0);

    // The link `rerail manage` opens carries a one-time code, which the page exchanges for the capability.
    const link = await oneTimeLink(origin, accessToken, dashboard);
    await page.goto(link);
    await expect(page.locator("#content [data-repo]").first()).toBeVisible();
    expect(new URL(page.url()).searchParams.has("rerail-access")).toBe(false);
    expect(new URL(page.url()).hash).toBe("#settings");
    // Kept for this origin alone: a reload, or a bookmark of this port, needs no link again.
    await page.goto(`${origin}/#settings`);
    await expect(page.locator("#content [data-repo]").first()).toBeVisible();
    expect(await context.cookies()).toEqual([]);
  } finally {
    await context.close();
  }
});

// A link without the capability, as copied from a coding agent's session or from another browser's address bar: no
// view may read as a repository with nothing in it, or load forever.
test("a link without the capability asks to connect the browser on every view, not that the repository is empty", async ({ browser, rerail }) => {
  const context = await browser.newContext();
  try {
    for (const hash of ["overview", "pack/typescript", "history", "sessions", `rule/${RULE}`]) {
      const page = await context.newPage();
      await page.goto(await rerail.dashboard("mature", { hash }));
      await expectConnectPage(page, hash);
      await expect(page.locator("#content"), hash).not.toContainText("Loading");
      await expect(page.locator("#content"), hash).not.toContainText("Rules on");
      await expect(page.locator("#panel"), hash).toBeHidden();
      await page.close();
    }
  } finally {
    await context.close();
  }
});

// What the page promises: once `rerail manage` connects this browser (here, its link opened in another tab), the tab
// that asked continues where its link pointed, a rule's sheet included, without a reload.
test("a tab that asked to connect the browser continues on its own once another tab connects it", async ({ browser, rerail }) => {
  const { origin, accessToken } = await rerail.scenario("mature");
  const dashboard = await rerail.dashboard("mature", { hash: `rule/${RULE}` });
  const context = await browser.newContext();
  try {
    const waiting = await context.newPage();
    await waiting.goto(dashboard);
    await expectConnectPage(waiting, "before");

    await (await context.newPage()).goto(await oneTimeLink(origin, accessToken, dashboard));

    await expect(waiting.locator("#panel"), "after").toBeVisible(NEXT_POLL);
    await expect(waiting.locator("#panel")).toContainText(RULE);
    await expect(waiting.locator("#content .access")).toHaveCount(0);
    await expect(waiting.locator("#sidenav")).toBeVisible();
    await expect(waiting).toHaveURL(new RegExp(`#rule/${RULE}$`));
  } finally {
    await context.close();
  }
});

// A browser that loses the capability while a rule's sheet is open (site data cleared, the daemon's capability
// rotated) still holds what it read: the page that asks to connect it shows alone, and the sheet comes back with it.
test("a browser that loses the capability shows only the page that asks to connect it, and gets its sheet back", async ({ page, rerail }) => {
  const { accessToken } = await rerail.scenario("mature");
  await page.goto(await rerail.dashboard("mature", { hash: `rule/${RULE}` }));
  await expect(page.locator("#panel")).toContainText(RULE);

  await page.evaluate(() => localStorage.removeItem("rerail-access"));
  await expect(page.locator("#content .access")).toBeVisible(NEXT_POLL);
  await expectConnectPage(page, "lost");
  await expect(page.locator("#panel")).toBeHidden();

  // The hidden sheet keeps its text: what shows it again is the next read.
  await page.evaluate(token => localStorage.setItem("rerail-access", token), accessToken);
  await expect(page.locator("#panel")).toBeVisible(NEXT_POLL);
  await expect(page.locator("#panel")).toContainText(RULE);
  await expect(page.locator("#content .access")).toHaveCount(0);
});

/** Has the daemon open `page` (`POST /access/open`, as `rerail manage` does) and answers the link it handed its opener. */
async function openedByDaemon(running: RunningScenario, page: string, openedFile: string): Promise<string> {
  const answer = await fetch(`${running.origin}/access/open`, {
    method: "POST", headers: { "x-rerail-access": running.accessToken, "content-type": "application/json" }, body: JSON.stringify({ page }),
  });
  expect(await answer.json()).toEqual({ opening: "system-browser" });
  return readFileSync(openedFile, "utf8").trim().split("\n").at(-1)!;
}

// As 0.2.3's kept capability did: a browser connected once stays connected when the daemon restarts, though each start
// has a new capability. The open tab carries on without a link or a reload, and the plain link set-up prints opens the
// page. Only a browser the daemon's own opener connected is remembered: one connected from a printed link, whose code
// a caller saw, asks again. Its own daemon, since a restart takes every other test's capability away.
test("a browser the daemon opened stays connected across a restart, from the plain link too, and one a printed link connected does not", async ({ browser }) => {
  test.setTimeout(240_000);
  const root = mkdtempSync(join(tmpdir(), "rerail-e2e-restart-"));
  const openedFile = join(root, "opened.txt");
  const manifest = await seedScenarioFolder("mature", join(root, "mature"));
  let running = await startScenarioDaemon(manifest, { openedFile });
  const remembered = await browser.newContext();
  const printed = await browser.newContext();
  try {
    const dashboard = scenarioDashboardUrl(running.origin, manifest.primary, `rule/${RULE}`);
    const page = await remembered.newPage();
    await page.goto(await openedByDaemon(running, dashboard, openedFile));
    await expect(page.locator("#panel")).toContainText(RULE);
    const other = await printed.newPage();
    await other.goto(await oneTimeLink(running.origin, running.accessToken, dashboard));
    await expect(other.locator("#panel")).toContainText(RULE);

    const before = running.accessToken;
    await running.stop();
    running = await startScenarioDaemon(manifest, { port: Number(new URL(dashboard).port), openedFile });
    expect(running.accessToken).not.toBe(before);

    await expect.poll(async () => await page.evaluate(() => localStorage.getItem("rerail-access")), NEXT_POLL).toBe(running.accessToken);
    await expect(page.locator("#panel")).toContainText(RULE);
    await expect(page.locator("#content .access")).toHaveCount(0);

    const plain = await remembered.newPage();
    await plain.goto(dashboard);
    await expect(plain.locator("#panel")).toContainText(RULE);
    await expect(plain.locator("#content .access")).toHaveCount(0);

    await expect(other.locator("#content .access")).toBeVisible(NEXT_POLL);
    await expectConnectPage(other, "printed link after a restart");
  } finally {
    await remembered.close();
    await printed.close();
    await running.stop();
    rmSync(root, { recursive: true, force: true });
  }
});
