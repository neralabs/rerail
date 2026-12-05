import { createHash, randomUUID } from "node:crypto";
import { appendFile, mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  CodeRuleBridge, RepositoryWorktreeWalks, renderSteer, SqliteAuditControlStore, type CodeRuleViolation, type RuleSteerDelivery, type SteerRuleSource,
} from "../../../src/engine/index.js";
import type { FileDigests } from "../../../src/runtime/owed-ledger.js";
import { RerailRuntime, type SessionSuspension, type SuspendedSessions } from "../../../src/runtime/runtime.js";
import { scrubbedRecordLine, SESSION_LEDGER } from "../../../src/runtime/session-records.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

/** The next look at whether an owed item's files changed (`changedFiles`), held while a test sets it (`holdNextLook`). */
const looks = vi.hoisted(() => ({ hold: undefined as (() => Promise<void>) | undefined }));
vi.mock("../../../src/runtime/owed-ledger.js", async importOriginal => {
  const actual = await importOriginal<{ changedFiles: (root: string, digests: FileDigests) => Promise<string[]> }>();
  return {
    ...actual,
    changedFiles: async (root: string, digests: FileDigests) => {
      const hold = looks.hold;
      looks.hold = undefined;
      await hold?.();
      return await actual.changedFiles(root, digests);
    },
  };
});

/** Holds the next look at an owed item's files until `release`; `entered` settles once it has begun. */
function holdNextLook() {
  const entered = Promise.withResolvers<void>();
  const released = Promise.withResolvers<void>();
  looks.hold = async () => {
    entered.resolve();
    await released.promise;
  };
  return { entered: entered.promise, release: () => released.resolve() };
}

/**
 * Holds the reopened session's begin of each call its ledger held open (a begin given the call's captured preimages)
 * until its first walk has run, that is until its walks stand past `since`, where they stood at the suspension: the
 * order a loaded host can give, in which that walk reaches the call's file before the call claims it again.
 */
function beginAfterFirstWalk(since: number) {
  const begin = CodeRuleBridge.prototype.begin;
  return vi.spyOn(CodeRuleBridge.prototype, "begin").mockImplementation(async function (this: CodeRuleBridge, ...args: Parameters<CodeRuleBridge["begin"]>) {
    if (args[3] !== undefined) {
      await vi.waitFor(async () => expect((await this.walkResume())?.since).toBeGreaterThan(since), { timeout: 10_000, interval: 20 });
    }
    return await begin.apply(this, args);
  });
}

/**
 * The suspended sessions an engine service keeps for its runtimes (`suspendedSessions` in engine-service.ts): the idle
 * close keeps a quiet session's owner claim there, and the session's next open in a runtime takes it back.
 */
function keptSuspensions(): SuspendedSessions {
  const kept = new Map<string, SessionSuspension>();
  return {
    keep: (suspension) => {
      kept.set(suspension.descriptor.sessionId, suspension);
    },
    get: sessionId => kept.get(sessionId),
    take: sessionId => {
      const suspension = kept.get(sessionId);
      kept.delete(sessionId);
      return suspension;
    },
  };
}

const directories: string[] = [];
afterEach(async () => {
  looks.hold = undefined;
  vi.unstubAllEnvs();
  await Promise.all(directories.splice(0).map(async path => await removeFolder(path)));
});

function finding(path: string): CodeRuleViolation {
  return {
    id: `no-bad:${path}`, ruleId: "test:no-bad", clauseId: "clause", code: "NO_BAD", mode: "steer", message: "Do not write bad.",
    path, span: { startByte: 26, endByte: 29, startLine: 1, startColumn: 6, endLine: 1, endColumn: 9 }, captures: {}, variables: {},
  };
}
const STEER = renderSteer([finding("a.ts")]);
const DIGEST = renderSteer([finding("a.ts")], { kind: "late" });
// Assembled from parts, so no secret scanner takes this file for one holding a key.
const SECRET = ["glpat", "-x7Kq2mZ9vL4pR8tN1wB6"].join("");
const REDACTED = `[redacted:gitlab-token:${createHash("sha256").update(SECRET).digest("hex").slice(0, 6)}]`;
/** An id a host made that the scrub takes for a GitLab token, another each run. */
const madeToken = (): string => ["glpat", `-${randomUUID().replaceAll("-", "").slice(0, 20)}`].join("");

/** `STEER` for session `sessionId` as a ledger records it. */
function ledgerDelivery(sessionId: string) {
  return { sessionId, requested: "steer", mechanism: "additional-context", content: STEER, ruleIds: ["test:no-bad"], rules: [{ id: "test:no-bad", state: "steered" }] };
}

/** A ledger line, as far as the steers it records. */
type LedgerLine =
  | { type: "delivery"; delivery: { rules: unknown[]; conflict?: unknown } }
  | { type: "owed"; steers: { delivery: { rules: unknown[]; conflict?: unknown }; scope?: unknown; digests?: Record<string, unknown> }[] }
  | { type: "other" };

/** What `a.ts` holds once an edit writes `bad`, which its rule steers on. */
const BAD = "export const a = 1;\nconst bad = 2;\n";

/**
 * A Claude Code session in a checkout holding `a.ts`, whose rule check steers on an edit that writes `bad` into it, and
 * when the test asks (`steer`, `hold`), as a check that finishes after the boundary that waited for it does. `reopen`
 * makes the runtime a daemon would make after a restart, over the same records. An evaluator opened after the first
 * opens once `reopened` settles, as one whose rules compile again does, and fails to open when `failsToOpen` says so of
 * its number (the first is 1). The session is Claude Code's unless `host` says otherwise. Its runtimes share `walks`,
 * the daemon's, when given.
 */
async function owingSession(options: { reopened?: Promise<void>; host?: "claude-code" | "omp"; failsToOpen?: (evaluator: number) => boolean; walks?: RepositoryWorktreeWalks } = {}) {
  // The real path: macOS's temporary folder is reached through a symlink, which would name the file twice.
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-owed-")));
  directories.push(root);
  await writeFile(join(root, "a.ts"), "export const a = 1;\n");
  let delivery: RuleSteerDelivery | undefined;
  const checked: string[] = [];
  /** Each edit a rule check read, with the mode it read it in: Log for another writer's change. */
  const reads: { path: string; mode: string; bad: boolean }[] = [];
  let evaluators = 0;
  // One for the session's whole life, as the engine service keeps one across the runtimes it makes.
  const suspendedSessions = keptSuspensions();
  const open = () => new RerailRuntime({
    autostart: false,
    suspendedSessions,
    ...(options.walks === undefined ? {} : { worktreeWalks: options.walks }),
    workspaceRoot: root,
    storageRoot: join(root, "sessions"),
    databasePath: join(root, "rerail.sqlite"),
    embedder: {
      fingerprint: () => ({ modelId: "test", revision: "1", dimensions: 2, weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1 }),
      embed: async texts => texts.map(() => new Float32Array([1, 0])),
    },
    createAuditor: ({ steerDelivery }) => {
      delivery = steerDelivery;
      evaluators += 1;
      const opening = evaluators > 1 ? options.reopened : undefined;
      const fails = options.failsToOpen?.(evaluators) === true;
      return {
        openWorkspace: async () => {
          await opening;
          if (fails) throw new Error("evaluator unavailable");
        },
        acceptsPath: path => path.endsWith(".ts"),
        auditGeneratedEdits: async (sessionId, batch) => {
          const bad = batch.edits.filter(edit => edit.generatedText?.includes("bad")).map(edit => edit.path);
          if (bad.length > 0) {
            await steerDelivery.requestSteer(sessionId, "steer", STEER, {
              revision: batch.revision, scope: bad, ruleIds: ["test:no-bad"], rules: [{ id: "test:no-bad", state: "steered" }],
            });
          }
          // Once the steer is placed, so a test that waits for the check finds it pending.
          checked.push(...batch.edits.map(edit => edit.path));
          reads.push(...batch.edits.map(edit => ({ path: edit.path, mode: batch.mode ?? "session", bad: edit.generatedText?.includes("bad") === true })));
          return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
        },
        close: async () => undefined,
      };
    },
  });
  const session = { host: options.host ?? "claude-code", sessionId: "owing", cwd: root };
  let runtime = open();
  await runtime.ingest({ kind: "session-start", eventId: "start", session });
  await runtime.codeRulesOpened(session.sessionId);
  const ledger = join(root, "sessions", createHash("sha256").update(session.sessionId).digest("hex"), "events.jsonl");
  return {
    root, session, ledger, checked, reads,
    get runtime() {
      return runtime;
    },
    /** How many evaluators the session has opened: one, unless it was closed and opened again. */
    get evaluators() {
      return evaluators;
    },
    /** A steer for `path`, pending for the session's next answer; its rule holds `texts` too (a title, an origin). */
    steer: async (content = STEER, texts: Readonly<Record<string, string>> = {}, path = "a.ts") => await delivery!.requestSteer(session.sessionId, "steer", content, {
      revision: 0, scope: [path], ruleIds: ["test:no-bad"], rules: [{ id: "test:no-bad", state: "steered", ...texts }],
    }),
    /** `path`'s finding, held for the yield's digest (with the experimental digest on), its rule from `source`. */
    hold: async (path = "a.ts", source?: SteerRuleSource) => await delivery!.requestSteer(session.sessionId, "steer", renderSteer([finding(path)]), {
      revision: 0, scope: [path], ruleIds: ["test:no-bad"], rules: [{ id: "test:no-bad", state: "steered" }],
      generatedEdit: { violations: [finding(path)], sourceOf: () => source },
    }),
    prompt: (eventId: string) => runtime.ingest({ kind: "user-prompt", eventId, sessionId: session.sessionId, session, text: eventId }),
    turnEnd: (eventId: string) => runtime.ingest({ kind: "turn-end", eventId, sessionId: session.sessionId, session, text: "" }),
    reopen: async () => {
      await runtime.dispose();
      runtime = open();
    },
  };
}

/**
 * Where the steer for a call answered as a session opens again reaches the agent, by coding agent: Claude Code's result
 * waits for the reopened session's rules and carries it; OMP's does not wait, and the next event carries it.
 */
const WAITS_FOR_RULES = [
  { host: "claude-code", atResult: [STEER], atNext: [] },
  { host: "omp", atResult: [], atNext: [STEER] },
] as const;

/**
 * Waits for `checked` once the session's reopened evaluator is open: the check of a call the ledger held open runs
 * after that (`#checkWhenOpen`), which on a loaded Windows host took past `vi.waitFor`'s 1 s.
 */
async function waitForCheck(owing: { runtime: RerailRuntime; session: { sessionId: string } }, checked: () => void): Promise<void> {
  await owing.runtime.codeRulesOpened(owing.session.sessionId);
  await vi.waitFor(checked, { timeout: 10_000, interval: 20 });
}

describe("what a session owes its agent while it is closed", () => {
  it("gives the agent the steer a session still owed when it was closed after a day, with its next event, once", async () => {
    const owing = await owingSession();
    try {
      await owing.steer();
      // The engine service closes a session quiet for a day whatever it owes, as one left at a permission prompt overnight.
      expect(await owing.runtime.closeIdleSession(owing.session.sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      expect((await owing.prompt("next-morning")).map(delivery => delivery.content)).toEqual([STEER]);
      // Delivered: the session owes nothing now, closed again or not.
      expect(await owing.runtime.closeIdleSession(owing.session.sessionId)).toMatchObject({ kind: "suspended" });
      expect(await owing.prompt("later")).toEqual([]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("gives the agent a steer owed when its runtime closed, as at a daemon restart, with the session's next event under the next one", async () => {
    const owing = await owingSession();
    try {
      await owing.steer();
      await owing.reopen();
      expect((await owing.prompt("after-restart")).map(delivery => delivery.content)).toEqual([STEER]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("keeps a finding held for the digest across a close, and lists it in the digest at the next end of the agent's run", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const owing = await owingSession();
    try {
      await owing.hold();
      expect(await owing.runtime.closeIdleSession(owing.session.sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      expect(await owing.prompt("next-morning")).toEqual([]);
      await owing.runtime.codeRulesOpened(owing.session.sessionId);
      expect((await owing.turnEnd("turn")).map(delivery => delivery.content)).toEqual([DIGEST]);
      expect(await owing.turnEnd("turn-2")).toEqual([]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("keeps the title of a held finding's rule across a close, so the digest's line for the person still names it", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const owing = await owingSession();
    try {
      await owing.hold("a.ts", { kind: "library_rule", packId: null, title: "No bad code" });
      expect(await owing.runtime.closeIdleSession(owing.session.sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      await owing.prompt("next-morning");
      await owing.runtime.codeRulesOpened(owing.session.sessionId);
      const [digest] = await owing.turnEnd("turn");
      expect(digest?.rules).toEqual([expect.objectContaining({ id: "test:no-bad", title: "No bad code" })]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // Claude Code's result waits for the reopened session's rules (`REOPENED_RULES_WAIT_MS`), and the steer rides it. OMP's
  // does not wait: it comes while the rules open, and the edit is checked once they are, its steer with the next event.
  it.each(WAITS_FOR_RULES)("checks the edit of a call that waited across a close once the session's rules are open, its result in $host", async ({ host, atResult, atNext }) => {
    const owing = await owingSession({ host });
    const { session } = owing;
    try {
      await owing.runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId, session, toolCallId: "t1", toolName: "Write",
        input: { file_path: join(owing.root, "a.ts"), content: BAD }, effect: { kind: "edit", files: [join(owing.root, "a.ts")] },
      });
      // Left at the permission prompt past the day, then allowed: the write lands, and its result opens the session again.
      expect(await owing.runtime.closeIdleSession(session.sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      await writeFile(join(owing.root, "a.ts"), BAD);
      const result = await owing.runtime.ingest({ kind: "result", eventId: "result", sessionId: session.sessionId, session, toolCallId: "t1", toolName: "Write", output: "ok" });
      expect(result.map(delivery => delivery.content)).toEqual(atResult);
      await waitForCheck(owing, () => expect(owing.checked).toContain("a.ts"));
      expect((await owing.prompt("next")).map(delivery => delivery.content)).toEqual(atNext);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // The suspension keeps where the session's walks stood, and the waiting call's check reads the file once the rules are
  // open: the edit is the call's, read once in the session's mode, not again as another writer's change. The reopened
  // session's first walk runs before the call is begun again, as on a loaded host: it must leave the call's file alone.
  it.each(WAITS_FOR_RULES)("checks once, as the call's own, the edit a call that waited across the day's close made to a file the session had edited, its result in $host", async ({ host, atResult, atNext }) => {
    const owing = await owingSession({ host });
    const { session } = owing;
    const tool = (toolCallId: string) => ({ sessionId: session.sessionId, session, toolCallId, toolName: "Write" }) as const;
    const call = (toolCallId: string) => owing.runtime.ingest({
      kind: "call", eventId: `${toolCallId}:call`, ...tool(toolCallId), input: { file_path: join(owing.root, "a.ts"), content: "" },
      effect: { kind: "edit", files: [join(owing.root, "a.ts")] },
    });
    const result = (toolCallId: string) => owing.runtime.ingest({ kind: "result", eventId: `${toolCallId}:result`, ...tool(toolCallId), output: "ok" });
    let begins: ReturnType<typeof beginAfterFirstWalk> | undefined;
    try {
      await call("t0");
      await writeFile(join(owing.root, "a.ts"), "export const a = 1;\nconst ok = 1;\n");
      await result("t0");
      await owing.turnEnd("turn-1");
      await call("t1");
      // Left at the permission prompt past the day, then allowed: the write lands, and its result opens the session again.
      const idle = await owing.runtime.closeIdleSession(session.sessionId, { evenIfOwing: true });
      if (idle.kind !== "suspended" || idle.suspension.walk === undefined) throw new Error(`expected a suspension with its walks, got ${idle.kind}`);
      begins = beginAfterFirstWalk(idle.suspension.walk.since);
      await writeFile(join(owing.root, "a.ts"), BAD);
      expect((await result("t1")).map(delivery => delivery.content)).toEqual(atResult);
      await waitForCheck(owing, () => expect(owing.reads.some(read => read.bad)).toBe(true));
      expect((await owing.prompt("next")).map(delivery => delivery.content)).toEqual(atNext);
      expect(await owing.turnEnd("turn-2")).toEqual([]);
      expect(owing.reads.filter(read => read.bad)).toEqual([{ path: "a.ts", mode: "session", bad: true }]);
    } finally {
      begins?.mockRestore();
      await owing.runtime.dispose();
    }
  });

  // A steer reaches the agent with the next event either way; a session closed and opened again would hold the agent's
  // next tool call while its rules compile again, or check its edit only at the turn end where its host does not wait.
  it("keeps a quiet session that owes a steer open at the idle limit, so the agent's next edit is checked at its own result", async () => {
    const reopened = Promise.withResolvers<void>();
    const owing = await owingSession({ reopened: reopened.promise });
    const { session } = owing;
    try {
      await owing.steer("Fix a.py.");
      expect(await owing.runtime.closeIdleSession(session.sessionId)).toEqual({ kind: "owing" });
      expect((await owing.prompt("back")).map(delivery => delivery.content)).toEqual(["Fix a.py."]);
      await owing.runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId, session, toolCallId: "t1", toolName: "Write",
        input: { file_path: join(owing.root, "a.ts"), content: BAD }, effect: { kind: "edit", files: [join(owing.root, "a.ts")] },
      });
      await writeFile(join(owing.root, "a.ts"), BAD);
      const result = await owing.runtime.ingest({ kind: "result", eventId: "result", sessionId: session.sessionId, session, toolCallId: "t1", toolName: "Write", output: "ok" });
      expect(owing.checked).toEqual(["a.ts"]);
      expect(result.map(delivery => delivery.content)).toEqual([STEER]);
      reopened.resolve();
      expect(await owing.turnEnd("turn")).toEqual([]);
      expect(owing.evaluators).toBe(1);
    } finally {
      reopened.resolve();
      await owing.runtime.dispose();
    }
  });

  // A scan opens a suspended session with no event, so the steer its ledger gave back stays owed. The session was then
  // suspended again at the next idle close, and the agent's next edit was checked only at the turn's end.
  it("keeps a session a scan opened again in memory at the idle limit while it owes the steer its ledger gave back", async () => {
    const owing = await owingSession();
    try {
      await owing.steer();
      expect(await owing.runtime.closeIdleSession(owing.session.sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      await owing.runtime.resumeSession(owing.session);
      await owing.runtime.codeRulesOpened(owing.session.sessionId);
      expect(await owing.runtime.closeIdleSession(owing.session.sessionId)).toEqual({ kind: "owing" });
      expect((await owing.prompt("back")).map(delivery => delivery.content)).toEqual([STEER]);
      expect(owing.evaluators).toBe(2);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("does not give the agent a steer owed across a close once its file changed while the session was closed", async () => {
    const owing = await owingSession();
    try {
      await owing.steer();
      await owing.reopen();
      // The person edits the file before the agent's next event opens the session again.
      await writeFile(join(owing.root, "a.ts"), "export const a = 2;\n");
      expect(await owing.turnEnd("stop")).toEqual([]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("leaves out of the digest a finding held across a close once its file changed while the session was closed", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const owing = await owingSession();
    try {
      await owing.hold();
      expect(await owing.runtime.closeIdleSession(owing.session.sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      await writeFile(join(owing.root, "a.ts"), "export const a = 2;\n");
      expect(await owing.prompt("next-morning")).toEqual([]);
      await owing.runtime.codeRulesOpened(owing.session.sessionId);
      expect(await owing.turnEnd("turn")).toEqual([]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("drops what a session owed once it ends, as its end always has", async () => {
    const owing = await owingSession();
    try {
      await owing.steer();
      await owing.reopen();
      await owing.runtime.ingest({ kind: "session-end", eventId: "end", sessionId: owing.session.sessionId, session: owing.session });
      // Claude Code resumes a session under its id.
      expect(await owing.prompt("resumed")).toEqual([]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("keeps an owed steer in the ledger scrubbed of secrets, and a finding in a secret-like file without its message", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const owing = await owingSession();
    try {
      await owing.steer(`Move \`const key = "${SECRET}"\` to the environment.`);
      await owing.hold("secrets.yaml");
      await owing.reopen();
      const ledger = await readFile(owing.ledger, "utf8");
      expect(ledger).not.toContain(SECRET);
      expect(ledger).not.toContain("Do not write bad.");
      expect((await owing.prompt("after-restart")).map(delivery => delivery.content)).toEqual([`Move \`const key = "${REDACTED}"\` to the environment.`]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // A file named like a token, which the scrub would redact: the ledger keeps where the session reads its name back as
  // written, so the session opened again finds the file as it saw it, and what it owes there is not stale.
  it("still owes after a restart the steer of a file whose name holds a token, and keeps its name in the ledger as written", async () => {
    const owing = await owingSession();
    try {
      const path = `${SECRET}.ts`;
      await writeFile(join(owing.root, path), "export const b = 1;\n");
      await owing.steer(STEER, {}, path);
      await owing.reopen();
      const ledger = await readFile(owing.ledger, "utf8");
      expect((await owing.prompt("after-restart")).map(delivery => delivery.content)).toEqual([STEER]);
      const owed = ledger.split("\n").filter(line => line !== "").map(line => JSON.parse(line) as LedgerLine).findLast(line => line.type === "owed");
      expect(owed?.type === "owed" ? owed.steers.map(steer => [steer.scope, Object.keys(steer.digests ?? {})]) : owed).toEqual([[[path], [path]]]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("still owes after a restart the held finding of a file whose name holds a token, and keeps its name in the ledger as written", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const owing = await owingSession();
    try {
      const path = `${SECRET}.ts`;
      await writeFile(join(owing.root, path), "export const b = 1;\n");
      await owing.hold(path);
      await owing.reopen();
      const ledger = await readFile(owing.ledger, "utf8");
      expect(await owing.prompt("after-restart")).toEqual([]);
      await owing.runtime.codeRulesOpened(owing.session.sessionId);
      expect((await owing.turnEnd("turn")).map(delivery => delivery.content)).toEqual([renderSteer([finding(path)], { kind: "late" })]);
      expect(ledger).toContain(`"id":${JSON.stringify(`no-bad:${path}`)}`);
      expect(ledger).toContain(`"path":${JSON.stringify(path)}`);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // The session opened again begins a call its ledger held open with the files, folder and preimages the call named, and
  // checks its edit against them once its result comes.
  it("begins a call left open across a restart with the file, folder and preimage it named, each holding a token, as written", async () => {
    const owing = await owingSession();
    const { session } = owing;
    const begin = vi.spyOn(CodeRuleBridge.prototype, "begin");
    try {
      const name = `${SECRET}.ts`;
      const file = join(owing.root, name);
      const cwd = join(owing.root, SECRET);
      await writeFile(file, "export const b = 1;\n");
      await mkdir(cwd);
      await owing.runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId, session, toolCallId: "t1", toolName: "Write", cwd,
        input: { file_path: file, content: BAD }, effect: { kind: "edit", files: [file] },
      });
      await owing.reopen();
      await writeFile(file, BAD);
      await owing.runtime.ingest({ kind: "result", eventId: "result", sessionId: session.sessionId, session, toolCallId: "t1", toolName: "Write", output: "ok" });
      // What `begin` was given for the call, whatever the position, an options object's values among them.
      const given = (args: readonly unknown[]): unknown[] => args.flatMap(arg => (typeof arg === "object" && arg !== null ? [arg, ...Object.values(arg)] : [arg]));
      const restored = () => begin.mock.calls.map(given).filter(values => values.includes("t1") && values.some(value => typeof value === "object" && value !== null && name in value));
      await waitForCheck(owing, () => expect(restored()).not.toEqual([]));
      expect(restored()[0]).toEqual(expect.arrayContaining([{ kind: "edit", files: [file] }, { [name]: { text: "export const b = 1;\n" } }, cwd]));
    } finally {
      begin.mockRestore();
      await owing.runtime.dispose();
    }
  });

  // A host's id for a call or a subagent may hold what the scrub takes for a token. The session opened again finds the
  // call its result closes, and the subagent a steer is owed to, by the ids its ledger kept as written.
  it("checks as the call's own, after a restart, the edit of a call whose id holds a token, once its result comes", async () => {
    const owing = await owingSession();
    const { session } = owing;
    const tool = { sessionId: session.sessionId, session, toolCallId: madeToken(), toolName: "Write" } as const;
    const file = join(owing.root, "a.ts");
    try {
      await owing.runtime.ingest({ kind: "call", eventId: "call", ...tool, input: { file_path: file, content: BAD }, effect: { kind: "edit", files: [file] } });
      await owing.reopen();
      await writeFile(file, BAD);
      const atResult = await owing.runtime.ingest({ kind: "result", eventId: "result", ...tool, output: "ok" });
      await waitForCheck(owing, () => expect(owing.reads.some(read => read.bad)).toBe(true));
      expect([...atResult, ...await owing.prompt("next")].map(delivery => delivery.content)).toEqual([STEER]);
      expect(owing.reads.filter(read => read.bad)).toEqual([{ path: "a.ts", mode: "session", bad: true }]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  it("gives a subagent whose id holds a token the steer owed to it across a restart, at its next call, and not the session's own agent", async () => {
    const agentId = madeToken();
    const agents = vi.spyOn(CodeRuleBridge.prototype, "agentsOf").mockImplementation(() => [agentId]);
    const owing = await owingSession();
    const { session } = owing;
    try {
      await owing.steer();
      await owing.reopen();
      expect(await owing.prompt("after-restart")).toEqual([]);
      const call = { kind: "call", eventId: "sub-call", sessionId: session.sessionId, session, toolCallId: "sub-read", toolName: "Read", input: {}, effect: { kind: "read" }, agentId } as const;
      expect((await owing.runtime.ingest(call)).map(delivery => [delivery.content, delivery.agentId])).toEqual([[STEER, agentId]]);
    } finally {
      agents.mockRestore();
      await owing.runtime.dispose();
    }
  });

  // A steer holds more text than its content: its rules' titles, origins and pages, a conflict's line, and a key a later
  // build may add. Each line the session writes is the one `rerail scrub` writes, so the scrub finds nothing left to do
  // in a ledger the session wrote. The added key is named for each run, so a writer that scrubs a list of names, however
  // long, fails this case.
  it("keeps delivered and owed steers in the ledger as rerail scrub writes them, every string scrubbed whatever its key", async () => {
    const owing = await owingSession();
    try {
      const added = `note-${randomUUID().slice(0, 8)}`;
      const texts = { title: `Never paste ${SECRET}`, origin: `From ${SECRET}`, url: `http://127.0.0.1:4000/rules/${SECRET}`, [added]: `key ${SECRET}` };
      const stored = JSON.parse(JSON.stringify({ id: "test:no-bad", state: "steered", ...texts }).replaceAll(SECRET, REDACTED)) as unknown;
      // Given with the next prompt: a delivery line.
      await owing.steer(STEER, texts);
      expect((await owing.prompt("first")).map(delivery => delivery.content)).toEqual([STEER]);
      // Owed as the runtime closes, as at a daemon restart: an owed line.
      await owing.steer(`${STEER}\nAgain.`, texts);
      await owing.reopen();
      // Only Merge Assist puts a conflict's line in a steer. Here an owed line written before steers were scrubbed holds
      // one: the session takes it back and records it as given.
      const conflict = { id: "c1", text: `your edit overlaps ${SECRET}` };
      const older = JSON.stringify({ type: "owed", steers: [{ delivery: { ...ledgerDelivery(owing.session.sessionId), conflict }, scope: ["a.ts"], digests: {} }], findings: [] });
      await appendFile(owing.ledger, `${older}\n`);
      expect((await owing.prompt("after-restart")).map(delivery => delivery.conflict)).toEqual([conflict]);

      const written = (await readFile(owing.ledger, "utf8")).split("\n").filter(line => line !== "" && line !== older);
      expect(written.join("\n")).not.toContain(SECRET);
      for (const line of written) expect(scrubbedRecordLine(SESSION_LEDGER, line), line).toBeUndefined();
      // Each text is written, scrubbed: none is dropped.
      const deliveries = written.map(line => JSON.parse(line) as LedgerLine).flatMap(line => (line.type === "owed" ? line.steers.map(steer => steer.delivery) : line.type === "delivery" ? [line.delivery] : []));
      expect(deliveries.map(delivery => [delivery.rules[0], delivery.conflict])).toEqual([[stored, undefined], [stored, undefined], [ledgerDelivery("").rules[0], { ...conflict, text: `your edit overlaps ${REDACTED}` }]]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // An evaluator that could not open as the session opened again can take none of the findings its ledger gave back.
  // They counted as owed all the same, so each idle close kept the session in memory until the day's limit.
  it("suspends at the idle limit a session whose evaluator failed as it opened again, and keeps the findings it owed for its next open", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const owing = await owingSession({ failsToOpen: evaluator => evaluator === 2 });
    const { sessionId } = owing.session;
    try {
      await owing.hold();
      expect(await owing.runtime.closeIdleSession(sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      expect(await owing.prompt("next-morning")).toEqual([]);
      await owing.runtime.codeRulesOpened(sessionId);
      expect(await owing.runtime.closeIdleSession(sessionId)).toMatchObject({ kind: "suspended" });
      // The next open's evaluator opens, and the digest at the end of the agent's run lists the finding.
      expect(await owing.prompt("later")).toEqual([]);
      await owing.runtime.codeRulesOpened(sessionId);
      expect((await owing.turnEnd("turn")).map(delivery => delivery.content)).toEqual([DIGEST]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // The session took what it owed out of memory, then read each file it names: a close in between, as a daemon's stop,
  // found nothing owed and kept nothing, and the answer dropped what the closed session could no longer give.
  it("keeps what a session owed when its runtime closes while it is being given out", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const owing = await owingSession();
    const { sessionId } = owing.session;
    try {
      await owing.steer();
      await owing.hold();
      expect(await owing.runtime.closeIdleSession(sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      // A scan opens the session with no event, so what its ledger gave back stays in memory, its evaluator open.
      await owing.runtime.resumeSession(owing.session);
      await owing.runtime.codeRulesOpened(sessionId);
      const look = holdNextLook();
      // A native host's poll collects it, and the runtime closes before the files are read.
      const collecting = owing.runtime.collectDeliveries(sessionId);
      await look.entered;
      const closing = owing.reopen();
      look.release();
      const collected = await collecting;
      await closing;
      const next = await owing.prompt("after-restart");
      expect([...collected, ...next].map(delivery => delivery.content)).toEqual([STEER]);
      await owing.runtime.codeRulesOpened(sessionId);
      expect((await owing.turnEnd("turn")).map(delivery => delivery.content)).toEqual([DIGEST]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // A later build's `owed` entry this build cannot read was skipped, and the entry before it taken back: its steer went
  // out again, though the later build had given it out.
  it("owes nothing after an owed entry it cannot read, so no steer an earlier entry listed goes out again", async () => {
    const owing = await owingSession();
    try {
      await owing.steer();
      await owing.reopen();
      await appendFile(owing.ledger, `${JSON.stringify({ type: "owed", steers: [{ delivery: { strategy: "later" } }], findings: [] })}\n`);
      expect(await owing.prompt("after-downgrade")).toEqual([]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // Two answers collecting at once each took the steer the session owed before either had read its file, and both gave
  // it out.
  it("gives a steer a session owed once when two answers collect what it owes at once", async () => {
    const owing = await owingSession();
    const { sessionId } = owing.session;
    try {
      await owing.steer();
      expect(await owing.runtime.closeIdleSession(sessionId, { evenIfOwing: true })).toMatchObject({ kind: "suspended" });
      // A scan opens the session with no event, so the steer its ledger gave back stays owed.
      await owing.runtime.resumeSession(owing.session);
      const collected = await Promise.all([owing.runtime.collectDeliveries(sessionId), owing.runtime.collectDeliveries(sessionId)]);
      expect(collected.flat().map(delivery => delivery.content)).toEqual([STEER]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // The answer that gave out an owed steer left the ledger saying it was still owed until a close wrote it again, so a
  // daemon that died in between gave the same steer again at the session's next open.
  it("gives a steer owed across a close once, also when the daemon dies after giving it out", async () => {
    const owing = await owingSession();
    try {
      await owing.steer();
      await owing.reopen();
      expect((await owing.prompt("after-restart")).map(delivery => delivery.content)).toEqual([STEER]);
      // The ledger as a daemon that died here leaves it: the close of the runtime below would write it again.
      const leftByCrash = await readFile(owing.ledger, "utf8");
      await owing.reopen();
      await writeFile(owing.ledger, leftByCrash);
      expect(await owing.prompt("after-crash")).toEqual([]);
    } finally {
      await owing.runtime.dispose();
    }
  });

  // A steer another session's audit found while the session opened again, after its ledger was read, went to the
  // suspension's owner, which wrote it to the ledger the open had already read: the session never gave it.
  it("gives the agent a steer found for it while it opens again, after its ledger was read", async () => {
    const walks = new RepositoryWorktreeWalks();
    const owing = await owingSession({ walks });
    const { sessionId } = owing.session;
    const settings = SqliteAuditControlStore.prototype.getWorkspaceSettings;
    let found: Promise<void> | undefined;
    // The open reads the checkout's settings by its folder alone, once its ledger is read.
    const spy = vi.spyOn(SqliteAuditControlStore.prototype, "getWorkspaceSettings").mockImplementation(function (this: SqliteAuditControlStore, ...args) {
      if (args.length === 1 && found === undefined) found = walks.readers.ownerOf(sessionId)?.(unheldSteer(owing.root));
      return settings.apply(this, args);
    });
    try {
      expect(await owing.runtime.closeIdleSession(sessionId)).toMatchObject({ kind: "suspended" });
      const first = await owing.prompt("next-morning");
      expect(found).toBeDefined();
      await found;
      await owing.runtime.codeRulesOpened(sessionId);
      const next = await owing.prompt("later");
      expect([...first, ...next].map(delivery => delivery.content)).toEqual([STEER]);
    } finally {
      spy.mockRestore();
      await owing.runtime.dispose();
      walks.close();
    }
  });

  it("keeps in the ledger a steer the suspension was writing as the session opened again, and gives it", async () => {
    const walks = new RepositoryWorktreeWalks();
    const owing = await owingSession({ walks });
    const { sessionId } = owing.session;
    try {
      expect(await owing.runtime.closeIdleSession(sessionId)).toMatchObject({ kind: "suspended" });
      // Not waited for: the open starts while the suspension still writes the steer.
      const found = walks.readers.ownerOf(sessionId)?.(unheldSteer(owing.root));
      expect((await owing.prompt("next-morning")).map(delivery => delivery.content)).toEqual([STEER]);
      await found;
    } finally {
      await owing.runtime.dispose();
      walks.close();
    }
  });

  it("leaves no owner for a session whose suspension a runtime took back, once it ends", async () => {
    const walks = new RepositoryWorktreeWalks();
    const owing = await owingSession({ walks });
    const { sessionId } = owing.session;
    try {
      const idle = await owing.runtime.closeIdleSession(sessionId);
      if (idle.kind !== "suspended") throw new Error(`expected a suspension, got ${idle.kind}`);
      expect(walks.readers.ownerOf(sessionId)).toBe(idle.suspension.steerOwner);
      await owing.prompt("next-morning");
      expect(walks.readers.ownerOf(sessionId)).not.toBe(idle.suspension.steerOwner);
      await owing.runtime.ingest({ kind: "session-end", eventId: "end", sessionId, session: owing.session });
      expect(walks.readers.ownerOf(sessionId)).toBeUndefined();
    } finally {
      await owing.runtime.dispose();
      walks.close();
    }
  });
});

/** A steer for the session's own agent on `a.ts` of `root`, as another session's audit finds it. */
function unheldSteer(root: string) {
  return {
    files: [join(root, "a.ts")], agents: [undefined], content: STEER,
    metadata: { revision: 0, scope: ["a.ts"], ruleIds: ["test:no-bad"], rules: [{ id: "test:no-bad", state: "steered" as const }] },
  };
}
