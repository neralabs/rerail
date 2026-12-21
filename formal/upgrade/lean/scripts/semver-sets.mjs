// Prints the comparator sets node-semver parses each range literal the Lean model uses to (assumption A1).
// Usage: node scripts/semver-sets.mjs   (semver resolved from the working directory, or SEMVER_PATH)
import { createRequire } from "node:module";

const require = createRequire(process.env.SEMVER_PATH ?? `${process.cwd()}/`);
const semver = require("semver");
const literals = [">=0.2.1", ">=0.3.0-0", ">=0.3.0", "<0.3.0-0", ">=0.3.2-0", "<0.3.2-0", ">=0.3.3-0", "<0.3.3-0", ">=0.2.1 <0.3.0-0 || >=0.3.0-0"];
for (const literal of literals) {
  const sets = new semver.Range(literal, { includePrerelease: true }).set.map(set => set.map(comparator => comparator.value || "*"));
  console.log(`${literal}\t${JSON.stringify(sets)}`);
}
