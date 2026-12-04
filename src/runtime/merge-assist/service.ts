/**
 * Merge Assist's facade: what the runtime, the API and the CLI call for one checkout. See docs/merge-assist-v1-build.md.
 * Every conflict event a detection pass (or a dismissal) produces goes to the conflict hook (`conflict-hook.ts`).
 */
import { eq } from "drizzle-orm";
import { z } from "zod";
import { ADAPTER_CAPABILITIES, type ConflictNotice, type RerailHost } from "../../engine/adapter-contract.js";
import type { CheckoutContext } from "../../engine/catalog/repository-model.js";
import { repositoryIdentityLocationAsync } from "../../engine/catalog/repository-identity.js";
import { AutomaticRecordingRefused, lookupCheckoutAt, mergeAssistEnabled, recordCheckout, type RecordedBy } from "../../engine/catalog/repository-registry.js";
import { baseBranchAsync, currentBranchAsync, githubRepositoryOf } from "../../engine/merge-assist/branch-git.js";
import { orderConflicts } from "../../engine/merge-assist/conflicts.js";
import {
  type ConflictHookCommand,
  type GithubReadiness,
  type LastScan,
  type MergeAssistSettings,
  type MergeAssistStatus,
  lastScanSchema,
} from "../../engine/merge-assist/model.js";
import { GitReads } from "../../engine/git.js";
import type { RerailDatabase } from "../../engine/storage/database.js";
import { checkouts, repositories } from "../../engine/storage/schema.js";
import { processAlive } from "../daemon-control.js";
import { detectConflicts, STALE_BRANCH_DAYS } from "./conflict-detect.js";
import { deliveryHandler, readSettings, settingsAt, writeSettings } from "./conflict-delivery.js";
import { ConflictHook, conflictEvents, handedEvents, type ConflictFire, type ConflictHandlerContext } from "./conflict-hook.js";
import { dismissedConflict, readConflicts, recordHandlerResult, replaceConflict, type StoredConflict } from "./conflict-store.js";
import { createGithubClient, PULL_REQUEST_LIMIT, type GithubClient, type GithubRepository, type PullRequestSummary } from "./github.js";
import { commandHandler, RunningCommands } from "./hook-command.js";
import { currentNotice, forgetDelivered, markNotesDelivered, pendingNotes, type ConflictNoteOptions, type PendingNote } from "./notes.js";
import { personName } from "./people.js";
import { SignInReads } from "./sign-in.js";
import { STATE_KEYS, deleteState, isoSeconds, readState, writeState, type StateQueries } from "./state.js";

export const MERGE_ASSIST_ERROR_CODES = ["not-a-checkout", "not-found", "invalid-state", "disabled"] as const;
export type MergeAssistErrorCode = (typeof MERGE_ASSIST_ERROR_CODES)[number];

/** A request Merge Assist refuses; `code` says which, the message says why for a person. */
export class MergeAssistError extends Error {
  constructor(readonly code: MergeAssistErrorCode, message: string) {
    super(message);
    this.name = "MergeAssistError";
  }
}

export interface MergeAssistService {
  /**
   * The checkout's state and its in-flight conflicts, with `gh`'s sign-in as `gh` last said it and when. Runs `gh`
   * only while Merge Assist is on: in its answer when this process's `gh` environment has no reading kept or `gh`'s
   * sign-in changed since, and for a reading five minutes old (one a minute old while `gh` could not tell) in the
   * background for the next status, or in its answer where the process answers once.
   */
  status(checkoutPath: string): Promise<MergeAssistStatus>;
  /**
   * Turn Merge Assist on or off for the checkout's repository. Off fires `closed` for every open conflict, then clears
   * every checkout's conflicts and scans, which sessions were handed their notes, and the repository's `gh` readiness.
   */
  setEnabled(checkoutPath: string, enabled: boolean, by?: RecordedBy): Promise<MergeAssistStatus>;
  /** Find the checkout's in-flight conflicts now, with the open pull requests listed afresh. */
  scan(checkoutPath: string, by?: RecordedBy): Promise<MergeAssistStatus>;
  /** Dismiss an open in-flight conflict as not a conflict: a person's change, which callers check is a person's. */
  dismissConflict(checkoutPath: string, conflictId: string, by?: RecordedBy): Promise<MergeAssistStatus>;
  /** The person's settings for the checkout's repository: the conflict hook command. Reads only. */
  settings(checkoutPath: string): Promise<MergeAssistSettings>;
  /** Change the person's settings for the checkout's repository; a field left out stays, `hook: null` removes the command. */
  updateSettings(checkoutPath: string, change: MergeAssistSettingsChange, by?: RecordedBy): Promise<MergeAssistStatus>;
  /**
   * What a status of the checkout compares to tell that `gh`'s sign-in changed: this process's `gh` environment and its
   * hosts file's stamp, read with one stat and no process, so a login, logout, switch or refresh made with `gh` moves
   * it. Empty where a status runs no `gh`: Merge Assist off for the checkout's repository, a repository not on GitHub,
   * a checkout not recorded. The dashboard's change stream reads it at each beat, so an open page reads the status then.
   */
  signInStamp(checkoutPath: string): Promise<string>;
}

/** A change to the person's Merge Assist settings for a repository. */
export interface MergeAssistSettingsChange {
  readonly hook?: ConflictHookCommand | null;
}

/** What a session's runtime asks of Merge Assist, besides the facade. Each does nothing while Merge Assist is off. */
export interface MergeAssistRuntime extends MergeAssistService {
  /** A session started in the checkout: scan it for in-flight conflicts. */
  openSession(checkoutPath: string, host: RerailHost, sessionId: string): Promise<void>;
  /**
   * The notes for the session it has not been handed, leaving out items whose marks are in `inFlight`, for a session
   * whose host is `host` (whether it draws a status line decides whether the person's line carries the conflict's
   * line). Reads only.
   */
  pendingNotes(sessionId: string, checkoutPath: string, inFlight?: ReadonlySet<string>, host?: RerailHost): PendingNote[];
  /** Record notes as handed to the session, once a delivery took them. */
  markNotesDelivered(sessionId: string, checkoutPath: string, marks: readonly string[]): void;
  /**
   * Resolves once no conflict's agent note in the checkout waits for the person's hook command: at once without one,
   * else when each held note's command answers or its note wait passes. A note a later pass holds meanwhile extends
   * the wait, so a caller with a bound races this with its own timer.
   */
  notesReleased(checkoutPath: string): Promise<void>;
  /** Whether the person's hook command may hold the checkout's conflict notes: one is set. */
  hookHoldsNotes(checkoutPath: string): boolean;
  /** A queued note's person's line as it reads now, from the conflict as stored (the hook's status included). Reads only. */
  conflictNotice(checkoutPath: string, notice: ConflictNotice, host?: RerailHost): ConflictNotice;
  /**
   * The agent edited files in the checkout: find its in-flight conflicts again, at most once per
   * {@link CONFLICT_DETECT_INTERVAL_MS} per checkout. `sessionId` is the session whose edit it was, on `host`: the
   * conflict hook hears it. Resolves to whether it ran; the conflict hook's handlers run after, in the background.
   */
  detectAfterEdit(checkoutPath: string, sessionId?: string | null, host?: RerailHost): Promise<boolean>;
  /**
   * Hear when a checkout's sessions may have something new to take: a conflict event, or a hook handler's answer.
   * Returns the call that stops listening.
   */
  onConflictsChanged(listener: (checkoutPath: string) => void): () => void;
  /** Resolves once the conflict hook's handlers and the reads of `gh`'s sign-in running now have finished. */
  settled(): Promise<void>;
  /**
   * Stop: no conflict event is handed to the hook any more, and a handler that answers later records nothing. Every
   * hook command still running gets SIGTERM on its process group, then SIGKILL after a short grace. Waits at most
   * `waitMs` in all for the handlers, scans and detection passes running now: a pass that ends meanwhile stores what it
   * found, as one that ended before the stop did. The events of what is stored from the stop on (a pass, a dismissal,
   * Merge Assist turned off), and those a turn-off took and had not handed yet, are kept in the database (by a stop with
   * no wait, while no other process holds its write lock), and the next change in that checkout, in this process or
   * another, hands them to the hook before its own. A pass still running after the wait ends at its next Git read and
   * stores nothing, and the stop resolves once the Git it ended has exited, so none runs on in the checkout. It does not
   * wait for a pass's other work, such as a file read on a drive that stopped answering: that pass ends by itself later,
   * and stores nothing and starts no Git.
   */
  stop(waitMs?: number): Promise<void>;
}

export interface MergeAssistServiceOptions {
  /** The Rerail database, or how to open it on first use (a daemon creates none until asked to). */
  readonly database: RerailDatabase | (() => RerailDatabase);
  /** By default the person's `gh` (`createGithubClient`). */
  readonly github?: GithubClient;
  readonly now?: () => number;
  readonly env?: NodeJS.ProcessEnv;
  /** The most a conflict's agent note waits for the person's hook command (`NOTE_WAIT_MS` by default). */
  readonly noteWaitMs?: number;
  /**
   * The process answers once and ends (the CLI): a status read that starts reading `gh`'s sign-in again shows what it
   * says, since no later read in the process would.
   */
  readonly answersOnce?: boolean;
}

/** A scan marked running for longer than this, or by a process that is gone, was cut short; another may start. */
const SCAN_STALE_MS = 10 * 60_000;
/** The least time between two detections of a checkout's conflicts after the agent's edits. */
export const CONFLICT_DETECT_INTERVAL_MS = 30_000;
/** How long a listing of open pull requests is reused for detecting conflicts; a scan lists them afresh. */
const PULLS_REUSE_MS = 5 * 60_000;
/** The grace a hook command still running at stop gets after SIGTERM before SIGKILL (at most half the stop's wait). */
const STOP_KILL_GRACE_MS = 500;

/** A scan running in some process: since when, and which process claimed it. */
const scanningSchema = z.object({ since: z.number(), pid: z.number().int() });
type ScanMark = z.infer<typeof scanningSchema>;

/**
 * The open pull requests as listed, or null when they could not be read (remote-tracking branches stand in), and what
 * the listing could not cover, one sentence each.
 */
interface PullListing {
  readonly pulls: readonly PullRequestSummary[] | null;
  readonly problems: readonly string[];
  /** The login `gh` listed them with; null when it did not. */
  readonly login?: string | null;
}

/** What a scan says when open pull requests could not be read: recently committed remote-tracking branches stood in. */
const INSTEAD = `so remote-tracking branches committed in the last ${STALE_BRANCH_DAYS} days were compared instead of open pull requests.`;

/** Why `gh` could not list a GitHub repository's open pull requests, by its readiness. */
const UNREAD_PULLS: Partial<Record<GithubReadiness["state"], string>> = {
  missing: `gh is not installed, ${INSTEAD}`,
  "signed-out": `gh is not signed in to GitHub, ${INSTEAD}`,
  unavailable: `Rerail could not read gh's sign-in (it did not answer in time or failed), ${INSTEAD}`,
};

/** A checkout conflict events are fired in. */
type FiredCheckout = Pick<CheckoutContext, "checkoutPath" | "repositoryKey">;

/**
 * Runs `work` with the busy wait of `database`'s open connection off: a write fails at once (SQLITE_BUSY) while another
 * connection holds the write lock, where it would wait for the lock up to `busy_timeout` on the thread. The wait is put
 * back after.
 */
function withoutBusyWait(database: RerailDatabase, work: () => void): void {
  const busyTimeout = Number(database.$client.pragma("busy_timeout", { simple: true }));
  database.$client.pragma("busy_timeout = 0");
  try {
    work();
  } finally {
    database.$client.pragma(`busy_timeout = ${busyTimeout}`);
  }
}

class DatabaseMergeAssist implements MergeAssistRuntime {
  readonly #options: MergeAssistServiceOptions;
  readonly #now: () => number;
  /** The conflict hook: delivery and the person's command. */
  readonly #hook: ConflictHook;
  /** The person's hook commands running for this Merge Assist, which {@link stop} ends. */
  readonly #commands = new RunningCommands();
  #database: RerailDatabase | undefined;
  #github: GithubClient | undefined;
  /** Scans running in this process, by checkout, with the mark each claimed; a second request joins the first. */
  readonly #scans = new Map<string, { work: Promise<void>; mark: ScanMark }>();
  /** `gh`'s sign-in per repository: read for each listing and when it changed, shown by a status as last read. */
  readonly #signIn: SignInReads;
  /** When this process last found a checkout's conflicts after an edit, by checkout. */
  readonly #detectedAt = new Map<string, number>();
  /** The open pull requests this process last listed, by repository, and when. */
  readonly #pulls = new Map<string, { at: number; listing: Promise<PullListing> }>();
  /** Who hears that a checkout's sessions may have something new to take. */
  readonly #listeners = new Set<(checkoutPath: string) => void>();
  /** Set once stopped: the database may be closing, so the hook's late answers are dropped. */
  #stopped = false;
  /**
   * Each Git read of the detection passes in this process, scans or not, and of a session's or an edit's locating of
   * its checkout. {@link stop} stops them once its wait is over: a read running ends with its Git, no other starts, and
   * a pass stores nothing. While they are not stopped, the database is open: its owner closes it once the stop has
   * resolved, or as soon as a stop with no wait returns, which stops them in its call.
   */
  readonly #reads = new GitReads();
  /**
   * The sessions' scans and the edits' detections running now, each from when it was asked, its locating of the
   * checkout included: {@link stop} waits for them.
   */
  readonly #hookWork = new Set<Promise<unknown>>();
  /** The events of each checkout a turn-off took from the store and has not handed to the hook yet. */
  readonly #taken = new Set<{ path: string; fires: ConflictFire[] }>();

  constructor(options: MergeAssistServiceOptions) {
    this.#options = options;
    this.#now = options.now ?? Date.now;
    this.#hook = new ConflictHook([deliveryHandler, commandHandler(this.#commands)], options.noteWaitMs);
    this.#signIn = new SignInReads({
      database: () => this.#db,
      github: () => this.#githubClient,
      now: this.#now,
      answersOnce: options.answersOnce === true,
      stopped: () => this.#stopped,
    });
  }

  get #db(): RerailDatabase {
    const { database } = this.#options;
    this.#database ??= typeof database === "function" ? database() : database;
    return this.#database;
  }

  get #githubClient(): GithubClient {
    this.#github ??= this.#options.github ?? createGithubClient(this.#options.env === undefined ? {} : { env: this.#options.env });
    return this.#github;
  }

  /**
   * The Git checkout at `checkoutPath`. A read (`by` undefined) locates it with one Git process off the thread, so the
   * daemon answers hooks while it runs, and looks up the checkout recorded at that location. A change records it with
   * `recordCheckout` as whoever asks for it (`by`): a person's change records it as `rerail start` does, a coding agent's
   * as a session start does, so its settings and conflicts have a recorded owner. That record locates the checkout again
   * with a Git process on the thread.
   */
  async #checkout(checkoutPath: string, by: RecordedBy | undefined): Promise<CheckoutContext> {
    // A folder that is gone is no checkout.
    const location = await repositoryIdentityLocationAsync(checkoutPath).catch(() => undefined);
    if (location?.git !== true) throw new MergeAssistError("not-a-checkout", `Merge Assist works in a Git checkout, and ${checkoutPath} is not one.`);
    const checkout = by !== undefined ? this.#recorded(checkoutPath, by) : lookupCheckoutAt(this.#db, location);
    if (checkout === undefined) {
      throw new MergeAssistError(
        "not-a-checkout",
        `Rerail has not recorded the checkout at ${checkoutPath} yet: turn Merge Assist on there, or start a coding agent session there.`,
      );
    }
    return checkout;
  }

  /**
   * The checkout at `checkoutPath` recorded `by` whoever asks; one a coding agent's recording leaves as it is, whose
   * recorded row its clone id file no longer names ({@link AutomaticRecordingRefused}), is a refusal Merge Assist
   * answers with that reason, not a failure.
   */
  #recorded(checkoutPath: string, by: RecordedBy): CheckoutContext {
    try {
      return recordCheckout(this.#db, checkoutPath, by, this.#now());
    } catch (error) {
      if (error instanceof AutomaticRecordingRefused) throw new MergeAssistError("invalid-state", error.message);
      throw error;
    }
  }

  async #enabledCheckout(checkoutPath: string, by: RecordedBy): Promise<CheckoutContext> {
    const checkout = await this.#checkout(checkoutPath, by);
    if (!mergeAssistEnabled(this.#db, checkout.repositoryKey)) {
      throw new MergeAssistError("disabled", "Merge Assist is off for this repository; a person turns it on on the Merge Assist page or with rerail merge-assist on.");
    }
    return checkout;
  }

  /**
   * The recorded Git checkout at `checkoutPath` when Merge Assist is on for its repository. Git runs off the thread,
   * and {@link stop} ends it as it ends a pass's reads and waits for it, so the database is open for the lookup.
   */
  async #activeCheckout(checkoutPath: string): Promise<CheckoutContext | undefined> {
    const location = await this.#reads.run(signal => repositoryIdentityLocationAsync(checkoutPath, signal));
    const checkout = location.git ? lookupCheckoutAt(this.#db, location) : undefined;
    return checkout === undefined || !mergeAssistEnabled(this.#db, checkout.repositoryKey) ? undefined : checkout;
  }

  /**
   * Runs a session's or an edit's `work` where {@link stop} waits for it, its locating of the checkout included, as for
   * a scan or detection that had begun when the stop came.
   */
  #duringHook<T>(work: () => Promise<T>): Promise<T> {
    const running = work();
    this.#hookWork.add(running);
    const forget = (): void => {
      this.#hookWork.delete(running);
    };
    running.then(forget, forget);
    return running;
  }

  /** Tell the listeners the checkout's sessions may have something new to take. */
  #emit(checkoutPath: string): void {
    for (const listener of this.#listeners) {
      try {
        listener(checkoutPath);
      } catch (error) {
        process.stderr.write(`rerail: a Merge Assist listener failed: ${error instanceof Error ? error.message : String(error)}\n`);
      }
    }
  }

  /**
   * Hand conflict events in the checkout to the conflict hook's handlers, which run in the background. `branches` is the
   * checkout's branch and base branch, read by the caller before it changed the store, so the notes' holds are
   * registered as the change lands.
   */
  #fire(
    checkout: FiredCheckout,
    fires: readonly ConflictFire[],
    session: { id: string; host: RerailHost | null } | null,
    branches: { readonly branch: string | null; readonly base: string | null },
  ): void {
    if (fires.length === 0 || this.#stopped) return;
    const root = checkout.checkoutPath;
    const context: ConflictHandlerContext = {
      checkout: { path: root, repositoryKey: checkout.repositoryKey, ...branches },
      session,
      settings: readSettings(this.#db, checkout.repositoryKey),
      env: this.#options.env ?? process.env,
      now: this.#now,
      deliver: () => this.#emit(root),
    };
    this.#hook.fire(fires, context, (conflictId, result) => {
      if (this.#stopped) return;
      this.#db.transaction(tx => recordHandlerResult(tx, root, conflictId, result, this.#now()), { behavior: "immediate" });
    });
  }

  /**
   * The events to hand the hook for a change in the checkout that makes `fires` over the conflicts the store held
   * (`before`), asked in the change's transaction: none while stopping (`#fire` hands nothing then), whose events are
   * kept for the next change to hand.
   */
  #handed(tx: StateQueries, checkoutPath: string, before: readonly StoredConflict[], fires: readonly ConflictFire[]): ConflictFire[] {
    return handedEvents(tx, { checkoutPath, before, fires, muted: this.#stopped, now: this.#now() });
  }

  /** The checkout's scan mark when a live scan holds it: fresh, and claimed by a process that is still running. */
  #liveMark(db: StateQueries, checkoutPath: string): ScanMark | undefined {
    const mark = readState(db, STATE_KEYS.scanning(checkoutPath), scanningSchema);
    return mark !== undefined && this.#now() - mark.since < SCAN_STALE_MS && processAlive(mark.pid) ? mark : undefined;
  }

  /** Whether a scan of the checkout runs in this process or, by its live mark, in another. */
  #scanning(checkoutPath: string): boolean {
    return this.#scans.has(checkoutPath) || this.#liveMark(this.#db, checkoutPath) !== undefined;
  }

  /**
   * Remove the checkout's scan mark if it is still `mark`; nothing once the database is closed. Unless `waitForLock`,
   * it fails at once while another connection holds the write lock (`withoutBusyWait`).
   */
  #releaseMark(checkoutPath: string, mark: ScanMark, waitForLock = true): void {
    const database = this.#database;
    if (database?.$client.open !== true) return;
    const key = STATE_KEYS.scanning(checkoutPath);
    const release = (): void => database.transaction(tx => {
      const current = readState(tx, key, scanningSchema);
      if (current?.since === mark.since && current.pid === mark.pid) deleteState(tx, key);
    }, { behavior: "immediate" });
    if (waitForLock) release();
    else withoutBusyWait(database, release);
  }

  /**
   * Scan the checkout once at a time across processes; a request while one runs joins it here, or leaves it be elsewhere.
   * `session` is the session that asked for it, if any: the conflict hook hears it.
   */
  #scanOnce(checkout: CheckoutContext, session: { id: string; host: RerailHost | null } | null = null): Promise<void> {
    const path = checkout.checkoutPath;
    const running = this.#scans.get(path);
    if (running !== undefined) return running.work;
    const mark: ScanMark = { since: this.#now(), pid: process.pid };
    const claimed = this.#db.transaction(tx => {
      if (this.#liveMark(tx, path) !== undefined) return false;
      writeState(tx, STATE_KEYS.scanning(path), mark, this.#now());
      return true;
    }, { behavior: "immediate" });
    if (!claimed) return Promise.resolve();
    const work = (async () => {
      try {
        await this.#detect(checkout, session, true);
      } finally {
        this.#scans.delete(path);
        this.#releaseMark(path, mark);
      }
    })();
    this.#scans.set(path, { work, mark });
    return work;
  }

  /**
   * The open pull requests once `gh`'s readiness is read: unread (null) unless signed in, with why, and what the listing
   * left out.
   */
  async #listPulls(repository: GithubRepository, readiness: GithubReadiness): Promise<PullListing> {
    if (readiness.state !== "signed-in") {
      const problem = UNREAD_PULLS[readiness.state];
      return { pulls: null, problems: problem === undefined ? [] : [problem] };
    }
    const { pulls, truncated } = await this.#githubClient.openPullRequests(repository);
    return { pulls, problems: truncated ? [`Only the ${PULL_REQUEST_LIMIT} newest open pull requests were compared.`] : [], login: readiness.login };
  }

  /**
   * The open pull requests for detecting conflicts: the listing of the last five minutes unless `fresh`, else read now,
   * from `gh`'s sign-in as kept unless it is due or moved, or `fresh` (sign-in.ts). Unread (null) for a repository not
   * on GitHub, which is no problem, or when `gh` could not list them, which is.
   */
  #openPulls(checkout: CheckoutContext, fresh: boolean): Promise<PullListing> {
    const repository = githubRepositoryOf(checkout.repositoryKey);
    if (repository === null) return Promise.resolve({ pulls: null, problems: [] });
    const cached = this.#pulls.get(checkout.repositoryKey);
    if (!fresh && cached !== undefined && this.#now() - cached.at < PULLS_REUSE_MS) return cached.listing;
    const list = async (readiness: GithubReadiness): Promise<PullListing> => await this.#listPulls(repository, readiness);
    const listing = this.#signIn.listed(checkout.repositoryKey, fresh, list)
      .catch((error: unknown): PullListing => ({
        pulls: null,
        problems: [`Rerail could not list open pull requests (${error instanceof Error ? error.message : String(error)}), ${INSTEAD}`],
      }));
    this.#pulls.set(checkout.repositoryKey, { at: this.#now(), listing });
    return listing;
  }

  /**
   * Find the checkout's in-flight conflicts for `session` (null outside a session), then hand the pass's events to the
   * conflict hook, without waiting for its handlers. A scan (`scan`) lists the pull requests afresh and records itself
   * as the checkout's last scan. {@link stop} waits for it, and ends its Git reads once its wait is over.
   */
  async #detect(checkout: CheckoutContext, session: { id: string; host: RerailHost | null } | null, scan = false): Promise<void> {
    const { pulls, problems, login = null } = await this.#openPulls(checkout, scan);
    // The stop's wait ended while `gh` answered: the database may be closed. Within the wait, the pass runs and stores
    // what it finds, as a pass that had begun when the stop came does, and its events are kept (`#handed`).
    if (this.#reads.stopped) return;
    const detected = await detectConflicts({
      database: this.#db, checkout, pulls, login, now: this.#now, reads: this.#reads,
      events: (tx, before, after) => this.#handed(tx, checkout.checkoutPath, before, conflictEvents(before, after)),
    });
    if (detected === null) return;
    if (scan) {
      const last: LastScan = { at: isoSeconds(this.#now()), peers: detected.peers, problems: [...problems, ...detected.problems] };
      this.#db.transaction(tx => {
        if (mergeAssistEnabled(tx, checkout.repositoryKey)) writeState(tx, STATE_KEYS.scan(checkout.checkoutPath), last, this.#now());
      }, { behavior: "immediate" });
    }
    this.#fire(checkout, detected.fires, session, detected.checkout);
  }

  /** The checkout's branch (null while detached) and its base branch's short name, as the conflict hook hears them. */
  async #branches(root: string): Promise<{ branch: string | null; base: string | null }> {
    const [branch, base] = await Promise.all([currentBranchAsync(root), baseBranchAsync(root)]);
    return { branch, base: base?.name ?? null };
  }

  async status(checkoutPath: string): Promise<MergeAssistStatus> {
    const checkout = await this.#checkout(checkoutPath, undefined);
    const db = this.#db;
    const root = checkout.checkoutPath;
    const enabled = mergeAssistEnabled(db, checkout.repositoryKey);
    const branches = this.#branches(root);
    // gh's hosts file is waited for no longer than the status's own Git reads (sign-in.ts).
    const [{ branch, base }, github] = await Promise.all([branches, this.#signIn.shown(checkout.repositoryKey, enabled, branches)]);
    return {
      repositoryKey: checkout.repositoryKey,
      checkout: root,
      branch,
      baseBranch: base,
      enabled,
      settings: readSettings(db, checkout.repositoryKey),
      readiness: { github },
      scanning: this.#scanning(root),
      lastScan: readState(db, STATE_KEYS.scan(root), lastScanSchema) ?? null,
      conflicts: orderConflicts(readConflicts(db, root).map(entry => entry.conflict)),
    };
  }

  async signInStamp(checkoutPath: string): Promise<string> {
    // The dashboard's change stream asks at each beat with the path Rerail recorded: its row answers with no Git. Any
    // other spelling of the checkout is located through Git, off the thread.
    const recorded = this.#db.select({ key: checkouts.repositoryKey }).from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get()?.key;
    const repositoryKey = recorded ?? (await this.#activeCheckout(checkoutPath))?.repositoryKey;
    return repositoryKey === undefined || !mergeAssistEnabled(this.#db, repositoryKey) ? "" : await this.#signIn.stamp(repositoryKey);
  }

  /**
   * Clear what Merge Assist found in every checkout of the repository, dismissals included, which sessions were handed
   * those conflicts' notes (so one found again is told again), and its `gh` readiness; the person's settings stay.
   * Returns each checkout's events to hand the hook: `closed` for each conflict that was open (`#handed`).
   */
  #clearRepository(tx: StateQueries, repositoryKey: string): Array<{ path: string; fires: ConflictFire[] }> {
    deleteState(tx, STATE_KEYS.github(repositoryKey));
    const cleared = tx.select({ path: checkouts.checkoutPath }).from(checkouts).where(eq(checkouts.repositoryKey, repositoryKey)).all().map(({ path }) => {
      const stored = readConflicts(tx, path);
      deleteState(tx, STATE_KEYS.scan(path));
      deleteState(tx, STATE_KEYS.conflicts(path));
      return { path, stored };
    });
    forgetDelivered(tx, new Set(cleared.flatMap(({ stored }) => stored.map(entry => entry.conflict.id))), this.#now());
    return cleared.map(({ path, stored }) => ({
      path, fires: this.#handed(tx, path, stored, stored.filter(entry => entry.conflict.status === "open").map(conflict => ({ event: "closed", conflict }))),
    }));
  }

  async setEnabled(checkoutPath: string, enabled: boolean, by: RecordedBy = "person"): Promise<MergeAssistStatus> {
    const checkout = await this.#checkout(checkoutPath, by);
    const { repositoryKey } = checkout;
    const cleared = this.#db.transaction(tx => {
      tx.update(repositories).set({ mergeAssist: enabled, updatedAt: this.#now() })
        .where(eq(repositories.repositoryKey, repositoryKey)).run();
      return enabled ? [] : this.#clearRepository(tx, repositoryKey);
    }, { behavior: "immediate" });
    this.#pulls.delete(repositoryKey);
    // Every conflict open when Merge Assist went off is closed: the hook hears it once, as for one no longer found. A
    // stop that comes while the branches are read keeps the events not handed yet (`#keepTaken`).
    const taken = cleared.filter(({ fires }) => fires.length > 0);
    for (const entry of taken) this.#taken.add(entry);
    for (const entry of taken) {
      const branches = await this.#branches(entry.path);
      if (this.#stopped) break;
      this.#taken.delete(entry);
      this.#fire({ checkoutPath: entry.path, repositoryKey }, entry.fires, null, branches);
    }
    return await this.status(checkout.checkoutPath);
  }

  async scan(checkoutPath: string, by: RecordedBy = "person"): Promise<MergeAssistStatus> {
    const checkout = await this.#enabledCheckout(checkoutPath, by);
    await this.#scanOnce(checkout);
    return await this.status(checkout.checkoutPath);
  }

  async dismissConflict(checkoutPath: string, conflictId: string, by: RecordedBy = "person"): Promise<MergeAssistStatus> {
    const checkout = await this.#enabledCheckout(checkoutPath, by);
    const root = checkout.checkoutPath;
    const [name, branches] = await Promise.all([personName(root), this.#branches(root)]);
    // Found, checked and replaced in one transaction: of two dismissals at once, one changes the conflict and fires
    // `closed`; the other finds it dismissed.
    const fires = this.#db.transaction(tx => {
      const before = readConflicts(tx, root);
      const stored = before.find(entry => entry.conflict.id === conflictId);
      if (stored === undefined) throw new MergeAssistError("not-found", `This checkout has no conflict ${conflictId}.`);
      if (stored.conflict.status !== "open") throw new MergeAssistError("invalid-state", `Conflict ${conflictId} is already dismissed.`);
      const entry = dismissedConflict(stored, name, this.#now());
      replaceConflict(tx, root, entry, this.#now());
      return this.#handed(tx, root, before, [{ event: "closed", conflict: entry }]);
    }, { behavior: "immediate" });
    this.#fire(checkout, fires, null, branches);
    return await this.status(root);
  }

  async settings(checkoutPath: string): Promise<MergeAssistSettings> {
    return readSettings(this.#db, (await this.#checkout(checkoutPath, undefined)).repositoryKey);
  }

  async updateSettings(checkoutPath: string, change: MergeAssistSettingsChange, by: RecordedBy = "person"): Promise<MergeAssistStatus> {
    const checkout = await this.#checkout(checkoutPath, by);
    this.#db.transaction(tx => {
      const settings = readSettings(tx, checkout.repositoryKey);
      writeSettings(tx, checkout.repositoryKey, { hook: change.hook === undefined ? settings.hook : change.hook }, this.#now());
    }, { behavior: "immediate" });
    return await this.status(checkout.checkoutPath);
  }

  async detectAfterEdit(checkoutPath: string, sessionId: string | null = null, host?: RerailHost): Promise<boolean> {
    const session = sessionId === null ? null : { id: sessionId, host: host ?? null };
    return await this.#duringHook(() => this.#detectAfterEdit(checkoutPath, session));
  }

  /** {@link detectAfterEdit}, which {@link stop} waits for. */
  async #detectAfterEdit(checkoutPath: string, session: { id: string; host: RerailHost | null } | null): Promise<boolean> {
    const checkout = await this.#activeCheckout(checkoutPath);
    if (checkout === undefined) return false;
    const last = this.#detectedAt.get(checkout.checkoutPath);
    if (last !== undefined && this.#now() - last < CONFLICT_DETECT_INTERVAL_MS) return false;
    this.#detectedAt.set(checkout.checkoutPath, this.#now());
    await this.#detect(checkout, session);
    return true;
  }

  async openSession(checkoutPath: string, host: RerailHost, sessionId: string): Promise<void> {
    await this.#duringHook(async () => {
      const checkout = await this.#activeCheckout(checkoutPath);
      if (checkout !== undefined) await this.#scanOnce(checkout, { id: sessionId, host });
    });
  }

  /** How a session on `host` takes the checkout's conflict notes: whether the host draws the footer. */
  #noteOptions(host: RerailHost | undefined): ConflictNoteOptions {
    return { statusLine: host === undefined || ADAPTER_CAPABILITIES[host].statusLine };
  }

  pendingNotes(sessionId: string, checkoutPath: string, inFlight: ReadonlySet<string> = new Set(), host?: RerailHost): PendingNote[] {
    return pendingNotes(this.#db, sessionId, checkoutPath, inFlight, {
      ...this.#noteOptions(host), awaiting: this.#hook.awaiting(checkoutPath),
    });
  }

  markNotesDelivered(sessionId: string, checkoutPath: string, marks: readonly string[]): void {
    markNotesDelivered(this.#db, sessionId, checkoutPath, marks, this.#now());
  }

  conflictNotice(checkoutPath: string, notice: ConflictNotice, host?: RerailHost): ConflictNotice {
    return currentNotice(this.#db, checkoutPath, notice, this.#noteOptions(host));
  }

  async notesReleased(checkoutPath: string): Promise<void> {
    await this.#hook.released(checkoutPath);
  }

  hookHoldsNotes(checkoutPath: string): boolean {
    return settingsAt(this.#db, checkoutPath).hook !== null;
  }

  onConflictsChanged(listener: (checkoutPath: string) => void): () => void {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  }

  async settled(): Promise<void> {
    await Promise.all([this.#hook.settled(), this.#signIn.settled()]);
  }

  async stop(waitMs = 2_000): Promise<void> {
    this.#stopped = true;
    this.#listeners.clear();
    // No queued handler starts from now on, so none starts a command after the running ones are ended.
    this.#hook.stop();
    // The hook hears no event from now on. With no wait, the events a turn-off has not handed yet are kept now.
    if (waitMs <= 0) this.#keepTaken(false);
    // With no wait, the passes end in this call, before it awaits anything: its caller may close the database as soon
    // as it returns, as `DatabaseApiStores.close()` does. Nor does it wait for another process's write lock.
    if (waitMs <= 0) void this.#endPasses(false);
    const started = Date.now();
    await this.#commands.stop(Math.min(STOP_KILL_GRACE_MS, waitMs / 2));
    const commandsEnded = Date.now();
    // With a wait, once the hook commands are ended, since keeping them waits for another process's write lock. A
    // turn-off whose branch read answers meanwhile hands nothing and leaves them taken (`setEnabled`).
    if (waitMs > 0) this.#keepTaken(true);
    // The keep's wait for the lock is not taken from the passes' wait: they get `waitMs` from the stop, less the time
    // the commands took to end.
    const timer = Promise.withResolvers<void>();
    const timeout = setTimeout(timer.resolve, Math.max(0, waitMs - (commandsEnded - started)));
    const running = [this.#hook.settled(), ...this.#hookWork, ...[...this.#scans.values()].map(scan => scan.work)];
    try {
      // A scan or detection that ends meanwhile stores what it found, as one that ended before the stop did.
      await Promise.race([Promise.allSettled(running), timer.promise]);
    } finally {
      clearTimeout(timeout);
    }
    await this.#endPasses(waitMs > 0);
  }

  /**
   * Keeps the events turn-offs took and have not handed under each checkout's `unheard` key, for the next change there,
   * once, waiting for another connection's write lock only if `waitForLock`. While another connection holds the lock
   * past the busy wait, or at all with none, they are not kept, and the stop says so.
   */
  #keepTaken(waitForLock: boolean): void {
    const taken = [...this.#taken];
    this.#taken.clear();
    if (taken.length === 0) return;
    const keep = (): void => this.#db.transaction(tx => {
      for (const { path, fires } of taken) handedEvents(tx, { checkoutPath: path, before: readConflicts(tx, path), fires, muted: true, now: this.#now() });
    }, { behavior: "immediate" });
    try {
      if (waitForLock) keep();
      else withoutBusyWait(this.#db, keep);
    } catch (error) {
      process.stderr.write(`rerail: Merge Assist could not keep the conflict events it had not handed: ${error instanceof Error ? error.message : String(error)}\n`);
    }
  }

  /**
   * Ends every pass still running at its next Git read, so it stores nothing, and gives up the scan marks of the scans
   * among them while the database is open, so the next process scans at once, waiting for another connection's write
   * lock only if `waitForLock`. Resolves once the Git it ended has exited, so none runs on in the checkout, and not once
   * the passes have: a file read on a drive that stopped answering would hold one until the drive answers. Such a pass
   * ends by itself later: it stores nothing, starts no Git, and gives up its scan mark only while the database is open
   * (`#releaseMark`).
   */
  #endPasses(waitForLock = true): Promise<void> {
    const ended = this.#reads.stop();
    for (const [path, { mark }] of this.#scans) {
      try {
        this.#releaseMark(path, mark, waitForLock);
      } catch (error) {
        // Another connection held the write lock, past the busy wait or with none: the mark goes stale once this
        // process ends, as a mark left by a process that ended without its stop does.
        process.stderr.write(`rerail: Merge Assist could not give up its scan of ${path}: ${error instanceof Error ? error.message : String(error)}\n`);
      }
    }
    return ended;
  }
}

/**
 * Merge Assist over one database. It runs `gh` only to list open pull requests, reading its sign-in first under the
 * same rules as a status (a scan always), and the person's hook command on conflict events; a status read runs
 * neither, apart from reading `gh`'s sign-in while Merge Assist is on when none is kept or it changed, or once the kept
 * one is five minutes old (a minute while `gh` could not tell), off the answer where a later status will show it
 * (sign-in.ts), and nothing while it is off.
 */
export function createMergeAssistService(options: MergeAssistServiceOptions): MergeAssistRuntime {
  return new DatabaseMergeAssist(options);
}
