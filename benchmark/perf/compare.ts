#!/usr/bin/env node
// Tonight's rerail-perf/v1 records (record.ts) against the history and optional absolute SLO ceilings (slos.ts):
// which series got slower, which faster, which breached an absolute ceiling even against a slow baseline, and whether
// the machine itself drifted. Report-only by default; a gate can use --fail-on confirmed|slo|any.
//
//   node --import tsx benchmark/perf/compare.ts --history <dir> --current <records.jsonl>... --out <dir>
//       [--slo default|<path.json>] [--window 7] [--min-history 3] [--threshold 10] [--repository owner/name]
//       [--fail-on none|confirmed|slo|any]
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
// Independently of relative change against history, when --slo is passed (`default` for benchmark/perf/slos.ts, or a
// JSON file path), each ref series matching an SLO ceiling is checked against `max`:
//
//   breached    tonight's observed value exceeds the SLO ceiling: the median, or the largest sample for
//               `aggregate: "max"` (the default for zero-ceiling count rules); catches an already-slow baseline that
//               relative comparison would mark `steady`;
//   confirmed   main's record breached tonight and its record of the UTC day before breached too (two nights in a
//               row), for the first time: the night before was not confirmed itself;
//   standing    confirmed, and the night before was confirmed (or standing) already: still over, reported in compare.md
//               but filed no more, so a breach expected to last does not comment on its issue every night.
//
// A line of the history that is not a whole rerail-perf/v1 record is skipped with a warning naming it, so one bad
// object never stops the comparison.
//
// A series whose findings hash changed since the record before is marked: its work changed, so its cost may have too.
// A suspect release series means the machine drifted, and the night's ref figures are not to be trusted on their own.
//
// Writes <out>/compare.json (every series and its status), <out>/compare.md (the summary), and <out>/issues.json (one
// entry per confirmed regression or newly confirmed SLO breach of a ref series, slice and metric: title and body, for
// the workflow to file).

import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

import { median } from "../../scripts/ship/verdict.js";
import { type PerfRecord, PerfRecordSchema } from "./record.js";
import { DEFAULT_SLOS, SloFileSchema, type SloRule, SloRuleSchema } from "./slos.js";

export { DEFAULT_SLOS, type SloRule, SloRuleSchema };

export type Status = "confirmed" | "suspect" | "faster" | "steady" | "new";
export type SloStatus = "ok" | "breached" | "confirmed" | "standing";
export type FailOn = "none" | "confirmed" | "slo" | "any";

export interface SloResult {
  max: number;
  aggregate: "median" | "max";
  /** The statistic judged against `max` (record median or max sample). */
  value: number;
  status: SloStatus;
  reason: string;
}

export interface SeriesResult {
  key: string;
  subject: string;
  status: Status;
  slo: SloResult | null;
  current: { median: number; commit: string; started_at: string };
  window: { medians: number[]; median: number; from: string; to: string } | null;
  /** current / the window's median. */
  ratio: number | null;
  /** Where the range a change came in starts: the record before (for confirmed, the one before the first slow night). */
  previous_commit: string | null;
  findings_changed: boolean;
  unit: PerfRecord["unit"];
}

/** Reads and validates an SLO ceiling file, or returns `DEFAULT_SLOS` for `"default"`. */
export function readSloFile(spec: string): readonly SloRule[] {
  if (spec === "default") return DEFAULT_SLOS;
  if (!existsSync(spec)) throw new Error(`${spec} does not exist`);
  return SloFileSchema.parse(JSON.parse(readFileSync(spec, "utf8"))).slos;
}

/** Every record in the JSONL files under `path` (a file or a directory, recursively); a line that is none is warned of and skipped. */
export function readRecords(path: string): PerfRecord[] {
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

/** The most specific SLO rule matching `r` (ref series only), or null if none applies. */
export function matchSlo(r: PerfRecord, slos: readonly SloRule[]): SloRule | null {
  if (r.subject.kind !== "ref") return null;
  let best: SloRule | null = null;
  let bestScore = -1;
  for (const rule of slos) {
    if (rule.slice !== r.slice || rule.metric !== r.metric || rule.unit !== r.unit) continue;
    if (rule.suite !== undefined && rule.suite !== r.suite) continue;
    if (rule.workload !== undefined && rule.workload !== r.workload) continue;
    const score = (rule.suite !== undefined ? 1 : 0) + (rule.workload !== undefined ? 2 : 0);
    if (score > bestScore) {
      best = rule;
      bestScore = score;
    }
  }
  return best;
}

/** Which statistic of a record is compared against `rule.max`: `"max"` for zero-tolerance counts by default, else `"median"`. */
export function sloAggregate(rule: SloRule): "median" | "max" {
  return rule.aggregate ?? (rule.unit === "count" && rule.max === 0 ? "max" : "median");
}

/** The observed value of `r` under `rule`'s aggregation. */
export function sloObserved(r: PerfRecord, rule: SloRule): number {
  return sloAggregate(rule) === "max" ? Math.max(...r.samples) : r.median;
}

/** SLO rules that matched no current `ref` record, for typo/staleness warnings. */
export function unmatchedSlos(current: readonly PerfRecord[], slos: readonly SloRule[]): SloRule[] {
  const refRecords = current.filter((r) => r.subject.kind === "ref");
  const matched = new Set<SloRule>();
  for (const r of refRecords) {
    const rule = matchSlo(r, slos);
    if (rule !== null) matched.add(rule);
  }
  return slos.filter((rule) => !matched.has(rule));
}

/** Whether `compare.ts` should exit non-zero for `results` under `failOn`. */
export function shouldFail(results: readonly SeriesResult[], failOn: FailOn): boolean {
  if (failOn === "none") return false;
  const confirmed = results.some((r) => r.status === "confirmed" && r.subject.startsWith("ref"));
  const sloOver = results.some((r) => r.slo !== null && r.slo.status !== "ok");
  if (failOn === "confirmed") return confirmed;
  if (failOn === "slo") return sloOver;
  return confirmed || sloOver;
}
/** Whether `r` is slower (or faster) than the records in `earlier` (oldest first), and by how much. */
export function judge(
  r: PerfRecord,
  earlier: readonly PerfRecord[],
  o: { window: number; minHistory: number; threshold: number },
): { status: Exclude<Status, "confirmed">; window: PerfRecord[]; ratio: number | null } {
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

export function compare(
  history: readonly PerfRecord[],
  current: readonly PerfRecord[],
  o: { window: number; minHistory: number; threshold: number; slos?: readonly SloRule[] },
): SeriesResult[] {
  const slos = o.slos ?? [];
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

    const rule = matchSlo(r, slos);
    let slo: SloResult | null = null;
    if (rule !== null) {
      const aggregate = sloAggregate(rule);
      const value = sloObserved(r, rule);
      const breachedTonight = value > rule.max;
      const breachedBefore = nightBefore && sloObserved(previous!, rule) > rule.max;
      // Confirmed the night before as well: the two nights before tonight, back to back, both breached.
      const twoBefore = earlier.at(-2);
      const confirmedBefore =
        breachedBefore && twoBefore !== undefined && day(twoBefore) === dayBefore(day(previous!)) && sloObserved(twoBefore, rule) > rule.max;
      const sloStatus: SloStatus = !breachedTonight
        ? "ok"
        : ownSeries(r) && breachedBefore
          ? confirmedBefore
            ? "standing"
            : "confirmed"
          : "breached";
      slo = { max: rule.max, aggregate, value, status: sloStatus, reason: rule.reason };
    }

    return {
      key: seriesKey(r),
      subject: ownSeries(r) ? subjectKey(r) : `${subjectKey(r)}, against ${HISTORY_REF}`,
      status,
      slo,
      current: { median: r.median, commit: r.subject.commit, started_at: r.started_at },
      window:
        tonight.window.length === 0
          ? null
          : {
              medians: tonight.window.map((w) => w.median),
              median: median(tonight.window.map((w) => w.median)),
              from: tonight.window[0]!.started_at,
              to: tonight.window.at(-1)!.started_at,
            },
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
    ...results.map(
      (r) =>
        `| ${r.key} | ${r.subject} | ${r.current.median} ${r.unit} | ${r.window === null ? "–" : `${r.window.median} ${r.unit}`} | ${r.window?.median === 0 && r.current.median > 0 ? "from 0" : percent(r.ratio)} | ${rangeLink(r, repository)} | ${r.findings_changed ? "yes" : "no"} |`,
    ),
  ];
}

function sloExcess(medianValue: number, max: number, unit: PerfRecord["unit"]): string {
  if (max === 0) return `+${medianValue} ${unit}`;
  const factor = Math.round((medianValue / max) * 10) / 10;
  return `${factor}× ceiling`;
}

function sloTable(results: readonly SeriesResult[], repository: string | null): string[] {
  return [
    "| Series | Subject | Tonight | SLO ceiling | Excess | Reason | Commits |",
    "|---|---|---:|---:|---:|---|---|",
    ...results.map((r) => {
      const shown =
        r.slo!.aggregate === "max" && r.slo!.value !== r.current.median
          ? `max ${r.slo!.value} ${r.unit} (med ${r.current.median})`
          : `${r.slo!.value} ${r.unit}`;
      return `| ${r.key} | ${r.subject} | ${shown} | <= ${r.slo!.max} ${r.unit} | ${sloExcess(r.slo!.value, r.slo!.max, r.unit)} | ${r.slo!.reason} | ${rangeLink(r, repository)} |`;
    }),
  ];
}

export function summary(results: readonly SeriesResult[], repository: string | null, threshold: number): string {
  const of = (status: Status, release: boolean): SeriesResult[] => results.filter((r) => r.status === status && r.subject.startsWith("release") === release);
  const drift = [...of("suspect", true), ...of("confirmed", true), ...of("faster", true)];
  const lines = [`# Performance: ${results.length} series`, ""];
  if (drift.length > 0) {
    lines.push("**The machine drifted:** a release, measured again tonight, moved. Read tonight's figures with that in mind.", "", ...table(drift, repository), "");
  }
  const sloConfirmed = results.filter((r) => r.slo?.status === "confirmed");
  const sloStanding = results.filter((r) => r.slo?.status === "standing");
  const sloBreached = results.filter((r) => r.slo?.status === "breached");
  if (sloConfirmed.length > 0) lines.push("## Over SLO two nights in a row", "", ...sloTable(sloConfirmed, repository), "");
  if (sloStanding.length > 0) lines.push("## Over SLO three nights or more (issue already filed)", "", ...sloTable(sloStanding, repository), "");
  if (sloBreached.length > 0) lines.push("## Over SLO tonight", "", ...sloTable(sloBreached, repository), "");
  for (const [status, title] of [
    ["confirmed", `Slower two nights in a row (over ${threshold}%)`],
    ["suspect", `Slower tonight (over ${threshold}%), not yet confirmed`],
    ["faster", "Faster"],
  ] as const) {
    const rows = of(status, false);
    if (rows.length > 0) lines.push(`## ${title}`, "", ...table(rows, repository), "");
  }
  const counts = (["confirmed", "suspect", "faster", "steady", "new"] as const).map((s) => `${results.filter((r) => r.status === s).length} ${s}`).join(", ");
  const checkedSlos = results.filter((r) => r.slo !== null).length;
  const sloLine =
    checkedSlos > 0 ? `; ${sloConfirmed.length + sloStanding.length + sloBreached.length} over SLO (${sloConfirmed.length} confirmed, ${sloStanding.length} standing)` : "";
  lines.push(`${counts}${sloLine}`, "");
  return lines.join("\n");
}

/**
 * One issue per confirmed regression's slice and metric (ref series only), plus one issue per newly confirmed SLO
 * breach's slice, suite and metric so an already-slow baseline still alerts instead of staying green. A standing breach
 * (confirmed the night before already) files nothing.
 */
export function issues(results: readonly SeriesResult[], repository: string | null): { title: string; body: string }[] {
  const byMetric = new Map<string, SeriesResult[]>();
  for (const r of results.filter((r) => r.status === "confirmed" && r.subject.startsWith("ref"))) {
    const [slice, , , metric] = r.key.split(" · ");
    const title = `Performance: ${slice} ${metric} slower`;
    byMetric.set(title, [...(byMetric.get(title) ?? []), r]);
  }
  const out = [...byMetric].map(([title, rows]) => ({
    title,
    body: ["Slower two nights in a row against the trailing window.", "", ...table(rows, repository), ""].join("\n"),
  }));

  const sloByMetric = new Map<string, SeriesResult[]>();
  for (const r of results.filter((r) => r.slo?.status === "confirmed" && r.subject.startsWith("ref"))) {
    const [slice, suite, , metric] = r.key.split(" · ");
    const title = `Performance SLO: ${slice}/${suite} ${metric} over ceiling`;
    sloByMetric.set(title, [...(sloByMetric.get(title) ?? []), r]);
  }
  for (const [title, rows] of sloByMetric) {
    out.push({
      title,
      body: ["Exceeded the absolute performance SLO two nights in a row.", "", ...sloTable(rows, repository), ""].join("\n"),
    });
  }
  return out;
}

function main(): void {
  const { values } = parseArgs({
    options: {
      history: { type: "string" },
      current: { type: "string", multiple: true, default: [] },
      out: { type: "string" },
      slo: { type: "string" },
      window: { type: "string", default: "7" },
      "min-history": { type: "string", default: "3" },
      threshold: { type: "string", default: "10" },
      repository: { type: "string" },
      "fail-on": { type: "string", default: "none" },
    },
  });
  if (values.history === undefined || values.out === undefined || values.current.length === 0) {
    throw new Error("--history, --current and --out are required");
  }
  const failOn = values["fail-on"];
  if (failOn !== "none" && failOn !== "confirmed" && failOn !== "slo" && failOn !== "any") {
    throw new Error(`--fail-on ${failOn}: none, confirmed, slo or any`);
  }
  const number = (name: string, text: string, least: number): number => {
    const n = Number(text);
    if (!Number.isFinite(n) || n < least) throw new Error(`--${name} ${text}: a number of at least ${least}`);
    return n;
  };
  const slos = values.slo === undefined ? [] : readSloFile(values.slo === "default" ? "default" : resolve(values.slo));
  const o = {
    window: number("window", values.window, 1),
    minHistory: number("min-history", values["min-history"], 1),
    threshold: number("threshold", values.threshold, 0),
    slos,
  };
  const repository = values.repository ?? process.env.GITHUB_REPOSITORY ?? null;
  const current = values.current.flatMap((path) => readRecords(resolve(path)));
  if (current.length === 0) throw new Error("--current holds no rerail-perf/v1 records");
  const results = compare(readRecords(resolve(values.history)), current, o);
  for (const rule of unmatchedSlos(current, slos)) {
    const scope = [rule.slice, rule.suite, rule.workload, rule.metric].filter((part) => part !== undefined).join(" · ");
    console.warn(`compare: SLO rule (${scope}) matched no current ref record`);
  }
  const out = resolve(values.out);
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, "compare.json"), `${JSON.stringify(results, null, 1)}\n`);
  writeFileSync(join(out, "compare.md"), summary(results, repository, o.threshold));
  writeFileSync(join(out, "issues.json"), `${JSON.stringify(issues(results, repository), null, 1)}\n`);
  const confirmed = results.filter((r) => r.status === "confirmed" && r.subject.startsWith("ref")).length;
  const sloConfirmed = results.filter((r) => r.slo?.status === "confirmed").length;
  const sloStanding = results.filter((r) => r.slo?.status === "standing").length;
  const sloOver = results.filter((r) => r.slo !== null && r.slo.status !== "ok").length;
  console.log(
    `compare: ${results.length} series, ${confirmed} confirmed regressions${slos.length > 0 ? `, ${sloOver} over SLO (${sloConfirmed} confirmed, ${sloStanding} standing)` : ""}; ${join(out, "compare.md")}`,
  );
  if (shouldFail(results, failOn)) process.exitCode = 1;
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  main();
}
