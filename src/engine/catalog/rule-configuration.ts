/**
 * Rule configuration: which rules a repository runs where, and with which `on` / `mode` / `suppressions` / `config`.
 * Attachments make packs, By Rerail rules and library rules present in a folder; settings owned by a checkout,
 * its parent checkouts or the repository change them. See `repository-model.ts` for the precedence.
 */
import { createHash } from "node:crypto";
import { and, eq, getTableColumns, inArray, or, sql, type SQL } from "drizzle-orm";
import type { RerailDatabase } from "../storage/database.js";
import {
  folderContains,
  normalizeFolder,
  type PersonalPackEntry,
  type PersonalRuleEntry,
  type RuleCatalog,
  type RrPolicySource,
  type CheckoutContext,
  type CheckoutRuleSet,
  type Decider,
  type EffectiveRule,
  type LibraryRule,
  type RepositoryKey,
  type RepositoryStatus,
  type RuleAttachment,
  type RuleConfig,
  type RuleSetting,
  type RuleSuppressions,
  type RuleSourceKind,
  type ShadowedPersonalRule,
  type UnavailableReference,
} from "./repository-model.js";
import { resolvePersonalTargetFolders } from "./personal-rules/personal-config.js";
import { personalHomeForDatabase, personalRulesStampSync, withPersonalRules } from "./personal-rules/personal-pack.js";
import { personalRulesEnabled } from "../experimental-features.js";
import { readLibraryRow, storedLibraryRows, type StoredLibraryRow } from "./rule-library.js";
import { outsideSecretPaths, runningLibraryRule } from "./agent-rule-scope.js";
import { stderrRowLog, storedObject, type StoredRowLog } from "./rule-quarantine.js";
import type { CodeRuleDslValue } from "../code-rule/code-rule.js";
import { BEING_READ_CODE } from "../code-rule/code-rule-compile.js";
import type { RuleMode } from "./rule-mode.js";
import type { RulePackRule } from "./rule-packs.js";
import { ruleKindOf, type RuleDocument } from "./rule-store.js";
import { checkoutManifests, checkoutRuleFiles, checkouts, libraryRules, repositories, ruleAttachments, ruleSettings, type RuleKind } from "../storage/schema.js";
import { clearSetupReview } from "./setup-review.js";
import { nameOnce } from "../storage/stored-list.js";
import { compareDeterministicStrings, ruleDocumentDigest, stableJsonText } from "../stable-json.js";
import { configureBundledCodeRule } from "./rule-config.js";
import { isWorktreePack, WORKTREE_PACK_ID } from "./worktree-pack.js";

type Queries = Pick<RerailDatabase, "insert" | "delete" | "select" | "update">;
type AttachmentRow = typeof ruleAttachments.$inferSelect;
type SettingRow = typeof ruleSettings.$inferSelect;
type LibraryRow = typeof libraryRules.$inferSelect;

/**
 * A `rule_settings` row with `config_json` parsed by `storedObject` where the ORM's JSON column would parse it, so a
 * setting whose text a damaged file or a hand edit left costs its own rule's options (`readSettings`), never every rule
 * of the repository.
 */
const STORED_SETTING_COLUMNS = {
  ...getTableColumns(ruleSettings),
  config: sql<Record<string, unknown> | string | null>`${ruleSettings.config}`.mapWith(storedObject),
};
/** A `rule_settings` row as `STORED_SETTING_COLUMNS` reads it: its options, or, as a string, why the text holds none. */
type StoredSettingRow = Omit<SettingRow, "config"> & { readonly config: Record<string, unknown> | string | null };
/** A setting as read: its options, or none where their stored text holds no JSON object, and then why (`unread`). */
export type ReadSetting = SettingRow & { readonly unread: string | null };

/**
 * The settings `where` selects, in `order`, each with its options read (`readConfig`). A row whose options do not read
 * is named once in `named`'s log.
 */
export function readSettings(
  db: Pick<RerailDatabase, "select">,
  query: { readonly where?: SQL | undefined; readonly order?: readonly SQL[]; readonly named?: StoredRowLog },
): ReadSetting[] {
  const rows: StoredSettingRow[] = db.select(STORED_SETTING_COLUMNS).from(ruleSettings).where(query.where).orderBy(...(query.order ?? [])).all();
  return rows.map(row => {
    const read = readConfig(row.config);
    if (read.unread !== null && query.named !== undefined) sayUnreadConfig(query.named, row, read.unread);
    return { ...row, ...read };
  });
}

/** Stored options as a setting reads them (`storedObject` read their text): the object, or none and why. */
function readConfig(stored: Record<string, unknown> | string | null): Pick<ReadSetting, "config" | "unread"> {
  if (typeof stored === "string") return { config: null, unread: stored };
  // The type the ORM's JSON column gave these values: Rerail writes only option values there, and no reader checked them.
  return { config: stored as RuleConfig | null, unread: null };
}

/** Names, once in `named`'s log, the setting whose stored options are no JSON object, and why. */
function sayUnreadConfig({ file, log }: StoredRowLog, row: StoredSettingRow, why: string): void {
  // The column name the schema gives, so the line names the place a person mends.
  const column = ruleSettings.config.name;
  const setting = `the ${row.targetKind} setting of ${row.targetId} by ${row.ownerKind} ${row.ownerId} at folder "${row.folder}"`;
  nameOnce(log, { file, place: `rule setting ${row.ownerKind} ${row.ownerId} ${row.folder} ${row.targetKind} ${row.targetId}` },
    `rerail: ${file}: ${setting} reads with no options, and a rule by Rerail it gives options runs nowhere until they are set again: `
    + `the ${column} of its row is no JSON object (${why}), which only a damaged file or a hand edit leaves.\n`);
}

/** Why a rule whose setting holds options that do not read runs nowhere (`configError`). */
function unreadOptionsError(why: string): string {
  return `the options a setting gives it in the database are no JSON object (${why}), which only a damaged file or a hand edit leaves; `
    + "set them again to run it";
}

function ownerColumns(owner: RuleSetting["owner"]): { ownerKind: "repository" | "checkout"; ownerId: string } {
  return owner.kind === "repository"
    ? { ownerKind: "repository", ownerId: owner.repositoryKey }
    : { ownerKind: "checkout", ownerId: owner.checkoutPath };
}

function insertAttachment(db: Queries, attachment: RuleAttachment, now: number): void {
  db.insert(ruleAttachments)
    .values({ ...attachment, folder: normalizeFolder(attachment.folder), createdAt: now })
    .onConflictDoNothing()
    .run();
}

/** Option values as a row stores them: none (`null`) for no options. */
const storedConfig = (config: RuleConfig | null | undefined): RuleConfig | null =>
  (config === undefined || config === null || Object.keys(config).length === 0 ? null : config);

/**
 * Writes `setting`'s row, or deletes it when every field is null. The row takes `setting.origin`, null when omitted:
 * a write that does not say the lint config gave it (the dashboard, the API, MCP) makes the row a person's.
 */
function writeSetting(db: Queries, setting: RuleSetting, now: number): void {
  const { ownerKind, ownerId } = ownerColumns(setting.owner);
  const key = { ownerKind, ownerId, folder: normalizeFolder(setting.folder), targetKind: setting.targetKind, targetId: setting.targetId };
  const values = { on: setting.on, mode: setting.mode, suppressions: setting.suppressions ?? null, config: storedConfig(setting.config), origin: setting.origin ?? null };
  if (values.on === null && values.mode === null && values.suppressions === null && values.config === null) {
    db.delete(ruleSettings).where(and(
      eq(ruleSettings.ownerKind, key.ownerKind),
      eq(ruleSettings.ownerId, key.ownerId),
      eq(ruleSettings.folder, key.folder),
      eq(ruleSettings.targetKind, key.targetKind),
      eq(ruleSettings.targetId, key.targetId),
    )).run();
    return;
  }
  db.insert(ruleSettings)
    .values({ ...key, ...values, updatedAt: now })
    .onConflictDoUpdate({
      target: [ruleSettings.ownerKind, ruleSettings.ownerId, ruleSettings.folder, ruleSettings.targetKind, ruleSettings.targetId],
      set: { ...values, updatedAt: now },
    })
    .run();
}

/** Add a pack, By Rerail rule or library rule to a repository folder; adding it twice changes nothing. */
export function addAttachment(db: Queries, attachment: RuleAttachment, now: number = Date.now()): void {
  insertAttachment(db, attachment, now);
}

/** Remove one attachment; false when it was not there. */
export function removeAttachment(db: Queries, attachment: RuleAttachment): boolean {
  return db.delete(ruleAttachments).where(and(
    eq(ruleAttachments.repositoryKey, attachment.repositoryKey),
    eq(ruleAttachments.folder, normalizeFolder(attachment.folder)),
    eq(ruleAttachments.sourceKind, attachment.sourceKind),
    eq(ruleAttachments.sourceId, attachment.sourceId),
  )).returning({ id: ruleAttachments.sourceId }).get() !== undefined;
}

/** Store a setting, replacing the row's fields; with every field null (or omitted) the setting is removed. */
export function setRuleSetting(db: Queries, setting: RuleSetting, now: number = Date.now()): void {
  writeSetting(db, setting, now);
}

/**
 * Store a setting's fields but its options over its row, whose stored options text stays as it is: a change that names
 * no options over options that do not read (`ReadSetting.unread`) keeps them, so the rule keeps its `configError`.
 */
export function setRuleSettingKeepingOptions(db: Queries, setting: RuleSetting, now: number = Date.now()): void {
  const { ownerKind, ownerId } = ownerColumns(setting.owner);
  db.update(ruleSettings)
    .set({ on: setting.on, mode: setting.mode, suppressions: setting.suppressions ?? null, origin: setting.origin ?? null, updatedAt: now })
    .where(and(
      eq(ruleSettings.ownerKind, ownerKind),
      eq(ruleSettings.ownerId, ownerId),
      eq(ruleSettings.folder, normalizeFolder(setting.folder)),
      eq(ruleSettings.targetKind, setting.targetKind),
      eq(ruleSettings.targetId, setting.targetId),
    )).run();
}

export interface SetUpChoice {
  readonly packs: readonly { readonly packId: string; readonly folder: string }[];
  readonly rules?: readonly { readonly sourceKind: RuleSourceKind; readonly sourceId: string; readonly folder: string }[];
  readonly settings?: readonly RuleSetting[];
}

/** Records the set-up choice in one transaction and marks the repository set up, even when nothing is added. */
export function setUpRepository(db: RerailDatabase, repositoryKey: RepositoryKey, choice: SetUpChoice, now: number = Date.now()): void {
  db.transaction(tx => recordSetUp(tx, repositoryKey, choice, now), { behavior: "immediate" });
}

/** {@link setUpRepository} inside a transaction the caller owns. */
export function recordSetUp(tx: Queries, repositoryKey: RepositoryKey, choice: SetUpChoice, now: number = Date.now()): void {
  const row = tx.select({ key: repositories.repositoryKey }).from(repositories).where(eq(repositories.repositoryKey, repositoryKey)).get();
  if (row === undefined) throw new Error(`Unknown repository: ${repositoryKey}`);
  for (const pack of choice.packs) insertAttachment(tx, { repositoryKey, folder: pack.folder, sourceKind: "pack", sourceId: pack.packId }, now);
  for (const rule of choice.rules ?? []) insertAttachment(tx, { repositoryKey, ...rule }, now);
  for (const setting of choice.settings ?? []) {
    if (setting.owner.kind !== "repository" || setting.owner.repositoryKey !== repositoryKey) {
      throw new Error(`Set-up settings must belong to repository ${repositoryKey}`);
    }
    writeSetting(tx, setting, now);
  }
  tx.update(repositories).set({ configuredAt: now, updatedAt: now }).where(eq(repositories.repositoryKey, repositoryKey)).run();
  // Set up now: an earlier set-up's offer of the review no longer stands (`setup-review.ts`).
  clearSetupReview(tx, repositoryKey);
}

/** Everything one load needs, read once. */
interface ConfigurationRows {
  readonly configuredAt: number | null;
  readonly attachments: readonly AttachmentRow[];
  readonly settings: readonly ReadSetting[];
  readonly library: readonly LibraryEntry[];
  readonly recorded: readonly RecordedRow[];
  readonly recordedManifests: readonly RecordedManifestRow[];
  readonly personalRules: ReadonlyMap<string, { readonly entry: PersonalRuleEntry; readonly folders: readonly string[] }>;
  readonly personalPacks: readonly PersonalPackEntry[];
}

/**
 * A rule recorded from a checkout of the repository (`recorded-rules.ts`) as the signature hashes it: the catalog a
 * session's checks read holds the recorded rules as they were last read, so a change of them another process recorded
 * changes the signature, and the checks read them again.
 */
type RecordedRow = Pick<typeof checkoutRuleFiles.$inferSelect, "ruleId" | "payloadHash" | "checkoutPath">;
type RecordedManifestRow = Pick<typeof checkoutManifests.$inferSelect, "checkoutPath" | "coreRange">;

/**
 * A library rule row as the configuration reads it: what the signature hashes, and the rule, none where it is
 * quarantined; `beingRead` where it is only while the daemon reads its `.rerail` file.
 */
type LibraryEntry = Pick<LibraryRow, "ruleId" | "revision" | "payloadHash" | "changedByAgent"> & { readonly rule: LibraryRule | undefined; readonly beingRead: boolean };

function libraryEntry(row: StoredLibraryRow, named: StoredRowLog): LibraryEntry {
  const read = readLibraryRow(row, named.file, named);
  return {
    ruleId: row.ruleId, revision: row.revision, payloadHash: row.payloadHash, changedByAgent: row.changedByAgent,
    rule: read.ok ? read.rule : undefined, beingRead: !read.ok && read.quarantined.code === BEING_READ_CODE,
  };
}

/**
 * A checkout's own rules (`worktree-pack.ts`): in its catalog alone, and present in it for the whole checkout. And the
 * packs its `.rerail/packs.json` keeps in the repository (`checkout-packs.ts`), each at the folders the file gives it.
 */
function worktreeAttachments(ruleCatalog: RuleCatalog, repositoryKey: RepositoryKey): AttachmentRow[] {
  const own: AttachmentRow[] = isWorktreePack(ruleCatalog.packs.get(WORKTREE_PACK_ID))
    ? [{ repositoryKey, folder: "", sourceKind: "pack", sourceId: WORKTREE_PACK_ID, createdAt: 0 }]
    : [];
  const listed = [...ruleCatalog.packs.values()].flatMap(pack => (pack.checkoutFolders ?? [])
    .map((folder): AttachmentRow => ({ repositoryKey, folder, sourceKind: "pack", sourceId: pack.id, createdAt: 0 })));
  return [...own, ...listed];
}

/** The ids of rules in the checkout's own `.rerail/rules/` pack (`WORKTREE_PACK_ID`), which win over library rules while the pack is on. */
function worktreeRuleIds(ruleCatalog: RuleCatalog): ReadonlySet<string> {
  const pack = ruleCatalog.packs.get(WORKTREE_PACK_ID);
  return isWorktreePack(pack) ? new Set(pack!.rules.map(rule => rule.id)) : new Set();
}

/** Attached library rules, and library rules that shadow a present By Rerail rule, non-worktree pack members included. */
function libraryIdsOf(ruleCatalog: RuleCatalog, attachments: readonly Pick<AttachmentRow, "sourceKind" | "sourceId">[]): string[] {
  return [...new Set(attachments.flatMap(row => {
    if (row.sourceKind !== "pack") return [row.sourceId];
    const pack = ruleCatalog.packs.get(row.sourceId);
    return isWorktreePack(pack) ? [] : (pack?.rules ?? []).map(rule => rule.id);
  }))];
}

/** Resolves filesystem personal rules and local personal packs targeting `repositoryKey` (or its `aliases`). */
function personalTargetsFor(
  ruleCatalog: RuleCatalog,
  repositoryKey: RepositoryKey,
  aliases: readonly RepositoryKey[],
): {
  readonly attachments: AttachmentRow[];
  readonly library: LibraryEntry[];
  readonly personalRules: Map<string, { readonly entry: PersonalRuleEntry; readonly folders: readonly string[] }>;
  readonly personalPacks: PersonalPackEntry[];
} {
  const personal = ruleCatalog.personal;
  if (personal === undefined) {
    return { attachments: [], library: [], personalRules: new Map(), personalPacks: [] };
  }
  const attachments: AttachmentRow[] = [];
  const library: LibraryEntry[] = [];
  const personalRules = new Map<string, { readonly entry: PersonalRuleEntry; readonly folders: readonly string[] }>();
  for (const entry of personal.rules.values()) {
    const folders = resolvePersonalTargetFolders(entry, repositoryKey, aliases);
    if (folders === undefined || folders.length === 0) continue;
    personalRules.set(entry.ruleId, { entry, folders });
    for (const folder of folders) {
      attachments.push({ repositoryKey, folder, sourceKind: "library_rule", sourceId: entry.ruleId, createdAt: entry.createdAt });
    }
    library.push({
      ruleId: entry.ruleId,
      revision: entry.revision,
      payloadHash: entry.payloadHash,
      changedByAgent: entry.changedByAgent,
      rule: {
        document: entry.document,
        revision: entry.revision,
        payloadHash: entry.payloadHash,
        copiedFromRuleId: entry.copiedFromRuleId,
        createdAt: entry.createdAt,
        updatedAt: entry.updatedAt,
        changedByAgent: entry.changedByAgent,
      },
      beingRead: false,
    });
  }
  const personalPacks: PersonalPackEntry[] = [];
  for (const packEntry of personal.packs) {
    const folders = resolvePersonalTargetFolders({ repositories: packEntry.repositories, folders: packEntry.folders }, repositoryKey, aliases);
    if (folders === undefined || folders.length === 0) continue;
    if (ruleCatalog.packs.has(packEntry.pack.id)) continue;
    personalPacks.push(packEntry);
    for (const folder of folders) {
      attachments.push({ repositoryKey, folder, sourceKind: "pack", sourceId: packEntry.pack.id, createdAt: 0 });
    }
  }
  return { attachments, library, personalRules, personalPacks };
}

/** Extra attachment folders contributed by `.rerail/packs.json` and `$RERAIL_HOME` personal rules/packs for `repositoryKey`. */
export function catalogAttachmentFolders(
  ruleCatalog: RuleCatalog,
  repositoryKey: RepositoryKey,
  aliases: readonly RepositoryKey[] = [],
): string[] {
  const folders = new Set<string>();
  for (const pack of ruleCatalog.packs.values()) {
    for (const folder of pack.checkoutFolders ?? []) folders.add(folder);
  }
  const personal = personalTargetsFor(ruleCatalog, repositoryKey, aliases);
  for (const attachment of personal.attachments) folders.add(attachment.folder);
  return [...folders].sort(compareDeterministicStrings);
}

function safeAliases(raw: unknown): string[] {
  if (Array.isArray(raw)) return raw.filter((item): item is string => typeof item === "string");
  if (typeof raw === "string") {
    try {
      const parsed: unknown = JSON.parse(raw);
      return Array.isArray(parsed) ? parsed.filter((item): item is string => typeof item === "string") : [];
    } catch {
      return [];
    }
  }
  return [];
}

function readRows(db: RerailDatabase, ruleCatalog: RuleCatalog, repositoryKey: RepositoryKey, ownerCheckoutPaths: readonly string[]): ConfigurationRows {
  const repository = db.select({ configuredAt: repositories.configuredAt, aliases: sql<string | null>`${repositories.aliases}` })
    .from(repositories).where(eq(repositories.repositoryKey, repositoryKey)).get();
  const aliases = safeAliases(repository?.aliases);
  const migrated = ruleCatalog.personal?.migrated === true;
  const personal = personalTargetsFor(ruleCatalog, repositoryKey, aliases);
  const personalRuleIds = new Set(ruleCatalog.personal?.rules.keys() ?? []);

  // Once migrated, archived SQLite library_rule rows/attachments stay in place for rollback compatibility and are not loaded here.
  const dbAttachments = db.select().from(ruleAttachments).where(eq(ruleAttachments.repositoryKey, repositoryKey)).all()
    .filter(row => row.sourceKind !== "library_rule" || (!migrated && !personalRuleIds.has(row.sourceId)));
  const attachments = [...dbAttachments, ...worktreeAttachments(ruleCatalog, repositoryKey), ...personal.attachments];
  const repositoryOwned = and(eq(ruleSettings.ownerKind, "repository"), eq(ruleSettings.ownerId, repositoryKey));
  const named = stderrRowLog(db);
  const settings = readSettings(db, {
    where: ownerCheckoutPaths.length === 0
      ? repositoryOwned
      : or(repositoryOwned, and(eq(ruleSettings.ownerKind, "checkout"), inArray(ruleSettings.ownerId, [...ownerCheckoutPaths]))),
    named,
  });

  const libraryById = new Map<string, LibraryEntry>();
  for (const entry of personal.library) libraryById.set(entry.ruleId, entry);
  if (!migrated) {
    const ids = libraryIdsOf(ruleCatalog, attachments).filter(id => !libraryById.has(id));
    if (ids.length > 0) {
      for (const row of storedLibraryRows(db, inArray(libraryRules.ruleId, ids))) {
        libraryById.set(row.ruleId, libraryEntry(row, named));
      }
    }
  }
  const library = [...libraryById.values()];
  const recorded = db.select({ ruleId: checkoutRuleFiles.ruleId, payloadHash: checkoutRuleFiles.payloadHash, checkoutPath: checkoutRuleFiles.checkoutPath })
    .from(checkoutRuleFiles)
    .innerJoin(checkouts, eq(checkouts.checkoutPath, checkoutRuleFiles.checkoutPath))
    .where(eq(checkouts.repositoryKey, repositoryKey)).all();
  const recordedManifests = db.select({ checkoutPath: checkoutManifests.checkoutPath, coreRange: checkoutManifests.coreRange })
    .from(checkoutManifests)
    .innerJoin(checkouts, eq(checkouts.checkoutPath, checkoutManifests.checkoutPath))
    .where(eq(checkouts.repositoryKey, repositoryKey)).all();
  return {
    configuredAt: repository?.configuredAt ?? null,
    attachments,
    settings,
    library,
    recorded,
    recordedManifests,
    personalRules: personal.personalRules,
    personalPacks: personal.personalPacks,
  };
}

/** What {@link signatureOf} hashes: {@link ConfigurationRows}, or the fields of them that one statement reads. */
interface SignatureRows {
  readonly configuredAt: number | null;
  readonly attachments: readonly Pick<AttachmentRow, "folder" | "sourceKind" | "sourceId">[];
  // A setting's origin says who made it and decides no rule, so the signature leaves it out, as it leaves updatedAt.
  readonly settings: readonly Omit<ReadSetting, "updatedAt" | "origin">[];
  readonly library: readonly Pick<LibraryRow, "ruleId" | "revision" | "payloadHash" | "changedByAgent">[];
  readonly recorded: readonly RecordedRow[];
  readonly recordedManifests: readonly RecordedManifestRow[];
}

function signatureOf(catalogDigest: string, ownerCheckoutPaths: readonly string[], rows: SignatureRows): string {
  const lines = [
    `catalog\0${catalogDigest}`,
    `configured\0${String(rows.configuredAt)}`,
    `owners\0${ownerCheckoutPaths.join("\0")}`,
    ...rows.attachments.map(row => `attachment\0${row.folder}\0${row.sourceKind}\0${row.sourceId}`).sort(compareDeterministicStrings),
    ...rows.settings
      .map(row => [
        `setting\0${row.ownerKind}\0${row.ownerId}\0${row.folder}\0${row.targetKind}\0${row.targetId}`,
        `${String(row.on)}\0${String(row.mode)}\0${String(row.suppressions)}\0${optionsText(row)}`,
      ].join("\0"))
      .sort(compareDeterministicStrings),
    // Who last wrote a library rule decides where it runs (`runningLibraryRule`), so a change of it alone changes this.
    ...rows.library
      .map(row => `library\0${row.ruleId}\0${row.revision}\0${row.payloadHash}${row.changedByAgent ? "\0agent" : ""}`)
      .sort(compareDeterministicStrings),
    ...rows.recorded.map(row => `recorded\0${row.ruleId}\0${row.payloadHash}\0${row.checkoutPath}`).sort(compareDeterministicStrings),
    ...rows.recordedManifests.map(row => `manifest\0${row.checkoutPath}\0${row.coreRange}`).sort(compareDeterministicStrings),
  ];
  return `sha256:${createHash("sha256").update(lines.join("\n")).digest("hex")}`;
}

/**
 * A setting's options as the signature hashes them: as before for options that read, so a configuration that reads keeps
 * its signature, and why they do not read for those that do not.
 */
function optionsText(row: Pick<ReadSetting, "config" | "unread">): string {
  return row.unread === null ? stableJsonText(row.config) ?? "null" : `unread\0${row.unread}`;
}

/**
 * The rows {@link ruleConfigurationSignature} hashes, in one row: the repository's set-up time and, as JSON arrays, its
 * attachments, the settings of the repository and of the given checkouts, every library rule, and the rules recorded
 * from the repository's checkouts. Library rules are few, and which of them count depends on the rule catalog's packs,
 * so they are picked in {@link signatureRowsOf}.
 */
function signatureStatement(db: RerailDatabase) {
  const key = sql.placeholder("key");
  const owners = sql.placeholder("owners");
  return db.select({
    configuredAt: sql<number | null>`(SELECT ${repositories.configuredAt} FROM ${repositories} WHERE ${repositories.repositoryKey} = ${key})`,
    aliases: sql<string | null>`(SELECT ${repositories.aliases} FROM ${repositories} WHERE ${repositories.repositoryKey} = ${key})`,
    attachments: sql<string>`(SELECT json_group_array(json_array(${ruleAttachments.folder}, ${ruleAttachments.sourceKind}, ${ruleAttachments.sourceId}))
      FROM ${ruleAttachments} WHERE ${ruleAttachments.repositoryKey} = ${key})`,
    settings: sql<string>`(SELECT json_group_array(json_array(${ruleSettings.ownerKind}, ${ruleSettings.ownerId}, ${ruleSettings.folder},
      ${ruleSettings.targetKind}, ${ruleSettings.targetId}, ${ruleSettings.on}, ${ruleSettings.mode}, ${ruleSettings.suppressions}, ${ruleSettings.config}))
      FROM ${ruleSettings} WHERE (${ruleSettings.ownerKind} = 'repository' AND ${ruleSettings.ownerId} = ${key})
      OR (${ruleSettings.ownerKind} = 'checkout' AND ${ruleSettings.ownerId} IN (SELECT value FROM json_each(${owners}))))`,
    library: sql<string>`(SELECT json_group_array(json_array(${libraryRules.ruleId}, ${libraryRules.revision}, ${libraryRules.payloadHash}, ${libraryRules.changedByAgent})) FROM ${libraryRules})`,
    recorded: sql<string>`(SELECT json_group_array(json_array(checkout_rule_files.rule_id, checkout_rule_files.payload_hash, checkout_rule_files.checkout_path))
      FROM checkout_rule_files INNER JOIN checkouts ON checkouts.checkout_path = checkout_rule_files.checkout_path
      WHERE checkouts.repository_key = ${key})`,
    recordedManifests: sql<string>`(SELECT json_group_array(json_array(checkout_manifests.checkout_path, checkout_manifests.core_range))
      FROM checkout_manifests INNER JOIN checkouts ON checkouts.checkout_path = checkout_manifests.checkout_path
      WHERE checkouts.repository_key = ${key})`,
  }).from(sql`(SELECT 1)`).prepare();
}

type SignatureRead = NonNullable<ReturnType<ReturnType<typeof signatureStatement>["get"]>>;

/** One JSON array of {@link signatureStatement}; SQL built it from the table's columns, so each tuple has their types. */
function tuples<Tuple extends readonly unknown[]>(json: string): Tuple[] {
  return JSON.parse(json) as Tuple[]; // Built by json_group_array over the table's own columns.
}

/** A setting's options text as {@link signatureStatement} gives it, read as `STORED_SETTING_COLUMNS` reads it. */
function configOfText(text: string | null): Record<string, unknown> | string | null {
  return text === null ? null : storedObject(text);
}

/** {@link SignatureRows} from {@link signatureStatement}'s row: the same rows {@link readRows} gives the signature. */
function signatureRowsOf(read: SignatureRead, ruleCatalog: RuleCatalog, repositoryKey: RepositoryKey): SignatureRows {
  const aliases = safeAliases(read.aliases);
  const migrated = ruleCatalog.personal?.migrated === true;
  const personal = personalTargetsFor(ruleCatalog, repositoryKey, aliases);
  const personalRuleIds = new Set(ruleCatalog.personal?.rules.keys() ?? []);

  const dbAttachments = tuples<[string, AttachmentRow["sourceKind"], string]>(read.attachments)
    .map(([folder, sourceKind, sourceId]) => ({ folder, sourceKind, sourceId }))
    .filter(row => row.sourceKind !== "library_rule" || (!migrated && !personalRuleIds.has(row.sourceId)));
  const attachments = [
    ...dbAttachments,
    ...worktreeAttachments(ruleCatalog, repositoryKey),
    ...personal.attachments,
  ];
  const ids = new Set(libraryIdsOf(ruleCatalog, attachments));
  const personalLibIds = new Set(personal.library.map(entry => entry.ruleId));
  const dbLibrary = migrated
    ? []
    : tuples<[string, number, string, number]>(read.library)
      .filter(([ruleId]) => ids.has(ruleId) && !personalLibIds.has(ruleId))
      .map(([ruleId, revision, payloadHash, changedByAgent]) => ({ ruleId, revision, payloadHash, changedByAgent: changedByAgent === 1 }));
  type Setting = [SettingRow["ownerKind"], string, string, SettingRow["targetKind"], string, number | null, SettingRow["mode"], SettingRow["suppressions"], string | null];
  return {
    configuredAt: read.configuredAt,
    attachments,
    settings: tuples<Setting>(read.settings).map(([ownerKind, ownerId, folder, targetKind, targetId, on, mode, suppressions, config]) =>
      ({ ownerKind, ownerId, folder, targetKind, targetId, on: on === null ? null : on === 1, mode, suppressions, ...readConfig(configOfText(config)) })),
    library: [
      ...personal.library.map(({ ruleId, revision, payloadHash, changedByAgent }) => ({ ruleId, revision, payloadHash, changedByAgent })),
      ...dbLibrary,
    ],
    recorded: tuples<[string, string, string]>(read.recorded).map(([ruleId, payloadHash, checkoutPath]) => ({ ruleId, payloadHash, checkoutPath })),
    recordedManifests: tuples<[string, string]>(read.recordedManifests).map(([checkoutPath, coreRange]) => ({ checkoutPath, coreRange })),
  };
}

/** A connection's {@link signatureStatement}, and the last signature of each checkout with the row it was hashed from. */
interface SignatureReader {
  readonly statement: ReturnType<typeof signatureStatement>;
  readonly last: Map<string, { readonly read: string; readonly signature: string }>;
}

const signatureReaders = new WeakMap<RerailDatabase, SignatureReader>();

/** Checkouts whose last signature a connection keeps: more than a runtime knows, and a bound on what it keeps. */
const KEPT_SIGNATURES = 1024;

/**
 * Changes whenever the rule catalog, the repository's set-up, attachments or settings, the settings of the given checkouts
 * (the checkout and its parents), a library rule that is attached or shadows a present By Rerail rule
 * changes. Not the start state. Every lane a session opens and every refresh asks it, so it reads one statement prepared
 * once per connection, and hashes again only when that statement's row differs from the one it hashed last for the same
 * checkout: a change made by any process is read at the next call.
 */
function catalogWithPersonal(db: RerailDatabase, ruleCatalog: RuleCatalog): RuleCatalog {
  if (ruleCatalog.personal !== undefined || !personalRulesEnabled()) return ruleCatalog;
  const home = personalHomeForDatabase(db.$client.name);
  return home === undefined ? ruleCatalog : withPersonalRules(ruleCatalog, home);
}

export function ruleConfigurationSignature(
  db: RerailDatabase,
  ruleCatalog: RuleCatalog,
  repositoryKey: RepositoryKey,
  ownerCheckoutPaths: readonly string[],
): string {
  const effectiveCatalog = catalogWithPersonal(db, ruleCatalog);
  let reader = signatureReaders.get(db);
  if (reader === undefined) {
    reader = { statement: signatureStatement(db), last: new Map() };
    signatureReaders.set(db, reader);
  }
  const row = reader.statement.get({ key: repositoryKey, owners: JSON.stringify(ownerCheckoutPaths) })!;
  const read = JSON.stringify(row);
  const checkout = JSON.stringify([effectiveCatalog.digest, repositoryKey, ownerCheckoutPaths]);
  const last = reader.last.get(checkout);
  if (last?.read === read) return last.signature;
  const signature = signatureOf(effectiveCatalog.digest, ownerCheckoutPaths, signatureRowsOf(row, effectiveCatalog, repositoryKey));
  if (reader.last.size >= KEPT_SIGNATURES) reader.last.clear();
  reader.last.set(checkout, { read, signature });
  return signature;
}

/**
 * Reads, in one statement prepared once, every repository's set-up time, attachments and settings, every checkout's
 * settings, every library rule and every repository's recorded own rules, as one text: it differs from the last one read
 * whenever any process changed what any checkout's {@link ruleConfigurationSignature} reads from the database, or the
 * rules recorded from another checkout of its repository. The tables hold a few rows per rule, never one per checkout.
 */
export function ruleConfigurationVersionReader(db: RerailDatabase, personalHome?: string | null): () => string {
  const statement = db.select({
    repositories: sql<string>`(SELECT json_group_array(json_array(${repositories.repositoryKey}, ${repositories.configuredAt}, ${repositories.aliases})) FROM ${repositories})`,
    attachments: sql<string>`(SELECT json_group_array(json_array(${ruleAttachments.repositoryKey}, ${ruleAttachments.folder},
      ${ruleAttachments.sourceKind}, ${ruleAttachments.sourceId})) FROM ${ruleAttachments})`,
    settings: sql<string>`(SELECT json_group_array(json_array(${ruleSettings.ownerKind}, ${ruleSettings.ownerId}, ${ruleSettings.folder},
      ${ruleSettings.targetKind}, ${ruleSettings.targetId}, ${ruleSettings.on}, ${ruleSettings.mode}, ${ruleSettings.suppressions}, ${ruleSettings.config}))
      FROM ${ruleSettings})`,
    library: sql<string>`(SELECT json_group_array(json_array(${libraryRules.ruleId}, ${libraryRules.revision}, ${libraryRules.payloadHash}, ${libraryRules.changedByAgent})) FROM ${libraryRules})`,
    // A repository's own rules and version manifests another process recorded from its checkouts (`recorded-rules.ts`).
    recorded: sql<string>`(SELECT json_group_array(json_array(checkouts.repository_key, checkout_rule_files.rule_id,
      checkout_rule_files.payload_hash, checkout_rule_files.checkout_path))
      FROM checkout_rule_files INNER JOIN checkouts ON checkouts.checkout_path = checkout_rule_files.checkout_path)`,
    recordedManifests: sql<string>`(SELECT json_group_array(json_array(checkouts.repository_key, checkout_manifests.checkout_path,
      checkout_manifests.core_range))
      FROM checkout_manifests INNER JOIN checkouts ON checkouts.checkout_path = checkout_manifests.checkout_path)`,
  }).from(sql`(SELECT 1)`).prepare();
  const home = personalHome === null ? undefined : (personalHome ?? personalHomeForDatabase(db.$client.name));
  return () => {
    const dbPart = JSON.stringify(statement.get());
    if (home === undefined || !personalRulesEnabled()) return dbPart;
    const personalStamp = personalRulesStampSync(home);
    return personalStamp === "" ? dbPart : `${dbPart}|${personalStamp}`;
  };
}

/**
 * {@link ruleConfigurationVersionReader}'s text, and each repository's name and on/off, which that leaves out: it
 * differs whenever any process changed what a repository's rules for the repository alone ({@link listRepositoryRules}
 * without a checkout) or its listing read. A session's records leave it as it is, unlike the database's own version.
 */
export function repositoryRulesVersionReader(db: RerailDatabase): () => string {
  const rules = ruleConfigurationVersionReader(db);
  const listed = db.select({
    repositories: sql<string>`(SELECT json_group_array(json_array(${repositories.repositoryKey}, ${repositories.displayName},
      ${repositories.started})) FROM ${repositories})`,
  }).from(sql`(SELECT 1)`).prepare();
  return () => `${rules()}|${listed.get()?.repositories ?? ""}`;
}

/** A rule present at a path, before its settings are applied. */
interface Presence {
  readonly document: RuleDocument;
  readonly source: EffectiveRule["source"];
  readonly folder: string;
  readonly packRule: RulePackRule | null;
  readonly revision: number;
  readonly payloadHash: string;
}

type Owner = { readonly kind: "checkout"; readonly id: string } | { readonly kind: "repository"; readonly id: string };

/** Deepest folder first; within one folder the rule's own setting before its pack's. */
function compareSettings(left: SettingRow, right: SettingRow): number {
  if (left.folder.length !== right.folder.length) return right.folder.length - left.folder.length;
  if (left.targetKind === right.targetKind) return 0;
  return left.targetKind === "rule" ? -1 : 1;
}

function bundledPresenceFields(document: RuleDocument): Pick<Presence, "revision" | "payloadHash"> {
  return { revision: document.kind === "conversation" ? 1 : document.rule.revision, payloadHash: ruleDocumentDigest(document) };
}

/**
 * The document each rule runs as at each mode, by the rule: nothing changes a rule once read, so every checkout whose
 * settings run one rule at one mode, in every runtime, gets one document, and what is worked out from it once (its
 * stable text and digest, `ruleSourceText`) serves every checkout's catalog. A copy per checkout made each catalog
 * build serialize every rule again: a session's first take of 190 worktrees held the daemon's thread for seconds.
 */
const runningDocuments = new WeakMap<object, Map<RuleMode, RuleDocument>>();

/** `rule` of a document of `kind` at `mode`; a rule belongs to one document, so its kind never varies. */
function runningDocument(kind: RuleDocument["kind"], rule: RuleDocument["rule"], mode: RuleMode): RuleDocument {
  let byMode = runningDocuments.get(rule);
  if (byMode === undefined) {
    byMode = new Map();
    runningDocuments.set(rule, byMode);
  }
  let document = byMode.get(mode);
  if (document === undefined) {
    document = { kind, rule: { ...rule, mode } } as RuleDocument;
    byMode.set(mode, document);
  }
  return document;
}

function personalRuleTitle(document: RuleDocument): string {
  const described = document.kind === "conversation" ? undefined : document.rule.description?.trim();
  const titled = document.kind === "rerail" ? undefined : document.rule.title?.trim();
  return titled || described || document.rule.id;
}

/** Merges active local personal packs into the catalog view used by `ConfigurationResolver`. */
function withActivePersonalPacks(ruleCatalog: RuleCatalog, personalPacks: readonly PersonalPackEntry[]): RuleCatalog {
  if (personalPacks.length === 0) return ruleCatalog;
  const documents = new Map(ruleCatalog.documents);
  const packs = new Map(ruleCatalog.packs);
  const packOf = new Map(ruleCatalog.packOf);
  const sources = new Map(ruleCatalog.sources);
  const notRun = new Map(ruleCatalog.notRun);
  for (const entry of personalPacks) {
    if (packs.has(entry.pack.id)) continue;
    packs.set(entry.pack.id, entry.pack);
    for (const [id, doc] of entry.documents) {
      if (documents.has(id)) continue;
      documents.set(id, doc);
      packOf.set(id, entry.pack.id);
      if (entry.sources.has(id)) sources.set(id, entry.sources.get(id));
      if (entry.notRun.has(id)) notRun.set(id, entry.notRun.get(id)!);
    }
  }
  return { ...ruleCatalog, documents, packs, packOf, sources, notRun };
}

/** Resolves effective rules at any path from rows read once. */
class ConfigurationResolver {
  readonly unavailable: readonly UnavailableReference[];
  readonly shadowedPersonal: readonly ShadowedPersonalRule[];
  readonly #ruleCatalog: RuleCatalog;
  readonly #personalPackRuleConfigs: ReadonlyMap<string, ReadonlyMap<string, RuleConfig>>;
  readonly #attachments: readonly AttachmentRow[];
  readonly #owners: readonly Owner[];
  readonly #settingsByOwner: ReadonlyMap<string, readonly ReadSetting[]>;
  /** Why the options a setting gives a rule over the whole repository do not read, by the rule's id (`unreadRuleOptions`). */
  readonly #unreadOptions: ReadonlyMap<string, string>;
  readonly #library = new Map<string, LibraryRule>();
  /** Library ids that exist at all (readable or not); a non-worktree By Rerail rule with one of these ids is shadowed. */
  readonly #libraryIds: ReadonlySet<string>;
  /** Rule ids in this checkout's own `.rerail/rules/` pack (`WORKTREE_PACK_ID`), which win over library rules while the pack is on. */
  readonly #worktreeRuleIds: ReadonlySet<string>;
  readonly #bundledRules = new Map<string, { document: RuleDocument; fields: Pick<Presence, "revision" | "payloadHash"> }>();
  /** The ids of the rules a checkout holds itself (`#checkoutHeld`), read at the first rule asked for. */
  #checkoutHeldIds: ReadonlySet<string> | undefined;

  constructor(ruleCatalog: RuleCatalog, rows: ConfigurationRows, owners: readonly Owner[]) {
    const effectiveCatalog = withActivePersonalPacks(ruleCatalog, rows.personalPacks);
    this.#ruleCatalog = effectiveCatalog;
    this.#personalPackRuleConfigs = new Map(
      rows.personalPacks.flatMap(entry => (entry.ruleConfigs === undefined ? [] : [[entry.pack.id, entry.ruleConfigs] as const])),
    );
    this.#owners = owners;
    // Deepest attachment first, so a rule present through two folders reports the deepest one.
    this.#attachments = [...rows.attachments].sort((left, right) => right.folder.length - left.folder.length);
    this.#settingsByOwner = settingsByOwner(rows.settings);
    this.#unreadOptions = unreadRuleOptions(rows.settings);
    this.#worktreeRuleIds = worktreeRuleIds(effectiveCatalog);
    this.#libraryIds = new Set(rows.library.map(row => row.ruleId));
    for (const row of rows.library) {
      if (row.rule !== undefined) this.#library.set(row.ruleId, runningLibraryRule(row.rule));
    }
    this.unavailable = rows.attachments.flatMap((row): UnavailableReference[] => {
      const reference = { sourceKind: row.sourceKind, sourceId: row.sourceId, folder: row.folder };
      if (row.sourceKind === "pack") {
        const pack = effectiveCatalog.packs.get(row.sourceId);
        if (pack === undefined) return [{ ...reference, reason: "missing" }];
        if (isWorktreePack(pack)) return [];
        // A pack rule a library rule shadows is reported by its own id, at the pack's folder.
        return pack.rules
          .filter(rule => this.#libraryIds.has(rule.id))
          .map(rule => ({ sourceKind: "rerail_rule", sourceId: rule.id, folder: row.folder, reason: "conflicts-with-library" }));
      }
      if (row.sourceKind === "library_rule") {
        if (this.#library.has(row.sourceId) || (this.#worktreeRuleIds.has(row.sourceId) && this.#worktreePackOn(row.folder))) return [];
        return [{ ...reference, reason: rows.library.some(entry => entry.ruleId === row.sourceId && entry.beingRead) ? "being-read" : "missing" }];
      }
      if (this.#libraryIds.has(row.sourceId)) return [{ ...reference, reason: "conflicts-with-library" }];
      return effectiveCatalog.documents.has(row.sourceId) ? [] : [{ ...reference, reason: "missing" }];
    });
    const shadowed: ShadowedPersonalRule[] = [];
    for (const { entry, folders } of rows.personalRules.values()) {
      if (!this.#worktreeRuleIds.has(entry.ruleId)) continue;
      const shadowedFolders = folders.filter(folder => this.#worktreePackOn(folder));
      if (shadowedFolders.length === 0) continue;
      shadowed.push({
        ruleId: entry.ruleId,
        title: personalRuleTitle(entry.document),
        kind: entry.document.kind,
        fileName: entry.fileName,
        filePath: entry.filePath,
        folders: shadowedFolders,
        shadowedBy: "worktree",
      });
    }
    this.shadowedPersonal = shadowed.sort((a, b) => compareDeterministicStrings(a.ruleId, b.ruleId));
  }

  /** Every rule present at `path` (relative to the repository root), with its effective `on` and `mode`. */
  at(path: string, kind: RuleKind): EffectiveRule[] {
    return [...this.#presences(path).values()]
      .filter(presence => ruleKindOf(presence.document) === kind)
      .map(presence => this.#effective(presence, path))
      .sort((left, right) => compareDeterministicStrings(left.document.rule.id, right.document.rule.id));
  }

  /**
   * A By Rerail rule, or a rule of a pack, as it runs: one the checkout holds itself (`#checkoutHeld`) on no secret-like
   * file (`outsideSecretPaths`), as any edit in the checkout can write it.
   */
  #bundled(id: string): { document: RuleDocument; fields: Pick<Presence, "revision" | "payloadHash"> } | undefined {
    const document = this.#ruleCatalog.documents.get(id);
    if (document === undefined || (this.#libraryIds.has(id) && !this.#worktreeRuleIds.has(id))) return undefined;
    let bundled = this.#bundledRules.get(id);
    if (bundled === undefined) {
      bundled = { document: this.#checkoutHeld().has(id) ? outsideSecretPaths(document) : document, fields: bundledPresenceFields(document) };
      this.#bundledRules.set(id, bundled);
    }
    return bundled;
  }

  /** Whether the checkout's own `.rerail/rules/` pack (`WORKTREE_PACK_ID`) is turned on at `path` (default `true`). */
  #worktreePackOn(path: string): boolean {
    for (const owner of this.#owners) {
      for (const setting of this.#settingsByOwner.get(`${owner.kind}\0${owner.id}`) ?? []) {
        if (setting.targetKind !== "pack" || setting.targetId !== WORKTREE_PACK_ID) continue;
        if (setting.on === null || !folderContains(setting.folder, path)) continue;
        return setting.on;
      }
    }
    return true;
  }

  /** The ids of the rules of the checkout's own pack (`.rerail/rules/`) and of the packs its `.rerail/packs.json` lists. */
  #checkoutHeld(): ReadonlySet<string> {
    this.#checkoutHeldIds ??= new Set([...this.#ruleCatalog.packs.values()]
      .filter(pack => isWorktreePack(pack) || pack.checkoutFolders !== undefined)
      .flatMap(pack => pack.rules.map(rule => rule.id)));
    return this.#checkoutHeldIds;
  }

  #presences(path: string): Map<string, Presence> {
    const present = new Map<string, Presence>();
    const candidates = this.#attachments.filter(row => folderContains(row.folder, path));
    const addPack = (row: AttachmentRow): void => {
      for (const packRule of this.#ruleCatalog.packs.get(row.sourceId)?.rules ?? []) {
        const bundled = this.#bundled(packRule.id);
        if (bundled === undefined || present.has(packRule.id)) continue;
        present.set(packRule.id, {
          document: bundled.document,
          source: { kind: "pack", id: row.sourceId, packId: row.sourceId },
          folder: row.folder,
          packRule,
          ...bundled.fields,
        });
      }
    };
    const isWorktreeAttachment = (row: AttachmentRow): boolean =>
      row.sourceKind === "pack" && isWorktreePack(this.#ruleCatalog.packs.get(row.sourceId));
    const worktreeOn = this.#worktreePackOn(path);
    if (worktreeOn) {
      for (const row of candidates.filter(isWorktreeAttachment)) addPack(row);
    }
    for (const row of candidates.filter(candidate => candidate.sourceKind === "library_rule")) {
      const rule = this.#library.get(row.sourceId);
      if (rule === undefined || present.has(row.sourceId)) continue;
      present.set(row.sourceId, {
        document: rule.document,
        source: { kind: "library_rule", id: row.sourceId, packId: null },
        folder: row.folder,
        packRule: null,
        revision: rule.revision,
        payloadHash: rule.payloadHash,
      });
    }
    for (const row of candidates.filter(candidate => candidate.sourceKind === "pack")) {
      if (worktreeOn && isWorktreeAttachment(row)) continue;
      addPack(row);
    }
    for (const row of candidates.filter(candidate => candidate.sourceKind === "rerail_rule")) {
      const bundled = this.#bundled(row.sourceId);
      if (bundled === undefined || present.has(row.sourceId)) continue;
      present.set(row.sourceId, {
        document: bundled.document,
        source: { kind: "rerail_rule", id: row.sourceId, packId: null },
        folder: row.folder,
        packRule: null,
        ...bundled.fields,
      });
    }
    return present;
  }

  #decide<T>(id: string, packId: string | null, path: string, field: (setting: SettingRow) => T | null): { value: T; decider: Decider } | undefined {
    for (const owner of this.#owners) {
      for (const setting of this.#settingsByOwner.get(`${owner.kind}\0${owner.id}`) ?? []) {
        const targets = setting.targetKind === "rule" ? setting.targetId === id : packId !== null && setting.targetId === packId;
        const value = field(setting);
        if (!targets || value === null || !folderContains(setting.folder, path)) continue;
        return { value, decider: deciderOf(owner, setting) };
      }
    }
    return undefined;
  }

  /** `#decide` for a present rule: its id, and its pack's. */
  #decideFor<T>(presence: Presence, path: string, field: (setting: SettingRow) => T | null): { value: T; decider: Decider } | undefined {
    return this.#decide(presence.document.rule.id, presence.source.packId, path, field);
  }

  rrMode(policy: RrPolicySource, path: string, packId: string | null): RuleMode | null {
    if (this.#decide(policy.id, packId, path, setting => setting.on)?.value === false) return null;
    return this.#decide(policy.id, packId, path, setting => setting.mode)?.value ?? policy.mode;
  }

  /**
   * The option values settings give a code rule by Rerail, per option: the nearest owner's setting for the rule over
   * the whole repository (folder `""`) that sets the option. A library rule takes none. A rule written in `.rerail`
   * takes those its rules read (`configureBundledCodeRule` checks the names).
   */
  #config(presence: Presence): { config: RuleConfig | null; deciders: Record<string, Decider> } {
    if (presence.document.kind === "conversation" || presence.source.kind === "library_rule") return { config: null, deciders: {} };
    const fromSettings = this.#ruleConfig(presence.document.rule.id);
    const packConfig = presence.source.packId === null ? undefined : this.#personalPackRuleConfigs.get(presence.source.packId)?.get(presence.document.rule.id);
    if (packConfig === undefined) return fromSettings;
    const merged: Record<string, CodeRuleDslValue> = { ...(fromSettings.config ?? {}) };
    const deciders: Record<string, Decider> = { ...fromSettings.deciders };
    for (const [name, value] of Object.entries(packConfig)) {
      if (Object.hasOwn(merged, name)) continue;
      merged[name] = value;
      deciders[name] = { by: "pack-start", packId: presence.source.packId! };
    }
    return { config: Object.keys(merged).length === 0 ? null : merged, deciders };
  }

  /**
   * Why options a setting gives `presence`'s rule do not read, where options apply to it (`#config`); undefined when they
   * read. Which options such a setting held is lost, so the rule runs nowhere rather than with some of them.
   */
  #unreadOptionsOf(presence: Presence): string | undefined {
    if (presence.document.kind === "conversation" || presence.source.kind === "library_rule") return undefined;
    return this.#unreadOptions.get(presence.document.rule.id);
  }

  /** The option values the settings of each owner, nearest first, give rule `id` over the whole repository. */
  #ruleConfig(id: string): { config: RuleConfig | null; deciders: Record<string, Decider> } {
    const config: Record<string, CodeRuleDslValue> = {};
    const deciders: Record<string, Decider> = {};
    const configures = (setting: ReadSetting): setting is ReadSetting & { config: RuleConfig } =>
      setting.targetKind === "rule" && setting.targetId === id && setting.folder === "" && setting.config !== null;
    for (const owner of this.#owners) {
      for (const setting of (this.#settingsByOwner.get(`${owner.kind}\0${owner.id}`) ?? []).filter(configures)) {
        for (const [name, value] of Object.entries(setting.config)) {
          if (Object.hasOwn(config, name)) continue;
          config[name] = value;
          deciders[name] = deciderOf(owner, setting);
        }
      }
    }
    return { config: Object.keys(config).length === 0 ? null : config, deciders };
  }

  #effective(presence: Presence, path: string): EffectiveRule {
    const start = packStart(presence);
    const on = this.#decideFor<boolean>(presence, path, setting => setting.on)
      ?? (start === undefined ? { value: true, decider: { by: "rule-default" } as Decider } : { value: start.rule.on, decider: start.decider });
    const mode = this.#mode(presence, path, start);
    const suppressions = this.#suppressions(presence, path, start);
    const { rule, config, deciders, configError } = this.#configured(presence);
    return {
      document: runningDocument(presence.document.kind, rule, mode.value),
      source: presence.source,
      attachmentFolder: presence.folder,
      on: on.value,
      mode: mode.value,
      suppressions: suppressions.value,
      config,
      configError,
      // A rule created by you under a pack rule's id shadows it: its document is its own, not the pack's.
      notRun: presence.source.kind === "library_rule" ? null : this.#ruleCatalog.notRun.get(presence.document.rule.id) ?? null,
      decidedBy: { on: on.decider, mode: mode.decider, suppressions: suppressions.decider, config: deciders },
      revision: presence.revision,
      payloadHash: presence.payloadHash,
    };
  }

  /** The rule's mode at `path`: a setting's, else its pack's start, else the rule's own. */
  #mode(presence: Presence, path: string, start: PackStart | undefined): Decided<RuleMode> {
    return this.#decideFor<RuleMode>(presence, path, setting => setting.mode)
      ?? (start === undefined ? { value: presence.document.rule.mode, decider: { by: "rule-default" } } : { value: start.rule.mode, decider: start.decider });
  }

  /** Whether the rule honours suppression comments at `path`: a setting's answer, else its pack's, else it honours them. */
  #suppressions(presence: Presence, path: string, start: PackStart | undefined): Decided<RuleSuppressions> {
    const packId = presence.source.packId;
    const pack = packId === null ? undefined : this.#ruleCatalog.packs.get(packId);
    return this.#decideFor<RuleSuppressions>(presence, path, setting => setting.suppressions)
      ?? (start === undefined || pack === undefined
        ? { value: "honour", decider: { by: "rule-default" } }
        : { value: pack.honourSuppressionComments ? "honour" : "ignore", decider: start.decider });
  }

  /** The rule as its settings' options configure it, those options and who set each, and why they do not apply when they do not. */
  #configured(presence: Presence): { rule: RuleDocument["rule"]; config: RuleConfig | null; deciders: Record<string, Decider>; configError: string | null } {
    const unread = this.#unreadOptionsOf(presence);
    if (unread !== undefined) return { rule: presence.document.rule, config: null, deciders: {}, configError: unreadOptionsError(unread) };
    const { config, deciders } = this.#config(presence);
    const configured = config === null ? undefined : configureBundledCodeRule(this.#ruleCatalog, presence.document.rule.id, config);
    if (configured === undefined) return { rule: presence.document.rule, config, deciders, configError: null };
    return configured.ok ? { rule: configured.rule, config, deciders, configError: null } : { rule: presence.document.rule, config, deciders, configError: configured.reason };
  }
}

/** `settings` by owner (`<kind>\0<id>`), each owner's in the order `compareSettings` gives. */
function settingsByOwner(settings: readonly ReadSetting[]): Map<string, ReadSetting[]> {
  const byOwner = new Map<string, ReadSetting[]>();
  for (const setting of settings) {
    const key = `${setting.ownerKind}\0${setting.ownerId}`;
    byOwner.set(key, [...(byOwner.get(key) ?? []), setting]);
  }
  for (const list of byOwner.values()) list.sort(compareSettings);
  return byOwner;
}

/** Why options do not read, by the id of the rule a setting gives them over the whole repository, where `#ruleConfig` reads them. */
function unreadRuleOptions(settings: readonly ReadSetting[]): Map<string, string> {
  const unread = new Map<string, string>();
  for (const setting of settings) {
    if (setting.unread !== null && setting.targetKind === "rule" && setting.folder === "") unread.set(setting.targetId, setting.unread);
  }
  return unread;
}

/** A value of a rule's configuration and who decided it. */
interface Decided<T> {
  readonly value: T;
  readonly decider: Decider;
}

/** The on and mode a pack starts one of its rules at, and the pack as their decider. */
interface PackStart {
  readonly rule: RulePackRule;
  readonly decider: Decider;
}

function packStart(presence: Presence): PackStart | undefined {
  const { packRule } = presence;
  const packId = presence.source.packId;
  return packRule === null || packId === null ? undefined : { rule: packRule, decider: { by: "pack-start", packId } };
}

function deciderOf(owner: Owner, setting: SettingRow): Decider {
  return owner.kind === "checkout"
    ? { by: "checkout", checkoutPath: owner.id, folder: setting.folder, target: setting.targetKind }
    : { by: "repository", folder: setting.folder, target: setting.targetKind };
}

function ownersOf(repositoryKey: RepositoryKey, checkoutPaths: readonly string[]): Owner[] {
  return [...checkoutPaths.map((id): Owner => ({ kind: "checkout", id })), { kind: "repository", id: repositoryKey }];
}

export function resolveRrModes(db: RerailDatabase, catalog: RuleCatalog, checkout: CheckoutContext, parents: readonly string[], fromRef = false) {
  const effectiveCatalog = catalogWithPersonal(db, catalog);
  const paths = [checkout.checkoutPath, ...parents];
  const rows = readRows(db, effectiveCatalog, checkout.repositoryKey, paths);
  const resolver = new ConfigurationResolver(effectiveCatalog, rows, ownersOf(checkout.repositoryKey, paths));
  const folders = ["", ...new Set(rows.settings.map(setting => setting.folder))];
  const at = (policy: RrPolicySource, path: string): RuleMode | null => resolver.rrMode(policy, normalizeFolder(path), fromRef ? null : WORKTREE_PACK_ID);
  return { at, enabled: (policy: RrPolicySource) => folders.some(folder => at(policy, folder) !== null) };
}

/**
 * The effective configuration for one checkout. `rulesFor` and `conversationRules` list every present rule, off ones
 * included (`on: false`); both are empty unless the checkout is started and its repository set up. Every row is read
 * here, once; lookups never query. The signature covers the configuration and the start state.
 */
export function loadCheckoutRuleSet(
  db: RerailDatabase,
  ruleCatalog: RuleCatalog,
  checkout: CheckoutContext,
  status: RepositoryStatus,
  parentCheckoutPaths: readonly string[],
): CheckoutRuleSet {
  const effectiveCatalog = catalogWithPersonal(db, ruleCatalog);
  const ownerCheckoutPaths = [checkout.checkoutPath, ...parentCheckoutPaths];
  const rows = readRows(db, effectiveCatalog, checkout.repositoryKey, ownerCheckoutPaths);
  const signature = `${signatureOf(effectiveCatalog.digest, ownerCheckoutPaths, rows)}:${status.started ? "started" : "stopped"}:${status.setUp ? "set-up" : "not-set-up"}`;
  const active = status.started && status.setUp;
  const resolver = new ConfigurationResolver(effectiveCatalog, rows, ownersOf(checkout.repositoryKey, ownerCheckoutPaths));
  const codeRules = new Map<string, readonly EffectiveRule[]>();
  const conversationRules = new Map<string, readonly EffectiveRule[]>();
  const memoised = (cache: Map<string, readonly EffectiveRule[]>, path: string, kind: RuleKind): readonly EffectiveRule[] => {
    if (!active) return [];
    let rules = cache.get(path);
    if (rules === undefined) {
      rules = Object.freeze(resolver.at(path, kind));
      cache.set(path, rules);
    }
    return rules;
  };
  return {
    checkout,
    status,
    signature,
    rulesFor: relativePath => memoised(codeRules, normalizeFolder(relativePath), "code"),
    conversationRules: startFolder => memoised(conversationRules, normalizeFolder(startFolder), "conversation"),
    unavailable: active ? resolver.unavailable : [],
  };
}

export interface RepositoryRulesView {
  /** Each present rule at its attachment folder, both kinds, with the source of `on` and `mode`. */
  readonly rules: readonly EffectiveRule[];
  readonly unavailable: readonly UnavailableReference[];
  /** Personal rules targeting this repository that are currently shadowed by a team rule in `.rerail/rules/`. */
  readonly shadowedPersonal: readonly ShadowedPersonalRule[];
}

/**
 * The dashboard view of a repository's rules: every rule at the folder of the attachment that makes it present,
 * resolved for the given checkout (and its parents) or, without one, for the repository alone.
 */
export function listRepositoryRules(
  db: RerailDatabase,
  ruleCatalog: RuleCatalog,
  repositoryKey: RepositoryKey,
  options: { readonly checkoutPath?: string; readonly parentCheckoutPaths?: readonly string[] } = {},
): RepositoryRulesView {
  const effectiveCatalog = catalogWithPersonal(db, ruleCatalog);
  const checkoutPaths = options.checkoutPath === undefined ? [] : [options.checkoutPath, ...(options.parentCheckoutPaths ?? [])];
  const rows = readRows(db, effectiveCatalog, repositoryKey, checkoutPaths);
  const resolver = new ConfigurationResolver(effectiveCatalog, rows, ownersOf(repositoryKey, checkoutPaths));
  const folders = [...new Set(rows.attachments.map(row => row.folder))].sort(compareDeterministicStrings);
  const rules = folders.flatMap(folder => (["code", "conversation"] as const)
    .flatMap(kind => resolver.at(folder, kind))
    .filter(rule => rule.attachmentFolder === folder));
  return { rules, unavailable: resolver.unavailable, shadowedPersonal: resolver.shadowedPersonal };
}
