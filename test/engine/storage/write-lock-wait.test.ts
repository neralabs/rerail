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

/** When the first of SQLite's tries from `since` at or after `at` comes. */
function nextSqliteTry(since: number, at: number): number {
  let next = 0;
  while (since + sqliteTryAtMs(next) < at) next += 1;
  return since + sqliteTryAtMs(next);
}

/** Now, in ms, on the clock the wait's `since` is read on. */
function now(): number {
  return performance.timeOrigin + performance.now();
}

/** The pauses of SQLite's default busy handler (`sqliteDefaultBusyCallback`), in ms; the last one repeats. */
const SQLITE_BUSY_PAUSES_MS = [1, 2, 5, 10, 15, 20, 25, 25, 25, 50, 50, 100];

/**
 * The room past one of SQLite's tries a wait may answer in: the answer's way back to this thread and the timers' steps.
 * On Windows a timer, the wait's and the release's here, and SQLite's own sleep step about 16 ms, and a busy machine
 * wakes a thread later still: there the room is one of SQLite's longest pauses and a half, and the timing these cases
 * pin is held on the other systems.
 */
const ROOM_MS = process.platform === "win32" ? 150 : 35;

/** When SQLite's busy handler makes try `tries` (0, the first, at once), in ms from the first. */
function sqliteTryAtMs(tries: number): number {
  const pauses = Array.from({ length: tries }, (_, index) => SQLITE_BUSY_PAUSES_MS[index] ?? 100);
  return pauses.reduce((sum, pause) => sum + pause, 0);
}

/**
 * Gives `holder`'s lock back once `now` reaches `at`, having written a row first when `writes`, as a holder that
 * changes the database does (`rerail reset`, a migration); resolves to when it gave it back.
 */
async function releaseAt(holder: Database.Database, at: number, writes: boolean): Promise<number> {
  await new Promise(resolve => setTimeout(resolve, Math.max(0, at - now())));
  if (writes) holder.prepare("INSERT INTO held (at) VALUES (?)").run(at);
  holder.exec("COMMIT");
  return now();
}

describe("waiting for the write lock", () => {
  it("ends its thread at once when stopped while another connection keeps the lock", async () => {
    const held = await databaseFile();
    const preload = join(held, "..", "observe-lock-wait.cjs");
    const sqliteModule = createRequire(import.meta.url).resolve("better-sqlite3");
    // Records in a shared word how many lock tries the worker made and the max SQLite busy_timeout it used: 0 proves
    // the worker never sleeps inside SQLite's 5 s busy handler where a stop cannot reach it.
    await writeFile(preload, [
      `const Database = require(${JSON.stringify(sqliteModule)});`,
      "const { workerData } = require('node:worker_threads');",
      "const observed = workerData && workerData.observed;",
      "if (observed) {",
      "  const exec = Database.prototype.exec;",
      "  Database.prototype.exec = function (sql) {",
      "    if (sql === 'BEGIN IMMEDIATE') {",
      "      const timeout = this.pragma('busy_timeout', { simple: true });",
      "      if (typeof timeout === 'number' && timeout > Atomics.load(observed, 1)) Atomics.store(observed, 1, timeout);",
      "      Atomics.add(observed, 0, 1);",
      "      Atomics.notify(observed, 0);",
      "    }",
      "    return exec.call(this, sql);",
      "  };",
      "}",
    ].join("\n"));
    const observed = new Int32Array(new SharedArrayBuffer(8));
    vi.doMock("node:worker_threads", async () => {
      const actual = await vi.importActual<typeof import("node:worker_threads")>("node:worker_threads");
      class Worker extends actual.Worker {
        constructor(script: string | URL, options: import("node:worker_threads").WorkerOptions = {}) {
          super(script, {
            ...options,
            execArgv: [...(options.execArgv ?? []), "--require", preload],
            workerData: { ...(options.workerData as object), observed },
          });
        }
      }
      return { ...actual, Worker };
    });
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
  // lock back: the wait tries then, not at the next of SQLite's 100 ms pauses.
  it("answers within moments of a release whose commit changed the database, between two of SQLite's tries", async () => {
    const { waitForWriteLock } = await import("../../../src/engine/storage/write-lock-wait.js");
    const path = await databaseFile();
    const holder = holding(path);
    try {
      const since = now();
      const answered = waitForWriteLock(path, undefined, since).then(now);
      // 5 ms after one of the tries SQLite's busy handler makes from `since`, 95 ms before the next.
      const released = await releaseAt(holder, since + sqliteTryAtMs(15) + 5, true);
      // Well before that next try, which the busy handler's times alone would wait for. Windows reports an open file's
      // growth only once it is flushed, and this holder flushes nothing: there the wait keeps SQLite's times, within
      // `ROOM_MS`.
      const next = nextSqliteTry(since, released);
      expect(await answered).toBeLessThan(process.platform === "win32" ? next + ROOM_MS : next - 20);
    } finally {
      holder.close();
    }
  }, 60_000);

  // As the caller's own statement would have, waiting in SQLite's busy handler from the moment it met the lock: a wait
  // whose tries counted from its own start, which comes milliseconds later, would find a release that much later.
  it("tries no later than SQLite's busy handler would, counted from when its caller met the lock, not from its own start", async () => {
    const { waitForWriteLock } = await import("../../../src/engine/storage/write-lock-wait.js");
    for (let round = 0; round < 3; round += 1) {
      // How long a wait takes to start and answer: tries counted from its start would fall at most that much after the
      // call.
      const free = now();
      await waitForWriteLock(await databaseFile());
      const start = now() - free;
      const path = await databaseFile();
      const holder = holding(path);
      try {
        const calledAt = now();
        // Just after the first try past the busy handler's short pauses counted from the wait's start (that start comes
        // no later than `start`), 95 ms before the next; 10 ms before one of the handler's tries counted from a caller
        // that met the lock half a second before the call.
        const release = calledAt + start + sqliteTryAtMs(11) + 5;
        const since = release + 10 - sqliteTryAtMs(18);
        const answered = waitForWriteLock(path, undefined, since).then(now);
        const released = await releaseAt(holder, release, false);
        // Within the room for the answer's way back and the timers' steps.
        expect(await answered).toBeLessThanOrEqual(nextSqliteTry(since, released) + ROOM_MS);
      } finally {
        holder.close();
      }
    }
  }, 60_000);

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
