import { rename, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";
import Database from "better-sqlite3";
import { afterEach, expect, it, vi } from "vitest";
import { withinCheckout } from "../../../src/engine/catalog/checkout-control.js";
import { StampTreeWatch } from "../code-rule/worktree-walks/support/stamp-tree-watch.js";
import { SqliteAuditStore } from "../../../src/engine/audit/audit-store.js";
import * as placement from "../../../src/engine/catalog/checkouts/git-placement.js";
import { repositoryOf } from "../../../src/engine/rr/rr-over-budget.js";
import { pruneCheckouts } from "../../../src/engine/catalog/repository-registry.js";
import { holdsRecordedCatalog, SIBLING_READ_INTERVAL_MS } from "../../../src/engine/catalog/repository-rules/recorded-rules.js";
import { heldWorktreeCatalogs } from "../../../src/engine/catalog/worktree-pack.js";
import { CodeRuleBridge, RETURN_WAIT_MS } from "../../../src/engine/code-rule/code-rule-bridge.js";
import { CheckoutCatalogs } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { WorktreeWalks } from "../../../src/engine/code-rule/worktree-walks.js";
import { GitIgnoreMatchers } from "../../../src/engine/native/git-ignore-matchers.js";
import { openRerailDatabase, recordCheckout } from "../../../src/engine/index.js";
import { setCheckoutStarted } from "../../../src/runtime/index.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { codeRule } from "../../support/rule-configuration-builders.js";
import { BREAKS, CLEAN, RULE, git, scene, type Scene } from "./support/attribution-scene.js";

const folderLookup = vi.hoisted((): {
  before?: (path: unknown, operation: string) => void;
  wait?: (path: unknown) => Promise<void> | undefined;
  denied?: { path: string; code: string };
  refused?: string;
} => ({}));

/** Observe folder reads at the filesystem, including awaited probes. Only an awaited read can stall. */
function observe<Lookup extends (...args: never[]) => unknown>(lookup: Lookup, operation?: "exists" | "stat" | "async"): Lookup {
  return new Proxy(lookup, {
    apply(target, receiver: unknown, args: unknown[]) {
      folderLookup.before?.(args[0], target.name);
      const wait = operation === "async" ? folderLookup.wait?.(args[0]) : undefined;
      if (wait !== undefined) return wait;
      if (folderLookup.denied === undefined || args[0] !== folderLookup.denied.path || operation === undefined) {
        return Reflect.apply(target, receiver, args);
      }
      return refuse(folderLookup.denied, operation);
    },
  });
}

function refuse({ path, code }: { path: string; code: string }, operation: "exists" | "stat" | "async"): false | Promise<never> {
  if (operation === "exists") return false;
  folderLookup.refused = path;
  const error = Object.assign(new Error("access to worktree refused"), { code });
  if (operation === "async") return Promise.reject(error);
  throw error;
}

vi.mock("node:fs/promises", async importOriginal => {
  const fs = await importOriginal<typeof import("node:fs/promises")>();
  return {
    ...fs, stat: observe(fs.stat, "async"), lstat: observe(fs.lstat, "async"), access: observe(fs.access, "async"),
    opendir: observe(fs.opendir, "async"), readdir: observe(fs.readdir, "async"),
  };
});

vi.mock("node:fs", async importOriginal => {
  const fs = await importOriginal<typeof import("node:fs")>();
  return {
    ...fs, accessSync: observe(fs.accessSync, "stat"), existsSync: observe(fs.existsSync, "exists"),
    opendirSync: observe(fs.opendirSync, "stat"), readdirSync: observe(fs.readdirSync, "stat"),
    lstatSync: observe(fs.lstatSync, "stat"), statSync: observe(fs.statSync, "stat"),
  };
});

let open: Scene | undefined;
afterEach(async () => {
  delete folderLookup.before;
  delete folderLookup.wait;
  delete folderLookup.denied;
  delete folderLookup.refused;
  await open?.close();
  open = undefined;
  vi.restoreAllMocks();
});

function refreshedRoots(): string[] {
  const seen: string[] = [];
  const { refresh, refreshAll } = CheckoutCatalogs.prototype;
  vi.spyOn(CheckoutCatalogs.prototype, "refresh").mockImplementation(function (this: CheckoutCatalogs, root) {
    seen.push(root);
    return refresh.call(this, root);
  });
  vi.spyOn(CheckoutCatalogs.prototype, "refreshAll").mockImplementation(function (this: CheckoutCatalogs, roots) {
    const batch = [...roots];
    seen.push(...batch);
    return refreshAll.call(this, batch);
  });
  return seen;
}

it("stops refreshing a peer's worktree when the only session working there ends", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const b = await s.session("b", s.main);
  const [root] = s.worktrees;
  await b.write(join(root, "src", "app.py"), CLEAN);
  await a.turnEnd();
  await s.settle();
  expect(s.registered()).toContain(root);
  const roots = refreshedRoots();
  await a.next();
  expect(roots).toContain(root);
  await b.end();
  await a.turnEnd();
  await s.settle();
  roots.length = 0;
  await a.next();
  expect(roots).toContain(s.main);
  expect(roots).not.toContain(root);
});

it.each(["starting", "reached"])("keeps the submodule a shell wrote in under a %s checkout when another leaves refresh", { timeout: 60_000 }, async location => {
  const s = open = await scene();
  const [root, other] = s.worktrees;
  const parent = location === "starting" ? s.main : other;
  const sub = join(parent, "sub");
  git(parent, "-c", "protocol.file.allow=always", "submodule", "add", "-q", s.main, "sub");
  setUpTestRepository(sub, { library: [{ kind: "code", rule: codeRule("sub:print", { mode: "log" }) }] }, s.databasePath);
  const opening = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
  const a = await s.session("a", s.main);
  await a.write(join(root, "src", "app.py"), CLEAN);
  if (parent === other) await a.write(join(parent, "src", "app.py"), CLEAN);
  await s.settle();
  const file = join(sub, "src", "app.py");
  const releases = vi.spyOn(GitIgnoreMatchers.prototype, "releaseRoot");
  await a.run("python3 gen.py", () => writeFile(file, BREAKS), { cwd: parent, touches: file });
  await a.turnEnd();
  await s.settle();
  await opening.mock.contexts.find(context => context instanceof CodeRuleBridge)?.settleGeneratedEdits();
  expect(s.auditsOf(file).flatMap(audit => audit.ruleIds)).toContain("sub:print");
  expect(s.registered()).not.toContain(sub);

  await removeFolder(root);
  await a.turnEnd();
  await s.settle();
  const roots = refreshedRoots();
  await a.next();
  expect(s.registered()).toContain(parent);
  expect(roots).toContain(sub);
  expect(roots).not.toContain(root);
  expect(releases.mock.calls.map(([, path]) => path)).toContain(root);
  expect(releases.mock.calls.map(([, path]) => path)).not.toContain(sub);
});

it("leaves a running audit in the starting checkout alone when releasing a reached worktree", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  await a.write(join(root, "src", "app.py"), BREAKS);
  await s.settle();
  const store = new SqliteAuditStore(s.databasePath);
  try {
    const audit = store.start({
      sessionId: a.id, workspaceRoot: s.main, scope: "repository", mode: "log",
      revision: 1, catalogRevision: null, ruleRevisions: [], paths: [],
      attribution: "writer", claimants: [{ sessionId: a.id, basis: "tool-call", toolCallId: "edit" }],
    });
    await removeFolder(root);
    await a.turnEnd();
    await s.settle();
    expect(s.registered()).toEqual(new Set([s.main]));
    store.finish(audit, { status: "completed", violations: [], failures: [] });
    expect(store.get(audit)?.status).toBe("completed");
  } finally {
    store.close();
  }
});

it("does not refresh a stopped worktree that returned and disappeared again", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  await a.write(join(root, "src", "app.py"), CLEAN);
  await s.settle();
  const db = openRerailDatabase(s.databasePath);
  try {
    setCheckoutStarted(db, recordCheckout(db, root, "person"), false);
  } finally {
    db.$client.close();
  }
  const moved = join(s.root, "moved");
  for (const [from, to] of [[root, moved], [moved, root], [root, moved]] as const) {
    await rename(from, to);
    await a.turnEnd();
    await s.settle();
    expect(s.registered()).toEqual(new Set([s.main]));
  }
  const roots = refreshedRoots();
  await a.next();
  expect(roots).toContain(s.main);
  expect(roots).not.toContain(root);
});

it("does not look up reached worktree folders on an idle read-only hook", { timeout: 60_000 }, async ({ onTestFinished }) => {
  const s = open = await scene();
  vi.useFakeTimers({ toFake: ["Date"] });
  onTestFinished(() => { vi.useRealTimers(); });
  const a = await s.session("a", s.main);
  const [gone, live] = s.worktrees;
  for (const root of [gone, live]) await a.write(join(root, "src", "named.py"), CLEAN);
  const roots = refreshedRoots();
  await removeFolder(gone);
  await a.turnEnd();
  await s.settle();
  roots.length = 0;
  // Nothing changes on these hooks. Skip only the fixture's scan for notices, not product directory reads.
  vi.spyOn(StampTreeWatch.prototype, "take").mockReturnValue([]);
  const prepared = vi.spyOn(Database.prototype, "prepare");
  const askedForMain = () => prepared.mock.calls.some(([sql]) => /from "checkouts" where .*"main" =/iu.test(sql));
  const lookedUp: string[] = [];
  folderLookup.before = (path, operation) => {
    if (typeof path === "string" && [gone, live].some(root => withinCheckout(root, path))) lookedUp.push(`${operation} ${path}`);
  };
  await a.next();
  expect(askedForMain()).toBe(false);
  expect(lookedUp).toEqual([]);
  vi.setSystemTime(Date.now() + SIBLING_READ_INTERVAL_MS);
  await a.next();
  expect(askedForMain()).toBe(true);
  expect(lookedUp).toEqual([]);
  expect(roots).not.toContain(gone);
});

it.each([
  { situation: "another session starts there", ownReader: true },
  { situation: "a regular file replaces the folder", ownReader: false },
])("stops refreshing a removed reached worktree when $situation", { timeout: 60_000 }, async ({ ownReader }) => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  await a.write(join(root, "src", "app.py"), CLEAN);
  const b = ownReader ? await s.session("b", root) : undefined;
  const roots = refreshedRoots();
  await a.next();
  expect(roots).toContain(root);

  await removeFolder(root);
  if (!ownReader) await writeFile(root, "not a worktree folder");
  await a.turnEnd();
  await s.settle();
  roots.length = 0;
  await a.next();
  expect(roots).not.toContain(root);

  if (b !== undefined) {
    await a.end();
    expect(s.registered()).toContain(root);
    await b.end();
    expect(s.registered()).not.toContain(root);
  }
});

it("stops probing released paths once Git prunes them, whichever sees removal first", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const watching = vi.spyOn(WorktreeWalks.prototype, "watch");
  const a = await s.session("a", s.main);
  const [walkFirst, gitFirst] = s.worktrees;
  for (const root of [walkFirst, gitFirst]) await a.write(join(root, "src", "app.py"), CLEAN);
  await s.settle();
  git(s.main, "worktree", "remove", "--force", walkFirst);
  await a.turnEnd();
  await s.settle();
  git(s.main, "worktree", "remove", "--force", gitFirst);
  const db = openRerailDatabase(s.databasePath);
  try {
    expect(new Set(await pruneCheckouts(db))).toEqual(new Set([walkFirst, gitFirst]));
  } finally {
    db.$client.close();
  }
  // Count one admission, without the test watch's own directory listings.
  vi.spyOn(StampTreeWatch.prototype, "take").mockReturnValue([]);
  const probes: unknown[] = [];
  folderLookup.before = path => { if (path === walkFirst || path === gitFirst) probes.push(path); };
  const watcher = watching.mock.calls[0]![0];
  await watcher.prepare?.();
  watcher.start();
  expect(probes).toEqual([]);
});

it("audits an identical shell write in a re-added worktree without carrying over the old writer", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const opening = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  const file = join(root, "src", "generated.py");
  const path = relative(s.main, file).split(sep).join("/");
  await a.write(file, BREAKS);
  await s.settle();
  const bridge = opening.mock.contexts.find(context => context instanceof CodeRuleBridge);
  expect(bridge?.agentsOf([path])).toEqual([undefined]);

  git(s.main, "worktree", "remove", "--force", root);
  // The daemon's pruning pass can see the removal first, even between two walks.
  const db = openRerailDatabase(s.databasePath);
  try {
    expect(await pruneCheckouts(db)).toContain(root);
    expect(s.registered()).toEqual(new Set([s.main]));
    expect(bridge?.agentsOf([path])).toEqual([]);
  } finally {
    db.$client.close();
  }
  git(s.main, "worktree", "add", "--quiet", "--detach", root);
  await a.turnEnd();
  await s.settle();
  expect(bridge?.agentsOf([path])).toEqual([]);
  await a.run("python3 gen.py", () => writeFile(file, BREAKS), { cwd: root, touches: file });
  await s.settle();
  await bridge?.settleGeneratedEdits();
  expect(s.auditsOf(file).map(audit => [audit.sessionId, audit.ruleIds])).toEqual([["a", [RULE]], ["a", [RULE]]]);
});

it("releases the removed worktree's catalog and Git ignore index through the session walk", { timeout: 60_000 }, async ({ onTestFinished }) => {
  const s = open = await scene();
  const [root] = s.worktrees;
  await s.writes(join(s.main, ".rerail", "rules", "shared.json"), JSON.stringify(codeRule("shared")));
  await s.writes(join(root, ".rerail", "rules", "local.json"), JSON.stringify(codeRule("local")));
  // Keep an independent index open without adding a holder to the session's cache.
  const control = new GitIgnoreMatchers();
  const user = {};
  const held = control.matcher(root, user);
  onTestFinished(() => control.release(user));
  const catalogs = vi.spyOn(CheckoutCatalogs.prototype, "catalog");
  const matchers = vi.spyOn(GitIgnoreMatchers.prototype, "matcher");
  const a = await s.session("a", s.main);
  const matcherCount = (): number => [...new Set(matchers.mock.contexts)]
    .filter(cache => cache instanceof GitIgnoreMatchers).reduce((count, cache) => count + cache.size, 0);
  const before = matcherCount();
  await a.write(join(root, "src", "app.py"), BREAKS);
  await s.settle();
  const cache = catalogs.mock.contexts.find(context => context instanceof CheckoutCatalogs && context.holdsCatalog(root));
  if (!(cache instanceof CheckoutCatalogs)) throw new Error("The edit did not open the worktree catalog");
  const call = matchers.mock.calls.findLastIndex(([checkout]) => checkout === root);
  const store = matchers.mock.contexts[call];
  const opened = matchers.mock.results[call];
  if (!(store instanceof GitIgnoreMatchers) || opened?.type !== "return" || opened.value === null) {
    throw new Error("The edit did not open the worktree's ignore matcher");
  }
  const original = opened.value;
  expect(matcherCount()).toBe(before + 1);
  expect(holdsRecordedCatalog(s.databasePath, root)).toBe(true);
  expect(heldWorktreeCatalogs(root)).toEqual({ own: true, recorded: true });

  const moved = join(s.root, "moved");
  await rename(root, moved);
  await a.turnEnd();
  await s.settle();
  expect(holdsRecordedCatalog(s.databasePath, root)).toBe(false);
  expect([cache.holdsCatalog(root), matcherCount()]).toEqual([false, before]);
  expect(heldWorktreeCatalogs(root)).toEqual({ own: false, recorded: false });

  // If the store dropped a different checkout, it could still reuse the original index.
  await rename(moved, root);
  expect(held?.sourcesUnchanged()).toBe(true);
  try {
    const reopened = store.matcher(root, user);
    expect(reopened).not.toBeNull();
    expect(reopened).not.toBe(original);
  } finally {
    store.release(user);
  }
});

it("registers a reached worktree again when its folder returns without a new call there", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const b = await s.session("b", s.main);
  const [root] = s.worktrees;
  const file = join(root, "src", "app.py");
  // Windows hooks can name a file with the other drive-letter case and forward slashes.
  const hookPath = sep === "\\" ? file.replace(/^[a-z]:/iu, drive => drive === drive.toUpperCase() ? drive.toLowerCase() : drive.toUpperCase()).replaceAll("\\", "/") : file;
  if (sep === "\\") expect(hookPath.slice(0, 2)).not.toBe(file.slice(0, 2));
  await a.write(hookPath, CLEAN);
  await s.settle();
  expect(s.registered()).toEqual(new Set([s.main, root]));
  const repository = repositoryOf(root);
  const lookups = vi.spyOn(placement, "filePlacementInputs");
  expect(repositoryOf(root)).toBe(repository);
  expect(lookups).not.toHaveBeenCalled();

  const moved = join(s.root, "moved");
  await rename(root, moved);
  await a.turnEnd();
  await s.settle();
  expect(s.registered()).toEqual(new Set([s.main]));

  const parents: unknown[] = [];
  folderLookup.before = path => { if (path === dirname(root)) parents.push(path); };
  await a.turnEnd();
  await s.settle();
  expect(parents).toEqual([]);
  delete folderLookup.before;
  await rename(moved, root);
  // The same .git file is back. Even its unchanged stamp must not keep the old answer alive.
  lookups.mockClear();
  expect(repositoryOf(root)).toBe(repository);
  expect(lookups).toHaveBeenCalledWith(root);
  await a.turnEnd();
  await s.settle();
  expect(s.registered()).toEqual(new Set([s.main, root]));

  // The last scan watch can end with the registration or at the next walk.
  await a.end();
  await b.turnEnd();
  await s.settle();
  expect(s.registered()).toEqual(new Set([s.main]));
  await b.end();
});

it("lets the walk start within the shared wait when a released worktree probe stalls", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const watching = vi.spyOn(WorktreeWalks.prototype, "watch");
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  await a.write(join(root, "src", "app.py"), CLEAN);
  await removeFolder(root);
  await a.turnEnd();
  await s.settle();
  expect(s.registered()).toEqual(new Set([s.main]));

  const stalled = Promise.withResolvers<void>();
  const wait = vi.fn((path: unknown) => path === root || path === dirname(root) ? stalled.promise : undefined);
  folderLookup.wait = wait;
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  try {
    const done = vi.fn();
    const preparing = watching.mock.calls[0]![0].prepare?.()?.then(done);
    await vi.advanceTimersByTimeAsync(RETURN_WAIT_MS);
    expect(wait).toHaveReturnedWith(stalled.promise);
    expect(done).toHaveBeenCalledOnce();
    await preparing;
  } finally {
    vi.useRealTimers();
    stalled.resolve();
  }
});

it.each(["EPERM", "EACCES"])("keeps a reached worktree registered when checking its folder returns %s", { timeout: 60_000 }, async code => {
  const s = open = await scene();
  const watching = vi.spyOn(WorktreeWalks.prototype, "watch");
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  await a.write(join(root, "src", "app.py"), BREAKS);
  await s.settle();

  // Ask only for admission. The later source scan and Git owner reads also look up the folder.
  const watcher = watching.mock.calls[0]![0];
  folderLookup.denied = { path: root, code };
  await watcher.prepare?.();
  expect(watcher.start()?.worktrees).toEqual(new Set());
  expect(folderLookup.refused).toBe(root);
  expect(s.registered()).toEqual(new Set([s.main, root]));
  delete folderLookup.denied;
  await removeFolder(root);
  watcher.start();
  expect(s.registered()).toEqual(new Set([s.main]));
});
