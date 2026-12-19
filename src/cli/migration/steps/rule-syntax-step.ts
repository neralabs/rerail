/**
 * `rerail migrate`'s rule-syntax step (`rerail rules migrate`, Decision 0797 §3): the repository's `.rerail` rule files,
 * in `.rerail/rules/` and in the `path` packs its configuration lists, ported to this Rerail's rule language and marked
 * with the engine they are written for (Decision 0798). Each file is an item: rewritten (with its diff), kept, or
 * refused with the exact reason, from this engine's own reading of it and its `.test` blocks
 * (`planRuleSyntaxPorts`). Its JSON rule files need no port: their format only gained optional fields.
 */
import { readdirSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { planRuleSyntaxPorts, ruleSyntaxDiscovery, type RuleFilePort } from "../../../engine/catalog/migration/rule-syntax-migration.js";
import { worktreeRulesDirectory } from "../../../engine/catalog/worktree-pack.js";
import { plannedWrite, type MigrationItem, type StepPlan, type UpgradeStep } from "../../../engine/migration/upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/** The texts each plan writes, by file: `apply` writes what its plan showed, nothing else. */
const PLANNED = new WeakMap<StepPlan, readonly RuleFilePort[]>();

function itemOf(port: RuleFilePort): MigrationItem {
  return {
    kind: port.kind === "policy" ? "rule" : "file",
    id: port.id,
    outcome: port.outcome,
    from: port.file,
    ...port.outcome === "rewrite" ? { to: port.file } : {},
    ...port.reason === undefined ? {} : { reason: port.reason },
    ...port.fix === undefined ? {} : { fix: port.fix },
  };
}

/** The JSON rule files directly in `.rerail/rules/`: kept as they are. */
function jsonRuleItems(root: string): MigrationItem[] {
  const folder = worktreeRulesDirectory(root);
  let names: string[];
  try {
    names = readdirSync(folder).filter(name => name.endsWith(".json")).sort();
  } catch {
    return [];
  }
  return names.map(name => {
    const file = relative(root, join(folder, name)).split(sep).join("/");
    return { kind: "file", id: file, outcome: "keep", from: file, reason: "a JSON rule document needs no port: Rerail 0.3 only added optional fields to its format." };
  });
}

function count(n: number, one: string, many: string): string {
  return n === 1 ? `1 ${one}` : `${n} ${many}`;
}

export const ruleSyntaxStep: UpgradeStep = {
  id: "rule-syntax",
  title: "Rule files in the repository",
  scope: "repository",
  async plan(context) {
    if (context.repository === undefined) return NOTHING;
    if (context.repositoryPlanning === "discover") {
      const { files, needingPort } = ruleSyntaxDiscovery(context.repository, context.coreVersion);
      return {
        ...NOTHING,
        pending: needingPort > 0,
        ...files === 0 ? {} : {
          deferred: "Native rule-language validation is deferred. Preview it with rerail migrate --dry-run --repository-files or rerail rules migrate --dry-run.",
          lines: [`Found ${count(files, ".rerail file", ".rerail files")} in the repository.`],
        },
        items: jsonRuleItems(context.repository),
      };
    }
    const ports = await planRuleSyntaxPorts(context.repository, context.coreVersion);
    const files = ports.flatMap(port => {
      if (port.outcome !== "rewrite") return [];
      const planned = plannedWrite(port.path, port.text, port.file);
      return planned === undefined ? [] : [planned];
    });
    const rewrite = ports.filter(port => port.outcome === "rewrite").length;
    const refuse = ports.filter(port => port.outcome === "refuse").length;
    const lines = [
      ...rewrite === 0 ? [] : [`${count(rewrite, ".rerail file is", ".rerail files are")} ported to Rerail ${context.coreVersion}'s rule language and marked with the engine they are written for.`],
      ...refuse === 0 ? [] : [`${count(refuse, ".rerail file stays", ".rerail files stay")} as written: each says why.`],
      ...rewrite === 0 && refuse === 0 && ports.length > 0 ? [`Every .rerail file of the repository is written for Rerail ${context.coreVersion}'s rule language.`] : [],
    ];
    const plan: StepPlan = { ...NOTHING, pending: files.length > 0, lines, files, items: [...ports.map(itemOf), ...jsonRuleItems(context.repository)] };
    PLANNED.set(plan, ports);
    return plan;
  },
  async apply(context, plan) {
    // Direct step callers may pass a discovery plan; never write from that unvalidated view.
    if (plan.deferred !== undefined) plan = await ruleSyntaxStep.plan({ ...context, repositoryPlanning: "validate" });
    const ports = PLANNED.get(plan) ?? (context.repository === undefined ? [] : await planRuleSyntaxPorts(context.repository, context.coreVersion));
    const written = ports.filter(port => port.outcome === "rewrite");
    for (const port of written) context.writer.write(port.path, port.text);
    return {
      lines: written.length === 0 ? [] : [`Ported ${count(written.length, ".rerail file", ".rerail files")}: commit them with the repository's other changes.`],
      items: plan.items,
    };
  },
};
