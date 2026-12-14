import { rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { AdapterDelivery, AdapterEvent, AdapterSession, EventAnswerFacts, EventHandover, RerailHost } from "../engine/adapter-contract.js";
import { steers } from "../engine/catalog/rule-mode.js";
import { resolveSessionPaths } from "../runtime/session-paths.js";
import { readHookRepositoryState } from "../presentation/hook-presentation.js";
import { engineLink, engineRequestBody, type EngineLink, type EngineRuntimeConfiguration } from "../runtime/daemon/engine-client.js";
import { RERAIL_EVENT_MAX_FRAME_BYTES, type SteerReceipt } from "../runtime/daemon/event-protocol-wire.js";
import { WITHHELD_OUTPUT, type Withheld } from "../engine/transcript-boundary.js";
import { defaultRerailDatabasePath, defaultRerailHome } from "../engine/storage/rerail-home.js";
import {
  autostartOff,
  AutostartOffError,
  autostartOffLine,
  createHookDaemonCache,
  hookDaemonLeftEventUntaken,
  hookDaemonUpgrading,
  hookEngineEndpointAt,
  hookRunningDaemonEndpoint,
  type DaemonState,
  type EngineEndpoint,
  type HookDaemonCache,
} from "../runtime/daemon/hook-daemon-state.js";
import type { HookDaemon } from "../runtime/daemon-control.js";
import { HOOK_DAEMON_WAIT_MS, WAITED_START_FAILED_FILE, WAITED_START_RETRY_MS } from "../runtime/daemon/daemon-waits.js";
import {
  bindSteerReceipt,
  pendingPath,
  sessionFilesMayExist,
  withSessionLock,
  type HookEventLoop,
  type HookHost,
  type HookOutput,
  type SessionLock,
} from "./hook-adapter.js";
import type { SemanticEmbedder } from "../engine/native/semantic-types.js";
import { rerailRunsIn } from "../engine/catalog/repository-model.js";

export * from "./hook-adapter.js";

/**
 * Records the receipt of a steer the hook's answer carried, once that answer is written, never holding the hook on
 * another connection's write lock longer than its own record did. While the lock is free the hook records it at once
 * (`RecordWriter.writeNow`), as before. While another connection holds it, the hook hands the receipt to the daemon
 * that answered the event, which keeps it until the lock is given back, and meanwhile tries the lock again as SQLite's
 * busy wait did (`RecordWriter.writeWhenFree`): the hook ends once the daemon takes the receipt, once a try records it,
 * or at the busy timeout. A daemon that does not take it (one from before receipts were handed over, one gone, one
 * whose record failed) leaves the tries to run, as the hook's own wait did; once they reach the busy timeout too, the
 * hook fails with why, as SQLite's busy error failed it before. One that read it and has not answered by then keeps it.
 */
async function recordReceipt(link: EngineLink, configuration: EngineRuntimeConfiguration, databasePath: string, receipt: SteerReceipt): Promise<void> {
  const { openFastReceiptWriter } = await import("../runtime/daemon/steer-receipt-fast.js");
  const fast = openFastReceiptWriter(databasePath, receipt);
  if (fast === undefined) {
    await recordReceiptSlow(link, configuration, databasePath, receipt);
    return;
  }
  const stop = new AbortController();
  let refused = false;
  let needsFallback = false;
  try {
    const first = fast.writeNow();
    if (first === "written") return;
    if (first === "fallback") {
      needsFallback = true;
    } else {
      const written = fast.writeWhenFree(stop.signal).then(outcome => {
        if (outcome === "fallback") needsFallback = true;
        return outcome !== "timeout";
      });
      const handed = link.handReceipt(receipt, configuration, stop.signal).then(taken => {
        refused = !taken;
        return taken || written;
      });
      if (!await Promise.race([written, handed]) && refused) {
        throw new Error("the steer's receipt was not recorded: another process held the database's write lock past the busy timeout, and the Rerail daemon did not take it");
      }
    }
  } finally {
    stop.abort();
    fast.close();
  }
  if (needsFallback) {
    await recordReceiptSlow(link, configuration, databasePath, receipt);
  }
}

async function recordReceiptSlow(link: EngineLink, configuration: EngineRuntimeConfiguration, databasePath: string, receipt: SteerReceipt): Promise<void> {
  const [{ steerReceiptWrite }, { openRecordWriter }] = await Promise.all([
    import("../runtime/session-store.js"),
    import("../engine/storage/record-writes.js"),
  ]);
  const write = steerReceiptWrite(databasePath, receipt);
  const writer = openRecordWriter(databasePath);
  const stop = new AbortController();
  let refused = false;
  try {
    if (writer.writeNow(write)) return;
    const written = writer.writeWhenFree(write, stop.signal);
    const handed = link.handReceipt(receipt, configuration, stop.signal).then(taken => {
      refused = !taken;
      return taken || written;
    });
    if (!await Promise.race([written, handed]) && refused) {
      throw new Error("the steer's receipt was not recorded: another process held the database's write lock past the busy timeout, and the Rerail daemon did not take it");
    }
  } finally {
    stop.abort();
    writer.close();
  }
}

/**
 * Records the receipt of a steer the answer of a hook that runs its own runtime (tests, embedded hosts) carried, once
 * that answer is written: through the record writer, whose use's close makes it, waiting for another connection's write
 * lock no longer than the busy timeout, as the hook's own record always did.
 */
async function recordOwnReceipt(databasePath: string, receipt: SteerReceipt): Promise<void> {
  const [{ steerReceiptWrite }, { openRecordWriter }] = await Promise.all([
    import("../runtime/session-store.js"),
    import("../engine/storage/record-writes.js"),
  ]);
  const writer = openRecordWriter(databasePath);
  try {
    writer.write(steerReceiptWrite(databasePath, receipt));
  } finally {
    writer.close();
  }
}

/**
 * The check one-shot hooks make. A running daemon answers first, from its own environment and open
 * database; without one, the hook reads the database itself, which never starts a daemon. An
 * explicit database path (tests, embedded hosts) is always read directly, and so is the database while the daemon has
 * left an earlier hook's event untaken (`daemonLeftEventUntaken`): it is not reading, and the read would wait out its
 * limit for nothing.
 */
export async function hookRerailStarted(
  host: RerailHost,
  workspace: string,
  databasePath?: string,
  cache?: HookDaemonCache,
): Promise<boolean> {
  if (databasePath === undefined && await hookDaemonLeftEventUntaken(cache) === undefined) {
    const answered = await readHookRepositoryState(workspace, host, cache);
    if (answered !== null) return rerailRunsIn(answered);
  }
  const { isRerailStarted } = await import("../runtime/repository-start.js");
  return isRerailStarted(workspace, databasePath);
}

export interface HookOptions {
  storageRoot?: string;
  modelPath?: string;
  databasePath?: string;
  kernelSocketPath?: string;
  /** Test seam: replaces the native model so hooks can run where the addon is absent. */
  embedder?: SemanticEmbedder;
  /**
   * Epoch ms at which the hook stops waiting for a busy daemon (`withDaemonDeadline`); without one it waits the 2 s probe
   * and 10 s more from the endpoint lookup on.
   */
  daemonDeadline?: number;
  /** Epoch ms the hook's event arrived (`withDaemonDeadline`): an event left untaken is ordered by it. */
  arrivedAt?: number;
  /**
   * The hook waits for a daemon as a session's start does, starting one where none runs, instead of answering at once
   * and losing its event: set by a hook on a machine where its coding agent sends no session start, a Cursor cloud
   * agent's VM (`isCursorCloud`), so the first hooks there do not lose their events while the daemon boots. It says
   * nothing of the session: what keys on `startsSession` (the line `answerAutostartOff` tells the person) keeps to the
   * hook that starts one.
   */
  waitsForDaemon?: boolean;
  /** Per-invocation daemon.json and untaken-folder check cache created by `withDaemonDeadline`. */
  daemonCache?: HookDaemonCache;
}

/**
 * `options` with the daemon deadline `HOOK_DAEMON_WAIT_MS` from now. A host's hook takes it as the event arrives, so the
 * start check's read of the daemon (`hookRerailStarted`: up to 2 s, and on Windows up to 30 s more while every instance
 * of a busy engine pipe is taken) counts toward the one wait: a busy daemon held a hook 2 s for the start check and then
 * 12 s more for the endpoint lookup.
 */
export function withDaemonDeadline(options: HookOptions): HookOptions {
  const arrivedAt = Date.now();
  return { daemonDeadline: arrivedAt + HOOK_DAEMON_WAIT_MS, arrivedAt, daemonCache: createHookDaemonCache(), ...options };
}

/** No Rerail daemon could be reached: none answered and none could start, or its socket refused the hook. */
export class DaemonUnreachableError extends Error {
  override readonly name = "DaemonUnreachableError";
}

/** Socket errors that mean no daemon listens there, as against a daemon that answered with a failure. */
const NO_LISTENER = new Set(["ENOENT", "ECONNREFUSED"]);

/** A send's failure as `DaemonUnreachableError` where nothing listens at the socket, a hook's or the event stream's. */
export function unreachable(error: unknown): unknown {
  const code = error instanceof Error && "code" in error ? error.code : undefined;
  return typeof code === "string" && NO_LISTENER.has(code)
    ? new DaemonUnreachableError(error instanceof Error ? error.message : String(error), { cause: error })
    : error;
}

/**
 * The hook, or an event of the event stream, found no daemon because `RERAIL_AUTOSTART=0` kept it from starting one.
 * That is what the person asked for, so it is not a failure; `rerail status` says the daemon is not running and why
 * (`daemonNotRunningMessage`), and so does the session's start (`answerAutostartOff`).
 */
export function autostartTurnedOff(error: unknown): boolean {
  return error instanceof DaemonUnreachableError && error.cause instanceof AutostartOffError;
}

/**
 * The session-start hook's answer when `RERAIL_AUTOSTART` kept it from reaching a daemon it may use: `answer` given the
 * line that says why (`autostartLine`), so the person learns as the session starts that nothing is recorded or checked
 * until such a daemon runs, and what to run. The answer rests on one lookup, and a daemon can come up later in the same
 * session (a start in flight, a restart at the heap ceiling, the person following the line) and record its later
 * events, so it says nothing of the rest of the session. A later hook can meet the same errors; that hook
 * (`startsSession` false), and any other failure, is rethrown, so it answers as any failed hook does.
 */
export function answerAutostartOff<Output>(error: unknown, startsSession: boolean, answer: (line: string) => Output): Output {
  const line = startsSession ? autostartLine(error) : undefined;
  if (line === undefined) throw error;
  return answer(line);
}

/**
 * What a session's start tells the person when `RERAIL_AUTOSTART` kept its hook from reaching a daemon it may use
 * (`autostartOffLine`: none runs, or one runs that the hook may neither use nor replace); undefined for any other failure.
 */
function autostartLine(error: unknown): string | undefined {
  return error instanceof DaemonUnreachableError ? autostartOffLine(error.cause) : undefined;
}

/**
 * Runs a normal package hook against the engine service, or an explicit local test runtime. Only the hook that starts
 * a session (`startsSession`), or one told to wait (`HookOptions.waitsForDaemon`), waits for a daemon to start; any
 * other hook that finds none running answers `{}` at once, so a daemon that is down never stalls a tool call or shows
 * as a hook error (design N11): it leaves its event in the home's untaken folder for the daemon it starts in the
 * background, which checks the event as it starts (`leaveForStart`). One whose daemon runs but left its whole bounded
 * wait unanswered leaves the event there too, for the daemon to check when it reads again, and so does every later
 * hook while that event is still there, without asking the daemon (`leaveForDaemon`). A daemon that cannot be reached
 * throws `DaemonUnreachableError`, so a coding agent without a footer can say so. Every failure, `event` named as the
 * coding agent names it, goes to the hook failure log (`hook-failures.ts`) with its session, which `rerail status` and
 * the session's status line read. Under `RERAIL_AUTOSTART=0` a hook that finds no daemon logs nothing, leaves nothing
 * and starts none, since the person runs it themselves; the session-start hook then throws, and its host answers with
 * the line that says so (`answerAutostartOff`). A hook that finds a daemon it may neither use nor replace logs the
 * event it lost, and a session's start says so too.
 */
async function logHookFailure(failure: { host: HookHost; event: string; reason: string; session?: string }): Promise<void> {
  const { recordHookFailure } = await import("../engine/storage/hook-records/hook-failures.js");
  recordHookFailure(failure);
}

async function logHookError(host: HookHost, event: string, error: unknown, session?: string): Promise<void> {
  const { recordHookFailure, thrownReason } = await import("../engine/storage/hook-records/hook-failures.js");
  recordHookFailure({ host, event, reason: thrownReason(error), ...(session === undefined ? {} : { session }) });
}

export async function runHostHook(
  host: HookHost,
  workspace: string,
  sessionId: string,
  startsSession: boolean,
  options: HookOptions,
  handle: (runtime: HookEventLoop, storageRoot: string, lock: SessionLock) => Promise<HookOutput>,
  event = "unknown",
): Promise<HookOutput> {
  try {
    return await runHostHookOnce(host, workspace, sessionId, startsSession, options, handle, event);
  } catch (error) {
    // The coding agent keeps a hook's stderr out of the session; the failure log is where `rerail status` finds it.
    if (!autostartTurnedOff(error)) await logHookError(host, event, error, sessionId);
    throw error;
  }
}

async function runHostHookOnce(
  host: HookHost,
  workspace: string,
  sessionId: string,
  startsSession: boolean,
  options: HookOptions,
  handle: (runtime: HookEventLoop, storageRoot: string, lock: SessionLock) => Promise<HookOutput>,
  event: string,
): Promise<HookOutput> {
  const { storageRoot, modelPath } = resolveSessionPaths(workspace, options);
  const databasePath = options.databasePath ?? defaultRerailDatabasePath();
  const session: AdapterSession = { host, sessionId, cwd: workspace };
  const { embedder } = options;
  if (embedder !== undefined) {
    return withSessionLock(storageRoot, host, sessionId, async lock => {
      const { RerailRuntime } = await import("../runtime/runtime.js");
      const runtime = new RerailRuntime({ storageRoot, databasePath, workspaceRoot: workspace, embedder });
      try {
        const output = await handle(runtime, storageRoot, lock);
        return bindSteerReceipt(output, (receiptId, ruleIds) => recordOwnReceipt(databasePath, { session, receiptId, ruleIds: [...ruleIds] }));
      } finally {
        await runtime.dispose();
      }
    });
  }
  const hook: HookRun = {
    host, session, event, storageRoot, databasePath, handle,
    configuration: { storageRoot, databasePath, modelPath, workspaceRoot: workspace },
    arrivedAt: options.arrivedAt ?? Date.now(),
  };
  // A daemon upgrading in its start answers nothing for minutes, so every hook, a session's start too, leaves its event
  // for it at once instead of waiting and losing it.
  const upgrading = await upgradingDaemon(options);
  if (upgrading !== undefined) return await leaveForDaemon(hook, upgrading, "upgrading");
  // A daemon that left an earlier hook's event untaken has not read since that hook waited its whole wait for it: this
  // hook leaves its event behind that one at once, and waits for nothing.
  const untaken = await untakenDaemon(options, startsSession);
  if (untaken !== undefined) return await leaveForDaemon(hook, untaken);
  // Found before the session's lock is taken: a session's hooks that arrive together (parallel tool calls, subagents)
  // wait out a busy daemon side by side. Under the lock, each hook would begin its wait only when the one before it
  // gave up. For the Windows pipe RERAIL_ENGINE_SOCKET names, this lookup is the check that the pipe is the home's
  // daemon (`engineEndpointAt`), so each event goes out on a check made before the wait for the lock, up to 30 s
  // (`LOCK_WAIT_MS`), and before its own connection's wait for a free instance of the pipe; docs/threat-model.md
  // states that time in full.
  return await answerWith(await hookDaemon(options, startsSession), hook);
}

/** What one hook run needs to hand its event on and answer its coding agent. */
interface HookRun {
  host: HookHost;
  session: AdapterSession;
  /** The hook's event as the coding agent names it, for the hook failure log. */
  event: string;
  storageRoot: string;
  databasePath: string;
  configuration: EngineRuntimeConfiguration;
  /** Epoch ms the event arrived ({@link HookOptions.arrivedAt}). */
  arrivedAt: number;
  handle: (runtime: HookEventLoop, storageRoot: string, lock: SessionLock) => Promise<HookOutput>;
}

/**
 * The daemon a hook leaves its event for without asking it (`daemonLeftEventUntaken`). A session's start still asks:
 * it is the hook that starts a daemon and tells the person when none runs. A socket named outright is asked as named.
 * A hook that waits for its daemon (`HookOptions.waitsForDaemon`) leaves its event too: an event left is not lost, as
 * the daemon checks it before any event sent to it after, and that daemon is known not to be reading, so asking it
 * would hold every tool call its whole wait for nothing.
 */
async function untakenDaemon(options: HookOptions, startsSession: boolean): Promise<DaemonState | undefined> {
  if (startsSession || namedEngineSocket(options) !== undefined) return undefined;
  return await hookDaemonLeftEventUntaken(options.daemonCache);
}

/** The home's daemon upgrading the database in its start, if any; none when a socket is named outright. */
async function upgradingDaemon(options: HookOptions): Promise<Pick<DaemonState, "pid"> | undefined> {
  return namedEngineSocket(options) === undefined ? await hookDaemonUpgrading(defaultRerailHome()) : undefined;
}

function namedEngineSocket(options: HookOptions): string | undefined {
  return options.kernelSocketPath ?? process.env.RERAIL_ENGINE_SOCKET;
}

/** The hook's answer once it has looked for its daemon: its event goes to the daemon, is left for it, or is lost. */
async function answerWith(daemon: HookDaemon, hook: HookRun): Promise<HookOutput> {
  if (daemon.status === "running") return await runWithDaemon(hook, engineLink(daemon.endpoint));
  // A daemon that runs but left the hook's whole wait unanswered takes the event when it reads again.
  if (daemon.status === "unresponsive" && daemon.state.untakenFolder !== undefined) return await leaveForDaemon(hook, daemon.state);
  if (daemon.status === "absent") return await leaveForStart(hook);
  return await lostEvent(daemon, hook);
}

/**
 * The pid an event is left for when no daemon runs: none has it, so no hook takes it for an event a running daemon left
 * untaken and skips asking that daemon (`daemonLeftEventUntaken`). The daemon that starts next takes it at its start,
 * as it takes every event the folder holds.
 */
const NO_DAEMON: Pick<DaemonState, "pid"> = { pid: 0 };

/**
 * No daemon runs (it crashed, or was stopped): one is started in the background, handed to a detached process so the
 * tool call never waits on it (design N11), and the event is left in the home's untaken folder for it, which checks it
 * as it starts, before any event sent to it after: the first event after `rerail daemon stop` is checked, not lost, and
 * what its check finds reaches the agent with the session's next answer. Under RERAIL_AUTOSTART=0 the person runs the
 * daemon themselves, so finding none is no failure: nothing is left, logged or started.
 */
async function leaveForStart(hook: HookRun): Promise<HookOutput> {
  if (autostartOff()) return {};
  const { autostartDaemon } = await import("../runtime/daemon-control.js");
  autostartDaemon();
  return await leaveForDaemon(hook, NO_DAEMON, "no-daemon");
}

/**
 * This event is lost, so say so where `rerail status` looks: the daemon is alive but neither answers nor reads its
 * untaken folder, or refuses the capability. It is left alone: a start would find it and refuse to replace it, after
 * costing a Rerail process and, on Windows, loading the native engine to launch it.
 */
async function lostEvent(daemon: Exclude<HookDaemon, { status: "running" | "absent" }>, hook: HookRun): Promise<HookOutput> {
  await logHookFailure({ host: hook.host, event: hook.event, reason: lostEventReason(daemon), session: hook.session.sessionId });
  return {};
}

/** Runs the hook with the daemon at `link` as its event loop. Only Cursor takes its session lock before handling it. */
async function runWithDaemon(hook: HookRun, link: EngineLink): Promise<HookOutput> {
  const { session, storageRoot, databasePath, configuration } = hook;
  return withSessionLock(storageRoot, hook.host, session.sessionId, async lock => {
    // The daemon orders a session's events itself, so the lock guards only the session's files: a hook lets go of it
    // while the daemon checks its event, unless it keeps it (`SessionLock.kept`), and the hooks of a session's parallel
    // subagents, which all carry the parent's session id, do not queue behind each other's checks until one gives up.
    // Each answer's facts are kept for the adapter, which then asks the daemon for none of them again.
    let facts: EventAnswerFacts = {};
    let hasSteer = false;
    let pending: string | undefined;
    const needsRouting = ({ deliveries }: Awaited<ReturnType<EngineLink["ingest"]>>): boolean => {
      // Some hooks ingest several events before routing all of their steers together.
      hasSteer ||= deliveries.some(delivery => steers(delivery.requested));
      return hasSteer || sessionFilesMayExist(lock, pending ??= pendingPath(storageRoot, hook.host, session.sessionId));
    };
    const ingest = (adapterEvent: AdapterEvent, handover?: EventHandover) =>
      lock.released(() => link.ingest(adapterEvent, configuration, handover?.written), needsRouting)
      .then(({ eventId: _eventId, deliveries, ...answered }) => {
        facts = { ...facts, ...answered };
        return deliveries;
      })
      .catch((error: unknown) => {
        throw unreachable(error);
      });
    const output = await hook.handle({ ingest, answerFacts: () => facts, sessionLock: lock }, storageRoot, lock);
    return bindSteerReceipt(output, (receiptId, ruleIds) => recordReceipt(link, configuration, databasePath, { session, receiptId, ruleIds: [...ruleIds] }));
  }, { lazy: hook.host !== "cursor" });
}

/**
 * Runs the hook's handler with an `ingest` that leaves each event in the home's untaken folder for the daemon `daemon`
 * names, which runs but does not read (`untaken-events.ts`), is upgrading the database, or is the one the hook starts
 * ({@link NO_DAEMON}), as `leftFor` says, and gives the coding agent the answer of a hook with nothing to deliver: the
 * handler writes the session's files then (`RerailEventLoop.untaken`) only under the lock it takes for those writes, so
 * the hook holds no session lock through its run, waits for another hook of its session only for those writes, and
 * loses no event to a lock it is not given. The daemon checks the event as it reads again, or as it starts, before any
 * event sent to it after, and what that check finds reaches the agent with the session's next answer.
 */
async function leaveForDaemon(hook: HookRun, daemon: Pick<DaemonState, "pid">, leftFor: LeftFor = "not-reading"): Promise<HookOutput> {
  const ingest = async (adapterEvent: AdapterEvent) => await leaveEvent(hook, daemon, adapterEvent, leftFor);
  return await hook.handle({ ingest, untaken: true }, hook.storageRoot, NO_LOCK);
}

/** Why a hook leaves its event: its daemon is not reading, is upgrading the database, or none runs and the hook starts one. */
type LeftFor = "not-reading" | "upgrading" | "no-daemon";

/**
 * The lock of a hook that leaves its event: it holds nothing, as such a hook writes its session's files only under the
 * lock it takes for those writes (`RerailEventLoop.untaken`).
 */
const NO_LOCK: SessionLock = {
  released: async work => await work(),
  kept: async work => await work(),
};

/**
 * Leaves `adapterEvent` for `daemon` as the daemon keeps what it records: its secrets scrubbed, and a tool's output
 * withheld, since the hook cannot tell whether the call named a secret-like path, whose output the daemon never writes
 * down. An event that cannot be left is lost, and the failure log says why.
 */
async function leaveEvent(hook: HookRun, daemon: Pick<DaemonState, "pid">, adapterEvent: AdapterEvent, leftFor: LeftFor): Promise<readonly AdapterDelivery[]> {
  const lost = await leftOrWhyNot(hook, daemon, adapterEvent);
  if (lost !== undefined) await logHookFailure({ host: hook.host, event: hook.event, reason: unleftReason(daemon, leftFor, lost), session: hook.session.sessionId });
  return [];
}

/** What the failure log says of an event that could not be left for `daemon`, and why (`lost`). */
function unleftReason(daemon: Pick<DaemonState, "pid">, leftFor: LeftFor, lost: string): string {
  if (leftFor === "upgrading") return `event lost: the daemon (pid ${daemon.pid}) is upgrading the database, and ${lost}`;
  if (leftFor === "no-daemon") return `no Rerail daemon was running, and ${lost}, so this event was not recorded`;
  return `the Rerail daemon (pid ${daemon.pid}) is running but not reading, and ${lost}, so this event was not recorded`;
}

/**
 * Leaves the event, or says why it could not: one an engine request cannot carry (`engineRequestBody` refuses it, as
 * the daemon would), a folder at its bound, or a write that failed. Said of the event itself, since a hook that leaves
 * its event behind an earlier one waited for nothing.
 */
async function leftOrWhyNot(hook: HookRun, daemon: Pick<DaemonState, "pid">, adapterEvent: AdapterEvent): Promise<string | undefined> {
  const [{ leaveUntaken, UntakenFolderFullError }, { scrubValue }] = await Promise.all([
    import("../engine/storage/hook-records/untaken-events.js"),
    import("../engine/secret-scrub.js"),
  ]);
  try {
    const scrubbed = scrubValue(adapterEvent);
    const untakenEvent = scrubbed.kind === "result" ? { ...scrubbed, output: UNTAKEN_OUTPUT } : scrubbed;
    await leaveUntaken(defaultRerailHome(), daemon.pid, engineRequestBody(untakenEvent, hook.configuration), hook.arrivedAt);
    return undefined;
  } catch (error) {
    if (error instanceof RangeError) return `the event is larger than the ${RERAIL_EVENT_MAX_FRAME_BYTES / (1024 * 1024)} MiB one event may hold`;
    if (error instanceof UntakenFolderFullError) return error.message;
    return `the event could not be left for it (${error instanceof Error ? error.message : String(error)})`;
  }
}

/** What a tool's result keeps of its output in the untaken folder: none. */
const UNTAKEN_OUTPUT: Readonly<Withheld> = {
  ...WITHHELD_OUTPUT,
  reason: "the daemon was not reading when the tool's result came, and Rerail writes no tool output to disk before the daemon has seen the call",
};

/**
 * The engine a hook sends its event to: the socket named outright, else the daemon's, or why no daemon takes it. A
 * session's start brings a daemon up and waits for it. So does a hook told to wait (`HookOptions.waitsForDaemon`) where
 * none runs, unless such a start failed within {@link WAITED_START_RETRY_MS}: a start is not cut at the hook's deadline
 * (`daemonEngineEndpoint`), so on a machine whose daemon fails to start every tool call would wait through one. Such a
 * hook then answers as a later hook does, losing its event and starting a daemon in the background. One that runs but
 * is busy past the wait is answered as any later hook's is, so its event is left untaken for it rather than failing the
 * hook as the start's refusal to replace a live daemon would. Under `RERAIL_AUTOSTART=0` such a hook finds no daemon
 * as any later hook does, which logs nothing and starts none.
 */
async function hookDaemon(options: HookOptions, startsSession: boolean): Promise<HookDaemon> {
  try {
    const named = namedEngineSocket(options);
    const { daemonDeadline, daemonCache } = options;
    if (named !== undefined) return { status: "running", endpoint: await hookEngineEndpointAt(named, daemonDeadline, daemonCache) };
    if (startsSession) {
      const { daemonEngineEndpoint } = await import("../runtime/daemon-control.js");
      return { status: "running", endpoint: await daemonEngineEndpoint(true, daemonDeadline) };
    }
    const found = await hookRunningDaemonEndpoint(daemonDeadline, daemonCache);
    if (options.waitsForDaemon !== true || found.status !== "absent" || autostartOff() || waitedStartFailedLately()) return found;
    return { status: "running", endpoint: await waitedStart(daemonDeadline) };
  } catch (error) {
    throw new DaemonUnreachableError(error instanceof Error ? error.message : String(error), { cause: error });
  }
}

function waitedStartFailedLately(): boolean {
  const failedAt = statSync(join(defaultRerailHome(), WAITED_START_FAILED_FILE), { throwIfNoEntry: false })?.mtimeMs;
  return failedAt !== undefined && Date.now() - failedAt < WAITED_START_RETRY_MS;
}

/** A waiting hook's start of the daemon, which records its failure for {@link waitedStartFailedLately}, and clears it. */
async function waitedStart(deadline: number | undefined): Promise<EngineEndpoint> {
  const failed = join(defaultRerailHome(), WAITED_START_FAILED_FILE);
  const { daemonEngineEndpoint } = await import("../runtime/daemon-control.js");
  let endpoint: EngineEndpoint;
  try {
    endpoint = await daemonEngineEndpoint(true, deadline);
  } catch (error) {
    // The start's own failure is what the hook reports; a home that cannot take this file only waits again next time.
    try {
      writeFileSync(failed, `${new Date().toISOString()}\n`);
    } catch {
      // Nothing to add to the start's failure.
    }
    throw error;
  }
  // The daemon answers: a mark that cannot be removed only skips the next minute's waits, never this hook's event.
  try {
    rmSync(failed, { force: true });
  } catch {
    // The mark lapses on its own (WAITED_START_RETRY_MS).
  }
  return endpoint;
}

/** What the hook failure log says of an event no daemon took, a hook's or the event stream's. */
export function lostEventReason(daemon: Exclude<HookDaemon, { status: "running" }>): string {
  const lost = "so this event was not recorded";
  if (daemon.status === "absent") return `no Rerail daemon answered, ${lost}`;
  if (daemon.status === "refused") return `the Rerail daemon (pid ${daemon.state.pid}) refused the access capability in daemon.json, ${lost}`;
  return `the Rerail daemon (pid ${daemon.state.pid}) is running but did not answer within ${HOOK_DAEMON_WAIT_MS / 1_000} s, ${lost}`;
}
