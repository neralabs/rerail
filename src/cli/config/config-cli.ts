/**
 * `rerail config check` and `rerail config migrate` (Decision 0800): whether a repository's Rerail configuration is
 * valid, as `treeConfiguration` reads it for a scan and a session, with the rule files the repository holds loaded as a
 * scan loads them (`.rerail/rules/` through `worktreeScanCatalog` or `rulesAtRef`, its `path` packs through
 * `declaredScanPacks`), and moving its packs from the earlier `.rerail/packs.json` into `.rerail/rerail.json`. Neither
 * installs a pack, uses the network, or opens the Rerail database or the daemon, so both run on a fresh checkout
 * before anything is set up.
 *
 * `rerail config resolve` and `rerail config install` (Decision 0807): the exact core and packs the configuration's
 * channel gives, read from npm, and those installed into one folder. Neither opens the database or the daemon, and
 * neither needs the running Rerail to be the one the configuration admits: they are how a machine gets that one.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve, sep } from "node:path";
import { parseArguments } from "../../daemon/daemon.js";
import { RERAIL_PACKAGE_NAME } from "../../engine/package-root.js";
import { defaultRerailHome } from "../../engine/storage/rerail-home.js";
import { runNpm, type NpmRunner } from "../../runtime/npm.js";
import { streamProgress } from "../../runtime/progress.js";
import { defaultInstallPrefix, installResolution, type InstallDocument } from "../../setup/configuration-install.js";
import { callerChannel, channelSlot, resolveConfiguration, RESOLVE_SCHEMA, type Resolution } from "../../setup/configuration-resolution.js";
import { npmPackStore, npmResolutionRegistry } from "../../setup/rule-pack-store.js";
import { NpmPackageRegistry } from "../../setup/updater.js";
import { textRealPath } from "../../engine/catalog/checkout-control.js";
import { type DeclaredPack, PACKS_FILE, PacksFileError, readPacksFile, readPacksFileText } from "../../engine/catalog/packs-file/packs-file.js";
import {
  admitsCoreBeforeChannelFloor,
  admitsCoreBeforePacksFloor,
  checkRepositoryManifest,
  checkRepositoryManifestText,
  MAX_REPOSITORY_MANIFEST_BYTES,
  REPOSITORY_MANIFEST_CHANNEL_CORE,
  REPOSITORY_MANIFEST_CHANNEL_FLOOR,
  REPOSITORY_MANIFEST_FILE,
  REPOSITORY_MANIFEST_PACKS_CORE,
  REPOSITORY_MANIFEST_PACKS_FLOOR,
  REPOSITORY_MANIFEST_SIZE_LABEL,
  type RepositoryManifest,
  type RerailChannel,
} from "../../engine/catalog/repository-rules/repository-manifest.js";
import {
  declaredFolderProblems,
  PackConflictError,
  packsListedTwiceMessage,
  referencedConfigurationProblem,
  resolveRulesRef,
  treeConfiguration,
  type ConfigurationProblem,
  type DeclaredPacks,
  type RulesRefTree,
  type TreeCore,
} from "../../engine/catalog/repository-rules/tree-configuration.js";
import { runningCoreVersion, readRuleCatalog } from "../../engine/catalog/rule-catalog.js";
import { readRuleFileText } from "../../engine/catalog/rule-documents.js";
import type { RuleCatalog, RuleConfig } from "../../engine/catalog/repository-model.js";
import { WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeScanCatalog } from "../../engine/catalog/worktree-pack.js";
import { migrationWriter } from "../../engine/migration/upgrade-migration.js";
import { runGit } from "../../engine/git.js";
import { parseJsonWithoutDuplicateKeys } from "../../engine/json-duplicate-keys.js";
import { loadNativeBinding, type NativeBinding } from "../../engine/native/native.js";
import { clean } from "../../harness/setup-screens.js";
import { rulesAtRef } from "../headless-scan.js";
import { declaredScanPacks } from "../scan-packs.js";

/** The schema id of `rerail config check --json`'s document. */
export const CONFIG_SCHEMA = "rerail.config/1";

/**
 * A declared pack as `rerail config check --json` lists it: the fields of a scan report's `packs` (`rerail.scan/1`) the
 * file gives, its paths relative to the top level, and the configuration file that lists it (`file`). A published
 * pack that follows the channel has no `version`: `rerail config resolve` gives it.
 */
export type ConfigPack = (
  | { readonly from: "npm"; readonly id: string; readonly packageName: string; readonly version?: string; readonly folders?: readonly string[]; readonly config?: RuleConfig }
  | { readonly from: "repository"; readonly path: string; readonly folders?: readonly string[]; readonly config?: RuleConfig }
) & { readonly file: string };

/** `rerail config check --json`'s document. */
export interface ConfigDocument {
  readonly schema: typeof CONFIG_SCHEMA;
  readonly valid: boolean;
  /** The `--rules-ref` read, or null for the working tree. */
  readonly ref: string | null;
  /** `.rerail/rerail.json`'s `core`; null without a manifest, or when its `core` cannot be read. */
  readonly core: TreeCore | null;
  /** The `channel` `.rerail/rerail.json` names (Decision 0807); null when it names none. */
  readonly channel: RerailChannel | null;
  /**
   * The declared packs: the top level's file that lists them, every configuration file read (a folder's own files
   * after the top level's, Decision 0800 §9), and the packs. Null when the tree declares none, or they cannot be read.
   */
  readonly packs: { readonly file: string; readonly files: readonly string[]; readonly list: readonly ConfigPack[] } | null;
  /**
   * The rule files in the repository: `.rerail/rules/` and the `path` packs' rules, loaded with the engine. `files`
   * counts those that loaded. `checked: false` under `--no-rules`, and while the configuration files are not valid.
   */
  readonly rules: { readonly checked: true; readonly files: number } | { readonly checked: false };
  readonly problems: readonly ConfigurationProblem[];
}

/** Where `rerail config` runs, and where it writes what it says. */
export interface ConfigPlace {
  readonly cwd: string;
  readonly out: { write(text: string): unknown };
  /** The npm `resolve` and `install` run; `runNpm` when undefined. */
  readonly npm?: NpmRunner;
  /** The Rerail home `install` puts core in without `--prefix`; `defaultRerailHome()` when undefined. */
  readonly home?: string;
  /** The environment `RERAIL_CHANNEL` is read from; `process.env` when undefined. */
  readonly env?: NodeJS.ProcessEnv;
}

const CONFIG_USAGE = [
  "Usage: rerail config check [--json] [--rules-ref <ref>] [--no-rules] [--repo <dir>]",
  "       rerail config resolve [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <latest|next|canary>]",
  "       rerail config install [--prefix <dir>] [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <latest|next|canary>]",
  "       rerail config migrate [--repo <dir>]",
].join("\n");

/**
 * What a release before 0.3.0 does with a migrated repository (Decision 0800 §7), said before `rerail config migrate`
 * writes.
 */
const MIGRATE_LIMIT = [
  `A Rerail release before 0.3.0 reads neither ${REPOSITORY_MANIFEST_FILE} nor the packs it lists: it scans this repository with`,
  `.rerail/rules/ alone and can pass without its packs. Commit this once every machine that scans the repository runs`,
  `Rerail ${REPOSITORY_MANIFEST_PACKS_FLOOR} or later.`,
].join("\n");

/** `pack`, which `declared` lists, as `rerail.config/1` lists it. */
function configPack(declared: DeclaredPacks, pack: DeclaredPack): ConfigPack {
  const where = {
    ...(pack.folders === undefined ? {} : { folders: pack.folders }),
    ...(pack.config === undefined ? {} : { config: pack.config }),
    file: declared.fileOf.get(pack) ?? declared.file,
  };
  return pack.kind === "published"
    ? { from: "npm", id: pack.id, packageName: pack.packageName, ...(pack.version === undefined ? {} : { version: pack.version }), ...where }
    : { from: "repository", path: pack.path, ...where };
}

/** The configuration file of `declared` a message about it starts with (`<ref>:` before it at a ref); its top level's when none. */
function fileNamedBy(message: string, declared: DeclaredPacks): string {
  const prefix = declared.at === undefined ? "" : `${declared.at.ref}:`;
  return declared.files.find(file => message.startsWith(`${prefix}${file} `)) ?? declared.file;
}

/** `path`, a file of the working tree at `root` or one a ref's scan names (`<ref>:<path>`), relative to the top level. */
function treePath(root: string, path: string, at: RulesRefTree | undefined): string {
  if (at !== undefined) return path.startsWith(`${at.ref}:`) ? path.slice(at.ref.length + 1) : path;
  const inside = relative(root, path);
  return inside.startsWith("..") ? path : inside.split(sep).join("/");
}

/** What `catalog` left out that `before` had not: each file, relative to the top level, and why. */
function leftOutSince(root: string, before: RuleCatalog, catalog: RuleCatalog): ConfigurationProblem[] {
  return catalog.skipped.filter(entry => !before.skipped.includes(entry)).map(entry => ({ file: treePath(root, entry.path, undefined), message: entry.reason }));
}

/**
 * The rule files in the tree: the rules of the `path` packs `declared` lists, read and checked as a scan reads them
 * (`declaredScanPacks`, with no published pack, so nothing is installed: a pack that does not load, a `config` its
 * rules refuse, or a pack that cannot run beside what the top level holds is a problem, each conflict one), then
 * `.rerail/rules/`, as a scan reads it from the working tree (`worktreeScanCatalog`)
 * or from the ref (`rulesAtRef`). Each file that does not parse, compile or fit its `.engine` is a problem naming it.
 */
async function checkRuleFiles(
  root: string, at: RulesRefTree | undefined, declared: DeclaredPacks | undefined, binding: NativeBinding, coreVersion: string,
): Promise<{ files: number; problems: ConfigurationProblem[] }> {
  const problems: ConfigurationProblem[] = [];
  let files = 0;
  let installed = readRuleCatalog([], { coreVersion });
  const repositoryPacks = declared?.packs.filter(pack => pack.kind === "repository") ?? [];
  if (declared !== undefined && repositoryPacks.length > 0) {
    // A pack at a ref is written out of the commit for its read, as a scan writes it; nothing else is.
    const scratch = mkdtempSync(join(tmpdir(), "rerail-config-"));
    try {
      const read = await declaredScanPacks(root, { ...declared, packs: repositoryPacks }, scratch);
      installed = read.catalog;
      files += read.packs.reduce((sum, pack) => sum + (read.catalog.packs.get(pack.id)?.rules.length ?? 0), 0);
    } catch (error) {
      if (error instanceof PackConflictError) {
        problems.push(...error.problems);
      } else {
        const message = error instanceof Error ? error.message : String(error);
        problems.push({ file: fileNamedBy(message, declared), message });
      }
    } finally {
      rmSync(scratch, { recursive: true, force: true });
    }
  }
  const loadedRr = new binding.LoadedRrPolicies(":memory:");
  try {
    if (at !== undefined) {
      const read = rulesAtRef(root, at, loadedRr, installed);
      files += read.documents.length + (read.rr?.catalog.rrPolicies?.length ?? 0);
      problems.push(...read.skipped.map(failure => ({ file: treePath(root, failure.path ?? WORKTREE_RULES_FOLDER, at), message: failure.message })));
    } else {
      const catalog = worktreeScanCatalog(installed, root, undefined, path => loadedRr.load(path));
      files += (catalog.packs.get(WORKTREE_PACK_ID)?.rules.length ?? 0) + (catalog.rrPolicies?.length ?? 0);
      problems.push(...leftOutSince(root, installed, catalog));
    }
  } finally {
    loadedRr.close?.();
  }
  return { files, problems };
}

/**
 * The configuration of the working tree at `root`, or of the tree `at` names, as `rerail config check` reports it:
 * what `treeConfiguration` reads, every folder the declared packs name checked (`declaredFolderProblems`), and, once
 * those are valid and unless `rules` is false, the rule files the repository holds (`checkRuleFiles`).
 */
export async function checkConfiguration(root: string, at: RulesRefTree | undefined, coreVersion: string, rules = true): Promise<ConfigDocument> {
  const configuration = treeConfiguration(root, at, coreVersion);
  const declared = configuration.packs;
  const problems: ConfigurationProblem[] = [
    ...(configuration.problem === undefined ? [] : [{ file: configuration.problem.file, message: configuration.problem.message }]),
    ...(declared === undefined ? [] : declaredFolderProblems(root, declared)),
  ];
  let checked: ConfigDocument["rules"] = { checked: false };
  if (rules && problems.length === 0) {
    let binding: NativeBinding | undefined;
    try {
      binding = loadNativeBinding();
    } catch (error) {
      // Rules it could not load are never called valid.
      problems.push({ file: WORKTREE_RULES_FOLDER, message: `The engine could not be loaded to check the rule files: ${error instanceof Error ? error.message : String(error)}` });
    }
    if (binding !== undefined) {
      const read = await checkRuleFiles(root, at, declared, binding, coreVersion);
      problems.push(...read.problems);
      checked = { checked: true, files: read.files };
    }
  }
  return {
    schema: CONFIG_SCHEMA,
    valid: problems.length === 0,
    ref: at?.ref ?? null,
    core: configuration.core ?? null,
    channel: configuration.channel ?? null,
    packs: declared === undefined ? null : { file: declared.file, files: declared.files, list: declared.packs.map(pack => configPack(declared, pack)) },
    rules: checked,
    problems,
  };
}

/**
 * `rerail config check`'s document for the working tree at `root`, or for `--rules-ref` `ref`. A ref that names no
 * commit here (unknown, or missing from a shallow clone) leaves nothing to read: the document is not valid, with one
 * problem, whose `file` is empty, naming the ref and Git's reason.
 */
async function checkedDocument(root: string, ref: string | undefined, cwd: string, rules: boolean): Promise<ConfigDocument> {
  let at: RulesRefTree | undefined;
  try {
    at = ref === undefined ? undefined : resolveRulesRef(root, ref, cwd);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    return { schema: CONFIG_SCHEMA, valid: false, ref: ref ?? null, core: null, channel: null, packs: null, rules: { checked: false }, problems: [{ file: "", message }] };
  }
  try {
    return await checkConfiguration(root, at, runningCoreVersion(), rules);
  } finally {
    at?.source.close?.();
  }
}

/** The top level of the checkout `cwd` is in; `cwd` itself outside Git. */
export function topLevel(cwd: string): string {
  const top = runGit(cwd, ["rev-parse", "--show-toplevel"]);
  return textRealPath(top.status === 0 ? top.stdout.replace(/\n$/u, "") : resolve(cwd));
}

/** How many packs, in words. */
const packCount = (count: number): string => count === 1 ? "1 pack" : `${count} packs`;

/**
 * `rerail config check [--json] [--rules-ref <ref>] [--no-rules]`: exit 0 when the configuration is valid, 1 when it
 * is not.
 */
async function runCheck(args: readonly string[], usage: () => string, place: ConfigPlace): Promise<number> {
  const { flags, options } = parseArguments(args, { flags: ["--json", "--no-rules"], options: ["--rules-ref", "--repo"] }, argument => `Unknown config check option: ${argument}\n\n${usage()}`);
  const root = topLevel(resolve(place.cwd, options.get("--repo") ?? "."));
  const ref = options.get("--rules-ref");
  const document = await checkedDocument(root, ref, place.cwd, !flags.has("--no-rules"));
  if (flags.has("--json")) {
    place.out.write(`${JSON.stringify(document, null, 2)}\n`);
  } else if (document.valid) {
    const where = ref === undefined ? "" : ` at ${clean(ref)}`;
    const packs = document.packs === null ? "it lists no packs" : `${document.packs.file} lists ${packCount(document.packs.list.length)}`;
    const rules = document.rules.checked ? `, and its ${document.rules.files === 1 ? "1 rule file loads" : `${document.rules.files} rule files load`}` : ", its rule files not checked";
    place.out.write(`This repository's Rerail configuration${where} is valid: ${packs}${rules}.\n`);
  } else {
    // A configuration file's message names its file; a rule file's is the engine's, so the file goes before it.
    for (const problem of document.problems) place.out.write(`${clean(problem.message.includes(problem.file) ? problem.message : `${problem.file}: ${problem.message}`)}\n`);
  }
  return document.valid ? 0 : 1;
}

/** Each line of `lines`, cleaned, to `out`. */
function say(out: ConfigPlace["out"], lines: readonly string[]): void {
  for (const line of lines) out.write(`${clean(line)}\n`);
}

/**
 * `rerail config migrate`: moves the entries of `.rerail/packs.json`, as written and in order, into `packs` of
 * `.rerail/rerail.json`, and removes `.rerail/packs.json`. With a `channel` in the manifest, `core` is set to
 * `>=0.3.3-0` unless it already excludes every release before {@link REPOSITORY_MANIFEST_CHANNEL_FLOOR} (Decision 0807):
 * a file refused only for that is moved too. Without one, keeps a `core` that already excludes every release before
 * {@link REPOSITORY_MANIFEST_PACKS_FLOOR} and writes `>=0.3.2-0` without one; stops, naming the `core` to write, rather
 * than rewrite another. Writes nothing unless the result is valid as `rerail config check --no-rules` reads it (the
 * files and the folders they name; it loads no rule file) and fits in 16 KiB. When `.rerail/packs.json` cannot be
 * removed after the manifest was written, says to remove it by hand, and exits 1. With nothing to move, a manifest
 * that names a `channel` or lists a pack without `version` (or references a folder that does) under a `core` that
 * admits releases before the channel floor gets `core` set to `>=0.3.3-0`, on the same terms: no other value changes,
 * and the file is written back as indented JSON.
 */
function runMigrate(args: readonly string[], usage: () => string, place: ConfigPlace): number {
  const { options } = parseArguments(args, { flags: [], options: ["--repo"] }, argument => `Unknown config migrate option: ${argument}\n\n${usage()}`);
  const root = topLevel(resolve(place.cwd, options.get("--repo") ?? "."));
  const plan = planConfigMigration(root, runningCoreVersion());
  say(place.out, plan.lines);
  if (plan.refused) return 1;
  const writer = migrationWriter();
  for (const write of plan.writes) {
    try {
      if (write.text === null) writer.remove(write.path);
      else writer.write(write.path, write.text);
    } catch (error) {
      if (write.text !== null) throw error;
      // The manifest now lists the packs, so a tree that still holds the earlier file lists them twice and is refused.
      say(place.out, [
        `Wrote ${REPOSITORY_MANIFEST_FILE}; remove ${PACKS_FILE} by hand: it could not be removed (${error instanceof Error ? error.message : String(error)}), and a repository that lists its packs in both files is refused.`,
      ]);
      return 1;
    }
  }
  say(place.out, plan.done);
  return 0;
}

/**
 * What `rerail config migrate` does to the working tree at `root` (`runMigrate`), decided without writing: the lines it
 * says first, whether it refuses, the files it writes (`text`) or removes (`null`) in that order, and what it says once
 * they are done. `rerail migrate`'s configuration step plans and applies through it.
 */
export interface ConfigMigrationPlan {
  readonly lines: readonly string[];
  /** Nothing is written and the command exits 1. */
  readonly refused: boolean;
  readonly writes: readonly { readonly path: string; readonly text: string | null }[];
  readonly done: readonly string[];
}

/** {@link runMigrate}'s decision for the working tree at `root` under core `coreVersion`; writes nothing. */
export function planConfigMigration(root: string, coreVersion: string): ConfigMigrationPlan {
  const refuse = (lines: readonly string[]): ConfigMigrationPlan => ({ lines, refused: true, writes: [], done: [] });
  const read = checkRepositoryManifest(root, coreVersion);
  // A manifest refused only for a core below the channel floor is the one this command rewrites with the floor.
  const floored = read.ok ? undefined : read.floored;
  const configuration = floored === undefined ? treeConfiguration(root, undefined, coreVersion) : undefined;
  const manifest = floored ?? (read.ok ? read.manifest : undefined);
  // A tree refused only because a folder it references lists a pack that follows the channel, under a `core` below the
  // floor, is one this command raises `core` for too.
  const referencedFloored = configuration?.problem !== undefined && manifest !== undefined && referencesBelowChannelFloor(root, manifest);
  const invalid = referencedFloored ? undefined : configuration?.problem?.message ?? (floored !== undefined && floored.packs === undefined ? packsFileProblem(root) : undefined);
  if (invalid !== undefined) return refuse(["Nothing was moved: this repository's Rerail configuration is not valid.", invalid]);
  const usesChannel = floored !== undefined || referencedFloored || manifest?.channel !== undefined;
  const written = !usesChannel ? undefined : manifest?.core !== undefined && !admitsCoreBeforeChannelFloor(manifest.core) ? manifest.core : REPOSITORY_MANIFEST_CHANNEL_CORE;
  const fromPacksFile = configuration === undefined || referencedFloored ? manifest?.packs === undefined && readPacksFileText(root) !== undefined : configuration.packs?.file === PACKS_FILE;
  if (!fromPacksFile) {
    if (manifest !== undefined && written !== undefined && written !== manifest.core) return raiseCore(root, written, coreVersion);
    const why = manifest?.packs !== undefined ? `${REPOSITORY_MANIFEST_FILE} already lists this repository's packs` : `this repository has no ${PACKS_FILE}`;
    return { lines: [`There is nothing to move: ${why}.`], refused: false, writes: [], done: [] };
  }
  const kept = written ?? manifest?.core;
  if (written === undefined && kept !== undefined && admitsCoreBeforePacksFloor(kept)) {
    return refuse([
      `Nothing was moved: ${REPOSITORY_MANIFEST_FILE}'s core ${kept} admits Rerail releases before ${REPOSITORY_MANIFEST_PACKS_FLOOR}, which do not read packs from it, and this command does not rewrite a range someone chose.`,
      `Write "core": "${REPOSITORY_MANIFEST_PACKS_CORE}" in ${REPOSITORY_MANIFEST_FILE}, then run rerail config migrate again.`,
    ]);
  }
  // The entries as written, in their order: the file parsed already, so its text is JSON with a `packs` list.
  const { packs: entries } = parseJsonWithoutDuplicateKeys(readPacksFileText(root)!, PACKS_FILE) as { packs: unknown[] };
  // The channel it names and the folders whose own configuration it references stay as they are (Decisions 0807 and
  // 0800 §9).
  const channel = manifest?.channel === undefined ? {} : { channel: manifest.channel };
  const references = manifest?.configs === undefined ? {} : { configs: manifest.configs };
  const text = `${JSON.stringify({ core: kept ?? REPOSITORY_MANIFEST_PACKS_CORE, ...channel, packs: entries, ...references }, null, 2)}\n`;
  const path = join(root, REPOSITORY_MANIFEST_FILE);
  const problems = writtenManifestProblems(root, text, coreVersion, false);
  if (problems.length > 0) return refuse(["Nothing was moved: the result would not be a valid configuration.", ...problems]);
  return {
    lines: MIGRATE_LIMIT.split("\n"),
    refused: false,
    writes: [{ path, text }, { path: join(root, PACKS_FILE), text: null }],
    done: [
      ...written === undefined || written === manifest?.core ? [] : [raisedCoreLine(written)],
      `Moved ${packCount(entries.length)} from ${PACKS_FILE} into ${REPOSITORY_MANIFEST_FILE} and removed ${PACKS_FILE}. Commit both changes.`,
    ],
  };
}

/** What `rerail config migrate` says when it set `core` to `written`, the channel floor. */
function raisedCoreLine(written: string): string {
  return `Set "core" to "${written}": the oldest Rerail that reads "channel", or a pack without "version", is ${REPOSITORY_MANIFEST_CHANNEL_FLOOR}.`;
}

/**
 * Whether `manifest`'s `core` admits releases before the channel floor and a folder it references lists a pack that
 * follows the channel: the references are refused under that `core`, and read under the floor.
 */
function referencesBelowChannelFloor(root: string, manifest: RepositoryManifest): boolean {
  if (manifest.configs === undefined || !admitsCoreBeforeChannelFloor(manifest.core)) return false;
  let packs: readonly DeclaredPack[];
  try {
    packs = manifest.packs ?? readPacksFile(root) ?? [];
  } catch (error) {
    if (!(error instanceof PacksFileError)) throw error;
    return false;
  }
  return referencedConfigurationProblem(root, manifest.configs, packs, manifest.core) !== undefined
    && referencedConfigurationProblem(root, manifest.configs, packs, REPOSITORY_MANIFEST_CHANNEL_CORE) === undefined;
}

/**
 * Why `text`, written as the top level's `.rerail/rerail.json` at `root`, would not be a valid configuration, as
 * `rerail config check --no-rules` reads one: its size, the file itself under `coreVersion`, a `.rerail/packs.json`
 * that stays beside packs it lists (`packsFileStays`), the folders its packs name, and the folders it references.
 */
function writtenManifestProblems(root: string, text: string, coreVersion: string, packsFileStays: boolean): string[] {
  if (Buffer.byteLength(text, "utf8") > MAX_REPOSITORY_MANIFEST_BYTES) return [`${REPOSITORY_MANIFEST_FILE} would be larger than ${REPOSITORY_MANIFEST_SIZE_LABEL}.`];
  const check = checkRepositoryManifestText(text, join(root, REPOSITORY_MANIFEST_FILE), coreVersion);
  if (!check.ok) return [check.reason];
  const written = check.manifest!;
  if (written.packs !== undefined && packsFileStays) return [packsListedTwiceMessage()];
  const problems: string[] = [];
  if (written.packs !== undefined) {
    const declared = { packs: written.packs, file: REPOSITORY_MANIFEST_FILE, label: REPOSITORY_MANIFEST_FILE, fileOf: new Map(), files: [REPOSITORY_MANIFEST_FILE] };
    problems.push(...declaredFolderProblems(root, declared).map(problem => problem.message));
  }
  // The folders it references, read as a scan reads them beside these packs: the check `treeConfiguration` makes.
  const referenced = referencedConfigurationProblem(root, written.configs ?? [], written.packs ?? readPacksFile(root) ?? [], written.core);
  if (referenced !== undefined) problems.push(referenced.message);
  return problems;
}

/**
 * `rerail config migrate` with nothing to move, for a manifest that needs the channel floor: `.rerail/rerail.json`'s
 * values as written, with `core` set to `written`, written back as indented JSON when the result is valid.
 */
function raiseCore(root: string, written: string, coreVersion: string): ConfigMigrationPlan {
  const path = join(root, REPOSITORY_MANIFEST_FILE);
  // The file was read and parsed already, so its text is a JSON object; its keys keep their order.
  const raw = parseJsonWithoutDuplicateKeys(readRuleFileText(path, MAX_REPOSITORY_MANIFEST_BYTES), REPOSITORY_MANIFEST_FILE) as Record<string, unknown>;
  const text = `${JSON.stringify({ ...raw, core: written }, null, 2)}\n`;
  let problems: string[];
  try {
    problems = writtenManifestProblems(root, text, coreVersion, readPacksFileText(root) !== undefined);
  } catch (error) {
    if (!(error instanceof PacksFileError)) throw error;
    problems = [error.message];
  }
  if (problems.length > 0) return { lines: ["Nothing was changed: the result would not be a valid configuration.", ...problems], refused: true, writes: [], done: [] };
  return {
    lines: [],
    refused: false,
    writes: [{ path, text }],
    done: [raisedCoreLine(written), `No other value in ${REPOSITORY_MANIFEST_FILE} changed; it is written back as indented JSON. Commit the change.`],
  };
}

/** Why the working tree's `.rerail/packs.json` at `root` cannot be read; undefined when it can, or there is none. */
function packsFileProblem(root: string): string | undefined {
  try {
    readPacksFile(root);
    return undefined;
  } catch (error) {
    if (!(error instanceof PacksFileError)) throw error;
    return error.message;
  }
}

/**
 * What `config resolve` and `config install` resolve, by `options` (`--repo`, `--rules-ref`, `--channel`): the
 * configuration read whichever Rerail runs (`anyCore`), resolved against npm, with `--channel` or `RERAIL_CHANNEL`
 * for a file that names no channel. A ref that names no commit is a problem, as for `config check`.
 */
async function resolvedFor(options: ReadonlyMap<string, string>, place: ConfigPlace): Promise<Resolution> {
  const caller = callerChannel(options.get("--channel"), place.env);
  const root = topLevel(resolve(place.cwd, options.get("--repo") ?? "."));
  const ref = options.get("--rules-ref");
  let at: RulesRefTree | undefined;
  try {
    at = ref === undefined ? undefined : resolveRulesRef(root, ref, place.cwd);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    return { schema: RESOLVE_SCHEMA, channel: channelSlot(undefined, caller), core: { range: null, version: null, from: null }, packs: [], problems: [{ file: "", message }] };
  }
  try {
    return await resolveConfiguration(treeConfiguration(root, at, undefined, { anyCore: true }), npmResolutionRegistry(place.npm ?? runNpm), caller);
  } finally {
    at?.source.close?.();
  }
}

/** Each problem of a resolution or an install, one line each, naming its file. */
function sayProblems(out: ConfigPlace["out"], problems: readonly ConfigurationProblem[]): void {
  say(out, problems.map(problem => problem.file === "" || problem.message.includes(problem.file) ? problem.message : `${problem.file}: ${problem.message}`));
}

/**
 * `rerail config resolve [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <channel>]`: the exact core
 * and packs the configuration's channel gives (`rerail.resolve/1`). Exit 0 when every version resolved, 1 otherwise.
 */
async function runResolve(args: readonly string[], usage: () => string, place: ConfigPlace): Promise<number> {
  const { flags, options } = parseArguments(args, { flags: ["--json"], options: ["--rules-ref", "--repo", "--channel"] }, argument => `Unknown config resolve option: ${argument}\n\n${usage()}`);
  const resolution = await resolvedFor(options, place);
  if (flags.has("--json")) place.out.write(`${JSON.stringify(resolution, null, 2)}\n`);
  else if (resolution.problems.length > 0) sayProblems(place.out, resolution.problems);
  else {
    say(place.out, [
      `${RERAIL_PACKAGE_NAME}@${resolution.core.version} (${resolution.channel})`,
      ...resolution.packs.map(pack => `${pack.packageName}@${pack.version}${pack.pinned ? " (pinned)" : ""}`),
    ]);
  }
  return resolution.problems.length === 0 ? 0 : 1;
}

/**
 * `rerail config install [--prefix <dir>] [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <channel>]`:
 * what `config resolve` gives, installed into `--prefix` (default: a folder of the Rerail home's own for the
 * repository), core into its `core/` and the packs into its `packs/`. Prints the installed `rerail`, or
 * `rerail.install/1`.
 * Progress goes to stderr. Exit 0 when everything was installed, 1 otherwise.
 */
async function runInstall(args: readonly string[], usage: () => string, place: ConfigPlace): Promise<number> {
  const { flags, options } = parseArguments(args, { flags: ["--json"], options: ["--prefix", "--rules-ref", "--repo", "--channel"] }, argument => `Unknown config install option: ${argument}\n\n${usage()}`);
  const resolution = await resolvedFor(options, place);
  const named = options.get("--prefix");
  const prefix = named !== undefined ? resolve(place.cwd, named) : defaultInstallPrefix(place.home ?? defaultRerailHome(), topLevel(resolve(place.cwd, options.get("--repo") ?? ".")));
  const npm = place.npm ?? runNpm;
  const installed: InstallDocument = await installResolution(resolution, prefix, new NpmPackageRegistry(npm), home => npmPackStore(home, npm), streamProgress(process.stderr));
  if (flags.has("--json")) place.out.write(`${JSON.stringify(installed, null, 2)}\n`);
  else if (installed.problems.length > 0) sayProblems(place.out, installed.problems);
  else place.out.write(`${installed.bin}\n`);
  return installed.problems.length === 0 ? 0 : 1;
}

/** `rerail config check`, `resolve`, `install` or `migrate`. */
export async function runConfigCommand(args: readonly string[], usage: () => string, place: ConfigPlace = { cwd: process.cwd(), out: process.stdout }): Promise<number> {
  const [subcommand, ...rest] = args;
  if (subcommand === "check") return await runCheck(rest, usage, place);
  if (subcommand === "resolve") return await runResolve(rest, usage, place);
  if (subcommand === "install") return await runInstall(rest, usage, place);
  if (subcommand === "migrate") return runMigrate(rest, usage, place);
  throw new Error(`${CONFIG_USAGE}\n\n${usage()}`);
}
