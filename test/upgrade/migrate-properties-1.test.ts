/**
 * `rerail migrate`'s properties over drawn 0.2.x repositories and homes (`test/support/upgrade/migrate-properties.ts`
 * says what each proves), the first of three files that share the no-loss property's seeds. A failure names its seed;
 * `RERAIL_UPGRADE_SEEDS=<seed>-<seed>` runs that case alone, and the fuzz workflow runs many more
 * (`scripts/dev/upgrade-fuzz/run.sh`).
 */
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { openRerailDatabase, recordCheckout } from "../../src/engine/index.js";
import { rowsOf027 } from "../support/upgrade/homes.js";
import { expectNoLoss } from "../support/upgrade/migrate-properties.js";
import { migrated, planted, REPOSITORY_KEY, RUN_TIMEOUT, useMigrationFolders } from "../support/upgrade/migration-state.js";
import { fileSeeds, NO_LOSS } from "../support/upgrade/seed-shares.js";

useMigrationFolders();

describe("rerail migrate over drawn 0.2.x repositories and homes", () => {
  it.each(["normal", "linked", "bare"] as const)("keeps settings and attachment owners resolvable from a real %s clone", { timeout: RUN_TIMEOUT }, async layout => {
    const state = await planted(2, layout);
    const path = join(state.home, "rerail.sqlite");
    const before = rowsOf027(path, ["rule_settings", "rule_attachments"]);
    for (const migratedAlready of [false, true]) {
      if (migratedAlready) await migrated(state);
      const db = openRerailDatabase(path);
      try {
        expect(recordCheckout(db, state.root, "person").repositoryKey).toBe(REPOSITORY_KEY);
      } finally {
        db.$client.close();
      }
      expect(rowsOf027(path, ["rule_settings", "rule_attachments"])).toEqual(before);
    }
  });

  it.each(fileSeeds(NO_LOSS, import.meta.url))("loses nothing, keeps ids, is idempotent and deterministic, and update writes no repository file (seed %i)", { timeout: RUN_TIMEOUT }, expectNoLoss);
});
