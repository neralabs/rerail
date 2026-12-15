import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { OpenAPIHono } from "@hono/zod-openapi";
import { createRerailApi } from "../../src/api/http.js";
import { createRerailMcpHandler } from "../../src/api/mcp.js";
import { operations } from "../../src/api/operations.js";
import { libraryRuleRemoveLocalResultSchema } from "../../src/api/repository-contracts.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import {
  addAttachment,
  CALLER_CWD_HEADER,
  getLibraryRule,
  loadRuleCatalog,
  PersonalConfigBusyError,
  recordCheckout,
  setRuleSetting,
  setUpRepository,
  withHomeLock,
  withPersonalConfigLockSync,
  WORKTREE_PACK_ID,
  writeLibraryRule,
} from "../../src/engine/index.js";
import { MOCK_CODE_RULES } from "../../src/cli/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { withExperiments } from "../support/environment/experiments.js";

function gitInit(dir: string, remote: string): void {
  mkdirSync(dir, { recursive: true });
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: dir, stdio: "ignore" });
  execFileSync("git", ["config", "user.email", "dev@example.test"], { cwd: dir, stdio: "ignore" });
  execFileSync("git", ["config", "user.name", "Dev"], { cwd: dir, stdio: "ignore" });
  execFileSync("git", ["remote", "add", "origin", remote], { cwd: dir, stdio: "ignore" });
  writeFileSync(join(dir, "README.md"), "# app\n");
  execFileSync("git", ["add", "README.md"], { cwd: dir, stdio: "ignore" });
  execFileSync("git", ["commit", "-q", "-m", "init"], { cwd: dir, stdio: "ignore" });
}

interface EffectiveRuleView {
  readonly rule: { readonly id: string; readonly mode: string };
  readonly source: { readonly kind: string; readonly id: string; readonly packId: string | null };
  readonly mode: string;
  readonly copiedFromRuleId: string | null;
  readonly hasLocalFallback?: boolean;
  readonly personalOrigin?: { readonly fileName: string; readonly scope: string; readonly repositories: readonly string[] };
  readonly shadowsPersonalRule?: boolean;
}

describe("migrating and cleaning library rules through the API", () => {
  let root: string;
  let checkout: string;
  let repositoryKey: string;
  let stores: DatabaseApiStores;
  let app: Pick<OpenAPIHono, "request">;

  const RULE_ID = "local:no-raw-fetch";

  beforeEach(async () => {
    root = realpathSync.native(await mkdtemp(join(tmpdir(), "rerail-api-rule-migrate-")));
    checkout = join(root, "app");
    gitInit(checkout, "git@github.com:acme/app.git");
    const databasePath = join(root, "rerail.sqlite");
    stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    const db = stores.database();
    repositoryKey = recordCheckout(db, checkout, "person").repositoryKey;
    setUpRepository(db, repositoryKey, { packs: [] });
    writeLibraryRule(db, loadRuleCatalog(), {
      kind: "code",
      rule: { ...MOCK_CODE_RULES[0]!, id: RULE_ID, title: "No raw fetch", mode: "steer" },
    });
    addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: RULE_ID });
    app = createRerailApi(stores, operations, { version: "0.0.0-test" });
  });

  afterEach(async () => {
    stores.close();
    await removeFolder(root);
  });

  async function post(path: string, body: Record<string, unknown>): Promise<{ status: number; body: Record<string, unknown> }> {
    const response = await app.request(path, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json() as Record<string, unknown> };
  }

  async function rulesResponse(): Promise<{
    checkoutBranch?: string;
    rules: EffectiveRuleView[];
    shadowedPersonalRules?: Array<{ ruleId: string; title: string; kind: string; fileName: string; folders: string[]; shadowedBy: string }>;
  }> {
    const response = await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey, checkout })}`);
    expect(response.status).toBe(200);
    return (await response.json()) as {
      checkoutBranch?: string;
      rules: Array<EffectiveRuleView & { personalOrigin?: { fileName: string; scope: string; repositories: string[] }; shadowsPersonalRule?: boolean }>;
      shadowedPersonalRules?: Array<{ ruleId: string; title: string; kind: string; fileName: string; folders: string[]; shadowedBy: string }>;
    };
  }

  async function rulesForCheckout(): Promise<EffectiveRuleView[]> {
    return (await rulesResponse()).rules;
  }

  it("answers 404 experimental-off on /api/user-config and 409 new-rules-in-repo on brand-new rules when RERAIL_EXPERIMENTAL_PERSONAL_RULES is unset", async () => {
    const getRes = await app.request("/api/user-config");
    expect(getRes.status).toBe(404);
    expect(await getRes.json()).toMatchObject({ error: "experimental-off" });

    const putRes = await app.request("/api/user-config", {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ defaultLocation: "personal" }),
    });
    expect(putRes.status).toBe(404);
    expect(await putRes.json()).toMatchObject({ error: "experimental-off" });

    const personalId = "local:refused-when-flag-off";
    const personalRule = { ...MOCK_CODE_RULES[0]!, id: personalId, title: "Refused personal rule", mode: "steer" as const };
    const created = await app.request(`/api/library-rules/${encodeURIComponent(personalId)}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ kind: "code", rule: personalRule, attach: true, checkout }),
    });
    expect(created.status).toBe(409);
    expect(await created.json()).toMatchObject({ error: "new-rules-in-repo" });

    // Passing `repositories` when PERSONAL_RULES is off refuses with 404 experimental-off rather than silently ignoring it (F26).
    const withRepos = await app.request(`/api/library-rules/${encodeURIComponent(RULE_ID)}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        kind: "code",
        rule: { ...MOCK_CODE_RULES[0]!, id: RULE_ID, title: "Updated local rule" },
        repositories: ["*"],
      }),
    });
    expect(withRepos.status).toBe(404);
    expect(await withRepos.json()).toMatchObject({ error: "experimental-off" });
  });

  describe("with RERAIL_EXPERIMENTAL_PERSONAL_RULES=1", () => {
    withExperiments("PERSONAL_RULES");

    it("creates personal rules in ~/.rerail/rules/, refuses team rule ids, and surfaces shadowed state", async () => {
    const personalId = "local:my-personal-rule";
    const personalRule = { ...MOCK_CODE_RULES[0]!, id: personalId, title: "My personal rule", mode: "steer" as const };
    const created = await app.request(`/api/library-rules/${encodeURIComponent(personalId)}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ kind: "code", rule: personalRule, attach: true, checkout }),
    });
    expect(created.status).toBe(200);
    expect((await (await app.request(`/api/library-rules/${encodeURIComponent(personalId)}`)).json())).toMatchObject({
      rule: { kind: "code", rule: { id: personalId } },
    });

    const withPersonal = await rulesResponse();
    const personalView = withPersonal.rules.find(rule => rule.rule.id === personalId);
    expect(personalView?.personalOrigin).toMatchObject({ scope: "repositories", repositories: [repositoryKey] });

    // A personal rule cannot take an existing team rule's id in .rerail/rules/.
    const teamId = "local:team-only-rule";
    const teamRule = { ...MOCK_CODE_RULES[0]!, id: teamId, title: "Team rule", mode: "steer" as const };
    mkdirSync(join(checkout, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(checkout, ".rerail", "rules", "team-only-rule.json"), `${JSON.stringify(teamRule, null, 2)}\n`);
    const clash = await app.request(`/api/library-rules/${encodeURIComponent(teamId)}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ kind: "code", rule: teamRule, attach: true, checkout }),
    });
    expect(clash.status).toBe(409);
    expect(await clash.json()).toMatchObject({ error: "team-rule-id-taken" });

    // Omitting attach must still refuse taking a team rule's id.
    const unattachedClash = await app.request(`/api/library-rules/${encodeURIComponent(teamId)}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ kind: "code", rule: teamRule }),
    });
    expect(unattachedClash.status).toBe(409);
    expect(await unattachedClash.json()).toMatchObject({ error: "team-rule-id-taken" });

    // An unattached upsert naming a repository skips resolveTarget (no 404/403) and runs the targetless conflict scan.
    const unattachedNamedClash = await app.request(`/api/library-rules/${encodeURIComponent(teamId)}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ kind: "code", rule: teamRule, repository: "remote:example.com/nonexistent/repo" }),
    });
    expect(unattachedNamedClash.status).toBe(409);
    expect(await unattachedNamedClash.json()).toMatchObject({ error: "team-rule-id-taken" });

    const unattachedNamedOkId = "local:unattached-named-repo-rule";
    const unattachedNamedOk = await app.request(`/api/library-rules/${encodeURIComponent(unattachedNamedOkId)}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        kind: "code",
        rule: { ...MOCK_CODE_RULES[0]!, id: unattachedNamedOkId, title: "Unattached personal rule", mode: "steer" as const },
        repository: "remote:example.com/nonexistent/repo",
      }),
    });
    expect(unattachedNamedOk.status).toBe(200);

    // When a team later commits a `.rerail/rules/` file with the same id as an existing personal rule,
    // `.rerail/rules/` wins and the personal rule is surfaced as shadowed.
    writeFileSync(join(checkout, ".rerail", "rules", "my-personal-rule.json"), `${JSON.stringify({ ...personalRule, title: "Team version" }, null, 2)}\n`);
    const shadowedView = await rulesResponse();
    const winningTeam = shadowedView.rules.find(rule => rule.rule.id === personalId);
    expect(winningTeam?.source).toEqual({ kind: "pack", id: "worktree", packId: "worktree" });
    expect(winningTeam?.shadowsPersonalRule).toBe(true);
    expect(shadowedView.shadowedPersonalRules).toEqual([
      expect.objectContaining({ ruleId: personalId, shadowedBy: "worktree" }),
    ]);
  });

  it("reads and updates defaultLocation via GET/PUT /api/user-config", async () => {
    const initial = await app.request("/api/user-config");
    expect(initial.status).toBe(200);
    expect(await initial.json()).toMatchObject({ defaultLocation: "team", error: null });

    const saved = await app.request("/api/user-config", {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ defaultLocation: "personal" }),
    });
    expect(saved.status).toBe(200);
    expect(await saved.json()).toMatchObject({ defaultLocation: "personal", error: null });

    const reread = await app.request("/api/user-config");
    expect(reread.status).toBe(200);
    expect(await reread.json()).toMatchObject({ defaultLocation: "personal", error: null });
  });
  });

  it("moves a movable library rule into .rerail/rules/, reports checkoutBranch and hasLocalFallback, and removes local copy when forced", async () => {
    // Before migration: library rule has no `hasLocalFallback` property, and checkoutBranch is reported.
    const beforeResp = await rulesResponse();
    expect(beforeResp.checkoutBranch).toBe("main");
    const before = beforeResp.rules;
    expect(before).toHaveLength(1);
    expect(before[0]!.source.kind).toBe("library_rule");
    expect("hasLocalFallback" in before[0]!).toBe(false);

    // Preserve a repository setting across move + remove-local.
    setRuleSetting(stores.database(), {
      owner: { kind: "repository", repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: RULE_ID,
      on: true,
      mode: "log",
      suppressions: null,
      config: null,
    });

    // Move resolving checkout automatically from repository key alone, returning current branch.
    const migrated = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/move`, { repository: repositoryKey });
    expect(migrated.status).toBe(200);
    expect(migrated.body).toEqual({
      ruleId: RULE_ID,
      checkoutPath: checkout,
      branch: "main",
      filePath: join(checkout, ".rerail", "rules", "no-raw-fetch.json"),
      relativePath: ".rerail/rules/no-raw-fetch.json",
      alreadyInRepo: false,
      warnings: [],
    });
    expect(existsSync(join(checkout, ".rerail", "rules", "no-raw-fetch.json"))).toBe(true);

    // Repeating move reports alreadyInRepo: true with branch.
    const repeat = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/move`, { checkout });
    expect(repeat.status).toBe(200);
    expect(repeat.body).toMatchObject({
      ruleId: RULE_ID,
      branch: "main",
      relativePath: ".rerail/rules/no-raw-fetch.json",
      alreadyInRepo: true,
      warnings: [],
    });

    // `repository_rules_get` now serves the worktree rule with `hasLocalFallback: true`.
    const afterMigrate = await rulesForCheckout();
    expect(afterMigrate).toHaveLength(1);
    expect(afterMigrate[0]!.source).toEqual({ kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID });
    expect(afterMigrate[0]!.hasLocalFallback).toBe(true);
    expect(afterMigrate[0]!.mode).toBe("log");

    // Remove-local before committing to main returns waitingForMerge without deleting the local copy.
    const waiting = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/remove-local`, { repository: repositoryKey });
    expect(waiting.status).toBe(200);
    expect(waiting.body).toMatchObject({
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/heads/main", reason: expect.stringContaining("not yet on main") },
    });
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeDefined();

    // Force remove-local removes the local copy while keeping the repo rule and its `mode: "log"` setting.
    const forced = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/remove-local`, { checkout, force: true });
    expect(forced.status).toBe(200);
    expect(forced.body).toEqual({ ruleId: RULE_ID, cleaned: true, detachedOnly: false });
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeUndefined();

    const afterCleanResp = await rulesResponse();
    expect("checkoutBranch" in afterCleanResp).toBe(false);
    const afterClean = afterCleanResp.rules;
    expect(afterClean).toHaveLength(1);
    expect(afterClean[0]!.source.packId).toBe(WORKTREE_PACK_ID);
    expect("hasLocalFallback" in afterClean[0]!).toBe(false);
    expect(afterClean[0]!.mode).toBe("log");
  });

  it("auto-retires a matching merged local copy during GET /api/repository/rules once committed on main", async () => {
    setRuleSetting(stores.database(), {
      owner: { kind: "repository", repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: RULE_ID,
      on: true,
      mode: "log",
      suppressions: null,
      config: null,
    });

    const moved = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/move`, { checkout });
    expect(moved.status).toBe(200);

    // Before committing on main, GET /api/repository/rules keeps the local fallback copy.
    const beforeCommit = await rulesForCheckout();
    expect(beforeCommit[0]!.hasLocalFallback).toBe(true);
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeDefined();

    // After committing `.rerail/rules` to `main`, GET /api/repository/rules retires the matching local copy automatically.
    execFileSync("git", ["add", ".rerail/rules"], { cwd: checkout, stdio: "ignore" });
    execFileSync("git", ["commit", "-q", "-m", "commit rule on main"], { cwd: checkout, stdio: "ignore" });

    const afterCommit = await rulesForCheckout();
    expect(afterCommit).toHaveLength(1);
    expect(afterCommit[0]!.source.packId).toBe(WORKTREE_PACK_ID);
    expect("hasLocalFallback" in afterCommit[0]!).toBe(false);
    expect(afterCommit[0]!.mode).toBe("log");
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeUndefined();
  });

  it("removes local copy without force once committed on main, and reports detachedOnly when another repo still uses the rule", async () => {
    const otherCheckout = join(root, "other");
    gitInit(otherCheckout, "git@github.com:acme/other.git");
    const otherKey = recordCheckout(stores.database(), otherCheckout, "person").repositoryKey;
    addAttachment(stores.database(), { repositoryKey: otherKey, folder: "", sourceKind: "library_rule", sourceId: RULE_ID });

    const migrated = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/move`, { checkout });
    expect(migrated.status).toBe(200);

    execFileSync("git", ["add", ".rerail/rules"], { cwd: checkout, stdio: "ignore" });
    execFileSync("git", ["commit", "-q", "-m", "add rule"], { cwd: checkout, stdio: "ignore" });

    const cleaned = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/remove-local`, { checkout });
    expect(cleaned.status).toBe(200);
    expect(cleaned.body).toEqual({ ruleId: RULE_ID, cleaned: true, detachedOnly: true });
    // Still kept in library for the other repository.
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeDefined();
  });

  it("refuses edited copies of By Rerail rules, git-ignored .rerail/rules, and removing local copies not in the repo", async () => {
    // Remove-local before moving refuses with 409 not-in-repo.
    const notInRepo = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/remove-local`, { checkout });
    expect(notInRepo.status).toBe(409);
    expect(notInRepo.body).toMatchObject({ error: "not-in-repo" });

    // Edited copy of a By Rerail rule (`copiedFromRuleId != null`) is refused with 409 copied-from-rerail.
    const copyId = "local:copied-rule";
    writeLibraryRule(stores.database(), loadRuleCatalog(), {
      kind: "code",
      rule: { ...MOCK_CODE_RULES[0]!, id: copyId, title: "Edited copy" },
    }, { copiedFromRuleId: "typescript:no-any" });
    addAttachment(stores.database(), { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: copyId });

    const refusedCopy = await post(`/api/library-rules/${encodeURIComponent(copyId)}/move`, { checkout });
    expect(refusedCopy.status).toBe(409);
    expect(refusedCopy.body).toMatchObject({
      error: "copied-from-rerail",
      message: expect.stringContaining("typescript:no-any"),
    });

    // Turned-off library rule (`on: false` in rule_settings) is refused with 409 rule-turned-off.
    const turnedOffId = "local:turned-off-rule";
    writeLibraryRule(stores.database(), loadRuleCatalog(), {
      kind: "code",
      rule: { ...MOCK_CODE_RULES[0]!, id: turnedOffId, title: "Turned off rule" },
    });
    addAttachment(stores.database(), { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: turnedOffId });
    setRuleSetting(stores.database(), {
      owner: { kind: "repository", repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: turnedOffId,
      on: false,
      mode: null,
      suppressions: null,
      config: null,
    });
    const refusedTurnedOff = await post(`/api/library-rules/${encodeURIComponent(turnedOffId)}/move`, { checkout });
    expect(refusedTurnedOff.status).toBe(409);
    expect(refusedTurnedOff.body).toMatchObject({
      error: "rule-turned-off",
      message: expect.stringContaining("turned off"),
    });

    // Git-ignored `.rerail/rules/` refuses with 409 migration-failed and plain-English reason.
    writeFileSync(join(checkout, ".gitignore"), ".rerail/\n");
    const ignored = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/move`, { checkout });
    expect(ignored.status).toBe(409);
    expect(ignored.body).toMatchObject({
      error: "migration-failed",
      message: expect.stringContaining("Git ignores"),
    });
  });

  it("refuses coding agents calling library_rule_move or library_rule_remove_local via MCP", async () => {
    const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
    for (const name of ["library_rule_move", "library_rule_remove_local"] as const) {
      const response = await mcp(new Request("http://localhost:4737/mcp", {
        method: "POST",
        headers: {
          host: "localhost:4737",
          "content-type": "application/json",
          accept: "application/json, text/event-stream",
          [CALLER_CWD_HEADER]: encodeURIComponent(checkout),
        },
        body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { id: RULE_ID } } }),
      }));
      const body = await response.json() as { result: { isError?: boolean; content: Array<{ text: string }> } };
      expect(body.result.isError).toBe(true);
      expect(body.result.content[0]!.text).toMatch(/^agent-not-permitted:/u);
    }
  });

  it("allows waitingForMerge.diverged on libraryRuleRemoveLocalResultSchema", () => {
    expect(libraryRuleRemoveLocalResultSchema.parse({
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/remotes/origin/main", reason: "Differs from local copy.", diverged: true },
    })).toEqual({
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/remotes/origin/main", reason: "Differs from local copy.", diverged: true },
    });
  });

  describe("personal config error and lock handling (RERAIL_EXPERIMENTAL_PERSONAL_RULES=1)", () => {
    withExperiments("PERSONAL_RULES");

    it("refuses PUT /api/repository/attachments when personal config.json is invalid before writing SQLite settings (F6)", async () => {
    const api = createRerailApi(stores, operations, { version: "0.0.0-test" });
    const createRes = await api.request(`/api/library-rules/${encodeURIComponent("local:atomic-attach")}`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        kind: "code",
        rule: { ...MOCK_CODE_RULES[0]!, id: "local:atomic-attach", title: "Atomic attach" },
      }),
    });
    expect(createRes.status).toBe(200);
    writeFileSync(join(root, "config.json"), "{ invalid json", "utf8");
    const res = await api.request("/api/repository/attachments", {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        checkout,
        add: [{ sourceKind: "library_rule", sourceId: "local:atomic-attach", folder: "" }],
        settings: [{ targetKind: "rule", targetId: "local:atomic-attach", folder: "", mode: "log" }],
      }),
    });
    expect(res.status).toBe(409);
    const settingsAfter = stores.database().$client.prepare("SELECT * FROM rule_settings WHERE target_id = ?").all("local:atomic-attach");
    expect(settingsAfter).toEqual([]);
  });

  it("maps a busy personal-config lock to 409 personal-config-busy instead of invalid-personal-config (F15)", async () => {
    const api = createRerailApi(stores, operations, { version: "0.0.0-test" });
    await withHomeLock(
      root,
      {
        name: "personal-config",
        waitMs: 0,
        withoutEngine: "folder",
        busy: () => new Error("busy"),
      },
      async () => {
        expect(() => withPersonalConfigLockSync(root, () => "nope", { waitMs: 20 })).toThrow(PersonalConfigBusyError);
        const res = await api.request("/api/user-config", {
          method: "PUT",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ defaultLocation: "personal" }),
        });
        expect(res.status).toBe(409);
        expect(await res.json()).toMatchObject({ error: "personal-config-busy" });
      },
    );
  }, 15_000);
  });
});
