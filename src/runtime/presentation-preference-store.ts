import { isAbsolute } from "node:path";
import type Database from "better-sqlite3";
import { and, asc, eq } from "drizzle-orm";
import type { RerailHost } from "../engine/adapter-contract.js";
import { LazyReadonlyRerailDatabase, openRerailDatabase, type RerailDatabase } from "../engine/storage/database.js";
import { presentationPreferences, type PresentationPreference, type PresentationPresence } from "../engine/storage/schema.js";
import { physicalPath } from "../engine/catalog/checkout-control.js";

const effectiveStatements = new WeakMap<Database.Database, Database.Statement<[string, string, string, string], PresentationPresence>>();

function effectiveStatement(database: RerailDatabase): Database.Statement<[string, string, string, string], PresentationPresence> {
  const client = database.$client;
  let cached = effectiveStatements.get(client);
  if (cached === undefined) {
    cached = client
      .prepare<[string, string, string, string], PresentationPresence>(
        "SELECT presence FROM presentation_preferences WHERE repository IN (?, '') AND host IN (?, '') ORDER BY (repository = ?) DESC, (host = ?) DESC LIMIT 1",
      )
      .pluck() as Database.Statement<[string, string, string, string], PresentationPresence>;
    effectiveStatements.set(client, cached);
  }
  return cached;
}

/** Match project path identity even through symlinks or not-yet-created descendants. */
function repositoryKey(repository: string): string {
  if (repository === "") return "";
  if (!isAbsolute(repository)) throw new Error("Presentation repositories must be absolute paths");
  return physicalPath(repository);
}

/** Database-local user settings. The daemon alone owns the writable store. */
export class SqlitePresentationPreferenceStore {
  readonly #reader: LazyReadonlyRerailDatabase;
  #writer: RerailDatabase | undefined;

  constructor(path: string) {
    this.#reader = new LazyReadonlyRerailDatabase(path);
  }

  get #database(): RerailDatabase {
    this.#writer ??= openRerailDatabase(this.#reader.path);
    return this.#writer;
  }

  list(): PresentationPreference[] {
    return this.#reader.open()?.select().from(presentationPreferences)
      .orderBy(asc(presentationPreferences.repository), asc(presentationPreferences.host)).all() ?? [];
  }

  upsert(preference: PresentationPreference): PresentationPreference {
    return this.#database.insert(presentationPreferences)
      .values({ ...preference, repository: repositoryKey(preference.repository) })
      .onConflictDoUpdate({
        target: [presentationPreferences.repository, presentationPreferences.host],
        set: { presence: preference.presence },
      })
      .returning().get()!;
  }

  remove(repository: string, host: PresentationPreference["host"]): number {
    return this.#database.delete(presentationPreferences)
      .where(and(eq(presentationPreferences.repository, repositoryKey(repository)), eq(presentationPreferences.host, host)))
      .returning({ repository: presentationPreferences.repository }).all().length;
  }

  effective(repository: string, host: RerailHost): PresentationPresence {
    const key = repositoryKey(repository);
    const reader = this.#reader.open();
    if (reader === undefined) return "compact";
    return effectiveStatement(reader).get(key, host, key, host) ?? "compact";
  }

  close(): void {
    this.#reader.close();
    this.#writer?.$client.close();
  }
}
