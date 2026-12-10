/**
 * Shared Git submodule fixtures and test helpers for `test/engine/git-guard/submodules-*.test.ts`.
 */
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, vi } from "vitest";
import { runGitWithoutBlocking } from "../../../../src/engine/git.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { unopenable, type Unopenable } from "../../../support/platform/unopenable-file.js";

export const roots: string[] = [];

export function registerSubmodulesCleanup(): void {
  afterEach(async () => {
    vi.unstubAllEnvs();
    await Promise.all(roots.splice(0).map(root => removeFolder(root)));
  });
}

/**
 * The test's own Git, which looks into submodules and runs every driver their config names. It starts no automatic
 * maintenance after a commit or a fetch, which no case reads: one Git fewer for each of the file's commits.
 */
export function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "-c", "protocol.file.allow=always", "-c", "maintenance.auto=false", ...args], {
    cwd, encoding: "utf8",
  });
}

/** Whether the test's own Git answers `git <args>` in `cwd`, and its stdout ("" when it fails). */
export function gitAnswer(cwd: string, args: readonly string[]): [boolean, string] {
  try {
    return [true, git(cwd, ...args)];
  } catch {
    return [false, ""];
  }
}

export async function folder(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-git-submodules-"));
  roots.push(root);
  return root;
}

export async function repository(root: string, name: string, files: Record<string, string>): Promise<string> {
  const path = join(root, name);
  await mkdir(path);
  git(path, "init", "--quiet");
  git(path, "config", "core.autocrlf", "false");
  for (const [file, text] of Object.entries(files)) await writeFile(join(path, file), text);
  git(path, "add", ".");
  git(path, "commit", "--quiet", "-m", "seed");
  return path;
}

/** `work` with a filter driver in its own config, so the guard lists its config before each call that reads its files. */
export function withDriver(work: string): string {
  git(work, "config", "filter.probe.clean", "cat");
  return work;
}

export function recording(marker: string): string {
  return `echo ran >> '${marker.replaceAll("\\", "/")}'; cat`;
}

export function runs(marker: string): number {
  return existsSync(marker) ? readFileSync(marker, "utf8").split("\n").filter(line => line !== "").length : 0;
}

export const listed = (stdout: string): string[] => stdout.split("\0").filter(path => path !== "").sort();

/** What `call` answered, and the Git processes it started: each writes its trace2 events to a file of its own. */
export async function gitsStarted<T>(root: string, call: () => T | Promise<T>): Promise<{ answer: T; started: number }> {
  const trace = await mkdtemp(join(root, "trace-"));
  vi.stubEnv("GIT_TRACE2_EVENT", trace);
  try {
    const answer = await call();
    return { answer, started: readdirSync(trace).length };
  } finally {
    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
  }
}

/** The audit's `git diff` (`audit-control.ts`) and the scan's (`headless-scan.ts`), as each runs it. */
export const AUDIT_DIFF = ["diff", "--name-only", "--no-renames", "--relative", "--ignore-submodules=none", "--diff-filter=ACMRTUXB", "-z", "--"];
export const SCAN_DIFF = ["diff", "--name-only", "--no-renames", "--relative", "--diff-filter=ACMRTUXB", "-z", "HEAD", "--"];

/**
 * The limit of a call whose answer is compared with Git's own or checked for a listing, not timed: on a loaded Windows
 * runner these diffs ran past the 10 s default (CI runs 47383420790, 47349189809), and the answer was a timeout's, not a
 * listing. Each test that passes it, itself or through {@link rerail} or {@link afterSubmoduleListing}, has a timeout
 * above its calls' limits together, so a slow call fails as itself, not as the test's.
 */
export const UNTIMED = { timeout: 30_000 };

/** A state made as asked, with nothing to undo. */
export const MADE: Unopenable = { held: true, giveBack: () => undefined };

/**
 * Each state a marked submodule `sub` of a {@link submoduleGitfile} checkout is asked in, whose worktree changed: how
 * to make it from the checkout `work` and the line that names the Git folder, whether it holds, and how to undo it.
 */
export const MARKED_STATES: ReadonlyArray<readonly [string, (work: string, named: string) => Unopenable]> = [
  ["whose worktree changed", () => MADE],
  ["whose `.git` file cannot be opened", work => unopenable(join(work, "sub", ".git"))],
  ["whose `.git` file holds more than 1 MiB", (work, named) => {
    writeFileSync(join(work, "sub", ".git"), named.padEnd(1024 * 1024 + 1, "\n"));
    return MADE;
  }],
  ["whose `.git` file holds no `gitdir: `", work => {
    writeFileSync(join(work, "sub", ".git"), "nothing\n");
    return MADE;
  }],
  ["in a checkout whose `.gitmodules` Git cannot read", work => {
    writeFileSync(join(work, ".gitmodules"), "[submodule\n");
    return MADE;
  }],
  // The scan's diff names it, as its commit changed, and its rule leaves it out of Git's own.
  ["whose commit changed in the index, with `ignore = all` in `.gitmodules`", work => {
    git(join(work, "sub"), "commit", "--quiet", "--allow-empty", "-m", "moved");
    git(work, "add", "sub");
    setGitmodules(work, "all");
    return MADE;
  }],
];

export function submoduleNames(work: string): string[] {
  return git(work, "config", "--file", ".gitmodules", "--get-regexp", "^submodule\\..*\\.path$").split("\n").filter(line => line !== "").map(line => line.split(" ")[1]!);
}

export function setGitmodules(work: string, ignore: string): void {
  for (const name of submoduleNames(work)) git(work, "config", "--file", ".gitmodules", `submodule.${name}.ignore`, ignore);
}

/** Marks each submodule the index of `work` records with `flag` (`--assume-unchanged` or `--skip-worktree`). */
export function markSubmodules(work: string, flag: string): void {
  const gitlinks = git(work, "ls-files", "-z", "--stage").split("\0").filter(entry => entry.startsWith("160000 "));
  git(work, "update-index", flag, "--", ...gitlinks.map(entry => entry.slice(entry.indexOf("\t") + 1)));
}

/**
 * A clean checkout `work` with a clean checked-out submodule `sub` holding 300 empty folders no one may open (`shut`):
 * its status with untracked files lists no entry and warns of each, some 90 KB, past the 64 KiB Rerail reads of its
 * stdout.
 */
export async function warningSubmodule(root: string): Promise<{ work: string; shut: string[] }> {
  const source = await repository(root, "source", { "inner.txt": "one\n" });
  const work = await repository(root, "work", { "top.txt": "top\n" });
  git(work, "submodule", "add", "--quiet", source, "sub");
  git(work, "commit", "--quiet", "-m", "submodule");
  const shut = Array.from({ length: 300 }, (_, at) => join(work, "sub", `shut-${String(at).padStart(3, "0")}-${"x".repeat(240)}`));
  for (const path of shut) mkdirSync(path, { mode: 0o000 });
  return { work, shut };
}

/** A checkout `work` with a checked-out submodule `sub`: `top.txt` changed in the checkout, `inner.txt` in the submodule. */
export async function changedSubmodule(root: string): Promise<string> {
  const source = await repository(root, "source", { "inner.txt": "one\n" });
  const work = await repository(root, "work", { "top.txt": "top\n" });
  git(work, "submodule", "add", "--quiet", source, "sub");
  git(work, "commit", "--quiet", "-m", "submodule");
  await writeFile(join(work, "top.txt"), "changed\n");
  await writeFile(join(work, "sub", "inner.txt"), "two\n");
  return work;
}

/** Whether Git's own `args` in `cwd` answered, and its stdout: the one Git call Rerail made before its guard. */
export function own(cwd: string, args: readonly string[]): [boolean, string] {
  try {
    return [true, git(cwd, ...args)];
  } catch {
    return [false, ""];
  }
}

/** Whether Rerail's call `args` in `cwd`, under {@link UNTIMED}, answered, and its stdout. */
export async function rerail(cwd: string, args: readonly string[]): Promise<[boolean, string]> {
  const answer = await runGitWithoutBlocking(cwd, args, UNTIMED);
  return [answer.status === 0 && answer.error === undefined, answer.stdout];
}
