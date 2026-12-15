import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRerailApi } from "../../src/api/http.js";
import { createRerailMcpHandler } from "../../src/api/mcp.js";
import { operations } from "../../src/api/operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import { CALLER_CWD_HEADER, type CodeRuleViolation, getLibraryRule, loadRuleCatalog, recordCheckout, SECRET_FILE_FINDING_MESSAGE, SqliteAuditStore, upsertLibraryRule } from "../../src/engine/index.js";
import { MOCK_CODE_RULES } from "../../src/cli/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("REPOSITORY_SCAN");

const span = (startColumn: number) => ({ startByte: startColumn, endByte: startColumn + 1, startLine: 0, startColumn, endLine: 0, endColumn: startColumn + 1 });

/** Findings of a rule with a clause per guess at a secret-like file's next character, and one in an ordinary file. */
const FOUND: CodeRuleViolation[] = [
  {
    id: "sha256:c12", ruleId: "probe", clauseId: "c12", code: "GUESS_M", mode: "log", message: "next is M", path: "config/serviceaccount.json",
    span: span(30), captures: { X: [span(30)] }, variables: { X: "M" }, fix: { span: span(30), text: "N" },
  },
  {
    id: "sha256:c42", ruleId: "probe", clauseId: "c42", code: "GUESS_I", mode: "log", message: "next is I", path: "config/serviceaccount.json",
    span: span(31), captures: {}, variables: {},
  },
  { id: "sha256:ok", ruleId: "rule", clauseId: "clause", code: "CODE", mode: "log", message: "plain finding", path: "src/a.ts", span: span(0), captures: {}, variables: {} },
];

describe("findings in a secret-like file, as a coding agent reads them", () => {
  let root: string;
  let checkout: string;
  let stores: DatabaseApiStores;
  let mcp: (request: Request) => Promise<Response>;

  beforeEach(async () => {
    root = realpathSync.native(await mkdtemp(join(tmpdir(), "rerail-secret-findings-")));
    checkout = join(root, "app");
    mkdirSync(join(checkout, "src"), { recursive: true });
    execFileSync("git", ["init", "-q", "-b", "main"], { cwd: checkout, stdio: "ignore" });
    execFileSync("git", ["remote", "add", "origin", "git@github.com:acme/app.git"], { cwd: checkout, stdio: "ignore" });
    const databasePath = join(root, "rerail.sqlite");
    stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    const repositoryKey = recordCheckout(stores.database(), checkout, "person").repositoryKey;
    stores.sessionStore().openSession({ host: "codex", sessionId: "s", cwd: checkout }, 1_000, repositoryKey);
    stores.auditControls().claimRepositoryAudit("s", checkout);
    const audits = new SqliteAuditStore(databasePath);
    try {
      const auditId = audits.start({ sessionId: "s", workspaceRoot: checkout, scope: "repository", mode: "log", revision: 1, catalogRevision: null, ruleRevisions: [], paths: [] });
      audits.finish(auditId, { status: "completed", violations: FOUND });
      stores.auditControls().finishRepositoryAudit("s", checkout, auditId, "completed");
    } finally {
      audits.close();
    }
    mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
  });

  afterEach(async () => {
    vi.unstubAllEnvs();
    stores.close();
    await removeFolder(root);
  });

  async function call(name: string, args: Record<string, unknown>): Promise<Record<string, unknown> | string> {
    const response = await mcp(new Request("http://localhost:4737/mcp", {
      method: "POST",
      headers: { host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream", [CALLER_CWD_HEADER]: encodeURIComponent(checkout) },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: args } }),
    }));
    const body = await response.json() as { result: { isError?: boolean; structuredContent?: Record<string, unknown>; content: Array<{ text: string }> } };
    return body.result.isError === true ? body.result.content[0]!.text : body.result.structuredContent!;
  }

  /** What every withheld finding of rule `probe` in the secret-like file reads as: rule and file, nothing that tells one from another. */
  const withheld = {
    ruleId: "probe", clauseId: "", code: "", mode: "log", message: SECRET_FILE_FINDING_MESSAGE, path: "config/serviceaccount.json", captures: {}, variables: {},
  };

  it("audit_settings_get gives the repository audit's findings there once per rule and file, with no message, fix, clause or span", async () => {
    const answer = await call("audit_settings_get", { sessionId: "s" }) as { repositoryAuditRecord: { violations: Array<Record<string, unknown>> } };
    // Two clauses fired in the secret-like file; the agent reads one finding of the rule there, so how many tells nothing.
    expect(answer.repositoryAuditRecord.violations).toHaveLength(2);
    const [first, plain] = answer.repositoryAuditRecord.violations;
    expect(first).toEqual({ id: expect.any(String), ...withheld });
    expect(plain).toMatchObject(FOUND[2]!);
    // A person reads them whole.
    const person = createRerailApi(stores, operations, { version: "0.0.0-test" });
    const read = await (await person.request("/api/sessions/s/audit-settings")).json() as { repositoryAuditRecord: { violations: unknown[] } };
    expect(read.repositoryAuditRecord.violations).toMatchObject(FOUND);
  });

  it("repository_audit_entries_list counts no match of a query inside what it withholds", async () => {
    const auditId = (await call("audit_settings_get", { sessionId: "s" }) as { repositoryAudit: { auditId: string } }).repositoryAudit.auditId;
    const entries = (args: Record<string, unknown>) => call("repository_audit_entries_list", { auditId, ...args });
    for (const q of ["next is", "c12", "GUESS", "\"M\""]) expect(await entries({ q })).toEqual({ entries: [], total: 0 });
    expect(await entries({ code: "GUESS_M" })).toEqual({ entries: [], total: 0 });
    expect(await entries({ q: "plain" })).toMatchObject({ total: 1, entries: [{ kind: "violation", violation: FOUND[2] }] });
    // What it does show of them matches, ordered and paged as the store pages a person's.
    const all = await entries({ kind: "violation" }) as { entries: Array<{ violation: Record<string, unknown> }>; total: number };
    expect(all.total).toBe(2);
    expect(all.entries.map(entry => entry.violation.path)).toEqual(["config/serviceaccount.json", "src/a.ts"]);
    expect(await entries({ q: "serviceaccount" })).toMatchObject({ total: 1, entries: [{ violation: withheld }] });
    expect(await entries({ kind: "violation", limit: 1, offset: 1 })).toMatchObject({ total: 2, entries: [{ violation: FOUND[2] }] });
    // A person's query matches the stored text.
    const person = createRerailApi(stores, operations, { version: "0.0.0-test" });
    expect(await (await person.request(`/api/repository-audits/${auditId}/entries?q=next%20is`)).json()).toMatchObject({ total: 2 });
  });

  it("violations_list and audits_list name the rule and file only", async () => {
    const listed = await call("violations_list", { since: 0, ruleId: "probe" }) as { violations: Array<Record<string, unknown>> };
    for (const violation of listed.violations) {
      expect(violation).toMatchObject({ ruleId: "probe", clauseId: "", code: "", message: SECRET_FILE_FINDING_MESSAGE, span: null, fix: null });
    }
    const audits = await call("audits_list", {}) as { audits: Array<{ violations: Array<Record<string, unknown>> }> };
    const probe = audits.audits.flatMap(audit => audit.violations).filter(violation => violation.ruleId === "probe");
    expect(probe).toEqual([{ id: expect.any(String), ...withheld }]);
  });

  it("violations_list gives each violation's steer as the coding agent reads it, one it was not told of as Steer would send it", async () => {
    const person = createRerailApi(stores, operations, { version: "0.0.0-test" });
    const listed = await (await person.request("/api/violations?since=0")).json() as { violations: Array<{ ruleId: string; message: string; steer: string }> };
    const plain = listed.violations.find(violation => violation.ruleId === "rule")!;
    const [lead, line, latitude, ...rest] = plain.steer.split("\n");
    expect([lead, line, rest]).toEqual(["Rerail found 1 problem in your last edit:", "- `src/a.ts:1:1` — plain finding [rule]", []]);
    expect(latitude).toMatch(/^Fix it, or tell the user in one line why you won't and .*rerail feedback rule /u);
    // The person reads the message of a finding in a secret-like file; its steer withheld it, as the agent's did.
    for (const probe of listed.violations.filter(violation => violation.ruleId === "probe")) {
      expect(probe.message).toMatch(/^next is /u);
      expect(probe.steer).toContain(`- \`config/serviceaccount.json\` — ${SECRET_FILE_FINDING_MESSAGE} [probe]`);
      expect(probe.steer).not.toContain("next is");
    }
  });

  it("records a library rule an agent writes as the agent's, and one a person writes again as the person's", async () => {
    const rule = MOCK_CODE_RULES[1]!;
    upsertLibraryRule(stores.database(), loadRuleCatalog(), rule, "code");
    expect(await call("library_rules_upsert", { id: rule.id, kind: "code", rule })).toMatchObject({ rule: { rule: { id: rule.id } } });
    expect(getLibraryRule(stores.database(), rule.id)?.changedByAgent).toBe(true);
    const person = createRerailApi(stores, operations, { version: "0.0.0-test" });
    const written = await person.request(`/api/library-rules/${rule.id}`, {
      method: "PUT", headers: { "content-type": "application/json" }, body: JSON.stringify({ kind: "code", rule }),
    });
    expect(written.status).toBe(200);
    expect(getLibraryRule(stores.database(), rule.id)?.changedByAgent).toBe(false);
  });

  it("pages a large repository audit for an agent with one store page, its withheld findings once per rule and file", async () => {
    // 300 clauses of the probe rule fired in the secret-like file, and 250 ordinary findings, one a file.
    const guesses = Array.from({ length: 300 }, (_, index): CodeRuleViolation => ({
      id: `sha256:g${index}`, ruleId: "probe", clauseId: `c${index}`, code: `GUESS_${index}`, mode: "log", message: `next is ${index}`,
      path: "config/serviceaccount.json", span: span(index), captures: {}, variables: {},
    }));
    const plain = Array.from({ length: 250 }, (_, index): CodeRuleViolation => ({
      id: `sha256:p${index}`, ruleId: "rule", clauseId: "clause", code: "CODE", mode: "log", message: "plain finding",
      path: `src/f${String(index).padStart(3, "0")}.ts`, span: span(0), captures: {}, variables: {},
    }));
    const audits = new SqliteAuditStore(join(root, "rerail.sqlite"));
    const auditId = audits.start({ sessionId: "s", workspaceRoot: checkout, scope: "repository", mode: "log", revision: 2, catalogRevision: null, ruleRevisions: [], paths: [] });
    try {
      audits.finish(auditId, { status: "completed", violations: [...guesses, ...plain] });
      // The checkout's repository audit is now this one (its first is done, so no claim starts another).
      stores.database().$client.prepare("UPDATE repository_audits SET audit_id = ?").run(auditId);
    } finally {
      audits.close();
    }
    const read = vi.spyOn(stores.audits, "listRepositoryAuditEntries");
    const page = await call("repository_audit_entries_list", { auditId, kind: "violation", limit: 50, offset: 100 }) as {
      entries: Array<{ violation: CodeRuleViolation }>; total: number;
    };
    // The withheld finding sorts first (its code reads empty), then the ordinary ones by path.
    expect(page.total).toBe(251);
    expect(page.entries.map(entry => entry.violation.path)).toEqual(plain.slice(99, 149).map(violation => violation.path));
    // One store read of the page asked for, which returns that page alone: the agent's answer parses nothing past it.
    expect(read).toHaveBeenCalledTimes(1);
    expect(read.mock.calls[0]![0]).toMatchObject({ auditId, limit: 50, offset: 100, withheld: { paths: ["config/serviceaccount.json"] } });
    expect(read.mock.results[0]!.value.entries).toHaveLength(50);
    const first = await call("repository_audit_entries_list", { auditId, kind: "violation", limit: 2 }) as { entries: Array<{ violation: CodeRuleViolation }> };
    expect(first.entries.map(entry => entry.violation)).toEqual([
      expect.objectContaining({ ruleId: "probe", clauseId: "", code: "", path: "config/serviceaccount.json" }),
      expect.objectContaining(plain[0]!),
    ]);
    expect(await call("repository_audit_entries_list", { auditId, code: "GUESS_7" })).toEqual({ entries: [], total: 0 });
  });
});
