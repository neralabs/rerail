/**
 * `rerail migrate`'s crash property over drawn 0.2.x repositories and homes (`test/support/upgrade/migrate-properties.ts`
 * says what it proves; `crash.ts` lists what a modelled fault leaves out), the fourth of four files that share its seeds.
 * A failure names its seed; `RERAIL_UPGRADE_SEEDS=<seed>-<seed>` runs that case alone, and the fuzz workflow runs many
 * more (`scripts/dev/upgrade-fuzz/run.sh`).
 */
import * as fs from "node:fs";
import { describe, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
import { expectCrashRecovery } from "../support/upgrade/migrate-properties.js";
import { RUN_TIMEOUT, useMigrationFolders } from "../support/upgrade/migration-state.js";
import { CRASH, fileSeeds } from "../support/upgrade/seed-shares.js";

useMigrationFolders();

const seeds = fileSeeds(CRASH, import.meta.url);

describe.skipIf(seeds.length === 0)("rerail migrate over drawn 0.2.x repositories and homes", () => {
  it.each(seeds)("leaves, after a crash at any change and a run, what a run without the crash leaves (seed %i)", { timeout: RUN_TIMEOUT * 4 }, async seed => {
    await expectCrashRecovery(fs, seed);
  });
});
