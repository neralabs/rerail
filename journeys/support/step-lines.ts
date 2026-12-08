/**
 * Whether a command printed each of its steps as the step started, read from when each stderr line arrived and when the
 * candidate registry took and answered each request. `rerail update` and set-up's install name each step on a line of
 * its own, `<label>…`, as it starts (#556, PR #562).
 */
import type { RegistryRequest } from "./registry/candidate-registry.js";
import type { TimedLine } from "./process.js";

/** A step that waits on npm, as its line starts: checking for the newest Rerail, downloading, checking signatures. */
const NPM_STEP = /^(?:Checking npm for the newest Rerail on |Downloading |Checking the registry signatures of ).*…$/u;
/** Any step's first line, `<label>…`; a step still running says so on later lines that end otherwise. */
const STEP_START = /…$/u;

/**
 * The steps of `lines` that wait on npm, and those of them printed late. A step is on time when the registry took a
 * request after its line arrived and finished answering it before the next step's line arrived, or before the run
 * ended (`endedAt`) for the last step. A line printed once its step's npm work had ended, or every line held back to
 * the end, leaves no such request.
 */
export function npmStepsPrintedLate(lines: readonly TimedLine[], requests: readonly RegistryRequest[], endedAt: number): { steps: string[]; late: string[] } {
  const starts = lines.filter((line) => STEP_START.test(line.text));
  const steps: string[] = [];
  const late: string[] = [];
  starts.forEach((step, index) => {
    if (!NPM_STEP.test(step.text)) return;
    steps.push(step.text);
    const until = starts[index + 1]?.at ?? endedAt;
    if (!requests.some((request) => request.receivedAt >= step.at && request.answeredAt !== undefined && request.answeredAt <= until)) late.push(step.text);
  });
  return { steps, late };
}
