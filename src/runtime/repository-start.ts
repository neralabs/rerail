import { existsSync } from "node:fs";
import { basename } from "node:path";
import { and, asc, eq, getTableName, inArray, sql } from "drizzle-orm";
import { defaultRerailDatabasePath, openRerailDatabase, type RerailDatabase } from "../engine/storage/database.js";
import { rerailRunsIn, type CheckoutContext, type EffectiveRule, type RepositoryKey, type RepositoryStartState, type RepositoryStatus } from "../engine/catalog/repository-model.js";
import { idRefusedNotice, readCloneIdAt, repositoryFolderName, repositoryIdentityLocation, type RepositoryIdentityLocation } from "../engine/catalog/repository-identity.js";
import { isHomeFolder, physicalPath } from "../engine/catalog/checkout-control.js";
import {
  checkoutAcceptance,
  checkoutStatus,
  cliRecordedBy,
  createCheckoutResolver,
  lookupCheckout,
  lookupCheckoutAt,
  locationNow,
  placedCheckout,
  resolverPlaced,
  nestedCheckouts,
  parentCheckouts,
  recordCheckout,
  refuseUnacceptedForAgent,
  shownCheckoutStatus,
  spelledCheckout,
  startEverRecorded,
  startedRepositoryNames,
} from "../engine/catalog/repository-registry.js";
import { listRepositoryRules } from "../engine/catalog/rule-configuration.js";
import { loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { sessionRuleCatalog } from "../engine/catalog/packs-file/checkout-packs.js";
import { recordedRuleFiles } from "../engine/catalog/repository-rules/recorded-rules.js";
import { checkouts, events, repositories, ruleAttachments, sessions } from "../engine/storage/schema.js";
import { holdsTable } from "../engine/storage/table-probe.js";
import { clearSetupReview } from "../engine/catalog/setup-review.js";
import { ADAPTER_CAPABILITIES, type RerailHost } from "../engine/adapter-contract.js";
import { collectAnalysisCaches, queueAnalysisScopeReleases, settleAnalysisScopeReleases } from "../engine/native/analysis-scope.js";
import { isMainRerailBuild } from "../engine/native/rerail-build.js";
import { conversationRulesEnabled } from "../engine/experimental-features.js";
import type { SessionNoteRules } from "../engine/code-rule/rerail-steer.js";
import type { StoredListLog } from "../engine/storage/stored-list.js";
import { sayLeftOut, storedReceiptRuleIds, type EventSource } from "./session-store.js";

const STOPPED: RepositoryStatus = { started: false, setUp: false, startedBy: "repository" };

/**
 * What `rerail stop` and `/rerail-stop` say of the daemon: stopping a checkout leaves it serving the machine's other
 * checkouts and coding agents, and `rerail daemon stop` shuts it down (#297).
 */
export const DAEMON_KEEPS_RUNNING = "The Rerail daemon keeps running for your other checkouts and coding agents. To shut it down, run rerail daemon stop in a terminal.";

/** Whether Rerail runs in `checkout`; the catalog's resolution, exported here beside {@link stateOf}. */
export { checkoutStatus };

export function stateOf(status: RepositoryStatus): RepositoryStartState {
  if (!status.started) return "stopped";
  return status.setUp ? "started" : "not-set-up";
}

const START_TABLES = [getTableName(repositories), getTableName(checkouts)];

/**
 * Whether the tables a start state is read from are there. A read-only open of a database whose creator has not
 * committed the schema yet sees no table; only a writable open, which waits for the creator, could read it.
 */
function hasStartTables(database: Pick<RerailDatabase, "$client">): boolean {
  return START_TABLES.every(table => holdsTable(database.$client, table));
}

/**
 * `workspace`'s start state without side effects: no identity file, database, or schema is created and nothing
 * is recorded. A database another process is still creating has recorded nothing yet, so it reads stopped.
 */
export function workspaceStartState(workspace: string, databasePath = defaultRerailDatabasePath()): RepositoryStartState {
  if (!existsSync(databasePath)) return stateOf(STOPPED);
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    if (!hasStartTables(database)) return stateOf(STOPPED);
    return stateOf(checkoutStatus(database, lookupCheckout(database, workspace)));
  } finally {
    database.$client.close();
  }
}

/**
 * Whether `workspace`'s repository is set up, read apart from its start state and without side effects: a repository
 * Rerail never recorded is not set up.
 */
export function workspaceSetUp(workspace: string, databasePath = defaultRerailDatabasePath()): boolean {
  if (!existsSync(databasePath)) return false;
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    return hasStartTables(database) && checkoutStatus(database, lookupCheckout(database, workspace)).setUp;
  } finally {
    database.$client.close();
  }
}

/**
 * Whether nobody ever turned Rerail on or off in the Git checkout at `location`, nor set up its repository
 * ({@link startEverRecorded}), read without side effects: true where there is no database, or no tables in it, yet.
 * False outside Git, and where the database cannot be read, so a doubt leaves the person told nothing.
 */
export function workspaceNeverStarted(location: RepositoryIdentityLocation, databasePath = defaultRerailDatabasePath()): boolean {
  if (!location.git) return false;
  if (!existsSync(databasePath)) return true;
  return quietRead(databasePath, database => !hasStartTables(database) || !startEverRecorded(database, lookupCheckoutAt(database, location))) ?? false;
}

/**
 * Names of the set-up repositories Rerail is on in ({@link startedRepositoryNames}), read like
 * {@link workspaceStartState}: without side effects, and none before the database or its tables exist. Undefined where
 * the database is there but cannot be read, so a caller says nothing of where Rerail is on rather than that it is on
 * nowhere.
 */
export function startedRepositories(databasePath = defaultRerailDatabasePath()): string[] | undefined {
  if (!existsSync(databasePath)) return [];
  return quietRead(databasePath, database => hasStartTables(database) ? startedRepositoryNames(database) : []);
}

/** Whether Rerail has recorded a checkout, and the ids of the packs added to its repository, in any folder. */
export interface WorkspacePacks {
  readonly recorded: boolean;
  readonly packs: ReadonlySet<string>;
}

/**
 * Whether Rerail knows `workspace`, and which packs are added to its repository, read like {@link workspaceSetUp}:
 * without side effects, and a checkout Rerail never recorded has none.
 */
export function workspacePacks(workspace: string, databasePath = defaultRerailDatabasePath()): WorkspacePacks {
  const none: WorkspacePacks = { recorded: false, packs: new Set() };
  if (!existsSync(databasePath)) return none;
  return readOnly(databasePath, database => {
    if (!hasStartTables(database) || !holdsTable(database.$client, getTableName(ruleAttachments))) return none;
    const checkout = lookupCheckout(database, workspace);
    if (checkout === undefined) return none;
    const packs = database.select({ id: ruleAttachments.sourceId }).from(ruleAttachments)
      .where(and(eq(ruleAttachments.repositoryKey, checkout.repositoryKey), eq(ruleAttachments.sourceKind, "pack"))).all();
    return { recorded: true, packs: new Set(packs.map(row => row.id)) };
  }) ?? none;
}

/**
 * What `rerail status` says of the checkout at `location`, named `name` and read in start state `state`, where its clone
 * id file is one Rerail refuses, in the refusal's own words: whether Rerail runs there and whether its repository is
 * set up, as recorded where a row at its path decided, and what the file costs until it holds the clone's id again,
 * the one recorded there. No `rerail start` hint, since it fails on that file. Undefined where the file holds an id
 * or is not there.
 */
export function idRefusedStatus(location: RepositoryIdentityLocation, name: string, state: RepositoryStartState): string | undefined {
  const read = readCloneIdAt(location.identityPath);
  if (read.kind !== "refused") return undefined;
  const recorded = recordedCloneIdAt(location);
  const on = `Rerail is on in ${name}${state === "not-set-up" ? ", which is not set up yet" : ""}`;
  const first = state === "stopped" ? `Rerail is stopped in ${name}.` : `${on}${recorded === undefined ? "" : ", as recorded for this checkout"}.`;
  return `${first}\n${idRefusedNotice(read.reason, recorded)}\n`;
}

/**
 * What `rerail status` says of `workspace`, named `name` and read in start state `state`, where its checkout is recorded
 * under a repository no person accepted it into ({@link checkoutAccepted}): a coding agent's session there recorded it by
 * its remote alone, so none of that repository's rules run there until the person runs `rerail start` there in a terminal
 * of their own. It names no repository: a coding agent can run `rerail status` too, and the remote alone is not the
 * agent's to learn a repository by. Undefined anywhere else, and where Rerail is stopped.
 */
export function unacceptedStatus(workspace: string, name: string, state: RepositoryStartState, databasePath = defaultRerailDatabasePath()): string | undefined {
  if (state === "stopped" || !existsSync(databasePath)) return undefined;
  const unaccepted = readOnly(databasePath, database => {
    if (!hasStartTables(database)) return false;
    const checkout = lookupCheckout(database, workspace);
    return checkout !== undefined && checkoutAcceptance(database, checkout) === "unaccepted";
  });
  if (unaccepted !== true) return undefined;
  return `A coding agent's session recorded ${name} by its remote alone, so Rerail runs none of that repository's rules here `
    + "until a person runs rerail start here, in a terminal of their own.\n";
}

/** The clone id the checkout at `location` was recorded with, as its lookup gives it ({@link CheckoutContext.recordedCloneId}); read-only. */
function recordedCloneIdAt(location: RepositoryIdentityLocation): string | undefined {
  const databasePath = defaultRerailDatabasePath();
  if (!existsSync(databasePath)) return undefined;
  return readOnly(databasePath, database => hasStartTables(database) ? lookupCheckoutAt(database, location)?.recordedCloneId : undefined);
}

/**
 * `workspaceStartState` for readers that refresh often and must never fail on a database they cannot read
 * (the status line, `/rerail`): undefined where the database cannot be opened or has no schema yet.
 */
export function readOnlyStartState(workspace: string, databasePath = defaultRerailDatabasePath()): RepositoryStartState | undefined {
  if (!existsSync(databasePath)) return stateOf(STOPPED);
  return readOnly(databasePath, database =>
    hasStartTables(database) ? stateOf(shownCheckoutStatus(database, lookupCheckout(database, workspace))) : undefined);
}

/**
 * `read` over a read-only connection; undefined when the database cannot be opened. An error `read` throws once it is
 * open (a refused clone id file, a query that fails) reaches the caller, which says what it means.
 */
function readOnly<T>(databasePath: string, read: (database: RerailDatabase) => T): T | undefined {
  let database: RerailDatabase;
  try {
    database = openRerailDatabase(databasePath, { readonly: true });
  } catch {
    return undefined;
  }
  try {
    return read(database);
  } finally {
    database.$client.close();
  }
}

/**
 * {@link readOnly} for a check whose doubt must say nothing (a session-start note, set-up's line on where Rerail is
 * on): undefined also when `read` fails once the database is open (busy past its timeout, a damaged page, an older
 * schema), so the caller falls back to telling the person nothing rather than failing where it used to be silent.
 */
function quietRead<T>(databasePath: string, read: (database: RerailDatabase) => T): T | undefined {
  try {
    return readOnly(databasePath, read);
  } catch {
    return undefined;
  }
}

const NOT_SET_UP: SessionNoteRules = { setUp: false };

/**
 * What the session-start note says about `workspace`'s rules: how many are on in the checkout once its repository
 * is set up, else that it is not set up yet, or that no person accepted it into the repository its remote names
 * ({@link checkoutAccepted}). Read-only, like {@link readOnlyStartState}; the note is only sent where Rerail is started,
 * so the start state is not read again here.
 */
export function sessionNoteRules(workspace: string, databasePath = defaultRerailDatabasePath()): SessionNoteRules {
  if (!existsSync(databasePath)) return NOT_SET_UP;
  return readOnly(databasePath, database => {
    if (!hasStartTables(database)) return NOT_SET_UP;
    const checkout = lookupCheckout(database, workspace);
    if (checkout !== undefined && checkoutAcceptance(database, checkout) === "unaccepted") return { setUp: false, accepted: false } satisfies SessionNoteRules;
    if (checkout === undefined || !checkoutStatus(database, checkout).setUp) return NOT_SET_UP;
    return { setUp: true, ruleCount: onRuleCount(database, checkout) } satisfies SessionNoteRules;
  }) ?? NOT_SET_UP;
}

/**
 * The effective state of many workspaces over one open connection, as the daemon answers per request: each call
 * resolves the workspace's current checkout and reads its start state. With `spelling`, the folder as a Windows host
 * spelt it, also the start or stop Rerail 0.1.4 saved under it ({@link spelledCheckout}).
 */
export function startStateReader(database: RerailDatabase): (workspace: string, spelling?: string) => RepositoryStartState {
  const resolveCheckout = createCheckoutResolver(database);
  return (workspace, spelling) => {
    const checkout = resolveCheckout(workspace);
    return stateOf(shownCheckoutStatus(database, spelling === undefined ? checkout : spelledCheckout(checkout, spelling)));
  };
}

/**
 * A lazy read-only reader of one workspace's effective start state (`stateOf(checkoutStatus(...))`) and its SQLite
 * `data_version`, for watchers that may start before the database exists. Creates nothing before the database exists,
 * caches Git resolution over the open connection, and returns undefined on transient read errors.
 */
export interface WorkspaceStartProbe {
  /** SQLite's `PRAGMA data_version` once the database exists; undefined before it does or when unreadable. */
  dataVersion(): string | undefined;
  /** The workspace's effective start state; `"stopped"` before the database or its tables exist; undefined if unreadable. */
  state(): RepositoryStartState | undefined;
  close(): void;
}

export function createWorkspaceStartProbe(databasePath: string, workspace: string): WorkspaceStartProbe {
  let database: RerailDatabase | undefined;
  let versionStmt: { get(): unknown } | undefined;
  let resolveCheckout: ((path: string) => CheckoutContext | undefined) | undefined;

  const open = (): RerailDatabase | undefined => {
    if (database !== undefined) return database;
    if (!existsSync(databasePath)) return undefined;
    let opened: RerailDatabase | undefined;
    try {
      opened = openRerailDatabase(databasePath, { readonly: true });
      const stmt = opened.$client.prepare<[], number>("PRAGMA data_version").pluck();
      const resolver = createCheckoutResolver(opened);
      database = opened;
      versionStmt = stmt;
      resolveCheckout = resolver;
      return opened;
    } catch {
      opened?.$client.close();
      return undefined;
    }
  };

  return {
    dataVersion(): string | undefined {
      if (open() === undefined || versionStmt === undefined) return undefined;
      try {
        return String(versionStmt.get());
      } catch {
        return undefined;
      }
    },
    state(): RepositoryStartState | undefined {
      if (!existsSync(databasePath)) return stateOf(STOPPED);
      const opened = open();
      if (opened === undefined || resolveCheckout === undefined) return undefined;
      try {
        if (!hasStartTables(opened)) return stateOf(STOPPED);
        return stateOf(checkoutStatus(opened, resolveCheckout(workspace)));
      } catch {
        return undefined;
      }
    },
    close(): void {
      database?.$client.close();
      database = undefined;
      versionStmt = undefined;
      resolveCheckout = undefined;
    },
  };
}

/** An audit or event write changes data_version but not these rows. Include parents, which can stop a checkout. */
function startStamp(database: RerailDatabase): (key: string) => string | undefined {
  const db = database.$client;
  const version = db.prepare<[], string>("SELECT (SELECT * FROM pragma_data_version) || ':' || total_changes()").pluck();
  const state = db.prepare<[string], string>(`
    SELECT json_array(r.started, r.configured_at,
      (SELECT json_group_array(json_array(c.rowid, c.checkout_path, c.clone_id, c.started, c.accepted, c.main))
       FROM checkouts c WHERE c.repository_key = r.repository_key))
    FROM repositories r WHERE r.repository_key = ?`).pluck();
  let last: { key: string; revision: string; stamp: string } | undefined;
  return key => {
    if (db.inTransaction) return undefined;
    const revision = version.get();
    if (revision === undefined) return undefined;
    if (last?.key === key && last.revision === revision) return last.stamp;
    const stamp = state.get(key);
    if (stamp !== undefined) last = { key, revision, stamp };
    return stamp;
  };
}

/**
 * The per-event check of a resident runtime. OMP and Pi sessions outlive a stop issued from another
 * session, the CLI or the dashboard. They check the current checkout and its settings on every event.
 */
export class RepositoryStartWatch {
  readonly #database: Pick<RerailDatabase, "select">;
  readonly #owned: RerailDatabase | undefined;
  readonly #workspace: string;
  readonly #resolveCheckout: (workspace: string) => CheckoutContext | undefined;
  readonly #stamp: (key: string) => string | undefined;
  #last: { checkout: CheckoutContext; stamp: string; started: boolean } | undefined;

  constructor(databasePath: string, workspace: string, database?: RerailDatabase) {
    this.#workspace = workspace;
    const reader = database ?? openRerailDatabase(databasePath, { readonly: true });
    if (database === undefined) this.#owned = reader;
    this.#database = reader;
    this.#resolveCheckout = createCheckoutResolver(reader);
    this.#stamp = startStamp(reader);
  }

  /** Only an own row with the same clone still at this path can bypass a new placement lookup. */
  #samePlace(checkout: CheckoutContext): boolean {
    const placed = resolverPlaced(this.#resolveCheckout, this.#workspace) ?? locationNow(this.#workspace);
    if (placed.id.kind !== "id" || placed.id.cloneId !== checkout.cloneId) return false;
    return placed.location.git === checkout.git && physicalPath(placed.location.workspaceRoot) === checkout.checkoutPath;
  }

  /**
   * The checkout whose start state this watch reads, looked up as `started` looks it up: in a Git repository Git runs
   * once for the folder, then only the database is read, with the config files of a checkout Rerail has not recorded,
   * whose remote Git reads again once they change. Undefined where Rerail records no checkout there.
   */
  checkout(): CheckoutContext | undefined {
    return this.#resolveCheckout(this.#workspace);
  }

  started(): boolean {
    const last = this.#last;
    if (last && this.#samePlace(last.checkout) && this.#stamp(last.checkout.repositoryKey) === last.stamp) return last.started;
    this.#last = undefined;
    const placed = placedCheckout(this.#resolveCheckout, this.#workspace);
    if (!placed?.ownRow) return checkoutStatus(this.#database, placed?.checkout).started;
    const { checkout } = placed;
    const stamp = this.#stamp(checkout.repositoryKey);
    const started = checkoutStatus(this.#database, checkout).started;
    if (stamp !== undefined) this.#last = { checkout, stamp, started };
    return started;
  }

  close(): void {
    this.#owned?.$client.close();
  }
}

/**
 * The one check hooks, runtimes and the daemon make before doing anything in a checkout. A started repository
 * that is not set up yet counts: its sessions are recorded, though no rule runs there until it is set up.
 */
export function isRerailStarted(workspace: string, databasePath = defaultRerailDatabasePath()): boolean {
  return rerailRunsIn(workspaceStartState(workspace, databasePath));
}

/** How start and stop name what they changed: the repository, or a worktree of it. */
export function checkoutName(workspace: string, wholeRepository: boolean): string {
  const location = repositoryIdentityLocation(workspace);
  const repository = repositoryFolderName(location);
  // Outside Git, a worktree whose Git folder is gone included, the repository's name is the folder's own.
  return wholeRepository || location.main || !location.git ? repository : `${basename(location.workspaceRoot)}, a worktree of ${repository}`;
}

/**
 * Where start, stop and set-up talk to the person: a terminal (which set-up can ask), a coding agent that relays
 * the text, or `--json`, where set-up's questions go out as data.
 */
export interface RepositorySetupIo {
  readonly lane: "terminal" | "agent" | "json";
  /**
   * The agent lane under `--relay`: a coding agent runs set-up and relays its questions, so the person reads them in a
   * coding agent session. The json lane always is. An agent lane without it, such as a run piped to a file, is not.
   */
  readonly relayed?: boolean;
  say(text: string): void;
  /** The terminal lane's answer to a question; undefined when input ended or `signal` aborted. Absent in the other lanes. */
  ask?(prompt: string, signal?: AbortSignal): Promise<string | undefined>;
  /**
   * The terminal lane at a real terminal: the answer the person moves the cursor to, as its index; undefined when
   * input ended, they cancelled, or `signal` aborted. Absent where answers are typed as lines, which `ask` reads.
   */
  choose?(menu: ChoiceMenu, signal?: AbortSignal): Promise<number | undefined>;
}

/** A question's answers as a menu: `frame` draws them with the cursor on one, then the line to answer on. */
export interface ChoiceMenu {
  readonly count: number;
  frame(highlight: number): string;
}

export interface RepositoryStopOptions {
  databasePath?: string;
  repository?: boolean;
  /**
   * The coding agent `/rerail-stop` was typed in, which decides the command sigil (`$` in Codex), and its session when
   * known, so the reply names the rules that steered it. Absent from a terminal; Cursor cannot name its session.
   */
  session?: { host: RerailHost; sessionId?: string };
  /** Where a steer receipt of `session` whose stored text is no JSON is named once (`sayLeftOut`); the process's error output by default. */
  log?: StoredListLog;
}

/** Every rule present in `checkout`, at any folder of its repository, as its own and its parents' settings leave them. */
function checkoutRules(database: RerailDatabase, checkout: CheckoutContext): readonly EffectiveRule[] {
  const parentCheckoutPaths = parentCheckouts(database, checkout).map(row => row.checkoutPath);
  const installed = loadRuleCatalog();
  const catalog = sessionRuleCatalog(installed, checkout.checkoutPath, recordedRuleFiles(database, installed, checkout));
  return listRepositoryRules(database, catalog, checkout.repositoryKey, { checkoutPath: checkout.checkoutPath, parentCheckoutPaths }).rules;
}

/**
 * Whether a rule switched on runs: not when its options do not apply (`configError`), this Rerail no longer runs its
 * pack's document (`notRun`), or it is a conversation rule while this process runs without them, as the compiled
 * catalog and conversation rules the session note counts leave each out.
 */
const runs = (rule: EffectiveRule): boolean => rule.on && rule.configError === null && rule.notRun === null
  && (rule.document.kind !== "conversation" || conversationRulesEnabled());

/** The rules that are on and run in `checkout`, at any folder of its repository, as its own and its parents' settings leave them. */
export function onRuleCount(database: RerailDatabase, checkout: CheckoutContext): number {
  return checkoutRules(database, checkout).filter(runs).length;
}

/**
 * The packs whose rules on in `checkout` this Rerail does not run (`EffectiveRule.notRun`), each with how many. With
 * {@link onRuleCount} they need not add up to the rules switched on there: neither counts a rule whose options do not
 * apply (`configError`), nor a conversation rule while this process runs without conversation rules.
 */
export function checkoutRulesNotRun(database: RerailDatabase, checkout: CheckoutContext): { name: string; version: string | null; ruleCount: number }[] {
  const catalog = loadRuleCatalog();
  const byPack = new Map<string, Set<string>>();
  for (const rule of checkoutRules(database, checkout)) {
    const packId = catalog.packOf.get(rule.document.rule.id);
    if (!rule.on || rule.notRun === null || packId === undefined) continue;
    byPack.set(packId, (byPack.get(packId) ?? new Set()).add(rule.document.rule.id));
  }
  return [...catalog.packs.values()].flatMap(pack => {
    const ids = byPack.get(pack.id);
    return ids === undefined ? [] : [{ name: pack.name, version: pack.version, ruleCount: ids.size }];
  });
}

/** Start or stop a repository as a whole: its own value, with every checkout's own setting cleared. */
export function setRepositoryStarted(database: RerailDatabase, repositoryKey: RepositoryKey, started: boolean, now = Date.now()): void {
  database.transaction(tx => {
    tx.update(repositories).set({ started, updatedAt: now }).where(eq(repositories.repositoryKey, repositoryKey)).run();
    tx.update(checkouts).set({ started: null }).where(eq(checkouts.repositoryKey, repositoryKey)).run();
    if (!started) {
      const directories = tx.select({ directory: checkouts.checkoutPath }).from(checkouts).where(eq(checkouts.repositoryKey, repositoryKey)).all();
      queueAnalysisScopeReleases(tx, directories.map(({ directory }) => directory), database.$client.name);
    }
    clearSetupReview(tx, repositoryKey);
  }, { behavior: "immediate" });
}

/** Turn `checkout` on or off itself, with the checkouts nested in it following it again. */
export function setCheckoutStarted(database: RerailDatabase, checkout: CheckoutContext, started: boolean): void {
  database.transaction(tx => {
    tx.update(checkouts).set({ started }).where(eq(checkouts.checkoutPath, checkout.checkoutPath)).run();
    const nested = nestedCheckouts(tx, checkout).map(row => row.checkoutPath);
    if (nested.length > 0) tx.update(checkouts).set({ started: null }).where(inArray(checkouts.checkoutPath, nested)).run();
    if (!started) queueAnalysisScopeReleases(tx, [checkout.checkoutPath], database.$client.name);
    clearSetupReview(tx, checkout.repositoryKey);
  }, { behavior: "immediate" });
}

/** `setCheckoutStarted`, or (`wholeRepository`) `setRepositoryStarted` for the checkout's repository. */
export function setStarted(database: RerailDatabase, checkout: CheckoutContext, started: boolean, wholeRepository: boolean): void {
  if (wholeRepository) setRepositoryStarted(database, checkout.repositoryKey, started);
  else setCheckoutStarted(database, checkout, started);
}

/**
 * After set-up the repository is started; the other checkouts keep their own values. This checkout follows it
 * again, unless a containing checkout is stopped, in which case it is started itself. With `wholeRepository`
 * every checkout follows the repository.
 */
export function startSetUpRepository(database: RerailDatabase, checkout: CheckoutContext, wholeRepository: boolean): void {
  if (wholeRepository) {
    setRepositoryStarted(database, checkout.repositoryKey, true);
    return;
  }
  database.transaction(tx => {
    tx.update(repositories).set({ started: true, updatedAt: Date.now() }).where(eq(repositories.repositoryKey, checkout.repositoryKey)).run();
    const parentStopped = parentCheckouts(tx, checkout).find(row => row.started !== null)?.started === false;
    tx.update(checkouts).set({ started: parentStopped ? true : null }).where(eq(checkouts.checkoutPath, checkout.checkoutPath)).run();
    clearSetupReview(tx, checkout.repositoryKey);
  }, { behavior: "immediate" });
}

/**
 * The rules whose violations `session` was steered about, each once, in the order they first steered: the
 * `ruleIds` of its `steering-delivered` receipts, as the footer's steered count reads those receipts. A session
 * recorded under another host is not the caller's, so it names none. A receipt whose text is no JSON names none, and
 * `log` names it once (`sayLeftOut`).
 */
function sessionSteeredRules({ database, log }: EventSource, host: RerailHost, sessionId: string): string[] {
  const receipts = database.select({ eventId: events.eventId, payloadJson: events.payloadJson })
    .from(events).innerJoin(sessions, eq(sessions.sessionId, events.sessionId))
    .where(and(eq(events.sessionId, sessionId), eq(sessions.host, host), eq(events.kind, "steering-delivered")))
    .orderBy(asc(events.sequence)).all();
  return [...new Set(receipts.flatMap(({ eventId, payloadJson }) => {
    const ruleIds = storedReceiptRuleIds(payloadJson);
    if (ruleIds === undefined) sayLeftOut({ database, log }, sessionId, eventId);
    return ruleIds ?? [];
  }))];
}

/** `a`, `a and b`, `a, b and c`: the design's list, without an Oxford comma. */
const listed = (items: readonly string[]): string =>
  items.length <= 1 ? items.join("") : `${items.slice(0, -1).join(", ")} and ${items.at(-1)!}`;

/**
 * Design N9's second group, for the coding agent to relay: the rules that steered this session, then how to turn off
 * one rule instead of all of them. It names rules, not violations: one rule may have steered many times. With exactly
 * one such rule, "that rule" is the one just named.
 */
function turnOffOneRuleLines(steered: readonly string[]): string[] {
  if (steered.length === 0) return ["  To turn off only one rule instead, say “turn that rule off”."];
  if (steered.length === 1) {
    return [`  Rerail steered this session on one rule, ${steered[0]!}.`, "  To turn off only that rule, say “turn that rule off”."];
  }
  return [`  Rerail steered this session on ${listed(steered)}.`, "  To turn off only one rule instead, say “turn that rule off”."];
}

/**
 * Stop Rerail in the checkout `workspace` is in and the worktrees inside it, or with `repository` in every
 * checkout of its repository. Rules and history are kept. Returns the state before.
 *
 * In a Git checkout nobody ever started, stopped or set up Rerail in, the stop is recorded all the same: that is how the
 * person answers the session-start note saying Rerail is off there, which goes quiet once a stop is on record
 * ({@link workspaceNeverStarted}). A coding agent's stop of such a checkout is taken even where its repository was found
 * by its remote alone, which no person accepted it into ({@link refuseUnacceptedForAgent}): stopping one checkout turns
 * nothing on and changes nothing of the repository, and refusing it would leave the note offering a command that fails
 * (a second clone of a repository a person stopped in another). The checkout stays unaccepted. A stop of the whole
 * repository is still refused there. A folder outside Git and the home folder are no repository Rerail would start
 * in, so there is nothing to stop and nothing is recorded.
 */
export function stopRerail(workspace: string, io: RepositorySetupIo, options: RepositoryStopOptions = {}): RepositoryStartState {
  const databasePath = options.databasePath ?? defaultRerailDatabasePath();
  const wholeRepository = options.repository === true;
  const name = checkoutName(workspace, wholeRepository);
  // No coding agent named (a terminal, or Cursor, which stops without one): the default sigil.
  const sigil = options.session === undefined ? "/" : ADAPTER_CAPABILITIES[options.session.host].commandSigil;
  const startCommand = io.lane === "terminal" ? "rerail start" : `${sigil}rerail-start`;
  const database = openRerailDatabase(databasePath);
  let previous: RepositoryStartState;
  let neverStarted: boolean;
  let steered: readonly string[];
  const settleLocalRelease = () => {
    if (isMainRerailBuild()) return;
    try {
      settleAnalysisScopeReleases(databasePath, -1);
    } catch (error) {
      process.stderr.write(`rerail: analysis scope release is pending: ${String(error)}\n`);
    }
    void collectAnalysisCaches(databasePath).catch(error => process.stderr.write(`rerail: analysis cache collection failed: ${String(error)}\n`));
  };
  try {
    const known = lookupCheckout(database, workspace);
    previous = stateOf(checkoutStatus(database, known));
    if (known === undefined && !stopRecordable(workspace)) {
      database.transaction(tx => queueAnalysisScopeReleases(tx, [workspace], database.$client.name), { behavior: "immediate" });
      settleLocalRelease();
      io.say(`○ Rerail has not been started in ${name}, so there is nothing to stop. Start it with ${startCommand}.`);
      return previous;
    }
    neverStarted = !startEverRecorded(database, known);
    const by = cliRecordedBy();
    const checkout = recordCheckout(database, workspace, by);
    if (!neverStarted || wholeRepository) refuseUnacceptedForAgent(database, checkout, by);
    setStarted(database, checkout, false, wholeRepository);
    settleLocalRelease();
    const session = options.session;
    steered = neverStarted || session?.sessionId === undefined ? [] : sessionSteeredRules({ database, log: options.log ?? process.stderr }, session.host, session.sessionId);
  } finally {
    database.$client.close();
  }
  if (neverStarted) {
    // Nothing ran here, so there is no daemon or steered rule to speak of: only that the note is answered.
    io.say(`○ Rerail stays off in ${name} and won't mention it again. Start it with ${startCommand}.`);
    return previous;
  }
  io.say([
    `○ Rerail is stopped in ${name}. No rules run here, and nothing is logged.`,
    `  Start it again with ${startCommand}.`,
    // The daemon serves every checkout and coding agent on the machine, so stopping one checkout leaves it running (#297).
    `  ${DAEMON_KEEPS_RUNNING}`,
    // Turning off one rule is something the person says to the coding agent, so a terminal is not offered it.
    ...(io.lane === "agent" ? ["", ...turnOffOneRuleLines(steered)] : []),
  ].join("\n"));
  return previous;
}

/**
 * Whether a stop in `workspace`, which Rerail knows no repository of, is recorded: in a Git checkout, yes, but not in
 * the home folder, which set-up refuses as a repository, nor in a folder outside Git, where the session-start note never
 * shows either.
 */
function stopRecordable(workspace: string): boolean {
  const location = repositoryIdentityLocation(workspace);
  return location.git && !isHomeFolder(location.workspaceRoot);
}
