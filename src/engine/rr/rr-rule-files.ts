/**
 * Whether a `.rerail` rule's files on disk are still those the catalog read and placed. The runner's child reads the
 * files when it runs, so a file edited since the catalog read it (before the catalog reads it again) would run with the
 * placement and mode read before the edit. Such a rule is left out of the run, with a failure that says which file
 * changed.
 */
import type { AuditFailure } from "../audit/audit.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { currentRuleFileReads, type RuleFileReads } from "../catalog/watch/rule-file-reads.js";
import { ruleFileDigest } from "./rr-rule-reads.js";

/** A `.rerail` rule as the catalog read it: its id, and its files (each of its documents, then each file they include). */
type ReadRule = Pick<RerailRuleEntry, "id" | "files">;

/**
 * The first of `rule`'s files (each of its documents, then each file they include) that no longer holds what the
 * catalog read; `hashes` keeps each file's hash for the other rules of the same call, which share their includes, and
 * `reads` keeps it across calls while the daemon's watch reports no change to the file, where its take holds every
 * change made before it (`currentRuleFileReads`): a kept digest elsewhere could pass a file edited after it.
 */
function changedFile(rule: ReadRule, hashes: Map<string, string | undefined>, reads: RuleFileReads): string | undefined {
  return rule.files.find(file => {
    if (!hashes.has(file.path)) hashes.set(file.path, ruleFileDigest(file.path, reads));
    return hashes.get(file.path) !== file.sha256;
  })?.path;
}

/**
 * `rules` split into those whose files are as the catalog read them, and a failure for each of the others. Each file
 * is read once, however many of the rules include it (an edit's check asks of every active rule).
 */
export function unchangedRules<Rule extends ReadRule>(rules: readonly Rule[]): { rules: Rule[]; failures: AuditFailure[] } {
  const unchanged: Rule[] = [];
  const failures: AuditFailure[] = [];
  const hashes = new Map<string, string | undefined>();
  const reads = currentRuleFileReads();
  for (const rule of rules) {
    const changed = changedFile(rule, hashes, reads);
    if (changed === undefined) unchanged.push(rule);
    else failures.push({
      ruleId: rule.id, clauseId: "run", code: "adapter-error", stage: "scan",
      message: `The .rerail rule was not run: ${changed} changed since Rerail read it. It runs again once Rerail reads the rule again.`,
    });
  }
  return { rules: unchanged, failures };
}
