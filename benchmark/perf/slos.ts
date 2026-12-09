// Absolute performance SLO ceilings evaluated by benchmark/perf/compare.ts (`--slo default`).
//
// Relative-only alerting against a trailing 7-day window keeps an already-slow baseline green. These ceilings pin
// absolute limits — starting with HOOK_EDIT_CHECK_MS (the 1,000 ms hook edit-check steering budget) and zero missing,
// coverage-gap, or interrupted verdicts — so main alerts whenever it stays over budget even without a new regression.

import { z } from "zod";

import { HOOK_EDIT_CHECK_MS } from "../../src/runtime/index.js";

export const SloRuleSchema = z.object({
  slice: z.enum(["engine", "daemon"]),
  suite: z.string().optional(),
  workload: z.string().optional(),
  metric: z.string(),
  max: z.number().finite().min(0),
  unit: z.enum(["ms", "mb", "bytes", "count"]),
  reason: z.string(),
});
export type SloRule = z.infer<typeof SloRuleSchema>;

export const SloFileSchema = z.object({
  format: z.literal(1),
  slos: z.array(SloRuleSchema),
});

export const DEFAULT_SLOS: readonly SloRule[] = [
  {
    slice: "daemon",
    metric: "verdict-p95",
    max: HOOK_EDIT_CHECK_MS,
    unit: "ms",
    reason: `Edit checks must finish within HOOK_EDIT_CHECK_MS (${HOOK_EDIT_CHECK_MS} ms) to steer inside the hook answer`,
  },
  {
    slice: "daemon",
    metric: "verdicts-over-hook-budget",
    max: 0,
    unit: "count",
    reason: `Every edit should receive a clean verdict within HOOK_EDIT_CHECK_MS (${HOOK_EDIT_CHECK_MS} ms)`,
  },
  {
    slice: "daemon",
    metric: "verdicts-missing",
    max: 0,
    unit: "count",
    reason: "Every edit must receive a clean completed verdict without timing out, failing, or dropping",
  },
  {
    slice: "daemon",
    metric: "verdicts-coverage-gap",
    max: 0,
    unit: "count",
    reason: "Budget, queue-wait, and over-budget stops leave edits unchecked (decision 0781)",
  },
  {
    slice: "daemon",
    metric: "verdicts-interrupted",
    max: 0,
    unit: "count",
    reason: "Short-lived sessions and removed worktrees must not lose queued edit checks",
  },
];
