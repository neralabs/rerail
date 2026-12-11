/**
 * Shared fixtures, helpers and afterEach clean-up for the `CodeRuleBridge` tests (`test/engine/code-rule/bridge/`).
 */
import { execFileSync } from "node:child_process";
import { lstat, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join, relative, resolve, sep } from "node:path";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { afterEach, expect, vi } from "vitest";
import { ownCheckouts, type SessionCheckouts } from "../../../../../src/engine/code-rule/attribution/registrations.js";
import {
  CodeRuleBridge,
  ledgerPreimage,
  type Preimage,
} from "../../../../../src/engine/code-rule/code-rule-bridge.js";
import type { ClaimBasis } from "../../../../../src/engine/audit/audit.js";
import type { CodeRuleAuditor, CodeRuleEditBatch, CodeRuleResponse } from "../../../../../src/engine/code-rule/code-rule.js";
import type { ReportedPreimage } from "../../../../../src/engine/code-rule/tool-result/reported-preimage.js";
import { effectOf } from "../../../../support/engine/tool-effects.js";
import { removeFolder } from "../../../../support/platform/remove-folder.js";
import {
  asyncGitCalls,
  closedReads,
  discovery,
  headReads,
  heldTimes,
  listings,
  resetBridgeMocks,
} from "./bridge-mocks.js";

export interface DiscoveryGate {
  entered: Promise<void>;
  release(): void;
  started: boolean;
}

export const bridges: CodeRuleBridge[] = [];
export const releases: Array<() => void> = [];
export const passes: Array<Promise<unknown>> = [];
export const directories: string[] = [];

export function registerBridgeCleanup(): void {
  afterEach(async () => {
    // A test that timed out never reached its own `finally`: no Git hangs or fails in the tests after it, and no timer
    // stays held.
    vi.useRealTimers();
    releases.splice(0).forEach(release => release());
    resetBridgeMocks();
    await Promise.all(passes.splice(0));
    await Promise.all(bridges.splice(0).map(bridge => bridge.close()));
    await Promise.all(directories.splice(0).map(async path => await removeFolder(path)));
  });
}

export function holdDiscovery(kind: "reads" | "directories" | "opens", path: string): DiscoveryGate {
  const entered = Promise.withResolvers<void>();
  const released = Promise.withResolvers<void>();
  const gate = { entered: entered.promise, release: released.resolve, started: false };
  const queue = discovery[kind].get(path) ?? [];
  queue.push(async () => {
    gate.started = true;
    entered.resolve();
    await released.promise;
  });
  discovery[kind].set(path, queue);
  releases.push(gate.release);
  return gate;
}

/** Holds every listing asked again before it asks Git (`listings.held`) until `release`, which the clean-up calls too. */
export function holdListingsAgain(): { release(): void } {
  const held = Promise.withResolvers<void>();
  listings.held = held.promise;
  releases.push(held.resolve);
  return { release: held.resolve };
}

/**
 * Holds the next listing asked again that no earlier hold took before it asks Git (`listings.next`) until `release`,
 * which the clean-up calls too; `asked` resolves with its checkout.
 */
export function holdNextListingAgain(): { asked: Promise<string>; release(): void } {
  const asked = Promise.withResolvers<string>();
  const released = Promise.withResolvers<void>();
  listings.next.push({ asked: asked.resolve, released: released.promise });
  releases.push(released.resolve);
  return { asked: asked.promise, release: released.resolve };
}

/**
 * Runs `run` with every `setTimeout` held back, and drops those it started once it ends: a slot a listing asked again
 * took meanwhile is handed on only once its Git answers, never at the wait (`LISTING_AGAIN_WAIT_MS`), however slow the
 * machine. Nothing `run` waits for may need a timer.
 */
export async function withoutSlotWaits<T>(run: () => Promise<T>): Promise<T> {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  try {
    return await run();
  } finally {
    vi.useRealTimers();
  }
}

/** As in `code-rule-bridge.ts`: how many listings asked again hold a slot to ask Git at once, and for how long at most. */
export const LISTINGS_AGAIN_AT_ONCE = 4;
export const LISTING_AGAIN_WAIT_MS = 1_000;

/**
 * The most listings asked again that held a slot as another was asked for: asked before it, not answered yet, and asked
 * less than the wait before it (less 50 ms, the timers' leeway). A slot its listing handed on at the wait is not held.
 */
export function mostHoldingSlots(asked: typeof listings.asked): number {
  const holding = asked.map(({ asked: at }, index) => asked.slice(0, index)
    .filter(before => (before.answered === undefined || before.answered > at) && at - before.asked < LISTING_AGAIN_WAIT_MS - 50).length);
  return Math.max(0, ...holding);
}

/**
 * Makes every `lstat` of `path` report the times of `earlier`, an `lstat` of it taken before, until `release`, which the
 * clean-up calls too: Linux shows a file it truncates emptied before it gives the file its new times.
 */
export function holdTimes(path: string, earlier: { mtimeMs: number; ctimeMs: number; mtime: Date; ctime: Date }): { release(): void } {
  const { mtimeMs, ctimeMs, mtime, ctime } = earlier;
  heldTimes.set(path, { mtimeMs, ctimeMs, mtime, ctime });
  const release = () => { heldTimes.delete(path); };
  releases.push(release);
  return { release };
}

/** Resolves once the next file handle opened at `path` is closed: a read of the file has ended. */
export function readEnded(path: string): Promise<void> {
  const ended = Promise.withResolvers<void>();
  closedReads.set(path, [...(closedReads.get(path) ?? []), ended.resolve]);
  return ended.promise;
}

/** Resolves once `promise` has, or after `ms` whatever it does. */
export async function atMost(promise: Promise<unknown>, ms: number): Promise<void> {
  let timer: NodeJS.Timeout | undefined;
  await Promise.race([promise, new Promise(resolve => { timer = setTimeout(resolve, ms); })]);
  clearTimeout(timer);
}

export function createBridge(...args: ConstructorParameters<typeof CodeRuleBridge>): CodeRuleBridge {
  const bridge = new CodeRuleBridge(...args);
  bridges.push(bridge);
  return bridge;
}

/** Starts a checkpoint that blocks on `gate`; `pass` resolves once the gate is released and the walk is idle. */
export async function requestDiscovery(
  bridge: CodeRuleBridge,
  gate: DiscoveryGate,
  checkpoint: "turn" | "final" = "turn",
): Promise<{ pass: Promise<CodeRuleResponse> }> {
  const pass = bridge.checkpoint(checkpoint);
  passes.push(pass.catch(() => undefined));
  await gate.entered;
  expect(gate.started).toBe(true);
  return { pass };
}

export async function settled<T>(promise: Promise<T>): Promise<boolean> {
  return await Promise.race([promise.then(() => true, () => true), new Promise<boolean>(resolve => setImmediate(() => resolve(false)))]);
}

export async function workspace(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-policy-bridge-"));
  directories.push(root);
  await mkdir(join(root, "src"));
  return await realpath(root);
}

/**
 * Linux stamps files from a per-tick clock, so files written just before a session open can share its tick.
 * Waits until the filesystem clock has passed every stamp under `paths` so later writes are unambiguous.
 */
export async function awaitClockAfter(...paths: string[]): Promise<void> {
  const stamps = await Promise.all(paths.map(async path => { const info = await lstat(path); return Math.max(info.mtimeMs, info.ctimeMs); }));
  const since = Math.max(...stamps);
  const probe = await mkdtemp(join(tmpdir(), "rerail-policy-clock-"));
  directories.push(probe);
  for (;;) {
    await writeFile(join(probe, "tick"), "");
    const info = await lstat(join(probe, "tick"));
    if (Math.max(info.mtimeMs, info.ctimeMs) > since) return;
  }
}

setFlagsFromString("--expose-gc");
const gc = runInNewContext("gc") as () => void;

/** Heap bytes in use once full collections have run and their sweeping has finished. */
export async function heapInUse(): Promise<number> {
  for (let pass = 0; pass < 3; pass += 1) {
    gc();
    await new Promise(resolve => setTimeout(resolve, 10));
  }
  return process.memoryUsage().heapUsed;
}

export function auditor(auditGeneratedEdits: CodeRuleAuditor["auditGeneratedEdits"]): CodeRuleAuditor {
  return { openWorkspace: vi.fn(async () => undefined), acceptsPath: () => true, auditGeneratedEdits, close: vi.fn(async () => undefined) };
}

export function response(batch: CodeRuleEditBatch) {
  return { revision: batch.revision, disposition: "continue" as const, violations: [], failures: [] };
}

/**
 * How an audit of `sessionId`'s own change is attributed: to it alone, as the writer (`CodeRuleEditBatch.attributed`),
 * with the evidence it had: its call `toolCallId`, which captured the change itself (`tool-call`) or, for a command's
 * write a walk found, ran in the checkout the session works in (`in-checkout`).
 */
export function writtenBy(sessionId: string, toolCallId: string, basis: ClaimBasis = "tool-call"): CodeRuleEditBatch["attributed"] {
  return { attribution: "writer", claimants: [{ sessionId, basis, toolCallId }], source: "agent" };
}

/**
 * The 8.3 short name Windows gave the file or folder `name` in `folder`, or undefined when the volume makes none:
 * `cmd`'s `%~snxI` then gives the long name back.
 */
export function windowsShortName(folder: string, name: string): string | undefined {
  const short = execFileSync("cmd", ["/d", "/c", `for %I in (${name}) do @echo %~snxI`], { cwd: folder, encoding: "utf8" }).trim();
  return short === "" || short.toLowerCase() === name.toLowerCase() ? undefined : short;
}

/** Each captured preimage as the session ledger records it (`ledgerPreimage`). */
export function ledgerForms(captured: Readonly<Record<string, Preimage>>): Record<string, Preimage> {
  return Object.fromEntries(Object.entries(captured).map(([path, preimage]) => [path, ledgerPreimage(preimage)]));
}

/** A tool result's one report of what the file held before, as a result event carries it, or none. */
export function reportsOf(reported: ReportedPreimage | undefined): readonly ReportedPreimage[] | undefined {
  return reported === undefined ? undefined : [reported];
}

export function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

/** Whether a Git process reads a checkout's `HEAD` (`gitHead`). */
export function readsHead(args: readonly string[]): boolean {
  return args.includes("--verify") && args.includes("HEAD");
}

/** Whether a Git process lists the tips of a checkout's branches (`gitBranchTips`). */
export function listsBranches(args: readonly string[]): boolean {
  return args.includes("for-each-ref") && args.includes("--format=%(objectname)");
}

/**
 * Has a command at work meanwhile run `acts` in turn as the next walk asks Git about its changes: each just before a Git
 * process `at` names, once the walk's Git verdicts have read `HEAD` (the walk reads it as it starts, then its verdicts
 * read it again). Those reads are counted as they end (`headReads`), since a read answered from Git's own files starts
 * no Git process. Returns the acts not run yet, which a case expects none of once its walk is done: a file the command
 * left staged and uncommitted is audited as well, so the case would pass with no commit made while Git was read.
 */
export function whileVerdictsRead(at: (args: readonly string[]) => boolean, ...acts: Array<() => void>): ReadonlyArray<() => void> {
  const heads = headReads.count;
  asyncGitCalls.before = args => {
    if (!readsHead(args) && headReads.count - heads >= 2 && at(args)) acts.shift()?.();
  };
  return acts;
}

/** `path` relative to `root` as the bridge names a file, with `/` between its parts on every platform. */
export function repositoryPath(root: string, path: string): string {
  return relative(root, path).split(sep).join("/");
}

/** Makes `root` a repository whose one commit holds every file in it. */
export function commitAll(root: string): void {
  git(root, "init", "--quiet");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
}

/**
 * A session folder that is a repository holding `count - 1` nested ones, each with `src/x.py` changed since its commit;
 * `sourceRoot` names the checkout of a path, as a bridge's option.
 */
export async function changedCheckouts(count: number) {
  const root = await workspace();
  const checkouts = [root, ...Array.from({ length: count - 1 }, (_, at) => join(root, `n${at}`))];
  for (const checkout of checkouts) {
    await mkdir(join(checkout, "src"), { recursive: true });
    await writeFile(join(checkout, "src", "x.py"), "committed\n");
    commitAll(checkout);
    await writeFile(join(checkout, "src", "x.py"), "uncommitted\n");
  }
  const changed = checkouts.map(checkout => join(checkout, "src", "x.py"));
  await awaitClockAfter(...changed);
  const nested = checkouts.slice(1);
  const sourceRoot = (path: string) => nested.find(checkout => resolve(root, path).startsWith(`${checkout}${sep}`)) ?? root;
  return { root, checkouts, changed, sourceRoot };
}

/** The shell edits of `changed` (from `uncommitted` to `uncommitted` and `mine`) as audited from what the walk first saw. */
export function firstSightEdits(root: string, changed: readonly string[]) {
  return changed.map(path => ({ path: repositoryPath(root, path), language: "python", previousText: "uncommitted\n", generatedText: "uncommitted\nmine\n" }))
    .sort((left, right) => left.path.localeCompare(right.path));
}

/** A repository on `main`, with a branch `other` ahead of it: it changes `src/a.py`, adds `src/new.py` and removes `src/gone.py`. */
export async function twoBranches(): Promise<string> {
  const root = await workspace();
  await writeFile(join(root, "src", "a.py"), "old\n");
  await writeFile(join(root, "src", "gone.py"), "gone\n");
  git(root, "init", "--quiet", "--initial-branch=main");
  // Git writes the files as committed, LF, whatever the machine sets: Git for Windows sets core.autocrlf=true for every
  // repository. The describe block on core.autocrlf sets it for its own repositories.
  git(root, "config", "core.autocrlf", "false");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  git(root, "switch", "--quiet", "-c", "other");
  await writeFile(join(root, "src", "a.py"), "old\nviolation\n");
  await writeFile(join(root, "src", "new.py"), "violation\n");
  await rm(join(root, "src", "gone.py"));
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "other");
  git(root, "switch", "--quiet", "main");
  await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "gone.py"));
  return root;
}

/**
 * A bridge opened on `root` with its baseline taken, and its auditor's calls. `checkouts` are the checkouts the session
 * works in, whose walk it takes part in.
 */
export async function opened(root: string, extra: Partial<CodeRuleAuditor> = {}, { worktreeWalkGapMs = 0, checkouts }: { worktreeWalkGapMs?: number; checkouts?: SessionCheckouts } = {}) {
  const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
  const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), ...extra }, { worktreeWalkGapMs, ...(checkouts === undefined ? {} : { checkouts }) });
  await bridge.openWorkspace("session-1");
  await bridge.checkpoint("turn");
  await bridge.settleWorktreeWalk();
  return { bridge, auditGeneratedEdits };
}

/** The batches an auditor mock was given (`opened`'s `auditGeneratedEdits`). */
type AuditCalls = { readonly mock: { readonly calls: ReadonlyArray<readonly [string, CodeRuleEditBatch]> } };

/** Whether `batch` is the audit of a change no agent made: Git's, or another writer's, recorded once, in Log (#1617). */
function noAgents(batch: CodeRuleEditBatch): boolean {
  return batch.attributed?.attribution === "unattributed";
}

/** The edits of each batch an agent's change made, in order: every batch but those no agent made (`noAgents`). */
export function agentEdits(audits: AuditCalls): CodeRuleEditBatch["edits"][] {
  return audits.mock.calls.filter(([, batch]) => !noAgents(batch)).map(([, batch]) => batch.edits);
}

/** The batches of the changes no agent made (Git's among them), each its one audit in Log, in order. */
export function unattributedBatches(audits: AuditCalls): CodeRuleEditBatch[] {
  return audits.mock.calls.filter(([, batch]) => noAgents(batch)).map(([, batch]) => batch);
}

/** Runs `run` as a shell tool call of `bridge`, in `cwd` where its host names one, and what the call's finish answered. */
export async function shell(bridge: CodeRuleBridge, run: () => void | Promise<void>, cwd?: string): Promise<readonly CodeRuleResponse[]> {
  await bridge.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, cwd);
  await run();
  return await bridge.finish("shell-1");
}

/**
 * Runs `run` as a shell call, in `cwd` where given, then lets the walk of the other worktrees, which the call does not
 * wait for, find it.
 */
export async function shellInWorktree(bridge: CodeRuleBridge, run: () => void | Promise<void>, cwd?: string): Promise<void> {
  await shell(bridge, run, cwd);
  await bridge.settleWorktreeWalk();
  await bridge.checkpoint("turn");
  await bridge.settleWorktreeWalk();
}

/**
 * Adds a line to `src/a.py` in `worktree` from a shell call that runs there, and returns the edits of it `batches`
 * gained, each with its preimage: the session's own change, measured from what its walks last read of the file.
 */
export async function writtenThere(bridge: CodeRuleBridge, worktree: string, batches: () => readonly CodeRuleEditBatch[]) {
  const file = join(worktree, "src", "a.py");
  const before = batches().length;
  const text = await readFile(file, "utf8");
  await shellInWorktree(bridge, () => writeFile(file, `${text}later\n`), worktree);
  return batches().slice(before).flatMap(batch => batch.edits).map(edit => [basename(edit.path), edit.previousText ?? edit.previousReadError]);
}

/**
 * How many times `run` read a checkout's `HEAD` (`readGitHead`, which asks Git only when its files cannot answer), and
 * how many Git processes it started to list a checkout's unmerged entries.
 */
export async function gitReads(run: () => Promise<unknown>): Promise<{ heads: number; entries: number }> {
  asyncGitCalls.args.length = 0;
  const before = headReads.count;
  await run();
  const named = (name: string) => asyncGitCalls.args.filter(args => args.includes(name)).length;
  return { heads: headReads.count - before, entries: named("--unmerged") };
}

/**
 * Makes `repository` one on `ours`, which changed `src/gone.py`; `other` removed it, so merging `other` stops on a
 * modify/delete conflict that changes no file. With `both`, each branch also changed `src/both.py` in its own place, and
 * that merge writes it.
 */
export async function modifyDeleteBranches(repository: string, both: boolean): Promise<void> {
  await mkdir(join(repository, "src"), { recursive: true });
  await writeFile(join(repository, "src", "gone.py"), "gone\n");
  await writeFile(join(repository, "src", "both.py"), "1\n2\n3\n4\n5\n6\n7\n");
  git(repository, "init", "--quiet", "--initial-branch=main");
  git(repository, "add", ".");
  git(repository, "commit", "--quiet", "-m", "seed");
  git(repository, "switch", "--quiet", "-c", "other");
  await rm(join(repository, "src", "gone.py"));
  if (both) await writeFile(join(repository, "src", "both.py"), "theirs\n2\n3\n4\n5\n6\n7\n");
  git(repository, "commit", "--quiet", "-am", "other");
  git(repository, "switch", "--quiet", "-c", "ours", "main");
  await writeFile(join(repository, "src", "gone.py"), "gone\nours\n");
  if (both) await writeFile(join(repository, "src", "both.py"), "1\n2\n3\n4\n5\n6\nours\n");
  git(repository, "commit", "--quiet", "-am", "ours");
}

/**
 * A repository with a checkout in `lib` that owns its files: a repository of its own (`modifyDeleteBranches`), or with
 * `linked` a worktree of one elsewhere, whose `.git` is a file.
 */
export async function nestedCheckout({ both = false, linked = false } = {}) {
  const root = await workspace();
  await writeFile(join(root, "src", "a.py"), "old\n");
  commitAll(root);
  const nested = join(root, "lib");
  const repository = linked ? await workspace() : nested;
  await modifyDeleteBranches(repository, both);
  if (linked) {
    git(repository, "switch", "--quiet", "main");
    git(repository, "worktree", "add", "--quiet", nested, "ours");
  }
  await awaitClockAfter(join(nested, "src", "gone.py"), join(nested, "src", "both.py"));
  const extra: Partial<CodeRuleAuditor> = { sourceRoot: path => resolve(root, path).startsWith(`${nested}${sep}`) ? nested : root };
  return { root, nested, extra };
}

/**
 * An auditor's checkouts of the repository at `root`: each of `roots` (physical; a case may change them), and `root`
 * itself, owns the files below it (`sourceRoot`, the deepest one) and may run rules (`workingCheckout`); a path outside
 * all of them is in no checkout, though `root` owns it.
 */
export function checkoutsAt(root: string, roots: readonly string[]): Required<Pick<CodeRuleAuditor, "sourceRoot" | "workingCheckout">> {
  const holding = (path: string): string | undefined => roots.filter(known => resolve(root, path).startsWith(`${known}${sep}`))
    .sort((left, right) => right.length - left.length)[0];
  return {
    sourceRoot: path => holding(path) ?? root,
    workingCheckout: path => holding(path) ?? (resolve(root, path).startsWith(`${root}${sep}`) ? root : undefined),
  };
}

/** A session's checkouts (the bridge's `checkouts`) with each of `worktrees` registered, as the session's calls there register it. */
export function workingIn(...worktrees: readonly string[]): SessionCheckouts {
  const checkouts = ownCheckouts();
  for (const worktree of worktrees) checkouts.register(worktree);
  return checkouts;
}

/**
 * `root` (from `twoBranches`) with a worktree of `branch`, an auditor that owns its files and lets it run rules while
 * `roots` holds it (`checkoutsAt`), and the session's checkouts with it registered, as a session working there has them.
 */
export async function withWorktree(root: string, place: string, branch = "other") {
  git(root, "worktree", "add", "--quiet", place, branch);
  const worktree = await realpath(place);
  const roots = [worktree];
  return { worktree, roots, extra: checkoutsAt(root, roots), checkouts: workingIn(worktree) };
}

/**
 * Starts the walk of the other worktrees that `bridge`'s last boundary asked for and waits until `gate` holds it. That
 * walk waits out its gap, as long as the session's last walk took: a machine that stood still in that walk holds this
 * one as long again, past a case's time limit. A settle starts it at once (`settleWorktreeWalk`). `settled` is that
 * settle, which ends once the walk is released and each walk asked for meanwhile is taken.
 */
export async function worktreeWalkHeld(bridge: CodeRuleBridge, gate: DiscoveryGate): Promise<{ settled: Promise<void> }> {
  const settled = bridge.settleWorktreeWalk();
  await gate.entered;
  return { settled };
}

/**
 * Puts a worktree of `third` at `worktree` in place of the one there, as `git worktree remove` then `git worktree add`
 * do, and writes `src/a.py` in it.
 */
export async function addedAgain(root: string, worktree: string): Promise<void> {
  git(root, "worktree", "remove", "--force", worktree);
  git(root, "worktree", "add", "--quiet", worktree, "third");
  await writeFile(join(worktree, "src", "a.py"), "old\nmine\n");
}

/** The edits of `batches` in `worktree`, each as its file's name and why its preimage is missing. */
export function recordedIn(root: string, worktree: string, batches: readonly CodeRuleEditBatch[]): string[][] {
  const prefix = `${repositoryPath(root, worktree)}/`;
  return batches.flatMap(batch => batch.edits).filter(edit => edit.path.startsWith(prefix))
    .map(edit => [basename(edit.path), edit.previousReadError ?? "none"]);
}
