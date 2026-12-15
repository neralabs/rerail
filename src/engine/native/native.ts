import { createRequire } from "node:module";
import { existsSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { PACKAGE_ROOT, RERAIL_PACKAGE_NAME } from "../package-root.js";
import { installedKernelsDirectories } from "./gpu-kernels.js";
import type { MatchOperator, SampleBoundary, SampleSource } from "../catalog/rule-schema.js";
import type { EngineGitExit, EngineGitRun, EngineStartedGit } from "../git-start.js";
import type { CodeRuleSourceSpan } from "../code-rule/code-rule.js";

export interface NativeHealth {
  ok: boolean;
  kernelVersion: string;
}

export interface ModelFingerprint {
  modelId: string;
  revision: string;
  dimensions: number;
  weightsSha256: string;
  tokenizerSha256: string;
  kernelFormatVersion: number;
}

/** What `verifyModelFiles` found: `problem` and `file` are absent where every file matches `manifest.json`. */
export interface NativeModelCheck {
  problem?: "missing" | "unreadable" | "invalid-manifest" | "checksum-mismatch" | null;
  file?: string | null;
}

export interface NativeRuleInput {
  id: string;
  /** Similarity rules only: the text samples are compared against. */
  reference?: string | undefined;
  operator?: MatchOperator | undefined;
  threshold?: number | undefined;
  /** Structural rules only: the rule's `match` condition as JSON. */
  conditions?: string | undefined;
  source: SampleSource | "tool:*";
  boundary: SampleBoundary;
  minimumTokens: number;
}

export interface NativeSample {
  source: SampleSource;
  boundary: SampleBoundary;
  text: string;
  /** A tool call's arguments as JSON; absent for every other sample, tool results included. */
  input?: string | undefined;
}

/** Similarity facts are present only on a `similarity` match; a structural match computes none. */
export interface NativeMatch {
  ruleId: string;
  kind: "similarity" | "structural";
  similarity?: number;
  operator?: MatchOperator;
  threshold?: number;
  tokenCount?: number;
}

export interface CompileSummary {
  count: number;
  dimensions: number;
}
export interface NativeMemoryProfile {
  allocator: {
    allocatedBytes: number;
    activeBytes: number;
    residentBytes: number;
    mappedBytes: number;
    retainedBytes: number;
  };
  workerPool: { threads: number };
}

export interface NativeConversationEngine {
  fingerprint(): ModelFingerprint;
  embedTexts(texts: string[]): Float32Array[];
  tokenCounts(texts: string[]): number[];
  fitTexts(texts: string[], maximumTokens: number, overflow: "truncate-start" | "truncate-end" | "reject"): string[];
  replaceRules(rules: NativeRuleInput[]): CompileSummary;
  upsertRules(rules: NativeRuleInput[]): CompileSummary;
  removeRules(ids: string[]): number;
  matchText(sample: NativeSample): NativeMatch[];
}

export interface NativeConversationEngineConstructor {
  load(modelPath: string, maxInputTokens: number): NativeConversationEngine;
}
export type CodeRuleDslSourceFormat = "json" | "yaml";
export type CodeRuleDslEvaluationMode = "decision" | "report";

export interface NativeCompiledCodeRuleDsl {
  /** Diagnostic availability depends on the installed addon version. Uses the normal compiler. */
  candidateFrontierAudit?(): string;
  canonicalJson(): string;
  /** Whether a repository-relative path is inside the code rule's scope; the matcher evaluation uses. */
  inScope(path: string): boolean;
  digest(): string;
  requiredCapabilitiesJson(): string;
  evaluate(snapshotJson: string, mode: CodeRuleDslEvaluationMode): string;
  openEditor(snapshotJson: string): NativeCodeRuleDslEditor;
  /** Whether the code rule reads `file.package.serverGraph`, so hosts send `package.serverGraph`. */
  readsServerGraph(): boolean;
  /** Whether the code rule reads text: some clause, however nested, is a `regex` or `file` query, so files no language lists are read for it. */
  readsText(): boolean;
  /**
   * Whether a finding of the code rule in one file can depend on another file's text: a clause the engine evaluates over
   * many files (any but a `regex`, `ast` or `file` forbid, and an `llm` clause, which reads no file), a `calls` or
   * `importTarget` term, or a `report_when` gate.
   * The engine routes each clause by the same predicates, so the answer cannot drift from what it evaluates.
   */
  readsOtherFiles(): boolean;
}

export interface NativeCodeRuleDslEditor {
  evaluate(mode: CodeRuleDslEvaluationMode): string;
  applyEdit(editJson: string, mode: CodeRuleDslEvaluationMode): string;
}

/**
 * What a storage attach did. No store attaches where Git cannot describe the workspace; `reason` then says why, unless
 * the root is simply outside any Git repository.
 */
export interface NativeStorageAttachment {
  attached: boolean;
  reason?: string;
  cacheUnavailable?: boolean;
  /** Wall time the attach spent discovering the Git checkout (0 if it did not get that far). */
  discoveryMilliseconds: number;
  /** Wall time the attach spent opening the store and publishing the checkout's snapshot (0 if that phase did not run). */
  publicationMilliseconds: number;
}

/**
 * The names `enableStorageAsync` keeps out of the content store (`SENSITIVE_FILE_NAMES` and `SENSITIVE_FOLDER_NAMES`
 * in path-boundary.ts): `files` match a path's last segment and `folders` any segment on the way, as `sensitiveByName`
 * reads them.
 */
export interface NativeSecretNames {
  files: readonly string[];
  folders: readonly string[];
}

/**
 * The bytes of violations a host reads a whole result in per `resultPageAsync` page. Small, since a page is held three
 * times while it is read (the JSON, its parse, its validated copy) and V8 keeps what it grew to: 256 KiB pages read
 * django's 15.5k violations (6.8 MB) with 40 MiB less peak RSS than one 8 MiB page.
 */
export const RESULT_PAGE_BYTES = 256 * 1024;

export interface NativeCodeRuleDslWorkspace {
  /**
   * Attaches the content store at `storePath` (see `contentStorePath`) to the repository containing `root`; the
   * binding never chooses a store itself and refuses an empty path. A file `secretNames` names is evaluated but never
   * written to the store (not its source, syntax trees or results): it stays in the workspace's memory instead.
   */
  enableStorageAsync(root: string, storePath: string, secretNames: NativeSecretNames, analysis?: NativeAnalysisScopeRun, generation?: number, home?: string, expectedStore?: string): Promise<NativeStorageAttachment>;
  /**
   * `placement`, when given, is a JSON `CodeRulePlacement` (repository-model.ts): this workspace runs the code rule per folder
   * at the entry's mode (`null` is off there), and a linter's suppression comment silences its violations there unless the
   * entry's `suppressions` is `"ignore"` (omitted is `"honour"`); omitted, the code rule runs wherever its scope matches at
   * its own mode and honours suppression comments.
   */
  addCodeRule(compiled: NativeCompiledCodeRuleDsl, placement?: string): void;
  acceptsPath(path: string): boolean;
  /** Whether `path` is in the scope of a code rule that reads text (as `acceptsPath`, over those rules only): an unlisted file is read only then. */
  acceptsTextPath(path: string): boolean;
  /** Whether a code rule reads `file.package.serverGraph`, so hosts send `package.serverGraph`. */
  readsServerGraph(): boolean;
  /**
   * Whether a code rule has an AST clause in a family whose files read their nearest `package.json` (ECMA), so
   * `package.json` and `tsconfig`/`jsconfig` edits change what it evaluates.
   */
  readsPackageManifests(): boolean;
  tryApply(requestJson: string): string | null;
  applyAsync(requestJson: string): Promise<string>;
  applyBufferAsync(request: Buffer): Promise<string>;
  /** One bounded chunk of a repository index over the attached Git worktree; call until `done`. */
  enableRevisionStorageAsync(source: NativeGitRevisionSource, storePath: string, secretNames: NativeSecretNames, analysis?: NativeAnalysisScopeRun): Promise<NativeStorageAttachment>;
  indexRepositoryAsync(options: NativeRepositoryIndexOptions): Promise<string>;
  /** Records the current revision as reusable in the content store, off the JS thread. */
  completeStorageRevisionAsync(): Promise<void>;
  retainAnalysisScopeAsync(): Promise<void>;
  memoryProfile(): string;
  /** One page of ordered results, computed off the JS thread; the last page releases the result index. */
  resultPageAsync(cursor: number, maximumBytes: number, includeMatchText?: boolean): Promise<string>;
  evictInactive(): boolean;
  /** A snapshot-qualified reference to the deepest node spanning exactly the range, or null. */
  nodeReference(path: string, startByte: number, endByte: number): string | null;
  /** The referenced node as JSON; throws when the reference's file version is no longer current. */
  resolveNodeReference(reference: string): string;
  setDocumentResidencyLimit(bytes: number): void;
  /**
   * The absolute folder on disk the workspace's paths are relative to: `importTarget` resolution reads the files below
   * it the workspace does not hold (installed packages, files outside every scope), and nothing above it. Without one,
   * targets resolve among the files the workspace holds.
   */
  setRoot(root: string): void;
  setScanFingerprintPrefix(prefix: string): void;
  close(): void;
}

export type GitPathSkipReason = "absent" | "symlink" | "gitlink" | "not-directory" | "unsupported-mode";
export interface GitPathIdentity { encoding: "utf8" | "hex"; value: string }

/** One pinned Git tree, with its optional commit and source selection. */
export interface NativeGitRevisionSource {
  restrictPaths(paths: string[]): void;
  setSourceLanguages(json: string): void;
  readonly tree: string;
  readonly commit: string | null;
  containsPath(path: string): boolean;
  pathStatus(path: string): { status: "selected" | GitPathSkipReason; mode?: number };
  invalidPaths(): string[];
  sourceFailures(): { path: string; message: string; pathIdentity: GitPathIdentity }[];
  /** Legacy nullable shorthand for a read with a 32,000,000-byte limit. */
  readSource(path: string): Buffer | null;
  /** A required Git object that is unavailable or corrupt raises an error. */
  readSourceChecked(path: string, limit: number): { status: "ok"; bytes: Buffer } | { status: "absent" } | { status: "too-large" };
  /** A missing directory gives no entries. An unreadable object throws. */
  readDirectory(path: string): { name?: string; nameBytes?: Buffer; mode: number }[] | null;
  /** A file above the byte limit gives no result. A read failure throws. */
  readFile(path: string, limit: number): Buffer | null;
  /** Release pinned Git directory and repository handles immediately instead of waiting for GC. */
  close?(): void;
}

export interface NativeRepositoryIndexOptions {
  maxFiles: number;
  maxSourceBytes: number;
  maxFileBytes: number;
  ignoredDirectories: string[];
  /** The file label of each evaluated extension, keyed lowercase with its dot (`.py` → `python`). */
  sourceLanguages: Record<string, string>;
  /** The file label of each file evaluated by its whole name, keyed lowercase (`.npmignore` → `text`); wins over `sourceLanguages`. */
  sourceNames?: Record<string, string>;
  /** Folders below the workspace root that are checkouts judged by their own rules: not walked, only reported. */
  nestedCheckouts: string[];
  /** Leave out what Git ignores (nested `.gitignore`s, `.git/info/exclude`, `core.excludesFile`); never a tracked file. */
  followGitignore: boolean;
  paths?: string[];
}

/**
 * What Rerail's Git reports about the config files it reads outside any repository (`git-access.ts` asks it): `git var
 * GIT_CONFIG_SYSTEM`, absent on a Git before 2.42 or where it failed; and `git config --list --show-origin --show-scope
 * -z --name-only --no-includes` outside any repository, absent where it failed.
 */
export interface NativeGitInstallation {
  systemConfig?: string;
  configOrigins?: string;
}

/**
 * The process's one owner of the engine's in-process Git reads. Made from what Rerail's Git reported, it names the
 * config files that Git reads to every read in the process, so the engine starts no Git of its own to find them.
 */
export interface NativeGitAccess {
  /** The system config file the engine's reads take, as Rerail's Git named it; null where it named none. */
  readonly systemConfig: string | null;
  /** A config file the reads take besides the system one (Apple Git's); null where there is none. */
  readonly installationConfig: string | null;
  /**
   * Git's exclude stack for the worktree around `root`, re-reading the index as it changes; null outside any Git
   * worktree. Throws where Git refuses the repository (another user's, outside `safe.directory`; a config file Git
   * cannot parse), as it does where the rules cannot be read.
   */
  openGitIgnoreMatcher(root: string): NativeGitIgnoreMatcher | null;
}

/** Git's exclude stack for paths below the root it was opened for; see `NativeGitAccess.openGitIgnoreMatcher`. */
export interface NativeGitIgnoreMatcher {
  /**
   * Whether Git ignores `relativePath` (to the matcher's root, `/`-separated): `git check-ignore`'s answer, so a tracked
   * path, or a folder holding one, never is. `isDirectory` lets directory-only patterns (`build/`) match. Paths outside
   * the worktree are never ignored. Throws when an ignore file on the way cannot be read.
   */
  ignored(relativePath: string, isDirectory: boolean): boolean;
  /**
   * The pattern that makes Git ignore `relativePath` (as for `ignored`), as `git check-ignore -v` names it: the file it
   * was read from (absolute; absent when it came from no file), its line there, and the pattern. A path under an
   * ignored folder names the folder's pattern. Null when Git does not ignore it; throws as `ignored` does.
   */
  ignoredBy(relativePath: string, isDirectory: boolean): NativeGitIgnoreMatch | null;
  /**
   * Whether a matcher opened now at this root would read the rules this one read: the configuration, read again as Git
   * reads it (the system, global and repository files, their includes and conditions), chooses the same excludes file
   * and pattern case, and the root `.gitignore`, `info/exclude` and the excludes file are as this matcher read them.
   * When it would, each folder's `.gitignore` is read again as the next path enters the folder.
   */
  sourcesUnchanged(): boolean;
}

/** A pattern of Git's exclude stack that ignores a path (`NativeGitIgnoreMatcher.ignoredBy`). */
export interface NativeGitIgnoreMatch {
  source?: string | null;
  line: number;
  pattern: string;
}

/**
 * An ECMA file's `package`: what the engine reads of its nearest `package.json`. `folder` is the manifest's directory
 * below the workspace root (`""` at the root); `type` is `unset` for a manifest without a valid one; `bin` holds the
 * `bin` targets relative to `folder`; `nodeVersion` the configured Node range (`engines.node`, else
 * `devEngines.runtime`'s `node` entry), a valid npm range (a `package` with any other is malformed); `dependencies`
 * every dependency name of any kind; `jsxImportSource` the `compilerOptions.jsxImportSource` of the `tsconfig.json`
 * (else `jsconfig.json`) beside it; `private` is `true` where the manifest's `private` is. `serverGraph`, which a host
 * sends only where a code rule reads it and the manifest names `next`, is whether the file is in its Next app's server
 * module graph (`serverGraphAsync` below). `published`, the file's own fact (`packageFacts` sends it, `nearestPackage`
 * does not), is whether npm publishes the file, as eslint-plugin-n reads the manifest's `files` and `main` and its
 * folder's `.npmignore`, else (without `files`) its `.gitignore`.
 */
export interface NativePackageFacts {
  folder: string;
  type: "module" | "commonjs" | "unset";
  bin: string[];
  nodeVersion?: string;
  dependencies: string[];
  jsxImportSource?: string;
  private?: boolean;
  serverGraph?: boolean;
  published?: boolean;
}

/** One walk's `packageFacts` for the files below the root it was opened for, each manifest and ignore file read once. */
export interface NativePackageFactsReader {
  facts(label: string, absolute: string): NativePackageFacts | null;
}

/**
 * A workspace request. A file without a `package` that the engine reads manifests for gets the nearest `package.json`
 * among the workspace's files (a `{ path: ".../package.json", language: "json", source }` entry, sent in any request).
 * `carryReplaced`, with `deferGlobal`, has the engine report this request's paths, global findings included, in the
 * answer of the next request that does not defer.
 */
export function encodeCodeRuleWorkspaceRequest(request: {
  revision: number;
  files: ReadonlyArray<{ path: string; language: string; source: string; module?: string | string[]; package?: NativePackageFacts }>;
  removed: readonly string[];
  deferGlobal?: boolean;
  quiet?: boolean;
  carryReplaced?: boolean;
}): Buffer {
  // Each source is encoded once, straight into the request: no per-source Buffer, no concatenation.
  const sourceBytes = request.files.map((file) => Buffer.byteLength(file.source, "utf8"));
  const metadata = Buffer.from(
    JSON.stringify({
      revision: request.revision,
      files: request.files.map((file, index) => ({
        path: file.path,
        language: file.language,
        sourceBytes: sourceBytes[index]!,
        ...(file.module === undefined ? {} : { module: file.module }),
        ...(file.package === undefined ? {} : { package: file.package }),
      })),
      removed: request.removed,
      deferGlobal: request.deferGlobal ?? false,
      quiet: request.quiet ?? false,
      carryReplaced: request.carryReplaced ?? false,
    }),
    "utf8",
  );
  const length = 12 + metadata.byteLength + sourceBytes.reduce((sum, bytes) => sum + bytes, 0);
  const encoded = Buffer.allocUnsafe(length);
  encoded.write("RERAILB1", 0, "ascii");
  encoded.writeUInt32LE(metadata.byteLength, 8);
  let offset = 12 + metadata.copy(encoded, 12);
  for (const [index, file] of request.files.entries()) offset += encoded.write(file.source, offset, sourceBytes[index]!, "utf8");
  if (offset !== length) throw new Error("workspace request sources did not encode to their measured length");
  return encoded;
}

export type NativeCodeRuleDslWorkspaceConstructor = new () => NativeCodeRuleDslWorkspace;

export interface NativeCodeRuleDslRuntimeConstructor {
  /** Canonical CPython facts for a whole document demand batch; source is never executed. */
  pythonAstBatch(documentsJson: string): string;
  compile(source: string, format: CodeRuleDslSourceFormat, capabilitiesJson: string): NativeCompiledCodeRuleDsl;
  /**
   * `compile` on a thread of Node's worker pool, so the JS thread runs other work while a rule compiles. An engine built
   * before it lacks it.
   */
  compileAsync?(source: string, format: CodeRuleDslSourceFormat, capabilitiesJson: string): Promise<NativeCompiledCodeRuleDsl>;
  /**
   * The tests the `.rerail` files under `pathsJson` (a JSON array of files and directories) carry, each run: a JSON array of
   * `NativeRrTestResult` (`rerail-engine test-rr`).
   */
  testRr(pathsJson: string, filter?: string | null): string;
  /**
   * Each `.rerail` file of `pathsJson` (a JSON array of paths) read with its includes and checked, nothing run: a JSON
   * array of `RrDescription`. A file that does not read or check is a row with its error; it never throws for one.
   */
  describeRr(pathsJson: string): string;
  /** The policies of `requestJson` (a JSON `RrRunRequest`) run over its root, off the JavaScript thread: a JSON `RrRunResult`. */
  runRr(requestJson: string): Promise<string>;
}

/** What a `.rerail` rule file states of itself, as the engine reads it (`describeRr`). */
export type RrDescription =
  | {
      path: string;
      ok: true;
      id: string;
      revision: number;
      description: string | null;
      /** The words of its `.tags` lines, in order; omitted by engine builds before tags. Core checks them (`RULE_TAGS`). */
      tags?: string[];
      mode: "block" | "steer" | "log";
      language: string | null;
      /** Optional `.engine "<semver>"` header declared by the rule or its includes (highest version), or null when omitted. */
      engine?: string | null | undefined;
      /** Non-null warning when `.engine` targets an older Rerail engine than the running build. */
      engineWarning?: string | null | undefined;
      /**
       * Whether every finding of this policy for an edited file depends only on that file (plus options and repository
       * settings): running it with `inputFiles: [file]` produces identical findings to running over the whole checkout.
       * Omitted by older engine builds (treated as false).
       */
      fileLocal?: boolean | undefined;
      /**
       * The files it reads, as its run selects them: `text` names those read as text whatever their language. `calls`:
       * of a rule that reads tool calls, the calls a finding of it can be at in a run given one call (one of `tools`, with
       * one of `inputs` among its string arguments; null leaves either open); null for one that reads files.
       */
      scope: { include: string[]; exclude: string[]; text: string[]; toolCalls: boolean; calls: { tools: string[] | null; inputs: string[] | null } | null };
      /** The codes its findings can have, sorted. */
      codes: string[];
      /** How many `.test` blocks it holds. */
      tests: number;
      /** Its `.test` blocks as they are written (`RrTestCase`); none when they do not read. Omitted by older engine builds. */
      cases?: RrTestCase[] | undefined;
      /**
       * Each `.violation`, in the order its `violation` rules come: its name, the code its findings carry (a rule
       * whose code is a column does not describe), its message template as written (null for none), its `suppress` lines (the
       * linter's comments that silence it: the tool and its rule names) and the fix relations its `fix` lines offer.
       * `code` and `message` are omitted by older engine builds.
       */
      violations: { name: string; code?: string | undefined; message?: string | null | undefined; suppress: { tool: string; rules: string[] }[]; fixes: string[] }[];
      /** The options it takes: the names its rules read `option` and `option_item` by, sorted. Nothing declares them. */
      options: string[];
      /** Of `options`, those it reads by `option_item` alone: it reads their value only as a list's items, so a value that is no list reaches it as nothing. */
      listOptions: string[];
      /** Whether it reads an option by a name its own facts do not give, so `options` cannot list every name it takes. */
      anyOption: boolean;
      /** The names of a run's own settings, which share the object a run's option values come in: no option takes one. */
      runSettings: string[];
      /**
       * What the rule states an option of it takes (core.rerail's `option_takes` facts): a value whose JSON text the
       * regex `pattern` matches whole, `what` saying which in words. Any other value of that option is refused.
       */
      optionTakes: { name: string; pattern: string; what: string }[];
      /** The rule file, then each file it includes: canonical path and the SHA-256 (hex) of its bytes. */
      files: { path: string; sha256: string }[];
    }
  | { path: string; ok: false; error: string };

/**
 * One `.test` of a `.rerail` file as the engine reads it, its fixture sets merged in: its name, whether it lists every
 * finding its run has (`exactly`), its fixture files (`text` null for one read from a file beside the rule, which a
 * published pack leaves out), the tool calls its run is given, and its finding expectations (`.expect [no] CODE [at
 * "path"[:line[:column]]]`; `code` null for `_`, and what is left out matches any). Row and count expectations are
 * left out.
 */
export interface RrTestCase {
  name: string;
  exactly: boolean;
  fixtures: { path: string; text: string | null }[];
  calls: { tool: string; input: Record<string, unknown> }[];
  expects: { negated: boolean; code: string | null; path: string | null; line: number | null; column: number | null }[];
}

/** A coding agent's tool call as a `.rerail` run is given it: its id, the tool's name and its arguments. */
export interface RrToolCall {
  id: string;
  tool: string;
  input: Record<string, unknown>;
}

/** A `runRr` request: the policies (absolute paths) over the corpus at `root`, written into the empty directory `out`. */
export interface RrRunRequest {
  root: string;
  policies: string[];
  out: string;
  /** Root-relative files the run reads alone; omitted: the whole corpus. */
  inputFiles?: string[];
  /** Option values by policy (its absolute path, as in `policies`): a policy not named runs with no option set. */
  options?: Record<string, Record<string, unknown>>;
  /** The tool calls a `.scope tool_calls` policy reads (decision 0721); a finding of one is at its call, in no file. */
  toolCalls?: RrToolCall[];
}

/** A finding of a `.rerail` run. `span` has `CodeRuleViolation.span`'s bases; null only for a finding in no file. */
export interface RrFinding {
  policy: string;
  clause: string;
  code: string;
  message: string;
  path: string;
  line: number;
  span: CodeRuleSourceSpan | null;
  tag: string | null;
  parameters: Record<string, string>;
  /** The finding's first fix whose edits all apply, as one replacement: `text` replaces `span`. Null for none. */
  fix: { span: CodeRuleSourceSpan; text: string } | null;
}

/** A `runRr` result. A failure's `policy` is the path of the policy whose run failed; the others ran without it. */
export interface RrRunResult {
  findings: RrFinding[];
  failures: { policy: string | null; message: string }[];
  /** The files the largest of the run's runs read. */
  files: number;
  /** A session's run (`NativeRrSession.run`) only: the corpus's files as its start listed them. */
  paths?: string[];
}

/**
 * An engine session's `.rerail` runs (`RrSession`): each a `runRr` request, run as a run of the session, which parses and
 * evaluates again only the files changed since its last run and reruns only the cross-file strata their changes reach.
 */
export interface NativeRrSession {
  /** `runRr` of `requestJson`, as a run of this session, off the JavaScript thread: a JSON `RrRunResult`. */
  run(requestJson: string): Promise<string>;
  /** Release this output's records even if its files are still on disk. */
  retireOutput(directory: string): Promise<void>;
}

/** One test of a `.rerail` file, as `testRr` reports it. */
export interface NativeRrTestResult {
  file: string;
  test: string;
  line: number;
  status: "pass" | "fail";
  /** Each failed `.expect`, with its line and what the run had instead. */
  failures: string[];
  /** The run's findings, as keys: `code at "path":line`. */
  findings: string[];
}

/** A policy document for the first slice: its name (the file stem), source and format. */
export interface NativeSlicePolicy {
  name: string;
  source: string;
  format: CodeRuleDslSourceFormat;
}

/** An editor's unsaved source for `path` (relative to the directory, `/` separators); the file may not exist yet. */
export interface NativeSliceBuffer {
  path: string;
  source: string;
}

/**
 * The first slice over one content store (docs/final-shape/06-first-slice.md): the pack's lowered Python `ast`
 * clauses, kept between runs. `audit` and `apply` return JSON: `findings` ({rule, code, path, line}), `coverage`
 * ({rule, path, coverage, reason?}), `evaluated` paths, `rerun` derivations and the `changed` families.
 */
export interface NativeCodeRuleSlice {
  clauses(): number;
  /**
   * A cold audit of `scope` at `directory` as `observer` sees it: `"directory"` (default, the working tree's
   * snapshot, with `buffers` over it) or `"head"` (the `HEAD` tree of its Git checkout; no buffers).
   */
  audit(scope: string, directory: string, observer?: "directory" | "head" | null, buffers?: NativeSliceBuffer[] | null): string;
  /** `scope` at `directory` as `observer` sees it, evaluating only the documents that changed since the last run. */
  apply(scope: string, directory: string, observer?: "directory" | "head" | null, buffers?: NativeSliceBuffer[] | null): string;
  /** The lowered rules as `rir` (list step 18): programs and label tables, with `fused` the packs and groups, with `setplan` the set plan. */
  dump(fused?: boolean | null, setplan?: boolean | null): string;
}

export interface NativeCodeRuleSliceConstructor {
  /** Opens the store at `storePath` and lowers `policies` for `backend` (`"cpu"` or `"metal"`). */
  new (storePath: string, policies: NativeSlicePolicy[], capabilitiesJson: string, backend: "cpu" | "metal"): NativeCodeRuleSlice;
}

/** An OS advisory lock (`flock` / `LockFileEx`) the OS drops when the holding process exits, however it exits. */
export interface NativeExclusiveFileLock {
  /** Unlocks and closes the file before process exit; later calls do nothing. */
  release(): void;
}

/** A connection-local SQL extension context over the native content store. */
export interface NativeCodeRuleSqlExecutor {
  bindSnapshot(snapshotJson: string): void;
  /** Retain SQL results across source edits; unchanged files reuse native fact shards. */
  applySnapshot(snapshotJson: string, maxWaves?: number | null): string;
  /** Atomic {upsert: snapshot files, delete: paths}; leaves unmentioned files and metadata in place. */
  applyFileChanges(changesJson: string, maxWaves?: number | null): string;
  bindStored(scope: string, paths?: string[] | null): void;
  bindRelation(relationJson: string): void;
  /** Drop generated outputs while keeping fact bindings and registered extensions. */
  reset(): void;
  /** Per-operation limits: {max_steps?: number, timeout_ms?: number}. An empty object removes limits. */
  setLimits(limitsJson: string): void;
  createIndex(relation: string, columns: number[]): void;
  /** Register deterministic aggregate/merge/widen SQL functions for a custom lattice. */
  registerLattice(name: string, specificationJson: string): void;
  lower(program: string, dialect: string): string;
  run(program: string, dialect: string, maxWaves?: number | null): string;
  runFile(path: string, dialect: string, maxWaves?: number | null): string;
  /** Atomic [{name, insert?: rows, delete?: rows}] batch; returns deltas and refreshed strata. */
  applyChanges(changesJson: string, maxWaves?: number | null): string;
  query(sql: string, parametersJson?: string | null, maxRows?: number | null): string;
  /** Read-only SQL graph: CTE fusion, shared statement limits, and parallel SQL groups. */
  queryPlan(planJson: string): string;
}

export interface NativeCodeRuleSqlExecutorConstructor {
  new(storePath: string): NativeCodeRuleSqlExecutor;
}

export interface NativeCodeRuleDslExecution {
  evaluate(compiled: NativeCompiledCodeRuleDsl, snapshot: string, mode: string): string;
  createWorkspace(): NativeCodeRuleDslWorkspace;
  close(): void;
}

/** What changed under one watched root since the last `take` (`NativeTreeWatcher`). */
export interface NativeTreeNotice {
  root: string;
  /** Changed entries (content, size, attributes), relative `/`-paths. Capped (see `lost`). */
  changed: string[];
  /** Created, deleted or renamed entries, relative `/`-paths. Capped (see `lost`). */
  renamed: string[];
  /**
   * Notices were dropped (an OS overflow, more than 16,384 entries between two takes, or a Windows handle let go for a
   * rename above the root and opened again): read the whole root.
   */
  lost: boolean;
  /**
   * The watch stopped (the root or a folder above it renamed, moved or deleted, a watch error).
   * The root is no longer watched: read it whole and watch it again.
   */
  ended: boolean;
}

/**
 * The engine's file-system event bus: one OS watch per root (FSEvents, inotify per folder, ReadDirectoryChangesW with a
 * read-handle oplock), whose notices wait in the engine until `take`. Nothing calls into JavaScript.
 */
export interface NativeTreeWatcher {
  /**
   * Starts watching `root` (an absolute physical path). `folders`: the folders the last read walked into, relative
   * `/`-paths with `""` for the root; only the Linux adapter uses them. False when this root cannot be watched here (a
   * network or remote file system, a WSL path, past Linux's watch budget, Windows with no oplock, an OS with no
   * adapter). Watching a root already watched replaces its folder set.
   */
  watch(root: string, folders: readonly string[]): boolean;
  /** Stops watching `root` and releases every handle on it, so `git worktree remove` and renames work at once. */
  unwatch(root: string): void;
  /** Takes every notice since the last take, at most one per root. Never blocks on the OS. */
  take(): NativeTreeNotice[];
  /** Stops the adapter's thread and releases every handle. Idempotent; a later `watch` is false. */
  close(): void;
}

export interface NativeAnalysisScopeRun {
  readonly storeIdentity: string;
  readonly acquisition: string;
  readonly publication: "published" | "released" | "aborted" | "unavailable" | null;
  selectSource(root: string, source?: NativeGitRevisionSource): void;
  finish(succeeded: boolean): string | null;
  warn(message: string): void;
}

export interface NativeLoadedRrPolicies {
  load(path: string, source?: NativeGitRevisionSource): string;
  /** The policy a failed `load` of `path` names: the one `.policy` its own text declares, read without lowering it. */
  failedPolicy(path: string, source?: NativeGitRevisionSource): string | null;
  /** Drop cached policies (and any pinned Git sources they retain) immediately. */
  close?(): void;
}

/** The process holding the server end of a Windows named pipe ({@link NativeBinding.namedPipeServer}). */
export interface NativeNamedPipeServer {
  /** Absent when other clients kept every instance taken until the wait ran out, or Windows gave `windowsError`. */
  pid?: number | null;
  /** When it started, epoch ms; absent where this user may not ask. */
  startedAt?: number | null;
  /** The error Windows gave where a pipe of that name is there but refused the open or would not name its holder. */
  windowsError?: number | null;
}

export interface NativeBinding {
  AnalysisScopeRun: new (store: string, scope: string, directory: boolean, id: string, generation: number, home?: string, expectedStore?: string) => NativeAnalysisScopeRun;
  prepareAnalysisStoreAsync(store: string): Promise<void>;
  prepareAnalysisStoreRegistrationAsync(store: string, directory: string, home: string, recorded?: boolean): Promise<{ identity: string; cutoff?: number }>;
  prepareDirectoryAnalysisStoreAsync(store: string, directory: string, home: string): Promise<number | null>;
  collectAnalysisCacheAsync(store: string, identities?: string[]): Promise<void>;
  inspectRrPolicy(path: string, source?: NativeGitRevisionSource): string;
  LoadedRrPolicies: new (store?: string) => NativeLoadedRrPolicies;
  GitRevisionSource: new (root: string, revision: string, analysisScope: string, invocation?: string) => NativeGitRevisionSource;
  /** `target`: the policy files, the checkout's root, the content store, the output directory and the source paths the scan is held to. */
  scanRrPoliciesAsync(target: { paths: string[]; root: string; store: string; output: string; sourcePaths?: string[] }, analysis?: NativeAnalysisScopeRun, source?: NativeGitRevisionSource, policySource?: NativeGitRevisionSource, loaded?: NativeLoadedRrPolicies): Promise<string>;
  CodeRuleDslExecution: new () => NativeCodeRuleDslExecution;
  CodeRuleSqlExecutor: NativeCodeRuleSqlExecutorConstructor;
  executeSqlRequest(storePath: string, requestJson: string): string;
  /** The message of a workspace task's failure while another apply holds the engine's one slot: pause and call again. */
  readonly WORKSPACE_BUSY: string;
  health(): NativeHealth;
  /** Checks the model directory against its `manifest.json` (each file's SHA-256) without loading the model. */
  verifyModelFiles(modelPath: string): NativeModelCheck;
  nativeMemoryProfile(): string;
  processSessionId(pid: number): number | null;
  /** The module a file of dialect `label` carries as `module`, from the package markers on disk; null where its family names no modules or the file is outside a package. */
  modulePath(label: string, absolute: string): string | string[] | null;
  /** The `package` a file of dialect `label` carries: its nearest `package.json`, never above `root`; null without one, or where its family reads none. */
  packageFacts(label: string, absolute: string, root: string): NativePackageFacts | null;
  /**
   * The nearest `package.json` at or above `absolute` (a file, or a folder read as one: the package around it), never
   * above `root`, whatever family reads it; null without one. A host asks which package an edit of any file is in.
   */
  nearestPackage(absolute: string, root: string): NativePackageFacts | null;
  /** Whether files of dialect `label` carry a `package` (its family reads `package.json` files). */
  readsPackageManifests(label: string): boolean;
  /**
   * The files of the package in `folder` (relative to `root`) on disk that are in its Next App Router server module
   * graph, relative to `folder`: reachable from an App Router server file convention by imports that pass no
   * `"use client"` module. With `overlayPath`, that file reads as `overlaySource` (deleted without one). Walked off
   * the JS thread; null where the package has no graph (a source or folder cannot be read, or the package is past the
   * walk's file or byte bounds): a host then sends its files no `serverGraph`.
   */
  serverGraphAsync(root: string, folder: string, overlayPath?: string | null, overlaySource?: string | null): Promise<string[] | null>;
  /**
   * The project configuration files the package in `folder` (relative to `root`) reads on disk: its `tsconfig.json`
   * (else `jsconfig.json`), then the `tsconfig*.json`/`jsconfig*.json` bases it extends, relative to `root`.
   */
  moduleConfigFiles(root: string, folder: string): string[];
  /** Throws unless `pattern` compiles in the regex dialect and size limit structural rules use. */
  validateRegex(pattern: string): void;
  /** Windows only: start a detached process that inherits only NUL stdin and the appended log file; returns its pid. */
  spawnDetached(program: string, args: string[], cwd: string | null, env: Record<string, string>, logPath: string): number;
  /**
   * Windows only: the exit code of a process `spawnDetached` started from this process, or null while it runs, read from
   * the handle it kept, so a pid Windows has given to another process is no answer. A binary built before it lacks it.
   */
  detachedExitCode?(pid: number): number | null;
  /**
   * Windows only: when the process holding `pid` started (its creation time), in epoch milliseconds, or null where
   * Windows does not say: no process holds `pid`, or this user may not query it. A binary built before it lacks it.
   */
  processStartedAt?(pid: number): number | null;
  /**
   * Windows only: opens the process holding `pid`, reads its creation time and, when that is no later than `startedAt`
   * (epoch ms), ends it and waits up to `waitMs` for it to exit, all through the one handle it opened: `ended`,
   * `running` (ended, still running after the wait), `later` (started after `startedAt`, let alone) or `unread` (not
   * opened or not read). A binary built before it lacks it.
   */
  endProcessStartedBy?(pid: number, startedAt: number, waitMs: number): string;
  /**
   * Linux only: starts Git through `posix_spawn`, which copies nothing of this process (`git-start.ts`). A binary built
   * before it lacks it.
   */
  startGit?(program: string, args: string[], env: string[], pipeStderr: boolean): EngineStartedGit;
  /** Linux only: reaps a child `startGit` started once its exit pipe has closed. A binary built before it lacks it. */
  reapGit?(pid: number): EngineGitExit;
  /**
   * Linux only: runs Git as `spawnSync` does, through `posix_spawn` (`git-start.ts`). A binary built before it lacks it.
   */
  runGit?(program: string, args: string[], env: string[], timeoutMs: number | undefined, maxBuffer: number): EngineGitRun;
  /**
   * Windows only: whether every path's owner is one Git for Windows takes as this process's user (the user, or the
   * Administrators group while the process's token is a member); false when an owner cannot be read, and on every
   * other platform. A binary built before it lacks it.
   */
  pathsOwnedByCurrentUser?(paths: string[]): boolean;
  /**
   * Windows only: the process holding the server end of the named pipe `path` and when it started, opening again while
   * other clients hold every instance until `timeoutMs` has passed, on a thread of the worker pool; null where Windows
   * says no pipe of that name exists, and on every other system. A binary built before it lacks it.
   */
  namedPipeServer?(path: string, timeoutMs: number): Promise<NativeNamedPipeServer | null>;
  /** The content-store file name this binary's store schema owns (`content-v11.sqlite` at store floor 11). */
  contentStoreFileName(): string;
  deleteAnalysisScope(storePath: string, value: string, directory: boolean, release?: string, expectedStore?: string, recorded?: boolean): void;
  releaseNamedAnalysisScope(store: string, name: string, expectedIdentities: string[]): { identity: string; hadMembers: boolean } | null;
  namedAnalysisAcquisitionState(store: string, name: string, identity: string, acquisition: string, scan: string): "published" | "pending" | "absent";
  legacyNamedAnalysisRouteState(store: string, name: string, identity: string): "published" | "pending" | "absent";
  owningDirectoryAnalysisStore(storePath: string, directory: string, home: string, recorded?: boolean): string | null;
  existingDirectoryAnalysisOwnership(storePath: string, directory: string, home: string): boolean;
  retireUpkeepUnder?(directory: string): void;
  /** Locks `path` exclusively, creating the file; null while any other handle, in any process, holds it. */
  tryLockExclusive(path: string): NativeExclusiveFileLock | null;
  /**
   * Locks `path` exclusively, creating the file, waiting up to `waitMs` while another handle holds it (0 tries once). A
   * free lock is taken at once: the promise is already settled when the call returns, with no thread started. A held one
   * resolves with the lock the moment the OS hands it over at its holder's release or exit, or with null when it is
   * still held at the bound; that wait runs on a thread of its own, and one given up never ends up holding the lock.
   * On Unix, where `flock` takes no bound, a wait given up keeps its thread and the file open until the holder lets go
   * or ends: a process waits only where it, or the holder, ends soon after (a command, a daemon's start), never in a
   * loop of a process that lives on. Throws at once when the file does not open or the first try fails.
   */
  lockExclusive(path: string, waitMs: number): Promise<NativeExclusiveFileLock | null>;
  /** The owner of the engine's in-process Git reads; make it through `nativeGitAccess` (`git-access.ts`), once per process. */
  GitAccess: new (installation: NativeGitInstallation) => NativeGitAccess;
  ConversationEngine: NativeConversationEngineConstructor;
  PackageFactsReader: new (root: string) => NativePackageFactsReader;
  CodeRuleDslRuntime: NativeCodeRuleDslRuntimeConstructor;
  CodeRuleDslWorkspace: NativeCodeRuleDslWorkspaceConstructor;
  CodeRuleSlice: NativeCodeRuleSliceConstructor;
  /**
   * A long-lived engine session over one checkout's `.rerail` rules, its store in `dir` (decision 0727): the resident
   * session child (`rr-child.ts --session`) makes one. An engine built before it lacks it.
   */
  RrSession?: new (dir: string) => NativeRrSession;
  /**
   * `policies` lowered and dumped as `rir` without a store (`rerail engine dump`): every clause, or only `clause`
   * (`policy/clause` or a clause id); `fused` adds the packs and groups, `setplan` the set plan.
   */
  dumpRir(policies: NativeSlicePolicy[], capabilitiesJson: string, clause?: string | null, fused?: boolean | null, setplan?: boolean | null): string;
  /** Every `program` block of `text` assembled through the verifier and dumped again (`rerail engine asm`); throws the first refusal. */
  assembleRir(text: string): string;
  /** The file-system event bus; an engine built before it lacks it. */
  TreeWatcher?: new () => NativeTreeWatcher;
  /**
   * Names the Rerail package the engine reads its own `.rerail` files from (its typing programs and rule library). An
   * engine built before the engine packages lacks it, and finds the package above its own file.
   */
  setPackageRoot?: (root: string) => void;
  /**
   * Names the directories of the GPU kernels shipped apart from the engine (decision 0651): the kernels package set-up
   * installed in the Rerail home. An engine built before the kernels packages lacks it.
   */
  setShippedKernels?: (dirs: string[]) => void;
  /**
   * The GPU kernels package this machine's GPU needs (decision 0651), or null without a GPU of a shipped target. It
   * opens the device. An engine built before the kernels packages lacks it.
   */
  kernelsPackage?: () => string | null;
}

const require = createRequire(import.meta.url);

export function nativePlatformSuffix(
  platform: NodeJS.Platform = process.platform,
  architecture: string = process.arch,
): string {
  if (platform === "darwin") return `darwin-${architecture}`;
  if (platform === "linux") return `linux-${architecture}-gnu`;
  if (platform === "win32") return `win32-${architecture}-msvc`;
  return `${platform}-${architecture}`;
}

/** The npm package that carries the engine for a platform (scripts/release/engine/packages.mjs, ENGINE_PACKAGES). */
export function nativeEnginePackageName(
  platform: NodeJS.Platform = process.platform,
  architecture: string = process.arch,
): string {
  return `@neralabs/rerail-engine-${nativePlatformSuffix(platform, architecture)}`;
}

/** The systems an engine is built for, each in an engine package of its own (`ENGINE_PACKAGES`, as above). */
export const NATIVE_ENGINE_SYSTEMS: readonly (readonly [platform: NodeJS.Platform, architecture: string])[] = [
  ["darwin", "arm64"],
  ["darwin", "x64"],
  ["linux", "arm64"],
  ["linux", "x64"],
  ["win32", "arm64"],
  ["win32", "x64"],
];

const SYSTEM_NAMES: Readonly<Partial<Record<NodeJS.Platform, string>>> = { darwin: "macOS", linux: "Linux", win32: "Windows" };

/** Which Rerail an engine is looked up for, and on which system: this package in this process, unless a test says otherwise. */
export interface NativeEngineSite {
  /** The root of the Rerail package the engine is for. */
  readonly packageRoot?: string;
  readonly platform?: NodeJS.Platform;
  readonly architecture?: string;
  /** On Linux, whether Node runs on musl, which no engine is built for; read from Node's own report unless given. */
  readonly musl?: boolean;
}

/**
 * The engine file Rerail loads. In order: the file `RERAIL_ENGINE_PATH` names; the one in the package's own `native/`
 * (a checkout's build, or `npm run engine:pull`); the one in this system's engine package
 * ({@link nativeEnginePackageName}), which npm installs as an optional dependency of this package. Throws, saying which
 * of these is the case and what to do, where the system has no engine, where its engine package is not installed, and
 * where the package installed is another system's or another version's.
 */
export function resolveNativeBindingPath(configuredPath = process.env.RERAIL_ENGINE_PATH, site: NativeEngineSite = {}): string {
  if (configuredPath !== undefined) {
    const addonPath = resolve(configuredPath);
    if (!existsSync(addonPath)) throw new Error(`RERAIL_ENGINE_PATH does not exist: ${addonPath}`);
    return addonPath;
  }
  const { packageRoot = PACKAGE_ROOT, platform = process.platform, architecture = process.arch } = site;
  const fileName = `rerail_engine.${nativePlatformSuffix(platform, architecture)}.node`;
  const candidates = [join(packageRoot, "native", fileName), join(packageRoot, "native", "rerail_engine.node")];
  return candidates.find(existsSync) ?? packagedEnginePath({ packageRoot, platform, architecture, musl: site.musl }, fileName);
}

/**
 * The engine file of each Rerail package's engine package, once found at Rerail's version, where `native/` has none.
 * `loadNativeBinding` keeps the engine it loaded, yet looks again while a load fails and where `RERAIL_ENGINE_PATH`
 * comes and goes, and a catalog read before a load stamps the file a load would take (`loadedEngineFile`): such a look
 * returns this file without resolving the package or reading its version again, so a process gets back the engine it
 * loaded though an install has changed the package on disk since.
 */
const packagedEngines = new Map<string, string>();

/** A {@link NativeEngineSite} with its defaults filled in, but for `musl`: Node's report is read only where no engine is found. */
interface EngineLookup {
  readonly packageRoot: string;
  readonly platform: NodeJS.Platform;
  readonly architecture: string;
  readonly musl: boolean | undefined;
}

function packagedEnginePath(lookup: EngineLookup, fileName: string): string {
  const { packageRoot, platform, architecture } = lookup;
  const key = `${packageRoot}\n${fileName}`;
  const known = packagedEngines.get(key);
  if (known !== undefined) return known;
  const name = nativeEnginePackageName(platform, architecture);
  const version = packageVersion(packageRoot);
  const folder = installedPackageFolder(packageRoot, name);
  if (folder === undefined) throw enginePackageAbsent(lookup, fileName, `${name}@${version}`);
  const found = packageVersion(folder);
  if (found !== version) {
    throw new Error(
      `${name} at ${folder} is version ${found}, and the Rerail at ${packageRoot} is version ${version}: Rerail loads only the engine released with it. ${installAdvice(packageRoot, `${name}@${version}`)}`,
    );
  }
  const addonPath = join(folder, fileName);
  packagedEngines.set(key, addonPath);
  return addonPath;
}

/**
 * The tray icon program's file for a platform, as each engine package carries it beside the engine
 * (scripts/release/engine/packages.mjs, ENGINE_PACKAGES): the engine's suffix, and `.exe` on Windows.
 */
export function nativeTrayFileName(platform: NodeJS.Platform = process.platform, architecture: string = process.arch): string {
  return `rerail-tray.${nativePlatformSuffix(platform, architecture)}${platform === "win32" ? ".exe" : ""}`;
}

/**
 * The tray icon program Rerail runs, found as {@link resolveNativeBindingPath} finds the engine: in the package's own
 * `native/` (a checkout's build), then in the system's engine package at Rerail's version. Undefined, never an error,
 * where neither holds it: the icon is an extra, and Rerail runs without one.
 */
export function resolveNativeTrayPath(site: NativeEngineSite = {}): string | undefined {
  const { packageRoot = PACKAGE_ROOT, platform = process.platform, architecture = process.arch } = site;
  const fileName = nativeTrayFileName(platform, architecture);
  const built = join(packageRoot, "native", fileName);
  if (existsSync(built)) return built;
  try {
    const folder = installedPackageFolder(packageRoot, nativeEnginePackageName(platform, architecture));
    if (folder === undefined || packageVersion(folder) !== packageVersion(packageRoot)) return undefined;
    const packaged = join(folder, fileName);
    return existsSync(packaged) ? packaged : undefined;
  } catch {
    // A package.json that cannot be read or parsed: no tray, as where none is installed.
    return undefined;
  }
}

function packageVersion(folder: string): string {
  return String((JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) as { version?: unknown }).version);
}

/**
 * Where the scoped npm package `name` is installed for the package at `packageRoot`, in the two places an install puts
 * it: the package's own `node_modules`, where npm puts the optional dependencies its shrinkwrap lists, or beside the
 * package in the scope folder it sits in, where an install that names both puts it. Undefined where it is in neither.
 * Node's own lookup is not used: it goes on through every `node_modules` above, and an engine is native code, so one
 * left in a folder above an install would be loaded.
 */
function installedPackageFolder(packageRoot: string, name: string): string | undefined {
  const [scope, base] = name.split("/") as [string, string];
  const scopeFolder = dirname(resolve(packageRoot));
  const places = [join(packageRoot, "node_modules", scope, base), ...(basename(scopeFolder) === scope ? [join(scopeFolder, base)] : [])];
  return places.find(folder => existsSync(join(folder, "package.json")));
}

/**
 * Why Rerail has no engine for a system at all, whatever is installed: its operating system or processor is not one
 * of {@link NATIVE_ENGINE_SYSTEMS}, or it is a Linux on musl. Undefined for a system an engine is built for. `musl` is
 * read from Node's own report unless given.
 */
export function noEngineForSystem(platform: NodeJS.Platform = process.platform, architecture: string = process.arch, musl?: boolean): string | undefined {
  if (!NATIVE_ENGINE_SYSTEMS.some(([os, cpu]) => os === platform && cpu === architecture)) {
    return `Rerail has no engine for ${systemName(platform, architecture)}: it runs on macOS, Windows, and Linux with glibc, each on arm64 or x64.`;
  }
  return platform === "linux" && (musl ?? (process.platform === "linux" && runsOnMusl())) ? NO_MUSL_ENGINE : undefined;
}

/**
 * The one other system whose engine package is installed for the Rerail at `packageRoot`: an install made for that
 * system. Undefined where none is installed, and where several are: npm 11.6.2 and later install every system's from
 * core's shrinkwrap and skip one they cannot fetch, so several beside a missing one are an install npm made here.
 */
function otherSystemInstalled({ packageRoot, platform, architecture }: EngineLookup): (typeof NATIVE_ENGINE_SYSTEMS)[number] | undefined {
  const others = NATIVE_ENGINE_SYSTEMS.filter(([os, cpu]) =>
    (os !== platform || cpu !== architecture) && installedPackageFolder(packageRoot, nativeEnginePackageName(os, cpu)) !== undefined);
  return others.length === 1 ? others[0] : undefined;
}

/** Why no engine package was found for a system, and what to do about it. */
function enginePackageAbsent(lookup: EngineLookup, fileName: string, spec: string): Error {
  const { packageRoot, platform, architecture } = lookup;
  const system = systemName(platform, architecture);
  const none = noEngineForSystem(platform, architecture, lookup.musl);
  if (none !== undefined) return new Error(none);
  const otherwise = `Or set RERAIL_ENGINE_PATH to an engine file for this system (${fileName}).`;
  if (existsSync(join(packageRoot, "native", "Cargo.toml"))) {
    return new Error(
      `Rerail's engine for ${system} is not built: ${join(packageRoot, "native")} has no ${fileName}. Build it with \`npm run build:native\`, or fetch a released one with \`npm run engine:pull\`. ${otherwise}`,
    );
  }
  const other = otherSystemInstalled(lookup);
  if (other !== undefined) {
    return new Error(
      `The Rerail at ${packageRoot} was installed for ${systemName(...other)}, and this is ${system}: it has ${nativeEnginePackageName(...other)} and no ${spec}. Its folder came from another computer, or this Node is built for another processor than the Node that installed it. Run Rerail with that Node, or add this system's engine. ${installAdvice(packageRoot, spec, true)} ${otherwise}`,
    );
  }
  return new Error(
    `Rerail's engine for ${system} is not installed: the Rerail at ${packageRoot} has no ${spec}, an optional dependency of ${RERAIL_PACKAGE_NAME}. npm leaves optional dependencies out under --omit=optional (omit=optional or optional=false in an .npmrc), and when the registry or mirror it installs from lacks the package or serves another file for it. ${installAdvice(packageRoot, spec)} ${otherwise}`,
  );
}

function systemName(platform: NodeJS.Platform, architecture: string): string {
  return `${SYSTEM_NAMES[platform] ?? platform} on ${architecture}`;
}

const NO_MUSL_ENGINE = "Rerail has no engine for Linux with musl (Alpine, for example): on Linux it needs glibc.";

/** Whether this Linux runs on musl, once read: a caller whose engine does not load may ask at every call. */
let musl: boolean | undefined;

/** On Linux: Node reports the glibc it runs on, and leaves the field out on musl. */
function runsOnMusl(): boolean {
  if (musl !== undefined) return musl;
  const report = process.report.getReport();
  const header = "header" in report && typeof report.header === "object" && report.header !== null ? report.header : {};
  musl = !("glibcVersionRuntime" in header);
  return musl;
}

/**
 * What a failed load of the engine at `addonPath` is thrown as. On a Linux with musl an engine package can be
 * installed all the same, since npm 11.6.2 and later do not hold the optional dependencies of a package's shrinkwrap to
 * their `libc`, and the system then fails to load it: that is thrown as no engine for the system. Every other failure
 * is thrown as it is, as is that of an engine `RERAIL_ENGINE_PATH` names, which is the person's own.
 */
export function engineLoadFailure(error: unknown, site: Pick<NativeEngineSite, "platform" | "musl"> = {}, configuredPath = process.env.RERAIL_ENGINE_PATH): unknown {
  if (configuredPath !== undefined || (site.platform ?? process.platform) !== "linux") return error;
  return (site.musl ?? (process.platform === "linux" && runsOnMusl())) ? new Error(NO_MUSL_ENGINE, { cause: error }) : error;
}

/**
 * The folder an update stages a version in until it has validated it, `versions/.<version>.<uuid>.staging`
 * (`ManagedUpdater` in src/setup/updater.ts, and the updater of every released version).
 */
const UPDATE_STAGING_FOLDER = /^\..+\.staging$/u;

/**
 * How to install the engine package `spec` where the Rerail at `packageRoot` finds it: an npm command, with `--force`
 * where the install holds another system's engine (`keepOthers`), which npm would otherwise remove. The command names
 * the folder only where npm installed Rerail into one as a dependency (`<folder>/node_modules/@neralabs/rerail`, with
 * a `package.json` that names it), as set-up and `npx` do: an install into any other folder with `--prefix` removes
 * the packages its `package.json` does not name, which under a global install is every one.
 *
 * A Rerail an update or a first set-up staged gets no command ({@link UPDATE_STAGING_FOLDER}): either removes that
 * folder as its check of the engine fails, so it is what to run again. A first set-up has no `rerail` command yet.
 * The updater of a version from before the engine packages installs core alone, and `npm_config_include=optional` has
 * its npm install the optional dependencies that npm's settings leave out.
 */
function installAdvice(packageRoot: string, spec: string, keepOthers = false): string {
  const folder = resolve(packageRoot, "..", "..", "..");
  if (UPDATE_STAGING_FOLDER.test(basename(folder))) {
    return "An update or set-up staged this Rerail, and removes its folder when it fails: run the update or set-up again once npm can install the package. Where npm's settings leave optional dependencies out, set the environment variable npm_config_include=optional for that run.";
  }
  const dependency = join(folder, "node_modules", ...RERAIL_PACKAGE_NAME.split("/")) === resolve(packageRoot) && namesRerail(join(folder, "package.json"));
  const options = keepOthers ? " --force" : "";
  const command = dependency
    ? `Install it with \`npm install --prefix "${folder}"${options} ${spec}\`.`
    : `Install it with \`npm install${options} ${spec}\`, run where ${RERAIL_PACKAGE_NAME} is installed (with \`-g\` for a global install).`;
  return keepOthers ? `${command} \`--force\` has npm keep the other system's engine.` : command;
}

function namesRerail(manifestPath: string): boolean {
  try {
    const manifest = JSON.parse(readFileSync(manifestPath, "utf8")) as { dependencies?: Record<string, unknown> };
    return manifest.dependencies?.[RERAIL_PACKAGE_NAME] !== undefined;
  } catch {
    return false;
  }
}

/** Whether this process has named Rerail's package to its engine (`setPackageRoot`): once, as the engine never forgets it. */
let packageRootNamed = false;

/** An engine file by its path, with its time and size as they were read. */
export interface EngineFile {
  readonly path: string;
  readonly mtimeMs: number;
  readonly size: number;
}

/**
 * The engine this process loaded, with the `RERAIL_ENGINE_PATH` it was found under and its file as it was loaded. Every
 * call into the engine goes through `loadNativeBinding`, a walk once per file and per Git ignore question. Node never
 * unloads an addon, so a later look could only hand back this engine or load a second one beside it: the engine is kept
 * from the first call that loads one, and looked for again only where `RERAIL_ENGINE_PATH` has changed since. A look
 * that fails replaces nothing: the next call looks again, and the engine loaded before comes back with its own value.
 */
let loaded: { readonly configuredPath: string | undefined; readonly file: EngineFile; readonly binding: NativeBinding } | undefined;

/**
 * Each engine file this process has loaded, by the name Node keeps its module under (`require.resolve`, which follows
 * links), with the file as it was read just before Node first loaded it under that name. Node loads a file under one
 * name once and hands back that engine at every later `require` of the name, though a build has replaced the file since.
 */
const loadedFiles = new Map<string, EngineFile>();

export function loadNativeBinding(): NativeBinding {
  const configuredPath = process.env.RERAIL_ENGINE_PATH;
  if (loaded === undefined || loaded.configuredPath !== configuredPath) {
    const path = resolveNativeBindingPath(configuredPath);
    const name = require.resolve(path);
    // Read before Node first loads the name: a file replaced between the two leaves a stamp no file on disk has.
    const file = loadedFiles.get(name) ?? engineFile(path);
    loaded = { configuredPath, file, binding: requireEngine(path) };
    loadedFiles.set(name, file);
  }
  return loaded.binding;
}

/**
 * The engine file the next call into the engine runs: the one this process loaded, with its time and size as they were
 * then, as Node keeps the engine it loaded though a build replaces its file or writes one ahead of it in the look; while
 * this process holds no engine under the `RERAIL_ENGINE_PATH` set now, the file a load would take, as it was when Node
 * first loaded it under its name, or as it is now where Node has not.
 */
export function loadedEngineFile(): EngineFile {
  const configuredPath = process.env.RERAIL_ENGINE_PATH;
  if (loaded !== undefined && loaded.configuredPath === configuredPath) return loaded.file;
  const path = resolveNativeBindingPath(configuredPath);
  return loadedFiles.get(require.resolve(path)) ?? engineFile(path);
}

function engineFile(path: string): EngineFile {
  const { mtimeMs, size } = statSync(path);
  return { path, mtimeMs, size };
}

/** The engine at `addonPath`; the first one this process loads is told where Rerail's package is. */
function requireEngine(addonPath: string): NativeBinding {
  let binding: NativeBinding;
  try {
    binding = require(addonPath) as NativeBinding;
  } catch (error) {
    throw engineLoadFailure(error);
  }
  if (!packageRootNamed) {
    // In an engine package of its own the engine cannot always find Rerail's package from its own file: npm can put
    // the two side by side, and a package manager that keeps a store links the engine package in from there.
    binding.setPackageRoot?.(PACKAGE_ROOT);
    // The GPU kernels package set-up installed for this machine's GPU (decision 0651): the engine looks for kernels
    // beside its own file, which an engine package's install leaves without any. Named here, not in the environment,
    // as a worker thread's environment never reaches the engine.
    binding.setShippedKernels?.(installedKernelsDirectories());
    packageRootNamed = true;
  }
  return binding;
}

/**
 * Whether `error` is a workspace task's refusal because another apply holds the engine's one slot. It runs in a retry's
 * `catch`, after the failed call loaded the engine, so it reads the engine kept in `loaded`: a look on disk there, where
 * `RERAIL_ENGINE_PATH` has changed since, could throw over the error it classifies.
 */
export function isWorkspaceBusy(error: unknown): boolean {
  if (!(error instanceof Error)) return false;
  const busy = (loaded?.binding ?? loadNativeBinding()).WORKSPACE_BUSY;
  if (typeof busy !== "string") {
    throw new Error("The native addon exports no WORKSPACE_BUSY, so it is older than this Rerail; rebuild or reinstall it", { cause: error });
  }
  return error.message === busy;
}

export function nativeHealth(): NativeHealth {
  return loadNativeBinding().health();
}

/**
 * On Windows, whether Git, started by this process, takes every one of `paths` as its user's own: the engine reads each
 * owner as Git for Windows does. Undefined on every other platform, and when no engine here can tell (none loads, one
 * built before it, or a read that throws), so the caller asks Git; the first such failure is reported
 * ({@link reportOwnerReadFailure}).
 */
export function pathsOwnedByCurrentUser(paths: readonly string[]): boolean | undefined {
  if (process.platform !== "win32") return undefined;
  try {
    const binding = loadNativeBinding();
    if (binding.pathsOwnedByCurrentUser === undefined) throw new Error("the engine was built before it could read a path's owner");
    return binding.pathsOwnedByCurrentUser([...paths]);
  } catch (error) {
    reportOwnerReadFailure(error);
    return undefined;
  }
}

/** Whether a failure of the engine's owner read was reported in this process. */
let ownerReadFailureReported = false;

/**
 * Writes the first failure of the engine's owner read to stderr, which a daemon keeps in its log, once per process:
 * without that read every worktree a repository start places is asked of Git, one process each.
 */
function reportOwnerReadFailure(error: unknown): void {
  if (ownerReadFailureReported) return;
  ownerReadFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: the engine could not read path owners, so Git places each worktree a start asks after: ${reason}\n`);
}
