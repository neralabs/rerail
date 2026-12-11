/**
 * The situations a coding-agent session can be in when Rerail checks its work, as keys a journey declares in its
 * manifest entry (`Covers.situations`), and the Git steps a person takes to put a sandbox's repository in one of them.
 * The coverage check compares the keys with what the journeys declare, so a situation no journey puts a session in is
 * named rather than left untested.
 *
 * - `where:<place>`: where the session's writes land. `main-checkout`, the repository's own checkout;
 *   `linked-worktree`, a worktree nested in it (`.claude/worktrees/<name>`, where Claude Code puts its own);
 *   `other-worktree`, a worktree of the repository outside the checkout.
 * - `write:<host>:<kind>`: how a coding agent writes a file: its edit tool, or a command in its shell. Each coding
 *   agent's own kind (the one its hooks see on every version, `observedWriteKind`), and both for Claude Code, Codex and
 *   Cursor.
 * - `write:git-command`: a Git command the session runs rewrites files (checkout, stash pop, rebase, worktree add).
 * - `before:<state>`: the repository before the session: `new`, no source files yet; `clean`, source files that break
 *   no rule; `old-violations`, committed files that already break a rule the session runs.
 * - `sessions:<count>`: one session, or two open in the same checkout at once.
 * - `install:<history>`: Rerail set up for the journey (`fresh`), set up on an earlier day (`day-two`), or upgraded to
 *   the candidate from the release on `latest` or from an older release (the upgrade journey's `OLDER_RELEASE`), or
 *   set up on a Cursor cloud agent's VM from npm (`cursor-cloud`: `latest`, then updated to the candidate on `next`).
 * - `network:<state>`: npm reachable, unreachable, or answering with errors.
 */
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { ADAPTER_CAPABILITIES } from "../../src/engine/index.js";
import type { Sandbox } from "./sandbox.js";

/** The write kind a coding agent's hooks see on every version: its edit tool, or its shell when only later versions' hooks see its edit tool (Codex's `apply_patch`, `editsHooked: "detect"`). */
export function observedWriteKind(profile: { provenance: { editsHooked: "always" | "detect" } }): "edit-tool" | "shell" {
  return profile.provenance.editsHooked === "always" ? "edit-tool" : "shell";
}

/** The coding agents a person can write a file with either way, by their edit tool or in their shell (Codex's edit tool from 0.124.0). */
const BOTH_WRITE_KINDS = ["claude-code", "codex", "cursor"] as const;

/** Every situation key, each once. */
export function situations(): string[] {
  const writes = [
    ...Object.entries(ADAPTER_CAPABILITIES).map(([host, profile]) => `write:${host}:${observedWriteKind(profile)}`),
    ...BOTH_WRITE_KINDS.flatMap((host) => [`write:${host}:edit-tool`, `write:${host}:shell`]),
    "write:git-command",
  ];
  return [...new Set([
    "where:main-checkout",
    "where:linked-worktree",
    "where:other-worktree",
    ...writes,
    "before:new",
    "before:clean",
    "before:old-violations",
    "sessions:one",
    "sessions:two",
    "install:fresh",
    "install:day-two",
    "install:upgraded-from-latest",
    "install:upgraded-from-older-release",
    "install:cursor-cloud",
    "network:online",
    "network:offline",
    "network:registry-error",
  ])];
}

/** The name and address a person's commits carry in a sandbox. */
const IDENTITY = { name: "journey person", email: "journey@example.invalid" };

/** Runs `git <args>` in `cwd` (the repository by default) as a person; a Git that fails throws with what it said. */
export function gitAsPerson(sandbox: Sandbox, args: string[], cwd: string = sandbox.repo): string {
  const result = spawnSync("git", args, { cwd, env: sandbox.env("person"), encoding: "utf8" });
  if (result.status !== 0) throw new Error(`git ${args.join(" ")} in ${cwd} exited ${result.status}:\n${result.stdout}\n${result.stderr}`);
  return result.stdout;
}

/**
 * Gives the sandbox's Git the person's name and address in its global configuration (`GIT_CONFIG_GLOBAL`), as a person
 * who commits has: a commit by the person, or by a session's command, then needs nothing more.
 */
export function useGitIdentity(sandbox: Sandbox): void {
  gitAsPerson(sandbox, ["config", "--global", "user.name", IDENTITY.name]);
  gitAsPerson(sandbox, ["config", "--global", "user.email", IDENTITY.email]);
  gitAsPerson(sandbox, ["config", "--global", "commit.gpgsign", "false"]);
}

/**
 * Writes `files` (path relative to `cwd` → text) and commits them as the person, in `cwd` (the repository by default),
 * with the person's name and address whether or not {@link useGitIdentity} has run yet.
 */
export function commitFiles(sandbox: Sandbox, files: Record<string, string>, message: string, cwd: string = sandbox.repo): void {
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(cwd, path)), { recursive: true });
    writeFileSync(join(cwd, path), text);
  }
  gitAsPerson(sandbox, ["add", "--", ...Object.keys(files)], cwd);
  gitAsPerson(sandbox, ["-c", `user.name=${IDENTITY.name}`, "-c", `user.email=${IDENTITY.email}`, "-c", "commit.gpgsign=false", "commit", "-q", "-m", message], cwd);
}

/** The repository's current branch. */
export function currentBranch(sandbox: Sandbox, cwd: string = sandbox.repo): string {
  return gitAsPerson(sandbox, ["rev-parse", "--abbrev-ref", "HEAD"], cwd).trim();
}

/**
 * Leaves `pattern` out of Git in the repository, for this clone only (`.git/info/exclude`), as #460's reproduction
 * does for `.claude/worktrees/`: a worktree nested in the checkout is then not an untracked folder of it.
 */
export function excludeFromGit(sandbox: Sandbox, pattern: string): void {
  appendFileSync(join(sandbox.repo, ".git", "info", "exclude"), `\n${pattern}\n`);
}
