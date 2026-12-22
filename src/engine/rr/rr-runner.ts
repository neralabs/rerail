/**
 * The product's way to `.rerail` rules: describe rule files, and run policies over a checkout. Each call starts a
 * short-lived child process (`rr-child-process.ts`) that loads the addon: the engine's run path keeps process-wide
 * state (its thread pool, its store), and killing a process is the only sure way to bound a run's time and memory. A
 * run past a budget is reported `killed`, never thrown.
 */
import { resolve } from "node:path";
import type { RrDescription, RrFinding, RrRunRequest, RrRunResult, RrSourceGap, RrToolCall } from "../native/native.js";
import { PACKAGE_ROOT } from "../package-root.js";
import { describeBudgets, RR_DESCRIBE_DEADLINE, type RrBudgets, rrBudgets } from "./rr-budgets.js";
import { type RrChildOutcome, type RrKillReason, runChild, runChildSync } from "./rr-child-process.js";

export type { RrDescription, RrFinding, RrRunRequest, RrSourceGap, RrToolCall } from "../native/native.js";
export type { RrKillReason } from "./rr-child-process.js";
export type { RrBudgets } from "./rr-budgets.js";

/** A run of `.rerail` policies (absolute paths, or relative to this process's directory) over the checkout at `root`. */
export interface RrRun {
  root: string;
  policies: string[];
  /** Root-relative files the run reads alone; omitted: the whole checkout. */
  inputFiles?: string[];
  /** Root-relative files and folders: the run reads the checkout's files under one of them alone (`RrRunRequest.sourcePaths`). */
  sourcePaths?: string[];
  /** Option values by policy (as in `policies`); a policy not named runs with no option set. */
  options?: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  /** The tool calls a `.scope tool_calls` policy reads; omitted: none. */
  toolCalls?: readonly RrToolCall[];
  /** This run's deadline, in place of the default; `RERAIL_RR_DEADLINE_MS`, when set, still wins (`rrBudgets`). */
  deadlineMs?: number;
  signal?: AbortSignal;
  /** Told each of the child's memory reports within its cap (`rr-run-slots.ts` sets it for its turn's child). */
  reported?: (rssBytes: number) => void;
}

/** A rule as a run takes it: its documents' files (a rule may be several, one a language: decision 0721) and its option values. */
interface RunRule {
  readonly documents: readonly { readonly path: string }[];
  readonly config: Readonly<Record<string, unknown>> | null;
}

/** The policies of `rules`: every document of each, in order. */
export function rrRunPolicies(rules: readonly RunRule[]): string[] {
  return rules.flatMap(rule => rule.documents.map(document => document.path));
}

/** The option values of the `rules` a repository sets any for, by rule file, each document of a rule given its values: a run's `options`. */
export function rrRunOptions(rules: readonly RunRule[]): Record<string, Readonly<Record<string, unknown>>> {
  return Object.fromEntries(rules.flatMap(({ documents, config }) => (config === null ? [] : documents.map(document => [document.path, config] as const))));
}

export type RrRunOutcome =
  | {
      status: "completed"; findings: RrFinding[]; failures: { policy: string | null; message: string }[]; sourceGaps?: RrSourceGap[]; files: number; wallMs: number; peakRssBytes: number;
      /** A session's run only (`rr-session.ts`): the files it read, as its start listed them. */
      paths?: readonly string[];
    }
  | {
      status: "killed"; reason: RrKillReason; wallMs: number; peakRssBytes: number;
      /** What the run was given; `reason` names the one it passed. */
      budgets: RrBudgets;
    }
  | { status: "failed"; message: string };

/** The budgets `read` gives (`rrBudgets`, `describeBudgets`), or the error an override gives. */
function budgets(read: () => RrBudgets): RrBudgets | Error {
  try {
    return read();
  } catch (error) {
    return error instanceof Error ? error : new Error(String(error));
  }
}

/** Why a child gave no answer, in words. */
function noAnswer(outcome: Exclude<RrChildOutcome, { status: "completed" }>, budget: RrBudgets): string {
  if (outcome.status === "failed") return outcome.message;
  const limits: Record<RrKillReason, string> = {
    deadline: `it ran past its deadline of ${budget.deadlineMs} ms`,
    memory: `its memory passed ${budget.memoryBytes} bytes`,
    aborted: "it was aborted",
  };
  return `the .rerail engine was stopped: ${limits[outcome.reason]}`;
}

/**
 * A describe's rows, one per path asked, and why the engine was stopped on them (its deadline or memory), or null: then
 * every row says so.
 */
export interface RrDescribed {
  rows: RrDescription[];
  stopped: RrKillReason | null;
}

/**
 * The description of each of `paths`, from a child's answer, or a row for each saying why there is none. A describe
 * past its deadline says so and names the setting that raises it: the catalog leaves the pack out with that error.
 */
function descriptions(paths: string[], outcome: RrChildOutcome, budget: RrBudgets): RrDescribed {
  if (outcome.status === "completed") return { rows: outcome.value as RrDescription[], stopped: null };
  const error = outcome.status === "killed" && outcome.reason === "deadline"
    ? `the engine did not finish reading it within ${budget.deadlineMs} ms, the limit for reading rule files (${RR_DESCRIBE_DEADLINE} raises it)`
    : noAnswer(outcome, budget);
  return { rows: paths.map(path => ({ path, ok: false, error })), stopped: outcome.status === "killed" ? outcome.reason : null };
}

/** Describe requests with absolute paths: the child runs in another directory. */
function describeRequest(paths: string[]): () => { kind: "describe"; paths: string[] } {
  return () => ({ kind: "describe", paths: paths.map(path => resolve(path)) });
}

/** `describeRerailPolicies`, with whether the engine was stopped on the files (`RrDescribed`). */
export async function describeRerailPoliciesOutcome(paths: string[]): Promise<RrDescribed> {
  const budget = budgets(describeBudgets);
  if (budget instanceof Error) return { rows: paths.map(path => ({ path, ok: false, error: budget.message })), stopped: null };
  return descriptions(paths, await runChild(describeRequest(paths), { cwd: PACKAGE_ROOT, budgets: budget }), budget);
}

/**
 * `describeRerailPoliciesOutcome` for a caller that cannot wait for a promise: this process waits for the child, at
 * most the describe's own deadline (`describeBudgets`). Only a command may: the daemon never waits on its thread for a
 * child (`rr-rule-reads.ts`).
 */
export function describeRerailPoliciesOutcomeSync(paths: string[]): RrDescribed {
  const budget = budgets(describeBudgets);
  if (budget instanceof Error) return { rows: paths.map(path => ({ path, ok: false, error: budget.message })), stopped: null };
  return descriptions(paths, runChildSync(describeRequest(paths), { cwd: PACKAGE_ROOT, budgets: budget }), budget);
}

/**
 * What each `.rerail` file of `paths` states of itself (`describeRr`), read and checked by the engine in one child
 * process for all of them. Never rejects: a file that does not read or check, or a child that fails or is killed,
 * gives `ok: false` rows that say why.
 */
export async function describeRerailPolicies(paths: string[]): Promise<RrDescription[]> {
  return (await describeRerailPoliciesOutcome(paths)).rows;
}

/** The run's request for the child, with absolute paths, writing into the child's temporary directory `out`. */
function runRequest(run: RrRun): (out: string) => { kind: "run"; run: RrRunRequest } {
  const options = Object.entries(run.options ?? {}).map(([path, values]) => [resolve(path), { ...values }] as const);
  const request = {
    root: resolve(run.root), policies: run.policies.map(path => resolve(path)),
    ...(run.inputFiles === undefined ? {} : { inputFiles: run.inputFiles }),
    ...(run.sourcePaths === undefined ? {} : { sourcePaths: run.sourcePaths }),
    ...(run.toolCalls === undefined ? {} : { toolCalls: [...run.toolCalls] }),
    ...(options.length === 0 ? {} : { options: Object.fromEntries(options) }),
  };
  return out => ({ kind: "run", run: { ...request, out } });
}

/**
 * The policies of `run` over its checkout, in a child process whose working directory is the checkout: its findings,
 * each with its span, and the policies that failed; or `killed` with the budget it passed, or `failed`.
 */
export async function runRerailPolicies(run: RrRun): Promise<RrRunOutcome> {
  const budget = budgets(() => rrBudgets(run.deadlineMs));
  if (budget instanceof Error) return { status: "failed", message: budget.message };
  const outcome = await runChild(runRequest(run), { cwd: resolve(run.root), budgets: budget, signal: run.signal, reported: run.reported });
  if (outcome.status === "killed") return { ...outcome, budgets: budget };
  if (outcome.status !== "completed") return outcome;
  const { findings, failures, sourceGaps, files } = outcome.value as RrRunResult;
  return { status: "completed", findings, failures, ...(sourceGaps === undefined ? {} : { sourceGaps }), files, wallMs: outcome.wallMs, peakRssBytes: outcome.peakRssBytes };
}
