/**
 * The no-loss check of `rerail migrate`'s property tests: what a run from one snapshot of a repository, a home and its
 * database rows to the next lost without reporting it. `losses.test.ts` beside it shows it rejects lying reports.
 */
import { isDeepStrictEqual } from "node:util";
import { ruleIdOfText, type MigrationDocument } from "../../../src/engine/index.js";
import type { HomeWorld } from "./homes.js";
import type { Tree, TreeEntry } from "./trees.js";
import type { RepositoryWorld } from "./worlds.js";

/** A repository, a home and the database's rows at one moment, as `snapshot` reads them. */
export interface Snapshot {
  readonly tree: Tree;
  readonly home: Tree;
  readonly rows: Record<string, string[]>;
}

/** A report's item, with whether its step was applied. */
export type ReportedItem = MigrationDocument["steps"][number]["items"][number] & { applied: boolean };

/** A file of a tree `readTree` read, as UTF-8 text. */
export function textOf(entry: TreeEntry | undefined): string | undefined {
  return typeof entry === "string" ? Buffer.from(entry, "latin1").toString("utf8") : undefined;
}

/** The rule ids the rule files of `tree` name (`.rerail` and `.json` under a `.rerail` folder's `rules/`), by file. */
function ruleIdsIn(tree: Tree): Map<string, string> {
  const ids = new Map<string, string>();
  for (const [path, entry] of Object.entries(tree)) {
    if (!/(^|\/)rules\/[^/]+\.(rerail|json)$/u.test(path)) continue;
    const text = textOf(entry);
    if (text === undefined) continue;
    try {
      const id = ruleIdOfText(path, text);
      if (typeof id === "string") ids.set(path, id);
    } catch {
      // A broken file names no id; it is the same file before and after, which the tree comparison checks.
    }
  }
  return ids;
}

/** The pack entries a tree's configuration lists, by `id` or `path`, from either file. */
function packEntriesIn(tree: Tree): Set<string> {
  const listed = new Set<string>();
  for (const file of [".rerail/packs.json", ".rerail/rerail.json"]) {
    try {
      const parsed = JSON.parse((textOf(tree[file]) ?? "null").replace(/^\uFEFF/u, "")) as { packs?: { id?: string; path?: string }[] } | null;
      for (const entry of parsed?.packs ?? []) listed.add(entry.id ?? entry.path ?? "");
    } catch {
      // Broken: the file itself must then be kept, which the tree comparison checks.
    }
  }
  return listed;
}

/** Why the run from `before` to `after` lost something, one line each. */
export function losses(
  state: { root: string; home: string; world: Pick<RepositoryWorld, "ruleIds">; homeWorld: Pick<HomeWorld, "libraryRuleIds"> },
  before: Snapshot,
  after: Snapshot,
  items: readonly ReportedItem[],
): string[] {
  const found: string[] = [];
  const reported = new Set(items.filter(item => item.outcome === "refuse" && (item.reason ?? "").trim() !== "").map(item => `${item.kind}:${item.id}`));
  for (const item of items) if (item.outcome === "refuse" && (item.reason ?? "").trim() === "") found.push(`${item.kind} ${item.id} refused without a reason`);
  // Files: only `.rerail` folders change.
  for (const path of new Set([...Object.keys(before.tree), ...Object.keys(after.tree)])) {
    if (!isDeepStrictEqual(before.tree[path], after.tree[path]) && !/(^|\/)\.rerail(\/|$)/u.test(path)) found.push(`changed a file outside .rerail: ${path}`);
  }
  // Rule ids: each one in a file before is in a file after, or reported.
  const repositoryIds = ruleIdsIn(after.tree);
  const homeIds = ruleIdsIn(after.home);
  const homeRuleIds = new Set(homeIds.values());
  const idsAfter = new Set(repositoryIds.values());
  for (const id of homeRuleIds) idsAfter.add(id);
  const rulesAfter = new Set(after.rows.library_rules!.map(row => (JSON.parse(row) as unknown[])[0]));
  for (const id of new Set([...ruleIdsIn(before.tree).values(), ...ruleIdsIn(before.home).values()])) {
    if (!idsAfter.has(id) && !rulesAfter.has(id) && !reported.has(`rule:${id}`)) found.push(`rule ${id} was in a file and is in none, unreported`);
  }
  for (const item of items) {
    if (!item.applied || item.kind !== "rule" || item.outcome === "refuse" || item.to === undefined) continue;
    const repositoryPath = item.to.startsWith(`${state.root}/`) ? item.to.slice(state.root.length + 1) : item.to;
    const homePath = item.to.startsWith(`${state.home}/`) ? item.to.slice(state.home.length + 1) : item.to;
    const destinationId = repositoryIds.get(repositoryPath) ?? homeIds.get(homePath);
    // "home" names the personal catalog, including its preserved database rows; explicit paths still name one file.
    const destinationHasId = item.to === "database" ? rulesAfter.has(item.id)
      : item.to === "home" ? rulesAfter.has(item.id) || homeRuleIds.has(item.id)
        : destinationId === item.id;
    if (!destinationHasId) found.push(`rule ${item.id} reported ${item.outcome} to ${item.to}, but that destination does not hold its id`);
  }
  // Pack entries: each one listed before is listed after, or reported (the configuration file refused).
  const packsAfter = packEntriesIn(after.tree);
  for (const id of packEntriesIn(before.tree)) {
    const owningFileRefused = [".rerail/packs.json", ".rerail/rerail.json"].some(file =>
      packEntriesIn({ [file]: before.tree[file]! }).has(id) && reported.has(`file:${file}`));
    if (!packsAfter.has(id) && !reported.has(`pack:${id}`) && !owningFileRefused) found.push(`pack ${id} was listed and is not, unreported`);
  }
  // Database rows: settings, attachments and custom rules keep every row, or the row's rule is reported.
  for (const table of ["rule_settings", "rule_attachments", "repositories", "checkouts"] as const) {
    const kept = new Set(after.rows[table]);
    for (const row of before.rows[table]!) if (!kept.has(row)) found.push(`${table} lost ${row}`);
  }
  for (const id of state.homeWorld.libraryRuleIds) if (!rulesAfter.has(id) && !idsAfter.has(id) && !reported.has(`rule:${id}`)) found.push(`custom rule ${id} is in no row and no file, unreported`);
  // Ids kept: every rule file the run added names an id the state held.
  const known = new Set([...state.world.ruleIds, ...state.homeWorld.libraryRuleIds, ...ruleIdsIn(before.tree).values(), ...ruleIdsIn(before.home).values()]);
  for (const [beforeFiles, afterFiles] of [[ruleIdsIn(before.tree), repositoryIds], [ruleIdsIn(before.home), homeIds]] as const) {
    for (const [path, id] of afterFiles) if (!beforeFiles.has(path) && !known.has(id)) found.push(`${path} names ${id}, which the state did not hold`);
  }
  return found;
}

/** Replaces raw, POSIX-slash, and JSON-escaped occurrences of `state.root` and `state.home` (for Windows `\\` paths). */
export function redactPaths(text: string, state: { readonly root: string; readonly home: string }): string {
  const pairs: readonly [string, string][] = [
    [JSON.stringify(state.root).slice(1, -1), "<root>"],
    [JSON.stringify(state.home).slice(1, -1), "<home>"],
    [state.root.replaceAll("\\", "/"), "<root>"],
    [state.home.replaceAll("\\", "/"), "<home>"],
    [state.root, "<root>"],
    [state.home, "<home>"],
  ];
  let out = text;
  for (const [needle, token] of pairs) out = out.replaceAll(needle, token);
  return out;
}

/** A report with what differs between two runs elsewhere taken out: the folders, and the backup's name. */
export function comparable(document: MigrationDocument, state: { readonly root: string; readonly home: string }): string {
  return JSON.stringify(
    { ...document, home: "<home>", repository: "<root>", backup: document.backup === null ? null : "<backup>" },
    (_key, value) => (typeof value === "string" ? redactPaths(value, state) : value),
  );
}
