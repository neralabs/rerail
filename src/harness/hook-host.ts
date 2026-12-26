import { rmSync, statSync, writeFileSync } from "node:fs";
import { join, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import type { AdapterDelivery, AdapterEvent, AdapterSession, EventAnswerFacts, EventHandover, RerailHost } from "../engine/adapter-contract.js";
import { steers } from "../engine/catalog/rule-mode.js";
import { resolveSessionPaths } from "../runtime/session-paths.js";
import { readRepositoryState } from "../presentation/hook-presentation.js";
import {
  ADMISSION_CUT,
  engineLink,
  engineRequestBody,
  finishUnusedRequest,
  openHookRequest,
  type EngineLink,
  type EngineRuntimeConfiguration,
} from "../runtime/daemon/engine-link.js";
import { DATABASE_CORRUPT, eventErrorCode, RERAIL_EVENT_MAX_FRAME_BYTES } from "../runtime/event-protocol.js";
import { databaseFailure, DATABASE_RECOVERY_ADVICE } from "../engine/storage/damage/database-damage.js";
import { leaveUntaken, UntakenFolderFullError } from "../engine/storage/hook-records/untaken-events.js";
import { scrubValue } from "../engine/secret-scrub.js";
import { WITHHELD_OUTPUT, type Withheld } from "../engine/transcript-boundary.js";
import { defaultRerailDatabasePath, defaultRerailHome } from "../engine/storage/rerail-home.js";
import { ENTRY_POINTS, PACKAGE_ROOT } from "../engine/package-root.js";
import {
  autostartDaemon,
  autostartOff,
  AutostartOffError,
  autostartOffLine,
  daemonEngineEndpoint,
  daemonLeftEventUntaken,
  daemonUpgrading,
  engineEndpointAt,
  hookEventDaemon,
  runningDaemonEngineEndpoint,
  type DaemonState,
  type EngineEndpoint,
  type HookDaemon,
} from "../runtime/daemon-control.js";
import { HOOK_DAEMON_WAIT_MS, WAITED_START_FAILED_FILE, WAITED_START_RETRY_MS } from "../runtime/daemon/daemon-waits.js";
import { recordHookFailure, thrownReason } from "../engine/storage/hook-records/hook-failures.js";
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
import type * as HookFallback from "./hook-fallback.js";

export * from "./hook-adapter.js";

let fallbackModule: Promise<typeof HookFallback> | undefined;

/**
 * Like OMP's `builtReader`, assemble the specifier at run time so esbuild leaves the module out of the hook bundle.
 * Unlike OMP, hooks also run from source in tests, and a missing built module is an error rather than a signal to use the CLI.
 */
function hookModulePath(source: string, entryPoint: string): string {
  return fileURLToPath(import.meta.url).startsWith(`${join(PACKAGE_ROOT, "src")}${sep}`)
    ? source : pathToFileURL(join(PACKAGE_ROOT, entryPoint)).href;
}

function loadHookFallback(): Promise<typeof HookFallback> {
  return fallbackModule ??= (import(hookModulePath("./hook-fallback.js", ENTRY_POINTS.hookFallback)) as Promise<typeof HookFallback>).catch((error: unknown) => {
    // An update can briefly leave the built module missing. Let the next call try again.
    fallbackModule = undefined;
    throw error;
  });
}

type ReadLocalStart = (workspace: string, databasePath?: string) => boolean | Promise<boolean>;

async function readHookStart(workspace: string, databasePath?: string): Promise<boolean> {
  return (await loadHookFallback()).isRerailStarted(workspace, databasePath);
}

/**
 * What a session starting in `workspace` where Rerail is off tells the person (`offHereNote`). Like `offHereNote` it never
 * throws: where the module that holds the note does not load, the person is told nothing.
 */
export async function hookOffHereNote(host: RerailHost, workspace: string, databasePath?: string): Promise<string | undefined> {
  const fallback = await loadHookFallback().catch(() => undefined);
  return fallback?.offHereNote(host, workspace, databasePath);
}

/** A plain stop note for hosts that show it as a system message. Later hooks need not load the note reader. */
export async function hookOffHereOutput(
  host: RerailHost, workspace: string, databasePath: string | undefined, shouldAnnounce: () => boolean,
): Promise<HookOutput> {
  if (!shouldAnnounce()) return {};
  const note = await hookOffHereNote(host, workspace, databasePath);
  return note === undefined ? {} : { systemMessage: note };
}

/**
 * The check one-shot hooks make. A running daemon answers first, from its own environment and open
 * database; without one, the hook reads the database itself, which never starts a daemon. An
 * explicit database path (tests, embedded hosts) is always read directly, and so is the database while the daemon has
 * left an earlier hook's event untaken (`daemonLeftEventUntaken`): it is not reading, and the read would wait out its
 * limit for nothing. The event stream supplies its own reader, since its bundle already links the database.
 */
export async function hookRerailStarted(
  host: RerailHost, workspace: string, databasePath?: string, readStarted: ReadLocalStart = readHookStart,
): Promise<boolean> {
  if (databasePath === undefined && await daemonLeftEventUntaken() === undefined) {
    const answered = await readRepositoryState(workspace, host);
    if (answered !== null) return rerailRunsIn(answered);
  }
  return await readStarted(workspace, databasePath);
}

export interface HookOptions {
  /** The request whose headers already got the daemon's start answer. */
  link?: ReturnType<typeof engineLink>;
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
}

function usesHomeDaemon(options: HookOptions): boolean {
  return options.databasePath === undefined && options.embedder === undefined && namedEngineSocket(options) === undefined;
}

/** Older daemons and explicitly managed endpoints still need the separate presentation and health reads. */
async function checkHookStart(host: RerailHost, workspace: string, options: HookOptions, readStarted: ReadLocalStart) {
  if (!usesHomeDaemon(options)) {
    return await hookRerailStarted(host, workspace, options.databasePath, readStarted);
  }
  if (await daemonLeftEventUntaken() !== undefined || upgradingDaemon(options) !== undefined) return await readStarted(workspace);
  const state = await hookEventDaemon().catch(() => undefined);
  if (state === undefined) return await hookRerailStarted(host, workspace, undefined, readStarted);
  const request = await openHookRequest(state, workspace).catch(() => undefined);
  return request ?? await readStarted(workspace);
}

/**
 * Ask before the session lock, so parallel hooks wait for the daemon together. Some adapters consume pending files
 * even before their first event, and some produce no event at all. Close an unused request on every way out.
 */
export async function withHookStart<T>(
  host: RerailHost, workspace: string, options: HookOptions,
  run: (started: boolean, checked: HookOptions) => Promise<T>, readStarted: ReadLocalStart = readHookStart,
): Promise<T> {
  const start = await checkHookStart(host, workspace, options, readStarted);
  if (typeof start === "boolean") return await run(start, options);
  try {
    return await run(true, { ...options, link: engineLink(start.endpoint, start) });
  } finally {
    await finishUnusedRequest(start);
  }
}

/**
 * `options` with the daemon deadline `HOOK_DAEMON_WAIT_MS` from now. A host's hook takes it as the event arrives, so the
 * start check's read of the daemon (`hookRerailStarted`: up to 2 s, and on Windows up to 30 s more while every instance
 * of a busy engine pipe is taken) counts toward the one wait: a busy daemon held a hook 2 s for the start check and then
 * 12 s more for the endpoint lookup.
 */
export function withDaemonDeadline(options: HookOptions): HookOptions {
  const arrivedAt = Date.now();
  return { daemonDeadline: arrivedAt + HOOK_DAEMON_WAIT_MS, arrivedAt, ...options };
}

/**
 * No Rerail daemon could be reached: none answered and none could start, its socket refused the hook, or it closed the
 * request it had admitted (`ADMISSION_CUT`).
 */
export class DaemonUnreachableError extends Error {
  override readonly name = "DaemonUnreachableError";
}

/**
 * Socket errors that mean no daemon listens there, as against a daemon that answered with a failure, and the cut of an
 * admitted request, after which no daemon of the home listens until the one that cut it has closed.
 */
const NO_LISTENER = new Set(["ENOENT", "ECONNREFUSED", ADMISSION_CUT]);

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

export type SessionStartFailure = "autostart-off" | typeof DATABASE_CORRUPT;

/** The daemon sends its refusal over the socket. A local checkout read throws the original SQLite error. */
function sessionStartDamage(error: unknown): string | undefined {
  return error instanceof Error && eventErrorCode(error) === DATABASE_CORRUPT ? error.message : databaseFailure(error);
}

/**
 * Show recovery advice at session start for disabled autostart or a refusal due to database damage. Cursor also
 * needs the reason: a daemon that encountered damage can still check other events. Later hooks still throw.
 */
export function answerAutostartOff<Output>(error: unknown, startsSession: boolean, answer: (line: string, reason: SessionStartFailure) => Output): Output {
  if (!startsSession) throw error;
  const damage = sessionStartDamage(error);
  if (damage !== undefined) return answer(`${damage}. ${DATABASE_RECOVERY_ADVICE}`, DATABASE_CORRUPT);
  const line = error instanceof DaemonUnreachableError ? autostartOffLine(error.cause) : undefined;
  if (line === undefined) throw error;
  return answer(line, "autostart-off");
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
    if (!autostartTurnedOff(error)) recordHookFailure({ host, event, reason: thrownReason(error), session: sessionId });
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
  const hook: HookRun = {
    host, session, event, storageRoot, databasePath, handle,
    configuration: { storageRoot, databasePath, modelPath, workspaceRoot: workspace },
    arrivedAt: options.arrivedAt ?? Date.now(),
  };
  if (options.embedder !== undefined) return await runWithEmbedder(hook, options.embedder);
  if (options.link !== undefined) return await runWithDaemon(hook, options.link);
  // A daemon upgrading in its start answers nothing for minutes, so every hook, a session's start too, leaves its event
  // for it at once instead of waiting and losing it.
  const upgrading = upgradingDaemon(options);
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
export interface HookRun {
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
  return await daemonLeftEventUntaken();
}

/** The home's daemon upgrading the database in its start, if any; none when a socket is named outright. */
function upgradingDaemon(options: HookOptions): Pick<DaemonState, "pid"> | undefined {
  return namedEngineSocket(options) === undefined ? daemonUpgrading(defaultRerailHome()) : undefined;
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
  return lostEvent(daemon, hook);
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
  autostartDaemon();
  return await leaveForDaemon(hook, NO_DAEMON, "no-daemon");
}

/**
 * This event is lost, so say so where `rerail status` looks: the daemon is alive but neither answers nor reads its
 * untaken folder, or refuses the capability. It is left alone: a start would find it and refuse to replace it, after
 * costing a Rerail process and, on Windows, loading the native engine to launch it.
 */
function lostEvent(daemon: Exclude<HookDaemon, { status: "running" | "absent" }>, hook: HookRun): HookOutput {
  recordHookFailure({ host: hook.host, event: hook.event, reason: lostEventReason(daemon), session: hook.session.sessionId });
  return {};
}

async function runWithEmbedder(hook: HookRun, embedder: SemanticEmbedder): Promise<HookOutput> {
  const { session, storageRoot, databasePath } = hook;
  const target = hookModulePath("./hook-embedded.js", ENTRY_POINTS.hookEmbedded);
  const { runEmbeddedHook, recordOwnReceipt } = await import(target) as typeof import("./hook-embedded.js");
  return withSessionLock(storageRoot, hook.host, session.sessionId, async lock => {
    const output = await runEmbeddedHook(hook, embedder, lock);
    // The adapter that prepared the output also holds the receipt callback that the emitter will use.
    return bindSteerReceipt(output, (receiptId, ruleIds) => recordOwnReceipt(databasePath, { session, receiptId, ruleIds: [...ruleIds] }));
  });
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
    return bindSteerReceipt(output, async (receiptId, ruleIds) => {
      await (await loadHookFallback()).recordReceipt(link, configuration, databasePath, { session, receiptId, ruleIds: [...ruleIds] });
    });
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
  if (lost !== undefined) recordHookFailure({ host: hook.host, event: hook.event, reason: unleftReason(daemon, leftFor, lost), session: hook.session.sessionId });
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
  try {
    await leaveUntaken(defaultRerailHome(), daemon.pid, engineRequestBody(untakenForm(adapterEvent), hook.configuration), hook.arrivedAt);
    return undefined;
  } catch (error) {
    return whyNotLeft(error);
  }
}

/** Why an event could not be left: too large for one engine request, the folder at its bound, or the error itself. */
function whyNotLeft(error: unknown): string {
  if (error instanceof RangeError) return `the event is larger than the ${RERAIL_EVENT_MAX_FRAME_BYTES / (1024 * 1024)} MiB one event may hold`;
  if (error instanceof UntakenFolderFullError) return error.message;
  return `the event could not be left for it (${error instanceof Error ? error.message : String(error)})`;
}

/** What a tool's result keeps of its output in the untaken folder: none. */
const UNTAKEN_OUTPUT: Readonly<Withheld> = {
  ...WITHHELD_OUTPUT,
  reason: "the daemon was not reading when the tool's result came, and Rerail writes no tool output to disk before the daemon has seen the call",
};

/** `event` as the untaken folder keeps it: scrubbed of secrets (`scrubValue`), and a result without its output. */
function untakenForm(event: AdapterEvent): AdapterEvent {
  const scrubbed = scrubValue(event);
  return scrubbed.kind === "result" ? { ...scrubbed, output: UNTAKEN_OUTPUT } : scrubbed;
}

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
    const { daemonDeadline } = options;
    if (named !== undefined) return { status: "running", endpoint: await engineEndpointAt(named, daemonDeadline) };
    if (startsSession) return { status: "running", endpoint: await daemonEngineEndpoint(true, daemonDeadline) };
    const found = await runningDaemonEngineEndpoint(daemonDeadline);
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
