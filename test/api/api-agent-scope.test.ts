import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createRerailMcpHandler } from "../../src/api/mcp.js";
import { operationInputShape, operations } from "../../src/api/operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import { addAttachment, CALLER_CWD_HEADER, loadRuleCatalog, recordCheckout, SqliteAuditStore, writeLibraryRule } from "../../src/engine/index.js";
import { MOCK_CODE_RULES } from "../../src/cli/index.js";
import { withExperiments } from "../support/environment/experiments.js";
import { removeFolder } from "../support/platform/remove-folder.js";

// Every operation runs here, those of an experimental feature too.
withExperiments(...new Set(operations.flatMap(operation => (operation.experiment === undefined ? [] : [operation.experiment]))));

function gitRepository(path: string, origin: string): string {
  mkdirSync(path, { recursive: true });
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: path, stdio: "ignore" });
  execFileSync("git", ["remote", "add", "origin", origin], { cwd: path, stdio: "ignore" });
  return path;
}

/** What names the other repository and its data: the agent never sends {@link MARK}, which all its text holds. */
interface Victim {
  readonly checkout: string;
  readonly repositoryKey: string;
  readonly sessionId: string;
  readonly auditId: string;
  readonly ruleId: string;
}

const MARK = "victimonly";

/** `refuses`: the call is refused as the agent guard refuses; `answers`: it answers, with none of the other repository's data. */
type Probe = readonly ["refuses" | "answers", Record<string, unknown>];

/**
 * How each operation answers a coding agent at work in its own repository that names another repository's checkout, key,
 * session, audit or rule, or names none. Every operation has an entry: one added without one fails here, and so does one
 * whose input can name a repository's data (a checkout, a repository, a session, an audit, a rule) without a probe it
 * must refuse.
 */
function probes(victim: Victim, ownSession: string, ownCheckout: string): Record<string, readonly Probe[]> {
  const { checkout, repositoryKey: repository, sessionId, auditId, ruleId } = victim;
  const rule = { ...MOCK_CODE_RULES[0]!, id: ruleId, title: "claimed" };
  return {
    // The person's presentation preferences: none is set for the other repository here.
    presentation_preferences_list: [["answers", {}]],
    presentation_preferences_upsert: [["refuses", { repository: checkout, host: "", presence: "silent" }]],
    presentation_preferences_remove: [["refuses", { repository: checkout, host: "" }]],
    presentation_get: [["refuses", { repository: checkout, host: "omp" }]],
    rules_activity: [["refuses", { since: 0, repository }], ["refuses", { since: 0, checkout }], ["answers", { since: 0 }], ["answers", { since: 0, checkout: ownCheckout }]],
    rule_packs_list: [["refuses", { checkout }], ["answers", {}]],
    coding_agents_list: [["answers", {}]],
    audit_settings_get: [["refuses", { sessionId }]],
    audit_settings_update: [["refuses", { sessionId, mode: "log" }]],
    audit_requests_create: [["refuses", { sessionId }]],
    audit_requests_list: [["refuses", { sessionId }]],
    repository_audits_list: [["refuses", { repository }], ["answers", {}]],
    repository_audit_entries_list: [["refuses", { auditId }]],
    audits_list: [["refuses", { repository }], ["answers", {}]],
    violations_list: [["refuses", { since: 0, repository }], ["refuses", { since: 0, checkout }], ["answers", { since: 0 }], ["answers", { since: 0, checkout: ownCheckout }], ["answers", { since: 0, sessionId }], ["answers", { since: 0, ruleId }]],
    sessions_list: [["refuses", { repository }], ["refuses", { checkout }], ["answers", {}], ["answers", { checkout: ownCheckout }]],
    sessions_get: [["refuses", { sessionId }]],
    session_events: [["refuses", { sessionId }]],
    work_links_list: [["refuses", { sessionId }]],
    work_links_add: [["refuses", { sessionId, kind: "branch", reference: "main" }]],
    provenance_claims_add: [["refuses", { sessionId, paths: [join(checkout, "a.ts")] }], ["refuses", { sessionId: ownSession, paths: [join(checkout, "a.ts")] }]],
    provenance_dispatch: [["refuses", { sessionId: ownSession, by: { sessionId } }], ["refuses", { sessionId, by: { sessionId: ownSession } }]],
    repositories_list: [["answers", {}]],
    repository_checkouts_list: [["refuses", { repository }], ["answers", {}]],
    repository_context_get: [["refuses", { checkout }], ["refuses", { repository }], ["answers", {}]],
    migrations_pending: [["refuses", { checkout }], ["refuses", { repository }], ["answers", {}], ["answers", { checkout: ownCheckout }]],
    repository_rules_get: [["refuses", { checkout }], ["refuses", { repository }], ["answers", {}]],
    repository_settings_set: [
      ["refuses", { checkout, owner: "checkout", targets: [{ kind: "rule", id: ruleId }], on: false }],
      ["refuses", { repository, owner: "repository", targets: [{ kind: "rule", id: ruleId }], on: false }],
    ],
    repository_attachments_set: [["refuses", { checkout, add: [] }], ["refuses", { repository, configure: true }]],
    repository_start: [["refuses", { checkout, scope: "checkout" }]],
    repository_stop: [["refuses", { checkout, scope: "checkout" }]],
    repository_reset: [["refuses", { repository }]],
    repository_rules_try_again: [["refuses", { repository }], ["refuses", { checkout, ruleId: "other-rule" }]],
    repository_follow_gitignore_set: [["refuses", { checkout, followGitignore: true }]],
    repository_link: [["refuses", { repository, address: "https://example.test/other/elsewhere.git" }]],
    checkouts_accept: [["refuses", { checkout }], ["refuses", { checkout: ownCheckout }]],
    rule_packs_recommend: [["refuses", { checkout }]],
    rule_packs_published: [["refuses", { checkout }]],
    rerail_rules_list: [["answers", {}]],
    library_rules_list: [["answers", {}]],
    library_rules_get: [["refuses", { id: ruleId }]],
    library_rules_upsert: [["refuses", { id: ruleId, kind: "code", rule }]],
    library_rules_remove: [["refuses", { id: ruleId }]],
    library_rule_move: [["refuses", { id: ruleId, repository }], ["refuses", { id: ruleId, checkout: ownCheckout }]],
    library_rule_remove_local: [["refuses", { id: ruleId, repository }], ["refuses", { id: ruleId, checkout: ownCheckout }]],
    merge_assist_get: [["refuses", { checkout }]],
    merge_assist_scan: [["refuses", { checkout }]],
    merge_assist_settings_get: [["refuses", { checkout }]],
    merge_assist_settings_set: [["refuses", { checkout, enabled: true }]],
    merge_assist_conflict_dismiss: [["refuses", { checkout, conflictId: "conflict" }]],
  };
}

/** Inputs that name a repository's data. */
const SCOPED_INPUTS = ["checkout", "repository", "sessionId", "auditId", "id"];

/** The refusals the agent guard and the history scope give, each said as for what does not exist where that is the answer. */
const REFUSAL = /^(?:agent-not-permitted|session-not-found|rule-not-found|repository-audit-not-found|checkout-not-found): /u;

describe("every operation's answer to a coding agent that names another repository", () => {
  let root: string;
  let agent: string;
  let victim: Victim;
  let stores: DatabaseApiStores;

  beforeEach(async () => {
    root = realpathSync.native(await mkdtemp(join(tmpdir(), "rerail-agent-scope-")));
    const checkout = gitRepository(join(root, "other"), "https://example.test/scope/other.git");
    agent = gitRepository(join(root, "agent"), "https://example.test/scope/agent.git");
    const databasePath = join(root, "rerail.sqlite");
    stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
      codingAgents: async () => [],
      publishedRulePacks: { read: async () => ({ packs: [], readAt: 0 }) },
    });
    const db = stores.database();
    const repositoryKey = recordCheckout(db, checkout, "person").repositoryKey;
    const agentKey = recordCheckout(db, agent, "person").repositoryKey;
    const sessions = stores.sessionStore();
    for (const [sessionId, cwd, key] of [["other-session", checkout, repositoryKey], ["agent-session", agent, agentKey]] as const) {
      sessions.openSession({ host: "codex", sessionId, cwd }, 1_000, key);
    }
    sessions.append({ sessionId: "other-session", eventId: "prompt", kind: "user-prompt", observedAt: 2_000, payload: { text: `${MARK} prompt` } });
    sessions.linkWork({ sessionId: "other-session", kind: "branch", reference: `${MARK}-branch` });
    writeLibraryRule(db, loadRuleCatalog(), { kind: "code", rule: { ...MOCK_CODE_RULES[0]!, id: "other-rule", title: `${MARK} rule` } });
    addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "other-rule" });
    const audits = new SqliteAuditStore(databasePath);
    try {
      stores.auditControls().claimRepositoryAudit("other-session", checkout);
      const auditId = audits.start({ sessionId: "other-session", workspaceRoot: checkout, scope: "repository", mode: "log", revision: 1, catalogRevision: null, ruleRevisions: [], paths: [] });
      audits.finish(auditId, {
        status: "completed",
        violations: [{ id: "finding", ruleId: "other-rule", clauseId: "clause", code: "CODE", mode: "log", message: `${MARK} finding`, path: "a.ts", captures: {}, variables: {} }],
      });
      stores.auditControls().finishRepositoryAudit("other-session", checkout, auditId, "completed");
      victim = { checkout, repositoryKey, sessionId: "other-session", auditId, ruleId: "other-rule" };
    } finally {
      audits.close();
    }
  });

  afterEach(async () => {
    stores.close();
    await removeFolder(root);
  });

  /** A tool call from a bridge in the agent's checkout: the text of its result or refusal, and whether it was refused. */
  async function call(name: string, args: Record<string, unknown>): Promise<{ refused: boolean; text: string }> {
    const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
    const response = await mcp(new Request("http://localhost:4737/mcp", {
      method: "POST",
      headers: { host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream", [CALLER_CWD_HEADER]: encodeURIComponent(agent) },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: args } }),
    }));
    const body = await response.json() as { result?: { isError?: boolean; structuredContent?: unknown; content: Array<{ text: string }> }; error?: { message: string } };
    if (body.error !== undefined) return { refused: true, text: body.error.message };
    if (body.result?.isError === true) return { refused: true, text: body.result.content[0]!.text };
    return { refused: false, text: JSON.stringify(body.result?.structuredContent) };
  }

  it("has a probe for every operation, and one it must refuse for each whose input names a repository's data", () => {
    const table = probes(victim, "agent-session", agent);
    expect(Object.keys(table).sort()).toEqual(operations.map(operation => operation.id).sort());
    for (const operation of operations) {
      const scoped = Object.keys(operationInputShape(operation)).some(name => SCOPED_INPUTS.includes(name));
      if (scoped) expect(table[operation.id]!.some(([kind]) => kind === "refuses"), operation.id).toBe(true);
    }
  });

  it("refuses the agent, or answers it with none of the other repository's data", async () => {
    const leaked = [MARK, victim.checkout, victim.repositoryKey, victim.sessionId, victim.auditId, victim.ruleId];
    for (const [name, list] of Object.entries(probes(victim, "agent-session", agent))) {
      for (const [kind, args] of list) {
        const answer = await call(name, args);
        const what = `${name} ${JSON.stringify(args)}: ${answer.text}`;
        // A refusal may repeat what the agent named, never what only the other repository holds.
        expect(answer.text, what).not.toContain(MARK);
        if (kind === "refuses") {
          expect(answer.refused, what).toBe(true);
          expect(answer.text, what).toMatch(REFUSAL);
        } else {
          expect(answer.refused, what).toBe(false);
          for (const text of leaked) expect(answer.text, what).not.toContain(text);
        }
      }
    }
  });
});
