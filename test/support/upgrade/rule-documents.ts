/**
 * `.rerail` rule documents for the upgrade path's property tests, drawn from the grammar the rules of a repository
 * pack are written in: `.policy`, `.description`, `.language`, `.mode`, `.scope include/exclude`, `.violation`, Datalog
 * clauses over the syntax tree, and `.test` blocks whose `.fixture`s come `from "../cases/…"`. A drawn document is
 * valid for 0.2.x and 0.3.x engines alike; {@link mutatedRuleDocument} breaks one in the ways hand edits and other
 * tools do. The content is invented: what a rule checks is a node kind or a name, never a real repository's convention.
 */
import type { Random } from "./random.js";

/** What a drawn rule finds, so a test can write code it finds and code it passes. */
export interface DrawnRule {
  readonly id: string;
  readonly language: "typescript" | "javascript" | "python";
  readonly mode: "steer" | "log" | "block";
  readonly include: readonly string[];
  readonly exclude: readonly string[];
  readonly violation: string;
  /** Source text in `language` the rule reports once, on its first line. */
  readonly caught: string;
  /** Source text in `language` the rule passes. */
  readonly passes: string;
  /** The document, `\n` line endings. */
  readonly text: string;
  /** The cases its `.test` blocks read, by path relative to the pack folder (`cases/<id>/<case>/<file>`). */
  readonly cases: Readonly<Record<string, string>>;
}

/** A node kind a rule reports, code holding one, code without, and the file name both go in. */
interface Check {
  readonly kind: string;
  readonly caught: string;
  readonly passes: string;
  readonly file: string;
}

/** What a rule can check, per language. */
const CHECKS: Readonly<Record<"typescript" | "javascript" | "python", readonly Check[]>> = {
  typescript: [
    { kind: "ternary_expression", caught: "export const a = b ? 1 : 2;\n", passes: "export const a = 1;\n", file: "a.ts" },
    { kind: "debugger_statement", caught: "debugger;\nexport const a = 1;\n", passes: "export const a = 1;\n", file: "a.ts" },
    { kind: "with_statement", caught: "with (a) { b(); }\n", passes: "a.b();\n", file: "a.js" },
    { kind: "interface_declaration", caught: "export interface A { b: number }\n", passes: "export type A = { b: number };\n", file: "a.ts" },
  ],
  javascript: [
    { kind: "ternary_expression", caught: "export const a = b ? 1 : 2;\n", passes: "export const a = 1;\n", file: "a.js" },
    { kind: "debugger_statement", caught: "debugger;\n", passes: "const a = 1;\n", file: "a.js" },
  ],
  python: [
    { kind: "lambda", caught: "f = lambda x: x\n", passes: "def f(x):\n    return x\n", file: "a.py" },
    { kind: "global_statement", caught: "global a\n", passes: "a = 1\n", file: "a.py" },
  ],
};

const EXTENSIONS = { typescript: ["**/*.ts", "**/*.tsx"], javascript: ["**/*.js"], python: ["**/*.py"] } as const;

/** Words rule ids are made of. */
const WORDS = ["keep", "no", "plain", "small", "early", "named", "flat", "local", "typed", "clear", "one", "short"];

/** A rule id: lowercase words and dashes, now and then with digits, a dot or an underscore, as hand-made ids have. */
export function ruleId(random: Random, prefix: string): string {
  const words = Array.from({ length: random.int(2, 4) }, () => random.pick(WORDS));
  const tail = random.chance(0.1) ? random.pick(["2", "v2", "x.y", "a_b"]) : undefined;
  return [prefix, ...words, ...(tail === undefined ? [] : [tail])].join("-");
}

/** A Datalog identifier for a violation: CamelCase, from the id. */
function violationName(id: string): string {
  return id.split(/[^a-z0-9]+/u).filter(Boolean).map(part => part[0]!.toUpperCase() + part.slice(1)).join("").replace(/^[0-9]/u, "R$&");
}

/** A valid rule document with `id`, in a pack folder whose cases live in `cases/<id>/`. */
export function drawnRule(random: Random, id: string): DrawnRule {
  const language = random.pick(["typescript", "typescript", "javascript", "python"] as const);
  const check = random.pick(CHECKS[language]);
  const mode = random.pick(["steer", "steer", "log", "block"] as const);
  const include = random.chance(0.6) ? [random.pick(EXTENSIONS[language])] : [`src/${random.pick(EXTENSIONS[language])}`, ...(random.chance(0.5) ? [`lib/${random.pick(EXTENSIONS[language])}`] : [])];
  const exclude = random.subset(["**/*.test.*", "**/generated/**", "**/node_modules/**"], 0.4);
  const violation = violationName(id);
  // The caught fixture must match its own scope, including .tsx versus .ts; otherwise a syntactically valid drawn
  // rule has an impossible positive inline test.
  const scopedName = check.file.replace(/\.[^.]+$/u, `.${include[0]!.split(".").at(-1)!}`);
  const file = include[0]!.startsWith("src/") ? `src/${scopedName}` : include[0]!.startsWith("lib/") ? `lib/${scopedName}` : scopedName;
  const quoted = (items: readonly string[]): string => items.map(item => JSON.stringify(item)).join(", ");
  const cases: Record<string, string> = {
    [`cases/${id}/caught_one/${file}`]: check.caught,
    [`cases/${id}/passes_one/${file}`]: check.passes,
  };
  const lines = [
    `.policy ${JSON.stringify(id)} revision ${random.int(1, 3)}`,
    `.description ${JSON.stringify(`Keep ${check.kind.replaceAll("_", " ")} out of the code.`)}`,
    `.language ${language}`,
    `.mode ${mode}`,
    `.scope include ${quoted(include)}`,
    ...(exclude.length === 0 ? [] : [`.scope exclude ${quoted(exclude)}`]),
    `.violation ${violation}(at: node) "Leave the ${check.kind.replaceAll("_", " ")} out."`,
    "",
    `${violation}(n) :- kind(n, ${JSON.stringify(check.kind)}).`,
    "",
    ".test caught",
    `    .fixture ${JSON.stringify(file)} from ${JSON.stringify(`../cases/${id}/caught_one/${file}`)}`,
    `    .expect ${violation} at ${JSON.stringify(file)}:1`,
    ".end",
    "",
    ".test passes",
    `    .fixture ${JSON.stringify(file)} from ${JSON.stringify(`../cases/${id}/passes_one/${file}`)}`,
    ".end",
    "",
  ];
  return { id, language, mode, include, exclude, violation, caught: check.caught, passes: check.passes, text: lines.join("\n"), cases };
}

/** How {@link mutatedRuleDocument} broke a document, so a property can say what it expected of it. */
export type RuleMutation =
  | "crlf"
  | "bom"
  | "trailing-space"
  | "tabs"
  | "engine-current"
  | "engine-future"
  | "engine-old"
  | "no-end"
  | "duplicate-policy"
  | "unknown-directive"
  | "truncated"
  | "id-changed"
  | "no-newline-at-end"
  | "nul";

/** The mutations that keep a document valid for the release that reads them. */
export const HARMLESS_MUTATIONS: readonly RuleMutation[] = ["crlf", "trailing-space", "no-newline-at-end"];

/** `rule.text` with one mutation, and which. */
export function mutatedRuleDocument(random: Random, rule: DrawnRule): { text: string; mutation: RuleMutation } {
  const mutation = random.pick<RuleMutation>([
    "crlf", "bom", "trailing-space", "tabs", "engine-current", "engine-future", "engine-old", "no-end", "duplicate-policy",
    "unknown-directive", "truncated", "id-changed", "no-newline-at-end", "nul",
  ]);
  const lines = rule.text.split("\n");
  const afterPolicy = (line: string): string => [lines[0], line, ...lines.slice(1)].join("\n");
  const text = {
    crlf: () => rule.text.replaceAll("\n", "\r\n"),
    bom: () => `\uFEFF${rule.text}`,
    "trailing-space": () => lines.map(line => (line === "" ? line : `${line}  `)).join("\n"),
    tabs: () => rule.text.replaceAll("    ", "\t"),
    "engine-current": () => afterPolicy('.engine "0.3.0"'),
    "engine-future": () => afterPolicy('.engine "9.0.0"'),
    "engine-old": () => afterPolicy('.engine "0.2.1"'),
    "no-end": () => lines.filter(line => line !== ".end").join("\n"),
    "duplicate-policy": () => afterPolicy(lines[0]!),
    "unknown-directive": () => afterPolicy(".owner \"team\""),
    truncated: () => rule.text.slice(0, random.int(1, rule.text.length - 1)),
    "id-changed": () => rule.text.replace(`.policy ${JSON.stringify(rule.id)}`, `.policy ${JSON.stringify(`${rule.id}-renamed`)}`),
    "no-newline-at-end": () => rule.text.replace(/\n+$/u, ""),
    nul: () => afterPolicy("\u0000"),
  }[mutation]();
  return { text, mutation };
}
