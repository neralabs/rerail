import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, utimesSync, writeFileSync } from "node:fs";
import { mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import { loadRuleCatalog, openRerailDatabase } from "../../../src/engine/index.js";
import { RepositoryStartWatch, setRepositoryStarted } from "../../../src/runtime/repository-start.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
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
  };
});

function trackFs<T>(work: () => T): { result: T; reads: string[]; readdirs: string[] } {
  fsCounts.readFileSyncPaths = [];
  fsCounts.readdirSyncPaths = [];
  fsCounts.tracking = true;
  try {
    const result = work();
    return { result, reads: [...fsCounts.readFileSyncPaths], readdirs: [...fsCounts.readdirSyncPaths] };
  } finally {
    fsCounts.tracking = false;
  }
}

async function trackFsAsync<T>(work: () => Promise<T>): Promise<{ result: T; reads: string[]; readdirs: string[] }> {
  fsCounts.readFileSyncPaths = [];
  fsCounts.readdirSyncPaths = [];
  fsCounts.tracking = true;
  try {
    const result = await work();
    return { result, reads: [...fsCounts.readFileSyncPaths], readdirs: [...fsCounts.readdirSyncPaths] };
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
});
