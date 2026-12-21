/**
 * The one reconciler of personal rules (decision 0797 §3–4, #1608): the files in the Rerail home (`rules/` and
 * `rules.json`, `home-rules-file.ts`) are the rule, the `library_rules` row and its `rule_attachments` are how this
 * Rerail (and an older one sharing the database) runs it, and `home_rule_records` holds the last state both agreed on.
 *
 * Per rule id, a plan compares each side with that record ({@link decideHomeRule}): a side that changed alone is carried
 * to the other (file → row: an import, one transaction; row → file: an export), both changed to the same content is
 * recorded, both changed differently is a conflict that keeps both and says so, and nothing is ever taken from a side
 * that cannot be read (an unlistable folder, a broken file, a damaged row). The first sync of a home is the migration
 * of every database rule into files. Rows are never deleted by a migration or a version change: a file must be absent
 * on consecutive daemon checks before its row is removed. Attachments, settings and its home entry survive recreation.
 *
 * Crash safety. An import is one transaction. An export first records, in one transaction, the state it is about to
 * write (`pending_*`), then writes `rules.json`, each rule file and its included files (each a temporary file renamed
 * over), then records it as synced. A run cut short between any two of those finds each file either as it was or as it
 * was going to be, and finishes the export; a file found in any other state was edited by a person since, and is
 * judged as such. So a rerun converges, with no rule written twice and none lost.
 *
 * Every write goes through a {@link HomeRulesWriter}. Boundary-injection tests exercise interrupted synchronous calls,
 * not power-loss durability, SQLite WAL/fsync ordering or native writes. External writers do not take this lock:
 * applying filesystem changes assumes they are quiescent; the pre-write checks are not a filesystem compare-and-swap.
 */
import { existsSync, lstatSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { and, asc, eq, isNull, sql } from "drizzle-orm";
import { withHomeLock, type LockEngine } from "../../native/file-lock.js";
import { RERAIL_DATABASE_FILE, type RerailDatabase } from "../../storage/database.js";
import { openObservedSqlite } from "../../storage/damage/observed-sqlite.js";
import { holdsTable, tableColumns } from "../../storage/table-probe.js";
import { homeRuleRecords, libraryRules, repositories, ruleAttachments, ruleCatalogIdentities, ruleSettings, checkoutRuleFiles, checkouts } from "../../storage/schema.js";
import { compareDeterministicStrings } from "../../stable-json.js";
import { storedRerailRuleOf, storedRerailRuleSchema, type StoredRerailRule } from "../rerail-rules/created-rerail-rule.js";
import { RERAIL_DOCUMENT_EXTENSION } from "../rerail-rules/rerail-rule.js";
import type { RuleCatalog } from "../repository-model.js";
import { libraryRuleDigest, readLibraryRow, storedLibraryRows, writeLibraryRule } from "../rule-library.js";
import { MAX_RULE_FILE_BYTES } from "../rule-documents.js";
import { folderPackCatalog, folderStamps, ruleFilesIn, ruleIdOfText, type FolderPackIdentity } from "../worktree-pack.js";
import { ruleFilenameSlug } from "../migration/rule-migration.js";
import type { RuleDocument } from "../rule-store.js";
import {
  ABSENT,
  digestOf,
  entryDigest,
  HOME_RULES_CONFLICTS_FOLDER,
  HOME_RULES_FILE,
  HOME_RULES_REMOVED_FOLDER,
  homeRulesFilePath,
  homeRulesFileText,
  homeRulesFolder,
  normalEntry,
  readHomeRulesFile,
  textDigest,
  type HomeRuleEntry,
} from "./home-rules-file.js";

/** Where every write of a sync goes: one file replaced whole, one file removed, or one database transaction. */
export interface HomeRulesWriter {
  write(path: string, text: string, validate?: () => void): void;
  remove(path: string, validate?: () => void): void;
  database<T>(label: string, action: () => T): T;
}

/** What a converter of a 0.2.x `.rerail` text to this Rerail's gives (UpgradeSyntax's `migrateRerailSource`). */
export interface RerailSourceConversion {
  readonly source: string;
  readonly changes: readonly { readonly line: number; readonly code: string; readonly description: string }[];
  readonly gaps: readonly { readonly line: number; readonly code: string; readonly reason: string }[];
  readonly differences?: readonly { readonly line: number; readonly code: string; readonly reason: string }[];
}
export type RerailSourceConverter = (source: string) => RerailSourceConversion;

/** The digest recorded for a file an export converted: never a file's, so the next plan imports the converted text. */
const CONVERTED = "converted";

/** The pack the home's rule files are read as, to check and import them; never part of any session's catalog. */
const HOME_IDENTITY: FolderPackIdentity = {
  id: "rerail-home-rules",
  name: "Your personal rules",
  publisher: "home",
  group: "Your personal rules",
  covers: "The rules in the Rerail home's rules/ folder.",
  reason: "has personal rules",
  folder: "rules",
};

// ---------------------------------------------------------------------------------------------------------------------
// Digest-only models: formal/upgrade/tla/README.md and formal/upgrade/lean/README.md.
// Their IO is abstract: neither is a TypeScript/filesystem refinement or a durability proof.

/** One side's state as files: the rule file's text with its included files, and its `rules.json` entry. */
export interface FileDigests {
  readonly text: string;
  readonly entry: string;
}

/** The last agreed state (`home_rule_records`), and the export under way, if one is. */
export interface RecordDigests extends FileDigests {
  readonly row: string;
  readonly pending?: FileDigests & { readonly row: string } | undefined;
}

export interface DecisionInput {
  readonly record: RecordDigests | undefined;
  /** The files, the text measured with the record's included files (the rendering's where there is no record). */
  readonly file: FileDigests;
  /** The files measured with the included files of the row's rendering; undefined where the row renders to none. */
  readonly fileAsRendered: FileDigests | undefined;
  /** The row's digest, {@link ABSENT} where there is no row. */
  readonly row: string;
  /** The row rendered as files; undefined where there is no row or it cannot be written as a file (a damaged row). */
  readonly rendered: FileDigests | undefined;
  /** Whether `rules/` could be listed. */
  readonly folderListed: boolean;
  /** Whether two files in `rules/` name the id. */
  readonly duplicate: boolean;
  /** Each pending file still holds its own before or after bytes, including a partly written set of helpers. */
  readonly pendingFilesMatch?: boolean;
  /** A writer edited the older compatibility payload after the canonical file gained authored target-only changes. */
  readonly authoredProjectionInvalidated?: boolean;
}

export type Decision =
  | "none" // in step
  | "export" // file ← row (a row that is gone: the file is moved out)
  | "import" // row ← file (a file that is gone: the row is removed)
  | "adopt" // both hold the same: record it
  | "forget" // neither holds it: drop the record
  | "conflict" // both changed, differently: keep both, report
  | "duplicate" // two files name the id: nothing until one goes
  | "unrenderable" // the row cannot be written as a file: it stays a row
  | "missing" // first observation of a missing file: wait for another daemon check
  | "unlisted"; // `rules/` cannot be listed: nothing is judged

/** What to do for one rule id from its digests. Absence confirmation and filesystem validation happen separately. */
export function decideHomeRule(input: DecisionInput): Decision {
  const { record, file, fileAsRendered, row, rendered } = input;
  if (input.duplicate) return "duplicate";
  if (!input.folderListed && (record !== undefined || row !== ABSENT)) return "unlisted";
  const pending = record?.pending;
  if (record !== undefined && pending !== undefined && row === pending.row) {
    const asPending = pending.text === ABSENT ? file.text : fileAsRendered?.text;
    const textOurs = input.pendingFilesMatch ?? (file.text === record.text || asPending === pending.text);
    const entryOurs = file.entry === record.entry || file.entry === pending.entry;
    if (textOurs && entryOurs) return "export";
  }
  // The old writer never saw the authored canonical version: this is a three-version conflict, not a row-only edit.
  if (input.authoredProjectionInvalidated === true) return "conflict";
  const same = rendered !== undefined && fileAsRendered !== undefined
    && rendered.text === fileAsRendered.text && rendered.entry === fileAsRendered.entry;
  if (record !== undefined) {
    const fileChanged = file.text !== record.text || file.entry !== record.entry;
    const rowChanged = row !== record.row;
    if (!fileChanged && !rowChanged) return "none";
    if (fileChanged && !rowChanged) return file.text === ABSENT && row === ABSENT ? "forget" : "import";
    if (!fileChanged) {
      if (row === ABSENT) return file.text === ABSENT ? "forget" : "export";
      return rendered === undefined ? "unrenderable" : "export";
    }
    if (row === ABSENT && file.text === ABSENT) return "forget";
    return same ? "adopt" : "conflict";
  }
  if (file.text === ABSENT && row === ABSENT) return "none";
  if (file.text === ABSENT) {
    if (rendered === undefined) return "unrenderable";
    // An entry a person left without its file says where the rule runs; a row that says otherwise does not replace it.
    return file.entry === ABSENT || file.entry === rendered.entry ? "export" : "conflict";
  }
  if (row === ABSENT) return "import";
  if (same) return "adopt";
  if (rendered !== undefined && fileAsRendered !== undefined && rendered.text === fileAsRendered.text && file.entry === ABSENT) return "export";
  return "conflict";
}

// ---------------------------------------------------------------------------------------------------------------------
// Reading both sides.

/** A row rendered as the files that hold it. */
interface Rendered {
  readonly fileName: string;
  readonly text: string;
  readonly helpers: Readonly<Record<string, string>>;
  readonly entry: HomeRuleEntry;
  /** What the converter changed, line by line; empty when nothing. */
  readonly changes: readonly string[];
  /** What the converter could not port; the text is then written as the row holds it. */
  readonly gaps: readonly string[];
}

interface RowState {
  readonly id: string;
  readonly kind: string;
  readonly document: string;
  readonly runtimeDocument: string | undefined;
  readonly copiedFrom: string | null;
  readonly changedByAgent: boolean;
  readonly revision: number;
  readonly attachments: ReadonlyArray<readonly [string, string]>;
  readonly digest: string;
}

interface FileState {
  readonly name: string;
  readonly path: string;
  readonly text: string;
  readonly unreadable?: boolean;
}

type RecordRow = typeof homeRuleRecords.$inferSelect;

/** One rule id's sides, as the plan read them. */
export interface HomeRuleState {
  readonly id: string;
  readonly decision: Decision;
  readonly file: FileState | undefined;
  readonly row: RowState | undefined;
  readonly record: RecordRow | undefined;
  readonly rendered: Rendered | undefined;
  readonly renderProblem: string | undefined;
  /** Why the rule's file does not load, where it is read and does not. */
  readonly loadProblem: string | undefined;
  readonly decisionInput: DecisionInput;
}

/** One line of the report: a rule, or a setting the rule's move affects. */
export interface HomeRuleItem {
  readonly kind: "rule" | "setting";
  readonly id: string;
  readonly outcome: "move" | "rewrite" | "keep" | "refuse";
  readonly from?: string;
  readonly to?: string;
  readonly reason?: string;
  readonly fix?: string;
}

/** What a sync will do. */
export interface HomeRulePlan {
  readonly home: string;
  /** Whether the home's rules are on (`rules.json`), or will be after this sync (the first one). */
  readonly started: boolean;
  /** Why nothing can be synced: an unreadable `rules.json`. */
  readonly blocked: string | undefined;
  readonly states: readonly HomeRuleState[];
  readonly items: readonly HomeRuleItem[];
  /** The files the sync writes (`write`) or removes, with their new text. */
  readonly files: ReadonlyArray<{ readonly path: string; readonly action: "write" | "remove"; readonly text?: string; readonly before: string | null }>;
  /** Whether it writes the database. */
  readonly database: boolean;
  readonly pending: boolean;
}

export interface HomeRuleSyncOptions {
  readonly home: string;
  /** The installed catalog: By Rerail rule ids a personal rule cannot take, and the engine's reading of the files. */
  readonly installed: RuleCatalog;
  /** Converts a 0.2.x `.rerail` text; without it texts are written as the rows hold them. */
  readonly convert?: RerailSourceConverter | undefined;
  /**
   * Answers: `keep:<rule id>=file|database` settles a conflict for that side; `original:<copy id>=on` turns a By Rerail
   * rule back on where its edited copy switched it off.
   */
  readonly answers?: ReadonlyMap<string, string> | undefined;
  /**
   * Whether a home without `rules.json` is migrated now (the first sync, which writes it). False only reconciles an
   * already activated home. A pre-existing nonempty rules folder requires `home-rules=adopt` consent.
   */
  readonly start?: boolean | undefined;
  /** Rule files absent on the preceding daemon check; a one-shot migration never infers deletion from one absence. */
  readonly confirmedMissing?: ReadonlySet<string> | undefined;
  readonly now?: (() => number) | undefined;
}

/** The library rows (only `id`'s, when given) with their attachments and digests. */
function rowStates(db: Pick<RerailDatabase, "all" | "select">, id?: string): Map<string, RowState> {
  const rows = db.all<{ rule_id: string; kind: string; document_json: string; payload_hash: string; copied_from_rule_id: string | null; changed_by_agent: number; revision: number }>(id === undefined
    ? sql`SELECT rule_id, kind, document_json, payload_hash, copied_from_rule_id, changed_by_agent, revision FROM library_rules ORDER BY rule_id`
    : sql`SELECT rule_id, kind, document_json, payload_hash, copied_from_rule_id, changed_by_agent, revision FROM library_rules WHERE rule_id = ${id}`);
  const projections = new Map(recordRows(db).map(record => [record.ruleId, record]));
  const attachments = new Map<string, Array<readonly [string, string]>>();
  const libraryAttachments = eq(ruleAttachments.sourceKind, "library_rule");
  for (const row of db.select({ id: ruleAttachments.sourceId, repository: ruleAttachments.repositoryKey, folder: ruleAttachments.folder })
    .from(ruleAttachments).where(id === undefined ? libraryAttachments : and(libraryAttachments, eq(ruleAttachments.sourceId, id))).all()) {
    const list = attachments.get(row.id) ?? [];
    list.push([row.repository, row.folder]);
    attachments.set(row.id, list);
  }
  const settings = new Map<string, Array<typeof ruleSettings.$inferSelect>>();
  const settingFilter = eq(ruleSettings.targetKind, "rule");
  for (const setting of db.select().from(ruleSettings).where(id === undefined ? settingFilter : and(settingFilter, eq(ruleSettings.targetId, id))).all()) {
    const list = settings.get(setting.targetId) ?? [];
    list.push(setting);
    settings.set(setting.targetId, list);
  }
  const states = new Map<string, RowState>();
  for (const row of rows) {
    const attached = (attachments.get(row.rule_id) ?? [])
      .sort((left, right) => compareDeterministicStrings(left[0], right[0]) || compareDeterministicStrings(left[1], right[1]));
    const projection = projections.get(row.rule_id);
    states.set(row.rule_id, {
      id: row.rule_id,
      kind: row.kind,
      document: row.document_json,
      runtimeDocument: projection?.runtimeDocument != null && projection.runtimeSourceDocument === row.document_json && projection.runtimeSourceHash === row.payload_hash ? JSON.stringify(projection.runtimeDocument) : undefined,
      copiedFrom: row.copied_from_rule_id,
      changedByAgent: row.changed_by_agent !== 0,
      revision: row.revision,
      attachments: attached,
      digest: digestOf({ kind: row.kind, document: row.document_json, payloadHash: row.payload_hash, copiedFrom: row.copied_from_rule_id, changedByAgent: row.changed_by_agent, revision: row.revision, attachments: attached,
        settings: (settings.get(row.rule_id) ?? []).sort((left, right) => compareDeterministicStrings(`${left.ownerKind}\0${left.ownerId}\0${left.folder}`, `${right.ownerKind}\0${right.ownerId}\0${right.folder}`)) }),
    });
  }
  return states;
}

/** The text of the file at `path`, or null where there is none. */
function textOrNull(path: string): string | null {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return null;
  }
}

/**
 * `row` as files: a `.rerail` rule's text (through `convert`, unless it reports a construct it cannot port) and the files
 * it includes from beside it, or a JSON rule's document; and its entry, keeping what `current` says of repositories
 * this machine does not know and whether the person chose to keep it personal.
 */
function render(row: RowState, current: HomeRuleEntry | undefined, known: ReadonlySet<string>, fileName: string | undefined, convert: RerailSourceConverter | undefined): Rendered | string {
  let stored: unknown;
  try {
    stored = JSON.parse(row.runtimeDocument ?? row.document);
  } catch {
    return "its document in the database is no JSON object, which only a damaged file or a hand edit leaves";
  }
  if (typeof stored !== "object" || stored === null) return "its document in the database is no JSON object";
  const document = { kind: "kind" in stored ? stored.kind : undefined, rule: "rule" in stored ? stored.rule : undefined };
  if (typeof document.rule !== "object" || document.rule === null || !("id" in document.rule) || document.rule.id !== row.id) return "its stored document does not hold the row's exact rule id";
  const repositoriesOf: Record<string, string[]> = {};
  for (const [key, folders] of Object.entries(current?.repositories ?? {})) if (!known.has(key)) repositoriesOf[key] = [...folders];
  for (const [repository, folder] of row.attachments) (repositoriesOf[repository] ??= []).push(folder);
  const entry = normalEntry({
    repositories: repositoriesOf,
    ...(row.copiedFrom === null ? {} : { copiedFrom: row.copiedFrom }),
    ...(current?.personal === true ? { personal: true } : {}),
  });
  if (document.kind === "rerail") {
    const parsed = storedRerailRuleSchema.safeParse(document.rule);
    if (!parsed.success) return `its .rerail rule is not stored as Rerail stores one: ${parsed.error.issues[0]?.message ?? "invalid"}`;
    return renderRerail(row.id, parsed.data, entry, fileName, convert);
  }
  if ((document.kind === "code" || document.kind === "conversation") && typeof document.rule === "object" && document.rule !== null) {
    return { fileName: fileName ?? `${ruleFilenameSlug(row.id)}.json`, text: `${JSON.stringify(document.rule, null, 2)}\n`, helpers: {}, entry, changes: [], gaps: [] };
  }
  return `its document in the database is of a kind this Rerail does not know (${String(document.kind)})`;
}

function renderRerail(id: string, stored: StoredRerailRule, entry: HomeRuleEntry, fileName: string | undefined, convert: RerailSourceConverter | undefined): Rendered {
  const name = fileName ?? `${ruleFilenameSlug(id)}${RERAIL_DOCUMENT_EXTENSION}`;
  if (convert === undefined) return { fileName: name, text: stored.source, helpers: stored.files, entry, changes: [], gaps: [] };
  const changes: string[] = [];
  const gaps: string[] = [];
  const port = (path: string, text: string): string => {
    const converted = convert(text);
    for (const change of converted.changes) changes.push(`${path}:${change.line}: ${change.description}`);
    for (const gap of [...converted.gaps, ...converted.differences ?? []]) gaps.push(`${path}:${gap.line}: ${gap.reason}`);
    return converted.source;
  };
  const source = port(name, stored.source);
  const helpers = Object.fromEntries(Object.entries(stored.files).map(([path, text]) => [path, port(path, text)]));
  // A text with a construct the converter cannot port is written as it is, never half ported.
  if (gaps.length > 0) return { fileName: name, text: stored.source, helpers: stored.files, entry, changes: [], gaps };
  return { fileName: name, text: source, helpers, entry, changes, gaps };
}

/** The rule files directly in `folder`, by the id each names; the files naming none, by name. */
function readFolder(folder: string): { listed: boolean; byId: Map<string, FileState[]>; unnamed: Map<string, FileState> } {
  const byId = new Map<string, FileState[]>();
  const unnamed = new Map<string, FileState>();
  if (!existsSync(folder)) return { listed: true, byId, unnamed };
  const files = ruleFilesIn(folder);
  if (files === undefined) return { listed: false, byId, unnamed };
  for (const file of files) {
    if (!file.regular || file.size > MAX_RULE_FILE_BYTES) {
      unnamed.set(file.name, { name: file.name, path: file.path, text: "" });
      continue;
    }
    const text = textOrNull(file.path);
    if (text === null) {
      unnamed.set(file.name, { name: file.name, path: file.path, text: "", unreadable: true });
      continue;
    }
    const id = ruleIdOfText(file.name, text);
    const state = { name: file.name, path: file.path, text };
    if (typeof id === "string") byId.set(id, [...byId.get(id) ?? [], state]);
    else unnamed.set(file.name, state);
  }
  return { listed: true, byId, unnamed };
}

function helperTexts(folder: string, paths: readonly string[]): Record<string, string | null> {
  return Object.fromEntries([...paths].sort(compareDeterministicStrings).map(path => [path, textOrNull(join(folder, ...path.split("/")))]));
}

/**
 * Every `home_rule_records` row; none in a database this Rerail has not opened for writing yet (a plan opens an earlier
 * Rerail's database read-only, before the table is made).
 */
function recordRows(db: Pick<RerailDatabase, "select">): RecordRow[] {
  return holdsTable(db, "home_rule_records") ? db.select().from(homeRuleRecords).all() : [];
}

function recordDigests(record: RecordRow | undefined): RecordDigests | undefined {
  if (record === undefined) return undefined;
  const pending = record.pendingTextDigest !== null && record.pendingEntryDigest !== null && record.pendingRowDigest !== null
    ? { text: record.pendingTextDigest, entry: record.pendingEntryDigest, row: record.pendingRowDigest }
    : undefined;
  return { text: record.textDigest, entry: record.entryDigest, row: record.rowDigest, pending };
}

/** Which repository each home rule's id is held in by a `.rerail/rules/` Rerail recorded: there, the team's rule runs. */
function shadows(db: RerailDatabase, ids: readonly string[]): Map<string, string[]> {
  const shadowed = new Map<string, string[]>();
  if (ids.length === 0) return shadowed;
  const wanted = new Set(ids);
  // Every recorded file, filtered here: a list of every personal rule id could pass SQLite's limit on bound values.
  for (const row of db.selectDistinct({ id: checkoutRuleFiles.ruleId, repository: checkouts.repositoryKey, file: checkoutRuleFiles.fileName })
    .from(checkoutRuleFiles).innerJoin(checkouts, eq(checkouts.checkoutPath, checkoutRuleFiles.checkoutPath)).all()) {
    if (wanted.has(row.id)) shadowed.set(row.id, [...shadowed.get(row.id) ?? [], `${row.repository} (.rerail/rules/${row.file})`]);
  }
  return shadowed;
}

/** The home's rule files as the engine reads them: each id that loads, and why each file that does not is left out, by path. */
interface LoadedHome {
  readonly documents: ReadonlyMap<string, RuleDocument>;
  readonly problems: ReadonlyMap<string, string>;
}

/** The home's rule files read as a pack, as a repository's `.rerail/rules/` is read. */
function loadHome(installed: RuleCatalog, folder: string): LoadedHome {
  const catalog = folderPackCatalog(installed, folder, HOME_IDENTITY);
  const documents = new Map<string, RuleDocument>();
  for (const [id, pack] of catalog.packOf) if (pack === HOME_IDENTITY.id) documents.set(id, catalog.documents.get(id)!);
  const problems = new Map<string, string>();
  for (const skipped of catalog.skipped.slice(installed.skipped.length)) problems.set(skipped.path, skipped.reason);
  return { documents, problems };
}

/** The plan of a sync: both sides read, each id judged, nothing written. */
export function planHomeRuleSync(db: RerailDatabase, options: HomeRuleSyncOptions): HomeRulePlan {
  const { home } = options;
  const rulesFile = readHomeRulesFile(home);
  const rows = rowStates(db);
  const none = (started: boolean, blocked?: string): HomeRulePlan => ({ home, started, blocked, states: [], items: [], files: [], database: false, pending: false });
  if (rulesFile.state === "invalid") return none(true, rulesFile.reason);
  if (rulesFile.state === "absent" && (options.start === false || rows.size === 0)) return none(false);
  const entries = rulesFile.state === "ok" ? rulesFile.file.rules : {};
  const known = new Set(db.select({ key: repositories.repositoryKey }).from(repositories).all().map(row => row.key));
  const folder = homeRulesFolder(home);
  const listing = readFolder(folder);
  const records = new Map(recordRows(db).map(record => [record.ruleId, record]));
  // A first export can resume before rules/ exists; a previously synced folder disappearing is not every rule's deletion.
  const folderListed = listing.listed && (existsSync(folder) || ![...records.values()].some(record => record.fileName !== null));
  if (rulesFile.state === "absent" && records.size === 0 && existsSync(folder) && options.answers?.get("home-rules") !== "adopt") {
    try {
      if (readdirSync(folder).length > 0) return none(false, `${folder} already holds files but has no rules.json ownership marker; nothing was imported or replaced. To adopt those files as personal rules, run rerail migrate --apply --choose home-rules=adopt, or move them aside first.`);
    } catch {
      return none(false, `${folder} cannot be listed; no personal rule files were changed.`);
    }
  }
  const ids = [...new Set([...rows.keys(), ...listing.byId.keys(), ...records.keys()])].sort(compareDeterministicStrings);
  const keepAnswer = (id: string): string | undefined => options.answers?.get(`keep:${id}`);

  // Read the files through the engine only where an import needs to know whether they load.
  let loaded: LoadedHome | undefined;
  const load = (): LoadedHome => (loaded ??= loadHome(options.installed, folder));

  const states: HomeRuleState[] = [];
  const takenNames = new Set([...listing.byId.values()].flat().map(file => file.name).concat([...listing.unnamed.keys()]));
  for (const row of rows.values()) {
    const rendered = render(row, entries[row.id], known, undefined, options.convert);
    if (typeof rendered === "object") for (const helper of Object.keys(rendered.helpers)) takenNames.add(helper);
  }
  for (const id of ids) {
    const row = rows.get(id);
    const record = records.get(id);
    const named = listing.byId.get(id) ?? [];
    // A file that names no id is this rule's broken file when the rule was last synced from that name.
    const unnamed = named.length === 0 && record?.fileName != null ? listing.unnamed.get(record.fileName) : undefined;
    const file = named.length === 1 ? named[0] : unnamed;
    const existingName = file?.name ?? record?.pendingFileName ?? record?.fileName ?? undefined;
    let fileName = existingName;
    if (fileName === undefined && row !== undefined) {
      fileName = freeFileName(takenNames, id, storedKind(row.document) === "rerail" ? RERAIL_DOCUMENT_EXTENSION : ".json");
      takenNames.add(fileName);
    }
    const rendered = row === undefined ? undefined : render(row, entries[id], known, fileName, options.convert);
    const renderedFiles = typeof rendered === "object" ? rendered : undefined;
    const recordHelpers = record?.helpers ?? Object.keys(renderedFiles?.helpers ?? {});
    const fileDigests: FileDigests = {
      text: textDigest(file?.text, helperTexts(folder, recordHelpers)),
      entry: entryDigest(entries[id], known),
    };
    const fileAsRendered = renderedFiles === undefined
      ? undefined
      : { text: textDigest(file?.text, helperTexts(folder, Object.keys(renderedFiles.helpers))), entry: fileDigests.entry };
    const renderedDigests = renderedFiles === undefined
      ? undefined
      : { text: textDigest(renderedFiles.text, renderedFiles.helpers), entry: entryDigest(renderedFiles.entry, known) };
    const decisionInput: DecisionInput = {
      record: recordDigests(record),
      file: fileDigests,
      fileAsRendered,
      row: row?.digest ?? ABSENT,
      rendered: renderedDigests,
      folderListed,
      duplicate: named.length > 1,
      authoredProjectionInvalidated: record?.requiresNewCore === true && record.runtimeDocument != null && row?.runtimeDocument === undefined,
      ...(record?.pendingFiles == null ? {} : {
        pendingFilesMatch: Object.entries(record.pendingFiles).every(([path, bytes]) => {
          const current = textOrNull(path);
          return current === bytes.before || current === bytes.after;
        }),
      }),
    };
    let decision = decideHomeRule(decisionInput);
    if (decision === "import" && file === undefined && options.confirmedMissing?.has(id) !== true) decision = "missing";
    const answer = keepAnswer(id);
    if (decision === "conflict" && answer === "database" && renderedFiles !== undefined) decision = "export";
    if (decision === "conflict" && answer === "file" && file !== undefined) decision = "import";
    let loadProblem: string | undefined;
    if (file !== undefined && (decision === "import" || decision === "none" || decision === "adopt")) {
      const { documents, problems } = load();
      if (file.unreadable === true || !documents.has(id)) loadProblem = problems.get(file.path) ?? `${file.name} does not load`;
    }
    states.push({ id, decision, file, row, record, rendered: renderedFiles, renderProblem: typeof rendered === "string" ? rendered : undefined, loadProblem, decisionInput });
  }
  protectSharedHelpers(states, folder);
  const shadowed = shadows(db, states.filter(state => state.row !== undefined).map(state => state.id));
  const items = states.flatMap(state => itemsOf(state, folder, shadowed.get(state.id)));
  items.push(...originItems(db, states, options));
  const files = plannedFiles(home, folder, states, entries, rulesFile.state === "ok" ? rulesFile.text : undefined);
  const database = states.some(state => writesDatabase(state)) || originAnswers(db, states, options).length > 0;
  return { home, started: rulesFile.state === "ok", blocked: undefined, states, items, files, database, pending: files.length > 0 || database };
}

/** A helper shared by rules may be reused byte-for-byte, never replaced with a different rule's bytes. */
function protectSharedHelpers(states: HomeRuleState[], folder: string): void {
  const helpers = new Map<string, { text: string; owners: Set<string> }>();
  for (const state of states) {
    for (const [path, text] of Object.entries(state.rendered?.helpers ?? {})) {
      const existing = helpers.get(path);
      if (existing === undefined) helpers.set(path, { text, owners: new Set([state.id]) });
      else existing.owners.add(state.id);
    }
  }
  for (let index = 0; index < states.length; index += 1) {
    const state = states[index]!;
    if (state.decision !== "export" || state.rendered === undefined) continue;
    const conflict = Object.entries(state.rendered.helpers).find(([path, text]) => {
      const shared = helpers.get(path)!;
      const current = textOrNull(join(folder, path));
      const heldByOther = shared.owners.size > 1 && states.some(other => other.id !== state.id && other.rendered?.helpers[path] !== undefined && other.rendered.helpers[path] !== text);
      const pending = state.record?.pendingFiles?.[join(folder, path)];
      const owned = state.record?.helpers.includes(path) === true || pending !== undefined;
      const changedDuringExport = pending !== undefined && current !== pending.before && current !== pending.after;
      return heldByOther || changedDuringExport || (current !== null && current !== text && (!owned || shared.owners.size > 1));
    });
    if (conflict !== undefined) states[index] = { ...state, decision: "unrenderable", renderProblem: `included file ${conflict[0]} holds other text or is needed with other text by another rule; no file was replaced` };
  }
}

/** The `kind` a stored document's JSON text names, or undefined where it names none. */
function storedKind(document: string): unknown {
  try {
    const parsed: unknown = JSON.parse(document);
    return typeof parsed === "object" && parsed !== null && "kind" in parsed ? parsed.kind : undefined;
  } catch {
    return undefined;
  }
}

function freeFileName(taken: ReadonlySet<string>, id: string, extension: string): string {
  const slug = ruleFilenameSlug(id);
  for (let suffix = 1; ; suffix += 1) {
    const name = suffix === 1 ? `${slug}${extension}` : `${slug}-${suffix}${extension}`;
    if (!taken.has(name)) return name;
  }
}

/** Whether acting on `state` writes the database: every decision but none and the refusals. */
function writesDatabase(state: HomeRuleState): boolean {
  if (state.decision === "import") return state.loadProblem === undefined || state.file === undefined;
  return state.decision === "export" || state.decision === "adopt" || state.decision === "forget";
}

/** Each rule file and included file the plan writes or removes, and `rules.json` as it will be. */
function plannedFiles(
  home: string,
  folder: string,
  states: readonly HomeRuleState[],
  entries: Readonly<Record<string, HomeRuleEntry>>,
  currentText: string | undefined,
): Array<{ path: string; action: "write" | "remove"; text?: string; before: string | null }> {
  const files: Array<{ path: string; action: "write" | "remove"; text?: string }> = [];
  const next: Record<string, HomeRuleEntry> = { ...entries };
  for (const state of states) {
    if (state.decision === "export" && state.row !== undefined && state.rendered !== undefined) {
      next[state.id] = state.rendered.entry;
      for (const [helper, text] of Object.entries(state.rendered.helpers).sort(([left], [right]) => compareDeterministicStrings(left, right))) {
        const helperPath = join(folder, ...helper.split("/"));
        if (textOrNull(helperPath) !== text) files.push({ path: helperPath, action: "write", text });
      }
      const path = join(folder, state.rendered.fileName);
      if (textOrNull(path) !== state.rendered.text) files.push({ path, action: "write", text: state.rendered.text });
    } else if (state.decision === "export" && state.row === undefined) {
      delete next[state.id];
      if (state.file !== undefined) {
        files.push({ path: join(home, HOME_RULES_REMOVED_FOLDER, state.file.name), action: "write", text: state.file.text });
        files.push({ path: state.file.path, action: "remove" });
      }
    } else if (state.decision === "conflict" && state.rendered !== undefined) {
      const path = join(home, HOME_RULES_CONFLICTS_FOLDER, state.rendered.fileName);
      if (textOrNull(path) !== state.rendered.text) files.push({ path, action: "write", text: state.rendered.text });
    }
  }
  // Written when what it says changes, or to start the home's rules; a person's own layout of it is left alone.
  const text = homeRulesFileText(next);
  if (currentText === undefined || text !== homeRulesFileText(entries)) files.unshift({ path: homeRulesFilePath(home), action: "write", text });
  return files.map(file => ({ ...file, before: textOrNull(file.path) }));
}

function itemsOf(state: HomeRuleState, folder: string, shadowedIn: readonly string[] | undefined): HomeRuleItem[] {
  const id = state.id;
  const to = state.rendered === undefined ? state.file?.path : join(folder, state.rendered.fileName);
  const base = { kind: "rule" as const, id, from: "database", ...(to === undefined ? {} : { to }) };
  const shadow = shadowedIn === undefined || shadowedIn.length === 0 ? undefined : `A repository's own rule takes its id in ${shadowedIn.join(", ")}: there the team's rule runs, not this one.`;
  const withShadow = (item: HomeRuleItem): HomeRuleItem => shadow === undefined ? item : { ...item, reason: item.reason === undefined ? shadow : `${item.reason} ${shadow}` };
  const gaps = state.rendered?.gaps ?? [];
  switch (state.decision) {
    case "none":
    case "adopt":
      if (state.loadProblem !== undefined || gaps.length > 0) {
        return [withShadow({ ...base, outcome: "refuse", reason: `Its database row is preserved, but the file does not run on this Rerail: ${state.loadProblem ?? gaps.join("; ")}.`, fix: `Fix ${to}; Rerail reads it again once it changes.` })];
      }
      if (state.row === undefined && state.file === undefined) return [];
      return [withShadow({ ...base, outcome: "keep", reason: "Its file and its database row hold the same rule." })];
    case "forget":
      return [];
    case "export":
      if (state.row === undefined) {
        return [{ ...base, from: state.file?.path ?? "database", outcome: "rewrite", reason: "Its database row was removed (by an earlier Rerail); its file is moved to rules-removed/." }];
      }
      if (gaps.length > 0) {
        return [withShadow({ ...base, outcome: "refuse", reason: `Moved as it is: this Rerail reads it differently or not at all, and it was not ported (${gaps.join("; ")}).`, fix: `Port it by hand in ${to}; Rerail reads the file again once it changes.` })];
      }
      return [withShadow({
        ...base,
        outcome: state.record === undefined ? "move" : "rewrite",
        ...(state.record === undefined ? {} : { reason: "Changed in the database (by an earlier Rerail) since it was last written to its file." }),
        ...(state.rendered?.changes.length ? { reason: `Ported to this Rerail's .rerail: ${state.rendered.changes.join("; ")}.` } : {}),
      })];
    case "import":
      if (state.file === undefined) return [{ ...base, outcome: "rewrite", from: "home", to: "database", reason: "Its file was removed: the rule is removed from the database." }];
      if (state.loadProblem !== undefined) {
        return [withShadow({ ...base, from: state.file.path, to: "database", outcome: "refuse", reason: `Its file does not load, so the database keeps the copy that ran last: ${state.loadProblem}`, fix: `Fix ${state.file.path}; Rerail reads it again once it changes.` })];
      }
      return [withShadow({ ...base, from: state.file.path, to: "database", outcome: "rewrite", reason: "Its file changed: the database takes it." })];
    case "conflict":
      return [{
        ...base,
        outcome: "refuse",
        reason: state.decisionInput.authoredProjectionInvalidated === true
          ? `The older compatibility payload was edited or removed after this file gained authored target-only changes. That writer never saw this file's version; both are preserved until you choose.`
          : `Its file and its database row both changed since they were last in step, differently; the database's copy keeps running${state.rendered === undefined ? "" : ` and is written to ${join(HOME_RULES_CONFLICTS_FOLDER, state.rendered.fileName)} to compare`}.`,
        fix: `rerail migrate --choose keep:${id}=file (the file wins) or --choose keep:${id}=database (the database's copy wins).`,
      }];
    case "duplicate":
      return [{ ...base, outcome: "refuse", reason: `Two files in ${folder} name the rule ${id}; the database's copy keeps running.`, fix: "Remove or rename the id in one of them." }];
    case "unrenderable":
      return [{ ...base, outcome: "refuse", reason: `It stays in the database only: ${state.renderProblem ?? "it cannot be written as a file"}.`, fix: `Inspect it with rerail rules show ${id}; remove and add it again to mend it.` }];
    case "missing":
      return [{ ...base, outcome: "keep", reason: "Its file is missing; the last rule and its settings stay until absence is confirmed on the next daemon check." }];
    case "unlisted":
      return [{ ...base, outcome: "keep", reason: `${folder} cannot be read; nothing of it is changed until it can.` }];
  }
}

/**
 * Spec B9.2: an edited copy of a By Rerail rule switched the original off where it was added. Where the copy does not
 * run on this Rerail, the original would run nowhere: each such setting is reported, and `original:<copy id>=on` turns
 * the original back on there.
 */
/** A setting that switched By Rerail rule `original` off where its edited copy `copy` was added. */
interface OriginalOff {
  readonly copy: string;
  readonly original: string;
  readonly ownerKind: "repository";
  readonly ownerId: string;
  readonly folder: string;
}

function originalOffSettings(db: RerailDatabase, states: readonly HomeRuleState[]): OriginalOff[] {
  const copies = states.filter(state => state.row?.copiedFrom != null);
  if (copies.length === 0) return [];
  const hasOrigin = tableColumns(db.$client, "rule_settings").includes("origin");
  const found: OriginalOff[] = [];
  for (const state of copies) {
    const [stored] = storedLibraryRows(db, eq(libraryRules.ruleId, state.id));
    if (stored === undefined || readLibraryRow(stored, db.$client.name).ok) continue;
    const original = state.row!.copiedFrom!;
    for (const setting of db.select({ ownerId: ruleSettings.ownerId, folder: ruleSettings.folder })
      .from(ruleSettings)
      .innerJoin(ruleAttachments, and(
        eq(ruleAttachments.sourceKind, "library_rule"),
        eq(ruleAttachments.sourceId, state.id),
        eq(ruleAttachments.repositoryKey, ruleSettings.ownerId),
        eq(ruleAttachments.folder, ruleSettings.folder),
      ))
      .where(and(
        eq(ruleSettings.ownerKind, "repository"),
        eq(ruleSettings.targetKind, "rule"),
        eq(ruleSettings.targetId, original),
        eq(ruleSettings.on, false),
        hasOrigin ? isNull(ruleSettings.origin) : undefined,
      ))
      .orderBy(asc(ruleSettings.ownerId), asc(ruleSettings.folder))
      .all()) {
      found.push({ copy: state.id, original, ownerKind: "repository", ownerId: setting.ownerId, folder: setting.folder });
    }
  }
  return found;
}

function originAnswers(db: RerailDatabase, states: readonly HomeRuleState[], options: HomeRuleSyncOptions): OriginalOff[] {
  if (options.answers === undefined || ![...options.answers.keys()].some(key => key.startsWith("original:"))) return [];
  return originalOffSettings(db, states).filter(found => options.answers?.get(`original:${found.copy}`) === "on");
}

function originItems(db: RerailDatabase, states: readonly HomeRuleState[], options: HomeRuleSyncOptions): HomeRuleItem[] {
  return originalOffSettings(db, states).map(found => {
    const place = `${found.ownerId}${found.folder === "" ? "" : `/${found.folder}`}`;
    const id = `${found.original}@${place}`;
    if (options.answers?.get(`original:${found.copy}`) === "on") {
      return { kind: "setting", id, outcome: "rewrite", from: "database", to: "database", reason: `Turns By Rerail rule ${found.original} back on in ${place}: its copy ${found.copy} does not run on this Rerail.` };
    }
    return {
      kind: "setting",
      id,
      outcome: "refuse",
      from: "database",
      reason: `By Rerail rule ${found.original} is off in ${place} because its edited copy ${found.copy} replaced it there, and the copy does not run on this Rerail: neither runs there.`,
      fix: `rerail migrate --choose original:${found.copy}=on turns ${found.original} back on there; fix the copy's file to run it instead.`,
    };
  });
}

// ---------------------------------------------------------------------------------------------------------------------
// Applying.

/**
 * Carry out `plan` through `writer`: first one transaction recording every export it is about to write, then the
 * files (`rules.json` first, then each rule's included files and its rule file), then one transaction recording them
 * synced; each import (row ← file) and removal is one transaction of its own. The caller holds the home-rules lock and
 * planned under it.
 */
export function applyHomeRulePlan(db: RerailDatabase, options: HomeRuleSyncOptions, plan: HomeRulePlan, writer: HomeRulesWriter): HomeRuleItem[] {
  if (plan.blocked !== undefined || !plan.pending) return [...plan.items];
  const items = [...plan.items];
  const now = options.now ?? Date.now;
  const folder = homeRulesFolder(options.home);
  const known = new Set(db.select({ key: repositories.repositoryKey }).from(repositories).all().map(row => row.key));
  const exports = plan.states.filter(state => state.decision === "export");
  const targets = new Map<string, { text: string; entry: string; row: string; fileName: string | null; helpers: string[]; converted: boolean }>(exports.map(state => {
    if (state.row === undefined || state.rendered === undefined) {
      return [state.id, { text: ABSENT, entry: ABSENT, row: ABSENT, fileName: null as string | null, helpers: [] as string[], converted: false }] as const;
    }
    const rendered = state.rendered;
    return [state.id, {
      text: textDigest(rendered.text, rendered.helpers),
      entry: entryDigest(rendered.entry, known),
      row: state.row.digest,
      fileName: rendered.fileName,
      helpers: Object.keys(rendered.helpers).sort(compareDeterministicStrings),
      converted: rendered.changes.length > 0,
    }] as const;
  }));

  const plannedByPath = new Map(plan.files.map(file => [file.path, file]));
  if (targets.size > 0) {
    writer.database("home rules: record the exports about to be written", () => db.transaction(tx => {
      for (const [id, target] of targets) {
        const state = plan.states.find(candidate => candidate.id === id)!;
        const record = state.record;
        const paths = new Set(target.helpers.map(path => join(folder, path)));
        if (target.fileName !== null) paths.add(join(folder, target.fileName));
        if (state.file !== undefined) paths.add(state.file.path);
        const pendingFiles = Object.fromEntries([...paths].map(path => {
          const file = plannedByPath.get(path);
          const before = file?.before ?? textOrNull(path);
          return [path, { before, after: file === undefined ? before : file.action === "write" ? file.text! : null }];
        }));
        const pending = { pendingTextDigest: target.text, pendingEntryDigest: target.entry, pendingRowDigest: target.row, pendingFileName: target.fileName, pendingFiles };
        if (record === undefined) {
          // The files as they are now are the base: a run cut short finds each either so or as it was going to be.
          const base = state.decisionInput.fileAsRendered ?? state.decisionInput.file;
          tx.insert(homeRuleRecords).values({ ruleId: id, fileName: null, helpers: [], textDigest: base.text, entryDigest: base.entry, rowDigest: ABSENT, ...pending, syncedAt: now() }).run();
        } else {
          tx.update(homeRuleRecords).set(pending).where(eq(homeRuleRecords.ruleId, id)).run();
        }
      }
    }, { behavior: "immediate" }));
  }

  // rules.json first: an entry whose file is not there yet runs nowhere, and a crash before the file leaves the export
  // to finish; then each rule's included files before the file that includes them.
  for (const file of plan.files) {
    const validate = () => {
      for (let parent = dirname(file.path); parent !== options.home && parent !== dirname(parent); parent = dirname(parent)) {
        try {
          if (lstatSync(parent).isSymbolicLink()) throw new Error(`${parent} is a symbolic link; no personal rule file was written through it.`);
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
        }
      }
      if (textOrNull(file.path) !== file.before) throw new Error(`${file.path} changed after the sync was planned; it was preserved. Run rerail migrate again to compare both sides.`);
      try {
        if (!lstatSync(file.path).isFile()) throw new Error(`${file.path} is not a regular file; it was preserved.`);
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      }
    };
    if (file.action === "write") writer.write(file.path, file.text!, validate);
    else writer.remove(file.path, validate);
  }

  if (targets.size > 0) {
    writer.database("home rules: record the exports written", () => db.transaction(tx => {
      for (const [id, target] of targets) {
        if (target.row === ABSENT) {
          tx.delete(homeRuleRecords).where(eq(homeRuleRecords.ruleId, id)).run();
          continue;
        }
        const state = plan.states.find(state => state.id === id)!;
        const keepsProjection = !target.converted && state.row?.runtimeDocument !== undefined;
        tx.update(homeRuleRecords).set({
          fileName: target.fileName,
          helpers: target.helpers,
          // A converted text is not the row's: recording it as changed makes the next plan import it.
          textDigest: target.converted ? CONVERTED : target.text,
          entryDigest: target.entry,
          rowDigest: target.row,
          pendingTextDigest: null,
          pendingEntryDigest: null,
          pendingRowDigest: null,
          pendingFileName: null,
          pendingFiles: null,
          runtimeDocument: keepsProjection ? state.record?.runtimeDocument ?? null : null,
          runtimeSourceDocument: target.converted ? null : state.row?.document ?? null,
          runtimeSourceHash: keepsProjection ? state.record?.runtimeSourceHash ?? null : null,
          runtimeRevision: keepsProjection ? state.record?.runtimeRevision ?? null : null,
          requiresNewCore: !target.converted && (() => {
            if ((state.rendered?.gaps.length ?? 0) > 0) return state.record?.requiresNewCore ?? false;
            return state.record?.requiresNewCore === true || storedKind(state.row!.document) === "rerail"
              || (state.record?.runtimeSourceDocument != null && state.record.runtimeSourceDocument !== state.row!.document)
              || /"tags"\s*:|"grammar"\s*:\s*"regex"/u.test(state.row!.document);
          })(),
          syncedAt: now(),
        }).where(eq(homeRuleRecords.ruleId, id)).run();
      }
    }, { behavior: "immediate" }));
  }

  const adopted = plan.states.filter(state => state.decision === "adopt" || state.decision === "forget");
  if (adopted.length > 0) {
    writer.database("home rules: record rules already in step", () => db.transaction(tx => {
      for (const state of adopted) {
        if (state.decision === "forget") {
          tx.delete(homeRuleRecords).where(eq(homeRuleRecords.ruleId, state.id)).run();
          continue;
        }
        const rendered = state.rendered!;
        const values = {
          fileName: state.file?.name ?? rendered.fileName,
          helpers: Object.keys(rendered.helpers).sort(compareDeterministicStrings),
          textDigest: rendered.changes.length > 0 ? CONVERTED : state.decisionInput.fileAsRendered!.text,
          entryDigest: state.decisionInput.fileAsRendered!.entry,
          rowDigest: state.row!.digest,
          pendingTextDigest: null,
          pendingEntryDigest: null,
          pendingRowDigest: null,
          pendingFileName: null,
          pendingFiles: null,
          syncedAt: now(),
        };
        tx.insert(homeRuleRecords).values({ ruleId: state.id, ...values }).onConflictDoUpdate({ target: homeRuleRecords.ruleId, set: values }).run();
      }
    }, { behavior: "immediate" }));
  }

  const imports = plan.states.filter(state => state.decision === "import" && (state.file === undefined || state.loadProblem === undefined));
  for (const [id, reason] of imports.length === 0 ? [] : importRules(db, options, imports, folder, known, writer, now)) {
    const at = items.findIndex(item => item.kind === "rule" && item.id === id);
    const refused: HomeRuleItem = { kind: "rule", id, outcome: "refuse", from: join(folder, plan.states.find(state => state.id === id)?.file?.name ?? id), to: "database", reason: `The database cannot take its file, so it keeps the copy that ran last: ${reason}`, fix: "Fix the file; Rerail reads it again once it changes." };
    if (at === -1) items.push(refused);
    else items[at] = refused;
  }

  const turnOn = originAnswers(db, plan.states, options);
  if (turnOn.length > 0) {
    const hasOrigin = tableColumns(db.$client, "rule_settings").includes("origin");
    writer.database("home rules: turn By Rerail rules back on where a copy that does not run turned them off", () => db.transaction(tx => {
      for (const found of turnOn) {
        const attached = tx.select({ id: ruleAttachments.sourceId }).from(ruleAttachments).where(and(
          eq(ruleAttachments.sourceKind, "library_rule"),
          eq(ruleAttachments.sourceId, found.copy),
          eq(ruleAttachments.repositoryKey, found.ownerId),
          eq(ruleAttachments.folder, found.folder),
        )).get();
        if (attached === undefined) continue;
        // Explicitly enable rather than clearing `on`, so default-off and inherited-off originals resolve to `on: true`
        // while preserving mode, suppressions, config, and unrelated locations.
        tx.update(ruleSettings)
          .set({ on: true, ...(hasOrigin ? { origin: null } : {}), updatedAt: now() })
          .where(and(
            eq(ruleSettings.ownerKind, found.ownerKind),
            eq(ruleSettings.ownerId, found.ownerId),
            eq(ruleSettings.folder, found.folder),
            eq(ruleSettings.targetKind, "rule"),
            eq(ruleSettings.targetId, found.original),
            eq(ruleSettings.on, false),
            hasOrigin ? isNull(ruleSettings.origin) : undefined,
          ))
          .run();
      }
    }, { behavior: "immediate" }));
  }
  return items;
}

/**
 * Each file that changed into its row, one transaction per rule: the row, its attachments and its record together.
 * Gives the rules the database refused (a kind change, a `.rerail` rule replaced by JSON), by id, with why; their rows
 * stay as they were.
 */
function importRules(
  db: RerailDatabase,
  options: HomeRuleSyncOptions,
  imports: readonly HomeRuleState[],
  folder: string,
  known: ReadonlySet<string>,
  writer: HomeRulesWriter,
  now: () => number,
): Map<string, string> {
  const refused = new Map<string, string>();
  const rulesFile = readHomeRulesFile(options.home);
  const entries = rulesFile.state === "ok" ? rulesFile.file.rules : {};
  const loaded = imports.some(state => state.file !== undefined) ? loadHome(options.installed, folder) : undefined;
  for (const state of imports) {
    if (state.file === undefined) {
      writer.database(`home rules: remove ${state.id}, whose file was removed`, () => db.transaction(tx => {
        const current = readFolder(folder);
        if (!existsSync(folder) || !current.listed || current.byId.has(state.id)
          || (state.record?.fileName != null && existsSync(join(folder, state.record.fileName)))) {
          refused.set(state.id, "its file or folder changed after the sync was planned; the rule and its settings were preserved");
          return;
        }
        if ((rowStates(tx, state.id).get(state.id)?.digest ?? ABSENT) !== (state.row?.digest ?? ABSENT)) {
          refused.set(state.id, "its database row changed after the sync was planned; both sides were preserved");
          return;
        }
        tx.delete(libraryRules).where(eq(libraryRules.ruleId, state.id)).run();
        // Absence is not consent to discard membership or settings: recreation of this id restores them,
        // while clearing the identity lock lets the person recreate the same id as another rule kind.
        tx.delete(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, state.id)).run();
        tx.delete(homeRuleRecords).where(eq(homeRuleRecords.ruleId, state.id)).run();
      }, { behavior: "immediate" }));
      continue;
    }
    const document = loaded?.documents.get(state.id);
    if (document === undefined) continue;
    const entry = entries[state.id];
    const helpers = document.kind === "rerail" ? Object.keys(storedRerailRuleOf(document.rule).files).sort(compareDeterministicStrings) : [];
    const text = textDigest(state.file.text, helperTexts(folder, helpers));
    writer.database(`home rules: ${state.id} from its file`, () => {
      try {
        importOne(db, options, state, document, entry, helpers, text, known, now);
      } catch (error) {
        refused.set(state.id, error instanceof Error ? error.message : String(error));
      }
    });
  }
  return refused;
}

/** One rule's file into its row, attachments and record, in one transaction. */
function importOne(
  db: RerailDatabase,
  options: HomeRuleSyncOptions,
  state: HomeRuleState,
  document: RuleDocument,
  entry: HomeRuleEntry | undefined,
  helpers: readonly string[],
  text: string,
  known: ReadonlySet<string>,
  now: () => number,
): void {
  db.transaction(tx => {
      if ((rowStates(tx, state.id).get(state.id)?.digest ?? ABSENT) !== (state.row?.digest ?? ABSENT)) {
        throw new Error("its database row or attachments changed after the sync was planned; both sides were preserved");
      }
      const project = state.row !== undefined;
      if (project) {
        const existingKind = storedKind(state.row!.document);
        if (state.row!.kind !== (document.kind === "conversation" ? "conversation" : "code") || (existingKind === "rerail" && document.kind !== "rerail")) throw new Error("a personal file edit cannot change its rule's kind or replace a .rerail rule with JSON");
        // Only runtime metadata changes. 0.2.x keeps the exact legacy-readable payload.
        tx.update(libraryRules).set({ payloadHash: libraryRuleDigest(document), copiedFromRuleId: entry?.copiedFrom ?? null }).where(eq(libraryRules.ruleId, state.id)).run();
      } else {
        writeLibraryRule(tx, options.installed, document, { copiedFromRuleId: entry?.copiedFrom ?? null, changedByAgent: false, now: now() });
      }
      // Retain matching rows whole, including their original creation time. Only membership changes need writes.
      const pending = new Map(Object.entries(normalEntry(entry ?? { repositories: {} }).repositories)
        .filter(([repository]) => known.has(repository)).map(([repository, folders]) => [repository, new Set(folders)]));
      for (const attached of tx.select().from(ruleAttachments)
        .where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.sourceId, state.id))).all()) {
        if (pending.get(attached.repositoryKey)?.delete(attached.folder) === true) continue;
        tx.delete(ruleAttachments).where(and(
          eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.sourceId, state.id),
          eq(ruleAttachments.repositoryKey, attached.repositoryKey), eq(ruleAttachments.folder, attached.folder),
        )).run();
      }
      for (const [repository, folders] of pending) {
        for (const at of folders) {
          tx.insert(ruleAttachments).values({ repositoryKey: repository, folder: at, sourceKind: "library_rule", sourceId: state.id, createdAt: now() }).run();
        }
      }
      const values = {
        fileName: state.file!.name,
        helpers: [...helpers],
        runtimeDocument: project ? document.kind === "rerail" ? { kind: "rerail", rule: storedRerailRuleOf(document.rule) } : document : null,
        runtimeSourceDocument: project ? state.row!.document : null,
        runtimeSourceHash: project ? libraryRuleDigest(document) : null,
        runtimeRevision: project ? document.kind === "conversation" ? state.row!.revision + 1 : document.rule.revision : null,
        // User-authored changes have no proven inverse to 0.2.x, including strict JSON fields and embedded clauses.
        requiresNewCore: state.record?.textDigest !== CONVERTED || state.record?.requiresNewCore === true,
        textDigest: text,
        entryDigest: entryDigest(entry, known),
        rowDigest: rowStates(tx, state.id).get(state.id)?.digest ?? ABSENT,
        pendingTextDigest: null,
        pendingEntryDigest: null,
        pendingRowDigest: null,
        pendingFileName: null,
        pendingFiles: null,
        syncedAt: now(),
      };
      tx.insert(homeRuleRecords).values({ ruleId: state.id, ...values }).onConflictDoUpdate({ target: homeRuleRecords.ruleId, set: values }).run();
  }, { behavior: "immediate" });
}

/** The stamp of the home's rules on disk: `rules.json` and every entry of `rules/`. Changes when either does. */
export function homeRulesStamp(home: string): string {
  const parts: string[] = [];
  for (const path of [homeRulesFilePath(home)]) {
    try {
      const info = statSync(path);
      parts.push(`${HOME_RULES_FILE}:${info.mtimeMs}:${info.size}`);
    } catch {
      parts.push(`${HOME_RULES_FILE}:-`);
    }
  }
  try {
    parts.push(...folderStamps(homeRulesFolder(home)));
  } catch {
    parts.push("rules:unreadable");
  }
  return parts.join("\n");
}

/** The stamp of the database's personal rules: every row's content and attachments. Changes when any does. */
export function libraryStamp(db: RerailDatabase): string {
  const [row] = db.all<{ stamp: string }>(sql`SELECT
    (SELECT coalesce(group_concat(rule_id || ':' || revision || ':' || payload_hash || ':' || document_json || ':' || coalesce(copied_from_rule_id, ''), '|'), '') FROM library_rules)
    || '#' ||
    (SELECT coalesce(group_concat(repository_key || ':' || folder || ':' || source_id, '|'), '') FROM rule_attachments WHERE source_kind = 'library_rule')
    || '#' || (SELECT coalesce(group_concat(json_array(owner_kind, owner_id, folder, target_id, "on", mode, suppressions, config_json, updated_at), '|'), '') FROM rule_settings WHERE target_kind = 'rule')
    || '#' || (SELECT coalesce(group_concat(repository_key, '|'), '') FROM repositories)
    AS stamp`);
  return row?.stamp ?? "";
}

/** Caller-validated reader classes: known 0.2.7 rollback, otherwise unvalidated database readers, or home files v1. */
export type PersonalRuleReader = "legacy-database" | "modern-database" | "home-files-v1";

/**
 * Rules an unaware core would silently change or strand. Called under {@link withHomeRulesLock}; reads without
 * upgrading the database or compiling rules. A validated 0.2.7 reader may use the preserved payload of a mechanically
 * ported rule; unaware 0.3 readers may not mistake that compatibility payload for the canonical, ported rule.
 */
export function personalRulesIncompatibleWithReader(home: string, reader: PersonalRuleReader): string[] {
  if (reader === "home-files-v1") return [];
  const incompatible = new Set<string>();
  const records = new Map<string, { text: string; entry: string; helpers: string; name: string | null; source: string | null }>();
  const known = new Set<string>();
  const legacyRows = new Map<string, string>();
  const path = join(home, RERAIL_DATABASE_FILE);
  if (existsSync(path)) {
    const db = openObservedSqlite(path, { readonly: true, fileMustExist: true });
    try {
      const columns = tableColumns(db, "home_rule_records");
      if (reader === "modern-database" && columns.includes("rule_id")) {
        const rows = db.prepare("SELECT rule_id FROM home_rule_records").all() as Array<{ rule_id: string }>;
        for (const row of rows) incompatible.add(row.rule_id);
      } else if (columns.includes("requires_new_core")) {
        const rows = db.prepare("SELECT rule_id, file_name, text_digest, entry_digest, helpers_json, runtime_source_document_json, requires_new_core FROM home_rule_records")
          .all() as Array<{ rule_id: string; file_name: string | null; text_digest: string; entry_digest: string; helpers_json: string; runtime_source_document_json: string | null; requires_new_core: number }>;
        for (const row of rows) {
          records.set(row.rule_id, { text: row.text_digest, entry: row.entry_digest, helpers: row.helpers_json, name: row.file_name, source: row.runtime_source_document_json });
          if (row.requires_new_core === 1) incompatible.add(row.rule_id);
        }
        if (records.size > 0) {
          const repositories = db.prepare("SELECT repository_key FROM repositories").all() as Array<{ repository_key: string }>;
          for (const repository of repositories) known.add(repository.repository_key);
          const rules = db.prepare("SELECT rule_id, document_json FROM library_rules").all() as Array<{ rule_id: string; document_json: string }>;
          for (const rule of rules) legacyRows.set(rule.rule_id, rule.document_json);
        }
      }
    } finally {
      db.close();
    }
  }
  const config = readHomeRulesFile(home);
  const entries = config.state === "ok" ? config.file.rules : {};
  const folder = homeRulesFolder(home);
  const listing = readFolder(folder);
  for (const [id, record] of records) if (record.name !== null && listing.unnamed.has(record.name)) incompatible.add(id);
  for (const [id, files] of listing.byId) {
    if (reader === "modern-database") {
      incompatible.add(id);
      continue;
    }
    const record = records.get(id);
    // A new or unsynchronized file has no validated inverse to the legacy database representation.
    if (record === undefined || record.source !== legacyRows.get(id) || files.length !== 1 || config.state !== "ok") {
      incompatible.add(id);
      continue;
    }
    const helpers = JSON.parse(record.helpers) as string[];
    if (textDigest(files[0]!.text, helperTexts(folder, helpers)) !== record.text || entryDigest(entries[id], known) !== record.entry) incompatible.add(id);
  }
  return [...incompatible].sort(compareDeterministicStrings);
}

/** How long a sync waits for another process's sync of the same home (the daemon's, or another `rerail migrate`). */
const HOME_RULES_LOCK_WAIT_MS = 30_000;

/**
 * Runs `action` holding the home's `home-rules` lock (`locks/home-rules.lock`, an OS lock the system drops when its
 * holder ends): one sync of a home at a time, whichever process runs it. `rerail migrate` takes it inside its own
 * `migrate` lock and the daemon takes it alone, so the two are always taken in that order.
 */
export async function withHomeRulesLock<T>(home: string, action: () => Promise<T>, engine?: () => LockEngine): Promise<T> {
  return await withHomeLock(home, {
    name: "home-rules",
    engine,
    waitMs: HOME_RULES_LOCK_WAIT_MS,
    busy: holder => new Error(`Another Rerail process (${holder === undefined ? "starting" : `pid ${holder.pid}`}) has been syncing the personal rules of ${home} for ${HOME_RULES_LOCK_WAIT_MS / 1000} s; try again once it is done.`),
  }, action);
}

/** Plan and apply under the caller's lock, until nothing is pending (an export of a converted text plans an import). */
export function syncHomeRules(db: RerailDatabase, options: HomeRuleSyncOptions, writer: HomeRulesWriter): { plan: HomeRulePlan; items: HomeRuleItem[] } {
  let plan = planHomeRuleSync(db, options);
  let items: HomeRuleItem[] = [...plan.items];
  for (let round = 0; round < 3 && plan.pending && plan.blocked === undefined; round += 1) {
    items = applyHomeRulePlan(db, options, plan, writer);
    plan = planHomeRuleSync(db, { ...options, start: true });
  }
  // Each id's last word from the plan after it, where that refuses: an export then a failed import read as one.
  const later = new Map(plan.items.filter(item => item.outcome === "refuse").map(item => [`${item.kind}\0${item.id}`, item]));
  return { plan, items: items.map(item => later.get(`${item.kind}\0${item.id}`) ?? item) };
}
