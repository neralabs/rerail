/**
 * The rule library: rules people wrote ("Created by you"), stored once per machine and added to
 * repositories by attachments. A library rule can't take a By Rerail rule's id, and one id keeps one kind.
 */
import { createHash } from "node:crypto";
import { and, asc, eq, getTableColumns, notInArray, or, sql, type SQL } from "drizzle-orm";
import type { RerailDatabase } from "../storage/database.js";
import { nameOnce } from "../storage/stored-list.js";
import {
  readStoredCodeRule, stderrRowLog, storedObject, unknownRuleKind, type QuarantinedRule, type StoredRowLog,
} from "./rule-quarantine.js";
import { BEING_READ_CODE, storableCodeRule, type InactiveCodeRule } from "../code-rule/code-rule-compile.js";
import type { RuleCatalog, LibraryRule, RepositoryKey } from "./repository-model.js";
import { assertEngineRegexes } from "./rule-regexes.js";
import { parseConversationRule, type ConversationRule } from "./rule-schema.js";
import { ruleKindOf, type JsonRuleDocument, type RuleDocument, type StoredLibraryDocument } from "./rule-store.js";
import {
  createdRulesDirectory, readCreatedRerailRule, storedRerailRuleOf, storedRerailRuleSchema,
} from "./rerail-rules/created-rerail-rule.js";
import {
  libraryRules,
  homeRuleRecords,
  repositories,
  ruleAttachments,
  ruleCatalogIdentities,
  ruleSettings,
  RULE_KINDS,
  type RuleKind,
} from "../storage/schema.js";
import { ruleDocumentDigest, stableJsonText } from "../stable-json.js";

/** Quarantine owner label for library rows. */
export const LIBRARY_OWNER = "library";

type LibraryRow = typeof libraryRules.$inferSelect;
type Queries = Pick<RerailDatabase, "select" | "insert" | "update" | "delete">;

/**
 * A `library_rules` row with `document_json` parsed by `storedObject` where the ORM's JSON column would parse it, once a
 * row, so one rule whose text a damaged file or a hand edit left is quarantined (`readLibraryRow`), never failing every
 * read of the library that holds it.
 */
const STORED_COLUMNS = {
  ...getTableColumns(libraryRules),
  document: sql<Record<string, unknown> | string>`${libraryRules.document}`.mapWith(storedObject),
};
/** A `library_rules` row as read: its document the JSON object the database holds, or, as a string, why it holds none. */
export type StoredLibraryRow = Omit<LibraryRow, "document"> & { readonly document: Record<string, unknown> | string };

/** The library rows `where` selects (every one without it), by id, each with its document read (`STORED_COLUMNS`). */
export function storedLibraryRows(db: Pick<Queries, "select">, where?: SQL): StoredLibraryRow[] {
  const rows = db.select({ ...STORED_COLUMNS, rawDocument: sql<string>`${libraryRules.document}` }).from(libraryRules).where(where).orderBy(asc(libraryRules.ruleId)).all();
  // A read-only migration plan can open a 0.2.x database before this additive table exists.
  const table = rows.length === 0 ? undefined : db.select({ name: sql<string>`name` }).from(sql`sqlite_master`).where(sql`type = 'table' AND name = 'home_rule_records'`).get();
  const projections = new Map(table === undefined ? [] : db.select().from(homeRuleRecords).all().map(record => [record.ruleId, record]));
  return rows.map(({ rawDocument, ...row }) => {
    const projected = projections.get(row.ruleId);
    if (projected?.runtimeDocument == null || projected.runtimeSourceDocument !== rawDocument || projected.runtimeSourceHash !== row.payloadHash) return row;
    return { ...row, document: projected.runtimeDocument, revision: projected.runtimeRevision ?? row.revision };
  });
}

/** What `readLibraryRow` gives: the rule, or the row quarantined with its reason. */
export type LibraryRowRead = { ok: true; rule: LibraryRule } | { ok: false; quarantined: QuarantinedRule };

export interface LibraryRuleWriteOptions {
  /** Conversation rules carry no revision; omit to bump the stored one. Code rules take `rule.revision`. */
  readonly revision?: number;
  readonly copiedFromRuleId?: string | null;
  readonly createdAt?: number;
  readonly now?: number;
  /**
   * Store the rule even when it takes a By Rerail rule's id: a rules dump's library rule was written before a release
   * bundled its id, and the library rule wins. Without it only a rule already in the library may keep such an id.
   */
  readonly shadowBundled?: boolean;
  /** A coding agent writes the rule (`library_rules.changed_by_agent`); omitted, a person does, which clears it. */
  readonly changedByAgent?: boolean;
}

export interface LibraryRuleQuery {
  readonly kind?: RuleKind;
}

export interface CopiedRule {
  readonly rule: LibraryRule;
  /** Folders of the repository where the copy was added; the original is switched off there. */
  readonly folders: readonly string[];
}

/** Validate a rule body of `kind`: code rules must compile in the engine (or name a language it does not read yet), conversation regexes must be accepted. */
export function validateLibraryDocument(document: unknown, kind: RuleKind): JsonRuleDocument {
  if (kind === "code") return { kind, rule: storableCodeRule(document).rule };
  const rule = parseConversationRule(document);
  assertEngineRegexes(rule);
  return { kind, rule };
}

/** What a write keeps of the library row it replaces, and whether that row's rule is written in `.rerail`. */
type ExistingRow = Pick<LibraryRow, "revision" | "copiedFromRuleId" | "createdAt"> & { readonly rerail: boolean };

/**
 * The library row a write of `id` replaces. Its document is read only for whether it is written in `.rerail`: the write
 * replaces it, and one a damaged file left (`storedObject`'s string) must not stop the write that mends it.
 */
function existingRow(db: Queries, id: string): ExistingRow | undefined {
  const row = db.select({
    revision: libraryRules.revision, copiedFromRuleId: libraryRules.copiedFromRuleId, createdAt: libraryRules.createdAt, document: STORED_COLUMNS.document,
  }).from(libraryRules).where(eq(libraryRules.ruleId, id)).get();
  if (row === undefined) return undefined;
  const { document, ...kept } = row;
  return { ...kept, rerail: typeof document !== "string" && document.kind === "rerail" };
}

/**
 * Locks `document`'s id to its kind (`rule_catalog_identities`) for a write, or throws: a By Rerail rule's id the library
 * does not hold already, or an id another kind holds.
 */
function claimIdentity(db: Queries, ruleCatalog: RuleCatalog, document: RuleDocument, write: { existing: boolean; shadowBundled: boolean }): void {
  const id = document.rule.id;
  const kind = ruleKindOf(document);
  // A library rule written before a release bundled its id wins over that By Rerail rule, so it stays editable.
  if (ruleCatalog.documents.has(id) && !write.existing && !write.shadowBundled) {
    throw new Error(`rule ${id} is a By Rerail rule id; give your rule another id`);
  }
  // A database from before the library table can hold an id's kind with no library row; one of a kind this build
  // does not know (the code rule kind's old name) locks nothing, since no remove could clear it.
  if (!write.existing) {
    db.delete(ruleCatalogIdentities)
      .where(and(eq(ruleCatalogIdentities.ruleId, id), notInArray(ruleCatalogIdentities.kind, [...RULE_KINDS]))).run();
  }
  db.insert(ruleCatalogIdentities).values({ ruleId: id, kind }).onConflictDoNothing().run();
  const identity = db.select().from(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, id)).get();
  if (identity?.kind !== kind) {
    throw new Error(`rule ${id} exists with kind ${identity?.kind}; remove it before storing ${kind}`);
  }
}

/** The revision a write stores: a code rule's own (a `.rerail` rule's `.policy` revision); a conversation rule's given, else one past the row it replaces. */
function revisionOf(document: RuleDocument, options: LibraryRuleWriteOptions, existing: ExistingRow | undefined): number {
  if (document.kind !== "conversation") return document.rule.revision;
  return options.revision ?? (existing === undefined ? 1 : existing.revision + 1);
}

/** The rule a write's copy is of: the one `options` give, else the one the row it replaces was of, else none. */
function copiedFromOf(options: LibraryRuleWriteOptions, existing: ExistingRow | undefined): string | null {
  return options.copiedFromRuleId === undefined ? existing?.copiedFromRuleId ?? null : options.copiedFromRuleId;
}

/**
 * What the library row of `document` holds: a JSON rule as it is; a rule written in `.rerail` as its file's text and the
 * files it includes from beside it (`created-rerail-rule.ts`), never the paths the engine read it from.
 */
function storedDocumentOf(document: RuleDocument): StoredLibraryDocument {
  return document.kind === "rerail" ? { kind: "rerail", rule: storedRerailRuleOf(document.rule) } : document;
}

/**
 * A library rule's payload hash: a JSON rule's (`ruleDocumentDigest`); a `.rerail` rule's over what the library stores
 * of it, its text and the files it includes from beside it. Core's library is not the person's rule: a core update
 * leaves a `.rerail` rule's hash as it is, as it leaves a JSON rule's.
 */
export function libraryRuleDigest(document: RuleDocument): string {
  if (document.kind !== "rerail") return ruleDocumentDigest(document);
  return `sha256:${createHash("sha256").update(stableJsonText(storedDocumentOf(document))!).digest("hex")}`;
}

/** The row a write of `document` stores, keeping the creation time of the row it replaces. */
function storedRow(document: RuleDocument, options: LibraryRuleWriteOptions, existing: ExistingRow | undefined): typeof libraryRules.$inferInsert {
  const now = options.now ?? Date.now();
  return {
    ruleId: document.rule.id,
    kind: ruleKindOf(document),
    document: storedDocumentOf(document),
    revision: revisionOf(document, options, existing),
    payloadHash: libraryRuleDigest(document),
    copiedFromRuleId: copiedFromOf(options, existing),
    createdAt: existing?.createdAt ?? options.createdAt ?? now,
    updatedAt: now,
    changedByAgent: options.changedByAgent ?? false,
  };
}

/**
 * Write an already validated document (a `.rerail` rule as the engine read it); the caller owns the transaction. A JSON
 * rule never replaces a rule written in `.rerail`, whose file is the rule, as an edited copy's JSON body never does
 * (`copyDocument`); a `.rerail` file may replace a JSON rule, which `rules add <file>.rerail` asks for by name.
 */
export function writeLibraryRule(db: Queries, ruleCatalog: RuleCatalog, document: RuleDocument, options: LibraryRuleWriteOptions = {}): void {
  const existing = existingRow(db, document.rule.id);
  if (existing?.rerail === true && document.kind !== "rerail") {
    throw new Error(`${document.rule.id} is written in .rerail: save your edit of its file with rerail rules add <file>.rerail, or remove it before storing a JSON rule under its id`);
  }
  claimIdentity(db, ruleCatalog, document, { existing: existing !== undefined, shadowBundled: options.shadowBundled === true });
  const row = storedRow(document, options, existing);
  // A row written again keeps its id and creation time.
  const { ruleId: _ruleId, createdAt: _createdAt, ...replaced } = row;
  db.insert(libraryRules).values(row).onConflictDoUpdate({ target: libraryRules.ruleId, set: replaced }).run();
}

/** Validate, then store a library rule. Throws on an invalid body, a By Rerail id, or a kind change. */
export function upsertLibraryRule(
  db: RerailDatabase,
  ruleCatalog: RuleCatalog,
  document: unknown,
  kind: RuleKind,
  options: LibraryRuleWriteOptions = {},
): LibraryRule {
  return storeLibraryRule(db, ruleCatalog, validateLibraryDocument(document, kind), options);
}

/** Store `document`, already validated (a `.rerail` rule as the engine read it), and read it back. Throws on a By Rerail id or a kind change. */
export function storeLibraryRule(db: RerailDatabase, ruleCatalog: RuleCatalog, document: RuleDocument, options: LibraryRuleWriteOptions = {}): LibraryRule {
  return db.transaction(tx => {
    writeLibraryRule(tx, ruleCatalog, document, options);
    return readRequired(tx, document.rule.id, db.$client.name);
  }, { behavior: "immediate" });
}

/**
 * A stored row read and validated; a row that fails validation, whose kind is unknown, or whose stored document is no
 * JSON object, is quarantined, never thrown. The last, which only a damaged file or a hand edit leaves, is also named
 * once in `named`'s log (`nameOnce`), since no validation of Rerail's own reports it. A rule written in `.rerail` is
 * written out beside `databaseFile`, the database the row is in, and read by the engine there (`created-rerail-rule.ts`).
 */
export function readLibraryRow(row: StoredLibraryRow, databaseFile: string, named?: StoredRowLog): LibraryRowRead {
  const stored = row.document;
  if (typeof stored === "string") {
    if (named !== undefined) sayUnreadDocument(named, row.ruleId, stored);
    return quarantine(row, `its document in the database is no JSON object (${stored}), which only a damaged file or a hand edit leaves`);
  }
  const unknown = unknownRuleKind(row.kind, stored);
  if (unknown !== undefined) return quarantine(row, unknown.reason, unknown.kind);
  const document = validDocument(row.kind, stored, databaseFile);
  if (typeof document === "string") return quarantine(row, document);
  if ("code" in document) return quarantine(row, document.reason, row.kind, document.code);
  const { revision, payloadHash, copiedFromRuleId, createdAt, updatedAt, changedByAgent } = row;
  return { ok: true, rule: { document, revision, payloadHash, copiedFromRuleId, createdAt, updatedAt, changedByAgent } };
}

/** `row` quarantined for `reason`, under its own kind unless `kind` says another, with `code` where it is inactive by design. */
function quarantine(row: StoredLibraryRow, reason: string, kind: RuleKind = row.kind, code?: InactiveCodeRule["code"]): LibraryRowRead {
  return { ok: false, quarantined: { ruleId: row.ruleId, kind, owner: LIBRARY_OWNER, reason, ...(code === undefined ? {} : { code }) } };
}

/**
 * A stored document of `kind` as a rule document, validated as a write validates it, or why it is not one. A code rule
 * stored as written in `.rerail` is read by the engine from its files beside `databaseFile`; one whose file the daemon
 * is still reading is inactive for now (`being-read`), not refused.
 */
function validDocument(kind: RuleKind, stored: Record<string, unknown>, databaseFile: string): RuleDocument | InactiveCodeRule | string {
  const rule = stored.rule;
  if (kind === "code" && stored.kind === "rerail") return validRerailDocument(rule, databaseFile);
  if (kind === "code") {
    const read = readStoredCodeRule(rule);
    return read.ok ? { kind: "code", rule: read.rule } : read.reason;
  }
  return validConversationDocument(rule);
}

/** A stored conversation rule, validated as a write validates it, or why it is not one. */
function validConversationDocument(rule: unknown): RuleDocument | string {
  try {
    return { kind: "conversation", rule: parseConversationRule(rule) };
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
}

/** A stored `.rerail` rule read by the engine from its files beside `databaseFile`, or why it does not run (yet). */
function validRerailDocument(rule: unknown, databaseFile: string): RuleDocument | InactiveCodeRule | string {
  const parsed = storedRerailRuleSchema.safeParse(rule);
  if (!parsed.success) return `its .rerail rule is not stored as Rerail stores one: ${parsed.error.issues[0]?.message ?? "invalid"}`;
  const read = readCreatedRerailRule(createdRulesDirectory(databaseFile), parsed.data);
  if (read.ok) return { kind: "rerail", rule: read.rule };
  return read.beingRead === true ? { code: BEING_READ_CODE, reason: read.reason } : read.reason;
}

/** Names, once in `named`'s log, the library rule whose stored document is no JSON object, and why. */
function sayUnreadDocument({ file, log }: StoredRowLog, ruleId: string, why: string): void {
  // The column name the schema gives, so the line names the place a person mends.
  const column = libraryRules.document.name;
  nameOnce(log, { file, place: `library rule ${ruleId} ${column}` }, `rerail: ${file}: library rule ${ruleId} is quarantined and runs `
    + `nowhere: the ${column} of its row is no JSON object (${why}), which only a damaged file or a hand edit leaves.\n`);
}

/** The library rule `id` of the database at `databaseFile`, read in `db` (its transaction), which must read. */
function readRequired(db: Queries, id: string, databaseFile: string): LibraryRule {
  const [row] = storedLibraryRows(db, eq(libraryRules.ruleId, id));
  const read = row === undefined ? undefined : readLibraryRow(row, databaseFile);
  if (read?.ok !== true) throw new Error(`library rule ${id} could not be read back`);
  return read.rule;
}

export function getLibraryRule(db: RerailDatabase, id: string): LibraryRule | undefined {
  const [row] = storedLibraryRows(db, eq(libraryRules.ruleId, id));
  if (row === undefined) return undefined;
  const read = readLibraryRow(row, db.$client.name, stderrRowLog(db));
  return read.ok ? read.rule : undefined;
}

/** The quarantine record for library rule `id`, when its row exists in `db` but fails to read; undefined otherwise. */
export function getQuarantinedLibraryRule(db: RerailDatabase, id: string): QuarantinedRule | undefined {
  const [row] = storedLibraryRows(db, eq(libraryRules.ruleId, id));
  if (row === undefined) return undefined;
  const read = readLibraryRow(row, db.$client.name, stderrRowLog(db));
  return read.ok ? undefined : read.quarantined;
}

/** Readable library rules, by id; quarantined rows are left out (see {@link quarantinedLibraryRules}). */
export function listLibraryRules(db: RerailDatabase, query: LibraryRuleQuery = {}): LibraryRule[] {
  const named = stderrRowLog(db);
  return storedLibraryRows(db, query.kind === undefined ? undefined : eq(libraryRules.kind, query.kind)).flatMap(row => {
    const read = readLibraryRow(row, db.$client.name, named);
    return read.ok ? [read.rule] : [];
  });
}

export function quarantinedLibraryRules(db: RerailDatabase): QuarantinedRule[] {
  const named = stderrRowLog(db);
  return storedLibraryRows(db).flatMap(row => {
    const read = readLibraryRow(row, db.$client.name, named);
    return read.ok ? [] : [read.quarantined];
  });
}

/** Remove a library rule with its attachments, the settings that target it, and its kind lock. */
export function removeLibraryRule(db: RerailDatabase, id: string): boolean {
  return db.transaction(tx => {
    const removed = tx.delete(libraryRules).where(eq(libraryRules.ruleId, id)).returning({ id: libraryRules.ruleId }).get() !== undefined;
    if (!removed) return false;
    tx.delete(ruleAttachments).where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.sourceId, id))).run();
    tx.delete(ruleSettings).where(and(eq(ruleSettings.targetKind, "rule"), eq(ruleSettings.targetId, id))).run();
    tx.delete(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, id)).run();
    return true;
  }, { behavior: "immediate" });
}

/** Whether `id` is a By Rerail rule's, or the library holds or has locked it: a copy can't take it. */
function copyIdTaken(db: Pick<Queries, "select">, ruleCatalog: RuleCatalog, id: string): boolean {
  return ruleCatalog.documents.has(id)
    || db.select({ id: ruleCatalogIdentities.ruleId }).from(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, id)).get() !== undefined
    || libraryHoldsId(db, id);
}

function freeCopyId(db: Pick<Queries, "select">, ruleCatalog: RuleCatalog, sourceId: string): string {
  let candidate = `${sourceId}-copy`;
  for (let suffix = 2; copyIdTaken(db, ruleCatalog, candidate); suffix += 1) candidate = `${sourceId}-copy-${suffix}`;
  return candidate;
}

/** Folders of the repository where the By Rerail rule `sourceId` is present: added alone or with its pack. */
export function rerailRuleFolders(db: Pick<Queries, "select">, ruleCatalog: RuleCatalog, repositoryKey: RepositoryKey, sourceId: string): string[] {
  const packId = ruleCatalog.packOf.get(sourceId);
  const alone = and(eq(ruleAttachments.sourceKind, "rerail_rule"), eq(ruleAttachments.sourceId, sourceId));
  const presences = db.select({ folder: ruleAttachments.folder }).from(ruleAttachments).where(and(
    eq(ruleAttachments.repositoryKey, repositoryKey),
    packId === undefined ? alone : or(alone, and(eq(ruleAttachments.sourceKind, "pack"), eq(ruleAttachments.sourceId, packId))),
  )).all();
  return [...new Set(presences.map(row => row.folder))].sort();
}

/** Folders of the repository the library rule `id` is added at. */
export function libraryRuleFolders(db: Pick<Queries, "select">, repositoryKey: RepositoryKey, id: string): string[] {
  const rows = db.select({ folder: ruleAttachments.folder }).from(ruleAttachments).where(and(
    eq(ruleAttachments.repositoryKey, repositoryKey),
    eq(ruleAttachments.sourceKind, "library_rule"),
    eq(ruleAttachments.sourceId, id),
  )).orderBy(asc(ruleAttachments.folder)).all();
  return rows.map(row => row.folder);
}

/** The repositories the library rule `id` is added to, by key with their names, in key order. */
export function libraryRuleRepositories(db: Pick<Queries, "select">, id: string): Array<{ repositoryKey: RepositoryKey; name: string }> {
  const rows = db.select({ repositoryKey: ruleAttachments.repositoryKey, name: repositories.displayName }).from(ruleAttachments)
    .innerJoin(repositories, eq(repositories.repositoryKey, ruleAttachments.repositoryKey))
    .where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.sourceId, id)))
    .orderBy(asc(ruleAttachments.repositoryKey)).all();
  return [...new Map(rows.map(row => [row.repositoryKey, row])).values()];
}

/** Ids of the library copies of the By Rerail rule `sourceId` that are added to the repository. */
export function rerailRuleCopiesIn(db: Pick<Queries, "select">, repositoryKey: RepositoryKey, sourceId: string): string[] {
  const rows = db.select({ id: libraryRules.ruleId }).from(libraryRules)
    .innerJoin(ruleAttachments, and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.sourceId, libraryRules.ruleId)))
    .where(and(eq(libraryRules.copiedFromRuleId, sourceId), eq(ruleAttachments.repositoryKey, repositoryKey)))
    .orderBy(asc(libraryRules.ruleId)).all();
  return [...new Set(rows.map(row => row.id))];
}

/** Whether the library holds a row under `id`, readable or quarantined; such a row shadows a By Rerail rule's id. */
export function libraryHoldsId(db: Pick<Queries, "select">, id: string): boolean {
  return db.select({ id: libraryRules.ruleId }).from(libraryRules).where(eq(libraryRules.ruleId, id)).get() !== undefined;
}

/**
 * Store an edited By Rerail rule as a library copy, in one transaction (`edited`: a JSON rule's body, or a `.rerail`
 * rule's file as a {@link RerailEdit}): wherever the original is present in the repository (its pack or the rule
 * itself is attached), the copy is added at the same folder and the original is switched off there, with a repository
 * setting, as the copy replaces it. The original stays a reference to the rule catalog.
 */
export function copyRerailRuleToLibrary(
  db: RerailDatabase,
  ruleCatalog: RuleCatalog,
  repositoryKey: RepositoryKey,
  sourceId: string,
  edited: unknown,
  options: { readonly id?: string; readonly now?: number; readonly changedByAgent?: boolean } = {},
): CopiedRule {
  const original = ruleCatalog.documents.get(sourceId);
  if (original === undefined) throw new Error(`${sourceId} is not a By Rerail rule`);
  return storeCopy(db, ruleCatalog, original, sourceId, edited, tx => rerailRuleFolders(tx, ruleCatalog, repositoryKey, sourceId), { repositoryKey, ...options });
}

/** How many times a copy is read again under a new id, when other writers keep taking the one it was read under. */
const COPY_ATTEMPTS = 5;

/**
 * An edit of a rule written in `.rerail`, which names its id in its text: the rule as the engine reads it under the id
 * `id`, with `.policy` naming it (`withPolicyId`). It throws where the engine refuses it.
 */
export type RerailEdit = (id: string) => RuleDocument;

/**
 * The copy of `original` an edit makes under `id`: a JSON rule's body (`edited`, an object) with that id, validated as
 * a write validates it, of `original`'s kind; or a `.rerail` rule's file read under that id ({@link RerailEdit}), of a
 * code rule. A JSON body of a `.rerail` rule is refused: its file is the rule.
 */
function copyDocument(original: RuleDocument, edited: unknown, id: string): RuleDocument {
  const kind = ruleKindOf(original);
  if (typeof edited === "function") {
    if (kind !== "code") throw new Error(`${original.rule.id} is a ${kind} rule, and a rule written in .rerail is a code rule`);
    return (edited as RerailEdit)(id);
  }
  if (original.kind === "rerail") throw new Error(`${original.rule.id} is written in .rerail: save your copy of its file with rerail rules add <file>.rerail`);
  if (typeof edited !== "object" || edited === null) throw new Error("the edited rule must be an object");
  return validateLibraryDocument({ ...edited, id }, kind);
}

/**
 * Write `edited` as the copy of `original`, add it at the folders `foldersOf` reads and switch the original off at
 * each of them, in the same transaction. The
 * copy is read first, outside it: a `.rerail` copy is read by the engine and its tests run, which must not hold the
 * database's write lock. A copy whose id another writer took meanwhile is read again under the next free one.
 */
function storeCopy(
  db: RerailDatabase,
  ruleCatalog: RuleCatalog,
  original: RuleDocument,
  sourceId: string,
  edited: unknown,
  foldersOf: (tx: Queries) => string[],
  options: { readonly repositoryKey: RepositoryKey; readonly id?: string; readonly now?: number; readonly changedByAgent?: boolean },
): CopiedRule {
  const now = options.now ?? Date.now();
  const { repositoryKey } = options;
  for (let attempt = 1; ; attempt += 1) {
    const id = options.id ?? freeCopyId(db, ruleCatalog, sourceId);
    const document = copyDocument(original, edited, id);
    const stored = db.transaction(tx => {
      if (options.id === undefined && copyIdTaken(tx, ruleCatalog, id)) return undefined;
      writeLibraryRule(tx, ruleCatalog, document, { copiedFromRuleId: sourceId, now, ...(options.changedByAgent === undefined ? {} : { changedByAgent: options.changedByAgent }) });
      const folders = foldersOf(tx);
      for (const folder of folders) {
        tx.insert(ruleAttachments)
          .values({ repositoryKey, folder, sourceKind: "library_rule", sourceId: id, createdAt: now })
          .onConflictDoNothing().run();
        // A person's setting (no origin), so calibrating the repository's lint config never turns the original back on.
        tx.insert(ruleSettings)
          .values({ ownerKind: "repository", ownerId: repositoryKey, folder, targetKind: "rule", targetId: sourceId, on: false, mode: null, origin: null, updatedAt: now })
          .onConflictDoUpdate({
            target: [ruleSettings.ownerKind, ruleSettings.ownerId, ruleSettings.folder, ruleSettings.targetKind, ruleSettings.targetId],
            set: { on: false, origin: null, updatedAt: now },
          })
          .run();
      }
      return { rule: readRequired(tx, id, db.$client.name), folders };
    }, { behavior: "immediate" });
    if (stored !== undefined) return stored;
    if (attempt === COPY_ATTEMPTS) throw new Error(`no free id for a copy of ${sourceId}: other writers took ${COPY_ATTEMPTS} in a row`);
  }
}

