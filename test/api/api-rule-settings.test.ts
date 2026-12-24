import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenAPIHono } from "@hono/zod-openapi";
import { createRerailApi } from "../../src/api/http.js";
import { createRerailMcpHandler } from "../../src/api/mcp.js";
import { invokeOperation } from "../../src/api/operation.js";
import { operations } from "../../src/api/operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import { checkoutRuleCatalog, repositoryRuleCounts, stoppedCheckoutsDigest } from "../../src/api/repository-operations.js";
import {
  addAttachment,
  type CodeRule,
  type RuleCatalog,
  CALLER_CWD_HEADER,
  codeRuleSchema,
  defaultRerailHome,
  getLibraryRule,
  PACKAGE_ROOT,
  readRuleCatalog,
  recordCheckout,
  setUpRepository,
  ruleSettings,
  upsertLibraryRule,
} from "../../src/engine/index.js";
import { installPackDirectory, withJsonRules } from "../support/installed-packs.js";
import { expectStoredProgram, onPreparationRequest, prepareRequestedPrograms } from "../engine/rr/support/stored-program.js";
import { setUpTestRepository } from "../support/repository-rules.js";
import { fixturesPath } from "../support/oracles.js";
import { BLOCK_STEERS_NOTE, createdRulesDirectory, readCreatedRerailRule, storeLibraryRule } from "../../src/engine/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { forgetBudgetStops, rememberStop, rerailRuleFiles, ruleFingerprint, skippedFor } from "../../src/engine/index.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("BLOCK_MODE");

const RULE = "typescript-eslint-consistent-type-definitions";
// Option values, their declared types and Block mode are a JSON rule's: a `.rerail` rule declares no option type and
// does not take Block yet, nor does a pack that holds one. The pack is the JSON rules it shipped before it was written
// in `.rerail`.
const typescriptPack = readRuleCatalog([
  withJsonRules(join(PACKAGE_ROOT, "packs", "typescript"), join(defaultRerailHome(), "json-packs", "typescript")),
  fixturesPath("packs", "config-regex"),
]);

/** The API over a machine whose rule catalog is the TypeScript pack and a fixture pack, whose rules declare options. */
class TypeScriptPackStores extends DatabaseApiStores {
  override ruleCatalog(): RuleCatalog {
    return typescriptPack;
  }
}

describe("rule settings: suppressions and config", () => {
  let root: string;
  let checkout: string;
  let repositoryKey: string;
  let stores: TypeScriptPackStores;
  let app: Pick<OpenAPIHono, "request">;

  beforeEach(async () => {
    root = realpathSync(await mkdtemp(join(tmpdir(), "rerail-rule-settings-")));
    checkout = join(root, "app");
    mkdirSync(checkout, { recursive: true });
    execFileSync("git", ["init", "-q", "-b", "main"], { cwd: checkout, stdio: "ignore" });
    execFileSync("git", ["remote", "add", "origin", "git@github.com:acme/app.git"], { cwd: checkout, stdio: "ignore" });
    const databasePath = join(root, "rerail.sqlite");
    stores = new TypeScriptPackStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    repositoryKey = recordCheckout(stores.database(), checkout, "person").repositoryKey;
    setUpRepository(stores.database(), repositoryKey, { packs: [{ packId: "typescript", folder: "" }] });
    app = createRerailApi(stores, operations, { version: "0.0.0-test" });
  });

  afterEach(async () => {
    forgetBudgetStops();
    stores.close();
    await removeFolder(root);
  });

  const put = async (path: string, body: unknown): Promise<{ status: number; body: Record<string, unknown> }> => {
    const response = await app.request(path, { method: "PUT", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });
    return { status: response.status, body: await response.json() as Record<string, unknown> };
  };
  const setting = (values: Record<string, unknown>, target: { kind: string; id: string } = { kind: "rule", id: RULE }) =>
    put("/api/repository/settings", { repository: repositoryKey, owner: "repository", targets: [target], ...values });
  const ruleView = async (): Promise<Record<string, unknown>> => {
    const body = await (await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey })}`)).json() as { rules: Array<{ rule: { id: string } }> };
    return body.rules.find(entry => entry.rule.id === RULE) as unknown as Record<string, unknown>;
  };

  it("reports the pack's start for suppressions, then a setting's choice, and keeps an omitted field", async () => {
    expect(await ruleView()).toMatchObject({ suppressions: "honour", suppressionsSource: { by: "pack-start", packId: "typescript" }, config: null, configSource: {} });

    expect(await setting({ suppressions: "ignore" }, { kind: "pack", id: "typescript" })).toMatchObject({
      status: 200,
      body: { settings: [{ targetKind: "pack", targetId: "typescript", on: null, mode: null, suppressions: "ignore", config: null }] },
    });
    expect(await ruleView()).toMatchObject({ suppressions: "ignore", suppressionsSource: { by: "repository", folder: "", target: "pack" } });

    expect(await setting({ mode: "log" }, { kind: "pack", id: "typescript" })).toMatchObject({ body: { settings: [{ mode: "log", suppressions: "ignore" }] } });
    expect(await setting({ suppressions: null }, { kind: "pack", id: "typescript" })).toMatchObject({ body: { settings: [{ mode: "log", suppressions: null }] } });
    expect(await ruleView()).toMatchObject({ suppressions: "honour", suppressionsSource: { by: "pack-start", packId: "typescript" } });
  });

  it("lists your rule written in .rerail, and refuses Block and options for it, as it refuses them for a pack's", { timeout: 120_000 }, async () => {
    const read = readCreatedRerailRule(createdRulesDirectory(stores.database().$client.name), {
      id: "mine-no-print",
      source: [
        '.policy "mine-no-print" revision 1', '.description "Use logging, not print."', ".language python", ".mode steer",
        '.scope include "**/*.py"', '.violation P(at: node) code "P1" "no print"', 'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").', "",
      ].join("\n"),
      files: {},
    });
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(stores.database(), typescriptPack, { kind: "rerail", rule: read.rule });

    const listed = await (await app.request("/api/library-rules")).json() as { rules: unknown[] };
    expect(listed.rules).toEqual([expect.objectContaining({ kind: "rerail", rule: expect.objectContaining({ id: "mine-no-print", description: "Use logging, not print.", codes: ["P1"] }) })]);
    expect(await setting({ mode: "block" }, { kind: "rule", id: "mine-no-print" })).toMatchObject({
      status: 400,
      body: { message: "block mode is not supported yet for a rule written in .rerail (mine-no-print); use steer" },
    });
    expect(await setting({ config: { ceiling: 3 } }, { kind: "rule", id: "mine-no-print" })).toMatchObject({
      status: 400,
      body: { message: "config applies to rules by Rerail; mine-no-print is your library rule" },
    });
    expect(await setting({ mode: "log" }, { kind: "rule", id: "mine-no-print" })).toMatchObject({ status: 200 });
  });

  it("lists each rule with the languages whose files it reads", async () => {
    expect(await ruleView()).toMatchObject({ languages: ["typescript"] });
  });

  it("shows your .rerail rule as turned off by Rerail while a run of it is stopped at a budget, with why, since when and where, until Try again", { timeout: 120_000 }, async () => {
    const read = readCreatedRerailRule(createdRulesDirectory(stores.database().$client.name), {
      id: "mine-no-print",
      source: [
        '.policy "mine-no-print" revision 1', '.description "Use logging, not print."', ".language python", ".mode steer",
        '.scope include "**/*.py"', '.violation P(at: node) code "P1" "no print"', 'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").', "",
      ].join("\n"),
      files: {},
    });
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(stores.database(), typescriptPack, { kind: "rerail", rule: read.rule });
    expect(await put("/api/repository/attachments", { repository: repositoryKey, add: [{ sourceKind: "library_rule", sourceId: "mine-no-print" }] })).toMatchObject({ status: 200 });
    const mine = async () => {
      const response = await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey })}`);
      const body = await response.json() as { rules: Array<{ rule: { id: string } }> };
      return { etag: response.headers.get("etag"), rule: body.rules.find(entry => entry.rule.id === "mine-no-print") as unknown as Record<string, unknown> };
    };
    const running = await mine();
    expect(running.rule).toMatchObject({ kind: "rerail", on: true });
    expect(running.rule).not.toHaveProperty("inactive");
    const runningCounts = repositoryRuleCounts(stores, repositoryKey);

    const rules = { policies: [read.rule.path], options: {}, fingerprints: { "mine-no-print": ruleFingerprint(rerailRuleFiles(read.rule), null) } };
    const budgets = { deadlineMs: 600_000, threads: 2, memoryBytes: 1024 ** 3, store: false };
    rememberStop(checkout, rules, "deadline", budgets, undefined, Date.UTC(2026, 11, 11, 12));
    skippedFor(checkout, rules);
    const stopped = await mine();
    // The stop is in the daemon's memory, not the database: the answer's tag changes with it.
    expect(stopped.etag).not.toBe(running.etag);
    expect(stopped.rule).toMatchObject({
      on: true,
      inactive: {
        code: "budget-stop", since: Date.UTC(2026, 11, 11, 12), checkouts: [checkout],
        reason: `Rerail turned it off in every checkout of this repository at 2026-12-11 12:00 UTC, because a run of it over ${checkout} passed its deadline of 600000 ms. Checks skipped since in ${checkout}. It stays on in your settings. To run it again, raise RERAIL_RR_DEADLINE_MS (milliseconds) in the Rerail daemon's environment and restart the daemon, or narrow it to fewer folders and choose Try again on the rule in the dashboard. Or turn it off there.`,
      },
    });
    // Nor is it counted among the repository's rules that are on.
    expect(repositoryRuleCounts(stores, repositoryKey)).toEqual({ total: runningCounts.total, on: runningCounts.on - 1 });
    // A session's status line in the repository counts it apart.
    stores.sessionStore().openSession({ host: "codex", sessionId: "turned-off", cwd: checkout }, 1_000, repositoryKey);
    const hud = async () => {
      const presented = await app.request(`/api/presentation?${new URLSearchParams({ repository: checkout, host: "codex", sessionId: "turned-off", onDemand: "true" })}`);
      return ((await presented.json()) as { context?: { session: { hud: Record<string, unknown> } | null } }).context?.session?.hud;
    };
    expect(await hud()).toMatchObject({ turnedOffRuleCount: 1 });
    // Once the person turns the rule off, as the fixes say they may, the status line counts it no longer.
    const mineRule = { kind: "rule", id: "mine-no-print" };
    expect(await setting({ on: false }, mineRule)).toMatchObject({ status: 200 });
    expect(await hud()).not.toHaveProperty("turnedOffRuleCount");
    expect(await setting({ on: null }, mineRule)).toMatchObject({ status: 200 });
    expect(await hud()).toMatchObject({ turnedOffRuleCount: 1 });

    // Try again is the person's: a coding agent's call is refused, a person's runs the rule at its next check.
    const tryAgain = operations.find(operation => operation.id === "repository_rules_try_again")!;
    await expect(invokeOperation(tryAgain, stores, { repository: repositoryKey, ruleId: "mine-no-print" }, { kind: "agent", checkout, folder: "" }))
      .rejects.toMatchObject({ code: "agent-not-permitted" });
    expect(await invokeOperation(tryAgain, stores, { repository: repositoryKey, ruleId: "mine-no-print" }, { kind: "person" }))
      .toEqual({ repositoryKey, cleared: 1 });
    expect((await mine()).rule).not.toHaveProperty("inactive");
    // A stop made through another path to the checkout (a link to it) is still the repository's: its Git folder is one.
    const linked = join(root, "linked");
    symlinkSync(checkout, linked);
    rememberStop(linked, rules, "memory", budgets);
    expect((await mine()).rule).toMatchObject({ inactive: { code: "budget-stop", checkouts: [linked] } });

    // An edited rule is another rule: it runs at its next check, so it reads as running at once, and counts as on.
    const edited = readCreatedRerailRule(createdRulesDirectory(stores.database().$client.name), {
      id: "mine-no-print",
      source: [
        '.policy "mine-no-print" revision 2', '.description "Use logging, not print."', ".language python", ".mode steer",
        '.scope include "src/**/*.py"', '.violation P(at: node) code "P1" "no print"', 'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").', "",
      ].join("\n"),
      files: {},
    });
    if (!edited.ok) throw new Error(edited.reason);
    storeLibraryRule(stores.database(), typescriptPack, { kind: "rerail", rule: edited.rule });
    expect((await mine()).rule).not.toHaveProperty("inactive");
    expect(repositoryRuleCounts(stores, repositoryKey)).toEqual(runningCounts);
    expect(await hud()).not.toHaveProperty("turnedOffRuleCount");
  });

  it("shows a worktree's own copy of a rule Rerail turned off there as turned off in that worktree and the repository, and not in the main checkout", { timeout: 120_000 }, async () => {
    const git = (cwd: string, ...args: string[]) => execFileSync("git", ["-c", "user.name=rerail", "-c", "user.email=rerail@example.com", ...args], { cwd, stdio: "ignore" });
    const source = (scope: string) => [
      '.policy "team-no-print" revision 1', '.description "Use logging, not print."', ".language python", ".mode steer",
      `.scope include "${scope}"`, '.violation P(at: node) code "P1" "no print"', 'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").', "",
    ].join("\n");
    const ruleIn = (root: string) => join(root, ".rerail", "rules", "team-no-print.rerail");
    mkdirSync(join(checkout, ".rerail", "rules"), { recursive: true });
    writeFileSync(ruleIn(checkout), source("**/*.py"));
    git(checkout, "add", "-A");
    git(checkout, "commit", "-q", "-m", "first");
    const worktree = join(root, "worktree");
    git(checkout, "worktree", "add", "-q", "-b", "feat", worktree);
    recordCheckout(stores.database(), worktree, "person");
    // The worktree's own copy differs: that copy is the one its run reads, and the one Rerail turns off.
    writeFileSync(ruleIn(worktree), source("src/**/*.py"));
    // As a run there reads it: the worktree's catalog, its files (the standard library's included) and values.
    const ownCopy = () => {
      const document = checkoutRuleCatalog(stores, stores.checkouts()(worktree)).documents.get("team-no-print");
      if (document?.kind !== "rerail") throw new Error("the worktree's catalog holds no team-no-print");
      return { policies: [ruleIn(worktree)], options: {}, fingerprints: { "team-no-print": ruleFingerprint(rerailRuleFiles(document.rule), null) } };
    };
    const budgets = { deadlineMs: 600_000, threads: 2, memoryBytes: 1024 ** 3, store: false };
    rememberStop(worktree, ownCopy(), "deadline", budgets, undefined, Date.UTC(2026, 11, 11, 12));
    skippedFor(worktree, ownCopy());

    const rule = async (scope: Record<string, string>) => {
      const response = await app.request(`/api/repository/rules?${new URLSearchParams(scope)}`);
      const body = await response.json() as { rules: Array<{ rule: { id: string }; inactive?: { code: string } }> };
      return { etag: response.headers.get("etag"), rule: body.rules.find(entry => entry.rule.id === "team-no-print") };
    };
    expect((await rule({ checkout: worktree })).rule).toMatchObject({ inactive: { code: "budget-stop" } });
    expect((await rule({ checkout })).rule).not.toHaveProperty("inactive");
    expect((await rule({ repository: repositoryKey })).rule).toMatchObject({ inactive: { code: "budget-stop" } });
    // A session's status line counts it in the worktree, and not in the main checkout, whose own copy runs.
    const hud = async (sessionId: string, cwd: string) => {
      stores.sessionStore().openSession({ host: "codex", sessionId, cwd }, 1_000, repositoryKey);
      const presented = await app.request(`/api/presentation?${new URLSearchParams({ repository: cwd, host: "codex", sessionId, onDemand: "true" })}`);
      return ((await presented.json()) as { context?: { session: { hud: Record<string, unknown> } | null } }).context?.session?.hud;
    };
    expect(await hud("in-worktree", worktree)).toMatchObject({ turnedOffRuleCount: 1 });
    expect(await hud("in-main", checkout)).not.toHaveProperty("turnedOffRuleCount");

    // Once the worktree's copy is edited, it runs there at its next check: no view reads it as turned off. The
    // repository view's tag reads that checkout too (`stoppedCheckoutsDigest`), so a worktree's edit shows there.
    const tagged = stoppedCheckoutsDigest(stores, repositoryKey);
    expect(tagged).toContain(worktree);
    writeFileSync(ruleIn(worktree), source("lib/**/*.py"));
    expect(stoppedCheckoutsDigest(stores, repositoryKey)).not.toBe(tagged);
    expect((await rule({ repository: repositoryKey })).rule).not.toHaveProperty("inactive");
    expect((await rule({ checkout: worktree })).rule).not.toHaveProperty("inactive");
    expect(await hud("in-worktree", worktree)).not.toHaveProperty("turnedOffRuleCount");
  });

  it("stores a rule's option values and lists the resolved rule with them", async () => {
    expect(await setting({ config: { option: "type" } })).toMatchObject({ status: 200, body: { settings: [{ config: { option: "type" } }] } });
    const view = await ruleView();
    expect(view).toMatchObject({ config: { option: "type" }, configSource: { option: { by: "repository", folder: "", target: "rule" } }, configError: null });
    expect(JSON.stringify(view.rule)).toContain("\"config\":{\"option\":\"type\"}");
    expect(await setting({ config: null })).toMatchObject({ status: 200, body: { settings: [{ config: null }] } });
    expect(await ruleView()).toMatchObject({ config: null });
  });

  it("shows a rule whose setting's stored options are no JSON as not running, with why, until a change writes its options", async () => {
    expect(await setting({ mode: "log", config: { option: "type" } })).toMatchObject({ status: 200 });
    // The closing brace gone, as a damaged file or a hand edit leaves it.
    const stored = stores.database().$client.prepare("SELECT config_json FROM rule_settings WHERE target_id = ?").pluck();
    stores.database().$client.prepare("UPDATE rule_settings SET config_json = ? WHERE target_id = ?").run('{"option":"type"', RULE);
    const log = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      expect(await ruleView()).toMatchObject({ mode: "log", config: null, configError: expect.stringMatching(/no JSON object/u) });
      expect((await app.request(`/api/library-rules`)).status).toBe(200);

      // A change that names no options keeps them as stored, and the rule still runs nowhere.
      expect(await setting({ mode: "steer" })).toMatchObject({ status: 200, body: { settings: [{ mode: "steer", config: null }] } });
      expect(stored.get(RULE)).toBe('{"option":"type"');
      expect(await ruleView()).toMatchObject({ mode: "steer", config: null, configError: expect.stringMatching(/no JSON object/u) });
    } finally {
      log.mockRestore();
    }

    expect(await setting({ config: null })).toMatchObject({ status: 200, body: { settings: [{ mode: "steer", config: null }] } });
    expect(await ruleView()).toMatchObject({ mode: "steer", config: null, configError: null });
  });

  // An attachments call writes its settings beside its attachments where the repository is set up, and in the set-up it
  // records where it is not.
  it.each([
    { state: "set up", add: [] },
    { state: "not set up yet", add: [{ sourceKind: "pack", sourceId: "typescript" }] },
  ])("keeps a setting's stored options that are no JSON through an attachments call that names no options, repository $state", async ({ state, add }) => {
    if (state === "not set up yet") {
      // As a repository is before its set-up: no attachments and no set-up time; a person may give it settings then.
      stores.database().$client.exec("DELETE FROM rule_attachments; UPDATE repositories SET configured_at = NULL");
    }
    expect(await setting({ mode: "log", config: { option: "type" } })).toMatchObject({ status: 200 });
    const stored = stores.database().$client.prepare("SELECT config_json FROM rule_settings WHERE target_id = ?").pluck();
    stores.database().$client.prepare("UPDATE rule_settings SET config_json = ? WHERE target_id = ?").run('{"option":"type"', RULE);
    const log = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      const settings = [{ targetKind: "rule", targetId: RULE, mode: "steer" }];
      expect(await put("/api/repository/attachments", { repository: repositoryKey, add, settings })).toMatchObject({ status: 200, body: { repository: { setUp: true } } });
      expect(stored.get(RULE)).toBe('{"option":"type"');
      expect(await ruleView()).toMatchObject({ mode: "steer", config: null, configError: expect.stringMatching(/no JSON object/u) });
    } finally {
      log.mockRestore();
    }
  });

  it("answers a write that puts a rule on Block with the note that it steers in this release, and stores block", async () => {
    const blocked = await setting({ mode: "block" });
    expect(blocked).toMatchObject({ status: 200, body: { settings: [{ mode: "block" }], note: BLOCK_STEERS_NOTE } });
    expect(await ruleView()).toMatchObject({ mode: "block" });
    expect((await setting({ mode: "steer" })).body.note).toBeUndefined();

    const attached = await put("/api/repository/attachments", {
      repository: repositoryKey, settings: [{ targetKind: "pack", targetId: "typescript", mode: "block" }],
    });
    expect(attached).toMatchObject({ status: 200, body: { note: BLOCK_STEERS_NOTE } });

    const rule = {
      format: "rerail.policy/v1" as const, id: "acme:no-eval", revision: 1, mode: "block" as const, title: "No eval", description: "No eval.",
      scope: { include: ["**/*.ts"], exclude: [] },
      clauses: [{ id: "no-eval", forbid: { regex: { pattern: String.raw`\beval\(`, source: "file.content" as const } }, violation: { anchor: "witness.span" as const, code: "NO_EVAL", message: "No eval." } }],
    };
    upsertLibraryRule(stores.database(), typescriptPack, { ...rule, mode: "steer" }, "code");
    const upserted = await put("/api/library-rules/acme:no-eval", { kind: "code", rule });
    expect(upserted).toMatchObject({ status: 200, body: { rule: { rule: { mode: "block" } }, note: BLOCK_STEERS_NOTE } });
  });

  it("refuses every write that puts a rule on Block while Block mode is off, and keeps a rule already on Block through edits", async () => {
    const rule = (id: string, message: string, mode: "block" | "steer" = "block") => ({
      format: "rerail.policy/v1" as const, id, revision: 1, mode, title: "No eval", description: "No eval.",
      scope: { include: ["**/*.ts"], exclude: [] },
      clauses: [{ id: "no-eval", forbid: { regex: { pattern: String.raw`\beval\(`, source: "file.content" as const } }, violation: { anchor: "witness.span" as const, code: "NO_EVAL", message } }],
    });
    upsertLibraryRule(stores.database(), typescriptPack, rule("acme:on-block", "No eval.", "steer"), "code");
    upsertLibraryRule(stores.database(), typescriptPack, rule("acme:no-eval", "No eval.", "steer"), "code");
    expect((await setting({ mode: "block" })).status).toBe(200);
    expect((await put("/api/library-rules/acme:on-block", { kind: "code", rule: rule("acme:on-block", "No eval.") })).status).toBe(200);
    vi.stubEnv("RERAIL_EXPERIMENTAL_BLOCK_MODE", "0");
    const refused = { status: 400, body: { error: "experimental-off", message: expect.stringContaining("RERAIL_EXPERIMENTAL_BLOCK_MODE=1") } };

    expect(await setting({ mode: "block" }, { kind: "pack", id: "typescript" })).toMatchObject(refused);
    expect(await put("/api/repository/attachments", {
      repository: repositoryKey, settings: [{ targetKind: "pack", targetId: "typescript", mode: "block" }],
    })).toMatchObject(refused);
    expect(await put("/api/library-rules/acme:no-eval", { kind: "code", rule: rule("acme:no-eval", "No eval.") })).toMatchObject(refused);

    // Writing back what is stored on Block, as an edit of that setting or rule does, keeps it there.
    expect(await setting({ mode: "block", suppressions: "ignore" })).toMatchObject({ status: 200, body: { settings: [{ mode: "block", suppressions: "ignore" }] } });
    expect(await put("/api/repository/attachments", {
      repository: repositoryKey, settings: [{ targetKind: "rule", targetId: RULE, mode: "block" }],
    })).toMatchObject({ status: 200, body: { note: BLOCK_STEERS_NOTE } });
    expect(await put("/api/library-rules/acme:on-block", { kind: "code", rule: rule("acme:on-block", "Never eval.") }))
      .toMatchObject({ status: 200, body: { rule: { rule: { mode: "block" } }, note: BLOCK_STEERS_NOTE } });
    expect(await ruleView()).toMatchObject({ mode: "block" });
    expect((await setting({ mode: "steer" })).status).toBe(200);
    expect(await setting({ mode: "block" })).toMatchObject(refused);
  });

  it("refuses a config the rule's document does not declare, or a value its option does not allow", async () => {
    const unknown = await setting({ config: { opton: "type" } });
    expect(unknown.status).toBe(400);
    expect(unknown.body).toMatchObject({ error: "invalid-setting", message: expect.stringMatching(/`opton` is not an option this document declares/u) });
    const wrongType = await setting({ config: { option: 1 } });
    expect(wrongType.status).toBe(400);
    expect(wrongType.body).toMatchObject({ error: "invalid-setting", message: expect.stringMatching(/config\.option: is not a value of the option's type/u) });
    expect(await ruleView()).toMatchObject({ config: null });
  });

  // A value the option's declaration allows can still make a clause the engine refuses: the fixture rule's pattern is
  // any string, written into a regex, but `[` is no regex. The update is refused and the stored setting stays as it was.
  it("refuses a config the engine cannot compile, keeping the setting before it", async () => {
    const commentPattern = { kind: "rule", id: "comment-pattern" };
    expect(await setting({ config: { pattern: "^// FIXME" } }, commentPattern)).toMatchObject({ status: 200 });
    const refused = await setting({ config: { pattern: "[" } }, commentPattern);
    expect(refused.status).toBe(400);
    expect(refused.body).toMatchObject({ error: "invalid-setting", message: expect.stringMatching(/config: the engine refuses the rule with these values: .*regex/u) });
    const rows = stores.database().select().from(ruleSettings).all().filter(row => row.targetId === commentPattern.id);
    expect(rows.map(row => row.config)).toEqual([{ pattern: "^// FIXME" }]);
  });

  it("refuses config on a pack, in a folder, and on a library rule", async () => {
    expect(await setting({ config: { option: "type" } }, { kind: "pack", id: "typescript" })).toMatchObject({
      status: 400, body: { error: "invalid-setting", message: expect.stringMatching(/config applies to one rule, not to pack typescript/u) },
    });
    expect(await put("/api/repository/settings", { repository: repositoryKey, owner: "repository", folder: "web", targets: [{ kind: "rule", id: RULE }], config: { option: "type" } }))
      .toMatchObject({ status: 400, body: { message: expect.stringMatching(/whole repository/u) } });

    const mine = codeRuleSchema.parse({
      format: "rerail.policy/v1", id: "mine", revision: 1, mode: "log",
      clauses: [{ id: "c", violation: { anchor: "witness.span", code: "X", message: "x" }, forbid: { regex: { pattern: "x", source: "file.content" } } }],
    });
    upsertLibraryRule(stores.database(), typescriptPack, mine, "code");
    expect(await setting({ config: { option: "type" } }, { kind: "rule", id: "mine" })).toMatchObject({
      status: 400, body: { error: "invalid-setting", message: expect.stringMatching(/config applies to rules by Rerail; mine is your library rule/u) },
    });
  });

  const copied = (): CodeRule => {
    const original = typescriptPack.documents.get(RULE)!.rule as CodeRule;
    return { ...original, title: "Our copy", revision: original.revision + 1 };
  };
  /** Your library rule, added to the repository: the rule a delete, a move or a removal of its local copy changes. */
  const YOURS = "local:mine";
  const addYours = (): void => {
    const rule = codeRuleSchema.parse({
      format: "rerail.policy/v1", id: YOURS, revision: 1, mode: "steer",
      clauses: [{ id: "c", violation: { anchor: "witness.span", code: "X", message: "x" }, forbid: { regex: { pattern: "fetch\\(", source: "file.content" } } }],
    });
    upsertLibraryRule(stores.database(), typescriptPack, rule, "code");
    addAttachment(stores.database(), { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: YOURS });
  };
  const send = async (method: string, path: string, body: unknown): Promise<{ status: number }> =>
    await app.request(path, { method, headers: { "content-type": "application/json" }, ...body === undefined ? {} : { body: JSON.stringify(body) } });
  const settingOf = (id = RULE): unknown => stores.database().select().from(ruleSettings).all().find(row => row.targetId === id);
  const yoursGone = (): boolean => getLibraryRule(stores.database(), YOURS) === undefined;
  const moved = (): boolean => existsSync(join(checkout, ".rerail", "rules", "mine.json"));
  it.each<{ method: string; path: string; body: () => unknown; before?: () => Promise<void>; seen: () => unknown; written: unknown }>([
    // A rule of the sample pack turned off: the checkout's program is no longer the installed pack's.
    {
      method: "PUT", path: "/api/repository/settings", body: () => ({ repository: repositoryKey, owner: "repository", targets: [{ kind: "rule", id: "rr-sample-assert" }], on: false }),
      seen: () => settingOf("rr-sample-assert"), written: expect.objectContaining({ on: false }),
    },
    { method: "PUT", path: "/api/repository/attachments", body: () => ({ repository: repositoryKey, settings: [{ targetKind: "rule", targetId: RULE, mode: "log" }] }), seen: settingOf, written: expect.objectContaining({ mode: "log" }) },
    { method: "PUT", path: `/api/library-rules/${RULE}`, body: () => ({ repository: repositoryKey, kind: "code", rule: copied() }), seen: settingOf, written: expect.objectContaining({ on: false }) },
    { method: "DELETE", path: `/api/library-rules/${encodeURIComponent(YOURS)}`, body: () => undefined, before: async () => addYours(), seen: yoursGone, written: true },
    { method: "POST", path: `/api/library-rules/${encodeURIComponent(YOURS)}/move`, body: () => ({ checkout }), before: async () => addYours(), seen: moved, written: true },
    {
      method: "POST", path: `/api/library-rules/${encodeURIComponent(YOURS)}/remove-local`, body: () => ({ checkout, force: true }),
      before: async () => { addYours(); expect((await send("POST", `/api/library-rules/${encodeURIComponent(YOURS)}/move`, { checkout })).status).toBe(200); }, seen: yoursGone, written: true,
    },
  ])("prepares, once $method $path has answered, the programs the repository's checkout runs with what it wrote", { timeout: 120_000 }, async ({ method, path, body, before, seen, written }) => {
    vi.stubEnv("RERAIL_HOME", root);
    installPackDirectory(fixturesPath("packs", "rr-sample"), "rr-sample");
    setUpTestRepository(checkout, { packs: ["rr-sample"] });
    await before?.();
    const atRequest: unknown[] = [];
    const request = onPreparationRequest(() => atRequest.push(seen()));
    try {
      expect((await send(method, path, body())).status).toBe(200);
      expect(atRequest).toEqual([written]);
      await prepareRequestedPrograms();
      await expectStoredProgram(checkout);
    } finally {
      request.mockRestore();
      vi.unstubAllEnvs();
    }
  });

  it.each<[string, (other: string) => string[]]>([["repository", other => [checkout, other].sort()], ["checkout", () => [checkout]]])("prepares the checkouts a %s setting written through one checkout changes", async (owner, prepared) => {
    const other = join(root, "app-2");
    mkdirSync(other);
    execFileSync("git", ["init", "-q", "-b", "main"], { cwd: other, stdio: "ignore" });
    execFileSync("git", ["remote", "add", "origin", "git@github.com:acme/app.git"], { cwd: other, stdio: "ignore" });
    expect(recordCheckout(stores.database(), other, "person").repositoryKey).toBe(repositoryKey);
    const asked: (string | undefined)[] = [];
    const request = onPreparationRequest(folder => asked.push(folder));
    try {
      const answer = await put("/api/repository/settings", { checkout, owner, targets: [{ kind: "rule", id: RULE }], on: false });
      expect([answer.status, asked.sort()]).toEqual([200, prepared(other)]);
    } finally {
      request.mockRestore();
    }
  });

  it("checks config in an attachments call before anything is written", async () => {
    const answer = await put("/api/repository/attachments", {
      repository: repositoryKey,
      add: [{ sourceKind: "rerail_rule", sourceId: RULE, folder: "web" }],
      settings: [{ targetKind: "rule", targetId: RULE, config: { opton: "type" } }],
    });
    expect(answer.status).toBe(400);
    const attachments = await (await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey })}`)).json() as { rules: Array<{ folder: string }> };
    expect(attachments.rules.some(entry => entry.folder === "web")).toBe(false);

    expect(await put("/api/repository/attachments", {
      repository: repositoryKey,
      settings: [{ targetKind: "rule", targetId: RULE, suppressions: "ignore" }, { targetKind: "rule", targetId: RULE, config: { option: "type" } }],
    })).toMatchObject({ status: 200 });
    expect(await ruleView()).toMatchObject({ suppressions: "ignore", config: { option: "type" } });
  });

  it("takes suppressions from a coding agent's MCP call", async () => {
    const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
    const response = await mcp(new Request("http://localhost:4737/mcp", {
      method: "POST",
      headers: {
        host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream",
        [CALLER_CWD_HEADER]: encodeURIComponent(checkout),
      },
      body: JSON.stringify({
        jsonrpc: "2.0", id: 1, method: "tools/call",
        params: { name: "repository_settings_set", arguments: { owner: "checkout", targets: [{ kind: "rule", id: RULE }], suppressions: "ignore" } },
      }),
    }));
    const body = await response.json() as { result: { structuredContent?: unknown; content: unknown } };
    expect(body.result.structuredContent, JSON.stringify(body.result.content)).toMatchObject({ settings: [{ owner: "checkout", ownerId: checkout, suppressions: "ignore" }] });
  });

  // Before, the save's statements waited for another process's write lock on the thread that answers every session's
  // hooks, up to SQLite's 5 s, so the daemon answered nothing else meanwhile, then failed with the lock's error.
  describe("while another process holds the database's write lock", () => {
    const save = (): Promise<unknown> => invokeOperation(operations.find(operation => operation.id === "repository_settings_set")!, stores,
      { repository: repositoryKey, owner: "repository", targets: [{ kind: "rule", id: RULE }], mode: "log" }, { kind: "person" });
    let holder: Database.Database | undefined;
    const holdWriteLock = (): Database.Database => {
      holder = new Database(join(root, "rerail.sqlite"));
      holder.exec("BEGIN IMMEDIATE");
      return holder;
    };

    afterEach(() => {
      if (holder?.inTransaction === true) holder.exec("ROLLBACK");
      holder?.close();
      holder = undefined;
    });

    it("saves a rule's mode once the lock is given back, leaving the thread free meanwhile", async () => {
      const lock = holdWriteLock();
      const saving = save();
      // This thread holds the lock's holder too: a save that waited for the lock here failed before this line ran.
      lock.exec("COMMIT");
      expect(await saving).toMatchObject({ settings: [{ mode: "log" }] });
      expect(await ruleView()).toMatchObject({ mode: "log" });
    });

    it("answers 503 database-busy and changes nothing when the lock stays held through SQLite's 5 s", async () => {
      const before = await ruleView();
      const lock = holdWriteLock();
      await expect(save()).rejects.toMatchObject({ status: 503, code: "database-busy" });
      lock.exec("COMMIT");
      expect(await ruleView()).toMatchObject({ mode: before.mode });
    }, 20_000);
  });
});
