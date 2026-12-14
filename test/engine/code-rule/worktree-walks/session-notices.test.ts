import { execFileSync } from "node:child_process";
import { type Dir, writeFileSync } from "node:fs";
import { link, mkdir, mkdtemp, realpath, rename, unlink, writeFile } from "node:fs/promises";
import type * as FileSystem from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BOUNDARY_DISCOVERY_WAIT_MS, CodeRuleBridge, withForegroundEventPriority } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleAuditor, CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import type { TreeWatch } from "../../../../src/engine/code-rule/tree-watch.js";
import { LinkedFiles, SessionNotices, type SessionReads, SharedTreeWatch, WorktreeNotices } from "../../../../src/engine/code-rule/worktree-notices.js";
import { WorktreeLooks } from "../../../../src/engine/code-rule/worktree-look.js";
import { RepositoryWorktreeWalks, WORKTREE_FULL_WALK_MS, WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { StampTreeWatch } from "./support/stamp-tree-watch.js";
import { effectOf } from "../../../support/engine/tool-effects.js";

/**
 * Every folder a walk listed, by its absolute path: a whole walk lists each folder of the session folder. `after` holds,
 * by a folder's absolute path, what runs once the next listing of it was read to its end.
 */
const listed = vi.hoisted(() => ({ folders: [] as string[], after: new Map<string, () => Promise<void>>() }));
/**
 * While `on`: each path looked at (lstat), by its absolute path, the most looks in flight at once, and each path whose
 * spelling was looked at (realpath).
 */
const looked = vi.hoisted(() => ({ on: false, paths: [] as string[], inFlight: 0, most: 0, spelled: [] as string[] }));
/** By absolute path, how many of the next opens fail as Windows fails one while another program holds the file with no sharing. */
const held = vi.hoisted(() => new Map<string, number>());
vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof FileSystem>();
  return {
    ...actual,
    open: async (...args: Parameters<typeof actual.open>) => {
      const path = String(args[0]);
      const left = held.get(path) ?? 0;
      if (left > 0) {
        held.set(path, left - 1);
        throw Object.assign(new Error(`EBUSY: resource busy or locked, open '${path}'`), { code: "EBUSY" });
      }
      return await actual.open(...args);
    },
    opendir: async (...args: Parameters<typeof actual.opendir>) => {
      const folder = String(args[0]);
      listed.folders.push(folder);
      const listing = await actual.opendir(...args);
      const after = listed.after.get(folder);
      if (after === undefined) return listing;
      listed.after.delete(folder);
      // Only the walk's `for await` reads the listing.
      return { async *[Symbol.asyncIterator]() { yield* listing; await after(); } } as unknown as Dir;
    },
    lstat: async (...args: Parameters<typeof actual.lstat>) => {
      if (!looked.on) return await actual.lstat(...args);
      looked.paths.push(String(args[0]));
      looked.most = Math.max(looked.most, (looked.inFlight += 1));
      try {
        return await actual.lstat(...args);
      } finally {
        looked.inFlight -= 1;
      }
    },
    realpath: async (...args: Parameters<typeof actual.realpath>) => {
      if (looked.on) looked.spelled.push(String(args[0]));
      return await actual.realpath(...args);
    },
  };
});

const bridges: CodeRuleBridge[] = [];
const watches: SharedTreeWatch[] = [];
const folders: string[] = [];
afterEach(async () => {
  await Promise.all(bridges.splice(0).map(async bridge => await bridge.close()));
  for (const watch of watches.splice(0)) watch.close();
  await Promise.all(folders.splice(0).map(async folder => await removeFolder(folder)));
  listed.folders.length = 0;
  listed.after.clear();
  held.clear();
  Object.assign(looked, { on: false, paths: [], inFlight: 0, most: 0, spelled: [] });
});

/** A watch that tells what the platform's engine watch tells: on Linux the entries of each folder it is given, else the whole tree. */
function platformWatch(): StampTreeWatch {
  return new StampTreeWatch({ byFolder: process.platform === "linux" });
}

/** A session folder of three packages of one Python file each, `m.py`, and `more` files more each (`m0.py` and on). */
async function workspace(more = 0): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-notices-")));
  folders.push(root);
  for (const name of ["pkg_0", "pkg_1", "pkg_2"]) {
    await mkdir(join(root, "src", name), { recursive: true });
    await writeFile(join(root, "src", name, "m.py"), `def ${name}():\n    return 1\n`);
    for (let index = 0; index < more; index += 1) await writeFile(join(root, "src", name, `m${index}.py`), `def ${name}_${index}():\n    return 1\n`);
  }
  return root;
}

/** A folder outside the session folder, with a second name in it for each of `files` (absolute paths in `root`). */
async function linkedOutside(root: string, files: readonly string[]): Promise<string> {
  const outside = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-notices-link-")));
  folders.push(outside);
  for (const [index, file] of files.entries()) await link(file, join(outside, `${index}.py`));
  return outside;
}

/**
 * A bridge over `root` whose walk of the other worktrees (none here) takes its notices from `watch`, as the engine
 * service's walks share the engine's, opened, with its first walks done.
 */
async function opened(root: string, watch: StampTreeWatch): Promise<{ bridge: CodeRuleBridge; audits: CodeRuleEditBatch[] }> {
  const audits: CodeRuleEditBatch[] = [];
  const auditor: CodeRuleAuditor = {
    openWorkspace: async () => undefined,
    acceptsPath: () => true,
    // The session works in its own checkout alone: the walk of the other worktrees runs, with none to read.
    workingCheckout: () => root,
    auditGeneratedEdits: async (_sessionId, batch) => {
      audits.push(batch);
      return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
    },
    close: async () => undefined,
  };
  const shared = new SharedTreeWatch(watch);
  watches.push(shared);
  const worktreeWalks = new WorktreeWalks({ gapMs: 0, notices: new WorktreeNotices({ treeWatch: shared.user() }), sessionWatch: () => shared.user() });
  const bridge = new CodeRuleBridge(root, auditor, { worktreeWalks });
  bridges.push(bridge);
  await bridge.openWorkspace("session-1");
  // The session's first walk of the other worktrees, after its first passes, hands the folder its watch; the next pass
  // reads the folder whole with the watch up, and on Linux one more, once the watch took up the folders it walked.
  for (let pass = 0; pass < 3; pass += 1) await bridge.checkpoint("turn");
  // The walk of the other worktrees takes the watch's notices too: none runs while a test's command writes.
  await bridge.settleWorktreeWalk();
  listed.folders.length = 0;
  return { bridge, audits };
}

/** Runs a shell command whose effect is `write`, and answers its result. */
async function command(bridge: CodeRuleBridge, id: string, write: () => Promise<void>): Promise<void> {
  await bridge.begin(id, effectOf("Bash", { command: "python3 tools/rewrite.py" }), { command: "python3 tools/rewrite.py" });
  await write();
  await bridge.finish(id);
}

/** The paths each audit checked, in order. */
function checked(audits: readonly CodeRuleEditBatch[]): string[][] {
  return audits.map(batch => batch.edits.map(edit => edit.path));
}

/**
 * The notices of `root` on Windows (one watch of the whole tree), and a pass of them as the bridge runs one: `ignores`
 * is what Git named that tells it what to ignore beyond the folder's `.gitignore` files, undefined when it named none.
 * Says whether the pass read the whole folder.
 */
function ignorePasses(root: string): { notices: SessionNotices; pass: (ignores: string | undefined, whole?: boolean) => boolean } {
  const notices = new SessionNotices(root, { platform: "win32", fullWalkMs: WORKTREE_FULL_WALK_MS, now: () => 0 });
  notices.use(new StampTreeWatch());
  const seen = { folders: new Set(["", "src"]), leftOut: new Set<string>() };
  const pass = (ignores: string | undefined, whole = false): boolean => {
    const reads = notices.begin(whole, whole ? undefined : ignores);
    notices.ended(reads.whole ? seen : undefined, { linked: reads.linked, files: 3 }, ignores);
    return reads.whole;
  };
  return { notices, pass };
}

describe("a shell command's result reads the session folder by its change notices", () => {
  it("watches the session folder through the engine watch the repository's walk shares, and not without one", async () => {
    const root = await workspace();
    const watch = new StampTreeWatch();
    const repositories = new RepositoryWorktreeWalks({ treeWatch: watch });
    try {
      const session = repositories.of("repository").sessionWatch();
      expect(session?.watch(root, [""])).toBe(true);
      expect(watch.folders.get(root)).toEqual([""]);
      session?.close();
      expect(watch.unwatched).toEqual([root]);
    } finally {
      repositories.close();
    }
    expect(new WorktreeWalks().sessionWatch()).toBeUndefined();
  });

  it("reads only the paths a notice named, and checks the write at the result", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    // On Linux the watch follows each folder the whole walk walked into; elsewhere it holds the whole tree.
    expect(new Set(watch.folders.get(root))).toEqual(new Set(process.platform === "linux" ? ["", "src", "src/pkg_0", "src/pkg_1", "src/pkg_2"] : [""]));

    await command(bridge, "shell-1", async () => await writeFile(join(root, "src", "pkg_1", "new.py"), "eval(x)\n"));
    expect(listed.folders).toEqual([]);
    expect(audits).toEqual([expect.objectContaining({
      checkpoints: ["edit", "function"],
      edits: [expect.objectContaining({ path: "src/pkg_1/new.py", generatedText: "eval(x)\n" })],
    })]);

    // A removal is checked at the result too, and a command that writes nothing reads nothing.
    await command(bridge, "shell-2", async () => await unlink(join(root, "src", "pkg_0", "m.py")));
    await command(bridge, "shell-3", async () => undefined);
    expect(listed.folders).toEqual([]);
    expect(audits.at(-1)?.edits).toEqual([expect.objectContaining({ path: "src/pkg_0/m.py", deleted: true })]);
    expect(audits).toHaveLength(2);
  });

  it("checks at a command's own result a file it was still writing when another command's result read the folder", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    await bridge.begin("shell-long", effectOf("Bash", { command: "python3 tools/rewrite.py" }), { command: "python3 tools/rewrite.py" });
    await writeFile(join(root, "src", "pkg_1", "m.py"), "eval(x)\n");
    // The long command may be part way through writing m.py: the short one's result leaves it to the walk after.
    await command(bridge, "shell-short", async () => undefined);
    expect(checked(audits).flat()).not.toContain("src/pkg_1/m.py");

    // No notice names m.py again, and its writer's result still checks it, as a whole walk there does.
    await bridge.finish("shell-long");
    expect(checked(audits).at(-1)).toEqual(["src/pkg_1/m.py"]);
  });

  it("reads at a command's own result the file another command's result left to it by name, not the whole folder", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    await bridge.begin("shell-long", effectOf("Bash", { command: "python3 tools/rewrite.py" }), { command: "python3 tools/rewrite.py" });
    await writeFile(join(root, "src", "pkg_1", "m.py"), "eval(x)\n");
    await command(bridge, "shell-short", async () => undefined);
    listed.folders.length = 0;
    await bridge.finish("shell-long");
    expect(checked(audits).at(-1)).toEqual(["src/pkg_1/m.py"]);
    // The short command's result named the file it left to the walk after: no folder is listed to find it again.
    expect(listed.folders).toEqual([]);
  });

  it("reads the paths a notice named many at once, looking at each no more often than the whole walk does", async () => {
    // Large enough that 40 paths stay under half of what the whole walk looks at.
    const root = await workspace(30);
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    const files = (name: string): string[] => Array.from({ length: 40 }, (_, index) => join(root, "src", "pkg_1", `${name}${index}.py`));
    const looks = (paths: readonly string[]): number => looked.paths.filter(path => paths.includes(path)).length;
    const noticed = files("noticed");
    looked.on = true;
    await command(bridge, "shell-1", async () => {
      for (const path of noticed) await writeFile(path, "eval(x)\n");
    });
    expect(listed.folders).toEqual([]);
    expect(checked(audits).flat()).toHaveLength(noticed.length);
    // On a network or virtualised mount each look is a round trip: one at a time, a large write's result would wait
    // longer than the whole walk, which looks at files in waves.
    expect(looked.most).toBeGreaterThan(1);
    const noticedLooks = looks(noticed);

    // The same write as no notice tells of, which the turn's end reads by a whole walk.
    const walked = files("walked");
    await command(bridge, "shell-2", async () => await watch.unnoticed(root, async () => {
      for (const path of walked) await writeFile(path, "eval(x)\n");
    }));
    await bridge.checkpoint("turn");
    expect(listed.folders.length).toBeGreaterThan(0);
    expect(checked(audits).flat()).toHaveLength(noticed.length + walked.length);
    // At most: on Windows the whole walk now and then looks at a file once more than here.
    expect(noticedLooks).toBeLessThanOrEqual(looks(walked));
  });

  it("does not check again at the next result what an edit tool wrote and its own result checked", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    const path = join(root, "src", "pkg_2", "m.py");
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await writeFile(path, "def pkg_2():\n    return 2\n");
    await bridge.finish("edit-1");
    await command(bridge, "shell-1", async () => undefined);
    expect(checked(audits)).toEqual([["src/pkg_2/m.py"]]);
    expect(listed.folders).toEqual([]);
  });

  it("checks at the turn's end, by a whole walk, a write no notice told of", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    // As a memory-mapped write: the watch tells nothing of it.
    await command(bridge, "shell-1", async () => await watch.unnoticed(root, () => writeFile(join(root, "src", "pkg_0", "m.py"), "eval(y)\n")));
    expect(audits).toEqual([]);

    await bridge.checkpoint("turn");
    expect(listed.folders.length).toBeGreaterThan(0);
    // Still the session's own write, as its command ran when the file was stamped: checked, not only recorded.
    expect(audits).toEqual([expect.objectContaining({
      checkpoints: ["turn"],
      edits: [expect.objectContaining({ path: "src/pkg_0/m.py", generatedText: "eval(y)\n" })],
    })]);
    expect(audits[0]).not.toHaveProperty("mode");
  });

  it("goes on, when opened again, from the last whole walk, not from a pass of noticed paths", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const { bridge } = await opened(root, watch);
    const since = (await bridge.walkResume())?.since;
    await command(bridge, "shell-1", async () => await watch.unnoticed(root, () => writeFile(join(root, "src", "pkg_0", "m.py"), "eval(y)\n")));
    // A session suspended now still judges, once opened again, the write no notice told of.
    expect(since).toBeDefined();
    expect((await bridge.walkResume())?.since).toBe(since);
  });

  it("walks the whole folder at a result after notices were lost or the watch ended, and checks the write there", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    await command(bridge, "shell-1", async () => {
      await writeFile(join(root, "src", "pkg_0", "m.py"), "eval(a)\n");
      watch.lose(root);
    });
    expect(listed.folders.length).toBeGreaterThan(0);
    listed.folders.length = 0;
    await command(bridge, "shell-2", async () => {
      await writeFile(join(root, "src", "pkg_1", "m.py"), "eval(b)\n");
      watch.end(root);
    });
    expect(listed.folders.length).toBeGreaterThan(0);
    expect(checked(audits)).toEqual([["src/pkg_0/m.py"], ["src/pkg_1/m.py"]]);
    // The whole walk watched the folder again: a later write is still checked at its result.
    await command(bridge, "shell-3", async () => await writeFile(join(root, "src", "pkg_2", "m.py"), "eval(c)\n"));
    expect(checked(audits).at(-1)).toEqual(["src/pkg_2/m.py"]);
  });

  it("walks the whole folder at every result while the folder cannot be watched", async () => {
    const root = await workspace();
    const watch = platformWatch();
    watch.unwatchable(root);
    const { bridge, audits } = await opened(root, watch);
    await command(bridge, "shell-1", async () => await writeFile(join(root, "src", "pkg_0", "m.py"), "eval(a)\n"));
    expect(listed.folders.length).toBeGreaterThan(0);
    expect(checked(audits)).toEqual([["src/pkg_0/m.py"]]);
  });

  it("walks a folder a command made, and checks the files in it at the result", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    await command(bridge, "shell-1", async () => {
      await mkdir(join(root, "src", "pkg_3"));
      await writeFile(join(root, "src", "pkg_3", "m.py"), "eval(d)\n");
    });
    expect(listed.folders).toContain(join(root, "src", "pkg_3"));
    expect(checked(audits)).toEqual([["src/pkg_3/m.py"]]);
  });

  it("checks at their own results the writes into a folder a command deleted and made again", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    const made = join(root, "src", "pkg_0");
    // As a code generator that empties its output folder: on Linux the watch lets go of the folder that went.
    await command(bridge, "shell-1", async () => {
      await removeFolder(made);
      await mkdir(made);
      await writeFile(join(made, "m.py"), "eval(g)\n");
    });
    await command(bridge, "shell-2", async () => await writeFile(join(made, "after.py"), "eval(h)\n"));
    expect(checked(audits).at(-1)).toEqual(["src/pkg_0/after.py"]);
    await command(bridge, "shell-3", async () => await writeFile(join(made, "later.py"), "eval(i)\n"));
    expect(checked(audits).at(-1)).toEqual(["src/pkg_0/later.py"]);
  });

  it("walks the whole folder at the next result after a write into a new folder while a walk listed it", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    const made = join(root, "src", "pkg_3");
    // Written once the result's whole walk read the new folder, before Linux's watch takes the folder up.
    listed.after.set(made, async () => await writeFile(join(made, "b.py"), "eval(f)\n"));
    await command(bridge, "shell-1", async () => {
      await mkdir(made);
      await writeFile(join(made, "a.py"), "eval(d)\n");
    });
    expect(checked(audits)).toEqual([["src/pkg_3/a.py"]]);
    expect(bridge.observedDigest("src/pkg_3/b.py")).toBeUndefined();
    // Read at the next result, as a whole walk reads it: on Linux by a whole walk, since no notice tells of it.
    await command(bridge, "shell-2", async () => undefined);
    expect(bridge.observedDigest("src/pkg_3/b.py")).toBeDefined();
  });

  it("checks at the result a write through a name outside the session folder", async () => {
    const root = await workspace();
    const outside = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-notices-link-")));
    folders.push(outside);
    await link(join(root, "src", "pkg_0", "m.py"), join(outside, "m.py"));
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    // No notice of the session folder tells of a write through another folder's name.
    await command(bridge, "shell-1", async () => await watch.unnoticed(root, () => writeFile(join(outside, "m.py"), "eval(z)\n")));
    expect(listed.folders).toEqual([]);
    expect(audits).toEqual([expect.objectContaining({
      checkpoints: ["edit", "function"],
      edits: [expect.objectContaining({ path: "src/pkg_0/m.py", generatedText: "eval(z)\n" })],
    })]);
  });

  // The pass at a command's result reads the paths its notices name, and lets no call of the session go: only a walk of
  // the whole folder does, keeping for a file it could not read the calls that may have written it. So a write the pass
  // could not read stays the session's until a walk reads it, which the read error makes the next result's pass.
  it("checks at the next result, as the session's, a command's write the pass at its own result could not read", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    const path = join(root, "src", "pkg_0", "m.py");
    await command(bridge, "shell-1", async () => {
      await writeFile(path, "eval(x)\n");
      held.set(path, 1);
    });
    expect(listed.folders).toEqual([]);
    expect(audits.map(batch => batch.edits.map(edit => ({ path: edit.path, readError: edit.readError })))).toEqual([
      [{ path: "src/pkg_0/m.py", readError: expect.stringContaining("EBUSY") }],
    ]);
    await command(bridge, "shell-2", async () => undefined);
    expect(audits.at(-1)?.edits).toEqual([expect.objectContaining({ path: "src/pkg_0/m.py", generatedText: "eval(x)\n" })]);
    // Checked as the session's edit, not recorded as another writer's.
    expect(audits.at(-1)).not.toHaveProperty("mode");
  });

  it("reads a linked file no notice named by its stamp alone, and only it", async () => {
    const root = await workspace();
    const file = join(root, "src", "pkg_0", "m.py");
    await linkedOutside(root, [file]);
    const { bridge, audits } = await opened(root, platformWatch());
    looked.on = true;
    await command(bridge, "shell-1", async () => undefined);
    expect(listed.folders).toEqual([]);
    // The pass also looks for the checkout's `.git` entry to read its HEAD (`readGitHead`), and where the system has no
    // `O_NOFOLLOW` (Windows) it looks at the entry before opening it: Git's look, not the walk's. This folder holds no
    // Git repository, so the look finds nothing there and the pass reads no HEAD.
    const gitEntry = join(root, ".git");
    const walkLooks = looked.paths.filter(path => path.startsWith(root) && path !== gitEntry);
    // Its spelling is the walk's own, which no look at the folder needs to confirm.
    expect(walkLooks).toEqual([file]);
    expect(looked.spelled).not.toContain(file);
    expect(audits).toEqual([]);
  });

  it("checks at a later result a write through the other name of a file a command linked into the folder", async () => {
    const root = await workspace();
    const outside = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-notices-link-")));
    folders.push(outside);
    await writeFile(join(outside, "linked.py"), "def linked():\n    return 1\n");
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    const told = (): string[] => watch.told.flatMap(notice => [...notice.changed, ...notice.renamed]);
    await command(bridge, "shell-1", async () => await link(join(outside, "linked.py"), join(root, "src", "pkg_0", "linked.py")));
    expect(told()).toContain("src/pkg_0/linked.py");
    watch.told.length = 0;
    // Written under a hold, so no take of the watch can tell of the write.
    await command(bridge, "shell-2", async () => await watch.unnoticed(root, async () => writeFileSync(join(outside, "linked.py"), "eval(z)\n")));
    // No notice named the file: the pass read it as a linked file the last pass found.
    expect(told()).not.toContain("src/pkg_0/linked.py");
    expect(listed.folders).toEqual([]);
    expect(audits.at(-1)?.edits).toEqual([expect.objectContaining({ path: "src/pkg_0/linked.py", generatedText: "eval(z)\n" })]);
  });

  it("reads by notices again at the result after one whose pass of noticed paths fell back to a whole walk", async () => {
    // Twelve linked files of 38 looks: under the bound once, past it if the fallback's walk noted them a second time.
    const root = await workspace(10);
    const files = [...["m", ...Array.from({ length: 10 }, (_, index) => `m${index}`)].map(file => join(root, "src", "pkg_0", `${file}.py`)), join(root, "src", "pkg_1", "m.py")];
    await linkedOutside(root, files);
    const { bridge } = await opened(root, platformWatch());
    // On a volume that ignores case, the old spelling still finds the file: only a whole walk reads it.
    await command(bridge, "shell-1", async () => await rename(join(root, "src", "pkg_2", "m.py"), join(root, "src", "pkg_2", "M.py")));
    listed.folders.length = 0;
    await command(bridge, "shell-2", async () => undefined);
    expect(listed.folders).toEqual([]);
  });

  it("walks the whole folder at a result whose linked files reach half of what the whole walk looked at", async () => {
    // A checkout whose files a copy made by links shares (cp -al): reading each file again would cost more than the walk.
    const root = await workspace(10);
    const files = ["pkg_0", "pkg_1", "pkg_2"].flatMap(name => ["m", ...Array.from({ length: 10 }, (_, index) => `m${index}`)].map(file => join(root, "src", name, `${file}.py`)));
    const outside = await linkedOutside(root, files);
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    await command(bridge, "shell-1", async () => await watch.unnoticed(root, () => writeFile(join(outside, "0.py"), "eval(z)\n")));
    expect(listed.folders.length).toBeGreaterThan(0);
    // Still checked at its own result: the whole walk finds the write.
    expect(checked(audits)).toEqual([["src/pkg_0/m.py"]]);
  });

  it("records at the result each file of a folder a command moved out of the session folder as gone", async () => {
    const root = await workspace();
    const away = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-notices-away-")));
    folders.push(away);
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    // The system tells of the folder alone: nothing watches its files once they are elsewhere.
    await command(bridge, "shell-1", async () => {
      await rename(join(root, "src", "pkg_0"), join(away, "pkg_0"));
      watch.movedAway(root);
    });
    expect(audits).toEqual([expect.objectContaining({ edits: [expect.objectContaining({ path: "src/pkg_0/m.py", deleted: true })] })]);
  });

  it("reports an unlisted file a command wrote past the size limit at a turn's end that answers before its walk", async () => {
    const root = await workspace();
    const { bridge } = await opened(root, platformWatch());
    await command(bridge, "shell-1", async () => await writeFile(join(root, "src", "pkg_0", "dump.raw"), "x".repeat(1_000_001)));
    expect(listed.folders).toEqual([]);
    // The turn's whole walk is held at a folder past the boundary's wait, so the turn answers with what the result found.
    const held = Promise.withResolvers<void>();
    const release = Promise.withResolvers<void>();
    listed.after.set(join(root, "src", "pkg_1"), async () => {
      held.resolve();
      await release.promise;
    });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const answer = bridge.checkpoint("turn");
      await held.promise;
      vi.advanceTimersByTime(BOUNDARY_DISCOVERY_WAIT_MS);
      expect((await answer).failures).toContainEqual(expect.objectContaining({
        code: "source-incomplete", message: expect.stringContaining("src/pkg_0/dump.raw: Source exceeds 1000000 byte policy limit"),
      }));
    } finally {
      vi.useRealTimers();
      release.resolve();
    }
    await bridge.checkpoint("turn");
  });

  it("records at the result a file renamed to another case as gone under its old name", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    // On a volume that ignores case (Windows, macOS), the old name still finds the file.
    await command(bridge, "shell-1", async () => await rename(join(root, "src", "pkg_0", "m.py"), join(root, "src", "pkg_0", "M.py")));
    expect(audits).toEqual([expect.objectContaining({
      edits: [
        expect.objectContaining({ path: "src/pkg_0/M.py" }),
        expect.objectContaining({ path: "src/pkg_0/m.py", deleted: true }),
      ],
    })]);
  });

  it("asks the engine again at the next whole pass to watch a folder it refused alone, and reads by notices once it does", async () => {
    const root = await workspace();
    const watch = platformWatch();
    watch.unwatchable(root);
    const { bridge, audits } = await opened(root, watch);
    // The engine takes the folder again, as once Linux's watch budget has room: the turn's end watches it, and on Linux
    // the one after takes up the folders it walked.
    watch.watchable(root);
    for (let pass = 0; pass < 2; pass += 1) await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    listed.folders.length = 0;

    await command(bridge, "shell-1", async () => await writeFile(join(root, "src", "pkg_0", "m.py"), "eval(a)\n"));

    expect(listed.folders).toEqual([]);
    expect(checked(audits).at(-1)).toEqual(["src/pkg_0/m.py"]);
  });

  it("notes the files with another name while they stay under half of what the last whole walk looked at", () => {
    const linked = new LinkedFiles(7);
    for (const path of ["a", "b", "c"]) linked.note(path);
    // Three of seven looks: a pass of noticed paths reads each.
    expect(linked.paths).toEqual(["a", "b", "c"]);
    expect(linked.keep(7)).toEqual(new Set(["a", "b", "c"]));
    // A fourth reaches the bound: no more are noted, and none is kept.
    linked.note("d");
    linked.note("e");
    expect(linked.paths).toEqual([]);
    expect(linked.keep(100)).toBeUndefined();
    // Before a whole walk set the bound, every one is noted, and kept only under half of what the walk looked at.
    const first = new LinkedFiles(Number.POSITIVE_INFINITY);
    for (const path of ["a", "b", "c"]) first.note(path);
    expect(first.paths).toEqual(["a", "b", "c"]);
    expect(first.keep(6)).toBeUndefined();
    expect(first.keep(7)).toEqual(new Set(["a", "b", "c"]));
  });

  it("hands each whole walk the bound the last one set, and reads by notices again once a walk finds fewer linked files", async () => {
    const root = await workspace();
    const notices = new SessionNotices(root, { platform: "win32", fullWalkMs: WORKTREE_FULL_WALK_MS });
    notices.use(new StampTreeWatch());
    const seen = { folders: new Set(["", "src", "src/pkg_0"]), leftOut: new Set<string>() };
    // The first whole walk: three linked files of six looks (three files, three folders).
    const first = notices.begin(false);
    for (const path of ["a", "b", "c"]) first.linked.note(path);
    expect(first.linked.paths).toEqual(["a", "b", "c"]);
    notices.ended(seen, { linked: first.linked, files: 3 });
    // At the bound: the next pass reads the whole folder, and its walk notes the linked files only under the bound.
    const second = notices.begin(false);
    expect(second.whole).toBe(true);
    for (const path of ["a", "b", "c"]) second.linked.note(path);
    expect(second.linked.paths).toEqual([]);
    notices.ended(seen, { linked: second.linked, files: 3 });
    // Only the fact was kept: the pass after reads the whole folder again; it finds one, which the next pass reads by its
    // stamp alone.
    const third = notices.begin(false);
    expect(third.whole).toBe(true);
    third.linked.note("a");
    notices.ended(seen, { linked: third.linked, files: 3 });
    expect(notices.begin(false)).toEqual({ whole: false, paths: new Map([["a", "stamp"]]), linked: expect.any(LinkedFiles) });
    notices.close();
  });

  it("walks the whole folder at the first pass ten minutes after the last whole walk began, and reads by notices again after it", async () => {
    const root = await workspace();
    let now = 0;
    const notices = new SessionNotices(root, { platform: "win32", fullWalkMs: WORKTREE_FULL_WALK_MS, now: () => now });
    notices.use(new StampTreeWatch());
    const seen = { folders: new Set(["", "src"]), leftOut: new Set<string>() };
    const pass = (at: number, whole = false): SessionReads => {
      now = at;
      return notices.begin(whole);
    };
    const end = (reads: SessionReads): void => notices.ended(reads.whole ? seen : undefined, { linked: reads.linked, files: 3 });
    end(pass(0));
    const at599 = pass(599_000);
    expect(at599.whole).toBe(false);
    end(at599);
    const at601 = pass(601_000);
    expect(at601.whole).toBe(true);
    // Timed from when the walk began, not from when it ended.
    now = 640_000;
    end(at601);
    const later = pass(641_000);
    expect(later.whole).toBe(false);
    end(later);
    const again = pass(1_201_500);
    expect(again.whole).toBe(true);
    end(again);
    // A turn's end walks whole, and the ten minutes run from it.
    end(pass(1_500_000, true));
    expect(pass(1_802_000).whole).toBe(false);
    notices.close();
  });

  it("weighs what Git ignores beyond the .gitignore files against the last whole pass that knew it, through a pass whose Git read failed", async () => {
    const { notices, pass } = ignorePasses(await workspace());
    pass("gen/", true);
    expect(pass("gen/")).toBe(false);
    // Git failed or ran past its time limit: nothing vouches for the files, so the pass reads whole.
    expect(pass(undefined)).toBe(true);
    expect(pass("gen/")).toBe(false);
    // Before, the failed pass forgot what the last one knew, and a command's change to info/exclude after it waited for
    // the turn's end.
    expect(pass("")).toBe(true);
    notices.close();
  });

  it("reads the whole folder once Git names what it ignores beyond the .gitignore files after no whole pass could, and by notices while it names none", async () => {
    const { notices, pass } = ignorePasses(await workspace());
    // The first whole pass's Git read failed, or the folder is in no repository.
    pass(undefined, true);
    expect(pass(undefined)).toBe(false);
    // Before, nothing had moved until a whole pass knew the files: a change made before this pass waited for the turn's
    // end.
    expect(pass("gen/")).toBe(true);
    expect(pass("gen/")).toBe(false);
    notices.close();
  });

  it("reads by notices while Git keeps naming none of what it ignores beyond the .gitignore files, once a whole pass read with none", async () => {
    const { notices, pass } = ignorePasses(await workspace());
    pass("gen/", true);
    expect(pass(undefined)).toBe(true);
    // Before, every pass read the whole folder while Git kept failing.
    expect(pass(undefined)).toBe(false);
    // Git names them again, then none: their text is not what it named, so the pass reads whole.
    expect(pass("gen/")).toBe(false);
    expect(pass(undefined)).toBe(true);
    notices.close();
  });

  it("checks a write no notice told of at the first result ten minutes after the last whole walk began, and reads by notices after it", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    // The clock the period is read by; closed with the bridge, so no walk sleeps on a clock put back.
    bridges.splice(bridges.indexOf(bridge), 1);
    const start = Date.now();
    let at = start;
    const clock = vi.spyOn(Date, "now").mockImplementation(() => at);
    try {
      await bridge.checkpoint("turn");
      at = start + 1_000;
      // As a write through a hard link made to a name outside the folder after that walk: no notice tells of it.
      await command(bridge, "shell-1", async () => await watch.unnoticed(root, async () => writeFileSync(join(root, "src", "pkg_0", "m.py"), "eval(w)\n")));
      listed.folders.length = 0;
      at = start + 599_000;
      await command(bridge, "shell-2", async () => undefined);
      expect(listed.folders).toEqual([]);
      expect(audits).toEqual([]);
      at = start + 601_000;
      await command(bridge, "shell-3", async () => undefined);
      expect(listed.folders.length).toBeGreaterThan(0);
      expect(checked(audits)).toEqual([["src/pkg_0/m.py"]]);
      listed.folders.length = 0;
      at = start + 602_000;
      await command(bridge, "shell-4", async () => undefined);
      expect(listed.folders).toEqual([]);
    } finally {
      await bridge.close();
      clock.mockRestore();
    }
  });

  // Git reads these from outside what the folder's notices weigh: `.git` is left out, and `core.excludesFile` lies
  // elsewhere. The other worktrees' walk reads each worktree once they change (`WorktreeLooks`).
  it.each([
    ["the repository's info/exclude stops ignoring a folder", async (root: string) => {
      await writeFile(join(root, ".git", "info", "exclude"), "gen/\n");
      return async () => await writeFile(join(root, ".git", "info", "exclude"), "");
    }],
    ["its configuration names another excludes file", async (root: string) => {
      const elsewhere = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-notices-excludes-")));
      folders.push(elsewhere);
      await writeFile(join(elsewhere, "ignore"), "gen/\n");
      execFileSync("git", ["-C", root, "config", "core.excludesFile", join(elsewhere, "ignore")]);
      return async () => {
        execFileSync("git", ["-C", root, "config", "core.excludesFile", join(elsewhere, "none")]);
      };
    }],
  ] as const)("walks the whole folder at a result after a command changed what Git ignores outside the folder's .gitignore files: %s", async (_case, ignoring) => {
    const root = await workspace();
    const git = (...args: string[]): void => void execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd: root, stdio: "ignore" });
    git("init", "--quiet");
    git("add", ".");
    git("commit", "--quiet", "-m", "seed");
    await mkdir(join(root, "gen"));
    const stopIgnoring = await ignoring(root);
    const { bridge, audits } = await opened(root, platformWatch());
    // In a repository too, a result reads only the paths notices named while what Git ignores stays as it was.
    await command(bridge, "shell-1", async () => await writeFile(join(root, "src", "pkg_0", "m.py"), "eval(a)\n"));
    expect(listed.folders).toEqual([]);
    await command(bridge, "shell-2", async () => {
      await stopIgnoring();
      await writeFile(join(root, "gen", "bad.py"), "eval(e)\n");
    });
    // Before, the result read only the paths notices named, and a notice of a file under a folder Git ignored counted
    // for nothing: the write waited for the turn's end.
    expect(listed.folders.length).toBeGreaterThan(0);
    expect(checked(audits)).toEqual([["src/pkg_0/m.py"], ["gen/bad.py"]]);
  });

  it("walks the whole folder at a result after a command changed Git's ignore rules", async () => {
    const root = await workspace();
    const { bridge, audits } = await opened(root, platformWatch());
    await command(bridge, "shell-1", async () => {
      await writeFile(join(root, ".gitignore"), "build/\n");
      await writeFile(join(root, "src", "pkg_0", "m.py"), "eval(e)\n");
    });
    expect(listed.folders.length).toBeGreaterThan(0);
    expect(checked(audits)).toEqual([[".gitignore", "src/pkg_0/m.py"]]);
  });

  it("watches the folder no more once the session closed while a result's pass read what Git ignores", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const { bridge } = await opened(root, watch);
    const asked = watch.asked.get(root);
    // The pass at the command's result waits for its read of what Git ignores beyond the .gitignore files; the read then
    // names something new, so the pass reads the whole folder, which watches it again first while its watch is down.
    const read = Promise.withResolvers<string | undefined>();
    const reading = Promise.withResolvers<void>();
    const spy = vi.spyOn(WorktreeLooks.prototype, "ignoresOf").mockImplementation(async () => {
      reading.resolve();
      return await read.promise;
    });
    try {
      await bridge.begin("shell-1", effectOf("Bash", { command: "python3 tools/rewrite.py" }), { command: "python3 tools/rewrite.py" });
      await writeFile(join(root, "src", "pkg_0", "new.py"), "x = 1\n");
      const finished = bridge.finish("shell-1").catch(() => []);
      await reading.promise;

      const closing = bridge.close();
      read.resolve("excluded/");
      await Promise.all([closing, finished]);
    } finally {
      spy.mockRestore();
    }

    expect(watch.folders.has(root)).toBe(false);
    expect(watch.asked.get(root)).toBe(asked);
  });

  it("attaches the session folder watch during initial discovery before any turn checkpoint runs", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const auditor: CodeRuleAuditor = {
      openWorkspace: async () => undefined,
      acceptsPath: () => true,
      workingCheckout: () => root,
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
      close: async () => undefined,
    };
    const shared = new SharedTreeWatch(watch);
    watches.push(shared);
    const worktreeWalks = new WorktreeWalks({ gapMs: 0, notices: new WorktreeNotices({ treeWatch: shared.user() }), sessionWatch: () => shared.user() });
    const bridge = new CodeRuleBridge(root, auditor, { worktreeWalks });
    bridges.push(bridge);
    await bridge.openWorkspace("session-early-watch");
    await bridge.settleWalk();
    // Watch must already cover the session's walked folders before the first turn's Stop arrives.
    expect(new Set(watch.folders.get(root))).toEqual(new Set(process.platform === "linux" ? ["", "src", "src/pkg_0", "src/pkg_1", "src/pkg_2"] : [""]));
    // Watching each folder before listing it lets passAfterBaseline run as a noticed pass (5 listings total, not 10).
    expect(listed.folders).toHaveLength(5);
  });

  it("audits an external edit made during Pass 1 via passAfterBaseline without re-walking untouched folders", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const audits: CodeRuleEditBatch[] = [];
    const auditor: CodeRuleAuditor = {
      openWorkspace: async () => undefined,
      acceptsPath: () => true,
      workingCheckout: () => root,
      auditGeneratedEdits: async (_sessionId, batch) => {
        audits.push(batch);
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      },
      close: async () => undefined,
    };
    const shared = new SharedTreeWatch(watch);
    watches.push(shared);
    const worktreeWalks = new WorktreeWalks({ gapMs: 0, notices: new WorktreeNotices({ treeWatch: shared.user() }), sessionWatch: () => shared.user() });
    const bridge = new CodeRuleBridge(root, auditor, { worktreeWalks });
    bridges.push(bridge);

    const target = join(root, "src", "pkg_1", "m.py");
    listed.after.set(join(root, "src", "pkg_1"), async () => {
      await writeFile(target, "eval(during_pass1)\n");
    });

    await bridge.openWorkspace("session-during-pass1");
    await bridge.settleWalk();
    await bridge.settle();

    expect(listed.folders).toHaveLength(5);
    expect(audits.at(-1)?.edits).toEqual([expect.objectContaining({ path: "src/pkg_1/m.py", generatedText: "eval(during_pass1)\n" })]);
  });

  it("uses noticed paths at a turn's end when no shell command ran, while still auditing external second-writer edits", async () => {
    const root = await workspace();
    const watch = platformWatch();
    const { bridge, audits } = await opened(root, watch);
    const edited = join(root, "src", "pkg_2", "m.py");
    await bridge.begin("edit-1", effectOf("Edit", { file_path: edited }), { file_path: edited });
    await writeFile(edited, "def pkg_2():\n    return 2\n");
    await bridge.finish("edit-1");
    await bridge.begin("read-1", effectOf("Read", { file_path: edited }), { file_path: edited });
    await bridge.finish("read-1");
    listed.folders.length = 0;

    await bridge.checkpoint("turn");
    expect(listed.folders).toEqual([]);
    expect(checked(audits)).toEqual([["src/pkg_2/m.py"]]);

    // An external second writer edits another file outside any hook: Stop still catches it without a whole walk.
    const external = join(root, "src", "pkg_1", "m.py");
    await writeFile(external, "eval(external)\n");
    await bridge.checkpoint("turn");
    expect(listed.folders).toEqual([]);
    expect(audits.at(-1)?.edits).toEqual([expect.objectContaining({ path: "src/pkg_1/m.py", generatedText: "eval(external)\n" })]);

    // Once a shell command runs, Stop still walks whole to catch unnoticed writes.
    await command(bridge, "shell-1", async () => await watch.unnoticed(root, () => writeFile(join(root, "src", "pkg_0", "m.py"), "eval(unnoticed)\n")));
    listed.folders.length = 0;
    await bridge.checkpoint("turn");
    expect(listed.folders.length).toBeGreaterThan(0);
    expect(audits.at(-1)?.edits).toEqual([expect.objectContaining({ path: "src/pkg_0/m.py", generatedText: "eval(unnoticed)\n" })]);
  });

  it("batches Linux watch-before-read across sibling folders and caps daemon-wide baseline concurrency", async () => {
    // 1) Multi-level sibling directories: batched beforeExpand calls watch() once per depth wave instead of per parent.
    const nestedRoot = await workspace(6);
    for (let i = 0; i < 6; i += 1) {
      await mkdir(join(nestedRoot, "src", `pkg_${i}`, "leaf"), { recursive: true });
      await writeFile(join(nestedRoot, "src", `pkg_${i}`, "leaf", "m.py"), `v = ${i}\n`);
    }
    const watchCalls: string[][] = [];
    const baseWatch = platformWatch();
    const countingWatch: TreeWatch = {
      watch: (root, folders) => {
        watchCalls.push([...folders]);
        return baseWatch.watch(root, folders);
      },
      unwatch: root => baseWatch.unwatch(root),
      take: () => baseWatch.take(),
      close: () => baseWatch.close(),
    };
    const sharedBatch = new SharedTreeWatch(countingWatch);
    watches.push(sharedBatch);
    const batchBridge = new CodeRuleBridge(nestedRoot, {
      openWorkspace: async () => undefined,
      acceptsPath: () => true,
      workingCheckout: () => nestedRoot,
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
      close: async () => undefined,
    }, { worktreeWalks: new WorktreeWalks({ gapMs: 0, notices: new WorktreeNotices({ treeWatch: sharedBatch.user() }), sessionWatch: () => sharedBatch.user() }) });
    bridges.push(batchBridge);
    await batchBridge.openWorkspace("session-batch");
    await batchBridge.settleWalk();
    if (process.platform === "linux") {
      // Root [""], ["src"], ["src/pkg_0..5"], and batched ["src/pkg_0/leaf.."] <= 5 watch updates (unbatched takes >= 9).
      expect(watchCalls.length).toBeLessThanOrEqual(5);
    }

    // 2) Daemon-wide concurrency cap across simultaneous sessions (5 x 16 = 80 unthrottled -> <= 64 capped).
    const roots = await Promise.all([workspace(6), workspace(6), workspace(6), workspace(6), workspace(6)]);
    const watch = platformWatch();
    const shared = new SharedTreeWatch(watch);
    watches.push(shared);
    const created = roots.map(root => {
      const auditor: CodeRuleAuditor = {
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        workingCheckout: () => root,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      };
      const worktreeWalks = new WorktreeWalks({ gapMs: 0, notices: new WorktreeNotices({ treeWatch: shared.user() }), sessionWatch: () => shared.user() });
      const bridge = new CodeRuleBridge(root, auditor, { worktreeWalks });
      bridges.push(bridge);
      return bridge;
    });

    looked.on = true;
    await Promise.all(created.map((bridge, i) => bridge.openWorkspace(`session-cap-${i}`)));
    await Promise.all(created.map(bridge => bridge.settleWalk()));
    looked.on = false;

    expect(looked.paths.length).toBeGreaterThan(50);
    expect(looked.most).toBeLessThanOrEqual(64);

    // 3) Under foreground hook priority, fair per-walk concurrency stays <= 8 per walk (<= 16 across 2 walks).
    const fgRoots = await Promise.all([workspace(6), workspace(6)]);
    const fgShared = new SharedTreeWatch(platformWatch());
    watches.push(fgShared);
    const fgBridges = fgRoots.map(root => {
      const bridge = new CodeRuleBridge(root, {
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        workingCheckout: () => root,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }, { worktreeWalks: new WorktreeWalks({ gapMs: 0, notices: new WorktreeNotices({ treeWatch: fgShared.user() }), sessionWatch: () => fgShared.user() }) });
      bridges.push(bridge);
      return bridge;
    });

    looked.paths.length = 0;
    looked.most = 0;
    looked.on = true;
    await withForegroundEventPriority(async () => {
      await Promise.all(fgBridges.map((bridge, i) => bridge.openWorkspace(`session-fg-${i}`)));
      await Promise.all(fgBridges.map(bridge => bridge.settleWalk()));
    });
    looked.on = false;
    expect(looked.paths.length).toBeGreaterThan(20);
    expect(looked.most).toBeLessThanOrEqual(16);
  });
});
