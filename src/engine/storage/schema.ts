import { inArray, sql, type SQL } from "drizzle-orm";
import { blob, check, index, integer, primaryKey, sqliteTable, text, unique, uniqueIndex, type SQLiteColumn } from "drizzle-orm/sqlite-core";
import { ADAPTER_CAPABILITIES, type RerailHost, type SteerStrategy } from "../adapter-contract.js";
import type { CodeRuleViolation } from "../code-rule/code-rule.js";
import {
  AUDIT_ATTRIBUTIONS,
  AUDIT_MODES,
  AUDIT_ORIGINS,
  AUDIT_STATUSES,
  AUDIT_SCOPES,
  LOG_REASONS,
  type AuditAttribution,
  type AuditFailure,
  type AuditMode,
  type AuditOrigin,
  type AuditStatus,
  type AuditScope,
  type AuditRuleProvenance,
  type LogReason,
} from "../audit/audit.js";
import { CODE_RULE_FORMAT, type CodeRuleClause, type CodeRuleScope } from "../code-rule/code-rule-schema.js";
import {
  RULE_SETTING_ORIGINS,
  RULE_SETTING_OWNER_KINDS,
  RULE_SETTING_TARGET_KINDS,
  RULE_SOURCE_KINDS,
  RULE_SUPPRESSIONS,
  type RuleConfig,
} from "../catalog/repository-model.js";
import { RULE_MODES } from "../catalog/rule-mode.js";
import type { ConversationRule } from "../catalog/rule-schema.js";
import type { RuleDocument, StoredLibraryDocument } from "../catalog/rule-store.js";
import type { RecordedRuleDocument } from "../catalog/repository-rules/recorded-rules.js";
import { PRESENTATION_PRESENCES } from "./presentation-presence.js";

/**
 * One machine database holds the rule catalog and every repository's execution history.
 * Sessions carry the repository identity that attributes them; rule definitions are
 * resolved for a repository before evaluation.
 *
 * These Drizzle tables are the schema. `schema-sql.ts` is generated from them
 * (`npm run generate:schema`) and applied verbatim when a database is opened. A change to the shape of an
 * existing table also needs a step in `migrations.ts`, which brings existing files to it and owns the
 * schema version `database.ts` stamps in `PRAGMA user_version`.
 */

export const RULE_KINDS = ["code", "conversation"] as const;
export type RuleKind = (typeof RULE_KINDS)[number];

export const RULE_SCOPES = ["repository", "global"] as const;
export type RuleScope = (typeof RULE_SCOPES)[number];

const inList = (values: readonly string[]): string => values.map(value => `'${value}'`).join(", ");

export const PRESENTATION_HOSTS = ["", ...Object.keys(ADAPTER_CAPABILITIES) as RerailHost[]] as const;
export { PRESENTATION_PRESENCES };

/** Empty repository/host keys select database-local defaults for that dimension. */
export const presentationPreferences = sqliteTable(
  "presentation_preferences",
  {
    repository: text("repository").notNull(),
    host: text("host", { enum: PRESENTATION_HOSTS }).notNull(),
    presence: text("presence", { enum: PRESENTATION_PRESENCES }).notNull(),
  },
  table => [
    primaryKey({ columns: [table.repository, table.host] }),
    check("presentation_preferences_host", sql`${table.host} IN (${sql.raw(inList(PRESENTATION_HOSTS))})`),
    check("presentation_preferences_presence", sql`${table.presence} IN (${sql.raw(inList(PRESENTATION_PRESENCES))})`),
  ],
);

export const RULE_ORIGINS = ["user", "rerail"] as const;
export type RuleOrigin = (typeof RULE_ORIGINS)[number];

export const rules = sqliteTable(
  "rules",
  {
    id: text("id").primaryKey(),
    kind: text("kind", { enum: RULE_KINDS }).notNull(),
    mode: text("mode", { enum: RULE_MODES }).notNull(),
    revision: integer("revision").notNull(),
    enabled: integer("enabled", { mode: "boolean" }).notNull().default(true),
    scope: text("scope", { enum: RULE_SCOPES }).notNull().default("repository"),
    createdAt: integer("created_at").notNull(),
    updatedAt: integer("updated_at").notNull(),
    /**
     * Digest of the bundled document this row was seeded from, or NULL for a
     * user-created rule. Bootstrap refreshes a row only while its content still
     * matches this digest, so edits survive package updates.
     */
    sourceDigest: text("source_digest"),
    /** The rule's `title`, of either kind. */
    title: text("title"),

    // kind = 'code': one column per top-level field of the executable
    // `rerail.policy/v1` document the engine compiles. Nested structures are
    // JSON validated by codeRuleSchema at the write boundary.
    format: text("format", { enum: [CODE_RULE_FORMAT] }),
    description: text("description"),
    codeRuleScope: text("scope_json", { mode: "json" }).$type<CodeRuleScope>(),
    clauses: text("clauses_json", { mode: "json" }).$type<CodeRuleClause[]>(),

    // kind = 'conversation': one column per top-level field of the conversation rule schema.
    reference: text("reference"),
    match: text("match_json", { mode: "json" }).$type<ConversationRule["match"]>(),
    sample: text("sample_json", { mode: "json" }).$type<ConversationRule["sample"]>(),
    action: text("action_json", { mode: "json" }).$type<ConversationRule["action"]>(),
    repeat: text("repeat_json", { mode: "json" }).$type<NonNullable<ConversationRule["repeat"]>>(),
  },
  table => [
    index("rules_kind_enabled").on(table.kind, table.enabled),
    check("rules_kind", sql`${table.kind} IN (${sql.raw(inList(RULE_KINDS))})`),
    check("rules_mode", sql`${table.mode} IN (${sql.raw(inList(RULE_MODES))})`),
    check("rules_revision", sql`${table.revision} > 0`),
    check("rules_enabled", sql`${table.enabled} IN (0, 1)`),
    check("rules_scope", sql`${table.scope} IN (${sql.raw(inList(RULE_SCOPES))})`),
    check("rules_format", sql`${table.format} IS NULL OR ${table.format} = ${sql.raw(inList([CODE_RULE_FORMAT]))}`),
    check("rules_scope_json", sql`${table.codeRuleScope} IS NULL OR json_type(${table.codeRuleScope}) = 'object'`),
    check("rules_clauses_json", sql`${table.clauses} IS NULL OR json_type(${table.clauses}) = 'array'`),
    check("rules_match_json", sql`${table.match} IS NULL OR json_type(${table.match}) = 'object'`),
    check("rules_sample_json", sql`${table.sample} IS NULL OR json_type(${table.sample}) = 'object'`),
    check("rules_action_json", sql`${table.action} IS NULL OR json_type(${table.action}) = 'object'`),
    check("rules_repeat_json", sql`${table.repeat} IS NULL OR json_type(${table.repeat}) = 'object'`),
    check(
      "rules_code_columns",
      sql`${table.kind} <> 'code' OR (
        ${table.format} IS NOT NULL
        AND ${table.clauses} IS NOT NULL
        AND ${table.reference} IS NULL
        AND ${table.match} IS NULL
        AND ${table.sample} IS NULL
        AND ${table.action} IS NULL
        AND ${table.repeat} IS NULL
      )`,
    ),
    check(
      "rules_conversation_columns",
      // A similarity match compares against its reference; a structural match has none.
      sql`${table.kind} <> 'conversation' OR (
        (${table.reference} IS NOT NULL OR json_extract(${table.match}, '$.operator') IS NULL)
        AND ${table.match} IS NOT NULL
        AND ${table.sample} IS NOT NULL
        AND ${table.action} IS NOT NULL
        AND ${table.format} IS NULL
        AND ${table.description} IS NULL
        AND ${table.codeRuleScope} IS NULL
        AND ${table.clauses} IS NULL
      )`,
    ),
  ],
);

/** One logical rule id has one evaluation kind across every owner. */
export const ruleCatalogIdentities = sqliteTable(
  "rule_catalog_identities",
  {
    ruleId: text("rule_id").primaryKey(),
    kind: text("kind", { enum: RULE_KINDS }).notNull(),
  },
  table => [check("rule_catalog_identities_kind", sql`${table.kind} IN (${sql.raw(inList(RULE_KINDS))})`)],
);

/**
 * A repository Rerail knows on this machine. The key is `remote:<host>/<path>` from the normalised
 * `origin` (or sole) remote, else `clone:<clone id>`; `aliases_json` lists other keys that resolve here.
 * `configured_at` null means Not set up, so nothing runs; `started` is the default every checkout follows, and null
 * means nobody started or stopped the repository yet (off). `follow_gitignore` leaves files Git ignores out of every
 * audit of the repository's checkouts; a session reads it when it opens. `merge_assist` turns Merge Assist on for the
 * repository's checkouts; only a person turns it on.
 */
export const repositories = sqliteTable(
  "repositories",
  {
    repositoryKey: text("repository_key").primaryKey(),
    displayName: text("display_name").notNull(),
    aliases: text("aliases_json", { mode: "json" }).$type<string[]>().notNull().default(sql`'[]'`),
    configuredAt: integer("configured_at"),
    started: integer("started", { mode: "boolean" }),
    followGitignore: integer("follow_gitignore", { mode: "boolean" }).notNull().default(true),
    mergeAssist: integer("merge_assist", { mode: "boolean" }).notNull().default(false),
    createdAt: integer("created_at").notNull(),
    updatedAt: integer("updated_at").notNull(),
  },
  table => [check("repositories_aliases", sql`json_type(${table.aliases}) = 'array'`)],
);

/**
 * One working copy of a repository: a clone's main checkout or a linked worktree, keyed by its physical
 * git top-level. `clone_id` is the id in the clone's git common dir, so worktrees of one clone stay together.
 * `started` null follows the nearest containing checkout of the repository, then the repository. `accepted` false: a
 * recording no person asked for filed it under a repository Rerail already knew by what is in the folder alone (its
 * remote, or a clone id no recorded checkout's Git lists it under), which a coding agent there can set; it places no
 * coding agent in that repository until a person accepts it (`rerail start` there, or `checkouts_accept`). A row
 * written without it, as an older build sharing the file writes one, is not accepted. `accepted_by_person`: a person
 * recorded or accepted it; an accepted row without it was accepted by a recording no person asked for, which a person's
 * recording of another clone that joins its repository by remote takes back.
 */
export const checkouts = sqliteTable(
  "checkouts",
  {
    checkoutPath: text("checkout_path").primaryKey(),
    repositoryKey: text("repository_key")
      .notNull()
      .references(() => repositories.repositoryKey, { onDelete: "cascade", onUpdate: "cascade" }),
    cloneId: text("clone_id").notNull(),
    started: integer("started", { mode: "boolean" }),
    createdAt: integer("created_at").notNull(),
    lastSeenAt: integer("last_seen_at").notNull(),
    accepted: integer("accepted", { mode: "boolean" }).notNull().default(false),
    acceptedByPerson: integer("accepted_by_person", { mode: "boolean" }).notNull().default(false),
    /**
     * Whether the checkout is a clone's own checkout (Git's `RepositoryIdentityLocation.main`) or a folder outside Git.
     * False for a linked worktree. Persisted when recorded and never flipped false -> true without a person's recording,
     * so a linked worktree cannot promote itself by removing `.git`.
     */
    main: integer("main", { mode: "boolean" }).notNull().default(false),
  },
  table => [index("checkouts_clone").on(table.cloneId), index("checkouts_repository").on(table.repositoryKey)],
);

/** A stop committed before the daemon can release the checkout's cache. */
export const analysisScopeReleases = sqliteTable("analysis_scope_releases", {
  id: text("id").primaryKey(),
  directory: text("directory").notNull(),
  nextAttemptAt: integer("next_attempt_at").notNull().default(0),
}, table => [index("analysis_scope_releases_due").on(table.nextAttemptAt, table.id)]);

/** An unproven store can receive a release later, without holding up the stop. */
export const analysisScopeReleaseProbes = sqliteTable("analysis_scope_release_probes", {
  releaseId: text("release_id").notNull(),
  directory: text("directory").notNull(),
  store: text("store").notNull(),
  nextAttemptAt: integer("next_attempt_at").notNull(),
  attempts: integer("attempts").notNull().default(0),
  lastError: text("last_error"),
}, table => [
  primaryKey({ columns: [table.releaseId, table.store] }),
  index("analysis_scope_release_probes_due").on(table.nextAttemptAt, table.releaseId, table.store),
]);

export const analysisScopeGeneration = sqliteTable("analysis_scope_generation", {
  singleton: integer("singleton").primaryKey(),
  generation: integer("generation").notNull(),
});

/**
 * Set-up offered the dashboard's review in a repository that was not set up yet. While the row stands, the set-up
 * the person makes in the dashboard is the review's, and set-up carries on at its confirm question until Rerail is
 * started or stopped there. Any other set-up, a start, a stop and `rules import` delete it (`setup-review.ts`).
 */
export const setupReviews = sqliteTable("setup_reviews", {
  repositoryKey: text("repository_key")
    .primaryKey()
    .references(() => repositories.repositoryKey, { onDelete: "cascade", onUpdate: "cascade" }),
  offeredAt: integer("offered_at").notNull(),
});

/** A rule pack, By Rerail rule or library rule added to a repository; `folder` `''` is the whole repository. */
export const ruleAttachments = sqliteTable(
  "rule_attachments",
  {
    repositoryKey: text("repository_key")
      .notNull()
      .references(() => repositories.repositoryKey, { onDelete: "cascade", onUpdate: "cascade" }),
    folder: text("folder").notNull().default(""),
    sourceKind: text("source_kind", { enum: RULE_SOURCE_KINDS }).notNull(),
    sourceId: text("source_id").notNull(),
    createdAt: integer("created_at").notNull(),
  },
  table => [
    primaryKey({ columns: [table.repositoryKey, table.folder, table.sourceKind, table.sourceId] }),
    check("rule_attachments_source_kind", sql`${table.sourceKind} IN (${sql.raw(inList(RULE_SOURCE_KINDS))})`),
  ],
);

/**
 * `on` / `mode` / `suppressions` / `config_json` for a rule or a whole pack, owned by a repository (`owner_id` =
 * repository key) or a checkout (`owner_id` = checkout path), optionally for one folder. A null field defers to the
 * next owner. `config_json` (option values of a rule by Rerail) is set only on rule targets. `origin`: `lint-config`
 * when the repository's lint config gave the row (set-up, `rerail packs calibrate`); null when a person or an agent did.
 */
export const ruleSettings = sqliteTable(
  "rule_settings",
  {
    ownerKind: text("owner_kind", { enum: RULE_SETTING_OWNER_KINDS }).notNull(),
    ownerId: text("owner_id").notNull(),
    folder: text("folder").notNull().default(""),
    targetKind: text("target_kind", { enum: RULE_SETTING_TARGET_KINDS }).notNull(),
    targetId: text("target_id").notNull(),
    on: integer("on", { mode: "boolean" }),
    mode: text("mode", { enum: RULE_MODES }),
    suppressions: text("suppressions", { enum: RULE_SUPPRESSIONS }),
    config: text("config_json", { mode: "json" }).$type<RuleConfig>(),
    updatedAt: integer("updated_at").notNull(),
    origin: text("origin", { enum: RULE_SETTING_ORIGINS }),
  },
  table => [
    primaryKey({ columns: [table.ownerKind, table.ownerId, table.folder, table.targetKind, table.targetId] }),
    check("rule_settings_owner_kind", sql`${table.ownerKind} IN (${sql.raw(inList(RULE_SETTING_OWNER_KINDS))})`),
    check("rule_settings_target_kind", sql`${table.targetKind} IN (${sql.raw(inList(RULE_SETTING_TARGET_KINDS))})`),
    check("rule_settings_mode", sql`${table.mode} IS NULL OR ${table.mode} IN (${sql.raw(inList(RULE_MODES))})`),
    check(
      "rule_settings_suppressions",
      sql`${table.suppressions} IS NULL OR ${table.suppressions} IN (${sql.raw(inList(RULE_SUPPRESSIONS))})`,
    ),
    check(
      "rule_settings_value",
      sql`${table.on} IS NOT NULL OR ${table.mode} IS NOT NULL OR ${table.suppressions} IS NOT NULL OR ${table.config} IS NOT NULL`,
    ),
  ],
);

/** Rules people wrote ("Created by you"), once per machine; added to repositories by `rule_attachments`. */
export const libraryRules = sqliteTable(
  "library_rules",
  {
    ruleId: text("rule_id").primaryKey(),
    kind: text("kind", { enum: RULE_KINDS }).notNull(),
    document: text("document_json", { mode: "json" }).$type<StoredLibraryDocument>().notNull(),
    revision: integer("revision").notNull(),
    payloadHash: text("payload_hash").notNull(),
    copiedFromRuleId: text("copied_from_rule_id"),
    createdAt: integer("created_at").notNull(),
    updatedAt: integer("updated_at").notNull(),
    /**
     * Whether a coding agent wrote the rule as it is now (`library_rules_upsert` called by an agent); a person's write
     * clears it. Such a JSON code rule runs on no file named like one holding secrets (`rule-configuration.ts`): an
     * agent that writes the rule chooses what its findings there tell it.
     */
    changedByAgent: integer("changed_by_agent", { mode: "boolean" }).notNull().default(false),
  },
  table => [
    check("library_rules_kind", sql`${table.kind} IN (${sql.raw(inList(RULE_KINDS))})`),
    check("library_rules_revision", sql`${table.revision} > 0`),
  ],
);

/**
 * The last state a personal rule's file in the Rerail home (`$RERAIL_HOME/rules/` and its `rules.json` entry) and its
 * `library_rules` row agreed on, one row per rule id (`home-rule-sync.ts`): the files are the rule, the row is how this
 * Rerail runs it, and these digests tell which side changed since. `pending_*` hold the state an export is writing, so a
 * run cut short between its writes finishes it instead of taking its own half-written files for a person's edit.
 * Purely additive (`CREATE TABLE IF NOT EXISTS`, `PRAGMA user_version` unchanged): an older Rerail never reads it.
 */
export const homeRuleRecords = sqliteTable("home_rule_records", {
  ruleId: text("rule_id").primaryKey(),
  /** The rule's file name in `rules/` when last synced; null before its first export finished. */
  fileName: text("file_name"),
  /** The paths, relative to `rules/`, of the files a `.rerail` rule includes from beside it. */
  helpers: text("helpers_json", { mode: "json" }).$type<string[]>().notNull().default(sql`'[]'`),
  textDigest: text("text_digest").notNull(),
  entryDigest: text("entry_digest").notNull(),
  rowDigest: text("row_digest").notNull(),
  pendingTextDigest: text("pending_text_digest"),
  pendingEntryDigest: text("pending_entry_digest"),
  pendingRowDigest: text("pending_row_digest"),
  pendingFileName: text("pending_file_name"),
  /** Before/after bytes of each pending export file: partial helper writes are resumable independently. */
  pendingFiles: text("pending_files_json", { mode: "json" }).$type<Record<string, { before: string | null; after: string | null }>>(),
  /** Validated target-runtime projection; the legacy library payload remains readable by older Rerail. */
  runtimeDocument: text("runtime_document_json", { mode: "json" }).$type<Record<string, unknown>>(),
  runtimeSourceDocument: text("runtime_source_document_json"),
  runtimeSourceHash: text("runtime_source_hash"),
  runtimeRevision: integer("runtime_revision"),
  requiresNewCore: integer("requires_new_core", { mode: "boolean" }).notNull().default(false),
  syncedAt: integer("synced_at").notNull(),
});

/**
 * The rule files of a repository's own rules (`.rerail/rules/`) as Rerail last read them, one row per checkout and file
 * (`recorded-rules.ts`): a copy of each checkout's folder, never a choice between checkouts. Which copy runs where is
 * read from these rows: every checkout runs the main checkouts' (the one recorded first, where two hold a rule id) and
 * its own files; a linked worktree's rows run nowhere else, and the dashboard lists them as that checkout's. A row
 * follows its file: written when the file loads, kept with the last copy that loaded while the file is broken, gone with
 * the file, and gone with its checkout when Rerail forgets it.
 */
export const checkoutRuleFiles = sqliteTable(
  "checkout_rule_files",
  {
    /** The checkout whose `.rerail/rules/` holds the file; repository membership and `main` come from `checkouts`. */
    checkoutPath: text("checkout_path")
      .notNull()
      .references(() => checkouts.checkoutPath, { onDelete: "cascade", onUpdate: "cascade" }),
    /** The file's name in `.rerail/rules/`. */
    fileName: text("file_name").notNull(),
    ruleId: text("rule_id").notNull(),
    document: text("document_json", { mode: "json" }).$type<RecordedRuleDocument>().notNull(),
    payloadHash: text("payload_hash").notNull(),
    recordedAt: integer("recorded_at").notNull(),
  },
  table => [primaryKey({ columns: [table.checkoutPath, table.fileName] })],
);

/**
 * Optional repository version manifest (`.rerail/rerail.json`'s `"core"` semver range) recorded per checkout alongside
 * `checkout_rule_files` (`recorded-rules.ts`), so linked worktrees on older branches receive the main checkout's
 * version requirement and clear upgrade message instead of raw schema refusals on recorded rules. Purely additive
 * (`CREATE TABLE IF NOT EXISTS`, `PRAGMA user_version` unchanged), cascading with its checkout.
 */
export const checkoutManifests = sqliteTable(
  "checkout_manifests",
  {
    checkoutPath: text("checkout_path")
      .primaryKey()
      .references(() => checkouts.checkoutPath, { onDelete: "cascade", onUpdate: "cascade" }),
    coreRange: text("core_range").notNull(),
    recordedAt: integer("recorded_at").notNull(),
  },
);

/** What a person approved, while rule approval existed: one rule's content, or one pack's content at one version. */
export const RULE_APPROVAL_SUBJECTS = ["rule", "pack"] as const;

/**
 * Content a person approved, from the releases that ran rules created by you, in a worktree's `.rerail/rules` or in a
 * pack Rerail does not publish in Log only until it was approved. This build neither reads nor writes it: it stays for
 * the older builds that share the file and still read it (`rule-approvals-retired` in `migrations.ts`).
 */
export const ruleApprovals = sqliteTable(
  "rule_approvals",
  {
    subjectKind: text("subject_kind", { enum: RULE_APPROVAL_SUBJECTS }).notNull(),
    subjectId: text("subject_id").notNull(),
    digest: text("digest").notNull(),
    approvedAt: integer("approved_at").notNull(),
  },
  table => [
    primaryKey({ columns: [table.subjectKind, table.subjectId, table.digest] }),
    check("rule_approvals_subject_kind", sql`${table.subjectKind} IN (${sql.raw(inList(RULE_APPROVAL_SUBJECTS))})`),
  ],
);

/**
 * `repository_id` is the stable identity of the checkout the session ran in; per-repository
 * views filter on it. Null when the recorder had no repository identity to attribute it to.
 * `dispatched_by_*` is the session's lineage (`AdapterSession.dispatchedBy`): the session whose agent started it, and
 * the subagent of it that did; null where the adapter did not know.
 */
export const sessions = sqliteTable(
  "sessions",
  {
    sessionId: text("session_id").primaryKey(),
    host: text("host").$type<RerailHost>().notNull(),
    cwd: text("cwd").notNull(),
    /** Canonical checkout root (`checkoutRealpath`) resolved when the session opened; null when no recorded checkout matched yet or for older rows. */
    checkoutPath: text("checkout_path"),
    /** Canonical `physicalPath(cwd)` captured when the session opened, so the `checkout_path IS NULL` fallback preserves Windows case and macOS symlinks. */
    canonicalCwd: text("canonical_cwd"),
    repositoryId: text("repository_id"),
    startedAt: integer("started_at").notNull(),
    endedAt: integer("ended_at"),
    dispatchedBySessionId: text("dispatched_by_session_id"),
    dispatchedByAgentId: text("dispatched_by_agent_id"),
  },
  table => [
    index("sessions_repository_started").on(table.repositoryId, table.startedAt),
    index("sessions_checkout_started").on(table.checkoutPath, table.startedAt),
  ],
);

/**
 * The event kinds `events_session_kind_sequence` holds, so the other events, nearly every one a session records, write
 * no page of it. Rule evidence also looks up prompts and calls by session and kind; they are not in this list, so those
 * reads go without the index. SQLite takes a partial index only for a query that holds the index's condition as
 * written, so a read that asks only for these kinds goes through `eventsOfKind`.
 */
export const EVENT_KINDS_READ_BY_KIND = [
  "code-rules-pending", "events-dropped", "events-lost", "ignore-rules-changed", "ignored-edit", "rule-coverage",
  "source-discovery-gap", "source-discovery-pending", "steering-delivered",
] as const;
export type EventKindReadByKind = (typeof EVENT_KINDS_READ_BY_KIND)[number];
const KINDS_READ_BY_KIND = sql.raw(EVENT_KINDS_READ_BY_KIND.map(kind => `'${kind}'`).join(", "));

// Bump the generation when the index's definition changes (columns, condition or kinds). Each new generation rebuilds
// the index at every user's next writable open, under the write lock, in time proportional to the events table.
// SQLite stores the comment with the index in sqlite_master.
export const EVENT_KIND_INDEX_GENERATION = 1;
export const EVENT_KIND_INDEX_TAG = "event-kind-index:";
const KIND_INDEX_STAMP = sql.raw(`/* ${EVENT_KIND_INDEX_TAG}${EVENT_KIND_INDEX_GENERATION} */`);

export const events = sqliteTable(
  "events",
  {
    sequence: integer("sequence").primaryKey({ autoIncrement: true }),
    sessionId: text("session_id").notNull().references(() => sessions.sessionId),
    eventId: text("event_id").notNull(),
    kind: text("kind").notNull(),
    observedAt: integer("observed_at").notNull(),
    /** Stable JSON form of the payload; `{ "encoding": "node:v8" }` when it was not JSON-representable. */
    payloadJson: text("payload_json").notNull(),
    /** The payload's `node:v8` copy, written only when `payload_json` does not read back as the whole payload. */
    payloadV8: blob("payload_v8", { mode: "buffer" }),
  },
  table => [
    unique("events_session_event").on(table.sessionId, table.eventId),
    index("events_session_sequence").on(table.sessionId, table.sequence),
    index("events_session_kind_sequence").on(table.sessionId, table.kind, table.sequence)
      .where(sql`${KIND_INDEX_STAMP} ${table.kind} IN (${KINDS_READ_BY_KIND})`),
  ],
);

/**
 * The events of `kinds`, with the condition of `events_session_kind_sequence` (`EVENT_KINDS_READ_BY_KIND`), in
 * parentheses so that `not()` negates the whole condition.
 */
export function eventsOfKind(...kinds: [EventKindReadByKind, ...EventKindReadByKind[]]): SQL {
  return sql`(${inArray(events.kind, kinds)} AND ${events.kind} IN (${KINDS_READ_BY_KIND}))`;
}

/**
 * Loose association from a session to an external reference (git branch,
 * pull request, ticket). Deliberately no foreign key: links may be recorded
 * before or after the session row exists, and by other processes.
 */
export const workLinks = sqliteTable(
  "work_links",
  {
    linkId: integer("link_id").primaryKey({ autoIncrement: true }),
    sessionId: text("session_id").notNull(),
    kind: text("kind").notNull(),
    reference: text("reference").notNull(),
    url: text("url"),
    createdAt: integer("created_at").notNull(),
  },
  table => [
    unique("work_links_session_reference").on(table.sessionId, table.kind, table.reference),
    index("work_links_reference").on(table.kind, table.reference),
  ],
);

/**
 * A coding agent's one-line reason for not following a steer (`rerail feedback`), kept on this computer for tuning
 * the rule; `rerail feedback list` prints them for the person to attach to a rule misfire issue. Rerail sends none
 * anywhere. The repository is the checkout's, so a reset deletes the repository's notes, and the session is where the
 * rule last steered there, when Rerail found one; like `work_links`, no foreign key.
 */
export const steerFeedback = sqliteTable(
  "steer_feedback",
  {
    id: text("id").primaryKey(),
    ruleId: text("rule_id").notNull(),
    packId: text("pack_id"),
    packVersion: text("pack_version"),
    host: text("host").$type<RerailHost>(),
    sessionId: text("session_id"),
    repositoryId: text("repository_id").notNull(),
    reason: text("reason").notNull(),
    rerailVersion: text("rerail_version").notNull(),
    recordedAt: integer("recorded_at").notNull(),
  },
  table => [
    index("steer_feedback_rule_recorded").on(table.ruleId, table.recordedAt),
    index("steer_feedback_repository").on(table.repositoryId),
  ],
);

/**
 * Durable audit bookkeeping. This deliberately has no session foreign key:
 * evaluation can begin before a host has recorded its session row, and a
 * reset must not make a live evaluator unable to finish its run.
 *
 * An audit belongs to the session whose work it checked, or, with no `session_id`, to the repository `repository_id`
 * names: a change the walk of a repository's other worktrees found that no session made (`WorktreeWalks`). Such an
 * audit is in the repository's history, never in a session's.
 */
export const audits = sqliteTable(
  "audits",
  {
    auditId: text("audit_id").primaryKey(),
    /** The session whose work the audit checked; null for an audit the repository owns. */
    sessionId: text("session_id"),
    workspaceRoot: text("workspace_root").notNull(),
    scope: text("scope", { enum: AUDIT_SCOPES }).$type<AuditScope>().notNull(),
    mode: text("mode", { enum: AUDIT_MODES }).$type<AuditMode>().notNull(),
    /** What started the audit (`AuditOrigin`); an older Rerail's inserts take the default. */
    origin: text("origin", { enum: AUDIT_ORIGINS }).$type<AuditOrigin>().notNull().default("ongoing"),
    revision: integer("revision").notNull(),
    /** Immutable catalog digest the run evaluated against; null when it never reached evaluation. */
    catalogRevision: text("catalog_revision"),
    /** Exact rule revisions compiled for this run; empty when it never reached evaluation. */
    ruleRevisions: text("rule_revisions_json", { mode: "json" }).$type<Array<{ ruleId: string; revision: number }>>().notNull().default([]),
    /**
     * The run's rule provenance as an older Rerail writes it, inline. This build keeps it once in
     * `audit_rule_provenances` and writes `[]` here; the audit store reads whichever the row has.
     */
    ruleProvenance: text("rule_provenance_json", { mode: "json" }).$type<AuditRuleProvenance[]>().notNull(),
    /**
     * The run's rule provenance in `audit_rule_provenances`, `[]` included; null only in a row a Rerail older than
     * `audit-rule-provenance-once` wrote, whose `rule_provenance_json` holds the provenance.
     */
    ruleProvenanceId: integer("rule_provenance_id"),
    paths: text("paths_json", { mode: "json" }).$type<string[]>().notNull(),
    startedAt: integer("started_at").notNull(),
    finishedAt: integer("finished_at"),
    status: text("status", { enum: AUDIT_STATUSES }).$type<AuditStatus>().notNull(),
    violations: text("violations_json", { mode: "json" }).$type<CodeRuleViolation[]>().notNull(),
    failures: text("failures_json", { mode: "json" }).$type<AuditFailure[]>().notNull(),
    /**
     * Of an audit no session owns, the repository that does: `checkouts.repository_key` of its `workspace_root`, which
     * the repository's reads match as they match its sessions' `repository_id`. Null for a session's audit.
     */
    repositoryId: text("repository_id"),
    /**
     * The session whose evaluator ran the audit, where that is not the session that owns it (always, for one no session
     * owns), so that session's next open marks it interrupted if it was left running. Null otherwise.
     */
    recordedBy: text("recorded_by"),
    /** Who the change is attributed to (`AuditAttribution`); null for an audit recorded before attribution. */
    attribution: text("attribution", { enum: AUDIT_ATTRIBUTIONS }).$type<AuditAttribution>(),
    /** Why the audit ran in Log mode (`LogReason`); null for a Steer audit or one recorded before it. */
    logReason: text("log_reason", { enum: LOG_REASONS }).$type<LogReason>(),
  },
  table => [
    index("audits_session_started").on(table.sessionId, table.startedAt, table.auditId),
    index("audits_repository_started").on(table.repositoryId, table.startedAt, table.auditId).where(sql`${table.sessionId} IS NULL`),
    index("audits_status").on(table.status),
    index("audits_scope").on(table.scope),
    index("audits_mode").on(table.mode),
    // The delete trigger asks whether any audit still names a provenance (`audit-history.ts`).
    index("audits_rule_provenance").on(table.ruleProvenanceId),
    check("audits_scope", sql`${table.scope} IN (${sql.raw(inList(AUDIT_SCOPES))})`),
    check("audits_mode", sql`${table.mode} IN (${sql.raw(inList(AUDIT_MODES))})`),
    check("audits_origin", sql`${table.origin} IN (${sql.raw(inList(AUDIT_ORIGINS))})`),
    check("audits_attribution", sql`${table.attribution} IN (${sql.raw(inList(AUDIT_ATTRIBUTIONS))})`),
    check("audits_log_reason", sql`${table.logReason} IN (${sql.raw(inList(LOG_REASONS))})`),
    check("audits_status", sql`${table.status} IN (${sql.raw(inList(AUDIT_STATUSES))})`),
    check("audits_revision", sql`${table.revision} >= 0`),
    check("audits_rule_provenance_json", sql`json_type(${table.ruleProvenance}) = 'array'`),
    check("audits_paths_json", sql`json_type(${table.paths}) = 'array'`),
    check("audits_violations_json", sql`json_type(${table.violations}) = 'array'`),
    check("audits_failures_json", sql`json_type(${table.failures}) = 'array'`),
  ],
);

/**
 * The agents an audit steered (`AuditInput.claimants`): a writer audit's one, which its session owns, and each agent of
 * a tie, which no session owns. `agent_id` is `''` for the session's own agent. A session's views read a tie through
 * these rows. They go with their audit.
 */
export const auditClaimants = sqliteTable(
  "audit_claimants",
  {
    auditId: text("audit_id")
      .notNull()
      .references(() => audits.auditId, { onDelete: "cascade" }),
    sessionId: text("session_id").notNull(),
    agentId: text("agent_id").notNull().default(""),
  },
  table => [
    primaryKey({ columns: [table.auditId, table.sessionId, table.agentId] }),
    index("audit_claimants_session").on(table.sessionId, table.auditId),
  ],
);

/**
 * Files an agent wrote, as a program registered them (`rerail provenance claim`, a command left running in the
 * background): from `from_at` until `until_at` (null while it lasts), `path` is claimed for the agent. `agent_id` is
 * `''` for the session's own agent. `source` names who registered it.
 */
export const provenanceClaims = sqliteTable(
  "provenance_claims",
  {
    id: integer("id").primaryKey(),
    sessionId: text("session_id").notNull(),
    agentId: text("agent_id").notNull().default(""),
    path: text("path").notNull(),
    fromAt: integer("from_at").notNull(),
    untilAt: integer("until_at"),
    source: text("source").notNull(),
    createdAt: integer("created_at").notNull(),
  },
  table => [index("provenance_claims_path").on(table.path)],
);

/**
 * Each distinct rule provenance an audit recorded, once. The audits of a checkout share one until its rules or their
 * settings change, and one runs to hundreds of KB (767 rules: 221 KB), so an audit names it by
 * `audits.rule_provenance_id` rather than holding a copy. `digest` is the SHA-256 of the JSON text, which a writer looks
 * it up by. The last audit that names one takes it along when deleted (`audit-history.ts`).
 */
export const auditRuleProvenances = sqliteTable(
  "audit_rule_provenances",
  {
    provenanceId: integer("provenance_id").primaryKey(),
    digest: text("digest").notNull().unique(),
    ruleProvenance: text("rule_provenance_json", { mode: "json" }).$type<AuditRuleProvenance[]>().notNull(),
  },
  table => [check("audit_rule_provenances_json", sql`json_type(${table.ruleProvenance}) = 'array'`)],
);

/**
 * The last audit a file held when it ran `audit-rule-provenance-once`, which writes the row: the daemon's move of the
 * provenance older audits hold inline takes the audits up to this one, in the order they were recorded
 * (`rule-provenance-move.ts`). No row in a new file, in one that held no audit then, or in one that ran the step before
 * it wrote this table; an older Rerail never reads it.
 */
export const auditRuleProvenanceStep = sqliteTable("audit_rule_provenance_step", {
  lastAuditId: text("last_audit_id").primaryKey(),
});

/** Workspace-owned ongoing audit defaults; first-repository audits are fixed log-only audits. */
export const auditResultPages = sqliteTable(
  "audit_result_pages",
  {
    auditId: text("audit_id")
      .notNull()
      .references(() => audits.auditId, { onDelete: "cascade" }),
    pageIndex: integer("page_index").notNull(),
    violations: text("violations_json", { mode: "json" }).$type<CodeRuleViolation[]>().notNull(),
    failures: text("failures_json", { mode: "json" }).$type<AuditFailure[]>().notNull(),
  },
  table => [
    primaryKey({ columns: [table.auditId, table.pageIndex] }),
    check("audit_result_pages_index", sql`${table.pageIndex} >= 0`),
    check("audit_result_pages_violations_json", sql`json_type(${table.violations}) = 'array'`),
    check("audit_result_pages_failures_json", sql`json_type(${table.failures}) = 'array'`),
  ],
);

/*
 * Audit history in the shape the dashboard reads it. `audits` stays the record; these tables are derived from it by
 * the triggers in `audit-history.ts`, so every writer keeps them current, an older Rerail sharing the file included,
 * and history reads never expand an audit's JSON. Nothing writes them directly.
 */

/**
 * One row per distinct violation an audit reported: `(rule_id, violation_key)` once per audit, at the `ordinal` of
 * its first copy in `audits.violations_json`, where its payload stays. `logged`: the coding agent was not told, because
 * the audit ran in Log mode or some copy's rule was in Log mode. `session_id` and `repository_id` are the audit's owner
 * (`audits`), and `attribution` its attribution.
 */
export const auditViolations = sqliteTable(
  "audit_violations",
  {
    auditId: text("audit_id").notNull(),
    ordinal: integer("ordinal").notNull(),
    sessionId: text("session_id"),
    startedAt: integer("started_at").notNull(),
    ruleId: text("rule_id"),
    violationKey: text("violation_key").notNull(),
    logged: integer("logged", { mode: "boolean" }).notNull(),
    repositoryId: text("repository_id"),
    attribution: text("attribution").$type<AuditAttribution>(),
    /** The audit's `workspace_root`: the checkout a violation is in, part of what one violation is (decision 0793). */
    workspaceRoot: text("workspace_root"),
  },
  table => [
    primaryKey({ columns: [table.auditId, table.ordinal] }),
    index("audit_violations_session_started").on(table.sessionId, table.startedAt),
    index("audit_violations_repository_started").on(table.repositoryId, table.startedAt).where(sql`${table.sessionId} IS NULL`),
    index("audit_violations_started").on(table.startedAt),
    index("audit_violations_rule_started").on(table.ruleId, table.startedAt),
    // An append looks up the audit's own rows by (rule, key).
    index("audit_violations_audit_key").on(table.auditId, table.ruleId, table.violationKey),
    // The rollup's maxima: a key's latest sighting, and its latest logged, each one index probe.
    index("audit_violations_key").on(table.sessionId, table.ruleId, table.violationKey, table.startedAt),
    index("audit_violations_key_logged").on(table.sessionId, table.ruleId, table.violationKey, table.startedAt).where(sql`${table.logged} = 1`),
    // The same maxima for a repository's own audits, whose rows share the null session.
    index("audit_violations_repository_key").on(table.repositoryId, table.ruleId, table.violationKey, table.startedAt).where(sql`${table.sessionId} IS NULL`),
    // A violation's findings, whatever their owner: one index probe by its rule, checkout and key (decision 0793). It
    // holds the owner and attribution too, so the history's total, its tests of which finding a violation is shown by,
    // and a rule's unattributed violations, which the rollup leaves out, read the index alone.
    index("audit_violations_place").on(table.ruleId, table.workspaceRoot, table.violationKey, table.startedAt, table.sessionId,
      table.repositoryId, table.attribution),
  ],
);

/**
 * Per owner (a session, or with no session the repository `repository_id` names), rule and violation key: the latest
 * audit start that reported it, the latest that reported it `logged`, and the latest that reported it steered (not
 * `logged`) (`audit_violations`). A range `[since, now)` holds the violation exactly when `last_seen_at >= since`.
 * Unattributed violations (`AuditAttribution`) have no row: they stay out of the rule's figures.
 */
export const ruleViolationRollup = sqliteTable(
  "rule_violation_rollup",
  {
    sessionId: text("session_id"),
    ruleId: text("rule_id").notNull(),
    violationKey: text("violation_key").notNull(),
    lastSeenAt: integer("last_seen_at").notNull(),
    lastLoggedAt: integer("last_logged_at"),
    repositoryId: text("repository_id"),
    lastSteeredAt: integer("last_steered_at"),
  },
  table => [
    // One row per owner, rule and key: a session's, or with no session the repository's.
    uniqueIndex("rule_violation_rollup_session").on(table.sessionId, table.ruleId, table.violationKey).where(sql`${table.sessionId} IS NOT NULL`),
    uniqueIndex("rule_violation_rollup_repository").on(table.repositoryId, table.ruleId, table.violationKey).where(sql`${table.sessionId} IS NULL`),
    index("rule_violation_rollup_last_seen").on(table.lastSeenAt),
  ],
);

/** Each distinct `audits.rule_revisions_json`: audits mostly share a handful, so "audits that compiled rule X" is a join. */
export const auditRuleSets = sqliteTable("audit_rule_sets", {
  ruleSetId: integer("rule_set_id").primaryKey(),
  ruleRevisionsJson: text("rule_revisions_json").notNull().unique(),
});

/** The rule ids of one rule set. */
export const auditRuleSetRules = sqliteTable(
  "audit_rule_set_rules",
  {
    ruleSetId: integer("rule_set_id").notNull(),
    ruleId: text("rule_id").notNull(),
  },
  table => [primaryKey({ columns: [table.ruleSetId, table.ruleId] })],
);

/** The rule set each ongoing audit compiled, but an unattributed one's, which a rule's activity does not count. */
export const auditRuleSetUses = sqliteTable(
  "audit_rule_set_uses",
  {
    auditId: text("audit_id").primaryKey(),
    sessionId: text("session_id"),
    startedAt: integer("started_at").notNull(),
    ruleSetId: integer("rule_set_id").notNull(),
    repositoryId: text("repository_id"),
  },
  table => [
    index("audit_rule_set_uses_session_started").on(table.sessionId, table.startedAt, table.ruleSetId),
    index("audit_rule_set_uses_started").on(table.startedAt, table.ruleSetId),
  ],
);

/**
 * Scratch rows for one update of an audit's violations: the update trigger computes the audit's `audit_violations`
 * rows here, then changes only the rows that differ, so a running scan's cumulative `progress` writes cost their new
 * violations rather than all of them. Empty outside that trigger.
 */
export const auditViolationsStaging = sqliteTable(
  "audit_violations_staging",
  {
    auditId: text("audit_id").notNull(),
    ordinal: integer("ordinal").notNull(),
    sessionId: text("session_id"),
    startedAt: integer("started_at").notNull(),
    ruleId: text("rule_id"),
    violationKey: text("violation_key").notNull(),
    logged: integer("logged", { mode: "boolean" }).notNull(),
    repositoryId: text("repository_id"),
    attribution: text("attribution").$type<AuditAttribution>(),
    workspaceRoot: text("workspace_root"),
  },
  table => [primaryKey({ columns: [table.auditId, table.ordinal] })],
);

/** The derived audit history keyed by owner (a session, or the repository): the triggers on `audits` clear it along with the audits it came from. */
export const DERIVED_AUDIT_HISTORY_TABLES = [auditViolations, auditViolationsStaging, ruleViolationRollup, auditRuleSetUses] as const;

/**
 * How many failures an audit had beyond those `audits.failures_json` lists, which holds at most 20 per-file failures
 * besides those always listed; a row only for an audit that had more. A table of its own rather than a column of
 * `audits`: the DDL creates it in a database an earlier build made, which keeps its `audits` table as it was.
 */
export const auditUnlistedFailures = sqliteTable(
  "audit_unlisted_failures",
  {
    auditId: text("audit_id")
      .primaryKey()
      .references(() => audits.auditId, { onDelete: "cascade" }),
    count: integer("count").notNull(),
  },
  table => [check("audit_unlisted_failures_count", sql`${table.count} > 0`)],
);
export const auditSettings = sqliteTable("audit_settings", {
  workspaceRoot: text("workspace_root").primaryKey(),
  // `steerStrategy` is absent from rows saved before it existed; they read as `message`.
  settings: text("settings_json", { mode: "json" }).$type<{ scope: AuditScope; mode: AuditMode; steerStrategy?: SteerStrategy }>().notNull(),
  updatedAt: integer("updated_at").notNull(),
});

/** One repository audit lifecycle per workspace, retried only after a failed or interrupted attempt. */
export const repositoryAudits = sqliteTable("repository_audits", {
  workspaceRoot: text("workspace_root").primaryKey(),
  sessionId: text("session_id").notNull(),
  auditId: text("audit_id"),
  status: text("status", { enum: ["running", "completed", "failed", "interrupted"] as const }).notNull(),
  startedAt: integer("started_at").notNull(),
  finishedAt: integer("finished_at"),
  error: text("error"),
}, table => [
  check("repository_audits_status", sql`${table.status} IN ('running', 'completed', 'failed', 'interrupted')`),
]);

/** User-created audit requests are durable work items, claimed only by their owning session runtime. */
export const auditRequests = sqliteTable(
  "audit_requests",
  {
    id: text("id").primaryKey(),
    sessionId: text("session_id").notNull(),
    workspaceRoot: text("workspace_root").notNull(),
    scope: text("scope", { enum: AUDIT_SCOPES }).$type<AuditScope>().notNull(),
    mode: text("mode", { enum: AUDIT_MODES }).$type<AuditMode>().notNull(),
    paths: text("paths_json", { mode: "json" }).$type<string[]>().notNull(),
    status: text("status", { enum: ["queued", "running", "completed", "failed", "interrupted"] as const }).notNull(),
    createdAt: integer("created_at").notNull(),
    startedAt: integer("started_at"),
    finishedAt: integer("finished_at"),
    auditIds: text("audit_ids_json", { mode: "json" }).$type<string[]>().notNull(),
    error: text("error"),
  },
  table => [
    index("audit_requests_session_created").on(table.sessionId, table.createdAt, table.id),
    index("audit_requests_status").on(table.status),
    check("audit_requests_scope", sql`${table.scope} IN (${sql.raw(inList(AUDIT_SCOPES))})`),
    check("audit_requests_mode", sql`${table.mode} IN (${sql.raw(inList(AUDIT_MODES))})`),
    check("audit_requests_status_value", sql`${table.status} IN ('queued', 'running', 'completed', 'failed', 'interrupted')`),
    check("audit_requests_paths_json", sql`json_type(${table.paths}) = 'array'`),
    check("audit_requests_audit_ids_json", sql`json_type(${table.auditIds}) = 'array'`),
  ],
);

/** The resident runtime that owns delivery for an active session. */
export const policySessionOwners = sqliteTable("policy_session_owners", {
  sessionId: text("session_id").primaryKey(),
  delivery: text("delivery", { enum: ["background", "next-event"] as const }).notNull(),
  active: integer("active", { mode: "boolean" }).notNull(),
  processId: integer("process_id").notNull(),
  token: text("token").notNull(),
  updatedAt: integer("updated_at").notNull(),
});

/** Merge Assist's bookkeeping by key (`runtime/merge-assist/state.ts`): `conflicts:<checkout path>` holds a checkout's conflicts, `scan:<checkout path>` its last scan. */
export const mergeAssistState = sqliteTable("merge_assist_state", {
  key: text("key").primaryKey(),
  valueJson: text("value_json").notNull(),
  updatedAt: integer("updated_at"),
});

/** Rows an upgrade left out of the history it derived, in the order the steps reported them. */
export const upgradeNotices = sqliteTable("upgrade_notices", {
  id: integer("id").primaryKey(),
  message: text("message").notNull(),
  // A reset removes only the notices for rows it deletes, even for audits a later step moved to another owner.
  requestId: text("request_id").references(() => auditRequests.id, { onDelete: "cascade" }),
  auditId: text("audit_id").references(() => audits.auditId, { onDelete: "cascade" }),
});

/** The `migrations.ts` steps a file has run, by id. */
export const schemaMigrations = sqliteTable("schema_migrations", {
  id: text("id").primaryKey(),
  appliedAt: integer("applied_at").notNull(),
});

/**
 * Whether a row with an owning session (`session`) and repository (`repository`) is the repository's own, one no
 * session owns (the audit of an unattributed or shared violation, and the history derived from it), and that
 * repository is one of `repositoryIds`. The repository-scoped readers of the audit history (`scopedOwner` in `audit-store.ts`, and
 * `violationsOfSteers` in `session-store.ts`) share it, so a repository's delivered and declined figures count its
 * own rows exactly as its violations do. An empty list matches nothing.
 */
export function ownedByRepository(session: SQL | SQLiteColumn, repository: SQL | SQLiteColumn, repositoryIds: string | readonly string[]): SQL {
  return sql`(${session} IS NULL AND ${inRepositories(repository, repositoryIds)})`;
}

/** Whether `repository` is one of `repositoryIds`; an empty list matches nothing. */
export function inRepositories(repository: SQL | SQLiteColumn, repositoryIds: string | readonly string[]): SQL {
  const ids = typeof repositoryIds === "string" ? [repositoryIds] : [...repositoryIds];
  return ids.length === 0 ? sql`0` : sql`${repository} IN (${sql.join(ids.map(id => sql`${id}`), sql`, `)})`;
}

/** Scope for history reads (sessions, audits, violations, rule activity): repository ids and/or a canonical checkout path. */
export interface HistoryScope {
  readonly repositoryIds?: string | readonly string[] | undefined;
  readonly checkout?: string | undefined;
}

/** Whether `column` equals `root` or sits inside it (POSIX `/` or Windows `\`). */
function pathWithinCheckout(column: SQL | SQLiteColumn, root: string): SQL {
  const prefixLen = root.length + 1;
  return sql`(${column} = ${root} OR substr(${column}, 1, ${prefixLen}) IN (${`${root}/`}, ${`${root}\\`}))`;
}

/**
 * Whether a session belongs to the checkout at canonical `checkoutPath`:
 * 1. Its canonical `checkout_path` equals `checkoutPath` (the only match for sessions recorded under a checkout root,
 *    so a pruned nested worktree's historical sessions never leak into an enclosing checkout), OR
 * 2. Its `checkout_path` is `NULL` (opened before any recorded checkout matched it, or a legacy row) and its canonical
 *    fallback path (`coalesce(canonical_cwd, cwd)`) falls inside `checkoutPath` and not inside a deeper recorded
 *    checkout nested under `checkoutPath`, OR
 * 3. It ran an ongoing audit whose canonical `workspace_root` equals `checkoutPath`, OR
 * 4. It claimed (via `audit_claimants`) a repository-owned ongoing audit whose canonical `workspace_root` equals
 *    `checkoutPath` (keeping session counts, `sessions_list`, and `sessionsWithViolations` consistent).
 */
export function sessionInCheckout(checkoutPath: string): SQL {
  const fallbackPath = sql`coalesce(${sessions.canonicalCwd}, ${sessions.cwd})`;
  return sql`(${sessions.checkoutPath} = ${checkoutPath}
    OR (${sessions.checkoutPath} IS NULL AND ${pathWithinCheckout(fallbackPath, checkoutPath)} AND NOT EXISTS (
      SELECT 1 FROM ${checkouts} nested
      WHERE nested.checkout_path <> ${checkoutPath}
        AND length(nested.checkout_path) > ${checkoutPath.length}
        AND ${pathWithinCheckout(sql`nested.checkout_path`, checkoutPath)}
        AND (${fallbackPath} = nested.checkout_path
          OR substr(${fallbackPath}, 1, length(nested.checkout_path) + 1) IN (nested.checkout_path || '/', nested.checkout_path || '\\'))
    ))
    OR EXISTS (
      SELECT 1 FROM ${audits}
      WHERE ${audits.sessionId} = ${sessions.sessionId}
        AND ${audits.origin} = 'ongoing'
        AND ${audits.workspaceRoot} = ${checkoutPath}
    )
    OR EXISTS (
      SELECT 1 FROM ${auditClaimants} claim
      JOIN ${audits} claimed_audit ON claimed_audit.audit_id = claim.audit_id
      WHERE claim.session_id = ${sessions.sessionId}
        AND claimed_audit.session_id IS NULL
        AND claimed_audit.origin = 'ongoing'
        AND claimed_audit.workspace_root = ${checkoutPath}
    ))`;
}

/**
 * The ids of the sessions recorded under any of `repositoryIds` (a repository key, its aliases and the
 * clone ids of its checkouts), as a subquery for `session_id IN (...)`; `ended` narrows it to sessions
 * that have finished, and `checkout` narrows it to sessions belonging to that checkout.
 * An empty list matches nothing.
 */
export function sessionsOfRepository(
  repositoryIds: string | readonly string[],
  { ended = false, checkout }: { ended?: boolean; checkout?: string } = {},
): SQL {
  const ids = typeof repositoryIds === "string" ? [repositoryIds] : [...repositoryIds];
  const matches = ids.length === 0 ? sql`0` : inArray(sessions.repositoryId, ids);
  return sql`SELECT ${sessions.sessionId} FROM ${sessions} WHERE ${matches}${
    ended ? sql` AND ${sessions.endedAt} IS NOT NULL` : sql``
  }${checkout === undefined ? sql`` : sql` AND ${sessionInCheckout(checkout)}`}`;
}

/**
 * Subquery selecting `session_id`s matching `repositoryIds` and/or `checkout`; undefined when neither filters.
 */
export function sessionsMatchingScope(
  repositoryIds: string | readonly string[] | undefined,
  checkout?: string,
): SQL | undefined {
  if (repositoryIds !== undefined) return sessionsOfRepository(repositoryIds, checkout === undefined ? {} : { checkout });
  if (checkout === undefined) return undefined;
  return sql`SELECT ${sessions.sessionId} FROM ${sessions} WHERE ${sessionInCheckout(checkout)}`;
}

/**
 * Session history `rerail reset` deletes for every session of the repository, running or not.
 * `audit_result_pages`, `audit_unlisted_failures` and `audit_claimants` cascade with `audits`, and a stored rule
 * provenance goes with the last audit that names it (`audit-history.ts`); `sessions` and `policy_session_owners` lose
 * only ended sessions, so running ones keep recording.
 */
export const SESSION_HISTORY_TABLES = [events, workLinks, steerFeedback, audits, auditRequests, repositoryAudits, provenanceClaims] as const;

export type RuleRow = typeof rules.$inferSelect;
export type NewRuleRow = typeof rules.$inferInsert;
export type SessionRow = typeof sessions.$inferSelect;
export type EventRow = typeof events.$inferSelect;
export type WorkLinkRow = typeof workLinks.$inferSelect;
export type AuditRow = typeof audits.$inferSelect;
export type PresentationPreference = typeof presentationPreferences.$inferSelect;
export type PresentationPresence = PresentationPreference["presence"];
export type RuleCatalogIdentityRow = typeof ruleCatalogIdentities.$inferSelect;
