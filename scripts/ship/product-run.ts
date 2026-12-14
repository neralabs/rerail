// One timed run of the product's path for the shippability bar (scripts/ship/shipbar.ts): a checkout's shipped rules
// of one pack over every file of one corpus directory that a repository walk reads (none under the engine's
// IGNORED_DIRECTORIES). The rules dir's JSON documents (`<id>.json`) are compiled together into one production
// workspace (conformance/languages/runner.ts evaluateWorkspace: the repository audit's batching and paging); its
// `.rerail` rules (`<id>.rerail`, with the parts `<id>.<part>.rerail` the engine reads as the same `.policy`; a file
// without a `.policy` line is a table they include, no rule) are read as the catalog reads a pack's
// (`describeRerailPolicies`) and run as an audit runs them (`runRerailPolicies`: one child process over the corpus, with
// the runner's budgets), each rule with no option set, as a pack's rules start. The library their includes read is the
// checkout's (RERAIL_RR_LIB, unless set). The checkout is chosen at run time, so
// main and a candidate run through their own engine and modules; this file imports nothing of either until then.
//
//   node --import tsx scripts/ship/product-run.ts <checkout> <corpus dir> <out.json> <rules dir> [--options <file>] [--details]
//
// --options names a JSON file of option values by rule id (`{"<id>": {"<option>": value}}`), set as a repository's rule
// setting sets them: on a JSON document as its `config` (applyCodeRuleConfig), on a `.rerail` rule as the run's option
// values for each of its documents. --details adds each finding's message and fix.
//
// SHIPBAR_ENGINE_TMPDIR becomes TMPDIR (and TMP and TEMP, which Windows reads) before the engine loads, so the
// engine's temporary stores start in the run's fresh directory while tsx keeps its transpile cache where it was. Corpus
// paths are '/'-separated on every platform, as the recordings name them. Writes { files, rules, compiled,
// compileErrors, findings: [rule, path, line, code, column][], failures: { rule, code, message }[], loadMs, compileMs,
// evaluateMs }; line and column (bytes into the line) are 1-based, 0 for a finding without a span. With --details each
// finding goes on with its message and its fix ({ startByte, endByte, text }, or null). compileMs is the JSON
// documents' compile and the `.rerail` rules' reading, evaluateMs the workspace's evaluation and the `.rerail` run's
// wall time. The translation suite (scripts/ship/translations.ts) runs it too, as the original side of each rule's
// comparison, and the parity checks (scripts/ship/parity.ts) on both sides.

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join, relative, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

interface Span {
  startByte: number;
  endByte: number;
  startLine: number;
  startColumn: number;
}

interface Violation {
  ruleId: string;
  path?: string;
  span?: Span;
  code: string;
  message?: string;
  fix?: { span: Span; text: string };
}

interface Failure {
  ruleId?: string;
  code: string;
  message: string;
}

/** A finding as the output holds it: rule, path, line, code, column, then with --details its message and fix. */
type Row = [string, string, number, string, number, ...unknown[]];

/** What one side of the rules dir (its JSON documents, its `.rerail` rules) gave. */
interface Side {
  rules: number;
  compiled: number;
  compileErrors: { rule: string; error: string }[];
  findings: Row[];
  failures: { rule: string; code: string; message: string }[];
  compileMs: number;
  evaluateMs: number;
}

type Config = Record<string, unknown>;

const { positionals, values } = parseArgs({ allowPositionals: true, options: { options: { type: "string" }, details: { type: "boolean", default: false } } });
const [checkout, corpus, out, rulesDirectory] = positionals;
if (checkout === undefined || corpus === undefined || out === undefined || rulesDirectory === undefined) {
  console.error("usage: product-run.ts <checkout> <corpus dir> <out.json> <rules dir> [--options <file>] [--details]");
  process.exit(2);
}
const options: Readonly<Record<string, Config>> = values.options === undefined ? {} : JSON.parse(readFileSync(values.options, "utf8"));
const details = values.details;
const engineTmp = process.env.SHIPBAR_ENGINE_TMPDIR;
if (engineTmp !== undefined) for (const key of process.platform === "win32" ? ["TMPDIR", "TMP", "TEMP"] : ["TMPDIR"]) process.env[key] = engineTmp;
process.env.RERAIL_RR_LIB ??= join(checkout, "docs", "rule-syntax", "lib");

const errorText = (error: unknown): string => (error instanceof Error ? error.message : String(error)).slice(0, 300);

// Each phase is announced on stderr, so a run that dies says where (shipbar.ts reads the last one).
console.error("shipbar: phase load");
const started = performance.now();
const engine = await import(pathToFileURL(join(checkout, "src/engine/index.ts")).href);
const { capabilitiesJson } = await import(pathToFileURL(join(checkout, "conformance/engine.ts")).href);
const { evaluateWorkspace } = await import(pathToFileURL(join(checkout, "conformance/languages/runner.ts")).href);
const loadMs = performance.now() - started;

console.error("shipbar: phase read");
// The files a repository walk reads: the product's walk enters no folder of IGNORED_DIRECTORIES (dependency, cache and
// build output, version control's), as a `.rerail` run's corpus does not (corpus.rs `corpus_paths`), with two
// differences: in a Git work tree that corpus is Git's listing, so `.gitignore` applies there and not here, and in a
// Python site directory (one holding a `*.dist-info` folder) it enters every folder. Outside a Git work tree and a site
// directory, as the exported corpora the suite and the shippability bar compare on are, the two list the same files.
const files: { path: string; language: string; source: string }[] = [];
const walk = (directory: string): void => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const full = join(directory, entry.name);
    if (entry.isDirectory()) {
      if (!engine.IGNORED_DIRECTORIES.has(entry.name)) walk(full);
    } else if (entry.isFile()) {
      const path = relative(corpus, full).split(sep).join("/");
      const language = engine.languageFor(path);
      if (language !== undefined) files.push({ path, language, source: readFileSync(full, "utf8") });
    }
  }
};
walk(corpus);
files.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));

/** A finding's fix as the output holds it. */
const fixOf = (fix: { span: Span; text: string } | null | undefined): unknown => (fix == null ? null : { startByte: fix.span.startByte, endByte: fix.span.endByte, text: fix.text });

/** A finding's row: with --details, its message and fix too. */
function rowOf(rule: string, path: string, span: Span | null | undefined, code: string, message: string | undefined, fix: { span: Span; text: string } | null | undefined): Row {
  const row: Row = [rule, path, (span?.startLine ?? -1) + 1, code, (span?.startColumn ?? -1) + 1];
  if (details) row.push(message ?? null, fixOf(fix));
  return row;
}

/** A JSON document's text, with the option values --options gives its rule set as its `config`. */
async function configured(rule: string, text: string): Promise<string> {
  const config = options[rule];
  if (config === undefined) return text;
  const { applyCodeRuleConfig } = await import(pathToFileURL(join(checkout!, "src/engine/code-rule/code-rule-options.ts")).href);
  return JSON.stringify(applyCodeRuleConfig(JSON.parse(text), config));
}

/** The rules dir's JSON documents compiled into one workspace and evaluated over the corpus. */
async function runJson(names: readonly string[]): Promise<Side> {
  const compileStarted = performance.now();
  const runtime = engine.loadNativeBinding().CodeRuleDslRuntime;
  const policyToRule = new Map<string, string>();
  const compiled = [];
  const compileErrors: Side["compileErrors"] = [];
  for (const name of names) {
    const rule = name.slice(0, -".json".length);
    try {
      const text = await configured(rule, readFileSync(join(rulesDirectory!, name), "utf8"));
      compiled.push(runtime.compile(text, "json", capabilitiesJson()));
      policyToRule.set(JSON.parse(text).id, rule);
    } catch (error) {
      compileErrors.push({ rule, error: errorText(error) });
    }
  }
  const compileMs = performance.now() - compileStarted;
  console.error("shipbar: phase evaluate");
  const evaluation = await evaluateWorkspace(compiled, files, corpus);
  const ruleOf = (id: string | undefined): string => (id === undefined ? "" : policyToRule.get(id) ?? id);
  return {
    rules: names.length,
    compiled: compiled.length,
    compileErrors,
    findings: (evaluation.violations as Violation[]).map((v) => rowOf(ruleOf(v.ruleId), v.path ?? "", v.span, v.code, v.message, v.fix)),
    failures: (evaluation.failures as Failure[]).map((f) => ({ rule: ruleOf(f.ruleId), code: f.code, message: f.message.slice(0, 300) })),
    compileMs,
    evaluateMs: evaluation.ms,
  };
}

/** A `.rerail` rule of the rules dir: its id and its documents, the file named for it first. */
interface RerailRule {
  id: string;
  documents: string[];
}

/** The rules the engine's reading of `paths` gives, each document under the id its `.policy` names; a file the engine refuses is a compile error of the rule it is named for. */
function rerailRules(paths: readonly string[], described: readonly ({ path: string; ok: true; id: string } | { path: string; ok: false; error: string })[]): { rules: RerailRule[]; compileErrors: Side["compileErrors"] } {
  const byId = new Map<string, string[]>();
  const compileErrors: Side["compileErrors"] = [];
  described.forEach((row, at) => {
    if (!row.ok) compileErrors.push({ rule: basename(paths[at]!).split(".")[0]!, error: errorText(row.error) });
    else byId.set(row.id, [...(byId.get(row.id) ?? []), paths[at]!]);
  });
  const rules = [...byId].map(([id, documents]) => ({ id, documents: documents.sort((a, b) => Number(basename(b) === `${id}.rerail`) - Number(basename(a) === `${id}.rerail`)) }));
  return { rules, compileErrors };
}

/** A failure of each of `rules` for a run that gave no findings: killed past a budget, or failed. */
function stoppedFailures(outcome: { status: "killed"; reason: string; budgets: { deadlineMs: number; memoryBytes: number } } | { status: "failed"; message: string }, rules: readonly RerailRule[]): Side["failures"] {
  const failure = outcome.status === "failed"
    ? { code: "adapter-error", message: `The .rerail run failed: ${outcome.message}` }
    : { code: "budget-exceeded", message: `The .rerail run was stopped (${outcome.reason}): deadline ${outcome.budgets.deadlineMs} ms, memory ${outcome.budgets.memoryBytes} bytes` };
  return rules.map((rule) => ({ rule: rule.id, code: failure.code, message: failure.message.slice(0, 300) }));
}

/** The rules dir's `.rerail` rules read as the catalog reads them and run over the corpus as an audit runs them. */
async function runRerail(names: readonly string[]): Promise<Side> {
  const compileStarted = performance.now();
  const rr = await import(pathToFileURL(join(checkout!, "src/engine/rr/rr-runner.ts")).href);
  const paths = names.map((name) => join(rulesDirectory!, name));
  const { rules, compileErrors } = rerailRules(paths, await rr.describeRerailPolicies(paths));
  const compileMs = performance.now() - compileStarted;
  console.error("shipbar: phase evaluate rerail");
  const runOptions = Object.fromEntries(rules.flatMap((rule) => (options[rule.id] === undefined ? [] : rule.documents.map((path) => [path, options[rule.id]!] as const))));
  const outcome = await rr.runRerailPolicies({ root: corpus, policies: rules.flatMap((rule) => rule.documents), options: runOptions });
  const side: Side = { rules: rules.length + compileErrors.length, compiled: rules.length, compileErrors, findings: [], failures: [], compileMs, evaluateMs: outcome.wallMs ?? 0 };
  if (outcome.status !== "completed") return { ...side, failures: stoppedFailures(outcome, rules) };
  const ruleOfPath = new Map(rules.flatMap((rule) => rule.documents.map((path) => [path, rule.id] as const)));
  type RrFinding = { policy: string; path: string; code: string; message: string; span: Span | null; fix: { span: Span; text: string } | null };
  side.findings = (outcome.findings as RrFinding[]).filter((f) => f.path !== "").map((f) => rowOf(f.policy, f.path, f.span, f.code, f.message, f.fix));
  side.failures = (outcome.failures as { policy: string | null; message: string }[]).map((f) => ({ rule: f.policy === null ? "" : ruleOfPath.get(f.policy) ?? f.policy, code: "adapter-error", message: `The .rerail engine could not run this rule: ${f.message}`.slice(0, 300) }));
  return side;
}

console.error("shipbar: phase compile");
const listed = readdirSync(rulesDirectory).sort();
const jsonNames = listed.filter((name) => name.endsWith(".json"));
const rerailNames = listed.filter((name) => name.endsWith(".rerail") && /^\.policy\s+"[^"]+"/m.test(readFileSync(join(rulesDirectory, name), "utf8")));
// A rules dir of `.rerail` rules alone evaluates no workspace; an empty one still does: the shippability bar's start-up
// run (T0) is the product path with no rule.
const sides: Side[] = [];
if (jsonNames.length > 0 || rerailNames.length === 0) sides.push(await runJson(jsonNames));
if (rerailNames.length > 0) sides.push(await runRerail(rerailNames));
console.error("shipbar: phase write");
const sum = (pick: (side: Side) => number): number => sides.reduce((total, side) => total + pick(side), 0);
writeFileSync(
  out,
  JSON.stringify({
    files: files.length,
    rules: sum((side) => side.rules),
    compiled: sum((side) => side.compiled),
    compileErrors: sides.flatMap((side) => side.compileErrors),
    loadMs: Math.round(loadMs),
    compileMs: Math.round(sum((side) => side.compileMs)),
    evaluateMs: Math.round(sum((side) => side.evaluateMs)),
    findings: sides.flatMap((side) => side.findings),
    failures: sides.flatMap((side) => side.failures),
  }),
);
