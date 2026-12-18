/**
 * A repository's own rules (`.rerail/rules/`) in every checkout of it on this machine, committed or not (#1568). Rerail
 * keeps a copy of each checkout's rule files (`checkout_rule_files`, one row per checkout and file); the files, and the
 * branches and file operations that change them, are what counts, and the rows only follow them. Recording one checkout
 * never decides anything about another.
 *
 * Repository membership (`checkouts.repository_key`) and main-checkout status (`checkouts.main`, persisted from Git's
 * `RepositoryIdentityLocation.main`) live solely on `checkouts`, never duplicated in `checkout_rule_files`, so remote
 * adoption and alias re-keying keep recorded rules attached and a linked worktree cannot promote itself by deleting
 * `.git`.
 *
 * What runs where is read from the rows: every checkout runs its own files from disk, and the accepted main checkouts'
 * rows (the one recorded first first where two hold a rule id). A linked worktree's rows run nowhere else: they say
 * what that checkout holds, for the dashboard, until its files reach a main checkout.
 *
 * A row follows its file (matched by its name and the rule id in it): written from the single-pass bounded folder
 * snapshot (`readCheckoutRuleSnapshot`) when the file loads; kept with the last copy that loaded while the file is
 * there but broken, so other checkouts keep running it while it is fixed; gone when the file is gone or names another
 * id or none. A checkout whose folder cannot be listed or exceeds the 5,000-entry budget keeps its rows. A checkout
 * gone from disk runs nowhere, and its rows go with it once Rerail forgets the checkout (`checkouts` cascade).
 */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { lstat } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";
import { and, asc, desc, eq } from "drizzle-orm";
import { checkoutRecords } from "../checkouts/checkout-removal.js";
import { withoutBusyWait, type RerailDatabase } from "../../storage/database.js";
import { isBusy } from "../../storage/sqlite-wal.js";
import { checkoutManifests, checkoutRuleFiles, checkouts } from "../../storage/schema.js";
import { compareDeterministicStrings, stableJsonText } from "../../stable-json.js";
import type { CheckoutContext, RepositoryKey, RuleCatalog } from "../repository-model.js";
import { onClearRecordedMemo } from "../checkouts/checkout-catalog-eviction.js";
import { runningCoreVersion } from "../rule-catalog.js";
import {
  checkRepositoryManifest,
  checkRepositoryManifestRange,
  REPOSITORY_MANIFEST_FILE,
  repositoryManifestStamp,
} from "./repository-manifest.js";
import { readRuleFileText } from "../rule-documents.js";
import {
  createdRulesDirectory,
  storedRerailRuleOf,
  storedRerailRuleSchema,
  writtenRerailRule,
  type StoredRerailRule,
} from "../rerail-rules/created-rerail-rule.js";
import {
  readCheckoutRuleSnapshot,
  ruleFilesIn,
  ruleIdOfText,
  WORKTREE_RULES_FOLDER,
  worktreeRulesDirectory,
  type LoadedOwnRuleFile,
  type RuleFile,
} from "../worktree-pack.js";
import { filterRecordedRulesForCheckout } from "./branch-rule-visibility.js";

/** A recorded rule file: a JSON rule document's text, or a `.rerail` rule with the files it includes from beside it. */
export type RecordedRuleDocument =
  | { readonly kind: "json"; readonly text: string }
  | { readonly kind: "rerail"; readonly stored: StoredRerailRule };

/** One rule a checkout holds, as recorded: its file's name, the checkout and its document. */
export interface RecordedRepositoryRule {
  readonly ruleId: string;
  readonly fileName: string;
  readonly checkoutPath: string;
  readonly document: RecordedRuleDocument;
}

/**
 * Per database file and checkout: the checkout's own catalog and manifest state alongside its recorded checkout
 * metadata and stored `checkout_rule_files` / `checkout_manifests` signature, so an unchanged folder skips hashing
 * and writes while external or cascade row deletions, modifications, or repository merges still re-record cleanly.
 */
type LastRecordedEntry =
  | { readonly kind: "unreadable"; readonly catalog: RuleCatalog; readonly manifestKey: string }
  | {
      readonly kind: "recorded";
      readonly catalog: RuleCatalog;
      readonly manifestKey: string;
      readonly repositoryKey: RepositoryKey;
      readonly main: boolean;
      readonly storedSignature: string;
      readonly storedManifestCore: string | null;
    };

const lastRecorded = new Map<string, LastRecordedEntry>();
onClearRecordedMemo(clearRecordedMemo);
checkoutRecords(lastRecorded, key => key.slice(key.indexOf("\0") + 1));

/** Whether the recording memo still holds a catalog for this checkout, without reading its folder. */
export function holdsRecordedCatalog(databasePath: string, checkoutPath: string): boolean {
  return lastRecorded.has(`${databasePath}\0${checkoutPath}`);
}

/** Clears the in-process recording memo for `databasePath` (all checkouts when `checkoutPath` is omitted). */
export function clearRecordedMemo(databasePath: string, checkoutPath?: string): void {
  if (checkoutPath !== undefined) {
    lastRecorded.delete(`${databasePath}\0${checkoutPath}`);
    return;
  }
  const prefix = `${databasePath}\0`;
  for (const key of [...lastRecorded.keys()]) {
    if (key.startsWith(prefix)) lastRecorded.delete(key);
  }
}

/** Whether `path` is a directory, without following a link at it. */
function isDirectory(path: string): boolean {
  try {
    return lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

/** Asynchronous counterpart to {@link isDirectory} for off-thread stream checks. */
async function isDirectoryAsync(path: string): Promise<boolean> {
  try {
    return (await lstat(path)).isDirectory();
  } catch {
    return false;
  }
}

const MAX_DIRECTORY_CACHE = 512;
const directoryCache = new Map<string, { readonly exists: boolean; readonly checkedAt: number }>();

/**
 * Cached {@link isDirectory} check bounded by {@link SIBLING_READ_INTERVAL_MS}, avoiding repeated synchronous `lstatSync`
 * calls on frequent summary reads such as `GET /api/repositories`.
 */
export function cachedIsDirectory(path: string, now: number = Date.now()): boolean {
  const cached = directoryCache.get(path);
  if (cached !== undefined && now - cached.checkedAt < SIBLING_READ_INTERVAL_MS) {
    return cached.exists;
  }
  const exists = isDirectory(path);
  directoryCache.delete(path);
  directoryCache.set(path, { exists, checkedAt: now });
  while (directoryCache.size > MAX_DIRECTORY_CACHE) {
    const oldest = directoryCache.keys().next().value;
    if (oldest === undefined) break;
    directoryCache.delete(oldest);
  }
  return exists;
}

/** Clears {@link cachedIsDirectory} entries (for tests). */
export function clearDirectoryCache(): void {
  directoryCache.clear();
}

/** An accepted checkout of a repository whose folder is on disk. */
export interface CheckoutOnDisk {
  readonly checkoutPath: string;
  readonly main: boolean;
}

/** Shared rules come only from main checkouts. Select them before looking up any folder on disk. */
function acceptedOnDisk(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey, scope: "main" | "all"): CheckoutOnDisk[] {
  return db.select({ checkoutPath: checkouts.checkoutPath, main: checkouts.main }).from(checkouts)
    .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.accepted, true), scope === "main" ? eq(checkouts.main, true) : undefined))
    .orderBy(desc(checkouts.main), asc(checkouts.createdAt), asc(checkouts.checkoutPath)).all()
    .filter(row => isDirectory(row.checkoutPath));
}

/** The accepted checkouts of `repositoryKey` whose folders are on disk, main checkouts first, each by when it was recorded. */
export function checkoutsOnDisk(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey): CheckoutOnDisk[] {
  return acceptedOnDisk(db, repositoryKey, "all");
}

/**
 * The accepted main checkouts of `repositoryKey` whose folders are on disk, by when they were recorded: the ones whose
 * rows run elsewhere, in that order, and the first is where a rules dump's import writes them (`rule-bootstrap.ts`).
 */
export function mainCheckoutsOnDisk(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey): string[] {
  return acceptedOnDisk(db, repositoryKey, "main").map(each => each.checkoutPath);
}

/**
 * Asynchronous version of {@link mainCheckoutsOnDisk}: queries SQLite and performs all filesystem existence stats off
 * the main thread via `fs/promises` `lstat` (for `change-stream.ts`).
 */
export async function mainCheckoutsOnDiskAsync(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey): Promise<string[]> {
  const rows = db.select({ checkoutPath: checkouts.checkoutPath }).from(checkouts)
    .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.accepted, true), eq(checkouts.main, true)))
    .orderBy(asc(checkouts.createdAt), asc(checkouts.checkoutPath)).all();
  if (rows.length === 0) return [];
  const present = await Promise.all(rows.map(async row => ({ path: row.checkoutPath, ok: await isDirectoryAsync(row.checkoutPath) })));
  return present.filter(entry => entry.ok).map(entry => entry.path);
}

function recordedDocumentOf(loaded: LoadedOwnRuleFile): RecordedRuleDocument | undefined {
  if (loaded.document.kind === "rerail") {
    return { kind: "rerail", stored: storedRerailRuleOf(loaded.document.rule) };
  }
  if (loaded.text === undefined) return undefined;
  return { kind: "json", text: loaded.text };
}

function payloadHashOf(rule: { readonly fileName: string; readonly document: RecordedRuleDocument }): string {
  return `sha256:${createHash("sha256").update(stableJsonText({ fileName: rule.fileName, document: rule.document })!).digest("hex")}`;
}

/**
 * Whether a row whose file did not load now stands: its file is still there and names its id, or cannot be told now
 * (broken mid-edit: the last copy that loaded keeps running in the other checkouts). A file that now names another id,
 * or none, or is gone, takes its row with it.
 */
function rowStands(row: { readonly ruleId: string; readonly fileName: string }, ownFileIds: ReadonlyMap<string, string | null | undefined>): boolean {
  if (!ownFileIds.has(row.fileName)) return false;
  const id = ownFileIds.get(row.fileName);
  return id === undefined || id === row.ruleId;
}

/** What a recording did: changed rows, found nothing to change, or found the database's write lock held and wrote nothing. */
export type Recording = "wrote" | "unchanged" | "busy";

interface StoredRuleRow {
  readonly fileName: string;
  readonly ruleId: string;
  readonly payloadHash: string;
}

interface RecordedCheckStatements {
  readonly checkoutMeta: (checkoutPath: string) => { readonly repositoryKey: RepositoryKey; readonly main: boolean } | undefined;
  readonly storedFiles: (checkoutPath: string) => StoredRuleRow[];
  readonly storedManifestCore: (checkoutPath: string) => string | null;
}

const recordedCheckStatements = new WeakMap<object, RecordedCheckStatements>();

/** Cached prepared readers for verifying a checkout's metadata, stored `checkout_rule_files`, and `checkout_manifests` rows. */
function checkStatementsFor(db: RerailDatabase): RecordedCheckStatements {
  let statements = recordedCheckStatements.get(db.$client);
  if (statements === undefined) {
    const metaStmt = db.$client.prepare<[string], { repositoryKey: RepositoryKey; main: number }>(
      "SELECT repository_key AS repositoryKey, main FROM checkouts WHERE checkout_path = ?",
    );
    const filesStmt = db.$client.prepare<[string], StoredRuleRow>(
      "SELECT file_name AS fileName, rule_id AS ruleId, payload_hash AS payloadHash FROM checkout_rule_files WHERE checkout_path = ?",
    );
    const manifestStmt = db.$client.prepare<[string], { coreRange: string }>(
      "SELECT core_range AS coreRange FROM checkout_manifests WHERE checkout_path = ?",
    );
    statements = {
      checkoutMeta: checkoutPath => {
        const row = metaStmt.get(checkoutPath);
        return row === undefined ? undefined : { repositoryKey: row.repositoryKey, main: row.main === 1 };
      },
      storedFiles: checkoutPath => filesStmt.all(checkoutPath),
      storedManifestCore: checkoutPath => manifestStmt.get(checkoutPath)?.coreRange ?? null,
    };
    recordedCheckStatements.set(db.$client, statements);
  }
  return statements;
}

/** Deterministic signature of a checkout's stored `checkout_rule_files` rows, for memo validation. */
function storedRowsSignature(rows: readonly StoredRuleRow[]): string {
  return [...rows]
    .sort((left, right) => compareDeterministicStrings(left.fileName, right.fileName))
    .map(row => `${row.fileName}\0${row.ruleId}\0${row.payloadHash}`)
    .join("\n");
}

/**
 * Records what the checkout at `checkoutPath` holds now against its own rows, file by file, from the single-pass
 * bounded snapshot (`readCheckoutRuleSnapshot`). Writes only where a row changes, and never waits for the write lock
 * another process holds: it runs on reads (an event's checks, the dashboard), so it writes nothing then (`busy`) and
 * is tried again. When `verifyStored` is false (the per-event fast path in {@link RecordedRuleCache}), an unchanged
 * folder short-circuits on the in-process memo without executing any SQL; direct callers and the sibling interval pass
 * `verifyStored = true` to detect external or cascade row deletions underneath the memo.
 */
function recordCheckout(
  db: RerailDatabase,
  installed: RuleCatalog,
  checkoutPath: string,
  now: number,
  coreVersion?: string,
  verifyStored = true,
): Recording {
  const memoKey = `${db.$client.name}\0${checkoutPath}`;
  const manifestStamp = repositoryManifestStamp(checkoutPath);
  const resolvedCore = manifestStamp === "-" ? "" : (coreVersion ?? runningCoreVersion());
  const snapshot = readCheckoutRuleSnapshot(installed, checkoutPath, undefined, manifestStamp === "-" ? undefined : resolvedCore);
  const manifestKey = `${resolvedCore}\0${manifestStamp}`;
  const memo = lastRecorded.get(memoKey);
  if (!verifyStored && memo !== undefined && memo.catalog === snapshot.catalog && memo.manifestKey === manifestKey) {
    return "unchanged";
  }
  if (memo?.kind === "unreadable" && memo.catalog === snapshot.catalog && memo.manifestKey === manifestKey) {
    return "unchanged";
  }
  // Skip writing `checkout_rule_files` / `checkout_manifests` when no `checkouts` row exists for `checkoutPath` (e.g.
  // an unrecorded worktree or fresh clone placed by clone/remote alone): its own folder is still read directly from
  // disk by `worktreeRuleCatalog`, and inserting without a parent `checkouts` row would fail on the foreign key.
  const statements = checkStatementsFor(db);
  const checkoutRow = statements.checkoutMeta(checkoutPath);
  if (checkoutRow === undefined) {
    lastRecorded.delete(memoKey);
    return "unchanged";
  }
  const rows = statements.storedFiles(checkoutPath);
  const currentSignature = storedRowsSignature(rows);
  const storedManifestCore = statements.storedManifestCore(checkoutPath);
  if (
    memo?.kind === "recorded"
    && memo.catalog === snapshot.catalog
    && memo.manifestKey === manifestKey
    && memo.repositoryKey === checkoutRow.repositoryKey
    && memo.main === checkoutRow.main
    && memo.storedSignature === currentSignature
    && memo.storedManifestCore === storedManifestCore
  ) {
    return "unchanged";
  }
  const manifest = manifestStamp === "-"
    ? { ok: true as const, manifest: undefined }
    : checkRepositoryManifest(checkoutPath, resolvedCore);
  // `null` deletes a removed manifest row; a string upserts the declared `core` range (even when unsatisfied on this
  // Rerail); `undefined` leaves an existing row alone while `.rerail/rerail.json` is malformed or unreadable.
  const manifestCore = manifest.ok ? (manifest.manifest?.core ?? null) : manifest.unsatisfiedCore?.range;
  if (snapshot.unreadableFolder && manifestCore === undefined) {
    lastRecorded.set(memoKey, { kind: "unreadable", catalog: snapshot.catalog, manifestKey });
    return "unchanged";
  }
  const manifestDelete = manifestCore === null && storedManifestCore !== null;
  const manifestUpsert = typeof manifestCore === "string" && storedManifestCore !== manifestCore;
  const stored = new Map(rows.map(row => [row.fileName, row]));
  const writes: Array<{ readonly fileName: string; readonly ruleId: string; readonly document: RecordedRuleDocument; readonly payloadHash: string }> = [];
  let removals: string[] = [];
  // Never modify or delete `checkout_rule_files` rows when `.rerail/rerail.json` gates the checkout or the folder cannot be listed.
  if (manifest.ok && !snapshot.unreadableFolder) {
    for (const [fileName, loaded] of snapshot.loadedOwnFiles) {
      const document = recordedDocumentOf(loaded);
      if (document === undefined) continue;
      const payloadHash = payloadHashOf({ fileName, document });
      const row = stored.get(fileName);
      const same = row !== undefined && row.payloadHash === payloadHash && row.ruleId === loaded.ruleId;
      if (!same) writes.push({ fileName, ruleId: loaded.ruleId, document, payloadHash });
    }
    removals = rows.filter(row => !snapshot.loadedOwnFiles.has(row.fileName) && !rowStands(row, snapshot.ownFileIds)).map(row => row.fileName);
  }
  const changed = manifestDelete || manifestUpsert || writes.length > 0 || removals.length > 0;
  let nextManifestCore = storedManifestCore;
  if (changed) {
    let skipped = false;
    try {
      withoutBusyWait(db, () => db.transaction(tx => {
        if (tx.select({ path: checkouts.checkoutPath }).from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get() === undefined) {
          skipped = true;
          return;
        }
        if (manifestDelete) {
          tx.delete(checkoutManifests).where(eq(checkoutManifests.checkoutPath, checkoutPath)).run();
        } else if (manifestUpsert) {
          tx.insert(checkoutManifests).values({ checkoutPath, coreRange: manifestCore, recordedAt: now })
            .onConflictDoUpdate({ target: checkoutManifests.checkoutPath, set: { coreRange: manifestCore, recordedAt: now } }).run();
        }
        for (const fileName of removals) {
          tx.delete(checkoutRuleFiles).where(and(eq(checkoutRuleFiles.checkoutPath, checkoutPath), eq(checkoutRuleFiles.fileName, fileName))).run();
        }
        for (const write of writes) {
          const values = { ruleId: write.ruleId, document: write.document, payloadHash: write.payloadHash, recordedAt: now };
          tx.insert(checkoutRuleFiles).values({ checkoutPath, fileName: write.fileName, ...values })
            .onConflictDoUpdate({ target: [checkoutRuleFiles.checkoutPath, checkoutRuleFiles.fileName], set: values }).run();
        }
      }, { behavior: "immediate" }));
    } catch (error) {
      if (isBusy(error)) return "busy";
      throw error;
    }
    if (skipped) {
      lastRecorded.delete(memoKey);
      return "unchanged";
    }
    if (manifestDelete) nextManifestCore = null;
    else if (manifestUpsert) nextManifestCore = manifestCore;
    for (const fileName of removals) stored.delete(fileName);
    for (const write of writes) stored.set(write.fileName, { fileName: write.fileName, ruleId: write.ruleId, payloadHash: write.payloadHash });
  }
  if (!snapshot.unreadableFolder || !manifest.ok) {
    lastRecorded.set(memoKey, {
      kind: "recorded",
      catalog: snapshot.catalog,
      manifestKey,
      repositoryKey: checkoutRow.repositoryKey,
      main: checkoutRow.main,
      storedSignature: storedRowsSignature([...stored.values()]),
      storedManifestCore: nextManifestCore,
    });
  }
  return changed ? "wrote" : "unchanged";
}

/** The recordings of several checkouts as one: busy where any was, else wrote where any did. */
function combined(recordings: readonly Recording[]): Recording {
  return recordings.includes("busy") ? "busy" : recordings.includes("wrote") ? "wrote" : "unchanged";
}

/**
 * Records the rule files every main checkout of `repositoryKey` holds now (see the module's comment), reading each one's
 * folder once through the bounded snapshot; nothing in a database opened read-only. A linked worktree is recorded when
 * it is read itself ({@link recordCheckoutRules}).
 */
export function recordRepositoryRules(
  db: RerailDatabase,
  installed: RuleCatalog,
  repositoryKey: RepositoryKey,
  now: number = Date.now(),
  coreVersion?: string,
): Recording {
  if (db.$client.readonly) return "unchanged";
  return combined(mainCheckoutsOnDisk(db, repositoryKey).map(checkoutPath => recordCheckout(db, installed, checkoutPath, now, coreVersion)));
}

/** Records the rule files `checkout` itself holds now, a main checkout or a linked worktree. */
export function recordCheckoutRules(
  db: RerailDatabase,
  installed: RuleCatalog,
  checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">,
  now: number = Date.now(),
  coreVersion?: string,
): Recording {
  if (db.$client.readonly) return "unchanged";
  return recordCheckout(db, installed, checkout.checkoutPath, now, coreVersion);
}

/** A recorded rule with the hash of its file, which names its `.rerail` rule's folder under `created-rules/`. */
type RecordedRow = RecordedRepositoryRule & { readonly payloadHash: string };

/**
 * The rows that run in the checkouts of `repositoryKey`: its accepted main checkouts' on disk, the one recorded first
 * first where two hold a rule id, by file name. Checkouts in `excludedCheckouts` (e.g. gated by `.rerail/rerail.json`)
 * are skipped so their recorded rules do not produce raw schema errors on older Rerails.
 */
function runningRows(db: RerailDatabase, repositoryKey: RepositoryKey, excludedCheckouts?: ReadonlySet<string>): RecordedRow[] {
  const rows = db.select({
    ruleId: checkoutRuleFiles.ruleId,
    fileName: checkoutRuleFiles.fileName,
    checkoutPath: checkoutRuleFiles.checkoutPath,
    document: checkoutRuleFiles.document,
    payloadHash: checkoutRuleFiles.payloadHash,
  }).from(checkoutRuleFiles).innerJoin(checkouts, eq(checkouts.checkoutPath, checkoutRuleFiles.checkoutPath))
    .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.main, true), eq(checkouts.accepted, true)))
    .orderBy(asc(checkouts.createdAt), asc(checkoutRuleFiles.checkoutPath), asc(checkoutRuleFiles.fileName)).all();
  const onDisk = new Map<string, boolean>();
  const taken = new Set<string>();
  const running = rows.filter(row => {
    if (excludedCheckouts?.has(row.checkoutPath)) return false;
    let present = onDisk.get(row.checkoutPath);
    if (present === undefined) {
      present = isDirectory(row.checkoutPath);
      onDisk.set(row.checkoutPath, present);
    }
    if (!present || taken.has(row.ruleId)) return false;
    taken.add(row.ruleId);
    return true;
  });
  return running.sort((left, right) => compareDeterministicStrings(left.fileName, right.fileName) || compareDeterministicStrings(left.ruleId, right.ruleId));
}

/** The rules that run in the checkouts of `repositoryKey` from its main checkouts, as recorded, by file name. */
export function recordedRepositoryRules(db: RerailDatabase, repositoryKey: RepositoryKey): RecordedRepositoryRule[] {
  return runningRows(db, repositoryKey).map(({ payloadHash: _, ...rule }) => rule);
}

/** The rules recorded from the checkout at `checkoutPath` itself, a main checkout or a linked worktree, by file name. */
export function checkoutRecordedRules(db: RerailDatabase, checkoutPath: string): RecordedRepositoryRule[] {
  return db.select({
    ruleId: checkoutRuleFiles.ruleId,
    fileName: checkoutRuleFiles.fileName,
    checkoutPath: checkoutRuleFiles.checkoutPath,
    document: checkoutRuleFiles.document,
  }).from(checkoutRuleFiles).where(eq(checkoutRuleFiles.checkoutPath, checkoutPath)).orderBy(asc(checkoutRuleFiles.fileName)).all();
}

/**
 * Each `.rerail` rule's file written out under `created-rules/`, by that folder and the row's payload, so an event
 * stats the file instead of reading it back.
 */
const writtenPaths = new Map<string, string>();

/**
 * A recorded rule as a file of the worktree pack (`RuleFile.recorded`); a `.rerail` rule is validated and written out
 * under `created-rules/`. A row written by a newer Rerail (extra fields, unknown kind, or write failure) is never
 * thrown into catalog reads — it is returned with `problem` so `worktreeRuleCatalog` reports it in `skipped` under its
 * main checkout path while other rules keep running and the DB row stays intact.
 */
function ruleFileOf(db: RerailDatabase, rule: RecordedRow): RuleFile {
  const from = join(rule.checkoutPath, WORKTREE_RULES_FOLDER, rule.fileName);
  const recorded = { from, checkoutPath: rule.checkoutPath, payloadHash: rule.payloadHash, ruleId: rule.ruleId };
  const doc = rule.document as unknown;
  if (doc !== null && typeof doc === "object" && "kind" in doc && doc.kind === "json" && "text" in doc && typeof doc.text === "string") {
    return { name: rule.fileName, path: from, regular: true, size: Buffer.byteLength(doc.text), text: doc.text, recorded };
  }
  if (doc !== null && typeof doc === "object" && "kind" in doc && doc.kind === "rerail" && "stored" in doc) {
    const parsed = storedRerailRuleSchema.safeParse(doc.stored);
    if (!parsed.success) {
      const issue = parsed.error.issues[0];
      const problem = `${issue?.path.join(".") ?? ""} ${issue?.message ?? "is not a stored .rerail rule"}`.replace(/\s+/gu, " ").trim();
      return { name: rule.fileName, path: from, regular: true, size: 0, problem, recorded };
    }
    const directory = createdRulesDirectory(db.$client.name);
    const key = `${directory}\0${rule.payloadHash}`;
    try {
      let path = writtenPaths.get(key);
      if (path === undefined || !existsSync(path)) {
        path = writtenRerailRule(directory, parsed.data);
        writtenPaths.set(key, path);
      }
      return { name: rule.fileName, path, regular: true, size: Buffer.byteLength(parsed.data.source), recorded };
    } catch (error) {
      const problem = error instanceof Error ? error.message : String(error);
      return { name: rule.fileName, path: from, regular: true, size: 0, problem, recorded };
    }
  }
  const kind = doc !== null && typeof doc === "object" && "kind" in doc ? String((doc as { kind?: unknown }).kind) : "unknown";
  return { name: rule.fileName, path: from, regular: true, size: 0, problem: `unsupported recorded rule document kind "${kind}"`, recorded };
}

/**
 * The main checkouts' rules of `repositoryKey` as files of the worktree pack, from the rows alone:
 * {@link recordedRuleFiles} after it records, and {@link RecordedRuleCache} between its recordings.
 *
 * Checks each accepted on-disk main checkout's live `.rerail/rerail.json` on disk: when disk reports the manifest is
 * absent or satisfied, that live check is final (a stale `checkout_manifests` row never keeps gating after deletion on
 * a read-only or busy DB). Only when disk cannot read `.rerail/rerail.json` (an OS I/O error such as EACCES) does this
 * fall back to `checkout_manifests` so a previously recorded core-range requirement can still report the upgrade
 * message. A gated main checkout skips its recorded rule rows and emits a single manifest-gate entry.
 */
export function ruleFilesRecordedFor(
  db: RerailDatabase,
  repositoryKey: RepositoryKey,
  coreVersion?: string,
): RuleFile[] {
  const onDiskMain = mainCheckoutsOnDisk(db, repositoryKey);
  let resolvedCore = coreVersion;
  let recordedManifests: Map<string, string> | undefined;
  const loadRecordedManifests = (): Map<string, string> => {
    if (recordedManifests !== undefined) return recordedManifests;
    const rows = db.select({
      checkoutPath: checkoutManifests.checkoutPath,
      coreRange: checkoutManifests.coreRange,
    }).from(checkoutManifests)
      .innerJoin(checkouts, eq(checkouts.checkoutPath, checkoutManifests.checkoutPath))
      .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.main, true), eq(checkouts.accepted, true)))
      .all();
    recordedManifests = new Map(rows.map(row => [row.checkoutPath, row.coreRange]));
    return recordedManifests;
  };
  const gatedMain = new Set<string>();
  const seenGateReasons = new Set<string>();
  const manifestGates: RuleFile[] = [];
  for (const checkoutPath of onDiskMain) {
    if (repositoryManifestStamp(checkoutPath) === "-") continue;
    resolvedCore ??= runningCoreVersion();
    const diskCheck = checkRepositoryManifest(checkoutPath, resolvedCore);
    if (diskCheck.ok) continue;
    let failed = diskCheck;
    if (diskCheck.unreadable) {
      const storedRange = loadRecordedManifests().get(checkoutPath);
      if (storedRange !== undefined) {
        const storedCheck = checkRepositoryManifestRange(storedRange, join(checkoutPath, REPOSITORY_MANIFEST_FILE), resolvedCore);
        if (!storedCheck.ok) failed = storedCheck;
      }
    }
    gatedMain.add(checkoutPath);
    if (seenGateReasons.has(failed.reason)) continue;
    seenGateReasons.add(failed.reason);
    manifestGates.push({
      name: "rerail.json",
      path: failed.path,
      regular: true,
      size: 0,
      problem: failed.reason,
      manifestGate: true,
      recorded: { from: failed.path, checkoutPath, payloadHash: `manifest:${failed.reason}` },
    });
  }
  return [
    ...manifestGates,
    ...runningRows(db, repositoryKey, gatedMain).map(rule => ruleFileOf(db, rule)),
  ];
}

/**
 * The files a checkout of `target`'s repository runs from its main checkouts, after recording what they hold now and,
 * where `target` names a checkout, what it holds itself. `worktreeRuleCatalog` passes over each its own folder names and
 * each from its own folder. A read a person or the dashboard asks for; a session's checks ask {@link RecordedRuleCache}.
 */
export function recordedRuleFiles(
  db: RerailDatabase,
  installed: RuleCatalog,
  target: { readonly repositoryKey: RepositoryKey; readonly checkoutPath?: string },
  coreVersion?: string,
): RuleFile[] {
  recordRepositoryRules(db, installed, target.repositoryKey, Date.now(), coreVersion);
  if (target.checkoutPath !== undefined) recordCheckoutRules(db, installed, { repositoryKey: target.repositoryKey, checkoutPath: target.checkoutPath }, Date.now(), coreVersion);
  const files = ruleFilesRecordedFor(db, target.repositoryKey, coreVersion);
  return target.checkoutPath === undefined ? files : filterRecordedRulesForCheckout(target.checkoutPath, files);
}

/** How long the checks of one connection go without reading every main checkout of a repository for its rule files. */
export const SIBLING_READ_INTERVAL_MS = 10_000;

/**
 * {@link recordedRuleFiles} for the checks a session's every event asks (`CheckoutCatalogs`), at one cost however many
 * checkouts the repository has: each call records what the checkout asked about holds, when its folder changed; every
 * main checkout of the repository is read at the first call and then at most once per {@link SIBLING_READ_INTERVAL_MS},
 * also invalidating whenever the set of on-disk main checkouts changes (e.g. a contributing clone is deleted or
 * reappears). {@link forget} drops cached files and clears the in-process recording memo so cross-process row deletions
 * or reparentings re-record cleanly.
 */
export class RecordedRuleCache {
  readonly #db: RerailDatabase;
  readonly #now: () => number;
  readonly #files = new Map<RepositoryKey, RuleFile[]>();
  readonly #siblingsReadAt = new Map<RepositoryKey, number>();
  readonly #contributors = new Map<RepositoryKey, string>();

  constructor(db: RerailDatabase, now: () => number = Date.now) {
    this.#db = db;
    this.#now = now;
  }

  files(installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">, coreVersion?: string): RuleFile[] {
    const key = checkout.repositoryKey;
    const { changed, coreVersion: resolvedCore } = this.#refresh(installed, checkout, coreVersion);
    if (changed) this.#files.delete(key);
    let files = this.#files.get(key);
    if (files === undefined) {
      files = ruleFilesRecordedFor(this.#db, key, resolvedCore);
      this.#files.set(key, files);
    }
    return filterRecordedRulesForCheckout(checkout.checkoutPath, files);
  }

  forget(repositoryKey: RepositoryKey): void {
    this.#files.delete(repositoryKey);
    this.#siblingsReadAt.delete(repositoryKey);
    this.#contributors.delete(repositoryKey);
    clearRecordedMemo(this.#db.$client.name);
  }

  /**
   * Records what the checkout holds, and checks on-disk main checkouts on the sibling interval; returns whether the
   * cached file list should be rebuilt (a recording wrote rows, or the set of on-disk main checkouts or their manifest
   * stamps changed) along with any lazily resolved `coreVersion` so `files` reuses it.
   */
  #refresh(
    installed: RuleCatalog,
    checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">,
    coreVersion?: string,
  ): { readonly changed: boolean; readonly coreVersion: string | undefined } {
    const now = this.#now();
    const readonly = this.#db.$client.readonly;
    let resolvedCore = coreVersion;
    const ensureCore = (): string => (resolvedCore ??= runningCoreVersion());
    let changed = false;
    const ownManifestStamp = repositoryManifestStamp(checkout.checkoutPath);
    if (!readonly && recordCheckout(this.#db, installed, checkout.checkoutPath, now, ownManifestStamp === "-" ? resolvedCore : ensureCore(), false) === "wrote") {
      changed = true;
    }
    const siblingsReadAt = this.#siblingsReadAt.get(checkout.repositoryKey);
    if (siblingsReadAt === undefined || now - siblingsReadAt >= SIBLING_READ_INTERVAL_MS) {
      const onDiskMain = mainCheckoutsOnDisk(this.#db, checkout.repositoryKey);
      const stampedMain = onDiskMain.map(path => ({ path, stamp: repositoryManifestStamp(path) }));
      const hasAnyManifest = stampedMain.some(entry => entry.stamp !== "-");
      const signatureCore = hasAnyManifest ? ensureCore() : "";
      const signature = `${signatureCore}\0${stampedMain.map(entry => `${entry.path}\0${entry.stamp}`).join("\0")}`;
      const previous = this.#contributors.get(checkout.repositoryKey);
      if (previous !== undefined && previous !== signature) changed = true;
      this.#contributors.set(checkout.repositoryKey, signature);
      const results = readonly ? [] : stampedMain.map(entry => recordCheckout(this.#db, installed, entry.path, now, entry.stamp === "-" ? resolvedCore : ensureCore()));
      if (results.includes("wrote")) changed = true;
      if (!results.includes("busy")) this.#siblingsReadAt.set(checkout.repositoryKey, now);
    }
    return { changed, coreVersion: resolvedCore };
  }
}

/** A rule file in a checkout's `.rerail/rules/` that was not included in an export, with why. */
export interface LeftOutRuleFile {
  readonly repositoryKey: RepositoryKey;
  readonly path: string;
  readonly reason: string;
}

/**
 * Records the rule files of every repository's accepted checkouts on disk (`recordRepositoryRules`), as a rules dump's
 * export reads them, and returns every file left out of the export:
 * - invalid / unreadable files in main checkouts,
 * - losing copies in later-recorded main clones whose rule id was already exported from an earlier main checkout, and
 * - linked-worktree-only rule files that are local to their worktree and not part of the repository-wide export (#1569).
 */
export function recordEveryRepositoryRules(db: RerailDatabase, installed: RuleCatalog): LeftOutRuleFile[] {
  const keys = db.selectDistinct({ repositoryKey: checkouts.repositoryKey }).from(checkouts).where(eq(checkouts.accepted, true))
    .orderBy(asc(checkouts.repositoryKey)).all().map(row => row.repositoryKey);
  const leftOut: LeftOutRuleFile[] = [];
  for (const repositoryKey of keys) {
    recordRepositoryRules(db, installed, repositoryKey);
    const onDisk = checkoutsOnDisk(db, repositoryKey);
    const winners = new Map<string, { readonly checkoutPath: string; readonly payloadHash: string | undefined }>();
    for (const checkout of onDisk) {
      if (checkout.main) {
        const snapshot = readCheckoutRuleSnapshot(installed, checkout.checkoutPath);
        for (const skipped of snapshot.catalog.skipped.slice(installed.skipped.length)) {
          leftOut.push({ repositoryKey, path: skipped.path, reason: skipped.reason });
        }
        for (const [fileName, loaded] of snapshot.loadedOwnFiles) {
          const document = recordedDocumentOf(loaded);
          const payloadHash = document === undefined ? undefined : payloadHashOf({ fileName, document });
          const winner = winners.get(loaded.ruleId);
          if (winner === undefined) {
            winners.set(loaded.ruleId, { checkoutPath: checkout.checkoutPath, payloadHash });
          } else if (payloadHash === undefined || winner.payloadHash !== payloadHash) {
            leftOut.push({
              repositoryKey,
              path: join(checkout.checkoutPath, WORKTREE_RULES_FOLDER, fileName),
              reason: `rule ${loaded.ruleId} is already exported from ${winner.checkoutPath}`,
            });
          }
        }
      } else {
        const snapshot = readCheckoutRuleSnapshot(installed, checkout.checkoutPath);
        for (const [fileName, loaded] of snapshot.loadedOwnFiles) {
          const document = recordedDocumentOf(loaded);
          const payloadHash = document === undefined ? undefined : payloadHashOf({ fileName, document });
          const winner = winners.get(loaded.ruleId);
          if (winner !== undefined) {
            if (payloadHash !== undefined && winner.payloadHash === payloadHash) continue;
            leftOut.push({
              repositoryKey,
              path: join(checkout.checkoutPath, WORKTREE_RULES_FOLDER, fileName),
              reason: `linked worktree override of ${loaded.ruleId} is local to ${checkout.checkoutPath} (merge into a main checkout to export)`,
            });
          } else {
            leftOut.push({
              repositoryKey,
              path: join(checkout.checkoutPath, WORKTREE_RULES_FOLDER, fileName),
              reason: `linked worktree rule ${loaded.ruleId} is local to ${checkout.checkoutPath} and not exported (merge into a main checkout to export)`,
            });
          }
        }
      }
    }
  }
  return leftOut;
}

/** Options controlling how {@link writeRuleIntoCheckout} handles existing files with different content. */
export interface WriteCheckoutRuleOptions {
  /** When true, overwrite existing `.rerail/rules/` files whose content differs from the imported dump. */
  readonly replace?: boolean;
}

/**
 * Whether `ruleId` is already claimed by a team rule in `.rerail/rules/` (a loaded rule OR any named file in the
 * folder, so even a broken team file still reserves its id). Checks the scoped checkout/repository when `target` is
 * supplied; when targetless, checks all accepted main checkouts on disk across all repositories on this machine.
 */
export function teamRuleIdConflict(
  db: RerailDatabase,
  installed: RuleCatalog,
  ruleId: string,
  target?: { readonly repositoryKey: RepositoryKey; readonly checkoutPath?: string },
): boolean {
  if (target !== undefined) {
    if (target.checkoutPath !== undefined) {
      const own = readCheckoutRuleSnapshot(installed, target.checkoutPath);
      if (own.catalog.packOf.get(ruleId) === "worktree") return true;
      for (const id of own.ownFileIds.values()) if (id === ruleId) return true;
    }
    recordRepositoryRules(db, installed, target.repositoryKey);
    if (recordedRepositoryRules(db, target.repositoryKey).some(rule => rule.ruleId === ruleId)) return true;
    return false;
  }
  const keys = db.selectDistinct({ repositoryKey: checkouts.repositoryKey }).from(checkouts)
    .where(and(eq(checkouts.accepted, true), eq(checkouts.main, true))).all().map(row => row.repositoryKey);
  for (const repositoryKey of keys) {
    recordRepositoryRules(db, installed, repositoryKey);
    if (recordedRepositoryRules(db, repositoryKey).some(rule => rule.ruleId === ruleId)) return true;
  }
  return false;
}

/** What writing a rule into a checkout's `.rerail/rules/` did: wrote files, kept existing conflicting files, or failed. */
export type CheckoutRuleWrite =
  | { readonly written: readonly string[]; readonly keptExisting?: readonly string[] }
  | { readonly refused: string };

/** Why `path` cannot take a file of ours: it, or a folder between `root` and it, is a link or not a folder; undefined where it can. */
function pathRefusal(root: string, path: string): string | undefined {
  const parts = relative(root, path).split(sep);
  for (let at = 1; at <= parts.length; at += 1) {
    const step = join(root, ...parts.slice(0, at));
    let info;
    try {
      info = lstatSync(step);
    } catch {
      return undefined;
    }
    if (info.isSymbolicLink()) return `${step} is a symbolic link, which Rerail does not follow`;
    if (at < parts.length && !info.isDirectory()) return `${step} is not a folder`;
    if (at === parts.length && !info.isFile()) return `${step} is not a regular file`;
  }
  return undefined;
}

/** Targets a rule writes into `checkoutPath`'s `.rerail/rules/`, included helper files first. */
function ruleWriteTargets(checkoutPath: string, rule: Pick<RecordedRepositoryRule, "ruleId" | "fileName" | "document">): Array<{ readonly path: string; readonly text: string }> {
  const directory = worktreeRulesDirectory(checkoutPath);
  const texts: Array<readonly [string, string]> = rule.document.kind === "json"
    ? [[rule.fileName, rule.document.text]]
    : [...Object.entries(rule.document.stored.files), [rule.fileName, rule.document.stored.source]];
  return texts.map(([path, text]) => ({ path: join(directory, ...path.split("/")), text }));
}

/** Bounded check for an existing rule file in `directory` under a different filename holding `ruleId`. */
function conflictingRuleHolder(checkoutPath: string, ruleId: string, fileName: string): { readonly error?: string; readonly holderPath?: string } {
  const directory = worktreeRulesDirectory(checkoutPath);
  if (!existsSync(directory)) return {};
  const files = ruleFilesIn(directory);
  if (files === undefined) return { error: `${directory} cannot be listed now` };
  for (const file of files) {
    if (file.name === fileName || !file.regular) continue;
    try {
      const id = ruleIdOfText(file.name, readRuleFileText(file.path));
      if (id === ruleId) return { holderPath: file.path };
    } catch {
      // Unreadable sibling file does not match ruleId.
    }
  }
  return {};
}

/**
 * Preflights hard errors for writing `rule` into `checkoutPath` before committing an import database transaction:
 * symlink/path-type refusals, unlistable `.rerail/rules/` folder, or another filename already holding the same rule id.
 * An existing file at the same target path with different content is NOT a hard error (without `replace`, the existing
 * file is kept untouched with a clear message; with `replace`, it is overwritten).
 */
export function preflightRuleIntoCheckout(
  checkoutPath: string, rule: Pick<RecordedRepositoryRule, "ruleId" | "fileName" | "document">,
): string | undefined {
  for (const target of ruleWriteTargets(checkoutPath, rule)) {
    const refusal = pathRefusal(checkoutPath, target.path);
    if (refusal !== undefined) return refusal;
  }
  const conflict = conflictingRuleHolder(checkoutPath, rule.ruleId, rule.fileName);
  if (conflict.error !== undefined) return conflict.error;
  if (conflict.holderPath !== undefined) return `${conflict.holderPath} already holds rule ${rule.ruleId}`;
  return undefined;
}

/**
 * Writes `rule` into `checkoutPath`'s `.rerail/rules/` as its file, with the files a `.rerail` rule includes from beside
 * it. Files already on disk with identical text are left as-is. When a target file already exists with different text:
 * - by default (`replace` false/omitted), the existing file is kept untouched and returned in `keptExisting`;
 * - with `replace: true`, the existing file is overwritten after re-checking `pathRefusal`.
 * Hard errors (symlinks, non-regular files, unlistable folder, another filename holding the same id, or write errors)
 * return `{ refused }` and roll back any newly created files from this call.
 */
export function writeRuleIntoCheckout(
  checkoutPath: string,
  rule: Pick<RecordedRepositoryRule, "ruleId" | "fileName" | "document">,
  options: WriteCheckoutRuleOptions = {},
): CheckoutRuleWrite {
  const preflight = preflightRuleIntoCheckout(checkoutPath, rule);
  if (preflight !== undefined) return { refused: preflight };
  const targets = ruleWriteTargets(checkoutPath, rule);
  const different: string[] = [];
  for (const target of targets) {
    if (!existsSync(target.path)) continue;
    let same = false;
    try {
      same = readRuleFileText(target.path) === target.text;
    } catch {
      same = false;
    }
    if (!same) different.push(target.path);
  }
  if (different.length > 0 && options.replace !== true) {
    return { written: [], keptExisting: different };
  }
  const written: string[] = [];
  const created: string[] = [];
  const backups: Array<{ readonly path: string; readonly bytes: Buffer }> = [];
  const rollback = (): void => {
    for (const path of created) {
      try {
        rmSync(path, { force: true });
      } catch {
        // Best-effort rollback of files created during this call.
      }
    }
    for (const backup of backups) {
      try {
        writeFileSync(backup.path, backup.bytes);
      } catch {
        // Best-effort restore of files overwritten during `--replace`.
      }
    }
  };
  let writingNew: string | undefined;
  try {
    for (const target of targets) {
      const existed = existsSync(target.path);
      if (existed && !different.includes(target.path)) continue;
      mkdirSync(dirname(target.path), { recursive: true });
      if (existed) {
        const refusal = pathRefusal(checkoutPath, target.path);
        if (refusal !== undefined) {
          rollback();
          return { refused: refusal };
        }
        backups.push({ path: target.path, bytes: readFileSync(target.path) });
        writeFileSync(target.path, target.text);
      } else {
        writingNew = target.path;
        writeFileSync(target.path, target.text, { flag: "wx" });
        created.push(target.path);
        writingNew = undefined;
      }
      written.push(target.path);
    }
  } catch (error) {
    if (writingNew !== undefined && (error as NodeJS.ErrnoException)?.code !== "EEXIST") {
      created.push(writingNew);
    }
    rollback();
    return { refused: `could not write it: ${error instanceof Error ? error.message : String(error)}` };
  }
  return { written };
}
