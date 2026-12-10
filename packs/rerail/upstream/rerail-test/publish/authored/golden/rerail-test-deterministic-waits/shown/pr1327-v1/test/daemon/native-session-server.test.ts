import { execFile } from "node:child_process";
import { mkdir, mkdtemp, readFile, realpath } from "node:fs/promises";
import { Socket } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { queryObjects } from "node:v8";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { z } from "zod";
import type { RerailDaemon } from "../../src/daemon/index.js";
import { DeliveryWait } from "../../src/daemon/delivery-wait.js";
import { NativeSessionServer } from "../../src/daemon/native-session-server.js";
import { NativeSessionClient } from "../../src/harness/index.js";
import { RerailRuntime, SqliteSessionReader } from "../../src/runtime/index.js";
import { CodeRuleBridge, RepositoryWorktreeWalks, SqliteAuditControlStore, SqliteAuditStore } from "../../src/engine/index.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../support/native-daemon.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { startTestRepository, stopTestRepository } from "../support/started-repository.js";

const run = promisify(execFile);

describe("NativeSessionServer request boundary", () => {
  let root: string | undefined;
  let server: NativeSessionServer | undefined;

  afterEach(async () => {
    await server?.close();
    vi.useRealTimers();
    if (root !== undefined) await removeFolder(root);
    vi.unstubAllEnvs();
  });

  it("rejects a request addressed to another checkout", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    server = new NativeSessionServer({
      workspaceRoot: root,
      modelPath: join(root, "model"),
      databasePath: join(root, "rerail.sqlite"),
    });

    await expect(server.handle({
      workspaceRoot: join(root, "other"), sessionId: "s", host: "omp", operation: "close",
    })).rejects.toThrow("native workspace mismatch");
    await server.close();
  });

  it("counts acknowledged steers once in the session HUD", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const databasePath = join(root, "rerail.sqlite");
    server = new NativeSessionServer({
      workspaceRoot: root,
      modelPath: resolve("model"),
      databasePath,
    });
    const reader = new SqliteSessionReader(databasePath);
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    try {
      await server.handle({ ...session, operation: "initialize", entries: [] });
      expect(reader.hud("s").steeringCount).toBe(0);
      const receipt = { ...session, operation: "record-steering-delivery" as const, input: { receiptId: "host-steer", ruleIds: [] } };
      await server.handle(receipt);
      await server.handle(receipt);
      expect(reader.hud("s").steeringCount).toBe(1);
      await server.handle({
        ...session,
        operation: "record-steering-delivery" as const,
        input: { receiptId: "attributed-steer", ruleIds: ["rerail:no-raw-sql"] },
      });
      expect(reader.hud("s").steeringCount).toBe(2);
      expect(reader.events("s").filter(event => event.kind === "steering-delivered").map(event => event.payload)).toEqual([
        { ruleIds: [] },
        { ruleIds: ["rerail:no-raw-sql"] },
      ]);
    } finally {
      reader.close();
    }
  });

  it("writes how long initialize took to answer and how long the code-rule evaluator took to open, with the session id, to the daemon log", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    try {
      await server.handle({ workspaceRoot: root, sessionId: "timed-session", host: "omp", operation: "initialize", entries: [] });
      const lines = () => stderr.mock.calls.map(([chunk]) => String(chunk));
      expect(lines().filter(line => line.includes("initialized"))).toEqual([
        expect.stringMatching(/^rerail: session timed-session initialized in \d+ ms\n$/u),
      ]);
      // The evaluator opens behind the answer.
      await vi.waitFor(() => expect(lines().filter(line => line.includes("code-rule evaluator"))).toEqual([
        expect.stringMatching(/^rerail: code-rule evaluator of session timed-session opened in \d+ ms\n$/u),
      ]));
    } finally {
      stderr.mockRestore();
    }
  });

  it("records a dropped-events gap in the session's history", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
    const reader = new SqliteSessionReader(databasePath);
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    const gap = {
      id: "gap-1", count: 3, kinds: { "user-prompt": 1, call: 2 }, firstEventId: "input:1", lastEventId: "tool-call:2",
      firstDroppedAt: 1_000, lastDroppedAt: 2_000,
    };
    try {
      await server.handle({ ...session, operation: "initialize", entries: [] });
      await expect(server.handle({ ...session, operation: "record-gap", input: { ...gap, count: 0 } })).rejects.toThrow();
      await server.handle({ ...session, operation: "record-gap", input: gap });
      // A record sent again after its acknowledgement was lost is stored once.
      await server.handle({ ...session, operation: "record-gap", input: gap });
      expect(reader.events("s").filter(event => event.kind === "events-dropped")).toEqual([
        expect.objectContaining({ eventId: "events-dropped:gap-1", payload: gap }),
      ]);
    } finally {
      reader.close();
    }
  });

  // An OMP subagent or a child pi is a session of its own; its extension names the session that started it.
  it("records the session that started a session its host names, as the daemon builds it", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
    const reader = new SqliteSessionReader(databasePath);
    try {
      await server.handle({ workspaceRoot: root, sessionId: "parent", host: "omp", operation: "initialize", entries: [] });
      await server.handle({
        workspaceRoot: root, sessionId: "child", host: "omp", operation: "initialize", entries: [], input: { dispatchedBy: { sessionId: "parent" } },
      });
      expect(reader.session("child")?.dispatchedBy).toEqual({ sessionId: "parent" });
      expect(reader.session("parent")?.dispatchedBy).toBeNull();
    } finally {
      reader.close();
    }
  });

  it("answers initialize before the session's code-rule evaluator opens, and holds a tool call until it has", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const opening = Promise.withResolvers<void>();
    const open = CodeRuleBridge.prototype.openWorkspace;
    const spy = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace").mockImplementationOnce(async function (this: CodeRuleBridge, sessionId: string) {
      await opening.promise;
      await open.call(this, sessionId);
    });
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    try {
      await server.handle({ ...session, operation: "initialize", entries: [] });
      let called = false;
      const call = server.handle({
        ...session, operation: "ingest",
        event: {
          kind: "call", eventId: "call", sessionId: "s", toolCallId: "write", toolName: "write", input: { path: "a.py" },
          effect: { kind: "edit", files: ["a.py"] },
        },
      }).finally(() => { called = true; });
      await new Promise<void>(resolve => setImmediate(resolve));
      expect(called).toBe(false);
      opening.resolve();
      await call;
    } finally {
      opening.resolve();
      spy.mockRestore();
    }
  });

  describe("while the session's code-rule evaluator is still opening", () => {
    async function held(realOpen = false) {
      root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
      vi.stubEnv("RERAIL_HOME", join(root, "home"));
      const databasePath = join(root, "rerail.sqlite");
      startTestRepository(root, databasePath);
      const opening = Promise.withResolvers<void>();
      // The held evaluator opens when released (really, when `realOpen`); that the bridge it opens for is closed is under test.
      const open = CodeRuleBridge.prototype.openWorkspace;
      const openSpy = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace").mockImplementationOnce(async function (this: CodeRuleBridge, sessionId: string) {
        await opening.promise;
        if (realOpen) await open.call(this, sessionId);
      });
      const closeSpy = vi.spyOn(CodeRuleBridge.prototype, "close");
      server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
      return {
        opening, closeSpy, databasePath,
        session: { workspaceRoot: root, sessionId: "s", host: "omp" as const },
        restore: () => { opening.resolve(); openSpy.mockRestore(); closeSpy.mockRestore(); },
      };
    }

    it("releases the evaluator it closed over while its stores are still open, and waits for that when the server closes", async () => {
      const { opening, closeSpy, session, restore } = await held(true);
      try {
        await server!.handle({ ...session, operation: "initialize", entries: [] });
        await server!.handle({ ...session, operation: "close" });
        opening.resolve();
        await vi.waitFor(() => expect(closeSpy).toHaveBeenCalledTimes(1), { timeout: 20_000 });
        await server!.close();
        await expect(closeSpy.mock.results[0]!.value).resolves.toBeUndefined();
      } finally {
        restore();
      }
    }, 30_000);

    it("closes the session without waiting for it, and the evaluator is closed once it has opened", async () => {
      const { opening, closeSpy, session, restore } = await held();
      try {
        await server!.handle({ ...session, operation: "initialize", entries: [] });
        let closed = false;
        const closing = server!.handle({ ...session, operation: "close" }).then(() => { closed = true; });
        await vi.waitFor(() => expect(closed).toBe(true), { timeout: 20_000 });
        await closing;
        expect(closeSpy).not.toHaveBeenCalled();
        opening.resolve();
        await vi.waitFor(() => expect(closeSpy).toHaveBeenCalledTimes(1), { timeout: 20_000 });
      } finally {
        restore();
      }
    }, 30_000);

    it("replaces the session without waiting for it, and the old evaluator is closed once it has opened", async () => {
      const { opening, closeSpy, databasePath, session, restore } = await held();
      try {
        await server!.handle({ ...session, operation: "initialize", entries: [] });
        let replaced = false;
        const replacing = server!.handle({ ...session, operation: "initialize", entries: [], input: { rebuild: true } }).then(() => { replaced = true; });
        await vi.waitFor(() => expect(replaced).toBe(true), { timeout: 20_000 });
        await replacing;
        expect(closeSpy).not.toHaveBeenCalled();
        opening.resolve();
        await vi.waitFor(() => expect(closeSpy).toHaveBeenCalledTimes(1), { timeout: 20_000 });
        const reader = new SqliteSessionReader(databasePath);
        try {
          expect(reader.sessions().find(recorded => recorded.sessionId === "s")?.endedAt).toBeNull();
        } finally {
          reader.close();
        }
      } finally {
        restore();
      }
    }, 30_000);

    it("ends the audits of the session it replaces at the replace, before the old open finishes", async () => {
      const { opening, databasePath, session, restore } = await held();
      const audits = new SqliteAuditStore(databasePath);
      try {
        await server!.handle({ ...session, operation: "initialize", entries: [] });
        const orphan = audits.start({
          sessionId: "s", workspaceRoot: root!, scope: "repository", mode: "log",
          revision: 0, catalogRevision: null, ruleRevisions: [], paths: [],
        });
        await server!.handle({ ...session, operation: "initialize", entries: [], input: { rebuild: true } });
        expect(audits.get(orphan)?.status).toBe("interrupted");
      } finally {
        audits.close();
        restore();
        opening.resolve();
      }
    }, 30_000);
  });

  it("closes the session a rebuild replaces while the checkout is stopped", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    await server.handle({ ...session, operation: "initialize", entries: [] });
    // `/rerail-stop` stops the checkout, then the host reattaches with a rebuild.
    stopTestRepository(root, databasePath);
    await server.handle({ ...session, operation: "initialize", entries: [], input: { rebuild: true } });
    const reader = new SqliteSessionReader(databasePath);
    try {
      expect(reader.sessions().find(recorded => recorded.sessionId === "s")?.endedAt).not.toBeNull();
    } finally {
      reader.close();
    }
  });

  it("retires an abandoned session and closes its session store resources after the lease", async () => {
    vi.useFakeTimers();
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const databasePath = join(root, "rerail.sqlite");
    server = new NativeSessionServer({
      workspaceRoot: root,
      modelPath: resolve("model"),
      databasePath,
      sessionLeaseMs: 1_000,
      sessionSweepIntervalMs: 100,
    });
    const request = { workspaceRoot: root, sessionId: "abandoned", host: "omp" as const };
    await server.handle({
      ...request,
      operation: "initialize",
      entries: [],
      input: { cwd: root, rules: [] },
    });

    await vi.advanceTimersByTimeAsync(1_100);

    await expect(server.handle({ ...request, operation: "poll" })).rejects.toThrow("native session is not initialized");
    const reader = new SqliteSessionReader(databasePath);
    expect(reader.sessions()).toContainEqual(expect.objectContaining({
      sessionId: "abandoned",
      endedAt: expect.any(Number),
    }));
    reader.close();
  });

  it("keeps a resident session alive while its host continues polling", async () => {
    vi.useFakeTimers();
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const databasePath = join(root, "rerail.sqlite");
    server = new NativeSessionServer({
      workspaceRoot: root,
      modelPath: resolve("model"),
      databasePath,
      sessionLeaseMs: 1_000,
      sessionSweepIntervalMs: 100,
    });
    const request = { workspaceRoot: root, sessionId: "active", host: "omp" as const };
    await server.handle({
      ...request,
      operation: "initialize",
      entries: [],
      input: { cwd: root, rules: [] },
    });

    for (let heartbeat = 0; heartbeat < 3; heartbeat += 1) {
      await vi.advanceTimersByTimeAsync(750);
      await expect(server.handle({ ...request, operation: "poll" })).resolves.toMatchObject({
        deliveries: [],
      });
    }

    const reader = new SqliteSessionReader(databasePath);
    expect(reader.sessions()).toContainEqual(expect.objectContaining({
      sessionId: "active",
      endedAt: null,
    }));
    reader.close();
  });

  it("makes no sweep timer until a session opens, and drops it once no open session can run out of lease", async () => {
    vi.useFakeTimers();
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const intervals = vi.spyOn(globalThis, "setInterval");
    const cleared = vi.spyOn(globalThis, "clearInterval");
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath, sessionLeaseMs: 1_000, sessionSweepIntervalMs: 100 });
    const sweeps = (): unknown[] => intervals.mock.calls.flatMap((call, index) => (call[1] === 100 ? [intervals.mock.results[index]!.value] : []));
    expect(sweeps()).toEqual([]);

    const request = { workspaceRoot: root, sessionId: "swept", host: "pi" as const };
    await server.handle({ ...request, operation: "initialize", entries: [], input: { cwd: root, rules: [] } });
    expect(sweeps()).toHaveLength(1);
    await server.handle({ ...request, operation: "close" });
    await vi.advanceTimersByTimeAsync(100);

    expect(cleared).toHaveBeenCalledWith(sweeps()[0]);
    expect(sweeps()).toHaveLength(1);
  });

  it("answers a new session's first ask for deliveries at once, holds the next after a poll whatever the time, and answers it when the session closes", async () => {
    vi.useFakeTimers();
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
    const request = { workspaceRoot: root, sessionId: "asking", host: "pi" as const };
    await server.handle({ ...request, operation: "initialize", entries: [], input: { cwd: root, rules: [] } });

    await expect(server.handle({ ...request, operation: "await-deliveries" })).resolves.toEqual({ deliveries: [], entries: [] });
    await expect(server.handle({ ...request, operation: "poll" })).resolves.toMatchObject({ deliveries: [], waitForDeliveries: true });
    let answered = false;
    const asking = server.handle({ ...request, operation: "await-deliveries" }).then((reply) => {
      answered = true;
      return reply;
    });
    await vi.advanceTimersByTimeAsync(600_000);
    expect(answered).toBe(false);

    await server.handle({ ...request, operation: "close" });
    await expect(asking).resolves.toEqual({ deliveries: [], entries: [] });
  });

  it("keeps a session whose ask is held past its lease, and retires it a lease after the ask's client goes away", async () => {
    vi.useFakeTimers();
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath, sessionLeaseMs: 1_000, sessionSweepIntervalMs: 100 });
    const request = { workspaceRoot: root, sessionId: "held", host: "pi" as const };
    // A session beside it that holds no ask keeps the sweep going, and runs out of lease as an abandoned one does.
    const beside = { ...request, sessionId: "beside" };
    await server.handle({ ...request, operation: "initialize", entries: [], input: { cwd: root, rules: [] } });
    await server.handle({ ...beside, operation: "initialize", entries: [], input: { cwd: root, rules: [] } });
    await server.handle({ ...request, operation: "poll" });
    // As the daemon's route calls it: with the signal the request's connection ends.
    const route: (input: unknown, signal?: AbortSignal) => Promise<unknown> = server.handle.bind(server);
    const connection = new AbortController();
    const asking = route({ ...request, operation: "await-deliveries" }, connection.signal);
    const ended = (sessionId: string): unknown => {
      const reader = new SqliteSessionReader(databasePath);
      try {
        return reader.sessions().find(recorded => recorded.sessionId === sessionId)?.endedAt;
      } finally {
        reader.close();
      }
    };

    await vi.advanceTimersByTimeAsync(5_000);
    // In the session's lane, behind the sweep's close: it answers once that close has recorded the session's end.
    await expect(server.handle({ ...beside, operation: "poll" })).rejects.toThrow("native session is not initialized");
    expect(ended("beside")).toEqual(expect.any(Number));
    expect(ended("held")).toBeNull();

    connection.abort();
    await expect(asking).resolves.toEqual({ deliveries: [], entries: [] });
    await vi.advanceTimersByTimeAsync(900);
    expect(ended("held")).toBeNull();
    await vi.advanceTimersByTimeAsync(200);
    await expect(server.handle({ ...request, operation: "poll" })).rejects.toThrow("native session is not initialized");
    expect(ended("held")).toEqual(expect.any(Number));
  });

  it("answers an operation that outlasts the reply bound with a ticket, and collects it, and the one queued behind it, in order", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath, replyWithinMs: 20 });
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    const busy = Promise.withResolvers<void>();
    const ingest = RerailRuntime.prototype.ingest;
    const spy = vi.spyOn(RerailRuntime.prototype, "ingest").mockImplementation(async function (this: RerailRuntime, event) {
      if (event.eventId === "slow" || event.eventId === "broken") await busy.promise;
      if (event.eventId === "broken") throw new Error("content store busy");
      return ingest.call(this, event);
    });
    const prompt = (eventId: string) => ({
      ...session, operation: "ingest" as const, deferReply: true,
      event: { kind: "user-prompt", sessionId: "s", eventId, text: eventId },
    });
    const ticketOf = (reply: unknown) => z.object({ pendingReply: z.string(), deliveries: z.tuple([]), entries: z.tuple([]) }).parse(reply).pendingReply;
    const awaitReply = (ticket: string) => server!.handle({ ...session, operation: "await-reply", input: { ticket } });
    /** As the client does: asks again while the daemon is still working on it. */
    const collect = async (ticket: string): Promise<unknown> => {
      for (;;) {
        const reply = await awaitReply(ticket);
        if (z.object({ pendingReply: z.string() }).safeParse(reply).success) continue;
        return reply;
      }
    };
    const reader = new SqliteSessionReader(databasePath);
    try {
      await server.handle({ ...session, operation: "initialize", entries: [] });
      const slow = ticketOf(await server.handle(prompt("slow")));
      // Queued behind the slow one in the session's lane, it is still waiting when its bound runs out too.
      const next = ticketOf(await server.handle(prompt("next")));
      const broken = ticketOf(await server.handle(prompt("broken")));
      expect(ticketOf(await awaitReply(slow))).toBe(slow);
      busy.resolve();
      await expect(collect(slow)).resolves.toEqual({ deliveries: [], entries: [] });
      await expect(collect(next)).resolves.toEqual({ deliveries: [], entries: [] });
      await expect(collect(broken)).rejects.toThrow("content store busy");
      expect(reader.events("s").filter(event => event.kind === "user-prompt").map(event => event.eventId)).toEqual(["slow", "next"]);
      // A collected reply is forgotten.
      await expect(awaitReply(slow)).rejects.toThrow("native deferred reply is unknown");
    } finally {
      busy.resolve();
      spy.mockRestore();
      reader.close();
    }
  });

  it("answers await-code-rules once the session's evaluator has opened, while the session's events go on", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const opening = Promise.withResolvers<void>();
    const open = CodeRuleBridge.prototype.openWorkspace;
    const spy = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace").mockImplementationOnce(async function (this: CodeRuleBridge, sessionId: string) {
      await opening.promise;
      await open.call(this, sessionId);
    });
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath, replyWithinMs: 20 });
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    const pending = z.object({ pendingReply: z.string() });
    try {
      await server.handle({ ...session, operation: "initialize", entries: [] });
      const ticket = pending.parse(await server.handle({ ...session, operation: "await-code-rules", deferReply: true })).pendingReply;
      // Not in the session's lane: a prompt goes through while the evaluator is still opening.
      await server.handle({ ...session, operation: "ingest", event: { kind: "user-prompt", sessionId: "s", eventId: "p", text: "hi" } });
      expect(pending.safeParse(await server.handle({ ...session, operation: "await-reply", input: { ticket } })).success).toBe(true);
      opening.resolve();
      for (;;) {
        const reply = await server.handle({ ...session, operation: "await-reply", input: { ticket } });
        if (pending.safeParse(reply).success) continue;
        expect(reply).toEqual({ deliveries: [], entries: [] });
        break;
      }
    } finally {
      opening.resolve();
      spy.mockRestore();
    }
  });

  it("walks a session's other worktrees with the walks it was given, which the daemon's hook sessions share", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const worktreeWalks = new RepositoryWorktreeWalks();
    const of = vi.spyOn(worktreeWalks, "of");
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath, worktreeWalks });
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    await server.handle({ ...session, operation: "initialize", entries: [] });
    await server.handle({ ...session, operation: "await-code-rules" });
    // The session looks its repository's walk up at its first walk, which a prompt's boundary asks for.
    await server.handle({ ...session, operation: "ingest", event: { kind: "user-prompt", sessionId: "s", eventId: "p", text: "hi" } });
    await vi.waitFor(() => expect(of).toHaveBeenCalledTimes(1), { timeout: 10_000 });
  });

  // The daemon passes its way out's stop, which closes this server: a session here keeps it from running on a file a
  // newer Rerail raised the floor of, and each session's end, which reads the settings on its own path, fails there.
  it("hands a refusal of the daemon's database to onDatabaseRefused once a newer Rerail raised its floor, then closes every session and answers their held asks", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const refused = vi.fn<(refusal: string) => void>();
    const opened = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath, onDatabaseRefused: refused });
    server = opened;
    const answered: string[] = [];
    const held = await Promise.all(["s", "t"].map(async (sessionId) => {
      const session = { workspaceRoot: root!, sessionId, host: "omp" as const };
      await opened.handle({ ...session, operation: "initialize", entries: [] });
      await opened.handle({ ...session, operation: "await-code-rules" });
      await opened.handle({ ...session, operation: "poll" });
      // Wrapped, so this map waits for the ask to be sent, not answered.
      return { ask: opened.handle({ ...session, operation: "await-deliveries" }).then((reply) => {
        answered.push(sessionId);
        return reply;
      }) };
    }));
    const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const later = new Database(databasePath);
    try {
      later.exec("ALTER TABLE audit_settings RENAME COLUMN settings_json TO settings_json_next; PRAGMA user_version = 1000;");
      await vi.waitFor(() => expect(refused).toHaveBeenCalledWith(expect.stringContaining("was written by a newer Rerail (schema v1000)")), { timeout: 15_000 });
      expect(answered).toEqual([]);

      await expect(opened.close()).resolves.toBeUndefined();
      await expect(Promise.all(held.map(({ ask }) => ask))).resolves.toEqual([{ deliveries: [], entries: [] }, { deliveries: [], entries: [] }]);
      const lines = said.mock.calls.map(([line]) => String(line));
      for (const sessionId of ["s", "t"]) {
        expect(lines.filter(line => line.startsWith(`Rerail native session ${sessionId} could not end as the server closed:`) && line.includes("no such column"))).toHaveLength(1);
      }
    } finally {
      said.mockRestore();
      later.close();
    }
  }, 30_000);

  // Only a refusal of the daemon's own database stops it: a session whose start names another file runs over that file
  // alone, and a newer Rerail that raised that file's floor leaves the daemon serving every other session.
  it("leaves onDatabaseRefused alone when a newer Rerail raised the floor of another database a session names, and writes that session's failed read once", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-server-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const otherDatabase = join(root, "other.sqlite");
    startTestRepository(root, otherDatabase);
    const refused = vi.fn<(refusal: string) => void>();
    const opened = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath: join(root, "rerail.sqlite"), onDatabaseRefused: refused });
    server = opened;
    const session = { workspaceRoot: root, sessionId: "s", host: "omp" as const };
    await opened.handle({ ...session, operation: "initialize", entries: [], input: { databasePath: otherDatabase } });
    await opened.handle({ ...session, operation: "await-code-rules" });
    const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const unread = () => said.mock.calls.map(([line]) => String(line)).filter(line => line.startsWith("rerail daemon: could not read the scan settings for "));
    const reads = vi.spyOn(SqliteAuditControlStore.prototype, "getWorkspaceSettings");
    const later = new Database(otherDatabase);
    try {
      later.exec("ALTER TABLE audit_settings RENAME COLUMN settings_json TO settings_json_next; PRAGMA user_version = 1000;");
      // Each tick reads the session again after its read failed: the first failed read wrote the line, four more could not.
      await vi.waitFor(() => expect(reads.mock.results.filter(({ type }) => type === "throw").length).toBeGreaterThanOrEqual(5), { timeout: 15_000 });
      expect({ refused: refused.mock.calls, unread: unread() }).toEqual({ refused: [], unread: [expect.stringContaining("no such column")] });
      await expect(opened.close()).resolves.toBeUndefined();
    } finally {
      said.mockRestore();
      reads.mockRestore();
      later.close();
    }
  }, 30_000);
});

describe("native sessions at rest", () => {
  const directories: string[] = [];

  afterEach(async () => {
    await closeNativeTestDaemons();
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
    for (const path of directories.splice(0)) await removeFolder(path);
  });

  it("cost the daemon no request and no timer between two prompts, however far apart, with ten sessions open", async () => {
    vi.useFakeTimers();
    vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const root = await mkdtemp(join(tmpdir(), "rerail-native-idle-"));
    directories.push(root);
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath });
    // The daemon's HTTP route, in process: each request reaches the server with its connection's signal.
    const route: (input: unknown, signal?: AbortSignal) => Promise<unknown> = server.handle.bind(server);
    const asked: string[] = [];
    vi.stubGlobal("fetch", async (_url: URL, init: RequestInit) => {
      const request = z.object({ operation: z.string() }).passthrough().parse(JSON.parse(String(init.body)));
      asked.push(request.operation);
      try {
        return Response.json(await route(request, init.signal ?? undefined));
      } catch (error) {
        return Response.json({ error: "native-request-invalid", message: error instanceof Error ? error.message : String(error) }, { status: 400 });
      }
    });
    // The timers the native session client and server make, each told by the frame that made it, as the daemon-cost
    // measures counted them; a session's runtime keeps timers of its own (its control poll, its walks) on clocks of
    // their own, which this case does not judge.
    const makers: string[] = [];
    const maker = (stack: string): string =>
      stack.split("\n").slice(1).find(frame => !frame.includes("native-session-server.test.ts") && !frame.includes("node_modules")) ?? "";
    const timeout = globalThis.setTimeout;
    const interval = globalThis.setInterval;
    vi.spyOn(globalThis, "setTimeout").mockImplementation(((...args: Parameters<typeof setTimeout>) => {
      makers.push(maker(new Error().stack ?? ""));
      return timeout(...args);
    }) as typeof setTimeout);
    vi.spyOn(globalThis, "setInterval").mockImplementation(((...args: Parameters<typeof setInterval>) => {
      makers.push(maker(new Error().stack ?? ""));
      return interval(...args);
    }) as typeof setInterval);
    const made = (): number => makers.filter(frame => /native-session-(?:client|server)|delivery-wait/u.test(frame)).length;
    const sessionIds = Array.from({ length: 10 }, (_, index) => `idle-${index}`);
    const clients = sessionIds.map(sessionId => new NativeSessionClient({
      instance: { workspaceRoot: root, url: new URL("http://127.0.0.1:4737") },
      token: "native-token",
      host: "pi", sessionId, entries: () => [],
      appendEntry() {},
      deliver() {},
    }));
    const tally = (operations: readonly string[]): Record<string, number> =>
      operations.reduce<Record<string, number>>((counts, operation) => ({ ...counts, [operation]: (counts[operation] ?? 0) + 1 }), {});
    try {
      for (const client of clients) {
        await client.initialize({ cwd: root, modelPath: resolve("model"), rules: [] });
        await client.activate();
      }
      await vi.advanceTimersByTimeAsync(1_000);
      /** What the ten sessions cost the daemon from one prompt each to the next, `apart` ms later. */
      const fromPromptToNext = async (round: string, apart: number): Promise<{ requests: Record<string, number>; timers: number }> => {
        const [requestsBefore, timersBefore] = [asked.length, made()];
        await Promise.all(clients.map(async (client, index) => await client.ingest({
          kind: "user-prompt", sessionId: sessionIds[index]!, eventId: `${round}-${index}`, text: round,
        })));
        await vi.advanceTimersByTimeAsync(apart);
        return { requests: tally(asked.slice(requestsBefore)), timers: made() - timersBefore };
      };

      const near = await fromPromptToNext("near", 1_000);
      const far = await fromPromptToNext("far", 60_000);

      // Only the prompts reached the daemon, and a minute apart cost what a second apart did.
      expect(near.requests).toEqual({ ingest: 10 });
      expect(far).toEqual(near);
    } finally {
      for (const client of clients) await client.close();
      await server.close();
    }
  }, 60_000);

  it("end the ask the daemon holds for a session when the connection that sent it closes", async () => {
    vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const root = await mkdtemp(join(tmpdir(), "rerail-native-idle-connection-"));
    directories.push(root);
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    startTestRepository(root);
    const daemon = await startNativeTestDaemon(root);
    // What the daemon's route hands the server with the ask: the signal its connection ends.
    const asked = Promise.withResolvers<AbortSignal>();
    const handle: (this: NativeSessionServer, input: unknown, signal?: AbortSignal) => Promise<unknown> = NativeSessionServer.prototype.handle;
    vi.spyOn(NativeSessionServer.prototype, "handle").mockImplementation(function (this: NativeSessionServer, input: unknown, signal?: AbortSignal) {
      if (z.object({ operation: z.literal("await-deliveries") }).safeParse(input).success && signal !== undefined) asked.resolve(signal);
      return handle.call(this, input, signal);
    });
    const session = { workspaceRoot: root, sessionId: "idle-connection", host: "pi" };
    const send = (body: object, signal?: AbortSignal): Promise<Response> => fetch(new URL("/native/session", daemon.url), {
      method: "POST",
      // The daemon's access capability, as daemon.test.ts sends it, and the native token.
      headers: { "content-type": "application/json", "x-rerail-access": daemon.state().accessToken!, authorization: `Bearer ${daemon.state().nativeToken!}` },
      body: JSON.stringify({ ...session, ...body }),
      ...(signal === undefined ? {} : { signal }),
    });
    expect((await send({ operation: "initialize", entries: [], input: { cwd: root, modelPath: resolve("model"), rules: [] } })).status).toBe(200);
    // A poll takes what the new session owes, so its next ask is held.
    expect((await send({ operation: "poll" })).status).toBe(200);
    const connection = new AbortController();
    const asking = send({ operation: "await-deliveries" }, connection.signal);
    const held = await asked.promise;
    expect(held.aborted).toBe(false);

    connection.abort();
    await expect(asking).rejects.toThrow();

    await new Promise<void>(resolve => {
      if (held.aborted) resolve();
      else held.addEventListener("abort", () => resolve(), { once: true });
    });
    expect(held.aborted).toBe(true);
  }, 30_000);

  /** A daemon of `prefix`'s own checkout, and a session there whose `await-deliveries` it holds now: `ended` says how the ask ended. */
  async function heldAsk(prefix: string): Promise<{ daemon: RerailDaemon; ended: Promise<string> }> {
    vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const root = await mkdtemp(join(tmpdir(), prefix));
    directories.push(root);
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    startTestRepository(root);
    const daemon = await startNativeTestDaemon(root);
    const asked = Promise.withResolvers<void>();
    const handle: (this: NativeSessionServer, input: unknown, signal?: AbortSignal) => Promise<unknown> = NativeSessionServer.prototype.handle;
    vi.spyOn(NativeSessionServer.prototype, "handle").mockImplementation(function (this: NativeSessionServer, input: unknown, signal?: AbortSignal) {
      if (z.object({ operation: z.literal("await-deliveries") }).safeParse(input).success) asked.resolve();
      return handle.call(this, input, signal);
    });
    const send = (body: object): Promise<Response> => fetch(new URL("/native/session", daemon.url), {
      method: "POST",
      headers: { "content-type": "application/json", "x-rerail-access": daemon.state().accessToken!, authorization: `Bearer ${daemon.state().nativeToken!}` },
      body: JSON.stringify({ workspaceRoot: root, sessionId: "held", host: "pi", ...body }),
    });
    expect((await send({ operation: "initialize", entries: [], input: { cwd: root, modelPath: resolve("model"), rules: [] } })).status).toBe(200);
    expect((await send({ operation: "poll" })).status).toBe(200);
    // Settled however it ends, so a connection the daemon's close cuts is an outcome, never an unhandled rejection.
    const ended = send({ operation: "await-deliveries" }).then(response => `answered ${response.status}`, () => "connection ended");
    await asked.promise;
    return { daemon, ended };
  }

  it("have the system probe the connection of a held ask, so a client that left with no close still ends it", async () => {
    // Each probe the daemon's own end of a connection asks for: the system's keepalive, and after how long.
    const asked: Array<{ local: string; args: Parameters<Socket["setKeepAlive"]> }> = [];
    const setKeepAlive = Socket.prototype.setKeepAlive;
    vi.spyOn(Socket.prototype, "setKeepAlive").mockImplementation(function (this: Socket, ...args: Parameters<Socket["setKeepAlive"]>) {
      asked.push({ local: String(this.localPort), args });
      return setKeepAlive.apply(this, args);
    });
    const { daemon, ended } = await heldAsk("rerail-native-probed-");
    // The daemon's own ends: the client's fetch probes its ends too, from ports of its own.
    const probes = asked.filter(({ local }) => local === new URL(daemon.url).port).map(({ args }) => args);

    // Every connection the session opened (fetch may carry its three requests on one) is probed after a quiet shorter
    // than a lease, so a session whose client vanished is released, never kept.
    expect(probes.length).toBeGreaterThanOrEqual(1);
    expect(probes.every(([enable, after]) => enable === true && typeof after === "number" && after > 0 && after < 60_000)).toBe(true);
    await daemon.close();
    await ended;
  }, 30_000);

  it("end the ask the daemon holds for a session when the daemon closes", async () => {
    const { daemon, ended } = await heldAsk("rerail-native-closed-");

    await daemon.close();

    expect(await Promise.race([ended, delay(5_000).then(() => "still held")])).not.toBe("still held");
  }, 30_000);
});

describe("a native session against a daemon process", () => {
  let root: string | undefined;
  let pid: number | undefined;

  /** Whether process `id` still runs. */
  const runs = (id: number): boolean => {
    try {
      process.kill(id, 0);
      return true;
    } catch {
      return false;
    }
  };

  afterEach(async () => {
    if (pid !== undefined && runs(pid)) process.kill(pid);
    pid = undefined;
    if (root !== undefined) await removeFolder(root);
    root = undefined;
  });

  // The daemon a person starts, from the built CLI: its entry starts each read's Git in starter threads on Windows
  // (daemon-entry.ts), which a daemon in the test's own process never does.
  it("holds the session's ask, ends it when the daemon stops, and the daemon exits", async () => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-native-process-")));
    const home = join(root, "home");
    const repo = join(root, "app");
    await mkdir(repo, { recursive: true });
    startTestRepository(repo, join(home, "rerail.sqlite"));
    const env = { ...process.env, RERAIL_HOME: home, HOME: root, USERPROFILE: root, RERAIL_AUTOSTART: "0" };
    const cli = resolve("dist", "cli", "cli.js");
    await run(process.execPath, [cli, "daemon", "start", "--port", "0", "--workspace-root", repo], { cwd: repo, env });
    const state = z.object({ pid: z.number(), url: z.string(), accessToken: z.string(), nativeToken: z.string() })
      .parse(JSON.parse(await readFile(join(home, "daemon.json"), "utf8")));
    pid = state.pid;
    const send = (body: object): Promise<Response> => fetch(new URL("/native/session", state.url), {
      method: "POST",
      headers: { "content-type": "application/json", "x-rerail-access": state.accessToken, authorization: `Bearer ${state.nativeToken}` },
      body: JSON.stringify({ workspaceRoot: repo, sessionId: "process", host: "pi", ...body }),
    });
    expect((await send({ operation: "initialize", entries: [], input: { cwd: repo } })).status).toBe(200);
    const polled = await send({ operation: "poll" });
    expect(await polled.json()).toMatchObject({ waitForDeliveries: true });
    const ended = send({ operation: "await-deliveries" }).then(response => `answered ${response.status}`, () => "connection ended");
    // Nothing a client can read says its ask is held: one the daemon answered at once would settle within this second.
    expect(await Promise.race([ended, delay(1_000).then(() => "held")])).toBe("held");

    await run(process.execPath, [cli, "daemon", "stop"], { cwd: repo, env });

    expect(await Promise.race([ended, delay(10_000).then(() => "still held")])).not.toBe("still held");
    const end = Date.now() + 30_000;
    while (runs(state.pid) && Date.now() < end) await delay(100);
    expect(runs(state.pid)).toBe(false);
  }, 120_000);
});

describe("DeliveryWait", () => {
  it("keeps nothing of an ask whose client went away", async () => {
    const wait = new DeliveryWait();
    wait.taking();
    /** Promises alive after a full collection: an ask that keeps one keeps everything it reaches. */
    const alive = (): number => queryObjects(Promise, { format: "count" });
    const asks = async (count: number): Promise<void> => {
      for (let index = 0; index < count; index += 1) {
        const client = new AbortController();
        const ask = wait.until(client.signal);
        client.abort();
        await ask;
      }
    };
    await asks(100);
    const before = alive();

    await asks(2_000);

    expect(wait.held).toBe(false);
    expect(alive() - before).toBeLessThan(500);
    // The wait still answers the asks held when the session gains a delivery.
    const held = wait.until(undefined);
    expect(wait.held).toBe(true);
    wait.wake();
    await held;
    expect(wait.held).toBe(false);
  });
});
