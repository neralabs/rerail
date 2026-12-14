import {
  defaultRerailDatabasePath,
  openRerailDatabase,
  type RepositoryStartState,
  recordCheckout,
} from "../../src/engine/index.js";
import { setRepositoryStarted, stopRerail } from "../../src/runtime/index.js";

/** Rerail is off until started; record `workspace`'s checkout and start its repository as a whole, not set up. */
export function startTestRepository(workspace: string, databasePath = defaultRerailDatabasePath()): string {
  const database = openRerailDatabase(databasePath);
  try {
    const { repositoryKey } = recordCheckout(database, workspace, "person");
    setRepositoryStarted(database, repositoryKey, true);
    return repositoryKey;
  } finally {
    database.$client.close();
  }
}

/** Stop `workspace`'s checkout, as `rerail stop` leaves it; returns the state before. */
export function stopTestRepository(workspace: string, databasePath = defaultRerailDatabasePath()): RepositoryStartState {
  return stopRerail(workspace, { lane: "terminal", say: () => {} }, { databasePath });
}
