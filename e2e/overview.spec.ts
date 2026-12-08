import type { Page } from "@playwright/test";
import { DAY, expect, MINUTE, SEED_NOW, test, type RerailScenarios, type ScenarioManifest } from "./dashboard-test.js";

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

/** A repository the scenario seeds, by the end of its key. */
function seeded(manifest: ScenarioManifest, ending: string) {
  const repository = manifest.repositories.find(repo => repo.repositoryKey.endsWith(ending));
  if (repository === undefined) throw new Error(`Expected the ${ending} repository`);
  return repository;
}

async function redrawRange(page: Page, days: number) {
  await rangeButton(page, days).evaluate(button => {
    if (!(button instanceof HTMLButtonElement)) throw new Error("Expected a range button");
    button.click();
  });
}

test.describe("mature", () => {
  test("tiles follow the range: steers for the violations they were for, sessions with violations", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature"));

    for (const { days, steers, violations, sessions } of MATURE) {
      await rangeButton(page, days).click();
      await expect(rangeButton(page, days)).toHaveAttribute("aria-pressed", "true");
      await expect(tileValue(page, "steered")).toHaveText(`${steers} for ${violations} violations`);
      // Every mature session logs a violation.
      await expect(tileValue(page, "sessions")).toHaveText(`${sessions} of ${sessions}`);
    }
    await expect(content(page).locator(".welcome")).toHaveCount(0);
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
    // Two rules created by you: once the rules are read, Rules on opens Custom rules.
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

  test("Most violations logged ranks the range's rules and opens a rule's sheet", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature");
    const { manifest } = await rerail.scenario("mature");
    const activity = await api<{ rules: Record<string, { violations: number }> }>(rerail, url,
      `/api/rules/activity?since=${sinceOf(7)}&repository=${encodeURIComponent(manifest.primary.repositoryKey)}`);
    const counts = Object.values(activity.rules).map(a => a.violations).filter(n => n > 0).sort((a, b) => b - a);

    await page.goto(url);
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

test("Rules on waits for the rules before opening Custom rules", async ({ page, rerail }) => {
  const { promise: waiting, resolve: release } = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/repository/rules", async route => {
    await waiting;
    await route.continue();
  });

  const on = content(page).getByRole("button", { name: "Rules on" });
  try {
    await page.goto(await rerail.dashboard("mature"));
    // Send the click now rather than letting Playwright wait for the button to become enabled.
    await on.click({ force: true });
    await expect(page).toHaveURL(/#overview$/u);
    await expect(on).toBeDisabled();
    await expect(on).not.toContainText(/\p{Decimal_Number}/u, { useInnerText: true });
  } finally {
    release();
  }

  await expect(on).toContainText(/\b[\d,]+ of [\d,]+\b/u, { useInnerText: true });
  await expect(on).toBeEnabled();
  await on.click();
  await expect(page).toHaveURL(/#created$/u);
  await expect(content(page).getByRole("heading", { name: "Custom rules" })).toBeVisible();
});

test("Rules on waits for the whole first Overview read, including Recent sessions", async ({ page, rerail }) => {
  const requested = Promise.withResolvers<void>();
  const recent = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/sessions", async route => {
    requested.resolve();
    await recent.promise;
    await route.continue();
  });

  const on = content(page).getByRole("button", { name: "Rules on" });
  const dashboard = await rerail.dashboard("mature");
  try {
    const answers = ["/api/repository/rules", "/api/rule-packs"].map(path => page.waitForResponse(response =>
      response.ok() && new URL(response.url()).pathname === path));
    const activity = page.waitForResponse(response => {
      const url = new URL(response.url());
      return response.ok() && url.pathname === "/api/rules/activity" && url.searchParams.get("since") === String(sinceOf(7));
    });
    const [responses] = await Promise.all([Promise.all([...answers, activity]), page.goto(dashboard), requested.promise]);
    for (const response of responses) expect(await response.finished()).toBeNull();
    await redrawRange(page, 7);
    await expect(on).toBeDisabled();
    await expect(on).not.toContainText(/\p{Decimal_Number}/u, { useInnerText: true });
  } finally {
    recent.resolve();
  }
  await expect(on).toBeEnabled();
  await on.click();
  await expect(page).toHaveURL(/#created$/u);
  await expect(content(page).getByRole("heading", { name: "Custom rules" })).toBeVisible();
});

test("Overview waits for activity after Settings before showing a welcome or counts", async ({ page, rerail }) => {
  const entered = Promise.withResolvers<void>();
  const hold = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rules/activity", async route => {
    entered.resolve();
    await hold.promise;
    await route.continue();
  });

  const tiles = ["Steers", "Sessions with violations logged", "Rules with violations logged"]
    .map(name => content(page).getByRole("button", { name }));
  try {
    await page.goto(await rerail.dashboard("mature", { hash: "settings" }));
    await expect(page.locator("#statusText")).toHaveText("Live");
    await page.locator("#sidenav").getByRole("button", { name: "Overview" }).click();
    await entered.promise;
    await expect(content(page).getByRole("button", { name: "Rules on" })).toBeEnabled();
    for (const tile of tiles) {
      await expect(tile).toBeDisabled();
      await expect(tile).not.toContainText(/\p{Decimal_Number}/u, { useInnerText: true });
    }
    await expect(content(page).getByText(/^Hi! Rerail is on/u)).toBeHidden();
    await expect(content(page).getByRole("heading", { name: "No sessions yet." })).toBeHidden();
  } finally {
    hold.resolve();
  }

  for (const tile of tiles) await expect(tile).toBeEnabled();
  await expect(tileValue(page, "steered")).toHaveText("29 for 31 violations");
  for (const key of ["sessions", "fired"]) {
    await expect(tileValue(page, key)).toHaveText(/[1-9][\d,]* of [\d,]+/u);
  }
  await expect(content(page).getByRole("heading", { name: "Most violations logged" })).toBeVisible();
  await expect(content(page).getByRole("heading", { name: "Recent sessions" })).toBeVisible();
});

test("Overview lists wait for the selected range before showing counts", async ({ page, rerail }) => {
  const reply = Promise.withResolvers<void>();
  const rangeReads = ["/api/rules/activity", "/api/sessions"];
  await page.route(url => rangeReads.includes(url.pathname) && url.searchParams.get("since") === String(sinceOf(30)), async route => {
    await reply.promise;
    await route.continue();
  });

  const ranking = content(page).getByRole("heading", { name: "Most violations logged" });
  const recent = content(page).getByRole("heading", { name: "Recent sessions" });
  const url = await rerail.dashboard("mature");
  const { manifest } = await rerail.scenario("mature");
  const activity = await api<{ rules: Record<string, { violations: number }> }>(rerail, url,
    `/api/rules/activity?since=${sinceOf(30)}&repository=${encodeURIComponent(manifest.primary.repositoryKey)}`);
  const counts = Object.values(activity.rules).map(a => a.violations).filter(n => n > 0).sort((a, b) => b - a);

  try {
    await page.goto(url);
    await expect(ranking).toBeVisible();
    await expect(recent).toBeVisible();
    await expect(topRows(page).first()).toBeVisible();
    await expect(recentRows(page).first()).toBeVisible();
    await expect(content(page).getByRole("button", { name: "View all 12" })).toBeVisible();
    await rangeButton(page, 30).click();
    await expect(rangeButton(page, 30)).toHaveAttribute("aria-pressed", "true");
    await expect(topRows(page).filter({ visible: true })).toHaveCount(0);
    await expect(recentRows(page).filter({ visible: true })).toHaveCount(0);
    await expect(content(page).getByRole("button", { name: /^View all [\d,]+$/u })).toHaveCount(0);
  } finally {
    reply.resolve();
  }
  await expect(ranking).toBeVisible();
  await expect(recent).toBeVisible();
  await expect(content(page).getByRole("button", { name: "View all 27" })).toBeVisible();
  expect((await topRows(page).locator(".count b").allTextContents()).map(Number)).toEqual(counts.slice(0, 10));
});

test("the rolling range remains usable when its next window is still out", async ({ page, rerail }) => {
  const nextSince = String(sinceOf(7) + 10 * MINUTE);
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === nextSince, async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });

  const steered = content(page).getByRole("button", { name: "Steers" });
  try {
    await page.goto(await rerail.dashboard("mature"));
    await expect(steered).toContainText("29 for 31 violations", { useInnerText: true });
    await steered.focus();
    await page.clock.setFixedTime(SEED_NOW + 10 * MINUTE);
    await redrawRange(page, 7);
    await requested.promise;
    await expect(steered).toBeEnabled();
    await expect(steered).toBeFocused();
    await expect(steered).toContainText("29 for 31 violations", { useInnerText: true });
    await expect(content(page).getByRole("heading", { name: "Most violations logged" })).toBeVisible();
    await expect(content(page).getByRole("button", { name: "View all 12" })).toBeVisible();
  } finally {
    reply.resolve();
  }
});

test("Today waits for the new day's activity at midnight", async ({ page, rerail }) => {
  const midnight = sinceOf(0) + DAY;
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === String(midnight), async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });

  const steered = content(page).getByRole("button", { name: "Steers" });
  try {
    await page.goto(await rerail.dashboard("mature"));
    await rangeButton(page, 0).click();
    await expect(steered).toContainText("13 for 14 violations", { useInnerText: true });
    await page.clock.setFixedTime(midnight);
    await redrawRange(page, 0);
    await requested.promise;
    await expect(steered).toBeDisabled();
    await expect(steered).not.toContainText(/\p{Decimal_Number}/u, { useInnerText: true });
  } finally {
    reply.resolve();
  }
  await expect(steered).toBeEnabled();
  await expect(tileValue(page, "steered")).toHaveText("0");
});

test("Recent sessions waits for its selected range even after the ranking answers", async ({ page, rerail }) => {
  const since = String(sinceOf(30));
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/sessions" && url.searchParams.get("since") === since, async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });

  const steered = content(page).getByRole("button", { name: "Steers" });
  const recent = content(page).getByRole("heading", { name: "Recent sessions" });
  try {
    await page.goto(await rerail.dashboard("mature"));
    await expect(content(page).getByRole("button", { name: "View all 12" })).toBeVisible();
    await rangeButton(page, 30).click();
    await requested.promise;
    // The 30-day figure proves activity is already in without assuming how the browser reads its body.
    await expect.poll(async () => {
      await redrawRange(page, 30);
      return steered.innerText();
    }).toContain("38 for 42 violations");
    await expect(topRows(page).first()).toBeVisible();
    await expect(recentRows(page).filter({ visible: true })).toHaveCount(0);
    await expect(content(page).getByRole("button", { name: /^View all [\d,]+$/u })).toHaveCount(0);
  } finally {
    reply.resolve();
  }
  await expect(recent).toBeVisible();
  await expect(recentRows(page).first()).toBeVisible();
  await expect(content(page).getByRole("button", { name: "View all 27" })).toBeVisible();
});

test("Recent sessions keeps showing rows when two ranges return the same tag", async ({ page, rerail }) => {
  const url = await rerail.dashboard("stopped");
  const { manifest } = await rerail.scenario("stopped");
  const sessions = (days: number) => new URL(
    `/api/sessions?since=${sinceOf(days)}&limit=5&repository=${encodeURIComponent(manifest.primary.repositoryKey)}`, url,
  ).href;
  const [week, month] = await Promise.all([rerail.get(sessions(7)), rerail.get(sessions(30))]);
  expect(week.ok() && month.ok()).toBe(true);
  const tag = week.headers().etag;
  expect(tag).toBeTruthy();
  expect(month.headers().etag).toBe(tag);

  const all = content(page).getByRole("button", { name: "View all 2" });
  const visibleSessionIds = () => recentRows(page).filter({ visible: true }).evaluateAll(rows => rows.map(row => row.getAttribute("data-i")));
  await page.goto(url);
  await expect(all).toBeVisible();
  await expect.poll(async () => (await visibleSessionIds()).sort()).toEqual([...manifest.sessionIds].sort());
  await rangeButton(page, 30).click();
  await expect(all).toBeVisible();
  await expect(content(page).locator(".ovrecent .ghead p")).toContainText("last 30 days");
  await expect.poll(async () => (await visibleSessionIds()).sort()).toEqual([...manifest.sessionIds].sort());
});

test("activity tiles wait for the selected range when its reply follows an older one", async ({ page, rerail }) => {
  const activityRead = (days: number) => ({
    since: String(sinceOf(days)),
    requested: Promise.withResolvers<void>(),
    reply: Promise.withResolvers<void>(),
  });
  const week = activityRead(7);
  const month = activityRead(30);
  for (const { since, requested, reply } of [week, month]) {
    await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === since, async route => {
      requested.resolve();
      await reply.promise;
      await route.continue();
    });
  }

  const steered = content(page).getByRole("button", { name: "Steers" });
  const sessions = content(page).getByRole("button", { name: "Sessions with violations logged" });
  const fired = content(page).getByRole("button", { name: "Rules with violations logged" });
  const thirtyDays = content(page).getByRole("button", { name: "30 days", exact: true });
  try {
    await page.goto(await rerail.dashboard("mature", { hash: "settings" }));
    await expect(page.locator("#statusText")).toHaveText("Live");
    await page.locator("#sidenav").getByRole("button", { name: "Overview" }).click();
    await week.requested.promise;
    await thirtyDays.click();
    week.reply.resolve();
    await month.requested.promise;
    // The new poll has started, so the 7-day read ended. Draw while the 30-day reply is still held.
    await redrawRange(page, 30);
    await expect(thirtyDays).toHaveAttribute("aria-pressed", "true");
    for (const tile of [steered, sessions, fired]) {
      await expect(tile).toBeDisabled();
      await expect(tile).not.toContainText(/\p{Decimal_Number}/u, { useInnerText: true });
    }
  } finally {
    week.reply.resolve();
    month.reply.resolve();
  }

  await expect(steered).toBeEnabled();
  await expect(steered).toContainText("38 for 42 violations", { useInnerText: true });
  await expect(sessions).toContainText("27 of 27", { useInnerText: true });
});

type ActivityReply = { rules: Record<string, { violations: number }> };

const statCards = (page: Page, period: RegExp) => page.locator("#panel .pstats > div").filter({ has: page.getByText(period) });
const loggedCard = (page: Page, period: RegExp) => statCards(page, period).filter({ has: page.getByText(/\blogged\b/iu) });
const sinceInstall = /\bsince install\b/iu;
const countText = (count: number) => new RegExp(`(?<![\\d,])${count.toLocaleString("en-US")}(?![\\d,])`, "u");

async function activityAt(rerail: RerailScenarios, dashboard: string, since: string) {
  const query = new URLSearchParams({ since, repository: new URL(dashboard).searchParams.get("repository") ?? "" });
  return await api<ActivityReply>(rerail, dashboard, `/api/rules/activity?${query}`);
}

test("Custom rules and a rule's sheet wait for the selected range before counting violations", async ({ page, rerail }) => {
  const since = String(sinceOf(30));
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === since, async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });
  const url = await rerail.dashboard("mature");
  const [month, all] = await Promise.all([activityAt(rerail, url, since), activityAt(rerail, url, "0")]);

  const on = content(page).getByRole("button", { name: "Rules on" });
  const rows = content(page).locator(".ppage .row");
  const share = content(page).locator(".ppage .shr");
  const range = /\blast 30 days\b/iu;
  const rangeCards = statCards(page, range);
  let ids: string[] = [];
  let target: { id: string; month: number; all: number };
  try {
    await page.goto(url);
    await expect(on).toBeEnabled();
    await rangeButton(page, 30).click();
    await requested.promise;
    await on.click();
    await expect(page).toHaveURL(/#created$/u);
    await expect(rows.first()).toBeVisible();
    await expect(share).toBeHidden();
    await expect(rows.locator(".count b").filter({ hasText: /\p{Decimal_Number}/u })).toHaveCount(0);
    ids = await rows.evaluateAll(list => list.map(row => row.getAttribute("data-i") ?? ""));
    const figures = ids.map(id => ({ id, month: month.rules[id]?.violations ?? 0, all: all.rules[id]?.violations ?? 0 }))
      .find(rule => rule.month > 0 && rule.all > 1);
    if (figures === undefined) throw new Error("Expected a custom rule with recent violations and more than one since install");
    target = figures;
    await content(page).locator(`.ppage .row[data-i="${target.id}"] .t`).click();
    await expect(loggedCard(page, sinceInstall)).toContainText(countText(target.all), { useInnerText: true });
    await expect(rangeCards).toHaveCount(2);
    await expect(rangeCards.locator(".num").filter({ hasText: /\p{Decimal_Number}/u })).toHaveCount(0);
  } finally {
    reply.resolve();
  }

  await expect(loggedCard(page, range).locator(".num")).toHaveText(target.month.toLocaleString("en-US"));
  await expect(loggedCard(page, sinceInstall)).toContainText(countText(target.all), { useInnerText: true });
  const logged = ids.reduce((sum, id) => sum + (month.rules[id]?.violations ?? 0), 0);
  await expect(share).toHaveText(new RegExp(`^${logged} of [\\d,]+ `, "u"));
  await expect(share).toHaveAttribute("title", /in the last 30 days/u);
});

test("a known rule opened from Settings waits for its since-install figure", async ({ page, rerail }) => {
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === "0", async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });
  const url = await rerail.dashboard("mature", { hash: "settings" });
  const id = "storefront-no-raw-fetch";
  const all = await activityAt(rerail, url, "0");
  const expected = all.rules[id]?.violations ?? 0;
  expect(expected).toBeGreaterThan(1);
  const panel = page.locator("#panel");
  try {
    await page.goto(url);
    await expect(page.locator("#statusText")).toHaveText("Live");
    await page.locator("#sidenav").getByRole("button", { name: /Custom rules/u }).click();
    await requested.promise;
    await content(page).locator(`.row[data-i="${id}"] .t`).click();
    await expect(panel.getByRole("heading", { name: "Recent history" })).toBeVisible();
    await expect(loggedCard(page, sinceInstall)).toBeVisible();
    await expect(loggedCard(page, sinceInstall)).not.toContainText(/\p{Decimal_Number}/u, { useInnerText: true });
    await expect(panel.locator(".pstats-none")).toBeHidden();
  } finally {
    reply.resolve();
  }
  await expect(loggedCard(page, sinceInstall)).toContainText(countText(expected), { useInnerText: true });
});

test("a rule row does not say it never ran while the all-time read is pending", async ({ page, rerail }) => {
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === "0", async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });
  const rules = content(page);
  const count = (id: string) => rules.locator(`.row[data-i="${id}"] .count`);
  const older = count("typescript-eslint-no-empty-object-type");
  try {
    await page.goto(await rerail.dashboard("mature", { hash: "settings" }));
    await expect(page.locator("#statusText")).toHaveText("Live");
    await page.locator('#sidenav [data-i="pack/typescript"]').click();
    await requested.promise;
    const search = rules.getByRole("searchbox");
    await expect.poll(async () => {
      await search.dispatchEvent("input");
      return count("typescript-eslint-no-non-null-assertion").innerText();
    }).toMatch(/[1-9]/u);
    await expect(older).not.toHaveAttribute("title", "Not run yet.");
  } finally {
    reply.resolve();
  }
  await expect(older).toHaveText("0");
});

test("a rule sheet waits for its own recent history before saying the range is empty", async ({ page, rerail }) => {
  const id = "storefront-no-raw-fetch";
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/violations" && url.searchParams.get("ruleId") === id, async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });
  const recent = page.locator("#panel section").filter({ has: page.getByRole("heading", { name: "Recent history" }) });
  try {
    await page.goto(await rerail.dashboard("mature", { hash: "created" }));
    await expect(page.locator("#statusText")).toHaveText("Live");
    await content(page).locator(`.row[data-i="${id}"] .t`).click();
    await requested.promise;
    await expect(recent).toBeVisible();
    await expect(recent.getByText("Nothing in this range.")).toBeHidden();
    await expect(recent.getByText("None yet.")).toBeHidden();
  } finally {
    reply.resolve();
  }
  await expect(recent.getByRole("button", { name: /in History$/u })).toBeVisible();
});

test("Has violations waits for activity before reporting the rules shown", async ({ page, rerail }) => {
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === String(sinceOf(30)), async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });
  const rules = content(page).locator(".ppage");
  const filter = rules.getByLabel("Filter rules");
  const row = rules.locator('.row[data-i="eslint-no-console"]');
  try {
    await page.goto(await rerail.dashboard("mature"));
    await expect(tileValue(page, "steered")).toHaveText("29 for 31 violations");
    await rangeButton(page, 30).click();
    await requested.promise;
    await page.locator('#sidenav [data-i="pack/javascript"]').click();
    await expect(row).toBeVisible();
    await filter.selectOption({ label: "Has violations" });
    await expect(filter.locator("option:checked")).toHaveText("Has violations");
    await expect(rules.getByText("No matches.")).toBeHidden();
    await expect(rules.getByText(/\b0 of [\d,]+ shown/u)).toBeHidden();
    await expect(rules.getByText(/Loading violations/u)).toBeVisible();
  } finally {
    reply.resolve();
  }
  await expect(row).toBeVisible();
  await expect(rules.getByText(/Loading violations/u)).toBeHidden();
  await expect(filter.locator("option:checked")).toHaveText("Has violations");
  await rules.getByRole("searchbox").fill("a rule that does not exist");
  await expect(rules.getByText("No matches.")).toBeVisible();
  await expect(rules.getByText(/\b0 of [\d,]+ shown/u)).toBeVisible();
});

test("a failed poll keeps the tiles' figures and links", async ({ page, rerail }) => {
  const destinations = [
    { key: "steered", label: "Steers", hash: "#history", heading: "History by rule" },
    { key: "sessions", label: "Sessions with violations logged", hash: "#sessions?filter=violations", heading: "History by session" },
    { key: "fired", label: "Rules with violations logged", hash: "#history", heading: "History by rule" },
    { key: "on", label: "Rules on", hash: "#created", heading: "Custom rules" },
  ];
  const status = page.locator("#statusText");
  await page.goto(await rerail.dashboard("mature"));
  await expect(tileValue(page, "steered")).toHaveText("29 for 31 violations");
  await expect(tileValue(page, "sessions")).toHaveText("12 of 12");
  await expect(status).toHaveText("Live");
  const tiles = await Promise.all(destinations.map(async destination => {
    const value = tileValue(page, destination.key);
    await expect(value).toHaveText(destination.key === "steered" ? "29 for 31 violations" : /[1-9][\d,]* of [1-9][\d,]*/u);
    return { ...destination, figure: await value.innerText() };
  }));

  await page.route(url => url.pathname === "/api/repository/rules", route => route.abort());
  await redrawRange(page, 7);
  await expect(status).toHaveText(/^(Reconnecting…|Daemon not responding)$/u);
  for (const { key, label, hash, heading, figure } of tiles) {
    await expect(tileValue(page, key)).toHaveText(figure);
    const link = content(page).getByRole("button", { name: label, exact: false });
    await expect(link).toBeEnabled();
    await link.click();
    await expect(page).toHaveURL(url => url.hash === hash);
    await expect(content(page).getByRole("heading", { name: heading, exact: true })).toBeVisible();
    if (key !== "on") await page.locator("#sidenav").getByRole("button", { name: "Overview" }).click();
  }
});

test("redrawing Overview does not undo a History link", async ({ page, rerail }) => {
  await page.goto(await rerail.dashboard("mature"));
  await expect(content(page).getByRole("button", { name: "Steers" })).toBeEnabled();
  const sinceInstall = content(page).getByRole("button", { name: "Since install", exact: true });

  // The range click queues a render before the browser dispatches hashchange.
  await sinceInstall.evaluate(button => {
    if (!(button instanceof HTMLButtonElement)) throw new Error("Expected a range button");
    location.hash = "#history";
    button.click();
  });

  await expect(page).toHaveURL(/#history$/u);
  await expect(content(page)).toHaveAttribute("data-view", "history");
  await expect(sinceInstall).toHaveAttribute("aria-pressed", "true");

  await page.goBack();
  await expect(content(page)).toHaveAttribute("data-view", "overview");
  await page.goForward();
  await expect(content(page)).toHaveAttribute("data-view", "history");
  await content(page).getByRole("button", { name: "Steered", exact: true }).click();
  await expect(page).toHaveURL(/#history\?outcome=steered$/u);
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

  // Restore the stopped repository for other tests in this worker.
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  const repoSwitch = content(page).getByRole("switch", { name: /^Rerail in /u });
  await expect(repoSwitch).toBeChecked();
  await repoSwitch.click();
  await expect(repoSwitch).not.toBeChecked();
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

  const history = page.locator('#sidenav [data-i="history"]');
  await history.click();
  await expect(page).toHaveURL(/#history$/u);
  await page.locator("#repopick .repopill").click();
  const { repositoryKey } = manifest.primary;
  await page.locator(`#repolayer [role="option"][data-i="${repositoryKey}"]`).click();
  await expect(content(page)).toHaveAttribute("data-view", "overview");
  await history.click();
  await expect(page).toHaveURL(url => url.searchParams.get("repository") === repositoryKey && url.hash === "#history");
});

test("Back across repositories restores the selected session, not the newest", async ({ page, rerail }) => {
  const { manifest } = await rerail.scenario("multi-repo");
  const primary = manifest.primary.repositoryKey;
  const billing = seeded(manifest, "acme/billing");
  await page.goto(await rerail.dashboard("multi-repo", { hash: "sessions" }));
  const sessions = content(page).locator(".sess aside button.srow");
  const selected = content(page).locator(".shead");
  const chip = content(page).getByRole("button", { name: "With violations", exact: true });
  await chip.click();
  const older = sessions.nth(1);
  const id = await older.getAttribute("data-i");
  const newest = await sessions.first().getAttribute("data-i");
  if (!id || !newest) throw new Error("Expected two sessions in the list");
  expect(id).not.toBe(newest);
  await expect(selected).toHaveAttribute("data-session", newest);
  const sessionUrl = (url: URL) => url.searchParams.get("repository") === primary
    && url.searchParams.get("sessionId") === id && url.hash === "#sessions?filter=violations";
  await older.click();
  await expect(page).toHaveURL(sessionUrl);
  await expect(selected).toHaveAttribute("data-session", id);

  await page.locator("#repopick").getByRole("button").click();
  await page.locator(`#repolayer [role="option"][data-i="${billing.repositoryKey}"]`).click();
  await expect(page).toHaveURL(url => url.searchParams.get("repository") === billing.repositoryKey && url.hash === "#overview");
  const returning = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/sessions" && url.searchParams.get("repository") === primary, async route => {
    returning.resolve();
    await reply.promise;
    await route.continue();
  });
  try {
    await page.goBack();
    await returning.promise;
    await expect(content(page)).toHaveAttribute("data-view", "sessions");
    await expect(page).toHaveURL(sessionUrl);
  } finally {
    reply.resolve();
  }
  await expect(selected).toHaveAttribute("data-session", id);
  await expect(chip).toHaveAttribute("aria-pressed", "true");
  await expect(page).toHaveURL(sessionUrl);
});

test("Back and Forward between repositories let links update the address", async ({ page, rerail }) => {
  const { manifest } = await rerail.scenario("multi-repo");
  const primary = manifest.primary.repositoryKey;
  const billing = seeded(manifest, "acme/billing");
  const sidenav = page.locator("#sidenav");
  const history = sidenav.getByRole("button", { name: "By rule", exact: true });
  const overview = sidenav.getByRole("button", { name: "Overview", exact: true });
  const at = (key: string, view: string) => (url: URL) => url.searchParams.get("repository") === key && url.hash === `#${view}`;
  const picker = page.locator("#repopick");
  const switchRepo = picker.getByRole("button");
  const repositories = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/repositories", async route => {
    await repositories.promise;
    await route.continue();
  });

  try {
    await page.goto(await rerail.dashboard("multi-repo"));
    await history.click();
    await expect(page).toHaveURL(at(primary, "history"));
    await picker.locator(".repopill").click({ force: true });
    await expect(page.getByRole("listbox", { name: "Repos" })).toBeHidden();
    await expect(page).toHaveURL(at(primary, "history"));
  } finally {
    repositories.resolve();
  }
  await switchRepo.click();
  await page.locator(`#repolayer [role="option"][data-i="${billing.repositoryKey}"]`).click();
  await expect(page).toHaveURL(at(billing.repositoryKey, "overview"));
  await page.goBack();
  await expect(content(page)).toHaveAttribute("data-view", "history");
  await overview.click();
  await expect(page).toHaveURL(at(primary, "overview"));

  await history.click();
  await expect(page).toHaveURL(at(primary, "history"));
  await page.goForward();
  await expect(content(page)).toHaveAttribute("data-view", "overview");
  await history.click();
  await expect(page).toHaveURL(at(billing.repositoryKey, "history"));
});
