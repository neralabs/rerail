import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, utimesSync, writeFileSync } from "node:fs";
import { mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import { DatabaseApiStores, invokeOperation, operations } from "../../../src/api/index.js";
import { loadRuleCatalog, openRerailDatabase, SqliteAuditControlStore, SqliteAuditStore, watchInstalledRuleCatalog, type TreeNotice, type TreeWatch } from "../../../src/engine/index.js";
import { RepositoryStartWatch, setRepositoryStarted } from "../../../src/runtime/repository-start.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { SqliteSessionReader, SqliteSessionStore } from "../../../src/runtime/session-store.js";
import { testEmbedder } from "../../support/hook-events.js";
import { installPackDirectory } from "../../support/installed-packs.js";
import { fixturesPath } from "../../support/oracles.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { startTestRepository } from "../../support/started-repository.js";

const fsCounts = vi.hoisted(() => ({
  tracking: false,
  readFileSyncPaths: [] as string[],
  readdirSyncPaths: [] as string[],
  statSyncPaths: [] as string[],
}));

vi.mock("node:fs", async () => {
  const actual = await vi.importActual<typeof import("node:fs")>("node:fs");
  return {
    ...actual,
    readFileSync: ((path: Parameters<typeof actual.readFileSync>[0], ...rest: unknown[]) => {
      if (fsCounts.tracking) fsCounts.readFileSyncPaths.push(String(path));
      return (actual.readFileSync as (...args: unknown[]) => unknown)(path, ...rest);
    }) as typeof actual.readFileSync,
    readdirSync: ((path: Parameters<typeof actual.readdirSync>[0], ...rest: unknown[]) => {
      if (fsCounts.tracking) fsCounts.readdirSyncPaths.push(String(path));
      return (actual.readdirSync as (...args: unknown[]) => unknown)(path, ...rest);
    }) as typeof actual.readdirSync,
    statSync: ((path: Parameters<typeof actual.statSync>[0], ...rest: unknown[]) => {
      if (fsCounts.tracking) fsCounts.statSyncPaths.push(String(path));
      return (actual.statSync as (...args: unknown[]) => unknown)(path, ...rest);
    }) as typeof actual.statSync,
  };
});

function trackFs<T>(work: () => T): { result: T; reads: string[]; readdirs: string[]; stats: string[] } {
  fsCounts.readFileSyncPaths = [];
  fsCounts.readdirSyncPaths = [];
  fsCounts.statSyncPaths = [];
  fsCounts.tracking = true;
  try {
    const result = work();
    return { result, reads: [...fsCounts.readFileSyncPaths], readdirs: [...fsCounts.readdirSyncPaths], stats: [...fsCounts.statSyncPaths] };
  } finally {
    fsCounts.tracking = false;
  }
}

async function trackFsAsync<T>(work: () => Promise<T>): Promise<{ result: T; reads: string[]; readdirs: string[]; stats: string[] }> {
  fsCounts.readFileSyncPaths = [];
  fsCounts.readdirSyncPaths = [];
  fsCounts.statSyncPaths = [];
  fsCounts.tracking = true;
  try {
    const result = await work();
    return { result, reads: [...fsCounts.readFileSyncPaths], readdirs: [...fsCounts.readdirSyncPaths], stats: [...fsCounts.statSyncPaths] };
  } finally {
    fsCounts.tracking = false;
  }
}

function initGitRepo(dir: string): void {
  mkdirSync(dir, { recursive: true });
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: dir });
  execFileSync("git", ["config", "user.email", "test@example.com"], { cwd: dir });
  execFileSync("git", ["config", "user.name", "Test"], { cwd: dir });
  writeFileSync(join(dir, "a.ts"), "export const a = 1;\n");
  execFileSync("git", ["add", "."], { cwd: dir });
  execFileSync("git", ["commit", "-q", "-m", "init"], { cwd: dir });
}

function installValidPack(home: string, root: string): { packDir: string } {
  const copy = join(root, "valid-pack-src");
  cpSync(fixturesPath("packs", "valid"), copy, { recursive: true });
  const installed = installPackDirectory(copy, "valid", home);
  return { packDir: installed };
}

describe("daemon per-event refresh and start-watch cost", () => {
  it("avoids re-reading package.json and double-scanning node_modules on a loadRuleCatalog cache hit while reloading immediately on disk edits", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-catalog-hit-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const home = join(root, "home");
    const { packDir } = installValidPack(home, root);

    const first = loadRuleCatalog(home);
    expect(first.packs.size).toBe(1);

    const hit = trackFs(() => loadRuleCatalog(home));
    expect(hit.result).toBe(first);
    // Cache hit must not read package.json or packs/package.json from disk.
    expect(hit.reads).toEqual([]);
    // Cache hit must scan packs/node_modules at most once (not twice via installedPackDirectories + packDirectoriesOnDisk).
    expect(hit.readdirs.filter(p => p.endsWith("node_modules"))).toHaveLength(1);

    // An external write changing pack.json mtime/content must immediately invalidate the cache on the next call.
    const packJsonPath = join(packDir, "pack.json");
    const content = readFileSync(packJsonPath, "utf8");
    writeFileSync(packJsonPath, `${content}\n`);
    const future = new Date(Date.now() + 5_000);
    utimesSync(packJsonPath, future, future);
    const reloaded = loadRuleCatalog(home);
    expect(reloaded).not.toBe(first);
    expect(reloaded.packs.size).toBe(1);
  });

  it("evaluates the checkout catalog signature at most once per runtime event instead of three times across ruleSync and codeRuleBridge", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-event-sig-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const home = join(root, "home");
    const { packDir } = installValidPack(home, root);
    const work = join(root, "repo");
    initGitRepo(work);
    const dbPath = join(home, "rerail.sqlite");
    const prevHome = process.env.RERAIL_HOME;
    process.env.RERAIL_HOME = home;
    onTestFinished(() => {
      if (prevHome === undefined) delete process.env.RERAIL_HOME;
      else process.env.RERAIL_HOME = prevHome;
    });
    setUpTestRepository(work, { packs: ["valid"] }, dbPath);

    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: work,
      storageRoot: join(root, "sessions"),
      databasePath: dbPath,
      embedder: testEmbedder,
    });
    onTestFinished(async () => {
      await runtime.dispose();
    });

    const session = { host: "claude-code" as const, sessionId: "sig-s1", cwd: work };
    await runtime.ingest({ kind: "session-start", eventId: "sig-e0", session });
    await runtime.codeRulesOpened(session.sessionId);
    // Warm up caches on a first call event.
    await runtime.ingest({
      kind: "call",
      eventId: "sig-e1",
      sessionId: session.sessionId,
      toolCallId: "read-warm",
      toolName: "Read",
      input: { file_path: join(work, "a.ts") },
      effect: { kind: "read" },
    });

    // One call event runs ruleSync.refresh(), bridge.refreshCodeRules(), and bridge.begin() -> refreshCodeRules().
    // Inside one event ingest, packs/node_modules must be scanned at most once (not 3 times).
    const measured = await trackFsAsync(() =>
      runtime.ingest({
        kind: "call",
        eventId: "sig-e2",
        sessionId: session.sessionId,
        toolCallId: "read-measured",
        toolName: "Read",
        input: { file_path: join(work, "a.ts") },
        effect: { kind: "read" },
      }),
    );
    expect(measured.readdirs.filter(p => p.endsWith("node_modules"))).toHaveLength(1);
    expect(measured.reads.filter(p => p.endsWith("package.json"))).toEqual([]);

    // Outside that event, an external pack.json change is seen on the very next event.
    const packJsonPath = join(packDir, "pack.json");
    const rawPack = JSON.parse(readFileSync(packJsonPath, "utf8")) as Record<string, unknown>;
    rawPack.description = "updated by second writer";
    writeFileSync(packJsonPath, `${JSON.stringify(rawPack, null, 2)}\n`);
    const future = new Date(Date.now() + 5_000);
    utimesSync(packJsonPath, future, future);
    const afterEdit = await trackFsAsync(() =>
      runtime.ingest({
        kind: "call",
        eventId: "sig-e3",
        sessionId: session.sessionId,
        toolCallId: "read-after-edit",
        toolName: "Read",
        input: { file_path: join(work, "a.ts") },
        effect: { kind: "read" },
      }),
    );
    expect(afterEdit.reads.some(p => p.endsWith("package.json"))).toBe(true);
  });

  it("caches RepositoryStartWatch.started against SQLite data_version and still observes an external stop immediately", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-start-watch-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const work = join(root, "repo");
    initGitRepo(work);
    const dbPath = join(root, "rerail.sqlite");
    startTestRepository(work, dbPath);

    const watch = new RepositoryStartWatch(dbPath, work);
    onTestFinished(() => watch.close());

    // Warm the watch once.
    expect(watch.started()).toBe(true);
    const checkout = watch.checkout();
    expect(checkout).toBeDefined();

    // Count SQLite statements prepared during 10 consecutive started() checks with no DB write.
    const prepareSpy = vi.spyOn(Database.prototype, "prepare");
    try {
      for (let i = 0; i < 10; i += 1) {
        expect(watch.started()).toBe(true);
      }
      expect(prepareSpy.mock.calls.length).toBe(0);
    } finally {
      prepareSpy.mockRestore();
    }

    // Another connection stops the repository -> PRAGMA data_version advances -> next started() immediately sees false.
    const writer = openRerailDatabase(dbPath);
    try {
      setRepositoryStarted(writer, checkout!.repositoryKey, false);
    } finally {
      writer.$client.close();
    }
    expect(watch.started()).toBe(false);
    // Clean file write sanity check to keep unused import clean.
    await writeFile(join(work, "b.ts"), "export const b = 2;\n");
  });

  it("does not re-prepare SQLite statements in RepositoryStartWatch.started when unrelated session writes advance data_version", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-start-watch-writes-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const work = join(root, "repo");
    initGitRepo(work);
    const dbPath = join(root, "rerail.sqlite");
    startTestRepository(work, dbPath);

    const watch = new RepositoryStartWatch(dbPath, work);
    onTestFinished(() => watch.close());
    const sessions = new SqliteSessionStore(dbPath);
    onTestFinished(() => sessions.close());

    expect(watch.started()).toBe(true);
    const checkout = watch.checkout()!;

    // Advance PRAGMA data_version through an unrelated session write before spying on prepare.
    sessions.openSession({ host: "claude-code", sessionId: "unrelated-s1", cwd: work }, Date.now());
    expect(watch.started()).toBe(true);

    const prepareSpy = vi.spyOn(Database.prototype, "prepare");
    let prepares = 0;
    try {
      for (let i = 0; i < 5; i += 1) {
        sessions.openSession({ host: "claude-code", sessionId: `unrelated-s-${i + 2}`, cwd: work }, Date.now());
        prepareSpy.mockClear();
        expect(watch.started()).toBe(true);
        prepares += prepareSpy.mock.calls.length;
      }
      expect(prepares).toBe(0);
    } finally {
      prepareSpy.mockRestore();
    }

    const writer = openRerailDatabase(dbPath);
    try {
      setRepositoryStarted(writer, checkout.repositoryKey, false);
    } finally {
      writer.$client.close();
    }
    expect(watch.started()).toBe(false);
  });

  it("avoids preparing SQLite statements on every audit control settings read and empty claim while still observing external updates", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-controls-cost-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const work = join(root, "repo");
    initGitRepo(work);
    const dbPath = join(root, "rerail.sqlite");
    startTestRepository(work, dbPath);

    const sessions = new SqliteSessionStore(dbPath);
    onTestFinished(() => sessions.close());
    const controls = new SqliteAuditControlStore(dbPath);
    onTestFinished(() => controls.close());
    const writerControls = new SqliteAuditControlStore(dbPath);
    onTestFinished(() => writerControls.close());

    sessions.openSession({ host: "claude-code", sessionId: "ctrl-s1", cwd: work }, Date.now());
    const claim = controls.registerOwner("ctrl-s1", "next-event");
    expect(controls.getWorkspaceSettings(work)).toBeUndefined();
    expect(controls.claim("ctrl-s1", claim)).toBeUndefined();

    const prepareSpy = vi.spyOn(Database.prototype, "prepare");
    let prepares = 0;
    try {
      for (let i = 0; i < 5; i += 1) {
        sessions.openSession({ host: "claude-code", sessionId: `ctrl-other-${i}`, cwd: work }, Date.now());
        prepareSpy.mockClear();
        expect(controls.getWorkspaceSettings(work)).toBeUndefined();
        expect(controls.claim("ctrl-s1", claim)).toBeUndefined();
        prepares += prepareSpy.mock.calls.length;
      }
      expect(prepares).toBe(0);
    } finally {
      prepareSpy.mockRestore();
    }

    writerControls.updateWorkspaceSettings(work, { mode: "log" });
    expect(controls.getWorkspaceSettings(work)?.mode).toBe("log");
    const queued = await writerControls.requestAudit("ctrl-s1", { scope: "repository" });
    expect(queued.status).toBe("queued");
    const claimed = controls.claim("ctrl-s1", claim);
    expect(claimed?.id).toBe(queued.id);
  });

  it("avoids preparing SQLite statements on repository-only presentation_get across session writes while seeing external stops", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-pres-cost-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const work = join(root, "repo");
    initGitRepo(work);
    const dbPath = join(root, "rerail.sqlite");
    startTestRepository(work, dbPath);

    const stores = new DatabaseApiStores(dbPath, {
      health: () => ({ pid: process.pid, database: { path: dbPath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    onTestFinished(() => stores.close());
    const sessions = new SqliteSessionStore(dbPath);
    onTestFinished(() => sessions.close());
    const op = operations.find(o => o.id === "presentation_get")!;
    const caller = { kind: "person" as const };

    const warm = await invokeOperation(op, stores, { repository: work, host: "claude-code" }, caller) as { repositoryState: string };
    expect(warm.repositoryState).toBe("not-set-up");

    // Warm across one unrelated session write, then verify subsequent calls prepare 0 statements.
    sessions.openSession({ host: "claude-code", sessionId: "pres-s0", cwd: work }, Date.now());
    await invokeOperation(op, stores, { repository: work, host: "claude-code" }, caller);

    const prepareSpy = vi.spyOn(Database.prototype, "prepare");
    let prepares = 0;
    try {
      for (let i = 0; i < 5; i += 1) {
        sessions.openSession({ host: "claude-code", sessionId: `pres-s-${i + 1}`, cwd: work }, Date.now());
        prepareSpy.mockClear();
        const res = await invokeOperation(op, stores, { repository: work, host: "claude-code" }, caller) as { repositoryState: string };
        expect(res.repositoryState).toBe("not-set-up");
        prepares += prepareSpy.mock.calls.length;
      }
      expect(prepares).toBe(0);
    } finally {
      prepareSpy.mockRestore();
    }

    const checkout = stores.checkouts()(work)!;
    const writer = openRerailDatabase(dbPath);
    try {
      setRepositoryStarted(writer, checkout.repositoryKey, false);
    } finally {
      writer.$client.close();
    }
    const stopped = await invokeOperation(op, stores, { repository: work, host: "claude-code" }, caller) as { repositoryState: string };
    expect(stopped.repositoryState).toBe("stopped");

    const upsert = operations.find(o => o.id === "presentation_preferences_upsert")!;
    await invokeOperation(upsert, stores, { repository: work, host: "claude-code", presence: "silent" }, caller);
    const silent = await invokeOperation(op, stores, { repository: work, host: "claude-code" }, caller) as { presence: string };
    expect(silent.presence).toBe("silent");
  });

  it("skips statSync on .rerail rule files on a watched loadRuleCatalog hit and reloads immediately on watcher notice", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-rerail-watch-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const home = join(root, "home");
    const copy = join(root, "complexity-pack-src");
    cpSync(join(process.cwd(), "packs", "complexity"), copy, { recursive: true });
    const installedDir = installPackDirectory(copy, "complexity", home);

    const watchedRoots = new Set<string>();
    const pending: TreeNotice[] = [];
    const fakeWatch: TreeWatch = {
      watch(watchRoot) {
        watchedRoots.add(watchRoot);
        return true;
      },
      unwatch(watchRoot) {
        watchedRoots.delete(watchRoot);
      },
      take() {
        return pending.splice(0, pending.length);
      },
      close() {
        watchedRoots.clear();
      },
    };
    const release = watchInstalledRuleCatalog(home, fakeWatch);
    onTestFinished(() => release());

    const first = loadRuleCatalog(home);
    expect(first.packs.has("complexity")).toBe(true);
    expect(watchedRoots.size).toBeGreaterThan(0);

    const hit = trackFs(() => loadRuleCatalog(home));
    expect(hit.result).toBe(first);
    expect(hit.stats).toEqual([]);
    expect(hit.readdirs).toEqual([]);

    // Unrelated writes in home (SQLite WAL/SHM, daemon.json) must not invalidate the watched catalog.
    const homeReal = await realpath(home);
    const packsReal = await realpath(join(home, "packs"));
    expect(watchedRoots.has(packsReal)).toBe(true);
    pending.push({
      root: homeReal,
      changed: ["rerail.sqlite-wal", "rerail.sqlite-shm", "daemon.json"],
      renamed: [],
      lost: false,
      ended: false,
    });
    const afterWal = trackFs(() => loadRuleCatalog(home));
    expect(afterWal.result).toBe(first);
    expect(afterWal.stats).toEqual([]);
    expect(afterWal.readdirs).toEqual([]);

    // Edit one .rerail file and deliver a watcher notice for its directory -> immediate reload.
    const ruleFile = join(installedDir, "rules", "complexity-cyclomatic-typescript.rerail");
    const ruleDir = await realpath(join(installedDir, "rules"));
    expect(watchedRoots.has(ruleDir)).toBe(true);
    const original = readFileSync(ruleFile, "utf8");
    writeFileSync(ruleFile, `${original}\n// watched edit\n`);
    const future = new Date(Date.now() + 5_000);
    utimesSync(ruleFile, future, future);
    pending.push({ root: ruleDir, changed: ["complexity-cyclomatic-typescript.rerail"], renamed: [], lost: false, ended: false });

    const reloaded = loadRuleCatalog(home);
    expect(reloaded).not.toBe(first);
    expect(reloaded.packs.has("complexity")).toBe(true);

    // After reload, clean hits again avoid .rerail statSync.
    const hitAfterReload = trackFs(() => loadRuleCatalog(home));
    expect(hitAfterReload.result).toBe(reloaded);
    expect(hitAfterReload.stats.filter(p => p.endsWith(".rerail"))).toEqual([]);

    // Releasing the watch restores synchronous statSync detection for unwatched callers.
    release();
    expect(watchedRoots.size).toBe(0);
    writeFileSync(ruleFile, `${original}\n// unwatched edit\n`);
    const later = new Date(Date.now() + 10_000);
    utimesSync(ruleFile, later, later);
    const unwatchedReload = loadRuleCatalog(home);
    expect(unwatchedReload).not.toBe(reloaded);
  });

  it("caches prepared statements in SqliteAuditStore and SqliteSessionStore hot writes", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-write-prepares-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const dbPath = join(root, "rerail.sqlite");
    const sessionStore = new SqliteSessionStore(dbPath);
    const auditStore = new SqliteAuditStore(dbPath);
    onTestFinished(() => {
      auditStore.close();
      sessionStore.close();
    });

    const session = { host: "claude-code" as const, sessionId: "prep-session", cwd: root };
    sessionStore.openSession(session, 1_000);
    const warmupAudit = auditStore.start({
      sessionId: session.sessionId,
      owner: "session",
      workspaceRoot: root,
      scope: "touched-files",
      mode: "steer",
      revision: 1,
      catalogRevision: "cat-1",
      ruleRevisions: [{ ruleId: "rule:a", revision: 1 }],
      paths: ["src/a.ts"],
      ruleProvenance: [],
    });
    auditStore.finish(warmupAudit, { status: "completed", violations: [], failures: [] });
    sessionStore.append({ sessionId: session.sessionId, eventId: "ev-0", kind: "call", payload: { n: 0 } }, session);
    sessionStore.recordRuleCoverage(session, { repositoryId: "repo-1", ownerCheckoutPaths: [root], activeRuleCount: 1, ruleSignature: "sig-1" });

    const prepareSpy = vi.spyOn(Database.prototype, "prepare");
    const ids: string[] = [];
    try {
      for (let i = 1; i <= 5; i += 1) {
        const id = auditStore.start({
          sessionId: session.sessionId,
          owner: "session",
          workspaceRoot: root,
          scope: "touched-files",
          mode: "steer",
          revision: i + 1,
          catalogRevision: "cat-1",
          ruleRevisions: [{ ruleId: "rule:a", revision: 1 }],
          paths: [`src/f${i}.ts`],
          ruleProvenance: [],
        });
        ids.push(id);
        auditStore.finish(id, { status: "completed", violations: [], failures: [] });
        sessionStore.append({ sessionId: session.sessionId, eventId: `ev-${i}`, kind: "call", payload: { n: i } }, session);
        sessionStore.recordRuleCoverage(session, { repositoryId: "repo-1", ownerCheckoutPaths: [root], activeRuleCount: 1, ruleSignature: "sig-1" });
      }
      expect(prepareSpy.mock.calls.map(c => String(c[0]))).toEqual([]);
    } finally {
      prepareSpy.mockRestore();
    }

    for (const id of ids) expect(auditStore.get(id)?.status).toBe("completed");
    const reader = new SqliteSessionReader(dbPath);
    try {
      expect(reader.events(session.sessionId).filter(e => e.kind === "call")).toHaveLength(6);
    } finally {
      reader.close();
    }
  });

  it("skips Drizzle table-scan queries in schemaStamp when opening an already-stamped database", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-open-stamp-")));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const dbPath = join(root, "rerail.sqlite");
    openRerailDatabase(dbPath).$client.close();

    const prepareSpy = vi.spyOn(Database.prototype, "prepare");
    try {
      const reopened = openRerailDatabase(dbPath);
      reopened.$client.close();
      const sqls = prepareSpy.mock.calls.map(c => String(c[0]));
      expect(sqls.filter(s => s.includes("WHERE type = 'table'") || s.includes("PRAGMA user_version"))).toEqual([]);
    } finally {
      prepareSpy.mockRestore();
    }
  });
});
