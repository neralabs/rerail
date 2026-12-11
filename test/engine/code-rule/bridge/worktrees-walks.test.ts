import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, writeFileSync } from "node:fs";
import { appendFile, lstat, mkdir, readFile, realpath, rename, rm, writeFile } from "node:fs/promises";
import { basename, join, relative, resolve, sep } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { CodeRuleBridge } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleEditBatch, CodeRuleAuditor } from "../../../../src/engine/code-rule/code-rule.js";
import type { IgnoreRulesChange } from "../../../../src/engine/code-rule/ignore-rule-files.js";
import { WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import type { SessionCheckouts } from "../../../../src/engine/code-rule/attribution/registrations.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { asyncGitCalls, discovery, listings } from "./support/bridge-mocks.js";
import { agentEdits, auditor, awaitClockAfter, checkoutsAt, commitAll, createBridge, directories, git, gitReads, modifyDeleteBranches, opened, passes, registerBridgeCleanup, repositoryPath, response, shell, shellInWorktree, twoBranches, unattributedBatches, withWorktree, workingIn, workspace } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

describe("CodeRuleBridge and every worktree of the repository", () => {
  it("audits a shell write in a worktree outside the session's folder", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: repositoryPath(root, join(worktree, "src", "a.py")), language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nmine\n" }],
    ]);
  });

  // Once a shared walk's snapshot agrees with what the session saw of a file in another worktree, the session keeps no
  // observation of its own (`#observe`). A suspension read only the session's own, so it recorded each such held file as
  // gone: the reopened session read back no text of it, and took another writer's change made meanwhile as its baseline.
  it("holds the files it edited in another worktree across a suspension, once a shared snapshot agrees with them", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const [changed, kept] = [join(worktree, "src", "a.py"), join(worktree, "src", "b.py")];
    const { bridge } = await opened(root, extra, { checkouts });
    await shellInWorktree(bridge, async () => {
      await writeFile(changed, "old\nviolation\nmine\n");
      await writeFile(kept, "b = 1\n");
    }, worktree);
    const resume = await bridge.walkResume();
    await bridge.close();
    const digest = (text: string) => createHash("sha256").update(text).digest("hex");
    expect([changed, kept].map(file => resume?.held.get(repositoryPath(root, file))?.digest)).toEqual([digest("old\nviolation\nmine\n"), digest("b = 1\n")]);
    // Another writer, while the session is suspended. The reopened session works in the worktree again; its walk has no
    // read before it to tell the change from, so no session made it and none records it; the session, which held its
    // text, takes the file's text as another writer's, with no audit of its own (#1617).
    await writeFile(changed, "old\nviolation\nmine\ntheirs\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const second = createBridge(root, { ...auditor(auditGeneratedEdits), ...extra }, {
      worktreeWalkGapMs: 0,
      checkouts: workingIn(worktree),
      ...(resume === undefined ? {} : { resume }),
    });
    await second.openWorkspace("session-1");
    await second.checkpoint("turn");
    await second.settleWorktreeWalk();
    // The unchanged file's text was read back as the session opened, so its later shell edit there is measured from it.
    await shellInWorktree(second, () => writeFile(kept, "b = 1\ntheirs\n"), worktree);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path: repositoryPath(root, kept), language: "python", previousText: "b = 1\n", generatedText: "b = 1\ntheirs\n" }], undefined],
    ]);
  });

  // #535: the session that wrote a file in a worktree it works in from the shell was never steered on it. The call that
  // ran there is the first to work in it, and registers it.
  it("steers a shell write in another worktree made by a call that ran there, as one in its own folder", async () => {
    const root = await twoBranches();
    const { worktree, extra } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra);
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), join(worktree, "src"));
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => edit.path), batch.mode, batch.attributed?.attribution])).toEqual([
      [[repositoryPath(root, join(worktree, "src", "a.py"))], undefined, "writer"],
      [["src/a.py"], undefined, "writer"],
    ]);
  });

  // Review of #738 (F2): the walk hands a change over once, so a rejected audit has to wait for the retry itself.
  it("audits the session's change in another worktree again at the next walk when the evaluator rejected its audit", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    auditGeneratedEdits.mockRejectedValueOnce(new Error("evaluator busy"));
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree).catch(() => undefined);
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const path = repositoryPath(root, join(worktree, "src", "a.py"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => edit.path), batch.mode, batch.attributed?.attribution]))
      .toEqual([[[path], undefined, "writer"], [[path], undefined, "writer"]]);
  });

  // A walk leaves a source to the walk after a shell command of the session still running ends, as that command may be
  // part way through writing it. The command ran across a change in another worktree, but a call running in another
  // checkout never claims a change there (C9): once it ends, the change is no agent's, audited once in Log.
  it("records as unattributed, once a command of the session running elsewhere ends, a change no session made in another worktree meanwhile", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const recorded = () => auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => edit.path), batch.mode, batch.attributed?.attribution]);
    await bridge.begin("shell-long", effectOf("Bash", { command: "./long.sh" }), { command: "./long.sh" }, undefined, root);
    await writeFile(join(worktree, "src", "a.py"), "old\nviolation\nother\n");
    // Another command's result walks while the first still runs, as Claude Code runs a turn's commands side by side.
    await bridge.begin("shell-short", effectOf("Bash", { command: "ls" }), { command: "ls" }, undefined, root);
    await bridge.finish("shell-short");
    await bridge.settleWorktreeWalk();
    expect(recorded()).toEqual([]);
    await bridge.finish("shell-long");
    await bridge.settleWorktreeWalk();
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(recorded()).toEqual([[[repositoryPath(root, join(worktree, "src", "a.py"))], "log", "unattributed"]]);
  });

  // The walk that leaves the change to the walk after the long command keeps the call that made it for that worktree:
  // the long command runs elsewhere, so only that call can claim the change there.
  it("steers the session, once a command of it running elsewhere ends, on its call's shell write in another worktree meanwhile", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const recorded = () => auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => edit.path), batch.mode, batch.attributed?.attribution]);
    await bridge.begin("shell-long", effectOf("Bash", { command: "./long.sh" }), { command: "./long.sh" }, undefined, root);
    await bridge.begin("shell-w", effectOf("Bash", { command: "./w.sh" }), { command: "./w.sh" }, undefined, worktree);
    await writeFile(join(worktree, "src", "a.py"), "old\nviolation\nother\n");
    await bridge.finish("shell-w");
    await bridge.settleWorktreeWalk();
    expect(recorded()).toEqual([]);
    await bridge.finish("shell-long");
    await bridge.settleWorktreeWalk();
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(recorded()).toEqual([[[repositoryPath(root, join(worktree, "src", "a.py"))], undefined, "writer"]]);
  });

  // A read that gave up on a path (one gone as it looked, perhaps moved) saw none of what was written there: the call
  // that wrote it claims it at the read that tries again.
  it("steers the session on its call's shell write in another worktree that the walk at its result gave up on", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const file = join(worktree, "src", "a.py");
    let gone = false;
    const view = {
      acceptsPath: () => true,
      ignoresPath: (path: string) => {
        if (gone && resolve(root, path) === file) {
          gone = false;
          throw Object.assign(new Error(`ENOENT: gone, lstat '${file}'`), { code: "ENOENT", syscall: "lstat", path: file });
        }
        return false;
      },
    };
    const { bridge, auditGeneratedEdits } = await opened(root, { ...extra, walkView: () => view }, { checkouts });
    const recorded = () => auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => `${edit.deleted === true ? "deleted" : "written"} ${edit.path}`), batch.mode, batch.attributed?.attribution]);
    await bridge.begin("shell-w", effectOf("Bash", { command: "./w.sh" }), { command: "./w.sh" }, undefined, worktree);
    await writeFile(file, "old\nviolation\nother\n");
    gone = true;
    await bridge.finish("shell-w");
    await bridge.settleWorktreeWalk();
    expect(gone).toBe(false);
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    // The read that gave up took the file as gone, stamped by its folder before the call began: a deletion no agent made,
    // audited in Log. The read that tries again finds it written while the session's call ran there.
    expect(recorded()).toEqual([
      [[`deleted ${repositoryPath(root, file)}`], "log", "unattributed"],
      [[`written ${repositoryPath(root, file)}`], undefined, "writer"],
    ]);
  });

  // A call running in another checkout never claims a change (C9): the write is no agent's, audited once in Log.
  it("records as unattributed a shell write in another worktree made by a call that ran elsewhere", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), root);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.mode, batch.attributed])).toEqual([["log", { attribution: "unattributed", logReason: "unattributed", origin: "unknown" }]]);
  });

  it("measures a shell edit to a file changed before the session, in a worktree inside its folder, from the text first seen", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(root, "wt"));
    const path = join(worktree, "src", "a.py");
    await writeFile(path, "old\nviolation\nlocal\n");
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shellInWorktree(bridge, () => writeFile(path, "old\nviolation\nlocal\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "wt/src/a.py", language: "python", previousText: "old\nviolation\nlocal\n", generatedText: "old\nviolation\nlocal\nmine\n" }],
    ]);
  });

  it("puts in checkpoint's answer a worktree whose Git did not list the files changed before the session in time, and lists them again off the walks' path", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(root, "wt"));
    const path = join(worktree, "src", "a.py");
    await writeFile(path, "old\nviolation\nlocal\n");
    await awaitClockAfter(path);
    // The worktree's first walk's listing runs past its time limit; the one asked again answers.
    listings.late.push(worktree);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    expect((await bridge.checkpoint("turn")).failures).toEqual([
      expect.objectContaining({ code: "source-incomplete", message: "wt: Git did not list the checkout's changed files in time" }),
    ]);
    await bridge.settleWorktreeWalk();
    await bridge.settleListingsAgain();
    await shellInWorktree(bridge, () => writeFile(path, "old\nviolation\nlocal\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "wt/src/a.py", language: "python", previousText: "old\nviolation\nlocal\n", generatedText: "old\nviolation\nlocal\nmine\n" }],
    ]);
  });

  it("records a shell edit of a file a modify/delete conflict in another worktree left as it was, where that worktree's walk found no change", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "gone.py"), "gone\n");
    git(root, "init", "--quiet", "--initial-branch=main");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "seed");
    git(root, "switch", "--quiet", "-c", "other");
    await rm(join(root, "src", "gone.py"));
    git(root, "commit", "--quiet", "-am", "other");
    git(root, "switch", "--quiet", "-c", "kept", "main");
    await writeFile(join(root, "src", "gone.py"), "gone\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    git(root, "switch", "--quiet", "main");
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"), "kept");
    const path = join(worktree, "src", "gone.py");
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // Both calls run in the worktree, so the merge's writes would be the session's were they not Git's.
    await shellInWorktree(bridge, () => { try { git(worktree, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } }, worktree);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shellInWorktree(bridge, () => writeFile(path, "gone\nours\nmine\n"), worktree);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path: repositoryPath(root, path), language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }], undefined],
    ]);
  });

  /**
   * A worktree outside the session's folder, which the session works in, with a repository of its own in its `lib`
   * (`modifyDeleteBranches`), which owns its files.
   */
  async function checkoutInWorktree({ both = false } = {}) {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const nested = join(worktree, "lib");
    await modifyDeleteBranches(nested, both);
    await awaitClockAfter(join(nested, "src", "gone.py"), join(nested, "src", "both.py"));
    const sourceRoot = (path: string) => resolve(root, path).startsWith(`${nested}${sep}`) ? nested : extra.sourceRoot(path);
    return { root, nested, extra: { ...extra, sourceRoot }, checkouts };
  }
  /** Merges `other` in `nested`, which stops on the modify/delete conflict and leaves its unmerged entries. */
  const stopMerge = (nested: string) => () => {
    expect(() => git(nested, "merge", "--quiet", "other")).toThrow();
    expect(execFileSync("git", ["ls-files", "--unmerged"], { cwd: nested, encoding: "utf8" })).not.toBe("");
  };

  const eitherWay = [["", false], [", once a walk has found a change there", true]] as const;
  /**
   * With `earlier`, a shell write the worktrees' walk finds in `nested` first, which no later assertion counts. Each
   * call of the cases below runs in `nested`, so what Git does not write there is the session's.
   */
  async function openedOn(root: string, nested: string, extra: Partial<CodeRuleAuditor>, checkouts: SessionCheckouts, earlier: boolean) {
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    if (earlier) await shellInWorktree(bridge, () => writeFile(join(nested, "src", "note.py"), "mine\n"), nested);
    auditGeneratedEdits.mockClear();
    return { bridge, auditGeneratedEdits };
  }

  it.each(eitherWay)("records a shell edit of a file a modify/delete conflict left as it was, in a checkout inside another worktree%s", async (_name, earlier) => {
    const { root, nested, extra, checkouts } = await checkoutInWorktree();
    const path = join(nested, "src", "gone.py");
    const { bridge, auditGeneratedEdits } = await openedOn(root, nested, extra, checkouts, earlier);
    await shellInWorktree(bridge, stopMerge(nested), nested);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shellInWorktree(bridge, () => writeFile(path, "gone\nours\nmine\n"), nested);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path: repositoryPath(root, path), language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }], undefined],
    ]);
  });

  /**
   * What `auditGeneratedEdits` audited as no agent's change (#1617): nothing at a checkout's first sight, its baseline,
   * and once a walk has read the checkout (`earlier`), Git's change in one audit in Log, measured from what it replaced.
   */
  function gitAudited(auditGeneratedEdits: Parameters<typeof unattributedBatches>[0], earlier: boolean, edits: readonly unknown[]) {
    expect(unattributedBatches(auditGeneratedEdits).map(batch => [batch.mode, batch.edits])).toEqual(earlier ? [["log", edits]] : []);
    expect(agentEdits(auditGeneratedEdits)).toEqual([]);
  }
  const MERGED_BOTH = (root: string, nested: string) => ({
    path: repositoryPath(root, join(nested, "src", "both.py")), language: "python", previousText: "1\n2\n3\n4\n5\n6\nours\n",
  });
  const SWITCHED = (root: string, nested: string) => [
    { ...MERGED_BOTH(root, nested), generatedText: "theirs\n2\n3\n4\n5\n6\n7\n" },
    { path: repositoryPath(root, join(nested, "src", "gone.py")), language: "python", deleted: true, previousReadError: "Source was deleted without a captured preimage" },
  ];

  it.each(eitherWay)("audits what a merge wrote beside a modify/delete conflict once, as no agent's change, in a checkout inside another worktree%s", async (_name, earlier) => {
    const { root, nested, extra, checkouts } = await checkoutInWorktree({ both: true });
    const { bridge, auditGeneratedEdits } = await openedOn(root, nested, extra, checkouts, earlier);
    await shellInWorktree(bridge, stopMerge(nested), nested);
    expect(await readFile(join(nested, "src", "both.py"), "utf8")).toBe("theirs\n2\n3\n4\n5\n6\nours\n");
    gitAudited(auditGeneratedEdits, earlier, [{ ...MERGED_BOTH(root, nested), generatedText: "theirs\n2\n3\n4\n5\n6\nours\n" }]);
  });

  it.each(eitherWay)("audits what a branch switch wrote or removed once, as no agent's change, in a checkout inside another worktree%s, and a file written and committed after it from the branch's text", async (_name, earlier) => {
    const { root, nested, extra, checkouts } = await checkoutInWorktree({ both: true });
    const path = join(nested, "src", "both.py");
    const { bridge, auditGeneratedEdits } = await openedOn(root, nested, extra, checkouts, earlier);
    await shellInWorktree(bridge, () => git(nested, "switch", "--quiet", "other"), nested);
    gitAudited(auditGeneratedEdits, earlier, SWITCHED(root, nested));
    auditGeneratedEdits.mockClear();
    // Measured from `other`'s blob only by the `HEAD` the switch left: read before the worktrees' walk, each time.
    await shellInWorktree(bridge, async () => {
      await writeFile(path, "theirs\n2\n3\n4\n5\n6\n7\nmine\n");
      git(nested, "commit", "--quiet", "-am", "mine");
    }, nested);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path: repositoryPath(root, path), language: "python", previousText: "theirs\n2\n3\n4\n5\n6\n7\n", generatedText: "theirs\n2\n3\n4\n5\n6\n7\nmine\n" }], undefined],
    ]);
  });

  /** `extra` with a `workingCheckout` that throws while `failing.on`, as an auditor that cannot look up a checkout does. */
  function failingCheckouts(extra: Partial<CodeRuleAuditor>) {
    const failing = { on: false };
    const workingCheckout = (path: string) => {
      if (failing.on) throw new Error("no checkout could be looked up");
      return extra.workingCheckout!(path);
    };
    return { extra: { ...extra, workingCheckout }, failing };
  }
  /** Walks while the session cannot look up the checkouts it works in, so it takes no part, and the shared walk drops what it kept of them. */
  async function walkUnlisted(bridge: CodeRuleBridge, failing: { on: boolean }): Promise<void> {
    failing.on = true;
    try {
      await shellInWorktree(bridge, () => undefined);
    } finally {
      failing.on = false;
    }
  }

  /**
   * Runs `run` as a shell call, in `cwd` where given, and the one walk of the other worktrees its finish asks for, as a
   * call followed by another in one turn has.
   */
  async function shellThenWalk(bridge: CodeRuleBridge, run: () => void | Promise<void>, cwd?: string): Promise<void> {
    await shell(bridge, run, cwd);
    await bridge.settleWorktreeWalk();
  }

  it.each(eitherWay)("records a shell edit of a file a modify/delete conflict left as it was, in a checkout inside another worktree whose walk dropped what it kept%s", async (_name, earlier) => {
    const { root, nested, extra: working, checkouts } = await checkoutInWorktree();
    const { extra, failing } = failingCheckouts(working);
    const path = join(nested, "src", "gone.py");
    const { bridge, auditGeneratedEdits } = await openedOn(root, nested, extra, checkouts, earlier);
    await walkUnlisted(bridge, failing);
    await shellThenWalk(bridge, stopMerge(nested), nested);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shellThenWalk(bridge, () => writeFile(path, "gone\nours\nmine\n"), nested);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path: repositoryPath(root, path), language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }], undefined],
    ]);
  });

  it.each(eitherWay)("audits what a branch switch wrote once, as no agent's change, in a checkout inside another worktree whose walk dropped what it kept%s, and a file written and committed after it from the branch's text", async (_name, earlier) => {
    const { root, nested, extra: working, checkouts } = await checkoutInWorktree({ both: true });
    const { extra, failing } = failingCheckouts(working);
    const path = join(nested, "src", "both.py");
    const { bridge, auditGeneratedEdits } = await openedOn(root, nested, extra, checkouts, earlier);
    await walkUnlisted(bridge, failing);
    await shellThenWalk(bridge, () => git(nested, "switch", "--quiet", "other"), nested);
    gitAudited(auditGeneratedEdits, earlier, SWITCHED(root, nested));
    auditGeneratedEdits.mockClear();
    await shellThenWalk(bridge, async () => {
      await writeFile(path, "theirs\n2\n3\n4\n5\n6\n7\nmine\n");
      git(nested, "commit", "--quiet", "-am", "mine");
    }, nested);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path: repositoryPath(root, path), language: "python", previousText: "theirs\n2\n3\n4\n5\n6\n7\n", generatedText: "theirs\n2\n3\n4\n5\n6\n7\nmine\n" }], undefined],
    ]);
  });

  it("starts no Git process for a checkout inside another worktree until its index file changes, and reads its `HEAD` before one walk only", async () => {
    const { root, nested, extra, checkouts } = await checkoutInWorktree();
    const { bridge } = await opened(root, extra, { checkouts });
    const bothWalks = async () => {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    };
    // Walks that find nothing read the session checkout's `HEAD` and the worktree's, and nothing of the one inside it.
    expect(await gitReads(bothWalks)).toEqual({ heads: 2, entries: 0 });
    // The walks after a write to its index list its entries once, and those after that do not.
    stopMerge(nested)();
    expect(await gitReads(bothWalks)).toEqual({ heads: 2, entries: 1 });
    expect(await gitReads(bothWalks)).toEqual({ heads: 2, entries: 0 });
    // Once a walk has found a change there, the worktrees' walk reads its `HEAD` too, and the session folder's does not.
    await writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n");
    await bothWalks();
    expect(await gitReads(bothWalks)).toEqual({ heads: 3, entries: 0 });
  });

  it("audits a shell edit of a file a modify/delete conflict left as it was, in a checkout inside a session folder that another worktree's folder holds", async () => {
    // The session is in a worktree kept inside the main checkout, which it works in too: a checkout holding the session
    // folder, which the walk of the other checkouts leaves to the session folder's walk.
    const main = await twoBranches();
    git(main, "worktree", "add", "--quiet", "wt", "other");
    const root = await realpath(join(main, "wt"));
    const nested = join(root, "lib");
    await modifyDeleteBranches(nested, false);
    await awaitClockAfter(join(nested, "src", "gone.py"));
    const within = (folder: string, path: string) => resolve(root, path).startsWith(`${folder}${sep}`);
    const { bridge, auditGeneratedEdits } = await opened(root, {
      sourceRoot: path => within(nested, path) ? nested : within(root, path) ? root : main,
      workingCheckout: path => within(nested, path) ? nested : within(root, path) ? root : within(main, path) ? main : undefined,
    }, { checkouts: workingIn(main) });
    // The checkout is the session folder's walk's, though it lies in the main checkout's folder too.
    await shellInWorktree(bridge, stopMerge(nested));
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shellInWorktree(bridge, () => writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([
      [[{ path: "lib/src/gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }], undefined],
    ]);
  });

  // The layout #535 came from: a worktree under the session checkout's ignored `.claude/worktrees/`, the agent `cd`'d in.
  it("steers a shell write in a worktree in a folder the session's checkout ignores, made by a call that ran there", async () => {
    const root = await twoBranches();
    const { worktree, extra } = await withWorktree(root, join(root, ".claude", "worktrees", "w"));
    // The call that ran there is the first to work in it, and registers it.
    const { bridge, auditGeneratedEdits } = await opened(root, {
      ...extra, ignoresPath: (path, directory) => directory && path === ".claude",
    });
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => edit.path), batch.mode, batch.attributed?.attribution]))
      .toEqual([[[".claude/worktrees/w/src/a.py"], undefined, "writer"]]);
  });

  it("audits a shell write in a worktree in a folder the session's checkout ignores", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(root, ".ignored", "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, {
      ...extra, ignoresPath: (path, directory) => directory && path === ".ignored",
    }, { checkouts });
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits.map(edit => edit.path))).toEqual([[".ignored/w/src/a.py"]]);
  });

  it("answers a command without waiting for the walk of the other worktrees", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    // The session's own walk answers the command, which ran in the worktree; the worktree's change is found behind it.
    expect(await shell(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree)).toEqual([]);
    await bridge.settleWorktreeWalk();
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).toEqual([repositoryPath(root, join(worktree, "src", "a.py"))]);
  });

  it("takes a worktree's first walk as its baseline, though `git worktree add` wrote it after the session opened, and records a later change", async () => {
    const root = await twoBranches();
    const roots: string[] = [];
    const checkouts = workingIn();
    const changes: IgnoreRulesChange[] = [];
    const bridge = createBridge(root, {
      ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))),
      ...checkoutsAt(root, roots),
    }, { worktreeWalkGapMs: 0, checkouts, onIgnoreRulesChanged: change => { changes.push(change); } });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    await writeFile(join(worktree, ".gitignore"), "dist/\n");
    roots.push(worktree);
    checkouts.register(worktree);

    await shellInWorktree(bridge, () => undefined);
    expect(changes).toEqual([]);
    await shellInWorktree(bridge, () => appendFile(join(worktree, ".gitignore"), "scratch/\n"));
    await shell(bridge, () => undefined);
    expect(changes).toEqual([{ path: join(worktree, ".gitignore"), via: "observed", ignoresMore: ["scratch/"] }]);
  });

  // A session that opens beside worktrees Git added before it sees each of them first, and its first sight takes none
  // of their files: none is stamped since it opened. The shared walk still compared each one's index with its HEAD,
  // three Git processes a worktree one after another, and a session takes nothing of a walk until it ends: on Windows
  // 11, beside 104 worktrees, a new session's first walk took 26 to 78 s, and so did its record of a write its own
  // command made in a new worktree meanwhile.
  it("compares no index with HEAD at a session's first sight of a worktree with no file stamped since it opened", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    // A session opened in the same tick of the file clock as Git's checkout takes the worktree's files as stamped since.
    await awaitClockAfter(...readdirSync(join(worktree, "src")).map(name => join(worktree, "src", name)));
    asyncGitCalls.args.length = 0;
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const named = (...words: string[]) => asyncGitCalls.args.filter(args => words.every(word => args.includes(word))).length;
    expect({ moves: named("reflog"), staged: named("diff-index"), marked: named("ls-files", "-v") }).toEqual({ moves: 0, staged: 0, marked: 0 });
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "steer_bad.py"), "violation\n"), worktree);
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).toContain(repositoryPath(root, join(worktree, "src", "steer_bad.py")));
  });

  // The walk lists a worktree once for all the sessions it shows the worktree first. A session open before Git added
  // the worktree takes each of its files at that first sight, as each is stamped since it opened, so the index listings
  // follow the earliest of them, even beside a session opened after Git added it, which takes none.
  it("judges a worktree's files without Git for a session open before Git added it, beside one opened after", async () => {
    const root = await twoBranches();
    const roots: string[] = [];
    const walks = new WorktreeWalks({ gapMs: 0 });
    const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const working = [workingIn(), workingIn()] as const;
    const session = (checkouts: SessionCheckouts) => createBridge(root, {
      ...auditor(audit), ...checkoutsAt(root, roots),
    }, { worktreeWalks: walks, worktreeWalkGapMs: 0, checkouts });
    const [early, late] = [session(working[0]), session(working[1])];
    await early.openWorkspace("session-1");
    await early.checkpoint("turn");
    await early.settleWorktreeWalk();
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    roots.push(worktree);
    // Both sessions work in it.
    for (const checkouts of working) checkouts.register(worktree);
    await awaitClockAfter(...readdirSync(join(worktree, "src")).map(name => join(worktree, "src", name)));
    await late.openWorkspace("session-2");
    asyncGitCalls.args.length = 0;
    await late.checkpoint("turn");
    await late.settleWorktreeWalk();
    await early.settleWorktreeWalk();
    expect({ blobs: asyncGitCalls.args.filter(args => args.includes("cat-file")).length, audits: audit.mock.calls.length }).toEqual({ blobs: 0, audits: 0 });
  });

  // Every file of a worktree Git adds while the session runs is stamped after the session opened, so the session took
  // each one at the worktree's first walk as a change for Git to judge: inside the session's queue, which a shell
  // command's result waits on, a reading of the file's blob (`cat-file`) and of HEAD's moves (`reflog`), Git starts
  // each, for every such worktree and every session watching it. The walk's listing of what Git sees changed in the
  // worktree already says that none of its files was.
  it("asks Git nothing of a worktree it first sees whose Git lists no file as changed", async () => {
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
    roots.push(worktree);
    checkouts.register(worktree);
    asyncGitCalls.args.length = 0;
    await shellInWorktree(bridge, () => undefined);
    const named = (name: string) => asyncGitCalls.args.filter(args => args.includes(name)).length;
    // The one `reflog` is the shared walk's, once for the worktree's first sight (`gitFirstSightListing`); a session's
    // reading starts one more beside its `cat-file`.
    expect({ blobs: named("cat-file"), moves: named("reflog") }).toEqual({ blobs: 0, moves: 1 });
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  // Judged without Git, each file of such a worktree was still taken as a change, and each change is judged on the
  // daemon's thread as the take is applied, its checkout asked once (`sourceRoot`): with eleven worktrees of 100,000
  // files each, two sessions' first sights took 1,100,033 files each and held that thread for minutes, and every hook
  // gave up waiting for the daemon. The walk asks for a checkout only at a `.git` entry it passes.
  it("takes none of the files of a worktree it first sees whose Git lists no file as changed", async () => {
    const root = await twoBranches();
    const roots: string[] = [];
    const checkouts = workingIn();
    const asked: string[] = [];
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const { sourceRoot, workingCheckout } = checkoutsAt(root, roots);
    const bridge = createBridge(root, {
      ...auditor(auditGeneratedEdits),
      sourceRoot: path => {
        asked.push(resolve(root, path));
        return sourceRoot(path);
      },
      workingCheckout,
    }, { worktreeWalkGapMs: 0, checkouts });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    roots.push(worktree);
    checkouts.register(worktree);
    asked.length = 0;
    await shellInWorktree(bridge, () => undefined);
    expect(asked.filter(path => path.startsWith(`${join(worktree, "src")}${sep}`))).toEqual([]);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  // A session lets go of a worktree whose folder went, and one added again at its path is new to it, but the evaluator
  // still holds the text the session's edit left of a file there: the first sight takes the file, though Git's listing
  // leaves it out, as another writer's, with no audit (#1617), and the session's next edit is measured from Git's text.
  it("takes as another writer's a file it edited in a worktree Git removed and added again at its path, which Git's listing leaves out", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    const file = join(worktree, "src", "a.py");
    await bridge.begin("edit-1", effectOf("write", { path: file }), { path: file });
    await writeFile(file, "old\nviolation\nmine\n");
    await bridge.finish("edit-1");
    git(root, "worktree", "remove", "--force", worktree);
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    git(root, "worktree", "add", "--quiet", worktree, "other");
    auditGeneratedEdits.mockClear();
    await shellInWorktree(bridge, () => undefined);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shellInWorktree(bridge, () => writeFile(file, "old\nviolation\nours\n"), worktree);
    expect(agentEdits(auditGeneratedEdits)).toEqual([
      [{ path: repositoryPath(root, file), language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nours\n" }],
    ]);
  });

  // A worktree's first walk is its baseline for every change another writer made there before it (#534), but a change
  // the session's own shell command made there, in a call that ran in the worktree, is the session's edit: each case
  // below has that command, which registers the worktree, make the change the walk's listings must name, or leave to
  // Git's reading.
  it("records a file the session's command added to a worktree before its first walk, which Git lists as untracked", async () => {
    const root = await twoBranches();
    const roots: string[] = [];
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), ...checkoutsAt(root, roots) }, { worktreeWalkGapMs: 0 });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    roots.push(worktree);
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "added.py"), "violation\n"), worktree);
    const path = relative(root, join(worktree, "src", "added.py")).split(sep).join("/");
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      expect.objectContaining({ path, language: "python", generatedText: "violation\n" }),
    ]);
  });

  it("records the session's change in a worktree Git added during the session whose first walk's listing ran past its time", async () => {
    const root = await twoBranches();
    const roots: string[] = [];
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), ...checkoutsAt(root, roots) }, { worktreeWalkGapMs: 0 });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    roots.push(worktree);
    listings.late.push(worktree);
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree);
    const path = relative(root, join(worktree, "src", "a.py")).split(sep).join("/");
    expect(editPaths(auditGeneratedEdits)).toContain(path);
  });

  /**
   * A bridge on `twoBranches`, first `prepare`d, whose session opened before Git added a worktree of `other`. The
   * worktree, and each checkout a case adds to `roots`, owns its files and may run rules; the session walks it once it
   * works there: a call that runs in it, or `checkouts`, registers it. `named` gives a file of the worktree as the
   * session names it. `extra` replaces what the auditor answers beyond its checkouts.
   */
  async function worktreeAddedLater(prepare: (root: string) => Promise<void> = async () => undefined, extra: Partial<CodeRuleAuditor> = {}) {
    const root = await twoBranches();
    await prepare(root);
    const roots: string[] = [];
    const checkouts = workingIn();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), ...extra, ...checkoutsAt(root, roots) }, { worktreeWalkGapMs: 0, checkouts });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    const place = join(await workspace(), "w");
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    roots.push(worktree);
    const named = (file: string): string => relative(root, join(worktree, file)).split(sep).join("/");
    return { root, roots, checkouts, bridge, auditGeneratedEdits, worktree, named };
  }
  /** Each path the auditor was given an edit of. */
  function editPaths(auditGeneratedEdits: { readonly mock: { readonly calls: ReadonlyArray<readonly [string, CodeRuleEditBatch]> } }) {
    return auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path));
  }
  /** Each edit the auditor was given, as its path and its audit's mode. */
  function editModes(auditGeneratedEdits: { readonly mock: { readonly calls: ReadonlyArray<readonly [string, CodeRuleEditBatch]> } }) {
    return auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => [edit.path, batch.mode]));
  }

  // `git ls-files --modified` compares a file with the index, which `git add` made hold it: only the index's comparison
  // with `HEAD` names the file.
  it("records a file the session's command added and staged in a worktree before its first walk", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    await shellInWorktree(bridge, async () => {
      await writeFile(join(worktree, "src", "added.py"), "violation\n");
      git(worktree, "add", "src/added.py");
    }, worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/added.py"));
  });

  // At a first sight, a checkout whose newest move of `HEAD` is a commit holds no file as Git's text: the commit may hold
  // what a command wrote.
  it("records a file the session's command wrote and committed in a worktree before its first walk", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    await shellInWorktree(bridge, async () => {
      await writeFile(join(worktree, "src", "added.py"), "violation\n");
      git(worktree, "add", "src/added.py");
      git(worktree, "commit", "--quiet", "-m", "added");
    }, worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/added.py"));
  });

  it("records a file the session's command changed in a worktree before its first walk whose listing failed", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    asyncGitCalls.failing = "--modified";
    try {
      await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree);
    } finally {
      asyncGitCalls.failing = undefined;
    }
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/a.py"));
  });

  // The walk reads a worktree's files before its Git lists them. A file the session's command changed there, that the
  // walk read and something then put back to HEAD's text before the listing (`git checkout -- <file>`), is one Git names
  // as holding that text, though the walk read the command's.
  it("records a file the session's command changed in a worktree before its first walk, put back to HEAD's text before the walk's listing", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    const file = join(worktree, "src", "a.py");
    asyncGitCalls.before = args => {
      if (!args.includes(worktree) || !args.includes("--modified")) return;
      asyncGitCalls.before = undefined;
      writeFileSync(file, "old\nviolation\n");
    };
    await shellInWorktree(bridge, () => writeFile(file, "old\nviolation\nmine\n"), worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/a.py"));
  });

  // Only a newest move of `HEAD` known to be no commit lets a first sight take the listings for Git's verdicts: a commit
  // may hold what a command wrote, and a reflog Git cannot read does not say.
  it("reads Git's verdicts in the session for a worktree it first sees whose reflog Git cannot read", async () => {
    const { checkouts, bridge, auditGeneratedEdits, worktree } = await worktreeAddedLater();
    asyncGitCalls.failing = "reflog";
    asyncGitCalls.args.length = 0;
    try {
      await shellInWorktree(bridge, () => {
        checkouts.register(worktree);
      });
    } finally {
      asyncGitCalls.failing = undefined;
    }
    expect(asyncGitCalls.args.filter(args => args.includes("cat-file")).length).toBe(1);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("records a file the session's command added and staged in a worktree before its first walk whose listing of the index failed", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    asyncGitCalls.failing = "diff-index";
    try {
      await shellInWorktree(bridge, async () => {
        await writeFile(join(worktree, "src", "added.py"), "violation\n");
        git(worktree, "add", "src/added.py");
      }, worktree);
    } finally {
      asyncGitCalls.failing = undefined;
    }
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/added.py"));
  });

  // `git ls-files --modified` takes a file whose index entry carries either mark as the index holds it, whatever it
  // holds. A sparse checkout marks every file outside its cone skip-worktree.
  it.each(["--skip-worktree", "--assume-unchanged"])("records a file marked %s that the session's command changed in a worktree before its first walk", async mark => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    git(worktree, "update-index", mark, "src/a.py");
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/a.py"));
  });

  // A checkout inside the worktree is listed alone, against its own index, which `git add` made hold the change, and the
  // worktree's own listings name no file of it: only Git's reading of that checkout, against its `HEAD`, finds it.
  it("records a file the session's command changed and staged in a checkout inside a worktree before its first walk", async () => {
    const { roots, bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    const nested = join(worktree, "lib");
    await mkdir(join(nested, "src"), { recursive: true });
    await writeFile(join(nested, "src", "x.py"), "x = 1\n");
    commitAll(nested);
    await shellInWorktree(bridge, async () => {
      await writeFile(join(nested, "src", "x.py"), "x = 1\nviolation\n");
      git(nested, "add", "src/x.py");
      roots.push(nested);
    }, worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("lib/src/x.py"));
  });

  // A checkout inside the worktree has a `HEAD` of its own: the walk lists its index against no other. A clone of the
  // same repository holds the worktree's `HEAD` commit, and its index measured against that commit names other files.
  // No branch of the clone names that commit, so a file holding its text is no file restored from a branch.
  it("records a file the session's command staged in a clone of the same repository inside a worktree before its first walk", async () => {
    const { root, roots, bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    const nested = join(worktree, "lib");
    git(worktree, "clone", "--quiet", "-c", "core.autocrlf=false", root, nested);
    git(nested, "update-ref", "-d", "refs/remotes/origin/other");
    await shellInWorktree(bridge, async () => {
      // The text `other`, the worktree's `HEAD`, holds there, where the clone's `HEAD` is `main`.
      await writeFile(join(nested, "src", "a.py"), "old\nviolation\n");
      git(nested, "add", "src/a.py");
      roots.push(nested);
    }, worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("lib/src/a.py"));
  });

  it("records a file marked assume-unchanged that the session's command changed in a worktree before its first walk whose listing of marked files failed", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    git(worktree, "update-index", "--assume-unchanged", "src/a.py");
    asyncGitCalls.failing = "-v";
    try {
      await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree);
    } finally {
      asyncGitCalls.failing = undefined;
    }
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/a.py"));
  });

  // A binary file of no listed language is observed without a read: it has no read error, and no digest to judge it by.
  it("records nothing of a binary file of no listed language that a worktree Git added during the session holds as committed", async () => {
    const { checkouts, bridge, auditGeneratedEdits, worktree } = await worktreeAddedLater(async root => {
      git(root, "switch", "--quiet", "other");
      await writeFile(join(root, "src", "blob.raw"), "x\0y\n");
      git(root, "add", "src/blob.raw");
      git(root, "commit", "--quiet", "-m", "binary");
      git(root, "switch", "--quiet", "main");
      await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "gone.py"));
    });
    checkouts.register(worktree);
    await shellInWorktree(bridge, () => undefined);
    expect(editModes(auditGeneratedEdits)).toEqual([]);
  });

  // A committed generated source past the byte limit, such as an OpenAPI document, is in every worktree Git adds. Its
  // first sight is no change of the session's, and Git cannot vouch for it (its blob is past the limit too): it is a
  // place the rules could not check, said once, not a change that marks the worktree unchecked, and the command's file
  // beside it is checked.
  it("says a committed source past the byte limit once as a place, not the worktree as unchecked, and audits only the command's file, in a worktree Git added during the session", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater(async root => {
      git(root, "switch", "--quiet", "other");
      await writeFile(join(root, "src", "openapi.py"), "x = 1\n".repeat(200_000));
      git(root, "add", "src/openapi.py");
      git(root, "commit", "--quiet", "-m", "generated");
      git(root, "switch", "--quiet", "main");
      await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "gone.py"));
    });
    const said: string[] = [];
    const turn = async (): Promise<void> => {
      await bridge.settleWorktreeWalk();
      said.push(...(await bridge.checkpoint("turn")).failures.map(failure => failure.message));
    };
    await shell(bridge, () => writeFile(join(worktree, "src", "added.py"), "violation\n"), worktree);
    for (let walk = 0; walk < 3; walk += 1) await turn();
    expect({ edits: editPaths(auditGeneratedEdits), said })
      .toEqual({ edits: [named("src/added.py")], said: [`${named("src/openapi.py")}: Source exceeds 1000000 byte policy limit`] });
  });

  // A committed source holding binary data, which Git's listings leave out as they do any file the index holds: with no
  // text to judge it by, it goes to Git's reading, as at a first sight with no listing.
  it("asks Git of a file of a worktree Git added during the session that its first walk could not read as text", async () => {
    const { checkouts, bridge, auditGeneratedEdits, worktree } = await worktreeAddedLater(async root => {
      git(root, "switch", "--quiet", "other");
      await writeFile(join(root, "src", "bin.py"), "x = 1\0\n");
      git(root, "add", "src/bin.py");
      git(root, "commit", "--quiet", "-m", "binary");
      git(root, "switch", "--quiet", "main");
      await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "gone.py"));
    });
    checkouts.register(worktree);
    asyncGitCalls.args.length = 0;
    await shellInWorktree(bridge, () => undefined);
    const blobs = asyncGitCalls.args.filter(args => args[args.indexOf("-C") + 1] === worktree && args.includes("cat-file"));
    expect({ blobs: blobs.length, recorded: editPaths(auditGeneratedEdits) }).toEqual({ blobs: 1, recorded: [] });
  });

  // The session's reading measures a change in a worktree it knew from the `HEAD` it last saw there, which the walk's
  // listings know nothing of. Git takes a file marked assume-unchanged as the index holds it, so `ls-files --modified` does
  // not name it.
  it("asks Git of a change in a worktree it knew whose walk is the first to read a folder there", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await mkdir(join(worktree, "deep"));
    await writeFile(join(worktree, "deep", "d.py"), "d\n");
    git(worktree, "update-index", "--assume-unchanged", "src/a.py");
    await awaitClockAfter(join(worktree, "deep", "d.py"), join(worktree, "src", "a.py"));
    // Every walk the session's opening makes fails to list the folder.
    const failing = async () => { throw new Error("EMFILE: too many open files"); };
    discovery.directories.set(join(worktree, "deep"), Array.from({ length: 20 }, () => failing));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    discovery.directories.delete(join(worktree, "deep"));
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"), worktree);
    expect(editModes(auditGeneratedEdits)).toContainEqual([repositoryPath(root, join(worktree, "src", "a.py")), undefined]);
  });

  // Only a worktree the session sees for the first time takes the walk's listings: a worktree it knew is read by Git,
  // from the `HEAD` it last saw there, also where its walk is the first to read a folder.
  it("asks Git of the files of a worktree it knew that Git lists as unchanged, where its walk is the first to read a folder there", async () => {
    const root = await twoBranches();
    git(root, "switch", "--quiet", "other");
    await mkdir(join(root, "deep"));
    await writeFile(join(root, "deep", "d.py"), "d\n");
    git(root, "add", "deep/d.py");
    git(root, "commit", "--quiet", "-m", "deep");
    git(root, "switch", "--quiet", "main");
    const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
    await writeFile(join(worktree, "src", "a.py"), "old\n");
    await awaitClockAfter(join(worktree, "deep", "d.py"), join(worktree, "src", "a.py"));
    const failing = async () => { throw new Error("EMFILE: too many open files"); };
    discovery.directories.set(join(worktree, "deep"), Array.from({ length: 20 }, () => failing));
    const { bridge } = await opened(root, extra, { checkouts });
    discovery.directories.delete(join(worktree, "deep"));
    asyncGitCalls.args.length = 0;
    await shellInWorktree(bridge, () => { git(worktree, "checkout", "--", "src/a.py"); });
    expect(asyncGitCalls.args.filter(args => args.includes("cat-file")).length).toBeGreaterThan(0);
  });

  /** Has the session observe the file at `path` through a write tool call that leaves it as it was: it audits nothing. */
  async function observedByCall(bridge: CodeRuleBridge, path: string): Promise<void> {
    await bridge.begin("write-1", effectOf("write", { path }), { path });
    await bridge.finish("write-1");
  }

  // A session its runtime suspended carries over the `HEAD` it read of each worktree (`SessionWalkResume.gitSeen`), also
  // of one Git removed meanwhile, and never read the `HEAD` of the worktree added there again. Knowing a `HEAD` of the
  // checkout, a first sight sends a deletion there to Git's reading, which judges it against the kept `HEAD`: here the
  // worktree was added again at that commit, so it records the deletion. A session that saw the worktree's folder go let
  // go of its `HEAD` with it (`#forgetWorktrees`).
  it("records a file it saw in a worktree removed while the session was suspended and added again at one commit, that its command deleted before the next walk", async () => {
    const root = await twoBranches();
    const place = join(await workspace(), "w");
    const { worktree, extra, checkouts } = await withWorktree(root, place);
    const { bridge } = await opened(root, extra, { checkouts });
    const resume = await bridge.walkResume();
    await bridge.close();
    expect(resume?.gitSeen.heads.has(worktree)).toBe(true);
    git(root, "worktree", "remove", worktree);
    // The reopened session works in no checkout but its own until its calls work in the worktree again.
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const second = createBridge(root, { ...auditor(auditGeneratedEdits), ...extra }, {
      worktreeWalkGapMs: 0,
      ...(resume === undefined ? {} : { resume }),
    });
    await second.openWorkspace("session-1");
    await second.checkpoint("turn");
    await second.settleWorktreeWalk();
    git(root, "worktree", "add", "--quiet", place, "other");
    const notes = join(worktree, "src", "notes.py");
    await writeFile(notes, "notes\n");
    await observedByCall(second, notes);
    await shellInWorktree(second, () => rm(notes), worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(repositoryPath(root, notes));
  });

  // A deletion neither listing names is of a path neither the index nor `HEAD` holds, which a reading with no `HEAD`
  // known before takes for Git's too (`removedByGit`).
  it("takes a file it saw in a worktree Git added during the session that a command deleted before its first walk for Git's, reading no blob", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater();
    const notes = join(worktree, "src", "notes.py");
    await writeFile(notes, "notes\n");
    await observedByCall(bridge, notes);
    asyncGitCalls.args.length = 0;
    await shellInWorktree(bridge, () => rm(notes));
    const started = (name: string) => asyncGitCalls.args.filter(args => args.includes(name)).length;
    // The one `reflog` is the shared walk's (`gitFirstSightListing`): with no change left to ask of the checkout, the
    // session starts no reading of Git's verdicts, which would start another.
    expect({ deleted: editModes(auditGeneratedEdits).filter(([path]) => path === named("src/notes.py")), blobs: started("cat-file"), moves: started("reflog") })
      .toEqual({ deleted: [], blobs: 0, moves: 1 });
  });

  /** A `prepare` of `worktreeAddedLater` that has Git ignore `pattern` in every worktree of the repository. */
  function excluding(pattern: string): (root: string) => Promise<void> {
    return async root => {
      await mkdir(join(root, ".git", "info"), { recursive: true });
      await appendFile(join(root, ".git", "info", "exclude"), `${pattern}\n`);
    };
  }

  // A person who turned 'Follow .gitignore' off has the files Git ignores read: the auditor here ignores none, as such a
  // lane's `ignoresPath` answers. Git's listings for a first sight leave out every file Git ignores and the index does
  // not hold, so only a file Git names as holding `HEAD`'s text may be taken for Git's.
  it("records a source Git ignores that the session's command wrote in a worktree before its first walk, where the session reads ignored files", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater(excluding("src/ignored.py"));
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "ignored.py"), "violation\n"), worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/ignored.py"));
  });

  // With 'Follow .gitignore' on, no walk observes a file Git ignores, a new worktree's as any other's; the command's file
  // Git does not ignore is recorded, so the case sees the take happen.
  it("records only the file Git does not ignore of two the session's command wrote in a worktree before its first walk, where the session follows .gitignore", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater(excluding("src/ignored.py"), {
      ignoresPath: (path, directory) => !directory && basename(path) === "ignored.py",
    });
    await shellInWorktree(bridge, async () => {
      await writeFile(join(worktree, "src", "ignored.py"), "violation\n");
      await writeFile(join(worktree, "src", "kept.py"), "violation\n");
    }, worktree);
    expect(editPaths(auditGeneratedEdits)).toEqual([named("src/kept.py")]);
  });

  // Where Git ignores case (`core.ignorecase`, set on every Windows and macOS volume that does), it takes `src/A.py` for
  // the index's `src/a.py`: `ls-files --others` leaves it out and `--modified` names it as the index does. On a volume
  // that keeps case apart (Linux) the setting alone makes Git do the same.
  it("records a file the session's command renamed to another case and changed in a worktree before its first walk, where Git ignores case", async () => {
    const { bridge, auditGeneratedEdits, worktree, named } = await worktreeAddedLater(async root => {
      git(root, "config", "core.ignorecase", "true");
    });
    await shellInWorktree(bridge, async () => {
      await rename(join(worktree, "src", "a.py"), join(worktree, "src", "A.py"));
      await writeFile(join(worktree, "src", "A.py"), "old\nviolation\nmine\n");
    }, worktree);
    expect(editPaths(auditGeneratedEdits)).toContain(named("src/A.py"));
  });

  it("walks a worktree inside the session's folder once", async () => {
    const root = await twoBranches();
    const { worktree, extra, checkouts } = await withWorktree(root, join(root, "wt"));
    const { bridge, auditGeneratedEdits } = await opened(root, extra, { checkouts });
    await shellInWorktree(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).toEqual(["wt/src/a.py"]);
  });

});
