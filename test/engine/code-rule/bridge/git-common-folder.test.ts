/**
 * The bridge's common Git folder lookup against Git itself: each layout is made with Git, and the lookup must name the
 * folder `git rev-parse --git-common-dir` names there, or none where Git finds no repository. A linked worktree nested
 * in the checkout is left out of its walk exactly when it belongs to the repository Git names (`linkedWorktreeOf`).
 */
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { mkdtemp, readdir, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, expect, it } from "vitest";
import { gitCommonFolder, linkedWorktreeOf } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { linkFolder } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { ProgramFailed, runProgram } from "../../../support/processes/run-program.js";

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
  ["a .git file naming a folder that is no Git folder", () => {
    mkdirSync(join(root, "empty"));
    mkdirSync(join(root, "stray"));
    writeFileSync(join(root, "stray", ".git"), "gitdir: ../empty\n");
    return { checkout: "stray", nestedFrom: "outer" };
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
