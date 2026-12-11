/**
 * The journey review's data (`journeys/review/README.md`): what each reviewed journey's steps are and their performance
 * budgets (`steps/<journey>.ts`, authored), and what a run measured for each step (`recorder.ts`, captured).
 */

/** Where a step happens, as the page names it. */
export type Where = "Terminal" | "Coding agent" | "Dashboard";

/** A performance budget's two thresholds for one measure. A value at a threshold is within it. */
export interface Threshold {
  /** The target. */
  optimal: number;
  /** The most that ships without a known reason. */
  acceptable: number;
}

/**
 * Where a steer for an edit arrived: in the answer to the edit's own result, at a later boundary (the turn's end or the
 * agent's next call: a late steer), or not at all.
 */
export type SteerArrival = "at-result" | "late" | "none";

/** A step's performance budget. A measure the budget leaves out is not compared. */
export interface Budget {
  /** Response time, in milliseconds, from the action to the product's answer. */
  responseMs?: Threshold;
  /** Commands typed, set-up questions answered, dashboard clicks, the agent's tool calls. */
  interactions: Threshold;
  /**
   * The step expects a steer for the agent's edit: optimal in the answer to the edit's own result, acceptable at a
   * later boundary (a late steer), over budget when none came.
   */
  steer?: true;
}

/**
 * A step's score: the sum of its measures' points (`compare.ts`), from −2 (it failed, or every measure is over budget)
 * up to a point for each measure its budget has; or a person's score.
 */
export type Score = number;

/**
 * How a step went at a glance, for its colour and icon: −2 failed, −1 a measure over budget, 0 passed with a measure
 * only within acceptable, +1 passed with every measure within optimal; +2 only from a person's score.
 */
export type Tone = -2 | -1 | 0 | 1 | 2;

/**
 * What the person or coding agent gave the product at a step, as it is typed: a command, a set-up question's answer, a
 * prompt typed to the coding agent, the agent's tool call (scripted), or the dashboard view or control.
 */
export interface StepInput {
  kind: "command" | "answer" | "prompt" | "call" | "click";
  /** As it is typed, with `<repo>`, `<candidate>` and the like for what a run fills in. */
  text: string;
}

/** One step of a reviewed journey, as `steps/<journey>.ts` declares it. */
export interface StepSpec {
  /** Unique in its journey; the recorder names it. */
  id: string;
  title: string;
  where: Where;
  /** The step's input, which the page shows beside the product's output; a step with no action of its own leaves it out. */
  input?: StepInput;
  /** What the person or agent did, in the first person's terms. */
  did: string;
  /** What they expected the product to do. */
  expected: string;
  budget: Budget;
  /** The change design and product propose for the step, once it is over budget or failing. */
  fix?: string;
  /** A person's score, from −2 to +2, which replaces the measures' sum and sets the colour; the page says a person set it. */
  score?: { value: Tone; reason: string };
}

/** A reviewed journey: the page's header and its steps, in the order they happen. */
export interface JourneySpec {
  /** The manifest's journey id (`manifest.ts`). */
  id: string;
  /** A short name, in a few words, that the index lists the journey by and its page heads with: `Rule Creation`. */
  name: string;
  /** What the journey covers, in a line, under its name on its page. */
  title: string;
  /** Who the person is. */
  who: string;
  /** What they set out to do. */
  goal: string;
  /** The mistake the journey has the coding agent make, which Rerail should catch; none where no coding agent takes part. */
  mistake?: string;
  steps: StepSpec[];
}

/** A numbered pin on a screenshot, at a point in the image's own pixels, beside what it names. */
export interface Pin {
  x: number;
  y: number;
  label: string;
}

/** A viewport screenshot of the dashboard, as a base64 PNG. */
export interface Screenshot {
  png: string;
  width: number;
  height: number;
  pins: Pin[];
}

/** What a run measured for one step. Every text in it is redacted before it is written. */
export interface StepRecord {
  id: string;
  /** Unset when the step took no timed action. */
  responseMs?: number;
  interactions: number;
  steer?: SteerArrival;
  /** The exact text the product showed. */
  productText?: string;
  screenshot?: Screenshot;
  /** Whether the step's actions and assertions held. */
  passed: boolean;
  /** Why it did not, the first line of the error. */
  failure?: string;
}

/** One journey's review data from one run on one platform: `<journey>.<platform>.json`. */
export interface ReviewRecord {
  journey: string;
  /** `<process.platform>-<process.arch>`, such as `linux-x64`. */
  platform: string;
  /** The candidate's core version. */
  core: string;
  steps: StepRecord[];
}

/** The platform a journey's page opens on and the run summary reports on; every platform is judged against the same budgets. */
export const REFERENCE_PLATFORM = "linux-x64";

/**
 * The platforms the journeys run on (`journeys.yml`'s jobs), in the order the pages show them: a journey with no record
 * from one says it did not run there. A record from a platform not listed is shown after them.
 */
export const REVIEW_PLATFORMS: readonly string[] = [REFERENCE_PLATFORM, "darwin-arm64", "win32-x64"];
