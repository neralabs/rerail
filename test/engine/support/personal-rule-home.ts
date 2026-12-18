import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { syncHomeRules, withHomeRulesLock } from "../../../src/engine/catalog/home-rules/home-rule-sync.js";
import { upsertLibraryRule } from "../../../src/engine/catalog/rule-library.js";
import { migrationWriter } from "../../../src/engine/migration/upgrade-migration.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE } from "../../../src/engine/index.js";
import { codeRule, testBundle } from "../../support/rule-configuration-builders.js";

/** A real mechanically ported personal rule, with an authored edit available after rollback has been checked. */
export async function personalRuleHome(home: string): Promise<{ id: string; author(): Promise<void>; close(): void }> {
  const id = "local:no-print";
  const db = openRerailDatabase(join(home, RERAIL_DATABASE_FILE));
  const installed = testBundle();
  const sync = async (): Promise<void> => {
    await withHomeRulesLock(home, async () => syncHomeRules(db, { home, installed, start: true }, migrationWriter(undefined, home)));
  };
  try {
    upsertLibraryRule(db, installed, codeRule(id), "code");
    await sync();
  } catch (error) {
    db.$client.close();
    throw error;
  }
  return {
    id,
    async author() {
      await writeFile(join(home, "rules", "no-print.json"), JSON.stringify(codeRule(id, { message: "Authored edit" })));
      await sync();
    },
    close() { db.$client.close(); },
  };
}
