/**
 * What the audit store's reads and the history's share: where a read takes its rows from, the place a stored list is
 * named under, the repositories a read covers, and a page's bounds.
 */
import { sql, type SQL } from "drizzle-orm";
import type { SQLiteColumn } from "drizzle-orm/sqlite-core";
import type { RerailDatabase } from "../storage/database.js";
import type { StoredListLog } from "../storage/stored-list.js";
import { ownedByRepository, sessionsOfRepository } from "../storage/schema.js";

/** Where an audit record is read from: its database, and where the line that names a damaged list goes. */
export interface AuditSource {
  readonly database: RerailDatabase;
  readonly log: StoredListLog;
}

/** The place an audit's stored `column` is named under (`nameOnce`), one for every page that reads it, so one line names it. */
export function auditColumnPlace(auditId: string, column: string): string {
  return `audit ${auditId} ${column}`;
}

/**
 * A repository's runs are the runs of its sessions and its own (an audit no session owns, `AuditOwner`); unscoped
 * (`undefined`) readers see every run.
 */
export type Repository = string | readonly string[] | undefined;

export function scopedSessions(column: SQLiteColumn | SQL, repositoryId: Repository): SQL {
  return repositoryId === undefined ? sql`1 = 1` : sql`${column} IN (${sessionsOfRepository(repositoryId)})`;
}

/** `scopedSessions` for a table whose rows a session or the repository owns (`audits` and the history derived from it). */
export function scopedOwner(session: SQLiteColumn | SQL, repository: SQLiteColumn | SQL, repositoryId: Repository): SQL {
  if (repositoryId === undefined) return sql`1 = 1`;
  return sql`(${scopedSessions(session, repositoryId)} OR ${ownedByRepository(session, repository, repositoryId)})`;
}

export function paging(query: { readonly limit?: number | undefined; readonly offset?: number | undefined }): { limit: number; offset: number } {
  return {
    limit: Math.min(200, Math.max(1, Math.trunc(query.limit ?? 50))),
    offset: Math.max(0, Math.trunc(query.offset ?? 0)),
  };
}
