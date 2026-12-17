import { execFileSync } from "node:child_process";
import { realpathSync, rmSync, writeFileSync } from "node:fs";
import { mkdir, mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import Database from "better-sqlite3";
import { eq } from "drizzle-orm";
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from "vitest";
import { createRerailApi } from "../../src/api/http.js";
import { operations } from "../../src/api/operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import { showRule } from "../../src/cli/index.js";
import { RerailRuntime } from "../../src/runtime/index.js";
import {
  loadRuleCatalog,
  openRerailDatabase,
  upsertLibraryRule,
  NativeCodeRuleEnforcer,
  type AuditRecorder,
  type AuditInput,
  type AuditResult,
  CheckoutCatalogs,
  codeRuleSchema,
  type CodeRule,
  type StoredLibraryDocument,
  libraryRules,
  createdRulesDirectory,
  readCreatedRerailRule,
  storeLibraryRule,
  setUpRepository,
} from "../../src/engine/index.js";
import { setUpTestRepository } from "../support/repository-rules.js";
import { removeFolder } from "../support/platform/remove-folder.js";

function codeRule(id: string): CodeRule {
  return codeRuleSchema.parse({
    format: "rerail.policy/v1", id, revision: 1,
    mode: "steer",
    scope: { include: ["api/**/*.py"], exclude: [] },
    clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No NEEDLE" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
  });
}

function recordingAudits(): { recorder: AuditRecorder; audits: Map<string, AuditInput & { result?: AuditResult }> } {
  const audits = new Map<string, AuditInput & { result?: AuditResult }>();
  let sequence = 0;
  return {
    recorder: {
      start(input) {
        const auditId = `run-${++sequence}`;
        audits.set(auditId, { ...input });
        return auditId;
      },
      finish(auditId, result) { audits.get(auditId)!.result = result; },
      progress(auditId, result) { audits.get(auditId)!.result = { status: "completed", ...result }; },
      interrupt() {},
    },
    audits,
  };
}

let root: string;
let warnings: MockInstance<typeof process.stderr.write>;

beforeEach(async () => {
  root = await mkdtemp(join(tmpdir(), "rerail-quarantine-"));
  warnings = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
});

afterEach(async () => {
  warnings.mockRestore();
  await removeFolder(root);
});

/** A set-up repository whose library holds `test:kept` and `test:broken`, whose row no longer validates. */
function repositoryWithBrokenRow(): { checkout: string; databasePath: string } {
  const checkout = realpathSync(root);
  execFileSync("git", ["init", "--quiet"], { cwd: checkout });
  const databasePath = join(checkout, ".rerail", "rerail.sqlite");
  setUpTestRepository(checkout, { library: [{ kind: "code", rule: codeRule("test:kept") }, { kind: "code", rule: codeRule("test:broken") }] }, databasePath);
  const database = openRerailDatabase(databasePath);
  try {
    const broken = { kind: "code", rule: { ...codeRule("test:broken"), clauses: [{ id: "x" }] } } as unknown as StoredLibraryDocument;
    database.update(libraryRules).set({ document: broken }).where(eq(libraryRules.ruleId, "test:broken")).run();
  } finally {
    database.$client.close();
  }
  return { checkout, databasePath };
}

const quarantineFailure = {
  ruleId: "test:broken",
  clauseId: "catalog",
  code: "adapter-error",
  stage: "parse",
  message: expect.stringMatching(/^policy rule test:broken \(library\) is skipped: clauses\/0/u),
};

describe("quarantined code rule rows", () => {
  it("are listed by the compiled catalog for the load that skipped them", () => {
    const { checkout, databasePath } = repositoryWithBrokenRow();
    const catalogs = new CheckoutCatalogs(databasePath);
    try {
      const catalog = catalogs.catalog(checkout);
      expect(catalog.snapshot().codeRules.map(entry => entry.id)).toEqual(["test:kept"]);
      expect(catalog.quarantined()).toEqual([
        { ruleId: "test:broken", kind: "code", owner: "library", reason: expect.stringMatching(/clauses/u) },
      ]);
    } finally {
      catalogs.close();
    }
  });

  it("surface as one adapter-error per rule per catalog load, and clear once the row is fixed", async () => {
    const { checkout, databasePath } = repositoryWithBrokenRow();
    await mkdir(join(checkout, "api"));
    const catalogs = new CheckoutCatalogs(databasePath);
    const { recorder, audits } = recordingAudits();
    const notes: Array<{ sessionId: string; content: string }> = [];
    const enforcer = new NativeCodeRuleEnforcer(catalogs.catalog(checkout), {
      workspaceRoot: checkout,
      steerDelivery: {
        requestSteer: async () => undefined,
        requestNote: (sessionId, content) => { notes.push({ sessionId, content }); },
      },
      audits: recorder,
      mode: "log",
    });
    const reports = () => [...audits.values()].filter(audit => audit.result?.failures?.some(failure => failure.ruleId === "test:broken"));
    try {
      await enforcer.openWorkspace("session");
      expect(enforcer.snapshotStatus().failures).toEqual([quarantineFailure]);
      expect(reports()).toEqual([expect.objectContaining({ paths: [], result: { status: "failed", violations: [], failures: [quarantineFailure] } })]);
      expect(notes).toEqual([{
        sessionId: "session",
        content: expect.stringMatching(/policy rule test:broken \(library\) is skipped.*clauses\/0/su),
      }]);

      for (const revision of [1, 2]) {
        await enforcer.auditGeneratedEdits("session", {
          revision, checkpoints: ["edit"], edits: [{ path: "api/a.py", language: "python", generatedText: `NEEDLE = ${revision}\n` }],
        });
        await enforcer.settle();
      }
      expect(reports()).toHaveLength(1);
      expect(notes).toHaveLength(1);
      expect(enforcer.snapshotStatus().failures).toEqual([quarantineFailure]);

      // Fixing a library rule writes a new revision, which the catalog sees as a configuration change.
      upsertLibraryRule(catalogs.database, loadRuleCatalog(), { ...codeRule("test:broken"), revision: 2 }, "code");
      await enforcer.auditGeneratedEdits("session", {
        revision: 3, checkpoints: ["edit"], edits: [{ path: "api/a.py", language: "python", generatedText: "NEEDLE = 3\n" }],
      });
      await enforcer.settle();
      expect(enforcer.snapshotStatus().failures).toEqual([]);
      expect(reports()).toHaveLength(1);
    } finally {
      await enforcer.close();
      catalogs.close();
    }
  });

  it("are listed beside the library rules by library_rules_list", async () => {
    const databasePath = join(root, "rerail.sqlite");
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      upsertLibraryRule(stores.database(), loadRuleCatalog(), codeRule("test:kept"), "code");
      upsertLibraryRule(stores.database(), loadRuleCatalog(), codeRule("test:broken"), "code");
      const raw = new Database(databasePath);
      raw.prepare("UPDATE library_rules SET document_json = json_set(document_json, '$.rule.clauses', json(?)) WHERE rule_id = ?")
        .run(JSON.stringify([{ id: "x" }]), "test:broken");
      raw.close();
      const app = createRerailApi(stores, operations, { version: "0.0.0-test" });

      const listed = await (await app.request("/api/library-rules")).json() as { rules: { rule: { id: string } }[]; quarantined: unknown[] };
      expect(listed.rules.map(stored => stored.rule.id)).toEqual(["test:kept"]);
      expect(listed.quarantined).toEqual([{ ruleId: "test:broken", kind: "code", owner: "library", reason: expect.stringMatching(/clauses/u) }]);
      const conversationOnly = await (await app.request("/api/library-rules?kind=conversation")).json() as { quarantined: unknown[] };
      expect(conversationOnly.quarantined).toEqual([]);
    } finally {
      stores.close();
    }
  });

  it("prints the quarantine reason in showRule and delivers it once to the session's agent on session-start", async () => {
    const { checkout, databasePath } = repositoryWithBrokenRow();
    expect(() => showRule("test:broken", checkout, databasePath, undefined, checkout))
      .toThrow(/your rule test:broken could not be read: .*clauses\/0/u);

    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: checkout,
      storageRoot: join(root, "sessions"),
      databasePath,
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
    });
    const session = { host: "claude-code" as const, sessionId: "quarantined-session", cwd: checkout };
    try {
      const onStart = await runtime.ingest({ kind: "session-start", eventId: "start", session });
      expect(onStart).toEqual([expect.objectContaining({
        content: expect.stringMatching(/policy rule test:broken \(library\) is skipped.*clauses\/0/su),
        ruleIds: [],
      })]);
      await runtime.codeRulesOpened(session.sessionId);
      // Opening the code-rule workspace must not repeat the exact same quarantine note already delivered on session-start.
      expect(await runtime.collectDeliveries(session.sessionId)).toEqual([]);

      // On Pi, `session-start` return deliveries are discarded by the host extension; the runtime must instead queue
      // the note so Pi receives it on its next event without deduplicating it away.
      const piSession = { host: "pi" as const, sessionId: "quarantined-pi-session", cwd: checkout };
      expect(await runtime.ingest({ kind: "session-start", eventId: "pi-start", session: piSession })).toEqual([]);
      await runtime.codeRulesOpened(piSession.sessionId);
      const onPiPrompt = await runtime.ingest({
        kind: "user-prompt",
        eventId: "pi-prompt",
        sessionId: piSession.sessionId,
        session: piSession,
        text: "hello",
      });
      expect(onPiPrompt).toEqual([expect.objectContaining({
        content: expect.stringMatching(/policy rule test:broken \(library\) is skipped.*clauses\/0/su),
        ruleIds: [],
      })]);
      expect(await runtime.collectDeliveries(piSession.sessionId)).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  });

  it("surfaces a real RR324-incompatible .rerail library rule consistently across catalog, agent hook, CLI show, HTTP rules/library-rules, and session audit", async () => {
    const checkout = realpathSync(root);
    execFileSync("git", ["init", "--quiet"], { cwd: checkout });
    const databasePath = join(checkout, ".rerail", "rerail.sqlite");
    const repositoryKey = setUpTestRepository(checkout, {}, databasePath);
    const rr324Source = [
      '.policy "mine:rr324-cross-file" revision 1',
      '.description "Cross-file negation rule valid in 0.2.6, refused by 0.3.0 RR324."',
      ".language python",
      ".mode steer",
      '.scope include "**/*.py"',
      ".decl seen(x: symbol)",
      'seen(x) :- kind(n, "identifier"), text(n, x).',
      ".decl missing(x: symbol)",
      'missing("flag") :- !seen("flag").',
      '.violation Missing(at: node) code "M1" "flag missing"',
      'Missing(n) :- kind(n, "module"), missing("flag").',
      "",
    ].join("\n");
    const db = openRerailDatabase(databasePath);
    try {
      const now = Date.now();
      db.insert(libraryRules).values({
        ruleId: "mine:rr324-cross-file",
        kind: "code",
        document: {
          kind: "rerail",
          rule: { id: "mine:rr324-cross-file", source: rr324Source, files: {} },
        } as unknown as StoredLibraryDocument,
        revision: 1,
        payloadHash: "rr324-hash",
        createdAt: now,
        updatedAt: now,
      }).run();
      setUpRepository(db, repositoryKey, {
        packs: [],
        rules: [{ sourceKind: "library_rule", sourceId: "mine:rr324-cross-file", folder: "" }],
      });
    } finally {
      db.$client.close();
    }

    // 1. CLI `rerail rules show <id>` names the exact RR324 reason.
    expect(() => showRule("mine:rr324-cross-file", checkout, databasePath, undefined, checkout))
      .toThrow(/mine:rr324-cross-file.*RR324/su);

    // 2. Agent receives the skipped-rule note immediately on session-start (deduplicated once workspace opens),
    //    and the failed audit is persisted on the session.
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: checkout,
      storageRoot: join(root, "sessions"),
      databasePath,
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
    });
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    const session = { host: "claude-code" as const, sessionId: "rr324-parity-session", cwd: checkout };
    try {
      const onStart = await runtime.ingest({ kind: "session-start", eventId: "start", session });
      expect(onStart).toEqual([expect.objectContaining({
        content: expect.stringMatching(/policy rule mine:rr324-cross-file \(library\) is skipped.*RR324/su),
        ruleIds: [],
      })]);
      await runtime.codeRulesOpened(session.sessionId);
      expect(await runtime.collectDeliveries(session.sessionId)).toEqual([]);

      // 3. Dashboard HTTP endpoints expose the skipped library rule and failed session audit.
      const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
      const repoRules = await (await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey })}`)).json() as {
        unavailable: Array<{ sourceKind: string; sourceId: string; reason: string }>;
      };
      expect(repoRules.unavailable).toContainEqual(expect.objectContaining({
        sourceKind: "library_rule",
        sourceId: "mine:rr324-cross-file",
        reason: "missing",
      }));
      const lib = await (await app.request("/api/library-rules")).json() as {
        quarantined: Array<{ ruleId: string; reason: string }>;
      };
      expect(lib.quarantined).toContainEqual(expect.objectContaining({
        ruleId: "mine:rr324-cross-file",
        reason: expect.stringMatching(/RR324/u),
      }));
      const sess = await (await app.request(`/api/sessions/${encodeURIComponent(session.sessionId)}`)).json() as {
        audit: { status: string; failureCount: number; onlyFailure: { path: string | null; message: string } | null } | null;
      };
      expect(sess.audit).toMatchObject({
        status: "failed",
        failureCount: 1,
        onlyFailure: {
          path: null,
          message: expect.stringMatching(/mine:rr324-cross-file.*RR324/su),
        },
      });
    } finally {
      stores.close();
      await runtime.dispose();
    }
  });
});

/** A rule created by you written in `.rerail`, as `rerail rules add` stores it. */
const RERAIL_RULE = {
  id: "mine-no-needle",
  source: [
    '.policy "mine-no-needle" revision 1', '.description "No NEEDLE."', ".language python", ".mode steer", '.scope include "api/**/*.py"',
    '.violation N(at: node) code "N1" "no NEEDLE"', 'N(c) :- kind(c, "identifier"), text(c, "NEEDLE").', "",
  ].join("\n"),
  files: {},
};

/**
 * A set-up repository whose library holds {@link RERAIL_RULE}, added to it, as a command stores it; then the reading
 * that command kept beside the rule's folder removed, as for a daemon of another engine build, which has none of its own.
 */
function repositoryWithRerailRule(): { checkout: string; databasePath: string; repositoryKey: string; rulePath: string } {
  const checkout = realpathSync(root);
  execFileSync("git", ["init", "--quiet"], { cwd: checkout });
  const databasePath = join(checkout, ".rerail", "rerail.sqlite");
  const repositoryKey = setUpTestRepository(checkout, {}, databasePath);
  const database = openRerailDatabase(databasePath);
  try {
    const read = readCreatedRerailRule(createdRulesDirectory(databasePath), RERAIL_RULE);
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(database, loadRuleCatalog(), { kind: "rerail", rule: read.rule });
    setUpRepository(database, repositoryKey, { packs: [], rules: [{ sourceKind: "library_rule", sourceId: RERAIL_RULE.id, folder: "" }] });
    rmSync(`${dirname(read.rule.path)}.readings.json`);
    return { checkout, databasePath, repositoryKey, rulePath: read.rule.path };
  } finally {
    database.$client.close();
  }
}

/**
 * This process as the daemon starts it: it has read no rule file yet, and reads them off its thread from now on
 * (`readRuleFilesInBackground`). Imported afresh after `vi.resetModules`, as that state is the modules' own.
 */
async function daemonModules() {
  vi.resetModules();
  const engine = await import("../../src/engine/index.js");
  engine.readRuleFilesInBackground();
  return {
    engine,
    api: { ...await import("../../src/api/http.js"), ...await import("../../src/api/operations.js"), ...await import("../../src/api/stores.js") },
  };
}

describe("a .rerail rule created by you that the daemon is still reading", { timeout: 120_000 }, () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it("fails no check and is listed as being read, not as broken or missing, then runs once read", async () => {
    const { checkout, databasePath, repositoryKey, rulePath } = repositoryWithRerailRule();
    await mkdir(join(checkout, "api"));
    // The engine's child is held before it reads anything (a preload it inherits) until `release` is there, so the
    // read is still running at every step until the test lets it go.
    const release = join(checkout, "release");
    const preload = join(checkout, "hold-rr-child.cjs");
    writeFileSync(preload, `if (process.argv.some(arg => /rr-child\\.[jt]s$/u.test(arg))) { const cell = new Int32Array(new SharedArrayBuffer(4)); while (!require("node:fs").existsSync(${JSON.stringify(release)})) Atomics.wait(cell, 0, 0, 20); }\n`);
    vi.stubEnv("NODE_OPTIONS", [process.env.NODE_OPTIONS, `--require ${JSON.stringify(preload)}`].filter(Boolean).join(" "));
    const { engine, api } = await daemonModules();

    const catalogs = new engine.CheckoutCatalogs(databasePath);
    const { recorder, audits } = recordingAudits();
    const catalog = catalogs.catalog(checkout);
    const enforcer = new engine.NativeCodeRuleEnforcer(catalog, {
      workspaceRoot: checkout,
      steerDelivery: { requestSteer: async () => undefined },
      audits: recorder,
      mode: "log",
    });
    const stores = new api.DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      expect(catalog.snapshot().rerailRules).toEqual([]);
      expect(catalog.quarantined()).toEqual([]);
      await enforcer.openWorkspace("session");
      enforcer.refreshCodeRules();
      expect(enforcer.snapshotStatus().failures).toEqual([]);
      expect([...audits.values()].filter(audit => audit.result?.status === "failed")).toEqual([]);

      const app = api.createRerailApi(stores, api.operations, { version: "0.0.0-test" });
      const library = await (await app.request("/api/library-rules")).json() as { quarantined: unknown[] };
      expect(library.quarantined).toEqual([{ ruleId: RERAIL_RULE.id, kind: "code", owner: "library", reason: engine.READING_IN_BACKGROUND, code: "being-read" }]);
      const rules = await (await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey })}`)).json() as { unavailable: unknown[] };
      expect(rules.unavailable).toEqual([{ sourceKind: "library_rule", sourceId: RERAIL_RULE.id, folder: "", reason: "being-read" }]);

      writeFileSync(release, "");
      await engine.withRuleFilesRead(() => engine.describeRuleFiles([rulePath]));
      // The next event after the read landed reads the rules again.
      expect(catalog.refresh()).toBe(true);
      expect(catalog.snapshot().rerailRules.map(rule => rule.id)).toEqual([RERAIL_RULE.id]);
      expect(catalog.quarantined()).toEqual([]);
      const after = await (await app.request(`/api/repository/rules?${new URLSearchParams({ repository: repositoryKey })}`)).json() as { unavailable: unknown[] };
      expect(after.unavailable).toEqual([]);
    } finally {
      stores.close();
      await enforcer.close();
      catalogs.close();
    }
  });
});
