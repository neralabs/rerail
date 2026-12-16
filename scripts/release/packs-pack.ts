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
// A `canary` build of a pack (release-canary.yml; docs/release.md, "Automatic canary builds") is packed without the
// gate (`--no-gate`): the pull request that changed the pack ran the pack validation in CI, and the canary run loads
// each tarball with the canary core it ships beside, then scans with one installed from npm. `--version <id>=<version>`
// packs a pack at that version and `--git-head <sha>` records the commit in its package.json (`gitHead`, which the next
// run diffs from). `--core <version>` names the core `canary` build the packs ship beside: where npm's reading of a
// pack's core range refuses that core and Rerail's admits it, the range gains `|| >=<core's X.Y.Z>-0`
// (canaryCoreRange in core.mjs), so one `npm install` of the two works. All of these are written into the pack's
// package.json only while `npm pack` runs, and the file is put back as it was, so the checkout stays clean. The
// tarball check runs either way.
//
//   node --import tsx scripts/release/packs-pack.ts --out <dir> [--no-gate] [--version <id>=<version>]… [--git-head <sha>] [--core <version>] (<id>… | --all)
import { spawnSync, execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { z } from "zod";
import { evaluateShard, WorkerPool } from "../../conformance/languages/shards.js";
import { PACK_CHECKS, packedFileFailures, scorePortFixtures } from "../../conformance/pack-validation.js";
import { canaryCoreRange, CORE_NAME } from "./core.mjs";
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
const REQUEST_LIMIT_MS = 25 * 60_000;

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

/**
 * What a pack's package.json is given while it is packed: its version, the commit it is packed from, and the core
 * `canary` build it ships beside, whose release its core range is widened to admit in npm's reading (canaryCoreRange).
 */
interface Stamp {
  version?: string | undefined;
  gitHead?: string | undefined;
  core?: string | undefined;
}

const stampedSchema = z.looseObject({ peerDependencies: z.record(z.string(), z.string()).optional() });

/** The peerDependencies a pack whose package.json has `peerDependencies` is packed with beside core `core`, or undefined to leave them. */
function stampedPeers(id: string, peerDependencies: Record<string, string> | undefined, core: string | undefined): Record<string, string> | undefined {
  const range = peerDependencies?.[CORE_NAME];
  if (core === undefined || range === undefined) return undefined;
  let widened: string;
  try {
    widened = canaryCoreRange(range, core);
  } catch (error) {
    return fail([`${id}: ${error instanceof Error ? error.message : String(error)}`]);
  }
  if (widened === range) return undefined;
  console.log(`${id}: core range ${widened}, so npm admits core ${core} beside it too`);
  return { ...peerDependencies, [CORE_NAME]: widened };
}

/** `npm pack` of the pack in `directory`, its package.json stamped with `stamp` meanwhile and then put back as it was. */
function npmPack(id: string, directory: string, out: string, { version, gitHead, core }: Stamp): string {
  const run = (): string => execFileSync("npm", ["pack", "--json", "--ignore-scripts", "--pack-destination", out], { cwd: directory, encoding: "utf8" });
  if (version === undefined && gitHead === undefined && core === undefined) return run();
  const path = join(directory, "package.json");
  const original = readFileSync(path, "utf8");
  const manifest = stampedSchema.parse(JSON.parse(original));
  const peerDependencies = stampedPeers(id, manifest.peerDependencies, core);
  const stamped = {
    ...manifest,
    ...(version === undefined ? {} : { version }),
    ...(gitHead === undefined ? {} : { gitHead }),
    ...(peerDependencies === undefined ? {} : { peerDependencies }),
  };
  writeFileSync(path, `${JSON.stringify(stamped, null, 2)}\n`);
  try {
    return run();
  } finally {
    writeFileSync(path, original);
  }
}

/** Packs `id` into `out`, checking what the tarball holds. */
function pack(id: string, out: string, stamp: Stamp): { id: string; name: string; version: string; file: string } {
  const directory = join(PACKS, id);
  const [packed] = packedSchema.parse(JSON.parse(npmPack(id, directory, out, stamp)));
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

const USAGE = "usage: packs-pack.ts --out <dir> [--no-gate] [--version <id>=<version>]… [--git-head <sha>] [--core <version>] (<id>… | --all)";
/** The command line, read; a malformed one fails with the usage. */
function commandLine() {
  try {
    return parseArgs({
      allowPositionals: true,
      options: {
        out: { type: "string" },
        all: { type: "boolean" },
        "no-gate": { type: "boolean" },
        version: { type: "string", multiple: true },
        "git-head": { type: "string" },
        core: { type: "string" },
      },
    });
  } catch (error) {
    return fail([error instanceof Error ? error.message : String(error), USAGE]);
  }
}
const { values, positionals } = commandLine();
if (values.out === undefined) fail([USAGE]);
const out = resolve(values.out);
const ids = packIds(values.all === true ? ["--all", ...positionals] : positionals);
if (ids.length === 0) fail(["no packs named"]);
const gitHead = values["git-head"];
if (gitHead !== undefined && !/^[0-9a-f]{40}$/u.test(gitHead)) fail([`--git-head must be a 40-character commit sha, not ${gitHead}`]);
const SEMVER = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/u;
const versions = new Map<string, string>();
for (const stamp of values.version ?? []) {
  const [id = "", version = ""] = stamp.split("=");
  if (!ids.includes(id)) fail([`--version ${stamp}: ${id} is not a pack this run packs`]);
  if (!SEMVER.test(version)) fail([`--version ${stamp}: ${version} is not a semver version`]);
  versions.set(id, version);
}
const { core } = values;
if (core !== undefined) {
  if (!SEMVER.test(core)) fail([`--core ${core} is not a semver version`]);
  const unversioned = ids.filter(id => !versions.has(id));
  if (unversioned.length > 0) fail([`--core widens a canary build's core range, and ${unversioned.join(", ")} has no --version`]);
}

if (values["no-gate"] === true) {
  console.log(`packing ${ids.join(", ")} without the pack validation (--no-gate)`);
} else {
  const failures = await gate(ids);
  if (failures.length > 0) fail(failures);
}
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "manifest.json"), `${JSON.stringify(ids.map(id => pack(id, out, { version: versions.get(id), gitHead, core })), null, 2)}\n`);
