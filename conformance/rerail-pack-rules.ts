/**
 * The validation contract's checks on a pack's rules written in `.rerail` (docs/pack-format.md, "Rules written in
 * .rerail"): the engine's reading of each rule file and of each of its parts (check 1), its proof (check 2), and its
 * examples and `.test` blocks run (check 3). pack-validation.ts calls these beside its checks on JSON rules.
 */
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, matchesGlob, relative, resolve, sep } from "node:path";
import {
  describeRerailRules,
  loadNativeBinding,
  RERAIL_SUPPRESS_KEYS,
  rerailCallsOf,
  rerailPartMismatch,
  rerailToolCallFindings,
  runRerailPolicies,
  unsupportedRerailRule,
  type RerailDescription,
  type RrDescription,
  type RuleMode,
} from "../src/engine/index.js";
import { isolatedGitEnv, ProcessCommandRunner, runChecked, type CommandRunner } from "./process.js";

/** One example of a rule written in `.rerail`: its own file, and the other files of its repository. */
export interface RerailExample {
  readonly path?: string | undefined;
  readonly text: string;
  readonly with?: readonly { readonly path: string; readonly text: string }[] | undefined;
}

/**
 * What check 1 makes of a listed `.rerail` rule: the engine's reading of its document and of each of its parts, or why
 * the pack cannot ship it.
 */
export type RerailListed =
  | { readonly kind: "rerail"; readonly described: RerailDescription; readonly parts: readonly RerailDescription[] }
  | { readonly kind: "failed"; readonly message: string };

/** The engine's reading of each listed `.rerail` document, by its path (absolute), in one engine call for the pack. */
export function describeListed(paths: readonly string[]): ReadonlyMap<string, RrDescription> {
  const rows = describeRerailRules(paths);
  return new Map(paths.map((path, at) => [path, rows[at]!]));
}

/**
 * The engine's reading `row` of a document of rule `id`, or why it cannot be one: the engine reads and checks it, it is
 * of the rule (its `.policy` id is `id`, and a part agrees with `first`, the rule's first document:
 * `rerailPartMismatch`), and it does nothing a pack's `.rerail` rule cannot do yet.
 */
function listedReading(id: string, row: RrDescription | undefined, entryMode: RuleMode | undefined, first: RerailDescription | undefined): RerailDescription | string {
  if (row === undefined || !row.ok) return `is refused by the engine: ${row?.error ?? "it was not read"}`;
  const mismatch = first === undefined ? (row.id === id ? undefined : `has id ${row.id}`) : rerailPartMismatch(first, row);
  if (mismatch !== undefined) return mismatch;
  const unsupported = unsupportedRerailRule(row, entryMode);
  return unsupported === undefined ? row : `cannot ship in a pack yet: ${unsupported}`;
}

/**
 * Check 1 on a listed `.rerail` rule, from the engine's reading `row` of each of its `documents` (pack-relative), its
 * document first, then its parts: each is one the pack can ship, of the listed `id` ({@link listedReading}). A
 * failure's message starts with the document it is of. `entryMode` is the mode pack.json starts it in, where it names
 * one.
 */
export function rerailListed(id: string, documents: readonly { readonly document: string; readonly row: RrDescription | undefined }[], entryMode: RuleMode | undefined): RerailListed {
  const read: RerailDescription[] = [];
  for (const { document, row } of documents) {
    const reading = listedReading(id, row, entryMode, read[0]);
    if (typeof reading === "string") return { kind: "failed", message: `${document} ${reading}` };
    read.push(reading);
  }
  const [described, ...parts] = read;
  if (described === undefined) return { kind: "failed", message: "lists no document" };
  return { kind: "rerail", described, parts };
}

/**
 * The files under the pack's `directory` that a listed `.rerail` rule includes (the engine's reading of each, `rows`),
 * as pack-relative POSIX paths: a pack's own library file is no rule, and is listed by no rule entry.
 */
export function includedPackFiles(directory: string, rows: Iterable<RrDescription>): ReadonlySet<string> {
  const root = realpathSync(directory);
  const included = new Set<string>();
  for (const row of rows) {
    if (!row.ok) continue;
    for (const file of row.files.slice(1)) {
      const inPack = relative(root, file.path);
      if (!inPack.startsWith("..")) included.add(inPack.split(sep).join("/"));
    }
  }
  return included;
}

/** The upstream tool and rule a pack rule ports (its conformance.json port entry). */
export interface RerailPort {
  readonly tool: string;
  readonly rule: string;
}

/** The JSON suppress keys whose comments a port of each upstream tool honours (`RERAIL_SUPPRESS_KEYS` maps a line's tool to one). */
const PORT_SUPPRESS_KEYS: Readonly<Record<string, readonly string[]>> = {
  ruff: ["noqa"], bandit: ["nosec"], clippy: ["clippy"], phpstan: ["phpstan"], psalm: ["psalm"], phpcs: ["phpcs"], sqlfluff: ["sqlfluff"],
};

/** The keys of the comments a port of `tool` honours: ESLint's family's are ESLint's, Oxlint's and Biome's. */
function portSuppressKeys(tool: string): readonly string[] {
  if (tool === "eslint" || tool === "typescript-eslint" || tool.startsWith("eslint-plugin-")) return ["eslint", "oxlint", "biome"];
  return PORT_SUPPRESS_KEYS[tool] ?? [];
}

/**
 * Check 2's failures for the `suppress` lines of a listed `.rerail` rule: a rule that ports no tool (no port entry in
 * conformance.json, `port` undefined) has no upstream tool whose comments it honours, so it sets none, and a port
 * sets only those of the tool it ports.
 */
function suppressFailures(id: string, described: RerailDescription, port: RerailPort | undefined): string[] {
  const lines = described.violations.flatMap(violation => violation.suppress.map(line => ({ violation: violation.name, tool: line.tool })));
  if (port === undefined) {
    return lines.length === 0 ? [] : [`${id}: a violation sets suppress, and the rule ports no tool: give it a port entry in conformance.json, or drop the suppress lines`];
  }
  const honoured = portSuppressKeys(port.tool);
  return lines
    .filter(line => !honoured.includes(RERAIL_SUPPRESS_KEYS[line.tool] ?? ""))
    .map(line => `${id}: ${line.violation} sets suppress ${line.tool}, whose comments are not ${port.tool}'s; a port honours only the comments of the tool it ports`);
}

/**
 * Check 2 on a listed `.rerail` rule: it sets `suppress` lines only as a port of the tool whose comments they are
 * (`port`, its conformance.json entry), and a rule that ports no tool carries at least one `.test` block. A port is
 * proven by its port entry, against the tool's findings (check 4 and the conformance gate), as a JSON port is. Its
 * examples are asked for with every rule's.
 */
export function rerailProofFailures(id: string, described: RerailDescription, port: RerailPort | undefined): string[] {
  const untested = port === undefined && described.tests === 0;
  return [
    ...suppressFailures(id, described, port),
    ...(untested ? [`${id}: has no .test block; a rule written in .rerail that ports no tool proves itself with at least one`] : []),
  ];
}

/**
 * Whether `path` is in the scope the engine read from one of the rule's `documents`: some include glob (any path when
 * none) and no exclude glob.
 */
function inScope(documents: readonly RerailDescription[], path: string): boolean {
  return documents.some(({ scope: { include, exclude } }) =>
    (include.length === 0 || include.some(glob => matchesGlob(path, glob))) && !exclude.some(glob => matchesGlob(path, glob)));
}

/**
 * The example's repository written to a new folder: its own file and the files `with` names. pack.json's schema
 * already refuses a path that leaves it; one that would is refused here too, and nothing is written outside it.
 *
 * The folder is a Git repository with one empty commit, and the example's files stay untracked, as a session's new
 * files are. A rule that reads `git_rev` (a migration rule asks which migrations have not run yet) is withheld where no
 * repository is readable, so without it such a rule's caught example could never fire.
 */
async function writeCorpus(path: string, example: RerailExample, runner: CommandRunner): Promise<string> {
  const root = mkdtempSync(join(tmpdir(), "rerail-pack-example-"));
  try {
    await initEmptyRepository(root, runner);
    for (const file of [{ path, text: example.text }, ...(example.with ?? [])]) {
      const target = resolve(root, file.path);
      const inside = relative(root, target);
      if (inside === "" || inside.startsWith("..") || isAbsolute(inside)) throw new Error(`${file.path} is not a file inside the example's repository`);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, file.text);
    }
    return root;
  } catch (error) {
    rmSync(root, { recursive: true, force: true });
    throw error;
  }
}

/**
 * `git init` and one empty commit in `root`, the same every time: no user or system config, no hooks, a fixed author
 * and date, and none of the variables (a hook's `GIT_DIR`, …) that would point Git at another repository.
 */
async function initEmptyRepository(root: string, runner: CommandRunner): Promise<void> {
  const date = "2000-01-01T00:00:00Z";
  const env = isolatedGitEnv({
    GIT_AUTHOR_NAME: "rerail",
    GIT_AUTHOR_EMAIL: "rerail@example.invalid",
    GIT_AUTHOR_DATE: date,
    GIT_COMMITTER_NAME: "rerail",
    GIT_COMMITTER_EMAIL: "rerail@example.invalid",
    GIT_COMMITTER_DATE: date,
  });
  const git = (...args: string[]): Promise<string> => runChecked(runner, ["git", "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false", ...args], { cwd: root, env });
  await git("init", "-q", "-b", "main");
  await git("commit", "-q", "--allow-empty", "-m", "example base");
}

/**
 * The codes of the rule's findings on `path` in the example's repository, every document of the rule (`documents`) run
 * over it, or why the run gave none to judge.
 */
async function findingsOn(documents: readonly [RerailDescription, ...RerailDescription[]], path: string, example: RerailExample, runner: CommandRunner): Promise<{ codes: string[] } | { failure: string }> {
  const root = await writeCorpus(path, example, runner);
  try {
    const outcome = await runRerailPolicies({ root, policies: documents.map(document => document.path) });
    if (outcome.status === "failed") return { failure: `the run failed: ${outcome.message}` };
    if (outcome.status === "killed") return { failure: `the run was stopped (${outcome.reason}) after ${outcome.wallMs} ms` };
    if (outcome.failures.length > 0) return { failure: `the run failed: ${outcome.failures.map(failure => failure.message).join("; ")}` };
    return { codes: outcome.findings.filter(finding => finding.policy === documents[0].id && finding.path === path).map(finding => finding.code) };
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

/**
 * Check 3's judgement of one example (`seen`: its path, or a tool call's command) from the codes of the rule's findings
 * there: caught has one of the rule's codes (`codes`), passes none.
 */
function judged(id: string, codes: readonly string[], side: "caught" | "passes", seen: string, found: readonly string[]): string[] {
  if (side === "passes") return found.length > 0 ? [`${id}: the passes example (${seen}) produces ${found.join(", ")}`] : [];
  return found.some(code => codes.includes(code)) ? [] : [`${id}: the caught example (${seen}) produces no ${codes.join("/")} finding`];
}

/** A `.rerail` rule (`documents`: its document, then its parts) whose examples check 3 runs, and the codes it reports. */
interface ExampleRule {
  readonly id: string;
  readonly documents: readonly [RerailDescription, ...RerailDescription[]];
  readonly codes: readonly string[];
}

/** Check 3 on one example of a `.rerail` rule that reads files: in scope, run, and judged on its own file only. */
async function fileExampleFailures({ id, documents, codes }: ExampleRule, side: "caught" | "passes", example: RerailExample, runner: CommandRunner): Promise<string[]> {
  const path = example.path;
  if (path === undefined) return [`${id}: the ${side} example has no path`];
  if (!inScope(documents, path)) return [`${id}: the ${side} example's path ${path} is outside the rule's scope`];
  const found = await findingsOn(documents, path, example, runner);
  return "failure" in found ? [`${id}: the ${side} example (${path}): ${found.failure}`] : judged(id, codes, side, path, found.codes);
}

/**
 * Check 3 on one example of a `.rerail` rule that reads tool calls: its text is the command a coding agent runs, read
 * as a Bash call (as a JSON `tool:*` rule's example is), run as a session's call is (`rerailToolCallFindings`).
 */
async function toolCallExampleFailures({ id, documents, codes }: ExampleRule, side: "caught" | "passes", example: RerailExample): Promise<string[]> {
  if (example.path !== undefined || example.with !== undefined) return [`${id}: the ${side} example has a path or other files; a tool-call rule's example is a command alone`];
  const rule = { id: documents[0].id, mode: "steer" as const, documents: documents.map(({ path }) => ({ path })), files: [], config: null, calls: rerailCallsOf(documents) };
  const outcome = await rerailToolCallFindings([rule], { id: side, tool: "Bash", input: { command: example.text } });
  if (outcome.failures.length > 0) return [`${id}: the ${side} example (${example.text}): ${outcome.failures.join("; ")}`];
  return judged(id, codes, side, example.text, outcome.findings.map(finding => finding.code));
}

/**
 * Check 3 on a `.rerail` rule's example pair, each run through the `.rerail` runner with every document of the rule
 * (`documents`: its document, then its parts): one that reads files on a repository of the example's own file (and the
 * files `with` names), one that reads tool calls at the call the example is. The caught example gives a finding of
 * this rule, on its file or at its call, with one of its codes, and the passes example none. Git, which makes each
 * repository, runs through `runner`.
 */
export async function rerailExamplePairFailures(
  id: string,
  documents: readonly [RerailDescription, ...RerailDescription[]],
  examples: Record<"caught" | "passes", RerailExample>,
  runner: CommandRunner = new ProcessCommandRunner(),
): Promise<string[]> {
  const rule = { id, documents, codes: [...new Set(documents.flatMap(document => document.codes))] };
  const one = (side: "caught" | "passes"): Promise<string[]> =>
    documents[0].scope.toolCalls ? toolCallExampleFailures(rule, side, examples[side]) : fileExampleFailures(rule, side, examples[side], runner);
  return [...await one("caught"), ...await one("passes")];
}

/** Check 3 on a `.rerail` rule file's own `.test` blocks, each run by the engine (`rerail rules test <file>`): every one passes. */
export function rerailTestFailures(id: string, path: string): string[] {
  const results = JSON.parse(loadNativeBinding().CodeRuleDslRuntime.testRr(JSON.stringify([path]), null)) as { test: string; line: number; status: string; failures: string[] }[];
  return results
    .filter(result => result.status !== "pass")
    .map(result => `${id}: its .test ${result.test} (line ${result.line}) fails: ${result.failures.join("; ")}`);
}
