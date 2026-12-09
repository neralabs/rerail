/**
 * Set-up as steps of a reviewed journey: the `npx … setup` run, until its first screen, and each question answered,
 * until the screen it brought. `setUpRerail` times them itself, in the `SetupProgress` it fills in as it goes, so set-up
 * runs as every other journey runs it, and a set-up that throws still shows how far it got.
 */
import type { SetupProgress, SetupScreens } from "../support/install.js";
import type { JourneyReview } from "./recorder.js";

/** A line set-up's install prints as a step starts (`Downloading …`); npm's own notices are left out. */
const STEP_LINE = /…$/u;

/** A step to record: its time (none when its action never finished) and the screen its action brought. */
interface SetupStep {
  id: string;
  ms?: number;
  text: string;
}

/** The screen the answer at `index` brought: the next question's, or set-up's summary after the last. */
function screenAfter(progress: SetupProgress, index: number, summary: string): string {
  const next = progress.answers[index + 1]?.question ?? progress.answering;
  return next === undefined ? summary : (progress.questions[next] ?? "");
}

/** The answered questions the review has a step for, each with the screen its answer brought. */
function answerSteps(progress: SetupProgress, answers: Record<string, string>, summary: string): SetupStep[] {
  const steps: SetupStep[] = [];
  for (const [index, answer] of progress.answers.entries()) {
    const id = answers[answer.question];
    if (id !== undefined) steps.push({ id, ms: answer.elapsedMs, text: screenAfter(progress, index, summary) });
  }
  return steps;
}

/** The `npx … setup` run until set-up's first screen, or until it threw (`elapsedMs`), with the steps its install printed. */
function installStep(progress: SetupProgress, id: string, elapsedMs: number): SetupStep {
  const printed = (progress.firstRunStderr ?? []).map((line) => line.text).filter((text) => STEP_LINE.test(text));
  return { id, ms: progress.firstRunElapsedMs ?? elapsedMs, text: printed.join("\n") };
}

/**
 * The steps to record, in order. When set-up threw, the last is the step it failed in: the question being answered,
 * when the review has a step for it; otherwise the step before, since its answer brought what failed (the install,
 * when set-up never showed a screen).
 */
function setupSteps(progress: SetupProgress, ids: { install: string; answers: Record<string, string> }, outcome: { summary: string; failed: boolean; elapsedMs: number }): SetupStep[] {
  const install = installStep(progress, ids.install, outcome.elapsedMs);
  if (progress.firstRunElapsedMs === undefined) return [install];
  const steps = [install, ...answerSteps(progress, ids.answers, outcome.summary)];
  const inFlight = progress.answering === undefined ? undefined : ids.answers[progress.answering];
  if (outcome.failed && inFlight !== undefined) steps.push({ id: inFlight, text: "" });
  return steps;
}

/**
 * Runs `setUp` with a `SetupProgress` to fill in, and records the install as step `ids.install` and each question
 * answered as the step `ids.answers` names for the question's id; a question it does not name is not a step of the
 * review. When `setUp` throws, the step it failed in is recorded failed, the steps after it not at all, and the error
 * is thrown on.
 */
export async function reviewedSetUp(
  review: JourneyReview,
  ids: { install: string; answers: Record<string, string> },
  setUp: (progress: SetupProgress) => Promise<SetupScreens>,
): Promise<SetupScreens> {
  const progress: SetupProgress = { questions: {}, answers: [] };
  const started = performance.now();
  let screens: SetupScreens | undefined;
  let failure: unknown;
  try {
    screens = await setUp(progress);
  } catch (error) {
    failure = error;
  }
  const failed = screens === undefined;
  const steps = setupSteps(progress, ids, { summary: screens?.summary ?? "", failed, elapsedMs: performance.now() - started });
  for (const [index, { id, ms, text }] of steps.entries()) {
    await review.step(id, async (step) => {
      step.acted(ms);
      if (text !== "") step.text(text);
      if (failed && index === steps.length - 1) throw failure;
    });
  }
  if (screens === undefined) throw failure;
  return screens;
}
