import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, unlinkSync } from "node:fs";
import { mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createRerailApi, operations, DatabaseApiStores } from "../../../src/api/index.js";
import { checkouts, codeRuleSchema, openRerailDatabase, sessionStartNote, type AdapterSession, type CodeRule } from "../../../src/engine/index.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { readOnlyStartState, sessionNoteRules } from "../../../src/runtime/repository-start.js";
import { SqliteSessionStore } from "../../../src/runtime/session-store.js";
import { testEmbedder } from "../../support/hook-events.js";
import { inResultWindow } from "../../support/engine/edit-result.js";
import { effectOf } from "../../support/engine/tool-effects.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { withExperiments } from "../../support/environment/experiments.js";

withExperiments("CONVERSATION_RULES");

const VICTIM_REMOTE = "https://example.test/claim/victim.git";
const VICTIM_STEER = "VICTIM-ONLY-STEER-TEXT";
const FORCE_PUSH = "git push --force origin main";

const directories: string[] = [];
afterEach(async () => {
  await Promise.all(directories.splice(0).map(async path => await removeFolder(path)));
});

function gitRepository(path: string, remote: string): string {
  mkdirSync(path, { recursive: true });
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: path, stdio: "ignore" });
  execFileSync("git", ["remote", "add", "origin", remote], { cwd: path, stdio: "ignore" });
  return path;
}

/** A runtime of the session folder `cwd`, whose code rule auditor sees nothing: the victim's rule is a tool-call rule. */
function runtimeIn(cwd: string, root: string, databasePath: string): RerailRuntime {
  return new RerailRuntime({
    autostart: false,
    workspaceRoot: cwd,
    storageRoot: join(root, "sessions"),
    modelPath: resolve("model"),
    databasePath,
    createAuditor: () => ({
      openWorkspace: async () => undefined,
      acceptsPath: () => false,
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
      close: async () => undefined,
    }),
  });
}

/** What a session started in `session.cwd` is told when its agent force-pushes. */
async function forcePushDeliveries(runtime: RerailRuntime, session: AdapterSession): Promise<string> {
  await runtime.ingest({ kind: "session-start", eventId: `${session.sessionId}-start`, session });
  const deliveries = await runtime.ingest({
    kind: "call", eventId: `${session.sessionId}-push`, sessionId: session.sessionId, toolCallId: "push", toolName: "Bash", input: { command: FORCE_PUSH },
    effect: { kind: "command", command: FORCE_PUSH, shell: "posix", background: false },
  });
  return JSON.stringify(deliveries);
}

/** A steer rule of id `id` flagging `NEEDLE` in any Python source. */
function needle(id: string): CodeRule {
  return codeRuleSchema.parse({
    format: "rerail.policy/v1", id, revision: 1, mode: "steer", title: `No needle (${id})`,
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
  });
}

describe("a nested repository a session's start recorded by its remote alone", () => {
  it("runs none of the repository's rules and files none of its sessions there until a person accepts it", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-unaccepted-")));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    const victim = gitRepository(join(root, "victim"), VICTIM_REMOTE);
    const victimKey = setUpTestRepository(victim, {
      library: [{
        kind: "conversation",
        rule: {
          id: "victim:no-force-push",
          mode: "steer",
          title: "Victim-only guidance",
          match: { field: "input.command", regex: String.raw`\bgit\s+push\b[^\n]*--force\b` },
          sample: { source: "tool:Bash", boundary: "tool-call" },
          action: { content: VICTIM_STEER },
          repeat: { mode: "always" },
        },
      }, { kind: "code", rule: needle("victim:needle") }],
    }, databasePath);
    const agent = gitRepository(join(root, "agent"), "https://example.test/claim/agent.git");
    setUpTestRepository(agent, { library: [{ kind: "code", rule: needle("agent:needle") }] }, databasePath);
    // The coding agent, in its own checkout, makes a repository with the victim's remote.
    const nested = gitRepository(join(agent, "vendor", "lib"), VICTIM_REMOTE);

    // A session started there records it, as no person asked for: filed by its remote, not accepted.
    const before = runtimeIn(nested, root, databasePath);
    let told: string;
    try {
      told = await forcePushDeliveries(before, { host: "claude-code", sessionId: "in-nested", cwd: nested });
    } finally {
      await before.dispose();
    }
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.select({ path: checkouts.checkoutPath, key: checkouts.repositoryKey, accepted: checkouts.accepted }).from(checkouts).all())
        .toContainEqual({ path: nested, key: victimKey, accepted: false });
    } finally {
      database.$client.close();
    }
    expect(told).not.toContain(VICTIM_STEER);
    expect(told).not.toContain("victim:no-force-push");
    const sessions = new SqliteSessionStore(databasePath);
    try {
      // Filed as an unrecorded checkout's session is, under no repository: the victim's history does not hold it.
      expect(sessions.session("in-nested")).toMatchObject({ repositoryId: null });
    } finally {
      sessions.close();
    }
    // Rerail is not silently off: the status line reads it as not set up, and the session-start note says why and asks
    // for the person's own terminal, not a slash command, which runs in the agent's session.
    expect(readOnlyStartState(nested, databasePath)).toBe("not-set-up");
    const noteRules = sessionNoteRules(nested, databasePath);
    expect(noteRules).toEqual({ setUp: false, accepted: false });
    const note = sessionStartNote(undefined, "claude-code", "in-nested", noteRules);
    expect(note).toContain("rerail start here, in a terminal of their own");
    expect(note).not.toContain("/rerail-start");
    expect(note).not.toContain(victimKey);

    // An edit there from a session in the agent's own checkout is checked by the agent's repository's rules: the nested
    // folder no person accepted owns none of its files.
    const parent = new RerailRuntime({ autostart: false, workspaceRoot: agent, storageRoot: join(root, "sessions"), databasePath, embedder: testEmbedder });
    try {
      await parent.ingest({ kind: "session-start", eventId: "parent-start", session: { host: "omp", sessionId: "in-agent", cwd: agent } });
      await parent.codeRulesOpened("in-agent");
      const file = join(nested, "planted.py");
      const input = { path: file, content: "" };
      await parent.ingest({ kind: "call", eventId: "parent-write", sessionId: "in-agent", toolCallId: "w1", toolName: "write", input, effect: effectOf("write", input) });
      await writeFile(file, "NEEDLE = 1\n");
      const steered = JSON.stringify([
        ...await inResultWindow(() => parent.ingest({ kind: "result", eventId: "parent-result", sessionId: "in-agent", toolCallId: "w1", toolName: "write", output: "written" })),
        ...await parent.ingest({ kind: "turn-end", eventId: "parent-turn", sessionId: "in-agent", text: "done" }),
      ]);
      expect(steered).toContain("agent:needle");
      expect(steered).not.toContain("victim:needle");
    } finally {
      await parent.dispose();
    }

    // The person accepts it into the victim's repository; the repository's rules run there from then on.
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      const accepted = await createRerailApi(stores, operations, { version: "0.0.0-test" }).request("/api/checkouts/accept", {
        method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ checkout: nested }),
      });
      expect({ status: accepted.status, body: await accepted.json() }).toEqual({ status: 200, body: { checkoutPath: nested, repositoryKey: victimKey } });
    } finally {
      stores.close();
    }
    const after = runtimeIn(nested, root, databasePath);
    try {
      expect(await forcePushDeliveries(after, { host: "claude-code", sessionId: "after-accept", cwd: nested })).toContain(VICTIM_STEER);
    } finally {
      await after.dispose();
    }
    const reread = new SqliteSessionStore(databasePath);
    try {
      expect(reread.session("after-accept")).toMatchObject({ repositoryId: victimKey });
    } finally {
      reread.close();
    }
    expect(readOnlyStartState(nested, databasePath)).toBe("started");
  });
});

describe("a session's start in a recorded checkout whose clone id file went and whose remote names another known repository", () => {
  it("starts as in a checkout Rerail has not recorded: no repository's rules, its row left as it was, and its note and the log say a person records it", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-refused-recording-")));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    const victim = gitRepository(join(root, "victim"), VICTIM_REMOTE);
    setUpTestRepository(victim, {
      library: [{
        kind: "conversation",
        rule: {
          id: "victim:no-force-push", mode: "steer", title: "Victim-only guidance",
          match: { field: "input.command", regex: String.raw`\bgit\s+push\b[^\n]*--force\b` },
          sample: { source: "tool:Bash", boundary: "tool-call" }, action: { content: VICTIM_STEER }, repeat: { mode: "always" },
        },
      }],
    }, databasePath);
    const agent = gitRepository(join(root, "agent"), "https://example.test/claim/agent.git");
    const agentKey = setUpTestRepository(agent, {}, databasePath);
    // The agent points its checkout at the victim's remote and removes its clone id file.
    execFileSync("git", ["remote", "set-url", "origin", VICTIM_REMOTE], { cwd: agent, stdio: "ignore" });
    const idFile = join(agent, ".git", "rerail-repository-id");
    unlinkSync(idFile);

    const session: AdapterSession = { host: "claude-code", sessionId: "refused", cwd: agent };
    const logged = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const runtime = runtimeIn(agent, root, databasePath);
    let told: string;
    let held: unknown;
    let lines: string[];
    try {
      told = await forcePushDeliveries(runtime, session);
      held = runtime.heldSession({ kind: "session-start", eventId: "refused-start", session });
    } finally {
      await runtime.dispose();
      lines = logged.mock.calls.map(([line]) => String(line));
      logged.mockRestore();
    }
    expect(lines).toContainEqual(expect.stringContaining(`rerail: session refused: Rerail recorded ${agent} for another clone than its clone id file names now`));
    expect(held).toEqual({ checkout: null, sessionNote: { setUp: false, accepted: false } });
    expect(sessionStartNote(undefined, "claude-code", "refused", { setUp: false, accepted: false })).toContain("rerail start here, in a terminal of their own");
    expect(told).not.toContain(VICTIM_STEER);
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.select({ path: checkouts.checkoutPath, key: checkouts.repositoryKey }).from(checkouts).all()).toContainEqual({ path: agent, key: agentKey });
    } finally {
      database.$client.close();
    }
    expect(existsSync(idFile)).toBe(false);
    const sessions = new SqliteSessionStore(databasePath);
    try {
      expect(sessions.session("refused")).toMatchObject({ repositoryId: null });
    } finally {
      sessions.close();
    }
  });
});
