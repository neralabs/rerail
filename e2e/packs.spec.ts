import type { Page } from "@playwright/test";
import { expect, test, type RerailScenarios } from "./dashboard-test.js";

/** One rule as `GET /api/repository/rules` reports it. */
interface EffectiveRule { rule: { id: string }; folder: string; on: boolean; source: { kind: string; id: string } }
interface PackRule { id: string; on?: boolean }
interface Pack { id: string; name: string; category: string; rules: PackRule[] }

/** The rules pack `packId` adds in the repository `url` is scoped to, as the daemon resolves them for that scope. */
async function packRulesAt(rerail: RerailScenarios, url: string, packId: string): Promise<EffectiveRule[]> {
  const response = await rerail.get(new URL(`/api/repository/rules${new URL(url).search}`, url).href);
  expect(response.ok()).toBe(true);
  const body = await response.json() as { rules: EffectiveRule[] };
  return body.rules.filter(entry => entry.source.kind === "pack" && entry.source.id === packId);
}

async function installedPacks(rerail: RerailScenarios, url: string): Promise<Pack[]> {
  const response = await rerail.get(new URL("/api/rule-packs", url).href);
  return (await response.json() as { packs: Pack[] }).packs;
}

/** The packs Rerail suggests for the repository `url` is scoped to, which Add rule packs lists first. */
async function suggestedPackIds(rerail: RerailScenarios, url: string): Promise<Set<string>> {
  const response = await rerail.get(new URL(`/api/rule-packs/recommendations${new URL(url).search}`, url).href);
  expect(response.ok()).toBe(true);
  return new Set((await response.json() as { recommendations: Array<{ packId: string }> }).recommendations.map(pick => pick.packId));
}

const onCount = (rules: readonly EffectiveRule[]): number => rules.filter(entry => entry.on).length;
/**
 * The page's whole-pack switch for `name`: a switch, announced as a checkbox while it is halfway (some rules on).
 */
const packSwitch = (page: Page, name: string) => page.locator("#content .packall .sw")
  .and(page.getByLabel(new RegExp(`^Turn all \\d+ ${name.replace(/[.()]/gu, "\\$&")} rules`, "u")));
const ruleSwitches = (page: Page) => page.locator("#content [role=switch][data-act=toggle]");

test.describe("rule pack pages and the catalog over mature", () => {
  // One seeded daemon per worker: the writes of one test are the next one's starting point.
  test.describe.configure({ mode: "serial" });

  test("a pack page counts its rules by enforcement, and its whole-pack switch is halfway while some are off", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature", { hash: "pack/typescript" });
    const rules = await packRulesAt(rerail, url, "typescript");
    const on = onCount(rules);
    expect(on).toBeGreaterThan(0);
    expect(on).toBeLessThan(rules.length);

    await page.goto(url);

    await expect(page.getByRole("heading", { name: "TypeScript", exact: true })).toBeVisible();
    await expect(page.locator("#content .ppage .n2")).toContainText(`${rules.length - on} off`);
    await expect(ruleSwitches(page)).toHaveCount(rules.length);
    await expect(page.locator("#content .rtable .enftag")).toHaveCount(rules.length);
    await expect(packSwitch(page, "TypeScript")).toHaveAttribute("aria-checked", "mixed");
    await expect(packSwitch(page, "TypeScript")).toHaveAttribute("role", "checkbox");
    await expect(page.locator("#content .packall")).toHaveText(`All · ${on} of ${rules.length} on`);

    await page.getByLabel("Filter rules").selectOption("off");
    await expect(ruleSwitches(page)).toHaveCount(rules.length - on);
    await expect(page.locator("#content")).toContainText(`${rules.length - on} of ${rules.length} shown`);
    await page.getByLabel("Filter rules").selectOption("all");
  });

  test("the whole-pack switch turns the rest of a partly-on pack on, then all off, and both survive a reload", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature", { hash: "pack/typescript" });
    await page.goto(url);
    await expect(packSwitch(page, "TypeScript")).toHaveAttribute("aria-checked", "mixed");

    await packSwitch(page, "TypeScript").click();
    await expect.poll(async () => { const rules = await packRulesAt(rerail, url, "typescript"); return onCount(rules) === rules.length; }).toBe(true);
    await page.reload();
    await expect(packSwitch(page, "TypeScript")).toHaveAttribute("aria-checked", "true");
    await expect(page.locator('#content [data-act=toggle][aria-checked="false"]')).toHaveCount(0);

    await packSwitch(page, "TypeScript").click();
    // Off includes the rule the scenario switched on with a setting of its own (no-non-null-assertion).
    await expect.poll(async () => onCount(await packRulesAt(rerail, url, "typescript"))).toBe(0);
    await page.reload();
    await expect(packSwitch(page, "TypeScript")).toHaveAttribute("aria-checked", "false");
    await expect(page.locator('#content [data-act=toggle][aria-checked="true"]')).toHaveCount(0);
  });

  test("one rule's switch turns that rule alone on; the pack switch is on only once every rule is, halfway before", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature", { hash: "pack/typescript" });
    await page.goto(url);
    const off = page.locator('#content [data-act=toggle][aria-checked="false"]').first();
    const id = await off.getAttribute("data-i");
    expect(id).not.toBeNull();
    const before = onCount(await packRulesAt(rerail, url, "typescript"));

    await off.click();

    await expect.poll(async () => (await packRulesAt(rerail, url, "typescript")).find(entry => entry.rule.id === id)?.on).toBe(true);
    expect(onCount(await packRulesAt(rerail, url, "typescript"))).toBe(before + 1);
    await page.reload();
    await expect(page.locator(`#content [data-act=toggle][data-i="${id}"]`)).toHaveAttribute("aria-checked", "true");
    const total = (await packRulesAt(rerail, url, "typescript")).length;
    await expect(packSwitch(page, "TypeScript")).toHaveAttribute("aria-checked", before + 1 === total ? "true" : "mixed");
  });

  test("Remove pack asks first, then removes the whole pack", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature", { hash: "pack/complexity" });
    expect((await packRulesAt(rerail, url, "complexity")).length).toBeGreaterThan(0);
    await page.goto(url);
    const name = (await installedPacks(rerail, url)).find(pack => pack.id === "complexity")!.name;
    await expect(page.locator("#sidenav")).toContainText(name);

    await page.locator("#content").getByRole("button", { name: "Remove pack" }).click();
    const question = page.getByRole("alertdialog");
    await expect(question).toBeVisible();
    expect((await packRulesAt(rerail, url, "complexity")).length).toBeGreaterThan(0);
    await question.getByRole("button", { name: "Remove", exact: true }).click();

    await expect.poll(async () => (await packRulesAt(rerail, url, "complexity")).length).toBe(0);
    await page.reload();
    await expect(page.locator("#sidenav")).not.toContainText(name);
    await expect(page.locator("#content").getByRole("button", { name: "Add pack" })).toBeVisible();
  });

  test("the catalog filters by kind, suggested packs first, each group alphabetical; adds Python whole with its opt-in rules off; its sheet removes it", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature", { hash: "packs" });
    const packs = (await installedPacks(rerail, url)).filter(pack => pack.rules.length > 0);
    const python = packs.find(pack => pack.id === "python")!;
    const suggested = await suggestedPackIds(rerail, url);
    expect(await packRulesAt(rerail, url, "python")).toHaveLength(0);
    await page.goto(url);
    const rowNames = () => page.locator("#content [data-act=viewpack]").evaluateAll(rows => rows.map(row => row.querySelector("b")?.textContent ?? ""));
    const alphabetical = (some: Pack[]) => some.map(pack => pack.name).sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }));
    const inOrder = (some: Pack[]) => [...alphabetical(some.filter(pack => suggested.has(pack.id))), ...alphabetical(some.filter(pack => !suggested.has(pack.id)))];

    await expect.poll(rowNames).toEqual(inOrder(packs));
    await page.getByRole("button", { name: "Framework", exact: true }).click();
    await expect.poll(rowNames).toEqual(inOrder(packs.filter(pack => pack.category === "framework")));
    await page.getByRole("button", { name: "All", exact: true }).click();

    const row = page.locator("#content [data-act=viewpack]").filter({ has: page.locator("b", { hasText: /^Python$/u }) });
    await row.getByRole("button", { name: "Add pack" }).click();

    // Whole: every rule of the pack, each on or off as the pack starts it.
    const startsOn = python.rules.filter(rule => rule.on !== false).map(rule => rule.id).sort();
    await expect.poll(async () => (await packRulesAt(rerail, url, "python")).length).toBe(python.rules.length);
    expect((await packRulesAt(rerail, url, "python")).filter(entry => entry.on).map(entry => entry.rule.id).sort()).toEqual(startsOn);
    await page.reload();
    await expect(page.locator("#sidenav")).toContainText("Python");
    await expect(row.getByRole("button", { name: "Remove pack" })).toBeVisible();

    // Python starts some rules on and its opt-in rules off, so its whole-pack switch is halfway.
    expect(startsOn.length).toBeGreaterThan(0);
    expect(startsOn.length).toBeLessThan(python.rules.length);
    await page.goto(await rerail.dashboard("mature", { hash: "pack/python" }));
    await expect(page.locator("#content .packall")).toHaveText(`All · ${startsOn.length} of ${python.rules.length} on`);
    await expect(packSwitch(page, "Python")).toHaveAttribute("aria-checked", "mixed");

    await page.goto(url);
    await row.locator("b", { hasText: /^Python$/u }).click();
    const sheet = page.locator("#panel");
    await expect(sheet.getByRole("heading", { name: "Python" })).toBeVisible();
    await sheet.getByRole("button", { name: "Remove pack" }).click();
    await sheet.getByRole("alertdialog").getByRole("button", { name: "Remove", exact: true }).click();
    await expect.poll(async () => (await packRulesAt(rerail, url, "python")).length).toBe(0);
    await page.reload();
    await expect(row.getByRole("button", { name: "Add pack" })).toBeVisible();
  });

  test("the catalog lists the packs published on npm and not installed, a fitting one with the suggested, the rest under Other rule packs, each with its install command", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature", { hash: "packs" });
    const published = (id: string, name: string, fields: Record<string, unknown>) => ({
      id, name, category: "framework", covers: `${name} rules.`, publisher: "rerail", packageName: `@neralabs/rerail-pack-${id}`, installedVersion: null, ...fields,
    });
    // A checkout's daemon reads no npm: the published packs are the daemon's answer as a managed install gives it.
    const read = {
      repositoryKey: "unused", checkoutPath: "/unused", readAt: 1,
      packs: [
        published("react", "React", { version: "0.1.12", ruleCount: 32, reason: "matches the react dependency in package.json", folder: "" }),
        published("django", "Django", { version: "0.2.0", ruleCount: 25 }),
      ],
    };
    let answer: object = read;
    await page.route("**/api/rule-packs/published?**", async route => { await route.fulfill({ json: answer }); });
    await page.goto(url);

    const group = (title: string) => page.locator("#content .groups > .ghead.grp", { hasText: title }).locator("xpath=following-sibling::div[1]");
    const django = group("Other rule packs").locator(".pcard.pub").filter({ has: page.locator("b", { hasText: /^Django$/u }) });
    await expect(django.locator(".pstate")).toHaveText("v0.2.0Not installed");
    await expect(django).toContainText("25 rules");
    await expect(django).toContainText("Install it with rerail packs add django@0.2.0, then add it here.");
    await expect(django.getByRole("button", { name: "Copy command" })).toHaveAttribute("data-i", "rerail packs add django@0.2.0");
    const react = group("Suggested for").locator(".pcard.pub").filter({ has: page.locator("b", { hasText: /^React$/u }) });
    await expect(react.locator(".whybox")).toContainText("matches the react dependency in package.json");
    // Not installed, so no sheet: its rules are read once it is.
    await react.locator("b", { hasText: /^React$/u }).click();
    await expect(page.locator("#panel")).not.toBeVisible();

    answer = { repositoryKey: "unused", checkoutPath: "/unused", readAt: null, unread: "could not reach the npm registry (ENOTFOUND)", packs: [] };
    await page.reload();
    await expect(page.locator("#content .pubnote")).toHaveText("Couldn’t read the other rule packs published on npm. Could not reach the npm registry (ENOTFOUND).");
    await expect(page.locator("#content .pcard.pub")).toHaveCount(0);

    // A read that failed is tried again on the next visit.
    answer = read;
    await page.locator('#sidenav [data-i="overview"]').click();
    await page.locator('#sidenav [data-i="packs"]').click();
    await expect(django).toBeVisible();
    await expect(page.locator("#content .pubnote")).toHaveCount(0);
  });

  test("a catalog row asks on a line of its own, then reads Removed with Undo until the page is left", async ({ page, rerail }) => {
    const url = await rerail.dashboard("mature", { hash: "packs" });
    await page.goto(url);
    // The catalog opens as cards; this is its list, which the page keeps until it is reloaded.
    await page.locator('#content .viewctl [data-i="list"]').click();
    const row = page.locator("#content .prow2").filter({ has: page.locator("b", { hasText: /^Python$/u }) });
    await row.getByRole("button", { name: "Add pack" }).click();
    await expect.poll(async () => (await packRulesAt(rerail, url, "python")).length).toBeGreaterThan(0);

    await row.getByRole("button", { name: "Remove pack" }).click();
    // The question replaces the row's action and its Added, under the pack's text.
    await expect(row.locator(".pend")).toHaveCount(0);
    await row.locator(".rmline").getByRole("button", { name: "Remove", exact: true }).click();
    await expect.poll(async () => (await packRulesAt(rerail, url, "python")).length).toBe(0);
    await expect(row.locator(".pstate")).toContainText("Removed");
    await expect(row.locator(".pend")).toHaveText("Undo");

    await row.getByRole("button", { name: "Undo" }).click();
    await expect.poll(async () => (await packRulesAt(rerail, url, "python")).length).toBeGreaterThan(0);
    await expect(row.getByRole("button", { name: "Remove pack" })).toBeVisible();

    await row.getByRole("button", { name: "Remove pack" }).click();
    await row.locator(".rmline").getByRole("button", { name: "Remove", exact: true }).click();
    await expect(row.getByRole("button", { name: "Undo" })).toBeVisible();
    await page.locator('#sidenav [data-i="overview"]').click();
    await page.locator('#sidenav [data-i="packs"]').click();
    await expect(row.getByRole("button", { name: "Add pack" })).toBeVisible();
  });

  test("waits for pending rules and pack replies before offering Add pack, Not installed, Custom rules count, or edit-is-copy (#1526)", async ({ page, rerail }) => {
    const packsUrl = await rerail.dashboard("mature", { hash: "packs" });
    const overviewUrl = await rerail.dashboard("mature", { hash: "overview" });
    const tsPack = (await installedPacks(rerail, packsUrl)).find(pack => pack.id === "typescript")!;
    const tsVersion = (tsPack as Pack & { version?: string }).version ?? "0.2.2";

    // 1. Hold /api/repository/rules while /api/rule-packs answers: TypeScript sheet stays open without Add pack or Start on.
    const rulesGate = Promise.withResolvers<void>();
    const rulesHeld = Promise.withResolvers<void>();
    const packsDone = Promise.withResolvers<void>();
    try {
      await page.route(url => url.pathname === "/api/repository/rules", async route => {
        rulesHeld.resolve();
        await rulesGate.promise;
        await route.continue().catch(() => undefined);
      });
      await page.route(url => url.pathname === "/api/rule-packs", async route => {
        const response = await route.fetch();
        await route.fulfill({ response });
        packsDone.resolve();
      });
      await page.goto(packsUrl);
      await Promise.all([packsDone.promise, rulesHeld.promise]);
      await page.locator("#navToggle").click();
      const tsCard = page.locator("#content [data-act=viewpack]").filter({ has: page.locator("b", { hasText: /^TypeScript$/u }) });
      await expect(tsCard).toBeVisible();
      await expect(page.locator("#content").getByRole("button", { name: "Add pack" })).toHaveCount(0);
      await tsCard.click();
      const sheet = page.locator("#panel");
      await expect(sheet.getByRole("heading", { name: "TypeScript" })).toBeVisible();
      await expect(sheet.getByRole("button", { name: "Add pack" })).toHaveCount(0);
      await expect(sheet).not.toContainText("On as soon as the pack is added.");

      rulesGate.resolve();
      await expect(sheet.getByRole("button", { name: "Remove pack" })).toBeVisible();
      await page.locator("#navToggle").click();
    } finally {
      rulesGate.resolve();
      await page.unrouteAll({ behavior: "ignoreErrors" });
    }

    // 2. Hold /api/rule-packs while /api/rule-packs/published answers with TypeScript's installedVersion: no Not installed.
    const installedGate = Promise.withResolvers<void>();
    const installedHeld = Promise.withResolvers<void>();
    const publishedDone = Promise.withResolvers<void>();
    try {
      await page.route(url => url.pathname === "/api/rule-packs", async route => {
        installedHeld.resolve();
        await installedGate.promise;
        await route.continue().catch(() => undefined);
      });
      await page.route(url => url.pathname === "/api/rule-packs/published", async route => {
        await route.fulfill({
          json: {
            repositoryKey: "unused", checkoutPath: "/unused", readAt: 1,
            packs: [{
              id: "typescript", name: "TypeScript", category: "language", covers: "TypeScript rules.",
              publisher: "rerail", packageName: "@neralabs/rerail-pack-typescript",
              version: tsVersion, ruleCount: tsPack.rules.length, installedVersion: tsVersion,
            }],
          },
        });
        publishedDone.resolve();
      });
      await page.reload();
      await Promise.all([installedHeld.promise, publishedDone.promise]);
      await page.locator('#content .viewctl [data-i="list"]').click();
      await expect(page.locator("#content")).not.toContainText("Not installed");
      await expect(page.locator("#content")).not.toContainText(`rerail packs add typescript@${tsVersion}`);

      installedGate.resolve();
      const tsRow = page.locator("#content .prow2").filter({ has: page.locator("b", { hasText: /^TypeScript$/u }) });
      await expect(tsRow).toBeVisible();
      await expect(page.locator("#content")).not.toContainText("Not installed");
    } finally {
      installedGate.resolve();
      await page.unrouteAll({ behavior: "ignoreErrors" });
    }

    // 3. Hold /api/rule-packs while /api/repository/rules returns the first checkout rule: Custom rules waits on 3/3 and editor waits on copy hint.
    const checkoutRuleId = "storefront-pending-checkout-rule";
    const packsGate3 = Promise.withResolvers<void>();
    const packsHeld3 = Promise.withResolvers<void>();
    const rulesDone3 = Promise.withResolvers<void>();
    try {
      await page.route(url => url.pathname === "/api/repository/rules", async route => {
        const response = await route.fetch();
        if (response.status() === 304) { await route.fulfill({ response }); return; }
        const body = await response.json() as { rules: Array<Record<string, unknown>> };
        body.rules.push({
          kind: "file",
          rule: {
            id: checkoutRuleId,
            title: "Pending checkout rule",
            description: "Rule living in .rerail/rules.",
            mode: "steer",
            clauses: [{ id: "c", violation: { message: "Keep this checkout rule in place." } }],
          },
          folder: "",
          on: true,
          mode: "steer",
          source: { kind: "pack", id: "worktree" },
          onSource: { by: "pack-start", packId: "worktree" },
          modeSource: { by: "pack-start", packId: "worktree" },
          suppressions: "honour",
          suppressionsSource: { by: "pack-start", packId: "worktree" },
          config: null,
          configSource: {},
          revision: 1,
        });
        await route.fulfill({ response, json: body });
        rulesDone3.resolve();
      });
      await page.route(url => url.pathname === "/api/rule-packs", async route => {
        packsHeld3.resolve();
        await packsGate3.promise;
        const response = await route.fetch();
        if (response.status() === 304) { await route.fulfill({ response }); return; }
        const body = await response.json() as { packs: Array<Record<string, unknown>> };
        body.packs.push({
          id: "worktree",
          name: "This repository's own rules",
          category: "repository",
          covers: "Checkout rules.",
          publisher: "worktree",
          rules: [{ id: checkoutRuleId, title: "Pending checkout rule", group: "Other", mode: "steer", on: true }],
        });
        await route.fulfill({ response, json: body });
      });
      await page.goto("about:blank");
      await page.goto(overviewUrl);
      await Promise.all([rulesDone3.promise, packsHeld3.promise]);
      await page.locator("#navToggle").click();
      await page.locator("#navToggle").click();
      const customItem = page.locator('#sidenav [data-i="created"]');
      await expect(customItem).toBeVisible();
      await expect(customItem).toHaveText("Custom rules");

      await page.evaluate(id => { location.hash = `#rule/${id}`; }, checkoutRuleId);
      const sheet = page.locator("#panel");
      await expect(sheet).toContainText(checkoutRuleId);
      await sheet.locator('.sees [data-act="promptedit"]').click();
      await expect(sheet.locator("#agentDraft")).toBeVisible();
      await expect(sheet).not.toContainText("Added to Custom rules as your edited copy.");

      packsGate3.resolve();
      await expect(customItem).toContainText("3/3");
      await expect(sheet.locator(".sees .why")).toHaveText("Reaches open sessions once your agent saves it.");
    } finally {
      packsGate3.resolve();
      await page.unrouteAll({ behavior: "ignoreErrors" });
    }
  });
});

test("multi-repo: the whole-pack switch writes to the repository the page shows, not the others", async ({ page, rerail }) => {
  const { manifest } = await rerail.scenario("multi-repo");
  const billing = manifest.repositories.find(repo => repo.repositoryKey !== manifest.primary.repositoryKey && repo.packIds.includes("typescript"))!;
  const billingUrl = await rerail.dashboard("multi-repo", { repository: billing.repositoryKey, hash: "pack/typescript" });
  const storefrontUrl = await rerail.dashboard("multi-repo", { hash: "pack/typescript" });
  const storefrontBefore = (await packRulesAt(rerail, storefrontUrl, "typescript")).map(entry => [entry.rule.id, entry.on]);
  const billingRules = await packRulesAt(rerail, billingUrl, "typescript");
  expect(onCount(billingRules)).toBeLessThan(billingRules.length);

  await page.goto(billingUrl);
  await expect(page.locator("#content .packall")).toHaveText(`All · ${onCount(billingRules)} of ${billingRules.length} on`);
  await packSwitch(page, "TypeScript").click();

  await expect.poll(async () => onCount(await packRulesAt(rerail, billingUrl, "typescript"))).toBe(billingRules.length);
  expect((await packRulesAt(rerail, storefrontUrl, "typescript")).map(entry => [entry.rule.id, entry.on])).toEqual(storefrontBefore);
  await page.reload();
  await expect(packSwitch(page, "TypeScript")).toHaveAttribute("aria-checked", "true");
});

test("multi-repo: switching repository while the published packs are read asks again for the repository shown", async ({ page, rerail }) => {
  const { manifest } = await rerail.scenario("multi-repo");
  const billing = manifest.repositories.find(repo => repo.repositoryKey !== manifest.primary.repositoryKey)!;
  const django = {
    id: "django", name: "Django", category: "framework", covers: "Django rules.", publisher: "rerail", packageName: "@neralabs/rerail-pack-django",
    installedVersion: null, version: "0.2.0", ruleCount: 25,
  };
  // The first repository's read stays out, as a first read of npm does, until the test ends.
  let release = (): void => undefined;
  const held = new Promise<void>(resolve => { release = resolve; });
  await page.route("**/api/rule-packs/published?**", async route => {
    const repository = new URL(route.request().url()).searchParams.get("repository");
    if (repository !== billing.repositoryKey) await held;
    await route.fulfill({ json: { repositoryKey: repository, checkoutPath: "/unused", readAt: 1, packs: [django] } }).catch(() => undefined);
  });
  await page.goto(await rerail.dashboard("multi-repo", { hash: "packs" }));
  await expect(page.locator("#content .pubnote")).toHaveText("Reading the other rule packs published on npm…");

  const pill = page.locator("#repopick .repopill");
  await expect(pill).toHaveText(manifest.primary.displayName);
  await pill.click();
  await page.locator(`#repolayer .repomenu [role="option"][data-i="${billing.repositoryKey}"]`).click();
  await page.locator('#sidenav [data-i="packs"]').click();
  await expect(page.locator("#content .pcard.pub").filter({ has: page.locator("b", { hasText: /^Django$/u }) })).toBeVisible();
  await expect(page.locator("#content .pubnote")).toHaveCount(0);
  release();
});
