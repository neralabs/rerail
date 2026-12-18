/**
 * Rerail homes as 0.2.7 left them, for the upgrade path's property tests: a `rerail.sqlite` in 0.2.7's schema
 * (`schema-0.2.7.generated.ts`), stamped as 0.2.7 stamps a file, holding what a person's use of 0.2.7 puts there: repositories and
 * their checkouts, custom rules (`library_rules`: JSON code rules, command rules, `.rerail` rules, edited copies of
 * Rerail's rules, now and then a damaged row), what each repository runs (`rule_attachments`: Rerail's installed packs
 * no `.rerail/packs.json` lists, custom rules, at folders), the settings of rules and packs (`rule_settings`: on, mode,
 * suppressions, options, by repository, checkout and folder) and recorded copies of `.rerail/rules/`. Rows are written
 * as 0.2.7's Drizzle writes them: by column name, 0.2.7's columns only. Drawn by seed; the content is invented.
 */
import { createHash } from "node:crypto";
import Database from "better-sqlite3";
import { ruleDocumentDigest, stableJsonText } from "../../../src/engine/index.js";
import { codeRule, conversation } from "../rule-configuration-builders.js";
import type { Random } from "./random.js";
import { drawnRule, ruleId } from "./rule-documents.js";
import { MIGRATIONS_0_2_7, SCHEMA_0_2_7_STATEMENTS, USER_VERSION_0_2_7 } from "./schema-0.2.7.generated.js";

/** The 0.2.7 tables a home's rules and settings live in, which every upgrade must keep row for row. */
export const RULE_TABLES = ["repositories", "checkouts", "rule_catalog_identities", "library_rules", "rule_attachments", "rule_settings", "checkout_rule_files", "sessions"] as const;

/** Rerail's own packs a person turned on in a repository through set-up or the dashboard, not through a file. */
const INSTALLED_PACKS = ["typescript", "react", "javascript", "node", "python", "complexity"] as const;

/** One repository the home knows, and where its checkouts are. */
export interface HomeRepository {
  readonly repositoryKey: string;
  /** The checkouts recorded, the main one first. Paths need not exist unless a test plants them. */
  readonly checkouts: readonly string[];
  /** Folders inside it that settings and attachments may name. */
  readonly folders: readonly string[];
  /** Rule ids of its `.rerail/rules/` and packs, which settings may name too. */
  readonly ruleIds: readonly string[];
}

/** What was drawn into the database, so properties can say what must survive. */
export interface HomeWorld {
  readonly libraryRuleIds: readonly string[];
  /** How many `rule_settings` and `rule_attachments` rows were written. */
  readonly settings: number;
  readonly attachments: number;
}

/** A `.rerail` rule 0.2.x wrote and 0.3.0's engine reads otherwise or refuses (`docs/writing-rules.md`'s table). */
function legacyRerailSource(id: string): string {
  return [
    `.policy ${JSON.stringify(id)} revision 1`,
    '.description "Calls on one line."',
    ".language python",
    ".mode steer",
    '.violation P(at: node, l: number) "A call on line {l}."',
    'P(n, l) :- kind(n, "call"), line(n, l).',
    "",
  ].join("\n");
}

/** The digest 0.2.7 stores for a library document (`libraryRuleDigest`). */
function digestOf(document: { kind: string; rule: unknown }): string {
  if (document.kind === "rerail") return `sha256:${createHash("sha256").update(stableJsonText(document)!).digest("hex")}`;
  return ruleDocumentDigest(document as Parameters<typeof ruleDocumentDigest>[0]);
}

/** Makes `path` a database as 0.2.7 makes a new one, with no rows. */
export function emptyDatabase027(path: string): void {
  const database = new Database(path);
  try {
    database.pragma("journal_mode = WAL");
    database.transaction(() => {
      for (const statement of SCHEMA_0_2_7_STATEMENTS) database.exec(statement);
      const record = database.prepare("INSERT INTO schema_migrations (id, applied_at) VALUES (?, ?)");
      for (const id of MIGRATIONS_0_2_7) record.run(id, 1_765_000_000_000);
      database.pragma(`user_version = ${USER_VERSION_0_2_7}`);
    })();
  } finally {
    database.close();
  }
}

/** Fills the 0.2.7 database at `path` (made by {@link emptyDatabase027}) with what a person's use of 0.2.7 leaves. */
export function filledDatabase027(random: Random, path: string, repositories: readonly HomeRepository[]): HomeWorld {
  const database = new Database(path);
  database.pragma("foreign_keys = ON");
  let settings = 0;
  let attachments = 0;
  const libraryRuleIds: string[] = [];
  try {
    database.transaction(() => {
      let clock = 1_765_000_000_000;
      const tick = (): number => (clock += random.int(1, 90_000));
      const insert = (table: string, row: Record<string, unknown>): void => {
        const columns = Object.keys(row);
        database.prepare(`INSERT OR IGNORE INTO ${table} (${columns.map(column => `"${column}"`).join(", ")}) VALUES (${columns.map(() => "?").join(", ")})`)
          .run(...columns.map(column => {
            const value = row[column];
            return typeof value === "boolean" ? Number(value) : value !== null && typeof value === "object" ? JSON.stringify(value) : value;
          }));
      };
      // Custom rules, once per machine.
      const count = random.int(0, 6);
      for (let index = 0; index < count; index += 1) {
        const id = random.chance(0.3) ? `local:${ruleId(random, "mine")}` : ruleId(random, "mine");
        if (libraryRuleIds.includes(id)) continue;
        const shape = random.pick(["json", "json", "conversation", "rerail", "rerail", "legacy", "copy", "damaged"] as const);
        const document = shape === "conversation"
          ? { kind: "conversation", rule: conversation(id) }
          : shape === "rerail" ? { kind: "rerail", rule: { id, source: drawnRule(random, id).text.split("\n.test")[0]!.trimEnd() + "\n", files: {} } }
            : shape === "legacy" ? { kind: "rerail", rule: { id, source: legacyRerailSource(id), files: {} } }
              : { kind: "code", rule: codeRule(id, { mode: random.pick(["log", "steer", "block"] as const), revision: random.int(1, 4) }) };
        const created = tick();
        insert("rule_catalog_identities", { rule_id: id, kind: shape === "conversation" ? "conversation" : "code" });
        insert("library_rules", {
          rule_id: id,
          kind: shape === "conversation" ? "conversation" : "code",
          document_json: shape === "damaged" ? JSON.stringify("{not json") : document,
          revision: random.int(1, 4),
          payload_hash: digestOf(document),
          copied_from_rule_id: shape === "copy" ? random.pick(["python-no-print", "typescript-no-any", "complexity-cyclomatic-python"]) : null,
          created_at: created,
          updated_at: random.chance(0.5) ? created : tick(),
          changed_by_agent: random.chance(0.3),
        });
        libraryRuleIds.push(id);
      }
      for (const repository of repositories) {
        const created = tick();
        insert("repositories", {
          repository_key: repository.repositoryKey,
          display_name: repository.repositoryKey.split("/").at(-1),
          aliases_json: random.chance(0.1) ? [`clone:${random.int(1, 1e9)}`] : [],
          configured_at: random.chance(0.9) ? created : null,
          started: random.pick([true, true, false, null]),
          follow_gitignore: random.chance(0.9),
          merge_assist: random.chance(0.1),
          created_at: created,
          updated_at: tick(),
        });
        repository.checkouts.forEach((checkoutPath, index) => insert("checkouts", {
          checkout_path: checkoutPath,
          repository_key: repository.repositoryKey,
          clone_id: "clone-1",
          started: random.pick([true, false, null, null]),
          created_at: tick(),
          last_seen_at: tick(),
          accepted: true,
          accepted_by_person: random.chance(0.8),
          main: index === 0,
        }));
        const folders = ["", ...repository.folders];
        // What runs there: Rerail's packs set-up turned on, custom rules, now and then at a folder.
        const sources: [string, string][] = [
          ...random.subset(INSTALLED_PACKS, 0.5).map(id => ["pack", id] as [string, string]),
          ...random.subset(libraryRuleIds, 0.6).map(id => ["library_rule", id] as [string, string]),
          ...(random.chance(0.2) ? [["rerail_rule", "python-no-print"] as [string, string]] : []),
        ];
        for (const [kind, id] of sources) {
          insert("rule_attachments", { repository_key: repository.repositoryKey, folder: random.chance(0.8) ? "" : random.pick(folders), source_kind: kind, source_id: id, created_at: tick() });
          attachments += 1;
        }
        // Settings: by the repository or a checkout, at a folder, of a rule or a pack.
        const targets: [string, string][] = [
          ...sources.map(([kind, id]) => [kind === "pack" ? "pack" : "rule", id] as [string, string]),
          ...repository.ruleIds.map(id => ["rule", id] as [string, string]),
          ...random.subset(["typescript-no-any", "react-hooks-deps", "complexity-cyclomatic-typescript"], 0.3).map(id => ["rule", id] as [string, string]),
          ["pack", "worktree"],
        ];
        for (const [targetKind, targetId] of random.subset(targets, 0.5)) {
          const on = random.pick([true, false, null]);
          const mode = random.pick(["log", "steer", "block", null, null]);
          const suppressions = random.pick(["honour", "ignore", null, null, null]);
          const config = targetKind === "rule" && random.chance(0.1) ? { ceiling: random.int(1, 50) } : null;
          if (on === null && mode === null && suppressions === null && config === null) continue;
          const byCheckout = random.chance(0.2) && repository.checkouts.length > 0;
          insert("rule_settings", {
            owner_kind: byCheckout ? "checkout" : "repository",
            owner_id: byCheckout ? random.pick(repository.checkouts) : repository.repositoryKey,
            folder: random.chance(0.8) ? "" : random.pick(folders),
            target_kind: targetKind,
            target_id: targetId,
            on,
            mode,
            suppressions,
            config_json: config,
            updated_at: tick(),
            origin: random.chance(0.2) ? "lint-config" : null,
          });
          settings += 1;
        }
        // Copies of `.rerail/rules/` the main checkout's sessions recorded.
        for (const id of random.subset(repository.ruleIds, 0.3)) {
          const text = JSON.stringify(codeRule(id));
          insert("checkout_rule_files", {
            checkout_path: repository.checkouts[0],
            file_name: `${id}.json`,
            rule_id: id,
            document_json: { kind: "json", text },
            payload_hash: `sha256:${createHash("sha256").update(text).digest("hex")}`,
            recorded_at: tick(),
          });
        }
        for (let index = random.int(0, 2); index > 0; index -= 1) {
          insert("sessions", { session_id: `s-${random.int(1, 1e9)}`, host: random.pick(["claude", "codex", "omp"]), cwd: repository.checkouts[0], checkout_path: repository.checkouts[0], repository_id: repository.repositoryKey, started_at: tick(), ended_at: random.chance(0.5) ? tick() : null });
        }
      }
    })();
  } finally {
    database.close();
  }
  return { libraryRuleIds, settings, attachments };
}

/** Every row of `tables` in the database at `path`, each by 0.2.7's columns only, sorted: what 0.2.7 reads of it. */
export function rowsOf027(path: string, tables: readonly string[] = RULE_TABLES): Record<string, string[]> {
  const database = new Database(path, { readonly: true });
  try {
    return Object.fromEntries(tables.map(table => {
      const columns = columns027(table);
      const rows = database.prepare(`SELECT ${columns.map(column => `"${column}"`).join(", ")} FROM ${table}`).all() as Record<string, unknown>[];
      return [table, rows.map(row => JSON.stringify(columns.map(column => row[column]))).sort()];
    }));
  } finally {
    database.close();
  }
}

/** The columns 0.2.7's DDL gives `table`, in its order. */
export function columns027(table: string): string[] {
  const statement = SCHEMA_0_2_7_STATEMENTS.find(text => text.startsWith(`CREATE TABLE IF NOT EXISTS \`${table}\` (`));
  if (statement === undefined) throw new Error(`0.2.7 has no table ${table}`);
  return [...statement.matchAll(/^\t`([a-z_0-9]+)` /gmu)].map(match => match[1]!);
}
