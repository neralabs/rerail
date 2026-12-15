import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, type Dirent } from "node:fs";
import { tmpdir } from "node:os";
import { replaceFileSync } from "../engine/file-replace.js";
import { skippedTests, withFixturesAt, type SkippedTests } from "../engine/catalog/rerail-rules/test-blocks.js";
import { opendir, readFile, stat } from "node:fs/promises";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { resolveModelPath } from "../runtime/session-paths.js";
import { z } from "zod";
import { libraryUpsertBodySchema } from "../api/repository-contracts.js";
import { languageNotSupportedOf, type CodeRuleLanguageNotSupported } from "../engine/code-rule/code-rule-language-support.js";
import { parseArguments } from "../daemon/daemon.js";
import { defaultRerailDatabasePath, openRerailDatabase, type RerailDatabase } from "../engine/storage/database.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import { activeCoreVersion, installedPackDirectories, loadRuleCatalog, readRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { packCompileChecks } from "../engine/catalog/pack-compile-checks.js";
import { RULE_PACK_RULE_ID } from "../engine/catalog/rule-packs.js";
import {
  AUDIT_MAX_FILES,
  AUDIT_MAX_SOURCE_BYTES,
  MAX_SOURCE_BYTES,
  languageFor,
  sourceFactsCache,
  sourceFileFacts,
  type SourceFactsCache,
  type SourceFileFacts,
} from "../engine/code-rule/code-rule-enforcer.js";
import { IGNORED_DIRECTORIES } from "../engine/code-rule/ignored-directories.js";
import {
  encodeCodeRuleWorkspaceRequest,
  loadNativeBinding,
  type NativeRrTestResult,
  RESULT_PAGE_BYTES,
  type NativeBinding,
  type NativeCompiledCodeRuleDsl,
  type NativeGitIgnoreMatcher,
} from "../engine/native/native.js";
import { nativeGitAccess } from "../engine/native/git-access.js";
import { bundledCodeRuleDslDirectory, CodeRuleCompileError, compiledCodeRuleLanguageNotSupported, EngineUnavailableError } from "../engine/code-rule/code-rule-compile.js";
import { CODE_RULE_FORMAT, codeRuleSchema, type CodeRule } from "../engine/code-rule/code-rule-schema.js";
import { ConversationRuleRegistry } from "../engine/catalog/registry.js";
import { repositoryIdentityLocation, repositoryName } from "../engine/catalog/repository-identity.js";
import { folderContains, normalizeFolder, type CheckoutContext, type EffectiveRule, type LibraryRule, type RuleCatalog } from "../engine/catalog/repository-model.js";
import type { JsonRuleDocument, RuleDocument } from "../engine/catalog/rule-store.js";
import {
  describeRerailRules, RERAIL_DOCUMENT_EXTENSION, rerailRuleDocuments, rerailRuleOf, type RerailDescription, type RerailRule,
} from "../engine/catalog/rerail-rules/rerail-rule.js";
import {
  createdRerailRuleOf, createdRulesDirectory, ownRerailFiles, policyIdOf, writtenRerailRule, readCreatedRerailRule, storedRerailRuleOf, withPolicyId,
} from "../engine/catalog/rerail-rules/created-rerail-rule.js";
import { runRerailPolicies, type RrDescription, type RrRunOutcome } from "../engine/rr/rr-runner.js";
import { inRuleScope } from "../engine/rr/rr-rule-scope.js";
import { BLOCK_STEERS_NOTE, type RuleMode } from "../engine/catalog/rule-mode.js";
import { blockModeEnabled, conversationRulesEnabled, experimentOffMessage, personalRulesEnabled } from "../engine/experimental-features.js";
import { checkoutStatus, createCheckoutResolver, followsGitignore, listRepositories, lookupCheckout, placedCheckout, recordCheckout } from "../engine/catalog/repository-registry.js";
import { recordedRuleFiles, teamRuleIdConflict } from "../engine/catalog/repository-rules/recorded-rules.js";
import { addAttachment, listRepositoryRules, setUpRepository } from "../engine/catalog/rule-configuration.js";
import { ruleFilesIn, WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeRuleCatalog, worktreeRulesDirectory } from "../engine/catalog/worktree-pack.js";
import { readJsonDocument } from "../engine/catalog/rule-documents.js";
import { ruleFilenameSlug } from "../engine/catalog/migration/rule-migration.js";
import {
  PersonalConfigBusyError,
  PersonalConfigError,
  personalConfigPath,
  personalTargetMatchesRepository,
  readPersonalConfig,
  resolvePersonalTargetFolders,
  type RuleLocation,
} from "../engine/catalog/personal-rules/personal-config.js";
import {
  copyRerailRuleToPersonal,
  loadPersonalCatalog,
  personalHomeForDatabase,
  personalRulesDirectory,
  writePersonalRuleFile,
} from "../engine/catalog/personal-rules/personal-pack.js";
import {
  copyRerailRuleToLibrary,
  getLibraryRule,
  libraryHoldsId,
  libraryRuleFolders,
  libraryRuleRepositories,
  rerailRuleCopiesIn,
  rerailRuleFolders,
  storeLibraryRule,
  validateLibraryDocument,
  type CopiedRule,
  type RerailEdit,
} from "../engine/catalog/rule-library.js";
import { parseConversationRule, ruleTitleSchema, sampleSourceSchema, SAMPLE_BOUNDARIES, untitledRuleRefusal, type ConversationRule } from "../engine/catalog/rule-schema.js";
import { readRulesDashboard } from "../presentation/session-presentation.js";
import { deniedByPathBoundary } from "../engine/path-boundary.js";
import { stableJsonText } from "../engine/stable-json.js";
import { agentRunsText, agentSession, type AgentSession } from "../engine/agent-session.js";
import { physicalPath, withinCheckout } from "../engine/catalog/checkout-control.js";
import type { CodeRuleSourceLanguage } from "../engine/code-rule/code-rule.js";
import { UNLISTED_TEXT_LANGUAGE } from "../engine/code-rule/code-rule-languages.js";
import { clean } from "../harness/setup-screens.js";
import { readCliFile } from "./project-cli.js";

const TEST_FILE_EXPECTED = "a draft JSON file, a rule JSON file, or a .rerail file";
const ADD_FILE_EXPECTED = "a draft JSON file or a .rerail rule file";

/** How many repository matches and unchecked files the text report shows; the JSON report lists every one. */
const REPOSITORY_SHOWN = 5;
/** The batches an audit sends its files to the Engine in: at most this many files, or about this many bytes. */
const BATCH_FILES = 32;
const BATCH_BYTES = 1024 * 1024;
const MATCH_TEXT_LENGTH = 200;
const CASE_LABEL_LENGTH = 60;

const codeRuleCaseSchema = z.strictObject({ path: z.string().min(1), content: z.string() });
const conversationCaseSchema = z.strictObject({
  source: sampleSourceSchema,
  boundary: z.enum(SAMPLE_BOUNDARIES),
  text: z.string(),
  input: z.string().optional(),
});
const draftCasesSchema = z.strictObject({
  caught: z.array(z.unknown()).default([]),
  passed: z.array(z.unknown()).default([]),
});

type CodeRuleCase = z.infer<typeof codeRuleCaseSchema>;
type ConversationCase = z.infer<typeof conversationCaseSchema>;
type Expectation = "caught" | "passed";

/**
 * A draft rule, the folder of its repository it is added at, and its cases. `folder` is undefined when the draft names
 * none: a new rule is added to the whole repository, and one already added stays where it is. `""` is the whole
 * repository. `bare` marks a rule document read on its own (a worktree's `.rerail/rules/<name>.json`), which loads as it
 * is and is not held to what `rules add` requires of a draft.
 */
export type RuleDraft = (
  | { kind: "code"; rule: CodeRule; folder: string | undefined; cases: ReadonlyArray<{ expected: Expectation; sample: CodeRuleCase }> }
  | { kind: "conversation"; rule: ConversationRule; folder: string | undefined; cases: ReadonlyArray<{ expected: Expectation; sample: ConversationCase }> }
) & { readonly bare?: true };

/** The draft's `folder`, normalized; undefined when it names none. */
function draftFolder(folder: string | undefined): string | undefined {
  if (folder === undefined) return undefined;
  try {
    return normalizeFolder(folder);
  } catch (error) {
    throw new RuleDraftError(`folder: ${errorMessage(error)}`);
  }
}

/** A draft is added to the repository of the checkout it is added from; it never names another. */
const TARGET_FIELDS = ["repository", "checkout", "attach"] as const;

export interface RuleDraftCaseResult {
  expected: Expectation;
  caught: boolean;
  ok: boolean;
  label: string;
  /** Why a clause of the rule could not check the case's file, which then decides nothing: never `ok`. */
  notChecked?: string;
}

/** A place the rule matches: one-based line and column and the line's text, none of them for a match on the file's path. */
export interface RuleDraftRepositoryMatch {
  path: string;
  line?: number;
  column?: number;
  text?: string;
}

/** A file some clause of the rule could not check: the first such failure's message. */
export interface RuleDraftUncheckedFile {
  path: string;
  message: string;
}

type UncheckedDraftReason =
  | { error: string; inactive?: never }
  | { error?: never; inactive: CodeRuleLanguageNotSupported };

type RuleDraftVerdict =
  | { valid: true; ok: boolean; error?: never }
  | { valid: false; ok: false; error: string }
  | ({ valid: null; ok: false } & UncheckedDraftReason);

export type RuleDraftReport = RuleDraftVerdict & {
  /**
   * Why `rules add` would refuse the draft as it is, in the words it gives. Checked for a code rule: absent where
   * `rules add` would add it, and where Rerail cannot tell.
   */
  refusal?: string;
  cases: RuleDraftCaseResult[];
  /**
   * The `.test` blocks of a `.rerail` rule file, each run by the Engine, in place of a draft's `cases`; absent for a
   * JSON draft or rule.
   */
  tests?: NativeRrTestResult[];
  /**
   * Which of a `.rerail` file's `.test` blocks were not run, and why, as `rules add` says it: they read fixture files
   * that are not there (a pack's `cases/`, which it does not publish). The others ran, and are in `tests`; `rules add`
   * adds the rule without them.
   */
  testsNotRun?: string;
  repository: {
    /**
     * The folders of the repository the pass covered: where `rules add` would have the rule run. `""` is the whole
     * repository.
     */
    folders: string[];
    /** Every place the rule matches in those folders, in path, line and column order. */
    matches: RuleDraftRepositoryMatch[];
    /**
     * Every file some clause could not check, and the messages of such failures that name no file. The `.rerail`
     * runner names no file: what it could not run is in `unattributed`, for the rule as a whole.
     */
    unchecked: { files: RuleDraftUncheckedFile[]; unattributed: string[] };
    /** Files in the rule's scope the pass skipped as binary: they hold a NUL byte. */
    binary: number;
    /**
     * Files and folders the data boundary kept the pass from reading: hidden, sensitive by name, or ignored by Git
     * while the repository follows `.gitignore`. A count only; their names stay out of the report.
     */
    leftOut: number;
    /**
     * Why Rerail could not read where the rule is added (the database, or the installed packs). The pass then covered
     * the draft's `folder`, else the whole repository, which may not be where the added rule would run.
     */
    notNarrowed?: string;
    /**
     * Why the run over the repository stopped before it finished: a `.rerail` rule's run past its deadline or memory
     * budget, or one that failed. `matches` is then empty, though the rule may match places there, and `ok` is false.
     */
    notCompleted?: string;
  } | null;
};

/** A draft the schema, the Engine, or a case rejects; `rules test` reports it rather than throwing. */
export class RuleDraftError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "RuleDraftError";
  }
}

/** Validation could not run; `rules test` reports `valid: null`. */
class UncheckedRuleDraftError extends RuleDraftError {
  constructor(message: string, readonly inactive?: CodeRuleLanguageNotSupported) {
    super(message);
    this.name = "UncheckedRuleDraftError";
  }
}

function issuesText(error: z.ZodError, prefix: readonly PropertyKey[] = []): string {
  return error.issues
    .map(issue => {
      const path = [...prefix, ...issue.path].map(String).join(".");
      return path.length === 0 ? issue.message : `${path}: ${issue.message}`;
    })
    .join("; ");
}

function parseCases<T>(schema: z.ZodType<T>, values: readonly unknown[], list: Expectation): Array<{ expected: Expectation; sample: T }> {
  return values.map((value, index) => {
    const parsed = schema.safeParse(value);
    if (!parsed.success) throw new RuleDraftError(issuesText(parsed.error, ["cases", list, index]));
    return { expected: list, sample: parsed.data };
  });
}

/** Validate a draft exactly as `PUT /api/library-rules/{id}` validates its body, plus the optional `cases`. */
export function parseRuleDraft(value: unknown): RuleDraft {
  const envelope = z.looseObject({ cases: z.unknown().optional() }).safeParse(value);
  if (!envelope.success) throw new RuleDraftError("the draft must be a JSON object");
  const { cases: rawCases, ...body } = envelope.data;
  const target = TARGET_FIELDS.find(field => field in body);
  if (target !== undefined) throw new RuleDraftError(`${target}: a draft is added to this checkout's repository and cannot name ${target}`);
  // The body's `rule` is a union of both kinds, whose failure names neither; a code draft is told what its rule lacks.
  if (body.kind === "code") {
    const rule = codeRuleSchema.safeParse(body.rule);
    if (!rule.success) throw new RuleDraftError(issuesText(rule.error, ["rule"]));
  }
  const upsert = libraryUpsertBodySchema.safeParse(body);
  if (!upsert.success) throw new RuleDraftError(issuesText(upsert.error));
  const folder = draftFolder(upsert.data.folder);
  const cases = draftCasesSchema.safeParse(rawCases ?? {});
  if (!cases.success) throw new RuleDraftError(issuesText(cases.error, ["cases"]));
  if (upsert.data.kind === "code") {
    const schema = codeRuleCaseSchema;
    return {
      kind: "code",
      rule: upsert.data.rule as CodeRule,
      folder,
      cases: [...parseCases(schema, cases.data.caught, "caught"), ...parseCases(schema, cases.data.passed, "passed")],
    };
  }
  let rule: ConversationRule;
  try {
    rule = parseConversationRule(upsert.data.rule);
  } catch (error) {
    throw new RuleDraftError(errorMessage(error));
  }
  return {
    kind: "conversation",
    rule,
    folder,
    cases: [...parseCases(conversationCaseSchema, cases.data.caught, "caught"), ...parseCases(conversationCaseSchema, cases.data.passed, "passed")],
  };
}

/**
 * A rule document on its own, as a worktree keeps one in `.rerail/rules`, as a draft with no cases: a JSON object that
 * names neither `kind` nor `rule`, a code rule when its `format` is the code rule format and else a conversation rule.
 */
function asDraft(value: unknown): unknown {
  if (typeof value !== "object" || value === null || Array.isArray(value) || "kind" in value || "rule" in value) return value;
  return { kind: "format" in value && value.format === CODE_RULE_FORMAT ? "code" : "conversation", rule: value };
}

/**
 * Internal testing: `rules test` and `rules add` take a conversation rule, or a rule on Block, only while its experiment
 * is on in this process. A rule of yours already on Block keeps it, so a draft that edits one may stay on Block. Tools
 * that check a pack's own rules parse drafts without this.
 */
function refuseExperimentsOff(draft: RuleDraft): RuleDraft {
  if (draft.kind === "conversation" && !conversationRulesEnabled()) throw new UncheckedRuleDraftError(experimentOffMessage("CONVERSATION_RULES"));
  if (draft.rule.mode === "block" && !blockModeEnabled() && storedLibraryMode(draft.rule.id) !== "block") {
    throw new UncheckedRuleDraftError(`${experimentOffMessage("BLOCK_MODE")} ${BLOCK_STEERS_NOTE} Set its mode to steer.`);
  }
  return draft;
}

/** The mode of the personal or library rule stored as `id`, read without recording anything; undefined where none is. */
function storedLibraryMode(id: string): RuleMode | undefined {
  if (personalRulesEnabled()) {
    const home = defaultRerailHome();
    const personal = loadPersonalCatalog(home);
    const personalEntry = personal.rules.get(id);
    if (personalEntry !== undefined) return personalEntry.document.rule.mode;
    if (personal.migrated) return undefined;
  }
  return readRecorded(database => getLibraryRule(database, id)?.document.rule.mode, () => undefined);
}

function repoAliasesOf(database: RerailDatabase, repositoryKey: string): readonly string[] {
  return listRepositories(database).find(repo => repo.repositoryKey === repositoryKey)?.aliases ?? [];
}

function personalHome(database: RerailDatabase): string | undefined {
  return personalRulesEnabled() ? personalHomeForDatabase(database.$client.name) : undefined;
}

function ownHoldsId(database: RerailDatabase, id: string): boolean {
  const home = personalHome(database);
  if (home !== undefined) {
    const personal = loadPersonalCatalog(home);
    if (personal.rules.has(id)) return true;
    if (personal.migrated) return false;
  }
  return libraryHoldsId(database, id);
}

function ownRuleDocumentAndMeta(database: RerailDatabase, id: string): { readonly document: RuleDocument; readonly copiedFromRuleId: string | null; readonly fileName?: string; readonly repositories?: readonly string[] } | undefined {
  const home = personalHome(database);
  if (home !== undefined) {
    const personal = loadPersonalCatalog(home);
    const entry = personal.rules.get(id);
    if (entry !== undefined) {
      return {
        document: entry.document,
        copiedFromRuleId: entry.copiedFromRuleId,
        fileName: entry.fileName,
        repositories: entry.repositories,
      };
    }
    if (personal.migrated) return undefined;
  }
  const sqlite = getLibraryRule(database, id);
  return sqlite === undefined ? undefined : { document: sqlite.document, copiedFromRuleId: sqlite.copiedFromRuleId };
}

function ownRuleFolders(database: RerailDatabase, repositoryKey: string, id: string): string[] {
  const home = personalHome(database);
  if (home !== undefined) {
    const personal = loadPersonalCatalog(home);
    const entry = personal.rules.get(id);
    if (entry !== undefined) {
      return [...(resolvePersonalTargetFolders(entry, repositoryKey, repoAliasesOf(database, repositoryKey)) ?? [])];
    }
    if (personal.migrated) return [];
  }
  return libraryRuleFolders(database, repositoryKey, id);
}

function ownCopiesIn(database: RerailDatabase, repositoryKey: string, sourceId: string): string[] {
  const copies = new Set<string>();
  const home = personalHome(database);
  const personal = home === undefined ? undefined : loadPersonalCatalog(home);
  if (personal !== undefined) {
    const aliases = repoAliasesOf(database, repositoryKey);
    for (const entry of personal.rules.values()) {
      if (entry.copiedFromRuleId !== sourceId) continue;
      if (personalTargetMatchesRepository(entry, repositoryKey, aliases)) copies.add(entry.ruleId);
    }
  }
  if (personal === undefined || !personal.migrated) {
    for (const id of rerailRuleCopiesIn(database, repositoryKey, sourceId)) copies.add(id);
  }
  return [...copies].sort();
}

/** The draft in `file`; with `bareRule`, a rule document on its own is read as a draft with no cases (`asDraft`), marked `bare`. */
export function readRuleDraft(file: string, options: { readonly bareRule?: boolean } = {}): RuleDraft {
  const text = readRuleFile(file, options.bareRule === true ? TEST_FILE_EXPECTED : ADD_FILE_EXPECTED);
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    throw new RuleDraftError(`${file} is not JSON: ${errorMessage(error)}`);
  }
  if (options.bareRule !== true) return parseRuleDraft(value);
  const wrapped = asDraft(value);
  const draft = parseRuleDraft(wrapped);
  return wrapped === value ? draft : { ...draft, bare: true };
}

function readRuleFile(file: string, expected: string): string {
  try {
    return readCliFile(file, expected);
  } catch (error) {
    throw new RuleDraftError(errorMessage(error));
  }
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function engineUnavailable(ruleId: string, reason: string): UncheckedRuleDraftError {
  return new UncheckedRuleDraftError(`the Engine is unavailable, so rule ${ruleId} cannot be checked: ${reason}`);
}

/** Compile with the same source text and bundled capabilities the catalog's compile check uses, keeping the result to evaluate. */
function compileCodeRule(rule: CodeRule): { binding: NativeBinding; compiled: NativeCompiledCodeRuleDsl } {
  const sourceText = stableJsonText(rule);
  if (sourceText === undefined) throw new RuleDraftError(new CodeRuleCompileError(rule.id, "the document is not JSON representable").message);
  let binding: NativeBinding;
  let capabilities: string;
  try {
    binding = loadNativeBinding();
    capabilities = readFileSync(resolve(bundledCodeRuleDslDirectory(), "capabilities.json"), "utf8");
  } catch (error) {
    throw engineUnavailable(rule.id, errorMessage(error));
  }
  try {
    return { binding, compiled: binding.CodeRuleDslRuntime.compile(sourceText, "json", capabilities) };
  } catch (error) {
    const reason = errorMessage(error);
    const inactive = languageNotSupportedOf(reason);
    const message = new CodeRuleCompileError(rule.id, reason).message;
    if (inactive !== undefined) throw new UncheckedRuleDraftError(message, inactive);
    throw new RuleDraftError(message);
  }
}

type SourceFile = { path: string; language: string; source: string } & SourceFileFacts;
/** The part of a page of the Engine's results the report reads: where each violation starts (zero-based), and each failure. */
const resultPageSchema = z.object({
  cursor: z.number().int().nonnegative(),
  done: z.boolean(),
  violations: z.array(z.object({
    path: z.string().optional(),
    span: z.object({ startLine: z.number().int(), startColumn: z.number().int() }).optional(),
  })),
  failures: z.array(z.object({ code: z.string(), message: z.string(), path: z.string().optional() })),
});
type Evaluation = Pick<z.infer<typeof resultPageSchema>, "violations" | "failures">;

/**
 * Violations and failures of `compiled` over `files`, in a private workspace with no content store attached. Import
 * targets resolve against the files below `root` the workspace does not hold, as in the daemon. The files go in the
 * batches an audit sends, with cross-file clauses held until a last empty apply sees them all; the whole result is
 * then read a page at a time, as an audit reads it.
 */
async function evaluate(binding: NativeBinding, compiled: NativeCompiledCodeRuleDsl, root: string, files: readonly SourceFile[]): Promise<Evaluation> {
  const workspace = new binding.CodeRuleDslWorkspace();
  try {
    workspace.addCodeRule(compiled);
    workspace.setRoot(resolve(root));
    const accepted = files.filter(file => workspace.acceptsPath(file.path));
    if (accepted.length === 0) return { violations: [], failures: [] };
    let revision = 0;
    let batch: SourceFile[] = [];
    let bytes = 0;
    for (const [index, file] of accepted.entries()) {
      batch.push(file);
      bytes += Buffer.byteLength(file.source);
      if (batch.length < BATCH_FILES && bytes < BATCH_BYTES && index < accepted.length - 1) continue;
      revision += 1;
      await workspace.applyBufferAsync(encodeCodeRuleWorkspaceRequest({ revision, files: batch, removed: [], deferGlobal: true }));
      batch = [];
      bytes = 0;
    }
    revision += 1;
    await workspace.applyBufferAsync(encodeCodeRuleWorkspaceRequest({ revision, files: [], removed: [], quiet: true }));
    const evaluation: Evaluation = { violations: [], failures: [] };
    let cursor = 0;
    while (true) {
      const page = resultPageSchema.parse(JSON.parse(await workspace.resultPageAsync(cursor, RESULT_PAGE_BYTES)));
      evaluation.violations.push(...page.violations);
      evaluation.failures.push(...page.failures);
      if (page.done) return evaluation;
      if (page.cursor <= cursor) throw new Error("the Engine's result pages did not advance");
      cursor = page.cursor;
    }
  } finally {
    workspace.close();
  }
}

/**
 * What some clause of the rule could not check: per path, the first such failure's message, and the distinct messages
 * of such failures that name no file (a cross-file query or a budget), which leave every file's verdict unknown. A
 * `source-partial` failure is neither: the clauses ran around syntax errors and what they found stands.
 */
function uncheckedPlaces(failures: Evaluation["failures"]): { files: Map<string, string>; unattributed: string[] } {
  const files = new Map<string, string>();
  const unattributed = new Set<string>();
  for (const failure of failures) {
    if (failure.code === "source-partial") continue;
    if (failure.path === undefined) unattributed.add(failure.message);
    else if (!files.has(failure.path)) files.set(failure.path, failure.message);
  }
  return { files, unattributed: [...unattributed] };
}

async function policyCaseResult(
  binding: NativeBinding,
  compiled: NativeCompiledCodeRuleDsl,
  root: string,
  { expected, sample }: { expected: Expectation; sample: CodeRuleCase },
): Promise<RuleDraftCaseResult> {
  // An unlisted file is read as text, but only for a rule that reads text, as audits read it.
  const language = languageFor(sample.path) ?? (compiled.readsText() ? UNLISTED_TEXT_LANGUAGE : undefined);
  let caught = false;
  let note = "";
  if (!compiled.inScope(sample.path)) note = " (outside the files this rule covers)";
  else if (language === undefined) note = " (not read: no language lists this file, and this rule has no regex or file clause)";
  else {
    // The graph reads the sample in place of the repository's file at its path.
    const facts = await sourceFileFacts(root, sample.path, language, undefined, compiled.readsServerGraph(), { path: sample.path, source: sample.content });
    const file = { path: sample.path, language, source: sample.content, ...facts };
    const evaluation = await evaluate(binding, compiled, root, [file]);
    caught = evaluation.violations.some(violation => violation.path === undefined || violation.path === sample.path);
    // A violation stands whatever else failed; without one, a clause that could not check the file decides nothing.
    const unchecked = caught ? undefined : uncheckedPlaces(evaluation.failures);
    const notChecked = unchecked === undefined ? undefined : (unchecked.files.get(sample.path) ?? unchecked.unattributed[0]);
    if (notChecked !== undefined) return { expected, caught, ok: false, label: sample.path, notChecked };
  }
  return { expected, caught, ok: caught === (expected === "caught"), label: `${sample.path}${note}` };
}

/**
 * One file a repository scan would read, with its size on disk; `"binary"` when it holds a NUL byte, and undefined
 * when it is over the byte bounds. Either way the scan skips it.
 */
async function repositoryFile(
  compiled: NativeCompiledCodeRuleDsl,
  root: string,
  path: string,
  language: CodeRuleSourceLanguage,
  bytesSoFar: number,
  cache: SourceFactsCache,
): Promise<{ file: SourceFile; size: number } | "binary" | undefined> {
  const absolute = join(root, path);
  const size = (await stat(absolute)).size;
  if (size > MAX_SOURCE_BYTES || bytesSoFar + size > AUDIT_MAX_SOURCE_BYTES) return undefined;
  const source = await readFile(absolute);
  if (source.includes(0)) return "binary";
  return {
    file: { path, language, source: source.toString("utf8"), ...(await sourceFileFacts(root, path, language, cache, compiled.readsServerGraph())) },
    size,
  };
}

/**
 * One file a `.rerail` rule's run would read, with its size on disk, under the bounds a repository scan keeps:
 * `"binary"` when it holds a NUL byte, and undefined when it is over the byte bounds. Either way the pass skips it.
 * Its text is kept for the matches' lines; the `.rerail` runner reads the file itself.
 */
async function rerailRepositoryFile(root: string, path: string, bytesSoFar: number): Promise<{ file: PassFile; size: number } | "binary" | undefined> {
  const absolute = join(root, path);
  const size = (await stat(absolute)).size;
  if (size > MAX_SOURCE_BYTES || bytesSoFar + size > AUDIT_MAX_SOURCE_BYTES) return undefined;
  const source = await readFile(absolute);
  if (source.includes(0)) return "binary";
  return { file: { path, source: source.toString("utf8") }, size };
}

async function sortedEntries(directory: string): Promise<Dirent[]> {
  const entries: Dirent[] = [];
  for await (const entry of await opendir(directory)) entries.push(entry);
  return entries.sort((left, right) => left.name.localeCompare(right.name));
}

/**
 * What `read` finds in the database, opened read-only so nothing is recorded; `otherwise` where Rerail cannot tell,
 * given the error that kept it from reading (none where there is no database).
 */
function readRecorded<T>(read: (database: RerailDatabase) => T, otherwise: (error?: unknown) => T, databasePath = defaultRerailDatabasePath()): T {
  if (!existsSync(databasePath)) return otherwise();
  let database: RerailDatabase | undefined;
  try {
    database = openRerailDatabase(databasePath, { readonly: true });
    return read(database);
  } catch (error) {
    return otherwise(error);
  } finally {
    database?.$client.close();
  }
}

/**
 * The checkout at `path`, read without recording anything. In a coding agent's session ({@link agentSession}) only one
 * what Rerail recorded places ({@link placedCheckout}): a checkout its remote or a clone id file alone, which the agent
 * can set, would place in another repository is none, so `rules test` and `rules show` tell it nothing of that one.
 */
function readableCheckout(database: RerailDatabase, path: string): CheckoutContext | undefined {
  if (agentSession() === undefined) return lookupCheckout(database, path);
  const placed = placedCheckout(createCheckoutResolver(database), path);
  return placed?.recorded === true ? placed.checkout : undefined;
}

/** Whether `root`'s repository follows `.gitignore`, read without recording anything: on where Rerail cannot tell. */
function repositoryFollowsGitignore(root: string): boolean {
  return readRecorded(database => followsGitignore(database, readableCheckout(database, root)), () => true);
}

/**
 * The installed packs' rules as their manifests list them, read without compiling: compiling every installed pack's
 * rules (`loadRuleCatalog`) would cost each `rules test` seconds. So a rule of a pack the engine refuses counts as a
 * By Rerail rule here, though `rules add` would neither copy it nor refuse a draft over it. The engine's readings of
 * the packs' `.rerail` rules are those kept in the home (`packCompileChecks`), so a pack read before starts no engine
 * child; nothing is written back, which would drop the compile verdicts this read does not use.
 */
function listedRuleCatalog(): RuleCatalog {
  const home = defaultRerailHome();
  return readRuleCatalog(installedPackDirectories(home), { coreVersion: activeCoreVersion(home), compileChecks: packCompileChecks(home) });
}

/** What `rules add` would do with a draft in a repository, as far as `rules test` reads it. */
interface DraftPlacement {
  /** The folders the rule would run at; none where it is added nowhere and the draft names no folder. */
  readonly folders: readonly string[];
  /** Why `rules add` would refuse the draft as it is. */
  readonly refusal: string | undefined;
  /** Why Rerail could not read where the rule is added. */
  readonly unread: string | undefined;
}

/**
 * Where `rules add` would have the draft's rule run in `root`'s repository, and why it would refuse the draft, read
 * without recording anything. A draft that keeps a By Rerail rule's id is stored as your copy, added where the
 * original is, and takes no folder ({@link addRerailRuleCopy}); a rule of your own stays where it is added, with the
 * draft's folder as one more ({@link attachLibraryRule}). The packs are read only for an id a pack rule can have that
 * your library does not hold, and for your copy of a pack rule that is not added here.
 */
function draftPlacement(id: string, folder: string | undefined, root: string): DraftPlacement {
  const named = folder === undefined ? [] : [folder];
  return readRecorded<DraftPlacement>(database => {
    const checkout = readableCheckout(database, root);
    if (checkout === undefined) return { folders: named, refusal: undefined, unread: undefined };
    if (RULE_PACK_RULE_ID.test(id) && !ownHoldsId(database, id)) {
      const ruleCatalog = listedRuleCatalog();
      if (ruleCatalog.documents.has(id)) {
        const folders = rerailRuleFolders(database, ruleCatalog, checkout.repositoryKey, id);
        return { folders, refusal: copyRefusal(database, ruleCatalog, checkout, id, folder), unread: undefined };
      }
    }
    const elsewhere = copyFromElsewhereRefusal(database, checkout, id, listedRuleCatalog);
    const folders = [...ownRuleFolders(database, checkout.repositoryKey, id), ...named];
    return { folders, refusal: elsewhere, unread: undefined };
  }, error => ({ folders: named, refusal: undefined, unread: error === undefined ? undefined : errorMessage(error) }));
}

/**
 * Where the repository pass looks: the folders `rules add` would have the draft's rule run at, outermost only, so
 * the pass counts what the added rule would catch. The whole repository (`""`) for a rule added nowhere that names no
 * folder, as `rules add` adds it, and where Rerail cannot tell.
 */
function passFolders(placed: readonly string[]): string[] {
  const folders = [...new Set(placed)].sort();
  if (folders.length === 0) return [""];
  return folders.filter(folder => !folders.some(outer => outer !== folder && folderContains(outer, folder)));
}

/**
 * The repository pass's data boundary: whether it must not read the file or folder at `path`, since the lines it
 * matches go back to the agent that ran it. A hidden or sensitive path is always withheld, as is a checkout of its own
 * nested in this one (its files answer to its own ignore rules and setting, which this pass does not read). A path
 * Git ignores is withheld unless a person turned the repository's `followGitignore` off; a tracked file never is.
 * Where the pass follows `.gitignore` in a Git checkout but Git's rules cannot be read, nothing can be told apart, so
 * the pass refuses rather than read what may be ignored.
 */
function repositoryBoundary(binding: NativeBinding, root: string): (path: string, directory: boolean) => boolean {
  let ignored = (_path: string, _directory: boolean): boolean => false;
  if (repositoryFollowsGitignore(root)) {
    let matcher: NativeGitIgnoreMatcher | null;
    try {
      matcher = nativeGitAccess(binding).openGitIgnoreMatcher(root);
    } catch (error) {
      throw new RuleDraftError(`Git's ignore rules for ${root} could not be read, so the repository pass was not run: ${errorMessage(error)}`);
    }
    if (matcher === null && existsSync(join(root, ".git"))) {
      throw new RuleDraftError(`Git's ignore rules for ${root} could not be read, so the repository pass was not run`);
    }
    if (matcher !== null) {
      const opened = matcher;
      ignored = (path, directory) => {
        try {
          return opened.ignored(path, directory);
        } catch {
          return true;
        }
      };
    }
  }
  return (path, directory) =>
    deniedByPathBoundary(path) || (directory && existsSync(join(root, path, ".git"))) || ignored(path, directory);
}

/**
 * Every regular file under `root` a scan visits, as a `/`-separated path below it, depth-first in name order, skipping
 * ignored directories, symlinks and the folders `prune` refuses.
 */
async function* repositoryPaths(root: string, prune: (path: string) => boolean): AsyncGenerator<string> {
  const pending = [root];
  while (pending.length > 0) {
    const directory = pending.pop()!;
    for (const entry of await sortedEntries(directory)) {
      const absolute = join(directory, entry.name);
      const path = relative(root, absolute).split(sep).join("/");
      if (entry.isDirectory()) {
        if (!IGNORED_DIRECTORIES.has(entry.name) && !prune(path)) pending.push(absolute);
      } else if (entry.isFile()) yield path;
    }
  }
}

/** A file a repository pass read: its path below the repository, and its text. */
type PassFile = { readonly path: string; readonly source: string };

/** How a repository pass reads the files of its rule: which files the rule takes, and how one is read. */
interface PassReader<T extends PassFile> {
  takes(path: string): boolean;
  /** The file at `path`, or `"binary"` or undefined where the pass skips it ({@link repositoryFile}). */
  read(path: string, bytesSoFar: number): Promise<{ file: T; size: number } | "binary" | undefined>;
}

/** How the pass reads files for the compiled rule `compiled`: in its scope, of a language it reads, with their facts. */
function compiledReader(compiled: NativeCompiledCodeRuleDsl, root: string): PassReader<SourceFile> {
  // An unlisted file is read as text, but only for a rule that reads text, as audits read it.
  const readsText = compiled.readsText();
  const languageOf = (path: string): CodeRuleSourceLanguage | undefined => languageFor(path) ?? (readsText ? UNLISTED_TEXT_LANGUAGE : undefined);
  const cache = sourceFactsCache();
  return {
    takes: path => languageOf(path) !== undefined && compiled.inScope(path),
    read: (path, bytesSoFar) => repositoryFile(compiled, root, path, languageOf(path)!, bytesSoFar, cache),
  };
}

/** How the pass reads files for the `.rerail` rule `rule`: those its `.language` and `.scope` take, as its run selects them. */
function rerailReader(rule: Pick<RerailRule, "scope" | "language">, root: string): PassReader<PassFile> {
  return { takes: path => inRuleScope(rule, path), read: (path, bytesSoFar) => rerailRepositoryFile(root, path, bytesSoFar) };
}

/**
 * The files in `folders` a repository scan would hand the rule `reader` reads for (the same ignored directories,
 * file types and bounds) that the data boundary lets the pass read, how many files and folders it left out, and how
 * many in-scope files it skipped as binary. A file outside `folders` is not the rule's to check, as in a session or
 * an audit, so it is neither read nor counted.
 */
async function repositoryFiles<T extends PassFile>(
  binding: NativeBinding,
  root: string,
  folders: readonly string[],
  reader: PassReader<T>,
): Promise<{ files: T[]; leftOut: number; binary: number }> {
  const withheld = repositoryBoundary(binding, root);
  const covered = (path: string): boolean => folders.some(folder => folderContains(folder, path));
  const walk: PassWalk<T> = { files: [], bytes: 0, leftOut: 0, binary: 0 };
  const prune = (path: string): boolean => {
    // A folder above one of `folders` is walked to reach it.
    if (!covered(path) && !folders.some(folder => folderContains(path, folder))) return true;
    if (!withheld(path, true)) return false;
    walk.leftOut += 1;
    return true;
  };
  for await (const path of repositoryPaths(root, prune)) {
    if (walk.files.length >= AUDIT_MAX_FILES) break;
    if (covered(path) && reader.takes(path)) await takeFile(walk, path, withheld(path, false), reader);
  }
  return { files: walk.files, leftOut: walk.leftOut, binary: walk.binary };
}

/** What a repository pass's walk has so far: the files read, their bytes, and the counts of those it skipped. */
interface PassWalk<T> {
  readonly files: T[];
  bytes: number;
  leftOut: number;
  binary: number;
}

/** Reads `path`, a file the rule takes, into `walk`, unless the data boundary withholds it or the pass skips it. */
async function takeFile<T extends PassFile>(walk: PassWalk<T>, path: string, withheld: boolean, reader: PassReader<T>): Promise<void> {
  if (withheld) {
    walk.leftOut += 1;
    return;
  }
  const read = await reader.read(path, walk.bytes);
  if (read === "binary") walk.binary += 1;
  if (read === undefined || read === "binary") return;
  walk.bytes += read.size;
  walk.files.push(read.file);
}

/**
 * Each place found in `files`, as the report lists it, in path, line and column order: a one-based line and column
 * and the line's text, from `files`; none of them for a place with no span, a match on the file's path.
 */
function repositoryMatches(
  found: ReadonlyArray<{ path?: string | undefined; span?: { startLine: number; startColumn: number } | undefined }>,
  files: readonly PassFile[],
): RuleDraftRepositoryMatch[] {
  const sources = new Map(files.map(file => [file.path, file.source]));
  const lines = new Map<string, string[]>();
  return found
    .map(({ path = "", span }): RuleDraftRepositoryMatch => {
      if (span === undefined) return { path };
      if (!lines.has(path)) lines.set(path, sources.get(path)?.split("\n") ?? []);
      const text = (lines.get(path)![span.startLine] ?? "").trim().slice(0, MATCH_TEXT_LENGTH);
      return { path, line: span.startLine + 1, column: span.startColumn + 1, text };
    })
    .sort((left, right) => left.path.localeCompare(right.path) || (left.line ?? 0) - (right.line ?? 0) || (left.column ?? 0) - (right.column ?? 0));
}

async function repositoryPass(
  binding: NativeBinding,
  compiled: NativeCompiledCodeRuleDsl,
  root: string,
  folders: string[],
): Promise<NonNullable<RuleDraftReport["repository"]>> {
  const { files, leftOut, binary } = await repositoryFiles(binding, root, folders, compiledReader(compiled, root));
  const evaluation = await evaluate(binding, compiled, root, files);
  // A match on the file's path has no span: it is the whole file, with no line.
  const matches = repositoryMatches(evaluation.violations, files);
  const { files: uncheckedFiles, unattributed } = uncheckedPlaces(evaluation.failures);
  const unchecked = [...uncheckedFiles]
    .map(([path, message]) => ({ path, message }))
    .sort((left, right) => left.path.localeCompare(right.path));
  return { folders, matches, unchecked: { files: unchecked, unattributed }, binary, leftOut };
}

function conversationCaseResults(rule: ConversationRule, cases: ReadonlyArray<{ expected: Expectation; sample: ConversationCase }>): RuleDraftCaseResult[] {
  let registry: ConversationRuleRegistry;
  try {
    registry = new ConversationRuleRegistry({
      modelPath: resolveModelPath(process.cwd()),
    });
  } catch (error) {
    throw engineUnavailable(rule.id, errorMessage(error));
  }
  try {
    registry.replace([rule]);
  } catch (error) {
    throw new RuleDraftError(errorMessage(error));
  }
  return cases.map(({ expected, sample }) => {
    const caught = registry.match(sample, { respectRepeat: false }).some(match => match.ruleId === rule.id);
    const text = sample.text.length > CASE_LABEL_LENGTH ? `${sample.text.slice(0, CASE_LABEL_LENGTH - 1)}…` : sample.text;
    return { expected, caught, ok: caught === (expected === "caught"), label: `${sample.source}: ${text}` };
  });
}

async function policyCaseResults(
  binding: NativeBinding,
  compiled: NativeCompiledCodeRuleDsl,
  root: string,
  cases: ReadonlyArray<{ expected: Expectation; sample: CodeRuleCase }>,
): Promise<RuleDraftCaseResult[]> {
  const results: RuleDraftCaseResult[] = [];
  for (const entry of cases) results.push(await policyCaseResult(binding, compiled, root, entry));
  return results;
}

/**
 * Run a draft's cases as `rules test` runs them, with import targets resolved against `root`, and skip its
 * repository pass. A draft the Engine refuses throws `RuleDraftError`.
 */
export async function testRuleDraftCases(draft: RuleDraft, root: string): Promise<RuleDraftCaseResult[]> {
  if (draft.kind === "conversation") return conversationCaseResults(draft.rule, draft.cases);
  const { binding, compiled } = compileCodeRule(draft.rule);
  return policyCaseResults(binding, compiled, root, draft.cases);
}

/**
 * Try a draft without storing it: validate it as storing would, run its cases, and for a policy rule count its
 * matches in `repo`'s files, in the folders `rules add` would have it run at, saying where `rules add` would refuse
 * it ({@link draftPlacement}). Nothing is written to the catalog or the content store.
 */
export async function testRuleDraft(draft: RuleDraft, repo: string): Promise<RuleDraftReport> {
  const untitled = draft.bare === true ? undefined : untitledRuleRefusal(draft.rule);
  if (draft.kind === "conversation") {
    const cases = conversationCaseResults(draft.rule, draft.cases);
    return { ok: cases.every(result => result.ok), valid: true, ...(untitled === undefined ? {} : { refusal: untitled }), cases, repository: null };
  }
  const { binding, compiled } = compileCodeRule(draft.rule);
  const root = repositoryIdentityLocation(repo).workspaceRoot;
  const cases = await policyCaseResults(binding, compiled, root, draft.cases);
  const placement = draftPlacement(draft.rule.id, draft.folder, root);
  const { folders, unread } = placement;
  const refusal = untitled ?? placement.refusal;
  const pass = await repositoryPass(binding, compiled, root, passFolders(folders));
  const repository = unread === undefined ? pass : { ...pass, notNarrowed: unread };
  return { ok: cases.every(result => result.ok), valid: true, ...(refusal === undefined ? {} : { refusal }), cases, repository };
}

/**
 * `testRuleDraft` for a draft file, or a rule document on its own (a worktree's `.rerail/rules/<name>.json`), which has
 * no cases; an unreadable or invalid draft is reported, not thrown.
 */
export async function testRuleDraftFile(file: string, repo: string): Promise<RuleDraftReport> {
  try {
    return await testRuleDraft(refuseExperimentsOff(readRuleDraft(file, { bareRule: true })), repo);
  } catch (error) {
    if (error instanceof UncheckedRuleDraftError) {
      const reason = error.inactive === undefined ? { error: error.message } : { inactive: error.inactive };
      return { ok: false, valid: null, ...reason, cases: [], repository: null };
    }
    if (!(error instanceof RuleDraftError)) throw error;
    return { ok: false, valid: false, error: error.message, cases: [], repository: null };
  }
}

/**
 * A repository pass of the `.rerail` rule at `path` (`rule`, its reading), as {@link repositoryPass} makes for a
 * compiled rule: the same files, read under the same boundary, each its `.language` and `.scope` take, run by the
 * `.rerail` runner with its deadline and memory budgets. What the runner could not run is unchecked for the rule as a
 * whole; a run it stopped or that failed is `notCompleted`, with no matches.
 */
async function rerailRepositoryPass(
  binding: NativeBinding,
  path: string,
  rule: RerailRule,
  root: string,
  folders: string[],
): Promise<NonNullable<RuleDraftReport["repository"]>> {
  const { files, leftOut, binary } = await repositoryFiles(binding, root, folders, rerailReader(rule, root));
  const pass = { folders, matches: [], unchecked: { files: [], unattributed: [] }, binary, leftOut };
  if (files.length === 0) return pass;
  const outcome = await runRerailPolicies({ root, policies: [path], inputFiles: files.map(file => file.path) });
  if (outcome.status !== "completed") return { ...pass, notCompleted: stoppedRunText(outcome) };
  const read = new Set(files.map(file => file.path));
  // The run reads only the files it was given; a finding elsewhere is none of this pass's.
  const found = outcome.findings.filter(finding => read.has(finding.path)).map(finding => ({ path: finding.path, span: finding.span ?? undefined }));
  const unattributed = outcome.failures.map(failure => `the .rerail engine could not run the rule: ${failure.message}`);
  return { ...pass, matches: repositoryMatches(found, files), unchecked: { files: [], unattributed } };
}

/** Why a `.rerail` run gave no findings, and the setting that raises the budget it passed. */
function stoppedRunText(outcome: Exclude<RrRunOutcome, { status: "completed" }>): string {
  if (outcome.status === "failed") return `the .rerail run failed: ${outcome.message}`;
  if (outcome.reason === "deadline") return `the .rerail run was stopped past its deadline of ${outcome.budgets.deadlineMs} ms (RERAIL_RR_DEADLINE_MS raises it)`;
  if (outcome.reason === "memory") return `the .rerail run was stopped when its memory passed ${Math.round(outcome.budgets.memoryBytes / 1024 ** 2)} MiB (RERAIL_RR_MEMORY_MB raises it)`;
  return "the .rerail run was stopped";
}

/**
 * Why `rules add` would refuse the `.rerail` rule in `file` (`rule`, as {@link readRerailTest} read it) for what it
 * says, in the words it gives: a limit a rule outside a pack has, no `.description`, or a `.test` block that fails,
 * where its tests ran (`tests`).
 */
function rerailContentRefusal(file: RerailFile, rule: RerailRule, tests: AddedRuleTests): string | undefined {
  const created = file.described.ok ? createdRerailRuleOf(file.described, file.source) : undefined;
  if (created?.ok === false) return created.reason;
  if (rule.description === null) return noDescriptionText(file.path);
  return testsRefusal(file, tests);
}

/** Why `rules add` would refuse `file` for its `.test` blocks: one that ran failed, or none ran. */
function testsRefusal(file: RerailFile, tests: AddedRuleTests): string | undefined {
  const failed = tests.results.filter(result => result.status !== "pass").map(failedTestText);
  if (failed.length > 0) return failedTestsText(file.path, failed);
  return tests.results.length === 0 && tests.notRun !== undefined ? noTestRanText(file.path, tests.notRun) : undefined;
}

/** The rule `id` holds where `rules add` would read the edit of it from, read in `database`: yours, else a pack's. */
function editedRuleOf(database: RerailDatabase, id: string): RuleDocument | undefined {
  return ownHoldsId(database, id) ? ownRuleDocumentAndMeta(database, id)?.document : listedRuleCatalog().documents.get(id);
}

/**
 * `rules test` of a `.rerail` rule file: its `.test` blocks, run by the Engine, and the repository pass a draft gets
 * ({@link rerailRepositoryPass}), in the folders `rules add` of the file would have the rule run at, saying where
 * `rules add` would refuse it. A file that cannot be read, or that the engine refuses, is reported, not thrown; a file
 * with no `.test` blocks is no pass. Nothing is stored.
 */
export async function testRerailRuleFile(file: string, repo: string): Promise<RuleDraftReport> {
  const directory = mkdtempSync(join(tmpdir(), "rerail-rules-test-"));
  try {
    const read = readRerailTest(file, directory);
    if ("valid" in read) return read;
    const { rerail, rule, tests, binding } = read;
    const root = repositoryIdentityLocation(repo).workspaceRoot;
    const placement = draftPlacement(rerail.id, undefined, root);
    const refusal = rerailContentRefusal(rerail, rule, tests) ?? placement.refusal;
    const pass = await rerailRepositoryPass(binding, rule.path, rule, root, passFolders(placement.folders));
    const repository = placement.unread === undefined ? pass : { ...pass, notNarrowed: placement.unread };
    const run = { tests: tests.results, ...(tests.notRun === undefined ? {} : { testsNotRun: tests.notRun }) };
    return { ok: rerailTestOk(tests, repository), valid: true, ...(refusal === undefined ? {} : { refusal }), cases: [], ...run, repository };
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

/**
 * A `.rerail` rule file as `rules add` reads it ({@link addedRerailRule}, written out under `directory`, a folder of
 * this run's own) and its `.test` blocks as it runs them ({@link addedRuleTests}); or the report of one it could not
 * read or refused. A file the engine reads where it is runs from there; one it does not, a copy of a `.rerail` rule
 * saved without the files the original includes, runs from what `rules add` would store.
 */
function readRerailTest(file: string, directory: string): { rerail: RerailFile; rule: RerailRule; tests: AddedRuleTests; binding: NativeBinding } | RuleDraftReport {
  try {
    const rerail = readRerailFile(file, TEST_FILE_EXPECTED);
    const rule = rerail.described.ok ? rerailRuleOf([{ described: rerail.described, source: rerail.source }]) : editedRule(rerail, directory);
    return { rerail, rule, tests: engineTests(rerail, rule), binding: loadNativeBinding() };
  } catch (error) {
    if (error instanceof UncheckedRuleDraftError) {
      return { ok: false, valid: null, error: error.message, cases: [], repository: null };
    }
    if (!(error instanceof RuleDraftError)) throw error;
    return { ok: false, valid: false, error: error.message, cases: [], repository: null };
  }
}

/**
 * The rule `id` holds where `rules add` would read an edit of it from ({@link editedRuleOf}), read without recording
 * anything: an installed pack's where Rerail cannot read your library.
 */
function editedRuleBefore(id: string): RuleDocument | undefined {
  return readRecorded(database => editedRuleOf(database, id), () => listedRuleCatalog().documents.get(id));
}

/**
 * `file`, which the engine does not read where it is, read as `rules add` stores an edit of the `.rerail` rule its
 * id names, with the files that rule includes ({@link addedRerailRule}). Where it edits none, its tests are run for
 * the engine's refusal first: a broken install's names the file it left out, where the reading only fails on it.
 */
function editedRule(file: RerailFile, directory: string): RerailRule {
  const base = editedRuleBefore(file.id);
  if (base?.kind !== "rerail") engineTestResults(file.path);
  return addedRerailRule(file, base, directory, file.id);
}

/** {@link addedRuleTests}, the Engine's refusal of the file as a {@link RuleDraftError}. */
function engineTests(file: RerailFile, stored: RerailRule): AddedRuleTests {
  try {
    return addedRuleTests(file, stored);
  } catch (error) {
    throw new RuleDraftError(errorMessage(error));
  }
}

/** {@link rrTestResults}, the Engine's refusal of the file or of a broken install as a {@link RuleDraftError}. */
function engineTestResults(file: string): NativeRrTestResult[] {
  try {
    return rrTestResults(file);
  } catch (error) {
    throw new RuleDraftError(errorMessage(error));
  }
}

/**
 * Whether `rules test` of a `.rerail` file passes: the run over the repository finished, one `.test` block at least
 * ran, and every one that ran passed; those that read fixture files that are not there are not run, and the report
 * says so. A file with no `.test` blocks, or none that ran, proves nothing, so a script or CI step never reads it as a
 * pass, and `rules add` refuses one none of whose tests ran.
 */
function rerailTestOk(tests: AddedRuleTests, repository: NonNullable<RuleDraftReport["repository"]>): boolean {
  // Tests that read fixture files that are not there are not run, as `rules add` adds the rule without them; but one
  // test at least must run, as for a file with no tests.
  return repository.notCompleted === undefined && tests.results.length > 0 && tests.results.every(result => result.status === "pass");
}

export interface AddRuleOptions {
  readonly location?: RuleLocation;
  readonly allRepos?: boolean;
}

export interface AddedRule {
  ruleId: string;
  repositoryName: string;
  /** The repository folders the rule was added at; `""` is the whole repository. */
  folders: readonly string[];
  /** The By Rerail rule the draft edited, stored as `ruleId`, a copy of it; null for a rule changed or added as it is. */
  copiedFromRuleId: string | null;
  /** Whether adding the rule set the repository up, with this rule as its only one. */
  setUp: boolean;
  /** The mode the rule's content sets; `block` steers until block enforcement lands. */
  mode: RuleMode;
  /** Where the rule was saved (`team` in `.rerail/rules/` or `personal` in `~/.rerail/rules/`). */
  location?: RuleLocation;
  /** Absolute path of the rule file on disk when written as a filesystem team or personal rule. */
  filePath?: string;
  /** Repository-relative path when saved as a team rule in `.rerail/rules/`. */
  relativePath?: string;
  /** What else the person should know: for a `.rerail` rule, that its `.test` blocks could not run, and why. */
  notes: readonly string[];
  /** The compiler's reason the stored rule does not run, printed separately on stderr. */
  inactiveNotes: readonly string[];
}

function libraryWriteError(error: unknown, ruleId: string): RuleDraftError {
  if (error instanceof EngineUnavailableError) return new RuleDraftError(`the Engine is unavailable, so rule ${ruleId} cannot be checked`);
  return new RuleDraftError(errorMessage(error));
}

/** Why the By Rerail rule `id` has no copy to make in the repository `name`. */
function notAddedText(id: string, name: string): string {
  return `${id} is not added to ${name}, so there is nothing here for your copy to replace`;
}

/** Names the copies of `id` the repository `name` already has: the first is the one to change. */
function copyAddedText(id: string, name: string, copies: readonly string[]): string {
  return `${name} already has your copy of ${id}, ${copies.join(", ")}. Change that one: rerail rules show ${copies[0]}`;
}

/** The repository `name`, or a folder of it. */
function placeText(name: string, folder: string): string {
  return folder === "" ? name : `${name}/${folder}`;
}

/**
 * Why `rules add` refuses a draft that keeps the By Rerail rule's id, where it does: the draft names a folder, the
 * checkout's repository already has a copy of the rule (that copy is the one to change), or the original is not
 * added there. `rules test` reports the same.
 */
function copyRefusal(database: RerailDatabase, ruleCatalog: RuleCatalog, checkout: CheckoutContext, sourceId: string, folder: string | undefined): string | undefined {
  const name = repositoryName(checkout.checkoutPath);
  if (folder !== undefined) return `folder: your copy of ${sourceId} is added where ${sourceId} is, so the draft cannot name a folder`;
  const copies = ownCopiesIn(database, checkout.repositoryKey, sourceId);
  if (copies.length > 0) return copyAddedText(sourceId, name, copies);
  return rerailRuleFolders(database, ruleCatalog, checkout.repositoryKey, sourceId).length === 0 ? notAddedText(sourceId, name) : undefined;
}

/**
 * Store an edit of the By Rerail rule `sourceId` as your copy: added wherever
 * the original is in the checkout's repository, and switches the original off there.
 */
function addRerailRuleCopy(
  database: RerailDatabase, ruleCatalog: RuleCatalog, checkout: CheckoutContext, sourceId: string, folder: string | undefined, edited: unknown, changedByAgent: boolean,
): AddedRule {
  const refusal = copyRefusal(database, ruleCatalog, checkout, sourceId, folder);
  if (refusal !== undefined) throw new RuleDraftError(refusal);
  const home = personalHome(database);
  if (home !== undefined) {
    let copied;
    try {
      copied = copyRerailRuleToPersonal(database, home, ruleCatalog, checkout.repositoryKey, sourceId, edited, { changedByAgent });
    } catch (error) {
      throw error instanceof RuleDraftError ? error : libraryWriteError(error, sourceId);
    }
    const document = copied.entry.document;
    return {
      ruleId: document.rule.id, repositoryName: repositoryName(checkout.checkoutPath),
      folders: copied.folders, copiedFromRuleId: sourceId, setUp: false, mode: document.rule.mode,
      location: "personal",
      filePath: join(personalRulesDirectory(home), copied.entry.fileName),
      notes: [],
      inactiveNotes: storedCodeRuleNotes(document),
    };
  }
  let copied: CopiedRule;
  try {
    copied = copyRerailRuleToLibrary(database, ruleCatalog, checkout.repositoryKey, sourceId, edited, { changedByAgent });
  } catch (error) {
    throw libraryWriteError(error, sourceId);
  }
  const document = copied.rule.document;
  return {
    ruleId: document.rule.id, repositoryName: repositoryName(checkout.checkoutPath),
    folders: copied.folders, copiedFromRuleId: sourceId, setUp: false, mode: document.rule.mode, notes: [],
    inactiveNotes: storedCodeRuleNotes(document),
  };
}

/** An edit `rules add` stores as your rule `id`: a draft's rule, or a `.rerail` rule file. */
interface LibraryEdit {
  readonly id: string;
  /** The folder a draft names; a `.rerail` file names none. */
  readonly folder: string | undefined;
  /** What a copy of the rule it edits is made of: a draft's rule body, or the file read under the copy's id ({@link RerailEdit}). */
  readonly edited: unknown;
  /** The edit as your rule `id`, validated as a write validates it; it throws where it is refused. */
  readonly document: () => RuleDocument;
}

/** A draft as an edit `rules add` stores. */
function draftEdit(draft: RuleDraft): LibraryEdit {
  return { id: draft.rule.id, folder: draft.folder, edited: draft.rule, document: () => validateLibraryDocument(draft.rule, draft.kind) };
}

/** `edit`'s document, or the {@link RuleDraftError} that says why it is refused. */
function validatedEdit(edit: LibraryEdit): RuleDocument {
  try {
    return edit.document();
  } catch (error) {
    throw error instanceof RuleDraftError ? error : libraryWriteError(error, edit.id);
  }
}

/**
 * Why `rules add` refuses your copy of a rule made for another repository, where the original runs and the copy is not
 * added: both would steer, as making the copy turned the original off only where the copy was added. `rules test`
 * reports the same. `ruleCatalog` is read only for a copy whose original is not added as your rule.
 */
function copyFromElsewhereRefusal(database: RerailDatabase, checkout: CheckoutContext, id: string, ruleCatalog: () => RuleCatalog): string | undefined {
  const copiedFrom = ownRuleDocumentAndMeta(database, id)?.copiedFromRuleId ?? null;
  if (copiedFrom === null || ownRuleFolders(database, checkout.repositoryKey, id).length > 0) return undefined;
  const originalRuns = ownRuleFolders(database, checkout.repositoryKey, copiedFrom).length > 0
    || rerailRuleFolders(database, ruleCatalog(), checkout.repositoryKey, copiedFrom).length > 0;
  if (!originalRuns) return undefined;
  const name = repositoryName(checkout.checkoutPath);
  return `${id} is your copy of ${copiedFrom} for another repository, and ${copiedFrom} runs in ${name}, so both would steer here. To change ${copiedFrom} here: rerail rules show ${copiedFrom}`;
}

/**
 * Add your library rule `id` to the checkout's repository at `folder` (a draft's), setting the repository up with it if
 * it is not yet. A rule already added there stays where it is when no folder is named, as a draft from `rules show`
 * names none: changing a rule never widens where it runs. A draft that names `""` adds it to the whole repository.
 */
function attachLibraryRule(database: RerailDatabase, checkout: CheckoutContext, id: string, wanted: string | undefined): { folders: string[]; setUp: boolean } {
  const attached = libraryRuleFolders(database, checkout.repositoryKey, id);
  if (wanted === undefined && attached.length > 0) return { folders: attached, setUp: false };
  const folder = wanted ?? "";
  const attachment = { sourceKind: "library_rule" as const, sourceId: id, folder };
  const setUp = checkoutStatus(database, checkout).setUp === false;
  if (setUp) setUpRepository(database, checkout.repositoryKey, { packs: [], rules: [attachment] });
  else addAttachment(database, { repositoryKey: checkout.repositoryKey, ...attachment });
  return { folders: [folder], setUp };
}

/**
 * The checkout at `repo` that `rules add` adds to, recorded. In a coding agent's session (`session`), only once
 * {@link refuseOtherRepository} lets it, and recorded as no person asked for it: nothing of a repository the agent may
 * not add to is recorded, and a recorded path is never moved to another repository.
 */
function addTarget(database: RerailDatabase, repo: string, session: AgentSession | undefined, cwd: string): CheckoutContext {
  if (session === undefined) return recordCheckout(database, repo, "person");
  refuseOtherRepository(database, repo, session, cwd);
  return recordCheckout(database, repo, "automatic");
}

/**
 * Refuse a coding agent's (`session`) `rules add` to `repo` unless `repo` is in the repository the agent works in
 * (`cwd`'s) or a checkout inside the agent's own, as the API allows a coding agent (`guardAgentRepository`): a rule
 * added elsewhere would steer at once in a repository the agent does not work in. Either repository is the one what
 * Rerail recorded places the checkout in ({@link placedCheckout}), never one a remote or a clone id file names alone,
 * which the agent can change: a target placed only so is refused wherever it is, and a target no known repository
 * answers to is a new repository of its own. A folder outside Git is a checkout of its own and bounds no other, so an
 * agent working in one (a home folder) adds to that folder alone. Read without recording anything.
 */
function refuseOtherRepository(database: RerailDatabase, repo: string, session: AgentSession, cwd: string): void {
  const resolve = createCheckoutResolver(database);
  const own = repositoryIdentityLocation(cwd);
  const target = repositoryIdentityLocation(repo);
  const ownRoot = physicalPath(own.workspaceRoot), targetRoot = physicalPath(target.workspaceRoot);
  const placed = placedCheckout(resolve, targetRoot);
  if (placed !== undefined && !placed.recorded) {
    throw new RuleDraftError(`${agentRunsText(`rules add to ${repositoryName(target.workspaceRoot)}`, session)}: Rerail has not recorded ${targetRoot} `
      + `in ${placed.checkout.repositoryKey}, which only its remote or its clone id file names, and a coding agent's rule never goes where they alone place it. `
      + "Run rerail start there, or run it in a terminal of your own.");
  }
  if (own.git ? withinCheckout(ownRoot, targetRoot) : ownRoot === targetRoot) return;
  const ownPlaced = own.git ? placedCheckout(resolve, own.workspaceRoot) : undefined;
  const ownKey = ownPlaced?.recorded === true ? ownPlaced.checkout.repositoryKey : undefined;
  if (ownKey !== undefined && ownKey === placed?.checkout.repositoryKey) return;
  throw new RuleDraftError(`${agentRunsText(`rules add to ${repositoryName(target.workspaceRoot)}, another repository,`, session)}: `
    + `a coding agent changes rules only in the repository it works in${ownKey === undefined ? "" : `, ${ownKey}`}. Run it in a terminal of your own.`);
}

/**
 * Store the draft's rule in your library, through the same validation as `library_rules_upsert`, and add it to
 * `repo`'s repository ({@link attachLibraryRule}), which in a coding agent's session is its own ({@link addTarget}). A
 * By Rerail rule is never replaced: a draft with its id is stored as your copy ({@link addRerailRuleCopy}).
 */
export function addRuleDraft(
  draft: RuleDraft,
  repo: string,
  databasePath = defaultRerailDatabasePath(),
  session: AgentSession | undefined = agentSession(),
  cwd: string = process.cwd(),
  options: AddRuleOptions = {},
): AddedRule {
  const untitled = untitledRuleRefusal(draft.rule);
  if (untitled !== undefined) throw new RuleDraftError(untitled);
  const database = openRerailDatabase(databasePath);
  try {
    return addLibraryEdit(database, loadRuleCatalog(), addTarget(database, repo, session, cwd), draftEdit(draft), session !== undefined, options);
  } finally {
    database.$client.close();
  }
}

function assertSafeTeamRulesDir(checkoutPath: string): string {
  const dotRerail = join(checkoutPath, ".rerail");
  const dotInfo = lstatSync(dotRerail, { throwIfNoEntry: false });
  if (dotInfo !== undefined) {
    if (dotInfo.isSymbolicLink()) throw new RuleDraftError(`Refusing to follow symbolic link at ${dotRerail}`);
    if (!dotInfo.isDirectory()) throw new RuleDraftError(`${dotRerail} exists and is not a directory`);
  }
  const rulesDir = worktreeRulesDirectory(checkoutPath);
  const rulesInfo = lstatSync(rulesDir, { throwIfNoEntry: false });
  if (rulesInfo !== undefined) {
    if (rulesInfo.isSymbolicLink()) throw new RuleDraftError(`Refusing to follow symbolic link at ${rulesDir}`);
    if (!rulesInfo.isDirectory()) throw new RuleDraftError(`${rulesDir} exists and is not a directory`);
  }
  return rulesDir;
}

function existingWorktreeFileName(rulesDir: string, ruleId: string, ext: ".rerail" | ".json"): string | undefined {
  const files = ruleFilesIn(rulesDir) ?? [];
  for (const file of files) {
    if (!file.regular || !file.name.endsWith(ext)) continue;
    try {
      const id = ext === RERAIL_DOCUMENT_EXTENSION
        ? policyIdOf(readFileSync(file.path, "utf8"))
        : (() => {
          const parsed = readJsonDocument(file.path);
          return typeof parsed === "object" && parsed !== null && "id" in parsed && typeof parsed.id === "string" ? parsed.id : undefined;
        })();
      if (id === ruleId) return file.name;
    } catch {
      // Ignore unreadable files here; worktreeRuleCatalog surfaces them.
    }
  }
  return undefined;
}

function writeTeamRuleToWorktree(
  ruleCatalog: RuleCatalog,
  checkout: CheckoutContext,
  document: RuleDocument,
): { readonly filePath: string; readonly relativePath: string } {
  const rulesDir = assertSafeTeamRulesDir(checkout.checkoutPath);
  const ext: ".rerail" | ".json" = document.kind === "rerail" ? RERAIL_DOCUMENT_EXTENSION : ".json";
  const existing = existingWorktreeFileName(rulesDir, document.rule.id, ext);
  const slug = ruleFilenameSlug(document.rule.id);
  let fileName = existing;
  if (fileName === undefined) {
    for (let suffix = 1; ; suffix += 1) {
      const candidate = suffix === 1 ? `${slug}${ext}` : `${slug}-${suffix}${ext}`;
      if (lstatSync(join(rulesDir, candidate), { throwIfNoEntry: false }) === undefined) {
        fileName = candidate;
        break;
      }
    }
  }
  const filePath = join(rulesDir, fileName);
  const relativePath = `${WORKTREE_RULES_FOLDER}/${fileName}`;

  const createdFiles: string[] = [];
  mkdirSync(rulesDir, { recursive: true });
  try {
    if (document.kind === "rerail") {
      const stored = storedRerailRuleOf(document.rule);
      for (const [relPath, text] of Object.entries(stored.files)) {
        const helperPath = join(rulesDir, ...relPath.split("/"));
        const info = lstatSync(helperPath, { throwIfNoEntry: false });
        if (info !== undefined) {
          if (info.isSymbolicLink() || !info.isFile()) throw new RuleDraftError(`Refusing to overwrite non-regular helper file at ${WORKTREE_RULES_FOLDER}/${relPath}`);
          if (readFileSync(helperPath, "utf8") !== text) {
            throw new RuleDraftError(`Included helper file ${WORKTREE_RULES_FOLDER}/${relPath} already exists with different contents.`);
          }
          continue;
        }
        mkdirSync(dirname(helperPath), { recursive: true });
        replaceFileSync(helperPath, text, { mode: 0o644 });
        createdFiles.push(helperPath);
      }
      replaceFileSync(filePath, stored.source, { mode: 0o644 });
    } else {
      replaceFileSync(filePath, `${JSON.stringify(document.rule, null, 2)}\n`, { mode: 0o644 });
    }
    if (existing === undefined) createdFiles.push(filePath);
  } catch (error) {
    for (const file of createdFiles) rmSync(file, { force: true });
    throw error instanceof RuleDraftError ? error : new RuleDraftError(errorMessage(error));
  }

  const verified = worktreeRuleCatalog(ruleCatalog, checkout.checkoutPath);
  if (verified.packOf.get(document.rule.id) !== WORKTREE_PACK_ID) {
    for (const file of createdFiles) rmSync(file, { force: true });
    const match = verified.skipped.find(entry => physicalPath(entry.path) === physicalPath(filePath) || entry.path === filePath);
    throw new RuleDraftError(match?.reason ?? `Written team rule ${relativePath} failed to load.`);
  }
  return { filePath, relativePath };
}

/**
 * What {@link addRuleDraft} does with a draft, for any edit `rules add` stores; `changedByAgent` where a coding agent's
 * session runs it, so the rule as stored runs on no secret-like file.
 */
function addLibraryEdit(
  database: RerailDatabase,
  ruleCatalog: RuleCatalog,
  checkout: CheckoutContext,
  edit: LibraryEdit,
  changedByAgent: boolean,
  options: AddRuleOptions = {},
): AddedRule {
  if ((options.location === "personal" || options.allRepos) && !personalRulesEnabled()) {
    throw new RuleDraftError(experimentOffMessage("PERSONAL_RULES", "run with"));
  }
  if (options.allRepos && changedByAgent) {
    throw new RuleDraftError("A coding agent cannot create a personal rule that applies to all repositories (--all-repos).");
  }
  const home = personalHome(database);
  const inOwn = ownHoldsId(database, edit.id);
  // A personal/library rule a later release bundled the id of wins over the By Rerail rule, so an edit with its id edits it.
  if (ruleCatalog.documents.has(edit.id) && !inOwn) {
    if (options.location === "team") {
      throw new RuleDraftError("Edited copies of By Rerail rules are saved as personal rules (~/.rerail/rules/) so the original pack rule can be turned off in your settings. Omit --team or pass --personal.");
    }
    return addRerailRuleCopy(database, ruleCatalog, checkout, edit.id, edit.folder, edit.edited, changedByAgent);
  }

  if (!inOwn && options.location !== "team" && !personalRulesEnabled()) {
    const slug = ruleFilenameSlug(edit.id);
    const ext = typeof edit.edited === "function" ? RERAIL_DOCUMENT_EXTENSION : ".json";
    throw new RuleDraftError(
      `New custom rules live in .rerail/rules/ inside your repository, not on this computer. Save this rule as .rerail/rules/${slug}${ext} instead (rerail rules add only updates existing local rules or creates edited copies of By Rerail rules).`,
    );
  }

  let defaultLoc: RuleLocation = "personal";
  if (options.location === undefined && !options.allRepos && !inOwn && home !== undefined) {
    const configRead = readPersonalConfig(home);
    if (!configRead.ok) {
      throw new RuleDraftError(
        `Could not read ${personalConfigPath(home)}: ${configRead.reason}. Fix config.json or pass --team or --personal explicitly.`,
      );
    }
    defaultLoc = configRead.config.defaultLocation;
  }
  const targetLocation: RuleLocation = options.location ?? (options.allRepos ? "personal" : inOwn ? "personal" : defaultLoc);

  if (targetLocation === "team") {
    if (edit.folder !== undefined && edit.folder !== "") {
      throw new RuleDraftError(
        `Team rules in ${WORKTREE_RULES_FOLDER}/ apply to the whole repository and cannot set folder (${edit.folder}). Omit folder or pass --personal.`,
      );
    }
    const document = validatedEdit(edit);
    const { filePath, relativePath } = writeTeamRuleToWorktree(ruleCatalog, checkout, document);
    return {
      ruleId: edit.id,
      repositoryName: repositoryName(checkout.checkoutPath),
      folders: [""],
      copiedFromRuleId: null,
      setUp: false,
      mode: document.rule.mode,
      location: "team",
      filePath,
      relativePath,
      notes: [`Saved to ${relativePath}. Commit and push it so teammates share it.`],
      inactiveNotes: storedCodeRuleNotes(document),
    };
  }

  if (changedByAgent && inOwn && personalRulesEnabled()) {
    const ownKeys = new Set<string>([checkout.repositoryKey, ...repoAliasesOf(database, checkout.repositoryKey)]);
    const personalEntry = home === undefined ? undefined : loadPersonalCatalog(home).rules.get(edit.id);
    if (personalEntry !== undefined) {
      if (personalEntry.repositories.includes("*")) {
        throw new RuleDraftError(`A coding agent cannot edit personal rule ${edit.id} because it applies to all repositories.`);
      }
      const otherRepo = personalEntry.repositories.find(repo => !ownKeys.has(repo));
      if (otherRepo !== undefined) {
        throw new RuleDraftError(`A coding agent cannot edit personal rule ${edit.id} because another repository (${otherRepo}) uses it.`);
      }
    }
    const otherSqliteRepo = libraryRuleRepositories(database, edit.id).find(repo => !ownKeys.has(repo.repositoryKey));
    if (otherSqliteRepo !== undefined) {
      throw new RuleDraftError(`A coding agent cannot edit personal rule ${edit.id} because another repository (${otherSqliteRepo.repositoryKey}) uses it.`);
    }
  }

  if (!inOwn && teamRuleIdConflict(database, ruleCatalog, edit.id, checkout)) {
    throw new RuleDraftError(
      `Rule ${edit.id} is already a team rule in ${WORKTREE_RULES_FOLDER}/. Override it with settings instead of creating a personal rule with the same id.`,
    );
  }
  const refusal = copyFromElsewhereRefusal(database, checkout, edit.id, () => ruleCatalog);
  if (refusal !== undefined) throw new RuleDraftError(refusal);

  if (home !== undefined) {
    const document = validatedEdit(edit);
    const existingFolders = ownRuleFolders(database, checkout.repositoryKey, edit.id);
    const preserveExisting = inOwn && !options.allRepos && edit.folder === undefined && existingFolders.length > 0;
    let written;
    try {
      written = writePersonalRuleFile(home, document, {
        ...(options.allRepos
          ? { repositories: ["*"], ...(edit.folder === undefined ? {} : { folders: [edit.folder] }) }
          : preserveExisting
            ? {}
            : { attachRepository: { repositoryKey: checkout.repositoryKey, folder: edit.folder ?? "" } }),
        changedByAgent,
      });
    } catch (error) {
      if (error instanceof PersonalConfigError || error instanceof PersonalConfigBusyError) throw new RuleDraftError(error.message);
      throw libraryWriteError(error, edit.id);
    }
    const setUp = checkoutStatus(database, checkout).setUp === false;
    if (setUp) setUpRepository(database, checkout.repositoryKey, { packs: [], rules: [] });
    const folders = options.allRepos
      ? [edit.folder ?? ""]
      : preserveExisting
        ? existingFolders
        : [edit.folder ?? ""];
    return {
      ruleId: edit.id,
      repositoryName: repositoryName(checkout.checkoutPath),
      folders,
      copiedFromRuleId: null,
      setUp,
      mode: document.rule.mode,
      location: "personal",
      filePath: written.filePath,
      notes: [options.allRepos ? `Saved as a personal rule for all repositories at ${written.filePath}.` : `Saved as a personal rule at ${written.filePath}.`],
      inactiveNotes: storedCodeRuleNotes(document),
    };
  }

  const stored = storedEdit(database, ruleCatalog, edit, changedByAgent);
  const { folders, setUp } = attachLibraryRule(database, checkout, edit.id, edit.folder);
  const notes = stored.copiedFromRuleId === null && !personalRulesEnabled()
    ? ["This rule is still kept on this computer. Run `rerail rules move` in a terminal to move it into .rerail/rules/."]
    : [];
  return {
    ruleId: edit.id, repositoryName: repositoryName(checkout.checkoutPath), folders,
    copiedFromRuleId: null, setUp, mode: stored.document.rule.mode, notes,
    inactiveNotes: storedCodeRuleNotes(stored.document),
  };
}

/** `edit` stored as your rule, or the {@link RuleDraftError} that says why it is refused. */
function storedEdit(database: RerailDatabase, ruleCatalog: RuleCatalog, edit: LibraryEdit, changedByAgent: boolean): LibraryRule {
  try {
    return storeLibraryRule(database, ruleCatalog, validatedEdit(edit), { changedByAgent });
  } catch (error) {
    throw error instanceof RuleDraftError ? error : libraryWriteError(error, edit.id);
  }
}

/** A `.rerail` rule file as `rules add` reads it: where it is, its text, the id its `.policy` names, and the engine's reading of it there. */
interface RerailFile {
  readonly path: string;
  readonly source: string;
  readonly id: string;
  readonly described: RrDescription;
}

/** The `.rerail` rule file `file`, read by the engine where it is; refused where it cannot be read or names no `.policy` id. */
function readRerailFile(file: string, expected: string): RerailFile {
  const path = resolve(file);
  const source = readRuleFile(file, expected);
  let described: RrDescription;
  try {
    loadNativeBinding();
    [described] = describeRerailRules([path]) as [RrDescription];
  } catch (error) {
    throw new UncheckedRuleDraftError(`the Engine is unavailable, so ${file} cannot be checked: ${errorMessage(error)}`);
  }
  const id = described.ok ? described.id : policyIdOf(source);
  if (id === undefined) throw new RuleDraftError(described.ok ? `${file} names no .policy id` : described.error);
  return { path, source, id, described };
}

/**
 * The `.test` blocks of `file`'s rule that fail, each with its line and what failed, or why they cannot run: a fixture
 * file they read is not there (a pack's `cases/`, which it does not publish). They run where `file` is when the engine
 * reads it there, so fixtures beside it are found, else at `stored`, its file as the library stores it. A test the
 * engine cannot run for another reason fails.
 */
function rrTestsOf(file: RerailFile, stored: RerailRule): { readonly failed: readonly string[]; readonly notRun?: string; readonly ran: number } {
  let run: AddedRuleTests;
  try {
    run = addedRuleTests(file, stored);
  } catch (error) {
    return { failed: [errorMessage(error)], ran: 0 };
  }
  const failed = run.results.filter(result => result.status !== "pass").map(failedTestText);
  return { failed, ran: run.results.length, ...(run.notRun === undefined ? {} : { notRun: run.notRun }) };
}

/**
 * The `.test` blocks of a `.rerail` file as `rules add` runs them: the result of each that ran, and which were not run
 * and why ({@link notRunText}), where some were not.
 */
interface AddedRuleTests {
  readonly results: NativeRrTestResult[];
  readonly notRun?: string;
}

/**
 * The `.test` blocks of `file`'s rule as `rules add` and `rules test` run them: where `file` is when the engine reads
 * it there, else from where `stored`, its file as the library stores it (with the files the rule it edits includes,
 * {@link addedRerailRule}), is, its fixtures still read beside `file`. A test that reads a fixture file that is not
 * there (a pack's `cases/`, which it does not publish) is not run, and the others are ({@link testsWithout}). Throws
 * where the engine cannot run them.
 */
function addedRuleTests(file: RerailFile, stored: RerailRule): AddedRuleTests {
  const inPlace = file.described.ok;
  const read = file.described.ok ? file.described : { path: stored.path, files: [{ path: stored.path, sha256: stored.sha256 }, ...stored.includes] };
  // Fixtures are files beside the person's file, wherever its tests run from.
  const folder = dirname(file.path);
  const source = readFileSync(read.path, "utf8");
  const skipped = skippedTests(source, folder);
  if (skipped === undefined) return { results: inPlace ? rrTestResults(read.path) : testsWithout(file.id, read, withFixturesAt(source, folder)) };
  const results = skipped.rest === undefined ? [] : testsWithout(file.id, read, skipped.rest);
  return { results, ...(skipped.tests.length === 0 ? {} : { notRun: notRunText(skipped) }) };
}

/**
 * The results of the tests in `rest`, the text of the rule `read` read without the tests it skips (`skippedTests`), run
 * from a copy of it, with the files it includes from beside it, in a folder of its own; each reported as the rule's.
 */
function testsWithout(id: string, read: Pick<RerailDescription, "path" | "files">, rest: string): NativeRrTestResult[] {
  const folder = mkdtempSync(join(tmpdir(), "rerail-rr-tests-"));
  try {
    const copy = writtenRerailRule(folder, { id, source: rest, files: ownRerailFiles(read) });
    return rrTestResults(copy).map(result => ({ ...result, file: read.path }));
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

/** Which tests a file's missing fixture files keep from running, and why: `rules add` and `rules test` say it so. */
function notRunText({ tests, of, missing }: SkippedTests): string {
  const which = tests.length === of ? (of === 1 ? "its .test block" : `all ${of} of its .test blocks`) : `${tests.length} of its ${of} .test blocks`;
  return `${which} (${tests.join(", ")}) read fixture files that are not there (${missing.join(", ")})`;
}

/**
 * `file` read as `rules add` stores it under `id`, written out under `directory`: its text with `.policy` naming `id`,
 * and the files it includes from beside it over those `base`, the `.rerail` rule it edits, includes, so a copy of a
 * pack's rule saved without its `lib/` reads the original's. Throws the {@link RuleDraftError} that says why the
 * engine refuses it, or a limit a rule outside a pack has (`createdRerailRuleOf`).
 */
function addedRerailRule(file: RerailFile, base: RuleDocument | undefined, directory: string, id: string): RerailRule {
  if (!file.described.ok && base?.kind !== "rerail") throw new RuleDraftError(file.described.error);
  const read = readCreatedRerailRule(directory, { id, source: withPolicyId(file.source, id), files: rerailFilesOf(file, base) });
  if (!read.ok) throw new RuleDraftError(read.reason);
  return read.rule;
}

/**
 * `file` as your rule `id`: its text with `.policy` naming `id`, and the files it includes from beside it. A file that
 * edits a rule written in `.rerail` (`base`, as `rules show` printed it) takes the files `base` includes from beside it
 * where `file` has none of its own at that path, so a copy of a pack's rule keeps its `lib/`. The engine reads it as it
 * reads a pack's rule, with the same limits (`createdRerailRuleOf`); it is refused without a `.description`, which the
 * dashboard lists it by, or where one of its `.test` blocks fails. Where they cannot run, `notes` says so.
 */
function rerailDocument(file: RerailFile, base: RuleDocument | undefined, databaseFile: string, id: string, notes: string[]): RuleDocument {
  const rule = addedRerailRule(file, base, createdRulesDirectory(databaseFile), id);
  checkRerailAdd(file, rule, notes);
  return { kind: "rerail", rule };
}

/** The files `file` includes from beside it, over those `base`, the `.rerail` rule it edits, includes from beside it. */
function rerailFilesOf(file: RerailFile, base: RuleDocument | undefined): Record<string, string> {
  const inherited = base?.kind === "rerail" ? storedRerailRuleOf(base.rule).files : {};
  return { ...inherited, ...(file.described.ok ? ownRerailFiles(file.described) : {}) };
}

/** Why `rules add` refuses the `.rerail` file at `path` that has no `.description`. */
function noDescriptionText(path: string): string {
  return `${path} has no .description, and rules add needs one: the rule in plain words, as a person reads it in the dashboard`;
}

/** Why `rules add` refuses the `.rerail` file at `path` whose `.test` blocks `failed` fail. */
function failedTestsText(path: string, failed: readonly string[]): string {
  return `a .test block of ${path} fails: ${failed.join(" | ")}. rerail rules test ${path} shows each`;
}

/**
 * Why `rules add` refuses the `.rerail` file at `path` none of whose `.test` blocks ran, every one reading a fixture
 * file that is not there (`notRun` says which): it proves nothing, as a file with no tests does not.
 */
function noTestRanText(path: string, notRun: string): string {
  return `none of the .test blocks of ${path} ran, so nothing proves the rule: ${notRun}. Add a .test whose fixtures are written inline (.fixture "<path>" \`\`\`) or are files beside it`;
}

/** A `.test` block that failed, with its line and what failed. */
function failedTestText(result: NativeRrTestResult): string {
  return `${result.test} (line ${result.line})${result.failures.length === 0 ? "" : `: ${result.failures.join("; ")}`}`;
}

/**
 * Refuses `rule`, read from `file`, that the engine accepts, where it has no `.description` or a `.test` block fails;
 * `notes` says, in place of what it said before, that its tests could not run and why, where they could not.
 */
function checkRerailAdd(file: RerailFile, rule: RerailRule, notes: string[]): void {
  if (rule.description === null) throw new RuleDraftError(noDescriptionText(file.path));
  const tests = rrTestsOf(file, rule);
  if (tests.failed.length > 0) throw new RuleDraftError(failedTestsText(file.path, tests.failed));
  if (tests.ran === 0 && tests.notRun !== undefined) throw new RuleDraftError(noTestRanText(file.path, tests.notRun));
  notes.splice(0, notes.length, ...tests.notRun === undefined ? [] : [`Not run: ${tests.notRun}.`]);
}

/**
 * `file` as an edit `rules add` stores, of `base`, the rule it edits where there is one, its document read once; and
 * what the person should know of the last reading (`notes`).
 */
function rerailEdit(file: RerailFile, base: RuleDocument | undefined, databaseFile: string): { edit: LibraryEdit; notes: readonly string[] } {
  const notes: string[] = [];
  const documentFor: RerailEdit = id => rerailDocument(file, base, databaseFile, id, notes);
  let own: RuleDocument | undefined;
  return { edit: { id: file.id, folder: undefined, edited: documentFor, document: () => (own ??= documentFor(file.id)) }, notes };
}

/**
 * Store the `.rerail` rule in `file` in your library, as {@link addRuleDraft} stores a draft, and add it to `repo`'s
 * repository: to the whole repository, or where it is added already. Its `.policy` id is its id; one that keeps a By
 * Rerail rule's id is stored as your copy (`<id>-copy`, its `.policy` changed to match).
 */
export function addRerailRuleFile(
  file: string,
  repo: string,
  databasePath = defaultRerailDatabasePath(),
  session: AgentSession | undefined = agentSession(),
  cwd: string = process.cwd(),
  options: AddRuleOptions = {},
): AddedRule {
  const read = readRerailFile(file, ADD_FILE_EXPECTED);
  const database = openRerailDatabase(databasePath);
  try {
    const checkout = addTarget(database, repo, session, cwd);
    const ruleCatalog = loadRuleCatalog();
    const base = ownHoldsId(database, read.id) ? ownRuleDocumentAndMeta(database, read.id)?.document : ruleCatalog.documents.get(read.id);
    const { edit, notes } = rerailEdit(read, base, database.$client.name);
    const added = addLibraryEdit(database, ruleCatalog, checkout, edit, session !== undefined, options);
    return { ...added, notes: [...notes, ...added.notes] };
  } finally {
    database.$client.close();
  }
}

/**
 * A rule as a draft (`{ kind, rule }`), with what the person should know about changing it; for a rule written in
 * `.rerail`, its file's text instead, which `rules add <file>.rerail` takes back.
 */
export type ShownRule = ShownDraft | { readonly source: string; readonly notes: readonly string[] };

/** A rule shown as a draft `rules add` takes. */
interface ShownDraft {
  readonly draft: JsonRuleDocument;
  readonly notes: readonly string[];
}

/** Where saving your rule `own` changes it, seen from the repository `name` (`key`, undefined when not recorded). */
function ownRuleNote(database: RerailDatabase, own: LibraryRule, name: string, key: string | undefined): string {
  const id = own.document.rule.id;
  const using = libraryRuleRepositories(database, id);
  const elsewhere = using.filter(repository => repository.repositoryKey !== key).map(repository => repository.name);
  if (elsewhere.length === using.length) {
    const original = own.copiedFromRuleId;
    return original === null
      ? `${id} is yours and not added to ${name}: rules add adds it to the whole repository, or to the draft's folder.`
      : `${id} is your copy of ${original} for another repository, and is not added to ${name}. To change ${original} here: rerail rules show ${original}`;
  }
  const also = elsewhere.length === 0 ? "" : ` It is also added to ${elsewhere.join(", ")}, where saving changes it too.`;
  return `${id} is yours, added to ${name}; saving changes it where it is.${also}`;
}

/**
 * The rule as it runs in the repository, which a copy must keep: the option values its settings give it and its mode
 * there. Its shipped document when those values no longer apply.
 */
function runningDocument(running: EffectiveRule, bundled: JsonRuleDocument): JsonRuleDocument {
  if (running.configError !== null) return bundled;
  return { ...running.document, rule: { ...running.document.rule, mode: running.mode } } as JsonRuleDocument;
}

/** What saving an edit of the By Rerail rule `id` does in the repository `name`, given where it runs there. */
function rerailRuleNote(id: string, name: string, presences: readonly EffectiveRule[]): string {
  const off = presences.filter(rule => !rule.on).map(rule => placeText(name, rule.attachmentFolder));
  if (off.length > 0) {
    return `${id} is off in ${off.join(", ")}, and your copy would run there, on. Turn ${id} on first if it should run there.`;
  }
  return `${id} ships with Rerail. rules add stores your edit of it as your copy, added where ${id} is, and turns ${id} off there.`;
}

/**
 * The By Rerail rule `id` as it runs in `repo`'s repository, with what saving an edit of it there does. One written in
 * `.rerail` is its file as it ships: its options and mode are its settings', which a copy of the file does not carry.
 */
function rerailRuleShown(database: RerailDatabase, ruleCatalog: RuleCatalog, bundled: RuleDocument, repo: string, id: string): { draft: RuleDocument; notes: string[] } {
  const checkout = readableCheckout(database, repo);
  if (checkout === undefined) return { draft: bundled, notes: [notAddedText(id, repositoryName(repo))] };
  const name = repositoryName(checkout.checkoutPath);
  const copies = ownCopiesIn(database, checkout.repositoryKey, id);
  if (copies.length > 0) return { draft: bundled, notes: [copyAddedText(id, name, copies)] };
  // The repository's settings only, not this checkout's: the copy runs in the whole repository, as its settings do.
  const presences = listRepositoryRules(database, ruleCatalog, checkout.repositoryKey).rules
    .filter(rule => rule.document.rule.id === id && rule.source.kind !== "library_rule");
  const running = presences[0];
  if (running === undefined) return { draft: bundled, notes: [notAddedText(id, name)] };
  return { draft: bundled.kind === "rerail" ? bundled : runningDocument(running, bundled), notes: [rerailRuleNote(id, name, presences)] };
}

/** How a rule written in `.rerail` that `rules show` printed is saved again: its file, with the files it includes. */
function rerailSaveNote(id: string, rule: RerailRule): string {
  const own = Object.keys(storedRerailRuleOf(rule).files);
  const kept = own.length === 0 ? "" : ` The files it includes from beside it (${own.join(", ")}) come with it unless the file has its own beside it.`;
  return `${id} is written in .rerail: save the text above as a file, edit it, and store it with rerail rules add <file>.rerail.${kept}`;
}

/**
 * A rule written in `.rerail` that `rules show` prints: its file's text, with what saving an edit of it does; or, for
 * a pack's rule of several documents (`parts`, decision 0721), each document's text after a comment naming its file,
 * which `rules add`, taking one file, cannot store as one rule.
 */
function rerailShown(rule: RerailRule, notes: readonly string[]): ShownRule {
  if (rule.parts.length === 0) return { source: rule.source, notes: [...notes, rerailSaveNote(rule.id, rule)] };
  const source = rerailRuleDocuments(rule).map(document => `// ${basename(document.path)}\n${document.source}`).join("\n");
  return { source, notes: [...notes, `${rule.id} is several .rerail documents, one a language: rules add takes one file, so it cannot store a copy of this rule.`] };
}

/**
 * The rule `id` of `repo`'s checkout's own `.rerail/rules` (the pack `worktree`, as `rerail packs list` lists it), as
 * the pack loads it: one written in `.rerail` as its file, which is the rule, a JSON one as a draft. Undefined where the
 * checkout has no such rule. It changes in its file.
 */
function worktreeRuleShown(installed: RuleCatalog, repo: string, id: string): ShownRule | undefined {
  const catalog = worktreeRuleCatalog(installed, repositoryIdentityLocation(repo).workspaceRoot);
  const document = catalog.packOf.get(id) === WORKTREE_PACK_ID ? catalog.documents.get(id) : undefined;
  if (document === undefined) return undefined;
  if (document.kind === "rerail") {
    return { source: document.rule.source, notes: [`${id} is this repository's own rule, ${document.rule.path}: edit that file, and Rerail reads it again.`] };
  }
  return {
    draft: document,
    notes: [...storedCodeRuleNotes(document), `${id} is this repository's own rule, in ${WORKTREE_RULES_FOLDER} (pack ${WORKTREE_PACK_ID}): change it by editing its file there.`],
  };
}

/**
 * `document` with its pack's title for the By Rerail rule, from the pack's manifest, where the document has none: a
 * copy keeps the name the dashboard shows, and `rules add` takes it. A manifest title a rule may not carry (over 200
 * characters) is left out, and `rules show` says the draft needs one.
 */
function withPackTitle(document: JsonRuleDocument, ruleCatalog: RuleCatalog): JsonRuleDocument {
  if (document.rule.title !== undefined) return document;
  const id = document.rule.id;
  const packId = ruleCatalog.packOf.get(id);
  const title = packId === undefined ? undefined : ruleCatalog.packs.get(packId)?.rules.find(rule => rule.id === id)?.title;
  if (title === undefined || !ruleTitleSchema.safeParse(title).success) return document;
  return { ...document, rule: { ...document.rule, title } } as JsonRuleDocument;
}

/** The note `rules show` adds for a draft with no title, which `rules add` refuses. */
function untitledNotes(document: JsonRuleDocument): string[] {
  return document.rule.title === undefined ? [`${document.rule.id} has no title, and rules add needs one: add rule.title, the rule in plain words.`] : [];
}

/**
 * The rule `id` as a draft for `rules test` and `rules add`: one of yours, one of `repo`'s checkout's own
 * `.rerail/rules`, or a By Rerail rule as it runs in `repo`'s repository, which `rules add` stores as your copy.
 * Reading records nothing. In a coding agent's session (`session`) a rule of yours that only other repositories add
 * reads as one that does not exist, as `library_rules_get` answers the agent ({@link agentReadsLibraryRule}).
 */
export function showRule(
  id: string,
  repo: string,
  databasePath = defaultRerailDatabasePath(),
  session: AgentSession | undefined = agentSession(),
  cwd: string = process.cwd(),
): ShownRule {
  const database = openRerailDatabase(databasePath);
  try {
    const home = personalHome(database);
    const personal = home === undefined ? undefined : loadPersonalCatalog(home);
    const readable = session === undefined || agentReadsLibraryRule(database, id, cwd);
    const personalEntry = readable ? personal?.rules.get(id) : undefined;
    const ruleCatalog = loadRuleCatalog();
    const worktree = worktreeRuleShown(ruleCatalog, repo, id);
    if (worktree !== undefined) {
      if (personalEntry !== undefined && home !== undefined) {
        return {
          ...worktree,
          notes: [
            ...worktree.notes,
            `You also have a personal rule with id ${id} at ${join(personalRulesDirectory(home), personalEntry.fileName)}, which is shadowed by this repository's ${WORKTREE_RULES_FOLDER}/.`,
          ],
        };
      }
      return worktree;
    }
    if (personalEntry !== undefined && home !== undefined) {
      const checkout = readableCheckout(database, repo);
      const repoName = repositoryName(checkout?.checkoutPath ?? repo);
      const key = checkout?.repositoryKey;
      const aliases = key === undefined ? [] : repoAliasesOf(database, key);
      const allRepos = listRepositories(database);
      const nameOfRepo = (repoKey: string): string => allRepos.find(r => r.repositoryKey === repoKey || r.aliases.includes(repoKey))?.displayName ?? repoKey;
      let note: string;
      if (personalEntry.repositories.includes("*")) {
        note = `${id} is yours, applies to all repositories (at ${join(personalRulesDirectory(home), personalEntry.fileName)}); saving changes it where it is.`;
      } else {
        const matchesHere = key !== undefined && personalTargetMatchesRepository(personalEntry, key, aliases);
        const elsewhere = personalEntry.repositories
          .filter(repoKey => key === undefined || (repoKey !== key && !aliases.includes(repoKey)))
          .map(nameOfRepo);
        if (!matchesHere) {
          const original = personalEntry.copiedFromRuleId;
          note = original === null
            ? `${id} is yours and not added to ${repoName}: rules add adds it to the whole repository, or to the draft's folder.`
            : `${id} is your copy of ${original} for another repository, and is not added to ${repoName}. To change ${original} here: rerail rules show ${original}`;
        } else {
          const also = elsewhere.length === 0 ? "" : ` It is also added to ${elsewhere.join(", ")}, where saving changes it too.`;
          note = `${id} is yours, added to ${repoName}; saving changes it where it is.${also}`;
        }
      }
      if (personalEntry.document.kind === "rerail") return rerailShown(personalEntry.document.rule, [note]);
      return { draft: personalEntry.document, notes: [...storedCodeRuleNotes(personalEntry.document), note, ...untitledNotes(personalEntry.document)] };
    }
    if (personal?.migrated !== true) {
      const own = readable ? getLibraryRule(database, id) : undefined;
      if (own !== undefined) return ownRuleShown(database, own, repo);
      if (readable && libraryHoldsId(database, id)) throw new RuleDraftError(`your rule ${id} could not be read; the dashboard shows why`);
    }
    const bundled = ruleCatalog.documents.get(id);
    if (bundled !== undefined) return byRerailShown(database, ruleCatalog, bundled, repo, id);
    throw new RuleDraftError(`there is no rule ${id}: it is neither yours, nor in an installed pack, nor in this repository's ${WORKTREE_RULES_FOLDER}`);
  } finally {
    database.$client.close();
  }
}

/**
 * Whether a coding agent working in `cwd` may read your personal/library rule `id`.
 */
function agentReadsLibraryRule(database: RerailDatabase, id: string, cwd: string): boolean {
  const home = personalHome(database);
  const personal = home === undefined ? undefined : loadPersonalCatalog(home);
  const personalEntry = personal?.rules.get(id);
  if (personalEntry !== undefined) {
    if (personalEntry.repositories.length === 0 || personalEntry.repositories.includes("*")) return true;
    const placed = placedCheckout(createCheckoutResolver(database), cwd);
    if (placed?.recorded !== true) return false;
    return personalTargetMatchesRepository(personalEntry, placed.checkout.repositoryKey, repoAliasesOf(database, placed.checkout.repositoryKey));
  }
  if (personal?.migrated === true) return true;
  const users = libraryRuleRepositories(database, id).map(user => user.repositoryKey);
  if (users.length === 0) return true;
  const placed = placedCheckout(createCheckoutResolver(database), cwd);
  return placed?.recorded === true && users.includes(placed.checkout.repositoryKey);
}

/** Why a stored JSON code rule cannot run, when the compiler reports an unsupported language or feature. */
function storedCodeRuleNotes(document: RuleDocument, id = document.rule.id): string[] {
  const inactive = document.kind === "code" ? compiledCodeRuleLanguageNotSupported(document.rule) : undefined;
  return inactive === undefined ? [] : [`${id} is stored but does not run: ${clean(inactive.reason)}`];
}

/** Your rule `own` as `rules show` prints it, seen from `repo`'s repository. */
function ownRuleShown(database: RerailDatabase, own: LibraryRule, repo: string): ShownRule {
  const checkout = readableCheckout(database, repo);
  const note = ownRuleNote(database, own, repositoryName(checkout?.checkoutPath ?? repo), checkout?.repositoryKey);
  if (own.document.kind === "rerail") return rerailShown(own.document.rule, [note]);
  return { draft: own.document, notes: [...storedCodeRuleNotes(own.document), note, ...untitledNotes(own.document)] };
}

/** The By Rerail rule `id` (`bundled`) as `rules show` prints it for `repo`'s repository. */
function byRerailShown(database: RerailDatabase, ruleCatalog: RuleCatalog, bundled: RuleDocument, repo: string, id: string): ShownRule {
  const shown = rerailRuleShown(database, ruleCatalog, bundled, repo, id);
  // The reason names the pack as its pack.json does, which a third party writes: no control characters reach the terminal.
  const notRun = ruleCatalog.notRun.get(id);
  const notes = [...notRun === undefined ? [] : [`${id} does not run, whether it is on or off. ${clean(notRun)}`], ...shown.notes];
  if (shown.draft.kind === "rerail") return rerailShown(shown.draft.rule, notes);
  const draft = withPackTitle(shown.draft, ruleCatalog);
  return { draft, notes: [...storedCodeRuleNotes(draft, id), ...notes, ...untitledNotes(draft)] };
}

function caseLine(result: RuleDraftCaseResult): string {
  if (result.notChecked !== undefined) return `  ✗ not checked (${result.notChecked}), expected ${result.expected}: ${result.label}`;
  const outcome = result.caught ? "caught" : "passed";
  return result.ok
    ? `  ✓ ${outcome}, as expected: ${result.label}`
    : `  ✗ ${outcome}, expected ${result.expected}: ${result.label}`;
}

/**
 * The repository pass's count. One over part of the repository says which part, so it is not read as the whole
 * repository's; a draft `rules add` would refuse (`refused`) runs nowhere, so its part is not called where it runs.
 */
function repositoryCountLine(folders: readonly string[], count: number, refused: boolean): string {
  const part = folders.includes("") ? "" : ` under ${folders.map(folder => `${folder}/`).join(", ")}`;
  const where = part === "" || refused ? part : `${part}, where the rule runs`;
  return `  Repo: ${count} ${count === 1 ? "place matches" : "places match"}${where}.`;
}

function repositoryLines(repository: RuleDraftReport["repository"], refused: boolean): string[] {
  if (repository === null) return ["  Repo: not checked for conversation rules."];
  // A run that stopped found nothing: no count, which would read as a rule that matches nowhere.
  if (repository.notCompleted !== undefined) return [`  Repo: not checked, so the rule may match places there: ${repository.notCompleted}.`];
  return [
    repositoryCountLine(repository.folders, repository.matches.length, refused),
    ...matchLines(repository.matches),
    ...uncheckedLines(repository.unchecked),
    ...skippedLines(repository.binary, repository.leftOut),
  ];
}

/** The first matches of the pass, one a line, and how many more there are. */
function matchLines(matches: readonly RuleDraftRepositoryMatch[]): string[] {
  const lines = matches.slice(0, REPOSITORY_SHOWN)
    .map(match => (match.line === undefined ? `    ${match.path}  (the whole file: no line)` : `    ${match.path}:${match.line}:${match.column}  ${match.text}`));
  return matches.length > REPOSITORY_SHOWN ? [...lines, `    … and ${matches.length - REPOSITORY_SHOWN} more.`] : lines;
}

/** What the pass could not check: each file, and each failure that names none. */
function uncheckedLines({ files, unattributed }: NonNullable<RuleDraftReport["repository"]>["unchecked"]): string[] {
  const lines: string[] = [];
  if (files.length > 0) {
    lines.push(`  ${files.length} ${files.length === 1 ? "file was" : "files were"} not checked, so the rule may miss places there:`);
    lines.push(...files.slice(0, REPOSITORY_SHOWN).map(file => `    ${file.path}  ${file.message}`));
    if (files.length > REPOSITORY_SHOWN) lines.push(`    … and ${files.length - REPOSITORY_SHOWN} more.`);
  }
  return [...lines, ...unattributed.map(message => `  Not checked in any one file (${message}), so the rule may miss places anywhere.`)];
}

/** The files the pass skipped as binary, and those the data boundary left out unread. */
function skippedLines(binary: number, leftOut: number): string[] {
  return [
    ...binary > 0 ? [`  ${binary} ${binary === 1 ? "file was" : "files were"} skipped as binary: no rule reads a file holding a NUL byte.`] : [],
    ...leftOut > 0 ? [`  ${leftOut} ${leftOut === 1 ? "file or folder was" : "files or folders were"} left out unread: hidden, sensitive by name, or ignored by Git.`] : [],
  ];
}

/** What stands between the repository pass's count and what `rules add` would do with the draft. */
function placementLines(report: RuleDraftReport): string[] {
  const lines: string[] = [];
  const unread = report.repository?.notNarrowed;
  if (unread !== undefined) {
    lines.push(`  Rerail could not read where the rule is added (${unread}), so the count may not be what the added rule would catch.`);
  }
  if (report.refusal !== undefined) lines.push(`  rules add would refuse this draft: ${report.refusal}`);
  return lines;
}

/** A `.test` block of a `.rerail` file, as `rules test` lists it, with each failed expectation under it. */
function testLines(result: NativeRrTestResult): string[] {
  const head = result.status === "pass" ? `  ✓ ${result.test} (line ${result.line})` : `  ✗ ${result.test} (line ${result.line})`;
  return [head, ...result.failures.map(failure => `      ${failure}`)];
}

/** The verdict on a `.rerail` file's `.test` blocks. */
function testsVerdictLine(tests: readonly NativeRrTestResult[], repository: RuleDraftReport["repository"]): string {
  const failed = tests.filter(result => result.status !== "pass").length;
  const stopped = repository?.notCompleted === undefined ? "" : ", but the repo was not checked";
  if (tests.length === 0) return "● No .test blocks to run, so this is no pass: a .rerail rule's .test blocks (.test ... .end) prove it.";
  if (failed === 0) return `● Every .test block passed${stopped}.`;
  return `● ${failed} of ${tests.length} .test blocks failed.`;
}

/** The verdict on a `.rerail` file whose `.test` blocks were not run (`notRun`, why), as `rules add` adds it. */
function notRunVerdictLine(tests: readonly NativeRrTestResult[], notRun: string, repository: RuleDraftReport["repository"]): string {
  const stopped = repository?.notCompleted === undefined ? "" : " The repo was not checked.";
  if (tests.length === 0) return `● None of its .test blocks ran, so this is no pass: ${notRun}. rules add refuses it until one runs.${stopped}`;
  const failed = tests.filter(result => result.status !== "pass").length;
  const ran = failed === 0 ? `Every .test block that ran passed` : `${failed} of the ${tests.length} .test blocks that ran failed`;
  return `● ${ran}, but not all ran: ${notRun}.${stopped}`;
}

/** The verdict on a `.rerail` file's `.test` blocks; undefined for a draft, which has cases. */
function rerailVerdictLine({ tests, testsNotRun, repository }: RuleDraftReport): string | undefined {
  if (testsNotRun !== undefined) return notRunVerdictLine(tests ?? [], testsNotRun, repository);
  return tests === undefined ? undefined : testsVerdictLine(tests, repository);
}

function verdictLine(report: RuleDraftReport): string {
  const rerail = rerailVerdictLine(report);
  if (rerail !== undefined) return rerail;
  const { cases } = report;
  if (cases.length === 0) {
    return `● No cases to run${report.repository === null ? "" : "; only the repo was checked"}. A draft's caught and passed cases prove the rule.`;
  }
  const failed = cases.filter(result => !result.ok).length;
  if (failed === 0) return "● Every case matched.";
  return `● ${failed} ${failed === 1 ? "case did" : "cases did"} not match.`;
}

export function formatRuleDraftReport(report: RuleDraftReport): string {
  if (report.valid === null) {
    const reason = report.inactive === undefined ? report.error : clean(report.inactive.reason);
    return `● Could not finish validating the rule; no tests ran: ${reason}`;
  }
  if (!report.valid) return `● The rule is not valid: ${report.error}`;
  return [
    "● The rule is valid.",
    ...report.cases.map(caseLine),
    ...(report.tests ?? []).flatMap(testLines),
    ...repositoryLines(report.repository, report.refusal !== undefined),
    ...placementLines(report),
    verdictLine(report),
  ].join("\n");
}

export interface RuleDraftCommandIo {
  stdout?: { write(text: string): unknown };
  stderr?: { write(text: string): unknown };
}

/** A small valid code-rule draft, the example `--help` prints. */
const EXAMPLE_DRAFT = {
  kind: "code",
  rule: {
    format: "rerail.policy/v1",
    id: "acme:no-console-log",
    revision: 1,
    mode: "steer",
    title: "No console.log in src",
    description: "Use the logger, not console.log.",
    scope: { include: ["src/**/*.ts"], exclude: [] },
    clauses: [{
      id: "no-console-log",
      forbid: { regex: { source: "file.content", pattern: String.raw`console\.log` } },
      violation: { anchor: "witness.span", code: "NO_CONSOLE_LOG", message: "Use the logger, not console.log." },
    }],
  },
  cases: {
    caught: [{ path: "src/a.ts", content: "console.log(1);\n" }],
    passed: [{ path: "src/b.ts", content: "logger.info(1);\n" }],
  },
};

/** What `rerail rules test|add|show --help` print: the commands, the draft format, and an example. */
function ruleDraftHelp(): string {
  return [
    "Usage:",
    "  rerail rules show <rule id> [--repo <dir>]",
    "  rerail rules test <draft.json | rule.json | rule.rerail> [--repo <dir>] [--json]",
    "  rerail rules add <draft.json | rule.rerail> [--repo <dir>] [--personal | --team] [--all-repos]",
    "",
    "rules show prints a rule as a draft: one of yours, or a By Rerail rule from an installed pack. A rule written in",
    ".rerail, yours, a pack's or this repository's own, is printed as its file.",
    "rules test checks a draft without storing it: it validates the rule, runs its cases, and for a code rule lists the",
    "places it matches in the repository, in the folders rules add would add it at, and says where rules add would",
    "refuse the draft. It also takes a rule document on its own (a repository's .rerail/rules/<name>.json), which has no",
    "cases, and a .rerail rule file: it runs the file's own tests (.test ... .end), then lists the rule's places in the",
    "repository as for a draft, through the .rerail runner. What that run could not check is named for the rule as a",
    "whole, not per file, and a run stopped past its deadline or memory budget lists nothing and is not a pass; nor is",
    "a .rerail file with no tests, or one that is not there or does not parse. rules add stores the rule in your",
    "library and adds it to the repository. A draft that keeps a By Rerail rule's id is stored as your copy of it,",
    "added where the original is, and the original is turned off there. A .rerail rule file is added the",
    "same way, under its .policy id: it needs a .description, its .test blocks must pass, and the files it includes",
    "from beside it are stored with it.",
    "",
    "A draft is one JSON file:",
    "  {",
    '    "kind": "code" | "conversation",',
    '    "rule": { ... },',
    '    "folder"?: "<repo folder>",',
    '    "cases": {',
    '      "caught": [{ "path", "content" }],',
    '      "passed": [...]',
    "    }",
    "  }",
    "",
    "  kind    code for a code rule (a rerail.policy/v1 document), conversation for a conversation rule.",
    "  rule    the rule, as your library stores it. rules add needs its title: the rule in plain words, which the",
    "          dashboard shows. The agent never reads it.",
    "  folder  optional: the repository folder the rule is added at, \"\" for the whole repository. Absent, a new rule is",
    "          added to the whole repository and one already added stays where it is. A copy of a By Rerail rule",
    "          takes none: it is added where the original is.",
    "  cases   optional: the files the rule must catch and the files it must pass, each { \"path\", \"content\" }.",
    "          A conversation rule's cases are { \"source\", \"boundary\", \"text\", \"input\"? } instead: source is",
    `          user-input, assistant-text or tool:<name>; boundary is ${SAMPLE_BOUNDARIES.join(", ")}; input is a tool`,
    "          call's input as JSON text.",
    "",
    "Options:",
    "  --repo <dir>  the checkout whose repository the rule is shown for, tested against or added to (default: the current",
    "                directory)",
    "  --personal    rules add only (experimental: requires RERAIL_EXPERIMENTAL_PERSONAL_RULES=1): save as a personal rule",
    "                in ~/.rerail/rules/ (and ~/.rerail/config.json)",
    "  --team        rules add only: save as a team rule in <repo>/.rerail/rules/",
    "  --all-repos   rules add only (experimental: requires RERAIL_EXPERIMENTAL_PERSONAL_RULES=1): apply a personal rule",
    "                to all repositories (\"*\")",
    "  --json        rules test only: print the report as JSON, with every match and every unchecked file",
    "",
    "Example: a code rule that forbids console.log in src/**/*.ts, with one case of each kind.",
    JSON.stringify(EXAMPLE_DRAFT, null, 2),
  ].join("\n");
}

type RuleDraftAction = "show" | "test" | "add";
type CommandOutput = NonNullable<RuleDraftCommandIo["stdout"]>;

/** The command's operand (the rule id for `show`, else the draft file), the checkout it acts for, and `--json`. */
function draftArguments(
  action: RuleDraftAction,
  args: readonly string[],
  usage: () => string,
): { operand: string; repo: string; json: boolean; addOptions: AddRuleOptions } {
  const operand = args[0];
  if (operand === undefined || operand.startsWith("--")) {
    const needs = action === "show" ? "a rule id" : "a draft file";
    throw new Error(`rules ${action} needs ${needs}; rerail rules ${action} --help shows its format\n\n${usage()}`);
  }
  const flags = action === "test"
    ? ["--json"]
    : action === "add"
      ? ["--personal", "--team", "--all-repos"]
      : [];
  const parsed = parseArguments(
    args.slice(1),
    { flags, options: ["--repo"] },
    argument => `Unknown rules ${action} option: ${argument}\n\n${usage()}`,
  );
  const personal = parsed.flags.has("--personal");
  const team = parsed.flags.has("--team");
  const allRepos = parsed.flags.has("--all-repos");
  if (personal && team) throw new Error("rules add takes --personal or --team, not both");
  if (team && allRepos) throw new Error("rules add --all-repos can only be used with personal rules, not --team");
  const addOptions: AddRuleOptions = {
    ...(personal ? { location: "personal" } : team ? { location: "team" } : {}),
    ...(allRepos ? { allRepos: true } : {}),
  };
  return { operand, repo: resolve(parsed.options.get("--repo") ?? process.cwd()), json: parsed.flags.has("--json"), addOptions };
}

/** Where an added rule went: the repository, or its folders. */
function placesText(added: AddedRule): string {
  return added.folders.map(folder => placeText(added.repositoryName, folder)).join(", ");
}

function runShow(id: string, repo: string, stdout: CommandOutput, stderr: CommandOutput): number {
  let shown: ShownRule;
  try {
    shown = showRule(id, repo);
  } catch (error) {
    if (!(error instanceof RuleDraftError)) throw error;
    stderr.write(`● ${error.message}\n`);
    return 1;
  }
  // The draft alone on stdout, so it can be saved as a file; what the person should know goes to stderr.
  stdout.write("draft" in shown ? `${JSON.stringify(shown.draft, null, 2)}\n` : shown.source);
  for (const note of shown.notes) stderr.write(`● ${note}\n`);
  return 0;
}

/** The first line `rules add` prints: what it added, or the copy it saved. */
function addedLine(added: AddedRule): string {
  const source = added.copiedFromRuleId;
  if (source === null) return `● Added ${added.ruleId} to ${placesText(added)}.`;
  return `● Saved your copy of ${source} as ${added.ruleId}, added to ${placesText(added)} where ${source} is, and turned ${source} off there.`;
}

/** What `rules add` prints. */
function addedLines(added: AddedRule): string[] {
  const lines = [addedLine(added)];
  if (added.setUp) lines.push(`  ${added.repositoryName} was not set up, so it is now set up with this rule.`);
  if (added.mode === "block") lines.push(`  ${added.ruleId} is on Block. ${BLOCK_STEERS_NOTE}`);
  for (const note of added.notes) lines.push(`  ${note}`);
  return lines;
}

/** `rules add` of `file`: a `.rerail` rule file, or a draft. */
function addFile(file: string, repo: string, options: AddRuleOptions): AddedRule {
  return file.endsWith(RERAIL_DOCUMENT_EXTENSION)
    ? addRerailRuleFile(file, repo, undefined, undefined, undefined, options)
    : addRuleDraft(refuseExperimentsOff(readRuleDraft(file)), repo, undefined, undefined, undefined, options);
}

async function runAdd(file: string, repo: string, options: AddRuleOptions, stdout: CommandOutput, stderr: CommandOutput): Promise<number> {
  let added: AddedRule;
  try {
    added = addFile(file, repo, options);
  } catch (error) {
    if (!(error instanceof RuleDraftError)) throw error;
    stderr.write(`● The rule was not added: ${error.message}\n`);
    return 1;
  }
  for (const note of added.inactiveNotes) stderr.write(`● ${note}\n`);
  for (const line of addedLines(added)) stdout.write(`${line}\n`);
  // The same dashboard the footer and steers link to, scoped to this checkout's repository when the daemon knows it.
  const dashboard = await readRulesDashboard({ cwd: repo });
  if (dashboard.url !== null) {
    const link = new URL(dashboard.url);
    link.hash = `rule/${encodeURIComponent(added.ruleId)}`;
    stdout.write(`  ${link.href}\n`);
  }
  return 0;
}

/** Each `.test` block of the `.rerail` rule file `file`, run by the Engine. */
function rrTestResults(file: string): NativeRrTestResult[] {
  return JSON.parse(loadNativeBinding().CodeRuleDslRuntime.testRr(JSON.stringify([resolve(file)]), null)) as NativeRrTestResult[];
}

async function runTest(file: string, repo: string, json: boolean, stdout: CommandOutput): Promise<number> {
  const report = file.endsWith(RERAIL_DOCUMENT_EXTENSION) ? await testRerailRuleFile(file, repo) : await testRuleDraftFile(file, repo);
  stdout.write(`${json ? JSON.stringify(report) : formatRuleDraftReport(report)}\n`);
  return report.ok ? 0 : 1;
}

/**
 * `rerail rules show <id>`, `rerail rules test <draft.json | rule.json | rule.rerail>` and `rerail rules add <draft.json | rule.rerail>`;
 * with `--help`, the draft format.
 */
export async function runRuleDraftCommand(
  action: RuleDraftAction,
  args: readonly string[],
  usage: () => string,
  io: RuleDraftCommandIo = {},
): Promise<number> {
  const stdout = io.stdout ?? process.stdout;
  const stderr = io.stderr ?? process.stderr;
  if (args.includes("--help") || args.includes("-h")) {
    stdout.write(`${ruleDraftHelp()}\n`);
    return 0;
  }
  const { operand, repo, json, addOptions } = draftArguments(action, args, usage);
  if (action === "show") return runShow(operand, repo, stdout, stderr);
  if (action === "add") return await runAdd(operand, repo, addOptions, stdout, stderr);
  return await runTest(operand, repo, json, stdout);
}
