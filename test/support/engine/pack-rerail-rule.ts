/**
 * A shipped pack's `.rerail` rule run as the product runs it (`runRerailPolicies`): over files written into a temporary
 * checkout and the tool calls given, with the rule's files as its pack.json lists them (`document`, then `parts`) and
 * the option values given.
 */
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { z } from "zod";
import { describeRerailRules, runRerailPolicies, type RrDescription, type RrFinding, type RrToolCall } from "../../../src/engine/index.js";
import { repositoryPath } from "../oracles.js";
import { removeFolderSync } from "../platform/remove-folder.js";

const packSchema = z.looseObject({
  rules: z.array(z.looseObject({ id: z.string(), document: z.string(), parts: z.array(z.string()).optional() })),
});

/**
 * A test's time for runs of a pack rule: each run starts the runner's child, which reads core's library with no kept
 * store; on a loaded machine at two threads that takes seconds, past vitest's default.
 */
export const PACK_RULE_TIMEOUT = process.platform === "win32" ? 300_000 : 120_000;

/** A file of the checkout a rule runs over: its checkout-relative path and its text. */
export interface CheckoutFile {
  readonly path: string;
  readonly source: string;
}

/** What a run of a rule reads: the checkout's files, the tool calls a `.scope tool_calls` rule reads, and option values (none: the rule's defaults). */
export interface PackRuleInput {
  readonly files?: readonly CheckoutFile[];
  readonly toolCalls?: readonly RrToolCall[];
  readonly config?: Readonly<Record<string, unknown>>;
}

/** What a completed run of a rule gave: its findings, and each of its files the engine could not run with why. */
export interface PackRuleRun {
  readonly findings: RrFinding[];
  readonly failures: { policy: string | null; message: string }[];
}

/** The files of rule `ruleId` of pack `pack` (`packs/<pack>/`), as its pack.json lists them: its document, then its parts. */
export function packRulePolicies(pack: string, ruleId: string): string[] {
  const { rules } = packSchema.parse(JSON.parse(readFileSync(repositoryPath("packs", pack, "pack.json"), "utf8")));
  const rule = rules.find(entry => entry.id === ruleId);
  if (rule === undefined) throw new Error(`${ruleId} is not a rule packs/${pack}/pack.json lists`);
  return [rule.document, ...(rule.parts ?? [])].map(path => repositoryPath("packs", pack, path));
}

/** What the engine states of each rule file a run here was given options for, described once a test file. */
const descriptions = new Map<string, Promise<RrDescription>>();

function described(path: string): Promise<RrDescription> {
  const known = descriptions.get(path);
  if (known !== undefined) return known;
  const [row] = describeRerailRules([path]);
  const reading = Promise.resolve<RrDescription>(row ?? { path, ok: false, error: "the engine described nothing" });
  descriptions.set(path, reading);
  return reading;
}

/**
 * Throws where `config` names a value no file of the rule takes as an option, as the catalog refuses such a setting
 * for a `.rerail` rule: a name none of `policies` reads, or a run's own setting.
 */
async function checkOptions(ruleId: string, policies: readonly string[], config: Readonly<Record<string, unknown>>): Promise<void> {
  const rows = await Promise.all(policies.map(described));
  const refused = rows.flatMap(row => (row.ok ? [] : [row.error]));
  if (refused.length > 0) throw new Error(`${ruleId}: ${refused.join("; ")}`);
  const read = rows.flatMap(row => (row.ok ? row.options : []));
  const anyOption = rows.some(row => row.ok && row.anyOption);
  const runSettings = rows.flatMap(row => (row.ok ? row.runSettings : []));
  const unread = Object.keys(config).filter(name => runSettings.includes(name) || !(anyOption || read.includes(name)));
  if (unread.length > 0) throw new Error(`${ruleId} takes no option ${unread.join(", ")}`);
}

/**
 * Rule `ruleId` of pack `pack` run over `input`, each of its files given `input.config`, whose names must be options
 * the rule reads. A run the engine does not complete throws, saying why.
 */
export async function runPackRule(pack: string, ruleId: string, { files = [], toolCalls, config }: PackRuleInput): Promise<PackRuleRun> {
  const policies = packRulePolicies(pack, ruleId);
  if (config !== undefined) await checkOptions(ruleId, policies, config);
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-pack-rule-")));
  try {
    for (const file of files) {
      mkdirSync(dirname(join(root, file.path)), { recursive: true });
      writeFileSync(join(root, file.path), file.source);
    }
    const options = config === undefined ? undefined : Object.fromEntries(policies.map(policy => [policy, config]));
    const outcome = await runRerailPolicies({ root, policies, ...(options === undefined ? {} : { options }), ...(toolCalls === undefined ? {} : { toolCalls }) });
    if (outcome.status !== "completed") throw new Error(`${ruleId} did not run: ${JSON.stringify(outcome)}`);
    return { findings: outcome.findings, failures: outcome.failures };
  } finally {
    removeFolderSync(root);
  }
}

/** The findings of rule `ruleId` of pack `pack` over `files` (`runPackRule`); a file of the rule the engine could not run throws. */
export async function packRuleFindings(pack: string, ruleId: string, files: readonly CheckoutFile[], config?: Readonly<Record<string, unknown>>): Promise<RrFinding[]> {
  const { findings, failures } = await runPackRule(pack, ruleId, { files, ...(config === undefined ? {} : { config }) });
  if (failures.length > 0) throw new Error(`${ruleId} could not run: ${JSON.stringify(failures)}`);
  return findings;
}

/** Where `finding` starts, 1-based, as `[line, column]`; a finding in no file throws. */
export function startOf(finding: RrFinding): [line: number, column: number] {
  if (finding.span === null) throw new Error(`${finding.policy}: ${finding.code} is in no file`);
  return [finding.span.startLine + 1, finding.span.startColumn + 1];
}

/** The sorted 1-based `line:column` starts of `findings`, as ESLint prints them. */
export function reportedPositions(findings: readonly RrFinding[]): string[] {
  return findings
    .map(startOf)
    .sort((a, b) => a[0] - b[0] || a[1] - b[1])
    .map(([line, column]) => `${line}:${column}`);
}

/** A drafted case of a code rule: one file at its path. */
const fileCaseSchema = z.strictObject({ path: z.string().min(1), content: z.string() });
/** A drafted case of a rule over tool calls: one call, its tool named in `source` (`tool:<name>`), its arguments the JSON `input`. */
const toolCallCaseSchema = z.strictObject({ source: z.string().startsWith("tool:"), boundary: z.literal("tool-call"), text: z.string(), input: z.string() });
const casesSchema = z.strictObject({
  caught: z.array(z.union([fileCaseSchema, toolCallCaseSchema])).default([]),
  passed: z.array(z.union([fileCaseSchema, toolCallCaseSchema])).default([]),
});
type DraftedCase = z.infer<typeof fileCaseSchema> | z.infer<typeof toolCallCaseSchema>;

/** One drafted case's result, as `rerail rules test` reports a draft's: whether the rule caught it, and whether it should have. */
export interface PackRuleCaseResult {
  readonly expected: "caught" | "passed";
  readonly caught: boolean;
  readonly ok: boolean;
  readonly label: string;
}

/** Whether rule `ruleId` of pack `pack` catches `entry`, run alone: a file case's file in an otherwise empty checkout, a tool-call case's one call. */
async function caseCaught(pack: string, ruleId: string, entry: DraftedCase): Promise<boolean> {
  if ("path" in entry) {
    const findings = await packRuleFindings(pack, ruleId, [{ path: entry.path, source: entry.content }]);
    return findings.some(finding => finding.path === "" || finding.path === entry.path);
  }
  const call = { id: "case", tool: entry.source.slice("tool:".length), input: z.record(z.string(), z.unknown()).parse(JSON.parse(entry.input)) };
  const { findings, failures } = await runPackRule(pack, ruleId, { toolCalls: [call] });
  if (failures.length > 0) throw new Error(`${ruleId} could not run: ${JSON.stringify(failures)}`);
  return findings.length > 0;
}

/** How many cases run at once: each is a run in a child process of its own (capped on Windows to stay under commit limits). */
const CASE_RUNS_AT_ONCE = process.platform === "win32" ? 2 : 4;

/**
 * Rule `ruleId` of pack `pack` on the cases it was drafted with (`cases`, a draft's `cases` as `rerail rules test`
 * reads them: `caught` and `passed`), each case run alone, in the cases' order.
 */
export async function packRuleCaseResults(pack: string, ruleId: string, cases: unknown): Promise<PackRuleCaseResult[]> {
  const { caught, passed } = casesSchema.parse(cases);
  const entries = [...caught.map(entry => ["caught", entry] as const), ...passed.map(entry => ["passed", entry] as const)];
  const results: PackRuleCaseResult[] = new Array(entries.length);
  let next = 0;
  const worker = async (): Promise<void> => {
    for (let index = next++; index < entries.length; index = next++) {
      const [expected, entry] = entries[index]!;
      const found = await caseCaught(pack, ruleId, entry);
      results[index] = { expected, caught: found, ok: found === (expected === "caught"), label: "path" in entry ? entry.path : `${entry.source}: ${entry.text}` };
    }
  };
  await Promise.all(Array.from({ length: CASE_RUNS_AT_ONCE }, worker));
  return results;
}
