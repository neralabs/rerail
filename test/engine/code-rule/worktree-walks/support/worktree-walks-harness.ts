/**
 * Shared fixtures, session helpers and cleanup for `test/engine/code-rule/worktree-walks/worktree-walks*.test.ts`.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { lstat, mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { extname, join, resolve, sep } from "node:path";
import { afterEach, vi } from "vitest";
import type { AgentRef } from "../../../../../src/engine/adapter-contract.js";
import { CheckoutReaders } from "../../../../../src/engine/code-rule/attribution/checkout-reader.js";
import { RepositoryClaims } from "../../../../../src/engine/code-rule/attribution/claims.js";
import { ownCheckouts } from "../../../../../src/engine/code-rule/attribution/registrations.js";
import { CodeRuleBridge, type SessionReaders, type SourceObservationCache } from "../../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleAuditor, CodeRuleEditBatch } from "../../../../../src/engine/code-rule/code-rule.js";
import type { WorktreeWalks } from "../../../../../src/engine/code-rule/worktree-walks.js";
import { effectOf } from "../../../../support/engine/tool-effects.js";
import { removeFolder } from "../../../../support/platform/remove-folder.js";
import { counted } from "./worktree-walks-mocks.js";

export const { reads, texts, stats, listings, blobReads } = counted;
export const bridges: CodeRuleBridge[] = [];
export const directories: string[] = [];
export const releases: Array<() => void> = [];

export function registerWorktreeWalksCleanup(): void {
  afterEach(async () => {
    // A case that timed out never reached its own `finally`: no fake clock or spy it made reaches the cases after it.
    vi.useRealTimers();
    vi.restoreAllMocks();
    releases.splice(0).forEach(release => release());
    counted.held.clear();
    counted.heldOpenings.clear();
    counted.busy.clear();
    counted.denied.clear();
    counted.unreadable.clear();
    counted.aroundListing.clear();
    await Promise.all(bridges.splice(0).map(bridge => bridge.close()));
    reads.clear();
    stats.length = 0;
    listings.clear();
    blobReads.clear();
    texts.clear();
    await Promise.all(directories.splice(0).map(async path => await removeFolder(path)));
  });
}

export function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

/**
 * Whether this Git names its global and system configuration files (`git var`, Git 2.42 and later): before that, the
 * daemon's HEAD reader cannot tell whether those files changed, and asks Git at every read (`git-head-reader.ts`).
 */
export function gitNamesItsConfigFiles(): boolean {
  // Git exits 129, printing its usage, for a variable it does not know.
  return spawnSync("git", ["var", "GIT_CONFIG_GLOBAL"], { stdio: "ignore" }).status !== 129;
}

/** Waits until the filesystem clock has passed the stamp of `path`, so a later write is told from it. */
export async function awaitClockAfter(path: string): Promise<void> {
  const info = await lstat(path);
  const since = Math.max(info.mtimeMs, info.ctimeMs);
  const probe = await mkdtemp(join(tmpdir(), "rerail-walks-clock-"));
  directories.push(probe);
  for (;;) {
    await writeFile(join(probe, "tick"), "");
    const tick = await lstat(join(probe, "tick"));
    if (Math.max(tick.mtimeMs, tick.ctimeMs) > since) return;
  }
}

/** A repository at `main` holding `src/a.py`, with worktrees named `names` beside it; physical paths, a list a test may add to. */
export async function repository(names = ["w1", "w2", "w3"]): Promise<{ main: string; worktrees: string[]; checkouts: string[] }> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-walks-")));
  directories.push(root);
  const main = join(root, "main");
  await mkdir(join(main, "src"), { recursive: true });
  await writeFile(join(main, "src", "a.py"), "old\n");
  git(main, "init", "--quiet");
  // The worktrees hold the blob's bytes as they are, whatever line breaks the host's Git writes.
  git(main, "config", "core.autocrlf", "false");
  git(main, "add", ".");
  git(main, "commit", "--quiet", "-m", "seed");
  const worktrees = names.map(name => join(root, name));
  for (const worktree of worktrees) git(main, "worktree", "add", "--quiet", "--detach", worktree);
  await awaitClockAfter(join(worktrees.at(-1) ?? main, "src", "a.py"));
  return { main, worktrees, checkouts: [main, ...worktrees] };
}

/** The innermost of `checkouts` that holds `absolute`, as the router names a file's checkout. */
export function innermost(checkouts: readonly string[], absolute: string): string | undefined {
  return checkouts.filter(checkout => absolute === checkout || absolute.startsWith(`${checkout}${sep}`)).sort((a, b) => b.length - a.length)[0];
}

export type Session = Awaited<ReturnType<typeof opened>>;

/** The file extensions the rules read, as a session's router holds them once it refreshes its rules. */
export interface Rules {
  readonly extensions: Set<string>;
}

/** What a test session's auditor answers beyond the defaults (`opened`). */
export interface SessionOptions {
  readonly rules?: Rules;
  readonly ignores?: (path: string) => boolean;
  /** Checkouts nested in the worktrees, each owning its files, which no session watches as a worktree. */
  readonly nested?: readonly string[];
  /** The observations the sessions of a folder keep for the next session there, as the runtime shares them. */
  readonly observations?: SourceObservationCache;
  /**
   * The checkouts the session works in as it opens, as the runtime registers them (`SessionCheckouts`): every one of
   * `checkouts` by default, as a session whose calls ran in each of them.
   */
  readonly works?: readonly string[];
  /** The agents a program declared wrote a file (`rerail provenance claim`), as the runtime reads them for the session. */
  readonly declaredWriters?: (path: string, stamp: number) => readonly AgentRef[];
  /** The session keeps the rules of the `.gitignore` files it reads, as a runtime that follows them does (`onIgnoreRulesChanged`). */
  readonly keepsIgnoreRules?: boolean;
}

/** What the sessions of one daemon share beside the walk of a repository's other worktrees, as the runtime hands them. */
export interface Daemon {
  /** The reader of each folder sessions start in (`RepositoryWorktreeWalks.readers`). */
  readonly readers: SessionReaders;
  /** The calls of every agent of the repository (`RepositoryWorktreeWalks.claimsOf`). */
  readonly claims: RepositoryClaims;
}

/** By the walks sessions share, what their daemon shares besides: sessions given one walks are one daemon's sessions. */
export const daemons = new WeakMap<WorktreeWalks, Daemon>();

export function daemonOf(walks: WorktreeWalks): Daemon {
  let daemon = daemons.get(walks);
  if (daemon === undefined) daemons.set(walks, (daemon = { readers: new CheckoutReaders(), claims: new RepositoryClaims() }));
  return daemon;
}

/**
 * A session opened in `folder`, watching the other `checkouts` it works in (read as they are at each walk) through
 * `walks`, as one daemon's session: it shares the readers and claims of every session given `walks`. With `rules`, it
 * reads only files of their extensions, as they were at its last refresh of its rules; else every file. Git ignores
 * each path `ignores` names, as the session names it.
 */
export async function opened(
  folder: string,
  checkouts: readonly string[],
  walks: WorktreeWalks,
  { rules, ignores, nested = [], observations, works = checkouts, declaredWriters, keepsIgnoreRules = false }: SessionOptions = {},
) {
  const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => ({
    revision: batch.revision, disposition: "continue" as const, violations: [], failures: [],
  }));
  let known = new Set(rules?.extensions);
  // As the router does: each path's checkout is the innermost that holds it, and every checkout may run rules.
  const checkoutOf = (path: string): string | undefined => innermost([...checkouts, ...nested], resolve(folder, path));
  const auditor: CodeRuleAuditor = {
    openWorkspace: async () => undefined,
    acceptsPath: path => rules === undefined || known.has(extname(path)),
    refreshCodeRules: () => {
      known = new Set(rules?.extensions);
    },
    auditGeneratedEdits,
    close: async () => undefined,
    sourceRoot: checkoutOf,
    workingCheckout: checkoutOf,
    ...(ignores === undefined ? {} : { ignoresPath: ignores }),
  };
  const registered = ownCheckouts();
  for (const checkout of works) registered.register(checkout);
  const bridge = new CodeRuleBridge(folder, auditor, {
    worktreeWalks: walks, checkouts: registered, ...daemonOf(walks), ...(observations === undefined ? {} : { observations }),
    ...(declaredWriters === undefined ? {} : { declaredWriters }),
    ...(keepsIgnoreRules ? { onIgnoreRulesChanged: () => undefined } : {}),
  });
  bridges.push(bridge);
  await bridge.openWorkspace(`session-${bridges.length}`);
  return { bridge, auditGeneratedEdits, auditor, checkouts: registered };
}

/** A session whose first turn, and the walk of the other worktrees after it, are done. */
export async function session(
  folder: string,
  checkouts: readonly string[],
  walks: WorktreeWalks,
  options: SessionOptions = {},
): Promise<Session> {
  const opening = await opened(folder, checkouts, walks, options);
  await turn(opening);
  return opening;
}

/** Whether `settling` resolves within `ms`. */
export async function within(settling: Promise<void>, ms: number): Promise<boolean> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<boolean>(wake => {
    timer = setTimeout(() => wake(false), ms);
  });
  try {
    return await Promise.race([settling.then(() => true), late]);
  } finally {
    clearTimeout(timer);
  }
}

export async function turn(...sessions: Session[]): Promise<void> {
  for (const { bridge } of sessions) {
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
  }
}

/**
 * The session's next audit of edits from here on, waited for itself rather than for a set time: a walk's delivery
 * comes when the walks' gap allows, which on a loaded runner is later than a fixed wait.
 */
export function nextAudit({ auditGeneratedEdits }: Session): Promise<void> {
  const delivered = Promise.withResolvers<void>();
  const audit = auditGeneratedEdits.getMockImplementation()!;
  auditGeneratedEdits.mockImplementation(async (sessionId, batch) => {
    delivered.resolve();
    return await audit(sessionId, batch);
  });
  return delivered.promise;
}

/** Every edit a session's auditor was given, with its mode, in order. */
export function audited({ auditGeneratedEdits }: Session): Array<[string[], string | undefined]> {
  return auditGeneratedEdits.mock.calls.map(([, batch]) => [
    batch.edits.map(edit => `${edit.deleted === true ? "deleted" : "written"} ${edit.path}`),
    batch.mode,
  ]);
}

/**
 * `audited`, with who each batch's changes are attributed to (`CodeRuleEditBatch.attributed`): `writer` or `tie`, as the
 * repository's claims decided; none for an audit attribution did not decide.
 */
export function attributed({ auditGeneratedEdits }: Session): Array<[string[], string | undefined, string | undefined]> {
  return auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits.map(edit => edit.path), batch.mode, batch.attributed?.attribution]);
}

/** Runs `run` as a shell call of `bridge`, in `cwd` where its host names one. */
export async function shell(bridge: CodeRuleBridge, id: string, run: () => unknown, cwd?: string): Promise<void> {
  await bridge.begin(id, effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, cwd);
  await run();
  await bridge.finish(id);
}

let commands = 0;

/**
 * Runs `run` inside a command of each of `sessions` running in `cwd`: what it writes in that folder's checkout is each
 * session's own, as the claims of each session's daemon decide.
 */
export async function commanded(sessions: readonly Session[], cwd: string, run: () => Promise<unknown>): Promise<void> {
  const id = `command-${++commands}`;
  for (const { bridge } of sessions) await bridge.begin(id, effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, cwd);
  await run();
  for (const { bridge } of sessions) await bridge.finish(id);
}

/** Holds the next listing of `folder` until `release` is called; `entered` resolves as the listing starts. */
export function holdListing(folder: string): { entered: Promise<void>; release: () => void } {
  const entered = Promise.withResolvers<void>();
  const released = Promise.withResolvers<void>();
  releases.push(released.resolve);
  counted.held.set(folder, async () => {
    entered.resolve();
    await released.promise;
  });
  return { entered: entered.promise, release: released.resolve };
}

/** Holds the next opening of `file` until `release` is called; `entered` resolves as the opening starts. */
export function holdOpening(file: string): { entered: Promise<void>; release: () => void } {
  const entered = Promise.withResolvers<void>();
  const released = Promise.withResolvers<void>();
  releases.push(released.resolve);
  counted.heldOpenings.set(file, async () => {
    entered.resolve();
    await released.promise;
  });
  return { entered: entered.promise, release: released.resolve };
}

/**
 * Options of a session that a program declares wrote every file under `root` (`rerail provenance claim`): each change
 * there is the session's own whenever it is made, with no call of the session's to run across it. The session is the
 * test's first, `session-1`.
 */
export function declaring(root: string): SessionOptions {
  return { declaredWriters: path => (path.startsWith(`${root}${sep}`) ? [{ sessionId: "session-1" }] : []) };
}

/** Every batch of edits a session's auditor was given, whole, with its mode. */
export function edits({ auditGeneratedEdits }: Session): unknown[] {
  return auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode]);
}

/** Each batch a session's auditor was given, as its paths and its mode in one line, in order. */
export function audits(session: Session): string[] {
  return audited(session).map(([paths, mode]) => `${paths.join()} ${mode ?? "none"}`);
}
