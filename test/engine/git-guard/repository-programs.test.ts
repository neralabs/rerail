import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, existsSync, readFileSync } from "node:fs";
import { appendFile, copyFile, mkdir, mkdtemp, rename, rm, utimes, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

import { gitModifiedOrUntrackedPaths, runGit, runGitWithoutBlocking } from "../../../src/engine/git.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(async () => {
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  vi.resetModules();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

/** The test's own Git, which runs every driver its config names. */
function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "-c", "protocol.file.allow=always", ...args], {
    cwd, encoding: "utf8",
  });
}

async function folder(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-git-drivers-"));
  roots.push(root);
  return root;
}

/** A repository at `root/name` whose config `config` sets, with one commit of `files` made through it. */
async function repository(root: string, name: string, files: Record<string, string>, config: Record<string, string> = {}): Promise<string> {
  const path = join(root, name);
  await mkdir(path);
  git(path, "init", "--quiet");
  for (const [key, value] of Object.entries({ "core.autocrlf": "false", ...config })) git(path, "config", key, value);
  for (const [file, text] of Object.entries(files)) await writeFile(join(path, file), text);
  git(path, "add", ".");
  git(path, "commit", "--quiet", "-m", "seed");
  return path;
}

/** A stand-in driver command: it writes a line to `marker`, a file of the test's own, each time it runs, then runs `then`. */
function recording(marker: string, then = "cat"): string {
  return `echo ran >> '${marker.replaceAll("\\", "/")}'; ${then}`;
}

/** `command` as a config file value: quoted, since Git reads an unquoted `;` as the start of a comment. */
function configValue(command: string): string {
  return `"${command.replaceAll("\\", "\\\\").replaceAll('"', String.raw`\"`)}"`;
}

function runs(marker: string): number {
  return existsSync(marker) ? readFileSync(marker, "utf8").split("\n").filter(line => line !== "").length : 0;
}

const sorted = (paths: readonly string[]): string[] => [...paths].sort();
const listed = (stdout: string): string[] => sorted(stdout.split("\0").filter(path => path !== ""));

/** Makes `path` look touched: a new modification time, the same bytes and size. */
async function touch(path: string): Promise<void> {
  const later = new Date(Date.now() + 60_000);
  await utimes(path, later, later);
}

/**
 * Dates `paths` an hour back, before the index Git writes next: an entry no older than its index is racily clean, and
 * Git compares its bytes as it compares a touched file's.
 */
async function aged(paths: readonly string[]): Promise<void> {
  const earlier = new Date(Date.now() - 3_600_000);
  await Promise.all(paths.map(path => utimes(path, earlier, earlier)));
}

/** The audit's `git diff` (`audit-control.ts`) and the scan's (`headless-scan.ts`), as each runs it. */
const AUDIT_DIFF = ["diff", "--name-only", "--no-renames", "--relative", "--ignore-submodules=none", "--diff-filter=ACMRTUXB", "-z", "--"];
const SCAN_DIFF = ["diff", "--name-only", "--no-renames", "--relative", "--diff-filter=ACMRTUXB", "-z", "HEAD", "--"];
/** The session walk's listing of changed files (`gitModifiedOrUntrackedPaths`). */
const WALK_LISTING = ["ls-files", "-z", "--modified", "--others", "--exclude-standard"];

/**
 * The limit of a call whose answer is checked, compared with Git's own or for the listing it prints, not timed: on a
 * loaded Windows runner such calls ran past the 10 s default, and the answer was a timeout's, not a listing. Each test
 * that passes it, itself or through {@link rerailListings}, has a timeout above its calls' limits together, the walk's
 * 10 s and that of each call left on the default among them, so a slow call fails as itself, not as the test's.
 */
const UNTIMED = { timeout: 30_000 };

describe("Rerail's Git calls start no filter program only a repository's own config names", () => {
  it("the audit's and the scan's diff list a file rewritten at the same size without starting its filter program", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n*.md filter=a=b\n", "notes.txt": "one\n", "read.md": "aa\n" });
    git(work, "config", "filter.probe.clean", recording(marker));
    git(work, "config", "filter.probe.required", "true");
    git(work, "config", "filter.a=b.clean", recording(marker));
    // The same size, other bytes: Git compares the bytes, through the driver.
    await writeFile(join(work, "notes.txt"), "two\n");
    await writeFile(join(work, "read.md"), "bb\n");

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);
    const scan = await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED);

    expect(runs(marker)).toBe(0);
    expect([audit.status, scan.status]).toEqual([0, 0]);
    expect([listed(audit.stdout), listed(scan.stdout)]).toEqual([["notes.txt", "read.md"], ["notes.txt", "read.md"]]);
  }, 90_000);

  it("the session walk's listing of changed files starts no filter program", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" });
    git(work, "config", "filter.probe.clean", recording(marker));
    await writeFile(join(work, "notes.txt"), "two\n");

    const firstSeen = await gitModifiedOrUntrackedPaths(work);

    expect(runs(marker)).toBe(0);
    expect(firstSeen).toEqual(["notes.txt"]);
  }, 60_000);

  it("nor the program of a driver whose name is empty", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=\n", "notes.txt": "one\n" });
    await appendFile(join(work, ".git", "config"), `[filter ""]\n\tclean = ${configValue(recording(marker))}\n`);
    await writeFile(join(work, "notes.txt"), "two\n");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];
    const walk = await gitModifiedOrUntrackedPaths(work);

    expect(runs(marker)).toBe(0);
    expect([...answers.map(answer => [answer.status, listed(answer.stdout)]), walk]).toEqual([[0, ["notes.txt"]], [0, ["notes.txt"]], ["notes.txt"]]);
  }, 120_000);

  it("nor in a `git status`, which would look into submodules and is no name-only diff", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" });
    git(work, "config", "filter.probe.clean", recording(marker));
    await writeFile(join(work, "notes.txt"), "two\n");

    const status = runGit(work, ["status", "--porcelain=2", "-z"], UNTIMED);

    expect(runs(marker)).toBe(0);
    expect([status.status, status.stdout.split("\0").filter(entry => entry !== "").map(entry => entry.split(" ").at(-1))]).toEqual([0, ["notes.txt"]]);
  }, 60_000);

  it("nor in a call that does not block and is no name-only diff", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" });
    git(work, "config", "filter.probe.clean", recording(marker));
    await writeFile(join(work, "notes.txt"), "two\n");

    const modified = await runGitWithoutBlocking(work, ["ls-files", "-z", "--modified"], UNTIMED);

    expect(runs(marker)).toBe(0);
    expect([modified.status, modified.stdout]).toEqual([0, "notes.txt\0"]);
  }, 60_000);

  it("runs the person's own driver where the repository defines one of the same name, and answers as their Git does", async () => {
    const root = await folder();
    const [own, repositorys] = [join(root, "own-ran"), join(root, "repository-ran")];
    const person = join(root, "person.gitconfig");
    await writeFile(person, `[filter "shared"]\n\tclean = ${configValue(recording(own))}\n`);
    vi.stubEnv("GIT_CONFIG_GLOBAL", person);
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=shared\n", "notes.txt": "one\n" });
    git(work, "config", "filter.shared.clean", recording(repositorys));
    await touch(join(work, "notes.txt"));
    const ownBefore = runs(own);

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);

    expect(runs(repositorys)).toBe(0);
    expect(runs(own)).toBeGreaterThan(ownBefore);
    expect(listed(audit.stdout)).toEqual([]);
  }, 60_000);

  it("starts no driver and answers as Git does when the person's environment sets GIT_CONFIG, which only `git config` reads", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" });
    git(work, "config", "filter.probe.clean", recording(marker));
    await writeFile(join(work, "notes.txt"), "two\n");
    const other = join(root, "other.gitconfig");
    await writeFile(other, "[core]\n\tquotepath = false\n");

    vi.stubEnv("GIT_CONFIG", other);
    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);
    const firstSeen = await gitModifiedOrUntrackedPaths(work);
    vi.stubEnv("GIT_CONFIG", join(root, "missing.gitconfig"));
    const scan = await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED);

    expect(runs(marker)).toBe(0);
    expect([audit.status, scan.status]).toEqual([0, 0]);
    expect([listed(audit.stdout), firstSeen, listed(scan.stdout)]).toEqual([["notes.txt"], ["notes.txt"], ["notes.txt"]]);
  }, 120_000);

  it("keeps the command-line config the person's environment gives Git, and adds its own after it", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" });
    git(work, "config", "filter.probe.clean", recording(marker));
    await writeFile(join(work, "notes.txt"), "two\n");
    await writeFile(join(work, "new.log"), "log\n");
    const excludes = join(root, "person.excludes");
    await writeFile(excludes, "*.log\n");
    // The person's own environment names an excludes file through GIT_CONFIG_COUNT, which Git reads after every file.
    vi.stubEnv("GIT_CONFIG_COUNT", "1");
    vi.stubEnv("GIT_CONFIG_KEY_0", "core.excludesFile");
    vi.stubEnv("GIT_CONFIG_VALUE_0", excludes);

    const firstSeen = await gitModifiedOrUntrackedPaths(work);

    expect(runs(marker)).toBe(0);
    expect(firstSeen).toEqual(["notes.txt"]);
  }, 60_000);

  it("keeps the command-line config a call that does not block is given, and adds its own after it", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" });
    git(work, "config", "filter.probe.clean", recording(marker));
    await writeFile(join(work, "notes.txt"), "two\n");
    await writeFile(join(work, "new.log"), "log\n");
    const excludes = join(root, "person.excludes");
    await writeFile(excludes, "*.log\n");
    const env = { GIT_CONFIG_COUNT: "1", GIT_CONFIG_KEY_0: "core.excludesFile", GIT_CONFIG_VALUE_0: excludes };

    const listing = await runGitWithoutBlocking(work, ["ls-files", "-z", "--modified", "--others", "--exclude-standard"], { ...UNTIMED, env });

    expect(runs(marker)).toBe(0);
    expect([listing.status, listing.stdout]).toEqual([0, "notes.txt\0"]);
  }, 60_000);

  it.skipIf(process.platform === "win32")("makes no call whose config Git cannot list, and its result holds none of what the listing printed", async () => {
    const root = await folder();
    // A driver in its config, so the guard lists it.
    const work = await repository(root, "work", { "notes.txt": "one\n" }, { "filter.probe.clean": "cat" });
    await writeFile(join(work, "notes.txt"), "two\n");
    const fresh = await withFailingListing(root);

    const audit = await fresh.runGitWithoutBlocking(work, AUDIT_DIFF);
    const walk = await fresh.gitModifiedOrUntrackedPaths(work);

    expect([audit.status, audit.stdout]).toEqual([128, ""]);
    expect(walk).toEqual([]);
  }, 60_000);

  it.skipIf(process.platform === "win32").each([["rules", "--show-scope --list"], ["top folder", "--show-toplevel --show-prefix"]])(
    "fails a diff whose submodules' %s Git cannot tell, in a checkout whose config defines no driver", async (_name, failing) => {
      const root = await folder();
      const source = await repository(root, "source", { "inner.txt": "one\n" });
      const work = await repository(root, "work", { "notes.txt": "one\n" });
      git(work, "submodule", "add", "--quiet", source, "sub");
      git(work, "commit", "--quiet", "-m", "submodule");
      await writeFile(join(work, "sub", "inner.txt"), "two\n");
      const fresh = await withFailingListing(root, failing);

      const audit = await fresh.runGitWithoutBlocking(work, AUDIT_DIFF);

      expect([audit.status, audit.stdout]).toEqual([128, ""]);
    }, 60_000);

  it.each(["GIT_DIR", "GIT_COMMON_DIR"])(
    "runs no driver of the repository %s names, in a checkout whose own config defines none", async name => {
      const root = await folder();
      const marker = join(root, "filter-ran");
      const files = { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" };
      const work = await repository(root, "work", files);
      const other = await repository(root, "other", files);
      git(other, "config", "filter.probe.clean", recording(marker));
      await writeFile(join(work, "notes.txt"), "two\n");
      const env = { [name]: join(other, ".git") };

      const answers = [runGit(work, AUDIT_DIFF, { ...UNTIMED, env }), await runGitWithoutBlocking(work, AUDIT_DIFF, { ...UNTIMED, env })];

      expect(runs(marker)).toBe(0);
      expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"]]);
    }, 90_000);

  it("asks the submodules of the index GIT_INDEX_FILE names, in a checkout whose own index records none", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "notes.txt": "one\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    const index = join(root, "with-sub.index");
    await copyFile(join(work, ".git", "index"), index);
    git(work, "rm", "--quiet", "--cached", "sub");
    await writeFile(join(work, "sub", "inner.txt"), "two\n");

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, { ...UNTIMED, env: { GIT_INDEX_FILE: index } });

    expect([audit.status, audit.stdout]).toEqual([0, "sub\0"]);
  }, 60_000);
});

/**
 * git.ts loaded with a Git whose config listing prints one entry and then fails, as a listing does that meets an
 * include being renamed; or whose question `failing` names fails so.
 */
async function withFailingListing(root: string, failing = "--show-scope --list"): Promise<typeof import("../../../src/engine/git.js")> {
  const real = execFileSync("sh", ["-c", "command -v git"], { encoding: "utf8" }).trim();
  const bin = join(root, "bin");
  await mkdir(bin);
  await writeFile(join(bin, "git"), `#!/bin/sh\ncase " $* " in *" ${failing} "*) printf 'local\\0core.bare\\nfalse\\0'; exit 128;; esac\nexec '${real}' "$@"\n`);
  chmodSync(join(bin, "git"), 0o755);
  vi.stubEnv("PATH", `${bin}${delimiter}${process.env.PATH ?? ""}`);
  vi.resetModules();
  return await import("../../../src/engine/git.js");
}

/** How a repository's own config defines the driver `probe` to run `command`, each a form only its file's text shows. */
const DRIVER_FORMS: ReadonlyArray<readonly [string, (work: string, command: string) => Promise<void> | void]> = [
  ["in a section whose name is in capitals", async (work, command) => {
    await appendFile(join(work, ".git", "config"), `[FILTER "probe"]\n\tclean = ${configValue(command)}\n`);
  }],
  ["in a file its config includes", async (work, command) => {
    await writeFile(join(work, ".git", "drivers"), `[filter "probe"]\n\tclean = ${configValue(command)}\n`);
    await appendFile(join(work, ".git", "config"), "[Include]\n\tpath = drivers\n");
  }],
  ["in the worktree's own config", (work, command) => {
    git(work, "config", "extensions.worktreeConfig", "true");
    git(work, "config", "--worktree", "filter.probe.clean", command);
  }],
];

describe("Rerail's Git calls read a repository's own config to tell that it defines no driver", () => {
  it.each(DRIVER_FORMS)("and list it, starting no program, where it defines one %s", async (_name, define) => {
    const root = await folder();
    // A name without the words Rerail looks for, so only the form under test shows the driver.
    const marker = join(root, "probe-ran");
    const work = await repository(root, "work", { ".gitattributes": "*.txt filter=probe\n", "notes.txt": "one\n" });
    await define(work, recording(marker));
    await writeFile(join(work, "notes.txt"), "two\n");

    const answers = [runGit(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED)];
    const walk = await gitModifiedOrUntrackedPaths(work);

    expect(runs(marker)).toBe(0);
    expect([...answers.map(answer => [answer.status, answer.stdout]), walk]).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"], ["notes.txt"]]);
  }, 120_000);
});

/** Where a test repository's filter driver `upper` is defined: the person's own config, Git's system config or the repository's. */
type DriverOwner = "person" | "system" | "repository";

/**
 * A repository whose `*.txt` files go through the driver `upper` (it stores them upper-cased and writes a line to
 * `marker` each run), defined where `owner` says, with a file in each state a listing tells apart.
 */
async function driverRepository(owner: DriverOwner): Promise<{ work: string; marker: string }> {
  const root = await folder();
  const marker = join(root, "driver-ran");
  const driver = `[filter "upper"]\n\tclean = ${configValue(recording(marker, "tr a-z A-Z"))}\n`;
  if (owner !== "repository") {
    const config = join(root, `${owner}.gitconfig`);
    await writeFile(config, driver);
    vi.stubEnv(owner === "person" ? "GIT_CONFIG_GLOBAL" : "GIT_CONFIG_SYSTEM", config);
    vi.stubEnv("GIT_CONFIG_NOSYSTEM", undefined);
  }
  const work = join(root, "work");
  await mkdir(join(work, "sub"), { recursive: true });
  git(work, "init", "--quiet");
  if (owner === "repository") await writeFile(join(work, ".git", "config"), `${readFileSync(join(work, ".git", "config"), "utf8")}${driver}`);
  git(work, "config", "core.autocrlf", "input");
  await writeFile(join(work, ".git", "info", "exclude"), "*.log\n");
  const files = {
    ".gitattributes": "*.txt filter=upper\n", "untouched.txt": "one\n", "touched.txt": "one\n", "same.txt": "one\n", "resized.txt": "one\n",
    "staged.txt": "one\n", "deleted.txt": "one\n", "lines.md": "x\r\n", "sub/inner.txt": "one\n",
  };
  for (const [name, text] of Object.entries(files)) await writeFile(join(work, name), text);
  await aged(Object.keys(files).map(name => join(work, name)));
  git(work, "add", ".");
  git(work, "commit", "--quiet", "-m", "seed");
  await settle(work);
  return { work, marker };
}

/** Puts each file of {@link driverRepository} in its state: touched, rewritten at the same size or another, staged, deleted, new. */
async function settle(work: string): Promise<void> {
  await Promise.all(["touched.txt", "lines.md", "sub/inner.txt"].map(name => touch(join(work, name))));
  await writeFile(join(work, "same.txt"), "two\n");
  await writeFile(join(work, "resized.txt"), "three\n");
  await writeFile(join(work, "staged.txt"), "four\n");
  await aged([join(work, "staged.txt")]);
  git(work, "add", "staged.txt");
  await rm(join(work, "deleted.txt"));
  await writeFile(join(work, "new.txt"), "new\n");
  await writeFile(join(work, "ignored.log"), "log\n");
}

/** What Rerail's three listings answer in `cwd`: the audit's diff, the scan's, and the session walk's changed files. */
async function rerailListings(cwd: string): Promise<string[][]> {
  return [
    listed((await runGitWithoutBlocking(cwd, AUDIT_DIFF, UNTIMED)).stdout),
    listed((await runGitWithoutBlocking(cwd, SCAN_DIFF, UNTIMED)).stdout),
    sorted(await gitModifiedOrUntrackedPaths(cwd) ?? []),
  ];
}

/** What Git's own three listings answer in `cwd`, running every driver the config names. */
function gitListings(cwd: string): string[][] {
  return [listed(git(cwd, ...AUDIT_DIFF)), listed(git(cwd, ...SCAN_DIFF)), listed(git(cwd, ...WALK_LISTING))];
}

describe("Rerail's listings of changed files answer as the person's Git does", () => {
  it.each(["person", "system"] as const)("with the %s's own driver, which runs as their Git runs it", async owner => {
    const { work, marker } = await driverRepository(owner);
    const before = runs(marker);
    const rerail = await rerailListings(work);
    const rerailRuns = runs(marker) - before;

    expect(rerailRuns).toBeGreaterThan(0);
    expect(rerail).toEqual(gitListings(work));
    expect(rerail[0]).toEqual(["resized.txt", "same.txt"]);
  }, 120_000);

  it("with a driver only the repository defines, which starts no program: a touched file under it is listed as changed", async () => {
    const { work, marker } = await driverRepository("repository");
    const before = runs(marker);
    const rerail = await rerailListings(work);
    const rerailRuns = runs(marker) - before;

    expect(rerailRuns).toBe(0);
    // The one difference: the person's Git runs the repository's program, which maps the touched files' bytes to the
    // index's; with no program run they differ from it.
    const touched = ["sub/inner.txt", "touched.txt"];
    expect(rerail).toEqual(gitListings(work).map(list => sorted([...list, ...touched])));
  }, 120_000);

  it("from a folder below the top, in a linked worktree and before the first commit", async () => {
    const { work } = await driverRepository("person");
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    const below = await rerailListings(join(work, "sub"));
    const linked = join(work, "..", "linked");
    git(work, "worktree", "add", "--quiet", linked, "HEAD");
    await writeFile(join(linked, "same.txt"), "two\n");
    await touch(join(linked, "touched.txt"));
    const inLinked = await rerailListings(linked);
    const unborn = join(work, "..", "unborn");
    await mkdir(unborn);
    git(unborn, "init", "--quiet");
    await writeFile(join(unborn, "a.txt"), "a\n");
    git(unborn, "add", "a.txt");
    await writeFile(join(unborn, "a.txt"), "b\n");

    expect(below).toEqual(gitListings(join(work, "sub")));
    expect(below[0]).toEqual(["inner.txt"]);
    expect(inLinked).toEqual(gitListings(linked));
    expect(listed((await runGitWithoutBlocking(unborn, AUDIT_DIFF, UNTIMED)).stdout)).toEqual(listed(git(unborn, ...AUDIT_DIFF)));
    expect(sorted(await gitModifiedOrUntrackedPaths(unborn) ?? [])).toEqual(listed(git(unborn, ...WALK_LISTING)));
  }, 210_000);

  it("with Git LFS set up as the person sets it up, which cleans and smudges as their Git runs it", async ({ skip }) => {
    skip(spawnSync("git", ["lfs", "version"]).status !== 0, "Git LFS is not installed here");
    const root = await folder();
    const person = join(root, "person.gitconfig");
    await writeFile(person, '[filter "lfs"]\n\tclean = git-lfs clean -- %f\n\tsmudge = git-lfs smudge -- %f\n\tprocess = git-lfs filter-process\n\trequired = true\n');
    vi.stubEnv("GIT_CONFIG_GLOBAL", person);
    const work = join(root, "work");
    await mkdir(work);
    git(work, "init", "--quiet");
    const files = { ".gitattributes": "*.bin filter=lfs diff=lfs merge=lfs -text\n", "touched.bin": "one\n", "same.bin": "one\n", "resized.bin": "one\n", "untouched.bin": "one\n" };
    for (const [name, text] of Object.entries(files)) await writeFile(join(work, name), text);
    git(work, "add", ".");
    git(work, "commit", "--quiet", "-m", "seed");
    await touch(join(work, "touched.bin"));
    await writeFile(join(work, "same.bin"), "two\n");
    await writeFile(join(work, "resized.bin"), "three\n");

    const rerail = await rerailListings(work);
    // The person's own Git still stores a pointer and checks the file out whole: Rerail's calls changed no config.
    const stored = git(work, "cat-file", "-p", "HEAD:untouched.bin");
    await rm(join(work, "untouched.bin"));
    git(work, "checkout", "--", "untouched.bin");

    expect(rerail).toEqual(gitListings(work));
    expect(rerail[0]).toEqual(["resized.bin", "same.bin"]);
    expect(stored).toMatch(/^version https:\/\/git-lfs\.github\.com\/spec\/v1\n/u);
    expect(readFileSync(join(work, "untouched.bin"), "utf8")).toBe("one\n");
  }, 120_000);
});

/**
 * A `git` in `root/bin` that answers as Git `version` does where Rerail's guard needs a newer one: it names that
 * version, after running the shell commands `beforeVersion`, ignores the command-line config of `GIT_CONFIG_COUNT`
 * (Git 2.31), and before Git 2.26 refuses `--show-scope` as an unknown option. Every other call runs the Git this test
 * found first, as it is. Each start writes its arguments as a line to `root/bin/ran` ({@link standInDiffs}).
 */
async function olderGit(root: string, version: string, beforeVersion = ""): Promise<string> {
  const real = execFileSync("sh", ["-c", "command -v git"], { encoding: "utf8" }).trim();
  const bin = join(root, "bin");
  await mkdir(bin);
  const minor = Number(version.split(".")[1]);
  const refusesScope = minor < 26 ? "--show-scope) echo \"error: unknown option \\`show-scope'\" >&2; exit 129;;" : "";
  const ignoresCount = "for name in $(env | sed -n 's/^\\(GIT_CONFIG_\\(COUNT\\|KEY_[0-9]*\\|VALUE_[0-9]*\\)\\)=.*/\\1/p'); do unset \"$name\"; done";
  const program = [
    "#!/bin/sh",
    `printf '%s\\n' "$*" >> '${join(bin, "ran")}'`,
    "for argument in \"$@\"; do",
    `  case "$argument" in version|--version) ${beforeVersion} echo "git version ${version}"; exit 0;; ${refusesScope} esac`,
    "done",
    minor < 31 ? ignoresCount : "",
    `exec '${real}' "$@"`,
  ].join("\n");
  await writeFile(join(bin, "git"), `${program}\n`);
  chmodSync(join(bin, "git"), 0o755);
  return bin;
}

/** How many `git diff --name-only` the stand-in Git in `root/bin` ran ({@link olderGit}). */
function standInDiffs(root: string): number {
  return readFileSync(join(root, "bin", "ran"), "utf8").split("\n").filter(line => line.includes(" diff --name-only ")).length;
}

/** A checkout whose `notes.txt` was rewritten at the same size under a driver its own config names. */
async function checkoutWithDriver(root: string): Promise<{ work: string; marker: string }> {
  const work = join(root, "work");
  const marker = join(root, "filter-ran");
  await mkdir(work);
  const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd: work, encoding: "utf8" });
  git("init", "--quiet");
  await writeFile(join(work, ".gitattributes"), "*.txt filter=probe\n");
  await writeFile(join(work, "notes.txt"), "one\n");
  git("add", ".");
  git("commit", "--quiet", "-m", "seed");
  git("config", "filter.probe.clean", `echo ran >> '${marker}'; cat`);
  await writeFile(join(work, "notes.txt"), "two\n");
  return { work, marker };
}

describe.skipIf(process.platform === "win32")("on a Git older than the guard works with", () => {
  it.each(["2.25.1", "2.30.2"])("Git %s: each call answers as that Git answers it, and Rerail says why once", async version => {
    const root = await folder();
    vi.stubEnv("PATH", `${await olderGit(root, version)}${delimiter}${process.env.PATH ?? ""}`);
    vi.resetModules();
    const { gitModifiedOrUntrackedPaths, runGitWithoutBlocking } = await import("../../../src/engine/git.js");
    const { work } = await checkoutWithDriver(root);
    const said = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const git = (...args: string[]) => execFileSync("git", ["-c", "core.fsmonitor=false", ...args], { cwd: work, encoding: "utf8" });

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];
    const walk = await gitModifiedOrUntrackedPaths(work);

    expect(standInDiffs(root)).toBe(2);
    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, git(...AUDIT_DIFF)], [0, git(...SCAN_DIFF)]]);
    expect(walk).toEqual(git("ls-files", "-z", "--modified", "--others", "--exclude-standard").split("\0").filter(path => path !== ""));
    const notice = `Git ${version} is older than 2.31, so Rerail's Git calls run the filter programs a repository's own config names, as that Git runs them. Update Git to 2.31 or later.`;
    expect(said.mock.calls.map(([text]) => String(text)).filter(text => text.startsWith("rerail:"))).toEqual([`rerail: ${notice}\n`]);
  }, 120_000);

  it("on Git 2.31 the guard covers each call", async () => {
    const root = await folder();
    vi.stubEnv("PATH", `${await olderGit(root, "2.31.0")}${delimiter}${process.env.PATH ?? ""}`);
    vi.resetModules();
    const { runGitWithoutBlocking } = await import("../../../src/engine/git.js");
    const { work, marker } = await checkoutWithDriver(root);
    const said = vi.spyOn(process.stderr, "write").mockImplementation(() => true);

    expect((await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED)).stdout).toBe("notes.txt\0");
    expect([standInDiffs(root), existsSync(marker)]).toEqual([1, false]);
    expect(said.mock.calls.map(([text]) => String(text)).filter(text => text.startsWith("rerail:"))).toEqual([]);
  }, 60_000);

  it("a Git that does not answer its version has each call guarded", async () => {
    const root = await folder();
    vi.stubEnv("PATH", `${await olderGit(root, "2.53.0", "exit 1;")}${delimiter}${process.env.PATH ?? ""}`);
    vi.resetModules();
    const { runGitWithoutBlocking } = await import("../../../src/engine/git.js");
    const { work, marker } = await checkoutWithDriver(root);

    expect((await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED)).stdout).toBe("notes.txt\0");
    expect(existsSync(marker)).toBe(false);
  }, 60_000);

  it("two calls at once on Git 2.25.1 say why once", async () => {
    const root = await folder();
    const asked = join(root, "version-asked");
    // Each start answers its version only once both calls are asking it, so each call asks before either keeps the answer.
    const waits = `echo >> '${asked}'; while [ "$(grep -c '' '${asked}')" -lt 2 ]; do sleep 0.05; done;`;
    vi.stubEnv("PATH", `${await olderGit(root, "2.25.1", waits)}${delimiter}${process.env.PATH ?? ""}`);
    vi.resetModules();
    const { runGitWithoutBlocking } = await import("../../../src/engine/git.js");
    const { work } = await checkoutWithDriver(root);
    const said = vi.spyOn(process.stderr, "write").mockImplementation(() => true);

    const answers = await Promise.all([runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED)]);

    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"]]);
    expect(said.mock.calls.map(([text]) => String(text)).filter(text => text.startsWith("rerail:"))).toHaveLength(1);
  }, 90_000);

  /** git.ts as the daemon loads it, with `first` then `second` first on `PATH`; then `first` found gone and `second` kept. */
  async function replacedGit(root: string, first: string, second: string): Promise<{ git: typeof import("../../../src/engine/git.js"); replace: () => Promise<void> }> {
    const [one, two] = [join(root, "one"), join(root, "two")];
    await Promise.all([mkdir(one), mkdir(two)]);
    vi.stubEnv("PATH", [await olderGit(one, first), await olderGit(two, second), process.env.PATH ?? ""].join(delimiter));
    vi.resetModules();
    const git = await import("../../../src/engine/git.js");
    git.gitLivesOn();
    return {
      git,
      replace: async () => {
        await rm(git.gitExecutable());
        // A call that finds the Git kept gone looks for Git again and keeps the one it finds.
        await git.runGitAsync(root, ["--version"]);
      },
    };
  }

  it("a daemon whose Git is replaced by an older one runs each call as that Git answers it", async () => {
    const root = await folder();
    const { git, replace } = await replacedGit(root, "2.53.0", "2.25.1");
    const { work } = await checkoutWithDriver(root);
    expect((await git.runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED)).stdout).toBe("notes.txt\0");
    await replace();
    const said = vi.spyOn(process.stderr, "write").mockImplementation(() => true);

    const answers = [await git.runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), git.runGit(work, AUDIT_DIFF, UNTIMED)];

    expect(git.gitExecutable()).toBe(join(root, "two", "bin", "git"));
    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"]]);
    expect(said.mock.calls.map(([text]) => String(text)).filter(text => text.startsWith("rerail: Git 2.25.1 is older than 2.31"))).toHaveLength(1);
  }, 150_000);

  it("a daemon whose Git is replaced by one the guard works with guards each call from then on", async () => {
    const root = await folder();
    const { git, replace } = await replacedGit(root, "2.25.1", "2.53.0");
    const { work, marker } = await checkoutWithDriver(root);
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    await git.runGitWithoutBlocking(work, AUDIT_DIFF);
    await replace();
    await rm(marker, { force: true });

    const answers = [await git.runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), git.runGit(work, AUDIT_DIFF, UNTIMED)];

    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"]]);
    expect(existsSync(marker)).toBe(false);
  }, 120_000);

  it("a daemon whose Git is replaced while the Git kept answers its version asks the one found again", async () => {
    const root = await folder();
    const [one, two] = [join(root, "one"), join(root, "two")];
    await Promise.all([mkdir(one), mkdir(two)]);
    const [asked, answer] = [join(root, "version-asked"), join(root, "version-answer")];
    // The Git kept answers its version only once this test has had it found gone and another kept.
    const waits = `touch '${asked}'; while [ ! -e '${answer}' ]; do sleep 0.05; done;`;
    vi.stubEnv("PATH", [await olderGit(one, "2.53.0", waits), await olderGit(two, "2.25.1"), process.env.PATH ?? ""].join(delimiter));
    vi.resetModules();
    const git = await import("../../../src/engine/git.js");
    git.gitLivesOn();
    const { work } = await checkoutWithDriver(root);
    const said = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const first = git.runGitWithoutBlocking(work, AUDIT_DIFF);
    for (let waited = 0; !existsSync(asked); waited += 1) {
      if (waited === 400) throw new Error("the Git kept was not asked its version");
      await new Promise(resolve => setTimeout(resolve, 25));
    }
    await rm(git.gitExecutable());
    await git.runGitAsync(root, ["--version"]);
    await writeFile(answer, "");
    await first;

    const answers = [await git.runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), git.runGit(work, AUDIT_DIFF, UNTIMED)];

    expect(git.gitExecutable()).toBe(join(two, "bin", "git"));
    expect(answers.map(result => [result.status, result.stdout])).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"]]);
    expect(said.mock.calls.map(([text]) => String(text)).filter(text => text.startsWith("rerail: Git 2.25.1 is older than 2.31"))).toHaveLength(1);
  }, 120_000);

  it("a daemon whose Git is replaced while a Git before 2.56 answers its version decides a scan from a folder as that Git does", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    await mkdir(join(work, "dir"));
    await writeFile(join(work, "dir", "file.txt"), "one\n");
    git(work, "add", ".");
    git(work, "commit", "--quiet", "-m", "submodule");
    // A Git before 2.56 reads the rules of the submodule outside the folder for a diff against a commit, and fails here.
    await writeFile(join(work, ".gitmodules"), "[submodule\n");
    const [one, two] = [join(root, "one"), join(root, "two")];
    await Promise.all([mkdir(one), mkdir(two)]);
    const [asked, answer] = [join(root, "version-asked"), join(root, "version-answer")];
    // The Git kept answers its version only once this test has had it found gone and another kept.
    const waits = `touch '${asked}'; while [ ! -e '${answer}' ]; do sleep 0.05; done;`;
    vi.stubEnv("PATH", [await olderGit(one, "2.53.0", waits), await olderGit(two, "2.53.0"), process.env.PATH ?? ""].join(delimiter));
    vi.resetModules();
    const rerail = await import("../../../src/engine/git.js");
    rerail.gitLivesOn();
    const scan = rerail.runGitWithoutBlocking(join(work, "dir"), SCAN_DIFF);
    for (let waited = 0; !existsSync(asked); waited += 1) {
      if (waited === 400) throw new Error("the Git kept was not asked its version");
      await new Promise(resolve => setTimeout(resolve, 25));
    }
    await rm(rerail.gitExecutable());
    await rerail.runGitAsync(root, ["--version"]);
    await writeFile(answer, "");

    const answered = await scan;

    expect([answered.status === 0, answered.stdout]).toEqual([false, ""]);
  }, 60_000);

  it("a daemon whose Git is found gone as a call asks its version keeps that answer for no Git, and asks the Git it runs next", async () => {
    const root = await folder();
    const [one, two] = [join(root, "one"), join(root, "two")];
    await Promise.all([mkdir(one), mkdir(two)]);
    vi.stubEnv("PATH", [await olderGit(one, "2.53.0"), await olderGit(two, "2.25.1"), process.env.PATH ?? ""].join(delimiter));
    vi.resetModules();
    const git = await import("../../../src/engine/git.js");
    git.gitLivesOn();
    const { work, marker } = await checkoutWithDriver(root);
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const [first, second] = [join(one, "bin", "git"), join(two, "bin", "git")];
    expect(git.gitExecutable()).toBe(first);
    // The Git kept is gone when the call asks its version: the Git found again, too old for the guard, answers it.
    await rename(first, `${first}.away`);
    await git.runGitWithoutBlocking(work, AUDIT_DIFF);
    // That one goes too and the first comes back: a call that finds the Git kept gone keeps the one it finds.
    await rename(`${first}.away`, first);
    await rm(second);
    await git.runGitAsync(root, ["--version"]);
    await rm(marker, { force: true });

    const answer = await git.runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);

    expect([git.gitExecutable(), answer.status, answer.stdout]).toEqual([first, 0, "notes.txt\0"]);
    expect(existsSync(marker)).toBe(false);
  }, 90_000);

  it("a daemon whose Git is found gone as a blocking call asks its version keeps that answer for the Git found again", async () => {
    const root = await folder();
    const [one, two] = [join(root, "one"), join(root, "two")];
    await Promise.all([mkdir(one), mkdir(two)]);
    vi.stubEnv("PATH", [await olderGit(one, "2.53.0"), await olderGit(two, "2.53.0"), process.env.PATH ?? ""].join(delimiter));
    vi.resetModules();
    const git = await import("../../../src/engine/git.js");
    git.gitLivesOn();
    const { work, marker } = await checkoutWithDriver(root);
    const first = join(one, "bin", "git");
    expect(git.gitExecutable()).toBe(first);
    // The Git kept is gone when the call asks its version: the Git found again answers it, and nothing runs meanwhile.
    await rename(first, `${first}.away`);
    const answers = [git.runGit(work, AUDIT_DIFF, UNTIMED), git.runGit(work, AUDIT_DIFF, UNTIMED)];

    const asked = readFileSync(join(two, "bin", "ran"), "utf8").split("\n").filter(line => line.endsWith(" version"));
    expect([git.gitExecutable(), asked.length, existsSync(marker)]).toEqual([join(two, "bin", "git"), 1, false]);
    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"]]);
  }, 90_000);

  it("a config listing of 300 MiB, under Node's longest string, guards the call as a short one does", async () => {
    const root = await folder();
    const bin = await paddedGit(root, 300 * 1024 * 1024);
    vi.stubEnv("PATH", `${bin}${delimiter}${process.env.PATH ?? ""}`);
    vi.resetModules();
    const git = await import("../../../src/engine/git.js");
    const { work, marker } = await checkoutWithDriver(root);

    const answers = [git.runGit(work, AUDIT_DIFF, UNTIMED), await git.runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED)];
    const walk = await git.gitModifiedOrUntrackedPaths(work);

    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, "notes.txt\0"], [0, "notes.txt\0"]]);
    expect([walk, existsSync(marker)]).toEqual([["notes.txt"], false]);
  }, 120_000);

  it("a config listing past what the guard reads fails the call it guards, and throws nothing", async () => {
    const root = await folder();
    const bin = await printingGit(root, 600 * 1024 * 1024);
    vi.stubEnv("PATH", `${bin}${delimiter}${process.env.PATH ?? ""}`);
    vi.resetModules();
    const git = await import("../../../src/engine/git.js");
    const { work, marker } = await checkoutWithDriver(root);

    const answers = [git.runGit(work, AUDIT_DIFF), await git.runGitWithoutBlocking(work, AUDIT_DIFF)];
    const walk = await git.gitModifiedOrUntrackedPaths(work);

    expect(answers.map(answer => [answer.status, answer.stdout, (answer.error as NodeJS.ErrnoException | undefined)?.code])).toEqual([[null, "", "ENOBUFS"], [null, "", "ENOBUFS"]]);
    expect([walk, existsSync(marker)]).toEqual([[], false]);
  }, 120_000);
});

/**
 * A `git` in `root/bin` whose config listing with scopes is the found Git's with one more entry of `bytes` letters, and
 * that runs every other call as the Git this test found first.
 */
async function paddedGit(root: string, bytes: number): Promise<string> {
  const real = execFileSync("sh", ["-c", "command -v git"], { encoding: "utf8" }).trim();
  const bin = join(root, "bin");
  await mkdir(bin);
  const writePadding = `'${process.execPath}' -e 'const fs=require("node:fs");const b=Buffer.alloc(1048576,97);let n=${bytes};while(n>0){const k=Math.min(n,b.length);const s=k===b.length?b:b.subarray(0,k);let o=0;while(o<s.length)o+=fs.writeSync(1,s,o,s.length-o);n-=k;}'`;
  const padding = `'${real}' "$@" && printf 'local\\000rerail.padding\\n' && ${writePadding} && printf '\\000'; exit $?`;
  const program = ["#!/bin/sh", "for argument in \"$@\"; do", `  case "$argument" in --show-scope) ${padding};; esac`, "done", `exec '${real}' "$@"`];
  await writeFile(join(bin, "git"), `${program.join("\n")}\n`);
  chmodSync(join(bin, "git"), 0o755);
  return bin;
}

/** A `git` in `root/bin` that prints `bytes` NUL bytes as its config listing with scopes, and runs every other call as the Git this test found first. */
async function printingGit(root: string, bytes: number): Promise<string> {
  const real = execFileSync("sh", ["-c", "command -v git"], { encoding: "utf8" }).trim();
  const bin = join(root, "bin");
  await mkdir(bin);
  const program = ["#!/bin/sh", "for argument in \"$@\"; do", `  case "$argument" in --show-scope) head -c ${bytes} /dev/zero; exit 0;; esac`, "done", `exec '${real}' "$@"`];
  await writeFile(join(bin, "git"), `${program.join("\n")}\n`);
  chmodSync(join(bin, "git"), 0o755);
  return bin;
}
