import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { chmod, mkdir, realpath, rename, rm, writeFile } from "node:fs/promises";
import { join, relative, resolve, sep } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { asyncGitCalls, decodedReads, discovery, readBuffers } from "./support/bridge-mocks.js";
import { addedAgain, auditor, awaitClockAfter, checkoutsAt, createBridge, directories, git, gitReads, holdDiscovery, modifyDeleteBranches, nestedCheckout, opened, recordedIn, registerBridgeCleanup, repositoryPath, requestDiscovery, response, settled, shell, shellInWorktree, twoBranches, withWorktree, workingIn, workspace, worktreeWalkHeld, writtenThere } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

describe("CodeRuleBridge and every worktree of the repository", () => {
  it("keeps no observation of its own of the other worktrees' sources while it lives, and of files a tool wrote outside its folder once it closes", async () => {
    const root = await twoBranches();
    const roots: string[] = [];
    for (const name of ["w1", "w2", "w3"]) {
      const place = join(await workspace(), name);
      git(root, "worktree", "add", "--quiet", "--detach", place, "other");
      roots.push(await realpath(place));
    }
    const sibling = join(await workspace(), "sibling");
    await mkdir(sibling);
    const observations: SourceObservationCache = new Map();
    const { sourceRoot, workingCheckout } = checkoutsAt(root, roots);
    const bridge = createBridge(root, {
      ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))),
      sourceRoot: path => resolve(root, path).startsWith(`${sibling}${sep}`) ? sibling : sourceRoot(path),
      workingCheckout,
    }, { worktreeWalkGapMs: 0, observations, checkouts: workingIn(...roots) });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.begin("call-1", effectOf("write", { path: join(sibling, "x.py") }), { path: join(sibling, "x.py") });
    await writeFile(join(sibling, "x.py"), "after\n");
    await bridge.finish("call-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const own = ["src/a.py", "src/gone.py"];
    const outside = relative(root, join(sibling, "x.py")).split(sep).join("/");
    // The bridge shares every observation it keeps of its own. The other worktrees' sources are the shared walk's: a
    // live session that kept one of each held every file of every worktree, and the daemon's heap grew with the live
    // sessions times the worktrees times their files.
    expect([...observations.get(root)?.keys() ?? []].sort()).toEqual([...own, outside].sort());
    await bridge.close();
    // The daemon keeps a folder's observations while it serves the folder, so each folder sessions started in held every
    // file of every worktree: its heap grew with the folders times the files of all the repository's worktrees.
    expect([...observations.get(root)?.keys() ?? []].sort()).toEqual(own);
  });

  // Two sessions one after the other, each walking every worktree: about 76 Git processes started one at a time. On a
  // Linux runner whose shard also runs the engine-heavy pack files it took 1.8 s, and 5.9 s once, past the 5 s default
  // (run 48594481795), with every step slow alike and the timer itself firing late. Its Git-heavy siblings here take 30 s.
  it("checks a later session's edits in its folder, in a worktree and outside the folder as it did before an earlier session there closed", async () => {
    const root = await twoBranches();
    const { worktree, roots } = await withWorktree(root, join(await workspace(), "w"));
    const { sourceRoot, workingCheckout } = checkoutsAt(root, roots);
    const sibling = join(await workspace(), "sibling");
    await mkdir(sibling);
    await writeFile(join(sibling, "x.py"), "outside\n");
    // Every session in the folder starts from one observation cache, as with the runtime that serves the folder.
    const observations: SourceObservationCache = new Map();
    // Each session works in the worktree.
    const open = async (sessionId: string) => {
      const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const bridge = createBridge(root, {
        ...auditor(audit),
        sourceRoot: path => resolve(root, path).startsWith(`${sibling}${sep}`) ? sibling : sourceRoot(path),
        workingCheckout,
      }, { worktreeWalkGapMs: 0, observations, checkouts: workingIn(worktree) });
      await bridge.openWorkspace(sessionId);
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
      // Each audit as its edits and its mode: `undefined` steers the session, `log` only records.
      return { bridge, audited: () => audit.mock.calls.map(([, batch]) => [batch.edits, batch.mode]) };
    };
    let calls = 0;
    const toolWrite = async (bridge: CodeRuleBridge, path: string, text: string) => {
      const id = `write-${++calls}`;
      await bridge.begin(id, effectOf("write", { path }), { path });
      await writeFile(path, text);
      await bridge.finish(id);
    };
    // The walk of the other worktrees, which a shell call does not wait for, finds what it wrote there. The call runs in
    // `cwd` where given, as one writing in a worktree runs there.
    const shellWrite = async (bridge: CodeRuleBridge, path: string, text: string, cwd?: string) => {
      const id = `shell-${++calls}`;
      await bridge.begin(id, effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, cwd);
      await writeFile(path, text);
      await bridge.finish(id);
      await bridge.settleWorktreeWalk();
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    const named = (absolute: string) => relative(root, absolute).split(sep).join("/");
    const edit = (path: string, previousText: string, generatedText: string) => ({ path, language: "python", previousText, generatedText });

    const first = await open("session-1");
    await toolWrite(first.bridge, join(sibling, "x.py"), "outside\nfirst\n");
    await shellWrite(first.bridge, join(worktree, "src", "new.py"), "violation\nfirst\n", worktree);
    await first.bridge.close();
    expect(first.audited()).toEqual([
      [[edit(named(join(sibling, "x.py")), "outside\n", "outside\nfirst\n")], undefined],
      [[edit(named(join(worktree, "src", "new.py")), "violation\n", "violation\nfirst\n")], undefined],
    ]);

    // Another process changes a file in each place while no session runs.
    await writeFile(join(worktree, "src", "a.py"), "old\nviolation\nbetween\n");
    await writeFile(join(root, "src", "a.py"), "old\nbetween\n");
    await writeFile(join(sibling, "x.py"), "outside\nfirst\nbetween\n");
    await awaitClockAfter(join(worktree, "src", "a.py"), join(root, "src", "a.py"), join(sibling, "x.py"));

    const second = await open("session-2");
    // What changed while no session ran is no session's edit.
    expect(second.audited()).toEqual([]);
    await toolWrite(second.bridge, join(worktree, "src", "a.py"), "old\nviolation\nbetween\nmine\n");
    await shellWrite(second.bridge, join(worktree, "src", "new.py"), "violation\nfirst\nmine\n", worktree);
    await shellWrite(second.bridge, join(root, "src", "a.py"), "old\nbetween\nmine\n");
    await toolWrite(second.bridge, join(sibling, "x.py"), "outside\nfirst\nbetween\nmine\n");
    expect(second.audited()).toEqual([
      [[edit(named(join(worktree, "src", "a.py")), "old\nviolation\nbetween\n", "old\nviolation\nbetween\nmine\n")], undefined],
      [[edit(named(join(worktree, "src", "new.py")), "violation\nfirst\n", "violation\nfirst\nmine\n")], undefined],
      [[edit("src/a.py", "old\nbetween\n", "old\nbetween\nmine\n")], undefined],
      [[edit(named(join(sibling, "x.py")), "outside\nfirst\nbetween\n", "outside\nfirst\nbetween\nmine\n")], undefined],
    ]);
  }, 30_000);

  it("keeps its own sources, and none of the worktrees inside its folder, in the observations it shares once it closes", async () => {
    const root = await twoBranches();
    // A folder of its own whose path starts with a worktree's: `wt/w1-notes` beside `wt/w1`.
    await mkdir(join(root, "wt", "w1-notes"), { recursive: true });
    await writeFile(join(root, "wt", "w1-notes", "a.py"), "notes\n");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "notes");
    const roots = ["w1", "w2"].map(name => join(root, "wt", name));
    for (const place of roots) git(root, "worktree", "add", "--quiet", "--detach", place, "other");
    const observations: SourceObservationCache = new Map();
    const bridge = createBridge(root, {
      ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))),
      ...checkoutsAt(root, roots),
    }, { worktreeWalkGapMs: 0, observations, checkouts: workingIn(...roots) });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const own = ["src/a.py", "src/gone.py", "wt/w1-notes/a.py"];
    // The worktrees inside the folder are the shared walk's: the session keeps no observation of their sources.
    expect([...observations.get(root)?.keys() ?? []].sort()).toEqual(own);
    await bridge.close();
    expect([...observations.get(root)?.keys() ?? []].sort()).toEqual(own);
  });

  it("audits nothing when a worktree is removed, or of one Git adds later that the session then works in", async () => {
    const root = await twoBranches();
    const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shellInWorktree(bridge, () => git(root, "worktree", "remove", worktree));
    const later = join(await workspace(), "later");
    await shellInWorktree(bridge, async () => {
      git(root, "worktree", "add", "--quiet", later, "other");
      const added = await realpath(later);
      roots.push(added);
      checkouts.register(added);
    });
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  /** The paths `audit` was given, over every call. */
  const auditedPaths = (audit: ReturnType<typeof vi.fn>): string[] =>
    audit.mock.calls.flatMap(([, batch]) => (batch as CodeRuleEditBatch).edits.map(edit => edit.path));

  it("walks again for a boundary that came while a walk was running, so a write the walk had passed is seen", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep", "deeper"), { recursive: true });
    await writeFile(join(worktree, "top.py"), "old\n");
    await awaitClockAfter(join(worktree, "top.py"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // The walk reads each level whole before the next, so this gate holds it after it has read `top.py`.
    const walk = holdDiscovery("directories", join(worktree, "deep", "deeper"));
    await bridge.checkpoint("turn");
    const { settled } = await worktreeWalkHeld(bridge, walk);
    // The session's call writes it there once the walk has passed it; the call's result does not wait for that walk.
    await shell(bridge, () => writeFile(join(worktree, "top.py"), "old\nviolation\n"), worktree);
    await bridge.checkpoint("turn");
    walk.release();
    await settled;
    expect(auditedPaths(auditGeneratedEdits)).toEqual([repositoryPath(root, join(worktree, "top.py"))]);
  });

  it("takes what a walk could not read in a worktree as a baseline once it can, but for what was written since", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep"));
    await writeFile(join(worktree, "deep", "old.py"), "violation\n");
    await awaitClockAfter(join(worktree, "deep", "old.py"));
    discovery.directories.set(join(worktree, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // The gap is the session's, as the session folder's own walk reports one.
    expect((await bridge.checkpoint("turn")).failures).toEqual([
      expect.objectContaining({ code: "source-incomplete", message: expect.stringContaining("EMFILE") }),
    ]);
    await bridge.settleWorktreeWalk();
    await shellInWorktree(bridge, () => writeFile(join(worktree, "deep", "new.py"), "violation\n"), worktree);
    expect(auditedPaths(auditGeneratedEdits)).toEqual([repositoryPath(root, join(worktree, "deep", "new.py"))]);
    expect((await bridge.checkpoint("turn")).failures).toEqual([]);
  });

  it("makes no text of the files a worktree's first walk takes as its baseline, and records a later change from Git's text", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const files = Array.from({ length: 20 }, (_, index) => join(worktree, "src", `f${index}.py`));
    await Promise.all(files.map((file, index) => writeFile(file, `x = ${index}\n`)));
    git(worktree, "add", ".");
    git(worktree, "commit", "--quiet", "-m", "files");
    await awaitClockAfter(...files);
    decodedReads.count = 0;
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    expect(decodedReads.count).toBe(0);
    await shellInWorktree(bridge, () => writeFile(files[0]!, "x = 0\nmine\n"), worktree);
    const path = relative(root, files[0]!).split(sep).join("/");
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path, language: "python", previousText: "x = 0\n", generatedText: "x = 0\nmine\n" }], undefined],
    ]);
    // The one file that changed is the one read made into text.
    expect(decodedReads.count).toBe(1);
  });

  it("reads the files of a worktree's first walk into buffers it reuses, not a buffer of their own each", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const files = Array.from({ length: 64 }, (_, index) => join(worktree, "src", `f${index}.py`));
    await Promise.all(files.map((file, index) => writeFile(file, `x = ${index}\n`)));
    git(worktree, "add", ".");
    git(worktree, "commit", "--quiet", "-m", "files");
    await awaitClockAfter(...files);
    readBuffers.watching = true;
    await opened(root, extra, { checkouts });
    readBuffers.watching = false;
    // A walk runs 16 reads at once (OBSERVATION_CONCURRENCY), and two walked here: the session folder and the worktree.
    expect(readBuffers.seen.size).toBeGreaterThan(0);
    expect(readBuffers.seen.size).toBeLessThanOrEqual(2 * 16);
  });

  it("makes no text of the files a later worktree walk first sees, as its baseline, in a folder the last one could not read", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep"));
    const files = Array.from({ length: 20 }, (_, index) => join(worktree, "deep", `f${index}.py`));
    await Promise.all(files.map((file, index) => writeFile(file, `x = ${index}\n`)));
    git(worktree, "add", ".");
    git(worktree, "commit", "--quiet", "-m", "files");
    await awaitClockAfter(...files);
    discovery.directories.set(join(worktree, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    decodedReads.count = 0;
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // The walk that reads the folder comes after the worktree's first: only that folder's failure makes these a baseline.
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(decodedReads.count).toBe(0);
    await shellInWorktree(bridge, () => writeFile(files[0]!, "x = 0\nmine\n"), worktree);
    const path = relative(root, files[0]!).split(sep).join("/");
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path, language: "python", previousText: "x = 0\n", generatedText: "x = 0\nmine\n" }], undefined],
    ]);
  });

  // The walk's first read of a worktree is its baseline: a change before it is told from nothing, so it is no session's
  // and the repository records none. Each session used to record every file stamped since it opened there (#534).
  it("records no other writer's change in a worktree Git added during the session, made before that worktree's first walk", async () => {
    const root = await twoBranches();
    const roots: string[] = [];
    const checkouts = workingIn();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), ...checkoutsAt(root, roots) }, { worktreeWalkGapMs: 0, checkouts });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    await writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n");
    roots.push(worktree);
    checkouts.register(worktree);
    await shellInWorktree(bridge, () => undefined);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("measures a shell edit from the text of a file a command moved into another worktree, stamped before the session", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const outside = await workspace();
    await mkdir(join(outside, "pkg"));
    const moved = join(outside, "pkg", "m.py");
    await writeFile(moved, "moved\n");
    await awaitClockAfter(moved);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // A move keeps the stamps of the files in the folder, so the walk first sees m.py with a stamp from before the
    // session, which no call claims; it keeps the text it read. Only the edit is pinned, as in the session's folder.
    await shellInWorktree(bridge, () => rename(join(outside, "pkg"), join(worktree, "src", "pkg")), worktree);
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "pkg", "m.py"), "moved\nmine\n"), worktree);
    const path = relative(root, join(worktree, "src", "pkg", "m.py")).split(sep).join("/");
    const last = auditGeneratedEdits.mock.calls.at(-1)?.[1];
    expect([last?.edits, last?.mode]).toEqual([[{ path, language: "python", previousText: "moved\n", generatedText: "moved\nmine\n" }], undefined]);
  });

  it("reports a worktree walk that never ran as pending when the session closes, and none with no worktree to walk", async () => {
    const root = await twoBranches();
    const { extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const pending: string[] = [];
    const bridge = createBridge(root, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), ...extra }, {
      worktreeWalkGapMs: 60_000, checkouts, onDiscoveryPending: boundary => { pending.push(boundary); },
    });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    // The next walk is timed a minute out; the session closes first.
    await bridge.checkpoint("turn");
    await bridge.close();
    expect(pending).toEqual(["close"]);

    // A session that works in no other checkout.
    const lone = await twoBranches();
    const alone = createBridge(lone, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), ...checkoutsAt(lone, []) }, {
      worktreeWalkGapMs: 60_000, onDiscoveryPending: boundary => { pending.push(`alone:${boundary}`); },
    });
    await alone.openWorkspace("session-2");
    await alone.checkpoint("turn");
    await alone.checkpoint("turn");
    await alone.close();
    expect(pending).toEqual(["close"]);
  });

  it("reports no deletions for a nested worktree the other walk dropped while the session's walk ran", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(root, "wt"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { worktreeWalkGapMs: 200, checkouts });
    // The worktree walk this turn times runs only when the test moves the clock, once the next session walk has started.
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      await bridge.checkpoint("turn");
      await bridge.begin("shell-1", effectOf("shell", { command: "./write.sh &" }), { command: "./write.sh &" });
      await writeFile(join(root, "src", "hold.py"), "mine\n");
      const walk = holdDiscovery("reads", join(root, "src", "hold.py"));
      await requestDiscovery(bridge, walk);
      git(root, "worktree", "remove", worktree);
      // The walk is timed the gap or the last walk's length after that walk, whichever is longer: on a slow machine, as
      // Git on Windows is, longer than the gap. The checkpoint's wait and Git's timeouts come later, so it is the next timer.
      await vi.advanceTimersToNextTimerAsync();
      await bridge.settleWorktreeWalk();
      walk.release();
      await bridge.checkpoint("turn");
    } finally {
      vi.useRealTimers();
    }
    await expect(bridge.finish("shell-1")).resolves.toEqual([]);
    expect(auditedPaths(auditGeneratedEdits)).toEqual(["src/hold.py"]);
  });

  it("reports no deletions for a worktree the session's walk dropped while the worktree walk ran", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const walk = holdDiscovery("directories", join(worktree, "deep"));
    await bridge.checkpoint("turn");
    const { settled } = await worktreeWalkHeld(bridge, walk);
    git(root, "worktree", "remove", "--force", worktree);
    await bridge.checkpoint("turn");
    walk.release();
    await settled;
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("records nothing of a worktree nested in another walked worktree and removed during its first walk", async () => {
    const root = await twoBranches();
    const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    git(root, "worktree", "add", "--quiet", "-b", "nested", join(worktree, "nest"), "main");
    const nested = await realpath(join(worktree, "nest"));
    // A walk opens one level of folders at a time, so it opens this folder of the outer worktree after it has read the
    // nested worktree's files: a gate here holds the walk between those reads and the audit of what it found.
    const deepest = join(worktree, "deep", "deeper", "deepest");
    await mkdir(deepest, { recursive: true });
    await awaitClockAfter(join(nested, "src", "a.py"), join(nested, "src", "gone.py"));
    const nest = relative(root, nested).split(sep).join("/");
    const { bridge, auditGeneratedEdits } = await opened(root, {
      ...extra,
      // The outer worktree ignores the folder that holds the nested one, as a main checkout often ignores its
      // worktrees' folder, so the outer worktree's walk never reads the nested worktree's files.
      ignoresPath: (path, directory) => directory && path === nest,
    }, { checkouts });
    // The session works in the nested worktree too.
    roots.push(nested);
    checkouts.register(nested);
    const walk = holdDiscovery("directories", deepest);
    await bridge.checkpoint("turn");
    const { settled } = await worktreeWalkHeld(bridge, walk);
    git(root, "worktree", "remove", "--force", nested);
    // The session folder's walk finds the worktree gone: the held walk no longer takes its files as a baseline.
    await bridge.checkpoint("turn");
    walk.release();
    await settled;
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    // No one wrote these files. A walk that kept their text recorded each one created, then deleted; a session that kept
    // the removed worktree's first walk as its own observations recorded each one deleted. The shared walk's snapshot of
    // a worktree gone before the session took it is never the session's, so a removed worktree stays silent.
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  // `git worktree remove` deletes a worktree's files, its `.git` entry among them, before its folder. A first walk that
  // read the worktree whole took every file Git wrote there as possibly a write since the session opened, and, with no
  // checkout left for Git to read them against, recorded every one.
  it.each([
    ["outside the session's folder", false],
    ["inside the session's folder", true],
  ])("records nothing of a worktree added during the session whose `.git` entry went before its first walk read Git, %s", async (_name, inside) => {
    const root = await twoBranches();
    const roots: string[] = [];
    const checkouts = workingIn();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), ...checkoutsAt(root, roots) }, { worktreeWalkGapMs: 0, checkouts });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const place = inside ? join(root, "wt") : join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    await mkdir(join(worktree, "deep", "deeper"), { recursive: true });
    roots.push(worktree);
    checkouts.register(worktree);
    // The walk reads each level whole before the next, so this gate holds it once it has read every file there.
    const walk = holdDiscovery("directories", join(worktree, "deep", "deeper"));
    await bridge.checkpoint("turn");
    const { settled } = await worktreeWalkHeld(bridge, walk);
    await rm(join(worktree, ".git"));
    walk.release();
    await settled;
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  // A read of a `HEAD` whose checkout is gone asks Git, one Git at a time, inside the walk a shell command's result waits
  // for: a session that kept reading every worktree it had known made each walk one Git start longer per worktree removed.
  it("reads no `HEAD` of a worktree it knew once its folder is gone", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge } = await opened(root, extra, { checkouts });
    const bothWalks = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    // The session checkout's `HEAD` and the worktree's.
    expect((await gitReads(bothWalks)).heads).toBe(2);
    git(root, "worktree", "remove", "--force", worktree);
    await bothWalks();
    // The session checkout's alone, at every walk after the one that found the worktree gone.
    expect((await gitReads(bothWalks)).heads).toBe(1);
    expect((await gitReads(bothWalks)).heads).toBe(1);
  });

  // A worktree whose folder and `.git` entry stay can stop running rules (`workingCheckout`), as when the auditor no
  // longer runs there: the session lets go of its `HEAD` with its files, so its walks no longer read it.
  it("reads no `HEAD` of a worktree that no longer runs rules whose folder and `.git` entry stay", async () => {
    const root = await twoBranches();
    const { roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge } = await opened(root, extra, { checkouts });
    const bothWalks = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    expect((await gitReads(bothWalks)).heads).toBe(2);
    roots.length = 0;
    await bothWalks();
    expect((await gitReads(bothWalks)).heads).toBe(1);
    expect((await gitReads(bothWalks)).heads).toBe(1);
  });

  // A worktree added again under the path of one whose folder went is new to the session: it reads its `HEAD` again and
  // records a write in it.
  it("walks again a worktree added again under the same path after its folder went", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const bothWalks = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    git(root, "worktree", "remove", "--force", worktree);
    await bothWalks();
    expect((await gitReads(bothWalks)).heads).toBe(1);
    git(root, "worktree", "add", "--quiet", worktree, "other");
    await bothWalks();
    expect((await gitReads(bothWalks)).heads).toBe(2);
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "again.py"), "violation\n"), worktree);
    const recorded = auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => [edit.path, batch.mode]));
    expect(recorded).toContainEqual([repositoryPath(root, join(worktree, "src", "again.py")), undefined]);
  });

  // A walk of the other worktrees that began while a worktree ran rules hands the session that worktree's `HEAD` and
  // unmerged entries, and those of a checkout inside it the walk passed first, which a suspended session carries on. The
  // worktree can stop running rules before the session takes the walk: the session lets go of them as it takes it, and a
  // worktree added again at that path is new to it.
  it("lets go of the `HEAD` of a worktree that stopped running rules while a walk of it ran, and walks it as new once added again", async () => {
    const root = await twoBranches();
    git(root, "branch", "third", "main");
    const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const nested = join(worktree, "lib");
    const sourceRoot = (path: string) => resolve(root, path).startsWith(`${nested}${sep}`) ? nested : extra.sourceRoot(path);
    const { bridge, auditGeneratedEdits } = await opened(root, { ...extra, sourceRoot }, { checkouts });
    const bothWalks = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    await modifyDeleteBranches(nested, false);
    const file = join(nested, "src", "gone.py");
    // The walk read the worktree's `HEAD` as it began; the worktree stops running rules as the walk looks at a file of
    // the checkout inside it, which no walk passed before.
    discovery.lstats.set(file, [async () => { roots.length = 0; }]);
    await bothWalks();
    expect(discovery.lstats.get(file)).toEqual([]);
    const seen = (await bridge.walkResume())?.gitSeen;
    expect([seen?.heads.has(worktree), seen?.unmerged.has(worktree), seen?.unmerged.has(nested)]).toEqual([false, false, false]);
    expect((await gitReads(bothWalks)).heads).toBe(1);
    await removeFolder(nested);
    git(root, "worktree", "remove", "--force", worktree);
    git(root, "worktree", "add", "--quiet", worktree, "third");
    roots.push(worktree);
    // The first read of the worktree added again is its baseline, as of any worktree new to the session (#534): a write
    // there after it is the session's own when its call runs there.
    await bothWalks();
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "again.py"), "violation\n"), worktree);
    const recorded = auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => [edit.path, batch.mode]));
    expect(recorded).toContainEqual([repositoryPath(root, join(worktree, "src", "again.py")), undefined]);
  });

  // A session folder walk re-syncs the worktrees outside the queue the session's take of a walk of the other worktrees
  // holds, so a worktree can stop running rules while the take's Git verdicts read it, after the take's own re-sync
  // found it running them. What those verdicts read is no snapshot the session keeps of it: its walks read none of it after.
  it("keeps no `HEAD` of a worktree that stopped running rules while a walk's Git verdicts read it", async () => {
    const root = await twoBranches();
    const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const resynced = Promise.withResolvers<void>();
    const workingCheckout = (path: string) => {
      if (roots.length === 0) resynced.resolve();
      return extra.workingCheckout(path);
    };
    const { bridge } = await opened(root, { ...extra, workingCheckout }, { checkouts });
    const bothWalks = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    const [file, dotGit] = [join(worktree, "src", "a.py"), join(worktree, ".git")];
    const turns: Array<Promise<unknown>> = [];
    // The walk reads the worktree's `HEAD` before it looks at the file; the next read of that `HEAD` is the verdicts'.
    discovery.lstats.set(file, [async () => {
      discovery.opens.set(dotGit, [async () => {
        roots.length = 0;
        turns.push(bridge.checkpoint("turn"));
        await resynced.promise;
      }]);
    }]);
    await shell(bridge, () => writeFile(file, "old\nviolation\nmine\n"));
    await bridge.settleWorktreeWalk();
    await Promise.all(turns);
    await bridge.settleWorktreeWalk();
    expect([discovery.opens.get(dotGit), turns.length]).toEqual([[], 1]);
    const seen = (await bridge.walkResume())?.gitSeen;
    expect([seen?.heads.has(worktree), seen?.unmerged.has(worktree)]).toEqual([false, false]);
    expect((await gitReads(bothWalks)).heads).toBe(1);
  });

  // A worktree can stop running rules as the session's take of a walk re-syncs, and another one be added at that path
  // while the take waits on the evaluator (`git worktree add` there, which a session folder walk's re-sync sees): what
  // the walk read of the removed worktree is none of the new one's, which the walk after reads as new, and what it read
  // of a worktree that kept running rules stays.
  it("keeps no `HEAD` a walk read of a worktree added again at its path while the session took the walk", async () => {
    const root = await twoBranches();
    git(root, "branch", "third", "main");
    const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const place = join(await workspace(), "kept");
    git(root, "worktree", "add", "--quiet", "--detach", place, "main");
    const kept = await realpath(place);
    roots.push(kept);
    checkouts.register(kept);
    const file = join(kept, "src", "a.py");
    const taking: { listed?: PromiseWithResolvers<void>; turn?: Promise<unknown>; resume?: ReturnType<CodeRuleBridge["walkResume"]> } = {};
    const workingCheckout = (path: string) => {
      taking.listed?.resolve();
      return extra.workingCheckout(path);
    };
    const batches: CodeRuleEditBatch[] = [];
    const auditGeneratedEdits = async (_sessionId: string, batch: CodeRuleEditBatch) => {
      batches.push(batch);
      if (taking.listed === undefined && batch.edits.some(edit => edit.path === repositoryPath(root, file))) {
        await addedAgain(root, worktree);
        roots.push(worktree);
        taking.listed = Promise.withResolvers<void>();
        taking.turn = bridge.checkpoint("turn");
        await taking.listed.promise;
        taking.resume = bridge.walkResume();
      }
      return response(batch);
    };
    const { bridge } = await opened(root, { ...extra, workingCheckout, auditGeneratedEdits }, { checkouts });
    // The walk read both worktrees' `HEAD`s as it began; the first stops running rules as the walk looks at the file.
    discovery.lstats.set(file, [async () => { roots.splice(roots.indexOf(worktree), 1); }]);
    await shell(bridge, () => writeFile(file, "old\nmine\n"), kept);
    await bridge.settleWorktreeWalk();
    const seen = (await taking.resume)?.gitSeen;
    await taking.turn;
    await bridge.settleWorktreeWalk();
    expect([seen?.heads.has(kept), seen?.heads.has(worktree), seen?.unmerged.has(worktree)]).toEqual([true, false, false]);
    // The walk that begins once the new worktree runs rules keeps its `HEAD`, and records the write in it as a first
    // sight does, with no preimage from the removed worktree.
    const third = execFileSync("git", ["rev-parse", "third"], { cwd: root, encoding: "utf8" }).trim();
    expect((await bridge.walkResume())?.gitSeen.heads.get(worktree)).toBe(third);
    // Its first read is its baseline, as of any worktree new to the session (#534): nothing of the removed worktree is
    // a preimage, and a write there after is measured from the new worktree's text.
    expect(recordedIn(root, worktree, batches)).toEqual([]);
    expect(await writtenThere(bridge, worktree, () => batches)).toEqual([["a.py", "old\nmine\n"]]);
  });

  // A session folder walk re-syncs the worktrees while a walk of the other worktrees reads them, so a worktree the walk
  // has read can stop running rules, and another one be added at its path, before the session takes the walk: what the
  // walk found of the removed worktree is none of the new one's, which the walk after reads as new.
  it("reads as new a worktree added again at its path while a walk of the other worktrees ran", async () => {
    const root = await twoBranches();
    git(root, "branch", "third", "main");
    const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const place = join(await workspace(), "kept");
    git(root, "worktree", "add", "--quiet", "--detach", place, "main");
    const kept = await realpath(place);
    roots.push(kept);
    checkouts.register(kept);
    const file = join(kept, "src", "a.py");
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // The walk reads the worktrees in the order the session registered them: the first is read by the time it looks at
    // the file.
    discovery.lstats.set(file, [async () => {
      roots.splice(roots.indexOf(worktree), 1);
      await bridge.checkpoint("turn");
      await addedAgain(root, worktree);
      roots.push(worktree);
      await bridge.checkpoint("turn");
    }]);
    await shell(bridge, () => writeFile(file, "old\nmine\n"));
    await bridge.settleWorktreeWalk();
    expect(discovery.lstats.get(file)).toEqual([]);
    // Its first read is its baseline, as of any worktree new to the session (#534): nothing of the removed worktree is
    // a preimage, and a write there after is measured from the new worktree's text.
    const batches = () => auditGeneratedEdits.mock.calls.map(([, batch]) => batch);
    expect(recordedIn(root, worktree, batches())).toEqual([]);
    expect(await writtenThere(bridge, worktree, batches)).toEqual([["a.py", "old\nmine\n"]]);
  });

  // Worktrees can be added while a walk of the other worktrees runs, and meanwhile a worktree the walk has read stop
  // running rules and another one be added at its path. The walk after shows the session all of them first: the files
  // of the new worktrees, which Git lists as unchanged, cost no Git read in the queue a shell command's result waits on,
  // and the worktree added again is read as new, with no preimage from the one removed.
  it("asks Git nothing of worktrees added while another was added again at its path, and reads that one as new", async () => {
    const root = await twoBranches();
    git(root, "branch", "third", "main");
    const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const place = join(await workspace(), "kept");
    git(root, "worktree", "add", "--quiet", "--detach", place, "main");
    const kept = await realpath(place);
    roots.push(kept);
    checkouts.register(kept);
    const file = join(kept, "src", "a.py");
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const added: string[] = [];
    // The walk reads the worktrees in the order the session registered them: the first is read by the time it looks at
    // the file. The session works in each worktree added.
    discovery.lstats.set(file, [async () => {
      roots.splice(roots.indexOf(worktree), 1);
      await bridge.checkpoint("turn");
      await addedAgain(root, worktree);
      for (const name of ["n1", "n2"]) {
        const at = join(await workspace(), name);
        git(root, "worktree", "add", "--quiet", "--detach", at, "other");
        added.push(await realpath(at));
      }
      roots.push(worktree, ...added);
      for (const checkout of added) checkouts.register(checkout);
      await bridge.checkpoint("turn");
    }]);
    asyncGitCalls.args.length = 0;
    await shell(bridge, () => writeFile(file, "old\nmine\n"));
    await bridge.settleWorktreeWalk();
    expect(discovery.lstats.get(file)).toEqual([]);
    // The one `reflog` of each new worktree is the shared walk's (`gitFirstSightListing`); a session's reading of Git's
    // verdicts starts one more beside its `cat-file`.
    const startedIn = (checkout: string) => {
      const there = asyncGitCalls.args.filter(args => args[args.indexOf("-C") + 1] === checkout);
      return { blobs: there.filter(args => args.includes("cat-file")).length, moves: there.filter(args => args.includes("reflog")).length };
    };
    expect(added.map(startedIn)).toEqual([{ blobs: 0, moves: 1 }, { blobs: 0, moves: 1 }]);
    // Its first read is its baseline, as of any worktree new to the session: a write there after is measured from the
    // new worktree's text.
    const batches = () => auditGeneratedEdits.mock.calls.map(([, batch]) => batch);
    expect(recordedIn(root, worktree, batches())).toEqual([]);
    expect(await writtenThere(bridge, worktree, batches)).toEqual([["a.py", "old\nmine\n"]]);
  });

  // Each start of the walk the sessions of a repository share re-syncs the worktrees for every session watching, so a
  // worktree can stop running rules, and another one be added at its path, while the evaluator weighs a change a walk
  // found in it: when the evaluator then fails, neither what the session saw of the removed worktree nor the change it
  // was to audit there is put back, and the walk after reads the new one as new.
  it("reads as new a worktree added again at its path while the evaluator weighed a walk's change there, then failed", async () => {
    const root = await twoBranches();
    git(root, "branch", "third", "main");
    const { worktree, roots, extra } = await withWorktree(root, join(await workspace(), "w"));
    const file = join(worktree, "src", "a.py");
    const walks = new WorktreeWalks({ gapMs: 0 });
    // Both sessions work in the worktree.
    const other = createBridge(root, { ...auditor(async (_sessionId, batch) => response(batch)), ...extra }, { worktreeWalks: walks, checkouts: workingIn(worktree) });
    const listing: { synced?: PromiseWithResolvers<void> } = {};
    const workingCheckout = (path: string) => {
      listing.synced?.resolve();
      return extra.workingCheckout(path);
    };
    const turns: Array<Promise<unknown>> = [];
    /** Starts `turn`, and waits until this session has looked up the worktrees as `roots` holds them. */
    const listedBy = async (turn: () => Promise<unknown>): Promise<void> => {
      listing.synced = Promise.withResolvers<void>();
      turns.push(turn());
      await listing.synced.promise;
    };
    const batches: CodeRuleEditBatch[] = [];
    const auditGeneratedEdits = async (_sessionId: string, batch: CodeRuleEditBatch) => {
      batches.push(batch);
      if (turns.length > 0 || !batch.edits.some(edit => edit.path === repositoryPath(root, file))) return response(batch);
      // This session's folder walk lets go of the worktree as it begins; the walk the other session asks for finds the
      // new one as it begins.
      roots.length = 0;
      await listedBy(() => bridge.checkpoint("turn"));
      // The other session takes the same walk meanwhile, in the worktree: on Windows `git worktree remove` fails while
      // that take still holds it, and the failure would stay inside this evaluator.
      await other.settleWorktreeWalk();
      await addedAgain(root, worktree);
      roots.push(worktree);
      await listedBy(() => other.checkpoint("turn"));
      throw new Error("evaluator unavailable");
    };
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), ...extra, workingCheckout }, { worktreeWalks: walks, checkouts: workingIn(worktree) });
    for (const [session, sessionId] of [[bridge, "session-1"], [other, "session-2"]] as const) {
      await session.openWorkspace(sessionId);
      await session.checkpoint("turn");
      await session.settleWorktreeWalk();
    }
    await shell(bridge, () => writeFile(file, "old\nviolation\nmine\n"), worktree);
    await bridge.settleWorktreeWalk();
    await Promise.all(turns);
    // The walk that shows this session the new worktree first may be one only the other session asked for: this
    // session's turn asks for its own walk once its folder walk ends, and when that comes before the worktree is added
    // again, its walk runs then and answers it. A settle waits only for the walks its session asked for
    // (`WorktreeWatch.settled`), so the other session's settle waits for the walk that reads the new worktree, which
    // hands this session its part as it ends, and this session's settle then waits for its take of it.
    await other.settleWorktreeWalk();
    await bridge.settleWorktreeWalk();
    // Its first read is its baseline, as of any worktree new to the session (#534): the failed audit of the removed
    // worktree's change is not made of the new one's file, and a write there after is measured from the new one's text.
    // The session kept the text its failed audit was to leave as the evaluator's, so it takes the new file's text at its
    // first sight, with no audit, as for any file the evaluator holds that no agent changed.
    const prefix = `${repositoryPath(root, worktree)}/`;
    expect(batches.flatMap(batch => batch.edits.filter(edit => edit.path.startsWith(prefix)).map(edit => [edit.previousText, edit.generatedText, batch.mode])))
      .toEqual([["old\nviolation\n", "old\nviolation\nmine\n", undefined]]);
    expect(await writtenThere(bridge, worktree, () => batches)).toEqual([["a.py", "old\nmine\n"]]);
  });

  // A checkout inside the session folder can be deleted, or a file can take its folder's place: whichever way a kept
  // checkout's `.git` entry went, the walks after read no `HEAD` of it.
  it("reads no `HEAD` of a checkout it kept once that checkout's `.git` entry is gone", async () => {
    const { root, nested, extra } = await nestedCheckout();
    const { bridge } = await opened(root, extra);
    await shell(bridge, () => writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n"));
    const walk = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    // The session checkout's `HEAD` and the one inside it.
    expect((await gitReads(walk)).heads).toBe(2);
    await removeFolder(nested);
    await walk();
    expect((await gitReads(walk)).heads).toBe(1);
    // A file where its folder stood leaves no `.git` entry there either.
    await writeFile(nested, "a file now\n");
    await walk();
    expect((await gitReads(walk)).heads).toBe(1);
  });

  // A `.git` entry moved aside for a while (a tool that swaps it, a restore) leaves the checkout's folder standing: the
  // walks ask Git nothing of it meanwhile and keep its `HEAD` and unmerged entries as the last walk read them, so once
  // the entry is back they read it as before.
  it("asks Git nothing of a kept checkout while its `.git` entry is away, and reads it again once the entry is back", async () => {
    const { root, nested, extra } = await nestedCheckout();
    const { bridge } = await opened(root, extra);
    await shell(bridge, () => writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n"));
    const walk = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    expect((await gitReads(walk)).heads).toBe(2);
    // The walk that finds the entry gone or back takes the checkout's files again, which its Git verdicts read once
    // each; the kept snapshot adds no read, nor do the walks after.
    await rename(join(nested, ".git"), join(nested, "git-away"));
    expect(await gitReads(walk)).toEqual({ heads: 2, entries: 1 });
    expect(await gitReads(walk)).toEqual({ heads: 1, entries: 0 });
    await rename(join(nested, "git-away"), join(nested, ".git"));
    await walk();
    expect((await gitReads(walk)).heads).toBe(2);
  });

  // A `.git` entry the walk may not look at (a folder whose permissions shut it out for a while) is no absent one: its
  // `HEAD` is read as before, and once the folder opens again the walks still read it.
  it.runIf(process.platform !== "win32" && process.getuid?.() !== 0)("reads the `HEAD` of a kept checkout whose `.git` entry it may not look at for a while", async () => {
    const { root, nested, extra } = await nestedCheckout();
    const { bridge } = await opened(root, extra);
    await shell(bridge, () => writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n"));
    const walk = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    expect((await gitReads(walk)).heads).toBe(2);
    await chmod(nested, 0o000);
    try {
      // The walk that finds the folder shut reads what it can; the one after reads both kept `HEAD`s, the shut one too.
      await walk();
      expect((await gitReads(walk)).heads).toBe(2);
    } finally {
      await chmod(nested, 0o755);
    }
    // The walk that opens the folder again reads its files, as a first read; the walks after read both `HEAD`s.
    await walk();
    expect((await gitReads(walk)).heads).toBe(2);
  });

  // A walk of a worktree the session already knew that reads Git once `git worktree remove` has deleted the worktree's
  // files and its `.git` entry finds each file it saw there deleted, and, with no checkout left for Git to read them
  // against, recorded every deletion. Inside the session's folder the Git of the checkout around the worktree answers,
  // and its `HEAD`, which lacks those files, took them as Git's.
  it("records nothing of a worktree the session knew whose files and `.git` entry went before its walk read Git", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // The worktree's folder stands, so the session still walks it.
    await removeFolder(join(worktree, "src"));
    await rm(join(worktree, ".git"));
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  // The look for the `.git` entry finds it, so Git's verdicts judge the deletion as any other.
  it("records a deletion in a worktree the session knew whose `.git` entry stays", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shellInWorktree(bridge, () => rm(join(worktree, "src", "a.py")), worktree);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([[[{
      path: repositoryPath(root, join(worktree, "src", "a.py")), language: "python",
      previousReadError: "Source was deleted without a captured preimage", deleted: true,
    }], undefined]]);
  });

  // A walk shows the session first each file of a folder the last walk could not read, as of a worktree new to it: only
  // the session's own write there is a change of its, here a command's that ran in the worktree.
  it("records nothing of a worktree whose `.git` entry went before a walk that first read a folder there read Git", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep"));
    discovery.directories.set(join(worktree, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shell(bridge, async () => {
      await writeFile(join(worktree, "deep", "new.py"), "violation\n");
      await rm(join(worktree, ".git"));
    }, worktree);
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  // A write no session made there, after the session began, is no agent's change: audited once in Log.
  it("audits nothing of a write no session made that a walk first reading a folder of a worktree finds there", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep"));
    discovery.directories.set(join(worktree, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await writeFile(join(worktree, "deep", "new.py"), "violation\n");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    expect(bridge.observedDigest(relative(root, join(worktree, "deep", "new.py")).split(sep).join("/"))).toBe(createHash("sha256").update("violation\n").digest("hex"));
  });

  it("records a write a walk that first reads a folder of a worktree finds there, its `.git` entry kept", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep"));
    discovery.directories.set(join(worktree, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shell(bridge, () => writeFile(join(worktree, "deep", "new.py"), "violation\n"), worktree);
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => edit.path), batch.mode])).toEqual([
      [[repositoryPath(root, join(worktree, "deep", "new.py"))], undefined],
    ]);
  });

  /**
   * A session opened beside two worktrees of `root` on `other` that it works in, the walk's baseline taken, with a write
   * in `writer`'s `src/a.py` by its call running there, which `startedFromTheLook` ends. `other` is the worktree a case
   * then changes.
   */
  async function besideAWrite(root: string) {
    const { worktree: writer, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", "--detach", place, "other");
    const other = await realpath(place);
    roots.push(other);
    checkouts.register(other);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await bridge.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, writer);
    await writeFile(join(writer, "src", "a.py"), "old\nviolation\nmine\n");
    return { writer, other, bridge, auditGeneratedEdits };
  }

  /**
   * The Git processes started in `checkout` from the walk's look for its `.git` entry on, which comes once Git has
   * answered there for a walk that finds a file of it gone; `act` runs as the look comes. The walk begins as the call
   * `besideAWrite` began ends, so it finds that call's write too.
   */
  async function startedFromTheLook(bridge: CodeRuleBridge, checkout: string, act: () => Promise<void>) {
    let looked: number | undefined;
    discovery.lstats.set(join(checkout, ".git"), [async () => {
      await act();
      looked = asyncGitCalls.args.length;
    }]);
    await bridge.finish("shell-1");
    await bridge.settleWorktreeWalk();
    // Scope to the walk `finish` started: once it drops `checkout`'s edits, a subsequent turn-end walk still reads
    // `HEAD` for still-registered worktrees.
    const startedThere = asyncGitCalls.args.slice(looked).filter(args => args[args.indexOf("-C") + 1] === checkout);
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    return { looked: looked !== undefined, startedThere };
  }

  /** The one batch a walk audits: the session's write `besideAWrite` made, its preimage recovered from `HEAD`. */
  function writeAudited(root: string, writer: string) {
    return [[[{
      path: repositoryPath(root, join(writer, "src", "a.py")), language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nmine\n",
    }], undefined]];
  }

  // A walk recovers the preimage of each write it keeps from the Git of that write's checkout. A worktree being removed
  // gives it no edit, so no Git starts there to recover a preimage.
  it("starts no Git in a worktree whose `.git` entry went once Git answered, recovering another worktree's preimage", async () => {
    const root = await twoBranches();
    const { writer, other: removed, bridge, auditGeneratedEdits } = await besideAWrite(root);
    await writeFile(join(removed, "src", "a.py"), "old\nviolation\ntheirs\n");
    await rm(join(removed, "src", "new.py"));
    expect(await startedFromTheLook(bridge, removed, () => rm(join(removed, ".git")))).toEqual({ looked: true, startedThere: [] });
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual(writeAudited(root, writer));
  });

  // Nor does a worktree whose every change Git wrote: none of them is audited.
  it("starts no Git in a worktree whose changes Git wrote, recovering another worktree's preimage", async () => {
    const root = await twoBranches();
    const { writer, other: switched, bridge, auditGeneratedEdits } = await besideAWrite(root);
    // `main` lacks `src/new.py`, so the walk looks for the `.git` entry there.
    git(switched, "checkout", "--quiet", "--detach", "main");
    expect(await startedFromTheLook(bridge, switched, async () => {})).toEqual({ looked: true, startedThere: [] });
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual(writeAudited(root, writer));
  });

  it("reports no deletions for a worktree removed while its own walk ran, with no other walk between", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const walk = holdDiscovery("directories", join(worktree, "src"));
    await bridge.checkpoint("turn");
    const { settled } = await worktreeWalkHeld(bridge, walk);
    git(root, "worktree", "remove", worktree);
    walk.release();
    await settled;
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });
});
