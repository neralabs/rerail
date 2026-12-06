import { dirname, join, resolve } from "node:path";
import { and, asc, eq } from "drizzle-orm";
import { z } from "zod";
import { parseRuleDocument } from "./rule-documents.js";
import { validateCodeRule } from "../rules.js";
import { codeRuleValueSchema } from "../code-rule/code-rule-schema.js";
import {
  repositories,
  RULE_KINDS,
  ruleAttachments,
  ruleSettings,
} from "../storage/schema.js";
import type { RerailDatabase } from "../storage/database.js";
import { normalizeFolder, RULE_SETTING_ORIGINS, RULE_SETTING_TARGET_KINDS, RULE_SOURCE_KINDS, RULE_SUPPRESSIONS, type RuleCatalog } from "./repository-model.js";
import { aliasesAfter, readableRepositoryRows } from "./repository-registry.js";
import { readSettings } from "./rule-configuration.js";
import { listLibraryRules, quarantinedLibraryRules, validateLibraryDocument, writeLibraryRule } from "./rule-library.js";
import { stderrRowLog } from "./rule-quarantine.js";
import { RULE_MODES } from "./rule-mode.js";
import type { RuleDocument } from "./rule-store.js";
import { createdRulesDirectory, readCreatedRerailRule, storedRerailRuleOf, storedRerailRuleSchema } from "./rerail-rules/created-rerail-rule.js";
import { clearSetupReview } from "./setup-review.js";

export const RULES_DUMP_FILE = "rules.json";

/** The dump sits beside the database it describes: `<home>/rules.json`. */
export function defaultRulesDumpPath(databasePath: string): string {
  return join(dirname(resolve(databasePath)), RULES_DUMP_FILE);
}

/**
 * Compile every code rule of a dump in the engine before anything is written, so an import is all or nothing:
 * the error lists each rule the engine rejects, by dump index and id. A rule whose language is not supported yet
 * imports, inactive.
 */
function assertDumpCompiles(path: string, documents: readonly RuleDocument[]): void {
  const problems: string[] = [];
  for (const [index, document] of documents.entries()) {
    if (document.kind !== "code") continue;
    const validation = validateCodeRule(document.rule);
    if (!validation.ok) problems.push(`  rules[${index}] (${document.rule.id}): ${validation.reason}`);
  }
  if (problems.length > 0) {
    throw new Error(`${path}: nothing imported; ${problems.length} code rule(s) do not compile:\n${problems.join("\n")}`);
  }
}

/** The machine rules dump: the library and each repository's configuration. */
export const RULES_DUMP_VERSION = 1 as const;

const libraryEntrySchema = z.object({
  kind: z.enum(RULE_KINDS),
  /**
   * `rerail` for a code rule written in `.rerail`, whose `rule` is what the library stores of it: its id, its file's
   * text and the files it includes from beside it (`created-rerail-rule.ts`). A Rerail that predates it refuses the dump.
   */
  written: z.literal("rerail").optional(),
  rule: z.unknown(),
  revision: z.number().int().positive(),
  copiedFromRuleId: z.string().nullable(),
  createdAt: z.number().int(),
  updatedAt: z.number().int(),
  /**
   * Set where a coding agent wrote the rule as it is now, which then runs on no secret-like file; a dump without it, as
   * a Rerail that predates it writes, holds only rules a person wrote.
   */
  changedByAgent: z.literal(true).optional(),
}).strict();

const repositoryEntrySchema = z.object({
  repositoryKey: z.string().min(1),
  displayName: z.string(),
  aliases: z.array(z.string()),
  configuredAt: z.number().int().nullable(),
  attachments: z.array(z.object({
    folder: z.string(),
    sourceKind: z.enum(RULE_SOURCE_KINDS),
    sourceId: z.string().min(1),
  }).strict()),
  // `suppressions`, `config` and `origin` are written only when set, so a dump without them reads in builds that predate
  // them. `origin` keeps a setting the lint config gave as the lint config's, for `rerail packs calibrate`.
  settings: z.array(z.object({
    folder: z.string(),
    targetKind: z.enum(RULE_SETTING_TARGET_KINDS),
    targetId: z.string().min(1),
    on: z.boolean().nullable(),
    mode: z.enum(RULE_MODES).nullable(),
    suppressions: z.enum(RULE_SUPPRESSIONS).nullable().optional(),
    config: z.record(z.string(), codeRuleValueSchema).nullable().optional(),
    origin: z.enum(RULE_SETTING_ORIGINS).nullable().optional(),
  }).strict()
    .refine(
      setting => setting.on !== null || setting.mode !== null || (setting.suppressions ?? null) !== null || (setting.config ?? null) !== null,
      "a setting sets on, mode, suppressions or config",
    )
    .refine(
      setting => (setting.config ?? null) === null || (setting.targetKind === "rule" && setting.folder === ""),
      "config is set for one rule over the whole repository (folder \"\")",
    )),
}).strict();

const rulesDumpSchema = z.object({
  version: z.literal(RULES_DUMP_VERSION),
  exportedAt: z.string(),
  library: z.array(libraryEntrySchema),
  repositories: z.array(repositoryEntrySchema),
}).strict();

export type RulesDump = z.infer<typeof rulesDumpSchema>;

export interface RulesDumpImportOptions {
  readonly now?: number;
}

export interface RulesDumpImportReport {
  readonly library: number;
  readonly repositories: number;
  /**
   * What the dump puts on `block`, each once in dump order: library rules by id, and repository settings by their
   * target (`<rule id>`, or `pack <pack id>`). Block steers until block enforcement lands, so the importer says so.
   */
  readonly onBlock: readonly string[];
}

/**
 * Export the library and every repository's configuration; checkout settings and start state stay on this machine. A
 * setting that sets neither `on` nor `mode` (only fields a later Rerail stored) is left out: every setting of a dump
 * sets one of them, and the import refuses one that does not.
 */
export function exportRulesDump(db: RerailDatabase, now = new Date()): RulesDump {
  const quarantined = quarantinedLibraryRules(db);
  if (quarantined.length > 0) throw new Error(`cannot export ${quarantined.length} quarantined library rule(s)`);
  const library = listLibraryRules(db).map(rule => ({
    ...rule.document.kind === "rerail"
      ? { kind: "code" as const, written: "rerail" as const, rule: storedRerailRuleOf(rule.document.rule) as unknown }
      : { kind: rule.document.kind, rule: rule.document.rule as unknown },
    revision: rule.revision,
    copiedFromRuleId: rule.copiedFromRuleId,
    createdAt: rule.createdAt,
    updatedAt: rule.updatedAt,
    ...(rule.changedByAgent ? { changedByAgent: true as const } : {}),
  }));
  const attachments = db.select().from(ruleAttachments)
    .orderBy(asc(ruleAttachments.repositoryKey), asc(ruleAttachments.folder), asc(ruleAttachments.sourceKind), asc(ruleAttachments.sourceId)).all();
  const settings = readSettings(db, {
    where: eq(ruleSettings.ownerKind, "repository"),
    order: [asc(ruleSettings.ownerId), asc(ruleSettings.folder), asc(ruleSettings.targetKind), asc(ruleSettings.targetId)],
    named: stderrRowLog(db),
  });
  // A dump without a setting's options would import as a setting without them; each one is named on the error output.
  const unread = settings.filter(setting => setting.unread !== null).length;
  if (unread > 0) throw new Error(`cannot export ${unread} rule setting(s) whose stored options are no JSON object`);
  const repositoryRows = readableRepositoryRows(db);
  return {
    version: RULES_DUMP_VERSION,
    exportedAt: now.toISOString(),
    library,
    repositories: repositoryRows.map(row => ({
      repositoryKey: row.repositoryKey,
      displayName: row.displayName,
      aliases: row.aliases,
      configuredAt: row.configuredAt,
      attachments: attachments.filter(attachment => attachment.repositoryKey === row.repositoryKey)
        .map(({ folder, sourceKind, sourceId }) => ({ folder, sourceKind, sourceId })),
      settings: settings.filter(setting => setting.ownerId === row.repositoryKey
        && (setting.on !== null || setting.mode !== null || setting.suppressions !== null || setting.config !== null))
        .map(({ folder, targetKind, targetId, on, mode, suppressions, config, origin }) => ({
          folder, targetKind, targetId, on, mode,
          ...(suppressions === null ? {} : { suppressions }),
          ...(config === null ? {} : { config }),
          ...(origin === null ? {} : { origin }),
        })),
    })),
  };
}

/**
 * The rule document of the dump's library entry `entry`, at `index`: a JSON rule, or a `.rerail` rule read by the
 * engine from its files written out beside `db`'s file. Throws where it is not one.
 */
function dumpDocument(db: RerailDatabase, entry: z.infer<typeof libraryEntrySchema>, index: number): RuleDocument {
  const label = `rules dump library[${index}]`;
  if (entry.written === "rerail") return dumpRerailDocument(db, entry, label);
  const document = parseRuleDocument(entry.rule, label);
  if (document.kind !== entry.kind) throw new Error(`${label} body does not match kind ${entry.kind}`);
  if (document.kind === "conversation") validateLibraryDocument(document.rule, document.kind);
  return document;
}

/** The `.rerail` rule of the dump's library entry `entry` (`label`), read by the engine; throws where it is not one. */
function dumpRerailDocument(db: RerailDatabase, entry: z.infer<typeof libraryEntrySchema>, label: string): RuleDocument {
  const stored = storedRerailRuleSchema.safeParse(entry.rule);
  if (entry.kind !== "code" || !stored.success) throw new Error(`${label} is no code rule written in .rerail as Rerail stores one`);
  const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), stored.data);
  if (!read.ok) throw new Error(`${label} (${stored.data.id}): ${read.reason}`);
  return { kind: "rerail", rule: read.rule };
}

/**
 * Import a rules dump, all or nothing: every code rule must compile first. Library rules are upserted, including one
 * that takes a By Rerail rule's id (the library rule wins). Each listed repository's attachments and repository settings
 * are replaced and its set-up time kept, while this machine's start state is left alone; a repository this machine
 * knows under another key or an alias receives them, and keeps every key as an alias, unless its stored aliases hold
 * no JSON array (a damaged file or a hand edit): the import leaves that text as it is, so the dump's keys are not
 * stored for it.
 */
export function importRulesDump(db: RerailDatabase, ruleCatalog: RuleCatalog, value: unknown, options: RulesDumpImportOptions = {}): RulesDumpImportReport {
  const now = options.now ?? Date.now();
  const version = typeof value === "object" && value !== null ? (value as { version?: unknown }).version : undefined;
  if (version !== RULES_DUMP_VERSION) {
    throw new Error(`a v${String(version)} rules dump can't be imported; export it again with this Rerail (v${RULES_DUMP_VERSION})`);
  }
  const dump = rulesDumpSchema.parse(value);
  const documents = dump.library.map((entry, index) => ({ document: dumpDocument(db, entry, index), entry }));
  assertDumpCompiles("rules dump", documents.map(({ document }) => document));
  db.transaction(tx => {
    for (const { document, entry } of documents) {
      writeLibraryRule(tx, ruleCatalog, document, {
        revision: entry.revision,
        copiedFromRuleId: entry.copiedFromRuleId,
        createdAt: entry.createdAt,
        now: entry.updatedAt,
        shadowBundled: true,
        changedByAgent: entry.changedByAgent === true,
      });
    }
    const copiedFrom = new Map(documents.flatMap(({ document, entry }) => (entry.copiedFromRuleId === null ? [] : [[document.rule.id, entry.copiedFromRuleId] as const])));
    importRepositories(tx, db, dump.repositories, copiedFrom, now);
  }, { behavior: "immediate" });
  const onBlock = new Set([
    ...documents.filter(({ document }) => document.rule.mode === "block").map(({ document }) => document.rule.id),
    ...dump.repositories.flatMap(repository => repository.settings.filter(setting => setting.mode === "block")
      .map(setting => (setting.targetKind === "pack" ? `pack ${setting.targetId}` : setting.targetId))),
  ]);
  return { library: documents.length, repositories: dump.repositories.length, onBlock: [...onBlock] };
}

type DumpRepository = RulesDump["repositories"][number];
type RepositoryWriter = Pick<RerailDatabase, "insert" | "delete">;

/**
 * The dump's repositories, each into the one this machine knows under its key or an alias, else a new one. The rows are
 * read as the export reads them, through `db`, whose file the line naming a damaged row names; `tx` runs on its connection.
 */
function importRepositories(
  tx: RepositoryWriter, db: RerailDatabase, entries: readonly DumpRepository[], copiedFrom: ReadonlyMap<string, string>, now: number,
): void {
  const known = readableRepositoryRows(db);
  for (const repository of entries) importRepository(tx, known, repository, copiedFrom, now);
}

/**
 * One repository of a dump: its row written, its attachments and repository settings replaced. Where the dump adds a
 * copy (`copiedFrom`, copy to original) and sets no `on` for its original at that folder, the original is switched off
 * there, as making the copy does: a dump from before rule approval was removed holds no such setting for a copy that
 * still waited for its first approval.
 */
function importRepository(
  tx: RepositoryWriter, known: ReturnType<typeof readableRepositoryRows>, repository: DumpRepository, copiedFrom: ReadonlyMap<string, string>, now: number,
): void {
  // A repository this machine knows under another key, or under one of its aliases, takes the dump's configuration.
  const names = [repository.repositoryKey, ...repository.aliases];
  const existing = known.find(row => names.includes(row.repositoryKey) || row.aliases.some(alias => names.includes(alias)));
  const key = existing?.repositoryKey ?? repository.repositoryKey;
  // Undefined where its stored aliases hold no array: the import then leaves that text as it is.
  const aliases = aliasesAfter([existing], names, key);
  const displayName = existing === undefined || existing.repositoryKey === repository.repositoryKey ? repository.displayName : existing.displayName;
  tx.insert(repositories).values({
    repositoryKey: key,
    displayName,
    aliases,
    configuredAt: repository.configuredAt,
    createdAt: now,
    updatedAt: now,
  }).onConflictDoUpdate({
    target: repositories.repositoryKey,
    set: { displayName, aliases, configuredAt: repository.configuredAt, updatedAt: now },
  }).run();
  tx.delete(ruleAttachments).where(eq(ruleAttachments.repositoryKey, key)).run();
  // The dump's configuration is not the review's, so set-up no longer waits on one it offered.
  clearSetupReview(tx, key);
  tx.delete(ruleSettings).where(and(eq(ruleSettings.ownerKind, "repository"), eq(ruleSettings.ownerId, key))).run();
  for (const attachment of repository.attachments) {
    tx.insert(ruleAttachments).values({ repositoryKey: key, ...attachment, folder: normalizeFolder(attachment.folder), createdAt: now })
      .onConflictDoNothing().run();
  }
  for (const setting of repository.settings) {
    tx.insert(ruleSettings).values({ ownerKind: "repository", ownerId: key, ...setting, folder: normalizeFolder(setting.folder), updatedAt: now })
      .onConflictDoNothing().run();
  }
  for (const attachment of repository.attachments) {
    const original = attachment.sourceKind === "library_rule" ? copiedFrom.get(attachment.sourceId) : undefined;
    if (original === undefined) continue;
    const folder = normalizeFolder(attachment.folder);
    const set = repository.settings.find(setting => setting.targetKind === "rule" && setting.targetId === original && normalizeFolder(setting.folder) === folder);
    if (set?.on != null) continue;
    // A person's setting (no origin), so calibrating the repository's lint config never turns the original back on.
    tx.insert(ruleSettings).values({ ownerKind: "repository", ownerId: key, folder, targetKind: "rule", targetId: original, on: false, mode: null, origin: null, updatedAt: now })
      .onConflictDoUpdate({
        target: [ruleSettings.ownerKind, ruleSettings.ownerId, ruleSettings.folder, ruleSettings.targetKind, ruleSettings.targetId],
        set: { on: false, origin: null, updatedAt: now },
      }).run();
  }
}
