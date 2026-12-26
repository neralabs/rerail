/**
 * The headless scan (`rerail scan`, src/cli/headless-scan.ts): named scans' scopes and routes, the content stores that
 * hold them, their collection and retirement, and a cache that fails. One of the files that share the scan's cases with
 * test/cli/headless-scan.test.ts, so that CI's shards run them side by side; what they build together is in
 * ./support/headless-scan.ts.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import Database from "better-sqlite3";
import * as fs from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { describeScan, type ScanReport } from "../../../src/cli/headless-scan.js";
import {
  acquireNamedAnalysisRun, analysisScopeHome, collectAnalysisCaches, deleteNamedAnalysisScope,
  finishNamedAnalysisRegistration, listAnalysisStores, loadNativeBinding, openRerailDatabase,
  queueAnalysisScopeReleases, RERAIL_DATABASE_FILE, retireAnalysisStore, scanContentStore, settleAnalysisScopeReleases,
} from "../../../src/engine/index.js";
import { stopRerail } from "../../../src/runtime/index.js";
import { queryContentStore } from "../../support/engine/content-store-query.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import {
  checkout, directoryOwnerCount, git, mkdirPrivate, needle, scan, useScanSuite, writeRule,
} from "./support/headless-scan.js";

useScanSuite();

function storeRetirementFixture(home: string, control: string) {
  const cli = (store: string, ...args: string[]) => {
    const p = spawnSync(process.execPath, ["--import", "tsx", "src/cli/cli.ts", "--rerail-managed-child", ...args], {
      env: { ...process.env, RERAIL_HOME: home, RERAIL_CONTENT_STORE_PATH: store }, encoding: "utf8",
    });
    expect(p.status, p.stderr || p.stdout).toBe(0);
    return p.stdout;
  };
  const publish = (store: string, repo: string, ...extra: string[]) => {
    const report: ScanReport = JSON.parse(cli(store, "scan", "--repo", repo, "--no-send", "--json", ...extra));
    expect(report.status, JSON.stringify(report.failures)).toBe("completed");
    expect(report.cacheWarnings).toBeUndefined();
  };
  const stop = (root: string) => {
    const db = openRerailDatabase(control);
    try { db.transaction(tx => queueAnalysisScopeReleases(tx, [root], control)); } finally { db.$client.close(); }
  };
  return { cli, publish, stop };
}

describe("headless rerail scan", () => {
  it("resolves a revision before creating its store or registering its named scope", async () => {
    const root = checkout(), home = root + "-home", databasePath = join(home, RERAIL_DATABASE_FILE);
    const first = join(home, "unused.sqlite"), second = join(home, "used.sqlite");
    try {
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", first);
      for (const name of ["review", "bad-2", "bad-3"]) {
        await expect(scan(root, { revision: "missing-revision", analysisScope: name, databasePath })).rejects.toThrow(/missing-revision/u);
      }
      expect(existsSync(first)).toBe(false);
      expect(existsSync(databasePath + ".analysis-stores.sqlite")).toBe(false);
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", second);
      expect((await scan(root, { revision: "HEAD", analysisScope: "review", databasePath })).cache.publication).toBe("published");
      const removed = spawnSync(process.execPath, ["--import", "tsx", "src/cli/cli.ts", "--rerail-managed-child", "scope", "delete", "review"], {
        env: { ...process.env, RERAIL_HOME: home, RERAIL_CONTENT_STORE_PATH: first }, encoding: "utf8",
      });
      expect(removed.status, removed.stderr).toBe(0);
      expect(removed.stdout).toContain(second);
      expect(existsSync(first)).toBe(false);
    } finally { vi.unstubAllEnvs(); }
  }, 30_000);

  it("retires failed named routes while preserving concurrent acquisitions with the same scan ID", async () => {
    const root = checkout(), home = root + "-home", database = join(home, RERAIL_DATABASE_FILE);
    mkdirPrivate(home);
    const first = join(home, "first.sqlite"), second = join(home, "second.sqlite"), name = "review";
    const invalid = join(home, "invalid.rerail");
    writeFileSync(invalid, ".policy broken syntax");
    try {
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", first);
      expect((await scan(root, { revision: "HEAD", analysisScope: name, databasePath: database, rr: [invalid] })).cache.publication).toBe("aborted");
      const registry = database + ".analysis-stores.sqlite";
      expect(queryContentStore(registry, "SELECT path FROM analysis_named_store")).toEqual([]);
      expect(queryContentStore(registry, "SELECT path FROM analysis_named_acquisition")).toEqual([]);
      const aborted = acquireNamedAnalysisRun(database, name, first, "same");
      const active = acquireNamedAnalysisRun(database, name, first, "same");
      const published = acquireNamedAnalysisRun(database, name, second, "same");
      for (const run of [aborted, active, published]) run.selectSource(root);
      aborted.finish(false);
      finishNamedAnalysisRegistration(database, name, "same", aborted);
      published.finish(true);
      finishNamedAnalysisRegistration(database, name, "same", published);
      await expect(deleteNamedAnalysisScope(database, name)).rejects.toThrow(/multiple stores/u);
      // A release that would revoke a running scan fails and is retried after it (decision 0494): the aborted
      // acquisition is retired, the concurrent one with the same scan ID runs on and publishes.
      await expect(deleteNamedAnalysisScope(database, name, first)).rejects.toThrow(/analysis scope in use/u);
      active.finish(true);
      expect(active.publication).toBe("published");
      finishNamedAnalysisRegistration(database, name, "same", active);
      expect(await deleteNamedAnalysisScope(database, name, first)).toEqual({ store: first, hadMembers: true });
      expect(await deleteNamedAnalysisScope(database, name)).toEqual({ store: second, hadMembers: true });
    } finally { vi.unstubAllEnvs(); }
  }, 30_000);

  it("recovers named routes after a process exits between store publication and registry update", async () => {
    const root = checkout(), home = root + "-home", database = join(home, RERAIL_DATABASE_FILE);
    mkdirPrivate(home);
    const first = join(home, "aborted.sqlite"), second = join(home, "published.sqlite");
    execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-e", `
      const {acquireNamedAnalysisRun} = await import(process.argv[1]);
      const [root, database, first, second] = process.argv.slice(2);
      for (const [path, publish] of [[first,false],[second,true]]) {
        const run = acquireNamedAnalysisRun(database, "review", path, "same");
        run.selectSource(root);
        run.finish(publish);
      }
      process.exit(0);
    `, new URL("../../../src/engine/native/analysis-scope.ts", import.meta.url).href, root, database, first, second]);
    const registry = database + ".analysis-stores.sqlite";
    expect(queryContentStore(registry, "SELECT path FROM analysis_named_acquisition")).toHaveLength(2);
    const away = first + ".away";
    renameSync(first, away);
    try { await expect(deleteNamedAnalysisScope(database, "review")).rejects.toThrow(/multiple stores/u); }
    finally { renameSync(away, first); }
    expect(await deleteNamedAnalysisScope(database, "review")).toEqual({ store: second, hadMembers: true });
    expect(queryContentStore(registry, "SELECT path FROM analysis_named_acquisition")).toEqual([]);
    expect(queryContentStore(registry, "SELECT path FROM analysis_named_store")).toEqual([]);
  }, 30_000);

  it("recovers pre-upgrade named routes only after the original store can rule out a pending writer", async () => {
    const root = checkout(), home = root + "-home", database = join(home, RERAIL_DATABASE_FILE);
    mkdirPrivate(home);
    const first = join(home, "aborted.sqlite"), second = join(home, "published.sqlite");
    const binding = loadNativeBinding();
    const pending = new binding.AnalysisScopeRun(first, "review", false, "old", 0);
    const published = new binding.AnalysisScopeRun(second, "review", false, "old", 0);
    published.selectSource(root);
    published.finish(true);
    const index = new Database(database + ".analysis-stores.sqlite");
    try {
      index.exec("CREATE TABLE analysis_named_store(name TEXT NOT NULL,path TEXT NOT NULL,identity TEXT NOT NULL,PRIMARY KEY(name,path,identity)) STRICT");
      const record = index.prepare("INSERT INTO analysis_named_store VALUES ('review',?,?)");
      record.run(first, pending.storeIdentity);
      record.run(second, published.storeIdentity);
    } finally { index.close(); }
    try { await expect(deleteNamedAnalysisScope(database, "review")).rejects.toThrow(/multiple stores/u); }
    finally { pending.finish(false); }
    binding.retireUpkeepUnder?.(home);
    const away = first + ".away";
    renameSync(first, away);
    try { await expect(deleteNamedAnalysisScope(database, "review")).rejects.toThrow(/multiple stores/u); }
    finally { renameSync(away, first); }
    expect(await deleteNamedAnalysisScope(database, "review")).toEqual({ store: second, hadMembers: true });
    expect(queryContentStore(database + ".analysis-stores.sqlite", "SELECT name FROM analysis_named_store")).toEqual([]);
  }, 30_000);

  it("removes the route and staging rows of a process killed before it can finish its named scan", async () => {
    const root = checkout(), home = root + "-home", database = join(home, RERAIL_DATABASE_FILE);
    mkdirPrivate(home);
    const store = join(home, "interrupted.sqlite");
    const child = spawnSync(process.execPath, ["--import", "tsx", "--input-type=module", "-e", `
      const {acquireNamedAnalysisRun} = await import(process.argv[1]);
      const run = acquireNamedAnalysisRun(process.argv[2], "interrupted", process.argv[3], "one");
      run.selectSource(process.argv[4]);
      process.kill(process.pid, "SIGKILL");
    `, new URL("../../../src/engine/native/analysis-scope.ts", import.meta.url).href, database, store, root]);
    expect(child.error).toBeUndefined();
    const registry = database + ".analysis-stores.sqlite";
    // What the killed run leaves of its hold on the scope: its lease beside the store, unlocked (decision 0494: a
    // run's start writes nothing to the store), which whoever finds it removes.
    const leases = () => fs.readdirSync(store + ".scopes").filter(name => /^\d+$/u.test(name));
    expect(leases()).toHaveLength(1);
    expect(queryContentStore(registry, "SELECT name FROM analysis_named_acquisition")).toEqual([{ name: "interrupted" }]);
    await collectAnalysisCaches(database);
    expect(leases()).toEqual([]);
    expect(queryContentStore(registry, "SELECT name FROM analysis_named_acquisition")).toEqual([]);
  }, 30_000);

  it("keeps a Git snapshot owned by two scopes after one is deleted", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const storePath = join(`${root}-home`, "scope-test.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", storePath);
    try {
      for (const analysisScope of ["review", "release"]) {
        const report = await scan(root, { revision: "HEAD", analysisScope, databasePath });
        expect(report.status, JSON.stringify(report.failures)).toBe("completed");
        expect(report.analysisScope).toEqual({ kind: "named", name: analysisScope });
      }
      const subdirectory = join(root, "subdirectory");
      mkdirSync(subdirectory);
      const local = await scan(subdirectory, { databasePath });
      expect(local.analysisScope).toEqual({ kind: "directory", path: "subdirectory" });
      const owners = () => queryContentStore<{ scope: string; snapshot_id: number }>(storePath,
        "SELECT scope, snapshot_id FROM analysis_scope_snapshot UNION SELECT scope, snapshot_id FROM analysis_scope_workspace_snapshot ORDER BY scope");
      expect(owners().map(owner => owner.scope)).toEqual([`cwd:${analysisScopeHome(databasePath)}:${subdirectory}`, "named:release", "named:review"]);
      stopRerail(root, { lane: "terminal", say: () => undefined }, { databasePath });
      const both = owners();
      expect(both.map(owner => owner.scope)).toEqual(["named:release", "named:review"]);
      expect(both[0]?.snapshot_id).toBe(both[1]?.snapshot_id);
      loadNativeBinding().deleteAnalysisScope(storePath, "review", false);
      expect(owners()).toEqual([both[0]]);
      loadNativeBinding().deleteAnalysisScope(storePath, "release", false);
      expect(owners()).toEqual([]);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("returns collection failures in the report and preserves scan findings", async () => {
    const root = checkout();
    const failure = vi.spyOn(loadNativeBinding(), "collectAnalysisCacheAsync").mockRejectedValueOnce(new Error("collector unavailable"));
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "collection" });
      expect(report.status).toBe("completed");
      expect(report.violations.map(row => row.path)).toEqual(["a.py"]);
      expect(report.cacheWarnings).toContain("Analysis cache collection failed: collector unavailable");
      expect(report.cache).toEqual({ publication: "published", collection: "failed" });
      expect(describeScan(report)).toContain("Analysis cache collection failed");
      expect(describeScan(report)).not.toMatch(/not retained|could not be published/u);
    } finally {
      failure.mockRestore();
    }
  });

  it("reports the directory owner using the spelling stored in the checkout", async () => {
    const root = checkout(), actual = join(root, "Package");
    mkdirSync(actual);
    const alias = join(dirname(root), basename(root).toUpperCase(), "PACKAGE");
    if (!existsSync(alias)) await expect(scan(root, { repo: alias })).rejects.toThrow();
    const report = await scan(root, { repo: existsSync(alias) ? alias : actual });
    expect(report.analysisScope).toEqual({ kind: "directory", path: "Package" });
    expect(report.cache.publication).toBe("published");
  });

  it("reports unavailable run history while returning findings from independent policies", async () => {
    const root = checkout(), home = root + "-home", mount = join(home, "mounted"), store = join(mount, "store.sqlite");
    mkdirPrivate(mount, true);
    const current = join(home, "current.rerail"), history = join(home, "history.rerail");
    writeFileSync(current, '#include "git.rerail"\n.policy "current" revision 1\n.violation Current(at: span) "current"\nCurrent(@place("a.py",1)) :- git_root_repo(_).\n');
    writeFileSync(history, '#include "analysis.rerail"\n.policy "history" revision 1\n.violation Seen(at: span) "known"\nSeen(@place("a.py",1)) :- analysis_named_scope("release",s), analysis_scope_run(s,_).\n');
    const read = () => scan(root, { revision: "HEAD", analysisScope: "lookup", rr: [history, current] });
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      expect((await read()).violations.map(row => row.message)).toEqual(["current"]);
      await scan(root, { revision: "HEAD", analysisScope: "release", rr: [current] });
      expect((await read()).violations.map(row => row.message).sort()).toEqual(["current", "known"]);
      loadNativeBinding().retireUpkeepUnder?.(mount);
      const saved = join(home, "saved");
      renameSync(mount, saved);
      writeFileSync(mount, "offline");
      const offline = await read();
      expect(offline.status).toBe("failed");
      expect(offline.failures.map(row => row.message).join(" ")).toMatch(/history requires a readable content store/u);
      expect(offline.violations.map(row => row.message)).toEqual(["current"]);
      rmSync(mount);
      renameSync(saved, mount);
      expect((await read()).violations.map(row => row.message).sort()).toEqual(["current", "known"]);
    } finally { vi.unstubAllEnvs(); }
  });

  it("collects a named-only custom store after restart and deletion of its last scope", async () => {
    const root = checkout(), home = root + "-home", store = join(home, "custom.sqlite"), databasePath = join(home, "rerail.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      const report = await scan(root, { databasePath, revision: "HEAD", analysisScope: "review" });
      expect(report.cache.publication).toBe("published");
    } finally { vi.unstubAllEnvs(); }
    const childEnv = { ...process.env };
    delete childEnv.RERAIL_CONTENT_STORE_PATH;
    const collect = () => JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", databasePath], {
      env: childEnv, encoding: "utf8",
      input: `import { collectAnalysisCaches } from "./src/engine/native/analysis-scope.ts";
import { loadNativeBinding } from "./src/engine/native/native.ts";
const binding = loadNativeBinding(), collect = binding.collectAnalysisCacheAsync, visited = [];
binding.collectAnalysisCacheAsync = async (path, identities) => { visited.push(path); await collect(path, identities); };
await collectAnalysisCaches(process.argv[2]);
process.stdout.write(JSON.stringify(visited));`,
    })) as string[];
    expect(collect()).toContain(store);
    loadNativeBinding().deleteAnalysisScope(store, "review", false);
    expect(queryContentStore(store, "SELECT scope FROM analysis_scope_snapshot")).toEqual([]);
    expect(collect()).toContain(store);
  }, 30_000);

  it("leaves a replacement database alone during collection and resumes when its registered store returns", async () => {
    const root = checkout(), home = root + "-home", databasePath = join(home, "rerail.sqlite");
    const mount = join(home, "mounted"), offline = join(home, "offline"), store = join(mount, "content.sqlite");
    mkdirPrivate(mount, true);
    const binding = loadNativeBinding();
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      expect((await scan(root, { databasePath, revision: "HEAD", analysisScope: "review" })).cache.collection).toBe("completed");
      const [id] = queryContentStore<{ id: string }>(store, "SELECT CAST(id AS TEXT) AS id FROM store_identity");
      binding.retireUpkeepUnder?.(mount);
      renameSync(mount, offline);
      await expect(binding.collectAnalysisCacheAsync(store, [id!.id])).rejects.toThrow();
      expect(existsSync(mount)).toBe(false);
      mkdirPrivate(mount);
      const unrelated = new Database(store);
      unrelated.exec("CREATE TABLE unrelated(value TEXT)");
      unrelated.close();
      chmodSync(store, 0o644);
      const content = readFileSync(store), mode = statSync(store).mode;
      await expect(collectAnalysisCaches(databasePath)).rejects.toThrow();
      await expect(binding.collectAnalysisCacheAsync(store)).rejects.toThrow(/existing analysis store/u);
      expect(readFileSync(store)).toEqual(content);
      expect(statSync(store).mode).toBe(mode);
      renameSync(store, join(mount, "unrelated.sqlite"));
      await binding.prepareAnalysisStoreAsync(store);
      await expect(collectAnalysisCaches(databasePath)).rejects.toThrow(/identity changed/u);
      binding.retireUpkeepUnder?.(mount);
      renameSync(mount, join(home, "replacement"));
      renameSync(offline, mount);
      await collectAnalysisCaches(databasePath);
      expect(queryContentStore(store, "SELECT scan_id FROM analysis_scope_run")).toHaveLength(1);
    } finally { vi.unstubAllEnvs(); }
  });

  it("routes named scope deletion across override changes and requires a store for duplicate names", async () => {
    const root = checkout(), home = root + "-home", databasePath = join(home, RERAIL_DATABASE_FILE);
    const mount = join(home, "mounted"), offline = join(home, "offline");
    mkdirPrivate(mount, true);
    const original = join(mount, "first.sqlite"), second = join(home, "second.sqlite"), unrelated = join(home, "unused.sqlite");
    const members = (store: string) => queryContentStore(store, "SELECT scan_id FROM analysis_scope_run WHERE scope='named:review'");
    // In this process, as `rerail scope delete review [--store <file>]` runs it: five CLI processes, each compiling the CLI
    // through tsx, took the case past its limit on Windows (45 s). The CLI's own words are its other case's (`named-owner`).
    const remove = async (store?: string): Promise<{ store?: string; hadMembers?: boolean; error?: string }> => {
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", unrelated);
      try { return await deleteNamedAnalysisScope(databasePath, "review", store); }
      catch (error) { return { error: String(error) }; }
      finally { vi.unstubAllEnvs(); }
    };
    for (const store of [original, second]) {
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
      try { expect((await scan(root, { databasePath, revision: "HEAD", analysisScope: "review" })).cache.publication).toBe("published"); }
      finally { vi.unstubAllEnvs(); }
    }
    const ambiguous = await remove();
    expect(ambiguous.error).toContain("--store");
    for (const store of [original, second]) {
      expect(ambiguous.error).toContain(store);
      expect(members(store)).toHaveLength(1);
    }
    const selected = await remove(second);
    expect(selected.error).toBeUndefined();
    expect(selected.store).toContain(second);
    expect(members(original)).toHaveLength(1);
    expect(members(second)).toEqual([]);
    loadNativeBinding().retireUpkeepUnder?.(mount);
    renameSync(mount, offline);
    const missing = await remove();
    expect(missing.error).toContain(original);
    expect(existsSync(mount)).toBe(false);
    renameSync(offline, mount);
    const routed = await remove();
    expect(routed.error).toBeUndefined();
    expect(routed.store).toContain(original);
    expect(members(original)).toEqual([]);
    const repeated = await remove(original);
    expect(repeated.error).toBeUndefined();
    expect(repeated.hadMembers).toBe(false);
    expect(existsSync(unrelated)).toBe(false);
  }, 30_000);

  // Decision 0547: a release of a scope a scan holds fails until the scan has finished; retried, it removes the run.
  it("refuses a release between evaluation and publication, and the retried release removes the published run", async () => {
    const root = checkout(), home = root + "-home", databasePath = join(home, "rerail.sqlite"), store = join(home, "scope.sqlite");
    const engine = loadNativeBinding(), prototype = engine.AnalysisScopeRun.prototype, finish = prototype.finish;
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    const stop = vi.spyOn(prototype, "finish").mockImplementationOnce(function(this: InstanceType<typeof engine.AnalysisScopeRun>, success) {
      expect(() => engine.deleteAnalysisScope(store, "release-during-scan", false)).toThrow(/analysis scope in use/u);
      return finish.call(this, success);
    });
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "release-during-scan", databasePath });
      expect(report.status).toBe("completed");
      expect(report.violations.map(v => v.path)).toEqual(["a.py"]);
      expect(report.cache).toEqual({ publication: "published", collection: "completed" });
      engine.deleteAnalysisScope(store, "release-during-scan", false);
      expect(queryContentStore(store, "SELECT scope FROM analysis_scope_run")).toEqual([]);
      expect(queryContentStore(store, "SELECT scope FROM analysis_scope_manifest")).toEqual([]);
    } finally { stop.mockRestore(); vi.unstubAllEnvs(); }
  }, 30_000);

  it("exposes legacy directory and named owners without completed runs and retracts deleted owners", async () => {
    const root = checkout(), home = root + "-home", store = join(home, "owners.sqlite");
    const engine = loadNativeBinding();
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      for (const report of [await scan(root), await scan(root, { revision: "HEAD", analysisScope: "legacy" })]) {
        expect(report.cache.publication).toBe("published");
      }
      // Older stores retained snapshot and manifest memberships before recording run history.
      const removed = execFileSync(process.execPath, ["--input-type=module", "-e", `
        import Database from "better-sqlite3";
        const db = new Database(process.argv[1], { fileMustExist: true });
        try { console.log(db.prepare("DELETE FROM analysis_scope_run").run().changes); }
        finally { db.close(); }
      `, "--", store], { encoding: "utf8" });
      expect(Number(removed)).toBe(2);
      expect(queryContentStore(store, "SELECT scope FROM analysis_history_scope")).toEqual([]);
      const view = new engine.GitRevisionSource(root, "HEAD", "pending-only");
      const query = join(home, "owners.rerail");
      writeFileSync(query, `#include "analysis.rerail"
.policy "owners" revision 1
.violation Seen(at: span, value: symbol) "{value}"
Seen(@place("git",1), path) :- analysis_directory_scope(path,_).
Seen(@place("git",1), name) :- analysis_named_scope(name,_).
Seen(@place("git",1), "unexpected run") :- analysis_scope_run(_,_).
`);
      const pending = new engine.AnalysisScopeRun(store, "pending-only", false, "unpublished", 0);
      const read = async () => {
        const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [query], root, store, output: "" }, pending, view));
        expect(report.error).toBeUndefined();
        return (report.diagnostics as { message: string }[]).map(row => row.message).sort();
      };
      try {
        expect(await read()).toEqual([root, "legacy"].sort());
        engine.deleteAnalysisScope(store, "legacy", false);
        expect(await read()).toEqual([root]);
      } finally { pending.finish(false); }
    } finally { vi.unstubAllEnvs(); }
  }, 30_000);

  it("joins published scan IDs to their actual directory, commit, tree and retained snapshot", async () => {
    const root = checkout(), home = root + "-home", store = join(home, "runs.sqlite"), databasePath = join(home, "rerail.sqlite");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      const engine = loadNativeBinding(), head = git(root, "rev-parse", "HEAD"), tree = git(root, "rev-parse", "HEAD^{tree}");
      const worktree = await scan(root, { databasePath });
      const release = await scan(root, { databasePath, revision: head, analysisScope: "release" });
      const comparison = await scan(root, { databasePath, revision: head, analysisScope: "comparison" });
      for (const report of [worktree, release, comparison]) {
        expect(report.status).toBe("completed");
        expect(report.cacheWarnings).toBeUndefined();
      }
      const view = new engine.GitRevisionSource(root, head, "release"), bareTree = new engine.GitRevisionSource(root, tree, "comparison");
      const producer = join(home, "producer.rerail"), query = join(home, "history.rerail");
      writeFileSync(producer, '#include "git.rerail"\n.policy "source" revision 1\n.violation Seen(at: span, c: symbol) "{c}"\nSeen(@place("git",1), c) :- git_source_commit(_, c).\n');
      const run = new engine.AnalysisScopeRun(store, "release", false, "native", 0);
      const evaluate = (analysis: typeof run, source: typeof view) => engine.scanRrPoliciesAsync({ paths: [producer], root, store, output: "" }, analysis, source);
      expect(JSON.parse(await evaluate(run, view))[0].diagnostics[0].message).toBe(head);
      expect(() => evaluate(run, bareTree)).toThrow(/selected source/u);
      run.finish(true);
      const treeRun = new engine.AnalysisScopeRun(store, "comparison", false, "tree-only", 0);
      await evaluate(treeRun, bareTree);
      treeRun.finish(true);
      const aborted = new engine.AnalysisScopeRun(store, "release", false, "aborted", 0);
      await evaluate(aborted, view);
      aborted.finish(false);
      writeFileSync(query, `#include "analysis.rerail"
#include "git.rerail"
.policy "history" revision 1
.violation Seen(at: span, scan: symbol, field: symbol, value: symbol) "{scan} {field} {value}"
Seen(@place("git",1), id, "scope", name) :- analysis_named_scope(name,s), analysis_scope_run(s,r), analysis_run_scan_id(r,id).
Seen(@place("git",1), id, "directory", path) :- analysis_directory_scope(path,s), analysis_scope_run(s,r), analysis_run_directory(r,path), analysis_run_scan_id(r,id).
Seen(@place("git",1), id, "tree", t) :- analysis_run_tree(r,repo,t), git_root_repo(repo), analysis_run_scan_id(r,id).
Seen(@place("git",1), id, "commit", c) :- analysis_run_commit(r,repo,c), git_root_repo(repo), analysis_run_scan_id(r,id).
Seen(@place("git",1), id, "snapshot", s) :- analysis_run_snapshot(r,s), analysis_run_scan_id(r,id).
`);
      const read = async () => {
        const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [query], root, store, output: "" }, undefined, view));
        expect(report.error).toBeUndefined();
        return (report.diagnostics as { message: string }[]).map(d => d.message);
      };
      const messages = await read();
      const snapshotOf = (id: string) => messages.filter(m => m.startsWith(id + " snapshot ")).map(m => m.slice(id.length + 10));
      expect(snapshotOf(release.scanId), JSON.stringify(messages)).toHaveLength(1);
      expect(snapshotOf(comparison.scanId)).toEqual(snapshotOf(release.scanId));
      expect(snapshotOf(worktree.scanId)).toHaveLength(1);
      const snapshots = messages.filter(m => m.includes(" snapshot "));
      expect(messages.sort()).toEqual([
        worktree.scanId + " directory " + root, release.scanId + " scope release", release.scanId + " tree " + tree,
        release.scanId + " commit " + head, comparison.scanId + " scope comparison", comparison.scanId + " tree " + tree, comparison.scanId + " commit " + head,
        "tree-only scope comparison", "tree-only tree " + tree,
        "native scope release", "native tree " + tree, "native commit " + head, ...snapshots,
      ].sort());
      engine.deleteAnalysisScope(store, "release", false);
      expect((await read()).sort()).toEqual(messages.filter(m => !m.startsWith(release.scanId + " ") && !m.startsWith("native ")).sort());
    } finally { vi.unstubAllEnvs(); }
  }, 30_000);

  it("waits for the original store after a swap and releases both identities that used one path", async () => {
    const root = checkout(), home = root + "-home", databasePath = join(home, "rerail.sqlite");
    const mounted = join(home, "mount"), first = mounted + "-first", second = mounted + "-second";
    const store = join(mounted, "content.sqlite"), binding = loadNativeBinding();
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    const unmount = (destination: string) => {
      binding.retireUpkeepUnder?.(mounted);
      renameSync(mounted, destination);
    };
    const { publish, stop } = storeRetirementFixture(home, databasePath);
    const pending = () => {
      const db = openRerailDatabase(databasePath);
      try { return db.$client.prepare("SELECT count(*) FROM analysis_scope_releases").pluck().get(); }
      finally { db.$client.close(); }
    };
    try {
      publish(store, root);
      expect(directoryOwnerCount(store)).toBe(1);
      unmount(first);
      // A valid replacement with no registration must never acknowledge the first store's stop.
      execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", store], {
        input: 'import { loadNativeBinding } from "./src/engine/index.ts"; await loadNativeBinding().prepareAnalysisStoreAsync(process.argv[2]);',
      });
      stop(root);
      expect(() => settleAnalysisScopeReleases(databasePath, -1)).toThrow(/identity changed/u);
      expect(queryContentStore(store, "SELECT id FROM analysis_scope_release")).toEqual([]);
      expect(pending()).toBe(1);
      publish(store, root);
      unmount(second);
      expect(() => settleAnalysisScopeReleases(databasePath, -1)).toThrow();
      expect(existsSync(mounted)).toBe(false);
      renameSync(first, mounted);
      settleAnalysisScopeReleases(databasePath, -1);
      expect(directoryOwnerCount(store)).toBe(0);
      expect(pending()).toBe(0);
      publish(store, root);
      stop(root); // Both stores now own this directory in the ended generation.
      expect(() => settleAnalysisScopeReleases(databasePath, -1)).toThrow(/identity changed/u);
      expect(directoryOwnerCount(store)).toBe(0);
      expect(pending()).toBe(1);
      unmount(first);
      renameSync(second, mounted);
      expect(directoryOwnerCount(store)).toBe(1);
      settleAnalysisScopeReleases(databasePath, -1);
      expect(directoryOwnerCount(store)).toBe(0);
      expect(pending()).toBe(0);
      const index = new Database(databasePath + ".analysis-stores.sqlite", { readonly: true });
      try {
        expect(index.prepare("SELECT count(*) FROM analysis_directory_store").pluck().get()).toBe(0);
        expect(index.prepare("SELECT path FROM analysis_maintenance_store").pluck().all()).toEqual([store]);
      } finally { index.close(); }
      vi.unstubAllEnvs();
      const collect = vi.spyOn(binding, "collectAnalysisCacheAsync").mockResolvedValue(undefined);
      try {
        await collectAnalysisCaches(databasePath);
        expect(collect.mock.calls.filter(([path]) => path === store)).toHaveLength(1);
      } finally { collect.mockRestore(); }
    } finally { vi.unstubAllEnvs(); }
  }, 120_000);

  it("retires an offline store by identity and delivers directory stops when it returns at a new path", async () => {
    const first = checkout(), second = checkout(), home = first + "-home", control = join(home, "rerail.sqlite");
    const former = join(home, "volume"), moved = join(home, "returned"), filename = "store.sqlite";
    const original = join(former, filename), returned = join(moved, filename);
    const { cli, publish, stop } = storeRetirementFixture(home, control);
    const settle = () => settleAnalysisScopeReleases(control, -1);
    const decisions = () => queryContentStore<{ directory: string; release_id: string }>(control + ".analysis-releases.sqlite",
      "SELECT directory,release_id FROM analysis_retired_release ORDER BY directory");
    const owners = (store: string) => queryContentStore<{ scope: string }>(store,
      "SELECT DISTINCT scope FROM analysis_scope_manifest WHERE scope GLOB 'cwd:*' ORDER BY scope").map(r => r.scope);
    mkdirPrivate(former, true);
    publish(original, first);
    publish(original, second);
    publish(original, first, "--revision", "HEAD", "--analysis-scope", "named-owner");
    const [identity] = cli(original, "scope", "stores").trim().split("\t");
    expect(identity).toBeTruthy();
    expect(owners(original)).toHaveLength(2);
    stop(first);
    renameSync(former, moved);
    expect(cli(original, "scope", "retire-store", identity!)).toContain("Retired 1");
    expect(cli(original, "scope", "retire-store", identity!)).toContain("Retired 0");
    expect(cli(original, "scope", "stores")).toBe("");
    const pending = decisions();
    expect(pending).toHaveLength(1);
    stop(second);
    const earlier = decisions().find(row => row.directory === second)!;
    expect(earlier).toBeDefined();
    stop(second);
    settle();
    expect(decisions()).toHaveLength(2);
    const later = decisions().find(row => row.directory === second)!;
    expect(Number(later.release_id.split(":")[0])).toBeGreaterThan(Number(earlier.release_id.split(":")[0]));
    expect(decisions()).toContainEqual(pending[0]);
    expect(existsSync(former)).toBe(false);

    mkdirPrivate(former);
    writeFileSync(original, "retired volume mount point");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", original);
    const collect = vi.spyOn(loadNativeBinding(), "collectAnalysisCacheAsync").mockResolvedValue(undefined);
    try {
      await collectAnalysisCaches(control);
      expect(collect.mock.calls.map(([file]) => file)).not.toContain(original);
    } finally { collect.mockRestore(); vi.unstubAllEnvs(); }
    rmSync(original);
    publish(original, first);
    const replacement = cli(original, "scope", "stores");
    expect(replacement).not.toContain(identity + "\t");
    expect(owners(original)).toHaveLength(1);
    settle();
    expect(decisions()).toHaveLength(2);
    expect(owners(returned)).toHaveLength(2);
    publish(returned, second);
    expect(decisions()).toEqual([]);
    expect(owners(original)).toHaveLength(1);
    expect(owners(returned)).toHaveLength(1);
    expect(cli(returned, "scope", "stores")).toContain(identity + "\t");
    expect(cli(original, "scope", "delete", "named-owner")).toContain("Released scope");
    expect(queryContentStore(returned, "SELECT scope FROM analysis_scope_manifest WHERE scope='named:named-owner'")).toEqual([]);
  }, 120_000);

  it("resumes a retired store through a named scan after replay fails and a replacement has registered", () => {
    const first = checkout(), survivor = checkout(), home = first + "-home", control = join(home, "rerail.sqlite");
    const former = join(home, "former"), moved = join(home, "moved");
    const oldPath = join(former, "store.sqlite"), newPath = join(moved, "store.sqlite");
    const { publish, stop } = storeRetirementFixture(home, control);
    mkdirPrivate(former, true);
    publish(oldPath, first);
    publish(oldPath, survivor);
    const identity = listAnalysisStores(control)[0]!.identity;
    stop(first);
    renameSync(former, moved);
    mkdirPrivate(former);
    publish(oldPath, first);
    expect(listAnalysisStores(control)).toHaveLength(2);
    expect(retireAnalysisStore(control, identity)).toBe(1);
    expect(listAnalysisStores(control)).toHaveLength(1);
    expect(directoryOwnerCount(oldPath)).toBe(1);

    const engine = loadNativeBinding(), remove = engine.deleteAnalysisScope;
    const crash = vi.spyOn(engine, "deleteAnalysisScope").mockImplementationOnce((...args) => {
      remove(...args);
      throw new Error("interrupted after store delivery");
    });
    try {
      expect(() => acquireNamedAnalysisRun(control, "retry", newPath, "interrupted")).toThrow("interrupted after store delivery");
    } finally { crash.mockRestore(); }
    expect(listAnalysisStores(control)).toHaveLength(1);
    expect(directoryOwnerCount(newPath)).toBe(1);
    expect(queryContentStore(control + ".analysis-releases.sqlite", "SELECT release_id FROM analysis_retired_release")).toHaveLength(1);
    publish(newPath, first, "--revision", "HEAD", "--analysis-scope", "retry");
    expect(queryContentStore(control + ".analysis-releases.sqlite", "SELECT release_id FROM analysis_retired_release")).toEqual([]);
    expect(listAnalysisStores(control).filter(route => route.identity === identity)).toEqual([{ identity, path: newPath }]);
    expect(directoryOwnerCount(newPath)).toBe(1);
    expect(directoryOwnerCount(oldPath)).toBe(1);
    stop(survivor);
    settleAnalysisScopeReleases(control, -1);
    expect(directoryOwnerCount(newPath)).toBe(0);
    expect(directoryOwnerCount(oldPath)).toBe(1);
  }, 120_000);

  it("retires unused store paths without accumulating routing or release rows", () => {
    const repo = checkout(), home = repo + "-home", control = join(home, "rerail.sqlite");
    mkdirPrivate(home);
    for (let i = 0; i < 8; i++) {
      const path = join(home, `store-${i}.sqlite`), scanId = `scan-${i}`;
      const run = acquireNamedAnalysisRun(control, "unused", path, scanId);
      run.finish(false);
      finishNamedAnalysisRegistration(control, "unused", scanId, run);
      const registry = new Database(control + ".analysis-stores.sqlite");
      try {
        registry.exec("CREATE TABLE IF NOT EXISTS analysis_store(path TEXT PRIMARY KEY)");
        registry.prepare("INSERT INTO analysis_store VALUES (?)").run(path);
      } finally { registry.close(); }
      expect(retireAnalysisStore(control, run.storeIdentity)).toBe(1);
      expect(retireAnalysisStore(control, run.storeIdentity)).toBe(0);
    }
    expect(listAnalysisStores(control)).toEqual([]);
    const registry = new Database(control + ".analysis-stores.sqlite", { readonly: true });
    try {
      for (const table of ["analysis_store", "analysis_maintenance_store", "analysis_maintenance_identity",
        "analysis_retired_route", "analysis_retired_directory", "analysis_named_acquisition", "analysis_named_store"]) {
        expect(registry.prepare(`SELECT count(*) FROM ${table}`).pluck().get(), table).toBe(0);
      }
    } finally { registry.close(); }
    expect(queryContentStore(control + ".analysis-releases.sqlite", "SELECT release_id FROM analysis_retired_release")).toEqual([]);
  });

  it("drops all staged ownership when one audit cannot retain its snapshot", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    writeFileSync(join(root, ".rerail/rules/relational.rerail"), `#include "git.rerail"\n.policy "relational" revision 1\n.violation Seen(at: span) "tree"\nSeen(@place("tree", 1)) :- git_source_tree(_, _).\n`);
    const binding = loadNativeBinding();
    const fail = vi.spyOn(binding.CodeRuleDslWorkspace.prototype, "retainAnalysisScopeAsync").mockRejectedValue(new Error("test ownership write failed"));
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "atomic", databasePath });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.map(finding => finding.ruleId).sort()).toEqual(["needle", "relational"]);
      expect(report.cacheWarnings).toEqual(["test ownership write failed"]);
      expect(report.cache.publication).toBe("unavailable");
      expect(describeScan(report)).toContain("Cache results could not be published");
      const store = scanContentStore(databasePath);
      expect(queryContentStore(store, "SELECT scope FROM analysis_scope_manifest WHERE scope = 'named:atomic' OR scope GLOB 'pending:*'")).toEqual([]);
      expect(queryContentStore(store, "SELECT scope FROM analysis_scope_snapshot WHERE scope = 'named:atomic'")).toEqual([]);
    } finally { fail.mockRestore(); }
  });

  it("reports findings from the selected tree when its durable cache cannot open", async () => {
    const root = checkout();
    const storePath = join(root, "unreadable.sqlite");
    const invalid = "this is not a database";
    writeFileSync(storePath, invalid);
    writeFileSync(join(root, "a.py"), "x = f(NEEDLE)\n");
    git(root, "add", "a.py");
    git(root, "commit", "-qm", "committed call");
    writeFileSync(join(root, "a.py"), "# no call or violation in the checkout\n");
    const policy = join(root, ".rerail/rules/call.rerail");
    writeFileSync(policy, `#include "core.rerail"\n.policy "find-call" revision 1\n.language python\n.violation Call(at: node) "call"\nCall(n) :- kind(n, "call").\n`);
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", storePath);
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "fallback" });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.map(finding => finding.ruleId).sort()).toEqual(["find-call", "needle"]);
      expect(report.cacheWarnings).toEqual([expect.stringMatching(/file is not a database/u)]);
      expect(readFileSync(storePath, "utf8")).toBe(invalid);
    } finally { vi.unstubAllEnvs(); }
  });

  it("retries a cache failure during Git attachment against the pinned tree", async () => {
    const root = checkout();
    const broken = join(`${root}-home`, "broken.sqlite");
    mkdirPrivate(`${root}-home`, true);
    writeFileSync(broken, "this is not a database");
    writeFileSync(join(root, "a.py"), "# changed after the commit\n");
    const prototype = loadNativeBinding().CodeRuleDslWorkspace.prototype;
    const attach = prototype.enableRevisionStorageAsync;
    const observed: unknown[] = [];
    const failure = vi.spyOn(prototype, "enableRevisionStorageAsync").mockImplementation(function (
      this: typeof prototype, source, store, secrets, analysis,
    ) {
      observed.push(source);
      if (store === ":memory:") return attach.call(this, source, store, secrets, analysis);
      expect(analysis).toBeDefined();
      // The injected store fails to open. The real run's owner belongs to the original store.
      return attach.call(this, source, broken, secrets);
    });
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "attach" });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.map(finding => finding.path)).toEqual(["a.py"]);
      expect(report.cacheWarnings).toEqual([expect.stringMatching(/file is not a database/u)]);
      expect(observed.length).toBeGreaterThanOrEqual(2);
      expect(observed.every(source => source === observed[0])).toBe(true);
    } finally { failure.mockRestore(); }
  });

  it("preserves a source error after acquisition even if cache cleanup also fails", async () => {
    const root = checkout();
    const binding = loadNativeBinding(), prototype = binding.AnalysisScopeRun.prototype;
    const configure = vi.spyOn(binding.GitRevisionSource.prototype, "setSourceLanguages").mockImplementationOnce(() => {
      throw new Error("source configuration failed");
    });
    const finish = vi.spyOn(prototype, "finish").mockImplementationOnce(() => {
      throw new Error("cache cleanup failed");
    });
    try {
      await expect(scan(root, { revision: "HEAD", analysisScope: "error" })).rejects.toThrow("source configuration failed");
      expect(finish).toHaveBeenCalledWith(false);
    } finally { configure.mockRestore(); finish.mockRestore(); }
  });

  // Replacing an open SQLite store's directory out from under a live AnalysisScopeRun requires POSIX rename-while-open semantics.
  it.skipIf(process.platform === "win32")("retries relational evaluation in memory when its selected cache fails", async () => {
    const root = checkout();
    const home = `${root}-home`;
    const cache = join(home, "cache");
    const store = join(cache, "content.sqlite");
    const policy = join(home, "committed.rerail");
    mkdirPrivate(cache, true);
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    writeFileSync(policy, `#include "core.rerail"\n.policy "committed" revision 1\n.language python\n.violation Seen(at: node) "needle"\nSeen(n) :- kind(n, "identifier"), text(n, "NEEDLE").\n`);
    writeFileSync(join(root, "a.py"), "# changed after the commit\n");
    const binding = loadNativeBinding();
    const run = binding.scanRrPoliciesAsync;
    const failure = vi.spyOn(binding, "scanRrPoliciesAsync").mockImplementation(async (...args) => {
      expect(args[0].store).toBe(store);
      renameSync(cache, cache + ".saved");
      try {
        mkdirPrivate(cache);
        writeFileSync(store, "this is not a database");
        return await run(...args);
      } finally {
        removeFolderSync(cache);
        renameSync(cache + ".saved", cache);
      }
    });
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "relational", rr: [policy] });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.map(finding => finding.path)).toEqual(["a.py"]);
      expect(report.cacheWarnings).toEqual([expect.stringMatching(/file is not a database/u)]);
    } finally { failure.mockRestore(); vi.unstubAllEnvs(); }
  });

  it("retries unreadable stored results against the same source and policy", async () => {
    const root = checkout();
    const source = git(root, "rev-parse", "HEAD");
    const policy = join(root, ".rerail/rules/metadata.rerail");
    const include = join(root, ".rerail/rules/lib/labels.rerail");
    mkdirSync(join(root, ".rerail/rules/lib"));
    writeFileSync(include, '.decl marker(text: symbol)\nmarker("original include").\n');
    writeFileSync(policy, `#include "git.rerail"
#include "lib/labels.rerail"
.policy "metadata" revision 1
.violation Seen(at: span, text: symbol) "original policy {text}"
Seen(@place("commit", 1), text) :- git_source_commit(_, _), marker(text).
`);
    const prototype = loadNativeBinding().CodeRuleDslWorkspace.prototype;
    const read = vi.spyOn(prototype, "resultPageAsync").mockImplementationOnce(async () => {
      writeFileSync(join(root, "a.py"), "# no finding in the new commit\n");
      writeRule(root, "needle.json", needle("new-rule", "OTHER"));
      writeFileSync(policy, readFileSync(policy, "utf8").replace("original policy", "new policy"));
      writeFileSync(include, '.decl marker(text: symbol)\nmarker("new include").\n');
      git(root, "add", "a.py");
      git(root, "commit", "-qm", "move HEAD");
      throw new Error("WORKSPACE_STORE_UNAVAILABLE\ncache read failed");
    });
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "reused-results" });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.source?.commit).toBe(source);
      expect(report.violations).toEqual(expect.arrayContaining([
        expect.objectContaining({ ruleId: "needle" }),
        expect.objectContaining({ ruleId: "metadata", message: "original policy original include" }),
      ]));
      expect(report.violations).toHaveLength(2);
      expect(report.cacheWarnings).toEqual(["cache read failed"]);
      expect(read.mock.calls.length).toBeGreaterThanOrEqual(2);
    } finally { read.mockRestore(); }
  });
});
