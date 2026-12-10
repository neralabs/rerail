/**
 * What a reviewed journey calls around the actions a person or coding agent takes, so the journey review
 * (`build.ts`) can show each step's response time and interaction count against its budget. A journey's assertions and
 * the calls it makes only to check them stay outside a step, so they are neither timed nor counted.
 *
 * The data goes to `RERAIL_JOURNEY_REVIEW_DIR/<journey>.<platform>.json`, outside the sandbox, since a passing journey
 * removes its sandbox; it is rewritten after every step, so a journey that fails later keeps what it measured. With the
 * variable unset nothing is written, though the journey and step ids are still checked against `steps.ts` and `steps/`, so a step
 * renamed in one place and not the other fails every run.
 *
 * Recording never fails a journey or hides why it failed: a screenshot, a redaction or a write that throws is only
 * warned about, and what could not be redacted is left out.
 */
import { mkdirSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Locator, Page } from "@playwright/test";
import { redactText, type Redaction } from "./redact.js";
import { reviewedJourney } from "./steps.js";
import type { Pin, ReviewRecord, Screenshot, SteerArrival, StepRecord } from "./types.js";

/** The variable naming the folder the review data goes to. */
export const REVIEW_DIR_VARIABLE = "RERAIL_JOURNEY_REVIEW_DIR";

/** The hook runs of a scripted session (`ScriptedSession.hookRuns`): what a coding agent's call waited on. */
export interface TimedHooks {
  hookRuns(): Array<{ event: string; startedAt: number; endedAt: number }>;
}

/** The events a tool call itself waits on, in each host's spelling; the turn's prompt and end are not the call's. */
const TOOL_CALL_EVENT = /^(?:pre|post)tooluse$/iu;

/**
 * A turn's answer, as `ScriptedSession.write` gives it: every steer of the turn, whether its answer to the call's result
 * carried the call's own steer, and what the hooks said.
 */
export interface SteeredTurn {
  steers: readonly unknown[];
  steeredAtResult: boolean;
  output: string;
}

/** What a step's body records. Each action is timed from its start to the product's answer. */
export interface StepContext {
  /** A command the person types, or a set-up question they answer: one interaction, timed. */
  typed<T>(action: () => Promise<T>): Promise<T>;
  /**
   * A coding agent's tool call, one interaction: the time its own hooks took (before and after the call: what the agent
   * waited on), where its steer came, and what the hooks said.
   */
  agentCall<T extends SteeredTurn>(session: TimedHooks, call: () => Promise<T>): Promise<T>;
  /** Session events a coding agent sends with no call of its own (the session's start): the time its hooks took, and what they said. */
  sessionEvent(session: TimedHooks, send: () => Promise<string>): Promise<string>;
  /** Where the steer for the step's edit came, when the call that brought it was not the step's own (a late steer). */
  steer(arrival: SteerArrival): void;
  /** Opens a dashboard view or clicks a control: one interaction, timed until it, and `ready` when given, resolve. */
  click<T>(action: () => Promise<T>, ready?: () => Promise<unknown>): Promise<T>;
  /** An action already taken and timed elsewhere (a set-up answer): one interaction, and its time when it finished. */
  acted(ms?: number): void;
  /** The exact text the product showed. Redacted. */
  text(text: string): void;
  /** An open known bug the step runs into, by its issue number. */
  knownBug(issue: number): void;
  /**
   * A viewport screenshot of `page`, a pin beside each of `pins`' elements, and `mask` hidden (an element that shows a
   * checkout path).
   */
  screenshot(page: Page, pins: Array<{ locator: Locator; label: string }>, mask?: Locator[]): Promise<void>;
}

export interface JourneyReview {
  /** Runs `body` as step `id` of the journey, and records it, failed when `body` throws. Answers what `body` answers. */
  step<T>(id: string, body: (step: StepContext) => Promise<T>): Promise<T>;
  /**
   * Drops steps `ids` an earlier attempt recorded, at a retry's start, so a retry that fails sooner leaves none of the
   * earlier attempt's later steps beside its own.
   */
  forget(ids: readonly string[]): void;
}

export interface ReviewOptions {
  /** The candidate's core version, read when a step is recorded: the candidate is known only once the journey starts. */
  core: () => string;
  /** What to remove from the text the steps record; read at each step, as the token appears once set-up ran. */
  redaction: () => Redaction;
  /** The folder the data goes to; `RERAIL_JOURNEY_REVIEW_DIR` by default, and nothing is written when neither is set. */
  dir?: string;
  /** `<platform>-<arch>`; this computer's by default. */
  platform?: string;
  /**
   * False to run the steps and check their ids without recording them: a variant of the journey the review does not
   * show (another repository kind, another coding agent).
   */
  record?: boolean;
}

/** The first line of what `error` says, with the line after it when it ends in a colon (`set-up stopped at error:`). */
function firstLine(error: unknown): string {
  const [first = "", second] = (error instanceof Error ? error.message : String(error)).split("\n").map((line) => line.trim()).filter((line) => line !== "");
  return first.endsWith(":") && second !== undefined ? `${first} ${second}` : first;
}

/** The hook runs added since `from` that `counts`, summed: the time a call waited on Rerail. */
function hookTime(session: TimedHooks, from: number, counts: (event: string) => boolean = () => true): number {
  return session.hookRuns().slice(from).filter((run) => counts(run.event)).reduce((total, run) => total + (run.endedAt - run.startedAt), 0);
}

/** The folder the data goes to: `options.dir`, else `RERAIL_JOURNEY_REVIEW_DIR`; none when nothing is recorded. */
function recordingDir(options: ReviewOptions): string | undefined {
  const dir = options.dir ?? process.env[REVIEW_DIR_VARIABLE];
  return options.record === false || dir === "" ? undefined : dir;
}

/** A viewport screenshot of `page`, `mask` hidden, with a pin beside each of `pins`' elements, its label `named`. */
async function shoot(page: Page, pins: Array<{ locator: Locator; label: string }>, mask: Locator[], named: (label: string) => string): Promise<Screenshot> {
  const viewport = page.viewportSize() ?? { width: 1280, height: 720 };
  const placed: Pin[] = [];
  for (const { locator, label } of pins) {
    const box = await locator.first().boundingBox();
    // Beside the element: its top right corner, so the pin does not cover what it names.
    if (box !== null) placed.push({ x: box.x + box.width, y: box.y, label: named(label) });
  }
  const png = await page.screenshot({ fullPage: false, mask, type: "png" });
  return { png: png.toString("base64"), width: viewport.width, height: viewport.height, pins: placed };
}

/** Runs `action`, and hands its time to `took` whether it resolves or throws: a failed action's time matters most. */
async function timed<T>(action: () => Promise<T>, took: (ms: number) => void): Promise<T> {
  const started = performance.now();
  try {
    return await action();
  } finally {
    took(performance.now() - started);
  }
}

/** Records the steps of the reviewed journey `journeyId` (`steps.ts`); throws when `steps.ts` has no such journey. */
export function journeyReview(journeyId: string, options: ReviewOptions): JourneyReview {
  const spec = reviewedJourney(journeyId);
  if (spec === undefined) throw new Error(`journeys/review/steps.ts has no journey ${journeyId}`);
  const dir = recordingDir(options);
  const recording = dir !== undefined;
  const record: ReviewRecord = { journey: journeyId, platform: options.platform ?? `${process.platform}-${process.arch}`, core: "", steps: [] };
  const warn = (what: string, error: unknown): void => console.warn(`journey review of ${journeyId}: ${what} not recorded: ${firstLine(error)}`);
  /** `text` redacted; left out when what to redact cannot be read, so it never reaches the data unredacted. */
  const redact = (text: string): string | undefined => {
    try {
      return redactText(text.trim(), options.redaction());
    } catch (error) {
      warn("a text", error);
      return undefined;
    }
  };

  const write = (): void => {
    if (dir === undefined) return;
    try {
      record.core = options.core();
      mkdirSync(dir, { recursive: true });
      // Written beside it and renamed into place, so a job killed mid-write leaves the last whole file.
      const file = join(dir, `${record.journey}.${record.platform}.json`);
      writeFileSync(`${file}.partial`, `${JSON.stringify(record, null, 2)}\n`);
      renameSync(`${file}.partial`, file);
    } catch (error) {
      warn("the data", error);
    }
  };

  return {
    forget: (ids) => {
      record.steps = record.steps.filter((each) => !ids.includes(each.id));
      write();
    },
    step: async (id, body) => {
      if (!spec.steps.some((step) => step.id === id)) throw new Error(`journeys/review/steps/${journeyId}.ts has no step ${id}`);
      const step: StepRecord = { id, interactions: 0, passed: false };
      const addTime = (ms: number): void => {
        step.responseMs = (step.responseMs ?? 0) + ms;
      };
      const showed = (text: string): void => {
        const kept = recording ? redact(text) : undefined;
        if (kept !== undefined) step.productText = kept;
      };
      const context: StepContext = {
        typed: async (action) => {
          step.interactions++;
          return await timed(action, addTime);
        },
        agentCall: async (session, call) => {
          step.interactions++;
          const from = session.hookRuns().length;
          try {
            const turn = await call();
            step.steer = turn.steeredAtResult ? "at-result" : turn.steers.length > 0 ? "late" : "none";
            showed(turn.output);
            return turn;
          } finally {
            addTime(hookTime(session, from, (event) => TOOL_CALL_EVENT.test(event)));
          }
        },
        sessionEvent: async (session, send) => {
          const from = session.hookRuns().length;
          try {
            const said = await send();
            showed(said);
            return said;
          } finally {
            addTime(hookTime(session, from));
          }
        },
        steer: (arrival) => {
          step.steer = arrival;
        },
        click: async (action, ready) => {
          step.interactions++;
          return await timed(async () => {
            const done = await action();
            await ready?.();
            return done;
          }, addTime);
        },
        acted: (ms) => {
          step.interactions++;
          if (ms !== undefined) addTime(ms);
        },
        text: showed,
        knownBug: (issue) => {
          step.knownBug = `#${issue}`;
        },
        screenshot: async (page, pins, mask = []) => {
          if (!recording) return;
          try {
            step.screenshot = await shoot(page, pins, mask, (label) => redact(label) ?? "");
          } catch (error) {
            warn(`step ${id}'s screenshot`, error);
          }
        },
      };
      record.steps = record.steps.filter((each) => each.id !== id);
      record.steps.push(step);
      try {
        const value = await body(context);
        step.passed = true;
        return value;
      } catch (error) {
        const failure = recording ? redact(firstLine(error)) : undefined;
        if (failure !== undefined) step.failure = failure;
        throw error;
      } finally {
        write();
      }
    },
  };
}

