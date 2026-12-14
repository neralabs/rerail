/**
 * The data behind the guidance review (`just rerail-guidance-review`): every rule of every rule pack under packs/,
 * shipped and candidate, with its details, the cases it was run on, and the steer each case gives the coding agent.
 *
 * Cases come from the rule's `examples` in pack.json and from its upstream fixtures, run the way the conformance
 * runner runs them (conformance/languages/runner.ts): a JSON document through the native engine, a rule written in
 * `.rerail` through the product's `.rerail` runner (a child process per run), its fixture units in batches. Each caught
 * case's guidance is `renderSteer`'s output for that file's violations: the block the coding agent reads after an
 * edit, verbatim.
 *
 *   node --import tsx scripts/review/guidance-review-data.ts [--pack <id>]... [--out <file>]
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, extname, join, relative, resolve } from "node:path";
import { parseArgs } from "node:util";
import { z } from "zod";
import {
  compareDeterministicStrings,
  encodeCodeRuleWorkspaceRequest,
  languageFor,
  loadNativeBinding,
  renderSteer,
  RULE_MODES,
  runRerailPolicies,
  type CodeRuleSourceLanguage,
  type CodeRuleViolation,
  type NativeCompiledCodeRuleDsl,
  type RrDescription,
  type RrFinding,
  type RrRunOutcome,
  type RuleMode,
} from "../../src/engine/index.js";
import { capabilitiesJson } from "../../conformance/engine.js";
import {
  coversFixture,
  documentPath,
  fixturesDirectory,
  fixturesExpectedPath,
  isCandidate,
  loadPack,
  loadExpectedFindings,
  PACKS_ROOT,
  RERAIL_ROOT,
  type FixtureExpectedFindings,
  type LoadedPack,
  type PackRule,
} from "../../conformance/languages/pack.js";

export const DEFAULT_OUT = join(RERAIL_ROOT, ".rerail", "guidance-review", "data.json");

/** Cases kept per rule and kind: enough to judge the guidance without reading every fixture. */
const CAUGHT_CASES = 3;
const OTHER_CASES = 1;
/** Lines of context kept around a case's first finding; a shorter file is kept whole. */
const CONTEXT_LINES = 6;
const WHOLE_FILE_LINES = 40;
/** Fixture cases remembered per rule, kind and origin before the best are picked. */
const CANDIDATES_KEPT = 4;

interface SourceFile {
  path: string;
  language: CodeRuleSourceLanguage;
  source: string;
}

const spanSchema = z.object({
  startByte: z.number(),
  endByte: z.number(),
  startLine: z.number(),
  startColumn: z.number(),
  endLine: z.number(),
  endColumn: z.number(),
});
const pageSchema = z.object({
  cursor: z.number(),
  done: z.boolean(),
  violations: z.array(
    z.object({
      id: z.string(),
      ruleId: z.string(),
      clauseId: z.string(),
      code: z.string(),
      mode: z.enum(RULE_MODES),
      message: z.string(),
      path: z.string().optional(),
      span: spanSchema.optional(),
      captures: z.record(z.string(), z.array(spanSchema)).default({}),
      variables: z.record(z.string(), z.union([z.boolean(), z.number(), z.string()])).default({}),
      fix: z.object({ span: spanSchema, text: z.string() }).optional(),
    }),
  ),
  failures: z.array(z.object({ ruleId: z.string().optional(), code: z.string(), message: z.string(), path: z.string().optional() })),
});

/** One run of the engine over `files` with `rules`, as the repository audit runs it. */
async function evaluate(rules: readonly NativeCompiledCodeRuleDsl[], files: readonly SourceFile[]): Promise<z.infer<typeof pageSchema>> {
  const workspace = new (loadNativeBinding().CodeRuleDslWorkspace)();
  try {
    for (const rule of rules) workspace.addCodeRule(rule);
    await workspace.applyBufferAsync(encodeCodeRuleWorkspaceRequest({ revision: 1, files: [...files], removed: [], deferGlobal: true, quiet: true }));
    await workspace.applyBufferAsync(encodeCodeRuleWorkspaceRequest({ revision: 2, files: [], removed: [], quiet: true }));
    const result: z.infer<typeof pageSchema> = { cursor: 0, done: true, violations: [], failures: [] };
    for (let cursor = 0; ; ) {
      const page = pageSchema.parse(JSON.parse(await workspace.resultPageAsync(cursor, 8 * 1024 * 1024)));
      result.violations.push(...page.violations);
      result.failures.push(...page.failures);
      if (page.done || page.cursor <= cursor) break;
      cursor = page.cursor;
    }
    return result;
  } finally {
    workspace.close();
  }
}

export interface ReviewCase {
  id: string;
  /** `example`: pack.json's caught example; `caught`: Rerail and upstream both flag it; `extra`: only Rerail does; `missed`: only upstream does; `passes`: neither does. */
  kind: "example" | "caught" | "extra" | "missed" | "passes";
  path: string;
  language: string;
  /** First line number of `snippet`, 1-based. */
  firstLine: number;
  snippet: string;
  /** 1-based lines Rerail flagged, and lines the upstream tool flagged. */
  flagged: number[];
  upstream: number[];
  /** The steer the coding agent reads for this file; empty when Rerail flags nothing. */
  guidance: string;
  failures: string[];
}

export interface ReviewRule {
  id: string;
  pack: string;
  title: string;
  description: string;
  candidate: boolean;
  on: boolean;
  mode: string;
  group: string | null;
  document: string;
  upstream: { tool: string; rule: string } | null;
  scope: { include: string[]; exclude: string[] };
  /**
   * A JSON document's every violation message; a `.rerail` rule's, the messages its findings in these cases carry (it
   * builds its messages as it runs).
   */
  messages: string[];
  counts: { caught: number; extra: number; missed: number; units: number };
  compileError: string | null;
  cases: ReviewCase[];
  /** Changes when the rule's wording or rendered guidance changes, so a review can be marked out of date. */
  digest: string;
}

export interface ReviewPack {
  id: string;
  name: string;
  covers: string;
  reason: string;
  rules: ReviewRule[];
}

export interface ReviewData {
  generatedAt: string;
  commit: string;
  packs: ReviewPack[];
}

interface PackJsonRule {
  id: string;
  document: string;
  /** A `.rerail` rule's other documents (decision 0721). */
  parts?: string[];
  title: string;
  group?: string;
  on?: boolean;
  mode?: string;
  examples?: { caught: { path?: string; text: string }; passes: { path?: string; text: string } };
}

interface RuleDocument {
  id: string;
  mode?: string;
  description?: string;
  scope?: { include?: string[]; exclude?: string[] };
}

function readJson<T>(path: string): T {
  return JSON.parse(readFileSync(path, "utf8")) as T;
}

/** Every violation message in a rule document, in order, including each case of a message chosen by an option. */
function messagesOf(document: unknown): string[] {
  const found: string[] = [];
  const texts = (value: unknown): void => {
    if (typeof value === "string") {
      if (!found.includes(value)) found.push(value);
    } else if (value !== null && typeof value === "object") {
      for (const [key, inner] of Object.entries(value)) if (key !== "$option") texts(inner);
    }
  };
  const walk = (value: unknown): void => {
    if (Array.isArray(value)) value.forEach(walk);
    else if (value !== null && typeof value === "object") {
      for (const [key, inner] of Object.entries(value)) {
        if (key === "message") texts(inner);
        else walk(inner);
      }
    }
  };
  walk(document);
  return found;
}

/** The lines around a case's findings, or the whole file when it is short. */
function snippetOf(source: string, lines: readonly number[]): { firstLine: number; snippet: string } {
  const all = source.replace(/\n$/u, "").split("\n");
  if (all.length <= WHOLE_FILE_LINES || lines.length === 0) {
    return { firstLine: 1, snippet: all.slice(0, Math.max(WHOLE_FILE_LINES, 1)).join("\n") };
  }
  const first = Math.max(1, Math.min(...lines) - CONTEXT_LINES);
  const last = Math.min(all.length, Math.max(...lines) + CONTEXT_LINES, first + WHOLE_FILE_LINES - 1);
  return { firstLine: first, snippet: all.slice(first - 1, last).join("\n") };
}

function violationLine(violation: CodeRuleViolation): number | undefined {
  return violation.span === undefined ? undefined : violation.span.startLine + 1;
}

/** A candidate has no pack.json title: its upstream tool and rule stand in, as shipped titles begin. */
function candidateTitle(rule: PackRule | undefined): string {
  return rule === undefined ? "" : `${rule.upstream.tool} ${rule.upstream.rule.replace(/^@[^/]+\//u, "")}`;
}

function digestOf(rule: Omit<ReviewRule, "digest">): string {
  const hash = createHash("sha256");
  hash.update(JSON.stringify([rule.title, rule.description, rule.mode, rule.messages, rule.cases.map(item => item.guidance)]));
  return hash.digest("hex").slice(0, 16);
}

interface Compiled {
  rule: PackRule | undefined;
  packRule: PackJsonRule | undefined;
  documentPath: string;
  document: RuleDocument;
  /** A JSON document's text, which its messages are read from; undefined for a `.rerail` rule. */
  text: string | undefined;
  /** A JSON document's executable. */
  compiled: NativeCompiledCodeRuleDsl | undefined;
  /** A `.rerail` rule's documents (absolute paths: its file, then its parts), which the `.rerail` runner runs. */
  rerail: readonly string[] | undefined;
  compileError: string | null;
}

/** A rule document as read: what {@link Compiled} holds of it. */
type ReadRule = Pick<Compiled, "document" | "text" | "compiled" | "rerail" | "compileError">;

interface PendingCase {
  kind: "caught" | "extra" | "missed" | "passes";
  own: boolean;
  file: SourceFile;
  mine: CodeRuleViolation[];
  theirs: number[];
  failures: string[];
}

/** Whether a fixture was written for `upstreamRule`: its path starts with the rule's name, as upstream test suites lay them out. */
function ownFixture(upstreamRule: string, path: string): boolean {
  const name = upstreamRule.split("/").pop() ?? upstreamRule;
  return path.split("/").some(part => part === name || part.replace(/\.[^.]+$/u, "") === name);
}

/** What a pack's review gathers per rule id while its cases run. */
interface PackReview {
  readonly cases: Map<string, ReviewCase[]>;
  readonly counts: Map<string, ReviewRule["counts"]>;
  readonly pending: Map<string, PendingCase[]>;
  /** The messages of each rule's findings in its cases, in the order they were found. */
  readonly found: Map<string, string[]>;
}

type PageFailure = z.infer<typeof pageSchema>["failures"][number];

/** What rules found on some files: their violations, and the failures of those that could not run. */
interface RuleRun {
  violations: CodeRuleViolation[];
  failures: PageFailure[];
}

/** A `.rerail` finding as a violation of its rule (`policy`), at `mode`, as the audit records one (rr-violations.ts). */
function rerailViolation(finding: RrFinding, mode: RuleMode): CodeRuleViolation {
  return {
    id: `${finding.policy}\0${finding.clause}\0${finding.path}\0${finding.span?.startByte ?? 0}`,
    ruleId: finding.policy,
    clauseId: finding.clause,
    code: finding.code,
    mode,
    message: finding.message,
    path: finding.path,
    ...(finding.span === null ? {} : { span: finding.span }),
    captures: {},
    variables: {},
    ...(finding.fix === null ? {} : { fix: finding.fix }),
  };
}

/** Why a `.rerail` run that gave no findings stopped: it failed, or was killed past a budget. */
function stoppedRun(outcome: Exclude<RrRunOutcome, { status: "completed" }>): string {
  return outcome.status === "failed" ? `The .rerail run failed: ${outcome.message}` : `The .rerail run was stopped (${outcome.reason}) after ${outcome.wallMs} ms`;
}

/**
 * The `.rerail` rules of `entries` run together by the product's `.rerail` runner over `inputFiles` of the folder
 * `root`: each finding in a file a violation of its rule, each policy the run could not run a failure of its rule, and
 * every rule's failure when the run gave nothing.
 */
async function runRerail(entries: readonly Compiled[], root: string, inputFiles: readonly string[]): Promise<RuleRun> {
  const byPolicy = new Map(entries.flatMap(entry => (entry.rerail ?? []).map(path => [resolve(path), entry] as const)));
  const outcome = await runRerailPolicies({ root, policies: [...byPolicy.keys()], inputFiles: [...inputFiles] });
  if (outcome.status !== "completed") {
    const message = stoppedRun(outcome);
    return { violations: [], failures: entries.map(entry => ({ ruleId: entry.document.id, code: "adapter-error", message })) };
  }
  const modes = new Map(entries.map(entry => [entry.document.id, (entry.document.mode ?? "steer") as RuleMode]));
  return {
    violations: outcome.findings.flatMap(finding => {
      const mode = modes.get(finding.policy);
      return mode === undefined || finding.path === "" ? [] : [rerailViolation(finding, mode)];
    }),
    failures: outcome.failures.map(failure => ({
      ruleId: failure.policy === null ? undefined : byPolicy.get(resolve(failure.policy))?.document.id,
      code: "adapter-error",
      message: `The .rerail engine could not run this rule: ${failure.message}`,
    })),
  };
}

/** `entry`'s `.rerail` rule run on a repository of `file` alone, written to a new folder that is removed after. */
async function runRerailAlone(entry: Compiled, file: SourceFile): Promise<RuleRun> {
  const root = mkdtempSync(join(tmpdir(), "rerail-guidance-example-"));
  try {
    mkdirSync(dirname(join(root, file.path)), { recursive: true });
    writeFileSync(join(root, file.path), file.source);
    return await runRerail([entry], root, [file.path]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

/** `entry`'s rule run on `file` alone: its compiled JSON document, or its `.rerail` rule. */
async function runAlone(entry: Compiled, file: SourceFile): Promise<RuleRun> {
  if (entry.compiled === undefined) return runRerailAlone(entry, file);
  const result = await evaluate([entry.compiled], [file]);
  return { violations: result.violations as CodeRuleViolation[], failures: result.failures };
}

function compileText(runtime: ReturnType<typeof loadNativeBinding>["CodeRuleDslRuntime"], text: string): Pick<Compiled, "compiled" | "compileError"> {
  try {
    return { compiled: runtime.compile(text, "json", capabilitiesJson()), compileError: null };
  } catch (error) {
    return { compiled: undefined, compileError: error instanceof Error ? error.message : String(error) };
  }
}

/**
 * A `.rerail` rule of `documents` (absolute paths) as the engine reads it (`describeRr`, nothing run), as the
 * conformance runner reads one: its first document's id, mode, description and scope, or the first error.
 */
function rerailRule(runtime: ReturnType<typeof loadNativeBinding>["CodeRuleDslRuntime"], documents: readonly string[]): ReadRule {
  const described = JSON.parse(runtime.describeRr(JSON.stringify(documents))) as RrDescription[];
  const failed = described.find(row => !row.ok);
  const first = described[0];
  if (failed !== undefined || first === undefined || !first.ok) {
    const compileError = failed !== undefined && !failed.ok ? failed.error : "the engine read none of its documents";
    return { document: { id: basename(documents[0] ?? "", ".rerail") }, text: undefined, compiled: undefined, rerail: undefined, compileError };
  }
  const { id, mode, description, scope } = first;
  const document = { id, mode, ...(description === null ? {} : { description }), scope: { include: scope.include, exclude: scope.exclude } };
  return { document, text: undefined, compiled: undefined, rerail: documents, compileError: null };
}

/** The rule at `document` of the pack in `directory`: a JSON document, compiled, or a `.rerail` rule with its `parts`. */
function readRule(runtime: ReturnType<typeof loadNativeBinding>["CodeRuleDslRuntime"], directory: string, document: string, parts: readonly string[]): ReadRule {
  if (extname(document) === ".rerail") return rerailRule(runtime, [document, ...parts].map(path => join(directory, documentPath(path))));
  const text = readFileSync(join(directory, document), "utf8");
  return { document: JSON.parse(text) as RuleDocument, text, ...compileText(runtime, text), rerail: undefined };
}

/** Every rule document of the pack, read once each: conformance.json's rules, pack.json's, then the candidates. */
function compiledEntries(directory: string, loaded: LoadedPack | undefined, packRules: readonly PackJsonRule[]): Compiled[] {
  const runtime = loadNativeBinding().CodeRuleDslRuntime;
  const byDocument = new Map(packRules.map(rule => [documentPath(rule.document), rule]));
  const entries: Compiled[] = [];
  const seen = new Set<string>();
  const add = (rule: PackRule | undefined, path: string): void => {
    const document = documentPath(path);
    if (seen.has(document)) return;
    seen.add(document);
    const packRule = byDocument.get(document);
    const parts = packRule?.parts ?? loaded?.parts.get(document) ?? [];
    entries.push({ rule, packRule, documentPath: document, ...readRule(runtime, directory, document, parts) });
  };
  for (const rule of loaded?.pack.rules ?? []) add(rule, rule.policy);
  for (const rule of packRules) add(undefined, rule.document);
  // Candidates not yet recorded in conformance.json (no upstream, no fixture cases) are reviewed too.
  const candidates = join(directory, "candidates", "rules");
  if (existsSync(candidates)) {
    for (const name of readdirSync(candidates).filter(name => name.endsWith(".json")).sort(compareDeterministicStrings)) add(undefined, `candidates/rules/${name}`);
  }
  return entries;
}

function caseOf(id: string, kind: ReviewCase["kind"], file: SourceFile, violations: CodeRuleViolation[], upstream: number[], failures: string[]): ReviewCase {
  const flagged = [...new Set(violations.map(violationLine).filter((line): line is number => line !== undefined))].sort((a, b) => a - b);
  const { firstLine, snippet } = snippetOf(file.source, [...flagged, ...upstream]);
  return {
    id: `${id}:${kind}:${file.path}`,
    kind,
    path: file.path,
    language: file.language,
    firstLine,
    snippet,
    flagged,
    upstream,
    // Written for sh on every machine, so the data and each rule's digest do not change with the platform it ran on.
    guidance: violations.length === 0 ? "" : renderSteer(violations, { kind: "edit" }, "posix"),
    failures,
  };
}

/** Records `item` as one of rule `id`'s cases, and the messages of its `violations` among the rule's found ones. */
function recordCase(review: PackReview, id: string, item: ReviewCase, violations: readonly CodeRuleViolation[]): void {
  review.cases.get(id)?.push(item);
  const found = review.found.get(id) ?? [];
  for (const { message } of violations) if (!found.includes(message)) found.push(message);
  review.found.set(id, found);
}

/** pack.json's examples of a rule: the caught case and the case that passes, each run alone. */
async function addExampleCases(review: PackReview, entry: Compiled): Promise<void> {
  const examples = entry.packRule?.examples;
  if (examples === undefined || (entry.compiled === undefined && entry.rerail === undefined)) return;
  for (const [kind, example] of [["example", examples.caught], ["passes", examples.passes]] as const) {
    const path = example.path ?? "example";
    const language = languageFor(path);
    if (language === undefined) continue;
    const file = { path, language, source: example.text };
    const result = await runAlone(entry, file);
    const violations = result.violations.filter(item => item.ruleId === entry.document.id);
    const failures = result.failures.map(item => `${item.code}: ${item.message}`);
    recordCase(review, entry.document.id, caseOf(entry.document.id, kind, file, violations, [], failures), violations);
  }
}

/** Upstream rule → fixture path → the lines the tool flagged there. */
function expectedLines(findings: FixtureExpectedFindings["findings"]): Map<string, Map<string, number[]>> {
  const expected = new Map<string, Map<string, number[]>>();
  for (const finding of findings) {
    const perPath = expected.get(finding.rule) ?? new Map<string, number[]>();
    perPath.set(finding.path, [...(perPath.get(finding.path) ?? []), finding.line]);
    expected.set(finding.rule, perPath);
  }
  return expected;
}

function unitFiles(loaded: LoadedPack, tool: string, paths: readonly string[]): SourceFile[] {
  const files: SourceFile[] = [];
  for (const path of paths) {
    const language = languageFor(path);
    if (language === undefined) continue;
    files.push({ path, language, source: readFileSync(join(fixturesDirectory(loaded, tool), path), "utf8") });
  }
  return files;
}

/** The unit's rules run on its files: shipped rules together, then candidates together. */
async function evaluateUnit(unitEntries: readonly Compiled[], files: readonly SourceFile[]): Promise<{ violations: CodeRuleViolation[]; failures: PageFailure[] }> {
  const shipped = unitEntries.filter(entry => entry.rule !== undefined && !isCandidate(entry.rule));
  const candidates = unitEntries.filter(entry => entry.rule !== undefined && isCandidate(entry.rule));
  const violations: CodeRuleViolation[] = [];
  const failures: PageFailure[] = [];
  for (const group of [shipped, candidates]) {
    if (group.length === 0) continue;
    const result = await evaluate(group.map(entry => entry.compiled as NativeCompiledCodeRuleDsl), files);
    violations.push(...(result.violations as CodeRuleViolation[]));
    failures.push(...result.failures);
  }
  return { violations, failures };
}

function fixtureCaseKind(both: number, onlyMine: number, onlyTheirs: number, mine: number): PendingCase["kind"] | undefined {
  return both > 0 ? "caught" : onlyMine > 0 ? "extra" : onlyTheirs > 0 ? "missed" : mine === 0 ? "passes" : undefined;
}

/** One rule on one file of a unit: what it adds to the rule's counts, and the case remembered for picking later. */
function recordFixtureFile(
  review: PackReview, id: string, upstreamRule: string, file: SourceFile,
  run: { readonly violations: readonly CodeRuleViolation[]; readonly failures: readonly PageFailure[]; readonly expected: ReadonlyMap<string, ReadonlyMap<string, number[]>> },
): void {
  const mine = run.violations.filter(item => item.ruleId === id && item.path === file.path);
  const theirs = [...new Set(run.expected.get(upstreamRule)?.get(file.path) ?? [])].sort((a, b) => a - b);
  const myLines = new Set(mine.map(violationLine));
  const both = theirs.filter(line => myLines.has(line)).length;
  const onlyMine = [...myLines].filter(line => line !== undefined && !theirs.includes(line)).length;
  const onlyTheirs = theirs.length - both;
  const total = review.counts.get(id);
  if (total !== undefined) {
    total.caught += both;
    total.extra += onlyMine;
    total.missed += onlyTheirs;
  }
  const fileFailures = run.failures.filter(item => (item.ruleId === undefined || item.ruleId === id) && (item.path === undefined || item.path === file.path)).map(item => `${item.code}: ${item.message}`);
  const kind = fixtureCaseKind(both, onlyMine, onlyTheirs, mine.length);
  if (kind === undefined) return;
  const own = ownFixture(upstreamRule, file.path);
  const list = review.pending.get(id) ?? [];
  if (list.filter(item => item.kind === kind && item.own === own).length < CANDIDATES_KEPT) list.push({ kind, own, file, mine, theirs, failures: fileFailures });
  review.pending.set(id, list);
}

function countUnit(review: PackReview, unitEntries: readonly Compiled[]): void {
  for (const entry of unitEntries) {
    const total = review.counts.get(entry.document.id);
    if (total !== undefined) total.units += 1;
  }
}

/**
 * The most fixture units one `.rerail` run reads, as the conformance runner's `RERAIL_BATCH_UNITS`: a run reads its
 * policies once, which is most of a small unit's cost, so the units a set of `.rerail` rules covers run together.
 */
const RERAIL_BATCH_UNITS = 500;

/** Fixture units whose `.rerail` rules (shipped, or candidates, alone) run together. */
interface RerailBatch {
  readonly entries: readonly Compiled[];
  readonly units: (readonly string[])[];
}

/** The batches of a tool's fixture units: the one open for each set of rules, and all of them in order. */
interface RerailBatches {
  readonly open: Map<string, RerailBatch>;
  readonly all: RerailBatch[];
}

/** Puts the unit at `paths` into the open batch of each group of `entries` (shipped and candidates apart), a new one once that holds `RERAIL_BATCH_UNITS`. */
function queueRerailUnit(batches: RerailBatches, entries: readonly Compiled[], paths: readonly string[]): void {
  const candidate = (entry: Compiled): boolean => entry.rule !== undefined && isCandidate(entry.rule);
  for (const group of [entries.filter(entry => !candidate(entry)), entries.filter(candidate)]) {
    if (group.length === 0) continue;
    const key = group.map(entry => entry.document.id).join("\0");
    let batch = batches.open.get(key);
    if (batch === undefined || batch.units.length >= RERAIL_BATCH_UNITS) {
      batch = { entries: group, units: [] };
      batches.open.set(key, batch);
      batches.all.push(batch);
    }
    batch.units.push(paths);
  }
}

/** A batch's `.rerail` rules run once over every file of its units, each unit's files then recorded as its own unit's. */
async function addRerailBatch(review: PackReview, loaded: LoadedPack, tool: string, batch: RerailBatch, expected: ReadonlyMap<string, ReadonlyMap<string, number[]>>): Promise<void> {
  const run = { ...await runRerail(batch.entries, fixturesDirectory(loaded, tool), [...new Set(batch.units.flat())]), expected };
  for (const files of batch.units.map(paths => unitFiles(loaded, tool, paths))) {
    for (const entry of batch.entries) for (const file of files) recordFixtureFile(review, entry.document.id, entry.rule?.upstream.rule ?? "", file, run);
  }
}

/** One fixture unit of a tool: its JSON rules run on it now, its `.rerail` rules queued into `batches`. */
async function addFixtureUnit(
  review: PackReview, loaded: LoadedPack, tool: string, toolEntries: readonly Compiled[], expected: ReadonlyMap<string, ReadonlyMap<string, number[]>>, paths: readonly string[],
  batches: RerailBatches,
): Promise<void> {
  const unitEntries = toolEntries.filter(entry => entry.rule !== undefined && paths.some(path => coversFixture(entry.rule as PackRule, path)));
  countUnit(review, unitEntries);
  queueRerailUnit(batches, unitEntries.filter(entry => entry.rerail !== undefined), paths);
  const json = unitEntries.filter(entry => entry.compiled !== undefined);
  if (json.length === 0) return;
  const files = unitFiles(loaded, tool, paths);
  if (files.length === 0) return;
  const run = { ...await evaluateUnit(json, files), expected };
  for (const entry of json) {
    for (const file of files) recordFixtureFile(review, entry.document.id, entry.rule?.upstream.rule ?? "", file, run);
  }
}

async function addToolFixtures(review: PackReview, entries: readonly Compiled[], loaded: LoadedPack, tool: string): Promise<void> {
  const expectedPath = fixturesExpectedPath(loaded, tool);
  if (!existsSync(expectedPath)) return;
  const toolExpected = loadExpectedFindings(expectedPath) as FixtureExpectedFindings;
  if (toolExpected.source.kind !== "fixtures") return;
  const toolEntries = entries.filter(entry => entry.rule?.upstream.tool === tool && (entry.compiled !== undefined || entry.rerail !== undefined));
  const expected = expectedLines(toolExpected.findings);
  const batches: RerailBatches = { open: new Map(), all: [] };
  for (const unit of toolExpected.source.files) await addFixtureUnit(review, loaded, tool, toolEntries, expected, typeof unit === "string" ? [unit] : unit, batches);
  for (const batch of batches.all) await addRerailBatch(review, loaded, tool, batch, expected);
}

/** Each rule's cases: its own fixtures (written for this upstream rule) before ones written for another rule. */
function pickPendingCases(review: PackReview): void {
  for (const [id, list] of review.pending) {
    for (const kind of ["caught", "extra", "missed", "passes"] as const) {
      const limit = kind === "caught" ? CAUGHT_CASES : OTHER_CASES;
      const kept = (review.cases.get(id) ?? []).filter(item => item.kind === kind).length;
      const picked = list.filter(item => item.kind === kind).sort((a, b) => Number(b.own) - Number(a.own)).slice(0, Math.max(0, limit - kept));
      for (const item of picked) recordCase(review, id, caseOf(id, kind, item.file, item.mine, item.theirs, item.failures), item.mine);
    }
  }
}

const CASE_ORDER: Record<ReviewCase["kind"], number> = { example: 0, caught: 1, extra: 2, missed: 3, passes: 4 };

/** What the rule's pack.json entry and its document state of it. */
function statedDetails(entry: Compiled, candidate: boolean): Pick<ReviewRule, "title" | "description" | "on" | "mode" | "group" | "scope"> {
  const { packRule, document } = entry;
  return {
    title: packRule?.title ?? (candidateTitle(entry.rule) || document.id),
    description: document.description ?? "",
    on: packRule?.on ?? !candidate,
    mode: packRule?.mode ?? document.mode ?? "steer",
    group: packRule?.group ?? null,
    scope: { include: document.scope?.include ?? [], exclude: document.scope?.exclude ?? [] },
  };
}

function reviewRuleOf(review: PackReview, pack: string, directory: string, entry: Compiled): ReviewRule {
  const id = entry.document.id;
  const candidate = entry.rule === undefined ? entry.documentPath.startsWith("candidates/") : isCandidate(entry.rule);
  const { title, description, on, mode, group, scope } = statedDetails(entry, candidate);
  const rule: Omit<ReviewRule, "digest"> = {
    id,
    pack,
    title,
    description,
    candidate,
    on,
    mode,
    group,
    document: relative(RERAIL_ROOT, join(directory, entry.documentPath)),
    upstream: entry.rule === undefined ? null : entry.rule.upstream,
    scope,
    messages: entry.text === undefined ? review.found.get(id) ?? [] : messagesOf(JSON.parse(entry.text)),
    counts: review.counts.get(id) ?? { caught: 0, extra: 0, missed: 0, units: 0 },
    compileError: entry.compileError,
    cases: (review.cases.get(id) ?? []).sort((a, b) => CASE_ORDER[a.kind] - CASE_ORDER[b.kind]),
  };
  return { ...rule, digest: digestOf(rule) };
}

/** Upstream fixtures: every unit a rule covers, all of the tool's rules at once. */
async function addFixtureCases(review: PackReview, entries: readonly Compiled[], loaded: LoadedPack): Promise<void> {
  const tools = [...new Set(entries.flatMap(entry => (entry.rule === undefined ? [] : [entry.rule.upstream.tool])))].sort(compareDeterministicStrings);
  for (const tool of tools) await addToolFixtures(review, entries, loaded, tool);
}

async function packData(directory: string): Promise<ReviewPack | undefined> {
  const packJsonPath = join(directory, "pack.json");
  if (!existsSync(packJsonPath)) return undefined;
  const packJson = readJson<{ id: string; name: string; covers?: string; reason?: string; rules: PackJsonRule[] }>(packJsonPath);
  const loaded: LoadedPack | undefined = existsSync(join(directory, "conformance.json")) ? loadPack(directory) : undefined;
  const entries = compiledEntries(directory, loaded, packJson.rules);
  const review: PackReview = {
    cases: new Map(entries.map(entry => [entry.document.id, []])),
    counts: new Map(entries.map(entry => [entry.document.id, { caught: 0, extra: 0, missed: 0, units: 0 }])),
    pending: new Map(),
    found: new Map(),
  };
  for (const entry of entries) await addExampleCases(review, entry);
  if (loaded !== undefined) await addFixtureCases(review, entries, loaded);
  pickPendingCases(review);
  const rules = entries.map(entry => reviewRuleOf(review, packJson.id, directory, entry));
  rules.sort((a, b) => Number(a.candidate) - Number(b.candidate) || compareDeterministicStrings(a.id, b.id));
  return { id: packJson.id, name: packJson.name, covers: packJson.covers ?? "", reason: packJson.reason ?? "", rules };
}

export async function reviewData(packIds: readonly string[] = []): Promise<ReviewData> {
  const ids = readdirSync(PACKS_ROOT, { withFileTypes: true })
    .filter(entry => entry.isDirectory() && (packIds.length === 0 || packIds.includes(entry.name)))
    .map(entry => entry.name)
    .sort(compareDeterministicStrings);
  const packs: ReviewPack[] = [];
  for (const id of ids) {
    const started = performance.now();
    const pack = await packData(join(PACKS_ROOT, id));
    if (pack === undefined) continue;
    packs.push(pack);
    process.stderr.write(`${id}: ${pack.rules.length} rules, ${pack.rules.reduce((total, rule) => total + rule.cases.length, 0)} cases (${Math.round(performance.now() - started)} ms)\n`);
  }
  const commit = execFileSync("git", ["rev-parse", "--short", "HEAD"], { cwd: RERAIL_ROOT, encoding: "utf8" }).trim();
  return { generatedAt: new Date().toISOString(), commit, packs };
}

async function main(): Promise<void> {
  const { values } = parseArgs({ options: { pack: { type: "string", multiple: true, default: [] }, out: { type: "string", default: DEFAULT_OUT } } });
  const data = await reviewData(values.pack);
  mkdirSync(dirname(values.out), { recursive: true });
  writeFileSync(values.out, `${JSON.stringify(data)}\n`);
  process.stderr.write(`wrote ${relative(process.cwd(), values.out)}\n`);
}

if (process.argv[1] !== undefined && import.meta.url === `file://${process.argv[1]}`) await main();
