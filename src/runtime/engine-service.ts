import { existsSync } from "node:fs";
import { lstat, mkdir, unlink } from "node:fs/promises";
import { Agent, request, Server, type ClientRequest, type IncomingMessage, type ServerResponse } from "node:http";
import { connect, type Socket } from "node:net";
import { dirname, resolve as resolvePath } from "node:path";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { z } from "zod/v4";
import type { AdapterDelivery, AdapterEvent, EventAnswerFacts, HeldSession } from "../engine/adapter-contract.js";
import { SqliteAuditControlStore } from "../engine/audit/audit-control.js";
import { forgetFreedOwnerLocks, holdOwnerLock, someOwnerLockFreed } from "../engine/audit/owner-lock.js";
import {
  AdapterEventSchema,
  decodeEngineRefusal,
  decodeRerailEventResult,
  encodeEngineRefusal,
  encodeRerailEventResult,
  EVENT_ANSWER_HEADER,
  EVENT_ANSWER_WITH_FACTS,
  EVENT_ANSWER_WITH_UNACCEPTED_NOTE,
  RERAIL_EVENT_MAX_FRAME_BYTES,
  type RerailEventErrorCode,
  type RerailEventSuccessFrame,
  SteerReceiptSchema,
  type SteerReceipt,
} from "./event-protocol.js";
import { defaultRerailDatabasePath, failWhileWriteLocked, openRerailDatabase, type RerailDatabase } from "../engine/storage/database.js";
import { isBusy } from "../engine/storage/sqlite-wal.js";
import { waitForWriteLock } from "../engine/storage/write-lock-wait.js";
import { onRecordWriteFailed, openRecordWriter, type RecordWriter } from "../engine/storage/record-writes.js";
import { DAEMON_ACCESS_HEADER, ENGINE_ANSWER_WAIT_MS, sameSecret, type EngineEndpoint } from "./daemon-control.js";
import { DatabaseDamage } from "./daemon/database-damage.js";
import { ENGINE_CHALLENGE_HEADER, ENGINE_PROOF_PATH, engineHoldsCapability, engineProof, isEngineChallenge } from "./daemon/engine-proof.js";
import { isNamedPipe } from "./daemon/engine-pipe.js";
import { KeptRuntimes } from "./memory/kept-runtimes.js";
import { memoryRoom } from "./memory/memory-room.js";
import { checkoutStatus } from "./repository-start.js";
import { nativeTreeWatch, type TreeWatch } from "../engine/code-rule/tree-watch.js";
import { RepositoryWorktreeWalks } from "../engine/code-rule/worktree-walks.js";
import { NO_UNTAKEN_EVENTS, untakenEventTaker, type UntakenEventTaker, type UntakenPass } from "../engine/storage/hook-records/untaken-events.js";
import { GitIgnoreMatchers } from "../engine/native/git-ignore-matchers.js";
import { askGitWithoutBlocking, gitAsksEnded } from "../engine/native/git-access.js";
import {
  endSuspendedSessions, failQueuedScans, type IngestOptions, RerailRuntime, type RerailRuntimeOptions, type SessionSuspension, type SuspendedSessions,
} from "./runtime.js";
import { type EventWaits, HookEventTiming, waitingFor } from "./daemon/hook-event-timing.js";
import { SessionLanes } from "./session-lanes.js";
import { keepReceipt, keptReceipts, steerReceiptWrite } from "./session-store.js";

export interface EngineService {
  /** Where it listens: the socket path it was given, or its `pipeFallback` when another process held that pipe. */
  readonly socketPath: string;
  /**
   * Stops taking connections, answers every request whose body has arrived (running each one's event, queued ones too),
   * then closes the runtimes. A request that stalls before it has all arrived is cut off ({@link cutStalledRequests}).
   */
  close(): Promise<void>;
  ingest(
    event: AdapterEvent,
    configuration?: EngineRuntimeConfiguration,
  ): Promise<readonly AdapterDelivery[]>;
  /**
   * The taker of the events hooks left in the home `untakenEvents` names while its daemon did not read
   * (`untaken-events.ts`); one that takes nothing without it. Each event it takes is checked as one sent to `ingest`,
   * recorded at the time its hook met it. No one waits for its answer, so it takes none of what the session holds for
   * its agent: its own findings and the steers they raise wait for the session's next event, whose answer carries them
   * (`IngestOptions.signal`). `ingest` waits for it to begin every such check first, so none is checked after an event
   * sent later.
   */
  readonly untaken: UntakenEventTaker;
  /** Whether SQLite reported corruption in this service's own database since it started. */
  databaseDamageObserved(): boolean;
  /** How many runtimes are open: one per checkout some live session uses, and those kept for their checkout's next session. */
  openRuntimes(): number;
  /**
   * Closes every runtime no session uses, however recently its last session left, and settles once each has closed and
   * one collection after them has run: the heap watch asks it before it restarts the daemon at its ceiling.
   */
  closeUnusedRuntimes(): Promise<void>;
  /**
   * Suspends every session that has sent no event for the idle limit and owes its agent nothing, and every one quiet for
   * a day whatever it owes (`RerailRuntime.closeIdleSession`), ends each suspended one that can no longer open again
   * (its folder removed, or Rerail stopped in its checkout), then, once a daemon on the same records that held its
   * owner lock has ended, what it left open (`endAbandonedSessions`); and beside that, not behind it, closes each runtime
   * no session has used for 15 minutes while the daemon is short of room, or once its checkout was removed
   * (`KeptRuntimes.sweep`); and beside those, takes the events hooks left while it did not read (`untaken.taken`). The
   * service also does this every minute.
   */
  closeIdleSessions(): Promise<void>;
  /**
   * Opens again the session the idle close suspended, so a scan just queued for it runs now, as it would have while the
   * session was open; nothing for a session that is not suspended. Never rejects: it reports its own failure, fails the
   * scans that waited for the open with why, and the service's close waits for it.
   */
  resumeSession(sessionId: string): Promise<void>;
}

/**
 * How long a session may send no event before the engine service suspends it: frees what it holds in memory, as its end
 * would. Its end is not certain to arrive: a coding agent that is killed sends none, and Claude Code gives its SessionEnd
 * hook 1.5 s, which a hook on a busy Windows machine outlasts. A session whose end was lost kept its state (its own copy
 * of its checkout's source walk, its conversation history, its evaluator) until the daemon stopped. A quiet session's
 * agent may as well still be open (a person away, a long think), so a suspended session stays open in the database and
 * keeps its owner claim until its daemon stops, the next daemon starts after one that died (`endAbandonedSessions`), or
 * a sweep finds its folder removed or Rerail stopped in its checkout (`endUnopenableSessions`): it reads as live, a scan
 * asked for it opens it again to run (`resumeSession`), and its next event opens it again from
 * its ledger, where its source walks stood (`RerailRuntime.closeIdleSession`). A session waiting on a tool call, holding
 * a steer or a finding for its agent, or running a check stays as it is for up to a day (`OWING_SESSION_IDLE_MS`). A
 * reopened session's first edit or command waits for its rules to open again (`RULES_OPEN_WAIT_MS` in runtime.ts),
 * so that edit is still steered at its own result.
 */
export const IDLE_SESSION_MS = 30 * 60_000;
/**
 * How long a session that still owes its agent something (a tool call's result, a steer, a held finding, a check, a
 * scan) may send no event before the engine service suspends it anyway. An agent killed while its session owed it
 * something, as Claude Code closed at a permission prompt is, sends no end and no result: without a bound its session
 * kept its source walk, its evaluator and its checkout's runtime until the daemon stopped. The bound is a day, not
 * `IDLE_SESSION_MS`, because an agent waiting on a person at a permission prompt can be left for hours while they are
 * away, and the session its next event opened again would hold the agent's next edit or command while its rules compile
 * again (`RULES_OPEN_WAIT_MS` in runtime.ts), or check its edit a turn later in a host that does not wait. Past the
 * bound, the steers and findings the session holds wait in its ledger for its next event, and the edit of the call it
 * waited on is checked once its rules are open again (`#takeOwed`, `#checkWhenOpen` in runtime.ts).
 */
const OWING_SESSION_IDLE_MS = 24 * 60 * 60_000;
/** How often the engine service looks for idle sessions. */
const IDLE_SWEEP_MS = 60_000;
const ConfigurationSchema = z
  .object({
    storageRoot: z.string().min(1),
    modelPath: z.string().min(1),
    /** Absent selects the engine service's own database. */
    databasePath: z.string().min(1).optional(),
    workspaceRoot: z.string().min(1).optional(),
  })
  .strict();
export type EngineRuntimeConfiguration = z.infer<typeof ConfigurationSchema>;
const RequestSchema = z
  .object({
    event: AdapterEventSchema,
    configuration: ConfigurationSchema.optional(),
  })
  .strict();

/** One event as a hook hands it to the engine service, with the configuration of the runtime that takes it. */
export interface EngineRequest {
  event: AdapterEvent;
  configuration: EngineRuntimeConfiguration | undefined;
}

/** `value`, read from a request's body or an untaken event's file, as a request the engine service takes; throws when it is not one. */
export function parseEngineRequest(value: unknown): EngineRequest {
  const { event, configuration } = RequestSchema.parse(value);
  return { event, configuration };
}

/** The body that hands `event` to the engine service: over its socket, or left untaken in the home (`untaken-events.ts`). */
export function engineRequestBody(event: AdapterEvent, configuration?: EngineRuntimeConfiguration): string {
  const body = JSON.stringify(RequestSchema.parse({ event, configuration }));
  if (Buffer.byteLength(body) > RERAIL_EVENT_MAX_FRAME_BYTES) throw new RangeError("Kernel event exceeds frame limit");
  return body;
}


/** Why `directory` cannot hold the engine socket, and what the person can do about it. */
interface DirectoryRefusal {
  problem: string;
  remedy: string;
}

/**
 * Makes `directory` (mode 0700, with any missing parents) and answers why it is refused, or undefined when it is this
 * user's alone: a real directory, not a link, owned by `uid`, with no group or other permission bits. Windows has no
 * POSIX owner or mode to check (`uid` undefined).
 */
async function privateDirectoryRefusal(directory: string, uid: number | undefined): Promise<DirectoryRefusal | undefined> {
  try {
    await mkdir(directory, { recursive: true, mode: 0o700 });
  } catch (error) {
    // Something that is not a directory already holds the name; `lstat` below says what and whose.
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") {
      return { problem: `could not be made (${(error as Error).message})`, remedy: `Check that this user may create ${directory}.` };
    }
  }
  if (uid === undefined) return undefined;
  const info = await lstat(directory);
  const problem = !info.isDirectory() ? "is a link or not a directory"
    : info.uid !== uid ? `is owned by uid ${info.uid}, not ${uid}`
      : (info.mode & 0o077) !== 0 ? `has mode ${(info.mode & 0o777).toString(8)}, not 700`
        : undefined;
  if (problem === undefined) return undefined;
  // In a shared temp directory (sticky bit) only its owner or an administrator can remove what another user made.
  const remedy = info.uid !== uid
    ? `Another user (uid ${info.uid}) created it; they or an administrator must remove ${directory}.`
    : `Remove ${directory} and Rerail makes it again, for this user alone.`;
  return { problem, remedy };
}

/**
 * Makes `directory` (mode 0700, with any missing parents) and refuses it unless it is this user's alone: a real
 * directory, not a link, owned by `uid`, with no group or other permission bits. The socket inside then takes no
 * permission change after `listen`: nobody else can reach, replace or pre-create it. A directory another user made
 * first at a predictable path in a shared temp directory is refused rather than used. Windows has no POSIX owner or
 * mode to check (`uid` undefined).
 */
export async function preparePrivateDirectory(directory: string, uid: number | undefined = process.getuid?.()): Promise<void> {
  const refusal = await privateDirectoryRefusal(directory, uid);
  if (refusal !== undefined) {
    throw new Error(`Rerail will not put its engine socket in ${directory}: it ${refusal.problem}. The socket needs a directory only this user can open (mode 700). ${refusal.remedy}`);
  }
}

const UNIX_SOCKET_PATH_LIMITS: Partial<Record<NodeJS.Platform, number>> = { linux: 107, android: 107 };

function socketRefusalHeading(tooLong: number, candidates: number, limit: number): string {
  if (tooLong > 0 && tooLong === candidates) {
    return `Rerail's engine socket paths are too long. Use a shorter TMPDIR or RERAIL_HOME (the path limit is ${limit} bytes):`;
  }
  return "Rerail found nowhere to put its engine socket, which needs a directory only this user can open (mode 700):";
}

/**
 * The first of `candidates` that can carry the engine socket: a Windows named pipe as it is, a Unix socket path that
 * fits `sun_path` and whose directory `preparePrivateDirectory` accepts (and has made). Anyone can make a directory at a
 * predictable temp path before this user does; a later candidate keeps Rerail working instead of every hook failing
 * open. When none can, the error names each one refused, why, and what to do.
 */
export async function chooseEngineSocketPath(
  candidates: readonly string[],
  uid: number | undefined = process.getuid?.(),
  platform: NodeJS.Platform = process.platform,
): Promise<string> {
  const refused: string[] = [];
  let tooLong = 0;
  // The longest Unix socket path in bytes, the terminating NUL aside: `sun_path` holds 108 on Linux, 104 on macOS and
  // the BSDs. A longer path fails to bind, or on some systems binds a truncated name no client finds.
  const limit = UNIX_SOCKET_PATH_LIMITS[platform] ?? 103;
  for (const candidate of candidates) {
    if (isNamedPipe(candidate)) return candidate;
    const bytes = Buffer.byteLength(candidate);
    if (bytes > limit) {
      tooLong++;
      refused.push(`${candidate} is ${bytes} bytes, longer than the ${limit} a socket path may be here. Pointing RERAIL_HOME (or TMPDIR) at a shorter folder shortens it.`);
      continue;
    }
    const directory = dirname(candidate);
    const refusal = await privateDirectoryRefusal(directory, uid);
    if (refusal === undefined) return candidate;
    refused.push(`${directory}: it ${refusal.problem}. ${refusal.remedy}`);
  }
  throw new Error(`${socketRefusalHeading(tooLong, candidates.length, limit)}\n${refused.map(line => `- ${line}`).join("\n")}`);
}

type EngineServiceOptions = Omit<RerailRuntimeOptions, "workspaceRoot"> & {
  socketPath: string;
  workspaceRoot?: string;
  /**
   * The capability every request must carry as `x-rerail-access`: the daemon's own. A request decides where its
   * runtime writes (`storageRoot`, `databasePath`), and the daemon runs outside any coding agent's sandbox, so a
   * process that can connect to the socket but cannot read the Rerail home must not be able to use it. Only a
   * standalone service (tests, benchmarks) omits it.
   */
  accessToken?: string;
  /**
   * The capabilities this home's earlier daemon starts recorded (each start mints its own): a daemon of this home still
   * holding the engine pipe proves itself with its own, so a start never runs beside it (`listenBesideHeldPipe`). Used
   * only to check a proof; never sent, nor accepted from any request.
   */
  earlierAccessTokens?: readonly string[];
  /**
   * A pipe name to listen on instead when `socketPath`, a Windows named pipe, is held by a process that cannot prove it
   * is this home's engine service (`engineHoldsCapability`). Any local user can create a pipe of any name, and
   * `socketPath` is derived from the database path, which anyone can work out, so without one a pipe made first stops
   * every daemon start. Clients find the pipe through the state file, never by computing it. A socket path the caller
   * named outright gets none.
   */
  pipeFallback?: () => string;
  /** Defaults to `IDLE_SESSION_MS`; tests pass their own. */
  idleSessionMs?: number;
  /**
   * The clock idle sessions are measured by, `Date.now` by default; the runtimes no session uses are measured by it too
   * when it is given, else by the monotonic clock, as their timers were, so a wall clock set forward closes none sooner.
   */
  now?: () => number;
  /**
   * What the answer to `event` tells a hook that asks (`EVENT_ANSWER_HEADER`) beside `deliveries`, from what the runtime
   * that took the event holds of its session (`held`, asked only when needed; undefined where no runtime holds it): the
   * daemon's, which adds its dashboard's origin. Undefined where it cannot say; the hook then asks over HTTP. A
   * standalone service (tests, benchmarks) has none. Synchronous, from facts already held, so the answer waits for no read.
   */
  answerFacts?: (event: AdapterEvent, deliveries: readonly AdapterDelivery[], held: () => HeldSession | undefined) => EventAnswerFacts | undefined;
  /**
   * Whether the daemon needs the room the runtimes no session uses take (`memoryRoom` in memory-room.ts, by default):
   * asked at each minute's sweep while one has been kept 15 minutes (`KeptRuntimes`).
   */
  needsRoom?: () => boolean;
  /**
   * The Rerail home whose untaken events the service checks (`EngineService.untaken`), and who hears of each pass over
   * them once its checks end; none taken without it.
   */
  untakenEvents?: { home: string; lateChecked: (pass: UntakenPass) => void };
};

/** How the facts of an answer are read from the runtime that took its event, in the session's lane right after it. */
type AnswerFactsReader = (runtime: RerailRuntime, deliveries: readonly AdapterDelivery[]) => EventAnswerFacts | undefined;

/**
 * How the answer to `event` reads its facts, for a hook that says it reads them (`EVENT_ANSWER_WITH_FACTS` or later),
 * since an older hook refuses an answer that carries them; undefined for another hook, or a service without them.
 */
function answerFactsReader(incoming: IncomingMessage, event: AdapterEvent, options: EngineServiceOptions): AnswerFactsReader | undefined {
  const version = Number(incoming.headers[EVENT_ANSWER_HEADER]);
  const { answerFacts } = options;
  if (!Number.isInteger(version) || version < EVENT_ANSWER_WITH_FACTS || answerFacts === undefined) return undefined;
  return (runtime, deliveries) => {
    const facts = answerFacts(event, deliveries, () => runtime.heldSession(event));
    // A hook older than the note of a checkout no person accepted refuses it: it gets the note of one not set up.
    if (version >= EVENT_ANSWER_WITH_UNACCEPTED_NOTE || facts?.sessionNote?.setUp !== false) return facts;
    return { ...facts, sessionNote: { setUp: false } };
  };
}

/**
 * What `read` says beside an event's deliveries, or nothing where it throws: a fact the daemon cannot tell never costs
 * the event its answer, and the hook reads it after the answer as from a daemon older than these facts.
 */
function guardedFacts(read: () => EventAnswerFacts | undefined): EventAnswerFacts | undefined {
  try {
    return read();
  } catch {
    return undefined;
  }
}

/**
 * What the caller that sent an event reads of its answer: `signal` aborts once it stops waiting for it (a hook's request,
 * `hookRequestSignal`; none for a caller that always reads the answer), `readFacts` reads the facts of the answer
 * for a caller that reads them, and `answer` writes the answer in the session's lane (`routeEngineEvent`).
 */
interface EventCaller {
  readonly signal?: AbortSignal | undefined;
  readonly readFacts?: AnswerFactsReader | undefined;
  /** When the event's hook met it (epoch ms), for an event a hook left while the daemon did not read (`untakenTaker`). */
  readonly observedAt?: number | undefined;
  readonly answer?: HookAnswer | undefined;
  /** Where the event's work notes what it waits for: a hook's event, in a service that writes timing lines (`answerEvent`). */
  readonly waits?: EventWaits | undefined;
}

/** An event's deliveries, and the facts of its answer where its caller reads them. */
interface RoutedEvent {
  readonly deliveries: readonly AdapterDelivery[];
  readonly facts: EventAnswerFacts | undefined;
}

/**
 * Writes an event's answer to the hook that sent it and says whether it reaches a hook that still waits for it
 * (`answered`). The service writes it in the session's lane, so what an answer its write already showed undelivered took
 * is the session's again before its next event runs.
 */
type HookAnswer = (routed: RoutedEvent) => AnswerFate;

/**
 * What became of an answer: `refused` when the write itself showed it reached no client that still waited (its
 * connection closed or ended before it, or the write failed); else `heard` resolves once the connection shows it:
 * true once the answer was all handed to it, false when it closed first.
 */
interface AnswerFate {
  readonly refused: boolean;
  readonly heard: Promise<boolean>;
}

interface EngineRoutingState {
  runtimes: Map<string, RerailRuntime>;
  runtimeKeysBySession: Map<string, Set<string>>;
  runtimeKeysByConfiguration: Map<string, string>;
  /** When each open session last sent an event, by its lane (`laneOf`). */
  lastEventAt: Map<string, number>;
  lanes: SessionLanes;
  pending: Set<Promise<readonly AdapterDelivery[]>>;
  /** The runtimes no session uses, kept open for their checkout's next session (`KeptRuntimes`). */
  kept: KeptRuntimes;
  /** What each open runtime was made with, by its key: a suspended session's runtime is made again from it. */
  runtimeOptions: Map<string, RerailRuntimeOptions>;
  /** The sessions the idle close suspended, by session id, until a runtime opens one again or the service closes. */
  suspended: Map<string, SuspendedEntry>;
  /** The wait of each suspended session whose open for a scan met another process's write lock (`retryResume`). */
  resumeRetries: Map<string, AbortController>;
  /** The service's use of each database's record writer, by path, for receipts no open runtime takes (`receiptWriter`). */
  receiptWriters: Map<string, RecordWriter>;
  /**
   * The lock the service holds for its life beside its own database (`holdOwnerLock`), which the owner rows of its
   * runtimes over that database name (`ownerLockFor`); none where it could take none.
   */
  ownerLockId: string | undefined;
  /** The service's own database: the one its start and its idle sweeps end a dead daemon's sessions in. */
  databasePath: string;
  /** Damage seen by requests, the settings timer and waiting writes. */
  damage: DatabaseDamage;
  /**
   * The walk of each repository's other worktrees, shared by the sessions of every runtime: hooks name the session's
   * folder, so sessions in different worktrees of one repository run in different runtimes, and each walking every
   * worktree for itself held every file of every worktree once per session.
   */
  worktreeWalks: RepositoryWorktreeWalks;
  /** Git's ignore rules of each checkout, one matcher shared by the sessions of every runtime (`GitIgnoreMatchers`). */
  gitIgnoreMatchers: GitIgnoreMatchers;
  /**
   * Where every runtime writes its timing lines (`RerailRuntimeOptions.timingLog`), whatever configuration its hook's
   * request carries: the daemon's log; none without one.
   */
  timingLog: ((line: string) => void) | undefined;
}

/**
 * The lock the owner rows of a runtime over `databasePath` name: the service's, for its own database, beside which its
 * file is and which its start and sweeps judge; none for another database, which no start of this service sweeps, so
 * the runtime ends its quiet sessions at the idle close (`closeIdleSessions`) as a service with no lock does.
 */
function ownerLockFor(state: EngineRoutingState, databasePath: string | undefined): string | undefined {
  return databasePath === state.databasePath ? state.ownerLockId : undefined;
}

/** Whether the runtime at `runtimeKey` ends a quiet session rather than suspending it: its owner rows name no lock. */
function endsQuietSessions(state: EngineRoutingState, runtimeKey: string): boolean {
  return ownerLockFor(state, state.runtimeOptions.get(runtimeKey)?.databasePath) === undefined;
}

/** A suspended session, with the runtime it was open in and what that runtime is made with. */
interface SuspendedEntry {
  readonly runtimeKey: string;
  readonly runtimeOptions: RerailRuntimeOptions | undefined;
  readonly suspension: SessionSuspension;
}

/**
 * The service's suspended sessions as the runtime at `runtimeKey` sees them: it keeps the sessions it suspends there, and
 * one opening a session takes its suspension back.
 */
function suspendedSessions(state: EngineRoutingState, runtimeKey: string): SuspendedSessions {
  return {
    keep: suspension => keepSuspended(state, runtimeKey, suspension),
    get: sessionId => state.suspended.get(sessionId)?.suspension,
    take: (sessionId) => takeSuspended(state, sessionId)?.suspension,
  };
}

/**
 * Takes the suspended session `sessionId` out of the service, and ends the wait for the write lock its open for a scan
 * met (`retryResume`): a session opened or ended otherwise needs no such open, and the wait's worker would go on until
 * the lock is given back. Its suspension no longer keeps its steers (`SessionSuspension.steerOwner`): a runtime that
 * took it back owns them already, and an ended session has none.
 */
function takeSuspended(state: EngineRoutingState, sessionId: string): SuspendedEntry | undefined {
  const entry = state.suspended.get(sessionId);
  state.suspended.delete(sessionId);
  if (entry !== undefined) state.worktreeWalks.readers.disown(sessionId, entry.suspension.steerOwner);
  state.resumeRetries.get(sessionId)?.abort();
  state.resumeRetries.delete(sessionId);
  return entry;
}

/** The lane one session's work in one runtime runs in, one at a time. */
function laneOf(runtimeKey: string, sessionId: string): string {
  return JSON.stringify([runtimeKey, sessionId]);
}

interface RuntimeRoute {
  runtimeKey: string;
  runtimeOptions?: RerailRuntimeOptions;
}

/** What a request names of the session its event or receipt belongs to: its id, and its folder when it says. */
interface RoutedSession {
  sessionId: string;
  cwd?: string | undefined;
}

/** The session `event` belongs to, as `resolveRuntimeRoute` routes it. */
function eventSession(event: AdapterEvent): RoutedSession {
  return event.kind === "session-start" ? event.session : { sessionId: event.sessionId, cwd: event.session?.cwd };
}

/**
 * The runtime the work of `session` goes to: the one its configuration and folder name (`checkoutRoute`), or, for a
 * request that names neither, the one runtime the session already uses.
 */
function resolveRuntimeRoute(
  { sessionId, cwd }: RoutedSession,
  configuration: EngineRuntimeConfiguration | undefined,
  options: EngineServiceOptions,
  state: EngineRoutingState,
): RuntimeRoute {
  const workspaceRoot = configuration?.workspaceRoot ?? options.workspaceRoot ?? cwd;
  const configurationKey = configurationKeyOf(configuration, options);
  if (workspaceRoot === undefined) return { runtimeKey: knownRuntimeKey(sessionId, configurationKey, state) };
  const route = checkoutRoute(sessionId, routedRuntimeOptions(workspaceRoot, configuration, options), state);
  if (configurationKey !== undefined) state.runtimeKeysByConfiguration.set(configurationKey, route.runtimeKey);
  return route;
}

/**
 * The runtime made with `runtimeOptions`, unless a runtime of this service already holds `sessionId` over the same
 * database and checkout: then that one, whatever model folder or storage root it was made with. One session's hooks
 * can name two of either: an event a hook left while the daemon did not read names the model folder of the Rerail
 * version it ran, and the hooks after an update name the new version's; `RERAIL_MODEL_PATH` or `RERAIL_STORAGE_ROOT`
 * can be set for some of a session's hooks and not others. A second runtime's claim on the session is refused while
 * the first holds it, so each event sent there went unrecorded. Another database or checkout keeps a runtime of its own.
 */
function checkoutRoute(sessionId: string, runtimeOptions: RerailRuntimeOptions, state: EngineRoutingState): RuntimeRoute {
  for (const runtimeKey of state.runtimeKeysBySession.get(sessionId) ?? []) {
    const held = state.runtimeOptions.get(runtimeKey);
    if (held !== undefined && sameCheckout(held, runtimeOptions)) return { runtimeKey, runtimeOptions: held };
  }
  const { storageRoot, modelPath, databasePath, workspaceRoot } = runtimeOptions;
  return { runtimeKey: JSON.stringify([storageRoot, modelPath, databasePath, workspaceRoot]), runtimeOptions };
}

/** Whether runtimes made with `a` and `b` record one checkout in one database, whatever model folder or storage root each has. */
function sameCheckout(a: RerailRuntimeOptions, b: RerailRuntimeOptions): boolean {
  return a.databasePath === b.databasePath && a.workspaceRoot === b.workspaceRoot;
}

/** What names a request's configuration among the runtimes: its storage, model and database; none without one. */
function configurationKeyOf(configuration: EngineRuntimeConfiguration | undefined, options: EngineServiceOptions): string | undefined {
  if (configuration === undefined) return undefined;
  return JSON.stringify([
    resolvePath(configuration.storageRoot),
    resolvePath(configuration.modelPath),
    resolvePath(configuration.databasePath ?? options.databasePath ?? defaultRerailDatabasePath()),
  ]);
}

/** The runtime of a request that names no folder: its configuration's, else the one runtime its session uses. */
function knownRuntimeKey(sessionId: string, configurationKey: string | undefined, state: EngineRoutingState): string {
  const configured = configurationKey === undefined ? undefined : state.runtimeKeysByConfiguration.get(configurationKey);
  if (configured !== undefined) return configured;
  const candidates = state.runtimeKeysBySession.get(sessionId);
  if (candidates?.size !== 1) throw new Error("Kernel runtime requires workspaceRoot or unambiguous session context");
  return candidates.values().next().value!;
}

/** What a runtime over `workspaceRoot` is made with: the request's configuration, else the service's own options. */
function routedRuntimeOptions(
  workspaceRoot: string,
  configuration: EngineRuntimeConfiguration | undefined,
  options: EngineServiceOptions,
): RerailRuntimeOptions {
  const serviceDatabasePath = resolvePath(options.databasePath ?? defaultRerailDatabasePath());
  if (configuration === undefined) {
    const { accessToken: _accessToken, earlierAccessTokens: _earlierAccessTokens, ...serviceDefaults } = options;
    return { ...serviceDefaults, storageRoot: resolvePath(options.storageRoot), databasePath: serviceDatabasePath, workspaceRoot: resolvePath(workspaceRoot) };
  }
  const databasePath = resolvePath(configuration.databasePath ?? serviceDatabasePath);
  // The service's Merge Assist is over its own database; a runtime over another makes its own.
  const mergeAssist = databasePath === serviceDatabasePath ? options.mergeAssist : undefined;
  return {
    storageRoot: resolvePath(configuration.storageRoot),
    modelPath: resolvePath(configuration.modelPath),
    databasePath,
    workspaceRoot: resolvePath(workspaceRoot),
    ...(mergeAssist === undefined ? {} : { mergeAssist }),
  };
}

async function routeEngineEvent(
  { event, configuration }: EngineRequest,
  options: EngineServiceOptions,
  state: EngineRoutingState,
  { signal, readFacts, observedAt, answer, waits }: EventCaller = {},
): Promise<RoutedEvent> {
  const session = eventSession(event);
  const { sessionId } = session;
  const route = resolveRuntimeRoute(session, configuration, options, state);
  const { runtimeKey, runtimeOptions } = route;
  const lane = laneOf(runtimeKey, sessionId);
  try {
    // Made and held for the session when its route is chosen, not when its lane runs: the session's next event routed
    // meanwhile (a pass of untaken events hands on its events without waiting) goes to this runtime (`checkoutRoute`).
    // A runtime that cannot be made holds nothing, and a session's end it fails is still handled below.
    const runtime = runtimeFor(state, runtimeKey, runtimeOptions, sessionId);
    if (event.kind !== "session-end") holdSessionRuntime(state, sessionId, runtimeKey);
    // The event's work holds its runtime until it has ended: nothing closes it for want of use meanwhile, under an end
    // too, which notes no use.
    const release = state.kept.claim(runtimeKey);
    const queued = waits?.begin("earlier-events");
    const execution = state.lanes.run(lane, async () => {
      queued?.();
      // Every event, not only a start: a session whose start was lost still uses this runtime until it ends.
      if (event.kind !== "session-end") noteSessionUse(state, sessionId, runtimeKey, (options.now ?? Date.now)());
      const deliveries = await runtime.ingest(event, { signal, observedAt, waits });
      // Read in the session's lane, so the facts are this event's and not those of the session's next one.
      const routed = { deliveries, facts: readFacts === undefined ? undefined : guardedFacts(() => readFacts(runtime, deliveries)) };
      // A hook past its own limit has closed its connection: the steers its answer took go to the session's next
      // answer.
      if (answer !== undefined) await keepUnheard(answer(routed), () => runtime.returnUndelivered(sessionId, deliveries));
      return routed;
    });
    void execution.then(release, release);
    track(state, execution);
    return await execution;
  } catch (error) {
    throw eventRefusal(error, state, route);
  } finally {
    if (event.kind === "session-end") afterSessionEnd(state, sessionId, runtimeKey);
  }
}

/** Report a failed event without changing which requests its runtime takes. */
function eventRefusal(error: unknown, state: EngineRoutingState, route: RuntimeRoute): unknown {
  const path = (route.runtimeOptions ?? state.runtimeOptions.get(route.runtimeKey))?.databasePath;
  return path === undefined ? error : state.damage.report(path, error) ?? error;
}

/**
 * Records the receipt of a steer a hook handed over (`answerReceipt`), never waiting for the database's write lock on
 * this thread, and resolves once the receipt would survive this process's end. A hook hands one over only while
 * another process holds the lock, and ends once the daemon takes it, so the receipt is first kept on disk
 * (`keepReceipt`) until its record is made. It is then recorded in the runtime its session's events go to, found as
 * theirs are, as an OMP or Pi host's receipts are (`RerailRuntime.recordHeldSteer`); else, when no open runtime holds the
 * session (its runtime retired, or this daemon started after the event), through the service's own use of the
 * database's record writer. Either way the record writer makes it now, or keeps it until another process gives the
 * lock back, and removes the kept file after it. A receipt recorded twice counts once.
 */
async function recordHandedReceipt(
  state: EngineRoutingState,
  options: EngineServiceOptions,
  receipt: SteerReceipt,
  configuration: EngineRuntimeConfiguration | undefined,
): Promise<void> {
  const databasePath = resolvePath(configuration?.databasePath ?? state.databasePath);
  // Opened first: a runtime whose store has closed records on a store of its own, whose close would otherwise be the
  // writer's last and wait for the lock on this thread.
  const writer = receiptWriter(state, databasePath);
  const kept = await keepReceipt(databasePath, receipt);
  const { session, receiptId, ruleIds } = receipt;
  const { runtimeKey } = resolveRuntimeRoute(session, configuration, options, state);
  if (state.runtimes.get(runtimeKey)?.recordHeldSteer(session.sessionId, receiptId, ruleIds) !== true) writer.write(steerReceiptWrite(databasePath, receipt));
  writer.write(kept.forget);
}

/**
 * Records the receipts a daemon over the service's database took and ended before their records were made
 * (`keptReceipts`), through the record writer, now or once the lock is given back, removing each kept file after its
 * record. A receipt that cannot be recorded (the database cannot be read) stays kept for the next start.
 */
function recordKeptReceipts(state: EngineRoutingState): void {
  const kept = keptReceipts(state.databasePath);
  if (kept.length === 0) return;
  try {
    const writer = receiptWriter(state, state.databasePath);
    for (const { receipt, forget } of kept) {
      writer.write(steerReceiptWrite(state.databasePath, receipt));
      writer.write(forget);
    }
  } catch (error) {
    process.stderr.write(`rerail: the steer receipts kept from the last daemon were not recorded: ${errorMessage(error)}\n`);
  }
}

/** The service's use of the record writer of the database at `databasePath`, opened once and closed with the service. */
function receiptWriter(state: EngineRoutingState, databasePath: string): RecordWriter {
  let writer = state.receiptWriters.get(databasePath);
  if (writer === undefined) {
    writer = openRecordWriter(databasePath);
    state.receiptWriters.set(databasePath, writer);
  }
  return writer;
}

/**
 * Gives the session back what an answer took once no client heard it (`giveBack`): before the session's next event when
 * the write showed it, else once the connection shows it, for whichever of the session's answers comes next. The lane
 * never waits on the write itself, which a client alive that has stopped reading never lets complete once the answer
 * is bigger than its connection holds. A service's close waits for every connection to close, so it has each verdict.
 */
async function keepUnheard(fate: AnswerFate, giveBack: () => Promise<void>): Promise<void> {
  if (fate.refused) return await giveBack();
  void fate.heard.then(async heard => (heard ? undefined : await giveBack()));
}

/**
 * The session has ended, whether its runtime recorded the end or not: it is no longer quiet, its suspension, when its
 * runtime did not open it again (a stopped repository, or an open that failed), ends its record here, and the runtime it
 * used is kept open once no other session uses it (`KeptRuntimes.left`).
 */
function afterSessionEnd(state: EngineRoutingState, sessionId: string, runtimeKey: string): void {
  state.lastEventAt.delete(laneOf(runtimeKey, sessionId));
  endIfSuspended(state, sessionId);
  releaseSessionRuntime(state, sessionId, runtimeKey);
}

/** The runtime open at `runtimeKey`, else one made with `runtimeOptions`, which takes back the sessions the service suspended. */
function runtimeFor(
  state: EngineRoutingState,
  runtimeKey: string,
  runtimeOptions: RerailRuntimeOptions | undefined,
  sessionId: string,
): RerailRuntime {
  const open = state.runtimes.get(runtimeKey);
  if (open !== undefined) return open;
  if (runtimeOptions === undefined) throw new Error(`Kernel runtime is unavailable for session ${sessionId}`);
  const runtime = new RerailRuntime({
    ...runtimeOptions, autostart: false, startGate: true, worktreeWalks: state.worktreeWalks, gitIgnoreMatchers: state.gitIgnoreMatchers,
    suspendedSessions: suspendedSessions(state, runtimeKey), ownerLockId: ownerLockFor(state, runtimeOptions.databasePath),
    reportControlError: error => state.damage.report(runtimeOptions.databasePath ?? state.databasePath, error) !== undefined,
    ...(state.timingLog === undefined ? {} : { timingLog: state.timingLog }),
  });
  state.runtimes.set(runtimeKey, runtime);
  state.runtimeOptions.set(runtimeKey, runtimeOptions);
  return runtime;
}

/** `sessionId` uses the runtime at `runtimeKey` from now on, and was last heard from `at`. */
function noteSessionUse(state: EngineRoutingState, sessionId: string, runtimeKey: string, at: number): void {
  holdSessionRuntime(state, sessionId, runtimeKey);
  state.lastEventAt.set(laneOf(runtimeKey, sessionId), at);
}

/** `sessionId`'s work goes to the runtime at `runtimeKey` (`checkoutRoute`) until the session lets it go (`releaseSessionRuntime`). */
function holdSessionRuntime(state: EngineRoutingState, sessionId: string, runtimeKey: string): void {
  const keys = state.runtimeKeysBySession.get(sessionId) ?? new Set<string>();
  keys.add(runtimeKey);
  state.runtimeKeysBySession.set(sessionId, keys);
}

/** Keeps `work` among what `close` waits for until it settles. */
function track(state: EngineRoutingState, work: Promise<unknown>): void {
  const settled = work.then(() => [] as const, () => [] as const);
  state.pending.add(settled);
  void settled.then(() => state.pending.delete(settled));
}

/** `sessionId` no longer uses the runtime at `runtimeKey`, which is kept open once no session uses it (`KeptRuntimes`). */
function releaseSessionRuntime(state: EngineRoutingState, sessionId: string, runtimeKey: string): void {
  const keys = state.runtimeKeysBySession.get(sessionId);
  keys?.delete(runtimeKey);
  if (keys?.size === 0) state.runtimeKeysBySession.delete(sessionId);
  state.kept.left(runtimeKey);
}

/**
 * Suspends each session that has sent no event for `idleMs` (`IDLE_SESSION_MS`): its runtime frees what it holds and
 * keeps it open in the database (`RerailRuntime.closeIdleSession`), and the service keeps its suspension for the
 * session's next open; then its runtime is kept as after an end. The check runs again in the session's lane, so an
 * event that came in meanwhile keeps the session open. A session that still owes its agent a tool call's check, a
 * steer, a held finding or a scan stays as it is until it has been quiet for `OWING_SESSION_IDLE_MS`, and so does one
 * whose suspension fails, which is reported; the next sweep looks again. A runtime whose owner rows name no lock
 * (`ownerLockFor`: the service could take none, or the runtime records in another database) ends each quiet session
 * instead: after a kill, its rows could be judged only by their pid, and a session it kept open would read as live and
 * owned for good.
 */
async function closeIdleSessions(state: EngineRoutingState, idleMs: number, now: () => number): Promise<void> {
  /** How long the session at `lane` has sent nothing; minus infinity once it has closed, so it is never idle. */
  const quietFor = (lane: string): number => {
    const at = state.lastEventAt.get(lane);
    return at === undefined ? Number.NEGATIVE_INFINITY : now() - at;
  };
  await Promise.all([...state.lastEventAt.keys()].filter(lane => quietFor(lane) >= idleMs).map(async (lane) => {
    const [runtimeKey, sessionId] = JSON.parse(lane) as [string, string];
    const closing = state.lanes.run(lane, async () => {
      const quiet = quietFor(lane);
      if (quiet < idleMs) return false;
      const evenIfOwing = quiet >= OWING_SESSION_IDLE_MS;
      // A suspended session's runtime has kept its suspension (`SuspendedSessions.keep`) before closing it, with the time
      // its record ends at if no runtime opens it again.
      const end = endsQuietSessions(state, runtimeKey);
      const idle = await state.runtimes.get(runtimeKey)?.closeIdleSession(sessionId, { evenIfOwing, at: now(), end });
      if (idle?.kind === "owing") return false;
      state.lastEventAt.delete(lane);
      return true;
    });
    track(state, closing);
    try {
      if (await closing) releaseSessionRuntime(state, sessionId, runtimeKey);
    } catch (error) {
      process.stderr.write(`rerail: closing idle session ${sessionId} failed: ${error instanceof Error ? error.message : String(error)}\n`);
    }
  }));
}

/**
 * One idle sweep: the kept runtimes' part (`KeptRuntimes.sweep`: each kept 15 minutes closes while the daemon is short of
 * room, or once its checkout was removed) beside the sessions' (`sweepSessions`), not behind it: a quiet session's
 * idle close waits for its session's work and a read of its walks, and so held every kept runtime past its time. The
 * kept runtimes' part starts first: it begins the closes the daemon's room needs before the sessions' part begins, and
 * looks for removed checkout folders beside it. Settles once both have.
 */
async function sweepIdle(state: EngineRoutingState, options: EngineServiceOptions, databasePath: string): Promise<void> {
  const idleMs = options.idleSessionMs ?? IDLE_SESSION_MS;
  await Promise.all([state.kept.sweep(), sweepSessions(state, idleMs, options.now ?? Date.now, databasePath)]);
}

/**
 * Writes an idle sweep's failure that none of its steps reported to the daemon's log, with its stack: what comes this
 * far is most likely a fault of this build, which the stack locates. The next sweep runs as ever.
 */
function reportIdleSweepFailure(error: unknown): void {
  process.stderr.write(`rerail daemon: the sweep of idle sessions failed: ${error instanceof Error ? error.stack ?? error.message : String(error)}\n`);
}

/**
 * The idle sweep's sessions: suspends this service's quiet sessions (`closeIdleSessions`), ends those that can no longer
 * open again (`endUnopenableSessions`), then ends what a daemon that died left open (`endAbandonedSessions`), as a start
 * does, for when the start's own pass failed, which it reports: with one daemon per Rerail home (`holdHomeDaemonLock`),
 * no other start comes while this one runs. Only once an owner lock beside the database is free (`someOwnerLockFreed`),
 * which a service that ended leaves: opening a writer waits for another process's write lock, up to `busy_timeout`, on
 * the daemon's main thread, so a minute with no such lock opens no writer. Rows that name no lock are judged at the next
 * start then, or by a sweep a free lock brings.
 */
async function sweepSessions(state: EngineRoutingState, idleMs: number, now: () => number, databasePath: string): Promise<void> {
  await closeIdleSessions(state, idleMs, now);
  await endUnopenableSessions(state);
  if (someOwnerLockFreed(databasePath)) endAbandonedSessions(databasePath, idleMs, now);
}

/**
 * Ends, at the time each went quiet, every suspended session that can no longer open again (`unopenable`), as the idle
 * close ended it before sessions were suspended: kept, it would read as live and owned until its daemon stops. Each
 * ends in its lane, once an open already under way there has taken it or not. The start states are read over one
 * read-only connection per database, only while some session is suspended; another process's write lock holds up no
 * reader.
 */
async function endUnopenableSessions(state: EngineRoutingState): Promise<void> {
  const ending: Array<{ entry: SuspendedEntry; reason: string }> = [];
  for (const [databasePath, entries] of byDatabase([...state.suspended.values()])) {
    readingStartStates(databasePath, (database) => {
      for (const entry of entries) {
        const reason = unopenable(entry, database);
        if (reason !== undefined) ending.push({ entry, reason });
      }
    });
  }
  await Promise.all(ending.map(({ entry, reason }) => {
    const { runtimeKey, suspension: { descriptor: { sessionId } } } = entry;
    const work = state.lanes.run(laneOf(runtimeKey, sessionId), async () => {
      if (state.suspended.get(sessionId) === entry) endUnopened(state, entry, reason);
    });
    track(state, work);
    return work;
  }));
}

/**
 * Why the suspended session of `entry` can no longer open again, or undefined while it can: its folder was removed
 * (opening it would make the folder anew with Rerail's records), or Rerail was stopped in its checkout (a stopped
 * repository drops the session's events and records no scan). `database` is a read-only connection to its records.
 */
function unopenable(entry: SuspendedEntry, database: RerailDatabase): string | undefined {
  const { descriptor: { cwd }, startGate } = entry.suspension;
  if (!existsSync(cwd)) return `its folder ${cwd} was removed`;
  if (startGate === undefined || checkoutStatus(database, startGate).started) return undefined;
  return `Rerail is stopped in ${startGate.checkoutPath}`;
}

/** `read` over a read-only connection to `databasePath`; a failure is reported and reads as undefined. */
function readingStartStates<T>(databasePath: string, read: (database: RerailDatabase) => T): T | undefined {
  let database: RerailDatabase | undefined;
  try {
    database = openRerailDatabase(databasePath, { readonly: true });
    return read(database);
  } catch (error) {
    process.stderr.write(`rerail: reading where quiet sessions' checkouts are started failed: ${error instanceof Error ? error.message : String(error)}\n`);
    return undefined;
  } finally {
    database?.$client.close();
  }
}

/**
 * Keeps a suspended session, with how to make its runtime again, for its next open. Its runtime keeps it as the close
 * begins (`RerailRuntime.closeIdleSession`), so a scan asked for it meanwhile opens it again behind the close, in its
 * lane, and a close that fails leaves it here to end at the service's close.
 */
function keepSuspended(state: EngineRoutingState, runtimeKey: string, suspension: SessionSuspension): void {
  state.suspended.set(suspension.descriptor.sessionId, { runtimeKey, runtimeOptions: state.runtimeOptions.get(runtimeKey), suspension });
}

/**
 * Opens again, in its lane, the session the idle close suspended (`RerailRuntime.resumeSession`), making its runtime
 * again when that has closed, so a scan just queued for it runs now. A session that is not suspended is left alone, and
 * so is one whose end, or an event that opened it, took its suspension while this waited for the lane; one that can no
 * longer open again (`unopenable`: its folder removed, or Rerail stopped in its checkout) is ended instead
 * (`endUnopened`). While another process holds the database's write lock the open stops before its first write, which
 * would wait for it up to 5 s on the daemon's thread, and is tried again (`retryResume`), its scans still queued, as an
 * open session's claim waits for the lock. Another failure is reported, and the scans queued for a session still
 * suspended fail with it (`failQueuedScans`), as an open session's do when its evaluator cannot open.
 */
async function resumeSuspended(state: EngineRoutingState, sessionId: string, now: () => number): Promise<void> {
  const entry = state.suspended.get(sessionId);
  if (entry === undefined) return;
  const { runtimeKey, suspension } = entry;
  // Nothing closes the runtime while the open waits in the session's lane: what runs there before it holds the runtime
  // (the session's use, or an end's claim), and the open notes the session's use before its first wait.
  const resuming = state.lanes.run(laneOf(runtimeKey, sessionId), () => resumeInLane(state, sessionId, entry, now));
  track(state, resuming);
  try {
    await resuming;
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    process.stderr.write(`rerail: opening quiet session ${sessionId} again failed: ${reason}\n`);
    if (state.suspended.get(sessionId) === entry) failScans(suspension, reason);
  }
}

/**
 * `resumeSuspended`'s step in the session's lane: asked again there, since an end that ran first has closed the
 * session's record, which must stay closed; a session that can no longer open again is ended (`endUnopened`).
 */
async function resumeInLane(state: EngineRoutingState, sessionId: string, entry: SuspendedEntry, now: () => number): Promise<void> {
  if (state.suspended.get(sessionId) !== entry) return;
  const reason = readingStartStates(entry.suspension.databasePath, database => unopenable(entry, database));
  if (reason === undefined) await openSuspended(state, sessionId, entry, now);
  else endUnopened(state, entry, reason);
}

/**
 * Opens the suspended session `sessionId` of `entry` in its runtime (`RerailRuntime.resumeSession`), making the runtime
 * again when it has closed. While another process holds the database's write lock the open stops before its first
 * write and is tried again (`retryResume`); any other failure, or this one once the session's suspension was taken
 * meanwhile, is thrown.
 */
async function openSuspended(state: EngineRoutingState, sessionId: string, entry: SuspendedEntry, now: () => number): Promise<void> {
  const { runtimeKey, runtimeOptions, suspension } = entry;
  try {
    // A runtime made again opens its stores, each of which writes.
    if (!state.runtimes.has(runtimeKey)) failWhileWriteLocked(suspension.databasePath);
    const runtime = runtimeFor(state, runtimeKey, runtimeOptions, sessionId);
    noteSessionUse(state, sessionId, runtimeKey, now());
    await runtime.resumeSession(suspension.descriptor);
  } catch (error) {
    if (!isBusy(error) || state.suspended.get(sessionId) !== entry) throw error;
    state.lastEventAt.delete(laneOf(runtimeKey, sessionId));
    releaseSessionRuntime(state, sessionId, runtimeKey);
    retryResume(state, sessionId, now);
  }
}

/**
 * Opens `sessionId` again (`resumeSuspended`) once the write lock its open met is given back (`waitForWriteLock`, on a
 * worker thread), once however often it is asked meanwhile. The session's suspension taken back (`takeSuspended`: its
 * own event opened it, or it ended) stops the wait, as the service's close does. A wait that fails fails the session's
 * queued scans, saying why, as a failed open does.
 */
function retryResume(state: EngineRoutingState, sessionId: string, now: () => number): void {
  const entry = state.suspended.get(sessionId);
  if (entry === undefined || state.resumeRetries.has(sessionId)) return;
  const wait = new AbortController();
  state.resumeRetries.set(sessionId, wait);
  const done = (): boolean => state.resumeRetries.get(sessionId) === wait && state.resumeRetries.delete(sessionId);
  waitForWriteLock(entry.suspension.databasePath, wait.signal).then(
    free => { if (done() && free) void resumeSuspended(state, sessionId, now); },
    (error: unknown) => { if (done()) failScans(entry.suspension, error instanceof Error ? error.message : String(error)); },
  );
}

/**
 * Ends the suspended session of `entry`, which can no longer open again for `reason` (`unopenable`), at the time it went
 * quiet, as an idle close that ends it would have, once its queued scans have failed, saying why. Its next event, should
 * one come, opens it again.
 */
function endUnopened(state: EngineRoutingState, entry: SuspendedEntry, reason: string): void {
  const { suspension } = entry;
  takeSuspended(state, suspension.descriptor.sessionId);
  failScans(suspension, reason);
  endEntries([entry]);
}

/** Fails the scans queued for a suspended session that could not be opened again (`failQueuedScans`); a failure is reported. */
function failScans(suspension: SessionSuspension, reason: string): void {
  try {
    failQueuedScans(suspension, reason);
  } catch (error) {
    process.stderr.write(`rerail: failing the scans of quiet session ${suspension.descriptor.sessionId} failed: ${error instanceof Error ? error.message : String(error)}\n`);
  }
}

/**
 * Ends every session still suspended as the service closes, as closing a runtime ends each session open in it: a
 * suspended session is live only while its daemon runs. Each record ends when its session was suspended, the last the
 * daemon heard of it.
 */
function endSuspended(state: EngineRoutingState): void {
  const entries = [...state.suspended.values()];
  state.suspended.clear();
  for (const { suspension } of entries) state.worktreeWalks.readers.disown(suspension.descriptor.sessionId, suspension.steerOwner);
  endEntries(entries);
}

/**
 * Ends `sessionId`'s record when it is still suspended after its end came, which its runtime did not open it for: at
 * the time the end came, as the runtime ends an open session's.
 */
function endIfSuspended(state: EngineRoutingState, sessionId: string): void {
  const entry = takeSuspended(state, sessionId);
  if (entry === undefined) return;
  endEntries([entry], Date.now());
}

/**
 * Ends the suspended sessions of `entries` (`endSuspendedSessions`), each in the database that records it, at `endedAt`
 * or else when each was suspended; a failure is reported.
 */
function endEntries(entries: readonly SuspendedEntry[], endedAt?: number): void {
  for (const [databasePath, grouped] of byDatabase(entries)) {
    try {
      endSuspendedSessions(databasePath, grouped.map(entry => entry.suspension), endedAt);
    } catch (error) {
      process.stderr.write(`rerail: ending quiet sessions failed: ${error instanceof Error ? error.message : String(error)}\n`);
    }
  }
}

/** `entries` by the database that records each one's session. */
function byDatabase(entries: readonly SuspendedEntry[]): Map<string, SuspendedEntry[]> {
  const grouped = new Map<string, SuspendedEntry[]>();
  for (const entry of entries) {
    const { databasePath } = entry.suspension;
    grouped.set(databasePath, [...(grouped.get(databasePath) ?? []), entry]);
  }
  return grouped;
}

function runtimeInUse(state: EngineRoutingState, runtimeKey: string): boolean {
  for (const keys of state.runtimeKeysBySession.values()) if (keys.has(runtimeKey)) return true;
  return false;
}

/**
 * The service's kept runtimes (`KeptRuntimes`) over the routing state `stateOf` gives once it is made: a runtime is in
 * use while a session's runtime keys name it, its folder is its checkout's while it is open, it closes through
 * `disposeRuntime`, and each batch of closes ends with one `collectGarbage`.
 */
function keptRuntimes(stateOf: () => EngineRoutingState, needsRoom: () => boolean, now: () => number): KeptRuntimes {
  return new KeptRuntimes({
    needsRoom,
    now,
    inUse: key => runtimeInUse(stateOf(), key),
    folderOf: key => openFolder(stateOf(), key),
    close: key => disposeRuntime(stateOf(), key),
    collect: collectGarbage,
  });
}

/** The checkout folder of the open runtime at `runtimeKey`; undefined once it has closed. */
function openFolder(state: EngineRoutingState, runtimeKey: string): string | undefined {
  return state.runtimes.has(runtimeKey) ? state.runtimeOptions.get(runtimeKey)?.workspaceRoot : undefined;
}

/**
 * A full collection, exposing `gc` for the call. Once a runtime closed it lets the engine free the programs of the rules
 * it compiled. They are native memory V8 does not count (512 MB for the Node pack's builtins rule alone), and a daemon
 * with no session open allocates too little to start a collection: the closed runtime's rules stayed in memory until the
 * next session came. The heap watch uses it to tell garbage from a live heap.
 */
export function collectGarbage(): void {
  setFlagsFromString("--expose-gc");
  const gc: unknown = runInNewContext("gc");
  if (typeof gc === "function") gc();
}

/**
 * Closes the runtime at `runtimeKey` (`RerailRuntime.dispose`) and settles once it has: a runtime holds its checkout's
 * whole source walk (one observation for every file of the working tree, ignored ones included, about 100,000 in a large
 * repository) and its compiled rules, which the collection after its batch of closes frees (`KeptRuntimes`). The next
 * event for its checkout makes a new runtime, as the first one did. A failure is reported.
 */
function disposeRuntime(state: EngineRoutingState, runtimeKey: string): Promise<void> {
  const runtime = state.runtimes.get(runtimeKey);
  if (runtime === undefined) return Promise.resolve();
  state.runtimes.delete(runtimeKey);
  state.runtimeOptions.delete(runtimeKey);
  for (const [configuration, key] of state.runtimeKeysByConfiguration) if (key === runtimeKey) state.runtimeKeysByConfiguration.delete(configuration);
  const disposal = runtime.dispose().then(() => [] as const, (error: unknown) => {
    process.stderr.write(`rerail: closing an idle runtime failed: ${error instanceof Error ? error.message : String(error)}\n`);
    return [] as const;
  });
  state.pending.add(disposal);
  void disposal.then(() => state.pending.delete(disposal));
  return disposal.then(() => undefined);
}

/**
 * Closes every runtime, each whatever another's close does, and once all have settled rejects with the first failure:
 * one failure no longer settles the service's close while the others still close their sessions.
 */
async function disposeAll(runtimes: Iterable<RerailRuntime>): Promise<void> {
  const closed = await Promise.allSettled([...runtimes].map(runtime => runtime.dispose()));
  const failed = closed.find((result): result is PromiseRejectedResult => result.status === "rejected");
  if (failed !== undefined) throw failed.reason;
}

/**
 * How far apart the close's looks for stalled requests are: a request that has not all arrived is cut off once it has
 * sent nothing from one look to the next, so after one to two of these with nothing sent.
 */
const STALLED_REQUEST_MS = 1_000;

/**
 * While the service closes, cuts off each connection still sending a request ({@link awaitsRequest}) once two looks
 * `STALLED_REQUEST_MS` apart find it has sent nothing between them. A hook writes its whole request at once,
 * so one still arriving has stalled, and waiting for it would hold the close with no limit: `server.close()` stops the
 * check that enforces the server's request and headers timeouts. A connection that owes an answer to a request whose
 * body has arrived is never cut, whatever came in after that request: its event runs and its hook gets the whole
 * answer; a next request that stalls is cut after that answer. Idle connections are left to `server.close()`, which
 * ends them once as the close begins (`EngineServer`): Node counts a connection whose answer is ended but still being
 * written as idle, so ending idle ones at each look would cut an answer larger than the socket's buffer. Each look runs
 * after the event loop has read what arrived meanwhile (`setImmediate`), so a loop kept busy past the wait cuts off
 * nothing that came in time. Returns the function that stops the looks.
 */
function cutStalledRequests(connections: ReadonlyMap<Socket, ConnectionState>): () => void {
  let seen = new Map<Socket, number>();
  const look = (): void => {
    const now = new Map<Socket, number>();
    for (const [socket, state] of connections) {
      if (!awaitsRequest(socket, state)) continue;
      if (seen.get(socket) === socket.bytesRead) socket.destroy();
      else now.set(socket, socket.bytesRead);
    }
    seen = now;
  };
  look();
  const looks = setInterval(() => setImmediate(look), STALLED_REQUEST_MS);
  return () => clearInterval(looks);
}

/**
 * What the close knows of an open connection: `undefined` until a request's headers have arrived; then the oldest
 * request whose answer is not all written, while there is one (a client can send its next request before it has the
 * answer to the one ahead); then the last request, or, once that request had all arrived when its answer was written,
 * how many bytes the connection had read by then.
 */
export type ConnectionState = IncomingMessage | number | undefined;

/**
 * Whether `socket` is still sending a request: it has sent none yet, or one whose body has not all arrived, or, after
 * the answer to a request that had all arrived, on a connection its client keeps open, bytes of a next request whose
 * headers have not all arrived. So a next request that stalls in its headers is cut off as a first one is. A kept
 * connection that sends nothing after such an answer is not: Node's keep-alive timeout ends it about 6 s after that
 * answer, as when the close made no looks, and a whole request its client sends there meanwhile is answered. So such a
 * connection answered more than 4 s into the close holds it past the 10 s `rerail daemon stop` gives before its kill.
 * Part of a next request's headers that came before the answer was written (a client that sends its next request
 * without waiting for the answer) counts with the answered request, so that connection is left to the same timeout.
 * A request answered on its headers alone (a wrong path, a refused access token, the capability proof) keeps its
 * entry, since the rest of its body is not a next request: it is cut while that body stalls, and once the body has
 * come it is left to the same timeout. A connection that owes an answer to a request whose body has arrived counts as
 * not sending one, whatever came in after that request: its entry is that request until the answer is written.
 */
function awaitsRequest(socket: Socket, state: ConnectionState): boolean {
  if (typeof state === "number") return socket.bytesRead > state;
  return state?.complete !== true;
}

/**
 * Each open connection of `server`, with its `ConnectionState`, which `cutStalledRequests` reads. A connection leaves it
 * when it closes, so a daemon does not keep every hook's socket for its life.
 */
export function trackConnections(server: Server): ReadonlyMap<Socket, ConnectionState> {
  const connections = new Map<Socket, ConnectionState>();
  // Each connection's requests whose answers are not all written yet, oldest first: Node writes a connection's answers
  // in the order its requests came.
  const unanswered = new WeakMap<Socket, IncomingMessage[]>();
  server.on("connection", (socket: Socket) => {
    connections.set(socket, undefined);
    socket.once("close", () => connections.delete(socket));
  });
  server.on("request", (incoming: IncomingMessage, response: ServerResponse) => {
    const { socket } = incoming;
    const waiting = unanswered.get(socket) ?? [];
    unanswered.set(socket, waiting);
    waiting.push(incoming);
    // A request that comes in while an answer is still owed on its connection waits for its turn.
    if (waiting.length === 1) connections.set(socket, incoming);
    response.once("finish", () => {
      if (!connections.has(socket)) return;
      waiting.shift();
      const next = waiting[0];
      if (next !== undefined) connections.set(socket, next);
      // Left as it is when this request's body has not all arrived (an answer on its headers alone), whose rest would
      // read as a next request.
      else if (incoming.complete) connections.set(socket, socket.bytesRead);
    });
  });
  return connections;
}

/**
 * The engine's HTTP server, with each open connection's `ConnectionState` (`trackConnections`). Its close ends the
 * connections idle between requests as Node's does, but leaves one that has sent nothing yet to the close's looks
 * (`cutStalledRequests`), so a hook whose request is still on its way gets the time to send it and its answer. Node 26
 * counts such a connection as idle too (nodejs/node#63470) and cuts it as the close begins, losing that hook's event.
 * While one is open, the close ends as idle each connection whose last request had all arrived and been answered and
 * that has sent nothing since.
 */
class EngineServer extends Server {
  readonly states = trackConnections(this);

  override closeIdleConnections(): void {
    const silent = [...this.states].some(([socket, state]) => state === undefined && socket.bytesRead === 0);
    if (!silent) return super.closeIdleConnections();
    for (const [socket, state] of this.states) if (typeof state === "number" && socket.bytesRead === state) socket.destroy();
  }
}

function listen(server: Server, socketPath: string): Promise<void> {
  const listening = Promise.withResolvers<void>();
  server.once("error", listening.reject);
  server.listen(socketPath, () => {
    server.off("error", listening.reject);
    listening.resolve();
  });
  return listening.promise;
}

/** Whether a process accepts connections on the Unix socket at `socketPath`; false when the file is a dead daemon's. */
async function socketAnswers(socketPath: string): Promise<boolean> {
  const probed = Promise.withResolvers<boolean>();
  const probe = connect(socketPath);
  probe.once("connect", () => {
    probe.destroy();
    probed.resolve(true);
  });
  probe.once("error", (error: NodeJS.ErrnoException) => {
    if (error.code === "ECONNREFUSED" || error.code === "ENOENT") probed.resolve(false);
    else probed.reject(error);
  });
  return probed.promise;
}

/**
 * Whether this home's engine service answers on the pipe `socketPath`: it proves it holds `accessToken`, or one of
 * `earlierTokens`, by answering a challenge (`engineHoldsCapability`), which never shows the holder a capability. Every
 * daemon start mints its own capability, so a daemon of this home still running answers with an earlier start's. Any
 * local user can create the pipe name first, and a probe that presented a capability would hand it to them. Without a
 * capability to check, any holder counts as this home's.
 */
async function ownEngineAnswers(socketPath: string, accessToken: string | undefined, earlierTokens: readonly string[] = []): Promise<boolean> {
  if (accessToken === undefined) return true;
  for (const token of [accessToken, ...earlierTokens]) if (await engineHoldsCapability(socketPath, token)) return true;
  return false;
}

/** Answers a challenge sent to {@link ENGINE_PROOF_PATH} with the proof that this engine holds `accessToken`. */
function answerEngineChallenge(challenge: unknown, accessToken: string, response: ServerResponse): void {
  if (!isEngineChallenge(challenge)) {
    response.writeHead(400).end(JSON.stringify({ error: "engine-challenge-required" }));
    return;
  }
  response.end(JSON.stringify({ proof: engineProof(accessToken, challenge) }));
}

/**
 * Aborts once `response` closes before its answer is written: the hook that sent the request gave up waiting (its 30 s,
 * `ingestEngineEvent`), or its process ended, and no one reads the answer.
 */
function hookRequestSignal(response: ServerResponse): AbortSignal {
  const request = new AbortController();
  response.once("close", () => {
    if (!response.writableEnded) request.abort();
  });
  return request.signal;
}

/** The path a hook posts its event to (`ingestEngineEvent`). */
const EVENTS_PATH = "/events";
/** The path a hook posts the receipt of a steer its answer carried to (`EngineLink.handReceipt`). */
const RECEIPTS_PATH = "/receipts";
const ReceiptRequestSchema = z.object({ receipt: SteerReceiptSchema, configuration: ConfigurationSchema.optional() }).strict();

/** What a request to the engine socket asks for, by its method and path. */
type EngineRoute = "proof" | "event" | "receipt";

/** What the engine socket's requests reach: the service's events, and the receipts hooks hand over. */
interface EngineAnswers {
  /**
   * Runs the event of `request`, which `incoming` carried, for the hook that sent it, and writes its answer
   * (`answerEngineEvent`): `signal` aborts once the hook stops waiting, and the answer carries its facts when the hook
   * reads them (`answerFactsReader`).
   */
  ingest(
    incoming: IncomingMessage,
    request: EngineRequest,
    hook: { readonly signal: AbortSignal; readonly answer: HookAnswer; readonly waits: EventWaits | undefined },
  ): Promise<void>;
  recordReceipt(receipt: SteerReceipt, configuration: EngineRuntimeConfiguration | undefined): Promise<void>;
  /** The timing of a hook's event (`HookEventTiming`), which writes its line when it was slow or its hook gave up; none without a timing log. */
  readonly timeHookEvent: (() => HookEventTiming) | undefined;
}

const POSTED_ROUTES: ReadonlyMap<string | undefined, EngineRoute> = new Map([[EVENTS_PATH, "event"], [RECEIPTS_PATH, "receipt"]]);

/**
 * The route of `incoming`, or undefined for a request the socket does not answer. The capability proof is answered only
 * by a service that holds a capability.
 */
function engineRoute(incoming: IncomingMessage, accessToken: string | undefined): EngineRoute | undefined {
  if (incoming.method !== "POST") return undefined;
  if (incoming.url === ENGINE_PROOF_PATH) return accessToken === undefined ? undefined : "proof";
  return POSTED_ROUTES.get(incoming.url);
}

/** Whether `incoming` carries the capability `accessToken`; any request does when the service has none. */
function presentsAccess(incoming: IncomingMessage, accessToken: string | undefined): boolean {
  if (accessToken === undefined) return true;
  const presented = incoming.headers[DAEMON_ACCESS_HEADER];
  return sameSecret(typeof presented === "string" ? presented : undefined, accessToken);
}

/** The body of `incoming`, read as JSON; refused as soon as it passes the event frame limit. */
async function requestBody(incoming: IncomingMessage): Promise<unknown> {
  const chunks: Buffer[] = [];
  let size = 0;
  for await (const chunk of incoming) {
    const bytes = Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk);
    size += bytes.length;
    if (size > RERAIL_EVENT_MAX_FRAME_BYTES) throw new RangeError("Kernel event exceeds frame limit");
    chunks.push(bytes);
  }
  return JSON.parse(Buffer.concat(chunks).toString("utf8")) as unknown;
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** The signal of an event no one has waited for since it arrived: one a hook left while the daemon did not read. */
const NO_ONE_WAITS = AbortSignal.abort();

/**
 * The taker of `options.untakenEvents`' home, which begins each event's check through `route` in its session's queue,
 * as no one's request (`NO_ONE_WAITS`), at the time its hook met it; one that takes nothing without a home.
 */
function untakenTaker(options: EngineServiceOptions, route: (request: EngineRequest, caller: EventCaller) => Promise<RoutedEvent>): UntakenEventTaker {
  const untaken = options.untakenEvents;
  if (untaken === undefined) return NO_UNTAKEN_EVENTS;
  return untakenEventTaker(untaken.home, {
    take: async ({ body, arrivedAt }) => {
      await route(parseEngineRequest(JSON.parse(body)), { signal: NO_ONE_WAITS, observedAt: arrivedAt });
    },
    passed: untaken.lateChecked,
  });
}

/**
 * Runs the event a hook posted and answers with its deliveries, and the facts beside them for a hook that reads them.
 * The hook's request is watched from before its body is read, so the hook giving up at any point before its answer is
 * written counts; the runtime takes it with the event (`IngestOptions.signal`). Its answer is written as the service
 * routes it (`answerEngineEvent`), so what the answer took comes back to the session when the write shows no hook heard it.
 * The event is timed from then too (`HookEventTiming`): one that takes long, or whose hook gives up, leaves a line in
 * the service's timing log saying what it waited for.
 */
async function answerEvent(incoming: IncomingMessage, response: ServerResponse, service: EngineAnswers): Promise<void> {
  const signal = hookRequestSignal(response);
  const timing = service.timeHookEvent?.();
  if (timing !== undefined) signal.addEventListener("abort", () => timing.gaveUp(), { once: true });
  let ran = false;
  try {
    const request = parseEngineRequest(await waitingFor(timing, "request", () => requestBody(incoming)));
    timing?.read(request.event.kind, eventSession(request.event).sessionId);
    const answer: HookAnswer = ({ deliveries, facts }) =>
      answered(response, encodeRerailEventResult({ eventId: request.event.eventId, deliveries: [...deliveries], ...facts }));
    await service.ingest(incoming, request, { signal, answer, waits: timing });
    ran = true;
  } finally {
    timing?.ended(ran ? "answered" : "failed");
  }
}

/**
 * Takes the receipt of a steer a hook posted once its answer was written (`recordHandedReceipt`), which never waits for
 * the write lock, and then answers: a receipt answered is recorded, or kept until the lock is given back, on disk so
 * that it survives the daemon. A receipt that cannot be kept or recorded is answered with why, so the hook records it
 * itself, and daemon.log says why too.
 */
async function answerReceipt(incoming: IncomingMessage, response: ServerResponse, service: EngineAnswers): Promise<void> {
  const { receipt, configuration } = ReceiptRequestSchema.parse(await requestBody(incoming));
  try {
    await service.recordReceipt(receipt, configuration);
  } catch (error) {
    process.stderr.write(`rerail: a steer's receipt a hook handed over was not kept, so the hook records it itself: ${errorMessage(error)}\n`);
    throw error;
  }
  response.end("{}");
}

/**
 * Answers one request to the engine socket: the capability proof, a hook's event, or the receipt of a steer a hook's
 * answer carried; anything else is not found. A request without the capability is refused before its body is read, so
 * nothing of it reaches a runtime; a body that cannot be read or run is answered with why, and with the protocol's code
 * when the error carries one (`encodeEngineRefusal`), as for an event of a session the runtime does not hold.
 */
async function answerEngineRequest(
  incoming: IncomingMessage,
  response: ServerResponse,
  service: EngineAnswers,
  accessToken: string | undefined,
): Promise<void> {
  response.setHeader("Content-Type", "application/json");
  const route = engineRoute(incoming, accessToken);
  if (route === "proof") {
    answerEngineChallenge(incoming.headers[ENGINE_CHALLENGE_HEADER], accessToken!, response);
    incoming.resume();
    return;
  }
  if (route === undefined) {
    response.writeHead(404).end();
    return;
  }
  if (!presentsAccess(incoming, accessToken)) {
    response.writeHead(401).end(JSON.stringify({ error: "engine-access-required" }));
    return;
  }
  const answer = route === "event" ? answerEvent : answerReceipt;
  try {
    await answer(incoming, response, service);
  } catch (error) {
    response.writeHead(400).end(encodeEngineRefusal(error));
  }
}

/** What listening beside a held pipe needs; tests pass their own. */
export interface HeldPipeListening {
  listen: (socketPath: string) => Promise<void>;
  /** Whether this home's engine service answers on the held pipe. */
  ownEngineAnswers: (socketPath: string) => Promise<boolean>;
  fallback: (() => string) | undefined;
}

/**
 * The codes a listen on a Windows pipe name fails with when another process holds the name. libuv creates a pipe's first
 * instance alone, and reports a name whose holder may make more instances as EACCES or EADDRINUSE, and one whose holder
 * capped its instances and has made them all as EBUSY.
 */
const HELD_PIPE_CODES: ReadonlySet<string | undefined> = new Set(["EACCES", "EADDRINUSE", "EBUSY"]);

/** The code of the error a listen failed with. */
function listenCode(cause: unknown): string | undefined {
  return (cause as NodeJS.ErrnoException | undefined)?.code;
}

/**
 * Where to listen when the listen on `pipe` failed with `cause`: on the fallback pipe when another process holds the name
 * ({@link HELD_PIPE_CODES}) and is not this home's engine service, which a second daemon must never start beside. Any
 * other failure, and a held name with no fallback, is the start's own. Returns the pipe it listens on. A holder that
 * capped the name's instances (EBUSY) is not asked for the proof: a Node pipe server, as every Rerail engine is, never
 * caps them, and the ask would take the holder's one free instance or wait for one it never frees.
 */
export async function listenBesideHeldPipe(pipe: string, cause: unknown, listening: HeldPipeListening): Promise<string> {
  if (listening.fallback === undefined || !HELD_PIPE_CODES.has(listenCode(cause))) throw cause;
  if (listenCode(cause) !== "EBUSY" && await listening.ownEngineAnswers(pipe)) {
    throw new Error(`Rerail's engine pipe ${pipe} is in use by a running daemon; stop it with \`rerail daemon stop\` before starting another.`, { cause });
  }
  const fallback = listening.fallback();
  await listening.listen(fallback);
  return fallback;
}

/**
 * Listens on `socketPath`, and returns where it listens. A daemon killed without cleanup (`kill -9`, a crash) leaves
 * its Unix socket file behind, and binding over it fails with EADDRINUSE: when no process answers on that socket, the
 * file is removed and the bind tried once more; when one does, the error says a live daemon owns it. Windows named
 * pipes leave no file to clear; a held one moves to `pipeFallback` (`listenBesideHeldPipe`).
 */
async function listenOnSocket(
  server: Server,
  socketPath: string,
  options: Pick<EngineServiceOptions, "accessToken" | "earlierAccessTokens" | "pipeFallback">,
): Promise<string> {
  try {
    await listen(server, socketPath);
    return socketPath;
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (isNamedPipe(socketPath)) {
      return await listenBesideHeldPipe(socketPath, error, {
        listen: async path => await listen(server, path),
        ownEngineAnswers: async path => await ownEngineAnswers(path, options.accessToken, options.earlierAccessTokens),
        fallback: options.pipeFallback,
      });
    }
    if (code !== "EADDRINUSE") throw error;
    // Only a socket is a dead daemon's to clear: anything else at the path is left alone, whatever a probe would say.
    if (!(await lstat(socketPath)).isSocket()) {
      throw new Error(`Rerail's engine socket path ${socketPath} holds something that is not a socket; move it aside before starting the daemon.`, { cause: error });
    }
    if (await socketAnswers(socketPath)) {
      throw new Error(`Rerail's engine socket ${socketPath} is in use by a running daemon; stop it with \`rerail daemon stop\` before starting another.`, { cause: error });
    }
    await unlink(socketPath).catch((unlinkError: NodeJS.ErrnoException) => {
      if (unlinkError.code !== "ENOENT") throw unlinkError;
    });
    await listen(server, socketPath);
    return socketPath;
  }
}

/**
 * The walks of the repositories' other worktrees, which read only those the engine's file-system watch says may have
 * changed. An engine built before that watch has none: every walk then reads every worktree, and the log says so once.
 * `close` releases the watch.
 */
export function engineWorktreeWalks(): RepositoryWorktreeWalks {
  let treeWatch: TreeWatch | undefined;
  try {
    treeWatch = nativeTreeWatch();
  } catch (error) {
    process.stderr.write(`rerail: the engine's file-system watch failed to start: ${error instanceof Error ? error.message : String(error)}\n`);
    return new RepositoryWorktreeWalks();
  }
  if (treeWatch === undefined) {
    process.stderr.write("rerail: the engine is older than Rerail and has no file-system watch: every walk reads every other worktree\n");
  }
  return new RepositoryWorktreeWalks({ treeWatch });
}

/** A timing for each hook event, writing to `log` (`HookEventTiming`). */
function timeHookEvent(log: (line: string) => void): () => HookEventTiming {
  return () => new HookEventTiming(log);
}

/**
 * Routes a hook's event through `route` and writes its answer (`answer`). Any event but a session's end is answered in
 * its session's lane, so the steers an answer its hook no longer waited for took are the session's again before its next
 * event runs (`routeEngineEvent`). A session's end is answered once the service has let go of the session
 * (`afterSessionEnd`), as the hook that ends it may read what that left: there is no later event of the session to carry
 * a steer.
 */
async function answerEngineEvent(
  event: AdapterEvent,
  { answer, ...caller }: EventCaller & { readonly answer: HookAnswer },
  route: (caller: EventCaller) => Promise<RoutedEvent>,
): Promise<void> {
  if (event.kind !== "session-end") {
    await route({ ...caller, answer });
    return;
  }
  answer(await route(caller));
}

export async function startEngineService(options: EngineServiceOptions): Promise<EngineService> {
  if (!isNamedPipe(options.socketPath)) await preparePrivateDirectory(dirname(options.socketPath));
  const databasePath = resolvePath(options.databasePath ?? defaultRerailDatabasePath());
  // Before any runtime registers an owner: every row this service's runtimes write names it.
  const ownerLock = holdOwnerLock(databasePath);
  // Git's answer for the engine's in-process reads, asked now without holding the start: the server listens at once,
  // and a session's first events wait for no Git ask. The close ends the asks still running (`endGitAsks`).
  const gitAsks = new AbortController();
  askGitWithoutBlocking(gitAsks.signal);
  const endGitAsks = async (): Promise<void> => {
    gitAsks.abort();
    await gitAsksEnded();
  };
  const routing: EngineRoutingState = {
    runtimes: new Map(),
    runtimeKeysBySession: new Map(),
    runtimeKeysByConfiguration: new Map(),
    lastEventAt: new Map(),
    lanes: new SessionLanes(),
    pending: new Set(),
    kept: keptRuntimes(() => routing, options.needsRoom ?? memoryRoom(), options.now ?? (() => performance.now())),
    runtimeOptions: new Map(),
    suspended: new Map(),
    resumeRetries: new Map(),
    receiptWriters: new Map(),
    ownerLockId: ownerLock.id,
    databasePath,
    damage: new DatabaseDamage(),
    worktreeWalks: options.worktreeWalks ?? engineWorktreeWalks(),
    gitIgnoreMatchers: new GitIgnoreMatchers(),
    timingLog: options.timingLog,
  };
  // Walks a caller gave are the caller's to close.
  const closeWalks = options.worktreeWalks === undefined ? () => routing.worktreeWalks.close() : () => undefined;
  // Damage a waiting record write meets reaches the service's health, as an event's refusal does.
  const stopHearingDamage = onRecordWriteFailed(databasePath, error => routing.damage.report(databasePath, error) !== undefined);
  const untaken = untakenTaker(options, async (request, caller) => await routeEngineEvent(request, options, routing, caller));
  // Hooks skip a daemon an event still waits for, so a change notice of the folder lost on its way (the system dropped
  // it, or it came while the watch followed the folder again) would leave every later event waiting with no pass.
  const sweepIdleSessions = async (): Promise<void> => {
    await Promise.all([untaken.taken(), sweepIdle(routing, options, databasePath)]);
  };
  const answers: EngineAnswers = {
    ingest: async (incoming, request, { signal, answer, waits }) => {
      // Every event hooks left before this one was sent begins its check first, in its session's queue.
      await waitingFor(waits, "left-events", () => untaken.taken());
      const caller = { signal, answer, waits, readFacts: answerFactsReader(incoming, request.event, options) };
      await answerEngineEvent(request.event, caller, eventCaller => routeEngineEvent(request, options, routing, eventCaller));
    },
    recordReceipt: (receipt, configuration) => recordHandedReceipt(routing, options, receipt, configuration),
    timeHookEvent: options.timingLog === undefined ? undefined : timeHookEvent(options.timingLog),
  };
  const server = new EngineServer((incoming, response) => void answerEngineRequest(incoming, response, answers, options.accessToken));
  let socketPath = options.socketPath;
  const connections = server.states;
  const engineService: EngineService = {
    get socketPath() {
      return socketPath;
    },
    ingest: async (event, configuration) => {
      // Every event hooks left before this one was sent begins its check first, in its session's queue.
      await untaken.taken();
      return (await routeEngineEvent({ event, configuration }, options, routing)).deliveries;
    },
    untaken,
    databaseDamageObserved: () => routing.damage.observed(databasePath),
    openRuntimes: () => routing.runtimes.size,
    closeUnusedRuntimes: () => routing.kept.closeAll(),
    closeIdleSessions: sweepIdleSessions,
    resumeSession: sessionId => resumeSuspended(routing, sessionId, options.now ?? Date.now),
    async close() {
      untaken.close();
      clearInterval(idleSweep);
      for (const wait of routing.resumeRetries.values()) wait.abort();
      routing.resumeRetries.clear();
      try {
        // Every hook whose request has arrived gets its answer, with the block or steer in it, and its event is recorded,
        // the ones waiting behind a running event too. The close ends once the last of those connections has: its server
        // takes no new ones, and a request that stalls is cut off.
        const closed = Promise.withResolvers<void>();
        server.close((error) => (error ? closed.reject(error) : closed.resolve()));
        const stopLooking = cutStalledRequests(connections);
        try {
          await closed.promise;
          await Promise.allSettled(routing.pending);
        } finally {
          stopLooking();
        }
        routing.kept.stop();
        await disposeAll(routing.runtimes.values());
        // After the runtimes' stores: the last use of a writer makes what still waits for the lock, within its bound.
        for (const writer of routing.receiptWriters.values()) writer.close();
        routing.receiptWriters.clear();
      } finally {
        // No reader is left to take an answer, also when the server's or a runtime's close failed: ending the asks waits
        // for their Git to exit, never for Git to answer, and never fails.
        await endGitAsks();
        // After the last writer's close, which makes the writes still waiting: a failure of theirs is heard.
        stopHearingDamage();
        // Also when the server's or a runtime's close failed: a suspended session left open would read as live with no
        // daemon. Its lock goes once its sessions have ended, and its file stays, so a later sweep ends any session a
        // failed close left open (`OwnerLock.release`). The engine's watch thread and its handles go however the sessions'
        // close went.
        try {
          endSuspended(routing);
        } finally {
          try {
            closeWalks();
          } finally {
            ownerLock.release();
          }
        }
      }
    },
  };
  server.requestTimeout = 30_000;
  // Never keeps the process alive. Each step of a sweep reports its own failures; a rejection that still came out of one
  // would reach Node unhandled from this timer and end the daemon, so it goes to the daemon's log.
  const idleSweep = setInterval(() => void sweepIdleSessions().catch(reportIdleSweepFailure), IDLE_SWEEP_MS);
  idleSweep.unref();
  try {
    socketPath = await listenOnSocket(server, options.socketPath, options);
  } catch (error) {
    clearInterval(idleSweep);
    server.close();
    try {
      await Promise.all([...routing.runtimes.values()].map(runtime => runtime.dispose()));
    } finally {
      // First, as they never fail: what follows may.
      await endGitAsks();
      stopHearingDamage();
      closeWalks();
      ownerLock.release();
    }
    throw error;
  }
  // In the same turn as the listen, before any request is read: a session this service opens is its own.
  endAbandonedSessions(databasePath, options.idleSessionMs ?? IDLE_SESSION_MS, options.now ?? Date.now);
  recordKeptReceipts(routing);
  return engineService;
}

/**
 * Ends the sessions a daemon that ended without its stop left open in the service's database: one stopped by a machine
 * restart, its heap limit or a kill ends none of the sessions it held or had suspended while quiet, and no later daemon
 * holds them, so each read as open for good, and as owned while another process held its pid. Each ends at the idle
 * limit after it was last heard from, as the idle close would have ended it, and at the latest now
 * (`SqliteAuditControlStore.endSessionsOfEndedOwners`); then the lock files of the services that ended are removed,
 * each once no open session's row names it (`forgetFreedOwnerLocks`). A database not made yet holds none. A failure is
 * reported, and the service runs all the same.
 */
function endAbandonedSessions(databasePath: string, idleMs: number, now: () => number): void {
  if (!existsSync(databasePath)) return;
  let store: SqliteAuditControlStore | undefined;
  try {
    const controls = new SqliteAuditControlStore(databasePath);
    store = controls;
    controls.endSessionsOfEndedOwners(idleMs, now());
    forgetFreedOwnerLocks(databasePath, lockId => controls.namesOwnerLock(lockId));
  } catch (error) {
    process.stderr.write(`rerail: ending the sessions a stopped daemon left open failed: ${error instanceof Error ? error.message : String(error)}\n`);
  } finally {
    store?.close();
  }
}

/**
 * Writes `body` as the answer and says whether it reaches a client that still waits for it, decided by what the
 * connection does, never by a time limit. Refused when the connection had already closed or ended (a hook past its own
 * limit closes it), or the write failed at once (EPIPE: the daemon wrote before it read the hook's close). Else heard
 * once the answer is all handed to the connection (`finish`) with no error on it, and not when the connection closes
 * first. Node 26 also finishes an answer whose write failed as its hook closed the connection (EPIPE), which leaves that
 * error on the connection. An answer queued behind an earlier one on its connection is written on it once that one is.
 */
function answered(response: ServerResponse, body: string): AnswerFate {
  const connection = response.req.socket;
  // Closed or ended before the write: a hook past its own limit closed it.
  const gone = !connection.writable;
  const heard = new Promise<boolean>(done => {
    const onClose = (): void => done(false);
    connection.once("close", onClose);
    response.once("finish", () => {
      // A connection carries many answers: each leaves nothing on it once written.
      connection.off("close", onClose);
      done(connection.errored === null);
    });
  });
  response.end(body);
  // A write the closed connection refused leaves its error on the connection in this turn, and no finish follows.
  return { refused: gone || connection.errored !== null, heard };
}

/**
 * How long the event's request to `endpoint` waits for its answer, from the request: {@link ENGINE_ANSWER_WAIT_MS}, less
 * what a proof on the engine that came first took (`proofTookMs`), and at least 1 ms, since a socket reads 0 as no limit.
 */
function answerWaitMs(endpoint: EngineEndpoint): number {
  return endpoint.proofTookMs === undefined ? ENGINE_ANSWER_WAIT_MS : Math.max(1, ENGINE_ANSWER_WAIT_MS - endpoint.proofTookMs);
}

export async function ingestEngineEvent(
  endpoint: EngineEndpoint,
  event: AdapterEvent,
  configuration?: EngineRuntimeConfiguration,
): Promise<readonly AdapterDelivery[]> {
  return (await postEngineEvent(endpoint, event, configuration, { agent: false })).deliveries;
}

/**
 * The daemon's whole answer to `event`: its deliveries and, from a daemon that has them, the facts a hook builds the
 * session-start note and a steer's link from (`EVENT_ANSWER_HEADER`). Sent over a connection of `agent`'s, or of its own
 * (`false`) that closes after the answer. `written` is called once the request is written.
 */
export async function ingestEngineEventAnswer(
  endpoint: EngineEndpoint,
  event: AdapterEvent,
  configuration?: EngineRuntimeConfiguration,
  agent: Agent | false = false,
  written?: () => void,
): Promise<RerailEventSuccessFrame> {
  return await postEngineEvent(endpoint, event, configuration, { agent, headers: { [EVENT_ANSWER_HEADER]: String(EVENT_ANSWER_WITH_UNACCEPTED_NOTE) } }, written);
}

async function postEngineEvent(
  endpoint: EngineEndpoint,
  event: AdapterEvent,
  configuration: EngineRuntimeConfiguration | undefined,
  call: EngineCall,
  written?: () => void,
): Promise<RerailEventSuccessFrame> {
  const body = engineRequestBody(event, configuration);
  const { sent, answer } = postEngine(endpoint, call, EVENTS_PATH, body);
  // Once the whole body is handed to the connection.
  if (written !== undefined) sent.once("finish", written);
  sent.setTimeout(answerWaitMs(endpoint), () => sent.destroy(new Error("Kernel request timed out")));
  const { status, text } = await answer;
  if (status !== 200) throw failedAnswer(status, text);
  const result = decodeRerailEventResult(text);
  if (result.eventId !== event.eventId) throw new Error("Kernel response event identity mismatch");
  return result;
}

/**
 * The daemon refused the event with a code of the event protocol, so the stream's frame says it as a runtime in the
 * stream's own process would have thrown it (`eventErrorCode`): an event of a session the daemon does not hold is
 * `inactive-session`, with the runtime's own message.
 */
class EngineRefusalError extends Error {
  override readonly name = "EngineRefusalError";
  readonly code: RerailEventErrorCode;

  constructor(message: string, code: RerailEventErrorCode) {
    super(message);
    this.code = code;
  }
}

/**
 * What an event's request throws for the daemon's answer `status` with `text`: the daemon's refusal by its code when the
 * answer carries one (`decodeEngineRefusal`), else the status and the text, as from a daemon older than the code.
 */
function failedAnswer(status: number, text: string): Error {
  const refusal = decodeEngineRefusal(text);
  return refusal === undefined ? new Error(`Kernel request failed (${status}): ${text}`) : new EngineRefusalError(refusal.message, refusal.code);
}

/** What the engine socket answered a request: its status and its text. */
interface EngineAnswer {
  status: number;
  text: string;
}

/**
 * How a request reaches the engine socket: over a connection of `agent`'s, or of its own (`false`) that closes after the
 * answer, with `headers` beside its capability.
 */
interface EngineCall {
  agent: Agent | false;
  headers?: Record<string, string>;
}

/** Posts `body` to `path` on the engine socket at `endpoint`, with its capability, as `call` says. The request is the caller's to bound. */
function postEngine(endpoint: EngineEndpoint, { agent, headers }: EngineCall, path: string, body: string): { sent: ClientRequest; answer: Promise<EngineAnswer> } {
  const answer = Promise.withResolvers<EngineAnswer>();
  const sent = request(
    {
      socketPath: endpoint.socketPath,
      method: "POST",
      path,
      agent,
      headers: {
        "content-type": "application/json",
        "content-length": Buffer.byteLength(body),
        ...headers,
        ...(endpoint.accessToken === undefined ? {} : { [DAEMON_ACCESS_HEADER]: endpoint.accessToken }),
      },
    },
    (response) => {
      const chunks: Buffer[] = [];
      response.on("data", (chunk: Buffer) => chunks.push(chunk));
      response.on("error", answer.reject);
      response.on("end", () => answer.resolve({ status: response.statusCode ?? 0, text: Buffer.concat(chunks).toString("utf8") }));
    },
  );
  sent.on("error", answer.reject);
  sent.end(body);
  return { sent, answer: answer.promise };
}

/** A post to the engine socket on a link's connection (`postEngine`). */
type EnginePost = (path: string, body: string) => ReturnType<typeof postEngine>;

/**
 * Hands `receipt` to the engine service; true once it took it, recorded or kept until the write lock is given back.
 * False when it did not, so the caller records it itself: a daemon from before receipts were handed over answers it not
 * found, one that is gone refuses or drops the connection, and one whose record failed says why. `signal`, the caller's
 * end of the wait, drops the request: a daemon that reads it later still takes it.
 */
async function handEngineReceipt(
  post: EnginePost,
  receipt: SteerReceipt,
  configuration: EngineRuntimeConfiguration | undefined,
  signal?: AbortSignal,
): Promise<boolean> {
  const { sent, answer } = post(RECEIPTS_PATH, JSON.stringify(ReceiptRequestSchema.parse({ receipt, configuration })));
  const drop = (): void => void sent.destroy(new Error("The hook stopped waiting for the Rerail daemon"));
  signal?.addEventListener("abort", drop, { once: true });
  try {
    return (await answer).status === 200;
  } catch {
    return false;
  } finally {
    signal?.removeEventListener("abort", drop);
  }
}

/**
 * A hook's link to the engine service: its events, and then the receipt of a steer its answer carried when another
 * connection held the database's write lock, go over one connection kept open between them, so the receipt makes no
 * connect of its own (on Windows a connect to a pipe whose instances are all taken waits up to 30 s in Node). The
 * daemon closes a connection left idle for 5 s (Node's keep-alive), so only a receipt handed later than that connects
 * again. A connection kept open between requests never keeps the hook's process alive.
 */
export interface EngineLink {
  /** The daemon's whole answer to `event`, its facts included (`ingestEngineEventAnswer`); `written` once it is sent. */
  ingest(event: AdapterEvent, configuration?: EngineRuntimeConfiguration, written?: () => void): Promise<RerailEventSuccessFrame>;
  /**
   * Hands `receipt` to the service that answered the events (`handEngineReceipt`); false when it did not take it.
   * `signal` ends the wait for its answer.
   */
  handReceipt(receipt: SteerReceipt, configuration?: EngineRuntimeConfiguration, signal?: AbortSignal): Promise<boolean>;
}

export function engineLink(endpoint: EngineEndpoint): EngineLink {
  const agent = new Agent({ keepAlive: true });
  return {
    ingest: (event, configuration, written) => ingestEngineEventAnswer(endpoint, event, configuration, agent, written),
    handReceipt: (receipt, configuration, signal) => handEngineReceipt((path, body) => postEngine(endpoint, { agent }, path, body), receipt, configuration, signal),
  };
}
