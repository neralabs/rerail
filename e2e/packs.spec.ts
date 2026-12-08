import type { Locator, Page } from "@playwright/test";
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

async function expectVisibleStatus(status: Locator) {
  await expect.poll(() => status.filter({ visible: true }).count()).toBeGreaterThan(0);
}

test("the catalog waits for installed packs before counting them", async ({ page, rerail }) => {
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rule-packs", async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });
  const publish = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rule-packs/published", async route => {
    await publish.promise;
    await route.fulfill({ json: { packs: [{
      id: "example-framework", name: "Example Framework", category: "framework", covers: "Example framework rules.",
      publisher: "rerail", packageName: "@neralabs/rerail-pack-example-framework", version: "1.0.0", ruleCount: 2,
    }] } });
  });
  const content = page.locator("#content");
  const added = content.getByText(/^[\d,]+ of [\d,]+ added$/u).filter({ visible: true });
  try {
    const rules = page.waitForResponse(response => response.ok()
      && new URL(response.url()).pathname === "/api/repository/rules");
    await page.goto(await rerail.dashboard("mature", { hash: "packs" }));
    await requested.promise;
    expect(await (await rules).finished()).toBeNull();
    // Render the published reply after rules have answered, with installed packs still held.
    publish.resolve();
    await expect(content.getByText("Example Framework", { exact: true })).toBeVisible();
    await expect(added).toHaveCount(0);
  } finally {
    publish.resolve();
    reply.resolve();
  }
  await expect(added).toHaveText(/^3 of [1-9]\d* added$/u);
});

test("the setup review waits for installed packs before ruling out a match", async ({ page, rerail }) => {
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/rule-packs", async route => {
    requested.resolve();
    await reply.promise;
    await route.continue();
  });
  const url = await rerail.dashboard("stopped", { hash: "packs?review=1" });
  const [picks, installed] = await Promise.all([suggestedPackIds(rerail, url), installedPacks(rerail, url)]);
  const suggested = installed.filter(pack => picks.has(pack.id));
  expect(suggested.length).toBeGreaterThan(0);
  const catalog = page.locator("#content");
  const status = catalog.getByRole("status");
  const switches = catalog.getByRole("switch");
  const recommendations = page.waitForResponse(response => response.ok()
    && new URL(response.url()).pathname === "/api/rule-packs/recommendations");
  try {
    await page.goto(url);
    await requested.promise;
    expect(await (await recommendations).finished()).toBeNull();
    await expect(status.filter({ hasText: /\bpacks?\b/iu })).toBeVisible();
    await expect(status).not.toContainText(/\b(?:no|none|zero|0)\b[^.!?]*\b(?:packs?|match\w*|suggest\w*|recommend\w*)\b/iu);
    await expect(switches).toHaveCount(0);
  } finally {
    reply.resolve();
  }
  for (const pack of suggested) await expect(catalog.getByRole("switch", { name: `${pack.name} in ` })).toBeVisible();
});

test("a pack sheet waits for attachments before offering to add an attached pack", async ({ page, rerail }) => {
  const url = await rerail.dashboard("mature", { hash: "packs" });
  expect((await packRulesAt(rerail, url, "typescript")).length).toBeGreaterThan(0);
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/repository/rules", async route => {
    await reply.promise;
    await route.continue();
  });
  const installed = page.waitForResponse(r => new URL(r.url()).pathname === "/api/rule-packs");
  const sheet = page.locator("#panel");
  try {
    await page.goto(url);
    await (await installed).finished();
    await page.getByRole("button", { name: "Hide menu" }).click();
    await page.locator("#content").getByText("TypeScript", { exact: true }).click();
    await expect(sheet.getByRole("heading", { name: "TypeScript", exact: true })).toBeVisible();
    await expect(sheet.getByRole("button", { name: "Add pack" })).toBeHidden();
  } finally {
    reply.resolve();
  }
  await expect(sheet.getByRole("button", { name: "Remove pack" })).toBeVisible();
});

test("catalog groups wait for published packs before ruling out a recommendation", async ({ page, rerail }) => {
  const url = await rerail.dashboard("mature", { hash: "packs" });
  const reply = Promise.withResolvers<void>();
  await page.route("**/api/rule-packs/recommendations?**", route => route.fulfill({
    json: { recommendations: [{ packId: "typescript", reason: "Uses TypeScript" }] },
  }));
  await page.route("**/api/rule-packs/published?**", async route => {
    await reply.promise;
    await route.fulfill({ json: { packs: [{
      id: "react", name: "React", category: "framework", covers: "React rules.", publisher: "rerail",
      packageName: "@neralabs/rerail-pack-react", version: "0.1.12", ruleCount: 32, reason: "Uses React",
    }] } });
  });
  const content = page.locator("#content");
  try {
    await page.goto(url);
    await expect(content.getByText("Uses TypeScript", { exact: true })).toBeVisible();
    await content.getByRole("button", { name: "Framework", exact: true }).click();
    await expect(content.getByText("None of these is suggested for this kind of pack.", { exact: true })).toBeHidden();
  } finally {
    reply.resolve();
  }
  await expect(content.getByRole("heading", { name: /Suggested for/u })).toBeVisible();
  await expect(content.getByText("Uses React", { exact: true })).toBeVisible();
});

test("Custom rules waits for pack origins before offering to switch all its rules", async ({ page, rerail }) => {
  const url = await rerail.dashboard("mature", { hash: "created" });
  const [stored] = await packRulesAt(rerail, url, "typescript");
  if (stored === undefined) throw new Error("Expected a TypeScript rule in the seeded repo");
  const packs = await installedPacks(rerail, url);
  const requested = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<void>();
  await page.route(address => address.pathname === "/api/rule-packs", async route => {
    requested.resolve();
    await reply.promise;
    // These rules belong to the checkout, so Custom rules includes them when their origin is known.
    await route.fulfill({ json: { packs: packs.map(pack => pack.id === "typescript" ? { ...pack, publisher: "worktree" } : pack) } });
  });
  const rules = page.waitForResponse(r => new URL(r.url()).pathname === "/api/repository/rules");
  const content = page.locator("#content");
  const enabledSwitch = content.getByLabel(/^Turn all \d+ custom rules/u).and(content.locator(":enabled"));
  try {
    await page.goto(url);
    await requested.promise;
    await (await rules).finished();
    // Redraw with the rule list in hand while pack origins remain unread.
    await page.getByRole("button", { name: "Hide menu" }).click();
    await expect(enabledSwitch).toBeHidden();
  } finally {
    reply.resolve();
  }
  await expect(content.getByText(stored.rule.id, { exact: true })).toBeVisible();
  await expect(enabledSwitch).toBeVisible();
});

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
    const reply = Promise.withResolvers<void>();
    await page.route("**/api/rule-packs/published?**", async route => {
      await reply.promise;
      await route.fulfill({ json: answer });
    });
    const content = page.locator("#content");
    const status = content.getByRole("status");
    try {
      await page.goto(url);
      await expect(content.getByRole("button", { name: "Add pack" }).first()).toBeVisible();
      await expectVisibleStatus(status);
      await expect(content.locator(".pcard.pub")).toHaveCount(0);
      await expect(content.getByText(/^\d+ of \d+ added$/u)).toBeHidden();
    } finally {
      reply.resolve();
    }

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
    await expectVisibleStatus(status.filter({ hasText: /\bENOTFOUND\b/u }));
    await expect(content.locator(".pcard.pub")).toHaveCount(0);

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
  const requested = Promise.withResolvers<void>();
  const held = Promise.withResolvers<void>();
  await page.route("**/api/rule-packs/published?**", async route => {
    const repository = new URL(route.request().url()).searchParams.get("repository");
    if (repository !== billing.repositoryKey) {
      requested.resolve();
      await held.promise;
    }
    await route.fulfill({ json: { repositoryKey: repository, checkoutPath: "/unused", readAt: 1, packs: [django] } }).catch(() => undefined);
  });
  const catalog = page.locator("#content");
  const status = catalog.getByRole("status");
  const djangoCard = catalog.locator(".pcard.pub").filter({ has: page.getByText("Django", { exact: true }) });
  try {
    await page.goto(await rerail.dashboard("multi-repo", { hash: "packs" }));
    await requested.promise;
    await expect(catalog.getByRole("button", { name: "Add pack" }).first()).toBeVisible();
    await expectVisibleStatus(status);
    await expect(djangoCard).toBeHidden();
    await expect(catalog.getByRole("heading", { name: /^Rule packs/u }).first()).not.toContainText(/\d+ of \d+ added/u);

    const pill = page.locator("#repopick .repopill");
    await expect(pill).toHaveText(manifest.primary.displayName);
    await pill.click();
    await page.locator(`#repolayer .repomenu [role="option"][data-i="${billing.repositoryKey}"]`).click();
    await page.locator('#sidenav [data-i="packs"]').click();
    await expect(djangoCard).toBeVisible();
    await expect(status).toBeHidden();
  } finally {
    held.resolve();
  }
});
