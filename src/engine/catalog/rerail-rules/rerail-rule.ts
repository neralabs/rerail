/**
 * A rule written in `.rerail` (docs/pack-format.md, "Rules written in .rerail"): a pack's, one created by you
 * (`created-rerail-rule.ts`) or a worktree's own (`worktree-pack.ts`). The file is the rule, or the files are, one a
 * language, when a pack's rule is several documents of one `.policy` id (`parts`, decision 0721). The engine reads each
 * with every file it includes and states what it says (`describeRerailRules`): its id and revision, mode, description,
 * language, scope, violation codes, the options its rules read and each violation's `suppress` and `fix` lines, none of
 * which `pack.json` restates. Such a rule runs through the `.rerail` runner (`src/engine/rr/`), never through the JSON
 * engine; a repository's values for a pack rule's options reach the run as `option` facts (decision 0720). One that
 * reads the coding agent's tool calls (`.scope tool_calls`) is a conversation rule, run at each call.
 */
import semver from "semver";
import type { RrDescription } from "../../rr/rr-runner.js";
import { describeRuleFiles } from "../../rr/rr-rule-reads.js";
import type { RuleMode } from "../rule-mode.js";
import { ruleTagsRefusal } from "../rule-schema.js";

/** The extension of a rule document written in `.rerail`. */
export const RERAIL_DOCUMENT_EXTENSION = ".rerail";

/** A file a `.rerail` rule was read from, with the SHA-256 of its bytes as the engine read them. */
export interface RerailRuleFile {
  readonly path: string;
  readonly sha256: string;
}

/**
 * The files a `.rerail` rule reads, as its run selects them (`describeRr`): some `include` glob matches (any file when
 * none; its `.scope dirs` and `include`), no `exclude` glob does (its `exclude` and `tests false`), and it is a file of
 * the rule's language or one a `text` glob matches (`.scope text`, read as text whatever its language).
 */
export interface RerailScope {
  readonly include: readonly string[];
  readonly exclude: readonly string[];
  readonly text: readonly string[];
}

/**
 * The calls a finding of a `.rerail` rule that reads tool calls can be at, in a run given one call (`describeRr`): a
 * call of one of `tools` with one of `inputs` among its string arguments (`tool_input`'s keys: `command`,
 * `options.branch`); null leaves either open. The product starts no run at a call none of a session's rules can be
 * found at (`rr-tool-calls.ts`).
 */
export interface RerailCalls {
  readonly tools: readonly string[] | null;
  readonly inputs: readonly string[] | null;
}

/**
 * One `.violation` of a `.rerail` rule: its name, the code its findings carry, its message template, the linters'
 * comments that silence it, and the fixes it offers.
 */
export interface RerailViolation {
  readonly name: string;
  /** The code its findings carry (`code "B101"`, else its name); null from an engine build before 0.3.1. */
  readonly code: string | null;
  /**
   * Its message template as the file writes it, each placeholder `{column}` (or `{column.line}`, …) where a finding
   * puts in its value; null for a violation with none (`.on … report`) or an engine build that does not say.
   */
  readonly message: string | null;
  /** Each `suppress TOOL "rule", …` line: the tool (`eslint`, `ruff`, `nosec`, …) and its rule names. */
  readonly suppress: readonly { readonly tool: string; readonly rules: readonly string[] }[];
  /** The fix relations its `fix` lines name, in order. */
  readonly fixes: readonly string[];
}

/**
 * One `.test` of a `.rerail` rule, as the engine reads it (`RrTestCase`), with the language of the rule's file it is
 * in: each file is tested apart, so a test's name is its file's alone.
 */
export type RerailTestCase = NonNullable<RerailDescription["cases"]>[number] & { readonly language: string | null };

/** What a `.rerail` rule states one of its options takes (`option_takes(name, pattern, what)`, core.rerail). */
export interface RerailOptionTakes {
  readonly name: string;
  /** A regex a value's JSON text (`10`, `"10"`) must match whole. */
  readonly pattern: string;
  /** Which values those are, in words: "a whole number of at least 1". */
  readonly what: string;
}

/**
 * The JSON rule's `violation.suppress` key each tool a `.rerail` `suppress` line may name stands for: Ruff's and
 * flake8's comments are `# noqa`. Set-up reads a port's linters by these, and check 2 its tool's comments.
 */
export const RERAIL_SUPPRESS_KEYS: Readonly<Record<string, "eslint" | "noqa" | "nosec" | "oxlint" | "biome" | "phpstan" | "psalm" | "phpcs" | "clippy" | "sqlfluff">> = {
  ruff: "noqa", flake8: "noqa", noqa: "noqa", nosec: "nosec", eslint: "eslint", oxlint: "oxlint", biome: "biome",
  phpstan: "phpstan", psalm: "psalm", phpcs: "phpcs", clippy: "clippy", sqlfluff: "sqlfluff",
};

/** One `.rerail` file of a rule, as the engine read it. */
export interface RerailRuleDocument {
  readonly language: string | null;
  /** Optional `.engine "<semver>"` version this document was written for, or null when omitted. */
  readonly engine: string | null;
  /** Non-null warning when `.engine` targets an older Rerail engine than the running build. */
  readonly engineWarning: string | null;
  readonly scope: RerailScope;
  /** Whether the engine reported this document as single-file (`inputFiles`-safe, `describeRr`). */
  readonly fileLocal?: boolean | undefined;
  /** The file's text. */
  readonly source: string;
  /** The absolute path of the file the engine read: in an installed pack, under `created-rules/`, or in a worktree's `.rerail/rules/`. */
  readonly path: string;
  /** The SHA-256 (hex) of the file's bytes as the engine read them. */
  readonly sha256: string;
  /** Every file it includes, directly or not, as the engine resolved it: a pack's own, or core's library. */
  readonly includes: readonly RerailRuleFile[];
}

/** A `.rerail` rule: its first document's file (`rules/<id>.rerail`), and its other documents (`parts`), one rule. */
export interface RerailRule extends RerailRuleDocument {
  /** The `.policy` id every document of it carries, which is also its file name in a pack. */
  readonly id: string;
  readonly revision: number;
  /** The mode its documents' `.mode` names; an effective rule carries the mode its settings give it instead. */
  readonly mode: RuleMode;
  readonly description: string | null;
  /** The tags its documents' `.tags` lines give it, each once, in the order they state them (`RULE_TAGS`). */
  readonly tags: readonly string[];
  /** Whether it reads the coding agent's tool calls (`.scope tool_calls`): a conversation rule, run at each call. */
  readonly toolCalls: boolean;
  /** The calls a finding of it can be at (`RerailCalls`): any of its documents'. Open for a rule that reads files, which is given no call. */
  readonly calls: RerailCalls;
  /** The violation codes its documents' own `.violation`s report, sorted. */
  readonly codes: readonly string[];
  /**
   * The options the rule takes: the names its documents' rules, and those of the files they include, read `option`
   * and `option_item` by, sorted. Nothing declares them; the rule says what an option left unset means.
   */
  readonly options: readonly string[];
  /** Whether it reads an option by a name the engine cannot list (a variable no fact of its own gives): it takes any name. */
  readonly anyOption: boolean;
  /** Of `options`, those it reads only as a list's items (`option_item`): a value that is no list reaches it as nothing. */
  readonly listOptions: readonly string[];
  /** The names of a run's own settings (`inputFiles`, `dialect`, …), which no option takes, as the engine names them. */
  readonly runSettings: readonly string[];
  /**
   * The values its documents state an option takes (`option_takes`, decision 0720 §1): a value of option `name` whose
   * JSON text `pattern` matches whole. A value one of them does not take is refused, as `what` says.
   */
  readonly optionTakes: readonly RerailOptionTakes[];
  /** Its documents' `.violation`s and those of the files they include. */
  readonly violations: readonly RerailViolation[];
  /** Its documents' `.test` blocks, in order: what it catches and lets pass, as its tests show. */
  readonly tests: readonly RerailTestCase[];
  /** Its other documents, as `pack.json` lists them (`parts`): each its own language, all run as this rule. */
  readonly parts: readonly RerailRuleDocument[];
}

/** Every document of `rule`: its first file, then its parts. */
export function rerailRuleDocuments(rule: RerailRule): readonly RerailRuleDocument[] {
  return [rule, ...rule.parts];
}

/** Every file `rule` was read from, each once: each document, then the files it includes. */
export function rerailRuleFiles(rule: RerailRule): readonly RerailRuleFile[] {
  const files = rerailRuleDocuments(rule).flatMap(document => [{ path: document.path, sha256: document.sha256 }, ...document.includes]);
  return [...new Map(files.map(file => [file.path, file])).values()];
}

/** The engine's reading of a `.rerail` file it accepts. */
export type RerailDescription = Extract<RrDescription, { ok: true }>;

/** Reads `.rerail` rule files and states each one's facts, one row per path in the order given. */
export type RerailDescriber = (paths: readonly string[]) => readonly RrDescription[];

/**
 * Every path described by the engine, in a child process that runs nothing (`describeRuleFiles`): waited for in a
 * command, read off the thread in the daemon, where a file not read yet is refused as being read until it is.
 */
export const describeRerailRules: RerailDescriber = paths => (paths.length === 0 ? [] : describeRuleFiles(paths));

/**
 * Why a `.rerail` rule cannot run yet, in a pack or outside one, or undefined: what a finding of it carries or where it
 * reads must be something the product runs. `entryMode` is the mode `pack.json` starts it in, when it names one.
 */
export function unsupportedRerailRule(described: RerailDescription, entryMode: RuleMode | undefined): string | undefined {
  if (described.mode === "block" || entryMode === "block") return "block mode is not supported yet for a .rerail rule; use steer or log";
  return ruleTagsRefusal(described.tags ?? []);
}

/**
 * Why `part`, a document of the rule whose first document is `first`, cannot be part of it, or undefined: a rule's
 * documents are one rule, so each carries its id, revision and mode, and all read files or all read tool calls.
 */
export function rerailPartMismatch(first: RerailDescription, part: RerailDescription): string | undefined {
  if (part.id !== first.id) return `has id ${JSON.stringify(part.id)}; every document of a rule carries the rule's id, ${JSON.stringify(first.id)}`;
  if (part.revision !== first.revision) return `is revision ${part.revision} and the rule's first document ${first.revision}; a rule's documents carry one revision`;
  if (part.mode !== first.mode) return `is on .mode ${part.mode} and the rule's first document on ${first.mode}; a rule's documents carry one mode`;
  if (part.scope.toolCalls !== first.scope.toolCalls) return "reads tool calls where the rule's first document does not, or the other way; a rule's documents all read files or all read tool calls";
  return undefined;
}

/** One document of a rule as the engine read it, with its text. */
export interface ReadRerailDocument {
  readonly described: RerailDescription;
  readonly source: string;
}

/** `described` as one of a rule's documents, from `source`, its text. */
function documentOf({ described, source }: ReadRerailDocument): RerailRuleDocument {
  const { include, exclude, text } = described.scope;
  // The engine lists the rule file first, then every file it included.
  return {
    language: described.language,
    engine: described.engine ?? null,
    engineWarning: described.engineWarning ?? null,
    scope: { include, exclude, text },
    ...(described.fileLocal === true ? { fileLocal: true } : {}),
    source,
    path: described.path,
    sha256: described.files[0]!.sha256,
    includes: described.files.slice(1),
  };
}

/** The highest declared `.engine` version across `all`, or null when none declares one. */
function maxEngineOf(all: readonly RerailDescription[]): string | null {
  let best: string | null = null;
  for (const described of all) {
    const version = described.engine ?? null;
    if (version !== null && (best === null || (semver.valid(version) !== null && semver.valid(best) !== null && semver.gt(version, best)))) {
      best = version;
    }
  }
  return best;
}

/**
 * The rule `documents` state, read by the engine: the first is its file `rules/<id>.rerail`, whose id, revision, mode
 * and description are the rule's; its codes, options and violations are every document's.
 */
export function rerailRuleOf(documents: readonly [ReadRerailDocument, ...ReadRerailDocument[]]): RerailRule {
  const [first, ...parts] = documents;
  const all = documents.map(document => document.described);
  return {
    ...documentOf(first),
    engine: maxEngineOf(all),
    engineWarning: all.map(described => described.engineWarning ?? null).find((w): w is string => w !== null) ?? null,
    id: first.described.id,
    revision: first.described.revision,
    mode: first.described.mode,
    description: first.described.description,
    tags: [...new Set(all.flatMap(described => described.tags ?? []))],
    toolCalls: first.described.scope.toolCalls,
    calls: rerailCallsOf(all),
    codes: [...new Set(all.flatMap(described => described.codes))].sort(),
    options: [...new Set(all.flatMap(described => described.options))].sort(),
    listOptions: listOptionsOf(all),
    anyOption: all.some(described => described.anyOption),
    runSettings: first.described.runSettings,
    // A library its documents include states its facts in each of them: each statement once.
    optionTakes: [...new Map(all.flatMap(described => described.optionTakes).map(takes => [JSON.stringify(takes), takes])).values()],
    violations: all.flatMap(described => described.violations.map(({ name, code, message, suppress, fixes }) => ({
      name, code: code ?? null, message: message ?? null, suppress, fixes,
    }))),
    tests: all.flatMap(described => (described.cases ?? []).map(test => ({ ...test, language: described.language }))),
    parts: parts.map(documentOf),
  };
}

/** The names each of a rule's documents that reads them reads as a list alone; none where a document reads a name the engine cannot list. */
function listOptionsOf(all: readonly RerailDescription[]): string[] {
  if (all.some(described => described.anyOption)) return [];
  const lists = new Set(all.flatMap(described => described.listOptions));
  return [...lists].filter(name => all.every(described => !described.options.includes(name) || described.listOptions.includes(name))).sort();
}

/**
 * The calls a finding of a rule whose documents are `all` can be at: those any document's can (each list the union of
 * theirs, open where one's is). A document the engine states no calls of (one that reads files) leaves both open.
 */
export function rerailCallsOf(all: readonly RerailDescription[]): RerailCalls {
  const calls = all.map(described => described.scope.calls ?? { tools: null, inputs: null });
  return { tools: unionOf(calls.map(call => call.tools)), inputs: unionOf(calls.map(call => call.inputs)) };
}

/** Every name of `lists`, sorted, each once; null where one of them is. */
function unionOf(lists: readonly (readonly string[] | null)[]): string[] | null {
  return lists.includes(null) ? null : [...new Set(lists.flatMap(list => list ?? []))].sort();
}
