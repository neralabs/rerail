/**
 * The wait for another process's write lock, off the calling thread. Its stop ends the thread at once, whatever the
 * holder does, so a daemon stopping with records waiting is not kept by it. Its start failing, as it would in a package
 * that lost the worker's file, gives the record writer that asked for it a rejection it handles, never a throw into the
 * store write that met the lock.
 */
import { execFile } from "node:child_process";
import { mkdtemp, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";
import type { WorkerOptions } from "node:worker_threads";
import Database from "better-sqlite3";
import { build, type BuildOptions, type Plugin } from "esbuild";
import { afterEach, describe, expect, it, vi } from "vitest";
import { removeFolder } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
const run = promisify(execFile);

afterEach(async () => {
  vi.doUnmock("node:worker_threads");
  vi.resetModules();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

async function databaseFile(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-write-lock-wait-"));
  roots.push(root);
  const path = join(root, "rerail.sqlite");
  const database = new Database(path);
  // As every Rerail database is: a writer in WAL mode leaves readers be and holds only the write lock.
  database.pragma("journal_mode = WAL");
  database.exec("CREATE TABLE held (at REAL)");
  database.close();
  return path;
}

/**
 * A connection of its own that holds the write lock of the database at `path`. It syncs nothing as it commits, so it
 * gives the lock back as soon as its pages are in the log, however busy the disk.
 */
function holding(path: string): Database.Database {
  const holder = new Database(path);
  holder.pragma("synchronous = OFF");
  holder.exec("BEGIN IMMEDIATE");
  return holder;
}

/**
 * Has each thread a wait starts record, in a shared word, how many lock tries it made, each counted once it ended
 * (`[0]`), and the most SQLite busy_timeout it used (`[1]`). Call before importing the wait.
 */
async function observeTries(database: string): Promise<Int32Array> {
  const preload = join(database, "..", "observe-lock-wait.cjs");
  const sqliteModule = createRequire(import.meta.url).resolve("better-sqlite3");
  await writeFile(preload, [
    `const Database = require(${JSON.stringify(sqliteModule)});`,
    "const { workerData } = require('node:worker_threads');",
    "const observed = workerData && workerData.observed;",
    "if (observed) {",
    "  const exec = Database.prototype.exec;",
    "  Database.prototype.exec = function (sql) {",
    "    if (sql !== 'BEGIN IMMEDIATE') return exec.call(this, sql);",
    "    const timeout = this.pragma('busy_timeout', { simple: true });",
    "    if (typeof timeout === 'number' && timeout > Atomics.load(observed, 1)) Atomics.store(observed, 1, timeout);",
    "    try {",
    "      return exec.call(this, sql);",
    "    } finally {",
    "      Atomics.add(observed, 0, 1);",
    "      Atomics.notify(observed, 0);",
    "    }",
    "  };",
    "}",
  ].join("\n"));
  const observed = new Int32Array(new SharedArrayBuffer(8));
  vi.doMock("node:worker_threads", async () => {
    const actual = await vi.importActual<typeof import("node:worker_threads")>("node:worker_threads");
    class Worker extends actual.Worker {
      constructor(script: string | URL, options: WorkerOptions = {}) {
        super(script, {
          ...options,
          execArgv: [...(options.execArgv ?? []), "--require", preload],
          workerData: { ...(options.workerData as object), observed },
        });
      }
    }
    return { ...actual, Worker };
  });
  return observed;
}

/** Now, in ms, on the clock the wait's `since` is read on. */
function now(): number {
  return performance.timeOrigin + performance.now();
}

describe("waiting for the write lock", () => {
  it("ends its thread at once when stopped while another connection keeps the lock", async () => {
    const held = await databaseFile();
    // A busy_timeout of 0 proves the worker never sleeps inside SQLite's 5 s busy handler where a stop cannot reach it.
    const observed = await observeTries(held);
    const { waitForWriteLock } = await import("../../../src/engine/storage/write-lock-wait.js");
    const holder = new Database(held);
    holder.exec("BEGIN IMMEDIATE");
    try {
      const stop = new AbortController();
      const tried = Atomics.waitAsync(observed, 0, 0);
      const waiting = waitForWriteLock(held, stop.signal);
      if (tried.async) await tried.value;

      stop.abort();
      await expect(waiting).resolves.toBe(false);
      expect(holder.inTransaction).toBe(true);
      expect(Atomics.load(observed, 0)).toBeGreaterThanOrEqual(1);
      expect(Atomics.load(observed, 1)).toBe(0);
    } finally {
      holder.close();
    }
  }, 30_000);

  // A holder that changed the database adds its pages to the write-ahead log as it commits, a moment before it gives the
  // lock back: the wait tries then, not at the next of SQLite's busy handler's times. Counted from a caller that meets
  // the lock an hour from now, those times bring no try but the first, at the wait's start, before the case's limit: an
  // answer comes from the log's change alone, however late a busy machine runs any thread. Windows reports an open
  // file's growth only once it is flushed, and this holder flushes nothing: there the wait keeps SQLite's times, which
  // the next case holds.
  it.skipIf(process.platform === "win32")("answers at a release whose commit changed the database, with no try of SQLite's busy handler due", async () => {
    const path = await databaseFile();
    const observed = await observeTries(path);
    const { waitForWriteLock } = await import("../../../src/engine/storage/write-lock-wait.js");
    const holder = holding(path);
    try {
      const tried = Atomics.waitAsync(observed, 0, 0);
      const answered = waitForWriteLock(path, undefined, now() + 3_600_000);
      // The first try met the held lock; the wait watches the log from before it.
      if (tried.async) await tried.value;
      holder.prepare("INSERT INTO held (at) VALUES (?)").run(now());
      holder.exec("COMMIT");

      await expect(answered).resolves.toBe(true);
      expect(Atomics.load(observed, 0)).toBeGreaterThanOrEqual(2);
    } finally {
      holder.close();
    }
  }, 60_000);

  // As the caller's own statement would have, waiting in SQLite's busy handler (pauses of 1, 2, 5, 10, 15, 20, 25, 25,
  // 25, 50, 50, then 100 ms) from the moment it met the lock: a wait whose tries counted from its own start, which comes
  // milliseconds later, would find a release that much later. Read on a clock the case sets, not the machine's.
  it("tries when SQLite's busy handler would, counted from when its caller met the lock, not from its own start", async () => {
    const { BusyTryTimes } = await import("../../../src/engine/storage/write-lock-wait.js");
    let clock = 1_040;
    // The caller met the lock at 1000; the wait's thread starts 40 ms later, past the handler's tries at 0, 1, 3, 8, 18
    // and 33 ms.
    const times = new BusyTryTimes(1_000, () => clock);
    const untilEach = (at: readonly number[]): number[] => at.map(now => (clock = now, times.untilNext()));

    // The next tries at 53 and 78 ms; a thread run 300 ms late tries at the handler's next 100 ms step, 328 ms.
    expect(untilEach([1_040, 1_053, 1_300])).toEqual([13, 25, 28]);
    // The log's change at 1300 counts the handler's times from it: the next tries at 1, 3 and 8 ms after it.
    clock = 1_300;
    times.restart();
    expect(untilEach([1_300, 1_301, 1_303])).toEqual([1, 2, 5]);
  });

  it("rejects, and never throws, when its worker cannot start", async () => {
    vi.doMock("node:worker_threads", () => ({
      Worker: class {
        constructor() {
          throw new Error("Cannot find module write-lock-wait-worker.js");
        }
      },
    }));
    const { waitForWriteLock } = await import("../../../src/engine/storage/write-lock-wait.js");
    let waiting: Promise<boolean> | undefined;
    expect(() => { waiting = waitForWriteLock("/no/database.sqlite"); }).not.toThrow();
    await expect(waiting).rejects.toThrow(/write-lock-wait-worker/u);
  });

  it("starts its thread from a bundle that inlines it in a folder of its own, as the CLI's and the hooks' do", async () => {
    // Where the build writes the worker, and the wait looks for it.
    const worker = "dist/engine/storage/write-lock-wait-worker.js";
    const path = await databaseFile();
    // A package as its build lays it out: the worker where tsc writes it, and a bundle that calls the wait in dist/cli.
    const root = await mkdtemp(join(tmpdir(), "rerail-write-lock-wait-bundle-"));
    roots.push(root);
    await writeFile(join(root, "package.json"), JSON.stringify({ type: "module" }));
    const sources = fileURLToPath(new URL("../../../", import.meta.url));
    const installed = createRequire(import.meta.url).resolve("better-sqlite3");
    // The bundles keep better-sqlite3 out, found where the package is installed: here, this checkout's. esbuild reads the
    // filter as a Go regular expression, which takes no flags.
    const external: Plugin = { name: "installed", setup: build => { build.onResolve({ filter: /^better-sqlite3$/ }, () => ({ path: pathToFileURL(installed).href, external: true })); } };
    const options: BuildOptions = { bundle: true, platform: "node", format: "esm", plugins: [external], logLevel: "silent" };
    await build({ ...options, entryPoints: [join(sources, "src/engine/storage/write-lock-wait-worker.ts")], outfile: join(root, worker) });
    await build({
      ...options,
      stdin: { contents: "import { waitForWriteLock } from \"./write-lock-wait.js\";\nconsole.log(await waitForWriteLock(process.argv[2]));\n", resolveDir: join(sources, "src", "engine", "storage"), loader: "ts" },
      outfile: join(root, "dist", "cli", "cli.js"),
    });

    const { stdout } = await run(process.execPath, [join(root, "dist", "cli", "cli.js"), path]);

    expect(stdout.trim()).toBe("true");
  }, 60_000);
});
