import { defaultRerailDatabasePath, openRerailDatabase } from "../../src/engine/index.js";

/** The keys of the repositories the database holds as started, in key order. */
export function startedRepositoryKeys(databasePath = defaultRerailDatabasePath()): string[] {
  const database = openRerailDatabase(databasePath);
  try {
    return database.$client.prepare("SELECT repository_key FROM repositories WHERE started = 1 ORDER BY repository_key").pluck().all() as string[];
  } finally {
    database.$client.close();
  }
}

/** The paths of the checkouts the database has recorded, in path order. */
export function recordedCheckoutPaths(databasePath = defaultRerailDatabasePath()): string[] {
  const database = openRerailDatabase(databasePath);
  try {
    return database.$client.prepare("SELECT checkout_path FROM checkouts ORDER BY checkout_path").pluck().all() as string[];
  } finally {
    database.$client.close();
  }
}
