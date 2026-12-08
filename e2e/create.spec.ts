import type { Page } from "@playwright/test";
import { expect, test, type RerailScenarios, type ScenarioName } from "./dashboard-test.js";

/** The packs the daemon recommends for the scenario's primary checkout that are not added there. */
async function unaddedRecommendations(rerail: RerailScenarios, url: string, packIds: readonly string[]): Promise<string[]> {
  const scope = new URL(url).searchParams;
  const response = await rerail.get(new URL(`/api/rule-packs/recommendations?${scope}`, url).href);
  expect(response.ok()).toBe(true);
  const { recommendations } = await response.json() as { recommendations: { packId: string }[] };
  return [...new Set(recommendations.map(r => r.packId).filter(id => !packIds.includes(id)))].sort();
}

for (const scenario of ["mature", "packs-no-session", "no-packs"] satisfies ScenarioName[]) {
  test(`${scenario}: Create a rule shows the command, and suggests only recommended packs not added`, async ({ page, rerail }) => {
    const { manifest } = await rerail.scenario(scenario);
    const url = await rerail.dashboard(scenario, { hash: "create" });
    const expected = await unaddedRecommendations(rerail, url, manifest.primary.packIds);
    await page.goto(url);

    const content = page.locator("#content");
    await expect(content.locator("h1")).toBeVisible();
    await expect(content.locator(".cmd code").first()).toHaveText("/rerail-create");

    const places = content.locator(".places");
    if (expected.length === 0) {
      await expect(places).toHaveCount(0);
      return;
    }
    // The section is styled as the Create page's own: no rule of another page's reaches it.
    const style = await places.evaluate(section => {
      const own = getComputedStyle(section);
      const text = (paragraph: Element) => [getComputedStyle(paragraph).color, getComputedStyle(paragraph).marginBottom];
      return {
        box: [own.backgroundColor, own.borderLeftWidth, own.paddingLeft],
        intro: text(section.querySelector("p.pintro")!),
        page: text(section.parentElement!.querySelector(":scope > p.pintro")!),
      };
    });
    expect(style.box).toEqual(["rgba(0, 0, 0, 0)", "0px", "0px"]);
    expect(style.intro).toEqual(style.page);
    await expect(places.locator('[data-act="addpack"]')).toHaveCount(expected.length);
    const shown = await places.locator('[data-act="addpack"]').evaluateAll(buttons => buttons.map(b => b.getAttribute("data-i") ?? ""));
    expect(shown.sort()).toEqual(expected);
  });
}

test("Create does not offer an attached pack while attachments are unread", async ({ page, rerail }) => {
  const { manifest } = await rerail.scenario("mature");
  const url = await rerail.dashboard("mature", { hash: "create" });
  const picks = await unaddedRecommendations(rerail, url, []);
  const attached = picks.find(id => manifest.primary.packIds.includes(id));
  if (attached === undefined) throw new Error("Expected a recommended pack already attached");
  const reply = Promise.withResolvers<void>();
  await page.route(url => url.pathname === "/api/repository/rules", async route => {
    await reply.promise;
    await route.continue();
  });
  const reads = ["/api/rule-packs", "/api/rule-packs/recommendations"].map(path => page.waitForResponse(r => new URL(r.url()).pathname === path));
  const content = page.locator("#content");
  const add = content.locator(`[data-act="addpack"][data-i="${attached}"]`);
  try {
    await page.goto(url);
    await Promise.all(reads.map(async read => (await read).finished()));
    await page.getByRole("button", { name: "Hide menu" }).click();
    await expect(page.getByRole("button", { name: "Show menu" })).toBeVisible();
    await expect(content.getByRole("heading", { name: "Create a rule" })).toBeVisible();
    await expect(add).toBeHidden();
  } finally {
    reply.resolve();
  }
  await expect(page.getByRole("button", { name: "Show menu" })).toBeVisible();
  await page.getByRole("button", { name: "Show menu" }).click();
  await expect(page.locator("#sidenav").getByRole("button", { name: /TypeScript/u })).toBeVisible();
  await expect(add).toBeHidden();
});

test("the create command copies to the clipboard, and its Copy reads Copied for a moment", async ({ page, rerail }) => {
  const url = await rerail.dashboard("mature", { hash: "create" });
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(url).origin });
  await page.goto(url);
  const copy = page.locator('#content .cmd [data-act="cmdcopy"]').first();

  await copy.click();

  await expect(copy).toHaveText("Copied");
  await expect(page.locator("#toast")).toHaveText("Copied /rerail-create.");
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe("/rerail-create");
  await expect(copy).toHaveText("Copy");
});
