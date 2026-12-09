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
import { libraryRuleCleanResultSchema } from "../../src/api/repository-contracts.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import {
  addAttachment,
  CALLER_CWD_HEADER,
  getLibraryRule,
  loadRuleCatalog,
  recordCheckout,
  setRuleSetting,
  setUpRepository,
  WORKTREE_PACK_ID,
  writeLibraryRule,
} from "../../src/engine/index.js";
import { MOCK_CODE_RULES } from "../../src/cli/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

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

  async function rulesForCheckout(): Promise<EffectiveRuleView[]> {
    const response = await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey, checkout })}`);
    expect(response.status).toBe(200);
    return ((await response.json()) as { rules: EffectiveRuleView[] }).rules;
  }

  it("moves a movable library rule into .rerail/rules/, reports hasLocalFallback, and cleans once merged or forced", async () => {
    // Before migration: library rule has no `hasLocalFallback` property.
    const before = await rulesForCheckout();
    expect(before).toHaveLength(1);
    expect(before[0]!.source.kind).toBe("library_rule");
    expect("hasLocalFallback" in before[0]!).toBe(false);

    // Preserve a repository setting across migrate + clean.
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

    // Migrate resolving checkout automatically from repository key alone.
    const migrated = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/migrate`, { repository: repositoryKey });
    expect(migrated.status).toBe(200);
    expect(migrated.body).toEqual({
      ruleId: RULE_ID,
      checkoutPath: checkout,
      filePath: join(checkout, ".rerail", "rules", "no-raw-fetch.json"),
      relativePath: ".rerail/rules/no-raw-fetch.json",
      alreadyInRepo: false,
      warnings: [],
    });
    expect(existsSync(join(checkout, ".rerail", "rules", "no-raw-fetch.json"))).toBe(true);

    // Repeating migrate reports alreadyInRepo: true.
    const repeat = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/migrate`, { checkout });
    expect(repeat.status).toBe(200);
    expect(repeat.body).toMatchObject({
      ruleId: RULE_ID,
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

    // Clean before committing to main returns waitingForMerge without deleting the local copy.
    const waiting = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/clean`, { repository: repositoryKey });
    expect(waiting.status).toBe(200);
    expect(waiting.body).toMatchObject({
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/heads/main", reason: expect.stringContaining("not yet on main") },
    });
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeDefined();

    // Force-clean removes the local copy while keeping the repo rule and its `mode: "log"` setting.
    const forced = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/clean`, { checkout, force: true });
    expect(forced.status).toBe(200);
    expect(forced.body).toEqual({ ruleId: RULE_ID, cleaned: true, detachedOnly: false });
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeUndefined();

    const afterClean = await rulesForCheckout();
    expect(afterClean).toHaveLength(1);
    expect(afterClean[0]!.source.packId).toBe(WORKTREE_PACK_ID);
    expect("hasLocalFallback" in afterClean[0]!).toBe(false);
    expect(afterClean[0]!.mode).toBe("log");
  });

  it("cleans without force once committed on main, and reports detachedOnly when another repo still uses the rule", async () => {
    const otherCheckout = join(root, "other");
    gitInit(otherCheckout, "git@github.com:acme/other.git");
    const otherKey = recordCheckout(stores.database(), otherCheckout, "person").repositoryKey;
    addAttachment(stores.database(), { repositoryKey: otherKey, folder: "", sourceKind: "library_rule", sourceId: RULE_ID });

    const migrated = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/migrate`, { checkout });
    expect(migrated.status).toBe(200);

    execFileSync("git", ["add", ".rerail/rules"], { cwd: checkout, stdio: "ignore" });
    execFileSync("git", ["commit", "-q", "-m", "add rule"], { cwd: checkout, stdio: "ignore" });

    const cleaned = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/clean`, { checkout });
    expect(cleaned.status).toBe(200);
    expect(cleaned.body).toEqual({ ruleId: RULE_ID, cleaned: true, detachedOnly: true });
    // Still kept in library for the other repository.
    expect(getLibraryRule(stores.database(), RULE_ID)).toBeDefined();
  });

  it("refuses edited copies of By Rerail rules, git-ignored .rerail/rules, and cleaning rules not in the repo", async () => {
    // Clean before migrating refuses with 409 not-in-repo.
    const notInRepo = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/clean`, { checkout });
    expect(notInRepo.status).toBe(409);
    expect(notInRepo.body).toMatchObject({ error: "not-in-repo" });

    // Edited copy of a By Rerail rule (`copiedFromRuleId != null`) is refused with 409 copied-from-rerail.
    const copyId = "local:copied-rule";
    writeLibraryRule(stores.database(), loadRuleCatalog(), {
      kind: "code",
      rule: { ...MOCK_CODE_RULES[0]!, id: copyId, title: "Edited copy" },
    }, { copiedFromRuleId: "typescript:no-any" });
    addAttachment(stores.database(), { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: copyId });

    const refusedCopy = await post(`/api/library-rules/${encodeURIComponent(copyId)}/migrate`, { checkout });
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
    const refusedTurnedOff = await post(`/api/library-rules/${encodeURIComponent(turnedOffId)}/migrate`, { checkout });
    expect(refusedTurnedOff.status).toBe(409);
    expect(refusedTurnedOff.body).toMatchObject({
      error: "rule-turned-off",
      message: expect.stringContaining("turned off"),
    });

    // Git-ignored `.rerail/rules/` refuses with 409 migration-failed and plain-English reason.
    writeFileSync(join(checkout, ".gitignore"), ".rerail/\n");
    const ignored = await post(`/api/library-rules/${encodeURIComponent(RULE_ID)}/migrate`, { checkout });
    expect(ignored.status).toBe(409);
    expect(ignored.body).toMatchObject({
      error: "migration-failed",
      message: expect.stringContaining("Git ignores"),
    });
  });

  it("refuses coding agents calling library_rule_migrate or library_rule_clean via MCP", async () => {
    const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
    for (const name of ["library_rule_migrate", "library_rule_clean"] as const) {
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

  it("allows waitingForMerge.diverged on libraryRuleCleanResultSchema", () => {
    expect(libraryRuleCleanResultSchema.parse({
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/remotes/origin/main", reason: "Differs from local copy.", diverged: true },
    })).toEqual({
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/remotes/origin/main", reason: "Differs from local copy.", diverged: true },
    });
  });
});
