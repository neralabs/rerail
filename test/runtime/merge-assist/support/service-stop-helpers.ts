/**
 * Shared helpers for Merge Assist stop-in-flight tests (test/runtime/merge-assist/service-stop/).
 */
import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { access } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { eq } from "drizzle-orm";
import { expect, onTestFinished, vi } from "vitest";
import { mergeAssistState, type MergeAssistStatus, openRerailDatabase, recordCheckout, type RerailDatabase } from "../../../../src/engine/index.js";
import { createMergeAssistService, type GithubClient, type MergeAssistRuntime, type PullRequestSummary } from "../../../../src/runtime/index.js";
import { git } from "../../../support/merge-assist/git.js";
import { FakeGithub, type Workspace } from "../../../support/merge-assist/workspace.js";


/** How many branches the checkout's work conflicts with: a pass reads Git several times for each. */
export const PEERS = 12;

/**
 * `origin/peer-<n>` for each of {@link PEERS}, one commit each off `main`, committed now, adding `src/api/orders.ts`
 * as the checkout's own commit does, with other text: each conflicts with the checkout's work. Answers their tips.
 */
export function addPeers(ws: Workspace): string[] {
  return Array.from({ length: PEERS }, (_, index) => commitPeer(ws, index, `Orders, take ${index}`));
}

/**
 * Commits `origin/peer-<index>` anew off `main` with `subject`, its change to `file` as {@link addPeers} makes it to
 * `src/api/orders.ts`: by default the same conflict with another tip; in another file, no conflict. Answers the tip.
 */
export function commitPeer(ws: Workspace, index: number, subject: string, file = "src/api/orders.ts"): string {
  const now = Math.floor(Date.now() / 1000);
  const data = (text: string): string => `data ${Buffer.byteLength(text)}\n${text}\n`;
  const commit = [
    `commit refs/remotes/origin/peer-${index}`,
    `committer Jo Smith <jo@example.com> ${now} +0000`,
    `${data(subject)}from refs/heads/main^0`,
    `M 100644 inline ${file}`,
    data(`export const orders = () => client.get("/v${index + 2}/orders");\n`),
  ].join("\n");
  execFileSync("git", ["fast-import", "--quiet", "--force"], { cwd: ws.repo, input: commit, env: { ...process.env, GIT_CONFIG_NOSYSTEM: "1" } });
  return git(ws.repo, "rev-parse", `refs/remotes/origin/peer-${index}`);
}

/** Commits every peer anew changing a file of its own: a pass finds each conflict gone. */
export function peersElsewhere(ws: Workspace): void {
  for (let index = 0; index < PEERS; index += 1) commitPeer(ws, index, `Peer ${index}, elsewhere`, `src/peer-${index}.ts`);
}

/** Commits every peer anew with the change {@link addPeers} gave it: a pass finds each conflict again, the same one. */
export function peersBack(ws: Workspace): void {
  for (let index = 0; index < PEERS; index += 1) commitPeer(ws, index, `Orders, take ${index}, again`);
}

/**
 * Every peer's conflict stored by a scan, then `origin/peer-0` committed anew: a later pass finds the same conflicts,
 * which tell the hook nothing new, and stores peer-0's new tip. Answers that tip.
 */
export async function knownConflictsMoved(ws: Workspace): Promise<string> {
  addPeers(ws);
  const first = ws.service();
  await first.setEnabled(ws.repo, true);
  expect((await first.scan(ws.repo)).conflicts).toHaveLength(PEERS);
  return commitPeer(ws, 0, "Orders, take 0, again");
}

/** The tip of `origin/peer-0` the stored conflict with it names. */
export const peerTip = (conflicts: MergeAssistStatus["conflicts"]): string | undefined =>
  conflicts.find(conflict => conflict.theirs.ref === "origin/peer-0")?.theirs.sha;

/** An event the hook command heard, with its conflict. */
export interface Heard {
  readonly event: string;
  readonly id: string;
}

/** Sets a hook command on the repository that logs each event it hears; answers the events logged so far. */
export async function loggedHook(ws: Workspace): Promise<() => Heard[]> {
  const log = join(ws.folder, "hook.log");
  const script = "require(\"node:fs\").appendFileSync(process.argv[1], process.env.RERAIL_CONFLICT_EVENT + \" \" + process.env.RERAIL_CONFLICT_ID + \"\\n\")";
  await ws.service().updateSettings(ws.repo, { hook: { command: [process.execPath, "-e", script, log], timeoutSeconds: 10 } });
  return () => (existsSync(log) ? readFileSync(log, "utf8").split("\n").filter(line => line !== "") : []).map(line => {
    const [event = "", id = ""] = line.split(" ");
    return { event, id };
  });
}

/** The events the hook heard, each conflict's in the order it heard them, by conflict. */
export function byConflict(heard: readonly Heard[]): Map<string, string[]> {
  const events = new Map<string, string[]>();
  for (const { event, id } of heard) events.set(id, [...(events.get(id) ?? []), event]);
  return events;
}

/** An open pull request from `peer-<index>`, its head at `sha`. */
export function pullOf(sha: string, index: number): PullRequestSummary {
  return {
    number: index + 1, title: `Orders, take ${index}`, url: `https://github.com/acme/app/pull/${index + 1}`, headRefName: `peer-${index}`,
    headCommit: sha, baseRefName: "main", author: "jdoe", isDraft: false, updatedAt: "2026-11-18T00:00:00Z", crossRepository: false, headOwner: "acme",
  };
}

/** A process the code under test started, as its command line. */
export const commandLine = (args: readonly unknown[]): string => [args[0], ...(Array.isArray(args[1]) ? args[1] : [])].join(" ");

/** Whether a process started with these arguments is Git. */
export const isGit = (args: readonly unknown[]): boolean => /(?:^|[\\/])git(?:\.exe)?$/iu.test(String(args[0]));

/** Whether a process has not exited yet. */
export const running = (child: ChildProcess): boolean => child.exitCode === null && child.signalCode === null;

export const { spawn: actualSpawn } = await vi.importActual<typeof import("node:child_process")>("node:child_process");

/** setTimeout's longest delay: a wait for the stop that a pass ends long before, by its own work. */
export const UNREACHED_MS = 2 ** 31 - 1;

/**
 * Node waiting on a lock nothing releases: in place of a Git read, a process that ends only when it is ended, so the
 * pass waiting for that read still runs when the stop's wait is over, however fast the machine.
 */
export const HELD_READ = ["-e", "Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0)"];

/**
 * Where a test stops the service: as the work starts its first Git read whose arguments hold `at`, or when `trigger`
 * calls the stop it is handed, for a stop at something other than a Git read.
 */
export interface StopPoint {
  readonly at?: string;
  readonly trigger?: (stop: () => void) => void;
  /** What the stop is given to wait for the passes running. */
  readonly waitMs: number;
  /** Whether {@link HELD_READ} stands in for the read at `at`. */
  readonly held: boolean;
  /** Runs once the stop has resolved and the Git reads still running are counted, before the work is awaited. */
  readonly afterStop?: () => void;
}

/**
 * Runs `work` and stops `service` at `point`. Answers, once the stop and the work are over, the Git reads the work
 * started that still ran when the stop resolved, and those started once the stop ended the held read or resolved.
 */
export async function stopDuring(service: MergeAssistRuntime, work: () => Promise<unknown>, point: StopPoint): Promise<{ runningAtStop: string[]; startedAfter: string[] }> {
  const reads: Array<{ line: string; child: ChildProcess }> = [];
  const startedAfter: string[] = [];
  const stopping = Promise.withResolvers<{ stopped: Promise<void> }>();
  let state: "before" | "stopping" | "stopped" = "before";
  const stopped = (): void => {
    state = "stopped";
  };
  /** Starts the stop once the code that called this has set up what it is doing. */
  const beginStop = (): void => {
    state = "stopping";
    queueMicrotask(() => stopping.resolve({ stopped: service.stop(point.waitMs).then(stopped) }));
  };
  /** The read at `point`: {@link HELD_READ} in its place when `held`. */
  const stopAt = (args: Parameters<typeof spawn>): ChildProcess => {
    beginStop();
    const child = point.held ? actualSpawn(process.execPath, HELD_READ, { stdio: ["pipe", "pipe", "pipe"] }) : actualSpawn(...args);
    // Once the held read has ended, which the stop does at once and a read the stop missed only at its time limit, no
    // Git may start.
    if (point.held) child.once("exit", stopped);
    return child;
  };
  point.trigger?.(beginStop);
  vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
    const line = commandLine(args);
    const child = state === "before" && point.at !== undefined && line.includes(point.at) ? stopAt(args) : actualSpawn(...args);
    if (isGit(args)) {
      reads.push({ line, child });
      if (state === "stopped") startedAfter.push(line);
    }
    return child;
  });
  try {
    const done = work();
    await (await stopping.promise).stopped;
    const left = reads.filter(read => running(read.child));
    // A held read the stop left running would hold the work for ever: it ends here, once counted.
    for (const { child } of left) child.kill("SIGKILL");
    point.afterStop?.();
    await done;
    return { runningAtStop: left.map(({ line }) => line), startedAfter };
  } finally {
    vi.mocked(spawn).mockImplementation(actualSpawn);
  }
}

/**
 * A Merge Assist over a connection of its own to the workspace's database, and the closing of that connection, as a
 * runtime closes its database once its Merge Assist has stopped. Closed after the test at the latest.
 */
export function ownConnection(ws: Workspace, github: GithubClient): { service: MergeAssistRuntime; close: () => void; database: RerailDatabase } {
  const database = openRerailDatabase(ws.databasePath);
  let open = true;
  const close = (): void => {
    if (open) database.$client.close();
    open = false;
  };
  onTestFinished(close);
  return { service: createMergeAssistService({ database, github }), close, database };
}

/** The SQLite driver Rerail's database runs on, for another process to open the workspace's database with. */
const SQLITE_DRIVER = createRequire(import.meta.url).resolve("better-sqlite3");

/**
 * The longest {@link holdWriteLock}'s process holds the write lock: its bound, so a test that dies leaves no holder.
 * It is within the five seconds a Rerail connection waits for a lock, so a release that waits for the lock, which
 * holds the test's thread and with it any file the test would write, gets the lock once the bound is over.
 */
export const LOCK_HELD_MS = 2_000;

/**
 * A bound past the five seconds a Rerail connection waits for a lock: a {@link holdWriteLock} process given it outlasts
 * that wait unless it is released.
 */
export const LOCK_OUTLASTS_WAIT_MS = 8_000;

/**
 * A bound past a stop's default wait of two seconds and within the five seconds a Rerail connection waits for a lock:
 * a stop that waits for the lock held this long waits past its own wait, and gets the lock.
 */
export const LOCK_PAST_STOP_WAIT_MS = 4_500;

/** How a {@link holdWriteLock} process ends besides its release: its bound, and a process whose exit releases it. */
export interface LockHold {
  readonly boundMs?: number;
  /** A process whose exit gives the lock back, as the holder sees for itself, whatever the test's thread is doing. */
  readonly untilExitOf?: number;
}

/** A process holding a database's write lock ({@link holdWriteLock}). */
export interface LockHolder {
  readonly child: ChildProcess;
  /** Resolves once the process holds the lock. */
  readonly held: Promise<void>;
  /** Writes the file that tells the process to give the lock back; resolves once it has exited. */
  readonly release: () => Promise<void>;
}

/**
 * Another process holding the write lock of the database at `path` from its start. It gives the lock back when the
 * test writes a file in a folder of its own under `folder` ({@link LockHolder.release}), when it is ended, once the
 * process `hold.untilExitOf` names has exited (it asks every 10 ms), or once `hold.boundMs` ({@link LOCK_HELD_MS}
 * unless given) is over. It writes nothing on its standard output, so it can stand in for a Git read.
 */
export function holdWriteLock(path: string, folder: string, hold: LockHold = {}): LockHolder {
  const signals = join(folder, "write-lock");
  mkdirSync(signals, { recursive: true });
  const released = join(signals, "released");
  const script = [
    "const { existsSync, watch } = require(\"node:fs\");",
    "const [driver, path, folder, released, boundMs, untilExitOf] = process.argv.slice(1);",
    "const database = new (require(driver))(path);",
    "database.exec(\"BEGIN IMMEDIATE\");",
    "const end = () => { database.exec(\"ROLLBACK\"); database.close(); process.exit(0); };",
    "watch(folder, () => { if (existsSync(released)) end(); });",
    "if (existsSync(released)) end();",
    "setTimeout(end, Number(boundMs));",
    "const gone = pid => { try { process.kill(pid, 0); return false; } catch { return true; } };",
    "if (Number(untilExitOf) > 0) setInterval(() => { if (gone(Number(untilExitOf))) end(); }, 10);",
    "process.stderr.write(\"held\\n\");",
  ].join(" ");
  const args = [SQLITE_DRIVER, path, signals, released, String(hold.boundMs ?? LOCK_HELD_MS), String(hold.untilExitOf ?? 0)];
  const child = actualSpawn(process.execPath, ["-e", script, ...args], { stdio: ["pipe", "pipe", "pipe"] });
  const exited = new Promise<void>(done => child.once("exit", () => done()));
  // The workspace's folder goes after the test: Windows refuses to remove a database a process holds.
  onTestFinished(async () => {
    if (running(child)) child.kill("SIGKILL");
    await exited;
  });
  child.stdin.on("error", () => undefined);
  let said = "";
  const held = new Promise<void>((resolveHeld, failed) => {
    child.stderr.on("data", (chunk: Buffer) => {
      said += String(chunk);
      if (said.includes("held\n")) resolveHeld();
    });
    child.once("exit", code => failed(new Error(`The process holding the lock exited with ${String(code)} before it held it: ${said}`)));
  });
  return {
    child,
    held,
    release: async () => {
      if (running(child)) writeFileSync(released, "");
      await exited;
    },
  };
}

const { access: actualAccess } = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");

/**
 * Holds the first `access` call for `folder` as a drive that stopped answering would: it answers only once `release`
 * is called, and `onHeld` runs as it is held.
 */
export function holdAccessTo(folder: string, onHeld: () => void): { release: () => void } {
  const held = Promise.withResolvers<void>();
  const same = (path: string): boolean => resolve(path).toLowerCase() === resolve(folder).toLowerCase();
  let holding = false;
  vi.mocked(access).mockImplementation(async (path, mode) => {
    if (holding || !same(String(path))) return await actualAccess(path, mode);
    holding = true;
    onHeld();
    await held.promise;
    return await actualAccess(path, mode);
  });
  onTestFinished(() => {
    held.resolve();
    vi.mocked(access).mockImplementation(actualAccess);
  });
  return { release: () => held.resolve() };
}

/** `gh` whose listing of open pull requests answers only once `release` is called; `onHeld` runs as it is asked. */
export class HeldGithub extends FakeGithub {
  readonly #held = Promise.withResolvers<void>();
  onHeld: () => void = () => undefined;

  override async openPullRequests(): Promise<{ pulls: PullRequestSummary[]; truncated: boolean }> {
    this.onHeld();
    await this.#held.promise;
    return await super.openPullRequests();
  }

  release(): void {
    this.#held.resolve();
  }
}

/**
 * Merge Assist on, and every peer conflicting with the checkout's work, none stored yet: a pass finds each conflict new.
 * Answers the open pull requests from the peers.
 */
export async function conflictsNew(ws: Workspace): Promise<PullRequestSummary[]> {
  const pullRequests = addPeers(ws).map(pullOf);
  await ws.service().setEnabled(ws.repo, true);
  return pullRequests;
}

/**
 * Every peer's conflict stored by a scan, then each peer committed anew changing a file of its own: a pass finds every
 * conflict gone. Answers the open pull requests from the new tips.
 */
export async function conflictsGone(ws: Workspace): Promise<PullRequestSummary[]> {
  const first = ws.service({ github: new FakeGithub({ pullRequests: addPeers(ws).map(pullOf) }) });
  await first.setEnabled(ws.repo, true);
  expect((await first.scan(ws.repo)).conflicts).toHaveLength(PEERS);
  await first.settled();
  return Array.from({ length: PEERS }, (_, index) => pullOf(commitPeer(ws, index, `Peer ${index}, elsewhere`, `src/peer-${index}.ts`), index));
}

export const CHANGES = { new: conflictsNew, gone: conflictsGone };

/** Merge Assist on, and every peer's conflict stored by a scan. Answers the open pull requests and the conflicts' ids. */
export async function conflictsStored(ws: Workspace): Promise<{ pullRequests: PullRequestSummary[]; ids: string[] }> {
  const pullRequests = addPeers(ws).map(pullOf);
  const first = ws.service({ github: new FakeGithub({ pullRequests }) });
  await first.setEnabled(ws.repo, true);
  const ids = (await first.scan(ws.repo)).conflicts.map(conflict => conflict.id);
  expect(ids).toHaveLength(PEERS);
  await first.settled();
  return { pullRequests, ids };
}

/**
 * A session's scan of `checkout` in a new service, stopped as it is `at` a point: "gh", its listing of open pull
 * requests, which answers once the stop has begun; else its first Git read whose arguments hold `at`. The stop's wait
 * lasts until the scan ends. Answers the Git reads left running at the stop and started after it.
 */
export async function scanEndingWithinStop(ws: Workspace, at: string, pullRequests: PullRequestSummary[], checkout = ws.repo): Promise<{ runningAtStop: string[]; startedAfter: string[] }> {
  const github = new HeldGithub({ pullRequests });
  if (at !== "gh") github.release();
  const service = ws.service({ github });
  return await stopDuring(service, () => service.openSession(checkout, "claude-code", "session-1"), {
    ...(at === "gh" ? {} : { at }),
    trigger: stop => {
      if (at !== "gh") return;
      github.onHeld = () => {
        stop();
        queueMicrotask(() => github.release());
      };
    },
    waitMs: UNREACHED_MS,
    held: false,
  });
}

/** A detection after an edit in `checkout` in a new service, and its hook's handlers settled. */
export async function nextPass(ws: Workspace, pullRequests: PullRequestSummary[], checkout = ws.repo): Promise<void> {
  const next = ws.service({ github: new FakeGithub({ pullRequests }) });
  expect(await next.detectAfterEdit(checkout)).toBe(true);
  await next.settled();
}

/** The open conflicts of the checkout as a new service reads them. */
export async function openConflicts(ws: Workspace): Promise<number> {
  return (await stored(ws)).conflicts.filter(conflict => conflict.status === "open").length;
}

/**
 * A session's scan in a new service over `github`, waiting for its listing of open pull requests, and that service's
 * stop begun with a wait the scan ends within once `github` answers. Answers the service, the scan and the stop.
 */
export async function stopWhileScanWaits(ws: Workspace, github: HeldGithub): Promise<{ service: MergeAssistRuntime; scan: Promise<void>; stopped: Promise<void> }> {
  const asked = Promise.withResolvers<void>();
  github.onHeld = () => asked.resolve();
  const service = ws.service({ github });
  const scan = service.openSession(ws.repo, "claude-code", "session-1");
  await asked.promise;
  return { service, scan, stopped: service.stop(UNREACHED_MS) };
}

/** How many rows hold the kept conflict events of `checkout`: none once a change has taken them. */
export const keptRows = (ws: Workspace, checkout = ws.repo): number =>
  ws.database.select().from(mergeAssistState).where(eq(mergeAssistState.key, `unheard:${checkout}`)).all().length;

/** The checkout's kept conflict events as stored, each entry as it is. */
export function keptEntries(ws: Workspace): Array<{ event?: unknown; conflict?: unknown }> {
  const row = ws.database.select().from(mergeAssistState).where(eq(mergeAssistState.key, `unheard:${ws.repo}`)).get();
  return row === undefined ? [] : (JSON.parse(row.valueJson) as Array<{ event?: unknown; conflict?: unknown }>);
}

/**
 * Adds to the checkout's kept events one this build cannot read, an event of a kind it does not know, as a later
 * build might keep one; `alone`, in their place.
 */
export function keepUnreadable(ws: Workspace, alone = false): void {
  const kept = keptEntries(ws);
  const unreadable = { event: "reopened", conflict: kept[0]?.conflict };
  const valueJson = JSON.stringify(alone ? [unreadable] : [...kept, unreadable]);
  ws.database.update(mergeAssistState).set({ valueJson }).where(eq(mergeAssistState.key, `unheard:${ws.repo}`)).run();
}

/** `count` times `event`. */
export const times = (count: number, event: string): string[] => Array.from({ length: count }, () => event);

/** A checkout of the repository at `<folder>/<name>` on a new branch from `from`, recorded as a session start does. */
export function addCheckout(ws: Workspace, name: string, from: string): string {
  git(ws.repo, "worktree", "add", "-q", "-b", name, join(ws.folder, name), from);
  return recordCheckout(ws.database, join(ws.folder, name), "person").checkoutPath;
}

/** The checkout's last scan, scan mark and conflicts as a new service reads them. */
export async function stored(ws: Workspace): Promise<Pick<MergeAssistStatus, "lastScan" | "scanning" | "conflicts">> {
  const { lastScan, scanning, conflicts } = await ws.service().status(ws.repo);
  return { lastScan, scanning, conflicts };
}

