/**
 * What `rerail migrate`'s repository-packs step makes of the packs a repository keeps in its own folders (`path` packs
 * of its configuration), read from their files alone, so a detector answers without compiling a rule (Decision 0809
 * §1, §5). Such a pack's `package.json` range is read as semver reads it (`repositoryPackCoreProblem`), so a range a
 * team wrote for 0.2 (`>=0.2.1`) runs on this Rerail unchanged and needs nothing. Only a range that leaves this Rerail
 * out other than by needing a newer one (`^0.2.1`, `<0.3.0`, no range at all) is rewritten, widened so it admits this
 * Rerail and keeps every release it admitted (`widenedRepositoryPackRange`), so teammates still on those releases
 * keep the pack. A range that needs a newer Rerail is left as it is and reported: `rerail update` fixes that, never a
 * rewrite. `pack.json` is never written: a release before 0.3.0 reads it with a strict schema, so a key added for this
 * one would refuse the pack there.
 */
import { join } from "node:path";
import { treeConfiguration } from "../catalog/repository-rules/tree-configuration.js";
import { repositoryPackCoreProblem, widenedRepositoryPackRange } from "../catalog/rule-catalog.js";
import { RERAIL_PACKAGE_NAME } from "../package-root.js";
import { plannedWrite, readTextIfFile, type MigrationItem, type PlannedFile } from "./upgrade-migration.js";

/** What the step makes of one repository pack: its item, and the `package.json` it writes, if any. */
export interface RepositoryPackPlan {
  readonly item: MigrationItem;
  readonly write?: { readonly path: string; readonly text: string; readonly file: PlannedFile };
}

/** `text`, a `package.json` parsed as `parsed`, with `range` as its core range: indented as it was, ending as it did. */
function withRange(text: string, parsed: Record<string, unknown>, range: string): string {
  const peers = parsed.peerDependencies as Record<string, unknown>;
  const indent = /^([ \t]+)"/mu.exec(text)?.[1] ?? "  ";
  const rewritten = JSON.stringify({ ...parsed, peerDependencies: { ...peers, [RERAIL_PACKAGE_NAME]: range } }, null, indent);
  return text.endsWith("\n") ? `${rewritten}\n` : rewritten;
}

/** The plan for the repository pack at `path` (relative to the top level `root`) on core `coreVersion`. */
function packPlan(root: string, path: string, coreVersion: string): RepositoryPackPlan {
  const manifest = `${path}/package.json`;
  const at = join(root, ...manifest.split("/"));
  const text = readTextIfFile(at);
  const item = (outcome: MigrationItem["outcome"], fields: Partial<MigrationItem>): MigrationItem => ({ kind: "pack", id: path, outcome, from: manifest, ...fields });
  if (text === undefined) return { item: item("keep", { reason: "it has no package.json, so it has no core range to migrate" }) };
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch (error) {
    return { item: item("refuse", { reason: `${manifest} is not valid JSON: ${error instanceof Error ? error.message : String(error)}`, fix: `Fix ${manifest} by hand.` }) };
  }
  const peers = typeof parsed === "object" && parsed !== null && "peerDependencies" in parsed ? parsed.peerDependencies : undefined;
  const range = typeof peers === "object" && peers !== null ? (peers as Record<string, unknown>)[RERAIL_PACKAGE_NAME] : undefined;
  if (typeof range !== "string") {
    // Every release refuses such a package.json, 0.2's too: which releases its rules were written for is the team's to say.
    const why = range === undefined ? `${manifest} names no range of Rerail versions` : `${manifest} names Rerail ${JSON.stringify(range)}, which is no version range`;
    return { item: item("refuse", { reason: `${why}, so no release loads the pack`, fix: `Write "peerDependencies": { "${RERAIL_PACKAGE_NAME}": ">=<the oldest Rerail its rules run on>" } in ${manifest}.` }) };
  }
  const problem = repositoryPackCoreProblem(range, coreVersion);
  if (problem === undefined) return { item: item("keep", { reason: `its range ${range} admits Rerail ${coreVersion}: it runs as it is, here and on every release the range admits` }) };
  const widened = widenedRepositoryPackRange(range, coreVersion);
  if (widened === undefined) return { item: item("refuse", { reason: problem, fix: "Run `rerail update`: this Rerail is older than the pack needs." }) };
  const rewritten = withRange(text, parsed as Record<string, unknown>, widened);
  const rewrite = item("rewrite", { from: range, to: widened, reason: `its range ${range} leaves out Rerail ${coreVersion}; ${widened} admits it and every release ${range} admits` });
  const file = plannedWrite(at, rewritten, manifest);
  return file === undefined ? { item: rewrite } : { item: rewrite, write: { path: at, text: rewritten, file } };
}

/**
 * Each `path` pack the configuration of the working tree at `root` lists (its own file's and every referenced
 * folder's), once, in its order, with what the step makes of it on core `coreVersion`.
 */
export function repositoryPackPlans(root: string, coreVersion: string): RepositoryPackPlan[] {
  // `anyCore`: a `core` that leaves this Rerail out is the configuration step's to say; the packs are listed whatever it says.
  const configuration = treeConfiguration(root, undefined, coreVersion, { anyCore: true });
  const paths = [...new Set((configuration.packs?.packs ?? []).flatMap(pack => pack.kind === "repository" ? [pack.path] : []))];
  return paths.map(path => packPlan(root, path, coreVersion));
}

/** What `rerail update` and `rerail status` say of `plans`, in one line; undefined when no pack needs anything. */
export function repositoryPacksSummary(plans: readonly RepositoryPackPlan[]): string | undefined {
  const rewrites = plans.filter(plan => plan.write !== undefined).length;
  const refused = plans.filter(plan => plan.item.outcome === "refuse").length;
  const parts = [
    ...(rewrites === 0 ? [] : [`${rewrites === 1 ? "1 pack in the repository names a core range that leaves" : `${rewrites} packs in the repository name core ranges that leave`} this Rerail out`]),
    ...(refused === 0 ? [] : [`${refused === 1 ? "1 pack in the repository needs" : `${refused} packs in the repository need`} a fix by hand or a newer Rerail`]),
  ];
  return parts.length === 0 ? undefined : parts.join("; ");
}
