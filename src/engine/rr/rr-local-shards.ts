/** Group policies once per catalog, not per edit. Exclusions change which findings apply, not which programs compile. */
import type { RerailRuleEntry, RerailRunDocument } from "../code-rule/code-rule-dsl-catalog.js";
import { globPattern } from "../catalog/rule-pack-matcher.js";
import {
  CODE_RULE_DIALECTS,
  codeRuleLanguageDialects,
  isCodeRuleAstLanguage,
} from "../code-rule/code-rule-languages.js";
import { compareDeterministicStrings } from "../stable-json.js";
import { rrRunOptions, rrRunPolicies } from "./rr-runner.js";
import { takes } from "./rr-rule-scope.js";

/** Rule sets up to this size run in one bundle without sharding. */
export const SHARD_THRESHOLD = 32;

/** Maximum rules packed into one shard (a single `#include` group up to this size stays intact). */
export const SHARD_MAX_RULES = 48;

/** Maximum distinct `#include` dependency groups combined in one shard. */
export const SHARD_MAX_GROUPS = 8;

/** One canonical shard of active file-local rules. */
export interface LocalRuleShard {
  readonly key: string;
  /** `0` for standalone rules with no `#include` dependencies; `1` for rules with `#include` libraries. */
  readonly tier: 0 | 1;
  /** Primary file extension (e.g. `.py`, `.ts`) used to warm this shard's file evaluator with a synthetic probe. */
  readonly probeSuffix: string | undefined;
  readonly rules: readonly RerailRuleEntry[];
  readonly policies: readonly string[];
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
}

/** A shard that matches at least one edited file, paired with its matching rule subset. */
export interface MatchedLocalShard {
  readonly shard: LocalRuleShard;
  readonly matching: readonly RerailRuleEntry[];
}

interface ShardBucket {
  readonly languageKey: string;
  readonly scopeFamily: string;
  readonly tier: 0 | 1;
  readonly rules: RerailRuleEntry[];
  groupCount: number;
}

function matchesIncludeOnly(include: readonly string[], suffix: string): boolean {
  if (include.length === 0) return true;
  try {
    const pattern = globPattern(include);
    return pattern.test(`x${suffix}`) || pattern.test(`a/x${suffix}`);
  } catch {
    return true;
  }
}

function documentScopeFamily(document: RerailRunDocument): string {
  const { language, scope } = document;
  if (language === null || !isCodeRuleAstLanguage(language)) return "primary";
  return scopeFamilyFor(codeRuleLanguageDialects(language), scope.include);
}

function scopeFamilyFor(dialects: ReturnType<typeof codeRuleLanguageDialects>, include: readonly string[]): string {
  const allSuffixes = dialects.flatMap(dialect => CODE_RULE_DIALECTS[dialect].suffixes);
  const primary = allSuffixes[0];
  if (primary === undefined || matchesIncludeOnly(include, primary)) return "primary";
  const accepted = [...new Set(allSuffixes.filter(suffix => matchesIncludeOnly(include, suffix)))].sort(compareDeterministicStrings);
  return accepted.length === 0 ? "primary" : `secondary:${accepted.join(",")}`;
}

function ruleLanguageKey(rule: RerailRuleEntry): string {
  return [...new Set(rule.documents.map(doc => doc.language ?? "*"))].sort(compareDeterministicStrings).join(",");
}

function ruleScopeFamily(rule: RerailRuleEntry): string {
  const families = rule.documents.map(documentScopeFamily);
  if (families.includes("primary")) return "primary";
  return [...new Set(families)].sort(compareDeterministicStrings).join("|");
}

function dependencies(rule: RerailRuleEntry): string[] {
  const own = new Set(rule.documents.map(doc => doc.path));
  return rule.files.map(file => file.path).filter(path => !own.has(path));
}

/** A shared prelude is not a reason to put a standalone rule behind a library. */
function commonIncludes(rules: readonly RerailRuleEntry[]): ReadonlySet<string> {
  const shared = new Set(dependencies(rules[0]!));
  for (const rule of rules.slice(1)) {
    if (shared.size === 0) break;
    const paths = dependencies(rule);
    for (const path of shared) if (!paths.includes(path)) shared.delete(path);
  }
  return shared;
}

function ruleIncludeKey(rule: RerailRuleEntry, shared: ReadonlySet<string>): string {
  return dependencies(rule).filter(path => !shared.has(path)).sort(compareDeterministicStrings).join("\0");
}

function appendToMap<K, V>(map: Map<K, V[]>, key: K, value: V): void {
  const list = map.get(key);
  if (list === undefined) map.set(key, [value]);
  else list.push(value);
}

function chunkRules(rules: readonly RerailRuleEntry[], maxSize: number): RerailRuleEntry[][] {
  const chunks: RerailRuleEntry[][] = [];
  for (let i = 0; i < rules.length; i += maxSize) chunks.push(rules.slice(i, i + maxSize));
  return chunks;
}

/**
 * How many Tier 1 shards a language's `groupedRules` rules with `#include` libraries aim for: 10 where they number at
 * most 128, so each shard holds few groups and compiles fast on its own worker, else 6, so a large pack's shards stay
 * few.
 */
export function tier1ShardTarget(groupedRules: number): number {
  return groupedRules <= 128 ? 10 : 6;
}

/** The most of `groups` `#include` groups one Tier 1 shard takes: enough to spread them over the shard target. */
export function tier1GroupCap(groups: number, groupedRules: number): number {
  return Math.max(2, Math.min(SHARD_MAX_GROUPS, Math.ceil(groups / tier1ShardTarget(groupedRules))));
}

function packIncludeGroups(
  languageKey: string,
  scopeFamily: string,
  byInclude: ReadonlyMap<string, RerailRuleEntry[]>,
): ShardBucket[] {
  const standalone = [...byInclude.get("") ?? []].sort((a, b) => compareDeterministicStrings(a.id, b.id));
  const fast = chunkRules(standalone, SHARD_MAX_RULES).map<ShardBucket>(rules => ({ languageKey, scopeFamily, tier: 0, rules, groupCount: 1 }));
  const groups = [...byInclude.entries()]
    .filter(([key]) => key !== "")
    .sort((a, b) => b[1].length - a[1].length || compareDeterministicStrings(a[0], b[0]));
  const totalGroupRules = groups.reduce((sum, [, group]) => sum + group.length, 0);
  const maxGroups = tier1GroupCap(groups.length, totalGroupRules);
  const packed: ShardBucket[] = [];
  for (const [, group] of groups) {
    const sorted = [...group].sort((a, b) => compareDeterministicStrings(a.id, b.id));
    for (const chunk of chunkRules(sorted, SHARD_MAX_RULES)) {
      const target = packed.find(bucket => bucket.groupCount < maxGroups && bucket.rules.length + chunk.length <= SHARD_MAX_RULES);
      if (target === undefined) packed.push({ languageKey, scopeFamily, tier: 1, rules: chunk, groupCount: 1 });
      else {
        target.rules.push(...chunk);
        target.groupCount += 1;
      }
    }
  }
  return [...fast, ...packed];
}

function primaryProbeSuffix(languageKey: string, scopeFamily: string): string | undefined {
  if (scopeFamily !== "primary" || !isCodeRuleAstLanguage(languageKey)) return undefined;
  const dialect = codeRuleLanguageDialects(languageKey)[0];
  return dialect === undefined ? undefined : CODE_RULE_DIALECTS[dialect].suffixes[0];
}

function finalizeBucket(bucket: ShardBucket, index: number): LocalRuleShard {
  const rules = [...bucket.rules].sort((a, b) => compareDeterministicStrings(a.id, b.id));
  const key = `${bucket.languageKey}|${bucket.scopeFamily}|t${bucket.tier}|${index}:${rules[0]!.id}`;
  return {
    key,
    tier: bucket.tier,
    probeSuffix: primaryProbeSuffix(bucket.languageKey, bucket.scopeFamily),
    rules,
    policies: rrRunPolicies(rules),
    options: rrRunOptions(rules),
  };
}

/**
 * Partitions `active` file-local rules into deterministic canonical shards, or returns `undefined` when the rule set
 * is small enough (`<= SHARD_THRESHOLD`) to run unsharded.
 */
export function canonicalLocalShards(active: readonly RerailRuleEntry[]): readonly LocalRuleShard[] | undefined {
  if (active.length <= SHARD_THRESHOLD) return undefined;
  const shared = commonIncludes(active);
  const partitions = new Map<string, { languageKey: string; scopeFamily: string; byInclude: Map<string, RerailRuleEntry[]> }>();
  for (const rule of active) {
    const languageKey = ruleLanguageKey(rule);
    const scopeFamily = ruleScopeFamily(rule);
    const partKey = `${languageKey}\0${scopeFamily}`;
    let part = partitions.get(partKey);
    if (part === undefined) {
      part = { languageKey, scopeFamily, byInclude: new Map() };
      partitions.set(partKey, part);
    }
    appendToMap(part.byInclude, ruleIncludeKey(rule, shared), rule);
  }
  const orderedParts = [...partitions.entries()].sort((a, b) => compareDeterministicStrings(a[0], b[0]));
  const buckets = orderedParts.flatMap(([, part]) => packIncludeGroups(part.languageKey, part.scopeFamily, part.byInclude));
  buckets.sort((a, b) =>
    a.tier - b.tier
    || Number(a.scopeFamily !== "primary") - Number(b.scopeFamily !== "primary")
    || (a.tier === 0 ? a.rules.length - b.rules.length : b.rules.length - a.rules.length)
    || compareDeterministicStrings(a.languageKey, b.languageKey));
  return buckets.map(finalizeBucket);
}

/** Selects the canonical shards that have at least one rule matching one of `paths`, preserving shard tier order. */
export function matchingShards(shards: readonly LocalRuleShard[], paths: readonly string[]): readonly MatchedLocalShard[] {
  const matched: MatchedLocalShard[] = [];
  for (const shard of shards) {
    const rules = shard.rules.filter(rule => paths.some(path => takes(rule, path)));
    if (rules.length > 0) matched.push({ shard, matching: rules });
  }
  return matched;
}
