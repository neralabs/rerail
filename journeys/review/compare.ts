/**
 * Compares what a run measured for a step with the step's performance budget (`steps/<journey>.ts`), and scores the step
 * a measure at a time. Informational only: nothing here fails a job or bears on the pass that gates promotion.
 */
import type { JourneySpec, Score, StepRecord, StepSpec, Threshold } from "./types.js";

/**
 * Where one measure falls: within the budget's optimal threshold, within its acceptable one, over it, not measured in
 * the run, or not compared (the budget leaves the measure out).
 */
export type BudgetStatus = "optimal" | "acceptable" | "over" | "not-measured" | "not-compared";

/** What a step is scored on. */
export type Measure = "result" | "response" | "interactions" | "steer";

/** One measure's part of a step's score, with why, as its badge says it. */
export interface MeasurePoints {
  measure: Measure;
  points: number;
  /** Why it got those points, in a few words: `Optimal response time`, `Over the interaction budget`. */
  why: string;
}

/**
 * How a step went at a glance, for its colour and icon: −2 failed, −1 a measure over budget, 0 passed with a measure
 * only within acceptable, +1 passed with every measure within optimal; +2 only from a person's score.
 */
export type Tone = -2 | -1 | 0 | 1 | 2;

/** A step's measures against its budget, and its score: its measures' points summed, or a person's score. */
export interface StepVerdict {
  spec: StepSpec;
  /** Undefined when the run never reached the step: an earlier step or the journey's set-up failed. */
  record: StepRecord | undefined;
  response: BudgetStatus;
  interactions: BudgetStatus;
  steer: BudgetStatus;
  /** Each measure's points; none when the run never reached the step. */
  points: MeasurePoints[];
  score: Score;
  tone: Tone;
  scoredBy: "measures" | "person";
}

/** Where `value` falls against `threshold`. A value at a threshold is within it. */
export function budgetStatus(value: number | undefined, threshold: Threshold | undefined): BudgetStatus {
  if (threshold === undefined) return "not-compared";
  if (value === undefined) return "not-measured";
  if (value <= threshold.optimal) return "optimal";
  if (value <= threshold.acceptable) return "acceptable";
  return "over";
}

/** A status's points: +1 within optimal, 0 within acceptable or not measured, −1 over budget. */
const STATUS_POINTS: Record<BudgetStatus, number> = { optimal: 1, acceptable: 0, "not-measured": 0, over: -1, "not-compared": 0 };

const WHY: Record<Exclude<Measure, "result">, Record<Exclude<BudgetStatus, "not-compared">, string>> = {
  response: { optimal: "Optimal response time", acceptable: "Acceptable response time", over: "Response time over budget", "not-measured": "Response time not measured" },
  interactions: { optimal: "Within the interaction budget", acceptable: "Within the acceptable interactions", over: "Over the interaction budget", "not-measured": "Interactions not measured" },
  steer: { optimal: "Steered at the edit's result", acceptable: "Steered late", over: "No steer", "not-measured": "Steer not measured" },
};

/**
 * Each measure's points for a step that ran. The result: +1 for the expected output; a failure scores −2 on its own, as
 * how fast or how few the interactions were means nothing once the output is wrong. Then, for each measure the budget
 * has: the response time and the interactions, +1 within optimal, 0 within acceptable, −1 over; the steer, +1 at the
 * edit's result, 0 late, −1 none.
 */
function measurePoints(record: StepRecord, statuses: Record<Exclude<Measure, "result">, BudgetStatus>): MeasurePoints[] {
  if (!record.passed) return [{ measure: "result", points: -2, why: "Not the expected output" }];
  const measures = (["response", "interactions", "steer"] as const).filter((measure) => statuses[measure] !== "not-compared");
  return [
    { measure: "result", points: 1, why: "Expected output" },
    ...measures.map((measure) => {
      const status = statuses[measure] as Exclude<BudgetStatus, "not-compared">;
      return { measure, points: STATUS_POINTS[status], why: WHY[measure][status] };
    }),
  ];
}

/**
 * A step's tone from its measures: failed, a measure over budget, one only within acceptable, or every measure within
 * optimal. A measure the run did not record makes a step that passed with nothing over budget blank (`isBlank`).
 */
function toneOf(record: StepRecord | undefined, statuses: readonly BudgetStatus[]): Tone {
  if (record === undefined) return 0;
  if (!record.passed) return -2;
  if (statuses.includes("over")) return -1;
  return statuses.includes("acceptable") ? 0 : 1;
}

/** A person's score's tone: its value, within −2 to +2. */
const personTone = (score: Score): Tone => Math.max(-2, Math.min(2, Math.round(score))) as Tone;

/**
 * Judges a step from its record on any platform, each measure against the same budget. Its score is its measures'
 * points summed (`measurePoints`); a step the run never reached scores 0. A person's score in `steps/<journey>.ts`
 * replaces the sum.
 */
export function judgeStep(spec: StepSpec, record: StepRecord | undefined): StepVerdict {
  const response = budgetStatus(record?.responseMs, spec.budget.responseMs);
  const interactions = budgetStatus(record?.interactions, spec.budget.interactions);
  const steer: BudgetStatus = spec.budget.steer === undefined ? "not-compared" : record?.steer === undefined ? "not-measured" : { "at-result": "optimal" as const, late: "acceptable" as const, none: "over" as const }[record.steer];
  const points = record === undefined ? [] : measurePoints(record, { response, interactions, steer });
  const verdict = { spec, record, response, interactions, steer, points };
  if (spec.score !== undefined) return { ...verdict, score: spec.score.value, tone: personTone(spec.score.value), scoredBy: "person" };
  const score = points.reduce((sum, each) => sum + each.points, 0);
  return { ...verdict, score, tone: toneOf(record, [response, interactions, steer]), scoredBy: "measures" };
}

/** Each step of `journey` judged from `steps`, a run's records, in the journey's order. */
export function judgeJourney(journey: JourneySpec, steps: readonly StepRecord[]): StepVerdict[] {
  return journey.steps.map((spec) => judgeStep(spec, steps.find((step) => step.id === spec.id)));
}

/** The most points a step can score: a point for its result and one for each other measure its budget has. */
export function maxPoints(spec: StepSpec): number {
  return 2 + (spec.budget.responseMs === undefined ? 0 : 1) + (spec.budget.steer === undefined ? 0 : 1);
}

/**
 * Whether the step shows blank on the index and its page: the run never reached it, or it passed with nothing over
 * budget and a measure the run did not record, so its colour would say more than the run knows.
 */
export function isBlank(verdict: StepVerdict): boolean {
  const statuses = [verdict.response, verdict.interactions, verdict.steer];
  return verdict.record === undefined || (verdict.scoredBy === "measures" && verdict.tone >= 0 && statuses.includes("not-measured"));
}

/** Whether the step needs attention: a failure, or a measure over budget. */
export function needsAttention(verdict: StepVerdict): boolean {
  const record = verdict.record;
  return (record !== undefined && !record.passed) || [verdict.response, verdict.interactions, verdict.steer].includes("over");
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
    [verdict.response === "over", () => `${formatMs(record.responseMs!)} (acceptable ${formatMs(spec.budget.responseMs!.acceptable)})`],
    [verdict.interactions === "over", () => `${record.interactions} interactions (acceptable ${spec.budget.interactions.acceptable})`],
    [verdict.steer === "over", () => "no steer"],
  ];
  return parts.filter(([applies]) => applies).map(([, text]) => text()).join("; ");
}
