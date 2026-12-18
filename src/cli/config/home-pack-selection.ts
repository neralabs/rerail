/**
 * The packs this machine's Rerail runs in a repository by its own choice: the database's pack attachments for the
 * repository (`rule_attachments`, set by set-up, `rerail packs add` and the dashboard), each with the version installed
 * in the Rerail home. A repository that lists its packs in a file (`.rerail/rerail.json` or `.rerail/packs.json`) never
 * lists these: a session runs them beside the file's packs, and a scan with the file does not run them. `rerail config
 * migrate` names them, so a move to `.rerail/rerail.json` drops none silently, and lists them in the file only when the
 * person asks (`--add-home-packs`). Read-only: the database is opened as it is, an earlier release's included, and
 * never changed, and no pack is compiled.
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { localSources, installedPackDirectories, installedPackageName } from "../../engine/catalog/rule-catalog.js";
import { rulePackShortName } from "../../engine/catalog/rule-packs.js";
import { lookupCheckout } from "../../engine/catalog/repository-registry.js";
import { WORKTREE_PACK_ID } from "../../engine/catalog/worktree-pack.js";
import { openSqliteDatabase } from "../../engine/storage/database.js";
import { RERAIL_DATABASE_FILE } from "../../engine/storage/rerail-home.js";

/** A pack this machine attaches to the repository. */
export interface HomePack {
  /** The pack's id, as the attachment names it. */
  readonly id: string;
  /** The folders it is attached at, `/`-separated; empty for the whole repository. */
  readonly folders: readonly string[];
  /** Its npm package and the version installed in the home; undefined when it is not installed from npm. */
  readonly installed?: { readonly packageName: string; readonly version: string };
  /** Why it cannot be listed in the repository's file, when it cannot: kept in a folder on this machine, or not installed. */
  readonly unlistable?: string;
}

/** What this machine attaches to a repository: its packs, or why they could not be read. */
export interface HomePackSelection {
  readonly packs: readonly HomePack[];
  /** Why the database could not be read; the packs are then empty. */
  readonly problem?: string;
}

/** What the home's installed packs are, by pack id: package, version, and whether a folder or tarball on this machine is the source. */
function installedById(home: string): Map<string, { packageName: string; version: string; local: boolean }> {
  const directories = installedPackDirectories(home);
  const local = localSources(home, directories);
  const byId = new Map<string, { packageName: string; version: string; local: boolean }>();
  for (const directory of directories) {
    try {
      const pack = JSON.parse(readFileSync(join(directory, "pack.json"), "utf8")) as { id?: unknown };
      const manifest = JSON.parse(readFileSync(join(directory, "package.json"), "utf8")) as { version?: unknown };
      if (typeof pack.id !== "string" || typeof manifest.version !== "string") continue;
      byId.set(pack.id, { packageName: installedPackageName(directory), version: manifest.version, local: local.has(directory) });
    } catch {
      // A pack whose files cannot be read is one the catalog leaves out too; its attachment says it is not installed.
    }
  }
  return byId;
}

/**
 * The packs the Rerail home `home` attaches to the repository whose checkout is at `root`, in id order. None when the
 * home has no database or does not know the repository; a database it cannot read is a problem, never an error.
 */
export function homePackSelection(home: string, root: string): HomePackSelection {
  const path = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(path)) return { packs: [] };
  let rows: { folder: string; id: string }[];
  try {
    // Read-only and without this build's schema steps: the tables read here have the shape 0.2.7 gave them, and a
    // database the daemon has not upgraded since `rerail update` is read as it is, never changed.
    const database = openSqliteDatabase(path, { readonly: true });
    try {
      const checkout = lookupCheckout(database, root);
      if (checkout === undefined) return { packs: [] };
      rows = database.$client
        .prepare("SELECT folder, source_id AS id FROM rule_attachments WHERE repository_key = ? AND source_kind = 'pack' AND source_id <> ? ORDER BY source_id, folder")
        .all(checkout.repositoryKey, WORKTREE_PACK_ID) as { folder: string; id: string }[];
    } finally {
      database.$client.close();
    }
  } catch (error) {
    return { packs: [], problem: `${path} could not be read: ${error instanceof Error ? error.message : String(error)}` };
  }
  const installed = installedById(home);
  const folders = new Map<string, string[]>();
  for (const row of rows) folders.set(row.id, [...folders.get(row.id) ?? [], row.folder]);
  return {
    packs: [...folders].map(([id, at]): HomePack => {
      // An attachment at the whole repository covers its folders' attachments too.
      const where = at.includes("") ? [] : at;
      const found = installed.get(id);
      if (found === undefined) return { id, folders: where, unlistable: "it is not installed in this machine's Rerail" };
      if (found.local) return { id, folders: where, unlistable: "it is installed from a folder or tarball on this machine" };
      return { id, folders: where, installed: { packageName: found.packageName, version: found.version } };
    }),
  };
}

/** `pack` as an entry of `.rerail/rerail.json`'s `packs`: pinned at the version installed here, at its folders. */
export function homePackEntry(pack: HomePack & { readonly installed: NonNullable<HomePack["installed"]> }): Record<string, unknown> {
  return {
    id: rulePackShortName(pack.installed.packageName),
    version: pack.installed.version,
    ...(pack.folders.length === 0 ? {} : { folders: pack.folders }),
  };
}

/** How messages name `pack`: its id, the version installed here, and its folders. */
export function homePackLabel(pack: HomePack): string {
  const version = pack.installed === undefined ? "" : ` ${pack.installed.version}`;
  return `${pack.id}${version}${pack.folders.length === 0 ? "" : ` (${pack.folders.join(", ")})`}`;
}
