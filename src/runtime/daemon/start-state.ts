import { existsSync } from "node:fs";
import { getTableName } from "drizzle-orm";
import { defaultRerailDatabasePath, openRerailDatabase, type RerailDatabase } from "../../engine/storage/database.js";
import { rerailRunsIn, type RepositoryStartState, type RepositoryStatus } from "../../engine/catalog/repository-model.js";
import type { RepositoryIdentityLocation } from "../../engine/catalog/repository-identity.js";
import { checkoutStatus, lookupCheckout, lookupCheckoutAt, startEverRecorded } from "../../engine/catalog/repository-registry.js";
import { checkouts, repositories } from "../../engine/storage/schema.js";
import { holdsTable } from "../../engine/storage/table-probe.js";

/** Default status for a checkout with no recorded repository state. */
export const STOPPED_STATUS: RepositoryStatus = { started: false, setUp: false, startedBy: "repository" };

const START_TABLES = [getTableName(repositories), getTableName(checkouts)];

/** Maps a resolved repository status to the three-way start state shown to callers. */
export function stateOf(status: RepositoryStatus): RepositoryStartState {
  if (!status.started) return "stopped";
  return status.setUp ? "started" : "not-set-up";
}

/**
 * Whether the tables a start state is read from are there. A read-only open of a database whose creator has not
 * committed the schema yet sees no table; only a writable open, which waits for the creator, could read it.
 */
export function hasStartTables(database: Pick<RerailDatabase, "$client">): boolean {
  return START_TABLES.every(table => holdsTable(database.$client, table));
}

/**
 * Runs `read` over a read-only connection; undefined when the database cannot be opened. An error `read` throws once
 * it is open reaches the caller.
 */
export function readOnly<T>(databasePath: string, read: (database: RerailDatabase) => T): T | undefined {
  let database: RerailDatabase;
  try {
    database = openRerailDatabase(databasePath, { readonly: true });
  } catch {
    return undefined;
  }
  try {
    return read(database);
  } finally {
    database.$client.close();
  }
}

/**
 * {@link readOnly} for a check whose doubt must say nothing: undefined also when `read` fails once the database is
 * open (busy past its timeout, a damaged page, an older schema).
 */
export function quietRead<T>(databasePath: string, read: (database: RerailDatabase) => T): T | undefined {
  try {
    return readOnly(databasePath, read);
  } catch {
    return undefined;
  }
}

/**
 * `workspace`'s start state without side effects: no identity file, database, or schema is created and nothing
 * is recorded. A database another process is still creating has recorded nothing yet, so it reads stopped.
 */
export function workspaceStartState(workspace: string, databasePath = defaultRerailDatabasePath()): RepositoryStartState {
  if (!existsSync(databasePath)) return stateOf(STOPPED_STATUS);
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    if (!hasStartTables(database)) return stateOf(STOPPED_STATUS);
    return stateOf(checkoutStatus(database, lookupCheckout(database, workspace)));
  } finally {
    database.$client.close();
  }
}

/**
 * Whether nobody ever turned Rerail on or off in the Git checkout at `location`, nor set up its repository
 * ({@link startEverRecorded}), read without side effects: true where there is no database, or no tables in it, yet.
 * False outside Git, and where the database cannot be read, so a doubt leaves the person told nothing.
 */
export function workspaceNeverStarted(location: RepositoryIdentityLocation, databasePath = defaultRerailDatabasePath()): boolean {
  if (!location.git) return false;
  if (!existsSync(databasePath)) return true;
  return quietRead(databasePath, database => !hasStartTables(database) || !startEverRecorded(database, lookupCheckoutAt(database, location))) ?? false;
}

/**
 * The one check hooks, runtimes and the daemon make before doing anything in a checkout. A started repository
 * that is not set up yet counts: its sessions are recorded, though no rule runs there until it is set up.
 */
export function isRerailStarted(workspace: string, databasePath = defaultRerailDatabasePath()): boolean {
  return rerailRunsIn(workspaceStartState(workspace, databasePath));
}
