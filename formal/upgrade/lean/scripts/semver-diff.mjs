// Recomputes each line `lake exe semver-diff` prints with node-semver and fails on any difference.
// Usage: lake exe semver-diff | node scripts/semver-diff.mjs   (semver resolved from the working directory, or SEMVER_PATH)
import { createRequire } from "node:module";
import { createInterface } from "node:readline";

const require = createRequire(process.env.SEMVER_PATH ?? `${process.cwd()}/`);
const semver = require("semver");
const options = { includePrerelease: true };
let checked = 0;
let differ = 0;
for await (const line of createInterface({ input: process.stdin })) {
  const [kind, a, b, expected] = line.split("\t");
  const actual = kind === "S" ? semver.satisfies(a, b, options) : semver.intersects(a, b, options);
  checked += 1;
  if (String(actual) !== expected) {
    differ += 1;
    if (differ <= 20) console.log(`differs: ${kind} ${JSON.stringify(a)} ${JSON.stringify(b)}: model ${expected}, node-semver ${actual}`);
  }
}
console.log(`node-semver ${require("semver/package.json").version}: ${checked} cases, ${differ} differ`);
process.exit(differ === 0 && checked > 0 ? 0 : 1);
