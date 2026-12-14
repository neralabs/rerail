import { randomUUID } from "node:crypto";
import { lstatSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import type Database from "better-sqlite3";
import { and, asc, eq, getTableColumns, getTableName, inArray, isNull, like, sql } from "drizzle-orm";
import type { SQLiteColumn } from "drizzle-orm/sqlite-core";
import { z } from "zod/v4";
import { checkoutRealpath, earlierRealpath, physicalPath } from "../catalog/checkout-control.js";
import { outsideGit } from "../catalog/repository-identity.js";
import { openRerailDatabase, type RerailDatabase } from "../storage/database.js";
import { openRecordWriter, type RecordWriter } from "../storage/record-writes.js";
import { isStoredItem, nameOnce, storedList, storedValue } from "../storage/stored-list.js";
import { apartFromLockWaits } from "../storage/write-lock-wait.js";
import { runGitWithoutBlocking } from "../git.js";
import { processState } from "../process-liveness.js";
import { checkouts, repositoryAudits, auditRequests, policySessionOwners, auditSettings, sessions, audits, events } from "../storage/schema.js";
import { isOmittedFailuresSummary, isSourceGap, type AuditFailure } from "./audit.js";
import { parsedList } from "./audit-store.js";
import { ownerLockFreed, ownerLockOf, ownerToken } from "./owner-lock.js";
import { scrubSecrets } from "../secret-scrub.js";

import {
  auditSettingsSchema, auditSettingsPatchSchema, repositoryAuditSchema, auditRequestInputSchema, auditRequestSchema,
  DEFAULT_AUDIT_SETTINGS, type AuditSettings, type AuditSettingsPatch, type RepositoryAudit, type AuditControls, type AuditRequest,
} from "./audit-control-schema.js";
export interface PolicyOwnerClaim { readonly token: string; }
const GIT_OUTPUT_LIMIT = 10 * 1024 * 1024;

/**
 * The scan-level failure recorded when a repository scan stops at its failure limit ("Repository scan stopped after
 * reaching N failures"). It is not a cause: the failures that reached the limit are recorded beside it, and an earlier
 * version also counted files read only in part towards the limit, so a failed audit with this marker and nothing else
 * but such files failed only for them.
 */
function isScanLimitMarker(failure: { stage?: string | undefined; code: string; message: string }): boolean {
  return failure.stage === "scan" && failure.code === "budget-exceeded"
    && /^Repository scan stopped after reaching \d+ failures$/u.test(failure.message);
}

/**
 * Whether the failures `text` holds are some and each one a failed audit tolerates today. They are read as an audit
 * record reads them (`parsedList`): text that holds no JSON array of failures is a damaged record, left for a person to
 * mend rather than audited again at every session. So is a failure with no string `code` or `message`.
 */
function onlyToleratedFailures(text: string): boolean {
  const failures = parsedList(text, "failures");
  return Array.isArray(failures) && failures.length > 0
    && failures.every(item => hasCodeAndMessage(item) && (isScanLimitMarker(item) || isOmittedFailuresSummary(item) || isSourceGap(item)));
}

/**
 * Whether a stored failure, an object as `parsedList` reads it, has the string `code` and `message` every failure Rerail
 * writes has. The tests of a tolerated failure call string methods on `message`; its other fields they only compare.
 */
function hasCodeAndMessage(item: unknown): item is AuditFailure {
  const { code, message } = item as Record<string, unknown>; // an object: `parsedList` reads no other item as a failure
  return typeof code === "string" && typeof message === "string";
}

/** The paths Git lists for `args` in `workspaceRoot`, asked without blocking the thread; throws how Git failed. */
async function gitPaths(workspaceRoot: string, args: readonly string[]): Promise<string[]> {
  const result = await runGitWithoutBlocking(workspaceRoot, args, { maxBuffer: GIT_OUTPUT_LIMIT });
  if (result.error !== undefined) throw result.error;
  if (result.status !== 0) throw new Error(result.stderr.trim() || `git exited with code ${result.status ?? "unknown"}`);
  return result.stdout.split("\0").filter(Boolean);
}

function isDirectory(path: string): boolean {
  try {
    return lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

/** Which of `folders` (relative to `workspaceRoot`) are submodules its index declares: gitlinks, mode 160000. */
async function declaredSubmodules(workspaceRoot: string, folders: readonly string[]): Promise<Set<string>> {
  if (folders.length === 0) return new Set();
  return new Set((await gitPaths(workspaceRoot, ["--literal-pathspecs", "ls-files", "--stage", "-z", "--", ...folders]))
    .filter(entry => entry.startsWith("160000 "))
    .map(entry => entry.slice(entry.indexOf("\t") + 1)));
}

/**
 * Changed, staged and untracked files under `workspaceRoot`, relative to it. A dirty submodule the checkout declares,
 * or a recorded checkout inside it, appears as its folder; Git lists that checkout's own changed files in its place,
 * so each is judged by its owner. Git is never run in any other nested repository: such a folder stays a folder,
 * which the audit walks as part of this checkout.
 */
async function gitDiffPaths(workspaceRoot: string, isRecordedCheckout: (path: string) => boolean, prefix = ""): Promise<string[]> {
  const entries = new Set([
    ...await gitPaths(workspaceRoot, ["diff", "--name-only", "--no-renames", "--relative", "--ignore-submodules=none", "--diff-filter=ACMRTUXB", "-z", "--"]),
    ...await gitPaths(workspaceRoot, ["diff", "--cached", "--name-only", "--no-renames", "--relative", "--ignore-submodules=none", "--diff-filter=ACMRTUXB", "-z", "--"]),
    ...await gitPaths(workspaceRoot, ["ls-files", "--others", "--exclude-standard", "-z", "--"]),
  ].map(entry => entry.endsWith("/") ? entry.slice(0, -1) : entry));
  const folders = [...entries].filter(path => isDirectory(join(workspaceRoot, path)));
  const submodules = await declaredSubmodules(workspaceRoot, folders);
  const paths: string[] = [];
  for (const path of entries) {
    const absolute = join(workspaceRoot, path);
    const ownCheckout = folders.includes(path) && (submodules.has(path) || isRecordedCheckout(physicalPath(absolute)));
    paths.push(...ownCheckout ? await gitDiffPaths(absolute, isRecordedCheckout, `${prefix}${path}/`) : [`${prefix}${path}`]);
  }
  return [...new Set(paths)].sort((left, right) => left.localeCompare(right));
}

/** The folder and every folder above it, nearest first. */
function ancestors(path: string): string[] {
  const folders = [path];
  for (let folder = dirname(path); folder !== folders.at(-1); folder = dirname(folder)) folders.push(folder);
  return folders;
}
function canonicalWorkspace(path: string): string { try { return checkoutRealpath(path); } catch { return resolve(path); } }
/** {@link canonicalWorkspace} as Rerail 0.1.4 and earlier gave it, the key they saved a workspace's settings under. */
function earlierWorkspace(path: string): string { try { return earlierRealpath(path); } catch { return resolve(path); } }
/** The repository of the checkout recorded under the folder `key` names, null where none is, as a column. */
function recordedRepository(key: SQLiteColumn | ReturnType<typeof sql.placeholder>) {
  return sql<string | null>`(SELECT ${checkouts.repositoryKey} FROM ${checkouts} WHERE ${checkouts.checkoutPath} = ${key})`;
}
/**
 * An `audit_settings` row with its settings as the text the database holds, which `storedSettings` reads, so a row
 * whose text does not parse fails no read of its checkout's settings.
 */
const SETTINGS_COLUMNS = { ...getTableColumns(auditSettings), settings: sql<string>`${auditSettings.settings}` };
type SettingsRow = Omit<typeof auditSettings.$inferSelect, "settings"> & { readonly settings: string };
/**
 * The audit settings rows saved under either of two keys, `stored` and `earlier`, as a prepared statement, each with
 * the repository of the checkout recorded under its own key (`recorded`) and under `stored` (`own`).
 */
function settingsUnderEither(database: RerailDatabase) {
  return database.select({
    ...SETTINGS_COLUMNS, recorded: recordedRepository(auditSettings.workspaceRoot), own: recordedRepository(sql.placeholder("stored")),
  }).from(auditSettings).where(inArray(auditSettings.workspaceRoot, [sql.placeholder("stored"), sql.placeholder("earlier")])).prepare();
}
/**
 * What a row's stored settings give this version: the settings it reads, each stored field it does not read (a key it
 * does not know, or a value it does not take, as a newer build can write), which a save keeps as stored, and, when it
 * reads them in part, why, in words that follow "the row".
 */
interface StoredSettings { readonly settings: AuditSettings; readonly unread: Readonly<Record<string, unknown>>; readonly why?: string }
/** A parse's `issues` in words, each after the path it names. */
function issueWords(issues: readonly z.core.$ZodIssue[]): string {
  return issues.map(issue => [...issue.path.map(String), issue.message].join(": ")).join("; ");
}
/**
 * Why a row's settings read in part, in words that follow "the row": the `keys` of the fields it holds that this version
 * does not read, with why (`words`), and each setting it leaves out (`left`), which runs with its default.
 */
function readInPartWhy(keys: readonly string[], words: string, left: readonly string[]): string {
  const holds = keys.length === 0 ? [] : [`holds ${keys.join(", ")} (${words}), which this version does not read: a setting among them runs `
    + "with its default, and a `rerail settings` there keeps each as stored"];
  const leaves = left.length === 0 ? [] : [`leaves out ${left.join(", ")}: a setting left out runs with its default`];
  return [...holds, ...leaves].join("; it ");
}
/**
 * The settings `text`, a row's stored settings, holds, or why it holds none, in words that follow "the row": text that
 * holds no JSON object holds none. Of an object, each field this version takes reads as stored, and each setting whose
 * stored value it does not take, or that the object leaves out, reads as its default.
 */
function storedSettings(text: string): StoredSettings | string {
  const stored = storedValue(text);
  if (typeof stored === "string") return `is not a JSON object (${stored})`;
  const parsed = auditSettingsSchema.safeParse(stored.value);
  if (parsed.success) return { settings: parsed.data, unread: {} };
  if (!isStoredItem(stored.value, "object")) return `holds no settings this version reads (${issueWords(parsed.error.issues)})`;
  const value = stored.value as Record<string, unknown>; // an object: `isStoredItem` tested it
  // One issue lists every key this version does not know; any other names its setting's key in its path, a key the row
  // holds unless it leaves that setting out.
  const held = (issue: z.core.$ZodIssue): boolean => issue.code === "unrecognized_keys" || Object.hasOwn(value, String(issue.path[0]));
  const unread = parsed.error.issues.filter(held);
  const keys = new Set(unread.flatMap(issue => issue.code === "unrecognized_keys" ? issue.keys : [String(issue.path[0])]));
  const left = parsed.error.issues.filter(issue => !held(issue)).map(issue => String(issue.path[0]));
  const fields = Object.entries(value);
  return {
    settings: auditSettingsSchema.parse({ ...DEFAULT_AUDIT_SETTINGS, ...Object.fromEntries(fields.filter(([key]) => !keys.has(key))) }),
    unread: Object.fromEntries(fields.filter(([key]) => keys.has(key))),
    why: readInPartWhy([...keys], issueWords(unread), left),
  };
}
/**
 * The line that names a checkout whose saved settings do not read (`storedSettings`), so its sessions run with the
 * defaults, once for each row, on the reader's error output: `daemon.log` in the daemon.
 */
function saySettingsUnread(file: string, row: SettingsRow, why: string): void {
  // The table and column names the schema gives, so the line names the place a person mends.
  const [table, column] = [getTableName(auditSettings), auditSettings.settings.name];
  nameOnce(process.stderr, { file, place: `${table} ${row.workspaceRoot}` }, `rerail: ${file}: the scan settings saved for ${row.workspaceRoot} `
    + `read as the defaults: the ${column} of its ${table} row ${why}. A \`rerail settings --session <id> --mode <mode>\` there saves new ones over it.\n`);
}
/** The line that names a checkout whose saved settings this version reads in part (`storedSettings`), as `saySettingsUnread` does. */
function saySettingsReadInPart(file: string, row: SettingsRow, why: string): void {
  const [table, column] = [getTableName(auditSettings), auditSettings.settings.name];
  nameOnce(process.stderr, { file, place: `${table} ${row.workspaceRoot}` }, `rerail: ${file}: the scan settings saved for ${row.workspaceRoot} read in part: `
    + `the ${column} of its ${table} row ${why}.\n`);
}
/**
 * An `audit_requests` row with its paths and audit ids as the text the database holds, which `storedRequest` reads, so
 * one request whose text does not parse fails no read of its session's scans.
 */
const REQUEST_COLUMNS = {
  ...getTableColumns(auditRequests), paths: sql<string>`${auditRequests.paths}`, auditIds: sql<string>`${auditRequests.auditIds}`,
};
type RequestRow = Omit<typeof auditRequests.$inferSelect, "paths" | "auditIds"> & { readonly paths: string; readonly auditIds: string };
/** Where a request's stored text does not read, and why. */
interface UnreadList { readonly column: string; readonly why: string }
/** The request `row` holds, or the column whose text holds no JSON array of strings and why. */
function storedRequest(row: RequestRow): AuditRequest | UnreadList {
  const paths = storedList(row.paths, "text");
  if (typeof paths === "string") return { column: auditRequests.paths.name, why: paths };
  const auditIds = storedList(row.auditIds, "text");
  if (typeof auditIds === "string") return { column: auditRequests.auditIds.name, why: auditIds };
  return auditRequestSchema.parse({ ...row, paths, auditIds });
}
/** A request's status as its checkout's repository audit records it: one still queued or running was interrupted. */
function settledStatus(status: AuditRequest["status"]): "completed" | "failed" | "interrupted" {
  return status === "queued" || status === "running" ? "interrupted" : status;
}
/** What a request whose stored text does not read costs a reader of the session's scans. */
const LEFT_OUT = "is left out of the session's scans";
/**
 * The line that names a request whose stored text does not read (`storedRequest`) and what that cost it (`outcome`),
 * once for each request and outcome.
 */
function sayRequestUnread(file: string, row: RequestRow, { column, why }: UnreadList, outcome: string): void {
  // The table name the schema gives, so the line names the place a person mends.
  const table = getTableName(auditRequests);
  nameOnce(process.stderr, { file, place: `${table} ${row.id} ${outcome}` }, `rerail: ${file}: scan request ${row.id} of session ${row.sessionId} ${outcome}: `
    + `the ${column} of its ${table} row is not a JSON array of strings (${why}), which only a damaged file or a hand edit leaves.\n`);
}
/** A session's folder as it spelt it, and the repository Rerail recorded the session in; a caller's folder has none. */
interface SpeltFolder { readonly cwd: string; readonly repositoryId?: string | null }
function controls(
  databasePath: string,
  row: { cwd: string; endedAt: number | null },
  settings: AuditSettings | undefined,
  repositoryAudit: RepositoryAudit | undefined,
  owner?: { delivery: "background" | "next-event"; active: boolean },
): AuditControls {
  return {
    workspaceRoot: canonicalWorkspace(row.cwd),
    settings: settings ?? DEFAULT_AUDIT_SETTINGS,
    settingsPath: databasePath,
    delivery: owner?.delivery ?? "next-event",
    active: row.endedAt === null && (owner?.active ?? false),
    repositoryAudit: repositoryAudit ?? null,
  };
}
function requireSession(database: RerailDatabase, sessionId: string): SpeltFolder & { cwd: string; endedAt: number | null } {
  const row = database.select({ cwd: sessions.cwd, endedAt: sessions.endedAt, repositoryId: sessions.repositoryId }).from(sessions).where(eq(sessions.sessionId, sessionId)).get();
  if (row === undefined) throw new Error(`Unknown Rerail session: ${sessionId}`);
  return row;
}
function processIsLive(processId: number): boolean {
  return processId === process.pid || processState(processId) !== "gone";
}
/** The session's owner row as `database` reads it, unchanged. */
interface AuditControlHotStatements {
  readonly dataVersion: Database.Statement<[], number>;
  readonly settingsByRoot: Database.Statement<[string], SettingsRow>;
  readonly hasQueued: Database.Statement<[string], number>;
  readonly ownerBySession: Database.Statement<[string], { delivery: "background" | "next-event"; active: number; processId: number; token: string }>;
}

const auditControlHotStatements = new WeakMap<Database.Database, AuditControlHotStatements>();

function hotControlStatements(database: RerailDatabase): AuditControlHotStatements {
  const client = database.$client;
  let cached = auditControlHotStatements.get(client);
  if (cached === undefined) {
    cached = {
      dataVersion: client.prepare<[], number>("PRAGMA data_version").pluck() as Database.Statement<[], number>,
      settingsByRoot: client.prepare<[string], SettingsRow>(
        "SELECT workspace_root AS workspaceRoot, settings_json AS settings, updated_at AS updatedAt FROM audit_settings WHERE workspace_root = ?",
      ),
      hasQueued: client
        .prepare<[string], number>("SELECT 1 FROM audit_requests WHERE session_id = ? AND status = 'queued' LIMIT 1")
        .pluck() as Database.Statement<[string], number>,
      ownerBySession: client.prepare<[string], { delivery: "background" | "next-event"; active: number; processId: number; token: string }>(
        "SELECT delivery, active, process_id AS processId, token FROM policy_session_owners WHERE session_id = ?",
      ),
    };
    auditControlHotStatements.set(client, cached);
  }
  return cached;
}

function ownerRow(database: RerailDatabase, sessionId: string) {
  const row = hotControlStatements(database).ownerBySession.get(sessionId);
  return row === undefined ? undefined : { ...row, active: Boolean(row.active) };
}
function alreadyOwned(sessionId: string): Error {
  return new Error(`Rerail session ${sessionId} is already owned by a live runtime`);
}

/** An open session with its owner row, as a start finds it, and when it was last heard from. */
interface OwnedOpenSession {
  readonly sessionId: string;
  readonly processId: number;
  readonly token: string;
  readonly heardAt: number;
}

/** `answer`, asked once per distinct key. */
function askedOnce<K, V>(answer: (key: K) => V): (key: K) => V {
  const answers = new Map<K, V>();
  return key => {
    if (!answers.has(key)) answers.set(key, answer(key));
    return answers.get(key)!;
  };
}

/**
 * The tokens of the claims this process made under no lock (`registerOwner`) and has not let go (`releaseOwner`): a
 * row that names this process and none of them is a process's that the system gave the same pid before. The row's
 * time cannot tell: the wall clock can step back after this process started (NTP, a virtual machine resumed), and a
 * claim made since then reads as made before the start. Holds one token per session this process holds under no lock.
 */
const claimsHereWithoutLock = new Set<string>();

/**
 * The tokens of the claims this process asked for (`registerOwner`) that wait in its record writer for the lock: each
 * leaves once its write runs, or once the writer settles without it. A session reopened meanwhile keeps its claim by
 * them (`holdsOwner`), whatever runtime of this process reopens it, where a second claim, behind the first, would be
 * refused once both were made.
 */
const claimsWaiting = new Set<string>();

/** A claim as `registerOwner` asks for it: made once every statement of its write has run. */
interface AskedClaim {
  readonly token: string;
  made: boolean;
}

/**
 * Follows a claim kept for the lock (`registerOwner`). Once no write of this process waits, the writer has made it or
 * said on stderr why not (a refusal, a failure, a drop past what may wait): a claim not made is said with its
 * session, leaves this process's claims and is told to `lost`.
 */
function followKeptClaim(
  records: RecordWriter,
  sessionId: string,
  claim: AskedClaim,
  lost: ((claim: PolicyOwnerClaim) => void) | undefined,
): void {
  claimsWaiting.add(claim.token);
  void records.settled().then(() => {
    if (claim.made) return;
    claimsWaiting.delete(claim.token);
    claimsHereWithoutLock.delete(claim.token);
    process.stderr.write(`rerail: the claim on session ${sessionId} was not made, so this process does not own it\n`);
    lost?.({ token: claim.token });
  });
}

/**
 * Whether the runtime that wrote `owner` has ended, so the session it holds is no one's: the process the row names is
 * gone; or the row was written under an engine service's lock that is free now (`ownerLockFreed`), however that service
 * ended and whatever process holds its pid; or, written under none, it names this process but this process did not
 * make the claim (`claimsHereWithoutLock`), a process the system gave the same pid did.
 */
function writerEnded(owner: OwnedOpenSession, live: (processId: number) => boolean, freed: (lockId: string) => boolean): boolean {
  if (!live(owner.processId)) return true;
  const lockId = ownerLockOf(owner.token);
  if (lockId !== undefined) return freed(lockId);
  return owner.processId === process.pid && !claimsHereWithoutLock.has(owner.token);
}

/** Durable controls keyed by canonical workspace, with requests kept session-local. */
export class SqliteAuditControlStore {
  readonly path: string;
  readonly #database: RerailDatabase;
  constructor(databasePath: string, database?: RerailDatabase) { this.path = databasePath; this.#database = database ?? openRerailDatabase(databasePath); }

  /**
   * `work` in one transaction, which no lock wait of this thread's takes the lock during (`apartFromLockWaits`): each
   * transaction here reads before it writes, so SQLite fails its write at once against a holder rather than wait, and
   * a lock wait takes the lock to learn it is free.
   */
  #transactionApart<T>(work: () => T): T {
    return apartFromLockWaits(this.path, () => this.#database.transaction(work));
  }

  /**
   * SQLite's `PRAGMA data_version` on this store's connection: it changes when any other connection commits to the
   * database, and stays put otherwise, so a poller can tell that nothing it reads here changed without reading it.
   */
  dataVersion(): number {
    return hotControlStatements(this.#database).dataVersion.get()!;
  }

  /**
   * This store's use of the database's record writer, taken at its first claim or release: a runtime's session store has
   * the file's writer open by then, so no connection opens on the thread answering a hook, and a store that never claims
   * takes none.
   */
  #records: RecordWriter | undefined;
  #recordWriter(): RecordWriter {
    this.#records ??= openRecordWriter(this.path);
    return this.#records;
  }

  #interruptOwned(sessionId: string, error: string, database = this.#database, finishedAt = Date.now()): void {
    const update = { status: "interrupted" as const, finishedAt, error };
    for (const status of ["queued", "running"] as const)
      database.update(auditRequests).set(update).where(and(eq(auditRequests.sessionId, sessionId), eq(auditRequests.status, status))).run();
  }
  #owner(sessionId: string, database = this.#database): { delivery: "background" | "next-event"; active: boolean; processId: number; token: string } | undefined {
    const owner = ownerRow(database, sessionId);
    if (owner === undefined || !owner.active) return owner;
    if (processIsLive(owner.processId)) return owner;
    this.#interruptOwned(sessionId, "Owning runtime exited before scan could complete", database);
    database.update(policySessionOwners).set({ active: false, updatedAt: Date.now() }).where(eq(policySessionOwners.sessionId, sessionId)).run();
    return { ...owner, active: false };
  }

  /**
   * The settings saved for the folder `workspaceRoot` as spelt here. A session reading its own passes the repository
   * Rerail recorded it in, which ties a row Rerail 0.1.4 saved under that spelling to the folder as its row would
   * ({@link #savedHere}), so the read needs no session row.
   */
  readonly #canonicalWorkspaces = new Map<string, string>();

  #canonicalWorkspace(workspaceRoot: string): string {
    const known = this.#canonicalWorkspaces.get(workspaceRoot);
    if (known !== undefined) return known;
    const resolved = canonicalWorkspace(workspaceRoot);
    this.#canonicalWorkspaces.set(workspaceRoot, resolved);
    return resolved;
  }

  getWorkspaceSettings(workspaceRoot: string, repositoryId: string | null = null): AuditSettings | undefined {
    return this.#settings(this.#canonicalWorkspace(workspaceRoot), { cwd: workspaceRoot, repositoryId })?.settings;
  }

  /**
   * The settings saved for the folder, as {@link #settingsRow} finds them on `database` (`storedSettings`). A row whose
   * text holds no JSON object reads as none, so the checkout runs with the defaults and `rerail settings` can save over
   * it; it, or a row this version reads in part, is named once.
   */
  #settings(workspaceRoot: string, spelt: SpeltFolder, database = this.#database): StoredSettings | undefined {
    const row = this.#settingsRow(workspaceRoot, spelt, database);
    if (row === undefined) return undefined;
    const settings = storedSettings(row.settings);
    if (typeof settings === "string") {
      saySettingsUnread(this.path, row, settings);
      return undefined;
    }
    if (settings.why !== undefined) saySettingsReadInPart(this.path, row, settings.why);
    return settings;
  }

  /**
   * The row saved under `workspaceRoot`, the canonical key, else the one Rerail 0.1.4 and earlier saved for the same
   * folder under the key `spelt.cwd` (the folder as the session or caller spelt it) gave it on Windows. An older Rerail
   * sharing the database goes on writing that row, so it is read where it is rather than copied. Both keys are read in
   * one statement, prepared once for this store's own connection while a save on another connection prepares its own
   * ({@link #underEither}), so a folder with no row under either costs no more than a read of the canonical key alone.
   */
  #settingsRow(workspaceRoot: string, spelt: SpeltFolder, database = this.#database): SettingsRow | undefined {
    const earlier = this.#earlierKey(workspaceRoot, spelt.cwd);
    if (earlier === workspaceRoot) return hotControlStatements(database).settingsByRoot.get(workspaceRoot);
    const rows = this.#underEither(database).all({ stored: workspaceRoot, earlier });
    return rows.find(row => row.workspaceRoot === workspaceRoot) ?? rows.find(row => this.#savedHere(row, spelt));
  }

  #settingsUnderEither: ReturnType<typeof settingsUnderEither> | undefined;

  /** {@link settingsUnderEither} on `database`: kept for this store's own connection; a save on another prepares its own. */
  #underEither(database: RerailDatabase): ReturnType<typeof settingsUnderEither> {
    if (database !== this.#database) return settingsUnderEither(database);
    this.#settingsUnderEither ??= settingsUnderEither(database);
    return this.#settingsUnderEither;
  }

  /**
   * Whether the row Rerail 0.1.4 saved under the spelling `spelt.cwd` was saved for this folder. A letter or 8.3 name
   * can lead elsewhere than when 0.1.4 saved through it, so the row counts only where a fact ties it to this folder's
   * repository: the session's, else the one recorded for the folder under its stored spelling. Outside Git 0.1.4
   * recorded the folder under that same spelling, so the checkout recorded there names the repository the spelling
   * reached then; with none recorded there, nothing ties the row to this folder. A Git checkout was recorded under
   * Git's top level instead, so nothing says whose row it is, and it is read as 0.1.4 read it there.
   */
  #savedHere(row: { readonly recorded: string | null; readonly own: string | null }, spelt: SpeltFolder): boolean {
    if (row.recorded !== null) return row.recorded === (spelt.repositoryId ?? row.own);
    return !this.#outsideGit(spelt.cwd);
  }

  /** {@link outsideGit} once per folder spelling, as {@link #earlierKeys} holds its key: a `git init` there later keeps the answer. */
  readonly #outsideGit = askedOnce(outsideGit);

  /**
   * The keys Rerail 0.1.4 and earlier gave each folder spelling this store was asked about. The runtime reads a session's
   * settings before each of its events, so the realpath runs once per spelling rather than once per event; a link in
   * the path changed while this process runs keeps the key it had.
   */
  readonly #earlierKeys = new Map<string, string>();

  /** The key 0.1.4 gave `spelled` on Windows; `workspaceRoot` itself where the two cannot differ. */
  #earlierKey(workspaceRoot: string, spelled: string): string {
    if (process.platform !== "win32" || spelled === workspaceRoot) return workspaceRoot;
    const known = this.#earlierKeys.get(spelled);
    if (known !== undefined) return known;
    const earlier = earlierWorkspace(spelled);
    this.#earlierKeys.set(spelled, earlier);
    return earlier;
  }

  getSettings(sessionId: string): AuditControls {
    const session = requireSession(this.#database, sessionId);
    const workspaceRoot = canonicalWorkspace(session.cwd);
    // The audit of the checkout the session is in: the repository audit of the nearest folder at or above it.
    const folders = ancestors(workspaceRoot);
    const repositoryAudit = this.#database.select({
      workspaceRoot: repositoryAudits.workspaceRoot,
      sessionId: repositoryAudits.sessionId,
      auditId: repositoryAudits.auditId,
      status: repositoryAudits.status,
      startedAt: repositoryAudits.startedAt,
      finishedAt: repositoryAudits.finishedAt,
      error: repositoryAudits.error,
    }).from(repositoryAudits).where(inArray(repositoryAudits.workspaceRoot, folders)).all()
      .sort((left, right) => folders.indexOf(left.workspaceRoot) - folders.indexOf(right.workspaceRoot))
      .map(({ workspaceRoot: _root, ...row }) => row)[0];
    const owner = this.#owner(sessionId);
    return controls(
      this.path,
      session,
      this.#settings(workspaceRoot, session)?.settings,
      repositoryAudit === undefined ? undefined : repositoryAuditSchema.parse(repositoryAudit),
      owner,
    );
  }
  hasUserSettings(sessionId: string): boolean {
    const session = requireSession(this.#database, sessionId);
    return this.#settings(canonicalWorkspace(session.cwd), session) !== undefined;
  }
  /**
   * Saves `patch` over the settings of the session's checkout ({@link #saveSettings}) where {@link #savedOn} makes it,
   * and returns the settings saved.
   */
  updateSettings(sessionId: string, patch: z.input<typeof auditSettingsPatchSchema>, database?: RerailDatabase): AuditSettings {
    const parsed = auditSettingsPatchSchema.parse(patch);
    return this.#savedOn(database, on => {
      const session = requireSession(on, sessionId);
      return this.#saveSettings(canonicalWorkspace(session.cwd), parsed, session, on);
    });
  }
  /**
   * `updateSettings` for a checkout by its folder, before any session there exists: what its sessions start with. The
   * change starts from the settings {@link getWorkspaceSettings} reads for the folder as spelt here.
   */
  updateWorkspaceSettings(workspaceRoot: string, patch: z.input<typeof auditSettingsPatchSchema>, database?: RerailDatabase): AuditSettings {
    const parsed = auditSettingsPatchSchema.parse(patch);
    return this.#savedOn(database, on => this.#saveSettings(canonicalWorkspace(workspaceRoot), parsed, { cwd: workspaceRoot }, on));
  }
  /**
   * `save`, which reads the saved settings before it writes, on `database` inside its caller's write transaction when
   * one is given: the daemon gives its record writer's, through `writtenWhenFree`, so the save waits for another
   * process's write lock off the thread that answers hooks and merges over the row as it is once that lock is free.
   * Without one, on this store's own connection in {@link #transactionApart}, where another connection's lock fails
   * it at once.
   */
  #savedOn<T>(database: RerailDatabase | undefined, save: (database: RerailDatabase) => T): T {
    return database === undefined ? this.#transactionApart(() => save(this.#database)) : save(database);
  }
  /**
   * Merges `patch` over the checkout's saved settings, else the defaults, and saves the result under the canonical key,
   * both on `database`. The saved settings are read as the folder spelt `spelt` finds them, so a session's own spelling starts from what
   * Rerail 0.1.4 saved under it; that row stays for 0.1.4 to read. Saved settings whose text holds no JSON object count
   * as none ({@link #settings}), so the patch over the defaults replaces them. Each stored field this version does not
   * read and the patch does not set is saved as stored, so the build that wrote it finds it again. The default strategy,
   * `message`, is left out of the row, as rows read before the key existed, so a release that reads `{ scope, mode }`
   * strictly still reads every row that does not opt into an experimental strategy or hold such a field.
   */
  #saveSettings(workspaceRoot: string, patch: AuditSettingsPatch, spelt: SpeltFolder, database: RerailDatabase): AuditSettings {
    const { settings: before, unread } = this.#settings(workspaceRoot, spelt, database) ?? { settings: DEFAULT_AUDIT_SETTINGS, unread: {} };
    const settings = auditSettingsSchema.parse({ ...before, ...patch });
    const { steerStrategy, ...saved } = settings;
    const kept = Object.fromEntries(Object.entries(unread).filter(([key]) => !Object.hasOwn(patch, key)));
    const row = { ...(steerStrategy === "message" ? saved : settings), ...kept };
    database.insert(auditSettings).values({ workspaceRoot, settings: row, updatedAt: Date.now() })
      .onConflictDoUpdate({ target: auditSettings.workspaceRoot, set: { settings: row, updatedAt: Date.now() } }).run();
    return settings;
  }
  /**
   * Claim the audit of one checkout for this session: false while another live session audits it or once one completed.
   * An interrupted attempt was cut short and always runs again. A failed one runs again only when it can now come out
   * differently: it failed only for files read in part, which no longer fail an audit, or the compiled
   * catalog is not the one it ran against (`catalogRevision`; unknown when omitted). Anything else would fail the same
   * way at every session start. The audit runs off the session's request path, so a retry costs background work,
   * never a turn.
   */
  claimRepositoryAudit(sessionId: string, checkoutRoot: string, catalogRevision?: string): boolean {
    return this.#transactionApart(() => {
      requireSession(this.#database, sessionId);
      const workspaceRoot = canonicalWorkspace(checkoutRoot);
      const repositoryAudit = {
        workspaceRoot,
        sessionId,
        auditId: null,
        status: "running" as const,
        startedAt: Date.now(),
        finishedAt: null,
        error: null,
      };
      const inserted = this.#database.insert(repositoryAudits).values(repositoryAudit).onConflictDoNothing().run() as { changes: number };
      if (inserted.changes > 0) return true;
      const current = this.#database.select().from(repositoryAudits)
        .where(eq(repositoryAudits.workspaceRoot, workspaceRoot)).get();
      if (current === undefined || current.status === "completed") return false;
      if (current.status === "failed" && !this.#failedAuditCanDifferNow(current.auditId, catalogRevision)) return false;
      if (current.status === "running") {
        const owner = this.#database.select().from(policySessionOwners)
          .where(eq(policySessionOwners.sessionId, current.sessionId)).get();
        if (owner?.active && processIsLive(owner.processId)) return false;
      }
      this.#database.update(repositoryAudits).set(repositoryAudit)
        .where(eq(repositoryAudits.workspaceRoot, workspaceRoot)).run();
      return true;
    });
  }

  /**
   * Whether a failed repository audit may come out differently now. Only the failures it recorded tell: a recorded
   * failure no audit tolerates today (a budget, an adapter error) fails the same way again, and a failed audit with
   * nothing recorded, or none at all, has nothing to retry on.
   */
  #failedAuditCanDifferNow(auditId: string | null, catalogRevision: string | undefined): boolean {
    const failed = auditId === null
      ? undefined
      : this.#database.select({ failures: sql<string>`${audits.failures}`, catalogRevision: audits.catalogRevision })
        .from(audits).where(eq(audits.auditId, auditId)).get();
    if (failed === undefined) return false;
    if (failed.catalogRevision !== null && catalogRevision !== undefined && failed.catalogRevision !== catalogRevision) return true;
    return onlyToleratedFailures(failed.failures);
  }
  finishRepositoryAudit(
    sessionId: string,
    checkoutRoot: string,
    auditId: string | null,
    status: "completed" | "failed" | "interrupted",
    error: string | null = null,
  ): void {
    this.#database.update(repositoryAudits).set({
      // An error's text may quote what failed; it is kept scrubbed of secrets.
      auditId: auditId, status, error: error === null ? null : scrubSecrets(error), finishedAt: Date.now(),
    }).where(and(
      eq(repositoryAudits.workspaceRoot, canonicalWorkspace(checkoutRoot)),
      eq(repositoryAudits.sessionId, sessionId),
      eq(repositoryAudits.status, "running"),
    )).run();
  }
  /**
   * Every checkout audit the session still runs ends interrupted, a record write like the session's other end writes
   * (`endOwnership`). It reads first: an update takes the write lock even when it matches no row, and a session that
   * runs no checkout audit, as nearly every one does, then takes none.
   */
  interruptRepositoryAudit(sessionId: string): void {
    const running = and(eq(repositoryAudits.sessionId, sessionId), eq(repositoryAudits.status, "running"));
    const finishedAt = Date.now();
    const idle = (): boolean => this.#database.select({ sessionId: repositoryAudits.sessionId }).from(repositoryAudits)
      .where(running).limit(1).get() === undefined;
    this.#recordWriter().writeUnless(idle, database => database.update(repositoryAudits).set({
      status: "interrupted", finishedAt, error: "Session closed before repository diagnostic completed",
    }).where(running).run());
  }

  /**
   * Claims the session for this process, under the lock `lockId` of the engine service it runs in when it has one. The
   * claim is a record write (`openRecordWriter`), so it never waits on this thread for another process's write lock: made
   * now when the lock is free and no write waits, throwing as it fails; else kept behind this process's waiting writes,
   * the session's row among them, and made once the lock is given back, so the session opens at once all the same. A
   * live runtime's claim is refused at once as the database holds it now, and again as the claim is made. A kept claim
   * not made, refused, failed or dropped, is said with its session and told to `lost`, so its runtime lets it go.
   */
  registerOwner(
    sessionId: string,
    delivery: "background" | "next-event",
    lockId?: string | undefined,
    lost?: (claim: PolicyOwnerClaim) => void,
  ): PolicyOwnerClaim {
    const claim: AskedClaim = { token: ownerToken(lockId), made: false };
    const { token } = claim;
    const held = ownerRow(this.#database, sessionId);
    if (held?.active && processIsLive(held.processId)) throw alreadyOwned(sessionId);
    const records = this.#recordWriter();
    records.write(database => {
      claimsWaiting.delete(token);
      requireSession(database, sessionId);
      const owner = this.#owner(sessionId, database);
      if (owner?.active) throw alreadyOwned(sessionId);
      if (owner !== undefined) this.#interruptOwned(sessionId, "Owning runtime was replaced before scan could complete", database);
      database.insert(policySessionOwners).values({ sessionId, delivery, active: true, processId: process.pid, token, updatedAt: Date.now() })
        .onConflictDoUpdate({ target: policySessionOwners.sessionId, set: { delivery, active: true, processId: process.pid, token, updatedAt: Date.now() } }).run();
      // The runtime opened the record just before this claim; another daemon's sweep may have ended it in between, as
      // the row this claim replaces was a writer's that ended (`endSessionsOfEndedOwners`). The session is open.
      database.update(sessions).set({ endedAt: null }).where(eq(sessions.sessionId, sessionId)).run();
      claim.made = true;
    });
    if (!claim.made) followKeptClaim(records, sessionId, claim, lost);
    if (lockId === undefined) claimsHereWithoutLock.add(token);
    return { token };
  }
  /**
   * Writes the owner row of `claim`, which this process made (`registerOwner`) and still holds, again where another
   * connection removed it with the session's rows, as putting back a database copied before the session began does, so
   * the session's scans are claimed and its end is swept as before. A row already there, this claim's or another
   * runtime's, is left as it is: a live runtime's claim is never taken.
   */
  claimAgain(sessionId: string, delivery: "background" | "next-event", claim: PolicyOwnerClaim): void {
    this.#database.insert(policySessionOwners)
      .values({ sessionId, delivery, active: true, processId: process.pid, token: claim.token, updatedAt: Date.now() })
      .onConflictDoNothing().run();
  }
  /**
   * Whether `claim` still owns the session for this process: the claim a suspended session kept, which its next open
   * takes back without interrupting the scans queued for it. False once its owner was released or replaced. A claim
   * still waiting for the lock in this process holds it: made, it is the owner row; not made, its runtime is told.
   */
  holdsOwner(sessionId: string, claim: PolicyOwnerClaim): boolean {
    if (claimsWaiting.has(claim.token)) return true;
    const owner = this.#owner(sessionId);
    return owner?.active === true && owner.token === claim.token && owner.processId === process.pid;
  }
  /**
   * Lets the session go, a record write like its claim (`registerOwner`): a claim still waiting for the lock is made before
   * its release, which made first would find no row of it and leave the session held once the claim landed.
   */
  releaseOwner(sessionId: string, claim: PolicyOwnerClaim): void {
    const updatedAt = Date.now();
    this.#recordWriter().write(database => database.update(policySessionOwners).set({ active: false, updatedAt })
      .where(and(eq(policySessionOwners.sessionId, sessionId), eq(policySessionOwners.token, claim.token))).run());
    claimsHereWithoutLock.delete(claim.token);
  }
  /**
   * Ends `claim`'s hold on the session, as the session's end does: its queued and running scans end interrupted and its
   * owner is let go, in one record write, so neither waits on this thread for another process's write lock and both
   * come after the claim when it still waits for that lock. The owner row is read inside the write: a claim refused
   * once the lock was given back finds another runtime's row there, and leaves that runtime's scans and row as they are.
   */
  endOwnership(sessionId: string, claim: PolicyOwnerClaim): void {
    const at = Date.now();
    this.#recordWriter().write(database => {
      const owner = ownerRow(database, sessionId);
      if (owner?.active !== true || owner.token !== claim.token) return;
      this.#interruptOwned(sessionId, "Session closed before scan could complete", database, at);
      database.update(policySessionOwners).set({ active: false, updatedAt: at })
        .where(and(eq(policySessionOwners.sessionId, sessionId), eq(policySessionOwners.token, claim.token))).run();
    });
    claimsHereWithoutLock.delete(claim.token);
  }
  /**
   * Ends each open session whose owner row's writer has ended (`writerEnded`), as a daemon stopped by a machine
   * restart, its heap limit or a kill leaves every session it held or had let go of while quiet: its scans still queued
   * and its checks still running are interrupted (a check whose finish a power cut took would read as running for
   * good otherwise, as would one a kill stopped, in a session that never opens again) and its owner released, as when
   * its owner is found gone, and its record ends `idleMs` after it was last heard from (its newest recorded event, else
   * its start), as the idle close of a daemon still running would have ended it, and at the latest at `now`. A check
   * still running finishes at the later of its own start and that end, so its time does not grow by the wait for this
   * start: at the session's end when it started by then, at its own start when it started later (a session kept open
   * because it owes a scan can start one after it), and at `now` when its start is later than `now`. Each process and
   * each lock is asked once. One query and one transaction; returns how many sessions it ended.
   */
  endSessionsOfEndedOwners(idleMs: number, now: number): number {
    return this.#transactionApart(() => {
      const open = this.#database.all<OwnedOpenSession>(sql`
        SELECT ${sessions.sessionId} AS sessionId, ${policySessionOwners.processId} AS processId,
          ${policySessionOwners.token} AS token,
          coalesce((SELECT ${events.observedAt} FROM ${events} WHERE ${events.sessionId} = ${sessions.sessionId}
            ORDER BY ${events.sequence} DESC LIMIT 1), ${sessions.startedAt}) AS heardAt
        FROM ${sessions} JOIN ${policySessionOwners} ON ${policySessionOwners.sessionId} = ${sessions.sessionId}
        WHERE ${sessions.endedAt} IS NULL
      `);
      const live = askedOnce(processIsLive);
      const freed = askedOnce((lockId: string) => ownerLockFreed(this.path, lockId));
      const ended = open.filter(owner => writerEnded(owner, live, freed));
      if (ended.length > 0) this.#endAbandoned(ended, idleMs, now);
      return ended.length;
    });
  }
  /**
   * Whether an open session's owner row was written under the lock `lockId` (`ownerToken`), so its lock file must stay
   * until a sweep has ended that session: a row whose lock has no file reads as a writer's that may still run.
   */
  namesOwnerLock(lockId: string): boolean {
    return this.#database.select({ sessionId: policySessionOwners.sessionId }).from(policySessionOwners)
      .innerJoin(sessions, eq(sessions.sessionId, policySessionOwners.sessionId))
      .where(and(isNull(sessions.endedAt), like(policySessionOwners.token, `${lockId}.%`))).limit(1).get() !== undefined;
  }
  #endAbandoned(ended: readonly OwnedOpenSession[], idleMs: number, now: number): void {
    const ids = ended.map(owner => owner.sessionId);
    const at = Date.now();
    this.#database.update(auditRequests).set({ status: "interrupted", finishedAt: at, error: "Owning runtime exited before scan could complete" })
      .where(and(inArray(auditRequests.sessionId, ids), inArray(auditRequests.status, ["queued", "running"]))).run();
    this.#database.update(policySessionOwners).set({ active: false, updatedAt: at }).where(inArray(policySessionOwners.sessionId, ids)).run();
    for (const { sessionId, heardAt } of ended) {
      const endedAt = Math.min(heardAt + idleMs, now);
      this.#database.update(audits).set({ status: "interrupted", finishedAt: sql`min(max(${audits.startedAt}, ${endedAt}), ${now})` })
        .where(and(eq(audits.sessionId, sessionId), eq(audits.status, "running"))).run();
      this.#database.update(sessions).set({ endedAt }).where(eq(sessions.sessionId, sessionId)).run();
    }
  }
  /**
   * Queues an audit of the session's workspace. A git-diff one reads Git's diff first without holding the thread, so
   * the process serves other requests while Git runs; the session's state is read once that read has answered.
   */
  async requestAudit(sessionId: string, input: z.input<typeof auditRequestInputSchema>): Promise<AuditRequest> {
    const parsed = auditRequestInputSchema.parse(input);
    requireSession(this.#database, sessionId);
    const { workspaceRoot } = this.getSettings(sessionId);
    const diff = (parsed.scope ?? "git-diff") === "git-diff";
    const selection = diff ? await this.#diffSelection(workspaceRoot) : { paths: [], error: null };
    return this.#recordRequest(sessionId, { workspaceRoot, scope: diff ? "touched-files" : "repository", ...selection });
  }
  /** The files Git's diff lists in `workspaceRoot`, or why it gave none. */
  async #diffSelection(workspaceRoot: string): Promise<{ paths: string[]; error: string | null }> {
    try {
      const paths = await gitDiffPaths(workspaceRoot, path =>
        this.#database.select({ path: checkouts.checkoutPath }).from(checkouts).where(eq(checkouts.checkoutPath, path)).get() !== undefined);
      return { paths, error: paths.length === 0 ? "Git diff contains no changed files" : null };
    } catch (error) {
      return { paths: [], error: `Could not read git diff: ${scrubSecrets(error instanceof Error ? error.message : String(error))}` };
    }
  }
  /** Records `request` for the session: queued, or failed with why its files or the session leave nothing to audit. */
  #recordRequest(sessionId: string, request: { workspaceRoot: string; scope: "touched-files" | "repository"; paths: string[]; error: string | null }): AuditRequest {
    const session = requireSession(this.#database, sessionId);
    const current = this.getSettings(sessionId);
    const { workspaceRoot, scope, paths } = request;
    const id = randomUUID();
    const now = Date.now();
    let error = request.error;
    if (session.endedAt !== null) error = "Session is inactive";
    else if (!current.active) error = "Session has no live owning runtime";
    const status = error === null ? "queued" : "failed";
    this.#database.insert(auditRequests).values({
      id,
      sessionId,
      workspaceRoot,
      scope,
      mode: "log",
      paths,
      status,
      createdAt: now,
      startedAt: null,
      finishedAt: error === null ? null : now,
      auditIds: [],
      error,
    }).run();
    return this.listAuditRequests(sessionId).find(request => request.id === id)!;
  }
  /** Whether a scan request for the session waits in its queue, not yet claimed. */
  hasQueuedRequest(sessionId: string): boolean {
    return this.#database.select({ id: auditRequests.id }).from(auditRequests)
      .where(and(eq(auditRequests.sessionId, sessionId), eq(auditRequests.status, "queued"))).limit(1).get() !== undefined;
  }
  /** The session's scan requests, oldest first, without those whose stored text does not read (`#readRequest`). */
  listAuditRequests(sessionId: string): AuditRequest[] {
    requireSession(this.#database, sessionId);
    this.#owner(sessionId);
    return this.#database.select(REQUEST_COLUMNS).from(auditRequests).where(eq(auditRequests.sessionId, sessionId))
      .orderBy(asc(auditRequests.createdAt), asc(auditRequests.id)).all().flatMap(row => this.#readRequest(row) ?? []);
  }
  /** The request `id` names, as `#readRequest` reads it with `outcome`; undefined where there is none. */
  #request(id: string, outcome: string): AuditRequest | undefined {
    const row = this.#database.select(REQUEST_COLUMNS).from(auditRequests).where(eq(auditRequests.id, id)).get();
    return row === undefined ? undefined : this.#readRequest(row, outcome);
  }
  /**
   * The request `row` holds; undefined, its row named once with what that costs it (`outcome`), when its stored paths or
   * audit ids do not read.
   */
  #readRequest(row: RequestRow, outcome = LEFT_OUT): AuditRequest | undefined {
    const request = storedRequest(row);
    if (!("why" in request)) return request;
    sayRequestUnread(this.path, row, request, outcome);
    return undefined;
  }
  /** Atomically claims one queued request for the owning live runtime. */
  claim(sessionId: string, claim: PolicyOwnerClaim): AuditRequest | undefined {
    if (hotControlStatements(this.#database).hasQueued.get(sessionId) === undefined) return undefined;
    return this.#transactionApart(() => {
      const owner = this.#owner(sessionId);
      if (owner?.active !== true || owner.token !== claim.token || owner.processId !== process.pid) return undefined;
      return this.#claimOldest(sessionId);
    });
  }
  /**
   * Claims the session's oldest queued request. One whose stored text does not read (`storedRequest`) cannot run, so it
   * fails, named once, with the column that does not read, rather than stand first in the queue for good, and the next
   * is claimed. The queue is read once, so the claim ends after its last request whatever its writes do.
   */
  #claimOldest(sessionId: string): AuditRequest | undefined {
    const queue = this.#database.select(REQUEST_COLUMNS).from(auditRequests).where(and(eq(auditRequests.sessionId, sessionId), eq(auditRequests.status, "queued")))
      .orderBy(asc(auditRequests.createdAt), asc(auditRequests.id)).all();
    for (const queued of queue) {
      const request = storedRequest(queued);
      if ("why" in request) {
        sayRequestUnread(this.path, queued, request, "failed in place of running");
        this.#database.update(auditRequests).set({ status: "failed", finishedAt: Date.now(), error: `The request's stored ${request.column} is not a JSON array of strings` })
          .where(eq(auditRequests.id, queued.id)).run();
        continue;
      }
      const claimed = this.#database.update(auditRequests).set({ status: "running", startedAt: Date.now() })
        .where(and(eq(auditRequests.id, queued.id), eq(auditRequests.status, "queued"))).returning(REQUEST_COLUMNS).get();
      return claimed === undefined ? undefined : this.#readRequest(claimed);
    }
    return undefined;
  }
  finish(id: string, status: "completed" | "failed" | "interrupted", auditIds: readonly string[], error: string | null = null): void {
    const finishedAt = Date.now();
    const finished = this.#database.update(auditRequests).set({ status, auditIds: [...auditIds], error: error === null ? null : scrubSecrets(error), finishedAt })
      .where(and(eq(auditRequests.id, id), eq(auditRequests.status, "running"))).returning({ id: auditRequests.id }).get();
    if (finished === undefined && status === "interrupted" && auditIds.length > 0) {
      // Closing the session can record interruption before native work returns its audit IDs.
      this.#database.update(auditRequests).set({ auditIds: [...auditIds] })
        .where(and(eq(auditRequests.id, id), eq(auditRequests.status, "interrupted"))).run();
    }
    this.#recordRepositoryAudit(id);
  }
  /**
   * Records the request `id` names as its checkout's repository audit, by the last audit it produced, once it has
   * started and finished; a request that does not read (`#readRequest`) records none.
   */
  #recordRepositoryAudit(id: string): void {
    const request = this.#request(id, "ended, but is not recorded as its checkout's repository audit");
    const auditId = request?.auditIds.at(-1);
    if (request === undefined || auditId === undefined) return;
    const { sessionId, startedAt, finishedAt, error } = request;
    if (startedAt === null || finishedAt === null) return;
    const set = { sessionId, auditId, status: settledStatus(request.status), startedAt, finishedAt, error };
    this.#database.insert(repositoryAudits).values({ workspaceRoot: request.workspaceRoot, ...set })
      .onConflictDoUpdate({ target: repositoryAudits.workspaceRoot, set }).run();
  }
  close(): void {
    this.#records?.close();
    this.#database.$client.close();
  }
}
