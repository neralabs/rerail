/** Change the type byte of a table's root page to one SQLite rejects. Only reads that reach the page fail. */
import { closeSync, openSync, writeSync } from "node:fs";
import Database from "better-sqlite3";

/** On a closed database, so no open connection has the original page cached or in its WAL. */
export function damageTable(path: string, table: string): void {
  const db = new Database(path, { readonly: true });
  let offset: number;
  try {
    const page = Number(db.prepare("SELECT rootpage FROM sqlite_master WHERE name = ?").pluck().get(table));
    if (!(page > 1)) throw new Error(`No root page for ${table}`);
    offset = (page - 1) * Number(db.pragma("page_size", { simple: true }));
  } finally {
    db.close();
  }
  const handle = openSync(path, "r+");
  try {
    writeSync(handle, Buffer.from([0x07]), 0, 1, offset);
  } finally {
    closeSync(handle);
  }
}

/** Restore a damaged copy over a live database through SQLite so its readers see the change. */
export async function putBackDamagedTable(live: string, table: string): Promise<void> {
  const copy = `${live}.copy`;
  const db = new Database(live);
  try {
    db.pragma("busy_timeout = 10000");
    db.prepare("VACUUM INTO ?").run(copy);
  } finally {
    db.close();
  }
  damageTable(copy, table);
  const source = new Database(copy, { readonly: true });
  try {
    await source.backup(live);
  } finally {
    source.close();
  }
}
