/**
 * The bridge's common Git folder lookup against Git itself: each layout is made with Git, and the lookup must name the
 * folder `git rev-parse --git-common-dir` names there, or none where Git finds no repository. A folder nested in the
 * checkout is left out of its walk exactly when Git takes it for a linked worktree of the repository Git names there
 * (`linkedWorktreeOf`), whichever way its `.git` names its Git folder, a nested repository costs the walk one read, and a
 * pipe in its Git folder is never opened.
 */
import { execFileSync } from "node:child_process";
import { closeSync, constants, mkdirSync, openSync, rmSync, writeFileSync } from "node:fs";
import type * as FileSystem from "node:fs/promises";
import { mkdtemp, readdir, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, expect, it, onTestFinished, vi } from "vitest";
import { gitCommonFolder, linkedWorktreeOf } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { linkFolder } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { ProgramFailed, runProgram } from "../../../support/processes/run-program.js";

/** The calls made while `recording`, one per file system call: its name and the path it was given. */
const reads = vi.hoisted(() => ({ recording: false, made: new Array<readonly [string, unknown]>() }));

// The reads Git's folder rules make, each recorded and passed on unchanged.
vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof FileSystem>();
  const recorded = <Args extends unknown[], Result>(name: string, read: (...args: Args) => Result) => (...args: Args): Result => {
    if (reads.recording) reads.made.push([name, args[0]]);
    return read(...args);
  };
  return {
    ...actual,
    access: recorded("access", actual.access),
    lstat: recorded("lstat", actual.lstat),
    open: recorded("open", actual.open),
    readFile: recorded("readFile", actual.readFile),
    readlink: recorded("readlink", actual.readlink),
    realpath: recorded("realpath", actual.realpath),
    stat: recorded("stat", actual.stat),
  };
});

let root = "";

beforeAll(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "rerail-git-common-")));
  for (const name of ["outer", "other"]) {
    mkdirSync(join(root, name));
    git(join(root, name), "init", "--quiet");
    git(join(root, name), "commit", "--quiet", "--allow-empty", "-m", "seed");
  }
});

afterAll(async () => {
  await removeFolder(root);
});

function git(cwd: string, ...args: string[]): string {
  // Git stops its search below the fixture's folder, wherever the temporary folder is.
  const env = { ...process.env, GIT_CEILING_DIRECTORIES: root };
  return runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, env });
}

/** Adds a linked worktree of the repository `from` at the fixture's folder `name`; returns the worktree's Git folder. */
function worktree(from: string, name: string): string {
  git(join(root, from), "worktree", "add", "--quiet", "--detach", join(root, name));
  return join(root, from, ".git", "worktrees", name);
}

/**
 * Writes a new `.git` file naming `gitdir` in the worktree `name`. Git for Windows hides the one it wrote, and Windows
 * refuses to open a hidden file for a new write, so that one goes first.
 */
function rewriteGitFile(name: string, gitdir: string): void {
  rmSync(join(root, name, ".git"));
  writeFileSync(join(root, name, ".git"), `gitdir: ${gitdir}\n`);
}

/** The real path of the common Git folder Git names for `checkout`, or undefined where Git finds no repository. */
async function gitsAnswer(checkout: string): Promise<string | undefined> {
  try {
    return await realpath(git(checkout, "rev-parse", "--path-format=absolute", "--git-common-dir").trim());
  } catch (error) {
    if (error instanceof ProgramFailed && error.run.status === 128) return undefined;
    throw error;
  }
}

/** A checkout `name` whose `.git` file names a folder holding a valid `HEAD` and the one folder `holds` of the two Git needs. */
function strayGitFolder(name: string, holds: "objects" | "refs"): Layout {
  const folder = join(root, `${name}-git`);
  mkdirSync(join(folder, holds), { recursive: true });
  writeFileSync(join(folder, "HEAD"), "ref: refs/heads/main\n");
  mkdirSync(join(root, name));
  writeFileSync(join(root, name, ".git"), `gitdir: ../${name}-git\n`);
  return { checkout: name, nestedFrom: "outer" };
}

/** A checkout made in the fixture's folder, and the repository a worktree nested in it is added from. */
interface Layout {
  readonly checkout: string;
  readonly nestedFrom: "outer" | "other";
}

const layouts: ReadonlyArray<readonly [string, () => Layout]> = [
  ["a main checkout", () => ({ checkout: "outer", nestedFrom: "outer" })],
  ["a linked worktree", () => {
    worktree("outer", "linked");
    return { checkout: "linked", nestedFrom: "outer" };
  }],
  ["a .git file naming its Git folder by a relative path", () => {
    worktree("outer", "relative");
    rewriteGitFile("relative", "../outer/.git/worktrees/relative");
    return { checkout: "relative", nestedFrom: "outer" };
  }],
  ["a .git file naming its Git folder through a link before ..", () => {
    worktree("outer", "named");
    linkFolder(join(root, "outer", ".git", "worktrees"), join(root, "named", "link"));
    rewriteGitFile("named", "link/../worktrees/named");
    return { checkout: "named", nestedFrom: "outer" };
  }],
  ["a .git folder link to a linked worktree's Git folder", () => {
    const gitFolder = worktree("outer", "target");
    mkdirSync(join(root, "folder-link"));
    linkFolder(gitFolder, join(root, "folder-link", ".git"));
    return { checkout: "folder-link", nestedFrom: "outer" };
  }],
  ["a commondir naming its folder through a link before ..", () => {
    const gitFolder = worktree("outer", "common-link");
    mkdirSync(join(root, "other", ".git", "p", "q", "r"), { recursive: true });
    linkFolder(join(root, "other", ".git", "p", "q", "r"), join(gitFolder, "link"));
    writeFileSync(join(gitFolder, "commondir"), "link/../../..\n");
    return { checkout: "common-link", nestedFrom: "other" };
  }],
  ["a .git file naming a folder with a HEAD and refs but no objects", () => strayGitFolder("no-objects", "refs")],
  ["a .git file naming a folder with a HEAD and objects but no refs", () => strayGitFolder("no-refs", "objects")],
  ["a .git file naming a Git folder whose HEAD Git refuses", () => {
    mkdirSync(join(root, "headless-repository"));
    git(join(root, "headless-repository"), "init", "--quiet");
    writeFileSync(join(root, "headless-repository", ".git", "HEAD"), "no ref\n");
    mkdirSync(join(root, "headless"));
    writeFileSync(join(root, "headless", ".git"), "gitdir: ../headless-repository/.git\n");
    return { checkout: "headless", nestedFrom: "outer" };
  }],
];

it.each(layouts)("names Git's common folder for %s, and leaves out a nested worktree of it", async (_layout, made) => {
  const { checkout: name, nestedFrom } = made();
  const checkout = join(root, name);
  const nested = join(checkout, "nested");
  git(join(root, nestedFrom), "worktree", "add", "--quiet", "--detach", nested);
  const gits = await gitsAnswer(checkout);
  const common = await gitCommonFolder(checkout);
  const leftOut = await linkedWorktreeOf(nested, await readdir(nested, { withFileTypes: true }), async () => common);
  expect({ common, leftOut }).toEqual({ common: gits, leftOut: gits === await realpath(join(root, nestedFrom, ".git")) });
});

/**
 * Whether Git takes `checkout` for a linked worktree (its Git folder is not its common one), and the real path of its
 * common Git folder; none where Git finds no repository there.
 */
async function gitsWorktree(checkout: string): Promise<{ readonly linked: boolean; readonly common: string } | undefined> {
  try {
    const [gitFolder = "", common = ""] = git(checkout, "rev-parse", "--path-format=absolute", "--git-dir", "--git-common-dir").trim().split("\n");
    return { linked: await realpath(gitFolder) !== await realpath(common), common: await realpath(common) };
  } catch (error) {
    if (error instanceof ProgramFailed && error.run.status === 128) return undefined;
    throw error;
  }
}

/** A folder nested in `outer`: its name there, and how it is made; a worktree it adds outside `outer` goes in the fixture's folder. */
const nestedLayouts: ReadonlyArray<readonly [string, string, (nested: string) => void]> = [
  ["a .git file naming its Git folder through a link before ..", "through-link", nested => {
    git(join(root, "outer"), "worktree", "add", "--quiet", "--detach", nested);
    linkFolder(join(root, "outer", ".git", "worktrees"), join(nested, "link"));
    rmSync(join(nested, ".git"));
    writeFileSync(join(nested, ".git"), "gitdir: link/../worktrees/through-link\n");
  }],
  ["a .git folder link to a linked worktree's Git folder", "git-link", nested => {
    mkdirSync(nested);
    linkFolder(worktree("outer", "nested-target"), join(nested, ".git"));
  }],
  ["a linked worktree of another repository", "of-other", nested => {
    git(join(root, "other"), "worktree", "add", "--quiet", "--detach", nested);
  }],
  ["a .git file naming the repository's own Git folder", "own-git-folder", nested => {
    mkdirSync(nested);
    writeFileSync(join(nested, ".git"), "gitdir: ../.git\n");
  }],
  ["a .git file past Git's size bound", "too-large", nested => {
    git(join(root, "outer"), "worktree", "add", "--quiet", "--detach", nested);
    rmSync(join(nested, ".git"));
    // Git takes the line ends off the end, so below its bound the file would name the worktree's Git folder.
    writeFileSync(join(nested, ".git"), `gitdir: ${join(root, "outer", ".git", "worktrees", "too-large")}${"\n".repeat(1 << 20)}`);
  }],
];

it.each(nestedLayouts)("leaves %s out of the main checkout's walk exactly when Git takes it for a linked worktree of that repository", async (_layout, name, make) => {
  const nested = join(root, "outer", name);
  make(nested);
  const gits = await gitsWorktree(nested);
  const own = await gitsAnswer(join(root, "outer"));
  const leftOut = await linkedWorktreeOf(nested, await readdir(nested, { withFileTypes: true }), async () => own);
  expect(leftOut).toBe(gits?.linked === true && gits.common === own);
});

it("walks a repository nested in the checkout after one read, of its Git folder's commondir", async () => {
  const nested = join(root, "outer", "nested-repository");
  mkdirSync(nested);
  git(nested, "init", "--quiet");
  const entries = await readdir(nested, { withFileTypes: true });
  const own = await gitsAnswer(join(root, "outer"));
  reads.made.length = 0;
  reads.recording = true;
  const leftOut = await linkedWorktreeOf(nested, entries, async () => own).finally(() => {
    reads.recording = false;
  });
  expect({ leftOut, reads: reads.made }).toEqual({ leftOut: false, reads: [["lstat", join(nested, ".git", "commondir")]] });
});

/** A pipe made at `path`; when the case ends, a read still waiting on it gets its end, so it holds no thread past the case. */
function pipeAt(path: string): void {
  rmSync(path, { force: true });
  execFileSync("mkfifo", [path]);
  onTestFinished(() => {
    try {
      closeSync(openSync(path, constants.O_WRONLY | constants.O_NONBLOCK));
    } catch {
      // ENXIO: no read waits on it.
    }
  });
}

// Windows has no pipe in a folder. A read of a pipe waits for a writer: Git's own read of either one waits.
it.skipIf(process.platform === "win32").each([
  ["commondir", ["lstat"]],
  ["HEAD", ["readlink", "lstat"]],
])("walks a repository nested in the checkout whose Git folder's %s is a pipe, never opening it", async (name, calls) => {
  const nested = join(root, "outer", `pipe-${name}`);
  mkdirSync(nested);
  git(nested, "init", "--quiet");
  // A commondir, so the HEAD is read too.
  writeFileSync(join(nested, ".git", "commondir"), ".\n");
  const pipe = join(nested, ".git", name);
  pipeAt(pipe);
  const entries = await readdir(nested, { withFileTypes: true });
  const own = await gitsAnswer(join(root, "outer"));
  reads.made.length = 0;
  reads.recording = true;
  const leftOut = await linkedWorktreeOf(nested, entries, async () => own).finally(() => {
    reads.recording = false;
  });
  expect({ leftOut, reads: reads.made.filter(([, path]) => path === pipe) }).toEqual({ leftOut: false, reads: calls.map(call => [call, pipe]) });
});
