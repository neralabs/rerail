// Absolute performance SLO ceilings evaluated by benchmark/perf/compare.ts (`--slo default`).
//
// Relative-only alerting against a trailing 7-day window keeps an already-slow baseline green. These ceilings pin
// absolute target limits — starting with HOOK_EDIT_CHECK_MS (the 1,000 ms hook edit-check steering budget) and zero
// missing, coverage-gap, or interrupted verdicts — so main alerts whenever it stays over budget even without a new
// regression.
//
// The hook-budget ceilings (`verdict-p95`, `verdicts-over-hook-budget`) apply to the `realistic` suite only: the
// `worktrees` suite measures cold checks of up to 50 fresh worktrees, which take minutes by design, so a 1 s ceiling
// there would breach every night. The zero ceilings on missing, coverage-gap and interrupted verdicts apply to both;
// the `worktrees` suite already fails its run on any of them.
//
// On main today, the `realistic` suite is expected to breach these target ceilings as a standing state until file-local
// `.rerail` checks run outside the serial whole-checkout queue (once edits finish inside PostToolUse, even ephemeral
// subagents finish before SessionEnd with zero interruptions). `compare.ts` files SLO issues per (slice, suite, metric)
// so a standing breach on `realistic` never masks a new breach on `worktrees`, and files or comments only on the night a
// breach is first confirmed: a breach still standing after that stays in `compare.md`.

import { z } from "zod";

import { HOOK_EDIT_CHECK_MS } from "../../src/runtime/index.js";

export const SloRuleSchema = z
  .object({
    slice: z.enum(["engine", "daemon"]),
    suite: z.string().optional(),
    workload: z.string().optional(),
    metric: z.string(),
    max: z.number().finite().min(0),
    unit: z.enum(["ms", "mb", "bytes", "count"]),
    /** Which sample statistic to compare against `max`; defaults to `"max"` for zero-ceiling count rules, else `"median"`. */
    aggregate: z.enum(["median", "max"]).optional(),
    reason: z.string(),
  })
  .strict();
export type SloRule = z.infer<typeof SloRuleSchema>;

export const SloFileSchema = z
  .object({
    format: z.literal(1),
    slos: z.array(SloRuleSchema),
  })
  .strict();

export const DEFAULT_SLOS: readonly SloRule[] = [
  {
    slice: "daemon",
    suite: "realistic",
    metric: "verdict-p95",
    max: HOOK_EDIT_CHECK_MS,
    unit: "ms",
    aggregate: "median",
    reason: `Edit checks must finish within HOOK_EDIT_CHECK_MS (${HOOK_EDIT_CHECK_MS} ms) to steer inside the hook answer`,
  },
  {
    slice: "daemon",
    suite: "realistic",
    metric: "verdicts-over-hook-budget",
    max: 0,
    unit: "count",
    aggregate: "max",
    reason: `Every edit should receive a clean verdict within HOOK_EDIT_CHECK_MS (${HOOK_EDIT_CHECK_MS} ms)`,
  },
  {
    slice: "daemon",
    metric: "verdicts-missing",
    max: 0,
    unit: "count",
    aggregate: "max",
    reason: "Every edit must receive a clean completed verdict without timing out, failing, or dropping",
  },
  {
    slice: "daemon",
    metric: "verdicts-coverage-gap",
    max: 0,
    unit: "count",
    aggregate: "max",
    reason: "Budget, queue-wait, and over-budget stops leave edits unchecked (decision 0781)",
  },
  {
    slice: "daemon",
    metric: "verdicts-interrupted",
    max: 0,
    unit: "count",
    aggregate: "max",
    reason: "Short-lived sessions and removed worktrees must not lose queued edit checks",
  },
];
