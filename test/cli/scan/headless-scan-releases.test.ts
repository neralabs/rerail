/**
 * The headless scan (`rerail scan`, src/cli/headless-scan.ts): a stopped checkout's directory scope, released from each
 * store that holds it, a store from before directory registration included. One of the files that share the scan's
 * cases with test/cli/headless-scan.test.ts, so that CI's shards run them side by side; what they build together is in
 * ./support/headless-scan.ts.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import Database from "better-sqlite3";
import { describe, expect, it, vi } from "vitest";
import {
  acquireDirectoryAnalysisGeneration, analysisScopeHome, loadNativeBinding, mainContentStoreDirectory,
  openRerailDatabase, queueAnalysisScopeReleases, readAnalysisScopeGeneration, recordCheckout,
  settleAnalysisScopeReleases,
} from "../../../src/engine/index.js";
import { setCheckoutStarted } from "../../../src/runtime/index.js";
import { queryContentStore } from "../../support/engine/content-store-query.js";
import { stubUserHome } from "../../support/user-home.js";
import {
  checkout, directoryOwnerCount, git, mkdirPrivate, scan, useScanSuite,
} from "./support/headless-scan.js";

useScanSuite();

describe("headless rerail scan", () => {
  it("releases a stopped checkout's scope without an active watch", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const storePath = join(`${root}-home`, "scope-stop.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", storePath);
    try {
      const report = await scan(root, { databasePath });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      const database = openRerailDatabase(databasePath);
      try {
        setCheckoutStarted(database, recordCheckout(database, root, "person"), false);
        const pending = () => database.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get();
        expect(pending()).toBe(1);
        settleAnalysisScopeReleases(databasePath);
        expect(pending()).toBe(0);
        expect(directoryOwnerCount(storePath)).toBe(0);
      } finally {
        database.$client.close();
      }
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("rejects malformed numbered stops before creating a store or changing owners", async () => {
    const root = checkout(), databasePath = join(root + "-home", "rerail.sqlite");
    const store = join(root + "-home", "content.sqlite"), absent = store + ".absent";
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      expect((await scan(root, { databasePath })).status).toBe("completed");
      const home = analysisScopeHome(databasePath), binding = loadNativeBinding();
      const owners = () => queryContentStore(store, "SELECT * FROM analysis_scope_workspace_snapshot ORDER BY scope, workspace");
      const before = owners();
      expect(before).toHaveLength(1);
      for (const id of [`invalid:receipt:${home}`, "-1:receipt", "1.5:receipt", "1:", "1:id:", "1:id:extra:field", "9007199254740992:id"]) {
        for (const path of [absent, store]) expect(() => binding.deleteAnalysisScope(path, root, true, id)).toThrow(/invalid directory release receipt/u);
      }
      expect(existsSync(absent)).toBe(false);
      expect(owners()).toEqual(before);
      expect(queryContentStore(store, "SELECT * FROM analysis_scope_release")).toHaveLength(0);
    } finally { vi.unstubAllEnvs(); }
  });

  it.each(["replaced", "missing", "watched again"])("releases the recorded directory when its path is %s before delivery", async mode => {
    const root = checkout(), other = checkout(), home = root + "-home";
    const databasePath = join(home, "rerail.sqlite"), store = join(home, "content.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      for (const repo of [root, other]) expect((await scan(repo, { databasePath })).status).toBe("completed");
      const owners = () => queryContentStore<{ scope: string; acquisition: number }>(store,
        "SELECT scope, acquisition FROM analysis_scope_workspace_snapshot ORDER BY acquisition");
      const [first, second] = owners();
      expect(first).toBeDefined();
      expect(second).toBeDefined();
      const alias = join(home, "watched"), moved = join(home, "original");
      symlinkSync(root, alias, "junction");
      const db = openRerailDatabase(databasePath);
      try {
        db.transaction(tx => queueAnalysisScopeReleases(tx, [mode === "replaced" ? root : alias], databasePath));
        rmSync(alias);
        renameSync(root, moved);
        if (mode === "replaced") symlinkSync(other, root, "junction");
        if (mode === "watched again") {
          renameSync(moved, root);
          expect((await scan(root, { databasePath })).status).toBe("completed");
        }
        const latest = owners().at(-1);
        settleAnalysisScopeReleases(databasePath, -1);
        if (mode === "watched again") {
          expect(latest!.acquisition).toBeGreaterThan(first!.acquisition);
          expect(owners()).toEqual([second, latest]);
        } else {
          expect(owners()).toEqual([second]);
        }
        expect(db.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get()).toBe(0);
      } finally { db.$client.close(); }
    } finally { vi.unstubAllEnvs(); }
  });

  it("keeps a registration acquired between delivery and acknowledgement and skips unrelated routes", async () => {
    const root = checkout(), home = root + "-home", databasePath = join(home, "rerail.sqlite"), store = join(home, "content.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      expect((await scan(root, { databasePath })).status).toBe("completed");
      const registry = new Database(databasePath + ".analysis-stores.sqlite");
      const db = openRerailDatabase(databasePath);
      try {
        registry.prepare(`WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<4096)
          INSERT INTO analysis_directory_store SELECT ? || i, ? || i FROM n`).run(root + "-other/", home + "/other-");
        db.transaction(tx => queueAnalysisScopeReleases(tx, [root], databasePath));
        const binding = loadNativeBinding(), release = binding.deleteAnalysisScope;
        const delivery = vi.spyOn(binding, "deleteAnalysisScope").mockImplementationOnce((...args) => {
          expect(args[0]).toBe(store);
          release(...args);
          execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", databasePath, root, store], {
            input: 'import {acquireDirectoryAnalysisGeneration} from "./src/engine/native/analysis-scope.ts"; const [db,dir,store]=process.argv.slice(2); await acquireDirectoryAnalysisGeneration(db,dir,store);',
          });
        });
        try {
          settleAnalysisScopeReleases(databasePath);
          expect(delivery).toHaveBeenCalledTimes(1);
        } finally { delivery.mockRestore(); }
        const registrations = () => registry.prepare("SELECT count(*) FROM analysis_directory_store").pluck().get();
        expect(registrations()).toBe(4097);
        db.transaction(tx => queueAnalysisScopeReleases(tx, [root], databasePath));
        settleAnalysisScopeReleases(databasePath);
        expect(registrations()).toBe(4096);
      } finally { db.$client.close(); registry.close(); }
    } finally { vi.unstubAllEnvs(); }
  });

  it("requires safe integer generations before acquiring a run or attaching its workspace", async () => {
    const root = checkout(), engine = loadNativeBinding(), store = join(root + "-home", "generation.sqlite");
    const workspace = new engine.CodeRuleDslWorkspace();
    for (const value of [NaN, Infinity, -1, 1.9, Number.MAX_SAFE_INTEGER + 1]) {
      expect(() => new engine.AnalysisScopeRun(store, root, true, "run", value)).toThrow(/nonnegative safe integer/u);
      await expect(async () => workspace.enableStorageAsync(root, store, { files: [], folders: [] }, undefined, value)).rejects.toThrow(/nonnegative safe integer/u);
    }
    expect(existsSync(store)).toBe(false);
    for (const value of [0, Number.MAX_SAFE_INTEGER]) {
      new engine.AnalysisScopeRun(store, root, true, "run", value).finish(false);
    }
  });

  it("keeps a newer directory run when the first delivery of an older stop arrives", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const storePath = join(`${root}-home`, "scope-restart.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", storePath);
    try {
      const database = openRerailDatabase(databasePath);
      try {
        const checkout = recordCheckout(database, root, "person");
        const beforeStop = readAnalysisScopeGeneration(databasePath);
        await scan(root, { databasePath });
        setCheckoutStarted(database, checkout, false);
        setCheckoutStarted(database, checkout, true);
        expect(readAnalysisScopeGeneration(databasePath)).toBe(beforeStop + 1);
        writeFileSync(join(root, "a.py"), "new_value = 2\n");
        git(root, "add", "a.py");
        git(root, "commit", "-qm", "after stop");
        const report = await scan(root, { databasePath });
        expect(report.status, JSON.stringify(report.failures)).toBe("completed");
        settleAnalysisScopeReleases(databasePath);
        expect(directoryOwnerCount(storePath)).toBe(1);
      } finally { database.$client.close(); }
    } finally { vi.unstubAllEnvs(); }
  });

  it("publishes after a control reset or rollback and honors a stop before the next scan", async () => {
    const root = checkout(), home = root + "-home";
    const databasePath = join(home, "rerail.sqlite"), store = join(home, "content.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    const stop = () => {
      const db = openRerailDatabase(databasePath);
      try { db.transaction(tx => queueAnalysisScopeReleases(tx, [root], databasePath)); }
      finally { db.$client.close(); }
      settleAnalysisScopeReleases(databasePath);
    };
    const run = async () => {
      const report = await scan(root, { databasePath });
      expect(report.status, JSON.stringify({ failures: report.failures, cacheWarnings: report.cacheWarnings })).toBe("completed");
      expect(report.cacheWarnings).toBeUndefined();
      expect(directoryOwnerCount(store)).toBe(1);
    };
    try {
      await run();
      const db = openRerailDatabase(databasePath);
      try { await db.$client.backup(databasePath + ".backup"); }
      finally { db.$client.close(); }
      const aborted = openRerailDatabase(databasePath);
      try {
        expect(() => aborted.transaction(tx => {
          queueAnalysisScopeReleases(tx, [root], databasePath);
          throw new Error("abort stop");
        })).toThrow("abort stop");
      } finally { aborted.$client.close(); }
      settleAnalysisScopeReleases(databasePath);
      expect(directoryOwnerCount(store)).toBe(1);
      stop();
      expect(directoryOwnerCount(store)).toBe(0);
      rmSync(databasePath);
      // Model an older registry. The ancestor receipt in the store must protect a child scan.
      const registry = new Database(databasePath + ".analysis-stores.sqlite");
      try { registry.exec("DROP TABLE analysis_registry_generation"); } finally { registry.close(); }
      const child = join(root, "sub");
      mkdirSync(child);
      const generation = await acquireDirectoryAnalysisGeneration(databasePath, child, store);
      const receipts = queryContentStore<{ before: number }>(store, "SELECT before FROM analysis_scope_release");
      expect(receipts.length).toBeGreaterThan(0);
      for (const { before } of receipts) expect(generation).toBeGreaterThan(before);
      await run();
      renameSync(databasePath + ".backup", databasePath);
      stop();
      expect(directoryOwnerCount(store)).toBe(0);
      expect(readAnalysisScopeGeneration(databasePath)).toBeGreaterThan(generation);
      await run();
    } finally { vi.unstubAllEnvs(); }
  }, 60_000);

  it("recovers committed directory stops after restoring the control database across worker crashes", async () => {
    const root = checkout(), home = root + "-home", control = join(home, "rerail.sqlite"), backup = control + ".backup", pending = control + ".pending";
    const stores = ["first", "second"].map(name => join(home, name + ".sqlite"));
    const publish = async (store: string) => {
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
      const report = await scan(root, { databasePath: control });
      expect(report.status).toBe("completed");
      expect(report.cacheWarnings).toBeUndefined();
      expect(directoryOwnerCount(store)).toBe(1);
    };
    const script = `import { writeSync } from "node:fs";
import { loadNativeBinding, openRerailDatabase, queueAnalysisScopeReleases, settleAnalysisScopeReleases } from "./src/engine/index.ts";
const [phase, control, root] = process.argv.slice(2);
function crash() { writeSync(1, phase); process.kill(process.pid, "SIGKILL"); }
if (phase === "after-store-ack") {
  const engine = loadNativeBinding(), remove = engine.deleteAnalysisScope;
  engine.deleteAnalysisScope = (...args) => { const result = remove(...args); crash(); return result; };
  settleAnalysisScopeReleases(control, -1);
} else {
  const db = openRerailDatabase(control);
  db.transaction(tx => {
    queueAnalysisScopeReleases(tx, [root], control);
    if (phase === "before-commit") crash();
  }, { behavior: "immediate" });
  crash();
}`;
    const crash = (phase: string) => {
      const result = spawnSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", phase, control, root],
        { input: script, encoding: "utf8" });
      expect(result.stdout, result.stderr).toBe(phase);
      expect(result.status).not.toBe(0);
    };
    const save = async (file: string) => {
      const db = openRerailDatabase(control);
      try { await db.$client.backup(file); } finally { db.$client.close(); }
    };
    const restore = (file = backup) => {
      // The child has exited. Replace the entire control database with the closed backup.
      for (const suffix of ["-wal", "-shm"]) rmSync(control + suffix, { force: true });
      cpSync(file, control);
    };
    try {
      for (const store of stores) await publish(store);
      await save(backup);
      const initial = readAnalysisScopeGeneration(control);
      const db = openRerailDatabase(control);
      try {
        expect(() => db.transaction(tx => {
          queueAnalysisScopeReleases(tx, [root], control);
          expect(db.$client.pragma("release_journal.journal_mode", { simple: true })).toBe("delete");
          expect(db.$client.pragma("release_journal.synchronous", { simple: true })).toBe(2);
          throw new Error("cancel this stop");
        })).toThrow("cancel this stop");
      } finally { db.$client.close(); }
      settleAnalysisScopeReleases(control, -1);
      expect(stores.map(directoryOwnerCount)).toEqual([1, 1]);
      crash("before-commit");
      restore();
      settleAnalysisScopeReleases(control, -1);
      expect(stores.map(directoryOwnerCount)).toEqual([1, 1]);
      crash("after-commit");
      await save(pending);
      const registry = new Database(control + ".analysis-stores.sqlite");
      const decisions = new Database(control + ".analysis-releases.sqlite", { readonly: true });
      try {
        const targets = decisions.prepare("SELECT path,identity FROM analysis_journal_target WHERE probe=0 ORDER BY path").all();
        expect(targets).toHaveLength(2);
        expect(targets).toEqual(registry.prepare("SELECT path,identity FROM analysis_directory_store_identity ORDER BY path").all());
        // Delivery must also find a target whose live discovery route has gone.
        registry.prepare("DELETE FROM analysis_directory_store").run();
      } finally { decisions.close(); registry.close(); }
      restore();
      expect(readAnalysisScopeGeneration(control)).toBeGreaterThan(initial);
      crash("after-store-ack");
      const afterAck = stores.map(directoryOwnerCount);
      expect(afterAck.slice().sort()).toEqual([0, 1]);
      const restarted = afterAck.indexOf(0);
      await publish(stores[restarted]!);
      restore();
      settleAnalysisScopeReleases(control, -1);
      expect(stores.map(directoryOwnerCount)).toEqual(stores.map((_, index) => Number(index === restarted)));
      for (const store of stores) await publish(store);
      restore(pending);
      settleAnalysisScopeReleases(control, -1);
      expect(stores.map(directoryOwnerCount)).toEqual([1, 1]);
      const journal = new Database(control + ".analysis-releases.sqlite", { readonly: true });
      try {
        expect(journal.prepare("SELECT count(*) FROM analysis_journal_release").pluck().get()).toBe(0);
        expect(journal.prepare("SELECT count(*) FROM analysis_journal_target").pluck().get()).toBe(0);
      } finally { journal.close(); }
    } finally { vi.unstubAllEnvs(); }
  }, 90_000);

  it("releases directory ownership only for the stopped home in a shared store", async () => {
    const root = checkout();
    const first = join(`${root}-home`, "first.sqlite");
    const second = join(`${root}-home`, "second.sqlite");
    const storePath = join(`${root}-home`, "shared.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", storePath);
    try {
      expect((await scan(root, { databasePath: first })).status).toBe("completed");
      const db = openRerailDatabase(first);
      try {
        const checkout = recordCheckout(db, root, "person");
        setCheckoutStarted(db, checkout, false);
        setCheckoutStarted(db, checkout, true);
        setCheckoutStarted(db, checkout, false);
      } finally { db.$client.close(); }
      expect((await scan(root, { databasePath: second })).status).toBe("completed");
      settleAnalysisScopeReleases(first);
      expect(queryContentStore(storePath, "SELECT scope FROM analysis_scope_workspace_snapshot"))
        .toEqual([{ scope: `cwd:${analysisScopeHome(second)}:${root}` }]);
    } finally { vi.unstubAllEnvs(); }
  });

  it("releases a stopped directory from each store that held it and retries an unavailable store", async () => {
    const root = checkout();
    const other = checkout();
    const home = `${root}-home`;
    const databasePath = join(home, "rerail.sqlite");
    const earlier = join(home, "first.sqlite");
    const current = join(home, "second.sqlite");
    const unrelated = join(home, "unrelated.sqlite");
    try {
      for (const store of [earlier, current]) {
        vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
        expect((await scan(root, { databasePath })).status).toBe("completed");
        expect(directoryOwnerCount(store)).toBe(1);
      }
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", unrelated);
      expect((await scan(other, { databasePath })).status).toBe("completed");
      expect(directoryOwnerCount(unrelated)).toBe(1);
      const homeDb = openRerailDatabase(databasePath);
      try {
        const checkout = recordCheckout(homeDb, root, "person");
        setCheckoutStarted(homeDb, checkout, false);
        const binding = loadNativeBinding();
        const release = binding.deleteAnalysisScope;
        const fail = vi.spyOn(binding, "deleteAnalysisScope").mockImplementation((store, ...args) => {
          if (store === earlier) throw new Error("store unavailable");
          if (store === unrelated) throw new Error("unrelated store");
          return release(store, ...args);
        });
        const pending = () => homeDb.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get();
        try {
          expect(() => settleAnalysisScopeReleases(databasePath)).toThrow("store unavailable");
          expect(pending()).toBe(1);
          expect(directoryOwnerCount(earlier)).toBe(1);
          expect(directoryOwnerCount(current)).toBe(0);
          expect(fail.mock.calls.every(([store]) => store !== unrelated)).toBe(true);
        } finally { fail.mockRestore(); }
        settleAnalysisScopeReleases(databasePath, -1);
        expect(pending()).toBe(0);
        expect(directoryOwnerCount(earlier)).toBe(0);
        expect(directoryOwnerCount(unrelated)).toBe(1);
      } finally { homeDb.$client.close(); }
    } finally { vi.unstubAllEnvs(); }
  }, 60_000);

  it.each(["missing", "corrupt"])("leaves a stop clear of a %s store that never opened", async kind => {
    const root = checkout();
    const home = `${root}-home`;
    mkdirPrivate(home);
    const file = join(home, "file");
    writeFileSync(file, "this is not a database");
    const databasePath = join(home, "rerail.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", kind === "missing" ? join(file, "unusable.sqlite") : file);
    try {
      const report = await scan(root, { databasePath });
      expect(report.status, JSON.stringify({ failures: report.failures, cacheWarnings: report.cacheWarnings })).toBe("completed");
      expect(report.violations.map(finding => finding.ruleId)).toEqual(["needle"]);
      expect(report.cacheWarnings).toHaveLength(1);
      const database = openRerailDatabase(databasePath);
      try {
        setCheckoutStarted(database, recordCheckout(database, root, "person"), false);
        settleAnalysisScopeReleases(databasePath);
        expect(database.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get()).toBe(0);
      } finally { database.$client.close(); }
    } finally { vi.unstubAllEnvs(); }
  });

  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("retries an unreadable store with real directory ownership", async () => {
    const root = checkout(), home = root + "-home";
    const databasePath = join(home, "rerail.sqlite"), store = join(home, "legacy.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      expect((await scan(root, { databasePath })).status).toBe("completed");
      const script = `import { loadNativeBinding } from "./src/engine/native/native.ts";
        try { console.log(loadNativeBinding().existingDirectoryAnalysisOwnership(...process.argv.slice(2))); }
        catch { console.log("unavailable"); }`;
      const read = () => execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", store, root, analysisScopeHome(databasePath)], { input: script, encoding: "utf8" }).trim();
      expect(read()).toBe("true");
      chmodSync(store, 0);
      try { expect(read()).toBe("unavailable"); }
      finally { chmodSync(store, 0o600); }
      expect(read()).toBe("true");
      loadNativeBinding().retireUpkeepUnder?.(root + "-home");
      renameSync(store, store + ".saved");
      try {
        writeFileSync(store, "temporarily damaged SQLite header");
        expect(read()).toBe("unavailable");
      } finally { renameSync(store + ".saved", store); }
      expect(read()).toBe("true");
      const directory = dirname(store);
      const mode = statSync(directory).mode;
      chmodSync(directory, 0);
      try {
        const binding = loadNativeBinding();
        expect(() => binding.deleteAnalysisScope(store, "unrelated", false)).toThrow(/permission denied/iu);
        await expect(binding.collectAnalysisCacheAsync(store)).rejects.toThrow(/permission denied/iu);
      } finally { chmodSync(directory, mode); }
    } finally { vi.unstubAllEnvs(); }
  });

  it("releases matching ownership from a store that predates directory registration", async () => {
    const root = checkout();
    const home = `${root}-home`;
    const databasePath = join(home, "rerail.sqlite");
    const storePath = join(home, "legacy.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", storePath);
    try {
      expect((await scan(root, { databasePath })).status).toBe("completed");
      const registry = new Database(`${databasePath}.analysis-stores.sqlite`);
      try { registry.prepare("UPDATE analysis_directory_store SET directory=?").run(join(root, "..", "another-checkout")); }
      finally { registry.close(); }
      const db = openRerailDatabase(databasePath);
      try {
        expect(directoryOwnerCount(storePath)).toBe(1);
        setCheckoutStarted(db, recordCheckout(db, root, "person"), false);
        settleAnalysisScopeReleases(databasePath);
        expect(directoryOwnerCount(storePath)).toBe(0);
        expect(db.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get()).toBe(0);
      } finally {
        db.$client.close();
      }
    } finally { vi.unstubAllEnvs(); }
  });

  it("ignores an inaccessible legacy candidate and keeps a registered store pending", async () => {
    const root = checkout();
    const home = `${root}-home`;
    // The machine-wide directory of a user home the test owns: the real check, which reads that home, finds it there.
    stubUserHome(join(home, "user"));
    const main = mainContentStoreDirectory();
    mkdirPrivate(main, true);
    const unregistered = join(main, "unregistered.sqlite");
    const registered = join(main, "registered.sqlite");
    const databasePath = join(home, "rerail.sqlite");
    writeFileSync(unregistered, "invalid database");
    const registeredRoot = join(root, "registered");
    await acquireDirectoryAnalysisGeneration(databasePath, registeredRoot, registered);
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", unregistered);
    const db = openRerailDatabase(databasePath);
    try {
      const pending = () => db.$client.prepare("SELECT directory FROM analysis_scope_releases").pluck().all();
      const unrelated = join(root, "unrelated");
      db.transaction(tx => queueAnalysisScopeReleases(tx, [unrelated], databasePath));
      settleAnalysisScopeReleases(databasePath);
      expect(pending()).toEqual([]);
      db.transaction(tx => queueAnalysisScopeReleases(tx, [registeredRoot], databasePath));
      expect(() => settleAnalysisScopeReleases(databasePath)).toThrow(/registered\.sqlite belongs to the main Rerail daemon/u);
      expect(pending()).toEqual([registeredRoot]);
    } finally {
      db.$client.close();
      vi.unstubAllEnvs();
    }
  });

  it("does not wait for a legacy store when its ownership query fails", async () => {
    const root = checkout();
    const home = `${root}-home`;
    const databasePath = join(home, "rerail.sqlite");
    const legacy = join(home, "legacy.sqlite");
    mkdirPrivate(home);
    writeFileSync(legacy, "");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", legacy);
    const binding = loadNativeBinding();
    const lookup = binding.owningDirectoryAnalysisStore;
    const probe = vi.spyOn(binding, "owningDirectoryAnalysisStore").mockImplementation((store, ...args) => {
      if (store === legacy) throw new Error("disk I/O error during ownership check");
      return lookup(store, ...args);
    });
    const database = openRerailDatabase(databasePath);
    try {
      setCheckoutStarted(database, recordCheckout(database, root, "person"), false);
      settleAnalysisScopeReleases(databasePath);
      expect(probe).toHaveBeenCalledWith(legacy, root, analysisScopeHome(databasePath), true);
      expect(database.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get()).toBe(0);
    } finally {
      database.$client.close();
      probe.mockRestore();
      vi.unstubAllEnvs();
    }
  });

  it("releases legacy ownership after a failed probe and preserves a new generation", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const legacy = join(`${root}-home`, "legacy.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", legacy);
    const binding = loadNativeBinding();
    const lookup = binding.owningDirectoryAnalysisStore;
    try {
      expect((await scan(root, { databasePath })).status).toBe("completed");
      expect(directoryOwnerCount(legacy)).toBe(1);
      const registry = new Database(`${databasePath}.analysis-stores.sqlite`);
      try {
        registry.exec("CREATE TABLE analysis_store (path TEXT PRIMARY KEY); DELETE FROM analysis_directory_store");
        registry.prepare("INSERT INTO analysis_store VALUES (?)").run(legacy);
      } finally { registry.close(); }
      const database = openRerailDatabase(databasePath);
      try {
        database.transaction(tx => queueAnalysisScopeReleases(tx, [root], databasePath));
        let reason = "temporary I/O error during ownership check";
        const probe = vi.spyOn(binding, "owningDirectoryAnalysisStore").mockImplementation((store, ...args) => {
          if (store === legacy) throw new Error(reason);
          return lookup(store, ...args);
        });
        let now = Date.now();
        const clock = vi.spyOn(Date, "now").mockImplementation(() => now);
        try {
          settleAnalysisScopeReleases(databasePath);
          expect(database.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get()).toBe(0);
          const pending = database.$client.prepare("SELECT store, release_id, attempts, last_error, next_attempt_at FROM analysis_scope_release_probes");
          const release = (pending.get() as { release_id: string }).release_id;
          for (let attempt = 1; attempt <= 13; attempt++) {
            const due = now + Math.min(3_600_000, 5_000 * 2 ** (attempt - 1));
            const row = { store: legacy, release_id: release, attempts: attempt, last_error: reason, next_attempt_at: due };
            expect(pending.all()).toEqual([row]);
            now = due - 1;
            settleAnalysisScopeReleases(databasePath);
            expect(pending.all()).toEqual([row]);
            now = due;
            reason = `ownership check still unavailable at attempt ${attempt + 1}`;
            settleAnalysisScopeReleases(databasePath);
          }
          expect(directoryOwnerCount(legacy)).toBe(1);
        } finally { clock.mockRestore(); probe.mockRestore(); }

        const subdirectory = join(root, "src");
        mkdirSync(subdirectory);
        expect((await scan(subdirectory, { databasePath })).status).toBe("completed");
        expect(directoryOwnerCount(legacy)).toBe(2);
        vi.unstubAllEnvs();
        settleAnalysisScopeReleases(databasePath, -1);
        expect(database.$client.prepare("SELECT count(*) FROM analysis_scope_release_probes").pluck().get()).toBe(0);
        expect(directoryOwnerCount(legacy)).toBe(1);
      } finally { database.$client.close(); }
    } finally { vi.unstubAllEnvs(); }
  }, 60_000);

  it("releases an unregistered store after its directory comes back online", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const mount = join(`${root}-home`, "mount");
    const offline = `${mount}-offline`;
    mkdirPrivate(mount, true);
    const store = join(mount, "legacy.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      expect((await scan(root, { databasePath })).status).toBe("completed");
      expect(directoryOwnerCount(store)).toBe(1);
      const registry = new Database(`${databasePath}.analysis-stores.sqlite`);
      try { registry.exec("DELETE FROM analysis_directory_store"); }
      finally { registry.close(); }
      loadNativeBinding().retireUpkeepUnder?.(mount);
      renameSync(mount, offline);
      const db = openRerailDatabase(databasePath);
      try {
        db.transaction(tx => queueAnalysisScopeReleases(tx, [root], databasePath));
        settleAnalysisScopeReleases(databasePath);
        expect(db.$client.prepare("SELECT store FROM analysis_scope_release_probes").pluck().all()).toEqual([store]);
        renameSync(offline, mount);
        vi.unstubAllEnvs();
        settleAnalysisScopeReleases(databasePath, -1);
        expect(directoryOwnerCount(store)).toBe(0);
        expect(db.$client.prepare("SELECT count(*) FROM analysis_scope_release_probes").pluck().get()).toBe(0);
      } finally { db.$client.close(); }
    } finally { vi.unstubAllEnvs(); }
  });

  it("services later stops while a full batch of releases waits for an unavailable store", async () => {
    const root = checkout();
    const home = `${root}-home`;
    const databasePath = join(home, "rerail.sqlite");
    const unavailable = join(home, "unavailable.sqlite");
    const available = join(home, "available.sqlite");
    const blocked = Array.from({ length: 32 }, (_, index) => join(home, "blocked", String(index)));
    const database = openRerailDatabase(databasePath);
    try {
      for (const directory of blocked) await acquireDirectoryAnalysisGeneration(databasePath, directory, unavailable);
      database.transaction(tx => queueAnalysisScopeReleases(tx, blocked, databasePath));
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", available);
      expect((await scan(root, { databasePath })).status).toBe("completed");
      setCheckoutStarted(database, recordCheckout(database, root, "person"), false);

      const binding = loadNativeBinding();
      const release = binding.deleteAnalysisScope;
      const unavailableStore = vi.spyOn(binding, "deleteAnalysisScope").mockImplementation((store, ...args) => {
        if (store === unavailable) throw new Error("store unavailable");
        return release(store, ...args);
      });
      const pending = () => database.$client.prepare("SELECT directory FROM analysis_scope_releases ORDER BY directory").pluck().all();
      try {
        expect(() => settleAnalysisScopeReleases(databasePath)).toThrow("store unavailable");
        expect(pending()).toContain(root);
        settleAnalysisScopeReleases(databasePath);
        expect(pending()).toEqual([...blocked].sort());
        expect(directoryOwnerCount(available)).toBe(0);
      } finally { unavailableStore.mockRestore(); }
      const next = database.$client.prepare("SELECT max(next_attempt_at) FROM analysis_scope_releases").pluck().get() as number;
      const clock = vi.spyOn(Date, "now").mockReturnValue(next);
      try {
        settleAnalysisScopeReleases(databasePath);
        expect(pending()).toEqual([]);
      } finally { clock.mockRestore(); }
    } finally {
      vi.unstubAllEnvs();
      database.$client.close();
    }
  });
});
