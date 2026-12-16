import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRerailApi, DatabaseApiStores, operations } from "../../src/api/index.js";
import { type RuleCatalog, PACKAGE_ROOT, readRuleCatalog, recordCheckout, ruleSettings, setUpRepository } from "../../src/engine/index.js";
import { toStoredRules } from "../../ui/poll.js";
import { enforcementOf } from "../../ui/render/enforcement.js";
import { renderPanel } from "../../ui/render/panel.js";
import { sheetState } from "../../ui/render/rule-sheet-actions.js";
import { renderRuleTable } from "../../ui/render/rules.js";
import { isBudgetStopped, isRunning, notRunningReason } from "../../ui/derive.js";
import { data, runningCount, setScope, ui } from "../../ui/state.js";
import { clearCriteria, matches, tick } from "../../ui/models/rule-search.js";
import { renderBudgetStops } from "../../ui/views/overview.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { installDom } from "./support/dom-stub.js";

const RULE = "typescript-eslint-consistent-type-definitions";
const typescriptPack = readRuleCatalog([join(PACKAGE_ROOT, "packs", "typescript")]);

/** The API over a machine whose rule catalog is the TypeScript pack, whose rules declare options. */
class TypeScriptPackStores extends DatabaseApiStores {
  override ruleCatalog(): RuleCatalog {
    return typescriptPack;
  }
}

type RulesBody = { rules: Array<{ rule: { id: string }; on: boolean; configError: string | null }> };

describe("a rule whose stored options no longer apply, on the page", () => {
  let root: string;
  let stores: TypeScriptPackStores;
  let body: RulesBody;

  beforeEach(async () => {
    root = realpathSync(await mkdtemp(join(tmpdir(), "rerail-ui-not-running-")));
    const checkout = join(root, "app");
    mkdirSync(checkout, { recursive: true });
    execFileSync("git", ["init", "-q", "-b", "main"], { cwd: checkout, stdio: "ignore" });
    const databasePath = join(root, "rerail.sqlite");
    stores = new TypeScriptPackStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    const repositoryKey = recordCheckout(stores.database(), checkout, "person").repositoryKey;
    setUpRepository(stores.database(), repositoryKey, { packs: [{ packId: "typescript", folder: "" }] });
    // A setting stored before the rule's document dropped the option (or imported from a dump): the API would refuse
    // it now, so it is written as the database holds it.
    stores.database().insert(ruleSettings).values({
      ownerKind: "repository", ownerId: repositoryKey, folder: "", targetKind: "rule", targetId: RULE, on: true, config: { opton: "type" }, updatedAt: 1,
    }).run();
    const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
    body = await (await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey })}`)).json() as RulesBody;
    data.rules = toStoredRules(body.rules);
    clearCriteria();
  });

  afterEach(async () => {
    clearCriteria();
    data.rules = new Map();
    stores.close();
    await removeFolder(root);
  });

  it("keeps the API's reason, and counts the rule switched on but not running as off", () => {
    const entry = body.rules.find(candidate => candidate.rule.id === RULE)!;
    expect(entry).toMatchObject({ on: true, configError: expect.stringMatching(/`opton` is not an option this rule reads/u) });

    const stored = toStoredRules(body.rules).get(RULE)!;
    expect(stored).toMatchObject({ enabled: true, configError: entry.configError });
    expect(isRunning(stored)).toBe(false);

    const running = body.rules.filter(candidate => candidate.on && candidate.configError === null).length;
    expect(running).toBeGreaterThan(0);
    expect(runningCount()).toBe(running);
    // The State filter counts it as Off, not as Steer or Log.
    tick("state:steer");
    tick("state:log");
    expect(matches(stored)).toBe(false);
    clearCriteria();
    tick("state:off");
    expect(matches(stored)).toBe(true);
  });

  it("shows a .rerail rule on but stopped at a budget as not running, with the API's reason, and counts it as off", () => {
    const entry = body.rules.find(candidate => candidate.rule.id === RULE)!;
    const reason = "Rerail turned it off in every checkout of this repository at 2026-12-11 12:00 UTC, because a run of it over /repo passed its deadline of 600000 ms.";
    const stopped = {
      ...entry, kind: "rerail", rule: { ...entry.rule, id: "complexity-cyclomatic-ts" }, configError: null,
      inactive: { code: "budget-stop", reason, since: Date.UTC(2026, 11, 11, 12), checkouts: ["/repo"] },
    };
    data.rules = toStoredRules([...body.rules, stopped]);
    const stored = toStoredRules([stopped]).get("complexity-cyclomatic-ts")!;
    expect(stored).toMatchObject({ enabled: true, inactive: { code: "budget-stop", reason } });
    expect([isRunning(stored), notRunningReason(stored), isBudgetStopped(stored)]).toEqual([false, reason, true]);
    const running = body.rules.filter(candidate => candidate.on && candidate.configError === null).length;
    expect(runningCount()).toBe(running);
  });

  it("keeps the reason when the rule is added at more than one folder", () => {
    const entry = body.rules.find(candidate => candidate.rule.id === RULE)!;
    const stored = toStoredRules([{ ...entry, folder: "web", configError: null }, entry]).get(RULE)!;
    expect(stored.configError).toBe(entry.configError);
    expect(isRunning(stored)).toBe(false);
  });
});

// What `repository_rules_get` gives every rule of one stop: the same reason, which says "it", for each.
const REASON = "Rerail turned it off in every checkout of this repository at 2026-12-11 19:51 UTC, because a run of it over /work/app passed its deadline of 600000 ms.";

function stoppedRule(id: string, title: string): Record<string, unknown> {
  const source = { kind: "pack", id: "complexity", packId: "complexity" };
  return {
    kind: "rerail",
    rule: { id, title, description: "Keep functions simple.", mode: "steer" },
    enabled: true,
    origin: "pack",
    source,
    folders: [""],
    folderStates: [{ folder: "", on: true, mode: "steer", suppressions: "honour", suppressionsSource: { by: "rule-default" }, source }],
    mixed: false,
    addedAt: 1_700_000_000_000,
    updatedAt: null,
    copiedFromRuleId: null,
    hasLocalFallback: false,
    configError: null,
    inactive: { code: "budget-stop", reason: REASON, since: Date.UTC(2026, 11, 11, 19, 51), checkouts: ["/work/app"] },
  };
}

describe("a .rerail rule Rerail turned off for its budget, in the dashboard", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    setScope(null);
    data.rules = new Map();
    data.repository = null;
    data.loaded = false;
    ui.view = "overview";
    ui.panel = null;
    sheetState.ruleId = null;
  });

  function twoStopped(): void {
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "app" };
    data.loaded = true;
    data.rules = new Map([
      ["complexity-cyclomatic-typescript", stoppedRule("complexity-cyclomatic-typescript", "Cyclomatic complexity (TypeScript)")],
      ["complexity-cyclomatic-javascript", stoppedRule("complexity-cyclomatic-javascript", "Cyclomatic complexity (JavaScript)")],
    ]);
    setScope({ repository: "repo-1", checkout: "/work/app" });
  }

  it("heads its panel as turned off, with the reason and Try again for that rule, when another rule of the same stop was shown before", () => {
    const root = installDom();
    twoStopped();
    ui.panel = { kind: "rule", id: "complexity-cyclomatic-typescript" };
    renderPanel(root);
    expect(root.textContent).toContain("Turned off by Rerail: over budget.");
    expect(root.textContent).toContain(REASON);
    expect(root.findButtons("tryagain").map(button => button.getAttribute("data-i"))).toEqual(["complexity-cyclomatic-typescript"]);
    // The same reason, another rule: its own Try again.
    ui.panel = { kind: "rule", id: "complexity-cyclomatic-javascript" };
    renderPanel(root);
    expect(root.findButtons("tryagain").map(button => button.getAttribute("data-i"))).toEqual(["complexity-cyclomatic-javascript"]);
  });

  it("opens the Overview with a banner naming each rule turned off, each opening its panel, and Try again for all", () => {
    const root = installDom();
    twoStopped();
    renderBudgetStops(root);
    expect(root.textContent).toContain("Rerail turned 2 rules off in every checkout of this repo: a run of them passed their budget.");
    expect(root.findButtons("detail").map(button => button.getAttribute("data-i"))).toEqual(["complexity-cyclomatic-typescript", "complexity-cyclomatic-javascript"]);
    expect(root.findButtons("tryagainall").map(button => button.textContent)).toEqual(["Try them all again"]);
  });

  it("tags its row's Enforcement column Turned off by Rerail, with the reason on hover, and holds its switch off", () => {
    const root = installDom();
    twoStopped();
    renderRuleTable(root, [...data.rules.values()]);
    // Each row's Enforcement tag (the column of every rule table: Overview, a pack's page, Custom rules), whose hover
    // is the reason.
    const tagged = root.findAll(node => node.tag === "span" && node.textContent === "Turned off by Rerail");
    expect(tagged).toHaveLength(2);
    expect(tagged.map(node => node.getAttribute("title"))).toEqual([REASON, REASON]);
    // Its switch reads off and can't be turned until it runs again.
    const switches = root.findAll(node => node.getAttribute("data-act") === "toggle");
    expect(switches.map(node => [node.getAttribute("aria-checked"), node.getAttribute("aria-disabled")])).toEqual([["false", "true"], ["false", "true"]]);
    expect(enforcementOf(data.rules.get("complexity-cyclomatic-typescript") as Parameters<typeof enforcementOf>[0]))
      .toMatchObject({ label: "Turned off by Rerail", tip: REASON });
  });
});
