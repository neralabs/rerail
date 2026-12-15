import { lstatSync, readFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { and, asc, eq } from "drizzle-orm";
import { z } from "zod";
import { parseRuleDocument } from "./rule-documents.js";
import { validateCodeRule } from "../rules.js";
import { codeRuleValueSchema } from "../code-rule/code-rule-schema.js";
import {
  libraryRules,
  repositories,
  RULE_KINDS,
  ruleAttachments,
  ruleSettings,
} from "../storage/schema.js";
import type { RerailDatabase } from "../storage/database.js";
import { normalizeFolder, RULE_SETTING_ORIGINS, RULE_SETTING_TARGET_KINDS, RULE_SOURCE_KINDS, RULE_SUPPRESSIONS, type RuleCatalog } from "./repository-model.js";
import { aliasesAfter, readableRepositoryRows } from "./repository-registry.js";
import { readSettings } from "./rule-configuration.js";
import { libraryRuleDigest, listLibraryRules, quarantinedLibraryRules, validateLibraryDocument, writeLibraryRule } from "./rule-library.js";
import { stderrRowLog } from "./rule-quarantine.js";
import { RULE_MODES } from "./rule-mode.js";
import type { RuleDocument } from "./rule-store.js";
import { createdRulesDirectory, readCreatedRerailRule, storedRerailRuleOf, storedRerailRuleSchema } from "./rerail-rules/created-rerail-rule.js";
import { mainCheckoutsOnDisk, recordedRepositoryRules, recordRepositoryRules, writeRuleIntoCheckout } from "./repository-rules/recorded-rules.js";
import { parseJsonWithoutDuplicateKeys } from "../json-duplicate-keys.js";
import { personalRulesEnabled } from "../experimental-features.js";
import { replaceFileSync } from "../file-replace.js";
import { keepPrivate } from "../storage/private-files.js";
import { clearSetupReview } from "./setup-review.js";
import { compareDeterministicStrings } from "../stable-json.js";
import {
  PersonalConfigError,
  personalConfigPath,
  readPersonalConfig,
  resolvePersonalTargetFolders,
  RULE_LOCATIONS,
  updatePersonalConfig,
  withPersonalConfigLockSync,
  type PersonalRuleConfig,
} from "./personal-rules/personal-config.js";
import {
  clearPersonalCatalogCache,
  editablePersonalHelpers,
  findPersonalRuleFileName,
  helperConflict,
  loadPersonalCatalog,
  personalHomeForDatabase,
  personalRulesDirectory,
  writePersonalRuleFile,
} from "./personal-rules/personal-pack.js";

export const RULES_DUMP_FILE = "rules.json";

/** The dump sits beside the database it describes: `<home>/rules.json`. */
export function defaultRulesDumpPath(databasePath: string): string {
  return join(dirname(resolve(databasePath)), RULES_DUMP_FILE);
}

/**
 * Compile every code rule of a dump in the engine before anything is written, so an import is all or nothing:
 * the error lists each rule the engine rejects, by its place in the dump and id. A rule whose language is not supported
 * yet imports, inactive.
 */
function assertDumpCompiles(path: string, documents: ReadonlyArray<{ readonly label: string; readonly document: RuleDocument }>): void {
  const problems: string[] = [];
  for (const { label, document } of documents) {
    if (document.kind !== "code") continue;
    const validation = validateCodeRule(document.rule);
    if (!validation.ok) problems.push(`  ${label} (${document.rule.id}): ${validation.reason}`);
  }
  if (problems.length > 0) {
    throw new Error(`${path}: nothing imported; ${problems.length} code rule(s) do not compile:\n${problems.join("\n")}`);
  }
}

/** The machine rules dump: v1 holds library + repo config; v2 adds repositories' `.rerail/rules/` files. */
export const RULES_DUMP_VERSION = 1 as const;
export const RULES_DUMP_WITH_REPO_RULES_VERSION = 2 as const;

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

/**
 * One rule of a repository's own rules (`.rerail/rules/`) as Rerail recorded it from a checkout of the repository
 * (`recorded-rules.ts`): its file's name, directly in that folder, and its document.
 */
const repositoryRuleEntrySchema = z.object({
  ruleId: z.string().min(1),
  fileName: z.string().regex(/^[^/\\:\0]+\.(?:json|rerail)$/u, "a .json or .rerail file directly in .rerail/rules/"),
  document: z.discriminatedUnion("kind", [
    z.object({ kind: z.literal("json"), text: z.string() }).strict(),
    z.object({ kind: z.literal("rerail"), stored: storedRerailRuleSchema }).strict(),
  ]),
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
  /**
   * The repository's own rules, committed or not, written only where it has any; a Rerail that predates them refuses a
   * dump that holds them.
   */
  rules: z.array(repositoryRuleEntrySchema).optional(),
}).strict();

const personalDumpSchema = z.object({
  defaultLocation: z.enum(RULE_LOCATIONS).optional(),
  rules: z.record(z.string(), z.object({
    repositories: z.array(z.string()).optional(),
    folders: z.array(z.string()).optional(),
    repositoryFolders: z.record(z.string(), z.array(z.string())).optional(),
  }).strict()).optional(),
}).strict();

const rulesDumpSchema = z.object({
  version: z.union([z.literal(RULES_DUMP_VERSION), z.literal(RULES_DUMP_WITH_REPO_RULES_VERSION)]),
  exportedAt: z.string(),
  library: z.array(libraryEntrySchema),
  repositories: z.array(repositoryEntrySchema),
  personal: personalDumpSchema.optional(),
}).strict();

export type RulesDump = z.infer<typeof rulesDumpSchema>;

export interface RulesDumpImportOptions {
  readonly now?: number;
  /** When true, overwrite existing `.rerail/rules/` files whose content differs from the dump. */
  readonly replace?: boolean;
}

export interface RulesDumpImportReport {
  readonly library: number;
  readonly repositories: number;
  /**
   * What the dump puts on `block`, each once in dump order: library rules by id, and repository settings by their
   * target (`<rule id>`, or `pack <pack id>`). Block steers until block enforcement lands, so the importer says so.
   */
  readonly onBlock: readonly string[];
  /**
   * Where each of the repositories' own rules went: written into the `.rerail/rules/` of the repository's main checkout
   * on this machine (`written`, with the files written; none where the same files were there), preserved untouched where
   * the checkout already held different content and `--replace` was not passed (`keptExisting`), kept on this computer
   * and added to the repository where it has no checkout here (`onThisComputer`), or refused with why (`refused`).
   */
  readonly repositoryRules: {
    readonly written: ReadonlyArray<{ readonly repositoryKey: string; readonly ruleId: string; readonly files: readonly string[] }>;
    readonly keptExisting: ReadonlyArray<{ readonly repositoryKey: string; readonly ruleId: string; readonly files: readonly string[] }>;
    readonly onThisComputer: ReadonlyArray<{ readonly repositoryKey: string; readonly ruleId: string }>;
    readonly refused: ReadonlyArray<{ readonly repositoryKey: string; readonly ruleId: string; readonly reason: string }>;
  };
}

/**
 * Export the library, every repository's configuration and the rules recorded from its checkouts' `.rerail/rules/`
 * (`recorded-rules.ts`; `recordEveryRepositoryRules` records them as they are now first); checkout settings and start
 * state stay on this machine. A setting that sets neither `on` nor `mode` (only fields a later Rerail stored) is left
 * out: every setting of a dump sets one of them, and the import refuses one that does not.
 */
export function exportRulesDump(db: RerailDatabase, now = new Date()): RulesDump {
  const home = personalRulesEnabled() ? personalHomeForDatabase(db.$client.name) : undefined;
  const personal = home === undefined ? undefined : loadPersonalCatalog(home);
  if (personal !== undefined) {
    if (personal.configError !== null) {
      throw new Error(`cannot export: invalid personal config (${personalConfigPath(home!)}): ${personal.configError}`);
    }
    if (personal.skipped.length > 0) {
      throw new Error(
        `cannot export ${personal.skipped.length} skipped personal rule file(s): ${personal.skipped.map(entry => `${entry.path} (${entry.reason})`).join(", ")}`,
      );
    }
  }
  const useFilesystemPersonal = personal !== undefined && personal.migrated;
  if (!useFilesystemPersonal) {
    const quarantined = quarantinedLibraryRules(db);
    if (quarantined.length > 0) throw new Error(`cannot export ${quarantined.length} quarantined library rule(s)`);
  }
  const formatLibraryEntry = (rule: {
    readonly document: RuleDocument;
    readonly revision: number;
    readonly copiedFromRuleId: string | null;
    readonly createdAt: number;
    readonly updatedAt: number;
    readonly changedByAgent: boolean;
  }) => ({
    ...rule.document.kind === "rerail"
      ? { kind: "code" as const, written: "rerail" as const, rule: storedRerailRuleOf(rule.document.rule) as unknown }
      : { kind: rule.document.kind, rule: rule.document.rule as unknown },
    revision: rule.revision,
    copiedFromRuleId: rule.copiedFromRuleId,
    createdAt: rule.createdAt,
    updatedAt: rule.updatedAt,
    ...(rule.changedByAgent ? { changedByAgent: true as const } : {}),
  });
  const libraryById = new Map<string, ReturnType<typeof formatLibraryEntry>>();
  if (!useFilesystemPersonal) {
    for (const rule of listLibraryRules(db)) libraryById.set(rule.document.rule.id, formatLibraryEntry(rule));
  }
  if (personal !== undefined) {
    for (const rule of personal.rules.values()) libraryById.set(rule.ruleId, formatLibraryEntry(rule));
  }
  const library = [...libraryById.entries()]
    .sort(([a], [b]) => compareDeterministicStrings(a, b))
    .map(([, entry]) => entry);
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
  const exportedRepositories = repositoryRows.map(row => {
    const rules = recordedRepositoryRules(db, row.repositoryKey).map(({ ruleId, fileName, document }) => ({ ruleId, fileName, document }));
    const baseAttachments = attachments
      .filter(attachment => attachment.repositoryKey === row.repositoryKey && (!useFilesystemPersonal || attachment.sourceKind !== "library_rule"))
      .map(({ folder, sourceKind, sourceId }) => ({ folder, sourceKind, sourceId }));
    if (personal !== undefined) {
      const seen = new Set(baseAttachments.map(item => `${item.folder}\0${item.sourceKind}\0${item.sourceId}`));
      for (const entry of personal.rules.values()) {
        if (entry.repositories.includes("*")) continue;
        const folders = resolvePersonalTargetFolders(entry, row.repositoryKey, row.aliases);
        if (folders === undefined) continue;
        for (const folder of folders) {
          const key = `${folder}\0library_rule\0${entry.ruleId}`;
          if (seen.has(key)) continue;
          seen.add(key);
          baseAttachments.push({ folder, sourceKind: "library_rule", sourceId: entry.ruleId });
        }
      }
      baseAttachments.sort((a, b) =>
        compareDeterministicStrings(a.folder, b.folder)
        || compareDeterministicStrings(a.sourceKind, b.sourceKind)
        || compareDeterministicStrings(a.sourceId, b.sourceId));
    }
    return {
      repositoryKey: row.repositoryKey,
      displayName: row.displayName,
      aliases: row.aliases,
      configuredAt: row.configuredAt,
      attachments: baseAttachments,
      settings: settings.filter(setting => setting.ownerId === row.repositoryKey
        && (setting.on !== null || setting.mode !== null || setting.suppressions !== null || setting.config !== null))
        .map(({ folder, targetKind, targetId, on, mode, suppressions, config, origin }) => ({
          folder, targetKind, targetId, on, mode,
          ...(suppressions === null ? {} : { suppressions }),
          ...(config === null ? {} : { config }),
          ...(origin === null ? {} : { origin }),
        })),
      ...(rules.length === 0 ? {} : { rules }),
    };
  });
  const personalRulesMeta: Record<string, { repositories?: string[]; folders?: string[]; repositoryFolders?: Record<string, string[]> }> = {};
  if (personal !== undefined) {
    for (const entry of personal.rules.values()) {
      if (entry.repositories.includes("*")) {
        personalRulesMeta[entry.ruleId] = {
          repositories: [...entry.repositories],
          ...(entry.folders.length === 1 && entry.folders[0] === "" ? {} : { folders: [...entry.folders] }),
        };
      }
    }
  }
  const includePersonal = personal !== undefined && (personal.defaultLocation !== "team" || Object.keys(personalRulesMeta).length > 0);
  const hasRepositoryRules = exportedRepositories.some(repository => (repository.rules?.length ?? 0) > 0);
  return {
    version: hasRepositoryRules ? RULES_DUMP_WITH_REPO_RULES_VERSION : RULES_DUMP_VERSION,
    exportedAt: now.toISOString(),
    library,
    repositories: exportedRepositories,
    ...(includePersonal
      ? {
        personal: {
          ...(personal.defaultLocation !== "team" ? { defaultLocation: personal.defaultLocation } : {}),
          ...(Object.keys(personalRulesMeta).length > 0 ? { rules: personalRulesMeta } : {}),
        },
      }
      : {}),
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
 * The rule document of the dump's repository rule `entry` (`label`): a JSON rule, or a `.rerail` rule read by the engine
 * from its files written out beside `db`'s file. Throws where it is not one, or not the rule its entry names.
 */
function repositoryRuleDocument(db: RerailDatabase, entry: z.infer<typeof repositoryRuleEntrySchema>, label: string): RuleDocument {
  let document: RuleDocument;
  if (entry.document.kind === "rerail") {
    const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), entry.document.stored);
    if (!read.ok) throw new Error(`${label} (${entry.ruleId}): ${read.reason}`);
    document = { kind: "rerail", rule: read.rule };
  } else {
    document = parseRuleDocument(parseJsonWithoutDuplicateKeys(entry.document.text, label), label);
  }
  if (document.rule.id !== entry.ruleId) throw new Error(`${label} holds rule ${document.rule.id}, not ${entry.ruleId}`);
  if (document.kind === "conversation") validateLibraryDocument(document.rule, document.kind);
  return document;
}

/**
 * Import a rules dump, all or nothing: every code rule must compile first. Library rules are upserted, including one
 * that takes a By Rerail rule's id (the library rule wins). Each listed repository's attachments and repository settings
 * are replaced and its set-up time kept, while this machine's start state is left alone; a repository this machine
 * knows under another key or an alias receives them, and keeps every key as an alias, unless its stored aliases hold
 * no JSON array (a damaged file or a hand edit): the import leaves that text as it is, so the dump's keys are not
 * stored for it. A repository's own rules are written into its main checkout's `.rerail/rules/` on this machine, after
 * the database is written, without replacing a file there (`writeRuleIntoCheckout`); where the repository has no
 * checkout here, they are kept on this computer and added to it, with the rest of the import, unless a rule kept on this
 * computer (one of the dump's included) or a By Rerail rule already has the id: those are refused, never replaced, as is
 * one that the same rule of another repository in the dump already took with other content.
 */
export function importRulesDump(db: RerailDatabase, ruleCatalog: RuleCatalog, value: unknown, options: RulesDumpImportOptions = {}): RulesDumpImportReport {
  const now = options.now ?? Date.now();
  const version = typeof value === "object" && value !== null ? (value as { version?: unknown }).version : undefined;
  if (version !== RULES_DUMP_VERSION && version !== RULES_DUMP_WITH_REPO_RULES_VERSION) {
    throw new Error(`a v${String(version)} rules dump can't be imported; export it again with this Rerail (v${RULES_DUMP_WITH_REPO_RULES_VERSION})`);
  }
  const dump = rulesDumpSchema.parse(value);
  const documents = dump.library.map((entry, index) => ({ document: dumpDocument(db, entry, index), entry }));
  const ownRules = dump.repositories.flatMap((repository, at) => (repository.rules ?? []).map((entry, index) => {
    const label = `repositories[${at}].rules[${index}]`;
    return { at, entry, label, document: repositoryRuleDocument(db, entry, `rules dump ${label}`) };
  }));
  assertDumpCompiles("rules dump", [
    ...documents.map(({ document }, index) => ({ label: `library[${index}]`, document })),
    ...ownRules.map(({ label, document }) => ({ label, document })),
  ]);
  const toCheckouts: Array<{ readonly repositoryKey: string; readonly checkoutPath: string; readonly entry: (typeof ownRules)[number]["entry"] }> = [];
  const onThisComputer: Array<{ readonly repositoryKey: string; readonly ruleId: string }> = [];
  const onThisComputerDocs: Array<{ readonly repositoryKey: string; readonly document: RuleDocument }> = [];
  const written: Array<RulesDumpImportReport["repositoryRules"]["written"][number]> = [];
  const keptExisting: Array<RulesDumpImportReport["repositoryRules"]["keptExisting"][number]> = [];
  const refused: Array<RulesDumpImportReport["repositoryRules"]["refused"][number]> = [];
  const home = personalRulesEnabled() ? personalHomeForDatabase(db.$client.name) : undefined;
  const useFilesystemPersonal = home !== undefined;
  const runImport = (): RulesDumpImportReport => {
    const personalBefore = home === undefined ? undefined : loadPersonalCatalog(home);
    const batchHelpers = new Map<string, string>();
    const replacingIds = new Set(documents.map(({ document }) => document.rule.id));
    if (useFilesystemPersonal) {
      const configRead = readPersonalConfig(home);
      if (!configRead.ok) throw new PersonalConfigError(`${personalConfigPath(home)}: ${configRead.reason}`);
      const rulesDir = personalRulesDirectory(home);
      const rulesInfo = lstatSync(rulesDir, { throwIfNoEntry: false });
      if (rulesInfo !== undefined && (rulesInfo.isSymbolicLink() || !rulesInfo.isDirectory())) {
        throw new Error(`Personal rules path ${rulesDir} is ${rulesInfo.isSymbolicLink() ? "a symbolic link" : "not a directory"}`);
      }
      // Validate helper files for all library `.rerail` documents up front so a conflict aborts before touching the DB.
      // Rules already in personal rules may overwrite their own exclusive helper files (`editablePersonalHelpers`).
      for (const { document } of documents) {
        if (document.kind !== "rerail") continue;
        const stored = storedRerailRuleOf(document.rule);
        const allowOverwrite = editablePersonalHelpers(home, document.rule.id, replacingIds);
        const diskConflict = helperConflict(rulesDir, stored.files, { allowOverwrite });
        if (diskConflict !== undefined) throw new Error(`${document.rule.id}: ${diskConflict}`);
        for (const [relPath, text] of Object.entries(stored.files)) {
          const prior = batchHelpers.get(relPath);
          if (prior !== undefined && prior !== text) {
            throw new Error(`${document.rule.id}: included helper file ${relPath} conflicts with another rule in this dump`);
          }
          batchHelpers.set(relPath, text);
        }
      }
    }
    let importedKeys: string[] = [];

    db.transaction(tx => {
      if (!useFilesystemPersonal) {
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
      }
      const copiedFrom = new Map(documents.flatMap(({ document, entry }) => (entry.copiedFromRuleId === null ? [] : [[document.rule.id, entry.copiedFromRuleId] as const])));
      const keys = importRepositories(tx, db, dump.repositories, copiedFrom, now, useFilesystemPersonal);
      importedKeys = keys;
      const importedIds = new Map<string, { readonly hash: string; readonly copied: boolean }>(
        documents.map(({ document, entry }) => [document.rule.id, { hash: libraryRuleDigest(document), copied: entry.copiedFromRuleId !== null }] as const),
      );
      for (const { at, entry, document } of ownRules) {
        const repositoryKey = keys[at]!;
        const checkoutPath = mainCheckoutsOnDisk(tx, repositoryKey)[0];
        if (checkoutPath !== undefined) {
          toCheckouts.push({ repositoryKey, checkoutPath, entry });
          continue;
        }
        const id = document.rule.id;
        if (ruleCatalog.documents.has(id)) {
          refused.push({ repositoryKey, ruleId: id, reason: `a By Rerail rule has the id ${id}` });
          continue;
        }
        const docHash = libraryRuleDigest(document);
        if (useFilesystemPersonal) {
          const existingPersonal = personalBefore?.rules.get(id);
          const existingSqlite = personalBefore?.migrated === true
            ? undefined
            : tx.select({ payloadHash: libraryRules.payloadHash, copiedFromRuleId: libraryRules.copiedFromRuleId }).from(libraryRules)
              .where(eq(libraryRules.ruleId, id)).get();
          const existingImport = importedIds.get(id);
          const keptHash = existingImport?.hash ?? existingPersonal?.payloadHash ?? existingSqlite?.payloadHash;
          const keptCopied = existingImport?.copied
            ?? (existingPersonal !== undefined ? existingPersonal.copiedFromRuleId !== null : undefined)
            ?? (existingSqlite !== undefined ? existingSqlite.copiedFromRuleId !== null : false);
          if (keptHash !== undefined && (keptHash !== docHash || keptCopied)) {
            refused.push({ repositoryKey, ruleId: id, reason: `a rule kept on this computer already has the id ${id}, with other content` });
            continue;
          }
          if (document.kind === "rerail") {
            const stored = storedRerailRuleOf(document.rule);
            const allowOverwrite = editablePersonalHelpers(home, id, replacingIds);
            let conflict = helperConflict(personalRulesDirectory(home), stored.files, { allowOverwrite });
            if (conflict === undefined) {
              for (const [relPath, text] of Object.entries(stored.files)) {
                const prior = batchHelpers.get(relPath);
                if (prior !== undefined && prior !== text) {
                  conflict = `included helper file ${relPath} conflicts with another rule in this dump`;
                  break;
                }
              }
            }
            if (conflict !== undefined) {
              refused.push({ repositoryKey, ruleId: id, reason: conflict });
              continue;
            }
            for (const [relPath, text] of Object.entries(stored.files)) {
              batchHelpers.set(relPath, text);
            }
          }
          if (keptHash === undefined) importedIds.set(id, { hash: docHash, copied: false });
          onThisComputerDocs.push({ repositoryKey, document });
          onThisComputer.push({ repositoryKey, ruleId: id });
          continue;
        }
        // A library row with the id: one this computer had, one of the dump's library, or one another repository's own rule took just now.
        const kept = tx.select({ payloadHash: libraryRules.payloadHash, copiedFromRuleId: libraryRules.copiedFromRuleId }).from(libraryRules)
          .where(eq(libraryRules.ruleId, id)).get();
        if (kept !== undefined && (kept.payloadHash !== docHash || kept.copiedFromRuleId !== null)) {
          refused.push({ repositoryKey, ruleId: id, reason: `a rule kept on this computer already has the id ${id}, with other content` });
          continue;
        }
        // A repository's own rule runs on no secret-like file (`rule-configuration.ts`); kept on this computer, it still does not.
        if (kept === undefined) writeLibraryRule(tx, ruleCatalog, document, { now, changedByAgent: true });
        tx.insert(ruleAttachments).values({ repositoryKey, folder: "", sourceKind: "library_rule", sourceId: id, createdAt: now })
          .onConflictDoNothing().run();
        onThisComputer.push({ repositoryKey, ruleId: id });
      }
    }, { behavior: "immediate" });

    if (useFilesystemPersonal) {
      // Build per-rule repository/folder targets from the imported repositories' library_rule attachments + optional `personal` metadata.
      const ruleRepoFolders = new Map<string, Map<string, string[]>>();
      dump.repositories.forEach((repo, at) => {
        const key = importedKeys[at]!;
        for (const att of repo.attachments) {
          if (att.sourceKind !== "library_rule") continue;
          let byRepo = ruleRepoFolders.get(att.sourceId);
          if (byRepo === undefined) {
            byRepo = new Map();
            ruleRepoFolders.set(att.sourceId, byRepo);
          }
          const folder = normalizeFolder(att.folder);
          const list = byRepo.get(key) ?? [];
          if (!list.includes(folder)) list.push(folder);
          byRepo.set(key, list);
        }
      });
      const rulesDir = personalRulesDirectory(home);
      const snapshots = new Map<string, string | null>();
      const snapshotPath = (targetPath: string): void => {
        if (snapshots.has(targetPath)) return;
        const info = lstatSync(targetPath, { throwIfNoEntry: false });
        if (info === undefined) snapshots.set(targetPath, null);
        else if (info.isFile()) snapshots.set(targetPath, readFileSync(targetPath, "utf8"));
      };
      snapshotPath(personalConfigPath(home));
      for (const { document } of [...documents, ...onThisComputerDocs]) {
        const existingFile = findPersonalRuleFileName(home, document.rule.id);
        if (existingFile !== undefined) snapshotPath(join(rulesDir, existingFile));
        if (document.kind === "rerail") {
          for (const relPath of Object.keys(storedRerailRuleOf(document.rule).files)) {
            snapshotPath(join(rulesDir, ...relPath.split("/")));
          }
        }
      }
      const createdPaths = new Set<string>();
      let wroteAny = false;
      try {
        for (const { document, entry } of documents) {
          const id = document.rule.id;
          const meta = dump.personal?.rules?.[id];
          const byRepo = ruleRepoFolders.get(id);
          const targeting = buildImportedPersonalTargeting(meta, byRepo);
          const writtenFile = writePersonalRuleFile(home, document, {
            ...targeting,
            copiedFromRuleId: entry.copiedFromRuleId,
            changedByAgent: entry.changedByAgent === true,
            revision: entry.revision,
            mtimeMs: entry.updatedAt,
            replacingRuleIds: replacingIds,
          });
          if (!snapshots.has(writtenFile.filePath)) createdPaths.add(writtenFile.filePath);
          for (const helperPath of writtenFile.helperPaths) {
            if (!snapshots.has(helperPath)) createdPaths.add(helperPath);
          }
          wroteAny = true;
        }
        for (const { repositoryKey, document } of onThisComputerDocs) {
          const writtenFile = writePersonalRuleFile(home, document, {
            attachRepository: { repositoryKey, folder: "" },
            changedByAgent: true,
            replacingRuleIds: replacingIds,
          });
          if (!snapshots.has(writtenFile.filePath)) createdPaths.add(writtenFile.filePath);
          for (const helperPath of writtenFile.helperPaths) {
            if (!snapshots.has(helperPath)) createdPaths.add(helperPath);
          }
          wroteAny = true;
        }
        if (dump.personal?.defaultLocation !== undefined) {
          updatePersonalConfig(home, current => ({ ...current, defaultLocation: dump.personal!.defaultLocation! }));
          wroteAny = true;
        }
      } catch (error) {
        if (wroteAny) {
          const rollbackErrors: string[] = [];
          for (const createdPath of createdPaths) {
            try {
              rmSync(createdPath, { force: true });
            } catch (rollbackError) {
              rollbackErrors.push(`remove ${createdPath}: ${rollbackError instanceof Error ? rollbackError.message : String(rollbackError)}`);
            }
          }
          for (const [snapPath, priorBytes] of snapshots) {
            try {
              if (priorBytes === null) {
                rmSync(snapPath, { force: true });
              } else {
                replaceFileSync(snapPath, priorBytes, { mode: 0o600 });
                keepPrivate(snapPath);
              }
            } catch (rollbackError) {
              rollbackErrors.push(`restore ${snapPath}: ${rollbackError instanceof Error ? rollbackError.message : String(rollbackError)}`);
            }
          }
          clearPersonalCatalogCache(home);
          if (rollbackErrors.length > 0) {
            const base = error instanceof Error ? error.message : String(error);
            throw new Error(`${base} (rollback failed: ${rollbackErrors.join("; ")})`, { cause: error });
          }
        }
        throw error;
      }
    }
    for (const { repositoryKey, checkoutPath, entry } of toCheckouts) {
      const wrote = writeRuleIntoCheckout(checkoutPath, entry, { ...(options.replace === true ? { replace: true } : {}) });
      if ("refused" in wrote) refused.push({ repositoryKey, ruleId: entry.ruleId, reason: wrote.refused });
      else if (wrote.keptExisting !== undefined && wrote.keptExisting.length > 0) keptExisting.push({ repositoryKey, ruleId: entry.ruleId, files: wrote.keptExisting });
      else written.push({ repositoryKey, ruleId: entry.ruleId, files: wrote.written });
    }
    for (const repositoryKey of new Set(toCheckouts.map(rule => rule.repositoryKey))) recordRepositoryRules(db, ruleCatalog, repositoryKey);
    const onBlock = new Set([
      ...documents.filter(({ document }) => document.rule.mode === "block").map(({ document }) => document.rule.id),
      ...dump.repositories.flatMap(repository => repository.settings.filter(setting => setting.mode === "block")
        .map(setting => (setting.targetKind === "pack" ? `pack ${setting.targetId}` : setting.targetId))),
    ]);
    return { library: documents.length, repositories: dump.repositories.length, onBlock: [...onBlock], repositoryRules: { written, keptExisting, onThisComputer, refused } };
  };
  return useFilesystemPersonal ? withPersonalConfigLockSync(home, runImport) : runImport();
}

type DumpRepository = RulesDump["repositories"][number];
type RepositoryWriter = Pick<RerailDatabase, "insert" | "delete">;

/**
 * The dump's repositories, each into the one this machine knows under its key or an alias, else a new one. The rows are
 * read as the export reads them, through `db`, whose file the line naming a damaged row names; `tx` runs on its connection.
 */
function buildImportedPersonalTargeting(
  meta: { readonly repositories?: readonly string[] | undefined; readonly folders?: readonly string[] | undefined; readonly repositoryFolders?: Readonly<Record<string, readonly string[]>> | undefined } | undefined,
  byRepo: ReadonlyMap<string, readonly string[]> | undefined,
): Pick<PersonalRuleConfig, "repositories" | "folders" | "repositoryFolders"> {
  if (meta?.repositories !== undefined) {
    return {
      repositories: meta.repositories,
      ...(meta.folders === undefined ? {} : { folders: meta.folders }),
      ...(meta.repositoryFolders === undefined ? {} : { repositoryFolders: meta.repositoryFolders }),
    };
  }
  if (byRepo === undefined || byRepo.size === 0) return { repositories: [] };
  const repos = [...byRepo.keys()].sort();
  const perRepo = repos.map(key => [...new Set(byRepo.get(key)!)].sort());
  const first = perRepo[0]!;
  const uniform = perRepo.every(list => list.length === first.length && list.every((f, i) => f === first[i]));
  if (uniform) {
    return {
      repositories: repos,
      ...(first.length === 1 && first[0] === "" ? {} : { folders: first }),
    };
  }
  const repositoryFolders: Record<string, readonly string[]> = {};
  for (let i = 0; i < repos.length; i += 1) repositoryFolders[repos[i]!] = perRepo[i]!;
  return { repositories: repos, repositoryFolders };
}

function importRepositories(
  tx: RepositoryWriter, db: RerailDatabase, entries: readonly DumpRepository[], copiedFrom: ReadonlyMap<string, string>, now: number,
  skipLibraryAttachments = false,
): string[] {
  const known = readableRepositoryRows(db);
  return entries.map(repository => importRepository(tx, known, repository, copiedFrom, now, skipLibraryAttachments));
}

/**
 * One repository of a dump: its row written, its attachments and repository settings replaced; returns the key it is
 * written under. Where the dump adds a copy (`copiedFrom`, copy to original) and sets no `on` for its original at that
 * folder, the original is switched off there, as making the copy does: a dump from before rule approval was removed
 * holds no such setting for a copy that still waited for its first approval.
 */
function importRepository(
  tx: RepositoryWriter, known: ReturnType<typeof readableRepositoryRows>, repository: DumpRepository, copiedFrom: ReadonlyMap<string, string>, now: number,
  skipLibraryAttachments = false,
): string {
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
    if (skipLibraryAttachments && attachment.sourceKind === "library_rule") continue;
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
  return key;
}
