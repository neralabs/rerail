import Database from "better-sqlite3";

/**
 * A connection of a test's own for writing a database's rows without waiting for the disk (`synchronous = OFF`): its
 * commits sync nothing, nor does the checkpoint it runs when it closes as the file's last connection. Its writes still
 * reach every other connection through the operating system, so only a power cut could tell, and no case that writes
 * through it tests one. The product's own connections keep their settings.
 */
export function unsyncedWriter(path: string, options?: Database.Options): Database.Database {
  const database = new Database(path, options);
  database.pragma("synchronous = OFF");
  return database;
}
