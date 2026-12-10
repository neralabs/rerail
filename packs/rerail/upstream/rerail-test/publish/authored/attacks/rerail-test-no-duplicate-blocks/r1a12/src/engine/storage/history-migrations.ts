/**
 * Steps of the migration path (`migrations.ts`) that fill the derived audit history from `audits.violations_json`.
 * Each step is frozen as it was introduced: it reads the columns that existed at that step, so a later change to the
 * audit store's parsing never changes what an old step does to a file that has not run it yet.
 */
import { sql } from "drizzle-orm";
import type { RerailDatabase } from "./database.js";
import type { Migration } from "./migrations.js";

interface AuditRow {
  readonly audit_id: string;
  readonly violations_json: string | null;
}

/** Fills `audit_violations` the first time: one row per distinct (rule, key), at its first ordinal. */
export const HISTORY_FILL: Migration = {
  id: "audit-violations-fill",
  up(database: RerailDatabase, say) {
    const rows = database.all<AuditRow>(sql`SELECT audit_id, violations_json FROM audits`);
    for (const row of rows) {
      let parsed: unknown;
      try {
        parsed = JSON.parse(row.violations_json ?? "[]");
      } catch {
        say(`rerail: audit ${row.audit_id} has unreadable violations; its history is left out`);
        continue;
      }
      if (!Array.isArray(parsed)) continue;
      const seen = new Set<string>();
      parsed.forEach((violation: { ruleId?: string; key?: string }, ordinal: number) => {
        const id = `${violation.ruleId ?? ""}\u0000${violation.key ?? ""}`;
        if (seen.has(id)) return;
        seen.add(id);
        database.run(sql`INSERT OR IGNORE INTO audit_violations (audit_id, ordinal, rule_id, violation_key) VALUES (${row.audit_id}, ${ordinal}, ${violation.ruleId ?? null}, ${violation.key ?? ""})`);
      });
    }
  },
};

/** Refills `audit_violations` after the table gained `workspace_root`; the rows are rebuilt as this step found them. */
export const HISTORY_REFILL_WORKSPACE: Migration = {
  id: "audit-violations-refill-workspace",
  up(database: RerailDatabase, say) {
    database.run(sql`DELETE FROM audit_violations`);
    const rows = database.all<AuditRow>(sql`SELECT audit_id, violations_json FROM audits`);
    for (const row of rows) {
      let parsed: unknown;
      try {
        parsed = JSON.parse(row.violations_json ?? "[]");
      } catch {
        say(`rerail: audit ${row.audit_id} has unreadable violations; its history is left out`);
        continue;
      }
      if (!Array.isArray(parsed)) continue;
      const seen = new Set<string>();
      parsed.forEach((violation: { ruleId?: string; key?: string }, ordinal: number) => {
        const id = `${violation.ruleId ?? ""}\u0000${violation.key ?? ""}`;
        if (seen.has(id)) return;
        seen.add(id);
        database.run(sql`INSERT OR IGNORE INTO audit_violations (audit_id, ordinal, rule_id, violation_key, workspace_root) SELECT ${row.audit_id}, ${ordinal}, ${violation.ruleId ?? null}, ${violation.key ?? ""}, workspace_root FROM audits WHERE audit_id = ${row.audit_id}`);
      });
    }
  },
};
