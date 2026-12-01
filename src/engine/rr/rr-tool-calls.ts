/**
 * The rules written in `.rerail` that read the coding agent's tool calls (`.scope tool_calls`, decision 0721), run at
 * a call as a JSON tool-call rule is matched at one: the call is given to the `.rerail` runner, and each finding is the
 * rule's match, at the mode the rule is on in. A call none of the rules can be found at, as the engine states each
 * rule's calls (`RerailCalls`: its tools and the arguments it reads), starts no run: a rule that reads only `command`
 * runs at no Read or Edit. The pack validation runs a rule's examples here too (`conformance/rerail-pack-rules.ts`),
 * so they are judged as a session's calls are.
 */
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { RuleConfig } from "../catalog/repository-model.js";
import type { RerailCalls } from "../catalog/rerail-rules/rerail-rule.js";
import type { RuleMode } from "../catalog/rule-mode.js";
import { unchangedRules } from "./rr-rule-files.js";
import { runRerailPolicies, rrRunOptions, rrRunPolicies, type RrRunOutcome, type RrToolCall } from "./rr-runner.js";

/**
 * How long a run at a tool call may take: 30 seconds. The agent's call waits for it, as for a JSON rule's match. The
 * run reads no file of the checkout, only the call: most of it is the child reading core's library. It takes no turn
 * among the checkout's runs (`rr-run-slots.ts`), which may hold a turn for minutes, and its child, reading no file,
 * takes little of the memory and threads those runs are kept apart for. `RERAIL_RR_DEADLINE_MS` replaces it.
 */
const TOOL_CALL_DEADLINE_MS = 30_000;

/** A rule written in `.rerail` that reads tool calls, on in a session's folder at `mode`. */
export interface RerailToolCallRule {
  readonly id: string;
  readonly mode: RuleMode;
  /** Its file, then each of its parts: each a policy of the run. */
  readonly documents: readonly { readonly path: string }[];
  /** Each of its documents, then every file they include, with the SHA-256 of the bytes the catalog read. */
  readonly files: readonly { readonly path: string; readonly sha256: string }[];
  /** The repository's values for the options it reads; null: none is set. */
  readonly config: RuleConfig | null;
  /** The calls a finding of it can be at: a run at any other finds nothing of it. */
  readonly calls: RerailCalls;
}

/** Whether `input`, a call's arguments, holds a string at `key`, a dotted path through its objects (`options.branch`), as the run's `tool_input` rows are made: through no array. */
function holdsString(input: Readonly<Record<string, unknown>>, key: string): boolean {
  let value: unknown = input;
  for (const part of key.split(".")) {
    if (typeof value !== "object" || value === null || Array.isArray(value) || !Object.hasOwn(value, part)) return false;
    value = (value as Record<string, unknown>)[part];
  }
  return typeof value === "string";
}

/** Whether a finding of `rule` can be at `call`: the call is of one of the tools it reads, with one of the arguments it reads (`RerailCalls`). */
export function rerailRuleMayFind(rule: Pick<RerailToolCallRule, "calls">, call: RrToolCall): boolean {
  const { tools, inputs } = rule.calls;
  return (tools === null || tools.includes(call.tool)) && (inputs === null || inputs.some(key => holdsString(call.input, key)));
}

/** A finding of a rule at a call: the rule, the mode it is on in, and the finding's code and message. */
export interface RerailToolCallFinding {
  readonly ruleId: string;
  readonly mode: RuleMode;
  readonly code: string;
  readonly message: string;
}

/** What the rules found at a call, and why any of them did not run there. */
export interface RerailToolCallOutcome {
  readonly findings: readonly RerailToolCallFinding[];
  readonly failures: readonly string[];
}

/** Why a run that gave no findings gave none, in words. */
function stopped(outcome: Exclude<RrRunOutcome, { status: "completed" }>): string {
  if (outcome.status === "failed") return `The .rerail run at a tool call failed: ${outcome.message}`;
  return `The .rerail run at a tool call was stopped (${outcome.reason}) after ${outcome.wallMs} ms`;
}

/** `outcome`'s findings, each of the rule of `rules` its policy names, and its failures in words. */
function outcomeOf(outcome: RrRunOutcome, rules: readonly RerailToolCallRule[]): RerailToolCallOutcome {
  if (outcome.status !== "completed") return { findings: [], failures: [stopped(outcome)] };
  const byId = new Map(rules.map(rule => [rule.id, rule]));
  const findings = outcome.findings.flatMap(finding => {
    const rule = byId.get(finding.policy);
    return rule === undefined ? [] : [{ ruleId: rule.id, mode: rule.mode, code: finding.code, message: finding.message }];
  });
  return { findings, failures: outcome.failures.map(failure => `The .rerail engine could not run ${failure.policy ?? "a rule"} at a tool call: ${failure.message}`) };
}

/** Where a run at a tool call makes its empty corpus folder (`scratch`, the system's temporary folder unless given), and what stops it. */
export interface RerailToolCallRunOptions {
  readonly signal?: AbortSignal;
  readonly scratch?: string;
}

/**
 * The findings of `rules` at `call`, in one run whose corpus is an empty folder: such a rule reads the call and no
 * file. A rule that cannot be found at the call (`rerailRuleMayFind`) is left out, and where none is left no run
 * starts. A rule whose file changed since the catalog read it is left out, with a failure, as a checkout's run leaves
 * it out (`rr-rule-files.ts`). Never rejects: a run that fails, or a folder that cannot be made, is a failure that
 * says why; a folder that cannot be removed afterwards is noted on stderr and costs no finding.
 */
export async function rerailToolCallFindings(rules: readonly RerailToolCallRule[], call: RrToolCall, options: RerailToolCallRunOptions = {}): Promise<RerailToolCallOutcome> {
  const { rules: unchanged, failures } = unchangedRules(rules.filter(rule => rerailRuleMayFind(rule, call)));
  const changed = failures.map(failure => failure.message);
  if (unchanged.length === 0) return { findings: [], failures: changed };
  let root: string | undefined;
  try {
    root = await mkdtemp(join(options.scratch ?? tmpdir(), "rerail-tool-call-"));
    const outcome = await runRerailPolicies({
      root, policies: rrRunPolicies(unchanged), options: rrRunOptions(unchanged), toolCalls: [call], deadlineMs: TOOL_CALL_DEADLINE_MS,
      ...(options.signal === undefined ? {} : { signal: options.signal }),
    });
    const found = outcomeOf(outcome, unchanged);
    return { findings: found.findings, failures: [...changed, ...found.failures] };
  } catch (error) {
    return { findings: [], failures: [...changed, `The .rerail run at a tool call failed: ${error instanceof Error ? error.message : String(error)}`] };
  } finally {
    if (root !== undefined) {
      await rm(root, { recursive: true, force: true }).catch((error: unknown) => {
        process.stderr.write(`rerail: a .rerail run at a tool call left its folder ${root}: ${error instanceof Error ? error.message : String(error)}\n`);
      });
    }
  }
}
