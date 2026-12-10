/**
 * Compares what a run measured for a step with the step's performance budget (`steps/<journey>.ts`), and derives the step's
 * score on the emotion arc. Informational only: nothing here fails a job or bears on the pass that gates promotion.
 */
import type { JourneySpec, Score, StepRecord, StepSpec, Threshold } from "./types.js";

/**
 * Where one measure falls: within the budget's optimal threshold, within its acceptable one, over it, not measured in
 * the run, or not compared (the budget leaves the measure out, or the platform is not the reference one).
 */
export type BudgetStatus = "optimal" | "acceptable" | "over" | "not-measured" | "not-compared";

/** A step's measures against its budget, and its derived (or a person's) score. */
export interface StepVerdict {
  spec: StepSpec;
  /** Undefined when the run never reached the step: an earlier step or the journey's set-up failed. */
  record: StepRecord | undefined;
  response: BudgetStatus;
  interactions: BudgetStatus;
  steer: BudgetStatus;
  score: Score;
  scoredBy: "derived" | "person";
  /** The step's own derived score on its platform, when `capToReference` lowered it to the reference platform's. */
  cappedFrom?: Score;
}

/** Where `value` falls against `threshold`. A value at a threshold is within it. */
export function budgetStatus(value: number | undefined, threshold: Threshold | undefined): BudgetStatus {
  if (threshold === undefined) return "not-compared";
  if (value === undefined) return "not-measured";
  if (value <= threshold.optimal) return "optimal";
  if (value <= threshold.acceptable) return "acceptable";
  return "over";
}

/**
 * Judges a step from its record. `reference` says whether the record is from the reference platform: only there are
 * response times compared, since they move with the runner's load; interactions and steers are compared everywhere.
 *
 * The derived score: −2 when the step's assertions failed or it runs into an open known bug; −1 when a measure is over
 * budget; 0 when a measure is only within acceptable, not measured, or the step never ran; +1 when every measure
 * compared is within optimal. Only a person's score in `steps/<journey>.ts` gives +2, and it replaces the derived one.
 */
export function judgeStep(spec: StepSpec, record: StepRecord | undefined, options: { reference: boolean }): StepVerdict {
  const response = options.reference ? budgetStatus(record?.responseMs, spec.budget.responseMs) : "not-compared";
  const interactions = budgetStatus(record?.interactions, spec.budget.interactions);
  const steer: BudgetStatus = spec.budget.steer === undefined ? "not-compared" : record?.steer === undefined ? "not-measured" : { "at-result": "optimal" as const, late: "acceptable" as const, none: "over" as const }[record.steer];
  const verdict = { spec, record, response, interactions, steer };
  if (spec.score !== undefined) return { ...verdict, score: spec.score.value, scoredBy: "person" };
  return { ...verdict, score: derivedScore(record, [response, interactions, steer]), scoredBy: "derived" };
}

function derivedScore(record: StepRecord | undefined, statuses: BudgetStatus[]): Score {
  if (record === undefined) return 0;
  if (failedOrBug(record)) return -2;
  if (statuses.includes("over")) return -1;
  return statuses.some((status) => status === "acceptable" || status === "not-measured") ? 0 : 1;
}

/** Whether the step's assertions failed, or it runs into an open known bug. */
const failedOrBug = (record: StepRecord): boolean => !record.passed || record.knownBug !== undefined;

/** Each step of `journey` judged from `steps`, a run's records, in the journey's order. */
export function judgeJourney(journey: JourneySpec, steps: readonly StepRecord[], options: { reference: boolean }): StepVerdict[] {
  return journey.steps.map((spec) => judgeStep(spec, steps.find((step) => step.id === spec.id), options));
}

/** The highest score a reference platform's response status allows: what its time alone would score. */
const RESPONSE_CEILING: Partial<Record<BudgetStatus, Score>> = { optimal: 1, acceptable: 0, "not-measured": 0, over: -1 };

/**
 * A platform's verdicts with each derived score capped by the reference platform's response time for the same step.
 * Off the reference platform response times are not judged, so a slower run there must not read happier than the
 * reference's time allows. Only the time is carried over: the reference's failure, missed steer or extra interactions
 * are its own, and the platform's own checks, steer and interactions still lower its score. A person's score, a step
 * the reference never reached, and a step with no response budget are left as they are.
 */
export function capToReference(verdicts: readonly StepVerdict[], reference: readonly StepVerdict[]): StepVerdict[] {
  return verdicts.map((verdict, index) => {
    const cap = reference[index];
    const ceiling = cap?.record === undefined ? undefined : RESPONSE_CEILING[cap.response];
    if (verdict.scoredBy === "person" || ceiling === undefined || ceiling >= verdict.score) return verdict;
    return { ...verdict, score: ceiling, cappedFrom: verdict.score };
  });
}

/** Whether the step needs attention: a failure, an open known bug, or a measure over budget. */
export function needsAttention(verdict: StepVerdict): boolean {
  const record = verdict.record;
  return (record !== undefined && failedOrBug(record)) || [verdict.response, verdict.interactions, verdict.steer].includes("over");
}

/**
 * How far over budget the step is, for ordering what hurts most: the largest of each measure's value over its
 * acceptable threshold, and 2 for a steer that never came. 0 when nothing is over.
 */
export function overage(verdict: StepVerdict): number {
  const { spec, record } = verdict;
  if (record === undefined) return 0;
  const ratios = [verdict.steer === "over" ? 2 : 0];
  if (verdict.response === "over") ratios.push(record.responseMs! / spec.budget.responseMs!.acceptable);
  if (verdict.interactions === "over") ratios.push(spec.budget.interactions.acceptable === 0 ? record.interactions + 1 : record.interactions / spec.budget.interactions.acceptable);
  return Math.max(...ratios);
}

/** A duration for people: `340 ms`, `1.2 s`, `17 s`. */
export function formatMs(ms: number): string {
  if (ms < 1_000) return `${Math.round(ms)} ms`;
  const seconds = ms / 1_000;
  return `${seconds < 10 ? seconds.toFixed(1) : Math.round(seconds)} s`;
}

/** What is wrong with a step that needs attention, in one line: `17 s (acceptable 10 s)`, `no steer`, `failed: …`. */
export function attentionLine(verdict: StepVerdict): string {
  const { spec, record } = verdict;
  if (record === undefined) return "not run";
  const parts: Array<[boolean, () => string]> = [
    [!record.passed, () => `failed: ${record.failure ?? "an assertion of the step"}`],
    [record.knownBug !== undefined, () => `open bug ${record.knownBug}`],
    [verdict.response === "over", () => `${formatMs(record.responseMs!)} (acceptable ${formatMs(spec.budget.responseMs!.acceptable)})`],
    [verdict.interactions === "over", () => `${record.interactions} interactions (acceptable ${spec.budget.interactions.acceptable})`],
    [verdict.steer === "over", () => "no steer"],
  ];
  return parts.filter(([applies]) => applies).map(([, text]) => text()).join("; ");
}
