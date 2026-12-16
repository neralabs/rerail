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
import { checkoutRecords } from "../checkouts/checkout-removal.js";
import type { RuleCatalog, SkippedRulePack } from "../repository-model.js";
import { activeCoreVersion } from "../rule-catalog.js";
import { checkRepositoryManifest, repositoryManifestStamp } from "../repository-rules/repository-manifest.js";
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

/** Each checkout's catalog as last built, with the installed catalog and the stamps of the files it was read from. */
interface CachedCheckoutCatalog {
  readonly installed: RuleCatalog;
  readonly fileStamp: string;
  readonly coreVersion: string;
  readonly manifestStamp: string;
  readonly manifestOk: boolean;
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

/**
 * The repository packs `.rerail/packs.json` at `checkoutRoot` lists, each with its folder; or why the file was not read.
 * Every entry it looks at is read through the rule file reads (`ruleFileReads`), so a kept session catalog is read
 * again once one changes: a listed folder made later, or a link or pipe that kept it out removed.
 */
function listedFolders(checkoutRoot: string): { listed: Array<{ pack: RepositoryPack; directory: string }>; skipped: SkippedRulePack[] } {
  const skipped: SkippedRulePack[] = [];
  const leaveOut = (path: string, reason: string): void => {
    skipped.push({ path, packageName: null, version: null, reason });
  };
  const reads = ruleFileReads();
  let declared;
  try {
    declared = readPacksFile(checkoutRoot, reads) ?? [];
  } catch (error) {
    // Any failure to read the file, the file system's too, leaves its packs out: a session runs on without them.
    leaveOut(join(checkoutRoot, PACKS_FILE), error instanceof Error ? error.message : String(error));
    return { listed: [], skipped };
  }
  const listed = declared.flatMap(pack => {
    if (pack.kind !== "repository") return [];
    try {
      return [{ pack, directory: repositoryPackDirectory(checkoutRoot, pack, reads) }];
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

/**
 * `installed` plus the packs the checkout at `checkoutRoot` keeps in the repository and lists in its
 * `.rerail/packs.json`: what its sessions run, beside
 * its own rules (`worktreeRuleCatalog`). A file that cannot be read, a listed folder that is not one, or a pack that
 * fails a check is in `skipped`, with why, and the others load. The same object is returned until `installed`, the
 * file or a listed pack's files change.
 */
export function listedPackCatalog(installed: RuleCatalog, checkoutRoot: string, coreVersion?: string): RuleCatalog {
  const fileStampNow = pathStamp(join(checkoutRoot, PACKS_FILE));
  if (fileStampNow === "-") {
    checkoutCatalogs.delete(checkoutRoot);
    return installed;
  }
  const manifestStamp = repositoryManifestStamp(checkoutRoot);
  // Avoid reading `$RERAIL_HOME/current/package.json` via `activeCoreVersion()` on cache hits when no manifest exists.
  const cacheCore = manifestStamp === "-" ? (coreVersion ?? "") : (coreVersion ?? activeCoreVersion());
  const cached = checkoutCatalogs.get(checkoutRoot);
  if (
    cached !== undefined
    && cached.installed === installed
    && !cached.manifestOk
    && cached.fileStamp === fileStampNow
    && cached.coreVersion === cacheCore
    && cached.manifestStamp === manifestStamp
  ) {
    checkoutCatalogs.delete(checkoutRoot);
    checkoutCatalogs.set(checkoutRoot, cached);
    return cached.catalog;
  }
  const manifestAlreadyOk = manifestStamp === "-"
    || (cached !== undefined && cached.manifestOk && cached.coreVersion === cacheCore && cached.manifestStamp === manifestStamp);
  if (!manifestAlreadyOk) {
    const manifest = checkRepositoryManifest(checkoutRoot, cacheCore);
    if (!manifest.ok) {
      const alreadyReported = installed.skipped.some(entry => entry.path === manifest.path && entry.reason === manifest.reason);
      const catalog = alreadyReported
        ? installed
        : {
          ...installed,
          skipped: [
            ...installed.skipped,
            {
              path: manifest.path,
              packageName: null,
              version: null,
              reason: manifest.reason,
            },
          ],
        };
      checkoutCatalogs.delete(checkoutRoot);
      checkoutCatalogs.set(checkoutRoot, {
        installed,
        fileStamp: fileStampNow,
        coreVersion: cacheCore,
        manifestStamp,
        manifestOk: false,
        stamp: "",
        catalog,
      });
      while (checkoutCatalogs.size > MAX_CACHED_CATALOGS) {
        const oldest = checkoutCatalogs.keys().next().value;
        if (oldest === undefined) break;
        checkoutCatalogs.delete(oldest);
      }
      return catalog;
    }
  }
  const { listed, skipped } = listedFolders(checkoutRoot);
  const stamped = stampedFolders(listed, skipped);
  const stamp = [fileStampNow, cacheCore, manifestStamp, ...stamped.map(({ directory, stamp: folder }) => `${directory}\0${folder}`)].join("\n");
  if (cached !== undefined && cached.installed === installed && cached.manifestOk && cached.stamp === stamp) {
    checkoutCatalogs.delete(checkoutRoot);
    checkoutCatalogs.set(checkoutRoot, cached);
    return cached.catalog;
  }
  const directories: DeclaredPackDirectory[] = stamped.map(({ pack, directory }) => ({ pack, directory, checkoutPath: directory }));
  const declared = directories.length === 0
    ? undefined
    : declaredPackCatalog(directories, { coreVersion: coreVersion ?? (cacheCore !== "" ? cacheCore : activeCoreVersion()), compile: true });
  const merged = declared === undefined ? installed : withListedPacks(installed, declared, directories);
  const catalog = skipped.length === 0 ? merged : { ...merged, skipped: [...merged.skipped, ...skipped] };
  checkoutCatalogs.delete(checkoutRoot);
  checkoutCatalogs.set(checkoutRoot, {
    installed,
    fileStamp: fileStampNow,
    coreVersion: cacheCore,
    manifestStamp,
    manifestOk: true,
    stamp,
    catalog,
  });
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
