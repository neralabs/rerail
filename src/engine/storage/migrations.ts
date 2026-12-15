/**
 * The Rerail database's migration path. The Drizzle tables in `schema.ts` are the current shape: a new file
 * gets it from the generated DDL. An existing file reaches it through the steps below, run in list order the
 * next time a writer opens it.
 *
 * `PRAGMA user_version` is the file's compatibility floor: the oldest schema version a build must read to
 * open it. A build refuses a file whose floor is above its own `RERAIL_SCHEMA_VERSION`. A step raises the
 * floor only when an older build would misread the file after it. Older builds read a new nullable column,
 * table or index correctly, because Drizzle names the columns it reads and writes, so such a step sets no
 * `floor` and an older build keeps opening the file. Which steps a file has run is recorded in
 * `schema_migrations`; an id this build does not know (a newer build's step) is left alone.
 */
import { lstatSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { sql } from "drizzle-orm";
import { physicalPath } from "../catalog/checkout-control.js";
import { filePlacementInputs, fileText, isBareCommonDirectory, worktreeGitFolderGone } from "../catalog/checkouts/git-placement.js";
import type { RerailDatabase } from "./database.js";
import { schemaMigrations } from "./schema.js";

/** One change to the shape of an existing table. Ids and order never change once released. */
export interface Migration {
  /** Unique and stable: `schema_migrations` records it once the step has run. */
  readonly id: string;
  /**
   * The schema version a build must read to open the file after this step, for a change an older build
   * would misread (above `RERAIL_BASELINE_SCHEMA_VERSION`). Omitted for a change older builds read correctly.
   */
  readonly floor?: number;
  /**
   * Brings the file from the shape before this step to the shape after it, inside the open's write
   * transaction, where foreign keys are enforced and `PRAGMA foreign_keys` cannot change: a step that rebuilds a
   * table others reference keeps them valid (or sets `PRAGMA defer_foreign_keys`); `rebuildTable` is only for a
   * table nothing references. It must tolerate a table this step changes not existing yet: the generated DDL that
   * runs after the steps creates it in its current shape. `addColumn` and `rebuildTable` do both. A line for the
   * person, naming a damaged row the step left out, goes to `say`: the open writes it on its error output once its
   * transaction has committed, so a row is named once, and only by a step the file records as run.
   */
  up(database: RerailDatabase, say: (line: string) => void): void;
}

/** The step that keeps each rule provenance once; `rule-provenance-move.ts` moves what audits held before it. */
export const RULE_PROVENANCE_STEP = "audit-rule-provenance-once";

/**
 * The first schema version with a migration path. Files stamped 1 come from releases before it: 0.1.0-next.1 (main
 * before the migration path) wrote the baseline's shape without `schema_migrations`, and such a file is adopted at the
 * baseline (`database.ts`); 0.1.0-next.0 wrote another shape, which is refused, as is any file stamped 2 (development
 * builds only).
 */
export const RERAIL_BASELINE_SCHEMA_VERSION = 3;

/** This build's steps, oldest first. Append only. */
export const RERAIL_MIGRATIONS: readonly Migration[] = [
  {
    // Rule settings gain `suppressions` and `config_json`, and a row may set only those: the
    // `rule_settings_value` CHECK changes, which SQLite can only do by rebuilding the table.
    // No floor, by choice: builds at the baseline keep opening the file, so agent hosts on
    // different installed versions keep sharing the one database. They read only `on` and
    // `mode`: they ignore a row's `suppressions` and `config_json` (the rule runs with its
    // default options and honours suppression comments), and when one resets that rule's or
    // pack's on/off and mode, its `writeSetting` deletes the row and both values with it.
    id: "rule-settings-suppressions-config",
    up(database) {
      rebuildTable(
        database,
        "rule_settings",
        `CREATE TABLE \`rule_settings\` (
	\`owner_kind\` text NOT NULL,
	\`owner_id\` text NOT NULL,
	\`folder\` text DEFAULT '' NOT NULL,
	\`target_kind\` text NOT NULL,
	\`target_id\` text NOT NULL,
	\`on\` integer,
	\`mode\` text,
	\`suppressions\` text,
	\`config_json\` text,
	\`updated_at\` integer NOT NULL,
	PRIMARY KEY(\`owner_kind\`, \`owner_id\`, \`folder\`, \`target_kind\`, \`target_id\`),
	CONSTRAINT "rule_settings_owner_kind" CHECK("rule_settings"."owner_kind" IN ('repository', 'checkout')),
	CONSTRAINT "rule_settings_target_kind" CHECK("rule_settings"."target_kind" IN ('rule', 'pack')),
	CONSTRAINT "rule_settings_mode" CHECK("rule_settings"."mode" IS NULL OR "rule_settings"."mode" IN ('log', 'steer', 'block')),
	CONSTRAINT "rule_settings_suppressions" CHECK("rule_settings"."suppressions" IS NULL OR "rule_settings"."suppressions" IN ('honour', 'ignore')),
	CONSTRAINT "rule_settings_value" CHECK("rule_settings"."on" IS NOT NULL OR "rule_settings"."mode" IS NOT NULL OR "rule_settings"."suppressions" IS NOT NULL OR "rule_settings"."config_json" IS NOT NULL)
)`,
      );
    },
  },
  {
    // The derived audit history the dashboard reads (`audit-history.ts`), filled from the audits a file already
    // holds. Steps run before the DDL, so the tables and the backfill are written out here, frozen as this step
    // introduced them; the triggers that keep the tables current come with the DDL right after. An audit whose stored
    // violations or rule revisions do not read is left out of what they give and named (`sayHistoryLeftOut`). No floor:
    // an older build never reads these tables, and its writes to `audits` reach them through the triggers.
    id: "audit-history-derived-tables",
    up(database, say) {
      if (database.all(sql`SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'audits'`).length === 0) return;
      for (const statement of AUDIT_HISTORY_TABLES) database.run(sql.raw(statement));
      for (const statement of AUDIT_HISTORY_BACKFILL) database.run(sql.raw(statement));
      sayHistoryLeftOut(database, say);
    },
  },
  {
    // A repository's `follow_gitignore`, on by default, so files Git ignores leave its audits. No floor: an older
    // build never reads the column, and its inserts take the default.
    id: "repositories-follow-gitignore",
    up(database) {
      addColumn(database, "repositories", "follow_gitignore", "integer DEFAULT true NOT NULL");
    },
  },
  {
    // Rules created by you, and packs Rerail does not publish, ran in Log only until a person approved their content
    // (until `rule-approvals-retired`). The library rules a file already held were in force before approvals
    // existed, so each was recorded approved at the content it had; only new rules and later edits waited. Steps run
    // before the DDL, so the table is created here as this step introduced it. No floor: an older build never reads
    // the table, and runs every rule as before.
    id: "rule-approvals",
    up(database) {
      database.run(sql.raw(RULE_APPROVALS_TABLE));
      if (database.all(sql`SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'library_rules'`).length === 0) return;
      database.run(sql.raw(`INSERT OR IGNORE INTO rule_approvals (subject_kind, subject_id, digest, approved_at)
        SELECT 'rule', rule_id, payload_hash, updated_at FROM library_rules`));
    },
  },
  {
    // A violation that an audit in Log mode recorded is `logged` whatever its rule's mode, because that audit tells the
    // coding agent nothing. The three triggers that derive `audit_violations.logged` are dropped, and the DDL right
    // after creates them again with the audit's mode in it. The rows already derived are repaired, and so are their
    // rollup rows, whose triggers run on insert and delete but not on this update. No floor: an older build reads
    // `logged` as before, and it creates a trigger only when the trigger is missing, so it keeps these.
    id: "audit-violations-logged-by-audit-mode",
    up(database) {
      for (const trigger of ["audits_history_insert", "audits_history_violations_append", "audits_history_violations_update"])
        database.run(sql.raw(`DROP TRIGGER IF EXISTS \`${trigger}\``));
      if (database.all(sql`SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'audit_violations'`).length === 0) return;
      for (const statement of LOGGED_BY_AUDIT_MODE_REPAIR) database.run(sql.raw(statement));
    },
  },
  {
    // An audit names its rule provenance in `audit_rule_provenances`, which keeps each distinct one once, instead of
    // holding a copy in `rule_provenance_json` (221 KB for 767 rules, written again by every audited edit). Steps run
    // before the DDL, so the table is created here as this step introduced it; then the column. The audits a file
    // holds keep their provenance inline, where the audit store reads it, until the daemon moves it in short
    // transactions (`rule-provenance-move.ts`): moving it here would hold the open's write lock for the whole history
    // (about 10 s for 4,000 audits), and other writers fail once they have waited 5 s. No floor, by choice: builds at
    // the baseline keep opening the file, so agent hosts on different installed versions keep sharing it. An older
    // build writes its audits' provenance inline as before, and this build reads it there; for the audits this build
    // wrote or moved it reads `[]`, which only its audit API and remote sink show, as its dashboard reads no
    // provenance. The step records the last audit the file holds (`audit_rule_provenance_step`): the move takes the
    // audits up to that one, in the order they were recorded, whatever the clock read when each began. An older build
    // never reads that table.
    id: RULE_PROVENANCE_STEP,
    up(database) {
      if (database.all(sql`SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'audits'`).length === 0) return;
      for (const statement of AUDIT_RULE_PROVENANCES_TABLE) database.run(sql.raw(statement));
      addColumn(database, "audits", "rule_provenance_id", "integer");
      database.run(sql.raw("INSERT INTO audit_rule_provenance_step (last_audit_id) SELECT audit_id FROM audits ORDER BY rowid DESC LIMIT 1"));
    },
  },
  {
    // A repository's `merge_assist`, off by default: only a person turns Merge Assist on. No floor: an older build
    // never reads the column, and its inserts take the default. Its tables need no step; the DDL creates them.
    id: "repositories-merge-assist",
    up(database) {
      addColumn(database, "repositories", "merge_assist", "integer DEFAULT false NOT NULL");
    },
  },
  {
    // A rule setting's `origin`: `lint-config` for one the repository's lint config gave (set-up, `rerail packs
    // calibrate`), null for a person's or an agent's, which calibrating leaves alone. No floor: an older build never
    // reads the column. Its writes name only the columns it knows, so a row it inserts has no origin, and its upsert
    // of an existing row keeps the row's origin: a calibrated row an older build's dashboard changed still reads as
    // calibrated, and the next calibration may replace that change. Its delete takes the origin with the row.
    id: "rule-settings-origin",
    up(database) {
      addColumn(database, "rule_settings", "origin", "text");
    },
  },
  {
    // An audit's `origin`: `ongoing`, or `scan` for one someone asked for, whose violations the dashboard leaves out.
    // The four triggers that derive history from `audits` are dropped, and the DDL right after creates them again
    // skipping scans. The scans a file already holds are marked where it still names them (`markRecordedScans`), and a
    // scan request whose stored audit ids do not read is left out and named (`markRequestedScans`). No floor: an older
    // build never reads the column, its inserts take the default, and it creates a trigger only when the trigger is
    // missing, so it keeps these.
    id: "audits-origin",
    up(database, say) {
      for (const trigger of ["audits_history_insert", "audits_history_violations_append", "audits_history_violations_update", "audits_history_rule_set_update"])
        database.run(sql.raw(`DROP TRIGGER IF EXISTS \`${trigger}\``));
      addColumn(database, "audits", "origin", `text DEFAULT 'ongoing' NOT NULL CONSTRAINT "audits_origin" CHECK("audits"."origin" IN ('ongoing', 'scan'))`);
      markRecordedScans(database, say);
    },
  },
  {
    // A rule's `title`, of either kind, which the dashboard shows. No floor: an older build never reads the column; its
    // inserts leave it null, and its updates of a row keep the title the row had.
    id: "rules-title",
    up(database) {
      addColumn(database, "rules", "title", "text");
    },
  },
  {
    // An audit may belong to the repository instead of a session: a change the walk of the other worktrees found that
    // no session made is recorded once, under the repository, with no `session_id` (`audits.repository_id`,
    // `audits.recorded_by`). `session_id` loses its NOT NULL in `audits` and the derived tables, and the derived tables
    // gain the owner's `repository_id`. The history triggers are dropped first, so no rename rewrites them, and the DDL
    // right after creates them again matching either owner. `audits` is not rebuilt: its rows are large (1.5 GB for
    // 6,000 audits), and copying them and building its indexes again held the open's write lock for 18 s, where other
    // writers give up after 5 s. Its new columns are added in place, and its NOT NULL is dropped in place
    // (`dropNotNull`). The derived tables' rows are small, so they are rebuilt. No floor: an older build writes
    // audits with a session as before, which the new triggers derive as before; its repository-scoped reads match
    // `session_id IN (...)` and so leave the repository's audits out, and it creates a trigger only when the trigger
    // is missing, so it keeps these. Its unscoped reads return them with no session, and its dashboard reads unscoped
    // while it knows no repository: there its History by rule and rule panel fail on such a violation (they read every
    // violation's session id). A floor would lock that build out of the file instead, its hooks included.
    id: "audits-repository-owner",
    up(database) {
      for (const trigger of AUDIT_HISTORY_TRIGGERS) database.run(sql.raw(`DROP TRIGGER IF EXISTS \`${trigger}\``));
      addColumn(database, "audits", "repository_id", "text");
      addColumn(database, "audits", "recorded_by", "text");
      dropNotNull(database, "audits", "`session_id` text NOT NULL");
      for (const [table, ddl] of OWNED_HISTORY_TABLES) rebuildTable(database, table, ddl);
    },
  },
  {
    id: "analysis-scope-release-retry",
    up(database) {
      addColumn(database, "analysis_scope_releases", "next_attempt_at", "integer DEFAULT 0 NOT NULL");
    },
  },
  {
    id: "analysis-scope-probe-failures",
    up(database) {
      addColumn(database, "analysis_scope_release_probes", "attempts", "integer DEFAULT 0 NOT NULL");
      addColumn(database, "analysis_scope_release_probes", "last_error", "text");
    },
  },
  {
    // Rule approval is gone: every rule and pack runs as it is set, and a copy of a rule switches the original off
    // where it is added when it is made (`copyRerailRuleToLibrary`), not at its first approval. A copy that was still
    // waiting for that first approval (no approval recorded for it since it was created) switches its original off
    // here, wherever it is added, as that approval would have, so the copy and its original do not both run. The
    // setting is a person's (no origin), so calibrating the lint config never turns the original back on.
    // `rule_approvals` stays, unread: an older build sharing the file still reads it. No floor: an older build reads
    // these settings as before, and runs the copy in Log until someone approves it there.
    id: "rule-approvals-retired",
    up(database) {
      const tables = sql`SELECT 1 FROM sqlite_master WHERE type = 'table'
        AND name IN ('library_rules', 'rule_approvals', 'rule_attachments', 'rule_settings')`;
      if (database.all(tables).length < 4) return;
      database.run(sql`INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, \`on\`, mode, updated_at)
        SELECT 'repository', a.repository_key, a.folder, 'rule', l.copied_from_rule_id, 0, NULL, ${Date.now()}
        FROM library_rules l JOIN rule_attachments a ON a.source_kind = 'library_rule' AND a.source_id = l.rule_id
        WHERE l.copied_from_rule_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM rule_approvals r
          WHERE r.subject_kind = 'rule' AND r.subject_id = l.rule_id AND r.approved_at >= l.created_at)
        ON CONFLICT (owner_kind, owner_id, folder, target_kind, target_id) DO UPDATE SET \`on\` = 0, origin = NULL, updated_at = excluded.updated_at`);
    },
  },
  {
    // Attribution (docs/attribution-registry.md): an audit's `attribution` and `log_reason`, the derived violations'
    // copy of the attribution, the rollup's `last_steered_at` (a violation steered anywhere counts as steered, #1031),
    // and a session's lineage (`dispatched_by_*`). `audit_claimants` and `provenance_claims` are new tables, which the
    // DDL creates. `audits` is not rebuilt (see `audits-repository-owner`): its columns are added in place. The history
    // triggers are dropped, and the DDL right after creates them again carrying the attribution and leaving
    // unattributed violations out of the rollup. The changes the walk of other worktrees found no session made become
    // `unattributed`, and what was derived from them is repaired (`UNATTRIBUTED_REPAIR`): the ongoing audits no session
    // owns, and those an older build recorded as a session's own, in Log, in a checkout other than the session's
    // (`OTHER_WORKTREE_AUDITS`), which move to the repository as this build records an unattributed change (#1034). A
    // session's Log audit of another writer's change in its own checkout cannot be told apart, and stays null. No floor:
    // an older build never reads the new columns or tables, its audits take a null attribution, which counts as before,
    // and it creates a trigger only when the trigger is missing, so it keeps these.
    id: "audit-attribution",
    up(database) {
      for (const trigger of AUDIT_HISTORY_TRIGGERS) database.run(sql.raw(`DROP TRIGGER IF EXISTS \`${trigger}\``));
      addColumn(database, "audits", "attribution",
        `text CONSTRAINT "audits_attribution" CHECK("audits"."attribution" IN ('writer', 'tie', 'unattributed'))`);
      addColumn(database, "audits", "log_reason",
        `text CONSTRAINT "audits_log_reason" CHECK("audits"."log_reason" IN ('rule', 'approval', 'unattributed', 'rewind'))`);
      addColumn(database, "audit_violations", "attribution", "text");
      addColumn(database, "audit_violations_staging", "attribution", "text");
      addColumn(database, "rule_violation_rollup", "last_steered_at", "integer");
      addColumn(database, "sessions", "dispatched_by_session_id", "text");
      addColumn(database, "sessions", "dispatched_by_agent_id", "text");
      const tables = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`).map(row => row.name));
      if (!tables.has("audits")) return;
      const history = ["audit_violations", "audit_rule_set_uses", "rule_violation_rollup"].every(table => tables.has(table));
      if (tables.has("sessions") && tables.has("checkouts")) {
        database.run(sql.raw(OTHER_WORKTREE_AUDITS));
        // Only the owner and attribution columns change, to values their CHECKs take: the rows' own CHECKs, which a
        // damaged row fails, have nothing to say about them.
        withoutRowChecks(database, () => database.run(sql.raw(MOVE_OTHER_WORKTREE_AUDITS)));
        if (history) for (const statement of OTHER_WORKTREE_REPAIR) database.run(sql.raw(statement));
        database.run(sql.raw("DROP TABLE temp.other_worktree_audits"));
      }
      // Only the new column changes, and its value meets its CHECK, as above.
      withoutRowChecks(database, () => database.run(sql.raw(MARK_UNATTRIBUTED_AUDITS)));
      if (history) for (const statement of UNATTRIBUTED_REPAIR) database.run(sql.raw(statement));
    },
  },
  {
    // A library rule's `changed_by_agent`: whether a coding agent wrote it as it is now, so such a JSON code rule runs on
    // no file named like one holding secrets. Rules the file holds were written before the record, and are taken as a
    // person's. No floor: an older build never reads the column, and its inserts take the default.
    id: "library-rules-changed-by-agent",
    up(database) {
      addColumn(database, "library_rules", "changed_by_agent", "integer DEFAULT false NOT NULL");
    },
  },
  {
    // A checkout's `accepted`: false for one a recording no person asked for filed under a repository Rerail already
    // knew by its remote, or by a clone id no recorded checkout's Git lists it under, which a coding agent in the folder
    // can set; such a checkout places no coding agent in that repository until a person accepts it. `accepted_by_person`:
    // a person recorded or accepted it. The checkouts a file holds were recorded before the record, and are taken as a
    // person's. No floor: an older build never reads the columns, and its inserts take the defaults, not accepted, so a
    // checkout it records places no coding agent until a person runs this build's rerail start there.
    id: "checkouts-accepted",
    up(database) {
      addColumn(database, "checkouts", "accepted", "integer DEFAULT false NOT NULL");
      addColumn(database, "checkouts", "accepted_by_person", "integer DEFAULT false NOT NULL");
      const hasCheckouts = database.all(sql`SELECT 1 FROM pragma_table_info('checkouts')`).length > 0;
      if (hasCheckouts) database.run(sql`UPDATE checkouts SET accepted = true, accepted_by_person = true`);
    },
  },
  {
    // One violation is a rule broken at one place in one checkout (decision 0793), so each derived violation carries
    // its audit's `workspace_root`, copied by audit id, and is indexed by rule, checkout and key (`audit_violations_place`),
    // which counts the unattributed ones too, so `audit_violations_unattributed` goes. The history triggers are dropped,
    // and the DDL right after creates them again carrying the checkout. No floor: an older build never reads the column;
    // it creates a trigger only when the trigger is missing, so it keeps these, which fill the column for the audits it
    // records too. Its DDL creates the old unattributed index again, which costs only that index's upkeep.
    id: "audit-violations-checkout",
    up(database) {
      for (const trigger of AUDIT_HISTORY_TRIGGERS) database.run(sql.raw(`DROP TRIGGER IF EXISTS \`${trigger}\``));
      addColumn(database, "audit_violations", "workspace_root", "text");
      addColumn(database, "audit_violations_staging", "workspace_root", "text");
      database.run(sql.raw("DROP INDEX IF EXISTS `audit_violations_unattributed`"));
      const tables = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`).map(row => row.name));
      if (!tables.has("audit_violations") || !tables.has("audits")) return;
      database.run(sql`UPDATE audit_violations SET workspace_root = (SELECT audits.workspace_root FROM audits WHERE audits.audit_id = audit_violations.audit_id)`);
    },
  },
  {
    // A checkout's `main`: true for a clone's own checkout (Git's `RepositoryIdentityLocation.main`) or a folder outside
    // Git; false for a linked worktree. Persisted on `checkouts` so a linked worktree cannot promote itself by deleting
    // `.git`, and so `checkout_rule_files` reads `repository_key` and `main` directly from `checkouts`. No floor: an
    // older build never reads `main`, and its inserts take `false` (safe default).
    id: "checkouts-main",
    up(database) {
      addColumn(database, "checkouts", "main", "integer DEFAULT false NOT NULL");
      const tables = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`).map(row => row.name));
      if (!tables.has("checkouts")) return;
      const rows = database.all<{ checkout_path: string }>(sql`SELECT checkout_path FROM checkouts`);
      for (const row of rows) {
        try {
          if (!statSync(row.checkout_path).isDirectory()) continue;
          const inputs = filePlacementInputs(row.checkout_path);
          let isMain: boolean;
          if (inputs !== undefined) {
            // Matches Git's `commonDirectory === gitDirectory`: regular clones, submodules and `--separate-git-dir`
            // clones have no `commondir` file (`linkedCommon === undefined`); linked worktrees do.
            isMain = inputs.linkedCommon === undefined;
          } else if (worktreeGitFolderGone(row.checkout_path)) {
            isMain = false;
          } else {
            let gitIsFile = false;
            try {
              gitIsFile = lstatSync(join(row.checkout_path, ".git")).isFile();
            } catch {
              gitIsFile = false;
            }
            isMain = !gitIsFile;
          }
          if (isMain) {
            database.run(sql`UPDATE checkouts SET main = true WHERE checkout_path = ${row.checkout_path}`);
          }
        } catch {
          // Off-disk checkout stays false (automatic recording promotes it when Git confirms it is main).
        }
      }
    },
  },
  {
    // Each session's canonical checkout root (`checkoutRealpath`), indexed for fast, cross-platform checkout filtering
    // (avoiding raw `cwd` case/symlink mismatches on Windows and macOS). Backfills existing rows using `physicalPath`
    // against recorded checkouts. No floor: an older build never reads the column and inserts NULL.
    id: "sessions-checkout-path",
    up(database) {
      addColumn(database, "sessions", "checkout_path", "text");
      const tables = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`).map(row => row.name));
      if (!tables.has("sessions")) return;
      const checkoutLookup = new Map<string, string>();
      if (tables.has("checkouts")) {
        for (const row of database.all<{ checkout_path: string }>(sql`SELECT checkout_path FROM checkouts`)) {
          const normalized = resolve(row.checkout_path);
          checkoutLookup.set(process.platform === "win32" ? normalized.toLowerCase() : normalized, row.checkout_path);
        }
      }
      const matchCheckout = (real: string): string => {
        for (let current = resolve(real); ; current = dirname(current)) {
          const hit = checkoutLookup.get(process.platform === "win32" ? current.toLowerCase() : current);
          if (hit !== undefined) return hit;
          const parent = dirname(current);
          if (parent === current) return real;
        }
      };
      const cwds = database.all<{ cwd: string }>(sql`SELECT DISTINCT cwd FROM sessions WHERE checkout_path IS NULL`);
      const update = database.$client.prepare("UPDATE sessions SET checkout_path = ? WHERE checkout_path IS NULL AND cwd = ?");
      for (const { cwd } of cwds) {
        update.run(matchCheckout(physicalPath(cwd)), cwd);
      }
    },
  },
  {
    // Backfills `checkouts.main = true` for existing person-accepted bare-clone checkouts (`git clone --bare` +
    // `git worktree add`) that have no on-disk `main = true` working checkout yet. Pure-FS (zero Git subprocesses):
    // verifies `core.bare` via `isBareCommonDirectory`, prefers the on-disk worktree checked out on `commonDir/HEAD`,
    // else the earliest `created_at` row. No floor: an older build ignores `main`.
    id: "checkouts-bare-main",
    up(database) {
      const tables = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`).map(row => row.name));
      if (!tables.has("checkouts")) return;
      const rows = database.all<{
        checkout_path: string;
        clone_id: string;
        accepted: number;
        accepted_by_person: number;
        main: number;
        created_at: number;
      }>(sql`SELECT checkout_path, clone_id, accepted, accepted_by_person, main, created_at FROM checkouts ORDER BY created_at ASC, checkout_path ASC`);
      const byClone = new Map<string, typeof rows>();
      for (const row of rows) {
        const list = byClone.get(row.clone_id);
        if (list === undefined) byClone.set(row.clone_id, [row]);
        else list.push(row);
      }
      const headText = (gitFolder: string): string | undefined => {
        const read = fileText(join(gitFolder, "HEAD"));
        return read === undefined || read === "none" ? undefined : read.text.trim();
      };
      for (const cloneRows of byClone.values()) {
        const bareCandidates: Array<{ readonly path: string; readonly gitFolder: string; readonly commonDir: string }> = [];
        for (const row of cloneRows) {
          if (row.accepted !== 1 || row.accepted_by_person !== 1) continue;
          try {
            if (!lstatSync(row.checkout_path).isDirectory()) continue;
          } catch {
            continue;
          }
          const inputs = filePlacementInputs(row.checkout_path);
          if (inputs === undefined || inputs.linkedCommon === undefined || !isBareCommonDirectory(inputs.realCommon)) continue;
          bareCandidates.push({ path: row.checkout_path, gitFolder: inputs.gitFolder, commonDir: inputs.realCommon });
        }
        if (bareCandidates.length === 0) continue;
        const commonDir = bareCandidates[0]!.commonDir;
        const hasExistingMain = cloneRows.some(row => {
          if (row.accepted !== 1 || row.main !== 1 || row.checkout_path === commonDir) return false;
          try {
            return lstatSync(row.checkout_path).isDirectory();
          } catch {
            return false;
          }
        });
        if (hasExistingMain) continue;
        const bareHead = headText(commonDir);
        const headMatch = bareHead !== undefined && bareHead.startsWith("ref: ")
          ? bareCandidates.find(candidate => candidate.commonDir === commonDir && headText(candidate.gitFolder) === bareHead)
          : undefined;
        const winner = headMatch ?? bareCandidates[0]!;
        database.run(sql`UPDATE checkouts SET main = true WHERE checkout_path = ${winner.path}`);
      }
    },
  },
  {
    // Stores `physicalPath(cwd)` for sessions opened before any recorded checkout matched them, so
    // `sessionInCheckout`'s `checkout_path IS NULL` fallback preserves canonical Windows case and macOS symlinks
    // without letting pruned nested checkouts' historical `checkout_path` rows leak into an enclosing checkout.
    // No floor: an older build ignores the column and inserts NULL.
    id: "sessions-canonical-cwd",
    up(database) {
      addColumn(database, "sessions", "canonical_cwd", "text");
    },
  },
  {
    // An audit's `origin` says where the change it checks came from (#1617): `agent`, `git` (its operation in
    // `git_operation`), `rerail`, `unknown`, or `none` for a failure that checked no change, as well as `scan`. Audits
    // recorded before keep `ongoing`, which reads as a change recorded before Rerail kept where it came from: no row is
    // rewritten, and the CHECK is widened in place (`widenCheck`), so the step takes no longer on a large history. Raises
    // the floor: an older build counts and lists only `ongoing` audits as the session's work (its history triggers, the
    // checkout filter, its remote sink), so it would leave out every audit this one records.
    id: "audit-origin-sources",
    floor: RERAIL_BASELINE_SCHEMA_VERSION + 1,
    up(database) {
      widenCheck(database, "audits", `CHECK("audits"."origin" IN ('ongoing', 'scan'))`,
        `CHECK("audits"."origin" IN ('ongoing', 'scan', 'agent', 'git', 'rerail', 'unknown', 'none'))`);
      addColumn(database, "audits", "git_operation", "text");
    },
  },
  {
    // Unattributed violations count in a rule's figures (#1617). The history triggers are dropped, and the DDL right
    // after creates them again counting them; what was derived while they did not is filled in
    // (`UNATTRIBUTED_COUNTED`). No floor of its own: `audit-origin-sources` before it raises the floor, so no build that
    // reads the rollup and rule-set uses without unattributed audits opens the file after this step.
    id: "audit-unattributed-counted",
    up(database) {
      for (const trigger of AUDIT_HISTORY_TRIGGERS) database.run(sql.raw(`DROP TRIGGER IF EXISTS \`${trigger}\``));
      const tables = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`).map(row => row.name));
      const derived = ["audits", "audit_violations", "audit_rule_sets", "audit_rule_set_uses", "rule_violation_rollup"];
      if (!derived.every(table => tables.has(table))) return;
      for (const statement of UNATTRIBUTED_COUNTED) database.run(sql.raw(statement));
    },
  },
  {
    // A claimant's evidence (#1617): why its agent claims the audit's change (`basis`), and the tool call that does
    // (`tool_call_id`). Claimants recorded before keep null: no row is rewritten. No floor: an older build never reads
    // the columns, and its inserts leave them null.
    id: "audit-claimant-evidence",
    up(database) {
      addColumn(database, "audit_claimants", "basis",
        `text CONSTRAINT "audit_claimants_basis" CHECK("audit_claimants"."basis" IN ('tool-call', 'edit-tool', 'command-target', 'in-checkout', 'reached-in', 'declared'))`);
      addColumn(database, "audit_claimants", "tool_call_id", "text");
    },
  },
];

/**
 * `audits-origin`: marks the scans a file recorded before audits had an origin, and removes what was derived from them
 * (`SCAN_HISTORY_REPAIR`). Those are the audits its scan requests name (`audit_ids_json`) and the one each checkout's
 * `repository_audits` row names now. That row keeps one audit id: a scan request finished later, or a retry of an
 * interrupted or failed first repository audit, replaced it, and the first audit it named stays `ongoing`. Nothing
 * else tells such an audit apart: an ongoing audit of the repository scope looks the same.
 */
function markRecordedScans(database: RerailDatabase, say: (line: string) => void): void {
  const tables = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`).map(row => row.name));
  if (!tables.has("audits")) return;
  if (tables.has("audit_requests")) markRequestedScans(database, say);
  if (tables.has("repository_audits")) database.run(sql.raw(MARK_REPOSITORY_AUDIT_SCANS));
  if (tables.has("audit_violations")) for (const statement of SCAN_HISTORY_REPAIR) database.run(sql.raw(statement));
}

/**
 * `audits-origin`: the audits `rerail scan --session` (an audit request) recorded are scans. A request whose stored audit
 * ids are no JSON array (`isJsonArray`) is left out, and named on the error output of the process whose open runs the
 * step: `daemon.log` in the daemon. The audits it ran stay in the session's history, as before the step, and stay there
 * once the row is mended, since the step runs once.
 */
function markRequestedScans(database: RerailDatabase, say: (line: string) => void): void {
  database.run(sql.raw(MARK_REQUESTED_SCANS));
  const file = database.$client.name;
  for (const request of unreadRows(database, "audit_requests", "audit_ids_json", "id || ' of session ' || session_id")) {
    say(`rerail: ${file}: marking the scans recorded before this Rerail's upgrade leaves out scan request ${request}: `
      + "the audit_ids_json of its audit_requests row is not a JSON array, which only a damaged file or a hand edit leaves, so "
      + "the audits it ran stay in the session's history, even once the row is mended.\n");
  }
}

/** `markRequestedScans`' mark, over the requests whose audit ids are a JSON array (`listOrNone`). */
const MARK_REQUESTED_SCANS = `UPDATE audits SET origin = 'scan' WHERE audit_id IN (
    SELECT requested.value FROM audit_requests request, json_each(${listOrNone("request.audit_ids_json")}) requested)`;

/**
 * `audit-history-derived-tables`: names each audit whose violations or rule revisions its backfill read as no items (no
 * JSON array, `isJsonArray`), as `markRequestedScans` names a request. The history then holds none of its violations,
 * or none of the rules it ran; its own row is left as it is.
 */
function sayHistoryLeftOut(database: RerailDatabase, say: (line: string) => void): void {
  const file = database.$client.name;
  const lists = [["violations_json", "the violations of audit"], ["rule_revisions_json", "the rules run by audit"]] as const;
  for (const [column, what] of lists) {
    for (const auditId of unreadRows(database, "audits", column, "audit_id")) {
      say(`rerail: ${file}: filling the violation history from the audits recorded before this Rerail's upgrade leaves `
        + `out ${what} ${auditId}: the ${column} of its audits row is not a JSON array, which only a damaged file or a hand edit leaves.\n`);
    }
  }
}

/**
 * Whether the text the SQL expression `value` gives is a JSON array, in SQL that never fails its statement: `json_valid`
 * comes first, since `json_type` and `json_each` fail the whole statement on text that is not JSON. Only a damaged file
 * or a hand edit leaves such text where Rerail stores a list, and a step whose statement failed on it failed the open,
 * at every open, since a failed step runs again. A step reads such a list as no items (`listOrNone`) and names its row
 * (`unreadRows`) instead, so the row costs its own entries, as `stored-list.ts` has readers do. The rule provenance move
 * tests the text of an audit's provenance the same way (`holdable`).
 */
function isJsonArray(value: string): string {
  return `CASE WHEN json_valid(${value}) THEN json_type(${value}) = 'array' ELSE 0 END`;
}

/** The text the SQL expression `value` gives where it is a JSON array (`isJsonArray`), else null, which `json_each` reads as no items. */
function listOrNone(value: string): string {
  return `CASE WHEN ${isJsonArray(value)} THEN ${value} END`;
}

/**
 * What `nameSql` gives for each row of `table` whose `column` holds no JSON array (`isJsonArray`). `table` and `column`
 * are checked as identifiers; `nameSql` is a trusted SQL expression over the row, which each caller writes as a literal,
 * and goes into the statement as it is.
 */
function unreadRows(database: RerailDatabase, table: string, column: string, nameSql: string): string[] {
  return database.all<{ name: string }>(sql.raw(`SELECT ${nameSql} AS name FROM ${identifier(table)} WHERE NOT ${isJsonArray(identifier(column))}`))
    .map(row => row.name);
}

/** `audits-origin`: the first repository audit each checkout's row still names is a scan. */
const MARK_REPOSITORY_AUDIT_SCANS = `UPDATE audits SET origin = 'scan'
    WHERE audit_id IN (SELECT audit_id FROM repository_audits WHERE audit_id IS NOT NULL)`;

/**
 * `audits-origin`'s repair: the derived rows of the audits it marked scans go, and the rollup rows of their violations
 * are recomputed from the sightings left (or dropped). It recomputes them itself: the rollup triggers are missing when
 * this open's `audit-history-derived-tables` filled the tables.
 */
const SCAN_HISTORY_REPAIR: readonly string[] = [
  `CREATE TEMP TABLE scan_violation_keys AS
    SELECT DISTINCT violation.session_id, violation.rule_id, violation.violation_key
    FROM audits audit JOIN audit_violations violation ON violation.audit_id = audit.audit_id
    WHERE audit.origin = 'scan' AND violation.rule_id IS NOT NULL`,
  "DELETE FROM audit_violations WHERE audit_id IN (SELECT audit_id FROM audits WHERE origin = 'scan')",
  "DELETE FROM audit_rule_set_uses WHERE audit_id IN (SELECT audit_id FROM audits WHERE origin = 'scan')",
  `DELETE FROM rule_violation_rollup
    WHERE (session_id, rule_id, violation_key) IN (SELECT session_id, rule_id, violation_key FROM temp.scan_violation_keys)`,
  `INSERT INTO rule_violation_rollup (session_id, rule_id, violation_key, last_seen_at, last_logged_at)
    SELECT kept.session_id, kept.rule_id, kept.violation_key, max(kept.started_at), max(CASE WHEN kept.logged = 1 THEN kept.started_at END)
    FROM temp.scan_violation_keys scanned
    JOIN audit_violations kept
      ON kept.session_id = scanned.session_id AND kept.rule_id = scanned.rule_id AND kept.violation_key = scanned.violation_key
    GROUP BY kept.session_id, kept.rule_id, kept.violation_key`,
  "DROP TABLE temp.scan_violation_keys",
];

/** `audit-attribution`: the ongoing audits no session owns are unattributed. */
const MARK_UNATTRIBUTED_AUDITS = `UPDATE audits SET attribution = 'unattributed'
    WHERE session_id IS NULL AND origin = 'ongoing' AND attribution IS NULL`;

/**
 * `audit-attribution`: the ongoing Log audits an older build recorded as a session's own in a checkout other than the
 * session's, each with its session and the repository that owns it now (the checkout's, else the session's). Each open
 * session then audited the other worktrees of its repository in Log as its own (#1034). The session's checkout is the
 * recorded checkout holding its folder, the deepest one; a session whose folder no recorded checkout holds is left
 * alone. Checkouts are compared, so a worktree nested under the session's folder (`.claude/worktrees/…`) is another
 * checkout, and one holding the session's folder, which the session works in, is not.
 */
const OTHER_WORKTREE_AUDITS = `CREATE TEMP TABLE other_worktree_audits AS
  -- Once per session: inlined, each audit's row would look its session's checkout up again.
  WITH homes AS MATERIALIZED (
    SELECT session.session_id, session.cwd, session.repository_id, (
      SELECT home.checkout_path FROM checkouts home
      WHERE session.cwd = home.checkout_path OR substr(session.cwd, 1, length(home.checkout_path) + 1) IN (home.checkout_path || '/', home.checkout_path || '\\')
      ORDER BY length(home.checkout_path) DESC LIMIT 1
    ) AS home
    FROM sessions session
  )
  SELECT audit.audit_id, audit.session_id, coalesce(owner.repository_key, homes.repository_id) AS repository_id
  FROM audits audit
  JOIN homes ON homes.session_id = audit.session_id AND homes.home IS NOT NULL
  LEFT JOIN checkouts owner ON owner.checkout_path = audit.workspace_root
  WHERE audit.origin = 'ongoing' AND audit.mode = 'log' AND audit.attribution IS NULL
    AND audit.workspace_root <> homes.home AND audit.workspace_root <> homes.cwd
    AND substr(homes.cwd, 1, length(audit.workspace_root) + 1) NOT IN (audit.workspace_root || '/', audit.workspace_root || '\\')
    AND coalesce(owner.repository_key, homes.repository_id) IS NOT NULL`;

/** Moves each audit of `other_worktree_audits` to its repository, unattributed, recorded by the session that ran it. */
const MOVE_OTHER_WORKTREE_AUDITS = `UPDATE audits SET session_id = NULL, repository_id = moved.repository_id, recorded_by = moved.session_id,
    attribution = 'unattributed', log_reason = 'unattributed'
  FROM temp.other_worktree_audits moved WHERE audits.audit_id = moved.audit_id`;

/**
 * The derived violations of the audits `MOVE_OTHER_WORKTREE_AUDITS` moved go with them, and each of their sessions'
 * rollup rows of those keys is recomputed from the sightings that still count (or dropped). `UNATTRIBUTED_REPAIR`
 * then drops their rule sets' uses and recomputes the repository's rows.
 */
const OTHER_WORKTREE_REPAIR: readonly string[] = [
  `CREATE TEMP TABLE other_worktree_keys AS
    SELECT DISTINCT violation.session_id, violation.rule_id, violation.violation_key
    FROM audit_violations violation JOIN temp.other_worktree_audits moved ON moved.audit_id = violation.audit_id
    WHERE violation.rule_id IS NOT NULL AND violation.session_id IS NOT NULL`,
  `UPDATE audit_violations SET session_id = NULL, repository_id = moved.repository_id, attribution = 'unattributed'
    FROM temp.other_worktree_audits moved WHERE audit_violations.audit_id = moved.audit_id`,
  `DELETE FROM rule_violation_rollup WHERE session_id IS NOT NULL
    AND (session_id, rule_id, violation_key) IN (SELECT session_id, rule_id, violation_key FROM temp.other_worktree_keys)`,
  `INSERT INTO rule_violation_rollup (session_id, rule_id, violation_key, last_seen_at, last_logged_at)
    SELECT kept.session_id, kept.rule_id, kept.violation_key, max(kept.started_at), max(CASE WHEN kept.logged = 1 THEN kept.started_at END)
    FROM temp.other_worktree_keys moved
    JOIN audit_violations kept
      ON kept.session_id = moved.session_id AND kept.rule_id = moved.rule_id AND kept.violation_key = moved.violation_key
        AND kept.attribution IS NOT 'unattributed'
    GROUP BY kept.session_id, kept.rule_id, kept.violation_key`,
  "DROP TABLE temp.other_worktree_keys",
];

/**
 * `audit-attribution`'s repair: the derived violations of the audits it marked take their attribution, their rule sets'
 * uses go, and each repository rollup row of their keys is recomputed from the sightings that count (or dropped); then
 * every rollup row takes its latest steered sighting. It does the rollup's work itself: the triggers are dropped.
 */
const UNATTRIBUTED_REPAIR: readonly string[] = [
  `UPDATE audit_violations SET attribution = 'unattributed'
    WHERE session_id IS NULL AND audit_id IN (SELECT audit_id FROM audits WHERE attribution = 'unattributed')`,
  "DELETE FROM audit_rule_set_uses WHERE audit_id IN (SELECT audit_id FROM audits WHERE attribution = 'unattributed')",
  `CREATE TEMP TABLE unattributed_violation_keys AS
    SELECT DISTINCT repository_id, rule_id, violation_key FROM audit_violations
    WHERE attribution = 'unattributed' AND rule_id IS NOT NULL`,
  `DELETE FROM rule_violation_rollup WHERE session_id IS NULL
    AND (repository_id, rule_id, violation_key) IN (SELECT repository_id, rule_id, violation_key FROM temp.unattributed_violation_keys)`,
  `INSERT INTO rule_violation_rollup (session_id, rule_id, violation_key, last_seen_at, last_logged_at, repository_id)
    SELECT NULL, kept.rule_id, kept.violation_key, max(kept.started_at), max(CASE WHEN kept.logged = 1 THEN kept.started_at END), kept.repository_id
    FROM temp.unattributed_violation_keys unattributed
    JOIN audit_violations kept
      ON kept.session_id IS NULL AND kept.repository_id = unattributed.repository_id AND kept.rule_id = unattributed.rule_id
        AND kept.violation_key = unattributed.violation_key AND kept.attribution IS NOT 'unattributed'
    GROUP BY kept.repository_id, kept.rule_id, kept.violation_key`,
  "DROP TABLE temp.unattributed_violation_keys",
  `UPDATE rule_violation_rollup SET last_steered_at = (
      SELECT max(steered.started_at) FROM audit_violations steered
      WHERE steered.session_id = rule_violation_rollup.session_id AND steered.rule_id = rule_violation_rollup.rule_id
        AND steered.violation_key = rule_violation_rollup.violation_key AND steered.logged = 0)
    WHERE session_id IS NOT NULL`,
  `UPDATE rule_violation_rollup SET last_steered_at = (
      SELECT max(steered.started_at) FROM audit_violations steered
      WHERE steered.session_id IS NULL AND steered.repository_id = rule_violation_rollup.repository_id
        AND steered.rule_id = rule_violation_rollup.rule_id AND steered.violation_key = rule_violation_rollup.violation_key
        AND steered.logged = 0 AND steered.attribution IS NOT 'unattributed')
    WHERE session_id IS NULL`,
];

/**
 * `audit-unattributed-counted`'s backfill: each unattributed audit's use of its rule set, which its insert made
 * already, and each repository rollup row of a key an unattributed audit found, recomputed from every sighting of it. It
 * does the rollup's work itself: the triggers are dropped.
 */
const UNATTRIBUTED_COUNTED: readonly string[] = [
  `INSERT INTO audit_rule_set_uses (audit_id, session_id, started_at, rule_set_id, repository_id)
    SELECT audit.audit_id, audit.session_id, audit.started_at, rule_set.rule_set_id, audit.repository_id
    FROM audits audit JOIN audit_rule_sets rule_set ON rule_set.rule_revisions_json = audit.rule_revisions_json
    WHERE audit.attribution = 'unattributed' AND audit.origin <> 'scan'
      AND NOT EXISTS (SELECT 1 FROM audit_rule_set_uses used WHERE used.audit_id = audit.audit_id)`,
  `CREATE TEMP TABLE unattributed_counted_keys AS
    SELECT DISTINCT repository_id, rule_id, violation_key FROM audit_violations
    WHERE attribution = 'unattributed' AND session_id IS NULL AND repository_id IS NOT NULL AND rule_id IS NOT NULL`,
  `DELETE FROM rule_violation_rollup WHERE session_id IS NULL
    AND (repository_id, rule_id, violation_key) IN (SELECT repository_id, rule_id, violation_key FROM temp.unattributed_counted_keys)`,
  `INSERT INTO rule_violation_rollup (session_id, rule_id, violation_key, last_seen_at, last_logged_at, repository_id, last_steered_at)
    SELECT NULL, kept.rule_id, kept.violation_key, max(kept.started_at), max(CASE WHEN kept.logged = 1 THEN kept.started_at END),
      kept.repository_id, max(CASE WHEN kept.logged = 0 THEN kept.started_at END)
    FROM temp.unattributed_counted_keys counted
    JOIN audit_violations kept
      ON kept.session_id IS NULL AND kept.repository_id = counted.repository_id AND kept.rule_id = counted.rule_id
        AND kept.violation_key = counted.violation_key
    GROUP BY kept.repository_id, kept.rule_id, kept.violation_key`,
  "DROP TABLE temp.unattributed_counted_keys",
];

/**
 * `audit_rule_provenances` and its digest index, and `audit_rule_provenance_step`, as `audit-rule-provenance-once`
 * introduced them.
 */
const AUDIT_RULE_PROVENANCES_TABLE: readonly string[] = [
  "CREATE TABLE IF NOT EXISTS `audit_rule_provenances` (\n\t`provenance_id` integer PRIMARY KEY NOT NULL,\n\t`digest` text NOT NULL,\n\t`rule_provenance_json` text NOT NULL,\n\tCONSTRAINT \"audit_rule_provenances_json\" CHECK(json_type(\"audit_rule_provenances\".\"rule_provenance_json\") = 'array')\n)",
  "CREATE UNIQUE INDEX IF NOT EXISTS `audit_rule_provenances_digest_unique` ON `audit_rule_provenances` (`digest`)",
  "CREATE TABLE IF NOT EXISTS `audit_rule_provenance_step` (\n\t`last_audit_id` text PRIMARY KEY NOT NULL\n)",
];

/**
 * `audit-violations-logged-by-audit-mode`'s repair: every row of an audit in Log mode becomes `logged`, and each
 * rollup row of those violations takes the latest of them as its latest logged sighting if it is later.
 */
const LOGGED_BY_AUDIT_MODE_REPAIR: readonly string[] = [
  `UPDATE audit_violations SET logged = 1
    WHERE logged = 0 AND audit_id IN (SELECT audit_id FROM audits WHERE mode = 'log')`,
  `UPDATE rule_violation_rollup SET last_logged_at = max(coalesce(last_logged_at, latest.started_at), latest.started_at)
    FROM (
      SELECT violation.session_id, violation.rule_id, violation.violation_key, max(violation.started_at) AS started_at
      FROM audits audit JOIN audit_violations violation ON violation.audit_id = audit.audit_id
      WHERE audit.mode = 'log' AND violation.rule_id IS NOT NULL
      GROUP BY violation.session_id, violation.rule_id, violation.violation_key
    ) latest
    WHERE rule_violation_rollup.session_id = latest.session_id AND rule_violation_rollup.rule_id = latest.rule_id
      AND rule_violation_rollup.violation_key = latest.violation_key`,
];

/** `rule_approvals` as `rule-approvals` introduced it. */
const RULE_APPROVALS_TABLE = "CREATE TABLE IF NOT EXISTS `rule_approvals` (\n\t`subject_kind` text NOT NULL,\n\t`subject_id` text NOT NULL,\n\t`digest` text NOT NULL,\n\t`approved_at` integer NOT NULL,\n\tPRIMARY KEY(`subject_kind`, `subject_id`, `digest`),\n\tCONSTRAINT \"rule_approvals_subject_kind\" CHECK(\"rule_approvals\".\"subject_kind\" IN ('rule', 'pack'))\n)";

/** The derived audit history tables as `audit-history-derived-tables` introduced them. */
const AUDIT_HISTORY_TABLES: readonly string[] = [
  "CREATE TABLE IF NOT EXISTS `audit_violations` (\n\t`audit_id` text NOT NULL,\n\t`ordinal` integer NOT NULL,\n\t`session_id` text NOT NULL,\n\t`started_at` integer NOT NULL,\n\t`rule_id` text,\n\t`violation_key` text NOT NULL,\n\t`logged` integer NOT NULL,\n\tPRIMARY KEY(`audit_id`, `ordinal`)\n)",
  "CREATE INDEX IF NOT EXISTS `audit_violations_session_started` ON `audit_violations` (`session_id`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audit_violations_started` ON `audit_violations` (`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audit_violations_rule_started` ON `audit_violations` (`rule_id`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audit_violations_key` ON `audit_violations` (`session_id`,`rule_id`,`violation_key`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audit_violations_key_logged` ON `audit_violations` (`session_id`,`rule_id`,`violation_key`,`started_at`) WHERE \"audit_violations\".\"logged\" = 1",
  "CREATE TABLE IF NOT EXISTS `rule_violation_rollup` (\n\t`session_id` text NOT NULL,\n\t`rule_id` text NOT NULL,\n\t`violation_key` text NOT NULL,\n\t`last_seen_at` integer NOT NULL,\n\t`last_logged_at` integer,\n\tPRIMARY KEY(`session_id`, `rule_id`, `violation_key`)\n)",
  "CREATE INDEX IF NOT EXISTS `rule_violation_rollup_last_seen` ON `rule_violation_rollup` (`last_seen_at`)",
  "CREATE TABLE IF NOT EXISTS `audit_rule_sets` (\n\t`rule_set_id` integer PRIMARY KEY NOT NULL,\n\t`rule_revisions_json` text NOT NULL\n)",
  "CREATE UNIQUE INDEX IF NOT EXISTS `audit_rule_sets_rule_revisions_json_unique` ON `audit_rule_sets` (`rule_revisions_json`)",
  "CREATE TABLE IF NOT EXISTS `audit_rule_set_rules` (\n\t`rule_set_id` integer NOT NULL,\n\t`rule_id` text NOT NULL,\n\tPRIMARY KEY(`rule_set_id`, `rule_id`)\n)",
  "CREATE TABLE IF NOT EXISTS `audit_rule_set_uses` (\n\t`audit_id` text PRIMARY KEY NOT NULL,\n\t`session_id` text NOT NULL,\n\t`started_at` integer NOT NULL,\n\t`rule_set_id` integer NOT NULL\n)",
  "CREATE INDEX IF NOT EXISTS `audit_rule_set_uses_session_started` ON `audit_rule_set_uses` (`session_id`,`started_at`,`rule_set_id`)",
  "CREATE INDEX IF NOT EXISTS `audit_rule_set_uses_started` ON `audit_rule_set_uses` (`started_at`,`rule_set_id`)",
  "CREATE TABLE IF NOT EXISTS `audit_violations_staging` (\n\t`audit_id` text NOT NULL,\n\t`ordinal` integer NOT NULL,\n\t`session_id` text NOT NULL,\n\t`started_at` integer NOT NULL,\n\t`rule_id` text,\n\t`violation_key` text NOT NULL,\n\t`logged` integer NOT NULL,\n\tPRIMARY KEY(`audit_id`, `ordinal`)\n)",
];

/**
 * The audits a file holds, replayed into those tables as the triggers would have built them: one row per distinct
 * (rule, violation key) in each audit at its first copy, `logged` when any copy was in Log mode; each key's latest
 * sighting; each audit's rule set. The violation key is `audit-history.ts`'s `violationKeySql`. A list that is no JSON
 * array reads as no items (`listOrNone`), and an item that is no JSON object is passed over before `json_extract`
 * reads it (it fails the statement on a string): each costs its own entries, never the open.
 */
const AUDIT_HISTORY_BACKFILL: readonly string[] = [
  `INSERT INTO audit_violations (audit_id, ordinal, session_id, started_at, rule_id, violation_key, logged)
    SELECT entry.audit_id, entry.ordinal, entry.session_id, entry.started_at, entry.rule_id, entry.violation_key, entry.logged
    FROM (
      SELECT
        audit.audit_id AS audit_id,
        audit.session_id AS session_id,
        audit.started_at AS started_at,
        violation.key AS ordinal,
        json_extract(violation.value, '$.ruleId') AS rule_id,
        coalesce(json_extract(violation.value, '$.clauseId'), '') || char(31) || coalesce(json_extract(violation.value, '$.path'), '')
          || char(31) || coalesce(json_extract(violation.value, '$.span'), '') || char(31) || coalesce(json_extract(violation.value, '$.code'), '')
          AS violation_key,
        row_number() OVER copies AS copy,
        max(coalesce(json_extract(violation.value, '$.mode') = 'log', 0)) OVER copies AS logged
      FROM audits audit, json_each(${listOrNone("audit.violations_json")}) violation
      WHERE violation.type = 'object'
      WINDOW copies AS (PARTITION BY audit.audit_id, json_extract(violation.value, '$.ruleId'),
        coalesce(json_extract(violation.value, '$.clauseId'), '') || char(31) || coalesce(json_extract(violation.value, '$.path'), '')
          || char(31) || coalesce(json_extract(violation.value, '$.span'), '') || char(31) || coalesce(json_extract(violation.value, '$.code'), '')
        ORDER BY violation.key ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING)
    ) entry
    WHERE entry.copy = 1`,
  `INSERT INTO rule_violation_rollup (session_id, rule_id, violation_key, last_seen_at, last_logged_at)
    SELECT session_id, rule_id, violation_key, max(started_at), max(CASE WHEN logged = 1 THEN started_at END)
    FROM audit_violations WHERE rule_id IS NOT NULL
    GROUP BY session_id, rule_id, violation_key`,
  "INSERT INTO audit_rule_sets (rule_revisions_json) SELECT DISTINCT rule_revisions_json FROM audits",
  `INSERT INTO audit_rule_set_rules (rule_set_id, rule_id)
    SELECT DISTINCT rule_set.rule_set_id, json_extract(revision.value, '$.ruleId')
    FROM audit_rule_sets rule_set, json_each(${listOrNone("rule_set.rule_revisions_json")}) revision
    WHERE json_extract(CASE revision.type WHEN 'object' THEN revision.value END, '$.ruleId') IS NOT NULL`,
  `INSERT INTO audit_rule_set_uses (audit_id, session_id, started_at, rule_set_id)
    SELECT audit.audit_id, audit.session_id, audit.started_at, rule_set.rule_set_id
    FROM audits audit JOIN audit_rule_sets rule_set ON rule_set.rule_revisions_json = audit.rule_revisions_json`,
];

/** `audits-repository-owner`: every trigger that names `audits` or a derived history table, as `audit-history.ts` creates them. */
const AUDIT_HISTORY_TRIGGERS = [
  "audit_violations_rollup_insert", "audit_violations_rollup_delete", "audits_history_insert", "audits_history_violations_append",
  "audits_history_violations_update", "audits_history_rule_set_update", "audits_history_delete", "audits_rule_provenance_delete",
] as const;

/** The derived audit history tables as `audits-repository-owner` introduced them. */
const OWNED_HISTORY_TABLES: ReadonlyArray<readonly [string, string]> = [
  ["audit_violations", "CREATE TABLE IF NOT EXISTS `audit_violations` (\n\t`audit_id` text NOT NULL,\n\t`ordinal` integer NOT NULL,\n\t`session_id` text,\n\t`started_at` integer NOT NULL,\n\t`rule_id` text,\n\t`violation_key` text NOT NULL,\n\t`logged` integer NOT NULL,\n\t`repository_id` text,\n\tPRIMARY KEY(`audit_id`, `ordinal`)\n)"],
  ["audit_violations_staging", "CREATE TABLE IF NOT EXISTS `audit_violations_staging` (\n\t`audit_id` text NOT NULL,\n\t`ordinal` integer NOT NULL,\n\t`session_id` text,\n\t`started_at` integer NOT NULL,\n\t`rule_id` text,\n\t`violation_key` text NOT NULL,\n\t`logged` integer NOT NULL,\n\t`repository_id` text,\n\tPRIMARY KEY(`audit_id`, `ordinal`)\n)"],
  ["rule_violation_rollup", "CREATE TABLE IF NOT EXISTS `rule_violation_rollup` (\n\t`session_id` text,\n\t`rule_id` text NOT NULL,\n\t`violation_key` text NOT NULL,\n\t`last_seen_at` integer NOT NULL,\n\t`last_logged_at` integer,\n\t`repository_id` text\n)"],
  ["audit_rule_set_uses", "CREATE TABLE IF NOT EXISTS `audit_rule_set_uses` (\n\t`audit_id` text PRIMARY KEY NOT NULL,\n\t`session_id` text,\n\t`started_at` integer NOT NULL,\n\t`rule_set_id` integer NOT NULL,\n\t`repository_id` text\n)"],
];

/** The schema version `migrations` leave a file at: the baseline, or the highest floor a step raises it to. */
export function schemaVersionOf(migrations: readonly Migration[]): number {
  return Math.max(RERAIL_BASELINE_SCHEMA_VERSION, ...migrations.map(migration => migration.floor ?? RERAIL_BASELINE_SCHEMA_VERSION));
}

/** The schema version this build writes and the newest one it reads. */
export const RERAIL_SCHEMA_VERSION = schemaVersionOf(RERAIL_MIGRATIONS);

const IDENTIFIER = /^[a-z_][a-z0-9_]*$/u;

function identifier(name: string): string {
  if (!IDENTIFIER.test(name)) throw new Error(`Not a schema identifier: ${name}`);
  return `\`${name}\``;
}

/**
 * Adds `column` to `table` with `definition` (`text`, `integer DEFAULT 0 NOT NULL`, ...), unless the table does
 * not exist yet or already has the column. SQLite adds a column in place without copying the table; a
 * `NOT NULL` column needs a `DEFAULT`, and a column with a CHECK a `DEFAULT` that meets it. The column goes in with
 * the rows' CHECKs off (`withoutRowChecks`), so one row a damaged file left fails no step. A column added with a
 * CHECK therefore has its `DEFAULT` unchecked against the rows that exist, so a step that adds such a column checks
 * them itself.
 */
export function addColumn(database: RerailDatabase, table: string, column: string, definition: string): void {
  const columns = database.all<{ name: string }>(sql`SELECT name FROM pragma_table_info(${table})`);
  if (columns.length === 0 || columns.some(existing => existing.name === column)) return;
  withoutRowChecks(database, () => database.run(sql.raw(`ALTER TABLE ${identifier(table)} ADD COLUMN ${identifier(column)} ${definition}`)));
}

/**
 * Runs `change` with this connection's CHECK constraints off, and puts the setting back: for an `ALTER TABLE ... ADD
 * COLUMN` whose column has a CHECK of its own, for which SQLite checks every row against every CHECK of the table
 * (`pragma_quick_check`). One row whose stored JSON a damaged file or a hand edit left fails such a CHECK, and with it
 * the step and the open, at every open. The new column's default meets its own CHECK, and the other CHECKs are the
 * rows' own, which no step changes: checking them adds only that failure.
 */
function withoutRowChecks(database: RerailDatabase, change: () => void): void {
  const client = database.$client;
  const before = client.pragma("ignore_check_constraints", { simple: true }) as number;
  client.pragma("ignore_check_constraints = ON");
  try {
    change();
  } finally {
    client.pragma(`ignore_check_constraints = ${before === 1 ? "ON" : "OFF"}`);
  }
}

/** The steps of `migrations` an existing file has not recorded, in list order; every step for a file without the record. */
export function pendingMigrations(database: RerailDatabase, migrations: readonly Migration[]): readonly Migration[] {
  const recordsMigrations = database.all(sql`SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_migrations'`).length > 0;
  const applied = new Set(
    recordsMigrations ? database.select({ id: schemaMigrations.id }).from(schemaMigrations).all().map(row => row.id) : [],
  );
  return migrations.filter(migration => !applied.has(migration.id));
}

/**
 * Replaces `table` with the one `ddl` creates (a `CREATE TABLE` under the same name, written out in the step so
 * it never follows later schema changes) and copies every row, column by column, unless the table does not exist
 * yet. A column the old table lacks takes its default. For a table with no indexes or triggers of its own and no
 * foreign keys pointing at it: those would not survive the swap.
 */
export function rebuildTable(database: RerailDatabase, table: string, ddl: string): void {
  const columns = database.all<{ name: string }>(sql`SELECT name FROM pragma_table_info(${table})`);
  if (columns.length === 0) return;
  const previous = `${table}_before_rebuild`;
  database.run(sql.raw(`ALTER TABLE ${identifier(table)} RENAME TO ${identifier(previous)}`));
  database.run(sql.raw(ddl));
  const copied = columns.map(column => identifier(column.name)).join(", ");
  database.run(sql.raw(`INSERT INTO ${identifier(table)} (${copied}) SELECT ${copied} FROM ${identifier(previous)}`));
  database.run(sql.raw(`DROP TABLE ${identifier(previous)}`));
}

/**
 * Drops a column's NOT NULL from `table` in place, unless the table does not exist yet or its definition no longer
 * holds `column` (the column as its definition reads, `` `name` type NOT NULL ``) (`editDefinition`).
 */
function dropNotNull(database: RerailDatabase, table: string, column: string): void {
  const stored = storedDefinition(database, table);
  if (stored === undefined || !stored.includes(column)) return;
  if (stored.indexOf(column) !== stored.lastIndexOf(column)) throw new Error(`${table} defines ${column} more than once`);
  editDefinition(database, table, stored.replace(column, column.replace(/ NOT NULL$/u, "")));
}

/**
 * Widens a CHECK of `table` in place from `narrow` to `wide`, as its definition reads them, unless the table does not
 * exist yet or already reads `wide` (`editDefinition`): every row that met the narrow CHECK meets the wide one. Throws
 * where the definition holds neither, rather than leave a CHECK that refuses what this build writes.
 */
function widenCheck(database: RerailDatabase, table: string, narrow: string, wide: string): void {
  const stored = storedDefinition(database, table);
  if (stored === undefined || stored.includes(wide)) return;
  if (!stored.includes(narrow) || stored.indexOf(narrow) !== stored.lastIndexOf(narrow)) {
    throw new Error(`${table} does not define ${narrow} once, so it cannot be widened to ${wide}`);
  }
  editDefinition(database, table, stored.replace(narrow, wide));
}

/** The `CREATE TABLE` statement the file stores for `table`; undefined for a table it does not have. */
function storedDefinition(database: RerailDatabase, table: string): string | undefined {
  return database.$client.prepare("SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = ?").pluck().get(table) as string | undefined;
}

/**
 * Replaces the stored definition of `table` with `definition`: SQLite's documented procedure for a change that leaves
 * every row and index valid (https://www.sqlite.org/lang_altertable.html#otheralter), which rewrites neither, so it
 * takes no longer on a large table than on an empty one. Only the stored definition changes, so the columns stay in the
 * order the file has them, whichever steps added them. Defensive mode refuses an edit of `sqlite_schema`, so it is
 * lifted for the edit alone; the schema version moves on, so every other connection to the file reads the new
 * definition.
 */
function editDefinition(database: RerailDatabase, table: string, definition: string): void {
  const client = database.$client;
  const version = client.pragma("schema_version", { simple: true }) as number;
  client.unsafeMode(true);
  try {
    client.pragma("writable_schema = ON");
    client.prepare("UPDATE sqlite_schema SET sql = ? WHERE type = 'table' AND name = ?").run(definition, table);
    client.pragma(`schema_version = ${version + 1}`);
  } finally {
    client.pragma("writable_schema = RESET");
    client.unsafeMode(false);
  }
}

/**
 * Brings a file a writer holds under `BEGIN IMMEDIATE` to the current shape and returns the floor to stamp.
 * A new file (`fresh`) gets the DDL and every step recorded as run without running it. An existing file
 * runs the steps it has not recorded, in order, then the DDL, which only creates what is missing. Each step's
 * lines for the person go to `say`, for the caller to write once it has committed.
 */
export function migrate(
  database: RerailDatabase,
  { fresh, floor, say }: { fresh: boolean; floor: number; say: (line: string) => void },
  statements: readonly string[],
  migrations: readonly Migration[],
): number {
  const pending = fresh ? [] : pendingMigrations(database, migrations);
  pending.forEach(migration => migration.up(database, say));
  for (const statement of statements) database.run(sql.raw(statement));
  const recorded = fresh ? migrations : pending;
  const appliedAt = Date.now();
  for (const migration of recorded) database.insert(schemaMigrations).values({ id: migration.id, appliedAt }).run();
  return fresh ? schemaVersionOf(migrations) : Math.max(floor, schemaVersionOf(pending));
}
