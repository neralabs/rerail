import type { Page } from "@playwright/test";
import { DAY, expect, SEED_NOW, test } from "./dashboard-test.js";

const content = (page: Page) => page.locator("#content");
const ruleRows = (page: Page) => content(page).locator(".hist aside .hrow");
const violationRows = (page: Page) => content(page).locator(".hist .ev");
const rangeButton = (page: Page, days: number) => content(page).locator(`.rangectl button[data-i="${days}"]`);
const listedIds = async (page: Page) => ruleRows(page).evaluateAll(rows => rows.map(row => row.getAttribute("data-i")));

test.describe("History by rule over a mature repository", () => {
  test("the range changes which rules are listed, ranked by violations", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature", { hash: "history" }));
    await expect(ruleRows(page).first()).toBeVisible();

    await rangeButton(page, 0).click();
    await expect(rangeButton(page, 0)).toHaveAttribute("aria-pressed", "true");
    // eslint-no-debugger logs only today; no-empty-object-type only more than 30 days ago.
    await expect(ruleRows(page).and(page.locator('[data-i="eslint-no-debugger"]'))).toBeVisible();
    const today = await listedIds(page);
    expect(today).toContain("eslint-no-debugger");
    expect(today).not.toContain("typescript-eslint-no-empty-object-type");

    await rangeButton(page, 9999).click();
    await expect(ruleRows(page).and(page.locator('[data-i="typescript-eslint-no-empty-object-type"]'))).toBeVisible();
    const all = await listedIds(page);
    expect(all.length).toBeGreaterThan(today.length);
    const counts = await ruleRows(page).locator(".c b").allTextContents();
    const numbers = counts.map(text => Number(text.replace(/,/g, "")));
    expect(numbers).toEqual([...numbers].sort((a, b) => b - a));
  });

  test("a range change waits for its reply before listing or counting rules", async ({ page, rerail }) => {
    const since = String(SEED_NOW - 30 * DAY);
    const requested = Promise.withResolvers<void>();
    const reply = Promise.withResolvers<void>();
    await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === since, async route => {
      requested.resolve();
      await reply.promise;
      await route.continue();
    });
    const { origin, manifest } = await rerail.scenario("mature");
    const api = new URL("/api/rules/activity", origin);
    api.search = new URLSearchParams({ since, repository: manifest.primary.repositoryKey }).toString();
    type Activity = { measured?: boolean; violations: number; unattributedViolations?: number };
    const { rules } = await (await rerail.get(api.href)).json() as { rules: Record<string, Activity> };
    const listed = Object.values(rules)
      .filter(a => a.measured !== false && (a.violations > 0 || (a.unattributedViolations ?? 0) > 0)).length;
    const lead = content(page).locator(".ghead.hh > p");
    try {
      await page.goto(await rerail.dashboard("mature", { hash: "history?rule=eslint-eqeqeq" }));
      await expect(lead).toContainText("in the last 7 days");
      await expect(ruleRows(page).first()).toBeVisible();
      await rangeButton(page, 30).click();
      await requested.promise;
      await expect(rangeButton(page, 30)).toHaveAttribute("aria-pressed", "true");
      await expect(ruleRows(page).filter({ visible: true })).toHaveCount(0);
      await expect(content(page).getByText("No rules match.")).toBeHidden();
      await expect(lead).not.toContainText(/\p{Decimal_Number}/u);
      await expect(content(page).getByRole("heading", { name: "Nothing in this range." })).toBeHidden();
    } finally {
      reply.resolve();
    }
    await expect(lead).toContainText(`${listed} rules`);
    await expect(lead).toContainText("in the last 30 days");
    await expect(ruleRows(page)).toHaveCount(listed);
  });

  test("the unattributed filter does not show zero while the new range is unread", async ({ page, rerail }) => {
    const requested = Promise.withResolvers<void>();
    const reply = Promise.withResolvers<void>();
    await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === String(SEED_NOW - 30 * DAY), async route => {
      requested.resolve();
      await reply.promise;
      await route.continue();
    });
    const showAll = content(page).getByRole("button", { name: /Show all/u });
    try {
      await page.goto(await rerail.dashboard("mature", { hash: "history?rule=eslint-eqeqeq&attribution=unattributed" }));
      await expect(showAll).toContainText(/\b0 unattributed\b/u);
      await rangeButton(page, 30).click();
      await requested.promise;
      await expect(showAll).toBeEnabled();
      await expect(showAll).not.toContainText(/\p{Decimal_Number}/u);
    } finally {
      reply.resolve();
    }
    await expect(showAll).toContainText(/\b0 unattributed\b/u);
    await showAll.click();
    await expect(page).not.toHaveURL(/attribution=/u);
    await expect(violationRows(page).first()).toBeVisible();
  });

  test("a rule link does not call a rule deleted while the rules are loading", async ({ page, rerail }) => {
    const requested = Promise.withResolvers<void>();
    const reply = Promise.withResolvers<void>();
    await page.route(url => url.pathname === "/api/repository/rules", async route => {
      requested.resolve();
      await reply.promise;
      await route.continue();
    });
    try {
      await page.goto(await rerail.dashboard("mature", { hash: "history?rule=eslint-eqeqeq" }));
      await requested.promise;
      await expect(content(page).getByText("eslint-eqeqeq", { exact: true }).first()).toBeVisible();
      await expect(content(page).getByText("Deleted rule", { exact: true })).toBeHidden();
      await expect(content(page).getByText("No longer in this repo", { exact: true })).toBeHidden();
    } finally {
      reply.resolve();
    }
    await expect(content(page).getByRole("button", { name: "Open rule", exact: true })).toBeVisible();
  });

  test("an empty range waits to say whether a rule logged before it", async ({ page, rerail }) => {
    const id = "typescript-eslint-no-empty-object-type";
    const requested = Promise.withResolvers<void>();
    const reply = Promise.withResolvers<void>();
    await page.route(url => url.pathname === "/api/rules/activity" && url.searchParams.get("since") === "0", async route => {
      requested.resolve();
      await reply.promise;
      await route.continue();
    });
    const findings = page.waitForResponse(response => {
      const url = new URL(response.url());
      return response.ok() && url.pathname === "/api/violations" && url.searchParams.get("ruleId") === id;
    });
    try {
      await page.goto(await rerail.dashboard("mature", { hash: `history?rule=${id}` }));
      await requested.promise;
      await findings;
      await expect.poll(async () => {
        await rangeButton(page, 7).dispatchEvent("click");
        return content(page).locator(".hscroll").innerText();
      }).toMatch(/Loading history/u);
      await expect(content(page).getByText("No violations logged yet.")).toBeHidden();
    } finally {
      reply.resolve();
    }
    await expect(content(page).getByRole("heading", { name: "Nothing in this range." })).toBeVisible();
    await expect(content(page).getByText(/violations before that/u)).toBeVisible();
  });

  test("selecting a rule shows its violations and survives a reload", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature", { hash: "history" }));
    const row = ruleRows(page).and(page.locator('[data-i="eslint-eqeqeq"]'));
    await row.click();

    await expect(row).toHaveAttribute("aria-current", "true");
    await expect(page).toHaveURL(/#history\?rule=eslint-eqeqeq$/);
    await expect(content(page).locator(".hist .hdetail")).toContainText("eslint-eqeqeq");
    await expect(violationRows(page).first()).toBeVisible();

    // The header carries the mode and what the agent is told; rows carry time (24-hour), path and session, and the
    // message only where it differs from the header's.
    const { origin, manifest } = await rerail.scenario("mature");
    const api = new URL("/api/violations", origin);
    api.search = new URLSearchParams({ ruleId: "eslint-eqeqeq", since: "0", limit: "1", repository: manifest.primary.repositoryKey }).toString();
    const { violations } = await (await rerail.get(api.href)).json() as { violations: { message: string }[] };
    // eslint-eqeqeq is on Block, which steers in this release: its chip shows as steered and says so.
    await expect(content(page).locator(".hist .hkv .oc-steered")).toContainText("steers for now");
    await expect(content(page).locator(".hist .hkv .said2")).toHaveText(violations[0]!.message);
    await expect(violationRows(page).first().locator(".when")).toHaveText(/^\d{2}:\d{2}$/);
    await expect(violationRows(page).first().locator(".loc")).not.toBeEmpty();
    await expect(violationRows(page).first().locator(".diff")).toBeHidden();

    await page.reload();
    await expect(ruleRows(page).and(page.locator('[data-i="eslint-eqeqeq"]'))).toHaveAttribute("aria-current", "true");
  });

  test("Load more pages through every violation of the rule in the range", async ({ page, rerail }) => {
    const { origin, manifest } = await rerail.scenario("mature");
    const api = new URL("/api/violations", origin);
    api.search = new URLSearchParams({ ruleId: "eslint-no-console", since: "0", limit: "1", repository: manifest.primary.repositoryKey }).toString();
    const { total } = await (await rerail.get(api.href)).json() as { total: number };
    expect(total).toBeGreaterThan(25);

    await page.goto(await rerail.dashboard("mature", { hash: "history?rule=eslint-no-console" }));
    await rangeButton(page, 9999).click();
    await expect(violationRows(page)).toHaveCount(25);

    const more = content(page).locator(".hist .more button");
    while (await more.isVisible()) {
      const before = await violationRows(page).count();
      await more.click();
      await expect.poll(() => violationRows(page).count()).toBeGreaterThan(before);
    }
    await expect(violationRows(page)).toHaveCount(total);
  });

  test("each violation counts in one outcome, and a declined one shows the coding agent's reason", async ({ page, rerail }) => {
    // The open session's agent declined its typescript-eslint-no-non-null-assertion steer.
    await page.goto(await rerail.dashboard("mature", { hash: "history" }));
    const chips = content(page).locator(".hchips .chip");
    await expect(chips).toHaveText(["All", "Log only", "Steered", "Declined"]);
    const rule = ruleRows(page).and(page.locator('[data-i="typescript-eslint-no-non-null-assertion"]'));
    await expect(rule.locator(".m .dc")).toHaveText("1 declined");

    await chips.filter({ hasText: "Declined" }).click();
    await expect(page).toHaveURL(/#history\?outcome=declined$/u);
    await expect(ruleRows(page)).toHaveCount(1);
    await expect(rule.locator(".c b")).toHaveText("1");
    await expect(content(page).locator(".hsum .tsum")).toContainText("1 declined");

    const declined = content(page).locator('.hist .ev[data-outcome="declined"]');
    await expect(declined).toHaveCount(1);
    await expect(declined.locator(".hoc")).toHaveText("Declined");
    await expect(declined.locator(".hsaid .k")).toHaveText("Agent said");
    await expect(declined.locator(".hsaid .v")).not.toBeEmpty();
    // Its other violations were steered and not declined.
    await expect(content(page).locator('.hist .ev[data-outcome="steered"] .hoc').first()).toHaveText("Steered");

    // Under Steered, the rule counts its steered violations alone, as its summary line does.
    await chips.filter({ hasText: "Steered" }).click();
    await rule.click();
    await expect(page).toHaveURL(/#history\?outcome=steered&rule=typescript-eslint-no-non-null-assertion$/u);
    const steered = await content(page).locator(".hsum .tsum span").filter({ hasText: /steered$/u }).textContent();
    await expect(rule.locator(".c b")).toHaveText(steered!.replace(" steered", ""));
  });

  test("a bare History link clears the outcome and keeps its address", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature", { hash: "history?outcome=steered" }));
    const history = content(page);
    await expect(history.getByRole("button", { name: "Steered", exact: true })).toHaveAttribute("aria-pressed", "true");
    await expect(page).toHaveURL(/#history\?outcome=steered$/u);

    await page.evaluate(() => {
      const link = document.createElement("a");
      link.href = "#history";
      link.textContent = "Open bare History";
      document.body.prepend(link);
    });
    await page.getByRole("link", { name: "Open bare History" }).click();
    await expect(history.getByRole("button", { name: "All", exact: true })).toHaveAttribute("aria-pressed", "true");
    await expect(page).toHaveURL(/#history$/u);

    await rangeButton(page, 30).click();
    await expect(rangeButton(page, 30)).toHaveAttribute("aria-pressed", "true");
    await expect(page).toHaveURL(/#history$/u);
  });

  test("a legacy #activity?rule= link shows that rule", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature", { hash: "activity?rule=eslint-eqeqeq" }));

    await expect(ruleRows(page).and(page.locator('[data-i="eslint-eqeqeq"]'))).toHaveAttribute("aria-current", "true");
    await expect(page).toHaveURL(/#history\?rule=eslint-eqeqeq$/);
  });

  test("a violation's session link opens that session", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature", { hash: "history" }));
    const open = violationRows(page).first().locator(".open");
    const sessionId = await open.getAttribute("data-i");
    expect(sessionId).toBeTruthy();

    await open.click();

    await expect(page).toHaveURL(/#sessions$/);
    expect(new URL(page.url()).searchParams.get("sessionId")).toBe(sessionId);
  });

  test("changing the Sessions filter while loading keeps the linked session", async ({ page, rerail }) => {
    const { manifest } = await rerail.scenario("shared-violation");
    const [older] = manifest.sessionIds;
    if (older === undefined || manifest.sessionIds.length !== 2) throw new Error("Expected two seeded sessions");
    const link = new URL(await rerail.dashboard("shared-violation", { hash: "sessions" }));
    link.searchParams.set("sessionId", older);
    const requested = Promise.withResolvers<void>();
    const reply = Promise.withResolvers<void>();
    await page.route(url => url.pathname === "/api/sessions", async route => {
      requested.resolve();
      await reply.promise;
      await route.continue();
    });
    try {
      await page.goto(link.href);
      await requested.promise;
      await page.evaluate(() => new Promise<void>(done => {
        window.addEventListener("hashchange", () => { done(); }, { once: true });
        location.hash = "#sessions?filter=violations";
      }));
    } finally {
      reply.resolve();
    }
    await expect(content(page).locator(".shead")).toHaveAttribute("data-session", older);
    await expect(page).toHaveURL(url => url.searchParams.get("sessionId") === older);
  });

  test("the search box narrows the rule list by title, id or pack", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature", { hash: "history" }));
    await rangeButton(page, 9999).click();
    await expect(ruleRows(page).and(page.locator('[data-i="typescript-eslint-no-empty-object-type"]'))).toBeVisible();
    const all = await listedIds(page);

    await content(page).locator("#hq").fill("ESLINT-NO-");
    await expect.poll(() => listedIds(page)).toEqual(all.filter(id => id?.toLowerCase().includes("eslint-no-")));

    await content(page).locator("#hq").fill("no rule is called this");
    await expect(ruleRows(page)).toHaveCount(0);
    await expect(content(page).locator(".hnomatch")).toBeVisible();

    await content(page).locator("#hq").fill("");
    await expect.poll(() => listedIds(page)).toEqual(all);
  });

  test("with the list hidden, the heading picks the rule", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("mature", { hash: "history?rule=eslint-no-console" }));
    await expect(ruleRows(page).first()).toBeVisible();

    await content(page).locator(".hltoggle").click();
    await expect(content(page).locator(".hist aside")).toBeHidden();
    const pick = content(page).locator("#hpick");
    await expect(pick).toHaveValue("eslint-no-console");

    await pick.selectOption("eslint-eqeqeq");
    await expect(page).toHaveURL(/#history\?rule=eslint-eqeqeq$/);
    await expect(content(page).locator(".hist .hdetail .l3")).toContainText("eslint-eqeqeq");
    await expect(violationRows(page).first()).toBeVisible();

    await content(page).locator(".hltoggle").click();
    await expect(ruleRows(page).and(page.locator('[data-i="eslint-eqeqeq"]'))).toHaveAttribute("aria-current", "true");
  });
});

test.describe("History by rule before anything was logged", () => {
  test("no rules on: says to add a rule pack or create a rule", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("no-packs", { hash: "history" }));

    await expect(content(page).locator(".hempty")).toBeVisible();
    await expect(content(page).locator(".hempty")).toContainText("Add a rule pack");
    await expect(content(page).locator(".hist")).toBeHidden();
  });

  test("rules on, no session yet: says violations show once a session logs one", async ({ page, rerail }) => {
    await page.goto(await rerail.dashboard("packs-no-session", { hash: "history" }));

    await expect(content(page).locator(".hempty")).toBeVisible();
    await expect(content(page).locator(".hempty")).not.toContainText("Add a rule pack");
    await expect(content(page).locator(".hist")).toBeHidden();
  });
});
