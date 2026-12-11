import { accessSync, statSync } from "node:fs";
import { rename, writeFile } from "node:fs/promises";
import { join, relative, sep } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { CheckoutCodeRuleRouter } from "../../../src/engine/code-rule/checkout-code-rule-router.js";
import { CodeRuleBridge } from "../../../src/engine/code-rule/code-rule-bridge.js";
import { CheckoutCatalogs } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { GitIgnoreMatchers } from "../../../src/engine/native/git-ignore-matchers.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { BREAKS, CLEAN, git, scene, type Scene } from "./support/attribution-scene.js";

vi.mock("node:fs", async importOriginal => {
  const fs = await importOriginal<typeof import("node:fs")>();
  return { ...fs, accessSync: vi.fn(fs.accessSync), statSync: vi.fn(fs.statSync) };
});

let open: Scene | undefined;
afterEach(async () => {
  await open?.close();
  open = undefined;
  vi.restoreAllMocks();
});

it("refreshes only the remaining roots without statting worktree roots", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const [gone, live] = s.worktrees;
  for (const root of [gone, live]) await a.write(join(root, "src", "named.py"), CLEAN);
  const refreshAll = vi.spyOn(CheckoutCatalogs.prototype, "refreshAll");
  const refresh = CheckoutCodeRuleRouter.prototype.refreshCodeRules;
  const stats: number[] = [];
  vi.spyOn(CheckoutCodeRuleRouter.prototype, "refreshCodeRules").mockImplementation(function (this: CheckoutCodeRuleRouter) {
    const calls = vi.mocked(statSync).mock.calls;
    const start = calls.length;
    refresh.call(this);
    stats.push(calls.slice(start).filter(([path]) => path === gone || path === live).length);
  });
  const expectRefresh = (expected: string[]): void => {
    expect(stats.length).toBeGreaterThan(0);
    expect(stats).toEqual(stats.map(() => 0));
    expect(refreshAll.mock.calls.map(([roots]) => [...roots].sort())).toEqual(stats.map(() => [...expected].sort()));
    stats.length = 0;
    refreshAll.mockClear();
  };
  await a.next();
  expectRefresh([s.main, gone, live]);
  await removeFolder(gone);
  await a.turnEnd();
  await s.settle();
  stats.length = 0;
  refreshAll.mockClear();
  await a.next();
  expectRefresh([s.main, live]);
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
  const refresh = vi.spyOn(CheckoutCatalogs.prototype, "refreshAll");
  await a.next();
  expect(refresh.mock.calls.flatMap(([roots]) => [...roots])).toContain(root);

  await removeFolder(root);
  if (!ownReader) await writeFile(root, "not a worktree folder");
  await a.turnEnd();
  await s.settle();
  refresh.mockClear();
  await a.next();
  expect(refresh.mock.calls.flatMap(([roots]) => [...roots])).not.toContain(root);

  if (b !== undefined) {
    refresh.mockClear();
    await b.next();
    expect(refresh.mock.calls.flatMap(([roots]) => [...roots])).toContain(root);
  }
});

it("checks edits in a re-added worktree without carrying over the old file's writer", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const opening = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  const file = join(root, "src", "app.py");
  const path = relative(s.main, file).split(sep).join("/");
  await a.write(file, `${CLEAN}\nvalue = 3\n`);
  const bridge = opening.mock.contexts.find(context => context instanceof CodeRuleBridge);
  expect(bridge?.agentsOf([path])).toEqual([undefined]);

  git(s.main, "worktree", "remove", "--force", root);
  await a.turnEnd();
  await s.settle();
  git(s.main, "worktree", "add", "--quiet", "--detach", root);
  expect(bridge?.agentsOf([path])).toEqual([]);
  expect((await a.write(file, BREAKS)).steers).toHaveLength(1);
});

it("releases the removed worktree's catalog and Git ignore index through the session walk", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const catalogs = vi.spyOn(CheckoutCatalogs.prototype, "catalog");
  const matchers = vi.spyOn(GitIgnoreMatchers.prototype, "matcher");
  const a = await s.session("a", s.main);
  const matcherCount = (): number => [...new Set(matchers.mock.contexts)]
    .filter(cache => cache instanceof GitIgnoreMatchers).reduce((count, cache) => count + cache.size, 0);
  const before = matcherCount();
  const [root] = s.worktrees;
  await a.write(join(root, "src", "app.py"), BREAKS);
  await s.settle();
  const cache = catalogs.mock.contexts.find(context => context instanceof CheckoutCatalogs && context.holdsCatalog(root));
  if (!(cache instanceof CheckoutCatalogs)) throw new Error("The edit did not open the worktree catalog");
  expect(cache?.holdsCatalog(root)).toBe(true);
  expect(matcherCount()).toBe(before + 1);

  await removeFolder(root);
  await a.turnEnd();
  await s.settle();
  expect([cache?.holdsCatalog(root), matcherCount()]).toEqual([false, before]);
});

it("watches a reached worktree again when its folder returns without a new call there", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const b = await s.session("b", s.main);
  const [root] = s.worktrees;
  const file = join(root, "src", "app.py");
  // Windows hooks can name a file with the other drive-letter case and forward slashes.
  const hookPath = sep === "\\" ? file.replace(/^[a-z]:/iu, drive => drive === drive.toUpperCase() ? drive.toLowerCase() : drive.toUpperCase()).replaceAll("\\", "/") : file;
  if (sep === "\\") expect(hookPath.slice(0, 2)).not.toBe(file.slice(0, 2));
  expect((await a.write(hookPath, BREAKS)).steers).toHaveLength(1);
  await s.settle();
  expect(s.watched()).toEqual([s.main, root]);

  const moved = join(s.root, "moved");
  await rename(root, moved);
  await a.turnEnd();
  await s.settle();
  expect(s.watched()).toEqual([s.main]);

  await rename(moved, root);
  await a.turnEnd();
  await s.settle();
  expect(s.watched()).toEqual([s.main, root]);

  // The shared reader still watches its last walk's roots when a's registration ends.
  await a.end();
  expect(s.watched()).toEqual([s.main, root]);
  // The next walk has no session registered in root, so the reader drops it too.
  await b.turnEnd();
  await s.settle();
  expect(s.watched()).toEqual([s.main]);
  await b.end();
});

it("keeps a reached worktree registered when checking its folder returns EPERM", { timeout: 60_000 }, async () => {
  const s = open = await scene();
  const a = await s.session("a", s.main);
  const [root] = s.worktrees;
  await a.write(join(root, "src", "app.py"), BREAKS);
  await s.settle();

  const fs = await vi.importActual<typeof import("node:fs")>("node:fs");
  let refused = false;
  await vi.mocked(accessSync).withImplementation((path, mode) => {
    if (path !== root) return fs.accessSync(path, mode);
    refused = true;
    throw Object.assign(new Error("access to worktree refused"), { code: "EPERM" });
  }, async () => {
    await a.turnEnd();
    await s.settle();
    expect(refused).toBe(true);
    expect(s.watched()).toEqual([s.main, root]);
  });
});
