import * as childProcess from "node:child_process";
import { execFileSync, spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { availableParallelism, tmpdir } from "node:os";
import { join, sep } from "node:path";
import { afterAll, beforeAll, describe, expect, it, onTestFinished, vi } from "vitest";
import { runGit, runGitWithoutBlocking } from "../../../src/engine/git.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { AUDIT_DIFF, changedSubmodule, folder, git, listed, markSubmodules, own, recording, registerSubmodulesCleanup, repository, rerail, runs, SCAN_DIFF, setGitmodules, submoduleNames, UNTIMED, warningSubmodule, withDriver } from "./support/submodules-helpers.js";

vi.mock("node:child_process", { spy: true });
const actualChildProcess = await vi.importActual<typeof import("node:child_process")>("node:child_process");

registerSubmodulesCleanup();

/**
 * A checkout with a submodule in each state a diff tells apart, `deep/moved` below a folder, and two holding a
 * submodule of their own, changed in its files or with untracked ones only.
 */
async function submodulesInEachState(root: string): Promise<string> {
  const lib = await repository(root, "lib", { "a.txt": "a\n", "b.txt": "b\n" });
  const middle = await repository(root, "middle", { "m.txt": "m\n" });
  git(middle, "submodule", "add", "--quiet", lib, "leaf");
  git(middle, "commit", "--quiet", "-m", "leaf");
  const work = await repository(root, "work", { "top.txt": "top\n" });
  for (const name of ["clean", "modified", "untracked", "staged", "deleted", "moved", "gone", "deep/moved"]) git(work, "submodule", "add", "--quiet", lib, name);
  for (const name of ["nested-modified", "nested-untracked"]) git(work, "submodule", "add", "--quiet", middle, name);
  git(work, "submodule", "update", "--quiet", "--init", "--recursive");
  git(work, "commit", "--quiet", "-m", "submodules");
  await writeFile(join(work, "modified", "a.txt"), "changed\n");
  await writeFile(join(work, "untracked", "new.txt"), "new\n");
  await writeFile(join(work, "staged", "a.txt"), "staged\n");
  git(join(work, "staged"), "add", "a.txt");
  await rm(join(work, "deleted", "b.txt"));
  for (const moved of ["moved", "deep/moved"]) git(join(work, moved), "commit", "--quiet", "--allow-empty", "-m", "moved");
  git(work, "submodule", "deinit", "--quiet", "--force", "gone");
  await writeFile(join(work, "nested-modified", "leaf", "a.txt"), "changed\n");
  await writeFile(join(work, "nested-untracked", "leaf", "new.txt"), "new\n");
  return work;
}

/** Each way the config tells a diff to treat submodules: how to set it in `work`, and how to undo it. */
const CONFIGS: ReadonlyArray<readonly [string, (work: string, root: string) => Promise<void> | void]> = [
  ["the defaults", () => undefined],
  [".gitmodules ignore = dirty", work => setGitmodules(work, "dirty")],
  [".gitmodules ignore = all", work => setGitmodules(work, "all")],
  [".gitmodules ignore = untracked", work => setGitmodules(work, "untracked")],
  ["the repository's submodule.<name>.ignore = none over .gitmodules' all", work => {
    setGitmodules(work, "all");
    for (const name of submoduleNames(work)) git(work, "config", `submodule.${name}.ignore`, "none");
  }],
  ["diff.ignoreSubmodules = all", work => void git(work, "config", "diff.ignoreSubmodules", "all")],
  // A driver in its config, so the guard lists it before the diff.
  ["diff.ignoreSubmodules = all in a checkout whose config defines a driver", work => {
    git(work, "config", "diff.ignoreSubmodules", "all");
    git(work, "config", "filter.probe.clean", "cat");
  }],
  [".gitmodules ignore = all staged, with no .gitmodules in the worktree", async work => {
    setGitmodules(work, "all");
    git(work, "add", ".gitmodules");
    await rm(join(work, ".gitmodules"));
  }],
  [".gitmodules ignore = all committed, with no .gitmodules in the worktree or the index", async work => {
    setGitmodules(work, "all");
    git(work, "commit", "--quiet", "-m", "ignore all", ".gitmodules");
    git(work, "rm", "--quiet", "--cached", ".gitmodules");
    await rm(join(work, ".gitmodules"));
  }],
  ["status.showUntrackedFiles = no in the person's config", async (_work, root) => {
    const person = join(root, "person.gitconfig");
    await writeFile(person, "[status]\n\tshowUntrackedFiles = no\n");
    vi.stubEnv("GIT_CONFIG_GLOBAL", person);
  }],
  ["status.showUntrackedFiles = no in the submodules that hold one", work => {
    for (const middle of ["nested-modified", "nested-untracked"]) git(join(work, middle), "config", "status.showUntrackedFiles", "no");
  }],
  ["submodule.leaf.ignore = all in the submodules that hold one", work => {
    for (const middle of ["nested-modified", "nested-untracked"]) git(join(work, middle), "config", "submodule.leaf.ignore", "all");
  }],
  // Git's diff and the `git status` it runs in a submodule look into no submodule marked so.
  ["every submodule marked assume-unchanged", work => markSubmodules(work, "--assume-unchanged")],
  ["every submodule marked skip-worktree", work => markSubmodules(work, "--skip-worktree")],
  ["the submodules inside the submodules that hold one marked assume-unchanged in one, skip-worktree in the other", work => {
    markSubmodules(join(work, "nested-modified"), "--assume-unchanged");
    markSubmodules(join(work, "nested-untracked"), "--skip-worktree");
  }],
  // Git reads no `.gitmodules` in conflict, so each submodule takes the base, whatever the worktree file says.
  [".gitmodules in conflict, with conflict markers in the worktree", async work => {
    await conflictedGitmodules(work, committed => `<<<<<<< ours\n${committed}=======\n${ignoringAll(committed)}>>>>>>> theirs\n`);
  }],
  [".gitmodules in conflict, resolved to ignore = all in the worktree and not staged", async work => {
    await conflictedGitmodules(work, ignoringAll);
  }],
  ["GIT_LITERAL_PATHSPECS=1 in the environment", () => void vi.stubEnv("GIT_LITERAL_PATHSPECS", "1")],
];

/** `.gitmodules` of `work` in conflict: the committed file at stages 1 to 3 of the index, and `text` of it in the worktree. */
async function conflictedGitmodules(work: string, text: (committed: string) => string): Promise<void> {
  const committed = readFileSync(join(work, ".gitmodules"), "utf8");
  const blob = git(work, "hash-object", "-w", ".gitmodules").trim();
  git(work, "update-index", "--force-remove", ".gitmodules");
  execFileSync("git", ["update-index", "--index-info"], { cwd: work, input: [1, 2, 3].map(stage => `100644 ${blob} ${stage}\t.gitmodules\n`).join("") });
  await writeFile(join(work, ".gitmodules"), text(committed));
}

/** The `.gitmodules` text `committed` with `ignore = all` for each submodule. */
function ignoringAll(committed: string): string {
  return committed.replaceAll(/^(\tpath = .*\n)/gmu, "$1\tignore = all\n");
}


describe("Rerail's diffs list the submodules Git's own diff lists", () => {
  // Built once, about 300 Gits, and copied for each case, which starts none: each submodule's `.git` file and
  // `core.worktree` name its Git folder by a relative path, so a copy diffs as the original does. The URLs its config
  // names stay in `built`, and no case fetches from them.
  let built = "";
  beforeAll(async () => {
    built = await mkdtemp(join(tmpdir(), "rerail-git-submodules-"));
    await submodulesInEachState(built);
  }, 120_000);
  afterAll(async () => {
    if (built !== "") await removeFolder(built);
  });

  /** A copy of `built`'s checkout in `root`, as {@link submodulesInEachState} leaves it. */
  function inEachState(root: string): string {
    const work = join(root, "work");
    cpSync(join(built, "work"), work, { recursive: true });
    return work;
  }

  it.each(CONFIGS)("with %s", async (_name, configure) => {
    const root = await folder();
    const work = inEachState(root);
    await configure(work, root);

    const rerail = [
      await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED),
      await runGitWithoutBlocking(join(work, "deep"), AUDIT_DIFF, UNTIMED),
    ];
    const own = [git(work, ...AUDIT_DIFF), git(work, ...SCAN_DIFF), git(join(work, "deep"), ...AUDIT_DIFF)];

    expect(rerail.map(answer => answer.status)).toEqual([0, 0, 0]);
    expect(rerail.map(answer => answer.stdout)).toEqual(own);
  }, 150_000);

  it("in the defaults, which list a submodule with untracked files for the audit, and not for the scan", async () => {
    const root = await folder();
    const work = inEachState(root);

    expect(listed((await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED)).stdout)).toEqual([
      "deep/moved", "deleted", "modified", "moved", "nested-modified", "nested-untracked", "staged", "untracked",
    ]);
    expect(listed((await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)).stdout)).toEqual(["deep/moved", "deleted", "modified", "moved", "nested-modified", "staged"]);
  }, 120_000);
});

/** The submodule `sub` of a `changedSubmodule` checkout with its Git folder made otherwise; the checkout to diff in. */
const GIT_FOLDERS: ReadonlyArray<readonly [string, (work: string, root: string) => Promise<string>]> = [
  ["whose HEAD Git does not take", async work => {
    writeFileSync(join(work, ".git", "modules", "sub", "HEAD"), "not a head\n");
    return work;
  }],
  ...["objects", "refs"].map(name => [`with no ${name} folder`, async (work: string) => {
    await removeFolder(join(work, ".git", "modules", "sub", name));
    return work;
  }] as const),
  ["that holds no repository: an empty `.git` folder in a submodule not checked out", async work => {
    git(work, "submodule", "deinit", "--quiet", "--force", "sub");
    mkdirSync(join(work, "sub", ".git"));
    return work;
  }],
  ["in a linked worktree of a bare repository, its common directory", async (work, root) => {
    const commit = git(join(work, "sub"), "rev-parse", "HEAD").trim();
    git(work, "submodule", "deinit", "--quiet", "--force", "sub");
    await removeFolder(join(work, "sub"));
    git(root, "clone", "--quiet", "--bare", join(root, "source"), "bare.git");
    git(join(root, "bare.git"), "worktree", "add", "--quiet", "--detach", join(work, "sub"), commit);
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    return work;
  }],
  ["in a linked worktree of the submodule's own repository", async work => {
    const commit = git(join(work, "sub"), "rev-parse", "HEAD").trim();
    const gitFolder = join(work, ".git", "modules", "sub");
    await removeFolder(join(work, "sub"));
    git(work, "config", "--file", join(gitFolder, "config"), "--unset", "core.worktree");
    git(work, "--git-dir", gitFolder, "worktree", "add", "--quiet", "--detach", join(work, "sub"), commit);
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    return work;
  }],
  ["whose HEAD is `ref:` and a tab before `refs/`, which Git takes", async work => {
    const head = join(work, ".git", "modules", "sub", "HEAD");
    writeFileSync(head, readFileSync(head, "utf8").replace(/^ref: /u, "ref:\t"));
    return work;
  }],
  ["in a linked worktree of the checkout", async (work, root) => {
    const linked = join(root, "linked");
    git(work, "worktree", "add", "--quiet", "--detach", linked);
    git(linked, "submodule", "update", "--quiet", "--init");
    await writeFile(join(linked, "top.txt"), "changed\n");
    await writeFile(join(linked, "sub", "inner.txt"), "two\n");
    return linked;
  }],
  ["in a linked worktree of the submodule's own repository, whose `commondir` climbs out of it through a link", async work => {
    const commit = git(join(work, "sub"), "rev-parse", "HEAD").trim();
    const gitFolder = join(work, ".git", "modules", "sub");
    await removeFolder(join(work, "sub"));
    git(work, "config", "--file", join(gitFolder, "config"), "--unset", "core.worktree");
    git(work, "--git-dir", gitFolder, "worktree", "add", "--quiet", "--detach", join(work, "sub"), commit);
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    // On Linux and macOS the four `..` go up from where the link leads, to the repository; read as text, to the folder
    // above it, which holds none. Windows folds them as text, for Git too, so there both diffs fail alike.
    const linkedFolder = join(gitFolder, "worktrees", "sub");
    mkdirSync(join(linkedFolder, "a", "b"), { recursive: true });
    symlinkSync(join(linkedFolder, "a", "b"), join(linkedFolder, "ln"), "junction");
    writeFileSync(join(linkedFolder, "commondir"), "ln/../../../..\n");
    return work;
  }],
];

/** Each config file of a submodule's Git folder that holds no entry, and how to make it so. */
const NO_ENTRY: ReadonlyArray<readonly [string, (gitFolder: string) => void]> = [
  ["is empty", gitFolder => writeFileSync(join(gitFolder, "config"), "")],
  ["is gone", gitFolder => unlinkSync(join(gitFolder, "config"))],
  ["holds only a comment and a section header", gitFolder => writeFileSync(join(gitFolder, "config"), "# no entry\n[core]\n")],
  // Headers Git takes whole, which a reading of its syntax line by line could take for an entry.
  ["holds only a header whose subsection holds `]`", gitFolder => writeFileSync(join(gitFolder, "config"), '[filter "a]b"]\n')],
  ["holds only a header whose subsection holds an escaped quote", gitFolder => writeFileSync(join(gitFolder, "config"), '[filter "x\\"]y"]\n')],
  ["holds only a header holding `]` and a comment after it", gitFolder => writeFileSync(join(gitFolder, "config"), '[filter "a]b"] ; no entry\n')],
];

describe("Rerail's diffs answer as Git's own for each Git folder a submodule's `.git` names", () => {
  it.each(GIT_FOLDERS)("one %s", async (_name, made) => {
    const root = await folder();
    const work = await made(await changedSubmodule(root), root);

    expect([await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)]).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
  }, 90_000);

  it.each(NO_ENTRY)("one whose config file %s, which defines no driver, and list it when it changed, as Git does", async (_name, made) => {
    const root = await folder();
    const work = await changedSubmodule(root);
    made(join(work, ".git", "modules", "sub"));
    const changed = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];
    await writeFile(join(work, "sub", "inner.txt"), "one\n");
    const clean = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    expect(changed).toEqual([[true, "sub\0top.txt\0"], [true, "sub\0top.txt\0"]]);
    expect(clean).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
    expect(clean).toEqual([[true, "top.txt\0"], [true, "top.txt\0"]]);
  }, 150_000);

  it.skipIf(process.platform === "win32")("one whose HEAD is a symbolic link into refs/, as Git once wrote it, to a branch not made yet", async () => {
    const root = await folder();
    const work = await changedSubmodule(root);
    const head = join(work, ".git", "modules", "sub", "HEAD");
    unlinkSync(head);
    symlinkSync("refs/heads/unborn", head);

    const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    expect(answers).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
    expect(answers.map(([answered]) => answered)).toEqual([true, true]);
  }, 90_000);

  it("one whose config file sets a driver for the changed file, its header split from its key by blank lines", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const source = await repository(root, "source", { ".gitattributes": "*.txt filter=inner\n", "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    const config = join(work, ".git", "modules", "sub", "config");
    writeFileSync(config, `${readFileSync(config, "utf8")}[filter "inner"]\n\n\n\tclean = ${recording(marker)}\n`);
    await writeFile(join(work, "sub", "inner.txt"), "two\n");

    const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    expect(runs(marker)).toBe(0);
    expect(answers).toEqual([[true, "sub\0"], [true, "sub\0"]]);
  }, 90_000);

  it("one in a linked worktree of the submodule's own repository, whose repository's config is empty and whose Git folder holds a `config` Git does not read", async () => {
    const root = await folder();
    const work = await changedSubmodule(root);
    const commit = git(join(work, "sub"), "rev-parse", "HEAD").trim();
    const gitFolder = join(work, ".git", "modules", "sub");
    await removeFolder(join(work, "sub"));
    git(work, "config", "--file", join(gitFolder, "config"), "--unset", "core.worktree");
    git(work, "--git-dir", gitFolder, "worktree", "add", "--quiet", "--detach", join(work, "sub"), commit);
    writeFileSync(join(gitFolder, "config"), "");
    writeFileSync(join(gitFolder, "worktrees", "sub", "config"), "[core]\n\tbare = false\n");

    const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    expect(answers).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
    expect(answers).toEqual([[true, "top.txt\0"], [true, "top.txt\0"]]);
  }, 90_000);

  it.skipIf(process.platform === "win32")("one whose HEAD is a symbolic link outside refs/, which Git does not take, and start no Git in it", async () => {
    const root = await folder();
    const work = await changedSubmodule(root);
    const head = join(work, ".git", "modules", "sub", "HEAD");
    unlinkSync(head);
    symlinkSync("../HEAD", head);
    const trace = join(root, "trace");
    await mkdir(trace);
    vi.stubEnv("GIT_TRACE2_EVENT", trace);

    const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
    // Each Git process writes its events to a file of its own; its `start` event holds its arguments.
    const events = readdirSync(trace).flatMap(name => readFileSync(join(trace, name), "utf8").split("\n").filter(line => line !== ""));
    const inSub = events.map(line => JSON.parse(line) as { event: string; argv?: string[] })
      .filter(event => event.event === "start" && event.argv?.some(arg => arg.endsWith(`${sep}sub`) || arg.endsWith("/sub")) === true);
    expect(answers).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
    expect([answers.map(([answered]) => answered), inSub]).toEqual([[false, false], []]);
  }, 90_000);

  it("one holding a submodule whose ignore rule Git refuses, which fails Git's own diff", async () => {
    const root = await folder();
    const leaf = await repository(root, "leaf", { "leaf.txt": "one\n" });
    const middle = await repository(root, "middle", { "middle.txt": "one\n" });
    git(middle, "submodule", "add", "--quiet", leaf, "leaf");
    git(middle, "commit", "--quiet", "-m", "leaf");
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", middle, "sub");
    git(work, "submodule", "update", "--quiet", "--init", "--recursive");
    git(work, "commit", "--quiet", "-m", "submodule");
    git(join(work, "sub"), "config", "submodule.leaf.ignore", "sometimes");

    const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    expect(answers).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
    expect(answers.map(([answered]) => answered)).toEqual([false, false]);
  }, 90_000);

  it("one of a submodule inside a submodule, whose config file is empty", async () => {
    const root = await folder();
    const leaf = await repository(root, "leaf", { "leaf.txt": "one\n" });
    const middle = await repository(root, "middle", { "middle.txt": "one\n" });
    git(middle, "submodule", "add", "--quiet", leaf, "leaf");
    git(middle, "commit", "--quiet", "-m", "leaf");
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", middle, "sub");
    git(work, "submodule", "update", "--quiet", "--init", "--recursive");
    git(work, "commit", "--quiet", "-m", "submodule");
    writeFileSync(join(work, ".git", "modules", "sub", "modules", "leaf", "config"), "");
    await writeFile(join(work, "sub", "leaf", "leaf.txt"), "two\n");

    const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    expect(answers).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
    expect(answers).toEqual([[true, "sub\0"], [true, "sub\0"]]);
  }, 90_000);

  it("one holding a submodule of its own, whose config file is gone, and leave it out when nothing in it changed", async () => {
    const root = await folder();
    const leaf = await repository(root, "leaf", { "leaf.txt": "one\n" });
    const middle = await repository(root, "middle", { "middle.txt": "one\n" });
    git(middle, "submodule", "add", "--quiet", leaf, "leaf");
    git(middle, "commit", "--quiet", "-m", "leaf");
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", middle, "sub");
    git(work, "submodule", "update", "--quiet", "--init", "--recursive");
    git(work, "commit", "--quiet", "-m", "submodule");
    // Its index records a submodule, so its config is listed, and the listing shows no entry of its own.
    unlinkSync(join(work, ".git", "modules", "sub", "config"));

    const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

    expect(answers).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
    expect(answers).toEqual([[true, ""], [true, ""]]);
  }, 90_000);
});

/**
 * Folders a diff runs in where the path Rerail is given leads, read as text, to another repository's `.git` than the
 * one Git finds, and how to make each; the folder to diff in. A link is a junction on Windows.
 */
const DISCOVERED: ReadonlyArray<readonly [string, (root: string) => Promise<string>]> = [
  ["a link in a repository whose index records no submodule, to a folder of a checkout whose submodule there changed", async root => {
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "deep/sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    await writeFile(join(work, "deep", "sub", "inner.txt"), "two\n");
    const outer = await repository(root, "outer", { "outer.txt": "outer\n" });
    symlinkSync(join(work, "deep"), join(outer, "link"), "junction");
    return join(outer, "link");
  }],
  ["a checkout whose `.git` file names its Git folder through a link and `..`, where the text alone leads to a repository with no submodule", async root => {
    const work = await changedSubmodule(root);
    const store = join(root, "a", "store.git");
    mkdirSync(join(root, "a", "b"), { recursive: true });
    renameSync(join(work, ".git"), store);
    git(store, "config", "--file", join(store, "modules", "sub", "config"), "core.worktree", join(work, "sub"));
    // Git for Windows hides a submodule's `.git` file, and Windows refuses to open a hidden file for writing.
    unlinkSync(join(work, "sub", ".git"));
    await writeFile(join(work, "sub", ".git"), `gitdir: ${join(store, "modules", "sub").replaceAll("\\", "/")}\n`);
    symlinkSync(join(root, "a", "b"), join(work, "ln"), "junction");
    // On Linux and macOS `..` goes up from where the link leads, to `a/store.git`. Windows folds it as text, for Git
    // too, to the bare `work/store.git`, and there both diffs fail alike.
    await writeFile(join(work, ".git"), "gitdir: ln/../store.git\n");
    git(root, "init", "--quiet", "--bare", join(work, "store.git"));
    cpSync(join(root, "source", ".git", "index"), join(work, "store.git", "index"));
    return work;
  }],
];

describe("Rerail's diffs read the index Git's own diff reads", () => {
  it.each(DISCOVERED)("in %s", async (_name, made) => {
    const cwd = await made(await folder());

    const answers = [await rerail(cwd, AUDIT_DIFF), await rerail(cwd, SCAN_DIFF)];

    expect(answers).toEqual([own(cwd, AUDIT_DIFF), own(cwd, SCAN_DIFF)]);
  }, 90_000);
});

/** What a call made in a Rerail loaded afresh started: each Git's file, arguments and time limit, and the call's result. */
interface Started<T> {
  readonly gits: ReadonlyArray<{ readonly file: string; readonly args: readonly string[]; readonly limit: number | undefined }>;
  readonly answer: T;
}

/** A clock {@link countedClock} makes, and what moves it. */
interface CountedClock {
  /** Moves the clock on by `ms`. */
  readonly pass: (ms: number) => void;
  /** The time passed so far. */
  readonly spent: () => number;
  /** Resolves once the clock has been read `count` more times. */
  readonly read: (count: number) => Promise<void>;
  readonly restore: () => void;
}

/**
 * A clock for `performance.now()` that stands still but for the steps `pass` adds, so no real time reaches a call that
 * reads it: the call's limit and each of its Gits' own are spent only so.
 */
function countedClock(): CountedClock {
  const began = performance.now();
  let used = 0;
  let reads = 0;
  let waiting: Array<{ readonly at: number; readonly resolve: () => void }> = [];
  const clock = vi.spyOn(performance, "now").mockImplementation(() => {
    reads += 1;
    for (const { resolve } of waiting.filter(({ at }) => at <= reads)) resolve();
    waiting = waiting.filter(({ at }) => at > reads);
    return began + used;
  });
  return {
    pass: ms => {
      used += ms;
    },
    spent: () => used,
    read: async count => await new Promise<void>(resolve => {
      if (count <= 0) resolve();
      else waiting.push({ at: reads + count, resolve });
    }),
    restore: () => clock.mockRestore(),
  };
}

/**
 * `call` in a Rerail loaded afresh, which asks Git's version at its first call that reads worktree files. Each Git it
 * starts, blocking or not, answers as itself, or `git version` as `version` when given, and as if it had taken `step` ms:
 * the call's clock moves by those steps alone, so the time a machine takes to start and run each Git leaves every
 * later Git of the call the same part of its limit on a slow machine as on a fast one.
 */
async function startedBy<T>(call: (fresh: typeof import("../../../src/engine/git.js")) => T | Promise<T>, version?: string, step = 2_500): Promise<Started<T>> {
  vi.resetModules();
  const fresh = await import("../../../src/engine/git.js");
  const started = await import("node:child_process");
  const clock = countedClock();
  const gits: Array<{ file: string; args: readonly string[]; limit: number | undefined }> = [];
  const asked = (file: string, args: readonly string[], limit: number | undefined): void => {
    if (!args.includes("-C")) return;
    gits.push({ file, args, limit });
    clock.pass(step);
  };
  const versionAsked = (args: readonly string[]): boolean => version !== undefined && args.at(-1) === "version";
  vi.mocked(started.spawnSync).mockImplementation(((file: string, args: readonly string[], options: childProcess.SpawnSyncOptions) => {
    const result = versionAsked(args)
      ? { pid: 0, output: [], stdout: version, stderr: "", status: 0, signal: null }
      : actualChildProcess.spawnSync(file, args, options);
    asked(file, args, options.timeout);
    return result;
  }) as unknown as typeof childProcess.spawnSync);
  vi.mocked(started.spawn).mockImplementation(((file: string, args: readonly string[], options: childProcess.SpawnOptions) => {
    // What was left of a 20 s limit when a Git that does not block started.
    asked(file, args, 20_000 - clock.spent());
    return versionAsked(args)
      ? actualChildProcess.spawn(process.execPath, ["-e", `process.stdout.write(${JSON.stringify(version)})`], options)
      : actualChildProcess.spawn(file, args, options);
  }) as unknown as typeof childProcess.spawn);
  try {
    return { answer: await call(fresh), gits };
  } finally {
    vi.mocked(started.spawnSync).mockImplementation(actualChildProcess.spawnSync);
    vi.mocked(started.spawn).mockImplementation(actualChildProcess.spawn);
    clock.restore();
  }
}

/** Whether the `at`th Git of a call with a 20 s limit, each before it taking 2.5 s, started with what was left. */
const leftAt = ({ limit }: { readonly limit: number | undefined }, at: number): boolean =>
  limit !== undefined && limit > 18_000 - 2_500 * at && limit <= 20_000 - 2_500 * at;

/** A checkout `work` with the checked-out submodules `names`, each with `inner.txt` changed. */
async function changedSubmodules(root: string, names: readonly string[]): Promise<string> {
  const source = await repository(root, "source", { "inner.txt": "one\n" });
  const work = await repository(root, "work", { "top.txt": "top\n" });
  for (const name of names) git(work, "submodule", "add", "--quiet", source, name);
  git(work, "commit", "--quiet", "-m", "submodules");
  for (const name of names) await writeFile(join(work, name, "inner.txt"), "two\n");
  return work;
}

/** A program that waits `wait` ms, then runs the program and arguments after it with its own input and output. */
const LATE = String.raw`
const { spawnSync } = require("node:child_process");
const [wait, file, ...args] = process.argv.slice(2);
setTimeout(() => process.exit(spawnSync(file, args, { stdio: "inherit" }).status ?? 1), Number(wait));`;

/**
 * `call` with each Git that does not block started `wait(args)` ms late, through {@link LATE}; and the most such Gits
 * that ran at once.
 */
async function startedLate<T>(root: string, wait: (args: readonly string[]) => number, call: () => Promise<T>): Promise<{ answer: T; most: number }> {
  const late = join(root, "late.cjs");
  writeFileSync(late, LATE);
  const started = await import("node:child_process");
  let running = 0;
  let most = 0;
  vi.mocked(started.spawn).mockImplementation(((file: string, args: readonly string[], options: childProcess.SpawnOptions) => {
    // Only a Git starts late: on Windows ending a Git's process tree starts `taskkill` too.
    if (!args.includes("-C")) return actualChildProcess.spawn(file, args, options);
    const child = actualChildProcess.spawn(process.execPath, [late, String(wait(args)), file, ...args], options);
    running += 1;
    most = Math.max(most, running);
    child.once("exit", () => {
      running -= 1;
    });
    return child;
  }) as unknown as typeof childProcess.spawn);
  try {
    return { answer: await call(), most };
  } finally {
    vi.mocked(started.spawn).mockImplementation(actualChildProcess.spawn);
  }
}

/** A program that runs the program and arguments after the file `gate` once that file exists, with its own input and output. */
const HELD = String.raw`
const { existsSync } = require("node:fs");
const { spawnSync } = require("node:child_process");
const [gate, file, ...args] = process.argv.slice(2);
const look = setInterval(() => {
  if (!existsSync(gate)) return;
  clearInterval(look);
  process.exit(spawnSync(file, args, { stdio: "inherit" }).status ?? 1);
}, 5);`;

/** A Git a call started, held through {@link HELD}: its arguments, what lets it run, and its process's exit. */
interface HeldGit {
  readonly args: readonly string[];
  readonly go: () => void;
  readonly exited: Promise<void>;
}

/** What a case does with the Gits of a call {@link heldBy} holds. */
interface Holds {
  /**
   * The next `count` Gits the call starts, none of them let go, once it has started them; once it has answered with
   * fewer, an error that names the Gits it started.
   */
  readonly next: (count: number) => Promise<HeldGit[]>;
  /**
   * Moves the call's clock on by `ms`, then waits for as many reads of that clock, from any part of the call, as Gits of
   * the call still run, held or let go and not yet ended: about the second the call takes to look once at each Git it
   * waits on. Both cases need no more: each Git of the call that answers stays within its limit, and the case whose
   * status is never let go waits for that status's end itself.
   */
  readonly pass: (ms: number) => Promise<void>;
}

/** What Git is asked in `args`, as Rerail starts it: the first word after `-C <folder>` that is no option. */
const gitVerb = (args: readonly string[] | undefined): string | undefined => args?.slice(args.indexOf("-C") + 2).find(arg => !arg.startsWith("-"));

/**
 * `call`'s answer, with each Git it starts that does not block held until `drive` lets it go, on a clock that moves only
 * when `drive` says ({@link countedClock}): the time the machine takes to start and run each Git is no part of the call's.
 * `signal` is the case's: once the case's time limit ends it, its failure says too what the call had done by then.
 */
async function heldBy<T>(root: string, call: () => Promise<T>, drive: (holds: Holds) => Promise<void>, signal: AbortSignal): Promise<T> {
  const program = join(root, "held.cjs");
  writeFileSync(program, HELD);
  const started = await import("node:child_process");
  const waiting: HeldGit[] = [];
  const running = new Set<childProcess.ChildProcess>();
  let gates = 0;
  const verbs: string[] = [];
  let wake = (): void => undefined;
  vi.mocked(started.spawn).mockImplementation(((file: string, args: readonly string[], options: childProcess.SpawnOptions) => {
    // Only a Git is held: on Windows ending a Git's process tree starts `taskkill` too.
    if (!args.includes("-C")) return actualChildProcess.spawn(file, args, options);
    gates += 1;
    verbs.push(gitVerb(args) ?? "");
    const gate = join(root, `gate-${gates}`);
    const child = actualChildProcess.spawn(process.execPath, [program, gate, file, ...args], options);
    running.add(child);
    const exited = new Promise<void>(resolve => child.once("exit", () => resolve()));
    void exited.then(() => running.delete(child));
    waiting.push({ args, go: () => writeFileSync(gate, ""), exited });
    wake();
    return child;
  }) as unknown as typeof childProcess.spawn);
  const clock = countedClock();
  // A case that ends before its call, as one past its own time limit, leaves no clock, no spawn and no Git held.
  const restore = (): void => {
    clock.restore();
    vi.mocked(started.spawn).mockImplementation(actualChildProcess.spawn);
    for (const child of running) child.kill();
  };
  onTestFinished(restore);
  let answered = false;
  let asked = 0;
  const told = (): string => `Gits asked at once: ${asked}; started by the call: ${verbs.join(", ")}; answered: ${String(answered)}`;
  // Vitest fails a case past its time limit with its own time-out alone; this stands beside it, since a Git that still
  // runs then is one the case held and the call never ended.
  signal.addEventListener("abort", () => {
    expect.soft(running.size, `${told()}; Gits still running`).toBe(0);
  });
  const next = async (count: number): Promise<HeldGit[]> => {
    asked = count;
    while (waiting.length < count && !answered) {
      await new Promise<void>(resolve => {
        wake = resolve;
      });
    }
    // A call that has answered starts no more Gits.
    if (waiting.length < count) throw new Error(told());
    asked = 0;
    return waiting.splice(0, count);
  };
  try {
    const answer = call().finally(() => {
      answered = true;
      wake();
    });
    const pass = async (ms: number): Promise<void> => {
      clock.pass(ms);
      await clock.read(running.size);
    };
    const [result] = await Promise.all([answer, drive({ next, pass })]);
    return result;
  } finally {
    restore();
  }
}

describe("Rerail's diff of a checkout with submodules keeps the call's one time limit", () => {
  it("as each Git it starts gets what is left of it, and none starts once it is spent", async () => {
    const root = await folder();
    const work = await changedSubmodules(root, ["one", "two", "three"]);

    // Each Git as if it took 3 s of the 20 s.
    const { gits, answer } = await startedBy(async fresh => await fresh.runGitWithoutBlocking(work, AUDIT_DIFF, { timeout: 20_000 }), undefined, 3_000);
    // A start that runs past its own time limit, for the error Node gives it on this system.
    const ranOut = actualChildProcess.spawnSync(process.execPath, ["-e", "setTimeout(() => {}, 5000)"], { timeout: 50 }).error as NodeJS.ErrnoException | undefined;

    // Git's version, the diff, the index's submodules, the top folder and the config listing, then the submodules'
    // statuses, asked at once, each with what was left: two, and the third not started.
    expect(gits.map(({ limit }, at) => limit !== undefined && limit > 18_000 - 3_000 * at && limit <= 20_000 - 3_000 * at)).toEqual(Array(7).fill(true));
    expect(gits.slice(5).map(({ args }) => args.slice(-5))).toEqual(Array(2).fill(["status", "--porcelain=2", "-z", "--no-renames", "--ignore-submodules=dirty"]));
    expect([answer.status, answer.stdout, answer.stderr, answer.error?.message]).toEqual([null, "", "", `spawnSync ${gits[0]?.file} ETIMEDOUT`]);
    expect(answer.error).toMatchObject({ code: "ETIMEDOUT", errno: ranOut?.errno, syscall: `spawnSync ${gits[0]?.file}`, path: gits[0]?.file });
    // The status of the submodule asked last, whichever its index read let through last.
    const spawnargs = (answer.error as unknown as { spawnargs: string[] }).spawnargs;
    expect([spawnargs.slice(0, 2), spawnargs.at(-7), /[\\/](?:one|two|three)$/u.test(spawnargs.at(-6) ?? ""), spawnargs.slice(-5)]).toEqual([
      ["-c", "core.fsmonitor=false"], "-C", true, ["status", "--porcelain=2", "-z", "--no-renames", "--ignore-submodules=dirty"],
    ]);
  }, 60_000);

  it("and answers where one Git would, with submodules whose every Git takes a tenth of it", async ({ signal }) => {
    const root = await folder();
    const work = await changedSubmodules(root, ["one", "two", "three", "four"]);
    await writeFile(join(work, "top.txt"), "changed\n");
    // Git's version, asked once in a process, is asked first.
    await runGitWithoutBlocking(work, AUDIT_DIFF);
    // The four submodules' statuses run as many at once as the machine has processors.
    const atOnce = Math.min(4, availableParallelism());
    const statuses = Array.from({ length: Math.ceil(4 / atOnce) }, (_, turn) => Math.min(atOnce, 4 - turn * atOnce));
    const turns: string[][] = [];

    const answer = await heldBy(root, async () => await runGitWithoutBlocking(work, AUDIT_DIFF), async holds => {
      // Each turn's Gits, all started before one of them ends, take a tenth of the call's 10 s together.
      for (const count of [1, 1, 1, 1, ...statuses]) {
        const gits = await holds.next(count);
        turns.push(gits.map(({ args }) => gitVerb(args) ?? ""));
        await holds.pass(1_000);
        for (const git of gits) git.go();
      }
    }, signal);

    // The diff, the index's submodules, the top folder and the config listing, then the statuses: five tenths on four
    // processors or more, what Git's own diff takes for itself and its four statuses in turn; the call's 8 Gits asked in
    // turn would take eight.
    expect([answer.status, answer.error?.message, listed(answer.stdout), turns]).toEqual([
      0, undefined, ["four", "one", "three", "top.txt", "two"],
      [["diff"], ["ls-files"], ["rev-parse"], ["config"], ...statuses.map(count => Array<string>(count).fill("status"))],
    ]);
  }, 60_000);

  it("and runs no more Gits at once than the machine has processors", async () => {
    const root = await folder();
    const names = Array.from({ length: availableParallelism() + 2 }, (_, at) => `sub${at}`);
    const work = await changedSubmodules(root, names);

    const { answer, most } = await startedLate(root, () => 200, async () => await runGitWithoutBlocking(work, AUDIT_DIFF, { timeout: 60_000 }));

    expect([answer.status, listed(answer.stdout)]).toEqual([0, [...names].sort()]);
    expect([most > 1, most <= availableParallelism()]).toEqual([true, true]);
  }, 120_000);

  it("and ends at it, failing as a Git past its limit, when a submodule's Git does not answer", async ({ signal }) => {
    const root = await folder();
    const work = await changedSubmodules(root, ["one"]);
    await runGitWithoutBlocking(work, AUDIT_DIFF);
    const turns: string[][] = [];

    const answer = await heldBy(root, async () => await runGitWithoutBlocking(work, AUDIT_DIFF, { timeout: 2_000 }), async holds => {
      // The checkout's four Gits answer with no time passing; the submodule's status is never let go.
      for (let turn = 0; turn < 4; turn += 1) for (const git of await holds.next(1)) git.go();
      const status = await holds.next(1);
      turns.push(status.map(({ args }) => gitVerb(args) ?? ""));
      await holds.pass(2_000);
      await Promise.all(status.map(async ({ exited }) => await exited));
    }, signal);

    expect(answer.error).toMatchObject({ code: "ETIMEDOUT", message: expect.stringMatching(/^spawnSync .* ETIMEDOUT$/u) });
    // Only the 2 s the case passed spent the limit, and the status was ended with its process.
    expect([answer.status, turns]).toEqual([null, [["status"]]]);
  }, 60_000);

  it("and so does the session walk's listing, which does not block: its Gits share the read's 10 s", async () => {
    const root = await folder();
    const work = withDriver(await repository(root, "work", { "top.txt": "top\n" }));

    const { gits, answer } = await startedBy(async fresh => await fresh.gitModifiedOrUntrackedListing(work), undefined, 5_000);

    // Git's version and the config listing take the whole 10 s: the listing of changed files is not started.
    expect([gits.map(({ args }) => args.at(-1)), answer]).toEqual([["version", "--list"], { ended: "timed-out" }]);
  }, 60_000);

  it.for([
    { name: "config listing", before: ["version"], stays: "config", left: 6_000 },
    { name: "listing of changed files", before: ["version", "config"], stays: "ls-files", left: 2_000 },
  ] as const)("and the walk's $name gets only what is left of the read's 10 s", { timeout: 60_000 }, async ({ before, stays, left }, { signal }) => {
    const root = await folder();
    const work = withDriver(await repository(root, "work", { "top.txt": "top\n" }));
    // A Rerail loaded afresh asks Git's version within this read, as the read's first Git.
    vi.resetModules();
    const fresh = await import("../../../src/engine/git.js");
    const turns: string[][] = [];

    const answer = await heldBy(root, async () => await fresh.gitModifiedOrUntrackedListing(work), async holds => {
      // Each Git before the one that stays as if it took 4 s of the read's 10 s.
      for (let turn = 0; turn < before.length; turn += 1) {
        const gits = await holds.next(1);
        turns.push(gits.map(({ args }) => gitVerb(args) ?? ""));
        await holds.pass(4_000);
        for (const git of gits) git.go();
      }
      // The one that stays is never let go, and the clock moves on by what was left at its start and no further: short of
      // a limit of 10 s from that start (4 s short for the config listing, 8 s for the other). Only the read ends that Git,
      // and it answers once that Git has exited: a read that gave it a fresh 10 s never answers, and the case fails at its
      // time limit naming the Gits the call started.
      const stay = await holds.next(1);
      turns.push(stay.map(({ args }) => gitVerb(args) ?? ""));
      await holds.pass(left);
    }, signal);

    expect([answer, turns]).toEqual([{ ended: "timed-out" }, [...before, stays].map(verb => [verb])]);
  });

  it.each([["status", "--porcelain=2", "-z"], ["ls-files", "-z", "--modified"]])("and so does a guarded `git %s`", async (...args: string[]) => {
    const root = await folder();
    const work = withDriver(await repository(root, "work", { "top.txt": "top\n" }));

    const { gits, answer } = await startedBy(fresh => fresh.runGit(work, args, { timeout: 20_000 }));

    // Git's version, the config listing, and the call.
    expect([gits.map(leftAt), answer.status]).toEqual([[true, true, true], 0]);
  }, 60_000);

  it("and so does a call with a Git too old for the guard", async () => {
    const root = await folder();
    const work = await repository(root, "work", { "top.txt": "top\n" });
    const quiet = vi.spyOn(process.stderr, "write").mockImplementation(() => true);

    const { gits, answer } = await startedBy(async fresh => await fresh.runGitWithoutBlocking(work, AUDIT_DIFF, { timeout: 20_000 }), "git version 2.30.2\n");
    quiet.mockRestore();

    // Git's version, then the diff as it ran before the guard.
    expect([gits.map(leftAt), gits.map(({ args }) => args.at(-1)), answer.status]).toEqual([[true, true], ["version", "--"], 0]);
  }, 60_000);
});
