import { constants as bufferLimits } from "node:buffer";
import { constants, existsSync, lstatSync, writeFileSync } from "node:fs";
import { type FileHandle, opendir } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { serialize } from "node:v8";
import { parseArguments } from "../daemon/daemon.js";
import { storedFailures, storedViolations } from "../engine/audit/audit-store.js";
import { recordFindings } from "../engine/storage/audit-history.js";
import { sidecarWriter } from "../engine/file-replace.js";
import { processStartedAtThroughEngine, processState, START_CLOCK_SLACK_MS } from "../engine/process-liveness.js";
import { scrubSecrets, scrubValue } from "../engine/secret-scrub.js";
import { eventCopy, payloadText, V8_ONLY_PAYLOAD } from "../engine/storage/damage/event-payload.js";
import { openNoFollow } from "../engine/no-follow.js";
import { DATABASE_RECOVERY_ADVICE, sqliteCorruption } from "../engine/storage/damage/database-damage.js";
import { openRerailDatabase, openSqliteDatabase, RERAIL_DATABASE_FILE, type RerailDatabase } from "../engine/storage/database.js";
import { hookFailureForDisk } from "../engine/storage/hook-records/hook-failures.js";
import { readLedgerFile } from "../engine/storage/ledger-paths.js";
import { defaultRerailHome, HOME_LOGS } from "../engine/storage/rerail-home.js";
import { type LeftoverChildFolders, removeLeftoverChildFolders } from "../engine/rr/rr-child-process.js";
import { storedList } from "../engine/storage/stored-list.js";
import { tableColumns } from "../engine/storage/table-probe.js";
import { type HookHost, withPendingFileLock } from "../harness/hook-adapter.js";
import { eraseFreedHistory, type EraseResult, preUpdateSnapshotPath } from "./project-cli.js";
import {
  heldCopyStore, isRecordLine, openRecordLines, type LineStore, type RecordFolder, type RecordStore, scrubbedRecordLine,
  SESSION_RECORD_STORES, type WholeStore, writeRecord,
} from "../runtime/session-records.js";
import { defaultStorageRoot, sessionDirectory } from "../runtime/session-paths.js";

/** Rows read and rewritten per transaction: a running daemon waits on at most one batch. */
const BATCH_ROWS = 500;
/** Passes `rewriteAppendedFile` makes over a file before it is left for the next run. */
const REWRITE_ATTEMPTS = 5;
/** How long `rewriteAppendedFile` waits for a line being appended to end before it reads the file again. */
const MID_LINE_WAIT_MS = 50;
/** Only this form reserves room. Other lines go through the file's scrubber. */
const RESERVE_LINE = { start: '{"rerail-scrub-reserve":"', fill: " ", end: '"}' } as const;
/** The hosts whose hooks hold steers between hooks (`<storageRoot>/<host>-pending`). */
const PENDING_HOSTS = Object.keys({ "claude-code": true, codex: true, cursor: true } satisfies Record<HookHost, true>) as HookHost[];
/** Written once the hint to run `rerail scrub` was shown (or had nothing to scrub), so it is shown once. */
export const SCRUB_HINT_FILE = "scrub-hint.json";

/** What `rerail scrub` rewrote in one database: rows changed, of those it read. */
interface DatabaseReport extends EraseResult {
  failedRows: string[];
  events: { scrubbed: number; read: number };
  /** Events whose binary copy did not decode: rebuilt from their scrubbed text, or removed with nothing to rebuild from. */
  unreadableCopies: Record<UnreadableCopy, number>;
  audits: { scrubbed: number; read: number };
  auditPages: { scrubbed: number; read: number };
  /** Each audit or result page whose stored findings list does not read (`UnreadList`), with the list and why. */
  unreadAudits: UnreadAudit[];
  errors: number;
  /** Work links whose URL it rewrote (`scrubWorkLinks`). */
  workLinks: number;
  /** The reasons of `rerail feedback` notes it rewrote. */
  feedbackNotes: number;
}

/** What `rerail scrub` rewrote below the checkouts' session folders, the files it left, and the folders it could not list. */
interface SessionFilesReport {
  /** Lines rewritten in the files a session appends to (its ledger and its watermarks), and the files, its ledgers. */
  lines: number;
  files: number;
  /** Files rewritten in the held-steers folders: held steers and the files hooks keep beside them. */
  pendingFiles: number;
  checkouts: number;
  /** Busy files and failed reads can be retried. A damaged held file needs a different remedy. */
  skipped: string[];
  damaged: string[];
  /** Folders we could not list. */
  warnings: Set<string>;
  /** What a secret may stay in, with what removes it: an unfinished line left intact, a replacement no run can decide. */
  left: Set<string>;
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** The JSON value `json` holds, or undefined when it is no JSON. */
function jsonValue(json: string): { value: unknown } | undefined {
  try {
    return { value: JSON.parse(json) };
  } catch {
    return undefined;
  }
}

/** What became of a binary copy that did not decode: rebuilt from the scrubbed text, or removed with no payload left. */
type UnreadableCopy = "rebuilt" | "removed";

interface PayloadUpdate {
  json: string;
  v8: Buffer | null;
  unreadableCopy?: UnreadableCopy;
}

/** Replace an unreadable copy even when the text is clean. The placeholder holds no payload to recover. */
function scrubbedText(json: string, v8: Buffer | null): PayloadUpdate | undefined {
  if (v8 !== null) {
    const read = jsonValue(json);
    if (read === undefined) return { json: scrubSecrets(json), v8: null, unreadableCopy: "removed" };
    const value = scrubValue(read.value);
    const text = payloadText(value);
    return text === V8_ONLY_PAYLOAD
      ? { json: text, v8: null, unreadableCopy: "removed" }
      : { json: text, v8: serialize(value), unreadableCopy: "rebuilt" };
  }
  const text = scrubSecrets(json);
  return text === json ? undefined : { json: text, v8: null };
}

/** The members of every object in `value`, at any depth: as many as a JSON text that reads as `value` holds. */
function memberCount(value: unknown): number {
  if (Array.isArray(value)) return value.reduce((count: number, item: unknown) => count + memberCount(item), 0);
  if (typeof value !== "object" || value === null) return 0;
  return Object.values(value).reduce((count: number, item: unknown) => count + 1 + memberCount(item), 0);
}

/** Where the JSON string that opens at `start` in `text` ends, past its closing quote. */
function stringEnd(text: string, start: number): number {
  let index = start + 1;
  while (index < text.length && text[index] !== '"') index += text[index] === "\\" ? 2 : 1;
  return index + 1;
}

/** The members of every object in the JSON text `text`: each has one `:` outside the text's strings. */
function membersInText(text: string): number {
  let count = 0;
  for (let index = 0; index < text.length; index += 1) {
    if (text[index] === '"') index = stringEnd(text, index) - 1;
    else if (text[index] === ":") count += 1;
  }
  return count;
}

/**
 * Whether `stored`, a JSON text that reads as `value`, holds a member `JSON.parse` drops: the first of two equal names
 * in one object, which it drops for the last. Only a hand edit makes one. Such a text holds more members than its
 * value, whatever the dropped member holds and however its name or value is spelled: a token written in JSON's `\u`
 * escapes is no token to a text rule. Such a text is written again from its value, which the member is no part of.
 */
function hidesMember(stored: string, value: unknown): boolean {
  return membersInText(stored) > memberCount(value);
}

/**
 * Whether `stored`, the JSON text of a value the walk (`scrubValue`) left as it is, holds a secret a text rule reads in
 * the text itself, as in a text that is no JSON or across two of its strings, and the store would now write that value
 * otherwise (`written`): an event's text beside its `node:v8` copy, which is then written again from that copy.
 */
function heldOnlyInText(stored: string, written: () => string): boolean {
  return scrubSecrets(stored) !== stored && written() !== stored;
}

/**
 * Whether a stored event payload's text `json` holds what the value read from its row (`stored`) lacks: a member a
 * later one of the same name hides (`hidesMember`), where the row's `node:v8` copy is that value a secret in the
 * text's own value, or a secret only a text rule reads in it (`heldOnlyInText`).
 */
function payloadTextHoldsMore(json: string, v8: Buffer | null, stored: { value: unknown }): boolean {
  const read = v8 === null ? stored : jsonValue(json);
  const ownValue = read !== undefined && (hidesMember(json, read.value) || (v8 !== null && scrubValue(read.value) !== read.value));
  return ownValue || heldOnlyInText(json, () => payloadText(stored.value));
}

/**
 * Prefer a readable `node:v8` copy. Rewrite text holding what its value lacks (`payloadTextHoldsMore`), and
 * fall back to the stored text if the copy does not read. Return undefined when neither form needs a rewrite.
 */
function scrubbedPayload(json: string, v8: Buffer | null): PayloadUpdate | undefined {
  const stored = v8 === null ? jsonValue(json) : eventCopy(v8);
  if (stored === undefined) return scrubbedText(json, v8);
  const payload = stored.value;
  const scrubbed = scrubValue(payload);
  if (scrubbed !== payload) return { json: payloadText(scrubbed), v8: v8 === null ? null : serialize(scrubbed) };
  return payloadTextHoldsMore(json, v8, stored) ? { json: payloadText(payload), v8 } : undefined;
}

/**
 * A stored findings list that does not read: its text is no JSON array of objects. Only a damaged file or a hand edit
 * leaves one.
 */
interface UnreadList {
  readonly why: string;
  /** Left as it is, rather than scrubbed as text, which may leave no JSON where only JSON may be written (`scrubbedFindings`). */
  readonly left: boolean;
}

/**
 * How the audit store writes one findings list: each item with every string scrubbed but what identifies it, under
 * whatever key, so a list whose items hold renamed or added keys is scrubbed and stays JSON.
 */
interface FindingsList<Item> {
  readonly store: (items: readonly Item[]) => Item[];
}

/** An audit's or a result page's violations. */
const VIOLATIONS = { store: storedViolations };
/** An audit's or a result page's failures. */
const FAILURES = { store: storedFailures };

/**
 * A findings list that does not read, with its secrets replaced. One that is JSON has each of its strings scrubbed
 * first (`scrubValue`), as an event's payload is, since the walk reads each string as it is, where the list's text
 * escapes it: there the keyed rule of `scrubSecrets` reads a value in escaped quotes (`\"`), but not one holding
 * another escape (`\\`, `\n`) or in quotes escaped twice (`\\\"`). One that holds a member under the first of two
 * equal names, which `JSON.parse` drops (`hidesMember`), is written from its value, so that member goes too. Then every
 * list is scrubbed as text. No JSON reader reads such a list, so its text need not stay JSON.
 */
function scrubbedUnreadList(text: string): string {
  const stored = jsonValue(text);
  if (stored === undefined) return scrubSecrets(text);
  const scrubbed = scrubValue(stored.value);
  const asStored = scrubbed === stored.value && !hidesMember(text, stored.value);
  return scrubSecrets(asStored ? text : JSON.stringify(scrubbed));
}

/**
 * One stored findings list as the audit store now writes it (`list.store`), and, where it does not read, why: such a
 * list is scrubbed by `asText` (`scrubbedUnreadList`), so a secret in it goes and the audits after it are still read;
 * with no `asText` it is left as stored. `asText` takes the list's own type: a list read as stored is a
 * Buffer where the file holds a BLOB, so no function that takes only text can be given for it. A Buffer's bytes are
 * parsed as UTF-8 text, as `JSON.parse` reads a Buffer. A list that reads, whose text holds a member its items lack
 * (`hidesMember`), is written again from the items.
 */
function scrubbedList<Item, Stored extends string | Buffer>(
  stored: Stored,
  list: FindingsList<Item>,
  asText?: (text: Stored) => Stored,
): { text: string | Stored; unread: UnreadList | null } {
  const before = storedList(String(stored), "object");
  const left = asText === undefined;
  if (typeof before === "string") return { text: left ? stored : asText(stored), unread: { why: before, left } };
  // Objects, as `storedList` checked; the audit store wrote them as `Item`s.
  const items = before as Item[];
  const after = list.store(items);
  const changed = after.some((item, index) => item !== items[index]) || hidesMember(String(stored), items);
  return { text: changed ? JSON.stringify(after) : stored, unread: null };
}

/** An audit's two findings lists as the audit store now writes them, each read alone (`scrubbedList`). */
interface ScrubbedFindings {
  readonly violations: string | Buffer;
  readonly failures: string;
  /** Each list that does not read. */
  readonly unread: readonly (UnreadList & { readonly list: string })[];
}

/**
 * `row`'s findings JSON as the audit store now writes it, each list alone, so one that does not read costs only itself.
 * An audit's own violations text that does not read is left as it is: where the schema's history trigger is, it reads
 * every text written there with `json_each`, which fails on one that is no JSON, as a text scrubbed as text may be. A
 * result page's has no such reader.
 */
function scrubbedFindings(row: FindingsRow): ScrubbedFindings {
  const violations = row.pageIndex === undefined
    ? scrubbedList(row.violations, VIOLATIONS)
    : scrubbedList(row.violations, VIOLATIONS, scrubbedUnreadList);
  const failures = scrubbedList(row.failures, FAILURES, scrubbedUnreadList);
  const unread = ([["violations", violations.unread], ["failures", failures.unread]] as const)
    .flatMap(([list, read]) => (read === null ? [] : [{ list, ...read }]));
  return { violations: violations.text, failures: failures.text, unread };
}

/**
 * A findings list that does not read: the line that names it and what `rerail scrub` did with it, and, where it left
 * the list, the audit whose deletion finishes the scrub (`auditDeletion`).
 */
interface UnreadAudit {
  readonly line: string;
  readonly leftAudit?: string | Buffer;
}

/** `row`'s findings list that does not read, as `printUnreadAudits` names it. */
function unreadAudit(row: FindingsRow, { list, why, left }: ScrubbedFindings["unread"][number]): UnreadAudit {
  const line = `the stored ${list} of ${auditPlace(row)} do not read as a findings list (${why}), which only a damaged file or a hand edit leaves`;
  if (!left) return { line: `${line}; scrubbed as they are` };
  return {
    line: `${line}; left as they are, since a text written there must be JSON where Rerail's violation history reads it, so a secret in them stays until that audit is deleted`,
    leftAudit: row.auditId,
  };
}

type DatabaseScrub = { database: RerailDatabase; client: RerailDatabase["$client"]; failedRows: string[] };
type RewriteRow<Row> = (row: Row, write: (...values: unknown[]) => void) => void;

/**
 * Rewrites one table's rows in batches by `key`, ascending from `start` (its nulls select from the first row), each
 * batch in its own immediate transaction. `rewrite` calls `write` before counting a repair, or skips it to leave the
 * row. Older copies without the table or one of its `columns` (`[table, ...columns]`) are left as they are.
 */
function rewriteRows<Row extends Record<string, unknown>>(
  { client, failedRows }: DatabaseScrub,
  query: { columns: readonly [string, ...string[]]; select: string; update: string; start: readonly null[]; rewritten?: ((row: Row) => void) | undefined },
  key: (row: Row) => unknown[],
  rewrite: RewriteRow<Row>,
): { scrubbed: number; read: number } {
  const [table, ...columns] = query.columns;
  const present = new Set(tableColumns(client, table));
  if (!columns.every(column => present.has(column))) return { scrubbed: 0, read: 0 };
  const next = client.prepare(query.select);
  const write = client.prepare(query.update);
  let after: readonly unknown[] = query.start;
  let scrubbed = 0;
  let read = 0;
  for (;;) {
    const rows = next.all(...after, BATCH_ROWS) as Row[];
    if (rows.length === 0) break;
    client.transaction(() => {
      for (const [index, row] of rows.entries()) {
        try {
          rewrite(row, (...values) => {
            // One savepoint: a row whose follow-up write fails keeps its old text, and the next run tries it again.
            client.transaction(() => {
              write.run(...values, ...key(row));
              query.rewritten?.(row);
            })();
            scrubbed += 1;
          });
        } catch (error) {
          // SQLite can roll back the whole transaction. Otherwise only this row failed. Its key or error may hold secrets.
          if (!client.inTransaction) throw error;
          failedRows.push(`${table} row ${read + index + 1}`);
        }
      }
    }).immediate();
    read += rows.length;
    after = key(rows.at(-1)!);
  }
  return { scrubbed, read };
}

/**
 * Rewrites one text column of a table through `scrubSecrets`, as `rewriteRows` does, ordered by a text key
 * (`[table, key, column]`); how many rows it changed. A row whose text is null is passed over. The column is read as
 * text, as `scrubWorkLinks` reads a URL, so a value a damaged file or a hand edit left as a BLOB is scrubbed as its text
 * and never reaches the scrubber as bytes.
 */
function scrubTextColumn(run: DatabaseScrub, [table, key, column]: readonly [string, string, string]): number {
  return rewriteRows<{ id: string; text: string }>(run, {
    columns: [table, key, column],
    select: `SELECT ${key} AS id, CAST(${column} AS TEXT) AS text FROM ${table} `
      + `WHERE ${column} IS NOT NULL AND ${key} > coalesce(?, '') ORDER BY ${key} LIMIT ?`,
    update: `UPDATE ${table} SET ${column} = ? WHERE ${key} = ?`,
    start: [null],
  }, row => [row.id], (row, write) => {
    const text = scrubSecrets(row.text);
    if (text !== row.text) write(text);
  }).scrubbed;
}

/**
 * Rewrites the Rerail database's stored text through the scrubber the writers now use: event payloads, audit findings
 * and pages, audit error text, work-link URLs, and the reasons of `rerail feedback` notes. Then `eraseFreedPages` on
 * the same connection rewrites the file, so the replaced text cannot be read back from free pages or the WAL; its
 * failure is reported, not thrown, since the rows are done.
 *
 * An event's text is selected as text (`CAST(... AS TEXT)`), as `scrubTextColumn` reads one, and its `node:v8` copy as
 * a BLOB: SQLite keeps a type with each value, and one changed byte in a damaged file or an SQL edit stores a text as a
 * BLOB of the same bytes, or a BLOB as a text, which better-sqlite3 gives as a `Buffer`, or a string, that the reader
 * cannot take. The sequence is read as stored, so each write finds its row.
 */
function scrubDatabase(database: RerailDatabase): DatabaseReport {
  type EventRow = { sequence: number; payloadJson: string; payloadV8: Buffer | null };
  const run: DatabaseScrub = { database, client: database.$client, failedRows: [] };
  const unreadableCopies = { rebuilt: 0, removed: 0 };
  const events = rewriteRows<EventRow>(run, {
    columns: ["events", "sequence", "payload_json", "payload_v8"],
    select: "SELECT sequence, CAST(payload_json AS TEXT) AS payloadJson, CAST(payload_v8 AS BLOB) AS payloadV8 FROM events "
      + "WHERE sequence > coalesce(?, -1) ORDER BY sequence LIMIT ?",
    update: "UPDATE events SET payload_json = ?, payload_v8 = ? WHERE sequence = ?",
    start: [null],
  }, row => [row.sequence], (row, write) => {
    const payload = scrubbedPayload(row.payloadJson, row.payloadV8);
    if (payload === undefined) return;
    write(payload.json, payload.v8);
    if (payload.unreadableCopy !== undefined) unreadableCopies[payload.unreadableCopy] += 1;
  });
  const { audits, auditPages, unreadAudits } = scrubAudits(run);
  let errors = 0;
  for (const [table, key] of [["repository_audits", "workspace_root"], ["audit_requests", "id"]] as const) {
    errors += scrubTextColumn(run, [table, key, "error"]);
  }
  const workLinks = scrubWorkLinks(run);
  const feedbackNotes = scrubTextColumn(run, ["steer_feedback", "id", "reason"]);
  return {
    failedRows: run.failedRows, events, unreadableCopies, audits, auditPages, unreadAudits, errors, workLinks, feedbackNotes,
    ...eraseFreedHistory(database, "scrub"),
  };
}

/**
 * Rewrites each work link's URL as `linkWork` now stores it (`scrubSecrets`); the number rewritten. The URL is read as
 * text, so one a damaged file or a hand edit left as a BLOB is scrubbed as its text and never reaches the scrubber as
 * bytes.
 */
function scrubWorkLinks(run: DatabaseScrub): number {
  return rewriteRows<{ linkId: number; url: string }>(run, {
    columns: ["work_links", "link_id", "url"],
    select: "SELECT link_id AS linkId, CAST(url AS TEXT) AS url FROM work_links "
      + "WHERE url IS NOT NULL AND link_id > coalesce(?, -1) ORDER BY link_id LIMIT ?",
    update: "UPDATE work_links SET url = ? WHERE link_id = ?",
    start: [null],
  }, row => [row.linkId], (row, write) => {
    const url = scrubSecrets(row.url);
    if (url !== row.url) write(url);
  }).scrubbed;
}

/**
 * An `audits` row as `scrubAudits` reads it: its failures as text, and its key and its own violations as stored, so a
 * BLOB a damaged file or a hand edit left there is a Buffer, which the update's key matches.
 */
type AuditRow = { auditId: string | Buffer; pageIndex?: undefined; violations: string | Buffer; failures: string };
/** An `audit_result_pages` row as `scrubAudits` reads it: its key as stored, as an audit's is, and both lists as text. */
type PageRow = { auditId: string | Buffer; pageIndex: number; violations: string; failures: string };
/** A row whose findings `scrubAudits` rewrites: a result page has a `pageIndex`, an audit none. */
type FindingsRow = AuditRow | PageRow;

/**
 * Rewrites the audits' findings and their result pages (`scrubbedFindings`), and names each row whose stored list does
 * not read (`unreadAudit`), so a person knows which audit it is. The tables' CHECKs (`json_type(...) = 'array'`) are not
 * applied to these writes: on a row whose text is no JSON they fail whatever is written, and the scrubber writes only
 * arrays it serialized or a text that does not read with its secrets replaced.
 */
function scrubAudits(run: DatabaseScrub): Pick<DatabaseReport, "audits" | "auditPages" | "unreadAudits"> {
  const unreadAudits: UnreadAudit[] = [];
  const findings: RewriteRow<FindingsRow> = (row, write) => {
    const scrubbed = scrubbedFindings(row);
    const changed = scrubbed.violations !== row.violations || scrubbed.failures !== row.failures;
    if (changed) write(scrubbed.violations, scrubbed.failures);
    unreadAudits.push(...scrubbed.unread.map(unread => unreadAudit(row, unread)));
  };
  run.client.pragma("ignore_check_constraints = ON");
  try {
    return { ...rewriteFindings(run, findings), unreadAudits };
  } finally {
    run.client.pragma("ignore_check_constraints = OFF");
  }
}

/** Whether the file has this build's history tables, which the audit recorder writes (decision 0801), not triggers. */
function recordsFacts(client: RerailDatabase["$client"]): boolean {
  return tableColumns(client, "audit_violations").includes("at_merge_base");
}

/**
 * Rewrites the findings of `audits` and `audit_result_pages` rows through `findings`, as `rewriteRows` does. Each list
 * `scrubbedList` may scrub is read as text, so one stored as a BLOB reaches `scrubbedUnreadList` as a string, never a
 * Buffer. An audit's own violations are read as stored (`AuditRow`): they are never scrubbed as text, and a BLOB written
 * back as text would reach `recordFindings` as a list it cannot read. An audit's facts are recorded again from its
 * rewritten findings only in a file at this build's history schema: in one an earlier build left (the copy `rerail update`
 * keeps), that build's triggers derive them as the row is written, and this build's recorder would not fit its tables.
 */
function rewriteFindings(
  run: DatabaseScrub,
  findings: RewriteRow<FindingsRow>,
): Pick<DatabaseReport, "audits" | "auditPages"> {
  const audits = rewriteRows<AuditRow>(run, {
    columns: ["audits", "audit_id", "violations_json", "failures_json"],
    select: "SELECT audit_id AS auditId, violations_json AS violations, CAST(failures_json AS TEXT) AS failures FROM audits "
      + "WHERE audit_id > coalesce(?, '') ORDER BY audit_id LIMIT ?",
    update: "UPDATE audits SET violations_json = ?, failures_json = ? WHERE audit_id = ?",
    start: [null],
    // The audit's findings are its facts' source: they are recorded again from what it holds now (`audit-history.ts`).
    rewritten: recordsFacts(run.client) ? row => recordFindings(run.database, row.auditId) : undefined,
  }, row => [row.auditId], findings);
  const auditPages = rewriteRows<PageRow>(run, {
    columns: ["audit_result_pages", "audit_id", "page_index", "violations_json", "failures_json"],
    select: "SELECT audit_id AS auditId, page_index AS pageIndex, CAST(violations_json AS TEXT) AS violations, CAST(failures_json AS TEXT) AS failures "
      + "FROM audit_result_pages WHERE (audit_id, page_index) > (coalesce(?, ''), coalesce(?, -1)) ORDER BY audit_id, page_index LIMIT ?",
    update: "UPDATE audit_result_pages SET violations_json = ?, failures_json = ? WHERE audit_id = ? AND page_index = ?",
    start: [null, null],
  }, row => [row.auditId, row.pageIndex], findings);
  return { audits, auditPages };
}

/**
 * The audit, or the audit's result page, a `FindingsRow` is, in the words a line of the report uses: a key holding a
 * character no terminal shows as itself (`UNSHOWN`) is named by its bytes, as the delete names it (`keyLiteral`).
 */
function auditPlace(row: FindingsRow): string {
  const key = UNSHOWN.test(String(row.auditId)) ? keyLiteral(row.auditId) : String(row.auditId);
  return row.pageIndex === undefined ? `audit ${key}` : `result page ${row.pageIndex} of audit ${key}`;
}

/** A real folder at `path`, never a link to one. */
function realDirectory(path: string): boolean {
  try {
    return lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

/** The whole file, read by position from its start, so passes over one descriptor never depend on its offset. */
async function readWhole(handle: FileHandle): Promise<Buffer> {
  const chunks: Buffer[] = [];
  let position = 0;
  for (;;) {
    const chunk = Buffer.allocUnsafe(Math.max(64 * 1024, (await handle.stat()).size - position));
    const { bytesRead } = await handle.read(chunk, 0, chunk.length, position);
    if (bytesRead === 0) return Buffer.concat(chunks);
    chunks.push(chunk.subarray(0, bytesRead));
    position += bytesRead;
  }
}

async function writeAt(handle: FileHandle, bytes: Buffer, position: number): Promise<void> {
  for (let written = 0; written < bytes.length;) {
    written += (await handle.write(bytes, written, bytes.length - written, position + written)).bytesWritten;
  }
}

function reserveLine(bytes: number): string {
  const { start, fill, end } = RESERVE_LINE;
  const spaces = Math.max(0, bytes - start.length - end.length - 1);
  return `${start}${fill.repeat(spaces)}${end}\n`;
}

function isReserveLine(text: string): boolean {
  const { start, fill, end } = RESERVE_LINE;
  if (!text.startsWith(start)) return false;
  let suffix = start.length;
  while (text[suffix] === fill) suffix += 1;
  return text.slice(suffix) === end;
}

/**
 * A rewritten line as it is written: a record a rewrite brings to the reserve form, which the next pass drops, gets a
 * space after its opening brace. It reads as the same JSON and is kept, so only `reserveLine` writes that form.
 */
function outsideReserveForm(rewritten: string | undefined): string | undefined {
  return rewritten !== undefined && isReserveLine(rewritten) ? `{ ${rewritten.slice(1)}` : rewritten;
}

/** A final fragment can still be part of a write. Only a newline makes it a complete line. */
type RewriteLine = (line: string, complete: boolean) => string | undefined;

/**
 * Rewrites the complete lines of a file other processes append to through `rewriteLine` (the new line, or undefined
 * to keep it), and never loses or overwrites a line they append meanwhile. Every process that writes the files
 * `rerail scrub` rewrites this way opens them with `O_APPEND` and writes a line per write: the session runtime its
 * ledger lines (in the daemon or in a coding agent's own process), the daemon and the launcher that starts it their
 * output to `daemon.log`. What they append lands past the end of the file as last read here; only bytes before that
 * end are written, and the file never shrinks, so no append is cut off or written over.
 *
 * Lines that come out no longer than they were are written over in place, the last changed one padded at its end with
 * spaces (JSON and log readers ignore them). Longer ones need room first: a reserve line is appended, which lands after
 * whatever was appended since, and the next pass rewrites everything up to and including it, moving the lines between
 * along and dropping it. A reserve line is only appended after a complete line, so it never joins one cut short.
 * `openFile` opens the file with the given flags without following a link. The number of lines changed, or undefined
 * when the file was left: it kept ending mid-line where that line would change, or it was replaced while scrubbed.
 */
export async function rewriteAppendedFile(
  openFile: (flags: number) => Promise<FileHandle>,
  rewriteLine: RewriteLine,
): Promise<number | undefined> {
  const handle = await openForRewrite(openFile);
  if (handle === undefined) return 0;
  const appending: Appending = {};
  try {
    const stats = await handle.stat();
    if (!stats.isFile()) return 0;
    const target = { handle, openFile, rewriteLine, stats, appending };
    for (let attempt = 0; attempt < REWRITE_ATTEMPTS; attempt += 1) {
      const outcome = await rewriteAttempt(target, attempt === REWRITE_ATTEMPTS - 1);
      if (outcome !== "again") return outcome;
    }
    return undefined;
  } finally {
    await appending.handle?.close();
    await handle.close();
  }
}

/** The file opened to rewrite it; undefined when it is not there. */
async function openForRewrite(openFile: (flags: number) => Promise<FileHandle>, flags = constants.O_RDWR): Promise<FileHandle | undefined> {
  try {
    return await openFile(flags);
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") return undefined;
    throw error;
  }
}

/** The appender, opened for the first reserve line and kept for the next. */
interface Appending {
  handle?: FileHandle;
}

interface RewriteTarget {
  readonly handle: FileHandle;
  readonly openFile: (flags: number) => Promise<FileHandle>;
  readonly rewriteLine: RewriteLine;
  readonly stats: Awaited<ReturnType<FileHandle["stat"]>>;
  readonly appending: Appending;
}

/** The complete lines of a read of the file, rewritten: the reserve lines dropped and counted. */
interface RewritePass {
  /** Where the complete lines end. */
  readonly end: number;
  /** What follows the last complete line. */
  readonly tail: string;
  /** Whether the line being appended, cut short at the end of the read, would change. */
  readonly midLine: boolean;
  readonly lines: readonly Buffer[];
  readonly changed: number;
  readonly lastChanged: number;
  readonly reserves: number;
}

function rewrittenLines(bytes: Buffer, end: number, rewriteLine: RewriteLine): Pick<RewritePass, "lines" | "changed" | "lastChanged" | "reserves"> {
  // Lines as bytes: one kept is written back exactly as it was, even where it is not valid UTF-8.
  const lines: Buffer[] = [];
  let changed = 0;
  let lastChanged = -1;
  let reserves = 0;
  for (let start = 0; start < end;) {
    const stop = bytes.indexOf(0x0a, start);
    const line = bytes.subarray(start, stop);
    start = stop + 1;
    const text = line.toString("utf8");
    if (isReserveLine(text)) {
      reserves += 1;
      continue;
    }
    const rewritten = outsideReserveForm(rewriteLine(text, true));
    if (rewritten !== undefined) {
      changed += 1;
      lastChanged = lines.length;
    }
    lines.push(rewritten === undefined ? line : Buffer.from(rewritten, "utf8"));
  }
  return { lines, changed, lastChanged, reserves };
}

async function readRewritePass({ handle, rewriteLine }: RewriteTarget): Promise<RewritePass> {
  const bytes = await readWhole(handle);
  const end = bytes.lastIndexOf(0x0a) + 1;
  const tail = bytes.subarray(end).toString("utf8");
  const midLine = tail !== "" && rewriteLine(tail, false) !== undefined;
  return { end, tail, midLine, ...rewrittenLines(bytes, end, rewriteLine) };
}

/** Writes the pass over the old lines, the last changed one padded, when it fits; false when it needs room first. */
async function writeInPlace(handle: FileHandle, { lines, lastChanged, end }: RewritePass): Promise<boolean> {
  const size = rewrittenSize(lines);
  if (size > end) return false;
  await writeAt(handle, paddedLines(lines, lastChanged, end - size), 0);
  return true;
}

function paddedLines(lines: readonly Buffer[], lastChanged: number, spaces: number): Buffer {
  const padded = lastChanged === -1 ? lines.length - 1 : lastChanged;
  const newline = Buffer.from("\n");
  return Buffer.concat(lines.flatMap((line, index) => (
    index === padded ? [line, Buffer.from(`${" ".repeat(spaces)}\n`)] : [line, newline]
  )));
}

const rewrittenSize = (lines: readonly Buffer[]): number => lines.reduce((total, line) => total + line.length + 1, 0);

/** Appends a reserve line for what the pass lacks, or waits for the line being appended to end; undefined when the file was replaced. */
async function makeRoom({ openFile, stats, appending }: RewriteTarget, { tail, lines, end }: RewritePass): Promise<"again" | undefined> {
  if (tail !== "") {
    await delay(MID_LINE_WAIT_MS);
    return "again";
  }
  if (appending.handle === undefined) {
    appending.handle = await openFile(constants.O_WRONLY | constants.O_APPEND);
    const appended = await appending.handle.stat();
    if (appended.ino !== stats.ino || appended.dev !== stats.dev) return undefined;
  }
  await appending.handle.write(reserveLine(rewrittenSize(lines) - end), null, "utf8");
  return "again";
}

/** A file of nothing but reserve lines keeps them: dropping them would leave only padding, which is no JSON. */
const leavesUnchanged = ({ changed, reserves, lines }: RewritePass): boolean => changed === 0 && (reserves === 0 || lines.length === 0);

/** One pass over the file: what it comes to, or "again" when it takes another. */
async function rewriteAttempt(target: RewriteTarget, last: boolean): Promise<number | undefined | "again"> {
  const pass = await readRewritePass(target);
  if (pass.midLine && !last) {
    await delay(MID_LINE_WAIT_MS);
    return "again";
  }
  if (leavesUnchanged(pass)) return settledCount(pass, 0);
  if (await writeInPlace(target.handle, pass)) return settledCount(pass, pass.changed);
  return await makeRoom(target, pass);
}

/** What a finished pass comes to: a file that kept ending mid-line where that line would change was left. */
const settledCount = ({ midLine }: RewritePass, count: number): number | undefined => (midLine ? undefined : count);

/**
 * A stored JSON text that holds a member its value lacks (`hidesMember`), as its store writes that value: a ledger line
 * or a held-steer file whose value the walk leaves as it is, with a member under the first of two equal names, which
 * `JSON.parse` drops for the last. Scrub invalid JSON as text only on a complete line: the writer may still be
 * appending the rest. Ignore the spaces an in-place rewrite pads a line with (`writeInPlace`) when parsing.
 */
function writtenFromValue(stored: string, completeLine = false, form?: (value: unknown) => unknown): string | undefined {
  const text = stored.trimEnd();
  const read = jsonValue(text);
  if (read === undefined) return completeLine ? logLine(stored) : undefined;
  const value = form === undefined ? read.value : form(read.value);
  return value !== read.value || hidesMember(text, read.value) ? JSON.stringify(value) : undefined;
}

/** A copy can mix event and watermark lines. Only an original has a known store. */
function recordLine(store?: LineStore): RewriteLine {
  return (line, complete) => scrubbedRecordLine(store, line) ?? writtenFromValue(line, complete);
}

/** A cut JSON line may contain a secret even when it is too early to rewrite the line. */
function withTailWarning(path: string, report: SessionFilesReport, rewrite: RewriteLine): RewriteLine {
  return (line, complete) => {
    const written = rewrite(line, complete);
    if (!complete && (written !== undefined || logLine(line) !== undefined)) {
      report.left.add(`Unfinished last line in ${path} may still hold a secret.`);
    }
    return written;
  };
}

/** One `daemon.log` line as the daemon now writes it (`scrubWrites`); undefined when it stays. */
function logLine(line: string): string | undefined {
  const scrubbed = scrubSecrets(line);
  return scrubbed === line ? undefined : scrubbed;
}

/** The stores of `SESSION_RECORD_STORES` whose files lie in `folder`. */
const storesIn = (folder: RecordFolder): readonly RecordStore[] => SESSION_RECORD_STORES.filter(store => store.folder === folder);

/** Only a path a writer opens can receive appends or need a hook lock. A copy can have the original's basename. */
function originalStore(folder: string, name: string): RecordStore | undefined {
  if (/^[0-9a-f]{64}$/iu.test(folder)) return storesIn("session").find(store => store.file === name);
  if (!PENDING_HOSTS.some(host => folder === `${host}-pending`)) return undefined;
  const suffix = /^[0-9a-f]{64}(\..+)$/iu.exec(name)?.[1];
  return storesIn("held").find(store => store.file === suffix);
}

async function scrubListedFile(sessions: string, path: string, report: SessionFilesReport): Promise<void> {
  // An archive can contain a digest folder or even a copy of the hook's locks folder.
  const folder = relative(sessions, dirname(path));
  const name = basename(path);
  if (/^[0-9a-f]{64}\.lock$/iu.test(name) && PENDING_HOSTS.some(host => folder === `${host}-locks`)) return;
  const store = originalStore(folder, name);
  // A background marker is empty. A record copied onto its name can still hold text.
  if (store !== undefined && store.kind !== "fixed") return await scrubRecordFile(store, path, report);
  await scrubWhole(undefined, path, report);
}

interface RecordEntries {
  files: string[];
  folders: string[];
}

/** Only a refused listing needs the paths the database can reconstruct. */
async function recordEntries(folder: string, sessionIds: readonly string[], report: SessionFilesReport): Promise<RecordEntries> {
  if (PENDING_HOSTS.some(host => basename(folder) === `${host}-pending`)) {
    const recorded = () => sessionIds.flatMap(id => {
      const digest = basename(sessionDirectory(dirname(folder), id));
      return storesIn("held").map(store => join(folder, `${digest}${store.file}`));
    }).filter(realFile);
    return await listedOrRecorded(folder, recorded, "held steer file", report);
  }
  const recorded = () => storesIn("session").map(store => join(folder, store.file)).filter(realFile);
  return await listedOrRecorded(folder, recorded, "session file", report);
}

/**
 * Scrubs the file of `store` at `path` in the store's form, counting it in `report`, or naming it there as left: a file
 * appended a line at a time in place (`scrubLines`), one replaced whole as its writers replace it (`scrubWhole`). A
 * store that holds Rerail's own text alone has nothing to scrub.
 */
async function scrubRecordFile(store: RecordStore, path: string, report: SessionFilesReport): Promise<void> {
  if (store.kind === "lines") await scrubLines(store, path, report);
  else if (store.kind === "whole") await scrubWhole(store, path, report);
}

/**
 * Scrubs one file a store replaces whole (`rewriteWhole`), under the lock a hook holds for its session where it is a
 * hook's (`underHookLock`), counting it in `report`. One that is no JSON is named there as left: no reader takes it, and
 * the scrub cannot write it back as the JSON its store holds.
 */
async function scrubWhole(store: WholeStore | undefined, path: string, report: SessionFilesReport): Promise<void> {
  try {
    if (leftToItsWriter(path, report)) return;
    const outcome = await underHookLock(store, path, () => rewriteWhole(store, path));
    if (Buffer.isBuffer(outcome)) return countLines(report, await rewriteLineCopy(path, outcome));
    if (outcome === "scrubbed") {
      report.pendingFiles += 1;
      if (store === undefined) reportCopy(path);
    }
    if (outcome === "no JSON") report.damaged.push(path);
  } catch (error) {
    report.skipped.push(`${path} (${message(error)})`);
  }
}

function reportCopy(path: string): void {
  process.stdout.write(`Scrubbed copy ${scrubSecrets(path)}.\n`);
}

/**
 * Names in `report` a hook's temporary replacement whose writer may still run, and says whether it did: one whose
 * writer may still be writing it is left for the next run, and one no run can decide is left to be deleted.
 */
function leftToItsWriter(path: string, report: SessionFilesReport): boolean {
  const writer = writerOf(path);
  if (writer === "writing") report.skipped.push(`${path} (a hook may still be writing it)`);
  if (writer === "unknown") {
    report.left.add(`Left ${path}: a running process holds the id of the process that wrote it, and this system does not say when `
      + "that process started, so Rerail cannot tell whether a hook is still writing it. Delete it when no coding agent is running.");
  }
  return writer !== "done";
}

/**
 * Whether the process that wrote the temporary replacement at `path` may still be writing it. A process that started
 * after the last write cannot be the writer, even if it has the same pid. Where the system does not say when the
 * process holding that pid started (`processStartedAtThroughEngine`), no later run can tell either: "unknown".
 */
function writerOf(path: string): "writing" | "unknown" | "done" {
  const writer = sidecarWriter(basename(path));
  if (writer === undefined || processState(writer) === "gone") return "done";
  const started = processStartedAtThroughEngine(writer);
  if (started === undefined) return "unknown";
  return started <= lstatSync(path).mtimeMs + START_CLOCK_SLACK_MS ? "writing" : "done";
}

/** Rewrite a held record in its store's form. Return copied ledger bytes for a line at a time instead. */
async function rewriteWhole(original: WholeStore | undefined, path: string): Promise<"scrubbed" | "kept" | "no JSON" | Buffer> {
  const source = original === undefined ? await readCopy(path) : await readLedgerFile(path, dirname(path));
  if (source === undefined) return "kept";
  const record = wholeRecord(source);
  if (Buffer.isBuffer(record)) return record;
  if (record === undefined) return "no JSON";
  const store = original ?? heldCopyStore(record.value, path);
  if (!needsRewrite(store, record.text, record.value)) return "kept";
  await writeRecord(store, path, record.value);
  return "scrubbed";
}

/** Keep copies as bytes: a ledger can outgrow a string. Empty copies include background markers. */
async function readCopy(path: string): Promise<Buffer | undefined> {
  const handle = await openForRewrite(flags => openRecordLines(undefined, path, flags), constants.O_RDONLY);
  if (handle === undefined) return undefined;
  try {
    const bytes = await readWhole(handle);
    return bytes.length === 0 ? undefined : bytes;
  } finally {
    await handle.close();
  }
}

/** Return a copied ledger's bytes for line processing. An original held file must be one JSON value. */
function wholeRecord(source: string | Buffer): { text: string; value: unknown } | Buffer | undefined {
  if (source.length > bufferLimits.MAX_STRING_LENGTH && Buffer.isBuffer(source)) return source;
  const text = source.toString();
  const read = jsonValue(text);
  if (Buffer.isBuffer(source) && isLineCopy(text, read)) return source;
  return read && { text, value: read.value };
}

const isLineCopy = (text: string, read: { value: unknown } | undefined): boolean =>
  read === undefined ? text.includes("\n") : isRecordLine(read.value);

const needsRewrite = (store: WholeStore, text: string, value: unknown): boolean =>
  store.form(value) !== value || hidesMember(text, value);

/**
 * Runs `work` on the file of `store` at `path`; a file in a held-steers folder under the lock a hook holds for its
 * session (`withPendingFileLock`, by that session's held steers' name), so neither replaces what the other wrote.
 */
async function underHookLock<T>(store: WholeStore | undefined, path: string, work: () => Promise<T>): Promise<T> {
  if (store?.folder !== "held") return await work();
  const digest = basename(path, store.file).toLowerCase();
  return await withPendingFileLock(join(dirname(path), `${digest}.json`), work);
}

/** A real file at `path`, never a link to one. */
function realFile(path: string): boolean {
  try {
    return lstatSync(path).isFile();
  } catch {
    return false;
  }
}

/** List one level at a time so the directory handle closes before we descend. Never follow links. */
async function listRecords(folder: string): Promise<RecordEntries> {
  const entries: RecordEntries = { files: [], folders: [] };
  for await (const entry of await opendir(folder)) {
    if (entry.isFile()) entries.files.push(join(folder, entry.name));
    if (entry.isDirectory()) entries.folders.push(join(folder, entry.name));
  }
  return entries;
}

/**
 * The regular files and folders in `folder`, or, where this account may not list it, the `recorded` ones: those
 * the database's session ids name, the folder then named in `report` as unlisted with how many `kind`s the database
 * named there, since what a session it does not record left there is not scrubbed. That is no failure: in a records
 * folder another account shares, this one may make its own session folders and held steers but list neither the
 * records folder nor a held-steer folder another account made (`keepFoundFolderPrivate`, `shareLikeParent`), and
 * running again lists them no better.
 */
async function listedOrRecorded(
  folder: string,
  recorded: () => string[],
  kind: "session folder" | "session file" | "held steer file",
  report: SessionFilesReport,
): Promise<RecordEntries> {
  try {
    return await listRecords(folder);
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code !== "EACCES" && code !== "EPERM") throw error;
    const found = recorded();
    report.warnings.add(`Could not list ${folder} (${code}): scrubbed the ${plural(found.length, kind)} the database records there; ${unlisted(kind)}.`);
    if (kind !== "session folder") return { files: found, folders: [] };
    // Even if listing the root failed, a hook's own folder can still be reached directly.
    const pending = PENDING_HOSTS.map(host => join(folder, `${host}-pending`)).filter(realDirectory);
    return { files: [], folders: [...found, ...pending] };
  }
}

const unlisted = (kind: string): string => kind === "session file" ? "unlisted copies are left" : "a session it does not record is left";

/** What the database records that `rerail scrub` finds session files by: its checkouts and its sessions' ids. */
interface RecordedSessions {
  readonly checkouts: readonly string[];
  readonly sessionIds: readonly string[];
}

/**
 * Scrubs the session records of every checkout the database records (`scrubCheckout`). A checkout, `.rerail`,
 * `sessions` or session folder that is a link, or not a folder, is skipped, never followed; so is a ledger that is a
 * link. A checkout whose files fail to be read (a folder the system fails to list) is named in `report` as left, and the
 * next checkout is still read.
 */
async function scrubSessionFiles(recorded: RecordedSessions): Promise<SessionFilesReport> {
  const report: SessionFilesReport = {
    lines: 0, files: 0, pendingFiles: 0, checkouts: 0, skipped: [], damaged: [], warnings: new Set(), left: new Set(),
  };
  for (const checkout of recorded.checkouts) {
    try {
      const sessions = recordsFolder(checkout);
      if (sessions === undefined) continue;
      report.checkouts += 1;
      await scrubCheckout(sessions, recorded.sessionIds, report);
    } catch (error) {
      report.skipped.push(`the session files of ${checkout} (${message(error)})`);
    }
  }
  return report;
}

/** Copies of several stores can share a folder. Check each regular file, never a link. */
async function scrubCheckout(sessions: string, sessionIds: readonly string[], report: SessionFilesReport): Promise<void> {
  const recorded = () => sessionIds.map(id => sessionDirectory(sessions, id)).filter(realDirectory);
  const root = await listedOrRecorded(sessions, recorded, "session folder", report);
  const stores = storesIn("records");
  for (const store of stores) await scrubRecordFile(store, join(sessions, store.file), report);
  for (const path of root.files) {
    if (!stores.some(store => store.file === basename(path))) await scrubWhole(undefined, path, report);
  }
  const pending = root.folders;
  for (let folder = pending.pop(); folder !== undefined; folder = pending.pop()) {
    const entries = await recordEntries(folder, sessionIds, report);
    for (const path of entries.files) await scrubListedFile(sessions, path, report);
    for (const child of entries.folders) pending.push(child);
  }
}

/** `<checkout>/.rerail/sessions` when the checkout path is absolute and it, `.rerail` and `sessions` are each a real folder. */
function recordsFolder(checkout: string): string | undefined {
  const sessions = defaultStorageRoot(checkout);
  const real = isAbsolute(checkout) && [checkout, join(checkout, ".rerail"), sessions].every(folder => realDirectory(folder));
  return real ? sessions : undefined;
}

/**
 * Scrubs one file a store appends to a line at a time in place (`rewriteAppendedFile`), counting it in `report` among the
 * session ledgers, or naming it there as left.
 */
async function scrubLines(store: LineStore, path: string, report: SessionFilesReport): Promise<void> {
  try {
    const lines = await rewriteAppendedFile(flags => openRecordLines(store, path, flags), withTailWarning(path, report, recordLine(store)));
    if (lines === undefined) report.skipped.push(`${path} (a session kept writing to it)`);
    else countLines(report, lines);
  } catch (error) {
    report.skipped.push(`${path} (${message(error)})`);
  }
}

function countLines(report: SessionFilesReport, lines: number): void {
  if (lines === 0) return;
  report.lines += lines;
  report.files += 1;
}

/**
 * The lines of a file no writer appends to (a copy, a log part moved aside), rewritten through `rewrite`: its last line
 * is complete even without a newline, which is supplied only to the reader, not the file.
 */
function finishedLines(bytes: Buffer, rewrite: RewriteLine): { output: Buffer; changed: number } {
  const terminated = bytes.at(-1) === 0x0a;
  const input = terminated ? bytes : Buffer.concat([bytes, Buffer.from("\n")]);
  const { lines, changed, lastChanged } = rewrittenLines(input, input.length, rewrite);
  if (changed === 0) return { output: bytes, changed };
  const output = paddedLines(lines, lastChanged, Math.max(0, input.length - rewrittenSize(lines)));
  return { output: terminated ? output : output.subarray(0, -1), changed };
}

/** A session never appends to a copy. */
async function rewriteLineCopy(path: string, bytes: Buffer): Promise<number> {
  const { output, changed } = finishedLines(bytes, recordLine());
  if (changed === 0) return 0;
  const handle = await openRecordLines(undefined, path, constants.O_WRONLY);
  try {
    await writeAt(handle, output, 0);
    reportCopy(path);
    return changed;
  } finally {
    await handle.close();
  }
}

/** A log part moved aside takes no more lines, so its last line is scrubbed even with no newline (`finishedLines`). */
async function rewriteMovedLog(path: string, rewrite: RewriteLine): Promise<number> {
  const handle = await openForRewrite(flags => openNoFollow(path, flags));
  if (handle === undefined) return 0;
  try {
    if (!(await handle.stat()).isFile()) return 0;
    const { output, changed } = finishedLines(await readWhole(handle), rewrite);
    if (changed > 0) await writeAt(handle, output, 0);
    return changed;
  } finally {
    await handle.close();
  }
}

/** Scrub a log in place, never through a link. A missing part has no lines to scrub. */
async function scrubLog(path: string, report: SessionFilesReport, rewrite: RewriteLine, movedAside: boolean): Promise<number> {
  try {
    if (movedAside) return await rewriteMovedLog(path, rewrite);
    const lines = await rewriteAppendedFile(flags => openNoFollow(path, flags), rewrite === logLine ? rewrite : withTailWarning(path, report, rewrite));
    if (lines !== undefined) return lines;
    report.skipped.push(`${path} (Rerail kept writing to it)`);
  } catch (error) {
    report.skipped.push(`${path} (${message(error)})`);
  }
  return 0;
}

/** Read every part named by the writers, even when one part could not be opened. Writers append only to the first. */
async function scrubHomeLogs(home: string, report: SessionFilesReport): Promise<number> {
  const failureLine: RewriteLine = (line, complete) => writtenFromValue(line, complete, hookFailureForDisk);
  let daemonLines = 0;
  for (const log of Object.values(HOME_LOGS)) {
    const rewrite = log.format === "hook" ? failureLine : logLine;
    let lines = 0;
    for (const [part, file] of log.files.entries()) lines += await scrubLog(join(home, file), report, rewrite, part > 0);
    if (log === HOME_LOGS.daemon) daemonLines = lines;
    else if (lines > 0) process.stdout.write(`Scrubbed ${plural(lines, "line")} in ${log.name}.\n`);
  }
  return daemonLines;
}

/** Marks the post-update hint shown; a hint file already there is kept. */
function markHintShown(home: string): void {
  try {
    writeFileSync(join(home, SCRUB_HINT_FILE), `${JSON.stringify({ shownAt: Date.now() })}\n`, { mode: 0o600, flag: "wx" });
  } catch {
    // Already marked, or the home is not writable: the hint shows again next time, which is harmless.
  }
}

/**
 * The one-time hint, after an update to a build that scrubs what it writes, to scrub what earlier builds stored:
 * the text to print, or undefined once shown (`SCRUB_HINT_FILE`) or where there is no database to scrub.
 */
export function scrubHintOnce(home: string): string | undefined {
  if (existsSync(join(home, SCRUB_HINT_FILE))) return undefined;
  markHintShown(home);
  if (!existsSync(join(home, RERAIL_DATABASE_FILE))) return undefined;
  return "Run `rerail scrub` once to redact secrets (API keys, tokens, passwords, private keys) from history recorded before this update. "
    + "Rerail now redacts them from the history it stores.\n";
}

function plural(count: number, noun: string): string {
  return `${count} ${count === 1 ? noun : `${noun}s`}`;
}

/**
 * Prints the line of each findings list in `unread`, with the delete that finishes the scrub where it left one; false
 * when it left one, since a secret in it stays.
 */
function printUnreadAudits(path: string, unread: readonly UnreadAudit[]): boolean {
  for (const { line, leftAudit } of unread) {
    process.stdout.write(`In ${path}, ${line}${leftAudit === undefined ? ".\n" : auditDeletion(path, leftAudit)}`);
  }
  return unread.every(({ leftAudit }) => leftAudit === undefined);
}

/** A character no terminal shows as itself within one line: a control or format character, or a line break. */
const UNSHOWN = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u;

/**
 * An SQL literal equal to the audit key `auditId` as stored, on one line: a text literal never equals a BLOB, so a key
 * stored as one is named by its bytes (`X'<hex>'`), and a text key holding a character no terminal shows as itself
 * (`UNSHOWN`), such as a newline, by its UTF-8 bytes read as text, as the database stores it.
 */
function keyLiteral(auditId: string | Buffer): string {
  if (typeof auditId !== "string") return `X'${auditId.toString("hex")}'`;
  if (UNSHOWN.test(auditId)) return `CAST(X'${Buffer.from(auditId).toString("hex")}' AS TEXT)`;
  return `'${auditId.replaceAll("'", "''")}'`;
}

/**
 * The delete, with SQLite's own shell, of the audit `auditId` from the database at `path`, and of its result pages with
 * it (they cascade only where foreign keys are on), and of its facts (`audit-history.ts`), which read no findings text,
 * so a damaged one does not refuse it. The key is named as stored (`keyLiteral`). The file and the statement each stand on a line of
 * their own, quoted for no shell: no one quoting reads the same in a POSIX shell, PowerShell and cmd, and the statement
 * runs at `sqlite3`'s prompt.
 */
function auditDeletion(path: string, auditId: string | Buffer): string {
  return ": to delete it, open the file on the next line with sqlite3 and run the statement on the line after it at its prompt, "
    + `then run rerail scrub again.\n${path}\nPRAGMA foreign_keys = ON; DELETE FROM audit_violations WHERE audit_id = ${keyLiteral(auditId)}; `
    + `DELETE FROM audit_rule_set_uses WHERE audit_id = ${keyLiteral(auditId)}; DELETE FROM audits WHERE audit_id = ${keyLiteral(auditId)};\n`;
}

/** Prints what `scrubDatabase` did to the file at `path`; false when some of it is left for another run. */
function printDatabaseReport(path: string, report: DatabaseReport): boolean {
  process.stdout.write(
    `Scrubbed ${path}: ${report.events.scrubbed} of ${plural(report.events.read, "event")}, `
    + `${report.audits.scrubbed} of ${plural(report.audits.read, "audit")}, `
    + `${report.auditPages.scrubbed} of ${plural(report.auditPages.read, "audit result page")}, `
    + `${plural(report.errors, "error message")}, ${plural(report.workLinks, "work-link URL")}, `
    + `${plural(report.feedbackNotes, "feedback note")}.\n`,
  );
  printUnreadableCopies(path, report.unreadableCopies);
  printFailedRows(path, report.failedRows);
  const scrubbedAll = printUnreadAudits(path, report.unreadAudits);
  if (report.eraseFailure !== undefined) {
    process.stdout.write(
      `Could not rewrite ${path} to erase the replaced text (${report.eraseFailure.reason}). The rows are redacted, but their `
      + `old text may remain in ${path}-wal or the file's free pages. ${report.eraseFailure.advice}\n`,
    );
    return false;
  }
  if (!report.erased) {
    process.stdout.write(`Another Rerail process was reading ${path}, so the replaced text may remain in ${path}-wal until it stops; run rerail scrub again then.\n`);
    return false;
  }
  return scrubbedAll && report.failedRows.length === 0;
}

/** A person needs to tell a rebuilt copy, which keeps its payload, from a removed one, which loses it. */
function printUnreadableCopies(path: string, { rebuilt, removed }: DatabaseReport["unreadableCopies"]): void {
  if (rebuilt > 0) process.stdout.write(`Rebuilt the unreadable binary copies of ${plural(rebuilt, "event")} in ${path} from their scrubbed text.\n`);
  if (removed > 0) {
    process.stdout.write(`Removed the unreadable binary copies of ${plural(removed, "event")} in ${path}; their text held no payload to rebuild them from, so those payloads are lost.\n`);
  }
}

function printFailedRows(path: string, rows: readonly string[]): void {
  if (rows.length === 0) return;
  process.stdout.write(`Could not scrub ${plural(rows.length, "row")} in ${path}. ${rows.length === 1 ? "It" : "They"} may still hold secrets.\n`);
  process.stdout.write(`In read order: ${rows.join(", ")}.\n`);
}

/** Scrubs the database at `path` as `scrubDatabase` does, then prints the report; false when something is left. */
function scrubDatabaseFile(path: string, openDatabase: () => RerailDatabase, opened?: (database: RerailDatabase) => void): boolean {
  try {
    const db = openDatabase();
    try {
      db.$client.pragma("busy_timeout = 10000");
      opened?.(db);
      return printDatabaseReport(path, scrubDatabase(db));
    } finally {
      db.$client.close();
    }
  } catch (error) {
    const advice = sqliteCorruption(error) === undefined ? "Run rerail scrub again when Rerail is idle." : DATABASE_RECOVERY_ADVICE;
    process.stdout.write(`Could not scrub ${path} (${message(error)}); it may still hold secrets. ${advice}\n`);
    return false;
  }
}

/**
 * Scrubs the Rerail database at `path`, when there is one, and gives what it records of checkouts and sessions, read
 * first so the ledgers are scrubbed even when the database cannot be.
 */
function scrubRecordingDatabase(path: string): { complete: boolean; recorded: RecordedSessions } {
  let recorded: RecordedSessions = { checkouts: [], sessionIds: [] };
  if (!existsSync(path)) {
    process.stdout.write(`No Rerail database at ${path}; no stored history to scrub.\n`);
    return { complete: true, recorded };
  }
  const complete = scrubDatabaseFile(path, () => openRerailDatabase(path), db => {
    // As text, as `scrubDatabase` reads a value it hands to a string function: a path or id stored as a BLOB comes back
    // as its text.
    recorded = {
      checkouts: db.$client.prepare("SELECT CAST(checkout_path AS TEXT) FROM checkouts ORDER BY checkout_path").pluck().all() as string[],
      sessionIds: db.$client.prepare("SELECT CAST(session_id AS TEXT) FROM sessions ORDER BY session_id").pluck().all() as string[],
    };
  });
  return { complete, recorded };
}

/**
 * `rerail scrub`: redacts secrets from what earlier builds stored, with the scrubber writes now use (`secret-scrub`):
 * the Rerail database's events and audit text (then rewritten so the old text is gone from its bytes and WAL), the
 * copy `rerail update` keeps of it for a rollback, the session ledgers and held steers of every checkout it records,
 * and the daemon and hook failure logs. It removes the `.rerail` children's folders a stopped Rerail process left in the home
 * (`removeLeftoverChildFolders`), copies of source text and findings no rewrite could redact. A running daemon and
 * running sessions carry on: no line a session or the daemon appends to a
 * ledger or `daemon.log` while it runs is lost or written over (`rewriteAppendedFile`), and a hook never loses a steer
 * it holds (`scrubPending`). A step that fails is reported and the others still run; the exit code is 1 when anything
 * was left that may hold a secret (`printFileProblems`), or an audit's findings it cannot rewrite
 * (`printUnreadAudits`). Running it again changes nothing.
 */
export async function runScrubCommand(args: readonly string[], usage: () => string): Promise<number> {
  parseArguments(args, { flags: [], options: [] }, argument => `Unknown scrub option: ${argument}\n\n${usage()}`);
  const home = defaultRerailHome();
  const path = join(home, RERAIL_DATABASE_FILE);
  markHintShown(home);
  const scrubbed = scrubRecordingDatabase(path);
  let { complete } = scrubbed;
  // The copy `rerail update` took before switching versions: opened without this build's schema, so it stays the
  // earlier version's file.
  const copy = preUpdateSnapshotPath(path);
  if (existsSync(copy)) complete = scrubDatabaseFile(copy, () => openSqliteDatabase(copy)) && complete;
  const files = await scrubSessionFiles(scrubbed.recorded);
  const daemonLogLines = await scrubHomeLogs(home, files);
  const childFolders = removeLeftoverChildFolders(home);
  return reportScrub(files, daemonLogLines, childFolders, complete);
}

/**
 * Prints what `rerail scrub` scrubbed and what it left, and gives its exit code: 1 when the databases were not all
 * scrubbed or a file or folder was left that may hold a secret, 0 otherwise. A child's folder a running Rerail process still
 * uses is named, and fails nothing: it goes when that process's child ends, or at the next daemon's start.
 */
function reportScrub(files: SessionFilesReport, daemonLogLines: number, childFolders: LeftoverChildFolders, databasesComplete: boolean): number {
  process.stdout.write(
    `Scrubbed ${plural(files.lines, "line")} in ${plural(files.files, "session ledger")} and ${plural(files.pendingFiles, "held steer file")} `
    + `across ${plural(files.checkouts, "checkout")}; ${plural(daemonLogLines, "line")} of daemon.log.\n`,
  );
  if (childFolders.removed.length > 0) {
    process.stdout.write(`Removed ${plural(childFolders.removed.length, ".rerail child folder")} a stopped Rerail process left.\n`);
  }
  const failedFiles = printFileProblems(files);
  for (const { folder, error } of childFolders.failed) process.stdout.write(`Left ${folder} (${error}); run rerail scrub again.\n`);
  for (const { folder, owner } of childFolders.inUse) process.stdout.write(`Left ${folder}: Rerail process ${owner} still uses it, and removes it when done.\n`);
  return databasesComplete && failedFiles + childFolders.failed.length === 0 ? 0 : 1;
}

function printFileProblems(files: SessionFilesReport): number {
  for (const warning of files.warnings) process.stdout.write(`${warning}\n`);
  for (const line of files.left) process.stdout.write(`${line}\n`);
  for (const path of files.damaged) process.stdout.write(`Left ${path}: it is not JSON. Delete it to remove what it holds.\n`);
  for (const skipped of files.skipped) process.stdout.write(`Left ${skipped}; run rerail scrub again.\n`);
  return files.left.size + files.damaged.length + files.skipped.length;
}
