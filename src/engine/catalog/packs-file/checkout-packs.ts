/**
 * The packs a checkout's `.rerail/packs.json` keeps in the repository (`path`), in the catalog its
 * sessions run (docs/repository-packs.md, "A session on a developer's machine reads it"). Each is read from the
 * checkout's working tree, as `.rerail/rules/` is, at the next event after an edit, and attached at its `folders`, or
 * the whole checkout, without an attachment row. Only the checkout's top level's file is read: a `.rerail` folder
 * further down, or a `packs.json` inside a listed folder, counts only as a folder the top level's file lists.
 *
 * A published pack the file lists is not here: set-up installs it into the Rerail home and attaches it. A scan never
 * reads this: it reads the file from the tree its rules come from (`scan-packs.ts`), and `--pack` sets it aside.
 */
import { createHash } from "node:crypto";
import { join } from "node:path";
import type { RuleCatalog, SkippedRulePack } from "../repository-model.js";
import { activeCoreVersion } from "../rule-catalog.js";
import { entryBudget, listRulesFolderThrough, TooManyRuleEntriesError } from "../rule-documents.js";
import { compareRulePacks, type RulePack } from "../rule-packs.js";
import { describeKept } from "../rerail-rules/created-rerail-rule.js";
import { ruleFileReads, type RuleFileReads } from "../watch/rule-file-reads.js";
import { fileStamp, folderStamps, lruGet, lruSet, MAX_CACHED_CATALOGS, recordedFilesStamp, worktreeRuleCatalog, type RuleFile } from "../worktree-pack.js";
import {
  declaredPackCatalog,
  packAttachmentFolders,
  PACKS_FILE,
  readPacksFile,
  repositoryPackDirectory,
  type DeclaredPackDirectory,
  type RepositoryPack,
} from "./packs-file.js";

/** Each checkout's catalog as last built, with the installed catalog and the stamp of the files it was read from. */
const checkoutCatalogs = new Map<string, { readonly installed: RuleCatalog; readonly stamp: string; readonly catalog: RuleCatalog }>();

/**
 * Each checkout's session catalog as last built (`sessionRuleCatalog`), with the installed catalog and recorded rules
 * it was built from, and what the rule file reads had seen when its stamps last held (`seen`).
 */
const sessionCatalogs = new Map<string, { readonly installed: RuleCatalog; readonly recorded: string; readonly seen: number | undefined; readonly catalog: RuleCatalog }>();

/** `path`'s stamp, or `-` when nothing is there. A symbolic link is stamped, never followed. Read through `reads`. */
function pathStamp(path: string, reads: RuleFileReads = ruleFileReads()): string {
  try {
    return fileStamp(reads.lstat(path));
  } catch {
    return "-";
  }
}

/**
 * The stamp of what a pack in `directory` is read from: `pack.json`, `package.json`, the rule documents directly in it,
 * and everything in its `rules/` and `lib/`. Nothing else in the folder is walked, so a pack that is a folder of a
 * large tree costs no more than its rules. The folder and what is walked in it list at most a read's entries, past
 * which it throws {@link TooManyRuleEntriesError}. Read through the rule file reads (`ruleFileReads`).
 */
function packFolderStamp(directory: string): string {
  const budget = entryBudget();
  const reads = ruleFileReads();
  const entries = listRulesFolderThrough(reads, directory, budget);
  if (entries === undefined) return "-";
  const names = entries.map(entry => entry.name).filter(name => name.endsWith(".json") || name.endsWith(".rerail") || name === "rules" || name === "lib");
  return names.flatMap(name => name === "rules" || name === "lib"
    ? [`${name}\0${pathStamp(join(directory, name), reads)}`, ...folderStamps(join(directory, name), "", budget, reads).map(entry => `${name}/${entry}`)]
    : [`${name}\0${pathStamp(join(directory, name), reads)}`]).join("\n");
}

/** Each of `listed` with its folder's stamp; one whose folder holds more entries than a read lists is left out into `skipped`, with why. */
function stampedFolders(
  listed: ReadonlyArray<{ pack: RepositoryPack; directory: string }>,
  skipped: SkippedRulePack[],
): Array<{ pack: RepositoryPack; directory: string; stamp: string }> {
  return listed.flatMap(entry => {
    try {
      return [{ ...entry, stamp: packFolderStamp(entry.directory) }];
    } catch (error) {
      if (!(error instanceof TooManyRuleEntriesError)) throw error;
      skipped.push({ path: entry.directory, packageName: null, version: null, reason: `${PACKS_FILE} lists ${entry.pack.path}, which ${error.message}` });
      return [];
    }
  });
}

/** The repository packs `.rerail/packs.json` at `checkoutRoot` lists, each with its folder; or why the file was not read. */
function listedFolders(checkoutRoot: string): { listed: Array<{ pack: RepositoryPack; directory: string }>; skipped: SkippedRulePack[] } {
  const skipped: SkippedRulePack[] = [];
  const leaveOut = (path: string, reason: string): void => {
    skipped.push({ path, packageName: null, version: null, reason });
  };
  let declared;
  try {
    declared = readPacksFile(checkoutRoot) ?? [];
  } catch (error) {
    // Any failure to read the file, the file system's too, leaves its packs out: a session runs on without them.
    leaveOut(join(checkoutRoot, PACKS_FILE), error instanceof Error ? error.message : String(error));
    return { listed: [], skipped };
  }
  const listed = declared.flatMap(pack => {
    if (pack.kind !== "repository") return [];
    try {
      return [{ pack, directory: repositoryPackDirectory(checkoutRoot, pack) }];
    } catch (error) {
      leaveOut(join(checkoutRoot, ...pack.path.split("/")), error instanceof Error ? error.message : String(error));
      return [];
    }
  });
  return { listed, skipped };
}

/** Why `pack` cannot join `installed`: its id, or one of its rules' ids, is taken there. */
function takenIn(installed: RuleCatalog, pack: RulePack): string | undefined {
  const holder = installed.packs.get(pack.id);
  if (holder !== undefined) return `pack id ${pack.id} is taken by ${holder.packageName ?? holder.localSource?.path ?? holder.id}`;
  const rule = pack.rules.find(candidate => installed.documents.has(candidate.id));
  if (rule === undefined) return undefined;
  return `rule ${rule.id} is already in the pack ${installed.packOf.get(rule.id) ?? "of another rule"}`;
}

/**
 * `installed` with the packs of `declared` (read from `directories`) added, each attached at its folders
 * (`checkoutFolders`); one whose id or a rule's id `installed` already has is left out with why.
 */
function withListedPacks(installed: RuleCatalog, declared: RuleCatalog, directories: readonly DeclaredPackDirectory[]): RuleCatalog {
  const skipped: SkippedRulePack[] = [...declared.skipped];
  const added: RulePack[] = [];
  for (const { pack, checkoutPath } of directories) {
    const loaded = [...declared.packs.values()].find(candidate => candidate.localSource?.path === checkoutPath);
    if (loaded === undefined) continue;
    const taken = takenIn(installed, loaded);
    if (taken !== undefined) {
      skipped.push({ path: checkoutPath!, packageName: loaded.packageName, version: loaded.version, reason: taken });
      continue;
    }
    added.push({ ...loaded, checkoutFolders: packAttachmentFolders(pack) });
  }
  if (added.length === 0) return skipped.length === 0 ? installed : { ...installed, skipped: [...installed.skipped, ...skipped] };
  const ruleIds = added.flatMap(pack => pack.rules.map(rule => [rule.id, pack.id] as const));
  return {
    documents: new Map([...installed.documents, ...ruleIds.map(([id]) => [id, declared.documents.get(id)!] as const)]),
    packs: new Map([...installed.packs.values(), ...added].sort(compareRulePacks).map(pack => [pack.id, pack] as const)),
    packOf: new Map([...installed.packOf, ...ruleIds]),
    sources: new Map([...installed.sources, ...ruleIds.flatMap(([id]) => declared.sources.has(id) ? [[id, declared.sources.get(id)] as const] : [])]),
    digest: `sha256:${createHash("sha256").update(`${installed.digest}\0${declared.digest}\0${added.map(pack => `${pack.id}:${pack.checkoutFolders!.join(",")}`).join("\0")}`).digest("hex")}`,
    skipped: [...installed.skipped, ...skipped],
    notRun: new Map([...installed.notRun, ...[...declared.notRun].filter(([id]) => ruleIds.some(([rule]) => rule === id))]),
  };
}

/**
 * `installed` plus the packs the checkout at `checkoutRoot` keeps in the repository and lists in its
 * `.rerail/packs.json`: what its sessions run, beside
 * its own rules (`worktreeRuleCatalog`). A file that cannot be read, a listed folder that is not one, or a pack that
 * fails a check is in `skipped`, with why, and the others load. The same object is returned until `installed`, the
 * file or a listed pack's files change.
 */
export function listedPackCatalog(installed: RuleCatalog, checkoutRoot: string): RuleCatalog {
  const fileStampNow = pathStamp(join(checkoutRoot, PACKS_FILE));
  if (fileStampNow === "-") {
    checkoutCatalogs.delete(checkoutRoot);
    return installed;
  }
  const { listed, skipped } = listedFolders(checkoutRoot);
  const stamped = stampedFolders(listed, skipped);
  const stamp = [fileStampNow, ...stamped.map(({ directory, stamp: folder }) => `${directory}\0${folder}`)].join("\n");
  const cached = checkoutCatalogs.get(checkoutRoot);
  if (cached !== undefined && cached.installed === installed && cached.stamp === stamp) {
    checkoutCatalogs.delete(checkoutRoot);
    checkoutCatalogs.set(checkoutRoot, cached);
    return cached.catalog;
  }
  const directories: DeclaredPackDirectory[] = stamped.map(({ pack, directory }) => ({ pack, directory, checkoutPath: directory }));
  const declared = directories.length === 0 ? undefined : declaredPackCatalog(directories, { coreVersion: activeCoreVersion(), compile: true });
  const merged = declared === undefined ? installed : withListedPacks(installed, declared, directories);
  const catalog = skipped.length === 0 ? merged : { ...merged, skipped: [...merged.skipped, ...skipped] };
  checkoutCatalogs.delete(checkoutRoot);
  checkoutCatalogs.set(checkoutRoot, { installed, stamp, catalog });
  while (checkoutCatalogs.size > MAX_CACHED_CATALOGS) {
    const oldest = checkoutCatalogs.keys().next().value;
    if (oldest === undefined) break;
    checkoutCatalogs.delete(oldest);
  }
  return catalog;
}

/**
 * The catalog a session in the checkout at `checkoutRoot` runs on: `installed`, the packs its `.rerail/packs.json` keeps
 * in the repository (`listedPackCatalog`), and its own rules (`worktreeRuleCatalog`) with `recorded`, those its
 * repository's other checkouts hold (`recordedRuleFiles`). Both builders stamp what they read through the rule file
 * reads (`ruleFileReads`); once a build found every stamp unchanged (each builder gave back what it last built), the
 * catalog is given back unstamped while those reads see no change and `installed` and `recorded` stay the same.
 */
export function sessionRuleCatalog(installed: RuleCatalog, checkoutRoot: string, recorded: readonly RuleFile[]): RuleCatalog {
  const seen = ruleFileReads().seen;
  const recordedStamp = recordedFilesStamp(recorded);
  const kept = lruGet(sessionCatalogs, checkoutRoot);
  if (kept !== undefined && keptHolds(kept, installed, recordedStamp, seen)) return kept.catalog;
  const catalog = worktreeRuleCatalog(listedPackCatalog(installed, checkoutRoot), checkoutRoot, describeKept, recorded);
  lruSet(sessionCatalogs, checkoutRoot, { installed, recorded: recordedStamp, seen: catalog === kept?.catalog ? seen : undefined, catalog });
  return catalog;
}

/** Whether `kept` was built from `installed` and `recorded` and the rule file reads saw no change since (`seen`). */
function keptHolds(
  kept: { readonly installed: RuleCatalog; readonly recorded: string; readonly seen: number | undefined }, installed: RuleCatalog, recorded: string, seen: number,
): boolean {
  return kept.installed === installed && kept.recorded === recorded && kept.seen === seen;
}
