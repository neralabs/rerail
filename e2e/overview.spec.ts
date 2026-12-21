import type { Page } from "@playwright/test";
import { DAY, expect, SEED_NOW, test, type RerailScenarios } from "./dashboard-test.js";

const content = (page: Page) => page.locator("#content");
const tileValue = (page: Page, key: string) => content(page).locator(`[data-tile="${key}"] .v`);
const rangeButton = (page: Page, days: number) => content(page).locator(`.rollhead [data-act="range"][data-i="${days}"]`);
const topRows = (page: Page) => content(page).locator(".ovtop .row");
const recentRows = (page: Page) => content(page).locator(".ovrecent .sesrow");

/**
 * The mature scenario's figures per range, as GET /api/rules/activity measures them at SEED_NOW (e2e harness): the
 * steers that reached an agent (events, as the status lines count them) and the violations they were for, the open
 * session's declined one included. One steer covers every violation of its rule one check found, so a range can hold
 * fewer steers than steered violations (decision 0793).
 */
const MATURE = [
  { days: 0, steers: 13, violations: 14, sessions: 4 },
  { days: 7, steers: 29, violations: 31, sessions: 12 },
  { days: 30, steers: 38, violations: 42, sessions: 27 },
  { days: 9999, steers: 41, violations: 45, sessions: 30 },
];

const sinceOf = (days: number) => (days === 0 ? Date.UTC(2026, 9, 22) : days === 9999 ? 0 : SEED_NOW - days * DAY);

async function api<T>(rerail: RerailScenarios, url: string, path: string): Promise<T> {
  const response = await rerail.get(new URL(path, url).href);
  expect(response.ok()).toBe(true);
  return await response.json() as T;
}

test.describe("mature", () => {
  test("tiles follow the range: steers for the violations they were for, sessions with violations", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature"));

    for (const { days, steers, violations, sessions } of MATURE) {
      await rangeButton(page, days).click();
      await expect(rangeButton(page, days)).toHaveAttribute("aria-pressed", "true");
      await expect(tileValue(page, "steered")).toHaveText(`${steers} for ${violations} violations`);
      // Every mature session has a violation.
      await expect(tileValue(page, "sessions")).toHaveText(`${sessions} of ${sessions}`);
    }
    // Mature has sessions so no day-one welcome banner shows; its seeded computer-local rules do surface the migrations banner.
    await expect(content(page).locator(".welcome:not(.migrations)")).toHaveCount(0);
    await expect(content(page).locator(".welcome.migrations")).toHaveCount(1);
  });

  test("tiles land on the list that produced their number", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature"));
    await expect(tileValue(page, "steered")).toHaveText("29 for 31 violations");

    // Steers: History by rule, every violation, each row with its steers.
    await content(page).locator('[data-tile="steered"]').click();
    await expect(page).toHaveURL(/#history$/u);
    await expect(content(page).locator('.hchips [aria-pressed="true"]')).toHaveText("All");
    await page.goto(await rerail.dashboard("mature"));
    await content(page).locator('[data-tile="sessions"]').click();
    await expect(page).toHaveURL(/#sessions\?filter=violations$/u);
    await expect(content(page).locator('.sess aside .chip[aria-pressed="true"]')).toHaveText("With violations");
    await page.goto(await rerail.dashboard("mature"));
    // Two rules created by you: Rules on opens them, the first rule source in the sidebar. The tile links to the
    // catalog until the rules are read, so wait for its link before following it.
    await expect(content(page).locator('[data-tile="on"]')).toHaveAttribute("data-i", "created");
    await content(page).locator('[data-tile="on"]').click();
    await expect(page).toHaveURL(/#created$/u);
    // They are listed as Custom rules: named for what the list holds, not for who wrote a rule.
    await expect(content(page).locator(".ppage h2")).toHaveText("Custom rules");
    await expect(page.locator('#sidenav [data-i="created"]')).toContainText("Custom rules");

    // The wordmark in the top bar goes back to Overview.
    await page.locator(".topbar h1").getByRole("button", { name: "Rerail" }).click();
    await expect(page).toHaveURL(/#overview$/u);
  });

  test("the Most violations list ranks the range's rules and opens a rule's sheet", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature");
    const { manifest } = await rerail.scenario("mature");
    const activity = await api<{ rules: Record<string, { violations: number }> }>(rerail, url,
      `/api/rules/activity?since=${sinceOf(7)}&repository=${encodeURIComponent(manifest.primary.repositoryKey)}`);
    const counts = Object.values(activity.rules).map(a => a.violations).filter(n => n > 0).sort((a, b) => b - a);

    await page.goto(url);
    await expect(content(page).getByRole("heading", { name: "Most violations", exact: true })).toBeVisible();
    await expect(topRows(page)).toHaveCount(Math.min(10, counts.length));
    const shown = (await topRows(page).locator(".count b").allTextContents()).map(Number);
    expect(shown).toEqual(counts.slice(0, 10));

    const first = topRows(page).first();
    const id = await first.getAttribute("data-i");
    await first.locator(".rmeta").click();
    await expect(page).toHaveURL(new RegExp(`#rule/${id}$`, "u"));
    await expect(page.locator("#panel")).toBeVisible();
  });

  test("a rule's switch on Overview saves", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature"));
    const row = topRows(page).first();
    const id = await row.getAttribute("data-i");
    const sw = content(page).locator(`.ovtop .row[data-i="${id}"] .sw`);
    const before = await sw.getAttribute("aria-checked");
    const after = before === "true" ? "false" : "true";

    await sw.click();
    await expect(sw).toHaveAttribute("aria-checked", after);
    await expect(page).not.toHaveURL(/#rule\//u);
    await expect(page.locator("#toast")).toHaveClass(/show/u);
    await page.reload();
    await expect(sw).toHaveAttribute("aria-checked", after);

    // Put it back for the other tests in this worker.
    await sw.click();
    await expect(sw).toHaveAttribute("aria-checked", before!);
    await page.reload();
    await expect(sw).toHaveAttribute("aria-checked", before!);
  });

  test("Recent sessions: the range's five newest with their counts, and View all", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature");
    const { manifest } = await rerail.scenario("mature");
    const sessions = await api<{ total: number; sessions: Array<{ sessionId: string; violationCount: number }> }>(rerail, url,
      `/api/sessions?since=${sinceOf(7)}&limit=5&repository=${encodeURIComponent(manifest.primary.repositoryKey)}`);

    await page.goto(url);
    await expect(recentRows(page)).toHaveCount(5);
    expect(await recentRows(page).evaluateAll(rows => rows.map(r => r.getAttribute("data-i")))).toEqual(sessions.sessions.map(s => s.sessionId));
    // Session · Violations, the same shape as History by session.
    await expect(content(page).locator(".ovrecent .colhead")).toHaveText(/^Session\s*Violations$/u);
    expect((await recentRows(page).locator(".n b").allTextContents()).map(Number)).toEqual(sessions.sessions.map(s => s.violationCount));
    // The open session's last event is two minutes old, so it reads live.
    await expect(recentRows(page).first().locator(".when")).toHaveClass(/live/u);
    await expect(content(page).locator(".ovrecent .ghead .act button")).toContainText(String(sessions.total));

    // Today holds four sessions.
    await rangeButton(page, 0).click();
    await expect(recentRows(page)).toHaveCount(4);
    await expect(content(page).locator(".ovrecent .ghead .act button")).toContainText("4");

    const newest = manifest.primary.openSessionIds[0]!;
    await content(page).locator(`.ovrecent .sesrow[data-i="${newest}"]`).click();
    await expect(page).toHaveURL(new RegExp(`sessionId=${newest}.*#sessions$`, "u"));
  });
});

test("packs-no-session: the welcome banner, dismissed for good, and rules waiting for a session", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("packs-no-session"));
  const welcome = content(page).locator(".welcome");

  await expect(welcome).toHaveCount(1);
  await expect(welcome).not.toHaveClass(/warn/u);
  await expect(content(page).locator(".ovempty .empty")).toBeVisible();
  await expect(content(page).locator(".ovlists")).toBeHidden();
  await expect(tileValue(page, "steered")).toHaveText("0");

  await welcome.locator('[data-act="dismisswelcome"]').click();
  await expect(welcome).toHaveCount(0);
  await page.reload();
  await expect(content(page).locator(".ovempty .empty")).toBeVisible();
  await expect(content(page).locator(".welcome")).toHaveCount(0);
});

test("quiet-today: a range without violations says so and still lists the sessions active in it", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("quiet-today"));
  const { manifest } = await rerail.scenario("quiet-today");
  const [ended, open] = manifest.primary.sessionIds;

  // The open session started two days ago and logged its violation then; today it is active and logs none.
  await rangeButton(page, 0).click();
  await expect(rangeButton(page, 0)).toHaveAttribute("aria-pressed", "true");
  await expect(content(page).locator(".ovempty .empty h3")).toHaveText("No violations today.");
  await expect(content(page).locator(".ovempty .empty p").first()).toHaveText("Rerail saw none in 1 session today.");
  await expect(content(page).locator(".ovtop")).toBeHidden();
  await expect(content(page).locator(".ovrecent")).toBeVisible();
  await expect(recentRows(page)).toHaveCount(1);
  await expect(recentRows(page).first()).toHaveAttribute("data-i", open!);
  await expect(recentRows(page).first().locator(".when")).toHaveClass(/live/u);
  await expect(content(page).locator(".ovrecent .ghead .act button")).toHaveText("View all 1");

  // Since install both sessions logged a violation: the two lists, and no empty block.
  await rangeButton(page, 9999).click();
  await expect(content(page).locator(".ovempty")).toBeHidden();
  await expect(topRows(page)).toHaveCount(1);
  await expect(recentRows(page)).toHaveCount(2);
  expect(await recentRows(page).evaluateAll(rows => rows.map(r => r.getAttribute("data-i")))).toEqual([open, ended]);
});

test("no-packs: no banner; the empty block offers Add rule packs and Create a rule", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("no-packs"));
  const empty = content(page).locator(".ovempty .empty");

  await expect(empty).toBeVisible();
  await expect(content(page).locator(".welcome")).toHaveCount(0);
  await expect(empty.locator('[data-act="nav"][data-i="create"]')).toBeVisible();
  await empty.locator('[data-act="nav"][data-i="packs"]').click();
  await expect(page).toHaveURL(/#packs$/u);
});

test("stopped: the banner starts Rerail, and it stays started", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("stopped"));
  const banner = content(page).locator(".welcome.warn");

  await expect(banner).toBeVisible();
  await banner.locator('[data-act="repostart"]').click();
  await expect(banner).toHaveCount(0);
  await page.reload();
  await expect(content(page).locator(".rollup")).toBeVisible();
  await expect(content(page).locator(".welcome.warn")).toHaveCount(0);
});

test("not-set-up: its one button opens Add rule packs, where adding the suggested packs sets the repo up", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("not-set-up"));

  await expect(content(page).locator(".notsetup")).toBeVisible();
  await expect(content(page).locator(".notsetup button")).toHaveCount(1);
  await content(page).locator('.notsetup [data-act="nav"][data-i="packs"]').click();
  await expect(page).toHaveURL(/#packs$/u);
  // Add rule packs opens as cards, and none of the suggested packs is added yet.
  await expect(content(page).locator('.viewctl [data-i="cards"]')).toHaveAttribute("aria-pressed", "true");
  const addAll = content(page).locator('[data-act="addsuggested"]');
  await expect(addAll).toHaveText(/^Add all \d+$/u);
  await addAll.click();
  await expect(addAll).toHaveCount(0);
  await expect(content(page).locator(".pcard .added").first()).toBeVisible();
  await page.locator('#sidenav [data-i="overview"]').click();
  await expect(content(page).locator(".notsetup")).toHaveCount(0);
  await page.reload();
  await expect(content(page).locator(".rollup")).toBeVisible();
  await expect(content(page).locator(".notsetup")).toHaveCount(0);
});

test("multi-repo: without a repo the page lists every repo Rerail has seen, and picking one opens its Overview", async ({ page, rerail }) => {
  const { manifest } = await rerail.scenario("multi-repo");
  const scoped = new URL(await rerail.dashboard("multi-repo"));
  scoped.search = "";
  scoped.hash = "";
  await page.goto(scoped.href);

  const options = content(page).locator('.repolist [role="option"]');
  await expect(options).toHaveCount(manifest.repositories.length);
  const billing = manifest.repositories.find(r => r.repositoryKey.endsWith("acme/billing"))!;
  await content(page).locator(`.repolist [data-i="${billing.repositoryKey}"]`).click();

  await expect(page).toHaveURL(new RegExp(`repository=${encodeURIComponent(billing.repositoryKey)}`, "u"));
  await expect(content(page).locator(".rollup")).toBeVisible();
  // Set up with packs, no session yet: the welcome banner.
  await expect(content(page).locator(".welcome")).toHaveCount(1);
});
