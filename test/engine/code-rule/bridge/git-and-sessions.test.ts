import { execFileSync } from "node:child_process";
import { appendFile, mkdtemp, readFile, rm, utimes, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { RepositoryClaims } from "../../../../src/engine/code-rule/attribution/claims.js";
import type { CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { asyncGitCalls, batchWrites, discovery } from "./support/bridge-mocks.js";
import { auditor, awaitClockAfter, checkoutsAt, commitAll, createBridge, directories, git, gitReads, listsBranches, modifyDeleteBranches, nestedCheckout, opened, passes, readsHead, registerBridgeCleanup, response, shell, twoBranches, whileVerdictsRead, workingIn, workspace } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

describe("CodeRuleBridge and Git's own writes under core.autocrlf", () => {
  /** `twoBranches` with `core.autocrlf=true`, as Git for Windows' installer sets it, its files checked out again in CRLF. */
  async function crlfBranches(): Promise<string> {
    const root = await twoBranches();
    git(root, "config", "core.autocrlf", "true");
    await rm(join(root, "src", "a.py"));
    await rm(join(root, "src", "gone.py"));
    git(root, "checkout", "--", ".");
    await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "gone.py"));
    return root;
  }

  it("audits nothing a checkout wrote with CRLF line breaks", async () => {
    const root = await crlfBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await expect(shell(bridge, () => git(root, "checkout", "--quiet", "other"))).resolves.toEqual([]);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("audits nothing restored from another branch with CRLF line breaks", async () => {
    const root = await crlfBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await expect(shell(bridge, () => git(root, "checkout", "other", "--", "src/a.py"))).resolves.toEqual([]);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("audits a shell write with an LF line a checkout never writes, though another branch holds its text with LF", async () => {
    const root = await crlfBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    // `other` holds "old\nviolation\n", which a checkout here writes with a CRLF after each line.
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\r\nviolation\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\r\n", generatedText: "old\r\nviolation\n" }],
    ]);
  });

  it("gives a shell write the preimage Git holds, in the CRLF line breaks the file held it in", async () => {
    const root = await crlfBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\r\nmine\r\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\r\n", generatedText: "old\r\nmine\r\n" }],
    ]);
  });

  it("audits a shell write that gives an LF file CRLF line breaks where Git would never write them", async () => {
    const root = await twoBranches();
    // As on macOS and Linux, and on Windows set up to check files out as they are stored.
    git(root, "config", "core.autocrlf", "false");
    git(root, "config", "core.eol", "lf");
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\r\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\n", generatedText: "old\r\n" }],
    ]);
  });

  it("credits Git with CRLF line breaks an eol attribute or a text file under core.eol=crlf has it write", async () => {
    for (const setup of [
      { attributes: "*.py eol=crlf\n", eol: "lf" },
      { attributes: "*.py text\n", eol: "crlf" },
    ]) {
      const root = await twoBranches();
      git(root, "config", "core.autocrlf", "false");
      git(root, "config", "core.eol", setup.eol);
      await writeFile(join(root, ".git", "info", "attributes"), setup.attributes);
      await rm(join(root, "src", "a.py"));
      git(root, "checkout", "--", "src/a.py");
      await awaitClockAfter(join(root, "src", "a.py"));
      const { bridge, auditGeneratedEdits } = await opened(root);
      await expect(shell(bridge, () => git(root, "checkout", "--quiet", "other")), setup.attributes).resolves.toEqual([]);
      expect(auditGeneratedEdits, setup.attributes).not.toHaveBeenCalled();
    }
  });

  it("credits Git with the CRLF line breaks a text or eol=crlf attribute has it write into a blob that already holds a CR", async () => {
    for (const setup of [
      { attributes: "*.py eol=crlf\n", autocrlf: "false" },
      // Git for Windows' default core.autocrlf with a text attribute.
      { attributes: "*.py text\n", autocrlf: "true" },
    ]) {
      const root = await twoBranches();
      // Committed with no attribute, so the blobs keep their CRs: a CRLF beside an LF, and a lone CR.
      git(root, "switch", "--quiet", "other");
      await writeFile(join(root, "src", "a.py"), "old\r\nviolation\n");
      await writeFile(join(root, "src", "new.py"), "violation\rmore\n");
      git(root, "commit", "--quiet", "-am", "carriage returns");
      git(root, "switch", "--quiet", "main");
      git(root, "config", "core.autocrlf", setup.autocrlf);
      await writeFile(join(root, ".git", "info", "attributes"), setup.attributes);
      await rm(join(root, "src", "a.py"));
      git(root, "checkout", "--", "src/a.py");
      await awaitClockAfter(join(root, "src", "a.py"));
      const { bridge, auditGeneratedEdits } = await opened(root);
      // A checkout writes every LF without its CR as CRLF here, whatever else the blob holds.
      await expect(shell(bridge, () => git(root, "checkout", "--quiet", "other")), setup.attributes).resolves.toEqual([]);
      expect(auditGeneratedEdits, setup.attributes).not.toHaveBeenCalled();
    }
  });
});

/** The blobs each `cat-file --batch` asked for so far, sorted, one list a process: the branch check's reads of trees left out. */
function blobsAsked(): string[][] {
  const asked = batchWrites().filter(({ form, writes }) => form === "--batch" && writes[0]?.[0]?.endsWith(":./") !== true);
  return asked.map(({ writes }) => writes.flat().sort());
}

describe("CodeRuleBridge and Git's own writes", () => {
  it.each([
    ["checkout", ["checkout", "--quiet", "other"]],
    ["switch", ["switch", "--quiet", "other"]],
    ["a fast-forward merge", ["merge", "--quiet", "--ff-only", "other"]],
    ["a rebase", ["rebase", "--quiet", "other"]],
    ["a hard reset", ["reset", "--quiet", "--hard", "other"]],
  ])("audits nothing %s rewrote", async (_name, command) => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await expect(shell(bridge, () => git(root, ...command))).resolves.toEqual([]);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it.each([
    ["a shell redirect of its blob", (root: string) => writeFile(join(root, "src", "a.py"), execFileSync("git", ["show", "other:src/a.py"], { cwd: root }))],
    ["a shell redirect of a remote-tracking branch's blob", async (root: string) => {
      git(root, "update-ref", "refs/remotes/origin/other", "other");
      git(root, "branch", "--quiet", "-D", "other");
      await writeFile(join(root, "src", "a.py"), execFileSync("git", ["show", "origin/other:src/a.py"], { cwd: root }));
    }],
    ["a checkout of its path", (root: string) => git(root, "checkout", "other", "--", "src/a.py")],
    ["a restore from its source", (root: string) => git(root, "restore", "--source", "other", "src/a.py")],
    // Rerail cannot tell a write of the same bytes from a restore, and takes it for one (docs/reference.md).
    ["a plain write of exactly its text", (root: string) => writeFile(join(root, "src", "a.py"), "old\nviolation\n")],
  ])("audits nothing restored from another branch by %s, and measures the next shell edit from it", async (_name, restore) => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await expect(shell(bridge, () => restore(root))).resolves.toEqual([]);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nviolation\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nmine\n" }],
    ]);
  });

  it("asks Git about restored files in writes of 1,000 questions at most, each a tree on their paths read once, among 1,002 branches", async () => {
    const root = await twoBranches();
    // 1,000 more branches, each main with a file of its own, so each has a tree of its own, as branches of a real
    // repository have.
    const seed = execFileSync("git", ["rev-parse", "main"], { cwd: root, encoding: "utf8" }).trim();
    const commits = Array.from({ length: 1_000 }, (_, index) =>
      `commit refs/remotes/origin/b${index}\ncommitter Rerail <rerail@local> 0 +0000\ndata 0\nfrom ${seed}\nM 100644 inline tip.txt\ndata ${String(index).length}\n${index}\n\n`);
    execFileSync("git", ["fast-import", "--quiet"], { cwd: root, input: commits.join("") });
    const roots = execFileSync("git", ["for-each-ref", "--format=%(tree)", "refs/heads", "refs/remotes"], { cwd: root, encoding: "utf8" }).trim().split("\n");
    const src = ["main", "other"].map(branch => execFileSync("git", ["rev-parse", `${branch}:src`], { cwd: root, encoding: "utf8" }).trim());
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => git(root, "checkout", "other", "--", "src/a.py", "src/new.py"));
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    const calls = batchWrites();
    expect(calls.flatMap(({ writes }) => writes).map(questions => questions.length).filter(length => length > 1_000)).toEqual([]);
    // The branch check reads no tree but the branches' own and the two trees of src/ they name, which hold both files.
    const trees = calls.filter(({ form, writes }) => form === "--batch" && writes[0]?.[0]?.endsWith(":./")).flatMap(({ writes }) => writes.flat());
    const onPaths = new Set([...roots.map(tree => `${tree}:./`), ...src]);
    expect(trees.filter((tree, at) => !onPaths.has(tree) || trees.indexOf(tree) !== at)).toEqual([]);
    expect(trees).toEqual(expect.arrayContaining(src));
  });

  it("audits a file restored from a branch its own command committed it to", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, async () => {
      await writeFile(join(root, "src", "a.py"), "old\nmine\n");
      git(root, "commit", "--quiet", "-am", "mine");
      git(root, "branch", "backup");
    });
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\n" }],
    ]);
  });

  it("audits text a branch holds only at another path", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => writeFile(join(root, "src", "b.py"), "old\nviolation\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/b.py", language: "python", generatedText: "old\nviolation\n" }],
    ]);
  });

  it("reports only its own line for a shell edit after a checkout", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => git(root, "checkout", "--quiet", "other"));
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nviolation\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nmine\n" }],
    ]);
  });

  it("does not take another session's checkout for this session's writes", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    git(root, "checkout", "--quiet", "other");
    await bridge.checkpoint("turn");
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("keeps auditing a file written and committed in one command, against the tree before the commit", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, async () => {
      await writeFile(join(root, "src", "a.py"), "old\nmine\n");
      git(root, "commit", "--quiet", "-am", "mine");
    });
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\n" }],
    ]);
  });

  // A command that writes files and commits them can commit while a walk asks Git about them, which can happen on a busy
  // machine: the walk read `HEAD` before the commit, and `HEAD`'s blobs or the branches after it. Each file then held
  // the blob of the new commit, which `HEAD` and the branch both had, and was taken for one Git wrote or restored from
  // that branch, so none of the command's edits was checked.
  it.each([
    ["just after the walk's Git verdicts read HEAD", () => true],
    ["just before they list the branches", listsBranches],
  ])("keeps auditing a file its command committed %s", async (_when, at) => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    let left: ReadonlyArray<() => void> = [];
    await shell(bridge, async () => {
      await writeFile(join(root, "src", "mine.py"), "mine\n");
      git(root, "add", "src/mine.py");
      left = whileVerdictsRead(at, () => git(root, "commit", "--quiet", "-m", "mine"));
    });
    expect(left).toEqual([]);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/mine.py", language: "python", generatedText: "mine\n" }],
    ]);
  });

  // Claude Code runs a turn's commands side by side: here one writes files and commits them as the other's result walks
  // the folder and reads Git. A file the session has seen waits for the writing command's own result, which measures it
  // from the tree before the commit. A file new to the session is that walk's to check: read as the commit landed, it
  // was taken for one Git wrote, and no later walk found it changed.
  it("keeps auditing a file new to the session that a command still running commits as another command's result reads Git", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("shell-1", effectOf("shell", { command: "./commit.sh" }), { command: "./commit.sh" });
    await writeFile(join(root, "src", "a.py"), "old\nmine\n");
    await writeFile(join(root, "src", "mine.py"), "mine\n");
    git(root, "add", "src/a.py", "src/mine.py");
    await bridge.begin("shell-2", effectOf("shell", { command: "ls" }), { command: "ls" });
    const left = whileVerdictsRead(listsBranches, () => git(root, "commit", "--quiet", "-m", "mine"));
    await bridge.finish("shell-2");
    expect(left).toEqual([]);
    await bridge.finish("shell-1");
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/mine.py", language: "python", generatedText: "mine\n" }],
      [{ path: "src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\n" }],
    ]);
  });

  // A command that commits again as the second reading of Git is made: the third reading, made once `HEAD` holds, finds
  // the files of both commits the command's own.
  it("keeps auditing a file its command committed in each of the walk's first two readings of Git", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    let left: ReadonlyArray<() => void> = [];
    await shell(bridge, async () => {
      await writeFile(join(root, "src", "mine.py"), "mine\n");
      await writeFile(join(root, "src", "two.py"), "two\n");
      git(root, "add", "src/mine.py");
      left = whileVerdictsRead(
        listsBranches,
        () => git(root, "commit", "--quiet", "-m", "mine"),
        () => { git(root, "add", "src/two.py"); git(root, "commit", "--quiet", "-m", "two"); },
      );
    });
    expect(left).toEqual([]);
    const edits = auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits);
    expect(edits).toHaveLength(2);
    expect(edits).toEqual(expect.arrayContaining([
      { path: "src/mine.py", language: "python", generatedText: "mine\n" },
      { path: "src/two.py", language: "python", generatedText: "two\n" },
    ]));
  });

  // A command that restores from another branch a file the tree before its commit lacks, and commits another, as the walk
  // reads Git: the second reading, made once `HEAD` holds, still finds the restored file Git's, and stands, since `HEAD`
  // names what it read. A file the tree before the commit has is measured from it instead, and is no write of Git's.
  it("keeps auditing a file its command committed beside one it restored from another branch", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    let left: ReadonlyArray<() => void> = [];
    await shell(bridge, async () => {
      await writeFile(join(root, "src", "new.py"), "violation\n");
      await writeFile(join(root, "src", "mine.py"), "mine\n");
      git(root, "add", "src/mine.py");
      left = whileVerdictsRead(listsBranches, () => git(root, "commit", "--quiet", "-m", "mine"));
    });
    expect(left).toEqual([]);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/mine.py", language: "python", generatedText: "mine\n" }],
    ]);
  });

  // Reading Git again costs one more process only where a reading takes a change for Git's: a walk whose changes Git did
  // not write reads `HEAD` once more than a walk that finds no change, for its verdicts, as before.
  it("reads HEAD once for the Git verdicts of a shell edit Git did not write", async () => {
    const root = await twoBranches();
    const { bridge } = await opened(root);
    const quiet = await gitReads(() => shell(bridge, () => undefined));
    const edit = await gitReads(() => shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nmine\n")));
    expect(edit.heads).toBe(quiet.heads + 1);
  });

  // A command that commits again as each reading of Git is made: no reading holds for one `HEAD`. The first reading then
  // stands, as the walk's one reading did: the file it found the command's own is audited, and the one it took for the
  // branch's is not, as before. Dropping every reading would audit as the agent's files Git wrote while `HEAD` moved.
  it("audits what its first reading of Git found the command's own when HEAD moves through every reading", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    let left: ReadonlyArray<() => void> = [];
    await shell(bridge, async () => {
      await writeFile(join(root, "src", "mine.py"), "mine\n");
      await writeFile(join(root, "src", "late.py"), "late\n");
      git(root, "add", "src/mine.py");
      left = whileVerdictsRead(
        listsBranches,
        () => git(root, "commit", "--quiet", "-m", "mine"),
        () => { git(root, "add", "src/late.py"); git(root, "commit", "--quiet", "-m", "late"); },
        () => git(root, "commit", "--quiet", "--allow-empty", "-m", "more"),
      );
    });
    expect(left).toEqual([]);
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/late.py", language: "python", generatedText: "late\n" },
    ]);
  });

  // A session that closes as the walk asks whether `HEAD` still names what its first reading of Git read, a command having
  // committed meanwhile: the close waits for the walk's step, which reads Git no more, so its first reading stands.
  it("starts no Git process once the session closes as a walk finds HEAD moved since its first reading of Git", async () => {
    const root = await twoBranches();
    const { bridge } = await opened(root);
    await bridge.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" });
    await writeFile(join(root, "src", "mine.py"), "mine\n");
    git(root, "add", "src/mine.py");
    const close: { gitStarted?: number; closing?: Promise<void> } = {};
    const left = whileVerdictsRead(listsBranches, () => git(root, "commit", "--quiet", "-m", "mine"));
    const verdicts = asyncGitCalls.before;
    asyncGitCalls.before = args => {
      verdicts?.(args);
      // The first read of `HEAD` after the commit is the one that finds it moved.
      if (left.length > 0 || close.closing !== undefined || !readsHead(args)) return;
      close.gitStarted = asyncGitCalls.args.length;
      close.closing = bridge.close();
    };
    // The command's result may answer or find the session closed.
    await Promise.allSettled([bridge.finish("shell-1")]);
    await close.closing;
    expect(close.gitStarted).toBeDefined();
    expect(asyncGitCalls.args.slice(close.gitStarted)).toEqual([]);
  });

  it("measures a file written in the command that moved the checkout from what Git wrote", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, async () => {
      git(root, "checkout", "--quiet", "other");
      await writeFile(join(root, "src", "a.py"), "old\nviolation\nmine\n");
    });
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nmine\n" }],
    ]);
  });

  it("still tells the auditor, with no generated lines and in log mode, of a file this session had changed", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nmine\n"));
    await shell(bridge, () => git(root, "restore", "src/a.py"));
    expect(auditGeneratedEdits.mock.calls.at(-1)?.[1]).toMatchObject({
      mode: "log",
      edits: [{ path: "src/a.py", language: "python", previousText: "old\n", generatedText: "old\n" }],
    });
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(2);
  });

  // No walk reads the `HEAD` of a checkout inside the session's folder until one finds a change in it. The reading of
  // Git's verdicts that stands then keeps its `HEAD` as the checkout's first snapshot, which the restore is judged from.
  it("still tells the auditor, in log mode, of a file it had changed that Git restored, in a checkout inside the session's folder", async () => {
    const { root, nested, extra } = await nestedCheckout();
    git(nested, "config", "core.autocrlf", "false");
    const { bridge, auditGeneratedEdits } = await opened(root, extra);
    await shell(bridge, () => writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n"));
    await shell(bridge, () => git(nested, "restore", "src/gone.py"));
    expect(auditGeneratedEdits.mock.calls.at(-1)?.[1]).toMatchObject({
      mode: "log",
      edits: [{ path: "lib/src/gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\n" }],
    });
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(2);
  });

  // The same, where a command commits there as the first walk to find a change in that checkout reads Git: the walk's
  // first reading read `HEAD` before the commit. The reading that stands read it after, so the restore that follows is
  // judged from the commit, not from a `HEAD` the checkout no longer had.
  it("still tells the auditor, in log mode, of a file Git restored in a checkout inside the session's folder whose first walk met a commit", async () => {
    const { root, nested, extra } = await nestedCheckout();
    git(nested, "config", "core.autocrlf", "false");
    const { bridge, auditGeneratedEdits } = await opened(root, extra);
    let left: ReadonlyArray<() => void> = [];
    await shell(bridge, async () => {
      await writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n");
      await writeFile(join(nested, "src", "mine.py"), "mine\n");
      git(nested, "add", "src/mine.py");
      left = whileVerdictsRead(listsBranches, () => git(nested, "commit", "--quiet", "-m", "mine"));
    });
    expect(left).toEqual([]);
    await shell(bridge, () => git(nested, "restore", "src/gone.py"));
    expect(auditGeneratedEdits.mock.calls.at(-1)?.[1]).toMatchObject({
      mode: "log",
      edits: [{ path: "lib/src/gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\n" }],
    });
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(2);
  });

  // A worktree inside the session's folder, which the session works in, stopped on a conflict before the session opens,
  // its file put back to our side, whose unmerged entries Git cannot list until the first walk that finds a change there
  // reads its Git verdicts. The reading that stands keeps those entries as the checkout's first snapshot, so the next
  // walk knows the conflict was there before it: the agent's edit of the conflicted file is its own, not a conflict Git
  // just wrote over our side.
  it("audits the agent's edit of a file in conflict since before the session, in a checkout inside the session's folder whose entries Git first listed for a walk's verdicts", async () => {
    const root = await twoBranches();
    git(root, "switch", "--quiet", "-c", "ours");
    await writeFile(join(root, "src", "a.py"), "old\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    git(root, "switch", "--quiet", "main");
    const worktree = join(root, "wt");
    git(root, "worktree", "add", "--quiet", "wt", "ours");
    try { git(worktree, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ }
    git(worktree, "checkout", "--ours", "src/a.py");
    await awaitClockAfter(join(worktree, "src", "a.py"), join(worktree, "src", "new.py"));
    asyncGitCalls.failing = "--unmerged";
    try {
      const { bridge, auditGeneratedEdits } = await opened(root, checkoutsAt(root, [worktree]), { checkouts: workingIn(worktree) });
      // Git lists the entries from the next listing on: the walk's verdicts after the shell's result. A read of the
      // checkout's `HEAD` is no sign of that walk: Git is asked for it only while the HEAD reader's inputs are younger
      // than its settle time (2 s), and a Windows runner opened the session later than that (#1413).
      asyncGitCalls.failing = undefined;
      asyncGitCalls.args.length = 0;
      await shell(bridge, () => writeFile(join(worktree, "src", "new.py"), "mine\n"));
      await bridge.settleWorktreeWalk();
      expect(asyncGitCalls.args.some(args => args.includes("--unmerged") && args[args.indexOf("-C") + 1] === worktree)).toBe(true);
      await shell(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nours\nmine\n"));
      await bridge.settleWorktreeWalk();
      expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
        [{ path: "wt/src/new.py", language: "python", previousText: "violation\n", generatedText: "mine\n" }],
        [{ path: "wt/src/a.py", language: "python", previousText: "old\nours\n", generatedText: "old\nours\nmine\n" }],
      ]);
    } finally {
      asyncGitCalls.failing = undefined;
    }
  });

  it("audits nothing a merge wrote when it stopped on a conflict, and a later shell edit from the conflicted text", async () => {
    const root = await twoBranches();
    await writeFile(join(root, "src", "a.py"), "old\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(root, "src", "a.py"));
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nresolved\n"));
    const [edit] = auditGeneratedEdits.mock.calls.at(-1)![1].edits;
    expect(edit).toMatchObject({ path: "src/a.py", generatedText: "old\nresolved\n" });
    expect(edit?.previousText).toContain("<<<<<<<");
    expect(edit?.previousReadError).toBeUndefined();
  });

  it("audits nothing a merge wrote when it stopped on a modify/delete conflict, and a later shell edit from our text", async () => {
    const root = await twoBranches();
    await writeFile(join(root, "src", "gone.py"), "gone\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(root, "src", "gone.py"));
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shell(bridge, () => writeFile(join(root, "src", "gone.py"), "gone\nours\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }],
    ]);
  });

  it("audits a shell edit of a conflicted file that holds our text again, from that text", async () => {
    const root = await twoBranches();
    await writeFile(join(root, "src", "a.py"), "old\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(root, "src", "a.py"));
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    await shell(bridge, () => git(root, "checkout", "--ours", "src/a.py"));
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nours\nmine\n"));
    const batch = auditGeneratedEdits.mock.calls.at(-1)![1];
    expect(batch.mode).not.toBe("log");
    expect(batch.edits).toEqual([{ path: "src/a.py", language: "python", previousText: "old\nours\n", generatedText: "old\nours\nmine\n" }]);
  });

  it("keeps the last unmerged entries it read through a pass where Git could not list them", async () => {
    const root = await twoBranches();
    await writeFile(join(root, "src", "a.py"), "old\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(root, "src", "a.py"));
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    // The index changes, so the pass asks Git for the entries, and Git fails.
    asyncGitCalls.failing = "--unmerged";
    try {
      await shell(bridge, async () => {
        git(root, "checkout", "--ours", "src/a.py");
        const later = new Date(Date.now() + 5_000);
        await utimes(join(root, ".git", "index"), later, later);
      });
    } finally {
      asyncGitCalls.failing = undefined;
    }
    expect(asyncGitCalls.args.some(args => args.includes("--no-such-option"))).toBe(true);
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nours\nmine\n"));
    const batch = auditGeneratedEdits.mock.calls.at(-1)![1];
    expect(batch.mode).not.toBe("log");
    expect(batch.edits).toEqual([{ path: "src/a.py", language: "python", previousText: "old\nours\n", generatedText: "old\nours\nmine\n" }]);
  });

  // With no entries to go by, the conflict the merge wrote in `src/c.py` is what shows it stopped; the text it merged
  // cleanly into `src/both.py`, which no branch holds, is its index blob alone.
  it("audits nothing a merge wrote when it stopped on a conflict in a pass where Git could not list the unmerged entries", async () => {
    const root = await workspace();
    await modifyDeleteBranches(root, true);
    for (const side of ["other", "ours"]) {
      git(root, "switch", "--quiet", side);
      await writeFile(join(root, "src", "c.py"), `${side}\n`);
      git(root, "add", "src/c.py");
      git(root, "commit", "--quiet", "-m", side);
    }
    await awaitClockAfter(join(root, "src", "c.py"), join(root, "src", "both.py"));
    const { bridge, auditGeneratedEdits } = await opened(root);
    asyncGitCalls.args.length = 0;
    asyncGitCalls.failing = "--unmerged";
    try {
      await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    } finally {
      asyncGitCalls.failing = undefined;
    }
    expect(asyncGitCalls.args.some(args => args.includes("--no-such-option"))).toBe(true);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("takes a second conflict on a file still unmerged since the last walk as Git's", async () => {
    const root = await twoBranches();
    git(root, "switch", "--quiet", "-c", "second");
    await writeFile(join(root, "src", "a.py"), "old\nsecond\n");
    git(root, "commit", "--quiet", "-am", "second");
    git(root, "switch", "--quiet", "main");
    await writeFile(join(root, "src", "a.py"), "old\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(root, "src", "a.py"));
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nresolved\n"));
    await shell(bridge, () => {
      git(root, "add", ".");
      git(root, "commit", "--quiet", "-m", "merged");
      try { git(root, "merge", "--quiet", "second"); } catch { /* The conflict is the point. */ }
    });
    const batch = auditGeneratedEdits.mock.calls.at(-1)![1];
    expect(batch.mode).toBe("log");
    expect(batch.edits[0]?.generatedText).toContain("<<<<<<<");
  });

  it("starts no Git process for the unmerged entries until the index file changes", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(root);
    // A pass that finds nothing, then one that finds a shell edit: neither wrote the index.
    expect(await gitReads(() => bridge.checkpoint("turn"))).toEqual({ heads: 1, entries: 0 });
    expect((await gitReads(() => shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nmine\n")))).entries).toBe(0);
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    // The pass after an index write reads it once, and the one after that does not.
    expect((await gitReads(() => shell(bridge, () => git(root, "add", "src/a.py")))).entries).toBe(1);
    expect(await gitReads(() => bridge.checkpoint("turn"))).toEqual({ heads: 1, entries: 0 });
  });

  it("asks Git for a change's line endings only at the first pass that finds it, while no attributes or settings file changes", async () => {
    const root = await twoBranches();
    await writeFile(join(root, ".gitattributes"), "*.py text\n");
    commitAll(root);
    // A file is taken by its stamp only once it is the reader's settle time (2 s) old: the clock the reader measures that
    // on runs 2.1 s ahead from here on, as after a wait.
    const now = Date.now.bind(Date);
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now() + 2_100);
    const asked: number[] = [];
    try {
      const { bridge } = await opened(root);
      const lineEndings = (args: readonly string[]): boolean => args.includes("check-attr") || args.includes("core.autocrlf") || args.includes("core.eol");
      for (const round of [1, 2, 3]) {
        asyncGitCalls.args.length = 0;
        await shell(bridge, () => writeFile(join(root, "src", "a.py"), `old\n${round}\n`));
        asked.push(asyncGitCalls.args.filter(lineEndings).length);
      }
    } finally {
      clock.mockRestore();
    }
    expect(asked.slice(1)).toEqual([0, 0]);
  }, 30_000);

  it("takes each shell write's preimage from Git's blob without asking Git for each line-ending setting", async () => {
    const root = await workspace();
    const files = ["a.py", "b.py", "c.py"].map(name => join(root, "src", name));
    for (const file of files) await writeFile(file, "old\n");
    git(root, "init", "--quiet");
    // Git writes the files as committed, LF, as `twoBranches` sets it.
    git(root, "config", "core.autocrlf", "false");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "seed");
    await awaitClockAfter(...files);
    // A file is taken by its stamp only once it is the reader's settle time (2 s) old: the clock the reader measures that
    // on runs 2.1 s ahead from here on, as after a wait.
    const now = Date.now.bind(Date);
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now() + 2_100);
    const asked: number[] = [];
    try {
      const { bridge, auditGeneratedEdits } = await opened(root);
      // Each shell write is the session's first sight of its file, so its preimage comes from Git's blob of it.
      for (const file of files) {
        asyncGitCalls.args.length = 0;
        await shell(bridge, () => writeFile(file, "old\nmine\n"));
        asked.push(asyncGitCalls.args.filter(args => args.includes("core.autocrlf") || args.includes("core.eol")).length);
      }
      expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits.map(edit => edit.previousText))).toEqual([["old\n"], ["old\n"], ["old\n"]]);
    } finally {
      clock.mockRestore();
    }
    expect(asked).toEqual([0, 0, 0]);
  }, 30_000);

  it("reads one checkout each pass for a session opened in a subfolder of it, once a walk has found a change there too", async () => {
    const root = await twoBranches();
    const { bridge, auditGeneratedEdits } = await opened(join(root, "src"), { sourceRoot: () => root });
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nmine\n"));
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    expect((await gitReads(() => bridge.checkpoint("turn"))).heads).toBe(1);
  });

  it("audits a shell edit of a file a modify/delete conflict left as it was, where the conflict's pass found no change", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "gone.py"), "gone\n");
    git(root, "init", "--quiet", "--initial-branch=main");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "seed");
    git(root, "switch", "--quiet", "-c", "other");
    await rm(join(root, "src", "gone.py"));
    git(root, "commit", "--quiet", "-am", "other");
    git(root, "switch", "--quiet", "main");
    await writeFile(join(root, "src", "gone.py"), "gone\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(root, "src", "gone.py"));
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    await shell(bridge, () => writeFile(join(root, "src", "gone.py"), "gone\nours\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }],
    ]);
    expect(auditGeneratedEdits.mock.calls[0]?.[1].mode).not.toBe("log");
  });

  it("audits a shell edit of a file a modify/delete conflict left as it was, in a session opened in a subfolder of the checkout", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "gone.py"), "gone\n");
    git(root, "init", "--quiet", "--initial-branch=main");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "seed");
    git(root, "switch", "--quiet", "-c", "other");
    await rm(join(root, "src", "gone.py"));
    git(root, "commit", "--quiet", "-am", "other");
    git(root, "switch", "--quiet", "main");
    await writeFile(join(root, "src", "gone.py"), "gone\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(root, "src", "gone.py"));
    const { bridge, auditGeneratedEdits } = await opened(join(root, "src"), { sourceRoot: () => root });
    await shell(bridge, () => { try { git(root, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    await shell(bridge, () => writeFile(join(root, "src", "gone.py"), "gone\nours\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }],
    ]);
  });

  it("takes no conflict a checkout already had when it is first read for a merge that just stopped", async () => {
    const root = await twoBranches();
    git(root, "switch", "--quiet", "-c", "ours");
    await writeFile(join(root, "src", "a.py"), "old\nours\n");
    git(root, "commit", "--quiet", "-am", "ours");
    git(root, "switch", "--quiet", "main");
    // A worktree inside the session's folder, which the session works in, stopped on a conflict in `src/a.py` before the
    // session opens.
    const worktree = join(root, "wt");
    git(root, "worktree", "add", "--quiet", "wt", "ours");
    try { git(worktree, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ }
    await writeFile(join(worktree, "src", "new.py"), "staged\n");
    git(worktree, "add", "src/new.py");
    await writeFile(join(worktree, "src", "new.py"), "staged\nlocal\n");
    await awaitClockAfter(join(worktree, "src", "new.py"));
    // Git cannot list the entries while the session opens, so no walk has that checkout's until the pass that finds a change in it.
    asyncGitCalls.failing = "--unmerged";
    const { bridge, auditGeneratedEdits } = await opened(root, checkoutsAt(root, [worktree]), { checkouts: workingIn(worktree) })
      .finally(() => { asyncGitCalls.failing = undefined; });
    // That pass is the first read of its entries: the file holding its index blob is no work of the merge.
    await shell(bridge, () => writeFile(join(worktree, "src", "new.py"), "staged\n"));
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "wt/src/new.py", language: "python", previousText: "staged\nlocal\n", generatedText: "staged\n" }],
    ]);
  });

  it("audits a shell edit of a file a modify/delete conflict left as it was, in a checkout inside the session's folder", async () => {
    const { root, nested, extra } = await nestedCheckout();
    const { bridge, auditGeneratedEdits } = await opened(root, extra);
    await shell(bridge, () => { try { git(nested, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shell(bridge, () => writeFile(join(nested, "src", "gone.py"), "gone\nours\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "lib/src/gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }],
    ]);
    expect(auditGeneratedEdits.mock.calls[0]?.[1].mode).not.toBe("log");
  });

  it("audits nothing a merge wrote beside a modify/delete conflict, in a worktree of another repository inside the session's folder that it works in", async () => {
    const { root, nested } = await nestedCheckout({ both: true, linked: true });
    const { bridge, auditGeneratedEdits } = await opened(root, checkoutsAt(root, [nested]), { checkouts: workingIn(nested) });
    await shell(bridge, () => { try { git(nested, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    await bridge.settleWorktreeWalk();
    expect(await readFile(join(nested, "src", "both.py"), "utf8")).toBe("theirs\n2\n3\n4\n5\n6\nours\n");
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("starts no Git process for a checkout inside the session's folder until its index file changes", async () => {
    const { root, nested, extra } = await nestedCheckout();
    const { bridge } = await opened(root, extra);
    // A pass that finds nothing reads the session checkout's `HEAD`, and nothing of the one inside it.
    expect(await gitReads(() => bridge.checkpoint("turn"))).toEqual({ heads: 1, entries: 0 });
    // The pass after a write to its index lists its entries once, and the one after that does not.
    const stopped = () => shell(bridge, () => { try { git(nested, "merge", "--quiet", "other"); } catch { /* The conflict is the point. */ } });
    expect(await gitReads(stopped)).toEqual({ heads: 1, entries: 1 });
    expect(await gitReads(() => bridge.checkpoint("turn"))).toEqual({ heads: 1, entries: 0 });
  });

  it("audits nothing of a worktree added inside the session's folder that it then works in", async () => {
    const root = await twoBranches();
    const worktree = join(root, "wt");
    const checkouts = workingIn();
    const { bridge, auditGeneratedEdits } = await opened(root, checkoutsAt(root, [worktree]), { checkouts });
    await shell(bridge, () => {
      git(root, "worktree", "add", "--quiet", "wt", "other");
      checkouts.register(worktree);
    });
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("audits only the file no branch holds in the first walk of a worktree the session adds and commits in, among 1,000 branches with trees of their own", async () => {
    const root = await twoBranches();
    // 1,000 more branches, each main with a file of its own, so each has a tree of its own; the eighth also holds the
    // text the session then commits at src/new.py.
    const seed = execFileSync("git", ["rev-parse", "main"], { cwd: root, encoding: "utf8" }).trim();
    const commits = Array.from({ length: 1_000 }, (_, index) => {
      const held = index === 7 ? "M 100644 inline src/new.py\ndata 15\nviolation\nmine\n" : "";
      return `commit refs/heads/b${index}\ncommitter Rerail <rerail@local> 0 +0000\ndata 0\nfrom ${seed}\nM 100644 inline tip.txt\ndata ${String(index).length}\n${index}\n${held}\n`;
    });
    execFileSync("git", ["fast-import", "--quiet"], { cwd: root, input: commits.join("") });
    const worktree = join(root, "wt");
    const checkouts = workingIn();
    const { bridge, auditGeneratedEdits } = await opened(root, checkoutsAt(root, [worktree]), { checkouts });
    // `HEAD` there last moved by a commit, so its first walk asks about every file it holds.
    await shell(bridge, async () => {
      git(root, "worktree", "add", "--quiet", "-b", "mine", "wt", "other");
      await writeFile(join(worktree, "src", "new.py"), "violation\nmine\n");
      await writeFile(join(worktree, "src", "own.py"), "mine\n");
      git(worktree, "add", ".");
      git(worktree, "commit", "--quiet", "-m", "mine");
      checkouts.register(worktree);
    });
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).toEqual(["wt/src/own.py"]);
  });

  // That walk judges each file of the worktree by Git's reading. Only commits moved `HEAD` and no merge stopped, so no
  // verdict reads a file's index or `HEAD` blob: Git is asked only for the conflict stages, which hold no blob here.
  it("asks Git for no file's index or HEAD blob in the first walk of a worktree the session adds and commits in", async () => {
    const root = await twoBranches();
    const worktree = join(root, "wt");
    const checkouts = workingIn();
    const { bridge } = await opened(root, checkoutsAt(root, [worktree]), { checkouts });
    await shell(bridge, async () => {
      git(root, "worktree", "add", "--quiet", "-b", "mine", "wt", "other");
      await writeFile(join(worktree, "src", "own.py"), "mine\n");
      git(worktree, "add", ".");
      git(worktree, "commit", "--quiet", "-m", "mine");
      checkouts.register(worktree);
    });
    await bridge.settleWorktreeWalk();
    expect(blobsAsked().flat().sort()).toEqual([
      ":2:./src/a.py", ":2:./src/new.py", ":2:./src/own.py", ":3:./src/a.py", ":3:./src/new.py", ":3:./src/own.py",
    ]);
  });

  // The process that asks for the conflict stages is the verdict's; another looks for the text the session's edit replaced.
  it("reads the verdict of a file a shell command wrote without its index blob where Git lists no unmerged entry", async () => {
    const root = await twoBranches();
    const { bridge } = await opened(root);
    await shell(bridge, () => writeFile(join(root, "src", "a.py"), "old\nmine\n"));
    expect(blobsAsked().filter(asked => asked.some(revision => revision.startsWith(":2:")))).toEqual([
      [":2:./src/a.py", ":3:./src/a.py", "HEAD:./src/a.py"],
    ]);
  });

  // Claude Code's layout: the session adds a worktree under its folder for a subagent. Git cannot vouch for a committed
  // source past the byte limit (its blob is past the limit too), so the call that added the worktree would own the file,
  // and its audit would fail every rule; the file is a place the rules could not check, said once.
  it("says a committed source past the byte limit once as a place, and audits none of it, in a worktree the session adds inside its folder", async () => {
    const root = await twoBranches();
    git(root, "switch", "--quiet", "other");
    await writeFile(join(root, "src", "openapi.py"), "x = 1\n".repeat(200_000));
    git(root, "add", "src/openapi.py");
    git(root, "commit", "--quiet", "-m", "generated");
    git(root, "switch", "--quiet", "main");
    await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "gone.py"));
    const worktree = join(root, "wt");
    const checkouts = workingIn();
    const { bridge, auditGeneratedEdits } = await opened(root, checkoutsAt(root, [worktree]), { checkouts });
    await shell(bridge, () => {
      git(root, "worktree", "add", "--quiet", "wt", "other");
      checkouts.register(worktree);
    });
    const said: string[] = [];
    for (let turn = 0; turn < 3; turn += 1) {
      await bridge.settleWorktreeWalk();
      said.push(...(await bridge.checkpoint("turn")).failures.map(failure => failure.message));
    }
    await shell(bridge, () => writeFile(join(worktree, "src", "added.py"), "violation\n"));
    await bridge.settleWorktreeWalk();
    expect({ edits: auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path)), said })
      .toEqual({ edits: ["wt/src/added.py"], said: ["wt/src/openapi.py: Source exceeds 1000000 byte policy limit"] });
  });

  it("reports only its own line for a shell edit in a worktree inside the session's folder, from that worktree's blob", async () => {
    const root = await twoBranches();
    const worktree = join(root, "wt");
    const checkouts = workingIn();
    const { bridge, auditGeneratedEdits } = await opened(root, checkoutsAt(root, [worktree]), { checkouts });
    // The session works in the worktree it added.
    await shell(bridge, () => {
      git(root, "worktree", "add", "--quiet", "wt", "other");
      checkouts.register(worktree);
    });
    await bridge.settleWorktreeWalk();
    await shell(bridge, () => writeFile(join(worktree, "src", "a.py"), "old\nviolation\nmine\n"));
    await bridge.settleWorktreeWalk();
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "wt/src/a.py", language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nmine\n" }],
    ]);
  });
});

describe("CodeRuleBridge and another session's writes", () => {
  /** Two sessions open on `root` in this process, sharing its observations as the runtime does, with their baselines taken. */
  async function twoSessions(root: string) {
    const observations: SourceObservationCache = new Map();
    const claims = new RepositoryClaims();
    const open = async (sessionId: string) => {
      const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const bridge = createBridge(root, auditor(auditGeneratedEdits), { observations, claims });
      await bridge.openWorkspace(sessionId);
      await bridge.checkpoint("turn");
      return { bridge, auditGeneratedEdits };
    };
    return [await open("session-a"), await open("session-b")] as const;
  }
  const mine = { path: "src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\n" };
  /**
   * Waits until the filesystem clock has passed every window sampled so far: on Linux a window's end can share the next
   * write's tick, so what is written next is stamped strictly after the last call ended.
   */
  async function awaitClockPastNow(): Promise<void> {
    const probe = await mkdtemp(join(tmpdir(), "rerail-policy-now-"));
    directories.push(probe);
    await awaitClockAfter(probe);
  }

  it("checks a shell write for the session that ran it, and not for one whose read-only command or turn end came after", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await shell(a.bridge, () => appendFile(join(root, "src", "a.py"), "mine\n"));
    await awaitClockPastNow();
    await expect(shell(b.bridge, () => undefined)).resolves.toEqual([]);
    await b.bridge.checkpoint("turn");
    expect(a.auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([[mine]]);
    expect(b.auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("does not take a write made while another session's command runs for its own", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await a.bridge.begin("shell-a", effectOf("shell", { command: "./long.sh" }), { command: "./long.sh" });
    await appendFile(join(root, "src", "a.py"), "mine\n");
    await awaitClockPastNow();
    await shell(b.bridge, () => undefined);
    await a.bridge.finish("shell-a");
    expect(b.auditGeneratedEdits).not.toHaveBeenCalled();
    expect(a.auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([[mine]]);
  });

  /** Session `a`'s edit tool writes `src/a.py` while session `b`'s command runs; `b`'s command then ends. */
  async function writeDuringCommand(root: string, a: CodeRuleBridge, b: CodeRuleBridge, { failed = false } = {}) {
    await b.begin("shell-b", effectOf("shell", { command: "./long.sh" }), { command: "./long.sh" });
    await a.begin("write-a", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await appendFile(join(root, "src", "a.py"), "mine\n");
    await a.finish("write-a", failed);
    await awaitClockPastNow();
    return await b.finish("shell-b");
  }
  const written = (calls: ReadonlyArray<readonly [string, CodeRuleEditBatch]>) => calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path));

  it("does not take a write another session's edit tool named for its own, though its command ran as it was made", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await expect(writeDuringCommand(root, a.bridge, b.bridge)).resolves.toEqual([]);
    await b.bridge.checkpoint("turn");
    expect(written(a.auditGeneratedEdits.mock.calls)).toEqual(["src/a.py"]);
    expect(b.auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("does not take it either once the writer's own walk has read past the edit", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await b.bridge.begin("shell-b", effectOf("shell", { command: "./long.sh" }), { command: "./long.sh" });
    await a.bridge.begin("write-a", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await appendFile(join(root, "src", "a.py"), "mine\n");
    await a.bridge.finish("write-a");
    await awaitClockPastNow();
    // The writer's walk answers for its calls, so its own windows no longer hold the edit.
    await shell(a.bridge, () => undefined);
    await a.bridge.checkpoint("turn");
    await b.bridge.finish("shell-b");
    await b.bridge.checkpoint("turn");
    expect(b.auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("takes a write for its own when the other session's edit failed, as no result of that session checked it", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await writeDuringCommand(root, a.bridge, b.bridge, { failed: true });
    expect(written(b.auditGeneratedEdits.mock.calls)).toEqual(["src/a.py"]);
  });

  it("takes a write for its own when the other session's edit was interrupted, as no result of that session checked it", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await b.bridge.begin("shell-b", effectOf("shell", { command: "./long.sh" }), { command: "./long.sh" });
    await a.bridge.begin("write-a", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await appendFile(join(root, "src", "a.py"), "mine\n");
    // Its result never comes: the turn ends with the call open.
    await a.bridge.checkpoint("turn");
    await awaitClockPastNow();
    await b.bridge.finish("shell-b");
    expect(written(b.auditGeneratedEdits.mock.calls)).toEqual(["src/a.py"]);
  });

  it("tells nobody of a file only the other session changed, however often it changes it", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    for (const line of ["first\n", "second\n", "third\n"]) {
      await shell(a.bridge, () => appendFile(join(root, "src", "a.py"), line));
      await awaitClockPastNow();
      await shell(b.bridge, () => undefined);
    }
    await b.bridge.checkpoint("turn");
    expect(b.auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("measures a later shell edit of the file from the text the other session left once a walk has seen it", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await shell(a.bridge, () => appendFile(join(root, "src", "a.py"), "mine\n"));
    await awaitClockPastNow();
    await shell(b.bridge, () => undefined);
    await shell(b.bridge, () => appendFile(join(root, "src", "a.py"), "theirs\n"));
    expect(b.auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\nmine\n", generatedText: "old\nmine\ntheirs\n" }],
    ]);
  });

  it("tells the auditor, with no generated lines and in log mode, of a file it had changed that the other session then changed", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await shell(b.bridge, () => appendFile(join(root, "src", "a.py"), "theirs\n"));
    await awaitClockPastNow();
    await shell(a.bridge, () => appendFile(join(root, "src", "a.py"), "mine\n"));
    await b.bridge.checkpoint("turn");
    expect(b.auditGeneratedEdits.mock.calls.at(-1)?.[1]).toMatchObject({
      mode: "log",
      edits: [{ path: "src/a.py", language: "python", previousText: "old\ntheirs\nmine\n", generatedText: "old\ntheirs\nmine\n" }],
    });
    expect(b.auditGeneratedEdits).toHaveBeenCalledTimes(2);
  });

  it("takes a removal for the session whose command made it, by its folder's stamp", async () => {
    const root = await twoBranches();
    const [a, b] = await twoSessions(root);
    await shell(a.bridge, () => rm(join(root, "src", "gone.py")));
    await awaitClockPastNow();
    await shell(b.bridge, () => undefined);
    expect(a.auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/gone.py", language: "python", previousReadError: "Source was deleted without a captured preimage", deleted: true }],
    ]);
    expect(b.auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("takes nothing written while none of its calls ran for its own, and measures its next shell edit of the file from it", async () => {
    const root = await twoBranches();
    const [, b] = await twoSessions(root);
    // A process a command left running, or an editor: no call of the session ran. The change is no agent's, audited in Log.
    await appendFile(join(root, "src", "a.py"), "background\n");
    await awaitClockPastNow();
    await b.bridge.checkpoint("turn");
    expect(b.auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.mode, batch.attributed?.attribution, ...batch.edits])).toEqual([
      ["log", "unattributed", { path: "src/a.py", language: "python", previousText: "old\n", generatedText: "old\nbackground\n" }],
    ]);
    await shell(b.bridge, () => appendFile(join(root, "src", "a.py"), "mine\n"));
    expect(b.auditGeneratedEdits.mock.calls.slice(1).map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/a.py", language: "python", previousText: "old\nbackground\n", generatedText: "old\nbackground\nmine\n" }],
    ]);
  });

  it("takes what a call whose result never came wrote before the turn's end, and nothing written after it", async () => {
    const root = await twoBranches();
    const [, b] = await twoSessions(root);
    // Interrupted: begun, never finished.
    await b.bridge.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" });
    await appendFile(join(root, "src", "a.py"), "mine\n");
    await b.bridge.checkpoint("turn");
    expect(b.auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.mode, ...batch.edits])).toEqual([[undefined, mine]]);
    await awaitClockPastNow();
    await appendFile(join(root, "src", "a.py"), "theirs\n");
    await awaitClockPastNow();
    await b.bridge.checkpoint("turn");
    expect(b.auditGeneratedEdits.mock.calls.at(-1)?.[1]).toMatchObject({
      mode: "log",
      attributed: { attribution: "unattributed" },
      edits: [{ path: "src/a.py", language: "python", previousText: "old\nmine\n", generatedText: "old\nmine\ntheirs\n" }],
    });
  });

  it("credits a call answered while the evaluator opened with what was written as it ran, and nothing written after", async () => {
    const root = await twoBranches();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const indexing = Promise.withResolvers<void>();
    const entered = Promise.withResolvers<void>();
    const bridge = createBridge(root, {
      ...auditor(auditGeneratedEdits),
      openWorkspace: async () => {
        entered.resolve();
        await indexing.promise;
      },
    });
    const open = bridge.openWorkspace("session-1");
    passes.push(open);
    // The runtime answers the agent's calls without the bridge until the evaluator opens.
    await entered.promise;
    await bridge.unwatchedCall("shell-1");
    await appendFile(join(root, "src", "a.py"), "mine\n");
    await bridge.unwatchedResult("shell-1");
    await awaitClockPastNow();
    await writeFile(join(root, "src", "new.py"), "theirs\n");
    await awaitClockPastNow();
    indexing.resolve();
    await open;
    await bridge.checkpoint("turn");
    // What was written after it is no agent's: audited in Log.
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.mode, batch.attributed?.attribution, ...batch.edits])).toEqual([
      [undefined, "writer", { path: "src/a.py", language: "python", previousReadError: "Source changed during initial discovery without a captured preimage", generatedText: "old\nmine\n" }],
      ["log", "unattributed", { path: "src/new.py", language: "python", previousReadError: "Source changed during initial discovery without a captured preimage", generatedText: "theirs\n" }],
    ]);
  });
});
