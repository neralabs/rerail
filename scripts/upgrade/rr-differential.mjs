#!/usr/bin/env node
// Differential check of `.rerail` rules across two Rerail builds: does a rule written for the old one still load
// on the new one, and does it find the same things?
//
//   node scripts/upgrade/rr-differential.mjs --old <rerail> --new <rerail> [--jobs 2] [--timeout-ms 600000]
//        [--out results.jsonl] [--examples-repo <dir>]... <rule.rerail | folder>...
//
// Each rule file is run with `rerail rules test <file> --repo <empty repo> --json` on both builds: its own `.test`
// blocks, compared test by test on their findings (`Rule at "path":line`, sorted), not on pass or fail alone.
// Each `--examples-repo` (a Git checkout whose `.rerail/` lists the rules: `.rerail/rules/` or repository packs) is
// scanned with `rerail scan --repo <dir> --json --no-send` on both builds, and its violations are compared by rule,
// code, path, span, message and mode. Every build runs with a Rerail home of its own under a scratch folder, so the
// computer's own Rerail is never read or written.
//
// The verdict per file is `same`, `new-refuses` (the new build cannot load or test it: the error is kept),
// `old-refuses`, `both-refuse`, `both-tests-fail` or `differs` (the tests' findings differ: each difference is listed). Exit code 0 when
// every file and every scan is `same`, 1 otherwise, 2 for a usage error. A scan that did not complete is
// `scan-incomplete`, never evidence of equivalence even if both scans failed in the same way.

import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    old: { type: "string" },
    new: { type: "string" },
    jobs: { type: "string", default: "2" },
    "timeout-ms": { type: "string", default: "600000" },
    out: { type: "string" },
    "examples-repo": { type: "string", multiple: true, default: [] },
  },
});

if (values.old === undefined || values.new === undefined || (positionals.length === 0 && values["examples-repo"].length === 0)) {
  console.error("usage: rr-differential.mjs --old <rerail> --new <rerail> [--jobs N] [--out file.jsonl] [--examples-repo <dir>]... <rule.rerail | folder>...");
  process.exit(2);
}

const builds = [
  { label: "old", bin: resolve(values.old) },
  { label: "new", bin: resolve(values.new) },
];
const jobs = Number(values.jobs);
const timeoutMs = Number(values["timeout-ms"]);
if (!Number.isSafeInteger(jobs) || jobs < 1 || !Number.isSafeInteger(timeoutMs) || timeoutMs < 1) {
  console.error("--jobs and --timeout-ms must be positive integers");
  process.exit(2);
}
const scratch = mkdtempSync(join(tmpdir(), "rr-differential-"));
const emptyRepo = join(scratch, "empty-repo");
mkdirSync(emptyRepo);
await run("git", ["init", "-q", emptyRepo], {}, 60_000);

/** Every `.rerail` file under the given paths, sorted, skipping dependency and build folders. */
function ruleFiles(inputs) {
  const out = [];
  const walk = (path) => {
    const info = statSync(path);
    if (info.isFile()) {
      if (path.endsWith(".rerail")) out.push(path);
      return;
    }
    for (const entry of readdirSync(path, { withFileTypes: true })) {
      if (entry.name === "node_modules" || entry.name === ".git" || entry.name === "target") continue;
      walk(join(path, entry.name));
    }
  };
  for (const input of inputs) walk(resolve(input));
  return [...new Set(out)].sort();
}

function run(command, args, env, limitMs) {
  return new Promise((done) => {
    const child = spawn(command, args, { env: { ...process.env, ...env }, stdio: ["ignore", "pipe", "pipe"] });
    const stdout = [];
    const stderr = [];
    child.stdout.on("data", (chunk) => stdout.push(chunk));
    child.stderr.on("data", (chunk) => stderr.push(chunk));
    const timer = setTimeout(() => child.kill("SIGKILL"), limitMs);
    child.on("error", (error) => {
      clearTimeout(timer);
      done({ code: null, signal: null, stdout: "", stderr: error.message });
    });
    child.on("close", (code, signal) => {
      clearTimeout(timer);
      done({ code, signal, stdout: Buffer.concat(stdout).toString("utf8"), stderr: Buffer.concat(stderr).toString("utf8") });
    });
  });
}

function environmentFor(build, worker) {
  const home = join(scratch, `home-${build.label}-${worker}`);
  const temporary = join(scratch, `tmp-${build.label}-${worker}`);
  mkdirSync(home, { recursive: true });
  mkdirSync(temporary, { recursive: true });
  return { RERAIL_HOME: home, TMPDIR: temporary, TMP: temporary, TEMP: temporary };
}

function parseJson(text) {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/** One build's `rules test` of a file, reduced to what must be equal across builds. */
async function testFile(build, worker, file) {
  const result = await run(build.bin, ["rules", "test", file, "--repo", emptyRepo, "--json"], environmentFor(build, worker), timeoutMs);
  const report = parseJson(result.stdout);
  if (report === null) {
    return { loaded: false, error: (result.signal !== null ? `killed (${result.signal})` : `exit ${result.code}: `) + result.stderr.trim().split("\n").slice(-3).join(" | ") };
  }
  if (report.valid !== true) return { loaded: false, error: String(report.error ?? "invalid") };
  const tests = {};
  for (const test of report.tests ?? []) {
    tests[`${test.test}:${test.line}`] = { status: test.status, findings: [...(test.findings ?? [])].sort(), failures: test.failures ?? [] };
  }
  return { loaded: true, tests, warnings: result.stderr.split("\n").filter((line) => line.includes("warning")) };
}

function compareTests(oldRun, newRun) {
  const differences = [];
  const names = new Set([...Object.keys(oldRun.tests), ...Object.keys(newRun.tests)]);
  for (const name of [...names].sort()) {
    const a = oldRun.tests[name];
    const b = newRun.tests[name];
    if (a === undefined || b === undefined) {
      differences.push({ test: name, old: a ?? null, new: b ?? null });
      continue;
    }
    const onlyOld = a.findings.filter((f) => !b.findings.includes(f));
    const onlyNew = b.findings.filter((f) => !a.findings.includes(f));
    if (JSON.stringify(a.findings) !== JSON.stringify(b.findings) || a.status !== b.status) {
      differences.push({ test: name, oldStatus: a.status, newStatus: b.status, onlyOld, onlyNew, oldFindings: a.findings, newFindings: b.findings });
    }
  }
  return differences;
}

function verdictOf(oldRun, newRun) {
  if (!oldRun.loaded && !newRun.loaded) return "both-refuse";
  if (!newRun.loaded) return "new-refuses";
  if (!oldRun.loaded) return "old-refuses";
  if (compareTests(oldRun, newRun).length > 0) return "differs";
  return Object.values(oldRun.tests).some(test => test.status !== "pass") || Object.values(newRun.tests).some(test => test.status !== "pass") ? "both-tests-fail" : "same";
}

/** One build's scan of an examples repository: its violations as sorted comparable keys. */
async function scanRepo(build, worker, repo) {
  const result = await run(build.bin, ["scan", "--repo", repo, "--json", "--no-send"], environmentFor(build, worker), timeoutMs);
  const report = parseJson(result.stdout);
  if (report === null) return { ok: false, error: `exit ${result.code}: ${result.stderr.trim().split("\n").slice(-3).join(" | ")}` };
  const violations = (report.violations ?? []).map((v) =>
    JSON.stringify([v.ruleId, v.code, v.path, v.start?.line, v.start?.column, v.end?.line, v.end?.column, v.message, v.mode]),
  );
  return {
    ok: true,
    status: report.status,
    rules: (report.rules ?? []).map((rule) => rule.ruleId).sort(),
    notRun: report.notRun ?? null,
    failures: report.failures ?? null,
    violations: violations.sort(),
  };
}

const files = ruleFiles(positionals);
const results = [];
let next = 0;
async function worker(id) {
  while (next < files.length) {
    const file = files[next++];
    const [oldRun, newRun] = await Promise.all(builds.map((build) => testFile(build, id, file)));
    const verdict = verdictOf(oldRun, newRun);
    const record = { kind: "rule", file, verdict, old: oldRun.loaded ? undefined : oldRun.error, new: newRun.loaded ? undefined : newRun.error };
    if (verdict === "differs") record.differences = compareTests(oldRun, newRun);
    if (oldRun.loaded) {
      record.oldTests = Object.keys(oldRun.tests).length;
      record.oldTestFailures = Object.entries(oldRun.tests).filter(([, test]) => test.status !== "pass").map(([name, test]) => ({ test: name, failures: test.failures }));
    }
    if (newRun.loaded) {
      record.newTests = Object.keys(newRun.tests).length;
      record.newTestFailures = Object.entries(newRun.tests).filter(([, test]) => test.status !== "pass").map(([name, test]) => ({ test: name, failures: test.failures }));
    }
    if (newRun.loaded && newRun.warnings.length > 0) record.newWarnings = newRun.warnings;
    results.push(record);
    console.error(`[${results.length}/${files.length}] ${verdict} ${file}`);
  }
}
await Promise.all(Array.from({ length: Math.min(jobs, Math.max(1, files.length)) }, (_, id) => worker(id)));

for (const repo of values["examples-repo"]) {
  const [oldScan, newScan] = await Promise.all(builds.map((build) => scanRepo(build, "scan", resolve(repo))));
  const record = { kind: "scan", repo: resolve(repo) };
  if (!oldScan.ok || !newScan.ok) {
    record.verdict = !oldScan.ok && !newScan.ok ? "both-refuse" : !newScan.ok ? "new-refuses" : "old-refuses";
    record.old = oldScan.ok ? undefined : oldScan.error;
    record.new = newScan.ok ? undefined : newScan.error;
  } else {
    const onlyOld = oldScan.violations.filter((v) => !newScan.violations.includes(v));
    const onlyNew = newScan.violations.filter((v) => !oldScan.violations.includes(v));
    const rulesDiffer = JSON.stringify(oldScan.rules) !== JSON.stringify(newScan.rules);
    const completenessDiffer = JSON.stringify([oldScan.status, oldScan.notRun, oldScan.failures]) !== JSON.stringify([newScan.status, newScan.notRun, newScan.failures]);
    record.verdict = oldScan.status !== "completed" || newScan.status !== "completed" ? "scan-incomplete"
      : JSON.stringify(oldScan.violations) === JSON.stringify(newScan.violations) && !rulesDiffer && !completenessDiffer ? "same" : "differs";
    record.counts = { old: oldScan.violations.length, new: newScan.violations.length, rulesOld: oldScan.rules.length, rulesNew: newScan.rules.length };
    if (record.verdict === "differs") Object.assign(record, { onlyOld, onlyNew, rulesOld: oldScan.rules, rulesNew: newScan.rules });
    record.status = { old: oldScan.status, new: newScan.status };
    record.notRun = { old: oldScan.notRun, new: newScan.notRun };
    record.failures = { old: oldScan.failures, new: newScan.failures };
  }
  results.push(record);
  console.error(`[scan] ${record.verdict} ${repo}`);
}

const summary = {};
for (const record of results) summary[record.verdict] = (summary[record.verdict] ?? 0) + 1;
if (values.out !== undefined) writeFileSync(values.out, results.map((r) => JSON.stringify(r)).join("\n") + "\n");
console.log(JSON.stringify({ summary, files: files.length, scans: values["examples-repo"].length }));
for (const record of results) if (record.verdict !== "same") console.log(JSON.stringify(record));
rmSync(scratch, { recursive: true, force: true });
process.exit(results.every((r) => r.verdict === "same") ? 0 : 1);
