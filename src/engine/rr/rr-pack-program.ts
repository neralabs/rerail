/** Prepare a pack's combined file-local program without opening a checkout or running an edit. */
import { createHash } from "node:crypto";
import { join } from "node:path";
import { engineBuild } from "../catalog/pack-compile-checks.js";
import type { RuleCatalog } from "../catalog/repository-model.js";
import { rerailRuleDocuments, rerailRuleFiles, type RerailRuleFile } from "../catalog/rerail-rules/rerail-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { CODE_RULE_DIALECTS, codeRuleLanguageDialects, isCodeRuleAstLanguage } from "../code-rule/code-rule-languages.js";
import { withHomeLock } from "../native/file-lock.js";
import { compareDeterministicStrings } from "../stable-json.js";
import { describeBudgets, localWorkerBudgets, type RrBudgets } from "./rr-budgets.js";
import { runChild } from "./rr-child-process.js";
import { hasImage, publishImage } from "./rr-program-image.js";
import { unchangedRules } from "./rr-rule-files.js";
import { inRuleScope } from "./rr-rule-scope.js";
import { rrRunOptions, rrRunPolicies } from "./rr-runner.js";

// Reserve disk and a preparer for large groups. A single installed pack can otherwise evict a larger program.
const LARGE_GROUP = 128;
type LocalRule = Pick<RerailRuleEntry, "documents" | "config" | "files">;

export interface LocalProgram {
  readonly policies: readonly string[];
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  readonly files?: readonly RerailRuleFile[] | undefined;
}

/** Order matters to batching. The files include transitive library reads and the directives selecting each grammar. */
export function programKey(program: LocalProgram, engine = program.files && engineBuild()): string | undefined {
  if (engine === undefined || program.files === undefined) return undefined;
  const { RERAIL_BATCH_PACK, RERAIL_RR_LIB, RERAIL_DEVICE } = process.env;
  const files = program.files.map(({ path, sha256 }) => [path, sha256]);
  const inputs = [engine, program.policies, files, program.options, RERAIL_BATCH_PACK, RERAIL_RR_LIB, RERAIL_DEVICE];
  return createHash("sha256").update(JSON.stringify(inputs)).digest("hex");
}

export function localProgram(rules: readonly LocalRule[]): LocalProgram {
  return { policies: rrRunPolicies(rules), options: rrRunOptions(rules), files: rules.flatMap(rule => rule.files) };
}

/** Choose ordinary source files, not a union with other scopes such as Python stub files. Real edits select independently. */
export function defaultGroup<T extends LocalRule>(rules: readonly T[]): readonly T[] {
  if (rules.length < LARGE_GROUP) return rules;
  const language = rules[0]?.documents[0]?.language;
  if (!language || !isCodeRuleAstLanguage(language)) return rules;
  const dialect = codeRuleLanguageDialects(language)[0];
  if (dialect === undefined) return rules;
  const path = `src/file${CODE_RULE_DIALECTS[dialect].suffixes[0]}`;
  const group = rules.filter(rule => rule.documents.some(document => inRuleScope(document, path)));
  return group.length >= LARGE_GROUP ? group : rules;
}

/** Recheck the inputs after the child exits. A pack update may have run while the program was being built. */
async function build(home: string, key: string, program: LocalProgram, budgets: () => RrBudgets): Promise<void> {
  if (hasImage(home, key)) return;
  const policies = [...program.policies];
  // The preparer writes only its private image, even when checkout runs keep their store.
  await runChild(out => ({ kind: "prepare", policies, options: program.options, out }),
    { cwd: home, budgets: { ...budgets(), store: false } }, async (directory, outcome) => {
      if (outcome.status !== "completed" || outcome.value !== true) return;
      if (unchangedRules([{ id: key, files: program.files! }]).failures.length !== 0) return;
      await publishImage(home, key, join(directory, "image"));
    });
}

/** One preparer per home, never a queue behind another install or session. A miss leaves normal checking intact. */
export async function prepareLocalProgram(home: string, program: LocalProgram, budgets: () => RrBudgets = localWorkerBudgets): Promise<boolean> {
  if (program.policies.length < LARGE_GROUP) return false;
  const key = programKey(program);
  if (key === undefined) return false;
  try {
    await withHomeLock(home, { name: "rr-programs", busy: () => new Error("Another pack is being prepared") },
      () => build(home, key, program, budgets));
    return hasImage(home, key);
  } catch {
    // A read-only home, a full disk or a concurrent preparation cannot invalidate a checked installation.
    return false;
  }
}

function installedRule(catalog: RuleCatalog, id: string): LocalRule[] {
  const document = catalog.documents.get(id);
  if (document?.kind !== "rerail" || document.rule.toolCalls) return [];
  const documents = rerailRuleDocuments(document.rule);
  if (!documents.every(part => part.fileLocal)) return [];
  return [{ documents, config: null, files: rerailRuleFiles(document.rule) }];
}

/** Match the catalog's deterministic order, not the pack manifest's display order. */
export async function prepareInstalledPacks(home: string, catalog: RuleCatalog, installed: readonly { id: string }[]): Promise<void> {
  for (const { id } of installed) {
    const pack = catalog.packs.get(id);
    if (!pack || pack.rules.length < LARGE_GROUP) continue;
    const ids = pack.rules.filter(rule => rule.on && !catalog.notRun.has(rule.id)).map(rule => rule.id);
    const rules = ids.sort(compareDeterministicStrings).flatMap(rule => installedRule(catalog, rule));
    // At install, read the whole pack on the pack reader's budget. Session warm-up stays on one thread.
    await prepareLocalProgram(home, localProgram(defaultGroup(rules)), describeBudgets);
  }
}
