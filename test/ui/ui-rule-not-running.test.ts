import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRerailApi, DatabaseApiStores, operations } from "../../src/api/index.js";
import { type RuleCatalog, PACKAGE_ROOT, readRuleCatalog, recordCheckout, ruleSettings, setUpRepository } from "../../src/engine/index.js";
import { changeScope, loadSession, refetch, refreshNow, setNeeds, toStoredRules } from "../../ui/poll.js";
import { enforcementOf } from "../../ui/render/enforcement.js";
import { renderPanel } from "../../ui/render/panel.js";
import { sheetState } from "../../ui/render/rule-sheet-actions.js";
import { renderRuleTable } from "../../ui/render/rules.js";
import { isBudgetStopped, isRunning, notRunningReason } from "../../ui/derive.js";
import { data, runningCount, setScope, ui } from "../../ui/state.js";
import { clearCriteria, matches, tick } from "../../ui/models/rule-search.js";
import { renderBudgetStops, renderLeftOut } from "../../ui/views/overview.js";
import { render as renderPack } from "../../ui/views/pack.js";
import { renderAuditFailure } from "../../ui/views/sessions.js";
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
    // The State filter counts it as Off, not as Steer or Log only.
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
    data.quarantinedRules = [];
    data.sessionDetail.clear();
    data.sessions = { key: null, owner: null, rows: [], total: 0, next: null, pages: 0 };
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

  it("badges its row in the rules list, and its Enforcement column, Turned off by Rerail, with the reason on hover", () => {
    const root = installDom();
    twoStopped();
    renderRuleTable(root, [...data.rules.values()]);
    // Each row's badge by its title, and its Enforcement tag (the column of every rule table: Overview, a pack's page,
    // Custom rules), whose hover is the reason too.
    const tagged = root.findAll(node => node.tag === "span" && node.textContent === "Turned off by Rerail");
    expect(tagged).toHaveLength(4);
    expect(tagged.map(node => node.getAttribute("title"))).toEqual([REASON, REASON, REASON, REASON]);
    expect(enforcementOf(data.rules.get("complexity-cyclomatic-typescript") as Parameters<typeof enforcementOf>[0]))
      .toMatchObject({ label: "Turned off by Rerail", tip: REASON });
  });

  it("shows quarantined custom library rules on Overview and Custom rules, and shows failed audits in Sessions", () => {
    const root = installDom();
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "acme-app" };
    data.loaded = true;
    data.rulesAnswered = true;
    data.packsAnswered = true;
    data.quarantinedRules = [{
      ruleId: "local:test-timeout-within-suite",
      kind: "code",
      owner: "library",
      reason: "line 46: RR324: `web_test`, a per-file relation, binds no document",
    }];
    setScope({ repository: "repo-1", checkout: "/work/app" });

    // Overview shows the quarantined library rule and its exact reason.
    renderLeftOut(root);
    expect(root.textContent).toContain("1 custom rule on this computer could not be loaded and is skipped.");
    expect(root.textContent).toContain("local:test-timeout-within-suite");
    expect(root.textContent).toContain("line 46: RR324");
    expect(root.textContent).toContain("rerail rules show local:test-timeout-within-suite");

    // Custom rules page shows it too even when no readable custom rules remain.
    ui.view = "created";
    ui.pack = null;
    renderPack(root);
    expect(root.textContent).toContain("local:test-timeout-within-suite");
    expect(root.textContent).toContain("line 46: RR324");

    // Sessions view shows the failed audit banner from `detail.audit` (and clears when completed).
    const auditRoot = installDom();
    renderAuditFailure(auditRoot, {
      status: "failed",
      failureCount: 1,
      onlyFailure: { path: null, message: "policy rule local:test-timeout-within-suite (library) is skipped: line 46: RR324" },
    });
    expect(auditRoot.textContent).toContain("Audit failed");
    expect(auditRoot.textContent).toContain("policy rule local:test-timeout-within-suite (library) is skipped: line 46: RR324");
    renderAuditFailure(auditRoot, { status: "completed", failureCount: 0, onlyFailure: null });
    expect(auditRoot.textContent).toBe("");
  });

  it("hydrates quarantined library rules from /api/library-rules and audit failures from /api/sessions/:id in poll.js", async () => {
    const json = (body: unknown, headers?: Record<string, string>): Response => new Response(JSON.stringify(body), headers === undefined ? { status: 200 } : { status: 200, headers });
    const seen: string[] = [];
    let libraryCalls = 0;
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4737" });
    vi.stubGlobal("fetch", async (input: string | URL, init?: RequestInit) => {
      const url = new URL(String(input), "http://127.0.0.1:4737");
      seen.push(url.pathname);
      if (url.pathname === "/healthz") return json({ version: "0.3.1", pid: 1 });
      if (url.pathname === "/api/repositories") return json({ repositories: [] });
      if (url.pathname === "/api/repository") return json({ repository: { setUp: true, repositoryKey: "repo-1", name: "acme-app" }, checkout: null });
      if (url.pathname === "/api/repository/rules") {
        const headers = new Headers(init?.headers);
        if (headers.get("if-none-match") === '"rules-v1"') return new Response(null, { status: 304 });
        return json({
          rules: [],
          unavailable: [{ sourceKind: "library_rule", sourceId: "local:test-timeout-within-suite", folder: "", reason: "missing" }],
        }, { etag: '"rules-v1"' });
      }
      if (url.pathname === "/api/library-rules") {
        libraryCalls += 1;
        if (libraryCalls !== 2) return new Response("unavailable", { status: 503 });
        return json({
          rules: [],
          quarantined: [
            { ruleId: "local:test-timeout-within-suite", kind: "code", owner: "library", reason: "line 46: RR324" },
            { ruleId: "local:unrelated-other-repo", kind: "code", owner: "library", reason: "ignored" },
          ],
        });
      }
      if (url.pathname === "/api/sessions/sess-1") {
        return json({
          session: { sessionId: "sess-1", host: "claude-code", cwd: "/work/app", startedAt: 1, endedAt: null, eventCount: 2, violationCount: 0, steeredViolations: 0 },
          gaps: { droppedEvents: 0, uncheckedBoundaries: 0, codeRulesPendingBoundaries: 0, ignoredEdits: 0, ignoreRuleChanges: 0 },
          declined: { violations: 0, notes: [] },
          audit: {
            status: "failed",
            failureCount: 1,
            onlyFailure: { path: null, message: "policy rule local:test-timeout-within-suite (library) is skipped: line 46: RR324" },
          },
        });
      }
      if (url.pathname === "/api/sessions/sess-1/events") return json({ events: [], nextAfter: 0 });
      throw new Error(`unexpected ${url.pathname}`);
    });
    setScope({ repository: "repo-1" });
    setNeeds(() => ["rules"]);
    // The first poll's `/api/library-rules` fails: a missing library rule may just be deleted, so none is shown
    // quarantined, and the rules ETag is dropped so the next poll asks again instead of the guess sticking.
    await refreshNow();
    expect(data.quarantinedRules).toEqual([]);
    await refreshNow();
    expect(libraryCalls).toBe(2);
    expect(data.quarantinedRules).toEqual([
      { ruleId: "local:test-timeout-within-suite", kind: "code", owner: "library", reason: "line 46: RR324" },
    ]);
    // A later failure keeps what the last answer said about the rules still missing.
    refetch("rules");
    await refreshNow();
    expect(libraryCalls).toBe(3);
    expect(data.quarantinedRules).toEqual([
      { ruleId: "local:test-timeout-within-suite", kind: "code", owner: "library", reason: "line 46: RR324" },
    ]);
    await loadSession("sess-1");
    expect(data.sessionDetail.get("sess-1")?.audit).toEqual({
      status: "failed",
      failureCount: 1,
      onlyFailure: { path: null, message: "policy rule local:test-timeout-within-suite (library) is skipped: line 46: RR324" },
    });
  });

  it("drops a repository's quarantined library rules that answer after the page moved to another repository", async () => {
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4737" });
    const json = (body: unknown): Response => new Response(JSON.stringify(body), { status: 200 });
    const library = Promise.withResolvers<Response>();
    let libraryAsked = false;
    // repo-2's own context read, held until the test lets it answer: it is asked once repo-1's poll has ended.
    const repo2Held = Promise.withResolvers<void>();
    let repo2Asked = false;
    vi.stubGlobal("fetch", async (input: string | URL) => {
      const url = new URL(String(input), "http://127.0.0.1:4737");
      const repository = url.searchParams.get("repository");
      if (url.pathname === "/healthz") return json({ version: "0.3.1", pid: 1 });
      if (url.pathname === "/api/repositories") return json({ repositories: [] });
      if (url.pathname === "/api/repository" && repository === "repo-1") {
        return json({ repository: { setUp: true, repositoryKey: "repo-1", name: "acme-app" }, checkout: null });
      }
      if (url.pathname === "/api/repository" && repository === "repo-2") {
        repo2Asked = true;
        await repo2Held.promise;
        return json({ repository: { setUp: true, repositoryKey: "repo-2", name: "billing" }, checkout: null });
      }
      if (url.pathname === "/api/repository/rules" && repository === "repo-1") {
        return json({ rules: [], unavailable: [{ sourceKind: "library_rule", sourceId: "local:a-only", folder: "", reason: "missing" }] });
      }
      if (url.pathname === "/api/repository/rules" && repository === "repo-2") return json({ rules: [], unavailable: [] });
      if (url.pathname === "/api/library-rules") {
        libraryAsked = true;
        return library.promise;
      }
      // The change stream stays open with nothing on it.
      return new Promise<Response>(() => undefined);
    });
    setScope({ repository: "repo-1" });
    setNeeds(() => ["rules"]);
    void refreshNow();
    await vi.waitFor(() => expect(libraryAsked).toBe(true));
    changeScope({ repository: "repo-2" });
    library.resolve(json({
      rules: [],
      quarantined: [{ ruleId: "local:a-only", kind: "code", owner: "library", reason: "line 3: RR324" }],
    }));
    // repo-1's poll has ended and repo-2's has begun, before any of repo-2's rules answered: nothing of repo-1's shows.
    await vi.waitFor(() => expect(repo2Asked).toBe(true));
    expect(data.quarantinedRules).toEqual([]);
    expect(data.rulesAnswered).toBe(false);
    repo2Held.resolve();
    await refreshNow();
    expect(data.rulesAnswered).toBe(true);
    expect(data.quarantinedRules).toEqual([]);
  });
});
