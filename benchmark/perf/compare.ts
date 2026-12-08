#!/usr/bin/env node
// Tonight's rerail-perf/v1 records (record.ts) against the history: which series got slower, which faster, and whether
// the machine itself drifted. Report-only by default; the Release pull request's gate will use --fail-on confirmed.
//
//   node --import tsx benchmark/perf/compare.ts --history <dir> --current <records.jsonl>... --out <dir>
//       [--window 7] [--min-history 3] [--threshold 10] [--repository owner/name] [--fail-on none|confirmed]
//
// A series is (slice, suite, workload, metric, machine class) and what was measured. Main's records are compared with
// main's earlier ones, and a release's with that release's (the packs suite's baseline side, measured every night: the
// drift anchor). Any other ref, a manual run's, is compared with main's series, since only main's records join the
// history. The history counts one record per series and UTC day, the day's last; main's and a release's records are
// compared with the days before their own, another ref's with main's records before it. Every metric is a cost, lower
// is better. A record is:
//
//   suspect     its median is more than --threshold percent above the median of its window's medians (the last
//               --window earlier days), and every one of its samples is above that median (a lone slow sample, or
//               an earlier slow night in the window, does not decide it); for a window median of 0 (a count such as
//               verdicts-missing), every sample above 0;
//   confirmed   main's or a release's record, suspect, and its series' record of the UTC day before was suspect
//               against its own window too: two nights in a row, never two slow nights with a gap between;
//   faster      the same, the other way (one night is enough: it is reported, never alerted);
//   new         fewer than --min-history earlier days.
//
// A line of the history that is not a whole rerail-perf/v1 record is skipped with a warning naming it, so one bad
// object never stops the comparison.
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
import { type PerfRecord, PerfRecordSchema } from "./record.js";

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

/** Every record in the JSONL files under `path` (a file or a directory, recursively); a line that is none is warned of and skipped. */
function readRecords(path: string): PerfRecord[] {
  if (!existsSync(path)) throw new Error(`${path} does not exist`);
  if (statSync(path).isDirectory()) return readdirSync(path).flatMap((name) => readRecords(join(path, name)));
  if (!path.endsWith(".jsonl")) return [];
  const records: PerfRecord[] = [];
  readFileSync(path, "utf8").split("\n").forEach((line, i) => {
    if (line.trim() === "") return;
    let value: unknown;
    try {
      value = JSON.parse(line);
    } catch {
      value = undefined;
    }
    const parsed = PerfRecordSchema.safeParse(value);
    if (parsed.success) records.push(parsed.data);
    else console.warn(`compare: ${path}:${i + 1} is no rerail-perf/v1 record; skipped`);
  });
  return records;
}

const day = (r: PerfRecord): string => r.started_at.slice(0, 10);

const seriesKey = (r: PerfRecord): string => [r.slice, r.suite, r.workload, r.metric, r.machine.class].join(" · ");
const subjectKey = (r: PerfRecord): string => (r.subject.kind === "release" ? `release ${r.subject.version}` : `ref ${r.subject.ref ?? "(detached)"}`);

/** The ref whose records make the history: the workflow adds only main's. */
const HISTORY_REF = "main";
/** Whether `r` is judged against its own series: a release's, or main's. */
const ownSeries = (r: PerfRecord): boolean => r.subject.kind === "release" || r.subject.ref === HISTORY_REF;
/** The history series `r` is judged against: its own, or main's for any other ref. */
const historyKey = (r: PerfRecord): string => `${seriesKey(r)} || ${ownSeries(r) ? subjectKey(r) : `ref ${HISTORY_REF}`}`;
/** The UTC day before `d` (YYYY-MM-DD). */
const dayBefore = (d: string): string => new Date(Date.parse(`${d}T00:00:00Z`) - 86_400_000).toISOString().slice(0, 10);

/** Whether `r` is slower (or faster) than the records in `earlier` (oldest first), and by how much. */
function judge(r: PerfRecord, earlier: readonly PerfRecord[], o: { window: number; minHistory: number; threshold: number }): { status: Exclude<Status, "confirmed">; window: PerfRecord[]; ratio: number | null } {
  const window = earlier.slice(-o.window);
  if (window.length < o.minHistory) return { status: "new", window, ratio: null };
  const medians = window.map((w) => w.median);
  const typical = median(medians);
  if (typical === 0) return { status: Math.min(...r.samples) > 0 ? "suspect" : "steady", window, ratio: null };
  const ratio = r.median / typical;
  const bar = 1 + o.threshold / 100;
  if (ratio > bar && Math.min(...r.samples) > typical) return { status: "suspect", window, ratio };
  if (ratio < 1 / bar && Math.max(...r.samples) < typical) return { status: "faster", window, ratio };
  return { status: "steady", window, ratio };
}

function compare(history: readonly PerfRecord[], current: readonly PerfRecord[], o: { window: number; minHistory: number; threshold: number }): SeriesResult[] {
  const groups = new Map<string, Map<string, PerfRecord>>();
  for (const r of history) {
    // Only main's and the releases' records make series; another ref's, should one be there, is no history.
    if (!ownSeries(r)) continue;
    const key = historyKey(r);
    const days = groups.get(key) ?? new Map<string, PerfRecord>();
    const kept = days.get(day(r));
    if (kept === undefined || kept.started_at < r.started_at) days.set(day(r), r);
    groups.set(key, days);
  }
  return current.map((r): SeriesResult => {
    // One record per earlier day, oldest first; the history may hold tonight's records already (synced after upload).
    // Another ref's run is compared with main's records before it, that day's included.
    const earlier = [...(groups.get(historyKey(r))?.values() ?? [])]
      .filter((h) => (ownSeries(r) ? day(h) < day(r) : h.started_at < r.started_at))
      .sort((a, b) => a.started_at.localeCompare(b.started_at));
    const tonight = judge(r, earlier, o);
    const previous = earlier.at(-1) ?? null;
    const before = previous === null ? null : judge(previous, earlier.slice(0, -1), o);
    const nightBefore = previous !== null && day(previous) === dayBefore(day(r));
    const status: Status = ownSeries(r) && nightBefore && tonight.status === "suspect" && before?.status === "suspect" ? "confirmed" : tonight.status;
    return {
      key: seriesKey(r),
      subject: ownSeries(r) ? subjectKey(r) : `${subjectKey(r)}, against ${HISTORY_REF}`,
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
    ...results.map((r) => `| ${r.key} | ${r.subject} | ${r.current.median} ${r.unit} | ${r.window === null ? "–" : `${r.window.median} ${r.unit}`} | ${r.window?.median === 0 && r.current.median > 0 ? "from 0" : percent(r.ratio)} | ${rangeLink(r, repository)} | ${r.findings_changed ? "yes" : "no"} |`),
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
