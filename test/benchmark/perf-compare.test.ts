import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";

import {
  compare,
  DEFAULT_SLOS,
  issues,
  matchSlo,
  readSloFile,
  shouldFail,
  type SloRule,
  summary,
  unmatchedSlos,
} from "../../benchmark/perf/compare.js";
import type { PerfRecord } from "../../benchmark/perf/record.js";
import { HOOK_EDIT_CHECK_MS } from "../../src/runtime/index.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

function makeRecord(overrides: Partial<PerfRecord> = {}): PerfRecord {
  const samples = overrides.samples ?? [100, 105, 110];
  return {
    schema: "rerail-perf/v1",
    slice: "daemon",
    suite: "realistic",
    workload: "multi-repo-k12",
    metric: "verdict-p95",
    unit: "ms",
    samples,
    median: overrides.median ?? samples[Math.floor(samples.length / 2)]!,
    spread_pct: 5,
    subject: { kind: "ref", commit: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", ref: "main", version: null },
    machine: { class: "aws-c8a.4xlarge-ubuntu24.04", cpu_model: "AMD EPYC", logical_cpus: 16, kernel: "6.8", os: "Ubuntu 24.04" },
    load: 1.0,
    findings: "deadbeef",
    started_at: "2026-12-09T03:17:00.000Z",
    run_id: "100",
    ...overrides,
  };
}

describe("benchmark/perf/compare SLOs", () => {
  const dirs: string[] = [];

  afterEach(() => {
    for (const dir of dirs.splice(0)) removeFolderSync(dir);
  });

  it("loads and validates default SLOs from benchmark/perf/slos.ts", () => {
    const slos = readSloFile("default");
    expect(slos).toBe(DEFAULT_SLOS);
    expect(slos.length).toBeGreaterThanOrEqual(5);
    expect(slos.find((s) => s.metric === "verdict-p95")?.max).toBe(HOOK_EDIT_CHECK_MS);
    expect(slos.find((s) => s.metric === "verdicts-coverage-gap")?.max).toBe(0);
    expect(slos.find((s) => s.metric === "verdicts-over-hook-budget")?.max).toBe(0);
  });

  it("reads custom SLO JSON files and rejects missing, malformed, or typoed files", () => {
    const dir = mkdtempSync(join(tmpdir(), "perf-slo-"));
    dirs.push(dir);

    const validPath = join(dir, "valid.json");
    writeFileSync(
      validPath,
      JSON.stringify({
        format: 1,
        slos: [{ slice: "daemon", suite: "worktrees", metric: "verdict-p95", max: 500, unit: "ms", reason: "fast" }],
      }),
    );
    expect(readSloFile(validPath)).toHaveLength(1);

    expect(() => readSloFile(join(dir, "missing.json"))).toThrow(/does not exist/);

    const badFormat = join(dir, "bad-format.json");
    writeFileSync(badFormat, JSON.stringify({ format: 2, slos: [] }));
    expect(() => readSloFile(badFormat)).toThrow();

    const typoKey = join(dir, "typo.json");
    writeFileSync(
      typoKey,
      JSON.stringify({
        format: 1,
        slos: [{ slice: "daemon", worklaod: "n1-k8", metric: "verdict-p95", max: 500, unit: "ms", reason: "typo" }],
      }),
    );
    expect(() => readSloFile(typoKey)).toThrow();

    const invalidRule = join(dir, "invalid-rule.json");
    writeFileSync(
      invalidRule,
      JSON.stringify({
        format: 1,
        slos: [{ slice: "daemon", metric: "verdict-p95", max: -1, unit: "ms", reason: "negative" }],
      }),
    );
    expect(() => readSloFile(invalidRule)).toThrow();
  });

  it("matches the most specific SLO rule, detects unmatched rules, and skips release drift anchors", () => {
    const slos: SloRule[] = [
      { slice: "daemon", metric: "verdict-p95", max: 1000, unit: "ms", reason: "default" },
      { slice: "daemon", suite: "realistic", metric: "verdict-p95", max: 800, unit: "ms", reason: "suite-specific" },
      { slice: "daemon", suite: "realistic", workload: "multi-repo-k12", metric: "verdict-p95", max: 600, unit: "ms", reason: "workload-specific" },
      { slice: "daemon", metric: "nonexistent-metric", max: 0, unit: "count", reason: "typo" },
    ];
    expect(matchSlo(makeRecord(), slos)?.reason).toBe("workload-specific");
    expect(matchSlo(makeRecord({ workload: "other" }), slos)?.reason).toBe("suite-specific");
    expect(matchSlo(makeRecord({ suite: "worktrees", workload: "n1-k8" }), slos)?.reason).toBe("default");
    expect(
      matchSlo(makeRecord({ subject: { kind: "release", commit: "bbbb", ref: null, version: "0.2.5" } }), slos),
    ).toBeNull();
    expect(unmatchedSlos([makeRecord()], slos).map((r) => r.metric)).toContain("nonexistent-metric");
  });

  it("alerts once on an already-slow steady baseline, then reports it as standing without filing again", () => {
    const slos = DEFAULT_SLOS;
    const slow = (day: string): PerfRecord => makeRecord({ started_at: `2026-12-${day}T03:17:00.000Z`, samples: [4000, 4100, 4200], median: 4100 });
    const current = [makeRecord({ started_at: "2026-12-09T03:17:00.000Z", samples: [4050, 4100, 4150], median: 4100 })];

    // 12-07 missing: the night before (12-08) breached, but was not itself confirmed, so tonight confirms first.
    const first = compare([slow("05"), slow("06"), slow("08")], current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(first[0]!.status).toBe("steady");
    expect(first[0]!.slo?.status).toBe("confirmed");
    expect(first[0]!.slo?.max).toBe(HOOK_EDIT_CHECK_MS);
    const md = summary(first, "neralabs/rerail", 10);
    expect(md).toContain("## Over SLO two nights in a row");
    expect(md).toContain("4.1× ceiling");
    expect(md).toContain("1 over SLO (1 confirmed, 0 standing)");
    expect(issues(first, "neralabs/rerail").map((i) => i.title)).toEqual(["Performance SLO: daemon/realistic verdict-p95 over ceiling"]);

    // Every night over: confirmed the night before already, so it stays reported and failing but files nothing.
    const standing = compare([slow("05"), slow("06"), slow("07"), slow("08")], current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(standing[0]!.slo?.status).toBe("standing");
    expect(summary(standing, null, 10)).toContain("1 over SLO (0 confirmed, 1 standing)");
    expect(issues(standing, null)).toHaveLength(0);
    expect(shouldFail(standing, "slo")).toBe(true);
  });

  it("applies the hook-budget ceilings to the realistic suite only", () => {
    const worktrees = makeRecord({ suite: "worktrees", workload: "n50-k50", samples: [90_000, 95_000, 99_000], median: 95_000 });
    expect(matchSlo(worktrees, DEFAULT_SLOS)).toBeNull();
    expect(matchSlo({ ...worktrees, metric: "verdicts-over-hook-budget", unit: "count" }, DEFAULT_SLOS)).toBeNull();
    expect(matchSlo({ ...worktrees, metric: "verdicts-missing", unit: "count" }, DEFAULT_SLOS)?.max).toBe(0);
  });

  it("judges zero-tolerance count SLOs on the max sample so a single bad repetition breaches", () => {
    const slos = DEFAULT_SLOS;
    const current = [
      makeRecord({
        suite: "worktrees",
        workload: "n10-k10",
        metric: "verdicts-missing",
        unit: "count",
        samples: [0, 0, 2],
        median: 0,
      }),
    ];
    const results = compare([], current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(results[0]!.slo?.aggregate).toBe("max");
    expect(results[0]!.slo?.value).toBe(2);
    expect(results[0]!.slo?.status).toBe("breached");
    expect(summary(results, null, 10)).toContain("max 2 count (med 0)");
  });

  it("marks single-night or gap-day SLO breaches as breached (not confirmed)", () => {
    const slos = DEFAULT_SLOS;
    const history: PerfRecord[] = [
      makeRecord({ started_at: "2026-12-07T03:17:00.000Z", samples: [2000, 2100, 2200], median: 2100 }),
    ];
    const current = [makeRecord({ started_at: "2026-12-09T03:17:00.000Z", samples: [2000, 2100, 2200], median: 2100 })];

    const results = compare(history, current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(results[0]!.slo?.status).toBe("breached");
    expect(issues(results, null)).toHaveLength(0);
    expect(summary(results, null, 10)).toContain("## Over SLO tonight");
  });

  it("handles a metric that is both a confirmed regression and a confirmed SLO breach, and evaluates shouldFail modes", () => {
    const slos = DEFAULT_SLOS;
    const history: PerfRecord[] = [
      makeRecord({ started_at: "2026-12-04T03:17:00.000Z", samples: [480, 500, 520], median: 500 }),
      makeRecord({ started_at: "2026-12-05T03:17:00.000Z", samples: [480, 500, 520], median: 500 }),
      makeRecord({ started_at: "2026-12-06T03:17:00.000Z", samples: [480, 500, 520], median: 500 }),
      makeRecord({ started_at: "2026-12-07T03:17:00.000Z", samples: [480, 500, 520], median: 500 }),
      makeRecord({ started_at: "2026-12-08T03:17:00.000Z", samples: [1400, 1500, 1600], median: 1500 }),
    ];
    const current = [makeRecord({ started_at: "2026-12-09T03:17:00.000Z", samples: [1450, 1550, 1650], median: 1550 })];

    const both = compare(history, current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(both[0]!.status).toBe("confirmed");
    expect(both[0]!.slo?.status).toBe("confirmed");
    expect(issues(both, null).map((i) => i.title)).toEqual([
      "Performance: daemon verdict-p95 slower",
      "Performance SLO: daemon/realistic verdict-p95 over ceiling",
    ]);
    expect(shouldFail(both, "none")).toBe(false);
    expect(shouldFail(both, "confirmed")).toBe(true);
    expect(shouldFail(both, "slo")).toBe(true);
    expect(shouldFail(both, "any")).toBe(true);

    // SLO-only breach (no confirmed relative regression): fails on slo and any, not confirmed.
    const sloOnly = compare([], current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(shouldFail(sloOnly, "none")).toBe(false);
    expect(shouldFail(sloOnly, "confirmed")).toBe(false);
    expect(shouldFail(sloOnly, "slo")).toBe(true);
    expect(shouldFail(sloOnly, "any")).toBe(true);

    // Confirmed relative regression still within SLO: fails on confirmed and any, not slo.
    const regOnly = compare(
      [
        makeRecord({ started_at: "2026-12-04T03:17:00.000Z", samples: [100, 100, 100], median: 100 }),
        makeRecord({ started_at: "2026-12-05T03:17:00.000Z", samples: [100, 100, 100], median: 100 }),
        makeRecord({ started_at: "2026-12-06T03:17:00.000Z", samples: [100, 100, 100], median: 100 }),
        makeRecord({ started_at: "2026-12-07T03:17:00.000Z", samples: [100, 100, 100], median: 100 }),
        makeRecord({ started_at: "2026-12-08T03:17:00.000Z", samples: [300, 300, 300], median: 300 }),
      ],
      [makeRecord({ started_at: "2026-12-09T03:17:00.000Z", samples: [320, 320, 320], median: 320 })],
      { window: 7, minHistory: 3, threshold: 10, slos },
    );
    expect(shouldFail(regOnly, "confirmed")).toBe(true);
    expect(shouldFail(regOnly, "slo")).toBe(false);
    expect(shouldFail(regOnly, "any")).toBe(true);
  });

  it("marks a passing metric ok and never confirms a non-main branch SLO breach", () => {
    const slos = DEFAULT_SLOS;
    const history: PerfRecord[] = [
      makeRecord({ started_at: "2026-12-08T03:17:00.000Z", samples: [2000, 2100, 2200], median: 2100 }),
    ];
    const okCurrent = makeRecord({ started_at: "2026-12-09T03:17:00.000Z", samples: [200, 250, 300], median: 250 });
    const branchCurrent = makeRecord({
      started_at: "2026-12-09T03:17:00.000Z",
      samples: [2000, 2100, 2200],
      median: 2100,
      subject: { kind: "ref", commit: "cccccccccccccccccccccccccccccccccccccccc", ref: "feat/test", version: null },
    });

    const results = compare(history, [okCurrent, branchCurrent], { window: 7, minHistory: 3, threshold: 10, slos });
    expect(results[0]!.slo?.status).toBe("ok");
    expect(results[1]!.slo?.status).toBe("breached");
  });
});
