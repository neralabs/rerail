#!/usr/bin/env node
// The engine core's performance (the engine slice): one process, one repository. Each suite measures this checkout's
// engine and appends rerail-perf/v1 records (record.ts) to <out>/records.jsonl:
//
//   edits  what a run costs after a small edit: the step benchmark's edits (scripts/ship/waits-steps.ts: cold, warm,
//          append, body, comment, import, rule) of one file of the nine-file CPython fixture, under a pack's rules: the
//          ones it turns on by default that `logic` can run as one program (packRules).
//          Twice: one `rerail-engine logic` process per step over a kept store (oneshot), and every step in one
//          `rerail-engine repeat` process with a session (session). Each step's findings are hashed; they must be the
//          same in every repetition, and the last step's must equal a cold run's of the edited corpus.
//   packs  each pack's whole-pack cost on its pinned real-code corpus, through the product's path: the shippability
//          bar's run (scripts/ship/shipbar.ts) against --baseline, its report's medians kept as records for both
//          sides. The baseline side, measured the same night on the same machine, is the drift anchor.
//   sql    the SQL executor's cases (benchmark/sql-executor.py) that --sql-only names.
//
//   node --import tsx benchmark/perf/engine.ts --out <dir> --engine <rerail-engine>
//       [--suites edits,packs,sql] [--repeats 3] [--cpus 8-11] [--mem-cap 24G] [--time-cap 900]
//       [--pack python] [--edit-file json/decoder.py]
//       [--baseline release:<version> | <ref> | <dir>] [--packs typescript,rust] [--ship-runs 3]
//       [--sql-runner <sql-executor-bench>] [--sql-only update-aggregate]
//
// Build the engine with the release or profiling profile, never a debug build. The packs suite needs the candidate's
// product build (npm run build:native) and the pack data (npm run fixtures:pull); see scripts/ship/shipbar.ts. The
// exit status is 1 when any suite failed; the records of the others are still written. RERAIL_PERF_MACHINE_CLASS names
// the machine's series (record.ts machineOf).

import { spawnSync } from "node:child_process";
import { closeSync, cpSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { loadavg } from "node:os";
import { basename, dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { zstdDecompressSync } from "node:zlib";

import { cpuList, openPlatform, type Platform } from "../../scripts/ship/platform.js";
import type { Report } from "../../scripts/ship/report-model.js";
import { editRuleDocument, editSource, type Step, STEPS } from "../../scripts/ship/waits-steps.js";
import { appendRecords, type Context, findingsHash, machineOf, type PerfRecord, record, refSubject, type Subject } from "./record.js";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const FIXTURE = join(ROOT, "native/src/code_rule_dsl/facts/vtab/golden/corpus.json.zst");
const SUITES = ["edits", "packs", "sql"] as const;
type Suite = (typeof SUITES)[number];

interface Options {
  out: string;
  engine: string | null;
  suites: Suite[];
  repeats: number;
  cpus: number[];
  siblings: number[];
  memCap: string;
  timeCapS: number;
  pack: string;
  editFile: string;
  baseline: string | null;
  packs: string;
  shipRuns: number;
  sqlRunner: string | null;
  sqlOnly: string;
}

function options(platform: Platform): Options {
  const { values } = parseArgs({
    options: {
      out: { type: "string" },
      engine: { type: "string" },
      suites: { type: "string", default: SUITES.join(",") },
      repeats: { type: "string", default: "3" },
      cpus: { type: "string", default: "8-11" },
      "mem-cap": { type: "string", default: "24G" },
      "time-cap": { type: "string", default: "900" },
      pack: { type: "string", default: "python" },
      "edit-file": { type: "string", default: "json/decoder.py" },
      baseline: { type: "string" },
      packs: { type: "string", default: "typescript,rust" },
      "ship-runs": { type: "string", default: "3" },
      "sql-runner": { type: "string" },
      "sql-only": { type: "string", default: "update-aggregate" },
    },
  });
  if (values.out === undefined) throw new Error("--out is required");
  const suites = values.suites.split(",").map((s) => s.trim());
  for (const suite of suites) if (!(SUITES as readonly string[]).includes(suite)) throw new Error(`--suites: no suite ${suite} (${SUITES.join(", ")})`);
  const count = (name: string, text: string): number => {
    const n = Number(text);
    if (!Number.isInteger(n) || n < 1) throw new Error(`--${name} ${text}: a whole number of at least 1`);
    return n;
  };
  const cpus = cpuList(values.cpus);
  const o: Options = {
    out: resolve(values.out),
    engine: values.engine === undefined ? null : resolve(values.engine),
    suites: suites as Suite[],
    repeats: count("repeats", values.repeats),
    cpus,
    siblings: platform.siblings(cpus),
    memCap: values["mem-cap"],
    timeCapS: count("time-cap", values["time-cap"]),
    pack: values.pack,
    editFile: values["edit-file"],
    baseline: values.baseline ?? null,
    packs: values.packs,
    shipRuns: count("ship-runs", values["ship-runs"]),
    sqlRunner: values["sql-runner"] === undefined ? null : resolve(values["sql-runner"]),
    sqlOnly: values["sql-only"],
  };
  if ((o.suites.includes("edits") || o.suites.includes("sql")) && (o.engine === null || !existsSync(o.engine))) throw new Error("--engine: the rerail-engine binary the edits and sql suites run");
  if (o.suites.includes("sql") && (o.sqlRunner === null || !existsSync(o.sqlRunner))) throw new Error("--sql-runner: the sql-executor-bench example the sql suite runs");
  if (o.suites.includes("packs") && o.baseline === null) throw new Error("--baseline: the packs suite compares against it (release:<version>, a ref or a checkout)");
  // `repeat` splits its lines on whitespace.
  if (/\s/.test(o.out)) throw new Error(`--out ${o.out}: no whitespace, which the session script cannot quote`);
  return o;
}

/** This process's environment less the variables that steer the engine or a harness (as shipbar's runs have it). */
function inheritedEnv(): Record<string, string> {
  const env: Record<string, string> = {};
  for (const [key, value] of Object.entries(process.env)) if (value !== undefined && !key.startsWith("RERAIL_") && !key.startsWith("SHIPBAR_")) env[key] = value;
  return env;
}

// ---------------------------------------------------------------- edits

/** One measured engine process, pinned and capped as shipbar's are; its output in `log`. A failed run throws. */
function measureEngine(o: Options, platform: Platform, args: string[], env: Record<string, string>, log: string): { wallMs: number; cpuMs: number; rssMb: number; load: number | null } {
  const fd = openSync(log, "w");
  try {
    const m = platform.measure({ command: [o.engine!, ...args], cwd: dirname(log), env: { ...env, RERAIL_THREADS: String(o.cpus.length) }, cpus: o.cpus, siblings: o.siblings, memCap: o.memCap, timeCapS: o.timeCapS, stdout: fd, stderr: fd, scratch: `${log}.measure` });
    if (m.exit !== 0) throw new Error(`rerail-engine ${args[0]} exited ${m.exit}${m.killedBy === null ? "" : ` (the ${m.killedBy} cap)`}; see ${log}`);
    return { wallMs: m.wallS * 1000, cpuMs: (m.userS + m.sysS) * 1000, rssMb: m.peakKB / 1024, load: m.load };
  } finally {
    closeSync(fd);
  }
}

/** The nine-file CPython fixture, written out under `dir`. */
function writeFixture(dir: string): void {
  const files = JSON.parse(zstdDecompressSync(readFileSync(FIXTURE)).toString("utf8")) as [string, string][];
  for (const [path, source] of files) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), source);
  }
}

/**
 * The pack's rules that `rerail-engine logic` can run as one program, written to `dir`: every rule document the pack
 * turns on by default, and its rule libraries, but for the rules that include a versioned library (python-09.rerail,
 * python-10.rerail, ...). Those declare the same names as each other and as the unversioned libraries, so `logic`, which
 * combines a directory's programs into one, refuses them together; the product runs them apart (run-policies).
 */
function packRules(pack: string, dir: string): void {
  const packDir = join(ROOT, "packs", pack);
  const manifest = JSON.parse(readFileSync(join(packDir, "pack.json"), "utf8")) as { rules: { document: string; on?: boolean }[] };
  mkdirSync(dir, { recursive: true });
  if (existsSync(join(packDir, "rules", "lib"))) cpSync(join(packDir, "rules", "lib"), join(dir, "lib"), { recursive: true });
  let kept = 0;
  for (const rule of manifest.rules.filter((r) => r.on !== false)) {
    const text = readFileSync(join(packDir, rule.document), "utf8");
    if (/^#include "[^"]*-\d+\.rerail"/m.test(text)) continue;
    writeFileSync(join(dir, basename(rule.document)), text);
    kept += 1;
  }
  if (kept === 0) throw new Error(`--pack ${pack}: no rule it turns on by default runs in one program`);
}

/** The rule document the rule step edits: the first, by name, that has a description to edit. */
function ruleToEdit(rules: string): string {
  for (const name of readdirSync(rules).filter((n) => n.endsWith(".rerail") || n.endsWith(".json")).sort()) {
    try {
      editRuleDocument(readFileSync(join(rules, name), "utf8"));
      return name;
    } catch {
      // No description: the next one.
    }
  }
  throw new Error(`${rules} has no rule document with a description to edit`);
}

/** The findings of a run's output directory, hashed with the run's own directory taken out of every path. */
function runFindings(o: Options, outDir: string, workDir: string): string {
  const csv = spawnSync(o.engine!, ["csv", outDir], { encoding: "utf8" });
  if (csv.status !== 0) throw new Error(`rerail-engine csv ${outDir} exited ${csv.status}: ${csv.stderr}`);
  const violations = join(outDir, "violation.csv");
  if (!existsSync(violations)) throw new Error(`${violations} is missing after rerail-engine csv`);
  return findingsHash(readFileSync(violations, "utf8").split("\n").map((line) => line.split(workDir).join("<work>")));
}

/** Per step: its samples, and its findings in every repetition. */
type StepSamples = Map<Step, { wall: number[]; cpu: number[]; rss: number[]; findings: Set<string> }>;

// The line `rerail-engine repeat` prints per command (native/src/code_rule_dsl/tools.rs repeat_line, pinned by its test).
const SESSION_LINE = /^repeat line \d+: ([\d.]+) s CPU \([^)]*\), ([\d.]+) s wall; footprint (\d+) MB, at most \d+ MB; (ok|failed)$/;

function editsSuite(o: Options, platform: Platform, context: Context): PerfRecord[] {
  const base = join(o.out, "edits");
  rmSync(base, { recursive: true, force: true });
  const fixture = join(base, "fixture");
  writeFixture(fixture);
  if (!existsSync(join(fixture, o.editFile))) throw new Error(`--edit-file ${o.editFile}: not in the fixture`);
  const rules = join(base, "rules");
  packRules(o.pack, rules);
  const rule = ruleToEdit(rules);
  const workload = `${o.pack}-cpython9`;
  const env = inheritedEnv();
  const records: PerfRecord[] = [];
  for (const mode of ["oneshot", "session"] as const) {
    // This mode's loads only: a spike during the oneshot runs is not the session records' load.
    const loads: number[] = [];
    const samples: StepSamples = new Map(STEPS.map((s) => [s, { wall: [], cpu: [], rss: [], findings: new Set<string>() }]));
    const processRss: number[] = [];
    for (let rep = 0; rep < o.repeats; rep += 1) {
      const dir = join(base, `${mode}-${rep}`);
      cpSync(fixture, join(dir, "corpus"), { recursive: true });
      cpSync(rules, join(dir, "rules"), { recursive: true });
      const target = join(dir, "corpus", o.editFile);
      const ruleFile = join(dir, "rules", rule);
      // Every step's edit, over the ones before it, as the content of the file it changes.
      const contents = new Map<Step, { file: string; text: string }>();
      let source = readFileSync(target, "utf8");
      for (const step of STEPS) {
        if (step === "rule") contents.set(step, { file: ruleFile, text: editRuleDocument(readFileSync(ruleFile, "utf8")) });
        else if (step !== "cold" && step !== "warm") contents.set(step, { file: target, text: (source = editSource(step, source, o.editFile)) });
      }
      const logic = (step: Step): string[] => ["logic", join(dir, "rules"), join(dir, "corpus"), join(dir, `out-${step}`)];

      if (mode === "oneshot") {
        for (const step of STEPS) {
          const edit = contents.get(step);
          if (edit !== undefined) writeFileSync(edit.file, edit.text);
          const m = measureEngine(o, platform, logic(step), { ...env, RERAIL_TAPE_CACHE: join(dir, "store.sqlite") }, join(dir, `${step}.log`));
          const s = samples.get(step)!;
          s.wall.push(m.wallMs);
          s.cpu.push(m.cpuMs);
          s.rss.push(m.rssMb);
          if (m.load !== null) loads.push(m.load);
        }
      } else {
        const script: string[] = [`env RERAIL_SESSION=${join(dir, "session")}`];
        for (const step of STEPS) {
          const edit = contents.get(step);
          if (edit !== undefined) {
            const copy = join(dir, `edit-${step}${extname(edit.file)}`);
            writeFileSync(copy, edit.text);
            script.push(`sh cp '${copy}' '${edit.file}'`);
          }
          script.push(logic(step).join(" "));
        }
        writeFileSync(join(dir, "repeat.txt"), `${script.join("\n")}\n`);
        const log = join(dir, "session.log");
        const m = measureEngine(o, platform, ["repeat", join(dir, "repeat.txt")], env, log);
        processRss.push(m.rssMb);
        if (m.load !== null) loads.push(m.load);
        const lines = readFileSync(log, "utf8").split("\n").filter((line) => line.startsWith("repeat line "));
        if (lines.length !== STEPS.length) throw new Error(`${log}: ${lines.length} engine commands reported, not ${STEPS.length}`);
        STEPS.forEach((step, i) => {
          const parsed = SESSION_LINE.exec(lines[i]!);
          if (parsed === null) throw new Error(`${log}: unexpected line ${JSON.stringify(lines[i])}`);
          if (parsed[4] !== "ok") throw new Error(`${log}: the ${step} step failed`);
          const s = samples.get(step)!;
          s.cpu.push(Number(parsed[1]) * 1000);
          s.wall.push(Number(parsed[2]) * 1000);
          s.rss.push(Number(parsed[3]));
        });
      }

      for (const step of STEPS) samples.get(step)!.findings.add(runFindings(o, join(dir, `out-${step}`), dir));
      // The kept state must not change what is found: the last step's findings are a cold run's of the edited corpus.
      const last = STEPS.at(-1)!;
      measureEngine(o, platform, ["logic", join(dir, "rules"), join(dir, "corpus"), join(dir, "out-verify")], { ...env, RERAIL_TAPE_CACHE: join(dir, "verify.sqlite") }, join(dir, "verify.log"));
      const verify = runFindings(o, join(dir, "out-verify"), dir);
      if (verify !== runFindings(o, join(dir, `out-${last}`), dir)) throw new Error(`${mode} repetition ${rep}: the ${last} step's findings differ from a cold run's of the same corpus (${dir})`);
    }

    const load = loads.length === 0 ? null : Math.max(...loads);
    for (const [step, s] of samples) {
      if (s.findings.size !== 1) throw new Error(`${mode}: the ${step} step's findings differ between repetitions`);
      const findings = [...s.findings][0]!;
      const fields = { suite: "edits", workload: `${workload}/${mode}`, load, findings };
      records.push(record(context, { ...fields, metric: `wall-${step}`, unit: "ms", samples: s.wall }));
      records.push(record(context, { ...fields, metric: `cpu-${step}`, unit: "ms", samples: s.cpu }));
      // oneshot: each step's process peak. session: the process's footprint after the step, which the engine reads on
      // macOS only (prof.rs footprint_mb: 0 elsewhere), so there is no such record off macOS.
      if (mode === "oneshot") records.push(record(context, { ...fields, metric: `rss-${step}`, unit: "mb", samples: s.rss }));
      else if (process.platform === "darwin") records.push(record(context, { ...fields, metric: `footprint-${step}`, unit: "mb", samples: s.rss }));
    }
    if (mode === "session") records.push(record(context, { suite: "edits", workload: `${workload}/${mode}`, metric: "rss-peak", unit: "mb", samples: processRss, load, findings: null }));
  }
  return records;
}

// ---------------------------------------------------------------- packs

/** The baseline as a subject: a release's version, else the commit the report names. */
function baselineSubject(spec: string, report: Report): Subject {
  const release = /^release:(.+)$/.exec(spec);
  return release === null ? { kind: "ref", commit: report.baseline.sha, ref: report.baseline.ref ?? spec, version: null } : { kind: "release", commit: report.baseline.sha, ref: `v${release[1]}`, version: release[1]! };
}

/** Keeps the records it has measured, then throws when shipbar left any metric unmeasured. */
function packsSuite(o: Options, context: Context, keep: (records: PerfRecord[]) => void): PerfRecord[] {
  const out = join(o.out, "ship");
  rmSync(out, { recursive: true, force: true });
  const args = [
    "--import", "tsx", join(ROOT, "scripts/ship/shipbar.ts"), "run",
    "--baseline", o.baseline!, "--candidate", ROOT, "--out", out,
    "--packs", o.packs, "--corpus", "real", "--slices", "A", "--candidates", "ships", "--gate", "ships",
    "--runs", String(o.shipRuns), "--cpus", o.cpus.join(","), "--mem-cap", o.memCap, "--time-cap", String(o.timeCapS),
    // A release baseline needs its dependencies installed; a checkout missing its product build is built.
    "--build",
  ];
  // Narrowed to some packs and to slice A, its verdict is never PASS and its exit status 1 whatever it measured: the
  // report's figures are what counts.
  spawnSync(process.execPath, args, { cwd: ROOT, stdio: "inherit" });
  const reportPath = join(out, "report.json");
  if (!existsSync(reportPath)) throw new Error(`shipbar wrote no report (${reportPath})`);
  const report = JSON.parse(readFileSync(reportPath, "utf8")) as Report;
  const baseline: Context = { ...context, subject: baselineSubject(o.baseline!, report) };
  const records: PerfRecord[] = [];
  const unmeasured: string[] = [];
  for (const candidate of report.candidates.filter((c) => c.candidate === "ships")) {
    for (const pack of candidate.packs) {
      for (const cell of pack.cells) {
        const workload = `${pack.pack}/${cell.corpus}`;
        const maxLoad = (loads: (number | null)[]): number | null => {
          const known = loads.filter((l): l is number => l !== null);
          return known.length === 0 ? null : Math.max(...known);
        };
        // Each side's findings of its first cold run, as shipbar keeps them (shipbar.ts sideFindings): main is the baseline.
        const sideFindings = (side: "main" | "ships"): string | null => {
          const path = join(out, "runs", pack.pack, cell.corpus, `${side}.findings.json`);
          if (!existsSync(path)) return null;
          const { findings } = JSON.parse(readFileSync(path, "utf8")) as { findings: unknown[] };
          return findingsHash(findings.map((f) => JSON.stringify(f)));
        };
        const sides = [
          { context, side: "candidate" as const, load: maxLoad(cell.load.candidate), findings: sideFindings("ships") },
          { context: baseline, side: "baseline" as const, load: maxLoad(cell.load.baseline), findings: sideFindings("main") },
        ];
        for (const metric of cell.metrics) {
          for (const side of sides) {
            const runs = metric[side.side].runs;
            if (runs.length === 0) {
              unmeasured.push(`${workload} ${metric.metric} (${side.side})`);
              continue;
            }
            records.push(record(side.context, { suite: "packs", workload, metric: metric.metric, unit: metric.unit, samples: runs, load: side.load, findings: side.findings }));
          }
        }
      }
    }
  }
  if (records.length === 0) throw new Error(`shipbar measured nothing (${reportPath})`);
  if (unmeasured.length > 0) {
    keep(records);
    throw new Error(`shipbar left unmeasured: ${unmeasured.join("; ")} (${reportPath}); the ${records.length} measured records are kept`);
  }
  return records;
}

// ---------------------------------------------------------------- sql

interface SqlRun {
  case: string;
  mode?: string;
  profiled?: boolean;
  outputs?: Record<string, string>;
  wall_s: number;
  cpu_s: number;
}

function sqlSuite(o: Options, context: Context): PerfRecord[] {
  const out = join(o.out, "sql");
  rmSync(out, { recursive: true, force: true });
  const load = Math.round(loadavg()[0]! * 100) / 100;
  const run = spawnSync("python3", [join(ROOT, "benchmark/sql-executor.py"), "--runner", o.sqlRunner!, "--engine", o.engine!, "--out", out, "--repeats", String(o.repeats), "--only", o.sqlOnly], { cwd: ROOT, encoding: "utf8", env: { ...inheritedEnv(), RERAIL_THREADS: String(o.cpus.length) } });
  if (run.status !== 0) throw new Error(`sql-executor.py exited ${run.status}: ${(run.stderr || run.stdout).slice(-2000)}`);
  const runs = JSON.parse(readFileSync(join(out, "runs.json"), "utf8")) as SqlRun[];
  const groups = new Map<string, SqlRun[]>();
  // A corpus case's first trial is profiled (sql-executor.py): its timings are not comparable.
  for (const r of runs.filter((r) => r.profiled !== true)) {
    const workload = r.mode === undefined ? r.case : `${r.case}/${r.mode}`;
    groups.set(workload, [...(groups.get(workload) ?? []), r]);
  }
  if (groups.size === 0) throw new Error(`--sql-only ${o.sqlOnly}: no case ran`);
  const records: PerfRecord[] = [];
  for (const [workload, group] of groups) {
    const outputs = new Set(group.map((r) => (r.outputs === undefined ? null : findingsHash(Object.entries(r.outputs).map(([k, v]) => `${k} ${v}`)))));
    // Runs that wrote different outputs did different work: their timings are no one series.
    if (outputs.size > 1) throw new Error(`${workload}: the runs' outputs differ (${outputs.size} distinct)`);
    const fields = { suite: "sql", workload, load, findings: [...outputs][0] ?? null };
    records.push(record(context, { ...fields, metric: "wall", unit: "ms", samples: group.map((r) => r.wall_s * 1000) }));
    records.push(record(context, { ...fields, metric: "cpu", unit: "ms", samples: group.map((r) => r.cpu_s * 1000) }));
  }
  return records;
}

// ---------------------------------------------------------------- main

function main(): void {
  const platform = openPlatform(join(process.env.TMPDIR ?? "/tmp", "rerail-perf-platform"));
  const o = options(platform);
  mkdirSync(o.out, { recursive: true });
  const context: Context = { slice: "engine", subject: refSubject(ROOT), machine: machineOf(platform.machine()), started_at: new Date().toISOString(), run_id: process.env.GITHUB_RUN_ID ?? null };
  const recordsPath = join(o.out, "records.jsonl");
  rmSync(recordsPath, { force: true });
  const keep = (records: PerfRecord[]): void => appendRecords(recordsPath, records);
  const suites: Record<Suite, () => PerfRecord[]> = { edits: () => editsSuite(o, platform, context), packs: () => packsSuite(o, context, keep), sql: () => sqlSuite(o, context) };
  const failed: string[] = [];
  for (const suite of o.suites) {
    const started = Date.now();
    try {
      const records = suites[suite]();
      keep(records);
      console.log(`perf ${suite}: ${records.length} records in ${Math.round((Date.now() - started) / 1000)} s`);
    } catch (error) {
      failed.push(suite);
      console.error(`perf ${suite} failed: ${error instanceof Error ? error.message : String(error)}`);
    }
  }
  console.log(`perf: ${recordsPath}${failed.length === 0 ? "" : `; failed: ${failed.join(", ")}`}`);
  if (failed.length > 0) process.exitCode = 1;
}

main();
