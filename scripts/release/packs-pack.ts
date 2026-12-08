#!/usr/bin/env node
// The publish gate, then the tarballs: runs the whole pack validation for the named packs, packs each with `npm pack`,
// and checks that each tarball holds only package.json and what the pack's `files` publishes, and no validation
// material. Writes the tarballs and manifest.json (`[{ id, name, version, file }]`) to --out. Needs the built native
// engine and the packs' test data, as the pack tests do.
//
// The validation is the pack tests (test/engine/catalog/packs.test.ts and packs-rerail/, every check and every rule)
// with check 4's fixture scoring left out, as CI's unit tests leave it out (RERAIL_PACK_FIXTURES_IN_CONFORMANCE), and
// that scoring apart (scorePortFixtures), on the conformance check's pool of worker processes, one per core and per
// 5 GiB of memory. In the tests, check 4 scores a pack's fixtures one job at a time, under one test's 600 s limit:
// Python's took most of it, and on a slower runner all of it (core 0.2.5's release).
//
//   node --import tsx scripts/release/packs-pack.ts --out <dir> (<id>… | --all)
import { spawnSync, execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { z } from "zod";
import { evaluateShard, WorkerPool } from "../../conformance/languages/shards.js";
import { PACK_CHECKS, packedFileFailures, scorePortFixtures } from "../../conformance/pack-validation.js";
import { gateFailures, packIds, PACKS, ROOT } from "./packs.mjs";

const reportSchema = z.object({
  testResults: z.array(z.object({ assertionResults: z.array(z.object({ ancestorTitles: z.array(z.string()), title: z.string(), status: z.string() })) })),
});
const packedSchema = z.tuple([z.object({ filename: z.string(), name: z.string(), version: z.string() })]);
const manifestSchema = z.object({ files: z.array(z.string()) });

function fail(lines: string[]): never {
  for (const line of lines) console.error(`::error::${line}`);
  process.exit(1);
}

/** How long a worker may take over one request of the fixture scoring before the gate fails, naming it. */
const REQUEST_LIMIT_MS = 10 * 60_000;

/** Runs the pack tests for `ids`, check 4's fixture scoring left out; their failures, empty when every pack passes. */
function testPacks(ids: string[], scratch: string): string[] {
  const report = join(scratch, "report.json");
  const vitest = join(ROOT, "node_modules", ".bin", "vitest");
  // One file at a time: the packs-rerail/ files split the packs for CI's unit shards, and run side by side on one
  // runner they share its cores. In turn, each pack is validated as fast as packs.test.ts alone did it.
  const run = spawnSync(
    vitest,
    ["run", "test/engine/catalog/packs.test.ts", "test/engine/catalog/packs-rerail/", "--no-file-parallelism", "-t", `^pack (${ids.join("|")}) `, "--reporter=default", "--reporter=json", `--outputFile.json=${report}`],
    { cwd: ROOT, stdio: "inherit", env: { ...process.env, RERAIL_PACK_FIXTURES_IN_CONFORMANCE: "1" } },
  );
  if (run.error !== undefined) return [`the pack validation did not run: ${run.error.message}`];
  const failures = gateFailures(reportSchema.parse(JSON.parse(readFileSync(report, "utf8"))), ids, PACK_CHECKS.length);
  if (run.status !== 0 && failures.length === 0) failures.push(`the pack validation exited with ${run.status}`);
  return failures;
}

/** Check 4's fixture scoring of `ids` on a pool of worker processes; its failures, `<id>: check 4: ports: ...`. */
async function scoreFixtures(ids: string[], scratch: string): Promise<string[]> {
  const pool = new WorkerPool({ requestLimitMs: REQUEST_LIMIT_MS });
  const failures: string[] = [];
  try {
    for (const id of ids) {
      const started = Date.now();
      let jobs: number | undefined;
      const found = await scorePortFixtures(join(PACKS, id), async (loaded, options) => {
        const results = join(scratch, "conformance", id);
        jobs = await evaluateShard(pool, [loaded.directory], options, { index: 1, count: 1 }, results);
        return pool.report(loaded.directory, options, results);
      });
      const seconds = Math.round((Date.now() - started) / 1000);
      console.log(jobs === undefined ? `${id}: no fixtures scored (no conformance.json, or check 4 fails reading it)` : `${id}: scored check 4's fixtures, ${jobs} jobs on ${pool.size} workers, in ${seconds} s`);
      failures.push(...found.map(failure => `${id}: check 4: ports: ${failure}`));
    }
  } catch (error) {
    failures.push(`the fixture scoring did not finish: ${error instanceof Error ? error.message : String(error)}`);
  } finally {
    pool.close();
  }
  return failures;
}

/** Runs the pack validation for `ids`; its failures, empty when every pack passes. */
async function gate(ids: string[]): Promise<string[]> {
  const scratch = mkdtempSync(join(tmpdir(), "rerail-pack-gate-"));
  try {
    const tested = testPacks(ids, scratch);
    return [...tested, ...(await scoreFixtures(ids, scratch))];
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

/** Packs `id` into `out`, checking what the tarball holds. */
function pack(id: string, out: string): { id: string; name: string; version: string; file: string } {
  const directory = join(PACKS, id);
  const [packed] = packedSchema.parse(JSON.parse(execFileSync("npm", ["pack", "--json", "--ignore-scripts", "--pack-destination", out], { cwd: directory, encoding: "utf8" })));
  const entries = execFileSync("tar", ["-tzf", join(out, packed.filename)], { encoding: "utf8" })
    .split("\n")
    .filter(entry => entry !== "" && !entry.endsWith("/"))
    .map(entry => entry.replace(/^package\//u, ""));
  const { files } = manifestSchema.parse(JSON.parse(readFileSync(join(directory, "package.json"), "utf8")));
  const failures = packedFileFailures(files, entries);
  if (failures.length > 0) fail(failures.map(failure => `${id} tarball: ${failure}`));
  console.log(`packed ${packed.name}@${packed.version}: ${entries.length} files`);
  return { id, name: packed.name, version: packed.version, file: packed.filename };
}

const args = process.argv.slice(2);
const outAt = args.indexOf("--out");
const outArgument = outAt === -1 ? undefined : args[outAt + 1];
if (outArgument === undefined) fail(["usage: packs-pack.ts --out <dir> (<id>… | --all)"]);
const out = resolve(outArgument);
const ids = packIds(args.filter((_, index) => index !== outAt && index !== outAt + 1));
if (ids.length === 0) fail(["no packs named"]);

const failures = await gate(ids);
if (failures.length > 0) fail(failures);
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "manifest.json"), `${JSON.stringify(ids.map(id => pack(id, out)), null, 2)}\n`);
