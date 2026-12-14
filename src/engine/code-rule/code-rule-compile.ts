import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { PACKAGE_ROOT } from "../package-root.js";
import { loadNativeBinding, type NativeBinding } from "../native/native.js";
import { LANGUAGE_NOT_SUPPORTED, languageNotSupportedOf, type CodeRuleLanguageNotSupported } from "./code-rule-language-support.js";
import { codeRuleSchema, type CodeRule } from "./code-rule-schema.js";
import { stableJsonText } from "../stable-json.js";
import { experimentEnabled, experimentOffMessage } from "../experimental-features.js";

/** `language-not-supported`: the rule names a language or capability the engine does not read yet; anything else is `invalid-rule`. */
export type CodeRuleCompileErrorCode = typeof LANGUAGE_NOT_SUPPORTED | "invalid-rule";

/** The engine rejected a code-rule document that the TypeScript schema accepted. */
export class CodeRuleCompileError extends Error {
  readonly ruleId: string;
  readonly reason: string;
  readonly code: CodeRuleCompileErrorCode;

  constructor(ruleId: string, reason: string) {
    super(`policy rule ${ruleId} does not compile: ${reason}`);
    this.name = "PolicyCompileError";
    this.ruleId = ruleId;
    this.reason = reason;
    this.code = languageNotSupportedOf(reason) === undefined ? "invalid-rule" : LANGUAGE_NOT_SUPPORTED;
  }
}

/** The native engine could not be loaded, so a code-rule write cannot be checked the way the live catalog will compile it. */
export class EngineUnavailableError extends Error {
  constructor(ruleId: string, reason: string) {
    super(`cannot validate policy rule ${ruleId}: native kernel unavailable: ${reason}`);
    this.name = "PolicyKernelUnavailableError";
  }
}

/** `<package>/native/src/code_rule_dsl`: the engine's `capabilities.json`, which code rules compile against, lives here. */
export function bundledCodeRuleDslDirectory(): string {
  return resolve(PACKAGE_ROOT, "native", "src", "code_rule_dsl");
}

/**
 * Internal testing: `relational` clauses, which carry SQL over the engine's relations. Off, a rule that has one is
 * refused where it is written and does not run where it is stored, with this reason; undefined when `rule` may run.
 * `RERAIL_EXPERIMENTAL_RELATIONAL_RULES`.
 */
export function relationalRulesOff(rule: Pick<CodeRule, "clauses">): string | undefined {
  if (experimentEnabled("RELATIONAL_RULES") || !rule.clauses.some(clause => "relational" in clause)) return undefined;
  return experimentOffMessage("RELATIONAL_RULES");
}

let bundledCapabilities: string | undefined;

function capabilitiesJson(): string {
  bundledCapabilities ??= readFileSync(resolve(bundledCodeRuleDslDirectory(), "capabilities.json"), "utf8");
  return bundledCapabilities;
}

/** Why a document that JSON cannot represent (a cycle, a function) is no code rule. */
export const NOT_JSON_REPRESENTABLE = "the document is not JSON representable";

/**
 * How the engine words its refusal of a code rule that reads a token a tape may leave out (decision 0161, t31): a form older
 * packs were written in, which this engine no longer answers.
 */
const READS_LEFT_OUT_TOKEN = "a token test reads a token the tape may leave out";

/** Whether an engine compile error's `reason` is that the rule reads a token a tape may leave out. */
export function readsLeftOutToken(reason: string): boolean {
  return reason.startsWith(READS_LEFT_OUT_TOKEN);
}

/**
 * The stable code of an installed pack's rule this Rerail does not run because it reads a token a tape may leave out
 * (`readsLeftOutToken`): the catalog keeps the rule, shows it as not running, and the pack's next version runs it.
 */
export const READS_LEFT_OUT_TOKEN_CODE = "reads-left-out-token";

/**
 * The stable code of a `.rerail` rule whose file the daemon is still reading off its thread (`rr-rule-reads.ts`): left
 * out until that read lands, then run. Not a broken rule, so no check fails for it.
 */
export const BEING_READ_CODE = "being-read";

/**
 * Why a code rule is kept but never evaluated: the engine does not read its language yet, no longer reads its form, or
 * has not read its `.rerail` file yet.
 */
export interface InactiveCodeRule {
  code: typeof LANGUAGE_NOT_SUPPORTED | typeof READS_LEFT_OUT_TOKEN_CODE | typeof BEING_READ_CODE;
  reason: string;
}

export const INACTIVE_CODE_RULE_CODES = [LANGUAGE_NOT_SUPPORTED, READS_LEFT_OUT_TOKEN_CODE, BEING_READ_CODE] as const;

type BundledCompileOutcome =
  | { readonly ok: true }
  | { readonly ok: false; readonly kind: "engine-unavailable" | "compile-error"; readonly reason: string };

/** Compile serialized JSON `sourceText` with the bundled capabilities; does not check experimental feature gates. */
function compileSourceWithBundledCapabilities(sourceText: string): BundledCompileOutcome {
  let binding: NativeBinding;
  let capabilities: string;
  try {
    binding = loadNativeBinding();
    capabilities = capabilitiesJson();
  } catch (error) {
    return { ok: false, kind: "engine-unavailable", reason: error instanceof Error ? error.message : String(error) };
  }
  try {
    binding.CodeRuleDslRuntime.compile(sourceText, "json", capabilities);
    return { ok: true };
  } catch (error) {
    return { ok: false, kind: "compile-error", reason: error instanceof Error ? error.message : String(error) };
  }
}

/**
 * Compile a schema-valid code rule exactly as the live catalog will (same source text, same bundled capabilities),
 * so a rule the engine rejects never reaches the catalog and fails every later refresh. Code-rule evaluation has
 * no fallback without the engine either, so an unavailable engine refuses the write rather than storing an
 * unchecked rule.
 */
export function assertCodeRuleCompiles(rule: CodeRule): void {
  const sourceText = stableJsonText(rule);
  if (sourceText === undefined) throw new CodeRuleCompileError(rule.id, NOT_JSON_REPRESENTABLE);
  const relationalOff = relationalRulesOff(rule);
  if (relationalOff !== undefined) throw new CodeRuleCompileError(rule.id, relationalOff);
  const outcome = compileSourceWithBundledCapabilities(sourceText);
  if (outcome.ok) return;
  if (outcome.kind === "engine-unavailable") throw new EngineUnavailableError(rule.id, outcome.reason);
  throw new CodeRuleCompileError(rule.id, outcome.reason);
}

/** A code rule the catalog may store, and why it stays inactive when the engine does not read it yet. */
export interface StorableCodeRule {
  rule: CodeRule;
  inactive?: CodeRuleLanguageNotSupported;
}

/**
 * The schema's parse of `input`, compiled as the live catalog will compile it. A rule the engine refuses only as
 * `language-not-supported` is storable: the catalog keeps it, inactive, until the engine reads its language. Throws
 * the schema's `ZodError`, `CodeRuleCompileError` or `EngineUnavailableError`.
 */
export function storableCodeRule(input: unknown): StorableCodeRule {
  const rule = codeRuleSchema.parse(input);
  try {
    assertCodeRuleCompiles(rule);
  } catch (error) {
    const inactive = error instanceof CodeRuleCompileError ? languageNotSupportedOf(error.reason) : undefined;
    if (inactive === undefined) throw error;
    return { rule, inactive };
  }
  return { rule };
}

/**
 * The compiler's `language-not-supported` reason for `rule`, or undefined when the rule compiles, fails for another
 * reason, or the engine is unavailable.
 */
export function compiledCodeRuleLanguageNotSupported(rule: CodeRule): CodeRuleLanguageNotSupported | undefined {
  const sourceText = stableJsonText(rule);
  if (sourceText === undefined) return undefined;
  const outcome = compileSourceWithBundledCapabilities(sourceText);
  return !outcome.ok && outcome.kind === "compile-error" ? languageNotSupportedOf(outcome.reason) : undefined;
}
