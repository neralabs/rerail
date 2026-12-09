import { describe, expect, it } from "vitest";

import { compare, DEFAULT_SLOS, issues, matchSlo, readSloFile, type SloRule, summary } from "../../benchmark/perf/compare.js";
import type { PerfRecord } from "../../benchmark/perf/record.js";
import { HOOK_EDIT_CHECK_MS } from "../../src/runtime/index.js";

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
  it("loads and validates default SLOs from benchmark/perf/slos.ts", () => {
    const slos = readSloFile("default");
    expect(slos).toBe(DEFAULT_SLOS);
    expect(slos.length).toBeGreaterThanOrEqual(5);
    expect(slos.find((s) => s.metric === "verdict-p95")?.max).toBe(HOOK_EDIT_CHECK_MS);
    expect(slos.find((s) => s.metric === "verdicts-coverage-gap")?.max).toBe(0);
    expect(slos.find((s) => s.metric === "verdicts-over-hook-budget")?.max).toBe(0);
  });

  it("matches the most specific SLO rule and skips release drift anchors", () => {
    const slos: SloRule[] = [
      { slice: "daemon", metric: "verdict-p95", max: 1000, unit: "ms", reason: "default" },
      { slice: "daemon", suite: "realistic", metric: "verdict-p95", max: 800, unit: "ms", reason: "suite-specific" },
      { slice: "daemon", suite: "realistic", workload: "multi-repo-k12", metric: "verdict-p95", max: 600, unit: "ms", reason: "workload-specific" },
    ];
    expect(matchSlo(makeRecord(), slos)?.reason).toBe("workload-specific");
    expect(matchSlo(makeRecord({ workload: "other" }), slos)?.reason).toBe("suite-specific");
    expect(matchSlo(makeRecord({ suite: "worktrees", workload: "n1-k8" }), slos)?.reason).toBe("default");
    expect(
      matchSlo(makeRecord({ subject: { kind: "release", commit: "bbbb", ref: null, version: "0.2.5" } }), slos),
    ).toBeNull();
  });

  it("alerts on an already-slow steady baseline via absolute SLOs", () => {
    const slos = DEFAULT_SLOS;
    const history: PerfRecord[] = [
      makeRecord({ started_at: "2026-12-05T03:17:00.000Z", samples: [4000, 4100, 4200], median: 4100 }),
      makeRecord({ started_at: "2026-12-06T03:17:00.000Z", samples: [4050, 4100, 4150], median: 4100 }),
      makeRecord({ started_at: "2026-12-07T03:17:00.000Z", samples: [4000, 4100, 4200], median: 4100 }),
      makeRecord({ started_at: "2026-12-08T03:17:00.000Z", samples: [4000, 4100, 4200], median: 4100 }),
    ];
    const current = [makeRecord({ started_at: "2026-12-09T03:17:00.000Z", samples: [4050, 4100, 4150], median: 4100 })];

    const results = compare(history, current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(results).toHaveLength(1);
    // Relative comparison calls an already-slow baseline "steady"...
    expect(results[0]!.status).toBe("steady");
    // ...while the absolute SLO confirms the breach two nights in a row!
    expect(results[0]!.slo?.status).toBe("confirmed");
    expect(results[0]!.slo?.max).toBe(1000);

    const md = summary(results, "neralabs/rerail", 10);
    expect(md).toContain("## Over SLO two nights in a row");
    expect(md).toContain("4.1× ceiling");
    expect(md).toContain("1 over SLO (1 confirmed)");

    const filed = issues(results, "neralabs/rerail");
    expect(filed).toHaveLength(1);
    expect(filed[0]!.title).toBe("Performance SLO: daemon verdict-p95 over ceiling");
  });

  it("marks single-night or gap-day SLO breaches as breached (not confirmed)", () => {
    const slos = DEFAULT_SLOS;
    const history: PerfRecord[] = [
      // Gap on 2026-12-08: 2026-12-07 breached, 2026-12-08 missing.
      makeRecord({ started_at: "2026-12-07T03:17:00.000Z", samples: [2000, 2100, 2200], median: 2100 }),
    ];
    const current = [makeRecord({ started_at: "2026-12-09T03:17:00.000Z", samples: [2000, 2100, 2200], median: 2100 })];

    const results = compare(history, current, { window: 7, minHistory: 3, threshold: 10, slos });
    expect(results[0]!.slo?.status).toBe("breached");
    expect(issues(results, null)).toHaveLength(0);
    expect(summary(results, null, 10)).toContain("## Over SLO tonight");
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
