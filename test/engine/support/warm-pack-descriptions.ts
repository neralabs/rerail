/**
 * Reads every shipped pack's `.rerail` rules once, before the first test file, as the catalog reads them when it loads
 * a pack (`describeRerailPolicies`, the product's child and budgets). vitest.config.ts loads this module as a global
 * setup after the run folder's (`test/support/temporary/run-folder.ts`), in vitest's own process.
 *
 * What a read keeps, each file's description and the images it was made from, goes to the engine build's image store
 * in the temporary folder (`$TMPDIR/rerail-images/<build>.sqlite`, decision 0724 §4), which the run folder's setup has
 * pointed at the run's folder by then. Every test file of the run, and every process it starts, has that temporary
 * folder; their own homes (`test/support/setup-rerail-home.ts`) hold the catalog's records, not the images. So a test
 * that loads a shipped pack reads it warm, under 0.2 s, wherever the shard put it, instead of the first test of a shard
 * to load the Python pack paying its cold read (about 8 s on 2 Linux cores, 37 s on a Windows runner) inside its own
 * time limit (30 s on Windows, `testTimeout`). The run pays the shipped packs' cold reads once instead: 11.7 s on a
 * 4-core Linux machine.
 *
 * A pack read here is read again by its tests: what they assert is their own read, and a read that fails here only
 * leaves that test to read the pack cold, as before. The descriptions are kept by each file's path as it is asked for,
 * so the paths are made as the tests make theirs: from this module's URL.
 */
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { describeRerailPolicies } from "../../../src/engine/rr/rr-runner.js";
import { inRunFolder } from "../../support/temporary/run-folder.js";

/** The shipped packs' folder. */
const PACKS = fileURLToPath(new URL("../../../packs/", import.meta.url));

/** Each shipped pack's `.rerail` rule files, its `rules/lib` tables left to the reads that include them. */
function packRuleFiles(): string[][] {
  return readdirSync(PACKS, { withFileTypes: true })
    .filter(entry => entry.isDirectory())
    .map(entry => join(PACKS, entry.name, "rules"))
    .filter(rules => existsSync(rules))
    .map(rules => readdirSync(rules, { withFileTypes: true }).filter(entry => entry.isFile() && entry.name.endsWith(".rerail")).map(entry => join(rules, entry.name)))
    .filter(files => files.length > 0);
}

/** Set once a run has read the packs: a run a test starts inside it, which shares its folder, reads them no more. */
const WARMED = "RERAIL_TEST_PACKS_WARMED";

export default async function warmPackDescriptions(): Promise<void> {
  // Only into a run's folder, which the run removes: a run whose folder was refused keeps the temp folder it had, and
  // its tests read the packs cold, as runs did before.
  if (!inRunFolder() || process.env[WARMED] === "1") return;
  // One pack a call, as the catalog reads them: each within the describe's own deadline.
  for (const files of packRuleFiles()) await describeRerailPolicies(files);
  process.env[WARMED] = "1";
}
