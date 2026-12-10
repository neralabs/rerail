import { z } from "zod";
import { RULE_MODES } from "./rule-mode.js";

export const CONVERSATION_RULE_DOCUMENT_VERSION = 1 as const;

export const MATCH_OPERATORS = ["gte", "lte"] as const;
export type MatchOperator = (typeof MATCH_OPERATORS)[number];
export type SampleSource = "user-input" | "assistant-text" | `tool:${string}`;
export const SAMPLE_BOUNDARIES = ["sentence", "message", "turn", "tool-call"] as const;
export type SampleBoundary = (typeof SAMPLE_BOUNDARIES)[number];

const MAX_ID_LENGTH = 128;
const MAX_REFERENCE_LENGTH = 32_768;
const MAX_ACTION_LENGTH = 16_384;
const MAX_MINIMUM_TOKENS = 8_192;
const MAX_TITLE_LENGTH = 200;

const nonEmptyString = (maxLength: number) =>
  z.string().refine(value => value.trim().length > 0, "must be a non-empty string").max(maxLength, `must contain at most ${maxLength} characters`);

/**
 * A rule's title, of either kind: the rule in a person's own words, which the dashboard leads its row and panel with.
 * The coding agent never reads it. A document may lack one when it is read (a pack rule takes its title from
 * `pack.json`, and a rule stored before titles shows its first message), but every rule a person or a coding agent
 * writes carries one ({@link untitledRuleRefusal}).
 */
export const ruleTitleSchema = nonEmptyString(MAX_TITLE_LENGTH);

/**
 * The tags a rule may carry: the topics a person looks for rules by across packs and languages (`error-handling`,
 * `secrets`), finer than the risk a rule guards against (docs/rule-dimensions.md#tags). The list is fixed, so one topic
 * is one tag in every pack and every repository: a rule that names another is refused. A pack gives a rule's tags in
 * `pack.json`; a rule of a repository's own gives them in its document (`"tags"` in JSON, `.tags` in `.rerail`).
 */
export const RULE_TAGS = [
  "accessibility",
  "architecture",
  "async",
  "authentication",
  "authorization",
  "caching",
  "collections",
  "comparisons",
  "compatibility",
  "complexity",
  "component-state",
  "concurrency",
  "control-flow",
  "cryptography",
  "database-queries",
  "datetime",
  "dead-code",
  "debug-code",
  "dependencies",
  "deprecation",
  "documentation",
  "encapsulation",
  "error-handling",
  "filesystem",
  "formatting",
  "http",
  "idioms",
  "imports",
  "injection",
  "logging",
  "mutability",
  "naming",
  "null-handling",
  "numbers",
  "processes",
  "rendering",
  "resource-management",
  "scope",
  "secrets",
  "serialization",
  "side-effects",
  "strings",
  "suppressions",
  "templates",
  "testing",
  "transactions",
  "types",
  "validation",
] as const;
export type RuleTag = (typeof RULE_TAGS)[number];

const TAGS: ReadonlySet<string> = new Set(RULE_TAGS);

/** A rule's `tags`: one or more of {@link RULE_TAGS}, each once. */
export const ruleTagsSchema = z
  .array(z.enum(RULE_TAGS))
  .min(1)
  .refine(tags => new Set(tags).size === tags.length, "names a tag twice");

/** Why a rule file's `.tags` lines, `tags` as the engine reads them, are refused, or undefined. */
export function ruleTagsRefusal(tags: readonly string[]): string | undefined {
  const unknown = [...new Set(tags.filter(tag => !TAGS.has(tag)))];
  if (unknown.length > 0) return `.tags names ${unknown.join(", ")}, which Rerail does not know; a rule's tags are some of: ${RULE_TAGS.join(", ")}`;
  if (new Set(tags).size !== tags.length) return ".tags names a tag twice";
  return undefined;
}

/** Whether `tag` is one of {@link RULE_TAGS}. */
export const isRuleTag = (tag: string): tag is RuleTag => TAGS.has(tag);

/** Why writing `rule` is refused for want of a title; undefined when it has one. */
export function untitledRuleRefusal(rule: { readonly title?: string | undefined }): string | undefined {
  if (rule.title !== undefined) return undefined;
  return "rule.title is required: the rule in plain words, as a person reads it in the dashboard (\"No shadows except the sheet's\")";
}

export const sampleSourceSchema = z.union(
  [z.literal("user-input"), z.literal("assistant-text"), z.templateLiteral(["tool:", z.string().min(1)])],
  { error: "must be user-input, assistant-text, or tool:<name>" },
) satisfies z.ZodType<SampleSource>;

/**
 * What a structural condition reads: the sample text, or, for a tool call only, the tool's name,
 * its arguments as stable JSON (`input`), or one string argument (`input.<key>[.<key>…]`).
 */
export type MatchField = "text" | "tool.name" | "input" | `input.${string}`;

/** A structural match, in the code-rule DSL's vocabulary: Rust regex syntax, `eq`, and `all`/`any`/`not`. */
export type MatchCondition =
  | { field: MatchField; regex: string }
  | { field: MatchField; eq: string }
  | { field: MatchField; contains: string }
  | { all: MatchCondition[] }
  | { any: MatchCondition[] }
  | { not: MatchCondition };

export type SimilarityMatch = { operator: MatchOperator; threshold: number };

const MATCH_FIELD_PATTERN = /^(?:text|tool\.name|input|input(?:\.[^.]+)+)$/u;
const CONDITION_TESTS = ["regex", "eq", "contains"] as const;
const CONDITION_COMBINATORS = ["all", "any", "not"] as const;

export const matchConditionSchema: z.ZodType<MatchCondition> = z.lazy(() =>
  z
    .object({
      field: z.string().regex(MATCH_FIELD_PATTERN, "must be text, tool.name, input, or input.<path>").optional(),
      // The engine judges the dialect and size limit: see engineRegexIssues in rule-regexes.ts.
      regex: z.string().min(1, "must not be empty").optional(),
      eq: z.string().optional(),
      contains: z.string().min(1, "must not be empty").optional(),
      all: z.array(matchConditionSchema).min(1, "must contain at least one condition").optional(),
      any: z.array(matchConditionSchema).min(1, "must contain at least one condition").optional(),
      not: matchConditionSchema.optional(),
    })
    .strict()
    .superRefine((condition, context) => {
      const combinators = CONDITION_COMBINATORS.filter(key => condition[key] !== undefined);
      const tests = CONDITION_TESTS.filter(key => condition[key] !== undefined);
      if (combinators.length > 0) {
        if (combinators.length + tests.length + (condition.field === undefined ? 0 : 1) > 1) {
          context.addIssue({ code: "custom", message: "must contain exactly one of field, all, any, or not" });
        }
        return;
      }
      if (condition.field === undefined) {
        context.addIssue({ code: "custom", message: "must contain field, all, any, or not" });
      } else if (tests.length !== 1) {
        context.addIssue({ code: "custom", message: "must contain exactly one of regex, eq, or contains" });
      }
    }),
) as unknown as z.ZodType<MatchCondition>;

const similarityMatchSchema = z
  .object({
    operator: z.enum(MATCH_OPERATORS),
    threshold: z.number().min(-1).max(1),
  })
  .strict();

/** Whether a rule's match is a similarity threshold rather than a structural condition. */
export function isSimilarityMatch(match: ConversationRule["match"]): match is SimilarityMatch {
  return "operator" in match;
}

/** One-line summary for rule listings: `gte 0.8` for a similarity match, `structural` otherwise. */
export function describeMatch(match: ConversationRule["match"]): string {
  return isSimilarityMatch(match) ? `${match.operator} ${match.threshold}` : "structural";
}

/** Tolerates malformed conditions: rule-level refinements still run after a condition reports an issue. */
function readsToolFields(condition: MatchCondition | undefined): boolean {
  if (typeof condition !== "object" || condition === null) return false;
  if ("field" in condition) return condition.field !== "text";
  if ("all" in condition) return condition.all.some(readsToolFields);
  if ("any" in condition) return condition.any.some(readsToolFields);
  return "not" in condition && readsToolFields(condition.not);
}

/**
 * Internal testing: conversation rules, both a similarity (cosine) match over a `reference` and a structural match over
 * tool calls. Rerail's latest release ships code rules only.
 */
export const conversationRuleSchema = z
  .object({
    id: nonEmptyString(MAX_ID_LENGTH),
    mode: z.enum(RULE_MODES),
    title: ruleTitleSchema.optional(),
    /** The topics a person looks for the rule by, from the fixed list (`RULE_TAGS`). */
    tags: ruleTagsSchema.optional(),
    /** Required by a similarity match and rejected by a structural one. */
    reference: nonEmptyString(MAX_REFERENCE_LENGTH).optional(),
    match: z.union([similarityMatchSchema, matchConditionSchema]),
    sample: z
      .object({
        source: sampleSourceSchema,
        boundary: z.enum(SAMPLE_BOUNDARIES),
        minimumTokens: z.number().int().min(1).max(MAX_MINIMUM_TOKENS).optional(),
      })
      .strict(),
    action: z
      .object({
        content: nonEmptyString(MAX_ACTION_LENGTH),
      })
      .strict(),
    repeat: z
      .discriminatedUnion("mode", [
        z.object({ mode: z.literal("once") }).strict(),
        z.object({ mode: z.literal("always") }).strict(),
        z.object({ mode: z.literal("after-gap"), gapTurns: z.number().int().positive() }).strict(),
      ])
      .optional(),
  })
  .strict()
  .superRefine((rule, context) => {
    if (typeof rule.match !== "object" || rule.match === null || typeof rule.sample !== "object" || rule.sample === null) return;
    if ("operator" in rule.match) {
      if (rule.reference === undefined) context.addIssue({ code: "custom", path: ["reference"], message: "is required by a similarity match" });
      if (rule.sample.source === "tool:*") {
        context.addIssue({ code: "custom", path: ["sample", "source"], message: "tool:* is supported only by structural matches" });
      }
      return;
    }
    if (rule.reference !== undefined) {
      context.addIssue({ code: "custom", path: ["reference"], message: "must be omitted: a structural match computes no similarity" });
    }
    if (rule.sample.minimumTokens !== undefined) {
      context.addIssue({ code: "custom", path: ["sample", "minimumTokens"], message: "must be omitted: a structural match does not tokenize" });
    }
    if (!readsToolFields(rule.match)) return;
    if (typeof rule.sample.source !== "string" || !rule.sample.source.startsWith("tool:")) {
      context.addIssue({ code: "custom", path: ["sample", "source"], message: "must be tool:<name> or tool:* when the match reads tool.name or input" });
    } else if (rule.sample.boundary !== "tool-call") {
      context.addIssue({ code: "custom", path: ["sample", "boundary"], message: "must be tool-call when the match reads tool.name or input" });
    }
  });

export type ConversationRule = z.infer<typeof conversationRuleSchema>;

export const conversationRuleDocumentSchema = z
  .object({
    version: z.literal(CONVERSATION_RULE_DOCUMENT_VERSION),
    rules: z.array(conversationRuleSchema),
  })
  .strict();

export type ConversationRuleDocument = z.infer<typeof conversationRuleDocumentSchema>;

function record(value: unknown, path: string): Record<string, unknown> {
  if (value === null || typeof value !== "object" || Array.isArray(value)) {
    throw new TypeError(`${path} must be an object`);
  }
  return value as Record<string, unknown>;
}

export function parseSampleSource(value: unknown, path: string): SampleSource {
  const result = sampleSourceSchema.safeParse(value);
  if (!result.success) throw new TypeError(`${path} must be user-input, assistant-text, or tool:<name>`);
  return result.data;
}

/**
 * The issue a failed parse reports. Where no branch of a union passes, zod reports only "Invalid input"; this names the
 * branch the value is shaped as instead: the one branch whose issues all lie in its fields, while the others fail on the
 * value's own keys. Nested unions are followed the same way.
 */
export function reportedIssue(issue: z.core.$ZodIssue): { path: PropertyKey[]; message: string } {
  if (issue.code !== "invalid_union") return { path: issue.path, message: issue.message };
  const shaped = issue.errors.filter(branch => branch.length > 0 && branch.every(nested => nested.path.length > 0));
  if (shaped.length !== 1) return { path: issue.path, message: issue.message };
  const inner = reportedIssue(shaped[0]![0]!);
  return { path: [...issue.path, ...inner.path], message: inner.message };
}

/** Parse one rule, reporting the first failing field as `<path>.<field>: <reason>`. */
export function parseConversationRule(value: unknown, path = "rule"): ConversationRule {
  const result = conversationRuleSchema.safeParse(value);
  if (result.success) return result.data;
  const issue = reportedIssue(result.error.issues[0]!);
  const location = [path, ...issue.path.map(String)].join(".");
  throw new TypeError(`${location} ${issue.message}`);
}

export function parseConversationRuleDocument(value: unknown): ConversationRule[] {
  const document = record(value, "rule document");
  if (document.version !== CONVERSATION_RULE_DOCUMENT_VERSION) {
    throw new TypeError(`rule document.version must equal ${CONVERSATION_RULE_DOCUMENT_VERSION}`);
  }
  if (!Array.isArray(document.rules)) {
    throw new TypeError("rule document.rules must be an array");
  }

  const rules = document.rules.map((rule, index) => parseConversationRule(rule, `rule document.rules[${index}]`));
  const ids = new Set<string>();
  for (const rule of rules) {
    if (ids.has(rule.id)) throw new TypeError(`duplicate rule id: ${rule.id}`);
    ids.add(rule.id);
  }
  return rules;
}
