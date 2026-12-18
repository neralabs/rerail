/**
 * The packs a checkout's configuration (`.rerail/rerail.json`, or the earlier `.rerail/packs.json`, read by
 * `treeConfiguration`) keeps in the repository (`path`), in the catalog its sessions run (docs/repository-packs.md, "A
 * session on a developer's machine reads it"). Each is read from the checkout's working tree, as `.rerail/rules/` is,
 * at the next event after an edit to either file or to the pack, and attached at its `folders`, or the whole checkout,
 * without an attachment row. Only the checkout's top level's files are read: a `.rerail` folder further down, or a
 * `packs.json` inside a listed folder, counts only as a folder the top level's file lists.
 *
 * A published pack the file lists is not added here: set-up installs it into the Rerail home and attaches it. One a
 * referenced folder lists that cannot run beside what the top level holds is taken out of the checkout's catalog, as a
 * scan refuses it. A scan never reads this: it reads the file from the tree its rules come from (`scan-packs.ts`), and
 * `--pack` sets it aside.
 */
import { createHash } from "node:crypto";
import { join } from "node:path";
import { checkoutRecords } from "../checkouts/checkout-removal.js";
import type { RuleCatalog, SkippedRulePack } from "../repository-model.js";
import { activeCoreVersion } from "../rule-catalog.js";
import { REPOSITORY_MANIFEST_FILE, repositoryManifestStamp } from "../repository-rules/repository-manifest.js";
import { identifiedFromFiles, labelOf, packConflicts, referencedRulesStamp, topLevelRuleIds, treeConfiguration, type DeclaredPacks, type IdentifiedPack, type TreeConfiguration } from "../repository-rules/tree-configuration.js";
import { entryBudget, listRulesFolderThrough, TooManyRuleEntriesError } from "../rule-documents.js";
import { compareRulePacks, type RulePack } from "../rule-packs.js";
import { describeKept } from "../rerail-rules/created-rerail-rule.js";
import { ruleFileReads, type RuleFileReads } from "../watch/rule-file-reads.js";
import { fileStamp, folderStamps, lruGet, lruSet, MAX_CACHED_CATALOGS, recordedFilesStamp, worktreeRuleCatalog, worktreeRulesDirectory, type RuleFile } from "../worktree-pack.js";
import {
  declaredPackCatalog,
  packAttachmentFolders,
  PACKS_FILE,
  repositoryPackDirectory,
  type DeclaredPack,
  type DeclaredPackDirectory,
  type PublishedPack,
  type RepositoryPack,
} from "./packs-file.js";

/**
 * Each checkout's catalog as last built, with the installed catalog, the stamps of its two configuration files and
 * the configuration read at them, and the stamp of everything it was read from (`""` while the manifest gates it).
 */
interface CachedCheckoutCatalog {
  readonly installed: RuleCatalog;
  readonly fileStamp: string;
  readonly coreVersion: string;
  readonly manifestStamp: string;
  readonly configuration: TreeConfiguration;
  /** The stamps of what the configuration's referenced folders were read from (`watched`), in its order. */
  readonly watchedStamp: string;
  readonly stamp: string;
  readonly catalog: RuleCatalog;
}

const checkoutCatalogs = new Map<string, CachedCheckoutCatalog>();
checkoutRecords(checkoutCatalogs);

/**
 * What a session catalog is built from: the installed catalog, the recorded rules' stamp, the core version asked for,
 * and what the rule file reads had seen (`seen`; undefined when the next build must stamp again).
 */
interface SessionInputs {
  readonly installed: RuleCatalog;
  readonly recorded: string;
  readonly coreVersion: string | undefined;
  readonly seen: number | undefined;
}

/** Each checkout's session catalog as last built (`sessionRuleCatalog`), with what it was built from. */
const sessionCatalogs = new Map<string, SessionInputs & { readonly catalog: RuleCatalog }>();
checkoutRecords(sessionCatalogs);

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

/**
 * The stamp of the checkout's own `.rerail/rules/`, which a referenced folder's packs are checked against
 * (`packConflicts`); one stamp, whatever is in it, for a folder past the entries a read lists.
 */
function ownRulesStamp(checkoutRoot: string): string {
  try {
    return folderStamps(worktreeRulesDirectory(checkoutRoot)).join("\n");
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) return "\0too many entries";
    throw error;
  }
}

/**
 * Each of `listed` with its folder's stamp; one whose folder holds more entries than a read lists is left out into
 * `skipped`, with why. `labelOf` names the file that lists each.
 */
function stampedFolders(
  listed: ReadonlyArray<{ pack: RepositoryPack; directory: string }>,
  skipped: SkippedRulePack[],
  labelOf: (pack: RepositoryPack) => string,
): Array<{ pack: RepositoryPack; directory: string; stamp: string }> {
  return listed.flatMap(entry => {
    try {
      return [{ ...entry, stamp: packFolderStamp(entry.directory) }];
    } catch (error) {
      if (!(error instanceof TooManyRuleEntriesError)) throw error;
      skipped.push({ path: entry.directory, packageName: null, version: null, reason: `${labelOf(entry.pack)} lists ${entry.pack.path}, which ${error.message}` });
      return [];
    }
  });
}

/**
 * The repository packs `configuration` lists, each with its folder, or why the pack list was not read.
 * A session skips a missing or refused folder until the watch reports a change to an entry it checked.
 */
function listedFolders(checkoutRoot: string, configuration: TreeConfiguration): { listed: Array<{ pack: RepositoryPack; directory: string }>; skipped: SkippedRulePack[] } {
  const skipped: SkippedRulePack[] = [];
  const leaveOut = (path: string, reason: string): void => {
    skipped.push({ path, packageName: null, version: null, reason });
  };
  if (configuration.problem !== undefined) {
    leaveOut(join(checkoutRoot, configuration.problem.file), configuration.problem.message);
    return { listed: [], skipped };
  }
  const declared = configuration.packs;
  if (declared === undefined) return { listed: [], skipped };
  const reads = ruleFileReads();
  const listed = declared.packs.flatMap(pack => {
    if (pack.kind !== "repository") return [];
    try {
      return [{ pack, directory: repositoryPackDirectory(checkoutRoot, pack, labelOf(declared, pack), reads) }];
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
    added.push({ ...loaded, checkoutFolders: packAttachmentFolders(pack), ...(pack.kind === "repository" ? { listedPath: pack.path } : {}) });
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

/** The pack of `installed` that is the published pack `pack`, installed from npm; undefined when it is not installed. */
function installedPublished(installed: RuleCatalog, pack: PublishedPack): RulePack | undefined {
  return [...installed.packs.values()].find(candidate => candidate.packageName === pack.packageName && candidate.localSource === undefined);
}

/**
 * The packs `declared` lists, in its order, each with the pack id and rule ids it brings in: a repository pack of
 * `directories` from its files, as a scan identifies it (`identifiedFromFiles`); a published pack as `installed` holds
 * it, since set-up installs it into the Rerail home. One not installed brings in nothing here.
 */
function sessionIdentified(declared: DeclaredPacks, directories: readonly DeclaredPackDirectory[], installed: RuleCatalog): IdentifiedPack[] {
  const fromFiles = new Map(identifiedFromFiles(declared, directories).map(entry => [entry.pack, entry] as const));
  return declared.packs.flatMap(pack => {
    if (pack.kind === "repository") return fromFiles.has(pack) ? [fromFiles.get(pack)!] : [];
    const found = installedPublished(installed, pack);
    return found === undefined ? [] : [{ pack, identity: { id: found.id, ruleIds: found.rules.map(rule => rule.id) } }];
  });
}

/** `catalog` without the packs `ids` names, and their rules. */
function withoutPacks(catalog: RuleCatalog, ids: ReadonlySet<string>): RuleCatalog {
  if (ids.size === 0) return catalog;
  const keptRule = (ruleId: string): boolean => !ids.has(catalog.packOf.get(ruleId) ?? "");
  return {
    ...catalog,
    documents: new Map([...catalog.documents].filter(([ruleId]) => keptRule(ruleId))),
    packs: new Map([...catalog.packs].filter(([id]) => !ids.has(id))),
    packOf: new Map([...catalog.packOf].filter(([, packId]) => !ids.has(packId))),
    sources: new Map([...catalog.sources].filter(([ruleId]) => keptRule(ruleId))),
    notRun: new Map([...catalog.notRun].filter(([ruleId]) => keptRule(ruleId))),
    digest: `sha256:${createHash("sha256").update(`${catalog.digest}\0without\0${[...ids].sort().join("\0")}`).digest("hex")}`,
  };
}

/** Keeps `entry` as `checkoutRoot`'s catalog, the most recently used, within {@link MAX_CACHED_CATALOGS}; returns its catalog. */
function remember(checkoutRoot: string, entry: CachedCheckoutCatalog): RuleCatalog {
  checkoutCatalogs.delete(checkoutRoot);
  checkoutCatalogs.set(checkoutRoot, entry);
  while (checkoutCatalogs.size > MAX_CACHED_CATALOGS) {
    const oldest = checkoutCatalogs.keys().next().value;
    if (oldest === undefined) break;
    checkoutCatalogs.delete(oldest);
  }
  return entry.catalog;
}

/**
 * `installed` plus the packs the checkout at `checkoutRoot` keeps in the repository and lists in its configuration
 * (`treeConfiguration`): what its sessions run, beside its own rules (`worktreeRuleCatalog`). A manifest that is
 * refused leaves every listed pack out, with why (0797 §2's gate). A pack list that cannot be read, a listed folder
 * that is not one, a pack that fails a check, or one that cannot run beside what the top level holds (`packConflicts`:
 * the checkout's own rules keep a rule id a referenced folder's pack also has; a published pack, installed in the
 * Rerail home, then leaves this catalog) is in `skipped`, with why, and the others load. The same object is returned
 * until `installed`, either file, a listed pack's files or, with referenced folders, the checkout's own rules change.
 */
export function listedPackCatalog(installed: RuleCatalog, checkoutRoot: string, coreVersion?: string): RuleCatalog {
  const fileStampNow = pathStamp(join(checkoutRoot, PACKS_FILE));
  const manifestStamp = repositoryManifestStamp(checkoutRoot);
  if (fileStampNow === "-" && manifestStamp === "-") {
    checkoutCatalogs.delete(checkoutRoot);
    return installed;
  }
  // Avoid reading `$RERAIL_HOME/current/package.json` via `activeCoreVersion()` on cache hits when no manifest exists.
  const cacheCore = manifestStamp === "-" ? (coreVersion ?? "") : (coreVersion ?? activeCoreVersion());
  const cached = checkoutCatalogs.get(checkoutRoot);
  // An edit to either file, or to a folder's own file it references, is seen at the next read: the configuration is
  // read again whenever a stamp changes.
  const watchedStampOf = (configuration: TreeConfiguration, recheck = false): string => configuration.watched.map(input =>
    typeof input === "string" ? pathStamp(join(checkoutRoot, ...input.split("/"))) : referencedRulesStamp(checkoutRoot, input, recheck),
  ).join("\n");
  const filesUnchanged = cached !== undefined && cached.fileStamp === fileStampNow && cached.manifestStamp === manifestStamp && cached.coreVersion === cacheCore
    && cached.watchedStamp === watchedStampOf(cached.configuration, true);
  const configuration = filesUnchanged ? cached.configuration : treeConfiguration(checkoutRoot, undefined, cacheCore === "" ? coreVersion : cacheCore);
  const watchedStamp = filesUnchanged ? cached.watchedStamp : watchedStampOf(configuration);
  const keep = { installed, fileStamp: fileStampNow, coreVersion: cacheCore, manifestStamp, configuration, watchedStamp };
  if (configuration.problem?.kind === "manifest") {
    if (filesUnchanged && cached.installed === installed) return remember(checkoutRoot, cached);
    const path = join(checkoutRoot, REPOSITORY_MANIFEST_FILE);
    const reason = configuration.problem.message;
    const alreadyReported = installed.skipped.some(entry => entry.path === path && entry.reason === reason);
    const catalog = alreadyReported ? installed : { ...installed, skipped: [...installed.skipped, { path, packageName: null, version: null, reason }] };
    return remember(checkoutRoot, { ...keep, stamp: "", catalog });
  }
  const { listed, skipped } = listedFolders(checkoutRoot, configuration);
  const declaredPacks = configuration.packs;
  const label = (pack: DeclaredPack): string => declaredPacks === undefined ? PACKS_FILE : labelOf(declaredPacks, pack);
  const stamped = stampedFolders(listed, skipped, label);
  const references = declaredPacks !== undefined && declaredPacks.fileOf.size > 0;
  const ownStamp = references ? ownRulesStamp(checkoutRoot) : "";
  const stamp = [fileStampNow, cacheCore, manifestStamp, watchedStamp, ownStamp, ...stamped.map(({ directory, stamp: folder }) => `${directory}\0${folder}`)].join("\n");
  if (cached !== undefined && cached.installed === installed && cached.stamp === stamp) return remember(checkoutRoot, cached);
  const candidates: DeclaredPackDirectory[] = stamped.map(({ pack, directory }) => ({ pack, directory, checkoutPath: directory }));
  // The top level wins, as in a scan: a pack that cannot run beside its rules or its packs is left out, and they run.
  // A published pack a referenced folder lists is the one installed in the Rerail home, so that one leaves this
  // checkout's catalog.
  const conflicts = declaredPacks === undefined
    ? []
    : packConflicts(declaredPacks, sessionIdentified(declaredPacks, candidates, installed), references ? topLevelRuleIds(checkoutRoot) : new Map());
  const refusedPublished = new Set<string>();
  for (const { pack, problem } of conflicts) {
    if (pack.kind !== "published") continue;
    const found = installedPublished(installed, pack)!;
    refusedPublished.add(found.id);
    skipped.push({ path: join(checkoutRoot, ...problem.file.split("/")), packageName: found.packageName, version: found.version, reason: problem.message });
  }
  const directories = candidates.filter(entry => {
    const conflict = conflicts.find(found => found.pack === entry.pack);
    if (conflict !== undefined) skipped.push({ path: entry.directory, packageName: null, version: null, reason: conflict.problem.message });
    return conflict === undefined;
  });
  const runnable = withoutPacks(installed, refusedPublished);
  const declared = directories.length === 0
    ? undefined
    : declaredPackCatalog(directories, label, { coreVersion: coreVersion ?? (cacheCore !== "" ? cacheCore : activeCoreVersion()), compile: true });
  const merged = declared === undefined ? runnable : withListedPacks(runnable, declared, directories);
  const catalog = skipped.length === 0 ? merged : { ...merged, skipped: [...merged.skipped, ...skipped] };
  return remember(checkoutRoot, { ...keep, stamp, catalog });
}

/**
 * The catalog a session in the checkout at `checkoutRoot` runs on: `installed`, the packs its configuration keeps
 * in the repository (`listedPackCatalog`), and its own rules (`worktreeRuleCatalog`) with `recorded`, those its
 * repository's other checkouts hold (`recordedRuleFiles`). Both builders stamp what they read through the rule file
 * reads (`ruleFileReads`); once a build found every stamp unchanged (each builder gave back what it last built), the
 * catalog is given back unstamped while those reads see no change and `installed`, `recorded` and `coreVersion` stay
 * the same. `coreVersion` is the core `.rerail/rerail.json`'s range is checked against (`activeCoreVersion` when not
 * given, whose files the installed catalog's stamps watch).
 */
export function sessionRuleCatalog(
  installed: RuleCatalog,
  checkoutRoot: string,
  recorded: readonly RuleFile[],
  coreVersion?: string,
): RuleCatalog {
  const now: SessionInputs = { installed, recorded: recordedFilesStamp(recorded), coreVersion, seen: ruleFileReads().seen };
  const kept = lruGet(sessionCatalogs, checkoutRoot);
  if (kept !== undefined && keptHolds(kept, now)) return kept.catalog;
  const catalog = worktreeRuleCatalog(listedPackCatalog(installed, checkoutRoot, coreVersion), checkoutRoot, describeKept, recorded, coreVersion);
  lruSet(sessionCatalogs, checkoutRoot, { ...now, seen: catalog === kept?.catalog ? now.seen : undefined, catalog });
  return catalog;
}

/** Whether `kept` was built from what `now` names and the rule file reads saw no change since (`seen`). */
function keptHolds(kept: SessionInputs, now: SessionInputs): boolean {
  return kept.installed === now.installed && kept.recorded === now.recorded && kept.coreVersion === now.coreVersion && kept.seen === now.seen;
}
