/**
 * `rerail migrate`'s repository-packs step: the packs a repository keeps in its own folders (`path` packs of its
 * configuration). Such a pack's `package.json` range is read as semver reads it (`repositoryPackCoreProblem`), so a
 * range a team wrote for 0.2.x (`>=0.2.1`) runs on this Rerail unchanged and needs nothing. Only a range that leaves
 * this Rerail out from above (`^0.2.1`, `<0.3.0`) is rewritten, widened so it admits this Rerail and keeps every release
 * it admitted (`widenedRepositoryPackRange`), so teammates still on those releases keep the pack. A range that needs
 * a newer Rerail is left as it is and reported: `rerail update` fixes that, never a rewrite. `pack.json` is never
 * written: a release before 0.3.0 reads it with a strict schema, so a key added for this one would refuse the pack there.
 */
import { join } from "node:path";
import { RERAIL_PACKAGE_NAME } from "../../../engine/package-root.js";
import { treeConfiguration } from "../../../engine/catalog/repository-rules/tree-configuration.js";
import { repositoryPackCoreProblem, widenedRepositoryPackRange } from "../../../engine/catalog/rule-catalog.js";
import { plannedWrite, readTextIfFile, type MigrationItem, type PlannedFile, type StepPlan, type UpgradeContext, type UpgradeStep } from "../upgrade-migration.js";

/** What the step makes of one repository pack: its item, and the `package.json` it writes, if any. */
interface PackPlan {
  readonly item: MigrationItem;
  readonly write?: { readonly path: string; readonly text: string; readonly file: PlannedFile };
}

/** `text`, a `package.json`, with `range` as its core range: indented as it was, ending as it did. */
function withRange(text: string, parsed: Record<string, unknown>, range: string): string {
  const peers = parsed.peerDependencies as Record<string, unknown>;
  const indent = /^([ \t]+)"/mu.exec(text)?.[1] ?? "  ";
  const rewritten = JSON.stringify({ ...parsed, peerDependencies: { ...peers, [RERAIL_PACKAGE_NAME]: range } }, null, indent);
  return text.endsWith("\n") ? `${rewritten}\n` : rewritten;
}

/** The plan for the repository pack at `path` (relative to the top level `root`) on core `coreVersion`. */
function packPlan(root: string, path: string, coreVersion: string): PackPlan {
  const manifest = `${path}/package.json`;
  const at = join(root, ...manifest.split("/"));
  const text = readTextIfFile(at);
  const keep = (reason: string): PackPlan => ({ item: { kind: "pack", id: path, outcome: "keep", from: manifest, reason } });
  if (text === undefined) return keep("it has no package.json, so it has no core range to migrate");
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch (error) {
    return { item: { kind: "pack", id: path, outcome: "refuse", from: manifest, reason: `${manifest} is not valid JSON: ${error instanceof Error ? error.message : String(error)}`, fix: `Fix ${manifest} by hand.` } };
  }
  const peers = typeof parsed === "object" && parsed !== null && "peerDependencies" in parsed ? parsed.peerDependencies : undefined;
  const range = typeof peers === "object" && peers !== null ? (peers as Record<string, unknown>)[RERAIL_PACKAGE_NAME] : undefined;
  if (typeof range !== "string") {
    // Every release refuses such a package.json, 0.2.x's too: which releases the rules were written for is the team's to say.
    const why = range === undefined ? `${manifest} names no range of Rerail versions` : `${manifest} names Rerail ${JSON.stringify(range)}, which is no version range`;
    return { item: { kind: "pack", id: path, outcome: "refuse", from: manifest, reason: `${why}, so no release loads the pack`, fix: `Write "peerDependencies": { "${RERAIL_PACKAGE_NAME}": ">=<the oldest Rerail its rules run on>" } in ${manifest}.` } };
  }
  const problem = repositoryPackCoreProblem(range, coreVersion);
  if (problem === undefined) return keep(`its range ${range} admits Rerail ${coreVersion}: it runs as it is, on this Rerail and on every release the range admits`);
  const widened = widenedRepositoryPackRange(range, coreVersion);
  if (widened === undefined) return { item: { kind: "pack", id: path, outcome: "refuse", from: manifest, reason: problem, fix: "Run `rerail update`: this Rerail is older than the pack needs." } };
  const rewritten = withRange(text, parsed as Record<string, unknown>, widened);
  const file = plannedWrite(at, rewritten, manifest);
  const item: MigrationItem = { kind: "pack", id: path, outcome: "rewrite", from: range, to: widened, reason: `its range ${range} leaves out Rerail ${coreVersion}; ${widened} admits it and every release ${range} admits` };
  return file === undefined ? { item } : { item, write: { path: at, text: rewritten, file } };
}

/** Each `path` pack the repository's configuration lists, in its order, once. */
function repositoryPackPlans(context: Pick<UpgradeContext, "repository" | "coreVersion">): PackPlan[] {
  const root = context.repository;
  if (root === undefined) return [];
  // `anyCore`: a `core` that leaves this Rerail out is the configuration step's; the packs are listed whatever it says.
  const configuration = treeConfiguration(root, undefined, context.coreVersion, { anyCore: true });
  const paths = [...new Set((configuration.packs?.packs ?? []).flatMap(pack => pack.kind === "repository" ? [pack.path] : []))];
  return paths.map(path => packPlan(root, path, context.coreVersion));
}

/** The step's plan from `plans`: pending when a `package.json` is rewritten. */
function stepPlan(plans: readonly PackPlan[]): StepPlan {
  const files = plans.flatMap(plan => plan.write === undefined ? [] : [plan.write.file]);
  const lines = plans.flatMap(({ item }) => item.outcome === "rewrite" ? [`${item.id}/package.json: core range ${item.from} → ${item.to}`]
    : item.outcome === "refuse" ? [`${item.id}: ${item.reason}. ${item.fix ?? ""}`.trim()] : []);
  return { pending: files.length > 0, lines, files, database: false, items: plans.map(plan => plan.item), questions: [] };
}

export const repositoryPacksStep: UpgradeStep = {
  id: "repository-packs",
  title: "Rule packs kept in the repository",
  scope: "repository",
  detect(context) {
    const plans = repositoryPackPlans(context);
    const rewrites = plans.filter(plan => plan.write !== undefined).length;
    const refused = plans.filter(plan => plan.item.outcome === "refuse").length;
    if (rewrites === 0 && refused === 0) return undefined;
    const parts = [
      ...(rewrites === 0 ? [] : [`${rewrites === 1 ? "1 repository pack's core range leaves" : `${rewrites} repository packs' core ranges leave`} this Rerail out`]),
      ...(refused === 0 ? [] : [`${refused === 1 ? "1 repository pack needs" : `${refused} repository packs need`} attention`]),
    ];
    return parts.join("; ");
  },
  async plan(context) {
    return stepPlan(repositoryPackPlans(context));
  },
  async apply(context) {
    const plans = repositoryPackPlans(context);
    for (const plan of plans) if (plan.write !== undefined) context.writer.write(plan.write.path, plan.write.text);
    return { lines: stepPlan(plans).lines, items: plans.map(plan => plan.item) };
  },
};
