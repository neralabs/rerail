import type { DirectoryAnalysisRegistration } from "../native/analysis-scope.js";
import { constants, type Dirent, type Stats } from "node:fs";
import { openNoFollow } from "../no-follow.js";
import { lstat, mkdtemp, opendir, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, posix, relative, resolve, sep } from "node:path";
import { setImmediate as yieldToHost, setTimeout as pause } from "node:timers/promises";
import { afterReportedTie, editViolations, hasSurvivingGeneratedLines, type ReportBase } from "./edit-findings/generated-lines.js";
import { deliverSteer, steerDropped, steerSourceOf, type SteerTarget } from "./edit-findings/steer-publication.js";
import { type Gathered, type KeptBase, measuredBase, OwedEdits } from "../rr/rr-edit-runs.js";
import { CheckoutRerailRuns, type StreamedAuditResults } from "../rr/rr-checkout-runs.js";
import { z } from "zod";
import {
  encodeCodeRuleWorkspaceRequest,
  isWorkspaceBusy,
  loadNativeBinding,
  RESULT_PAGE_BYTES,
  type NativeCodeRuleDslWorkspace,
  type NativeGitAccess,
  type NativeGitIgnoreMatch,
  type NativeGitIgnoreMatcher,
  type NativeAnalysisScopeRun,
  type NativeGitRevisionSource,
  type NativePackageFacts,
  type NativePackageFactsReader,
  type NativeRepositoryIndexOptions,
} from "../native/native.js";
import type { GitIgnoreLook } from "../native/git-ignore-answers.js";
import type { CodeRuleDslCatalog, CompiledCodeRuleDslEntry } from "./code-rule-dsl-catalog.js";
import {
  type CodeRuleEdit,
  type CodeRuleEditBatch,
  type CodeRuleAuditor,
  type CodeRuleViolation,
  type CodeRuleResponse,
  type AuditSettings,
  type CodeRuleSourceLanguage,
  type RuleSteerDelivery,
  type RepositoryAuditHooks,
  type AuditorCloseOptions,
  type SteerSourceOf,
} from "./code-rule.js";
import { quarantinedRulesNote, type SteerShell, type SteerTrigger } from "./rerail-steer.js";
import {
  AUDIT_BLIND_REASONS,
  AUDIT_FAILURE_CODES,
  AUDIT_COVERAGE_STATUSES,
  BINARY_SOURCE_MESSAGE,
  isCoverageGap,
  isFileWorkStopped,
  isOutOfWork,
  isSourceGap,
  type ClauseCoverage,
  type AuditFailure,
  type AuditRecorder,
  type AuditMode,
  type AuditAttributed,
  type AuditOrigin,
  type AuditOwner,
  type AuditResult,
  type AuditRuleProvenance,
  type AuditScope,
} from "../audit/audit.js";
import { defaultRerailDatabasePath } from "../storage/database.js";
import { SqliteAuditStore } from "../audit/audit-store.js";
import { DEFAULT_AUDIT_SETTINGS } from "../audit/audit-control-schema.js";
import { RULE_MODES, steers } from "../catalog/rule-mode.js";
import { compareDeterministicStrings } from "../stable-json.js";
import { removeScratch } from "../file-replace.js";
import { GIT_OPEN_AGAIN_MS, gitReadTimedOut, nativeGitAccess } from "../native/git-access.js";
import { assertContentStoreOwner, ownedContentStorePath } from "../native/main-instance.js";
import { physicalPath, withinCheckout } from "../catalog/checkout-control.js";
import { SOURCE_LANGUAGES, SOURCE_NAMES, sourceLanguageOfPath, UNLISTED_TEXT_LANGUAGE } from "./code-rule-languages.js";
import { binaryPrefix } from "./binary-prefix.js";
import { EngineCallTimeout, withinEngineDeadline } from "../native/engine-call-deadline.js";
import { IGNORED_DIRECTORIES } from "./ignored-directories.js";
import { SENSITIVE_FILE_NAMES, SENSITIVE_FOLDER_NAMES, sensitiveByName } from "../path-boundary.js";

export { SOURCE_LANGUAGES };


/** The largest source file the repository walk reads. */
export const MAX_SOURCE_BYTES = 32_000_000;
/** The most bytes of edit text the enforcer keeps in memory for its checks; an edit past it is kept in a spool file. */
export const MAX_PENDING_BYTES = 8 * 1024 * 1024;
const AUDIT_BATCH_FILES = 32;
const AUDIT_CHUNK_BYTES = 1024 * 1024;
const AUDIT_MAX_DURATION_MS = 5 * 60_000;
/** The most source files the repository walk reads. */
export const AUDIT_MAX_FILES = 100_000;
const AUDIT_MAX_FAILURES = 20;
/** The most source bytes the repository walk reads in total. */
export const AUDIT_MAX_SOURCE_BYTES = 512 * 1024 * 1024;
/**
 * A repository index honours the walk's bounds, ignored directories and source languages, and skips an unlisted file
 * named like a secret as `workspaceLanguage` does; the lane adds Git's ignores.
 */
const REPOSITORY_INDEX_OPTIONS: Omit<NativeRepositoryIndexOptions, "nestedCheckouts" | "followGitignore"> = {
  maxFiles: AUDIT_MAX_FILES,
  maxSourceBytes: AUDIT_MAX_SOURCE_BYTES,
  maxFileBytes: MAX_SOURCE_BYTES,
  ignoredDirectories: [...IGNORED_DIRECTORIES],
  sourceLanguages: Object.fromEntries(SOURCE_LANGUAGES),
  sourceNames: Object.fromEntries(SOURCE_NAMES),
};
const sourceSpanSchema = z.strictObject({
  startByte: z.number().int().nonnegative(),
  endByte: z.number().int().nonnegative(),
  startLine: z.number().int().nonnegative(),
  startColumn: z.number().int().nonnegative(),
  endLine: z.number().int().nonnegative(),
  endColumn: z.number().int().nonnegative(),
});
const violationSchema = z.strictObject({
  id: z.string().min(1),
  ruleId: z.string().min(1),
  clauseId: z.string().min(1),
  code: z.string().min(1),
  mode: z.enum(RULE_MODES),
  message: z.string(),
  path: z.string().optional(),
  span: sourceSpanSchema.optional(),
  captures: z.record(z.string(), z.array(sourceSpanSchema)),
  variables: z.record(z.string(), z.union([z.boolean(), z.number(), z.string()])),
  fix: z.strictObject({ span: sourceSpanSchema, text: z.string() }).optional(),
});
const failureSchema = z.strictObject({
  ruleId: z.string().exactOptional(),
  clauseId: z.string().min(1),
  code: z.enum(AUDIT_FAILURE_CODES),
  message: z.string(),
  path: z.string().optional(),
  stage: z.enum(["read", "parse", "evaluate", "scan", "scope", "persistence"]).optional(),
});
const coverageSchema: z.ZodType<ClauseCoverage> = z.strictObject({
  clauseId: z.string().min(1),
  ruleId: z.string().exactOptional(),
  status: z.enum(AUDIT_COVERAGE_STATUSES),
  reasons: z.array(z.strictObject({
    code: failureSchema.shape.code,
    count: z.number().int().positive(),
    paths: z.array(z.string()),
  })),
});
// The enforcer reports violations and failures; it validates the native per-clause coverage and does not keep it, since
// a delta result's coverage covers its replaced paths only.
const evaluationSchema = z
  .strictObject({
    status: z.enum(["completed", "failed"]),
    violations: z.array(violationSchema),
    failures: z.array(failureSchema),
    coverage: z.array(coverageSchema),
    metrics: z.strictObject({
      files: z.number().int().nonnegative(),
      visitedNodes: z.number().int().nonnegative(),
      witnesses: z.number().int().nonnegative(),
    }),
  })
  .transform(({ coverage: _coverage, ...evaluation }) => evaluation);
/** A file no clause read (native `blind_file`): every clause on it failed for its work budget or its syntax. */
const blindFileSchema = z.strictObject({
  path: z.string(),
  reason: z.enum(AUDIT_BLIND_REASONS),
  clauses: z.number().int().positive(),
  message: z.string(),
  /** The clauses (`[ruleId, clauseId]`) whose failures on the file this row stands for. */
  folded: z.array(z.tuple([z.string(), z.string()])),
});
const resultPageSchema = z.strictObject({
  revision: z.number().int().nonnegative(),
  cursor: z.number().int().nonnegative(),
  done: z.boolean(),
  violations: z.array(violationSchema.extend({ fingerprint: z.string().optional() })),
  failures: z.array(failureSchema),
  coverage: z.array(coverageSchema),
  blindFiles: z.array(blindFileSchema).default([]),
  bytes: z.number().int().nonnegative(),
});
const workspaceResultSchema = z.strictObject({
  revision: z.number().int().nonnegative(),
  replacedPaths: z.array(z.string()).nullable().optional(),
  blindFiles: z.array(blindFileSchema).default([]),
  evaluation: evaluationSchema,
});
const repositoryIndexChunkSchema = z.strictObject({
  revision: z.number().int().nonnegative(),
  done: z.boolean(),
  overBudget: z.boolean(),
  evaluation: evaluationSchema.nullable(),
  failures: z.array(z.strictObject({
    path: z.string(),
    code: z.enum(["budget-exceeded", "source-incomplete"]),
    message: z.string(),
  })),
  discoveredFiles: z.number().int().nonnegative(),
  restoredFiles: z.number().int().nonnegative(),
  readFiles: z.number().int().nonnegative(),
  readBytes: z.number().int().nonnegative(),
  reusableDirectories: z.number().int().nonnegative(),
  /** Folders the walk skipped because each is a checkout of its own, relative to the workspace root. */
  nestedCheckouts: z.array(z.string()),
});
const storedEditSchema = z.object({
  path: z.string(),
  language: z.enum([...new Set([...SOURCE_LANGUAGES.values(), ...SOURCE_NAMES.values(), UNLISTED_TEXT_LANGUAGE])] as [CodeRuleSourceLanguage, ...CodeRuleSourceLanguage[]]),
  generatedText: z.string().optional(),
  previousText: z.string().optional(),
  previousReadError: z.string().optional(),
  deleted: z.boolean().optional(),
  readError: z.string().optional(),
});
type Evaluation = z.infer<typeof evaluationSchema>;
type WorkspaceResult = z.infer<typeof workspaceResultSchema>;
type WorkspaceFile = { language: CodeRuleSourceLanguage; path: string; source: string } & SourceFileFacts;
/**
 * What `#applyRequest` sends the engine: the files to apply and the paths removed. `carryReplaced`, with `deferGlobal`,
 * has the next request that does not defer answer for this one's paths too (`#applyRequest`).
 */
type ApplyRequest = { files: WorkspaceFile[]; removed: string[]; deferGlobal?: boolean; quiet?: boolean; carryReplaced?: boolean };
type EditEnd =
  | { kind: "checked" | "overtaken"; status: "completed" | "failed"; violations: CodeRuleViolation[]; failures: AuditFailure[] }
  | { kind: "error" | "timeout" | "unreadable"; problem: AuditFailure }
  | { kind: "superseded" | "interrupted" };
type StoredEdit = {
  edit?: CodeRuleEdit;
  spool?: string;
  /** A retry checks the current text but reports only unchanged lines of this earlier write. */
  projected?: Pick<Gathered, "edit" | "base">;
  /** The edit's language, kept beside a spooled edit so its facts can be compared without reading it back. */
  language: CodeRuleSourceLanguage;
  bytes: number;
  references: number;
  /** All native edit calls have the same deadline. A new write gets its own attempt and retry. */
  timedOut?: boolean;
  revision: number;
  scope: AuditScope;
  mode: AuditMode;
  /** Who the change the edit's audit checks is attributed to (`CodeRuleEditBatch.attribution`). */
  attributed: AuditAttributed;
  auditId: string | undefined;
};

/** A log audit measures its own change. Only a write that can steer carries unreported lines forward. */
function keepsReportBase(edit: StoredEdit): boolean {
  return edit.scope === "ai-output" && edit.mode === "steer";
}

/**
 * The edits an evaluator has yet to check, one per path, in the order they came. `next` gives first the oldest that may
 * steer the session (a mode other than `log`): a walk of the other worktrees queues what it found in `log` mode, which
 * steers no session (`CodeRuleBridge`), and behind a batch of those a tool call's own edit came to its result's wait
 * late.
 */
class PendingEdits extends Map<string, StoredEdit> {
  /** The paths whose queued edit may steer, in the order they came. */
  readonly #steering = new Set<string>();

  override set(path: string, stored: StoredEdit): this {
    super.set(path, stored);
    if (stored.mode === "log") this.#steering.delete(path);
    else this.#steering.add(path);
    return this;
  }

  override delete(path: string): boolean {
    this.#steering.delete(path);
    return super.delete(path);
  }

  override clear(): void {
    this.#steering.clear();
    super.clear();
  }

  /** The oldest edit that may steer the session, and failing one the oldest. */
  next(): [string, StoredEdit] | undefined {
    const steering = this.#steering.values().next().value;
    if (steering !== undefined) return [steering, this.get(steering)!];
    return this.entries().next().value;
  }

  /** The edits queued ahead of `path`, oldest first. */
  ahead(path: string): [string, StoredEdit][] {
    const earlier: [string, StoredEdit][] = [];
    for (const entry of this) {
      if (entry[0] === path) break;
      earlier.push(entry);
    }
    return earlier;
  }

  /** Whether an edit that may steer the session is queued. */
  steers(): boolean {
    return this.#steering.size > 0;
  }

  /** The revisions of the edits queued. */
  revisions(): Set<number> {
    return new Set([...this.values()].map(stored => stored.revision));
  }
}
/**
 * A source's preimage whose lines no steer carried (`#unreported`): an edit a later one superseded or left unreported,
 * or one whose steer was skipped or discarded before queueing.
 */
type UnpublishedBase = KeptBase & { readonly published: false; readonly revision?: undefined; ifDelivered?: undefined };
/**
 * A source's preimage whose findings went out as a steer at `revision`, which a later revision may drop before delivery.
 * Where it is delivered, an earlier write before a tie or a later failed edit can still need reporting (`ifDelivered`).
 */
type PublishedBase = KeptBase & { readonly published: true; readonly revision: number; ifDelivered?: KeptBase };
/** What `#repackagedSources` reads an edit's rechecked sources with. */
type RecheckContext = { packages: ReadonlyMap<string, string>; cache: SourceFactsCache; serverGraph: boolean; overlay: SourceOverlay | undefined };
/** One apply of several edits (`#applyTogether`): its evaluation, and the sources each edit repackaged. */
type AppliedTogether = {
  evaluation: Evaluation;
  repackaged: ReadonlyMap<string, CodeRuleEdit[]>;
};
type PreparedWorkspace = {
  /** Package facts sent to this workspace, including during replay. */
  packages: Map<string, string>;
  workspace: NativeCodeRuleDslWorkspace;
  version: string;
  provenance: readonly AuditRuleProvenance[];
  /** The snapshot's compiled rules, whose titles a steer from this workspace names its rules by (`#steerSourceOf`). */
  codeRules: readonly CompiledCodeRuleDslEntry[];
  /** The storage attach, settled before the workspace's first apply; true when a Git store attached (repository audits then index natively). */
  storage: Promise<boolean>;
  /** Whether a rule's finding in one file can depend on another file (`CompiledCodeRuleDslEntry.crossFile`). */
  crossFile: boolean;
};
/** The nested checkouts a walk skips (judged by their own rules), and the ones it reached. */
type NestedCheckoutWalk = { readonly pruned: ReadonlySet<string>; readonly reached: string[] };
/** What a `#runScopeAudit` audits and how, and who asked for it. */
type ScopeAuditRequest = {
  readonly scope: "repository" | "touched-files";
  readonly mode: AuditMode;
  readonly paths: string[];
  readonly generatedEdit: boolean;
  /** Receives the nested checkouts the walk reached and skipped. */
  readonly reached: string[];
  readonly origin: AuditOrigin;
  /** Who the change the audit checks is attributed to (`CodeRuleEditBatch.attribution`); none when absent. */
  readonly attributed?: AuditAttributed;
};
/** One `#runScopeAudit`: what it audits and how, and what it has gathered so far. */
type ScopeAuditRun = Omit<ScopeAuditRequest, "reached"> & {
  readonly revision: number;
  readonly startedAt: number;
  readonly failures: AuditFailure[];
  readonly nested: NestedCheckoutWalk;
  auditId?: string | undefined;
};

/** The audit ids an audit that may not have started returns. */
const startedAudits = (auditId: string | undefined): readonly string[] => (auditId === undefined ? [] : [auditId]);
/** One audit walk's budget and what it has read; `facts` holds each directory's nearest `package.json` and server graphs. */
type ScopeAuditState = {
  bytes: number;
  deadline: number;
  files: number;
  stopped: boolean;
  nested: NestedCheckoutWalk;
  facts: SourceFactsCache;
};
type ScopeAuditCompletion = {
  workspace: NativeCodeRuleDslWorkspace;
  auditId: string | undefined;
  revision: number;
  scope: "repository" | "touched-files";
  mode: AuditMode;
  sourcePaths: readonly string[];
  failures: readonly AuditFailure[];
  stopped: boolean;
  generatedEdit: boolean;
  /** The native repository index produced the results; a complete one is recorded for reuse. */
  indexed: boolean;
};
type ScopeAuditSources = { sourcePaths: string[]; stopped: boolean; files: number };
/** What a finished scope audit reports to the daemon log. */
type ScopeAuditSummary = { resultPagesMilliseconds: number; violations: number; failures: number; status: AuditResult["status"] };
/** A repository audit's run of this checkout, and the checkouts nested in it that it left to their own rules. */
export interface RepositoryAuditReport {
  readonly auditId: string | undefined;
  readonly nestedCheckouts: readonly string[];
}

/** The label of a listed file (`sourceLanguageOfPath`); undefined for an unlisted one, which only text-reading rules read. */
export function languageFor(path: string): CodeRuleSourceLanguage | undefined {
  return sourceLanguageOfPath(path);
}

/**
 * The label `workspace` reads `path` with: a listed file's own where some code rule's scope holds it, an unlisted
 * file's `UNLISTED_TEXT_LANGUAGE` where a code rule that reads text has it in scope; undefined where no rule reads it.
 * An unlisted file named like a secret (`sensitiveByName`) is no source at all, read by no rule, as if binary.
 */
function workspaceLanguage(workspace: NativeCodeRuleDslWorkspace, path: string): CodeRuleSourceLanguage | undefined {
  const language = languageFor(path);
  if (language !== undefined) return workspace.acceptsPath(path) ? language : undefined;
  return workspace.acceptsTextPath(path) && !sensitiveByName(path) ? UNLISTED_TEXT_LANGUAGE : undefined;
}

/**
 * A file's module as the engine derives it for every ingestion path: for Python, Ruff's module path
 * (`detect_package_root`), dotted, a list when a name keeps a dot (`["json.d", "__init__"]`), or undefined outside a
 * package; undefined for a family without modules. Native repository indexing derives the same value itself, so
 * buffer, inline and repository requests agree.
 */
export function modulePath(label: CodeRuleSourceLanguage, absolute: string): string | string[] | undefined {
  return loadNativeBinding().modulePath(label, absolute) ?? undefined;
}

/** What the engine reads of a source file besides its text: its `module`, and its nearest `package.json` (`package`). */
export type SourceFileFacts = { module?: string | string[]; package?: NativePackageFacts };

/**
 * One walk's manifest reads: whether each folder lies within the root (`folderWithinRoot`), the native reader that reads
 * each manifest and its folder's ignore files once (opened on first use, for the walk's one root), and the server graphs
 * of the packages, by folder (each requested once, so concurrent readers share one walk; `null` for a package with no
 * graph).
 */
export type SourceFactsCache = {
  folders: Map<string, boolean>;
  reader?: NativePackageFactsReader;
  serverGraphs: Map<string, Promise<ReadonlySet<string> | null>>;
};

export function sourceFactsCache(): SourceFactsCache {
  return { folders: new Map(), serverGraphs: new Map() };
}

/** A source whose text the host holds rather than disk: the edit being applied, or a draft's sample (no text: deleted). */
export type SourceOverlay = { path: string; source?: string | undefined };

/**
 * The facts every ingestion path sends with the file at `path` below `root`: its module (`modulePath`), and its nearest
 * `package.json`, never above `root` (none without one, or where the file's folder resolves outside `root`), whose
 * `type` decides an ECMA file's module system and which `file.package` and `file.jsxRuntime` conditions read, with
 * whether npm publishes the file (`published`, from the manifest's `files` and `main` and its folder's `.npmignore` or
 * `.gitignore` on disk); the engine sends none for a family that reads no manifest. With `serverGraph` (a code rule
 * reads `file.package.serverGraph`), a file whose manifest names `next` also carries whether it is in its Next app's
 * server module graph, walked on disk off the JS thread once per package and cache, `overlay`'s text standing in for
 * its file's; a package with no graph (an entry unreadable, or past the walk's bounds) gives its files no
 * `serverGraph`, so neither value holds. The engine derives all of them; native repository indexing derives the same
 * values itself. `cache` keeps one walk's manifests and graphs, so one cache serves one root and one overlay. The facts
 * depend on the path, the files on disk and `overlay` only, never on the file's own text.
 */
export async function sourceFileFacts(
  root: string,
  path: string,
  language: CodeRuleSourceLanguage,
  cache?: SourceFactsCache,
  serverGraph = false,
  overlay?: SourceOverlay,
): Promise<SourceFileFacts> {
  const binding = loadNativeBinding();
  const absolute = resolve(root, path);
  const module = modulePath(language, absolute);
  let facts: NativePackageFacts | null = null;
  if (binding.readsPackageManifests(language)) {
    const folder = posix.dirname(path);
    let within = cache?.folders.get(folder);
    if (within === undefined) {
      within = folderWithinRoot(root, path);
      cache?.folders.set(folder, within);
    }
    if (within)
      facts =
        cache === undefined
          ? binding.packageFacts(language, absolute, root)
          : (cache.reader ??= new binding.PackageFactsReader(root)).facts(language, absolute);
  }
  if (facts !== null && serverGraph && facts.dependencies.includes("next")) {
    let members = cache?.serverGraphs.get(facts.folder);
    if (members === undefined) {
      members = binding
        .serverGraphAsync(root, facts.folder, overlay?.path, overlay?.source)
        .then(paths => (paths === null ? null : new Set(paths)));
      cache?.serverGraphs.set(facts.folder, members);
    }
    const graph = await members;
    const relative = facts.folder === "" ? path : path.slice(facts.folder.length + 1);
    if (graph !== null) facts = { ...facts, serverGraph: graph.has(relative) };
  }
  return { ...(module === undefined ? {} : { module }), ...(facts === null ? {} : { package: facts }) };
}

/**
 * Whether the folder holding `path` (below `root`), as its deepest existing ancestor resolves through symlinks, lies
 * within `root`'s real path: a file reached through a symlinked folder that leads out of the checkout reads no
 * manifest, project configuration or server graph there.
 */
function folderWithinRoot(root: string, path: string): boolean {
  try {
    return withinCheckout(physicalPath(root), physicalPath(dirname(resolve(root, path))));
  } catch {
    return false;
  }
}

/** The folder a `package.json` path holds the manifest of (`""` for the root one); undefined for any other path. */
function manifestDirectory(path: string): string | undefined {
  if (path === "package.json") return "";
  return path.endsWith("/package.json") ? path.slice(0, -"/package.json".length) : undefined;
}

/**
 * The folder whose package a `.npmignore` or `.gitignore` path decides the publication of (`""` at the root), as the
 * engine names them (`ignore_file_directory`, case-sensitive); undefined for any other path.
 */
function ignoreFileDirectory(path: string): string | undefined {
  const name = posix.basename(path);
  if (name !== ".npmignore" && name !== ".gitignore") return undefined;
  return path === name ? "" : path.slice(0, -name.length - 1);
}

/**
 * Whether `path` names a TypeScript or JavaScript project configuration: a `.json` file whose name starts with
 * `tsconfig` or `jsconfig`, the files the engine reads for `jsxImportSource` and import aliases (`is_module_config`).
 */
function isModuleConfig(path: string): boolean {
  return /^(?:ts|js)config[^/]*\.json$/.test(posix.basename(path));
}
/** Whether `path` lies in a folder named `app`, which a Next package's server module graph reads the presence of. */
function inAppFolder(path: string): boolean {
  return /(?:^|\/)app\//.test(path);
}

function emptyEvaluation(): Evaluation {
  return {
    status: "completed",
    violations: [],
    failures: [],
    metrics: { files: 0, visitedNodes: 0, witnesses: 0 },
  };
}

/** `applied`, after `previous`'s violations and failures on paths outside `replaced` (and on no path). */
function withReplacedPaths(previous: Evaluation, applied: Evaluation, replaced: ReadonlySet<string>): Evaluation {
  return {
    ...applied,
    violations: [
      ...previous.violations.filter((violation) => violation.path === undefined || !replaced.has(violation.path)),
      ...applied.violations,
    ],
    failures: [
      ...previous.failures.filter((failure) => failure.path === undefined || !replaced.has(failure.path)),
      ...applied.failures,
    ],
  };
}
/**
 * `files` in the order they came, cut after `AUDIT_BATCH_FILES` files or once a request holds `AUDIT_CHUNK_BYTES` (so a
 * request holds under 1 MiB and one more file), as an audit's walk cuts its batches; one empty request where there is
 * no file.
 */
function boundedChunks(files: readonly WorkspaceFile[]): WorkspaceFile[][] {
  const chunks: WorkspaceFile[][] = [[]];
  let bytes = 0;
  for (const file of files) {
    if (chunks.at(-1)!.length >= AUDIT_BATCH_FILES || bytes >= AUDIT_CHUNK_BYTES) {
      chunks.push([]);
      bytes = 0;
    }
    chunks.at(-1)!.push(file);
    bytes += Buffer.byteLength(file.source);
  }
  return chunks;
}
function failure(
  clauseId: string,
  code: AuditFailure["code"],
  message: string,
  path?: string,
  stage?: AuditFailure["stage"],
): AuditFailure {
  const cacheErrorPrefix = "WORKSPACE_STORE_UNAVAILABLE\n";
  if (message.startsWith(cacheErrorPrefix)) {
    return { clauseId, code: "cache-unavailable", message: message.slice(cacheErrorPrefix.length), stage: "scan" };
  }
  return { clauseId: clauseId, code, message, ...(path === undefined ? {} : { path }), ...(stage === undefined ? {} : { stage }) };
}
function auditBudgetFailure(message: string): AuditFailure {
  return failure("scan", "budget-exceeded", message, undefined, "scan");
}
/** What a person can change so a rule that ran out of work finishes. A global query's failure names no one file. */
const OUT_OF_WORK_ADVICE =
  "The rule ran out of work: simplify the rule, or exclude generated or vendored files from its scope.";
/** What a person can change so the file's work no longer stops a rule (the file, or the rules that ran before it). */
const FILE_WORK_ADVICE =
  "The file's work ran out before this rule finished, spent by its size or the rules before it: exclude generated or vendored files from the rules' scope, or split the file.";
const BLIND_BUDGET_ADVICE = "If the file is generated or vendored, exclude it from the rules' scope; otherwise split it.";
/** `item` with what would close it, where it is a coverage gap of one rule. */
function advised(item: AuditFailure): AuditFailure {
  if (isOutOfWork(item)) return { ...item, message: `${item.message}. ${OUT_OF_WORK_ADVICE}` };
  if (isCoverageGap(item)) return { ...item, message: `${item.message}. ${FILE_WORK_ADVICE}` };
  return item;
}
/**
 * `failures` with each blind file's work and syntax failures, one per clause, replaced by one failure for the file
 * (`blind` set to why no clause read it), and each other rule's coverage gap told what would close it. Only the
 * failures the engine folded into the row (`folded`) are replaced: a cross-file query's failure on the file stays.
 */
function withBlindFiles(failures: readonly AuditFailure[], blindFiles: readonly z.infer<typeof blindFileSchema>[]): AuditFailure[] {
  const folded = new Set(blindFiles.flatMap((file) =>
    file.folded.map(([ruleId, clauseId]) => JSON.stringify([file.path, ruleId, clauseId]))));
  return [
    ...failures
      .filter((item) => !folded.has(JSON.stringify([item.path, item.ruleId, item.clauseId])))
      .map(advised),
    ...blindFiles.map((file) => ({
      ...failure(
        "file",
        file.reason === "budget" ? "budget-exceeded" : "source-incomplete",
        `Every rule failed on this file, so it was not checked (${file.clauses} clause${file.clauses === 1 ? "" : "s"}): ${file.message}${file.reason === "budget" ? `. ${BLIND_BUDGET_ADVICE}` : ""}`,
        file.path,
        "evaluate",
      ),
      blind: file.reason,
    })),
  ];
}
/** Key for deduplicating exact file-level source-gap failures across read, JSON, and `.rerail` passes. */
function fileGapKey(item: AuditFailure): string | undefined {
  return item.ruleId === undefined && item.clauseId === "source" && item.path !== undefined
    ? `${item.path}\0${item.code}\0${item.message}`
    : undefined;
}
/** Filters `incoming` to drop exact file-level source-gap duplicates already in `seen`, recording each new key. */
function dedupFileGaps(seen: Set<string>, incoming: readonly AuditFailure[]): AuditFailure[] {
  return incoming.filter((item) => {
    const key = fileGapKey(item);
    if (key === undefined) return true;
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}
/**
 * Whether a failure is something the audit reports and still completes: a coverage gap (`isCoverageGap`), or a file
 * read only in part (`isSourceGap`).
 */
function tolerated(item: AuditFailure): boolean {
  return isCoverageGap(item) || isSourceGap(item);
}
/** Whether `failures` fail an audit: any does but those it tolerates (`tolerated`). */
function failsAudit(failures: readonly AuditFailure[]): boolean {
  return failures.some((item) => !tolerated(item));
}
/**
 * Whether a failure is always listed: a blind file's, and a scan-level one (the walk stopped at a guardrail, or the
 * scan itself failed), which says what the rest of the list cannot. Other failures are details, listed up to a cap.
 */
function alwaysListed(item: AuditFailure): boolean {
  return item.blind !== undefined || item.stage === "scan";
}
/**
 * A cap on the failure list of one audit, over the lists it is given in turn (the failures before
 * evaluation, then each result page): it keeps every failure `alwaysListed` keeps, the first failure of each rule that
 * ran out of work and of each rule the file's work stopped (so the list names every such rule and the summary counts
 * it), at most `limit` failures that fail the audit and at most `limit` it tolerates (`tolerated`), so gaps never crowd
 * out what failed it. Each list is ordered with those that fail the audit first, then the tolerated ones.
 */
function auditFailureCap(limit = AUDIT_MAX_FAILURES): (failures: readonly AuditFailure[]) => AuditFailure[] {
  let failing = limit;
  let gaps = limit;
  const counted = new Set<string>();
  const gap = (item: AuditFailure) => tolerated(item);
  const firstOfRule = (item: AuditFailure) => {
    const kind = isOutOfWork(item) ? "own" : isFileWorkStopped(item) ? "file" : undefined;
    if (kind === undefined || item.ruleId === undefined || counted.has(`${kind}:${item.ruleId}`)) return false;
    counted.add(`${kind}:${item.ruleId}`);
    return true;
  };
  return (failures) => [...failures.filter((item) => !gap(item)), ...failures.filter(gap)]
    .filter((item) => alwaysListed(item) || firstOfRule(item) || (gap(item) ? gaps-- > 0 : failing-- > 0));
}
function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
/**
 * A walked entry's place among its siblings in path order: the byte order of UTF-8 paths, which Git and the native
 * repository index sort by. A folder sorts as its name followed by "/", so `a.txt` comes before `a/b.txt` and `a0.txt`
 * after it.
 */
function walkOrderKey(entry: Dirent): Buffer {
  return Buffer.from(entry.isDirectory() ? `${entry.name}/` : entry.name);
}

/** A folder's entry waiting to go on the walk's stack, with its `walkOrderKey`. */
interface WalkEntry {
  readonly path: string;
  readonly key: Buffer;
}

/** Puts `entries` on the walk's stack so the walk, which takes from the stack's end, takes them in path order. */
function pushInPathOrder(stack: string[], entries: WalkEntry[]): void {
  entries.sort((left, right) => Buffer.compare(right.key, left.key));
  for (const entry of entries) stack.push(entry.path);
}

/** The graph reads the edit's own text, which disk may not hold yet. */
function overlayOf(edit: CodeRuleEdit): SourceOverlay {
  return { path: edit.path, source: edit.deleted ? undefined : edit.generatedText };
}

/** Whether an edit has text of its own to send: it neither deletes its source nor lacks generated text. */
function hasGeneratedText(edit: CodeRuleEdit): edit is CodeRuleEdit & { generatedText: string } {
  return !edit.deleted && edit.generatedText !== undefined;
}

/** What the workspace now holds: the facts each file was sent with. */
function recordSentPackages(packages: Map<string, string>, edit: CodeRuleEdit, files: readonly WorkspaceFile[]): void {
  if (edit.deleted) packages.delete(edit.path);
  for (const file of files)
    if (loadNativeBinding().readsPackageManifests(file.language)) packages.set(file.path, JSON.stringify(file.package ?? null));
}

/**
 * Whose a batch's `.rerail` check is, in the session `sessionId`: the check of the edit runs in the checkout's session,
 * and its steer rides the edit's answer when it ends within the boundary's wait. A change no agent made (`unattributed`)
 * is recorded as the repository's, as its JSON audit is, and steers no one; one only other sessions' agents claim is
 * theirs to check (undefined).
 */
function rerailOwner(attributed: AuditAttributed, sessionId: string): AuditOwner | undefined {
  if (attributed.attribution === "unattributed") return "repository";
  if (attributed.claimants === undefined || attributed.claimants.some(claimant => claimant.sessionId === sessionId)) return "session";
  return undefined;
}

/** Generated snapshots and repository audits have independent native state. */
export class NativeCodeRuleEnforcer implements CodeRuleAuditor {
  readonly #workspaceRoot: string;
  readonly #catalog: CodeRuleDslCatalog;
  readonly #steerDelivery: RuleSteerDelivery;
  readonly #audits: AuditRecorder;
  readonly #ownedAudits: SqliteAuditStore | undefined;
  /** How a path relative to the workspace root is shown to the session (steering text and delivery scope). */
  readonly #presentPath: (path: string) => string;
  /** Folders below the workspace root that are checkouts of their own, as the owner of this lane decides. */
  readonly #nestedCheckouts: () => readonly string[];
  readonly #timingLog: ((line: string) => void) | undefined;
  readonly #followGitignore: boolean;
  readonly #openGitIgnore: (root: string) => NativeGitIgnoreMatcher | null;
  readonly #steerShell: SteerShell | undefined;
  readonly #revisionSource: NativeGitRevisionSource | undefined;
  readonly #analysisStore: string | undefined;
  readonly #analysisRun: NativeAnalysisScopeRun | undefined;
  readonly #analysisGeneration: ((store: string) => Promise<number | DirectoryAnalysisRegistration>) | undefined;
  readonly #analysisHome: string | undefined;
  /** How long the session's boundaries wait for an edit's checks (`editCheckWaitMs`). */
  readonly #editCheckWaitMs: number | undefined;
  /** Git's exclude stack for this checkout: undefined until first use, null outside Git or where it cannot be opened. */
  #gitIgnore: NativeGitIgnoreMatcher | null | undefined;
  /** The owner `#gitIgnore` was opened with: a new one (Git answered at last) opens it again. */
  #gitIgnoreAccess: NativeGitAccess | undefined;
  /** When this lane may open its ignore rules again after an open that outran its time limit (`GIT_OPEN_AGAIN_MS`). */
  #gitIgnoreOpenAgainAt = 0;
  /** The ignore-read errors this lane has logged: each distinct one once, however many paths ask. */
  readonly #gitIgnoreReported = new Set<string>();
  #scope: AuditScope;
  #mode: AuditMode;
  #workspace: PreparedWorkspace | undefined;
  #replacement: PreparedWorkspace | undefined;
  #sessionId: string | undefined;
  #revision = 0;
  readonly #versions = new Map<string, number>();
  // not checkout-keyed: workspace paths as in #versions. Only a check that covers the writer's lines can take over.
  readonly #lastWrite = new Map<string, number>();
  readonly #workspaceRevisions = new Map<NativeCodeRuleDslWorkspace, number>();
  readonly #workspaceEvaluations = new Map<NativeCodeRuleDslWorkspace, Evaluation>();
  readonly #workspaceStorage = new Map<NativeCodeRuleDslWorkspace, Promise<boolean>>();
  readonly #pending = new PendingEdits();
  /** Native attempts waiting for another event, outside the pump that drains `#pending`. */
  readonly #owed: OwedEdits;
  /** A tie's change of each file the session took as its own, for the pump to put into the workspace (`#applyAdoptions`). */
  readonly #adoptions = new Map<string, StoredEdit>();
  readonly #applied = new Map<string, StoredEdit>();
  readonly #readFailures = new Map<string, AuditFailure>();
  /** The quarantined set last reported, so each catalog load reports a skipped rule once rather than on every edit. */
  #quarantineReport: string | undefined;
  /** Why repository reuse was last reported disabled, so a persistent cause is reported once rather than on every audit. */
  #reuseDisabledReport: string | undefined;
  #pendingBytes = 0;
  readonly #readyModes = new Map<number, AuditMode>();
  readonly #readyViolations = new Map<number, Map<string, CodeRuleViolation[]>>();
  /**
   * The findings each source last reported in its own slot, with the revision and mode it reported them at: what a
   * repackaged source's new findings are compared with, and what steers again a source whose queued steer a revision
   * of another source dropped (`#steerAgain`).
   */
  readonly #sourceFindings = new Map<string, { revision: number; mode: AuditMode; violations: CodeRuleViolation[] }>();
  /**
   * The whole-file findings a steer-mode touched-files audit last steered for each source, newer than what the source
   * reported in its own slot: read only by `#steerAgain`, never compared with a source's own-line findings.
   */
  readonly #auditFindings = new Map<string, { revision: number; mode: AuditMode; violations: CodeRuleViolation[] }>();
  /**
   * Per source, in ai-output scope, the preimage of its oldest edit whose generated lines may not have reached the agent:
   * unpublished, or published as a steer the runtime may say a later revision dropped before delivery. The source's
   * next edit reports what it generated since then (`#reportBase`). Each keeps the text that edit left (`written`),
   * which tells whether another program changed the file before the next edit.
   */
  readonly #unreported = new Map<string, UnpublishedBase | PublishedBase>();
  /**
   * Applied sources whose repackaged findings were left unpublished (by a superseded manifest edit or a tie's
   * adoption): carried across workspace replacements so replaying them with the new facts on disk never hides them
   * from the replacement check.
   */
  // not checkout-keyed: workspace paths as in #unreported.
  readonly #unreportedRepackaged = new Set<string>();
  #spoolDirectory: string | undefined;
  #spoolSequence = 0;
  readonly #spoolRemovals = new Set<Promise<void>>();
  readonly #storing = new Set<Promise<StoredEdit>>();
  #pump: Promise<void> | undefined;
  #busy = false;
  /** The edit being checked, while one is. */
  #checking: StoredEdit | undefined;
  /** Only #finishEdit removes an attempt. A revision cannot publish while any of its edits still owes a result. */
  // not checkout-keyed: the edits this enforcer is checking, each removed when its check ends.
  readonly #unfinished = new Map<StoredEdit, string>();
  /** Told as the pump ends a check, or ends: what a wait for the edits that may steer wakes on (`settleGeneratedEdits`). */
  readonly #checkEnds = new Set<() => void>();
  #closing = false;
  #closed = false;
  readonly #scopeAudits = new Set<Promise<unknown>>();
  readonly #generatedEditAudits = new Set<Promise<unknown>>();
  /** Audits this evaluator started and has not finished: all it may end when the session-wide interrupt is not its to make. */
  readonly #runningAudits = new Set<string>();
  #reportableViolations: CodeRuleViolation[] = [];
  /** The revision `#reportableViolations` holds: the newest published, so a revision published late never replaces it. */
  #reportableRevision = 0;
  #responseMode: AuditMode;
  #evaluation = emptyEvaluation();
  /** The session's `.rerail` runs in this checkout (`#rerailRuns`). */
  #rerail: CheckoutRerailRuns | undefined;
  /** Settles once `#rerail` has closed (`interrupt`): its session child, where this lane let the last hold go, exited. */
  #rerailClosed: Promise<void> | undefined;

  constructor(
    catalog: CodeRuleDslCatalog,
    options: {
      workspaceRoot: string;
      steerDelivery: RuleSteerDelivery;
      audits?: AuditRecorder;
      scope?: AuditScope;
      mode?: AuditMode;
      presentPath?: (path: string) => string;
      /**
       * Folders below the workspace root that are separate checkouts judged by their own rules; repository walks
       * skip them. Any other folder is walked, whether or not it holds a `.git` entry. None by default.
       */
      nestedCheckouts?: () => readonly string[];
      /** Receives the storage-attach and repository-audit timing lines (the daemon passes its log); without it they are not written. */
      timingLog?: (line: string) => void;
      /**
       * Leave out what Git ignores (nested `.gitignore`s, `.git/info/exclude`, `core.excludesFile`; never a tracked
       * file): edits to it are not audited and repository walks skip it. Off by default; a session reads it from its
       * repository's setting when it opens, and it holds for the session's life.
       */
      followGitignore?: boolean;
      /**
       * Opens `root`'s Git ignore rules (the process's `NativeGitAccess.openGitIgnoreMatcher` by default). A matcher holds
       * the checkout's index, so a router hands the one it already holds for the checkout, and a checkout keeps one.
       */
      openGitIgnore?: (root: string) => NativeGitIgnoreMatcher | null;
      /** The shell the session's coding agent runs commands in, which a steer's command is written for (`steerShell`). */
      steerShell?: SteerShell | undefined;
      revisionSource?: NativeGitRevisionSource;
      analysisStore?: string;
      analysisRun?: NativeAnalysisScopeRun;
      analysisGeneration?: (store: string) => Promise<number | DirectoryAnalysisRegistration>;
      analysisHome?: string;
      /**
       * How long the session's boundaries wait for an edit's checks: its host's cap. A `.rerail` check is waited for
       * where the checkout's session ends one within it (`CheckoutRerailRuns.gather`). None for a session whose edits no
       * boundary waits for (a headless scan makes none, the default): its checkout's `.rerail` rules open no resident
       * session (decision 0774).
       */
      editCheckWaitMs?: number | undefined;
    },
  ) {
    this.#catalog = catalog;
    this.#workspaceRoot = resolve(options.workspaceRoot);
    this.#steerDelivery = options.steerDelivery;
    this.#owed = new OwedEdits(this.#workspaceRoot, (path, revision) => {
      // A legacy drop answer is consumed on read and has no current revision. Leave it to the next write.
      if (this.#sessionId === undefined || this.#steerDelivery.sourceRevision === undefined) return undefined;
      return steerDropped(this.#steerTarget(this.#sessionId), path, revision, "native");
    });
    this.#scope = options.scope ?? DEFAULT_AUDIT_SETTINGS.scope;
    this.#mode = options.mode ?? DEFAULT_AUDIT_SETTINGS.mode;
    // The answer before any revision, set here rather than through `#answerWith` so the field is definitely assigned.
    this.#responseMode = this.#mode;
    this.#presentPath = options.presentPath ?? (path => path);
    this.#nestedCheckouts = options.nestedCheckouts ?? (() => []);
    this.#timingLog = options.timingLog;
    this.#followGitignore = options.followGitignore ?? false;
    this.#openGitIgnore = options.openGitIgnore ?? (root => nativeGitAccess().openGitIgnoreMatcher(root));
    this.#steerShell = options.steerShell;
    this.#revisionSource = options.revisionSource;
    this.#analysisStore = options.analysisStore;
    this.#analysisRun = options.analysisRun;
    this.#analysisGeneration = options.analysisGeneration;
    this.#analysisHome = options.analysisHome;
    this.#editCheckWaitMs = options.editCheckWaitMs;
    this.#ownedAudits =
      options.audits === undefined
        ? new SqliteAuditStore(defaultRerailDatabasePath())
        : undefined;
    this.#audits = options.audits ?? this.#ownedAudits!;
  }

  /**
   * Where a code rule has an AST clause in a family that reads manifests (ECMA), a `package.json` is accepted whatever
   * the code rules' scopes: it gives the ECMA sources below it their `package`, so an edit of it alone refreshes the
   * sources already applied (`#apply`). So are a `.npmignore` or `.gitignore`, which decide with its `files` which of
   * those sources npm publishes (`package.published`), and a `tsconfig.json`-style project configuration, whose
   * `jsxImportSource` and import aliases (`paths`, `baseUrl`) those `package` facts read, and, where a code rule reads
   * Next server module graphs, any source a manifest reads, since its imports move other sources in or out of a graph,
   * and any file in an `app/` folder, which may make a root `app/` (hiding `src/app/`) present. Without such a rule,
   * the scopes alone decide. An unlisted file (no `languageFor`) is accepted only in the scope of a code rule that reads
   * text, never when it is named like a secret (`sensitiveByName`), and never before the workspace opens. Whatever they
   * say, a path Git ignores is refused while the lane follows `.gitignore`. `look`: a walk's questions (`ignoresPath`).
   */
  acceptsPath(path: string, look?: GitIgnoreLook): boolean {
    return this.readsPath(path) && !this.ignoresPath(path, false, look);
  }

  /**
   * The session's `.rerail` runs in this checkout, made on first use once the session opened the checkout; none
   * before, and none once it closes.
   */
  #rerailRuns(): CheckoutRerailRuns | undefined {
    if (this.#sessionId === undefined || this.#closing) return undefined;
    this.#rerail ??= new CheckoutRerailRuns({
      sessionId: this.#sessionId,
      workspaceRoot: this.#workspaceRoot,
      catalog: this.#catalog,
      audits: this.#audits,
      steerTarget: this.#steerTarget(this.#sessionId),
      nestedCheckouts: this.#nestedCheckouts,
      editCheckWaitMs: this.#editCheckWaitMs,
    });
    return this.#rerail;
  }

  /**
   * The catalog version of the rules `readsPath` answers by: the workspace being opened or the open one; undefined
   * before the lane opened one. Two lanes at one version read the same paths, placements included.
   */
  get rulesVersion(): string | undefined {
    return (this.#replacement ?? this.#workspace)?.version;
  }

  /**
   * `acceptsPath` apart from Git's ignore rules: what another checkout at `rulesVersion` reads (the router asks it). A
   * file only a `.rerail` rule takes counts too, so a worktree another lane answers for hands such an edit on.
   */
  readsPath(path: string): boolean {
    return this.#readsPath(path) || (this.#rerailRuns()?.takes(path) ?? false);
  }

  /** What the native workspace's code rules read: `readsPath` apart from the `.rerail` rules. */
  #readsPath(path: string): boolean {
    const language = languageFor(path);
    const workspace = (this.#replacement ?? this.#workspace)?.workspace;
    if (language === undefined) return (workspace?.acceptsTextPath(path) ?? false) && !sensitiveByName(path);
    const graphInput = loadNativeBinding().readsPackageManifests(language) || inAppFolder(path);
    return (
      ((manifestDirectory(path) !== undefined || ignoreFileDirectory(path) !== undefined || isModuleConfig(path)) &&
        (workspace?.readsPackageManifests() ?? true)) ||
      (workspace?.readsServerGraph() === true && graphInput) ||
      (workspace?.acceptsPath(path) ?? true)
    );
  }

  /**
   * Whether `path` (relative to the workspace root) is left out because Git ignores it and this lane follows
   * `.gitignore`. Outside Git nothing is. Ignore files that cannot be read leave the path audited (reported on stderr),
   * so a broken `.gitignore` never hides sources. A walk's question (`look`) takes the answer every session's walks
   * learnt of the checkout (`GitIgnoreLook`).
   */
  ignoresPath(path: string, directory: boolean, look?: GitIgnoreLook): boolean {
    return this.#askGitIgnore(path, matcher => (look === undefined ? matcher.ignored(path, directory) : look.ignored(matcher, path, directory))) ?? false;
  }

  /**
   * Why an edit of the file `path` (relative to the workspace root) goes unchecked though the rules would read it: the
   * pattern by which Git ignores it, while this lane follows `.gitignore`. Undefined for a file it checks, and for one
   * no rule reads anyway.
   */
  ignoredEdit(path: string): NativeGitIgnoreMatch | undefined {
    if (!this.#followGitignore || !this.#readsPath(path)) return undefined;
    return this.#askGitIgnore(path, matcher => matcher.ignoredBy(path, false)) ?? undefined;
  }

  /** `ask` of this checkout's exclude stack while the lane follows `.gitignore`; undefined otherwise, and outside Git. */
  #askGitIgnore<T>(path: string, ask: (matcher: NativeGitIgnoreMatcher) => T): T | undefined {
    if (!this.#followGitignore) return undefined;
    const matcher = this.#openedGitIgnore();
    if (!matcher) return undefined;
    try {
      return ask(matcher);
    } catch (error) {
      this.#reportGitIgnoreError(path, error);
      return undefined;
    }
  }

  /**
   * This checkout's exclude stack, opened on first use; none outside Git or while it cannot be opened. A repository Git
   * refuses is tried once: every later path sees no matcher. An open that outran its time limit (a disk that stopped
   * answering) is tried again once GIT_OPEN_AGAIN_MS has passed; until then paths see no matcher. A matcher opened while
   * Git had not said which config it reads is opened again once it has.
   */
  #openedGitIgnore(): NativeGitIgnoreMatcher | null | undefined {
    try {
      const access = nativeGitAccess();
      if (access !== this.#gitIgnoreAccess) {
        this.#gitIgnore = undefined;
        this.#gitIgnoreAccess = access;
      }
      if (this.#gitIgnore === undefined) {
        if (Date.now() < this.#gitIgnoreOpenAgainAt) return undefined;
        this.#gitIgnore = this.#openGitIgnore(this.#workspaceRoot);
      }
    } catch (error) {
      if (gitReadTimedOut(error)) this.#gitIgnoreOpenAgainAt = Date.now() + GIT_OPEN_AGAIN_MS;
      else this.#gitIgnore = null;
      this.#reportGitIgnoreError(".", error);
      return undefined;
    }
    return this.#gitIgnore;
  }

  #reportGitIgnoreError(path: string, error: unknown): void {
    const message = errorMessage(error);
    if (this.#gitIgnoreReported.has(message)) return;
    this.#gitIgnoreReported.add(message);
    process.stderr.write(`rerail: cannot read Git ignore rules for ${path || "."}: ${message}\n`);
  }

  snapshotStatus(): CodeRuleResponse & { pending: boolean } {
    return {
      ...this.#response(this.#revision),
      pending: this.#busy || this.#pending.size > 0 || this.#adoptions.size > 0 || this.#pump !== undefined || this.#scopeAudits.size > 0,
    };
  }
  /** The agent's turn ended: the `.rerail` run after this session's edits starts without waiting for quiet. */
  turnEnded(): void {
    this.#rerail?.turnEnded();
    this.#owed.turnEnded();
  }

  /**
   * Settles once the `.rerail` checks of this session's edits that may steer and that no boundary waited for have
   * ended (`CheckoutRerailRuns.settleUnwaited`); never fails.
   */
  async settleUnwaitedChecks(): Promise<void> {
    await this.#rerail?.settleUnwaited();
  }

  /**
   * The run of the `.rerail` rules their last change started, for the boundary that read them
   * (`CheckoutRerailRuns.takeRulesWarming`).
   */
  takeRulesWarming(): Promise<void> | undefined {
    return this.#rerail?.takeRulesWarming();
  }

  /**
   * Waits until every accepted generated edit is checked and its findings published. With `steering`, only the edits that
   * may steer the session: a tool call's result waits for its own edit's check, not for a walk's `log` edits queued
   * around it, which steer no session.
   */
  async settleGeneratedEdits(only?: "steering"): Promise<void> {
    while (this.#editsOwed(only) || this.#generatedEditAudits.size > 0) {
      const work = [...this.#pumpWork(only), ...this.#generatedEditAudits];
      if (work.length === 0) {
        await yieldToHost();
        continue;
      }
      await Promise.allSettled(work);
    }
  }
  /** Whether an edit `settleGeneratedEdits` waits for is queued or being checked: any, or with `steering` one that may steer. */
  #editsOwed(only: "steering" | undefined): boolean {
    if (only === undefined) return this.#busy || this.#pending.size > 0 || this.#pump !== undefined;
    return this.#pending.steers() || (this.#checking !== undefined && this.#checking.mode !== "log");
  }

  /** What a wait for queued edits awaits of the pump: its end, or with `steering` the end of its next check. */
  #pumpWork(only: "steering" | undefined): Promise<unknown>[] {
    if (this.#pump === undefined) return [];
    return [only === undefined ? this.#pump : new Promise<void>(resolve => this.#checkEnds.add(resolve))];
  }

  #endCheck(): void {
    for (const resolve of this.#checkEnds) resolve();
    this.#checkEnds.clear();
  }

  async settle(): Promise<void> {
    while (this.snapshotStatus().pending) {
      const work = [...(this.#pump === undefined ? [] : [this.#pump]), ...this.#scopeAudits];
      if (work.length === 0) {
        await yieldToHost();
        continue;
      }
      await Promise.allSettled(work);
    }
  }

  async openWorkspace(sessionId: string): Promise<void> {
    if (this.#sessionId !== undefined || this.#closing)
      throw new Error("Executable policy enforcer cannot be reopened");
    this.#sessionId = sessionId;
    this.#reportQuarantined();
    // The checkout's `.rerail` session makes its first run of the rules now, beside the storage attach, which it does
    // not read: the rules open once both have ended, the run after a few seconds at most and only while the pool can
    // start it at once, going on in the background (decisions 0727, 0792).
    const rerailOpened = this.#rerailRuns()?.open();
    // Its failure, if any, is this open's, thrown below once the storage attach has ended, as before it.
    void rerailOpened?.catch(() => undefined);
    let prepared: PreparedWorkspace | undefined;
    try {
      prepared = this.#prepareWorkspace();
      this.#workspace = prepared;
      await prepared.storage;
    } catch (error) {
      if (prepared !== undefined && this.#workspace === prepared) {
        this.#disposeWorkspace(prepared.workspace);
        this.#workspace = undefined;
      }
      this.#recordImmediate(
        this.#scope,
        this.#mode,
        0,
        [],
        [failure("catalog", "adapter-error", errorMessage(error), undefined, "evaluate")],
      );
    }
    await rerailOpened;
  }

  updateSettings(settings: Required<AuditSettings>): void {
    if (this.#closing) return;
    this.#scope = settings.scope;
    this.#mode = settings.mode;
  }

  /**
   * Synchronous, so the bridge's next `acceptsPath` already answers with the refreshed scopes: the replacement
   * registers its code rules now and attaches storage off the JS thread before its first apply. Before the workspace
   * opens there is nothing to replace: opening prepares from the catalog as it is then.
   */
  refreshCodeRules(): void {
    if (this.#readRules()) this.#retryOwed();
  }

  #readRules(): boolean {
    if (this.#closing || this.#sessionId === undefined) return false;
    try {
      this.#catalog.refresh();
      this.#reportQuarantined();
      this.#rerail?.rulesChanged();
      this.#replaceWhenChanged();
      return true;
    } catch (error) {
      this.#readFailures.set("catalog", failure("catalog", "adapter-error", errorMessage(error), undefined, "evaluate"));
      return false;
    }
  }

  #retryOwed(): void {
    try {
      this.#owed.turnEnded();
    } catch (error) {
      this.#readFailures.set("catalog", failure("catalog", "adapter-error", errorMessage(error), undefined, "evaluate"));
    }
  }

  /** Prepares a replacement workspace when the catalog's version is no longer the workspace's. */
  #replaceWhenChanged(): void {
    if ((this.#replacement ?? this.#workspace)?.version === this.#catalog.status.version) return;
    const replacement = this.#prepareWorkspace();
    if (this.#replacement !== undefined) this.#disposeWorkspace(this.#replacement.workspace);
    this.#replacement = replacement;
  }

  /** Digest of the compiled rule catalog as of now: what a repository audit started now records as its `catalogRevision`. */
  catalogRevision(): string {
    this.refreshCodeRules();
    return this.#catalog.status.version;
  }

  async auditGeneratedEdits(sessionId: string, batch: CodeRuleEditBatch): Promise<CodeRuleResponse> {
    const attributed = batch.attributed ?? {};
    const owner = rerailOwner(attributed, sessionId);
    const mode = batch.mode ?? this.#mode;
    const retry = this.#enterRevision(sessionId, batch, owner === "session" && mode !== "log");
    const own = batch.edits.filter(edit => this.#ownsEdit(edit.path));
    if (owner !== undefined) this.#checkRerail(own, batch.revision, mode, owner);
    if (this.#scope === "repository") return this.#auditRepositoryEdits(batch, mode, attributed);
    const scope = this.#scope;
    for (const edit of own.filter(edit => this.#readsPath(edit.path))) {
      this.#versions.set(edit.path, batch.revision);
      await this.#queueGeneratedEdit(edit, batch.revision, scope, mode, attributed);
    }
    this.#schedule();
    if (retry) this.#retryOwed();
    return this.#response(batch.revision);
  }

  /**
   * Takes the changes of a tie another claimant's evaluator audited as this session's own (`CodeRuleAuditor.adoptEdits`).
   * Apply the text in queue order for rules that read other files, without another audit of the tie. In ai-output
   * scope the tie checked only its own lines. Leave an earlier write for this session's next rules read or turn end,
   * or for its next write if that comes first (`#measureFromTie`). Each lane, the `.rerail` ones too, holds the tie's
   * steer as its own, so one dropped before the agent hears it is checked again then (`OwedEdits.adopt`).
   */
  async adoptEdits(sessionId: string, batch: Pick<CodeRuleEditBatch, "revision" | "edits">): Promise<void> {
    this.#enterRevision(sessionId, batch);
    const own = batch.edits.filter(edit => this.#ownsEdit(edit.path));
    this.#rerail?.adopt(own, batch.revision, this.#scope, this.#mode);
    for (const edit of own) {
      this.#versions.set(edit.path, batch.revision);
      this.#sourceFindings.delete(edit.path);
      this.#auditFindings.delete(edit.path);
      // A repository audit reads the files on disk, which hold the tie's change already.
      if (this.#scope === "repository" || !this.#readsPath(edit.path)) continue;
      await this.#supersedePending(edit.path);
      if (this.#scope === "ai-output") this.#measureFromTie(edit, batch.revision);
      this.#adoptSent(edit, batch.revision);
      await this.#queueAdoption(edit, batch.revision);
    }
    this.#schedule();
  }

  /**
   * The tie's steer reaches this session at `revision` (`steerTied`): the native record holds it as its own, so a newer
   * revision that drops it before the agent hears it checks the tie's lines again at the next event (`OwedEdits.adopt`).
   */
  #adoptSent(edit: CodeRuleEdit, revision: number): void {
    const file = { edit, base: edit, revision, scope: this.#scope, mode: this.#mode, projectOnRead: true };
    this.#owed.adopt(file, async ([dropped]) => {
      this.#trackAudit(this.#retryCurrentFile(dropped!, {}), true);
    });
  }

  /** A tie or a newer edit takes the path. Remove the queued attempt before awaiting its preimage. */
  async #supersedePending(path: string): Promise<void> {
    const previous = this.#pending.get(path);
    if (previous === undefined || this.#closing) return;
    this.#pending.delete(path);
    previous.auditId ??= this.#startAudit(previous.scope, previous.mode, previous.revision, [path], null, undefined, undefined, previous.attributed);
    this.#finishEdit(path, previous, { kind: "superseded" });
    try {
      if (keepsReportBase(previous)) {
        const { base, written } = await this.#preimageOf(previous);
        this.#unreported.set(path, { base: previous.projected?.base ?? this.#reportBase(path, base), written, published: false });
      }
      this.#deferEdit(path, previous);
    } finally {
      this.#release(previous);
    }
  }

  /**
   * The runtime has already dropped any queued steer for the older write. If the tie's steer drops too, measure
   * both edits together. Otherwise project only the writer's unheard lines onto the next edit's starting text.
   */
  #measureFromTie(edit: CodeRuleEdit, revision: number): void {
    const earlier = this.#unheard(edit.path);
    const base = earlier === undefined ? edit : measuredBase(earlier, edit);
    this.#unreported.set(edit.path, {
      base, written: edit.generatedText, published: true, revision,
      ...(earlier === undefined ? {} : { ifDelivered: { base: afterReportedTie(base, edit), written: edit.generatedText } }),
    });
  }

  /** Keeps a tie's change of a file for the pump to put into the workspace (`#applyAdoptions`); a later one replaces it. */
  async #queueAdoption(edit: CodeRuleEdit, revision: number): Promise<void> {
    const stored = await this.#store(edit, revision, this.#scope, this.#mode, {});
    const earlier = this.#adoptions.get(edit.path);
    this.#adoptions.set(edit.path, stored);
    if (earlier !== undefined) this.#release(earlier);
  }

  /**
   * Puts each tie's change kept (`#queueAdoption`) into the workspace, as the text the file holds from now on, with no
   * audit and nothing published: the pump runs it before the edits it queued after, and after the check it was running.
   * The sources it gives other facts are sent again by the next edit that reaches them, as for a superseded check.
   */
  async #applyAdoptions(): Promise<void> {
    for (const [path, stored] of [...this.#adoptions]) {
      this.#adoptions.delete(path);
      try {
        const prepared = this.#workspace;
        if (prepared === undefined || this.#closing) continue;
        const edit = await this.#load(stored);
        if (this.#closing) continue;
        const { repackaged } = await this.#apply(prepared, edit);
        this.#markRepackaged(repackaged);
        this.#replaceAppliedEdit(path, stored, edit);
      } catch (error) {
        // The workspace keeps its older text of the file until the session's next edit of it: nothing is audited here.
        if (!this.#closing) process.stderr.write(`rerail: could not take a tied change of ${path} into the session's evaluator: ${errorMessage(error)}\n`);
      } finally {
        this.#release(stored);
      }
    }
  }

  /**
   * The `.rerail` check of a batch's edits (`CheckoutRerailRuns.gather`), waited for as an edit's own check is where
   * it may steer: a boundary's wait for the edit's checks waits for it too.
   */
  #checkRerail(edits: readonly CodeRuleEdit[], revision: number, mode: AuditMode, owner: AuditOwner): void {
    const check = this.#rerailRuns()?.gather(edits, revision, this.#scope, mode, owner);
    if (check !== undefined) this.#trackAudit(check, owner === "session" && mode !== "log");
  }

  /**
   * Takes `revision` as the session's newest, with the rules as they are now. Where the batch is the session's own
   * write (`written`), its `.rerail` checks are told first of each file whose text it could read, which that write's
   * own check takes (`CheckoutRerailRuns.writing`), so reading the rules here starts no check of the file's older text
   * that the write's check then supersedes. Neither a log audit nor a file the write could not read can steer, so the
   * reading still checks a dropped warning for that file.
   */
  #enterRevision(sessionId: string, { revision, edits }: Pick<CodeRuleEditBatch, "revision" | "edits">, written?: boolean): boolean {
    if (this.#sessionId !== sessionId || this.#closing) throw new Error("Executable policy enforcer session mismatch");
    if (revision <= this.#revision) throw new Error("Executable policy revisions must increase");
    this.#revision = revision;
    this.#takeWrites(edits, written);
    // The native queue holds one edit per path. Queue the incoming batch before releasing a retry of its file.
    if (written !== undefined && this.#scope !== "repository") return this.#readRules();
    this.refreshCodeRules();
    return false;
  }

  #takeWrites(edits: readonly CodeRuleEdit[], written: boolean | undefined): void {
    // Another session's tie check covers the earlier write only when it checks the whole file.
    for (const edit of edits) {
      const coversWrite = written === undefined ? this.#scope !== "ai-output" : written && edit.readError === undefined;
      if (coversWrite) {
        this.#lastWrite.set(edit.path, this.#revision);
        this.#owed.supersede(edit.path);
      } else this.#owed.supersede(edit.path, "log");
    }
    if (written) this.#rerail?.writing(edits.filter(edit => edit.readError === undefined).map(edit => edit.path));
  }

  /** Whether an edit of `path` is this checkout's to check: inside it, and not a file Git ignores while the lane follows `.gitignore`. */
  #ownsEdit(path: string): boolean {
    return withinCheckout(this.#workspaceRoot, resolve(this.#workspaceRoot, path)) && !this.ignoresPath(path, false);
  }

  /**
   * In repository scope, a batch with an edit a code rule of the native workspace reads audits the whole checkout
   * again. An edit only a `.rerail` rule takes starts no native audit: its run after edits covers it.
   */
  #auditRepositoryEdits(batch: CodeRuleEditBatch, mode: AuditMode, attributed: AuditAttributed): CodeRuleResponse {
    for (const edit of batch.edits) this.#versions.set(edit.path, batch.revision);
    if (batch.edits.some(edit => this.#readsPath(edit.path))) {
      const task = this.#runScopeAudit({ scope: "repository", mode, paths: [], generatedEdit: true, reached: [], origin: "ongoing", attributed });
      this.#trackAudit(task, true);
    }
    return this.#response(batch.revision);
  }

  async #queueGeneratedEdit(
    edit: CodeRuleEdit,
    revision: number,
    scope: AuditScope,
    mode: AuditMode,
    attributed: AuditAttributed,
  ): Promise<void> {
    if (this.#closing) {
      this.#startAudit(scope, mode, revision, [edit.path], null, undefined, undefined, attributed);
      return;
    }
    try {
      const storing = this.#store(edit, revision, scope, mode, attributed);
      this.#storing.add(storing);
      let stored: StoredEdit;
      try {
        stored = await storing;
      } finally {
        this.#storing.delete(storing);
      }
      if (this.#pending.has(edit.path)) await this.#supersedePending(edit.path);
      if (this.#closing) {
        this.#startAudit(scope, mode, revision, [edit.path], null, undefined, undefined, attributed);
        this.#release(stored);
        return;
      }
      this.#pending.set(edit.path, stored);
    } catch (error) {
      if (this.#closing) {
        this.#startAudit(scope, mode, revision, [edit.path], null, undefined, undefined, attributed);
        return;
      }
      this.#recordImmediate(
        scope,
        mode,
        revision,
        [edit.path],
        [failure("spool", "adapter-error", errorMessage(error), edit.path, "persistence")],
        attributed,
      );
    }
  }

  /** An audit someone asked for (`rerail scan`, the first repository audit), recorded as a scan (`AuditOrigin`). */
  async audit(
    sessionId: string,
    options: { scope: "repository" | "touched-files"; mode: AuditMode; paths?: string[]; audit?: RepositoryAuditHooks },
  ): Promise<readonly string[]> {
    if (sessionId !== this.#sessionId || this.#closing) throw new Error("Executable policy enforcer session mismatch");
    if (options.scope === "repository") return await this.#scanRepository(sessionId, options);
    const paths = this.#scanPaths(options.paths);
    const task = this.#runScopeAudit({ scope: "touched-files", mode: options.mode, paths, generatedEdit: false, reached: [], origin: "scan" });
    this.#trackAudit(task);
    return startedAudits(await task);
  }

  /** `audit` of the whole checkout, once its `audit` hooks (the first repository audit's) claim it. */
  async #scanRepository(sessionId: string, options: { mode: AuditMode; paths?: string[]; audit?: RepositoryAuditHooks }): Promise<readonly string[]> {
    if ((options.paths ?? []).length > 0) throw new Error("Repository scope always covers the full repository");
    if (options.audit !== undefined && !options.audit.claim(this.#workspaceRoot, this.catalogRevision())) return [];
    const { auditId } = await this.auditRepository(sessionId, options.mode);
    options.audit?.finish(this.#workspaceRoot, auditId);
    return startedAudits(auditId);
  }

  /** A touched-files scan's paths, relative to the checkout; an empty list, or a path outside the checkout, is refused. */
  #scanPaths(paths: readonly string[] | undefined): string[] {
    if (paths === undefined || paths.length === 0) throw new Error("Touched-files policy scan requires paths");
    return paths.map((path) => {
      const absolute = resolve(this.#workspaceRoot, path);
      if (!withinCheckout(this.#workspaceRoot, absolute)) throw new Error("Policy scan path escapes workspace");
      return relative(this.#workspaceRoot, absolute).split(sep).join("/");
    });
  }

  /**
   * Audit this whole checkout, as a scan; the checkouts nested in it are skipped and reported, for their own rules to
   * judge.
   */
  async auditRepository(sessionId: string, mode: AuditMode): Promise<RepositoryAuditReport> {
    if (sessionId !== this.#sessionId || this.#closing) throw new Error("Executable policy enforcer session mismatch");
    const nestedCheckouts: string[] = [];
    const task = this.#runScopeAudit({ scope: "repository", mode, paths: [], generatedEdit: false, reached: nestedCheckouts, origin: "scan" });
    this.#trackAudit(task);
    const auditId = await task;
    return { auditId, nestedCheckouts: [...new Set(nestedCheckouts)].sort(compareDeterministicStrings) };
  }

  interrupt(options?: AuditorCloseOptions): void {
    if (this.#closing) return;
    this.#keepPendingAudits();
    this.#rerailClosed = this.#rerail?.close();
    this.#owed.close();
    this.#closing = true;
    this.#interruptSessionAudits(options);
    this.#workspace?.workspace.close();
    this.#replacement?.workspace.close();
  }

  /** Edits cancelled before evaluation keep their work, without claiming a compiled-rule revision. */
  #keepPendingAudits(): void {
    for (const [path, stored] of this.#pending) {
      stored.auditId ??= this.#startAudit(stored.scope, stored.mode, stored.revision, [path], null, undefined, undefined, stored.attributed);
      this.#finishEdit(path, stored, { kind: "interrupted" });
    }
    for (const [stored, path] of this.#unfinished) this.#finishEdit(path, stored, { kind: "interrupted" });
  }

  /** Ends the session's running audits, or only this evaluator's where the session's are not its to end. */
  #interruptSessionAudits(options: AuditorCloseOptions | undefined): void {
    if (this.#sessionId === undefined) return;
    if (options?.interruptAudits === false) this.#interruptOwnAudits();
    else this.#record(() => this.#audits.interrupt(this.#sessionId!));
  }

  /** Ends the audits this evaluator started and left running, without touching the session's other audits. */
  #interruptOwnAudits(): void {
    for (const auditId of this.#runningAudits)
      this.#record(() => this.#audits.finish(auditId, { status: "interrupted", violations: [], failures: [] }));
    this.#runningAudits.clear();
  }
  async close(options?: AuditorCloseOptions): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    this.interrupt(options);
    // The checkout's `.rerail` session child, killed with the last session working in the checkout, has exited.
    await this.#rerailClosed;
    await this.#pump;
    await Promise.allSettled(this.#scopeAudits);
    await Promise.allSettled(this.#storing);
    this.#workspace?.workspace.close();
    this.#replacement?.workspace.close();
    this.#workspace = undefined;
    this.#replacement = undefined;
    for (const stored of this.#pending.values()) this.#release(stored);
    for (const stored of this.#adoptions.values()) this.#release(stored);
    this.#adoptions.clear();
    for (const stored of this.#applied.values()) this.#release(stored);
    this.#pending.clear();
    this.#applied.clear();
    await Promise.all(this.#spoolRemovals);
    // Retried while Windows holds a spooled file, then left in the temp directory: a failure here would stop the close
    // before it closes the audits below.
    if (this.#spoolDirectory !== undefined) await removeScratch(this.#spoolDirectory);
    this.#workspaceRevisions.clear();
    this.#workspaceStorage.clear();
    this.#workspaceEvaluations.clear();
    this.#unreportedRepackaged.clear();
    this.#ownedAudits?.close();
  }

  /**
   * Rules the catalog skipped because their rows fail validation are adapter errors: kept in every response while
   * they last, and recorded as one failed run each time the catalog loads a different set of them. A rule kept
   * inactive with a code is no failure: `language-not-supported` evaluates nothing until the engine reads its language,
   * `reads-left-out-token` until its pack's next version, and `being-read` until the daemon's read of its `.rerail`
   * file lands.
   */
  #reportQuarantined(): void {
    const quarantined = this.#catalog.quarantined().filter(entry => entry.code === undefined);
    const report = JSON.stringify(quarantined.map(({ ruleId, owner, reason }) => [ruleId, owner, reason]));
    if (report === this.#quarantineReport) return;
    this.#quarantineReport = report;
    for (const key of [...this.#readFailures.keys()]) if (key.startsWith("quarantined:")) this.#readFailures.delete(key);
    const failures: AuditFailure[] = [];
    for (const { ruleId, owner, reason } of quarantined) {
      const message = `policy rule ${ruleId} (${owner}) is skipped: ${reason}`;
      const problem = { ...failure("catalog", "adapter-error", message, undefined, "parse"), ruleId };
      this.#readFailures.set(`quarantined:${owner}:${ruleId}`, problem);
      failures.push(problem);
    }
    if (failures.length > 0) {
      this.#recordImmediate(this.#scope, this.#mode, this.#revision, [], failures);
      if (this.#sessionId !== undefined) {
        this.#steerDelivery.requestNote?.(this.#sessionId, quarantinedRulesNote(quarantined));
      }
    }
  }

  /**
   * A workspace for the catalog snapshot, labelled with that snapshot's version and provenance. Its scopes are live on
   * return; `#applyRequest` waits for the storage attach before the first apply.
   */
  #prepareWorkspace(): PreparedWorkspace {
    const snapshot = this.#catalog.snapshot();
    // This build's own store, or the analysis store given; only the main daemon may open the machine-wide one. The daemon's
    // engine status asks `ownedContentStorePath` once, at the daemon's start (`contentStoreProblem`), and reports the
    // engine unavailable when it throws.
    const configuredStore = this.#analysisStore ?? ownedContentStorePath();
    if (this.#analysisStore !== undefined) assertContentStoreOwner(configuredStore);
    const binding = loadNativeBinding();
    // The storage attach discovers the checkout in the engine, which reads the config files Rerail's Git names.
    nativeGitAccess(binding);
    const workspace = new binding.CodeRuleDslWorkspace();
    let storage: Promise<boolean>;
    try {
      for (const codeRule of snapshot.codeRules) workspace.addCodeRule(codeRule.executable, JSON.stringify(codeRule.placement));
      // Import targets resolve against the files below the workspace root that the workspace does not hold.
      workspace.setRoot(this.#workspaceRoot);
      if (this.#analysisStore !== undefined) workspace.setScanFingerprintPrefix(this.#presentPath(""));
      const attachStartedAt = performance.now();
      // The store is a cache every checkout shares, kept on disk: a file named like one holding secrets never goes into it.
      const secretNames = { files: SENSITIVE_FILE_NAMES, folders: SENSITIVE_FOLDER_NAMES };
      const source = this.#revisionSource;
      const attach = async () => {
        let storePath = configuredStore;
        let registration: DirectoryAnalysisRegistration | number | undefined;
        if (this.#analysisStore === undefined && this.#analysisGeneration !== undefined) {
          try {
            registration = await this.#analysisGeneration(storePath);
          } catch (error) {
            process.stderr.write(`rerail: analysis ownership is unavailable: ${errorMessage(error)}\n`);
            storePath = ":memory:";
          }
        }
        const result = source === undefined
          ? await workspace.enableStorageAsync(this.#workspaceRoot, storePath, secretNames, this.#analysisRun,
            typeof registration === "number" ? registration : registration?.generation, this.#analysisHome, typeof registration === "object" ? registration.identity : undefined)
          : await workspace.enableRevisionStorageAsync(source, storePath, secretNames, this.#analysisRun);
        if (!result.cacheUnavailable || storePath === ":memory:" || source === undefined) return result;
        const warning = result.reason ?? "The durable cache is unavailable";
        if (this.#analysisRun !== undefined) this.#analysisRun.warn(warning);
        else process.stderr.write(`rerail: ${warning}\n`);
        return workspace.enableRevisionStorageAsync(source, ":memory:", secretNames);
      };
      storage = attach().then(({ attached, reason, discoveryMilliseconds, publicationMilliseconds }) => {
        if (!attached && this.#revisionSource !== undefined) throw new Error(reason ?? "Cannot attach Git source");
        if (!attached) this.#analysisRun?.warn(reason ?? "Repository storage did not attach");
        this.#timingLog?.(
          `rerail: repository storage ${attached ? "attached" : "not attached"} in ${Math.round(performance.now() - attachStartedAt)} ms (discovery ${Math.round(discoveryMilliseconds)} ms, publication ${Math.round(publicationMilliseconds)} ms)\n`,
        );
        // Reuse is a cache: losing it costs time, never results, so a cause Git reports is logged, not raised.
        if (!attached && reason && reason !== this.#reuseDisabledReport) {
          this.#reuseDisabledReport = reason;
          process.stderr.write(`rerail: repository reuse is disabled: ${reason}\n`);
        }
        return attached;
      });
    } catch (error) {
      workspace.close();
      throw error;
    }
    // Observed by every apply and by the owner of the workspace; never an unhandled rejection meanwhile.
    storage.catch(() => undefined);
    this.#workspaceStorage.set(workspace, storage);
    this.#workspaceRevisions.set(workspace, 0);
    this.#workspaceEvaluations.set(workspace, emptyEvaluation());
    const crossFile = snapshot.codeRules.some(rule => rule.crossFile);
    return { workspace, packages: new Map(), version: snapshot.version, provenance: snapshot.provenance, codeRules: snapshot.codeRules, storage, crossFile };
  }

  #disposeWorkspace(workspace: NativeCodeRuleDslWorkspace): void {
    workspace.close();
    this.#workspaceRevisions.delete(workspace);
    this.#workspaceEvaluations.delete(workspace);
    this.#workspaceStorage.delete(workspace);
  }

  /**
   * Gives up on `workspace`, whose engine call ran past its deadline (`withinEngineDeadline`): closed, so the call holds
   * the engine's CPU slot no more and every other workspace's checks go on. The session's checks go on in a new
   * workspace of the same rules. Replay restores applied edits only. The first timeout leaves one retry for the next event.
   */
  #giveUpOn(workspace: NativeCodeRuleDslWorkspace): void {
    workspace.close();
    if (this.#closing || this.#workspace?.workspace !== workspace || this.#replacement !== undefined) return;
    try {
      this.#replacement = this.#prepareWorkspace();
    } catch (error) {
      this.#readFailures.set("catalog", failure("catalog", "adapter-error", errorMessage(error), undefined, "evaluate"));
    }
  }

  /** Installs `replacement` unless a newer catalog superseded (and closed) it meanwhile. */
  async #replaceWorkspace(replacement: PreparedWorkspace): Promise<void> {
    if (!(await this.#attached(replacement))) return;
    try {
      const result = await this.#replayed(replacement);
      if (this.#replacement === replacement) this.#install(replacement, result);
    } catch (error) {
      if (this.#replacement !== replacement) return;
      this.#replacement = undefined;
      this.#disposeWorkspace(replacement.workspace);
      throw error;
    }
  }

  /**
   * Whether `replacement`'s storage attached. One that did not, if still the replacement wanted, is closed and its
   * failure kept: the current catalog serves on, and the next refresh prepares the replacement again.
   */
  async #attached(replacement: PreparedWorkspace): Promise<boolean> {
    try {
      await replacement.storage;
      return true;
    } catch (error) {
      if (this.#replacement === replacement) {
        this.#replacement = undefined;
        this.#disposeWorkspace(replacement.workspace);
        this.#readFailures.set("catalog", failure("catalog", "adapter-error", errorMessage(error), undefined, "evaluate"));
      }
      return false;
    }
  }

  /** `replacement` given every applied edit again, and its evaluation then. */
  async #replayed(replacement: PreparedWorkspace): Promise<Evaluation> {
    // One facts cache for the pass: each package's graph is walked on disk once, not once per applied source.
    const facts = sourceFactsCache();
    for (const stored of this.#applied.values())
      await this.#apply(replacement, await this.#load(stored), facts);
    return await this.#applyRequest(replacement.workspace, { files: [], removed: [] });
  }

  /** Makes `replacement`, given every applied edit and evaluated as `result`, the workspace that checks edits. */
  #install(replacement: PreparedWorkspace, result: Evaluation): void {
    this.#replacement = undefined;
    if (this.#workspace !== undefined) {
      // A quiet replay can read a manifest change that no hook reported. Only an installed replay counts.
      for (const [path, facts] of replacement.packages) {
        if (this.#workspace.packages.get(path) !== facts) this.#unreportedRepackaged.add(path);
      }
      this.#disposeWorkspace(this.#workspace.workspace);
    }
    this.#workspace = replacement;
    this.#beginPassedOverAgain();
    this.#readFailures.delete("catalog");
    this.#evaluation = result;
  }

  /**
   * The audits of the queued `log` edits a steering edit passed over began under the rules just replaced (`#take`): each
   * ends as superseded, and begins again as `#take` reaches its edit, so each records the rules that check it.
   */
  #beginPassedOverAgain(): void {
    for (const [path, stored] of this.#pending) {
      if (stored.auditId === undefined) continue;
      this.#finishEdit(path, stored, { kind: "superseded" });
      stored.auditId = undefined;
    }
  }

  #schedule(): void {
    if (this.#pump !== undefined || this.#closing) return;
    this.#pump = this.#run()
      .catch((error) => {
        if (this.#closing) return;
        const problem = failure("worker", "adapter-error", errorMessage(error), undefined, "evaluate");
        this.#readFailures.set("worker", problem);
        for (const [path, stored] of this.#pending) {
          this.#ensureStoredAudit(stored, path, (this.#replacement ?? this.#workspace)?.provenance ?? []);
          this.#finishEdit(path, stored, { kind: "error", problem });
          this.#release(stored);
        }
        this.#pending.clear();
        this.#recordImmediate(this.#scope, this.#mode, this.#revision, [], [problem]);
      })
      .finally(() => {
        this.#pump = undefined;
        if (!this.#closing && this.#pending.size + this.#adoptions.size > 0) this.#schedule();
        this.#endCheck();
      });
  }

  async #run(): Promise<void> {
    await yieldToHost();
    while (!this.#closing) {
      while (this.#replacement !== undefined && !this.#closing) await this.#replaceWorkspace(this.#replacement);
      await this.#applyAdoptions();
      const taken = this.#take();
      if (taken.length === 0) return;
      await this.#check(taken);
    }
  }

  /**
   * The edits checked next, out of the queue: the oldest that may steer, with the `log` edits queued ahead of it as
   * `#takenWith` says, else the oldest. The audits of every edit up to it begin now, in the order the edits came, as
   * the Log lists audits by when they began; those of edits left queued begin again if the rules are replaced before
   * their check (`#beginPassedOverAgain`).
   */
  #take(): [string, StoredEdit][] {
    const entry = this.#pending.next();
    if (entry === undefined) return [];
    const ahead = this.#pending.ahead(entry[0]);
    const provenance = this.#workspace?.provenance ?? [];
    for (const [path, stored] of [...ahead, entry]) this.#ensureStoredAudit(stored, path, provenance);
    const taken = this.#takenWith(entry, ahead);
    for (const [path, stored] of taken) {
      this.#pending.delete(path);
      this.#unfinished.set(stored, path);
    }
    return taken;
  }

  /**
   * What of `entry` and the `log` edits `ahead` of it is checked next. Where no rule of the lane reads other files,
   * `entry` alone, before them: its findings do not depend on theirs. Where one does (`crossFile`), all of them in one
   * apply (`#check`): `entry` is checked with their texts held, as in the order they came, and waits for
   * one apply, not one per edit. A shared deadline cannot say which file held up the call. Retry alone in queue
   * order so each successful log edit still supplies its text to the steering check.
   */
  #takenWith(entry: [string, StoredEdit], ahead: [string, StoredEdit][]): [string, StoredEdit][] {
    if (this.#workspace?.crossFile === false) return [entry];
    const batch = [...ahead, entry];
    return batch.some(([, stored]) => stored.timedOut) ? [batch[0]!] : batch;
  }

  /** A return without a result is a failed attempt, never permission to release the last copy of an edit. */
  async #check(taken: readonly [string, StoredEdit][]): Promise<void> {
    this.#busy = true;
    this.#checking = taken.at(-1)![1];
    try {
      if (taken.length === 1) await this.#evaluatePendingEdit(...taken[0]!);
      else await this.#evaluateTogether(taken);
    } catch (error) {
      // Publication can throw after the audit ends. A batch handles that per edit in #finishTogether.
      if (taken.length === 1) await this.#failEdit(...taken[0]!, error);
      else await this.#failUnfinished(error);
    } finally {
      if (this.#unfinished.size > 0) await this.#failUnfinished(new Error("Native edit check ended without a result"));
      this.#busy = false;
      this.#checking = undefined;
      for (const [, stored] of taken) this.#release(stored);
      this.#endCheck();
    }
  }

  async #failUnfinished(error: unknown): Promise<void> {
    for (const [stored, path] of this.#unfinished) await this.#failEdit(path, stored, error);
  }

  /** Ending an attempt records why it ended and who, if anyone, must check the edit next. */
  #finishEdit(path: string, stored: StoredEdit, end: EditEnd): void {
    if ("status" in end) {
      this.#finishAudit(stored.auditId, end.status, end.violations, end.failures);
      if (end.kind === "overtaken") this.#checkUnderReplacement(path, stored);
    } else if ("problem" in end) {
      this.#finishAudit(stored.auditId, "failed", [], [end.problem]);
      if (end.kind !== "unreadable") this.#retryFailure(path, stored, end.kind);
    } else {
      this.#finishAudit(stored.auditId, end.kind, [], []);
    }
    this.#unfinished.delete(stored);
  }

  #retryFailure(path: string, stored: StoredEdit, reason: "timeout" | "error"): void {
    if (reason !== "timeout" || !stored.timedOut) this.#deferEdit(path, stored);
    if (reason === "timeout") stored.timedOut = true;
  }

  /** A newer version replaces a log snapshot. A steer still needs a check on disk until another write takes it. */
  #stillOwed(path: string, stored: StoredEdit): boolean {
    if (stored.mode === "log") return this.#versions.get(path) === stored.revision;
    return (this.#lastWrite.get(path) ?? 0) <= stored.revision;
  }

  /** Keep the stored text, including a spool that failed to load, until a retry takes it or a newer write replaces it. */
  #deferEdit(path: string, stored: StoredEdit): void {
    if (this.#closing || stored.edit?.readError !== undefined) return;
    const { revision, scope, mode, language } = stored;
    const edit = stored.edit ?? { path, language };
    const base = keepsReportBase(stored) ? this.#failedBase(path, stored, edit) : edit;
    if (!this.#stillOwed(path, stored)) return;
    this.#keepFailed({ edit, base, revision, scope, mode, projectOnRead: mode === "steer" }, stored);
  }

  #keepFailed(file: Gathered, stored: StoredEdit): void {
    stored.references++;
    this.#owed.defer(file, async ([due]) => {
      // A log audit checks its own snapshot. A steer must describe the file the agent can see now.
      if (stored.mode === "log") this.#retryEdit(due!, stored);
      else this.#trackAudit(this.#retryStored(due!, stored), true);
    }, () => this.#release(stored));
  }

  async #retryStored(file: Gathered, stored: StoredEdit): Promise<void> {
    try {
      const report = this.#reportingEdit(stored, await this.#load(stored));
      await this.#retryCurrentFile({ ...file, ...report }, stored.attributed, stored.timedOut);
    } catch (error) {
      if (this.#owed.current([file]).length) this.#keepFailed(file, stored);
      throw error;
    } finally {
      this.#release(stored);
    }
  }

  /** A failed publish still owes its base. An older steer that reached the agent owes nothing. */
  #failedBase(path: string, stored: StoredEdit, edit: CodeRuleEdit): ReportBase {
    this.#markUnreported(path, stored.revision);
    // The runtime's drop query may itself have thrown. Leave it to the next check. If the earlier steer
    // reached the agent, the first failed edit after it is still owed, even across a newer write.
    const prior = this.#unreported.get(path);
    if (prior !== undefined) {
      if (prior.published && stored.edit !== undefined) prior.ifDelivered ??= { base: stored.edit, written: stored.edit.generatedText };
      return prior.base;
    }
    // A spool owns its preimage until the pump loads it again.
    if (stored.edit !== undefined) this.#unreported.set(path, { base: edit, written: edit.generatedText, published: false });
    return edit;
  }

  /** Transfer one reference into the pump, with a fresh audit but the original attribution and reporting scope. */
  #retryEdit({ edit: { path }, revision }: Gathered, stored: StoredEdit): void {
    if (this.#closing || this.#versions.get(path) !== stored.revision) {
      this.#release(stored);
      return;
    }
    this.#owed.supersede(path, stored.mode);
    this.#versions.set(path, revision);
    stored.revision = revision;
    stored.auditId = undefined;
    this.#pending.set(path, stored);
    this.#schedule();
  }

  /**
   * Checks `taken` in one apply of all their texts, then reads each edit's findings from its evaluation: the last
   * edit's first, the one that may steer, whose result's wait then ends (`#endCheck`); then the others in the order
   * they came. An edit whose text could not be read fails alone, as in `#evaluatePendingEdit`.
   */
  async #evaluateTogether(taken: readonly [string, StoredEdit][]): Promise<void> {
    if (this.#closing) return;
    const prepared = this.#workspace;
    const loaded = await this.#loadReadable(taken);
    if (this.#closing) return;
    // None could be read: what their reads made ready is published as the edit that may steer ends, as `#check` does.
    if (loaded.length === 0) return await this.#publishFor(...taken.at(-1)!);
    if (prepared === undefined) throw new Error("Policy workspace could not be initialized");
    await this.#finishAllTogether(prepared, loaded);
  }

  /** Applies `loaded` in one apply, then reads each edit's findings: the last, the one that may steer, first. */
  async #finishAllTogether(prepared: PreparedWorkspace, loaded: readonly [string, StoredEdit, CodeRuleEdit][]): Promise<void> {
    for (const [path] of loaded) this.#readFailures.delete(path);
    this.#readFailures.delete("worker");
    const applied = await this.#applyTogether(prepared, loaded.map(([, , edit]) => edit));
    for (const [path, stored, edit] of loaded) this.#replaceAppliedEdit(path, stored, edit);
    const [steering, ...others] = [loaded.at(-1)!, ...loaded.slice(0, -1)];
    await this.#finishTogether(steering!, applied);
    // The edit that may steer is checked: a result's wait for such edits (`settleGeneratedEdits`) ends here.
    this.#checking = undefined;
    this.#endCheck();
    for (const checked of others) await this.#finishTogether(checked, applied);
  }

  /**
   * One edit of a check of several: its findings, and those of the sources it repackaged, read from their evaluation and
   * published. A throw while it does fails it alone (`#failEdit`).
   */
  async #finishTogether([path, stored, edit]: [string, StoredEdit, CodeRuleEdit], applied: AppliedTogether): Promise<void> {
    const repackaged = applied.repackaged.get(path) ?? [];
    try {
      await this.#finishPendingEvaluation(path, stored, edit, applied.evaluation, repackaged);
    } catch (error) {
      await this.#failEdit(path, stored, error);
    }
  }

  /** Publishes what is ready as `stored` ends; a publish that throws fails `stored` (`#failEdit`). */
  async #publishFor(path: string, stored: StoredEdit): Promise<void> {
    try {
      await this.#publishReady();
    } catch (error) {
      await this.#failEdit(path, stored, error);
    }
  }

  /**
   * The edits of `taken` with their text. Each whose text could not be read fails as `#evaluatePendingEdit` fails it, and
   * each whose stored text could not be loaded as `#check` fails it (`#failEdit`): alone, the others read on.
   */
  async #loadReadable(taken: readonly [string, StoredEdit][]): Promise<[string, StoredEdit, CodeRuleEdit][]> {
    const loaded: [string, StoredEdit, CodeRuleEdit][] = [];
    for (const [path, stored] of taken) {
      try {
        const edit = await this.#load(stored);
        if (this.#readable(path, stored, edit)) loaded.push([path, stored, edit]);
      } catch (error) {
        await this.#failEdit(path, stored, error);
      }
    }
    return loaded;
  }

  /** Whether `edit`'s text could be read; if not, its read failure is recorded and it leaves the unfinished. */
  #readable(path: string, stored: StoredEdit, edit: CodeRuleEdit): boolean {
    const readFailure = this.#readFailureForEdit(path, edit);
    if (readFailure === undefined) return true;
    this.#readFailures.set(path, readFailure);
    this.#finishEdit(path, stored, { kind: "unreadable", problem: readFailure });
    return false;
  }

  async #evaluatePendingEdit(path: string, stored: StoredEdit): Promise<void> {
    if (this.#closing) return;
    const prepared = this.#workspace;
    stored.auditId ??= this.#startAudit(stored.scope, stored.mode, stored.revision, [path], prepared, undefined, undefined, stored.attributed);
    const edit = await this.#load(stored);
    if (this.#closing) return;
    if (!this.#readable(path, stored, edit)) return this.#publishReady();
    if (prepared === undefined) throw new Error("Policy workspace could not be initialized");
    this.#readFailures.delete(path);
    this.#readFailures.delete("worker");
    const { evaluation, repackaged } = await this.#apply(prepared, edit);
    this.#replaceAppliedEdit(path, stored, edit);
    await this.#finishPendingEvaluation(path, stored, edit, evaluation, repackaged);
  }

  #readFailureForEdit(path: string, edit: CodeRuleEdit): AuditFailure | undefined {
    if (edit.readError !== undefined) return failure("source", "source-incomplete", edit.readError, path, "read");
    if (edit.generatedText !== undefined && Buffer.byteLength(edit.generatedText) > MAX_SOURCE_BYTES)
      return failure("source", "budget-exceeded", "Generated source exceeds the per-file byte budget", path, "read");
    return undefined;
  }

  #replaceAppliedEdit(path: string, stored: StoredEdit, edit: CodeRuleEdit): void {
    const previous = this.#applied.get(path);
    if (previous !== undefined) this.#release(previous);
    if (edit.deleted) {
      this.#applied.delete(path);
      this.#unreportedRepackaged.delete(path);
    } else {
      stored.references += 1;
      this.#applied.set(path, stored);
    }
  }

  #markRepackaged(sources: readonly CodeRuleEdit[]): void {
    for (const source of sources) this.#unreportedRepackaged.add(source.path);
  }

  /**
   * Publishes an evaluation's findings, unless a later revision of its file or a workspace replacement supersedes it.
   * A superseded evaluation reports nothing for the sources it repackaged, so it marks them `unreported`: the next edit
   * that reaches them sends them again, and their findings are reported, whatever facts it gives them.
   */
  async #finishPendingEvaluation(
    path: string,
    stored: StoredEdit,
    edit: CodeRuleEdit,
    result: Evaluation,
    repackaged: readonly CodeRuleEdit[],
  ): Promise<void> {
    const failures = result.failures.map((item) => ({ ...item, stage: "evaluate" as const }));
    const reported = this.#reportedAgain(stored, repackaged, result);
    const { edit: written, base } = this.#reportingEdit(stored, edit);
    const own = editViolations(stored.scope, written, result.violations, base, edit.generatedText);
    const kind = this.#isSuperseded(path, stored) ? "overtaken" : "checked";
    this.#finishEdit(path, stored, { kind, status: result.status, violations: [...own, ...[...reported.values()].flat()], failures });
    if (kind === "overtaken") {
      if (keepsReportBase(stored)) this.#unreported.set(path, { base, written: written.generatedText, published: false });
      this.#markRepackaged(repackaged);
      return;
    }
    this.#unreportedRepackaged.delete(path);
    for (const source of repackaged) this.#recordRepackaged(source, stored, reported.get(source.path));
    this.#recordPublished(path, stored, written, own, base);
    this.#evaluation = result;
    this.#storeReadyViolations(path, stored, edit, own, reported);
    await this.#steerAgainThenPublish(stored, reported);
  }

  #reportingEdit(stored: StoredEdit, edit: CodeRuleEdit): Pick<Gathered, "edit" | "base"> {
    if (stored.projected) return stored.projected;
    return { edit, base: keepsReportBase(stored) ? this.#reportBase(edit.path, edit) : edit };
  }

  /**
   * The repackaged sources an evaluation reports again. Touched-files scope reports every source the edit gave another
   * `package` (`#apply`). Any other scope reports each edit's own generated lines, so such a source is reported again
   * only where the findings in its own edit's generated lines changed; the others keep their earlier findings and steers.
   */
  #reportedAgain(stored: StoredEdit, repackaged: readonly CodeRuleEdit[], result: Evaluation): Map<string, CodeRuleViolation[]> {
    const reported = new Map<string, CodeRuleViolation[]>();
    for (const source of repackaged) {
      const { edit, base } = this.#applied.get(source.path)?.projected ?? { edit: source, base: source };
      const findings = editViolations(stored.scope, edit, result.violations, base, source.generatedText);
      if (
        stored.scope === "touched-files" ||
        JSON.stringify(findings) !== JSON.stringify(this.#sourceFindings.get(source.path)?.violations ?? [])
      )
        reported.set(source.path, findings);
    }
    return reported;
  }

  #isSuperseded(path: string, stored: StoredEdit): boolean {
    return this.#versions.get(path) !== stored.revision || this.#replacement !== undefined;
  }

  /** A newer write checks itself. A rules change only replays the text, without publishing findings.
   * Leave the current edit in the pump, which installs the replacement before taking the next check. */
  #checkUnderReplacement(path: string, stored: StoredEdit): void {
    if (this.#closing) return;
    if (this.#versions.get(path) !== stored.revision) return this.#deferEdit(path, stored);
    stored.references++;
    stored.auditId = undefined;
    this.#pending.set(path, stored);
  }

  /** A manifest can change a source's findings without writing the source. A lost steer must retry that
   * source at the reporting revision: applying the same manifest again would see unchanged facts. */
  #recordRepackaged(source: CodeRuleEdit, report: StoredEdit, findings: CodeRuleViolation[] | undefined): void {
    const { path } = source;
    this.#unreportedRepackaged.delete(path);
    const applied = this.#applied.get(path);
    if (findings === undefined || !applied || (this.#versions.get(path) ?? 0) > report.revision) return;
    this.#owed.supersede(path, report.mode);
    this.#versions.set(path, report.revision);
    applied.revision = report.revision;
    applied.scope = report.scope;
    applied.mode = report.mode;
    applied.attributed = report.attributed;
    const { edit, base } = applied.projected ?? { edit: source, base: source };
    this.#recordPublished(path, applied, edit, findings, base);
  }

  #recordPublished(path: string, stored: StoredEdit, edit: CodeRuleEdit, own: readonly CodeRuleViolation[], base: ReportBase): void {
    const { scope, mode, revision } = stored;
    if (mode === "log") return;
    const warns = !edit.deleted && own.some((violation) => steers(violation.mode));
    if (scope === "ai-output") this.#rememberPublication(stored, edit, base, warns);
    if (!warns) return;
    if (this.#steerDelivery.sourceRevision === undefined) return;
    const file = this.#owed.note({ edit, base, revision, scope, mode, projectOnRead: true });
    const { attributed } = stored;
    this.#owed.sent([file], new Map([[path, "queued"]]), async ([dropped]) => {
      this.#trackAudit(this.#retryCurrentFile(dropped!, attributed), true);
    });
  }

  #rememberPublication(stored: StoredEdit, edit: CodeRuleEdit, base: ReportBase, warns: boolean): void {
    const { path } = edit;
    const { revision } = stored;
    const prior = this.#unreported.get(path);
    // A retry at the tie's revision covers the earlier lines. If both steers drop, we still need the tie's lines too.
    if (stored.projected && prior?.revision === revision) {
      delete prior.ifDelivered;
    } else if (warns) {
      this.#unreported.set(path, { base, written: edit.generatedText, published: true, revision });
    } else this.#unreported.delete(path);
  }

  /** A different session can advance the source without sending this checkout a batch. */
  #retryRevision(file: Gathered, version: number): number {
    const current = this.#sessionId === undefined ? undefined : this.#steerDelivery.sourceRevision?.(this.#sessionId, this.#presentPath(file.edit.path));
    return Math.max(file.revision, version, current ?? 0);
  }

  async #retryCurrentFile(file: Gathered, attributed: AuditAttributed, timedOut = false): Promise<void> {
    const { path, language } = file.edit;
    const version = this.#versions.get(path);
    if (version === undefined) return;
    // Let a log batch finish its own audit before taking its queue slot.
    if (version >= file.revision) await this.#pump;
    const revision = this.#retryRevision(file, version);
    const edit = await this.#currentEdit(path, language);
    const stored = await this.#retryFromDisk(file, edit, version, attributed);
    // A new write takes the record. A log batch only makes this read stale: leave it for the next event.
    if (stored && this.#retryStillCurrent(file, version, revision)) {
      stored.timedOut = timedOut;
      this.#retryEdit({ ...file, revision }, stored);
      return;
    }
    if (stored) this.#release(stored);
    this.#owed.deferUnwritten([file], async ([due]) => {
      this.#trackAudit(this.#retryCurrentFile(due!, attributed, timedOut), true);
    });
  }

  #retryStillCurrent(file: Gathered, version: number, revision: number): boolean {
    return this.#owed.current([file]).length > 0 && this.#versions.get(file.edit.path) === version && this.#retryRevision(file, version) === revision;
  }

  async #retryFromDisk(file: Gathered, edit: CodeRuleEdit, version: number, attributed: AuditAttributed): Promise<StoredEdit | undefined> {
    const { scope, mode } = file;
    const { path, generatedText } = edit;
    if (scope === "ai-output" && (generatedText === undefined || !hasSurvivingGeneratedLines(scope, file.edit, file.base, generatedText))) return undefined;
    try {
      const stored = await this.#store(edit, version, scope, mode, attributed);
      if (scope === "ai-output") stored.projected = { edit: file.edit, base: file.base };
      return stored;
    } catch (error) {
      this.#recordImmediate(scope, mode, file.revision, [path], [failure("spool", "adapter-error", errorMessage(error), path, "persistence")], attributed);
      return undefined;
    }
  }

  async #currentEdit(path: string, language: CodeRuleSourceLanguage): Promise<CodeRuleEdit> {
    try {
      const generatedText = await this.#currentText(path);
      return { path, language, generatedText };
    } catch (error) {
      if (error instanceof Error && "code" in error && error.code === "ENOENT") return { path, language, deleted: true };
      return { path, language, readError: errorMessage(error) };
    }
  }

  /**
   * Whether `path` still names the file opened as `opened`, inside this checkout: it resolves below the checkout's real
   * folder, and its name holds that same file. Asked by place and identity, never by spelling: where names ignore case
   * (Windows, and macOS by default) the realpath spells each name as stored, not as the session wrote it.
   */
  async #stillNamed(path: string, opened: { dev: bigint; ino: bigint }): Promise<boolean> {
    const absolute = resolve(this.#workspaceRoot, path);
    if (!withinCheckout(await realpath(this.#workspaceRoot), await realpath(absolute))) return false;
    const named = await lstat(absolute, { bigint: true });
    return named.dev === opened.dev && named.ino === opened.ino;
  }

  /** Read only the regular file still named by this path in its checkout. */
  async #currentText(path: string): Promise<string> {
    if (!this.#ownsEdit(path)) throw new Error("Source no longer belongs to this checkout");
    const absolute = resolve(this.#workspaceRoot, path);
    const handle = await openNoFollow(absolute, constants.O_RDONLY | constants.O_NONBLOCK);
    try {
      const info = await handle.stat({ bigint: true });
      if (!info.isFile()) throw new Error("Source is not a regular file");
      if (info.size > MAX_SOURCE_BYTES) throw new Error("Source exceeds the per-file byte budget");
      if (!(await this.#stillNamed(path, info))) throw new Error("Source changed location before it could be checked");
      const bytes = await handle.readFile();
      if (bytes.includes(0)) throw new Error(BINARY_SOURCE_MESSAGE);
      return bytes.toString("utf8");
    } finally {
      await handle.close();
    }
  }

  #readyViolationsAt(revision: number): Map<string, CodeRuleViolation[]> {
    let readyViolations = this.#readyViolations.get(revision);
    if (readyViolations === undefined) {
      readyViolations = new Map();
      this.#readyViolations.set(revision, readyViolations);
    }
    return readyViolations;
  }

  #storeReadyViolations(path: string, stored: StoredEdit, edit: CodeRuleEdit, own: CodeRuleViolation[], reported: ReadonlyMap<string, CodeRuleViolation[]>): void {
    const readyViolations = this.#readyViolationsAt(stored.revision);
    // Each source the evaluation reported again owns its findings: a later edit of it in the same batch replaces them,
    // and its later revisions supersede them (`#versions`).
    for (const [slot, violations] of [[path, own] as const, ...reported]) {
      readyViolations.set(slot, violations);
      // What the source reports now supersedes what an audit steered for it before.
      this.#auditFindings.delete(slot);
      if (slot === path && edit.deleted) this.#sourceFindings.delete(slot);
      else this.#sourceFindings.set(slot, { revision: stored.revision, mode: stored.mode, violations });
    }
    this.#readyModes.set(stored.revision, stored.mode);
  }

  /**
   * A steer queued for a source this evaluation reported again speaks for its older facts. The runtime drops each such
   * steer whole, so the other sources it spoke for are steered again with the findings they last reported. Then what is
   * ready is published (`#publishReady`).
   */
  async #steerAgainThenPublish(stored: StoredEdit, reported: ReadonlyMap<string, CodeRuleViolation[]>): Promise<void> {
    if (reported.size > 0 && this.#sessionId !== undefined) {
      const revised = [...reported.keys()].map(source => this.#presentPath(source));
      await this.#steerAgain(this.#steerDelivery.revised?.(this.#sessionId, stored.revision, revised) ?? []);
    }
    await this.#publishReady();
  }

  /**
   * Publishes again, at the revision each reported them, the findings of `sources` (paths as the session sees them):
   * what a touched-files audit steered for a source, else what the source last reported in its own slot.
   */
  async #steerAgain(sources: readonly string[]): Promise<void> {
    if (sources.length === 0) return;
    const wanted = new Set(sources);
    const byRevision = new Map<number, { mode: AuditMode; sources: string[]; violations: CodeRuleViolation[] }>();
    for (const source of new Set([...this.#auditFindings.keys(), ...this.#sourceFindings.keys()])) {
      if (!wanted.has(this.#presentPath(source))) continue;
      const findings = this.#auditFindings.get(source) ?? this.#sourceFindings.get(source)!;
      const group = byRevision.get(findings.revision) ?? { mode: findings.mode, sources: [], violations: [] };
      group.sources.push(source);
      group.violations.push(...findings.violations);
      byRevision.set(findings.revision, group);
    }
    for (const [revision, group] of byRevision)
      await this.#publish(revision, group.sources, group.violations, group.mode, { kind: "resteer" }, true);
  }

  async #failEdit(path: string, stored: StoredEdit, error: unknown): Promise<void> {
    if (this.#closing) return;
    const problem = failure("worker", "adapter-error", errorMessage(error), path, "evaluate");
    this.#readFailures.set(path, problem);
    this.#finishEdit(path, stored, { kind: error instanceof EngineCallTimeout ? "timeout" : "error", problem });
    await this.#publishAfterFailure(path);
  }

  /** A later delivery failure belongs to the unsent files, not the edit whose failure released them. */
  async #publishAfterFailure(path: string): Promise<void> {
    try {
      await this.#publishReady();
    } catch (error) {
      if (this.#closing) return;
      this.#readFailures.set(path, failure("worker", "adapter-error", errorMessage(error), path, "evaluate"));
      await this.#publishAfterFailure(path);
    }
  }
  /**
   * Where the edit of `path` measures what it generated: from the preimage of the source's oldest edit whose lines may
   * not have reached the agent (`#unreported`), else from its own preimage. A published edit counts only when the
   * runtime says a newer revision dropped its steer before delivery. An earlier edit whose own preimage was unknown
   * carries that forward, so the edit reports its whole file (`#selectViolations`) as the earlier one would have. Where
   * the edit's own preimage shows another program changed the file since the earlier edit, that preimage is moved onto
   * the text that program left (`measuredBase`), so the edit reports none of that program's lines.
   */
  #reportBase(path: string, edit: ReportBase): ReportBase {
    const kept = this.#unheard(path);
    return kept === undefined ? edit : measuredBase(kept, edit);
  }

  #unheard(path: string): KeptBase | undefined {
    const outstanding = this.#unreported.get(path);
    const dropped = this.#steerDropped(path, outstanding?.revision);
    return outstanding?.published && !dropped ? outstanding.ifDelivered : outstanding;
  }
  /** Whether the runtime dropped this auditor's steer of `path`, at or after `revision` where it can say, before delivery. */
  #steerDropped(path: string, revision: number | undefined): boolean {
    if (this.#sessionId === undefined) return false;
    const presented = this.#presentPath(path);
    if (this.#steerDelivery.wasUndelivered === undefined) return this.#steerDelivery.undelivered?.(this.#sessionId, presented) ?? false;
    return revision !== undefined && this.#steerDelivery.wasUndelivered(this.#sessionId, presented, revision, "native");
  }

  /** A superseded edit's preimage; one that cannot be read back is unknown, so it reports its whole file. */
  async #preimageOf(stored: StoredEdit): Promise<KeptBase> {
    if (stored.projected) return { base: stored.projected.base, written: stored.projected.edit.generatedText };
    try {
      const edit = await this.#load(stored);
      return { base: edit, written: edit.generatedText };
    } catch (error) {
      return { base: { previousReadError: `Superseded edit could not be read back: ${errorMessage(error)}` }, written: null };
    }
  }
  /**
   * A repository-scope audit of a Git checkout runs the native repository index on the audit
   * workspace (`#indexRepository`); any other audit walks its paths here (`#walkAuditSources`).
   * Both evaluate the same files: Git and Rerail ignore rules decide only what the index restores.
   */
  async #runScopeAudit(request: ScopeAuditRequest): Promise<string | undefined> {
    this.refreshCodeRules();
    const run: ScopeAuditRun = {
      ...request, revision: this.#revision, startedAt: performance.now(), failures: [],
      nested: { pruned: new Set(this.#nestedCheckouts()), reached: request.reached },
    };
    let prepared: PreparedWorkspace | undefined;
    try {
      await yieldToHost();
      if (this.#closing) return undefined;
      prepared = this.#prepareWorkspace();
      run.auditId = this.#startScopeAudit(run, prepared);
      await this.#evaluateScopeAudit(run, prepared);
    } catch (error) {
      this.#failScopeAudit(run, error);
    } finally {
      if (prepared !== undefined) this.#disposeWorkspace(prepared.workspace);
    }
    return run.auditId;
  }

  /**
   * Starts `run`'s audit record. An audit someone asked for (a scan) also runs the checkout's `.rerail` rules, beside
   * the native evaluation and in the same record (`CheckoutRerailRuns.beginAudit`).
   */
  #startScopeAudit(run: ScopeAuditRun, prepared: PreparedWorkspace): string | undefined {
    const start = (rerail: readonly AuditRuleProvenance[]) =>
      this.#startAudit(run.scope, run.mode, run.revision, run.paths, prepared, [...prepared.provenance, ...rerail], run.origin, run.attributed);
    const rerail = run.origin === "scan" ? this.#rerailRuns() : undefined;
    return rerail === undefined ? start([]) : rerail.beginAudit(run.scope, run.paths, start);
  }

  /** Reads `run`'s files, evaluates them and records the result, unless the evaluator closes meanwhile. */
  async #evaluateScopeAudit(run: ScopeAuditRun, prepared: PreparedWorkspace): Promise<void> {
    const { workspace } = prepared;
    const storage = await prepared.storage;
    // A revision's sources are its tree's, read from the index the storage holds, for touched files too.
    const indexed = (run.scope === "repository" || this.#revisionSource !== undefined) && storage;
    const indexStartedAt = performance.now();
    const walked = indexed
      ? await this.#indexRepository(workspace, run.auditId, run.failures, run.nested, run.scope === "touched-files" ? run.paths : undefined)
      : await this.#walkAuditSources(workspace, run.scope, run.auditId, run.paths, run.failures, run.nested);
    const indexMilliseconds = performance.now() - indexStartedAt;
    if (this.#closing) return;
    const summary = await this.#finishScopeAudit({
      workspace,
      auditId: run.auditId,
      revision: run.revision,
      scope: run.scope,
      mode: run.mode,
      sourcePaths: walked.sourcePaths,
      failures: run.failures,
      stopped: walked.stopped,
      generatedEdit: run.generatedEdit,
      indexed,
    });
    if (run.scope === "repository" && summary !== undefined)
      this.#logRepositoryAudit(summary.status, run.startedAt, indexMilliseconds, summary.resultPagesMilliseconds, walked.files, summary.violations, summary.failures);
  }

  /** Records `run` failed for `error`, with the failures it gathered first. */
  #failScopeAudit(run: ScopeAuditRun, error: unknown): void {
    const all = [...run.failures, failure("scan", "adapter-error", errorMessage(error), undefined, "scan")];
    if (run.scope === "repository") this.#logRepositoryAudit("failed", run.startedAt, 0, 0, 0, 0, all.length);
    const listed = auditFailureCap()(all);
    this.#finishAudit(run.auditId, "failed", [], listed, all.length - listed.length);
    this.#rerail?.abandonAudit(run.auditId);
  }

  /** One line per repository audit in the daemon log: where its time went, so a slow audit can be told from a stuck one. */
  #logRepositoryAudit(
    status: AuditResult["status"],
    startedAt: number,
    indexMilliseconds: number,
    resultPagesMilliseconds: number,
    files: number,
    violations: number,
    failures: number,
  ): void {
    const totalMilliseconds = performance.now() - startedAt;
    this.#timingLog?.(
      `rerail: repository audit ${status} in ${Math.round(totalMilliseconds)} ms (index ${Math.round(indexMilliseconds)} ms, result pages ${Math.round(resultPagesMilliseconds)} ms): ${files} files, ${violations} violations, ${failures} failures\n`,
    );
  }

  /**
   * Index the Git checkout natively, one chunk per call. A chunk reads at most one batch (32 files,
   * reading stops at 1 MiB), publishes it and releases its sources and tapes before it returns, so
   * the audit's source residency is one batch: that bound replaces the former index worker's
   * peak-RSS limit. Interactive edits go first between chunks, and the walk's file, byte and
   * five-minute budgets stop the index as they stop the walk; failures to read a file never do.
   */
  async #indexRepository(
    workspace: NativeCodeRuleDslWorkspace,
    auditId: string | undefined,
    failures: AuditFailure[],
    nested: NestedCheckoutWalk,
    paths: readonly string[] | undefined,
  ): Promise<ScopeAuditSources> {
    const deadline = Date.now() + AUDIT_MAX_DURATION_MS;
    let files = 0;
    while (!this.#closing) {
      if (Date.now() >= deadline) {
        failures.push(auditBudgetFailure("Repository scan exceeded its five-minute work budget"));
        return { sourcePaths: [], stopped: true, files };
      }
      await this.#waitForEvaluationIdle();
      if (this.#closing) break;
      const chunk = repositoryIndexChunkSchema.parse(JSON.parse(await this.#indexChunk(workspace, nested, paths)));
      this.#workspaceRevisions.set(workspace, chunk.revision);
      files = chunk.discoveredFiles;
      failures.push(...chunk.failures.map((item) => failure("source", item.code, item.message, item.path, "read")));
      const evaluation = chunk.evaluation;
      if (evaluation !== null && auditId !== undefined)
        this.#recordProgress(auditId, evaluation.violations, [...failures, ...evaluation.failures]);
      if (chunk.overBudget) {
        failures.push(auditBudgetFailure("Repository scan exceeded its 100,000-file or 512 MiB source budget"));
        return { sourcePaths: [], stopped: true, files };
      }

      if (chunk.done) {
        nested.reached.push(...chunk.nestedCheckouts);
        return { sourcePaths: [], stopped: false, files };
      }
      await yieldToHost();
    }
    return { sourcePaths: [], stopped: true, files };
  }

  /** One index chunk, retried while an interactive apply holds the evaluation slot, and given up past its deadline. */
  async #indexChunk(workspace: NativeCodeRuleDslWorkspace, nested: NestedCheckoutWalk, paths: readonly string[] | undefined): Promise<string> {
    let backoff = 2;
    while (!this.#closing) {
      try {
        const chunk = workspace.indexRepositoryAsync({
          ...REPOSITORY_INDEX_OPTIONS,
          nestedCheckouts: [...nested.pruned],
          followGitignore: this.#followGitignore,
          ...(paths === undefined ? {} : { paths: [...paths] }),
        });
        return await withinEngineDeadline(chunk, { what: "indexing the repository", giveUp: () => this.#giveUpOn(workspace) });
      } catch (error) {
        if (!isWorkspaceBusy(error)) throw error;
        await pause(backoff);
        backoff = Math.min(backoff * 2, 25);
      }
    }
    throw new Error("Policy execution interrupted by session closure");
  }

  async #walkAuditSources(
    workspace: NativeCodeRuleDslWorkspace,
    scope: AuditScope,
    auditId: string | undefined,
    paths: readonly string[],
    failures: AuditFailure[],
    nested: NestedCheckoutWalk,
  ): Promise<ScopeAuditSources> {
    let files: WorkspaceFile[] = [];
    let bytes = 0;
    const sourcePaths: string[] = [];
    const budget: ScopeAuditState = {
      bytes: 0,
      deadline: Date.now() + AUDIT_MAX_DURATION_MS,
      files: 0,
      stopped: false,
      nested,
      facts: sourceFactsCache(),
    };
    for await (const file of this.#auditFiles(workspace, paths, failures, budget)) {
      if (this.#closing) return { sourcePaths, stopped: true, files: sourcePaths.length };
      files.push(file);
      sourcePaths.push(file.path);
      bytes += Buffer.byteLength(file.source);
      if (files.length >= AUDIT_BATCH_FILES || bytes >= AUDIT_CHUNK_BYTES) {
        await this.#flushAuditBatch(workspace, auditId, failures, files);
        files = [];
        bytes = 0;
      }
    }
    if (files.length > 0) await this.#flushAuditBatch(workspace, auditId, failures, files);
    return { sourcePaths, stopped: budget.stopped, files: sourcePaths.length };
  }

  async #flushAuditBatch(
    workspace: NativeCodeRuleDslWorkspace,
    auditId: string | undefined,
    failures: readonly AuditFailure[],
    files: WorkspaceFile[],
  ): Promise<void> {
    await this.#waitForEvaluationIdle();
    if (this.#closing) return;
    const result = await this.#applyRequest(workspace, { files, removed: [], deferGlobal: true });
    if (auditId !== undefined) this.#recordProgress(auditId, result.violations, [...failures, ...result.failures]);
    await yieldToHost();
  }

  /** Records a running audit's results so far, its failures capped as its finished list is (`auditFailureCap`). */
  #recordProgress(auditId: string, violations: CodeRuleViolation[], failures: readonly AuditFailure[]): void {
    const listed = auditFailureCap()(failures);
    this.#record(() =>
      this.#audits.progress(auditId, { violations, failures: listed, unlistedFailureCount: failures.length - listed.length }),
    );
  }

  async #finishScopeAudit(completion: ScopeAuditCompletion): Promise<ScopeAuditSummary | undefined> {
    const { workspace, auditId, revision, scope, mode, sourcePaths, failures, generatedEdit } = completion;
    if (!(await this.#completeScopeAuditRequest(completion))) return;
    const resultPagesStartedAt = performance.now();
    const streamed = await this.#withRerailResults(auditId, await this.#resultPages(workspace, auditId, mode === "log" && !generatedEdit, failures));
    const resultPagesMilliseconds = performance.now() - resultPagesStartedAt;
    const { result, allFailures, unboundedFailures, status } = await this.#recordScopeAuditResult(completion, streamed);
    this.#answerScopeAudit(revision, mode, result, allFailures);
    this.#keepAuditFindings(completion, result.violations);
    await this.#publish(
      revision,
      scope === "repository" ? [] : sourcePaths,
      result.violations,
      mode,
      { kind: scope === "repository" ? "audit" : "edit" },
      generatedEdit,
    );
    return { resultPagesMilliseconds, violations: streamed.violationCount, failures: unboundedFailures.length, status };
  }

  /** `streamed` with the audit's `.rerail` run's results once that run has ended; a paged audit gets them as a page more. */
  async #withRerailResults<
    T extends StreamedAuditResults & {
      cap: (failures: readonly AuditFailure[]) => AuditFailure[];
      seenFileGaps: Set<string>;
      listedFailureCount: number;
    },
  >(auditId: string | undefined, streamed: T): Promise<T> {
    if (this.#rerail === undefined) return streamed;
    let listedFailureCount = streamed.listedFailureCount;
    const merged = await this.#rerail.withAuditResults(
      auditId,
      streamed,
      (pageIndex, page) => this.#record(() => this.#audits.appendResultPage?.(auditId!, pageIndex, page)),
      (addedFailures) => {
        const unbounded = dedupFileGaps(streamed.seenFileGaps, addedFailures);
        const listed = streamed.paged ? streamed.cap(unbounded) : unbounded;
        if (streamed.paged) listedFailureCount += listed.length;
        return { unbounded, listed };
      },
    );
    return { ...merged, listedFailureCount };
  }

  /** Applies a scope audit's last request and keeps its index for reuse; false when the evaluator closes meanwhile. */
  async #completeScopeAuditRequest({ workspace, scope, stopped, indexed }: ScopeAuditCompletion): Promise<boolean> {
    await this.#waitForEvaluationIdle();
    if (this.#closing) return false;
    await this.#applyRequest(workspace, {
      files: [],
      removed: [],
      quiet: true,
      ...(stopped ? { deferGlobal: true } : {}),
    });
    if (indexed && scope === "repository" && !stopped)
      // Reuse is a cache: a failed write (another process holding the store) costs reuse, never these results.
      await workspace.completeStorageRevisionAsync().catch((error: unknown) => {
        process.stderr.write(`rerail: repository reuse was not recorded: ${errorMessage(error)}\n`);
      });
    return !this.#closing;
  }

  /** A scope audit's result from its pages, recorded as the audit's end, with its analysis scope where it completed. */
  async #recordScopeAuditResult(
    { workspace, auditId, failures, stopped }: ScopeAuditCompletion,
    streamed: Pick<Evaluation, "violations" | "failures"> & { paged: boolean; listedFailureCount: number },
  ) {
    // Coverage gaps and per-file source gaps are listed and do not fail the audit.
    const result: Evaluation = {
      status: failsAudit(streamed.failures) ? "failed" : "completed",
      violations: streamed.violations,
      failures: streamed.failures,
      metrics: { files: 0, visitedNodes: 0, witnesses: streamed.violations.length },
    };
    const unboundedFailures = [
      ...failures,
      ...result.failures.map((item) => ({ ...item, stage: item.stage ?? ("evaluate" as const) })),
    ];
    const allFailures = auditFailureCap()(unboundedFailures);
    const unlisted = streamed.paged
      ? unboundedFailures.length - streamed.listedFailureCount
      : unboundedFailures.length - allFailures.length;
    const status: AuditResult["status"] = failsAudit(unboundedFailures) ? "failed" : "completed";
    if (status === "completed" && !stopped && this.#analysisStore !== undefined)
      await workspace.retainAnalysisScopeAsync().catch((error: unknown) => {
        const message = errorMessage(error);
        if (this.#analysisRun !== undefined) this.#analysisRun.warn(message);
        else process.stderr.write(`rerail: analysis scope was not recorded: ${message}\n`);
      });
    if (streamed.paged && auditId !== undefined) {
      this.#record(() => this.#audits.finishResultPages?.(auditId, status, unlisted));
      this.#runningAudits.delete(auditId);
    } else {
      this.#finishAudit(auditId, status, result.violations, allFailures, unlisted);
    }
    return { result, allFailures, unboundedFailures, status };
  }

  /** In repository scope, the repository audit of the newest revision is what `#response` answers with. */
  #answerScopeAudit(revision: number, mode: AuditMode, result: Evaluation, failures: Evaluation["failures"]): void {
    if (this.#scope !== "repository" || revision !== this.#revision) return;
    this.#answerWith(revision, result.violations, mode);
    this.#evaluation = { ...result, failures };
  }

  /**
   * A touched-files steer speaks for each of its sources: a revision of one drops it whole, so each source's findings
   * are recorded for `#steerAgain` to steer the others again. A source a later revision reached keeps what it reported.
   */
  #keepAuditFindings({ scope, mode, revision, sourcePaths }: ScopeAuditCompletion, violations: Evaluation["violations"]): void {
    if (scope !== "touched-files" || mode !== "steer") return;
    for (const path of sourcePaths)
      if ((this.#versions.get(path) ?? 0) <= revision)
        this.#auditFindings.set(path, { revision, mode, violations: violations.filter((violation) => violation.path === path) });
  }

  async #waitForEvaluationIdle(): Promise<void> {
    while (!this.#closing && (this.#busy || this.#pending.size > 0)) await pause(2);
  }
  async *#auditFiles(
    workspace: NativeCodeRuleDslWorkspace,
    paths: readonly string[],
    failures: AuditFailure[],
    state: ScopeAuditState,
  ): AsyncGenerator<WorkspaceFile> {
    // The walk starts at the resolved root, as native Git discovery does: a root reached through a
    // symlink is walked as its target, never skipped as a symlink.
    const canonicalRoot = await realpath(this.#workspaceRoot);
    const stack = paths.length === 0 ? [canonicalRoot] : paths.map((path) => resolve(canonicalRoot, path));
    const seen = new Set<string>();
    while (stack.length > 0 && !this.#closing) {
      if (Date.now() >= state.deadline) {
        failures.push(auditBudgetFailure("Repository scan exceeded its five-minute work budget"));
        state.stopped = true;
        return;
      }
      const absolute = stack.pop()!;
      const file = await this.#auditFileAtPath(workspace, canonicalRoot, absolute, stack, seen, failures, state);
      if (this.#closing) return;
      if (file === undefined) continue;
      const bytes = Buffer.byteLength(file.source);
      if (state.files >= AUDIT_MAX_FILES || state.bytes + bytes > AUDIT_MAX_SOURCE_BYTES) {
        failures.push(auditBudgetFailure("Repository scan exceeded its 100,000-file or 512 MiB source budget"));
        state.stopped = true;
        return;
      }
      state.files += 1;
      state.bytes += bytes;
      yield file;
    }
  }

  async #auditFileAtPath(
    workspace: NativeCodeRuleDslWorkspace,
    canonicalRoot: string,
    absolute: string,
    stack: string[],
    seen: Set<string>,
    failures: AuditFailure[],
    state: ScopeAuditState,
  ): Promise<WorkspaceFile | undefined> {
    const path = relative(canonicalRoot, absolute).split(sep).join("/");
    try {
      const info = await lstat(absolute);
      if (info.isSymbolicLink()) return undefined;
      if (!(await this.#isAuditPathContained(canonicalRoot, absolute, path, failures))) return undefined;
      if (info.isDirectory()) {
        await this.#enqueueAuditDirectory(workspace, canonicalRoot, absolute, stack, state.nested);
        return undefined;
      }
      return await this.#readAuditFile(workspace, absolute, path, info, seen, failures, state.facts);
    } catch (error) {
      failures.push(failure("source", "source-incomplete", errorMessage(error), path, "read"));
      return undefined;
    }
  }

  async #isAuditPathContained(
    canonicalRoot: string,
    absolute: string,
    path: string,
    failures: AuditFailure[],
  ): Promise<boolean> {
    if (withinCheckout(canonicalRoot, await realpath(absolute))) return true;
    failures.push(failure("scope", "source-incomplete", "Scan path resolves outside the workspace", path, "read"));
    return false;
  }

  /**
   * Puts a folder's walkable entries on the walk's stack so the walk takes them in path order (`walkOrderKey`), as the
   * native repository index reads a Git checkout, whatever order the filesystem lists them in. A listing that fails
   * partway (on a network or FUSE filesystem) still puts the entries it gave on the stack before its error leaves, so
   * they are audited and the caller reports the folder.
   */
  async #enqueueAuditDirectory(
    workspace: NativeCodeRuleDslWorkspace,
    canonicalRoot: string,
    absolute: string,
    stack: string[],
    nested: NestedCheckoutWalk,
  ): Promise<void> {
    const entries: WalkEntry[] = [];
    try {
      for await (const entry of await opendir(absolute)) {
        if (this.#closing) return;
        if (this.#shouldWalkDirectoryEntry(workspace, canonicalRoot, absolute, entry, nested))
          entries.push({ path: join(absolute, entry.name), key: walkOrderKey(entry) });
      }
    } finally {
      pushInPathOrder(stack, entries);
    }
  }

  /**
   * A folder the lane's owner names as a checkout of its own is skipped and reported, so its own rules judge it; a
   * folder Git ignores is pruned while the lane follows `.gitignore` (files are checked as they are read).
   */
  #shouldWalkDirectoryEntry(
    workspace: NativeCodeRuleDslWorkspace,
    canonicalRoot: string,
    directory: string,
    entry: Dirent,
    nested: NestedCheckoutWalk,
  ): boolean {
    if (entry.isSymbolicLink() || (entry.isDirectory() && IGNORED_DIRECTORIES.has(entry.name))) return false;
    const absolute = join(directory, entry.name);
    const path = relative(canonicalRoot, absolute).split(sep).join("/");
    if (entry.isDirectory()) {
      if (!nested.pruned.has(path)) return !this.ignoresPath(path, true);
      nested.reached.push(path);
      return false;
    }
    return entry.isFile() && workspaceLanguage(workspace, path) !== undefined;
  }

  async #readAuditFile(
    workspace: NativeCodeRuleDslWorkspace,
    absolute: string,
    path: string,
    info: Stats,
    seen: Set<string>,
    failures: AuditFailure[],
    facts: SourceFactsCache,
  ): Promise<WorkspaceFile | undefined> {
    const language = workspaceLanguage(workspace, path);
    if (!info.isFile() || language === undefined || seen.has(path) || this.ignoresPath(path, false)) return undefined;
    seen.add(path);
    if (info.size > MAX_SOURCE_BYTES) {
      // An oversize unlisted file is binary, skipped without a failure, when its first bytes hold a NUL byte.
      if (languageFor(path) === undefined && await binaryPrefix(absolute)) return undefined;
      failures.push(failure("source", "budget-exceeded", "Source exceeds the per-file byte budget", path, "read"));
      return undefined;
    }
    const source = await readFile(absolute);
    if (this.#closing) return undefined;
    if (source.includes(0)) {
      // An unlisted file holding a NUL byte is binary, no text file: skipped without a failure.
      if (languageFor(path) !== undefined) failures.push(failure("source", "source-incomplete", BINARY_SOURCE_MESSAGE, path, "read"));
      return undefined;
    }
    return {
      path,
      language,
      source: source.toString("utf8"),
      ...(await sourceFileFacts(this.#workspaceRoot, path, language, facts, workspace.readsServerGraph())),
    };
  }
  /**
   * Streams the results of an audit's private workspace. Nothing else applies to that workspace while
   * it pages; an apply would invalidate the native cursor, which the next page reports as stale.
   */
  async #resultPages(
    workspace: NativeCodeRuleDslWorkspace,
    auditId: string | undefined,
    allowPersistentPaging: boolean,
    precedingFailures: readonly AuditFailure[],
  ): Promise<
    Pick<Evaluation, "violations" | "failures"> & {
      paged: boolean;
      pageCount: number;
      violationCount: number;
      cap: (failures: readonly AuditFailure[]) => AuditFailure[];
      seenFileGaps: Set<string>;
      listedFailureCount: number;
    }
  > {
    const paged =
      allowPersistentPaging &&
      auditId !== undefined &&
      this.#audits.supportsResultPages === true &&
      this.#audits.appendResultPage !== undefined &&
      this.#audits.finishResultPages !== undefined;
    const violations: CodeRuleViolation[] = [];
    const failures: AuditFailure[] = [];
    // A paged audit keeps no violations in memory; the count is all the timing line needs.
    let violationCount = 0;
    // One cap and file-gap dedup set across the preceding failures, native pages, and `.rerail` page.
    const cap = auditFailureCap();
    const seenFileGaps = new Set<string>();
    for (const item of precedingFailures) {
      const key = fileGapKey(item);
      if (key !== undefined) seenFileGaps.add(key);
    }
    const preceding = cap(precedingFailures);
    let listedFailureCount = preceding.length;
    let cursor = 0;
    let pageIndex = 0;
    if (paged && precedingFailures.length > 0) {
      this.#record(() =>
        this.#audits.appendResultPage?.(auditId!, pageIndex, {
          violations: [],
          failures: preceding,
        }),
      );
      pageIndex += 1;
    }
    while (true) {
      const page = resultPageSchema.parse(JSON.parse(await workspace.resultPageAsync(cursor, RESULT_PAGE_BYTES, this.#analysisStore !== undefined)));
      violationCount += page.violations.length;
      const pageFailures = dedupFileGaps(
        seenFileGaps,
        withBlindFiles(page.failures, page.blindFiles).map((item) => ({ ...item, stage: "evaluate" as const })),
      );
      if (paged) {
        const listed = cap(pageFailures);
        listedFailureCount += listed.length;
        this.#record(() =>
          this.#audits.appendResultPage?.(auditId!, pageIndex, {
            violations: page.violations,
            failures: listed,
          }),
        );
      } else {
        violations.push(...page.violations);
      }
      failures.push(...pageFailures);
      pageIndex += 1;
      if (page.done) {
        return { violations, failures, paged, pageCount: pageIndex, violationCount, cap, seenFileGaps, listedFailureCount };
      }
      if (page.cursor <= cursor) throw new Error("Native result stream did not advance");
      cursor = page.cursor;
      await yieldToHost();
      if (this.#closing) throw new Error("Policy execution interrupted by session closure");
    }
  }

  /**
   * Applies `edit` with the facts its file has on disk now. As the workspace keeps the `package` a host sent rather
   * than derive one from a `package.json` it holds, an edit of a `package.json`, of a `.npmignore` or `.gitignore`, or
   * of a `tsconfig.json`-style project configuration (created, changed or deleted) sends again each source applied below
   * it whose family reads manifests and whose `package` that changes, but one whose own edit is still queued;
   * `repackaged` holds their applied edits. Where a code rule reads Next server module graphs, an edit of a source in a
   * package naming `next` does the same for the package's sources, whose membership (`package.serverGraph`) the edit
   * may change. A source's facts depend on its path and disk only (with the edit's text standing in for its file's), so
   * only a source whose facts changed is read back. One facts cache serves the call, so each package's graph is walked
   * once.
   *
   * `pass` is the facts cache a workspace replacement shares while it applies every applied source again: graphs read
   * on disk once for the whole pass, every source gets its facts from it so none needs sending again, and global
   * evaluation waits for the pass's end.
   */
  async #apply(
    { workspace, packages }: PreparedWorkspace,
    edit: CodeRuleEdit,
    pass?: SourceFactsCache,
  ): Promise<{ evaluation: Evaluation; repackaged: CodeRuleEdit[] }> {
    const serverGraph = workspace.readsServerGraph();
    const cache = pass ?? sourceFactsCache();
    const overlay = pass === undefined ? overlayOf(edit) : undefined;
    // An edit that deletes its source, or has no generated text, sends no file of its own and waits for no facts.
    const own: WorkspaceFile[] = hasGeneratedText(edit)
      ? [{
          path: edit.path,
          language: edit.language,
          source: edit.generatedText,
          ...(await sourceFileFacts(this.#workspaceRoot, edit.path, edit.language, cache, serverGraph, overlay)),
        }]
      : [];
    const directory = this.#recheckedFolder(edit, serverGraph, pass);
    const { files: rechecked, repackaged } = directory === undefined
      ? { files: [], repackaged: [] }
      : await this.#repackagedSources(edit, directory, { packages, cache, serverGraph, overlay });
    const files = [...own, ...rechecked];
    const evaluation = await this.#sendFiles(workspace, edit, files, pass);
    recordSentPackages(packages, edit, files);
    if (pass === undefined) workspace.evictInactive();
    return { evaluation, repackaged };
  }

  /**
   * One apply (`#applyRequest`) of what `#apply` sends for each of `edits`: each text with its facts, the deletions
   * removed, and the applied sources an edit gives other facts (`#recheckedFolder`), each once, none of `edits` again.
   */
  async #applyTogether({ workspace, packages }: PreparedWorkspace, edits: readonly CodeRuleEdit[]): Promise<AppliedTogether> {
    const context = { packages, cache: sourceFactsCache(), serverGraph: workspace.readsServerGraph(), sent: new Set(edits.map(edit => edit.path)) };
    const files: WorkspaceFile[] = [];
    const repackaged = new Map<string, CodeRuleEdit[]>();
    for (const edit of edits) {
      const overlay = overlayOf(edit);
      if (hasGeneratedText(edit))
        files.push({ path: edit.path, language: edit.language, source: edit.generatedText, ...(await sourceFileFacts(this.#workspaceRoot, edit.path, edit.language, context.cache, context.serverGraph, overlay)) });
      repackaged.set(edit.path, await this.#recheckedTogether(edit, files, { ...context, overlay }));
    }
    const evaluation = await this.#applyRequest(workspace, { files, removed: edits.filter(edit => edit.deleted).map(edit => edit.path) });
    for (const edit of edits) recordSentPackages(packages, edit, []);
    for (const file of files) recordSentPackages(packages, { path: file.path, language: file.language }, [file]);
    workspace.evictInactive();
    return { evaluation, repackaged };
  }

  /**
   * The applied sources `edit` gives other facts, put in `files` unless sent already (an edit of the batch, or a source
   * an earlier edit of it repackaged): what `#apply` sends again for it.
   */
  async #recheckedTogether(edit: CodeRuleEdit, files: WorkspaceFile[], context: RecheckContext & { sent: Set<string> }): Promise<CodeRuleEdit[]> {
    const directory = this.#recheckedFolder(edit, context.serverGraph, undefined);
    if (directory === undefined) return [];
    const found = await this.#repackagedSources(edit, directory, context);
    const repackaged: CodeRuleEdit[] = [];
    for (const [index, file] of found.files.entries()) {
      if (context.sent.has(file.path)) continue;
      context.sent.add(file.path);
      files.push(file);
      repackaged.push(found.repackaged[index]!);
    }
    return repackaged;
  }

  async #sendFiles(workspace: NativeCodeRuleDslWorkspace, edit: CodeRuleEdit, files: WorkspaceFile[], pass: SourceFactsCache | undefined): Promise<Evaluation> {
    return await this.#applyRequest(workspace, {
      files,
      removed: edit.deleted ? [edit.path] : [],
      ...(pass !== undefined ? { deferGlobal: true, quiet: true } : {}),
    });
  }

  /**
   * The folder whose applied sources an edit may give other facts, "" for every applied source: a project configuration
   * may be another package's base (`extends`), so its edit rechecks them all. None within a workspace replacement's pass.
   */
  #recheckedFolder(edit: CodeRuleEdit, serverGraph: boolean, pass: SourceFactsCache | undefined): string | undefined {
    if (pass !== undefined) return undefined;
    const manifest = manifestDirectory(edit.path);
    if (manifest !== undefined) return this.#manifestEditFolder(manifest, serverGraph);
    const ignoreFile = ignoreFileDirectory(edit.path);
    if (ignoreFile !== undefined) return ignoreFile;
    if (isModuleConfig(edit.path)) return "";
    return serverGraph ? this.#serverGraphFolder(edit) : undefined;
  }

  /** A source whose own edit is still queued applies with the facts then on disk; resending its older text now would report that text's findings and supersede the edit. */
  #mayRecheck(path: string, edit: CodeRuleEdit, directory: string): boolean {
    return path !== edit.path && !this.#pending.has(path) && (directory === "" || path.startsWith(`${directory}/`));
  }

  #alreadyReported(path: string, facts: string, sent: string): boolean {
    return !this.#unreportedRepackaged.has(path) && facts === sent;
  }

  /** Resend a source whose package changed or whose last change never reached an audit. */
  async #repackagedSources(edit: CodeRuleEdit, directory: string, { packages, cache, serverGraph, overlay }: {
    packages: ReadonlyMap<string, string>; cache: SourceFactsCache; serverGraph: boolean; overlay: SourceOverlay | undefined;
  }): Promise<{ files: WorkspaceFile[]; repackaged: CodeRuleEdit[] }> {
    const files: WorkspaceFile[] = [];
    const repackaged: CodeRuleEdit[] = [];
    for (const [path, sent] of packages) {
      const stored = this.#applied.get(path);
      if (stored === undefined || !this.#mayRecheck(path, edit, directory)) continue;
      const facts = await sourceFileFacts(this.#workspaceRoot, path, stored.language, cache, serverGraph, overlay);
      if (this.#alreadyReported(path, JSON.stringify(facts.package ?? null), sent)) continue;
      const applied = await this.#load(stored);
      if (applied.generatedText === undefined) continue;
      files.push({ path, language: applied.language, source: applied.generatedText, ...facts });
      repackaged.push(applied);
    }
    return { files, repackaged };
  }

  /**
   * The folder of the package naming `next` whose server module graph an edit of a source, or of a file in an `app/`
   * folder, can change; undefined for any other edit, or one whose folder resolves outside the workspace.
   */
  #serverGraphFolder(edit: CodeRuleEdit): string | undefined {
    const binding = loadNativeBinding();
    if (!binding.readsPackageManifests(edit.language) && !inAppFolder(edit.path)) return undefined;
    if (!folderWithinRoot(this.#workspaceRoot, edit.path)) return undefined;
    const facts = binding.nearestPackage(resolve(this.#workspaceRoot, edit.path), this.#workspaceRoot);
    return facts?.dependencies.includes("next") ? facts.folder : undefined;
  }

  /**
   * The folder whose applied sources an edit of the `package.json` in `folder` can change: that folder, or, where a code
   * rule reads Next server module graphs, the enclosing package naming `next`, whose graph a nested package's boundary
   * (created or removed) cuts, unless `folder` resolves outside the workspace.
   */
  #manifestEditFolder(folder: string, serverGraph: boolean): string {
    if (!serverGraph || folder === "" || !folderWithinRoot(this.#workspaceRoot, folder)) return folder;
    const enclosing = loadNativeBinding().nearestPackage(resolve(this.#workspaceRoot, folder), this.#workspaceRoot);
    return enclosing?.dependencies.includes("next") ? enclosing.folder : folder;
  }

  /**
   * Applies `request` in requests of at most `AUDIT_BATCH_FILES` files, cut once a request holds `AUDIT_CHUNK_BYTES`
   * (so under 1 MiB and one more file), as an audit's walk cuts its batches: no request nears the engine's 40 MiB
   * limit, however many sources an edit check sends. The earlier requests defer the global rules and answer nothing
   * (`quiet`); the engine carries the paths they replaced (`carryReplaced`) to the next request that does not defer,
   * here the last, `request`'s own, so its answer covers every source of the apply, global findings included. A
   * request that fails after an earlier one applied leaves the workspace part-applied: it is given up and rebuilt
   * from the applied edits (`#giveUpOn`).
   */
  async #applyRequest(workspace: NativeCodeRuleDslWorkspace, request: ApplyRequest): Promise<Evaluation> {
    const chunks = boundedChunks(request.files);
    const last = chunks.pop()!;
    let applied = 0;
    try {
      for (const [index, files] of chunks.entries()) {
        await this.#applyRetried(workspace, { files, removed: index === 0 ? request.removed : [], deferGlobal: true, quiet: true, carryReplaced: true });
        applied += 1;
      }
      const final: ApplyRequest = { ...request, files: last, removed: applied === 0 ? request.removed : [] };
      return this.#recordApplied(workspace, final, await this.#applyRetried(workspace, final));
    } catch (error) {
      if (applied > 0) this.#giveUpOn(workspace);
      throw error;
    }
  }

  /** One apply of `request` at the workspace's next revision, retried while another apply holds the engine's slot. */
  async #applyRetried(workspace: NativeCodeRuleDslWorkspace, request: ApplyRequest): Promise<WorkspaceResult> {
    const revision = await this.#nextRevision(workspace);
    let backoff = 2;
    while (!this.#closing) {
      try {
        return await this.#applyOnce(workspace, revision, request);
      } catch (error) {
        if (!isWorkspaceBusy(error)) throw error;
        await pause(backoff);
        backoff = Math.min(backoff * 2, 25);
      }
    }
    throw new Error("Policy execution interrupted by session closure");
  }

  /** The revision `workspace`'s next apply takes, recorded as its current one once its storage is attached. */
  async #nextRevision(workspace: NativeCodeRuleDslWorkspace): Promise<number> {
    await this.#workspaceStorage.get(workspace);
    const current = this.#workspaceRevisions.get(workspace);
    // A workspace disposed meanwhile (a superseded replacement) must not be revived in the revision map.
    if (current === undefined) throw new Error("Policy workspace was disposed");
    const revision = current + 1;
    this.#workspaceRevisions.set(workspace, revision);
    return revision;
  }

  /**
   * One apply of `request` at `revision`: inline when it is small and on the session's own workspace, else buffered,
   * and given up past its deadline (`withinEngineDeadline`), so one that never comes back holds no other check.
   */
  async #applyOnce(workspace: NativeCodeRuleDslWorkspace, revision: number, request: ApplyRequest): Promise<WorkspaceResult> {
    const inline = this.#appliesInline(workspace, request) ? workspace.tryApply(JSON.stringify({ revision, ...request })) : undefined;
    const result = inline ?? (await withinEngineDeadline(workspace.applyBufferAsync(encodeCodeRuleWorkspaceRequest({ revision, ...request })), {
      what: request.files.length === 0 ? "evaluating the rules" : `checking ${request.files[0]!.path}${request.files.length > 1 ? ` and ${request.files.length - 1} other file(s)` : ""}`,
      giveUp: () => this.#giveUpOn(workspace),
    }));
    return workspaceResultSchema.parse(JSON.parse(result));
  }

  #appliesInline(workspace: NativeCodeRuleDslWorkspace, request: ApplyRequest): boolean {
    return (
      workspace === this.#workspace?.workspace &&
      !request.deferGlobal &&
      request.files.length <= 1 &&
      (request.files[0]?.source.length ?? 0) < 4_096
    );
  }

  /**
   * The evaluation an apply's `parsed` result gives, stored as `workspace`'s unless `request` defers the global rules. A
   * result that replaced paths keeps the stored findings on every other path.
   */
  #recordApplied(workspace: NativeCodeRuleDslWorkspace, request: ApplyRequest, parsed: WorkspaceResult): Evaluation {
    const failures = withBlindFiles(parsed.evaluation.failures, parsed.blindFiles);
    const applied: Evaluation = { ...parsed.evaluation, status: failsAudit(failures) ? "failed" : "completed", failures };
    if (request.deferGlobal || parsed.replacedPaths == null) {
      if (!request.deferGlobal) this.#workspaceEvaluations.set(workspace, applied);
      return applied;
    }
    const previous = this.#workspaceEvaluations.get(workspace) ?? emptyEvaluation();
    const evaluation = withReplacedPaths(previous, applied, new Set(parsed.replacedPaths));
    this.#workspaceEvaluations.set(workspace, evaluation);
    return evaluation;
  }
  /**
   * Publishes the findings of each revision none of whose edits is still queued or unfinished in a check of several
   * (`#check`), as soon as the last of them is recorded: an edit of another call or a walk still queued holds
   * back none of them, so a recorded finding rides the session's next boundary. A tool call's edits go out together,
   * except one still being stored (`#store` spools it to disk) when the evaluator ends the others: its findings follow
   * in a steer of their own.
   */
  async #publishReady(): Promise<void> {
    const ready = this.#takeReady();
    for (const [index, [revision, byPath]] of ready.entries()) {
      try {
        await this.#publishRevision(revision, byPath);
      } catch (error) {
        // One edit can release several files' findings. Keep every unsent file, not just the one ending now.
        for (const [path, violations] of byPath) {
          if (violations.some(item => steers(item.mode))) this.#deferPublication(path, revision);
        }
        // The revisions after it were never tried: ready again, for the publish that follows the failure's record.
        for (const [later, paths] of ready.slice(index + 1)) this.#readyViolations.set(later, paths);
        throw error;
      }
    }
  }

  /** The findings `revision` holds for the sources it still speaks for, as the answer and, steering, as a steer. */
  async #publishRevision(revision: number, byPath: ReadonlyMap<string, CodeRuleViolation[]>): Promise<void> {
    for (const [path, violations] of byPath) {
      if (this.#versions.get(path) === revision) continue;
      this.#markUnreported(path, revision);
      if (violations.some(item => steers(item.mode))) this.#deferPublication(path, revision);
    }
    const current = [...byPath].filter(([path]) => this.#versions.get(path) === revision);
    if (current.length === 0) return;
    const violations = current.flatMap(([, pathViolations]) => pathViolations);
    const mode = this.#readyModes.get(revision) ?? this.#mode;
    this.#readyModes.delete(revision);
    this.#answerWith(revision, violations, mode);
    await this.#publish(revision, current.map(([path]) => path), violations, mode, { kind: "edit" }, true);
  }

  /**
   * The ready revisions none of whose edits is still queued or unfinished in a check of several, in the order they
   * became ready, taken from the ready map.
   */
  #takeReady(): [number, Map<string, CodeRuleViolation[]>][] {
    const queued = this.#pending.revisions();
    for (const stored of this.#unfinished.keys()) queued.add(stored.revision);
    const ready = [...this.#readyViolations].filter(([revision]) => !queued.has(revision));
    for (const [revision] of ready) this.#readyViolations.delete(revision);
    return ready;
  }

  /** What `#response` answers with: the findings of the newest revision published, as when revisions went out in order. */
  #answerWith(revision: number, violations: CodeRuleViolation[], mode: AuditMode): void {
    if (revision < this.#reportableRevision) return;
    this.#reportableRevision = revision;
    this.#reportableViolations = violations;
    this.#responseMode = mode;
  }

  /**
   * Where each rule of a steer comes from, as the workspace's provenance records it (its `.rerail` rules' included),
   * with the title its document gives it: what the person's line names it by.
   */
  #steerSourceOf(): SteerSourceOf {
    const provenance = this.#workspace?.provenance ?? this.#catalog.provenance();
    const codeRules = this.#workspace?.codeRules ?? this.#catalog.snapshot().codeRules;
    return steerSourceOf(
      [...provenance, ...this.#catalog.snapshot().rerailRules.map(rule => rule.provenance)],
      ruleId => codeRules.find(rule => rule.id === ruleId)?.title,
    );
  }

  /** Marks a published preimage unreported when its steer was skipped or discarded before queueing. */
  #markUnreported(path: string, revision: number): void {
    const entry = this.#unreported.get(path);
    if (entry !== undefined && entry.published && entry.revision === revision) {
      this.#unreported.set(path, { base: entry.base, written: entry.written, published: false });
    }
  }

  async #publish(
    revision: number,
    sourceScope: readonly string[],
    violations: readonly CodeRuleViolation[],
    mode: AuditMode,
    trigger: SteerTrigger,
    generatedEdit = false,
  ): Promise<void> {
    const sessionId = this.#sessionId;
    if (sessionId === undefined || !this.#steersNow(mode, revision, sourceScope)) {
      if (mode === "steer") this.#markAllUnreported(sourceScope, revision);
      return;
    }
    const sourceOf = this.#steerSourceOf();
    const outcome = await deliverSteer(this.#steerTarget(sessionId), { revision, sourceScope, violations, trigger, sourceOf, generatedEdit, lane: "native" });
    if (outcome === "discarded") this.#markAllUnreported(sourceScope, revision);
  }

  #deferPublication(path: string, revision: number): void {
    const stored = this.#applied.get(path);
    if (stored?.revision === revision) this.#deferEdit(path, stored);
  }

  #markAllUnreported(sourceScope: readonly string[], revision: number): void {
    for (const path of sourceScope) this.#markUnreported(path, revision);
  }

  /** Whether a steer goes out for `revision` of `sourceScope` in `mode`: the session is open, steering, and nothing newer came. */
  #steersNow(mode: AuditMode, revision: number, sourceScope: readonly string[]): boolean {
    return !this.#closing && mode === "steer" && !this.#superseded(revision, sourceScope);
  }

  /** Whether a newer revision of the edit's sources, or of the whole workspace for an edit with none, came since `revision`. */
  #superseded(revision: number, sourceScope: readonly string[]): boolean {
    if (sourceScope.length === 0) return revision < this.#revision;
    return sourceScope.some((path) => (this.#versions.get(path) ?? 0) > revision);
  }

  /** Where this checkout's steers for `sessionId` go. */
  #steerTarget(sessionId: string): SteerTarget {
    return {
      sessionId,
      delivery: this.#steerDelivery,
      workspaceRoot: this.#workspaceRoot,
      presentPath: this.#presentPath,
      steerShell: this.#steerShell,
    };
  }

  #response(revision: number): CodeRuleResponse {
    const violations = this.#reportableViolations;
    return {
      revision,
      violations: violations.map(violation => this.#presented(violation)),
      failures: [...this.#evaluation.failures, ...this.#readFailures.values()].map(item => this.#presented(item)),
      disposition: this.#responseMode === "steer" && violations.some((violation) => steers(violation.mode))
        ? "steer"
        : "continue",
    };
  }

  /** A violation or failure with its path as the session sees it; audit records keep the workspace-relative path. */
  #presented<T extends { path?: string | undefined }>(item: T): T {
    return item.path === undefined ? item : { ...item, path: this.#presentPath(item.path) };
  }

  #record(operation: () => void): void {
    try {
      operation();
    } catch (error) {
      process.stderr.write(`rerail: policy execution recording failed: ${errorMessage(error)}\n`);
    }
  }

  #startAudit(
    scope: AuditScope,
    mode: AuditMode,
    revision: number,
    paths: string[],
    prepared: PreparedWorkspace | null | undefined = this.#replacement ?? this.#workspace,
    provenance: readonly AuditRuleProvenance[] = prepared?.provenance ?? this.#catalog.provenance(),
    origin: AuditOrigin = "ongoing",
    attributed: AuditAttributed = {},
  ): string | undefined {
    if (this.#closing && prepared !== null) return undefined;
    let auditId: string | undefined;
    this.#record(() => {
      auditId = this.#audits.start({
        sessionId: this.#sessionId!,
        ...attributed,
        workspaceRoot: this.#workspaceRoot,
        scope,
        mode,
        origin,
        catalogRevision: prepared === null ? null : (prepared?.version ?? this.#catalog.status.version),
        ruleRevisions: prepared === null ? [] : provenance.map(({ ruleId, revision }) => ({ ruleId, revision })),
        revision,
        paths,
        ruleProvenance: prepared === null ? [] : [...provenance],
      });
      if (this.#closing) this.#audits.finish(auditId, { status: "interrupted", violations: [], failures: [] });
      else this.#runningAudits.add(auditId);
    });
    return auditId;
  }
  #ensureStoredAudit(
    stored: StoredEdit,
    path: string,
    provenance: readonly AuditRuleProvenance[],
  ): string | undefined {
    if (stored.auditId === undefined) {
      const auditId = this.#startAudit(stored.scope, stored.mode, stored.revision, [path], undefined, provenance, undefined, stored.attributed);
      if (auditId !== undefined) stored.auditId = auditId;
    }
    return stored.auditId;
  }
  #finishAudit(
    auditId: string | undefined,
    status: AuditResult["status"],
    violations: CodeRuleViolation[],
    failures: AuditFailure[],
    unlistedFailureCount = 0,
  ): void {
    if (auditId === undefined) return;
    this.#runningAudits.delete(auditId);
    if (!this.#closing) {
      const unlisted = unlistedFailureCount > 0 ? { unlistedFailureCount } : {};
      this.#record(() => this.#audits.finish(auditId, { status, violations: violations, failures, ...unlisted }));
    }
  }
  #recordImmediate(
    scope: AuditScope,
    mode: AuditMode,
    revision: number,
    paths: string[],
    failures: AuditFailure[],
    attributed: AuditAttributed = {},
  ): void {
    this.#finishAudit(this.#startAudit(scope, mode, revision, paths, undefined, undefined, undefined, attributed), "failed", [], failures);
  }
  #trackAudit(task: Promise<unknown>, generatedEdit = false): void {
    this.#scopeAudits.add(task);
    if (generatedEdit) this.#generatedEditAudits.add(task);
    void task.then(
      () => {
        this.#scopeAudits.delete(task);
        this.#generatedEditAudits.delete(task);
      },
      (error) => {
        this.#scopeAudits.delete(task);
        this.#generatedEditAudits.delete(task);
        process.stderr.write(`rerail: policy diagnostic failed: ${errorMessage(error)}\n`);
      },
    );
  }
  async #store(
    edit: CodeRuleEdit,
    revision: number,
    scope: AuditScope,
    mode: AuditMode,
    attributed: AuditAttributed,
  ): Promise<StoredEdit> {
    const bytes = Buffer.byteLength(edit.generatedText ?? "") + Buffer.byteLength(edit.previousText ?? "");
    const metadata = { language: edit.language, revision, scope, mode, attributed, references: 1, auditId: undefined };
    if (this.#pendingBytes + bytes <= MAX_PENDING_BYTES) {
      this.#pendingBytes += bytes;
      return { edit, bytes, ...metadata };
    }
    this.#spoolDirectory ??= await mkdtemp(join(tmpdir(), "rerail-policy-"));
    const spool = join(this.#spoolDirectory, `${++this.#spoolSequence}.json`);
    await writeFile(spool, JSON.stringify(edit), { mode: 0o600 });
    return { spool, bytes: 0, ...metadata };
  }
  async #load(stored: StoredEdit): Promise<CodeRuleEdit> {
    if (stored.edit !== undefined) return stored.edit;
    const { path, language, ...fields } = storedEditSchema.parse(JSON.parse(await readFile(stored.spool!, "utf8")));
    return { path, language, ...Object.fromEntries(Object.entries(fields).filter(([, value]) => value !== undefined)) };
  }
  #release(stored: StoredEdit): void {
    if (--stored.references !== 0) return;
    this.#pendingBytes -= stored.bytes;
    if (stored.spool === undefined) return;
    const removal: Promise<void> = rm(stored.spool, { force: true })
      .catch((error) => {
        if (!this.#closing)
          this.#recordImmediate(
            this.#scope,
            this.#mode,
            stored.revision,
            [],
            [failure("spool", "adapter-error", errorMessage(error), undefined, "persistence")],
          );
      })
      .finally(() => this.#spoolRemovals.delete(removal));
    this.#spoolRemovals.add(removal);
  }
}
