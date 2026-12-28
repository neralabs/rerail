import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import * as lineEndings from "../../../../src/engine/git-crlf-reader.js";
import * as heads from "../../../../src/engine/git-head-reader.js";
import { gitStartCounts, resetGitStartCounts } from "../../../../src/engine/git-start.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { asyncGitCalls, blobGroups } from "./support/bridge-mocks.js";
import { awaitClockAfter, conflictingBranches, crlfBranches, git, opened, registerBridgeCleanup, shell, shellInWorktree, twoBranches, workspace } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

/** The bound the bridge gives each group, which these cases replace with smaller ones. */
const GROUP_BYTES = 8 * 1024 * 1024;

/** A repository of `count` files, `src/m<n>.py`, each `main` on `main` and `other` on the branch `other`, `lines` lines each. */
async function branchesOfMany(count: number, lines: number): Promise<{ root: string; files: string[] }> {
  const root = await workspace();
  const files = Array.from({ length: count }, (_, at) => join(root, "src", `m${at}.py`));
  git(root, "init", "--quiet", "--initial-branch=main");
  git(root, "config", "core.autocrlf", "false");
  for (const file of files) await writeFile(file, "main\n".repeat(lines));
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  git(root, "switch", "--quiet", "-c", "other");
  for (const file of files) await writeFile(file, "other\n".repeat(lines));
  git(root, "commit", "--quiet", "-am", "other");
  git(root, "switch", "--quiet", "main");
  await awaitClockAfter(...files);
  return { root, files };
}

/** A merge of `other` that stops on its conflicts, in a pass where Git cannot list the unmerged entries. */
function mergeUnlisted(root: string): void {
  asyncGitCalls.failing = "--unmerged";
  try {
    git(root, "merge", "--quiet", "other");
  } catch { /* The conflict is the point. */ }
}

/** Whether a reading looked for a file's text on the branches, which one that Git's own blobs explain never needs. */
function looksOnBranches(): boolean {
  return asyncGitCalls.args.flat().some(arg => arg.startsWith("--batch-check"));
}

describe("CodeRuleBridge's readings of Git's blobs", () => {
  it("starts no Git at open, for a shell edit or at turn end outside a repository", async () => {
    const root = await workspace();
    const file = join(root, "src", "a.py");
    await writeFile(file, "old\n");
    await awaitClockAfter(file);
    // Every start this process makes, those that block its thread too.
    const { total } = gitStartCounts();
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shellInWorktree(bridge, () => writeFile(file, "old\nmine\n"));
    expect(auditGeneratedEdits).toHaveBeenCalledOnce();
    expect(gitStartCounts().total - total).toBe(0);
  });

  it("starts no Git to look up a stash outside a repository", async () => {
    const { bridge } = await opened(await workspace());
    const input = { command: "git stash pop" };
    const { total } = gitStartCounts();
    await bridge.begin("pop", effectOf("Bash", input), input);
    await bridge.finish("pop");
    expect(gitStartCounts().total - total).toBe(0);
  });

  it("recovers staged text below a checkout created after the session opened, before its first commit", async () => {
    const root = await workspace();
    const file = join(root, "src", "a.py");
    await writeFile(file, "old\r\n");
    await awaitClockAfter(file);
    const { bridge, auditGeneratedEdits } = await opened(join(root, "src"));
    git(root, "init", "--quiet");
    git(root, "config", "core.autocrlf", "true");
    git(root, "add", "src/a.py");
    await shell(bridge, () => writeFile(file, "old\r\nmine\r\n"));
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "a.py", language: "python", previousText: "old\r\n", generatedText: "old\r\nmine\r\n" },
    ]);
  });

  it("reads HEAD and line endings together on a switch, holds one group of blobs at a time and audits none of the files", async () => {
    const { root } = await branchesOfMany(20, 100);
    resetGitStartCounts();
    const { bridge, auditGeneratedEdits } = await opened(root);
    // In a checkout the baseline still lists both unmerged and changed files.
    expect(gitStartCounts().byQuestion["list-changed-files"]).toEqual({ total: 2, blocking: 0 });
    const active = new Set<string>();
    let overlap = false;
    async function track<T>(name: string, read: () => Promise<T>): Promise<T> {
      active.add(name);
      if (active.size === 2) overlap = true;
      try {
        return await read();
      } finally {
        active.delete(name);
      }
    }
    const { readGitHead } = heads;
    const { readGitCrlfPaths } = lineEndings;
    using head = vi.spyOn(heads, "readGitHead").mockImplementation((...args) => track("HEAD", () => readGitHead(...args)));
    using crlf = vi.spyOn(lineEndings, "readGitCrlfPaths").mockImplementation((...args) => track("CRLF", () => readGitCrlfPaths(...args)));
    blobGroups.held.length = 0;
    blobGroups.bytes = 1_000;
    asyncGitCalls.args.length = 0;
    await expect(shell(bridge, () => git(root, "switch", "--quiet", "other"))).resolves.toEqual([]);
    expect(overlap).toBe(true);
    // Each file's blob at the new HEAD (600 bytes) and at the one before (500): one file a group.
    expect(blobGroups.held).toEqual([new Array<number>(20).fill(1_100)]);
    expect(blobGroups.asked).toBe(GROUP_BYTES);
    // A verdict made after the map is gone could still credit Git by looking up the files on other branches.
    expect(looksOnBranches()).toBe(false);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("recovers the preimages of a shell rewrite a group at a time, from the index and HEAD", async () => {
    const root = await twoBranches();
    const a = join(root, "src", "a.py");
    await writeFile(a, "index\n");
    git(root, "add", "src/a.py");
    await awaitClockAfter(a);
    const { bridge, auditGeneratedEdits } = await opened(root);
    blobGroups.held.length = 0;
    blobGroups.bytes = 1;
    await shell(bridge, async () => {
      await writeFile(a, "first\n");
      await writeFile(join(root, "src", "gone.py"), "new\n");
      git(root, "add", "src/gone.py");
    });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", previousText: "index\n", generatedText: "first\n" },
      { path: "src/gone.py", language: "python", previousText: "gone\n", generatedText: "new\n" },
    ]);
    // Recovery asks for the index and HEAD together: 6 + 4 bytes for a.py, 4 + 5 for gone.py.
    expect(blobGroups.held.at(-1)).toEqual([10, 9]);
    expect(blobGroups.asked).toBe(GROUP_BYTES);
  });

  // Each change is its own group here, so a verdict made from another change's blobs, or before Git answered its own,
  // differs from the existing cases' one group, or is made up for by a look on the branches.
  it.each([
    ["a switch", twoBranches, (root: string) => git(root, "switch", "--quiet", "other"), []],
    ["a pull", twoBranches, (root: string) => git(root, "pull", "--quiet", "--ff-only", ".", "other"), []],
    ["a merge stopped on conflicts in a pass where Git could not list the unmerged entries", conflictingBranches, mergeUnlisted, []],
    ["a checkout that writes CRLF line breaks", crlfBranches, (root: string) => git(root, "checkout", "--quiet", "other"), []],
    ["a switch and an edit in one command", twoBranches, async (root: string) => {
      git(root, "switch", "--quiet", "other");
      await writeFile(join(root, "src", "a.py"), "old\nviolation\nmine\n");
    }, [{ path: "src/a.py", language: "python", previousText: "old\nviolation\n", generatedText: "old\nviolation\nmine\n" }]],
  ])("gives the verdicts of one group to %s, read a file at a time", async (_name, setup, act, edits) => {
    const root = await setup();
    const { bridge, auditGeneratedEdits } = await opened(root);
    blobGroups.held.length = 0;
    blobGroups.bytes = 1;
    asyncGitCalls.args.length = 0;
    try {
      await shell(bridge, () => act(root));
    } finally {
      asyncGitCalls.failing = undefined;
    }
    expect(blobGroups.held[0]?.length).toBeGreaterThan(1);
    if (edits.length === 0) expect(looksOnBranches()).toBe(false);
    if (act === mergeUnlisted) {
      expect(asyncGitCalls.args.some(args => args.includes("--no-such-option"))).toBe(true);
      expect(blobGroups.held[1]?.length).toBeGreaterThan(1);
    }
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual(edits);
  });

  // Git answers the next files as the reading makes a group's verdicts, so files of 200 kB, more than a pipe holds,
  // leave Git to resolve HEAD for the later ones after the commit: those hold its blob, and the reading is made again.
  it("audits each file its command committed between two groups of a reading, from the tree before the commit", async () => {
    const { root, files } = await branchesOfMany(6, 40_000);
    const { bridge, auditGeneratedEdits } = await opened(root);
    blobGroups.bytes = 1;
    await shell(bridge, async () => {
      for (const file of files) await writeFile(file, `${"main\n".repeat(40_000)}mine\n`);
      git(root, "add", ".");
      blobGroups.between.push(() => git(root, "commit", "--quiet", "-m", "mine"));
    });
    expect(blobGroups.between).toEqual([]);
    const edits = auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits);
    expect(edits.map(({ path, previousText, generatedText }) => [path, previousText?.length, generatedText?.length])).toEqual(
      files.map((_, at) => [`src/m${at}.py`, 200_000, 200_005]),
    );
  });
});
