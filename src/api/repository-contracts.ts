/**
 * Schemas of the repository-owned rule operations: targets, repositories and checkouts, effective rules,
 * settings, attachments, the library and By Rerail rules. Shared by the HTTP routes, the MCP tools and OpenAPI.
 */
import { isAbsolute } from "node:path";
import { z } from "zod";
import { INACTIVE_CODE_RULE_CODES, READS_LEFT_OUT_TOKEN_CODE } from "../engine/code-rule/code-rule-compile.js";
import type { BudgetStop } from "../engine/rr/rr-over-budget.js";
import { budgetStopReason } from "../engine/rr/rr-violations.js";
import { codeRuleLanguageNotSupported } from "../engine/code-rule/code-rule-language-support.js";
import { codeRuleSchema, codeRuleValueSchema } from "../engine/code-rule/code-rule-schema.js";
import { RULE_SETTING_OWNER_KINDS, RULE_SETTING_TARGET_KINDS, RULE_SOURCE_KINDS, RULE_SUPPRESSIONS } from "../engine/catalog/repository-model.js";
import { RULE_MODES } from "../engine/catalog/rule-mode.js";
import { conversationRuleSchema, isRuleTag, RULE_TAGS } from "../engine/catalog/rule-schema.js";
import { engineRegexIssues, type RegexIssue } from "../engine/catalog/rule-regexes.js";
import { EngineUnavailableError } from "../engine/code-rule/code-rule-compile.js";
import { RULE_KINDS } from "../engine/storage/schema.js";
import { conversationRulesEnabled, experimentOffMessage } from "../engine/experimental-features.js";
import type { RerailRule, RerailRuleDocument } from "../engine/catalog/rerail-rules/rerail-rule.js";
import type { RuleDocument } from "../engine/catalog/rule-store.js";

const START_STATES = ["started", "stopped", "not-set-up"] as const;

const repositoryField = z.string().min(1)
  .describe("Repository key (remote:<host>/<path> or clone:<clone id>) or one of its aliases.");
const checkoutField = z.string().min(1).refine(isAbsolute, "checkout must be an absolute path")
  .describe("Absolute path of a checkout, or of a folder inside one.");
const folderField = z.string()
  .describe("Folder relative to the repository root, POSIX; omitted or \"\" is the whole repository.");

/** Who an operation acts on. Resolved checkout first, then repository, then the calling agent's checkout. */
export const targetShape = {
  repository: repositoryField.optional(),
  checkout: checkoutField.optional(),
};
export const folderShape = { folder: folderField.optional() };

const startStateSchema = z.enum(START_STATES)
  .describe("stopped: Rerail is off; not-set-up: started without a configuration, so no rules run; started: rules run.");

export const repositorySummarySchema = z.object({
  repositoryKey: z.string(),
  name: z.string(),
  aliases: z.array(z.string()),
  setUp: z.boolean(),
  configuredAt: z.number().int().nullable(),
  started: z.boolean().describe("The repository's own on/off, which every checkout without its own value follows."),
  state: startStateSchema.describe("The repository's own state, before any checkout's own value."),
  followGitignore: z.boolean()
    .describe("Whether audits leave out files Git ignores (.gitignore, .git/info/exclude, global excludes); sessions started after a change use the new value."),
  checkoutCount: z.number().int().nonnegative(),
  activeCheckoutCount: z.number().int().nonnegative().optional()
    .describe("Accepted checkouts of this repository currently present on disk (matches GET /api/repository/checkouts)."),
}).strict();

const checkoutStateSchema = z.object({
  checkoutPath: z.string(),
  started: z.boolean().nullable().describe("The checkout's own on/off; null follows the containing checkout, then the repository."),
  state: startStateSchema.describe("The effective state in this checkout."),
  startedBy: z.enum(["checkout", "parent", "repository"]),
  parentCheckoutPath: z.string().nullable().describe("The nearest recorded checkout of the same repository that contains this one."),
  onDisk: z.boolean(),
}).strict();

export const repositoryContextSchema = z.object({
  repository: repositorySummarySchema,
  clones: z.array(z.object({ cloneId: z.string(), checkouts: z.array(checkoutStateSchema) }).strict()),
  checkout: z.object({
    checkoutPath: z.string(),
    folder: z.string().describe("The folder of the target (or the calling agent's folder) inside the checkout."),
    state: startStateSchema,
    idRefused: z.string().optional().describe(
      "Why Rerail refuses this checkout's clone id file (empty, damaged, cut off, no regular file, not readable), and the id the checkout was recorded with where its row is there; absent when the file holds an id or is not there. While it is refused the checkout is the one recorded at its path, and a session started there is neither checked nor recorded.",
    ),
  }).strict().nullable().describe("The checkout the target or the calling agent names; null for a repository-only target."),
}).strict();

export const repositoryCheckoutsSchema = z.object({
  repositoryKey: z.string(),
  checkouts: z.array(z.object({
    checkoutPath: z.string(),
    main: z.boolean().describe("A clone's own checkout, whose .rerail/rules run in the repository's other checkouts; false for a linked worktree."),
    branch: z.string().nullable().describe("Its Git branch, or detached at <short-sha>; null outside Git or when Git cannot say."),
    state: startStateSchema.describe("The effective state in this checkout."),
    onlyHere: z.array(z.object({ ruleId: z.string(), fileName: z.string() }).strict())
      .describe("Rules in this checkout's .rerail/rules that no main checkout holds: they run in this checkout alone."),
  }).strict()),
}).strict();

export const deciderSchema = z.discriminatedUnion("by", [
  z.object({ by: z.literal("checkout"), checkoutPath: z.string(), folder: z.string(), target: z.enum(RULE_SETTING_TARGET_KINDS) }).strict(),
  z.object({ by: z.literal("repository"), folder: z.string(), target: z.enum(RULE_SETTING_TARGET_KINDS) }).strict(),
  z.object({ by: z.literal("pack-start"), packId: z.string() }).strict(),
  z.object({ by: z.literal("rule-default") }).strict(),
]);

/**
 * The code of a conversation rule kept while this daemon runs without conversation rules: listed, never checked, as
 * the `404 experimental-off` of an operation of an experiment that is off.
 */
export const EXPERIMENTAL_OFF_CODE = "experimental-off";

/**
 * The code of a `.rerail` rule Rerail turned off: a run of it passed its deadline or memory cap (decision 0796). The
 * person's setting keeps it on; it runs again once they raise the budget, change it, or choose Try again.
 */
export const BUDGET_STOP_CODE = "budget-stop";

export const inactiveRuleSchema = z
  .object({
    code: z.enum([...INACTIVE_CODE_RULE_CODES, EXPERIMENTAL_OFF_CODE, BUDGET_STOP_CODE]),
    reason: z.string(),
    since: z.number().int().optional().describe("budget-stop only: epoch milliseconds Rerail turned the rule off."),
    checkouts: z.array(z.string()).optional().describe("budget-stop only: the checkouts whose checks of the rule were recorded as not checked since."),
  })
  .strict()
  .describe("The rule is on but not evaluated now. language-not-supported: its language, or a capability it reads, is not supported yet. reads-left-out-token: this Rerail no longer runs the rule as its installed pack writes it; the pack's next version runs it again. being-read: Rerail is still reading its .rerail file; it runs once that read is done, no broken rule. experimental-off: a conversation rule, while the daemon runs without conversation rules (internal testing). budget-stop: Rerail turned this .rerail rule off in every checkout of the repository because a run of it passed its deadline or memory cap; the person's setting keeps it on, reason says what to do, and repository_rules_try_again runs it again.");

export type InactiveRule = z.infer<typeof inactiveRuleSchema>;

export const inactiveField = { inactive: inactiveRuleSchema.optional() };

/** Why a conversation rule is never checked: this process runs without conversation rules. */
function conversationRuleInactive(): InactiveRule | undefined {
  if (conversationRulesEnabled()) return undefined;
  return { code: EXPERIMENTAL_OFF_CODE, reason: experimentOffMessage("CONVERSATION_RULES", "start the Rerail daemon with") };
}

/**
 * Why a code rule is never evaluated: `notRun` when the catalog says this Rerail no longer runs its pack's document
 * (`RuleCatalog.notRun`), else when the engine does not read its language, or a capability it reads, yet.
 */
function codeRuleInactive(rule: unknown, notRun: string | null | undefined): InactiveRule | undefined {
  if (notRun !== undefined && notRun !== null) return { code: READS_LEFT_OUT_TOKEN_CODE, reason: notRun };
  return codeRuleLanguageNotSupported(rule as Parameters<typeof codeRuleLanguageNotSupported>[0]);
}

/** The `inactive` field for a rule of `kind`: set when Rerail keeps the rule but never evaluates it. */
export function inactiveOf(kind: string, rule: unknown, notRun?: string | null): { inactive?: InactiveRule } {
  const inactive = kind === "conversation" ? conversationRuleInactive() : kind === "code" ? codeRuleInactive(rule, notRun) : undefined;
  return inactive === undefined ? {} : { inactive };
}

/** The `inactive` field of a `.rerail` rule of a stopped set (`stop`, decision 0796): on, and not running now. */
export function budgetStopInactive(stop: BudgetStop): InactiveRule {
  return { code: BUDGET_STOP_CODE, reason: budgetStopReason(stop), since: stop.since, checkouts: [...stop.checkouts] };
}

/** One of a `.rerail` rule's files as the API returns it: its language, scope and text. */
const rerailDocumentBodyShape = {
  language: z.string().nullable(),
  scope: z.object({ include: z.array(z.string()), exclude: z.array(z.string()) }).strict(),
  source: z.string().describe("The text of the rule's .rerail file."),
};
const rerailDocumentBodySchema = z.object(rerailDocumentBodyShape).strict();

/** One `.violation`'s message template, as `rerailRuleBodySchema.messages` lists it. */
const rerailMessageSchema = z.object({
  violation: z.string().describe("The .violation's name."),
  code: z.string().describe("The code its violations carry, one of codes."),
  template: z.string().describe("The message as the rule file writes it: each {placeholder} is a value Rerail puts in from the violation (a name, a line, a capture), and {{ or }} is a brace of the text."),
}).strict();

/** One `.test` of a `.rerail` rule, as `rerailRuleBodySchema.tests` lists it. */
const rerailTestSchema = z.object({
  name: z.string().describe("The test's name, one of its file's alone: the rule's file and each of its parts is tested apart."),
  language: z.string().nullable().describe("The language of the rule's file the test is in: the rule's language, or one of its parts'."),
  exactly: z.boolean().describe("The test lists every violation its run has: a fixture, or a line, its expects name no violation at passes."),
  fixtures: z.array(z.object({
    path: z.string().describe("The file's path in the test's checkout."),
    text: z.string().nullable().describe("The file's text, whose lines the expects' lines count; null for a file the rule reads from beside it (.fixture … from), which a published rule pack leaves out."),
  }).strict()),
  calls: z.array(z.object({ tool: z.string(), input: z.record(z.string(), z.unknown()) }).strict())
    .describe("The coding agent's tool calls a conversation rule's test gives its run, in order; a violation at one is at no path."),
  expects: z.array(z.object({
    negated: z.boolean().describe("true: the run has no such violation (it lets it pass); false: it has one (it catches it)."),
    code: z.string().nullable().describe("The violation's code; null for any code."),
    path: z.string().nullable().describe("The fixture it is in; null for any."),
    line: z.number().int().nullable().describe("Its line (from 1) in that fixture's text; null for any."),
    column: z.number().int().nullable().describe("Its column (from 1); null for any."),
  }).strict()).describe("What the test expects of the run's violations. Expects about a relation's rows, which test the rule's own logic, are left out."),
}).strict();

/** Each `.violation` of `rule` with a message template, once by name, in order. */
function rerailMessages(rule: RerailRule): z.infer<typeof rerailMessageSchema>[] {
  const messages = new Map<string, z.infer<typeof rerailMessageSchema>>();
  for (const { name, code, message } of rule.violations) {
    if (message !== null && code !== null && !messages.has(name)) messages.set(name, { violation: name, code, template: message });
  }
  return [...messages.values()];
}

/** A rule written in `.rerail`, as the API returns it: what the engine reads from its files, and their text. */
export const rerailRuleBodySchema = z.object({
  id: z.string(),
  revision: z.number().int(),
  mode: z.enum(RULE_MODES).describe("The mode the file's .mode names; the effective mode is the record's own mode."),
  description: z.string().nullable(),
  tags: z.array(z.enum(RULE_TAGS)).describe("The topics a person looks for the rule by, from Rerail's fixed list, as its .tags lines give them; empty when it gives none."),
  ...rerailDocumentBodyShape,
  codes: z.array(z.string()).describe("The violation codes the rule reports."),
  messages: z.array(rerailMessageSchema)
    .describe("Each .violation of the rule that has a message template, once, in the order the engine lists them: what the coding agent is told of a violation of it, before Rerail puts in the values. Absent from a Rerail before 0.3.1."),
  tests: z.array(rerailTestSchema)
    .describe("The rule's .test blocks, in order: what it catches (an .expect of a code) and lets pass (an .expect no, or a fixture an exactly test expects nothing in), as its tests show: the rule's file's, then each part's. Empty for a rule with none; absent from a Rerail before 0.3.1."),
  options: z.array(z.string()).describe("The options the rule reads, by name: a setting's config gives a pack rule's values."),
  parts: z.array(rerailDocumentBodySchema).describe("The rule's other .rerail files, each in a language of its own: one rule."),
}).strict().describe("A rule written in .rerail: a rule pack's, one created by you (rerail rules add <file>.rerail), or one in a checkout's .rerail/rules.");

/** A `.rerail` file of a rule as the API returns it: everything but where it and its includes are on this computer. */
function rerailDocumentBody({ language, scope, source }: RerailRuleDocument): z.infer<typeof rerailDocumentBodySchema> {
  return { language, scope: { include: [...scope.include], exclude: [...scope.exclude] }, source };
}

/** `rule` as the API returns it: everything but where its files and their includes are on this computer. */
export function rerailRuleBody(rule: RerailRule): z.infer<typeof rerailRuleBodySchema> {
  const { id, revision, mode, description, tags, codes, options, parts, tests } = rule;
  return {
    id, revision, mode, description, tags: tags.filter(isRuleTag), ...rerailDocumentBody(rule), codes: [...codes],
    messages: rerailMessages(rule), tests: [...tests], options: [...options], parts: parts.map(rerailDocumentBody),
  };
}

/**
 * A rule document as the API returns it: its kind and body, and for a JSON code rule or a conversation rule whether it
 * is inactive ({@link inactiveOf}; `notRun`: why this Rerail no longer runs its pack's document, as
 * `RuleCatalog.notRun` says).
 */
export function ruleDocumentRecord(document: RuleDocument, notRun?: string | null):
  | { kind: "code"; rule: z.infer<typeof codeRuleSchema>; inactive?: InactiveRule }
  | { kind: "conversation"; rule: z.infer<typeof conversationRuleSchema>; inactive?: InactiveRule }
  | { kind: "rerail"; rule: z.infer<typeof rerailRuleBodySchema> } {
  switch (document.kind) {
    case "code": return { kind: "code", rule: document.rule, ...inactiveOf("code", document.rule, notRun) };
    case "conversation": return { kind: "conversation", rule: document.rule, ...inactiveOf("conversation", document.rule) };
    case "rerail": return { kind: "rerail", rule: rerailRuleBody(document.rule) };
  }
}

const ruleSourceSchema = z.object({
  kind: z.enum(RULE_SOURCE_KINDS),
  id: z.string(),
  packId: z.string().nullable(),
}).strict();

const ruleConfigSchema = z.record(z.string(), codeRuleValueSchema);

const effectiveRuleBase = {
  source: ruleSourceSchema.describe("Where the rule comes from; a rule in an added pack belongs to the pack."),
  languages: z.array(z.string()).describe("The languages whose files the rule reads, by their ids in the language registry (languages/*.json), in its order: those of the dialects its document's language runs on whose files its scope takes, over all its documents. Each is a registry id (typescript and javascript are separate ids); how a client groups them for people is its own. Empty for a rule that reads tool calls or no language's files in particular."),
  folder: z.string().describe("Folder of the attachment that makes the rule present."),
  on: z.boolean(),
  mode: z.enum(RULE_MODES),
  onSource: deciderSchema.describe("What decided on/off: a checkout's or the repository's setting, the pack's starting value, or the rule's default."),
  modeSource: deciderSchema,
  suppressions: z.enum(RULE_SUPPRESSIONS)
    .describe("honour: a linter's suppression comment (eslint-disable, noqa, ...) silences the rule where its document reads that linter's comments; ignore: no linter's comment silences it. Rerail's own rerail-ignore comment silences the rule either way."),
  suppressionsSource: deciderSchema.describe("What decided suppressions; a pack starts from its honourSuppressionComments."),
  config: ruleConfigSchema.nullable().describe("Option values the settings give this rule by Rerail, merged per option; null when none is set."),
  configSource: z.record(z.string(), deciderSchema).describe("The setting that decided each option in config."),
  configError: z.string().nullable().describe("Why config does not apply to the rule's document; the rule then runs nowhere."),
  revision: z.number().int().positive(),
  payloadHash: z.string(),
  addedAt: z.number().int().nullable()
    .describe("Epoch milliseconds the attachment that brings the rule in (its pack, or the rule itself) was added at this folder."),
  updatedAt: z.number().int().nullable().describe("Epoch milliseconds a rule created by you was last edited; null for rules by Rerail."),
  copiedFromRuleId: z.string().nullable()
    .describe("The By Rerail rule a rule created by you is an edited copy of; making the copy turned that rule off where the copy is added. Null for any other rule."),
  hasLocalFallback: z.boolean().optional()
    .describe("Set to true when a rule loaded from .rerail/rules/ also still has a movable local fallback copy in this computer's library; omitted otherwise."),
  ruleOrigin: z.object({
    kind: z.enum(["own", "main"]),
    checkoutPath: z.string(),
  }).strict().optional()
    .describe("For a repository rule (.rerail/rules/), whether it came from the scoped checkout itself (`own`) or was recorded from a main checkout (`main`)."),
};
export const effectiveRuleSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("code"), rule: codeRuleSchema, ...effectiveRuleBase, ...inactiveField }).strict(),
  z.object({ kind: z.literal("conversation"), rule: conversationRuleSchema, ...effectiveRuleBase, ...inactiveField }).strict(),
  z.object({ kind: z.literal("rerail"), rule: rerailRuleBodySchema, ...effectiveRuleBase, ...inactiveField }).strict(),
]);

export const unavailableReferenceSchema = z.object({
  sourceKind: z.enum(RULE_SOURCE_KINDS),
  sourceId: z.string(),
  folder: z.string(),
  reason: z.enum(["missing", "being-read", "conflicts-with-library"])
    .describe("missing: the pack or rule is not there (removed, or a rule created by you that does not read). being-read: a rule created by you whose .rerail file Rerail is still reading; it runs once that read is done. conflicts-with-library: a rule created by you takes its id."),
}).strict();

export const repositoryRulesSchema = z.object({
  repositoryKey: z.string(),
  checkoutPath: z.string().nullable().describe("Checkout whose own settings (and its parents') are applied; null for the repository alone."),
  checkoutBranch: z.string().optional().describe("Current Git branch of checkoutPath (or detached at <short-sha>), included when the repository has library rules."),
  setUp: z.boolean(),
  rules: z.array(effectiveRuleSchema),
  unavailable: z.array(unavailableReferenceSchema),
}).strict();

const settingValues = {
  on: z.boolean().nullable().optional().describe("true/false sets on/off; null clears it; omitted keeps the stored value."),
  mode: z.enum(RULE_MODES).nullable().optional().describe("Sets the mode; null clears it; omitted keeps the stored value. block is in internal testing and is delivered like steer."),
  suppressions: z.enum(RULE_SUPPRESSIONS).nullable().optional()
    .describe("honour or ignore linters' suppression comments (eslint-disable, noqa, ...) for the rule; null clears it; omitted keeps the stored value."),
  config: ruleConfigSchema.nullable().optional()
    .describe("Option values of one code rule by Rerail (option name → value), replacing the stored ones; rule targets over the whole repository (folder \"\") only. null clears it; omitted keeps the stored value."),
};
const settingTargetSchema = z.object({ kind: z.enum(RULE_SETTING_TARGET_KINDS), id: z.string().min(1) }).strict();

export const settingsSetBodySchema = z.object({
  ...targetShape,
  ...folderShape,
  owner: z.enum(RULE_SETTING_OWNER_KINDS).describe("repository: the default for every checkout; checkout: this worktree only."),
  targets: z.array(settingTargetSchema).min(1),
  ...settingValues,
}).strict();

export const ruleSettingRecordSchema = z.object({
  owner: z.enum(RULE_SETTING_OWNER_KINDS),
  ownerId: z.string().describe("Repository key or checkout path."),
  folder: z.string(),
  targetKind: z.enum(RULE_SETTING_TARGET_KINDS),
  targetId: z.string(),
  on: z.boolean().nullable(),
  mode: z.enum(RULE_MODES).nullable(),
  suppressions: z.enum(RULE_SUPPRESSIONS).nullable(),
  config: ruleConfigSchema.nullable(),
}).strict();

const attachmentInputSchema = z.object({
  sourceKind: z.enum(RULE_SOURCE_KINDS),
  sourceId: z.string().min(1),
  folder: folderField.optional(),
}).strict();

export const attachmentsSetBodySchema = z.object({
  ...targetShape,
  add: z.array(attachmentInputSchema).optional(),
  remove: z.array(attachmentInputSchema).optional(),
  settings: z.array(z.object({ ...folderShape, targetKind: z.enum(RULE_SETTING_TARGET_KINDS), targetId: z.string().min(1), ...settingValues }).strict())
    .optional().describe("Repository-owned settings written in the same transaction."),
  configure: z.boolean().optional()
    .describe("Mark the repository set up even when nothing is added (\"I'll pick rule packs myself\"). Adding anything sets it up too."),
}).strict();

export const attachmentRecordSchema = z.object({
  folder: z.string(),
  sourceKind: z.enum(RULE_SOURCE_KINDS),
  sourceId: z.string(),
}).strict();

const libraryRuleBase = {
  revision: z.number().int().positive(),
  payloadHash: z.string(),
  copiedFromRuleId: z.string().nullable().describe("The By Rerail rule this rule is an edited copy of."),
  createdAt: z.number().int(),
  updatedAt: z.number().int(),
};
export const libraryRuleRecordSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("code"), rule: codeRuleSchema, ...libraryRuleBase, ...inactiveField }).strict(),
  z.object({ kind: z.literal("conversation"), rule: conversationRuleSchema, ...libraryRuleBase, ...inactiveField }).strict(),
  z.object({ kind: z.literal("rerail"), rule: rerailRuleBodySchema, ...libraryRuleBase }).strict()
    .describe("A rule created by you written in .rerail (rerail rules add <file>.rerail); a code rule. It is changed by adding its file again."),
]);

export const quarantinedRuleSchema = z.object({
  ruleId: z.string(),
  kind: z.enum(RULE_KINDS),
  owner: z.string(),
  reason: z.string(),
  code: z.enum(INACTIVE_CODE_RULE_CODES).optional()
    .describe("Set when the rule is left out by design, not broken: language-not-supported, reads-left-out-token, or being-read (Rerail is still reading its .rerail file; it runs once that read is done)."),
}).strict();

export const libraryUpsertBodySchema = z.object({
  kind: z.enum(RULE_KINDS).describe("code, or conversation, which is in internal testing."),
  rule: z.union([codeRuleSchema, conversationRuleSchema]),
  revision: z.number().int().positive().optional().describe("Conversation rules only; code rules carry rule.revision."),
  ...targetShape,
  ...folderShape,
  attach: z.boolean().optional().describe("Also add the rule to the target repository, in folder."),
}).strict().superRefine((value, context) => {
  if ((value.kind === "code") !== ("clauses" in value.rule)) {
    context.addIssue({ code: "custom", path: ["rule"], message: `rule body does not match kind ${value.kind}` });
  }
  if (value.kind === "code" && value.revision !== undefined) {
    context.addIssue({ code: "custom", path: ["revision"], message: "code rules take their revision from rule.revision" });
  }
  if (value.kind === "conversation" && !("clauses" in value.rule)) {
    let issues: RegexIssue[];
    try {
      issues = engineRegexIssues(value.rule);
    } catch (error) {
      // Without the engine the write itself answers 503 kernel-unavailable, as it does for a code rule.
      if (error instanceof EngineUnavailableError) return;
      throw error;
    }
    for (const issue of issues) {
      context.addIssue({ code: "custom", path: ["rule", ...issue.path], message: issue.message });
    }
  }
});

/** The note a write that puts a rule on `block` answers with: block does not block in this release, and steers. */
export const blockNoteShape = {
  note: z.string().optional().describe("Set when the write puts a rule on block: block does not block in this release, and the rule steers instead."),
};

export const libraryUpsertResultSchema = z.object({
  rule: libraryRuleRecordSchema,
  copiedFromRuleId: z.string().nullable().describe("Set when the write edited a By Rerail rule and stored a copy instead."),
  attached: z.object({ repositoryKey: z.string(), folders: z.array(z.string()) }).strict().nullable()
    .describe("Where the rule (or the copy) was added; a copy switches the original off there."),
  ...blockNoteShape,
}).strict();

export const libraryRuleMoveBodySchema = z.object({
  ...targetShape,
}).strict();

export const libraryRuleMoveResultSchema = z.object({
  ruleId: z.string(),
  checkoutPath: z.string(),
  branch: z.string().nullable().optional(),
  filePath: z.string(),
  relativePath: z.string(),
  alreadyInRepo: z.boolean(),
  warnings: z.array(z.string()),
}).strict();

export const libraryRuleRemoveLocalBodySchema = z.object({
  ...targetShape,
  force: z.boolean().optional()
    .describe("Remove the local copy as long as the rule is in this checkout's .rerail/rules/, without waiting for it to appear on the repository's default branch."),
}).strict();

export const libraryRuleRemoveLocalResultSchema = z.object({
  ruleId: z.string(),
  cleaned: z.boolean(),
  waitingForMerge: z.object({
    defaultBranch: z.string().nullable(),
    reason: z.string(),
    diverged: z.boolean().optional(),
  }).strict().optional(),
  detachedOnly: z.boolean().optional(),
}).strict();

export const rerailRuleSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("code"), rule: codeRuleSchema, packId: z.string().nullable(), ...inactiveField }).strict(),
  z.object({ kind: z.literal("conversation"), rule: conversationRuleSchema, packId: z.string().nullable(), ...inactiveField }).strict(),
  z.object({ kind: z.literal("rerail"), rule: rerailRuleBodySchema, packId: z.string().nullable() }).strict(),
]);

export const startBodySchema = z.object({
  ...targetShape,
  scope: z.enum(["checkout", "repository"])
    .describe("checkout: this checkout and the checkouts inside it; repository: every checkout, clearing their own values."),
}).strict();

export const startResultSchema = z.object({
  repository: repositorySummarySchema,
  checkout: z.object({ checkoutPath: z.string(), state: startStateSchema }).strict().nullable(),
}).strict();

export const linkBodySchema = z.object({
  ...targetShape,
  address: z.string().min(1).describe("A remote address (https, ssh or scp form) that should resolve to this repository."),
}).strict();

export const followGitignoreBodySchema = z.object({
  ...targetShape,
  followGitignore: z.boolean()
    .describe("true: files Git ignores (.gitignore, .git/info/exclude, global excludes) are not audited; tracked files always are. false: only Rerail's own ignores apply; only a person may choose it, never a coding agent."),
}).strict();

export const resetBodySchema = z.object({ ...targetShape }).strict();

export const tryAgainBodySchema = z.object({
  ...targetShape,
  ruleId: z.string().optional().describe("A rule Rerail turned off: its whole set, every rule of it, runs again; every turned-off set of the repository where omitted."),
}).strict();

export const tryAgainResultSchema = z.object({
  repositoryKey: z.string(),
  cleared: z.number().int().nonnegative().describe("How many turned-off rule sets run again at their next check."),
}).strict();

export const resetResultSchema = z.object({
  repositoryKey: z.string(),
  sessions: z.number().int().nonnegative().describe("Ended sessions removed together with all of their history."),
  openSessions: z.number().int().nonnegative()
    .describe("Sessions still running: their rows stay so they carry on recording; their history so far is removed."),
}).strict();
