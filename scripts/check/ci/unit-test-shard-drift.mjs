import { assignShards, platformTimes } from "../../../test/support/shards/shard-split.ts";
import { UNIT_TEST_TIMES } from "../../../test/support/shards/unit-test-times.generated.ts";
import { SHARDS, testFiles } from "./test-selection.mjs";

const DRIFT_FRACTION = 0.05;
const seconds = (ms) => (ms / 1000).toFixed(3);

/** Score a split using measured file times, not the weights that placed the files. */
function measuredLoads(paths, count, weights, measured) {
  const loads = Array(count).fill(0);
  loads[0] = measured.firstShardExtraMs;
  for (const [path, shard] of assignShards(paths, weights, count)) {
    loads[shard] += measured.files[path] ?? 0;
  }
  return loads;
}

/** Compare the slowest shards with the same files and the same measured times. */
export function compareShardTimes(paths, count, committed, measured) {
  const committedLoads = measuredLoads(paths, count, committed, measured);
  const refreshedLoads = measuredLoads(paths, count, measured, measured);
  const evenMs = committedLoads.reduce((sum, ms) => sum + ms, 0) / count;
  const improvementMs = Math.max(...committedLoads) - Math.max(...refreshedLoads);
  const overBudget = improvementMs > evenMs * DRIFT_FRACTION;
  return { committedLoads, refreshedLoads, evenMs, improvementMs, overBudget };
}

function showSplit(label, loads, evenMs) {
  const slowestMs = Math.max(...loads);
  console.log(`  ${label}: [${loads.map(seconds).join(", ")}] file-s; slowest ${seconds(slowestMs)}, excess ${seconds(slowestMs - evenMs)}`);
}

function reportPlatform(name, paths, count, committed, measured) {
  const unmeasured = paths.filter((path) => !Object.hasOwn(measured.files, path)).length;
  if (unmeasured === paths.length) throw new Error(`${name}: no measurements for the unit suite in this checkout`);
  const { committedLoads, refreshedLoads, evenMs, improvementMs, overBudget } = compareShardTimes(paths, count, committed, measured);
  console.log(`${name}: ${overBudget ? "over budget" : "within budget"}; ${paths.length - unmeasured}/${paths.length} files measured`);
  showSplit("committed", committedLoads, evenMs);
  showSplit("refreshed", refreshedLoads, evenMs);
  console.log(`  Even split ${seconds(evenMs)} file-s; improvement ${seconds(improvementMs)} file-s; budget ${seconds(evenMs * DRIFT_FRACTION)} file-s`);
  return overBudget;
}

/** Report both platforms, even when one is already over budget. Unmeasured paths affect placement, not the score. */
export function reportShardDrift(root, times) {
  const paths = [...new Set(testFiles(root))];
  const linux = reportPlatform("Linux", paths, SHARDS.linux, platformTimes(UNIT_TEST_TIMES, "linux"), times.linux);
  const windows = reportPlatform("Windows", paths, SHARDS.windows, platformTimes(UNIT_TEST_TIMES, "win32"), times.win32);
  return linux || windows;
}
