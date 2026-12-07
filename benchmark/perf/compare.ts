#!/usr/bin/env node
// Tonight's rerail-perf/v1 records (record.ts) against the history: which series got slower, which faster, and whether
// the machine itself drifted. Report-only by default; the Release pull request's gate will use --fail-on confirmed.
//
//   node --import tsx benchmark/perf/compare.ts --history <dir> --current <records.jsonl>... --out <dir>
//       [--window 7] [--min-history 3] [--threshold 10] [--repository owner/name] [--fail-on none|confirmed]
//
// A series is (slice, suite, workload, metric, machine class) and what was measured: a ref (main) is compared with that
// ref's earlier records, a release with that release's (the packs suite's baseline side, measured every night: the
// drift anchor). Every metric is a cost, lower is better. A record is:
//
//   suspect     its median is more than --threshold percent above the median of its window's medians (the last
//               --window earlier records), and every one of its samples is above that median (a lone slow sample, or
//               an earlier slow night in the window, does not decide it);
//   confirmed   suspect, and the record before it was suspect against its own window too: two nights in a row;
//   faster      the same, the other way (one night is enough: it is reported, never alerted);
//   new         fewer than --min-history earlier records.
//
// A series whose findings hash changed since the record before is marked: its work changed, so its cost may have too.
// A suspect release series means the machine drifted, and the night's ref figures are not to be trusted on their own.
//
// Writes <out>/compare.json (every series and its status), <out>/compare.md (the summary), and <out>/issues.json (one
// entry per confirmed regression of a ref series, slice and metric: title and body, for the workflow to file).

import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

import { median } from "../../scripts/ship/verdict.js";
import { type PerfRecord, SCHEMA } from "./record.js";

type Status = "confirmed" | "suspect" | "faster" | "steady" | "new";

interface SeriesResult {
  key: string;
  subject: string;
  status: Status;
  current: { median: number; commit: string; started_at: string };
  window: { medians: number[]; median: number; from: string; to: string } | null;
  /** current / the window's median. */
  ratio: number | null;
  /** Where the range a change came in starts: the record before (for confirmed, the one before the first slow night). */
  previous_commit: string | null;
  findings_changed: boolean;
  unit: PerfRecord["unit"];
}

/** Every record in the JSONL files under `path` (a file or a directory, recursively). */
function readRecords(path: string): PerfRecord[] {
  if (!existsSync(path)) throw new Error(`${path} does not exist`);
  if (statSync(path).isDirectory()) return readdirSync(path).flatMap((name) => readRecords(join(path, name)));
  if (!path.endsWith(".jsonl")) return [];
  return readFileSync(path, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => JSON.parse(line) as PerfRecord)
    .filter((r) => r.schema === SCHEMA);
}

const seriesKey = (r: PerfRecord): string => [r.slice, r.suite, r.workload, r.metric, r.machine.class].join(" · ");
const subjectKey = (r: PerfRecord): string => (r.subject.kind === "release" ? `release ${r.subject.version}` : `ref ${r.subject.ref ?? "(detached)"}`);

/** Whether `r` is slower (or faster) than the records in `earlier` (oldest first), and by how much. */
function judge(r: PerfRecord, earlier: readonly PerfRecord[], o: { window: number; minHistory: number; threshold: number }): { status: Exclude<Status, "confirmed">; window: PerfRecord[]; ratio: number | null } {
  const window = earlier.slice(-o.window);
  if (window.length < o.minHistory) return { status: "new", window, ratio: null };
  const medians = window.map((w) => w.median);
  const typical = median(medians);
  const ratio = typical === 0 ? null : r.median / typical;
  if (ratio === null) return { status: "steady", window, ratio };
  const bar = 1 + o.threshold / 100;
  if (ratio > bar && Math.min(...r.samples) > typical) return { status: "suspect", window, ratio };
  if (ratio < 1 / bar && Math.max(...r.samples) < typical) return { status: "faster", window, ratio };
  return { status: "steady", window, ratio };
}

function compare(history: readonly PerfRecord[], current: readonly PerfRecord[], o: { window: number; minHistory: number; threshold: number }): SeriesResult[] {
  const groups = new Map<string, PerfRecord[]>();
  for (const r of history) {
    const key = `${seriesKey(r)} || ${subjectKey(r)}`;
    groups.set(key, [...(groups.get(key) ?? []), r]);
  }
  for (const records of groups.values()) records.sort((a, b) => a.started_at.localeCompare(b.started_at));
  return current.map((r): SeriesResult => {
    // The history may hold tonight's records already (synced after upload): only the ones before tonight's count.
    const earlier = (groups.get(`${seriesKey(r)} || ${subjectKey(r)}`) ?? []).filter((h) => h.started_at < r.started_at);
    const tonight = judge(r, earlier, o);
    const previous = earlier.at(-1) ?? null;
    const before = previous === null ? null : judge(previous, earlier.slice(0, -1), o);
    const status: Status = tonight.status === "suspect" && before?.status === "suspect" ? "confirmed" : tonight.status;
    return {
      key: seriesKey(r),
      subject: subjectKey(r),
      status,
      current: { median: r.median, commit: r.subject.commit, started_at: r.started_at },
      window: tonight.window.length === 0 ? null : { medians: tonight.window.map((w) => w.median), median: median(tonight.window.map((w) => w.median)), from: tonight.window[0]!.started_at, to: tonight.window.at(-1)!.started_at },
      ratio: tonight.ratio,
      previous_commit: (status === "confirmed" ? earlier.at(-2) : previous)?.subject.commit ?? null,
      findings_changed: previous !== null && previous.findings !== r.findings,
      unit: r.unit,
    };
  });
}

const percent = (ratio: number | null): string => (ratio === null ? "–" : `${ratio >= 1 ? "+" : ""}${Math.round((ratio - 1) * 1000) / 10}%`);
const short = (commit: string | null): string => (commit === null ? "–" : commit.slice(0, 10));

function rangeLink(result: SeriesResult, repository: string | null): string {
  if (result.previous_commit === null) return short(result.current.commit);
  const range = `${short(result.previous_commit)}...${short(result.current.commit)}`;
  return repository === null ? range : `[${range}](https://github.com/${repository}/compare/${result.previous_commit}...${result.current.commit})`;
}

function table(results: readonly SeriesResult[], repository: string | null): string[] {
  return [
    "| Series | Subject | Tonight | Window median | Change | Commits | Work changed |",
    "|---|---|---:|---:|---:|---|---|",
    ...results.map((r) => `| ${r.key} | ${r.subject} | ${r.current.median} ${r.unit} | ${r.window === null ? "–" : `${r.window.median} ${r.unit}`} | ${percent(r.ratio)} | ${rangeLink(r, repository)} | ${r.findings_changed ? "yes" : "no"} |`),
  ];
}

function summary(results: readonly SeriesResult[], repository: string | null, threshold: number): string {
  const of = (status: Status, release: boolean): SeriesResult[] => results.filter((r) => r.status === status && r.subject.startsWith("release") === release);
  const drift = [...of("suspect", true), ...of("confirmed", true), ...of("faster", true)];
  const lines = [`# Performance: ${results.length} series`, ""];
  if (drift.length > 0) lines.push("**The machine drifted:** a release, measured again tonight, moved. Read tonight's figures with that in mind.", "", ...table(drift, repository), "");
  for (const [status, title] of [
    ["confirmed", `Slower two nights in a row (over ${threshold}%)`],
    ["suspect", `Slower tonight (over ${threshold}%), not yet confirmed`],
    ["faster", "Faster"],
  ] as const) {
    const rows = of(status, false);
    if (rows.length > 0) lines.push(`## ${title}`, "", ...table(rows, repository), "");
  }
  const counts = (["confirmed", "suspect", "faster", "steady", "new"] as const).map((s) => `${results.filter((r) => r.status === s).length} ${s}`).join(", ");
  lines.push(counts, "");
  return lines.join("\n");
}

/** One issue per confirmed regression's slice and metric (a ref's series only: a release's is drift, not a change). */
function issues(results: readonly SeriesResult[], repository: string | null): { title: string; body: string }[] {
  const byMetric = new Map<string, SeriesResult[]>();
  for (const r of results.filter((r) => r.status === "confirmed" && r.subject.startsWith("ref"))) {
    const [slice, , , metric] = r.key.split(" · ");
    const title = `Performance: ${slice} ${metric} slower`;
    byMetric.set(title, [...(byMetric.get(title) ?? []), r]);
  }
  return [...byMetric].map(([title, rows]) => ({ title, body: ["Slower two nights in a row against the trailing window.", "", ...table(rows, repository), ""].join("\n") }));
}

function main(): void {
  const { values } = parseArgs({
    options: {
      history: { type: "string" },
      current: { type: "string", multiple: true, default: [] },
      out: { type: "string" },
      window: { type: "string", default: "7" },
      "min-history": { type: "string", default: "3" },
      threshold: { type: "string", default: "10" },
      repository: { type: "string" },
      "fail-on": { type: "string", default: "none" },
    },
  });
  if (values.history === undefined || values.out === undefined || values.current.length === 0) throw new Error("--history, --current and --out are required");
  if (values["fail-on"] !== "none" && values["fail-on"] !== "confirmed") throw new Error(`--fail-on ${values["fail-on"]}: none or confirmed`);
  const number = (name: string, text: string, least: number): number => {
    const n = Number(text);
    if (!Number.isFinite(n) || n < least) throw new Error(`--${name} ${text}: a number of at least ${least}`);
    return n;
  };
  const o = { window: number("window", values.window, 1), minHistory: number("min-history", values["min-history"], 1), threshold: number("threshold", values.threshold, 0) };
  const repository = values.repository ?? process.env.GITHUB_REPOSITORY ?? null;
  const current = values.current.flatMap((path) => readRecords(resolve(path)));
  if (current.length === 0) throw new Error("--current holds no rerail-perf/v1 records");
  const results = compare(readRecords(resolve(values.history)), current, o);
  const out = resolve(values.out);
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, "compare.json"), `${JSON.stringify(results, null, 1)}\n`);
  writeFileSync(join(out, "compare.md"), summary(results, repository, o.threshold));
  writeFileSync(join(out, "issues.json"), `${JSON.stringify(issues(results, repository), null, 1)}\n`);
  const confirmed = results.filter((r) => r.status === "confirmed" && r.subject.startsWith("ref")).length;
  console.log(`compare: ${results.length} series, ${confirmed} confirmed regressions; ${join(out, "compare.md")}`);
  if (values["fail-on"] === "confirmed" && confirmed > 0) process.exitCode = 1;
}

main();
