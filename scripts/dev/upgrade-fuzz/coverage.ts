/**
 * Coverage-guided upgrade properties, using the existing Vitest V8 provider. A four-byte seed draws a complete
 * repository/home and crash schedule through test/support/upgrade/. Mutate retained seeds (bit flips and arithmetic),
 * retaining an input only when it reaches a new source branch, statement or function. This guides the JS migration
 * implementation, not native engine coverage. PR tests remain deterministic; this longer search runs in fuzz.yml.
 *
 * node --import tsx scripts/dev/upgrade-fuzz/coverage.ts --seconds 7200 [--out tmp/upgrade-coverage] [--first 1000]
 * Replay any finding with RERAIL_UPGRADE_SEEDS=<seed>-<seed> npx vitest run test/upgrade/.
 */
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { parseArgs } from "node:util";
import { z } from "zod";
import { random } from "../../../test/support/upgrade/random.js";

const root = resolve(import.meta.dirname, "../../..");
const { values } = parseArgs({ options: {
  seconds: { type: "string", default: "7200" },
  out: { type: "string", default: "tmp/upgrade-coverage" },
  first: { type: "string", default: "1000" },
  iterations: { type: "string" },
} });
const seconds = Number(values.seconds);
const first = Number(values.first);
const limit = values.iterations === undefined ? Infinity : Number(values.iterations);
if (!Number.isSafeInteger(seconds) || seconds <= 0 || !Number.isSafeInteger(first) || first < 0 || first > 0xffffffff || !(limit > 0)) {
  throw new Error("seconds and iterations must be positive; first must be a uint32 seed");
}
const out = resolve(values.out!);
mkdirSync(out, { recursive: true });
const corpusPath = join(out, "corpus.json");
const seedSchema = z.number().int().min(0).max(0xffffffff);
const resultSeedSchema = z.object({ seed: seedSchema });
const corpus = existsSync(corpusPath) ? z.array(seedSchema).nonempty().parse(JSON.parse(readFileSync(corpusPath, "utf8"))) : [first];
const draw = random(first);
const covered = new Set<string>();
const resultsPath = join(out, "results.jsonl");
const attempted = new Set<number>(existsSync(resultsPath)
  ? readFileSync(resultsPath, "utf8").trim().split("\n").filter(Boolean).map(line => resultSeedSchema.parse(JSON.parse(line)).seed)
  : []);
const deadline = Date.now() + seconds * 1000;
let failures = 0;
let iterations = 0;

interface FileCoverage {
  s: Record<string, number>;
  f: Record<string, number>;
  b: Record<string, number[]>;
  statementMap: Record<string, unknown>;
  fnMap: Record<string, unknown>;
  branchMap: Record<string, unknown>;
}

const DEFAULT_CRASH_BUDGET_MS = "120000";
const MIN_ITERATION_REMAINING_MS = 60_000;

while (Date.now() < deadline && iterations < limit) {
  const remainingMs = deadline - Date.now();
  if (iterations > 0 && remainingMs < MIN_ITERATION_REMAINING_MS) break;
  const parent = draw.pick(corpus);
  let seed = iterations === 0 ? parent : draw.pick([
    (parent ^ (1 << draw.int(0, 31))) >>> 0,
    (parent + draw.int(-32, 32)) >>> 0,
    draw.int(0, 0xffffffff),
  ]);
  while (attempted.has(seed)) seed = (seed + 1) >>> 0;
  attempted.add(seed);
  const dir = join(out, `seed-${seed}`);
  mkdirSync(dir, { recursive: true });
  const run = spawnSync("nice", ["-n", "19", join(root, "node_modules/.bin/vitest"), "run", "test/upgrade/",
    "--maxWorkers=1", "--reporter=dot", "--coverage.enabled", "--coverage.provider=v8", "--coverage.reporter=json", "--coverage.reportOnFailure",
    `--coverage.reportsDirectory=${dir}`, "--coverage.include=src/cli/migration/**",
    "--coverage.include=src/cli/config/**", "--coverage.include=src/engine/migration/**",
    "--coverage.include=src/engine/catalog/migration/**", "--coverage.include=src/engine/storage/**",
    "--coverage.include=src/engine/catalog/home-rules/**",
  ], { cwd: root, encoding: "utf8", maxBuffer: 32 * 1024 * 1024, timeout: Math.min(600_000, Math.max(MIN_ITERATION_REMAINING_MS, remainingMs)),
    env: {
      ...process.env,
      RERAIL_UPGRADE_SEEDS: `${seed}-${seed}`,
      RERAIL_UPGRADE_CRASH_BUDGET_MS: process.env.RERAIL_UPGRADE_CRASH_BUDGET_MS ?? DEFAULT_CRASH_BUDGET_MS,
    },
  });
  // The provider cleans its reports directory before starting; restore it even if collection failed.
  mkdirSync(dir, { recursive: true });
  const timedOut = (run.error as NodeJS.ErrnoException | undefined)?.code === "ETIMEDOUT";
  if (timedOut) {
    if (Date.now() >= deadline && iterations > 0) {
      console.log(`stopped seed ${seed} at budget deadline (${seconds}s)`);
      break;
    }
    failures += 1;
    writeFileSync(join(dir, "failure.log"), `${run.error?.message ?? ""}\n${run.stdout}\n${run.stderr}`);
    const result = { seed, parent, novel: 0, covered: covered.size, corpus: corpus.length, failed: true, timedOut: true };
    appendFileSync(resultsPath, `${JSON.stringify(result)}\n`);
    console.log(JSON.stringify(result));
    iterations += 1;
    continue;
  }
  const reportPath = join(dir, "coverage-final.json");
  if (!existsSync(reportPath)) {
    writeFileSync(join(dir, "failure.log"), `${run.error?.message ?? ""}\n${run.stdout}\n${run.stderr}`);
    throw new Error(`seed ${seed}: no coverage report; see ${dir}/failure.log`);
  }
  const report = JSON.parse(readFileSync(reportPath, "utf8")) as Record<string, FileCoverage>;
  let novel = 0;
  for (const [file, coverage] of Object.entries(report)) {
    const source = relative(root, file);
    for (const [kind, counts, locations] of [
      ["statement", coverage.s, coverage.statementMap],
      ["function", coverage.f, coverage.fnMap],
      ["branch", coverage.b, coverage.branchMap],
    ] as const) {
      for (const [id, count] of Object.entries(counts)) {
        for (const [arm, hits] of (Array.isArray(count) ? count : [count]).entries()) {
          if (hits <= 0) continue;
          const key = `${source}:${kind}:${JSON.stringify(locations[id])}:${arm}`;
          if (covered.has(key)) continue;
          covered.add(key);
          novel += 1;
        }
      }
    }
  }
  if (covered.size === 0) throw new Error("coverage did not reach migration sources");
  if (novel > 0 && !corpus.includes(seed)) corpus.push(seed);
  writeFileSync(corpusPath, `${JSON.stringify(corpus)}\n`);
  const failed = run.status !== 0;
  if (failed) {
    failures += 1;
    writeFileSync(join(dir, "failure.log"), `${run.error?.message ?? ""}\n${run.stdout}\n${run.stderr}`);
  }
  const result = { seed, parent, novel, covered: covered.size, corpus: corpus.length, failed };
  appendFileSync(resultsPath, `${JSON.stringify(result)}\n`);
  console.log(JSON.stringify(result));
  iterations += 1;
}
console.log(`${iterations} inputs, ${covered.size} covered locations, ${corpus.length} corpus seeds, ${failures} failures`);
process.exitCode = failures === 0 ? 0 : 1;
