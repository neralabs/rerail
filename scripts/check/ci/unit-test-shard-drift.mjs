import { assignShards } from "../../../test/support/shards/shard-split.ts";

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
  return { committedLoads, refreshedLoads, evenMs, improvementMs, overBudget: false };
}
