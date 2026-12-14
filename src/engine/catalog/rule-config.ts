/**
 * A repository's option values for a code rule by Rerail (a rule setting's `config`). A bundled document is stored
 * resolved, every `$option` reference already replaced by its option's value, so `config` is applied to the
 * document as written (`RuleCatalog.sources`) and that is resolved again, as the engine resolves options. A rule
 * written in `.rerail` declares no options: `config` may name those its rules read, and the run hands the values to
 * the engine as `option` facts (decision 0720).
 */
import { ZodError } from "zod";
import { CodeRuleCompileError, EngineUnavailableError, storableCodeRule } from "../code-rule/code-rule-compile.js";
import { applyCodeRuleConfig, CodeRuleOptionError } from "../code-rule/code-rule-options.js";
import { codeRuleSchema, type CodeRule } from "../code-rule/code-rule-schema.js";
import { stableJsonText } from "../stable-json.js";
import type { RerailOptionTakes, RerailRule } from "./rerail-rules/rerail-rule.js";
import type { RuleCatalog, RuleConfig } from "./repository-model.js";

export type ConfiguredCodeRule = { readonly ok: true; readonly rule: CodeRule | RerailRule } | { readonly ok: false; readonly reason: string };

/** Per rule catalog, `<rule id>\0<config as stable JSON>` → the outcome; a repository's config changes rarely. */
const configured = new WeakMap<RuleCatalog, Map<string, ConfiguredCodeRule>>();

/** `config.<option>...: <problem>` for a problem in the patched document, else the message. */
function reasonOf(error: unknown): string {
  if (error instanceof CodeRuleOptionError) {
    const at = error.path.lastIndexOf("config");
    return at < 0 ? error.message : `config.${error.path.slice(at + 1).join(".")}: ${error.message}`;
  }
  if (error instanceof ZodError) {
    const issue = error.issues[0];
    return issue === undefined ? error.message : `${issue.path.join(".")}: ${issue.message}`;
  }
  if (error instanceof CodeRuleCompileError) return `config: the engine refuses the rule with these values: ${error.reason}`;
  throw error;
}

/**
 * The configured document, compiled as the catalog compiles it: a value its declaration allows can still make a
 * clause the engine refuses (a pattern option that is no valid regex). Without an engine, the schema's reading stands;
 * the catalog cannot run the rule then either.
 */
function configuredRule(document: unknown): CodeRule {
  try {
    return storableCodeRule(document).rule;
  } catch (error) {
    if (error instanceof EngineUnavailableError) return codeRuleSchema.parse(document);
    throw error;
  }
}

/**
 * Bundled code rule `ruleId` with `config` (option name → value) set: its document as written with each value in the
 * `config` of the define declaring the option, then resolved, validated and compiled. Not ok when the rule is not a
 * code rule by Rerail, names an option the document does not declare, or a value its declaration or the engine does
 * not allow.
 */
export function configureBundledCodeRule(ruleCatalog: RuleCatalog, ruleId: string, config: RuleConfig): ConfiguredCodeRule {
  const key = `${ruleId}\0${stableJsonText(config) ?? ""}`;
  let outcomes = configured.get(ruleCatalog);
  if (outcomes === undefined) {
    outcomes = new Map();
    configured.set(ruleCatalog, outcomes);
  }
  let outcome = outcomes.get(key);
  if (outcome === undefined) {
    outcome = configuredOutcome(ruleCatalog, ruleId, config);
    outcomes.set(key, outcome);
  }
  return outcome;
}

/** Whether `value` is one an `option` fact holds: text, a number JavaScript holds exactly, true, false or null. */
function isFactValue(value: unknown): boolean {
  if (typeof value === "number") return Number.isFinite(value) && (!Number.isInteger(value) || Number.isSafeInteger(value));
  return value === null || typeof value === "string" || typeof value === "boolean";
}

/**
 * Whether `value`, written as JSON, is one `takes` says its option takes: its pattern matches the text whole. A
 * pattern JavaScript does not read (the engine read it) takes nothing, so the setting is refused rather than unchecked.
 */
function taken(takes: RerailOptionTakes, value: unknown): boolean {
  try {
    return new RegExp(`^(?:${takes.pattern})$`, "u").test(JSON.stringify(value));
  } catch {
    return false;
  }
}

/**
 * Why `value` cannot be option `name` of `rule`, or undefined: the name is no run setting's, the rule reads the option
 * (any name, where the engine cannot list those it reads), the value is one fact or a list of them, a list where the
 * rule reads the option only as a list's items (a value that is no list would reach it as nothing), and one the rule
 * states the option takes, where it states any (`option_takes`).
 */
function rerailOptionProblem(rule: RerailRule, name: string, value: unknown): string | undefined {
  if (rule.runSettings.includes(name)) return `config.${name}: \`${name}\` is the name of a run's own setting, which no option takes`;
  if (!rule.anyOption && !rule.options.includes(name)) return `config.${name}: \`${name}\` is not an option this rule reads`;
  if (rule.listOptions.includes(name) && !Array.isArray(value)) return `config.${name}: must be an array`;
  const values = Array.isArray(value) ? value : [value];
  if (!values.every(isFactValue)) return `config.${name}: must be text, a number, true, false or null, or a list of them`;
  const refusing = rule.optionTakes.find(takes => takes.name === name && !taken(takes, value));
  return refusing === undefined ? undefined : `config.${name}: must be ${refusing.what}`;
}

/**
 * `rule` with `config`: each name an option the rule reads, each value one an `option` fact holds, a list where the
 * rule reads only a list's items, and one the rule states the option takes (`option_takes`). The rule states no type,
 * so nothing else is checked: it decides what a value it does not expect means. The rule is unchanged.
 */
function configuredRerail(rule: RerailRule, config: RuleConfig): ConfiguredCodeRule {
  const problem = Object.entries(config).map(([name, value]) => rerailOptionProblem(rule, name, value)).find(found => found !== undefined);
  return problem === undefined ? { ok: true, rule } : { ok: false, reason: problem };
}

/** {@link configureBundledCodeRule}, worked out. */
function configuredOutcome(ruleCatalog: RuleCatalog, ruleId: string, config: RuleConfig): ConfiguredCodeRule {
  const document = ruleCatalog.documents.get(ruleId);
  if (document?.kind === "rerail") return configuredRerail(document.rule, config);
  const source = ruleCatalog.sources.get(ruleId);
  if (source === undefined) return { ok: false, reason: `config applies to code rules by Rerail; ${ruleId} is not one` };
  try {
    return { ok: true, rule: configuredRule(applyCodeRuleConfig(source, { ...config })) };
  } catch (error) {
    return { ok: false, reason: reasonOf(error) };
  }
}
