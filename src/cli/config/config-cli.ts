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
import { type DeclaredPack, PACKS_FILE } from "../../engine/catalog/packs-file/packs-file.js";
import { REPOSITORY_MANIFEST_FILE, type RerailChannel } from "../../engine/catalog/repository-rules/repository-manifest.js";
import {
  declaredFolderProblems,
  PackConflictError,
  resolveRulesRef,
  treeConfiguration,
  type ConfigurationProblem,
  type DeclaredPacks,
  type RulesRefTree,
  type TreeCore,
} from "../../engine/catalog/repository-rules/tree-configuration.js";
import { atOrPastBreakingCore, RERAIL_PACK_CORE_FLOOR, runningCoreVersion, readRuleCatalog } from "../../engine/catalog/rule-catalog.js";
import type { RuleCatalog, RuleConfig } from "../../engine/catalog/repository-model.js";
import { WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeScanCatalog } from "../../engine/catalog/worktree-pack.js";
import { runGit } from "../../engine/git.js";
import { loadNativeBinding, type NativeBinding } from "../../engine/native/native.js";
import { clean } from "../../harness/setup-screens.js";
import { rulesAtRef } from "../headless-scan.js";
import { migrationWriter, plannedRemove, plannedWrite } from "../../engine/migration/upgrade-migration.js";
import { declaredScanPacks } from "../scan-packs.js";
import { isPreBreakingRerailPackPin, packCount, planConfigMigration } from "./config-migrate.js";
import { hasHelpFlag, isHelpAction, writeCommandUsage } from "../usage/usage.js";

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
  /** Offline compatibility warnings (such as Rerail packs pinned below 0.3.0 on a 0.3.0+ core). */
  readonly warnings: readonly ConfigurationProblem[];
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
  "       rerail config migrate [--dry-run] [--every-scanner-updated] [--add-home-packs] [--repo <dir>]",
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
 * Offline compatibility warnings for Rerail-published (`@neralabs/*`) packs pinned below `RERAIL_PACK_CORE_FLOOR`
 * (0.3.0) when checking under a 0.3.0+ core (B11): Rerail 0.3.0+ refuses such a pack when it ships `.rerail` rules
 * written for an earlier Rerail, which only the package's own files tell.
 */
function preBreakingPinnedPackWarnings(declared: DeclaredPacks | undefined, coreVersion: string): ConfigurationProblem[] {
  if (declared === undefined || !atOrPastBreakingCore(coreVersion)) return [];
  const prefix = declared.at === undefined ? "" : `${declared.at.ref}:`;
  const warnings: ConfigurationProblem[] = [];
  for (const pack of declared.packs) {
    if (pack.kind !== "published" || pack.version === undefined) continue;
    if (!isPreBreakingRerailPackPin(pack.packageName, pack.version)) continue;
    const file = declared.fileOf.get(pack) ?? declared.file;
    warnings.push({
      file,
      message: `${prefix}${file} pins ${pack.packageName}@${pack.version}, published before Rerail ${RERAIL_PACK_CORE_FLOOR}: Rerail ${RERAIL_PACK_CORE_FLOOR} and later refuse such a pack when its rules were written for an earlier Rerail (a scan or \`rerail config resolve\` checks it); pin a ${RERAIL_PACK_CORE_FLOOR}+ version, or leave out "version" to follow the channel.`,
    });
  }
  return warnings;
}

/**
 * The configuration of the working tree at `root`, or of the tree `at` names, as `rerail config check` reports it:
 * what `treeConfiguration` reads, every folder the declared packs name checked (`declaredFolderProblems`), offline
 * compatibility warnings for pre-0.3.0 pinned Rerail packs, and, once those are valid and unless `rules` is false, the
 * rule files the repository holds (`checkRuleFiles`).
 */
export async function checkConfiguration(root: string, at: RulesRefTree | undefined, coreVersion: string, rules = true): Promise<ConfigDocument> {
  const configuration = treeConfiguration(root, at, coreVersion);
  const declared = configuration.packs;
  const problems: ConfigurationProblem[] = [
    ...(configuration.problem === undefined ? [] : [{ file: configuration.problem.file, message: configuration.problem.message }]),
    ...(declared === undefined ? [] : declaredFolderProblems(root, declared)),
  ];
  const warnings = preBreakingPinnedPackWarnings(declared, coreVersion);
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
    warnings,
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
    return { schema: CONFIG_SCHEMA, valid: false, ref: ref ?? null, core: null, channel: null, packs: null, rules: { checked: false }, problems: [{ file: "", message }], warnings: [] };
  }
  try {
    return await checkConfiguration(root, at, runningCoreVersion(), rules);
  } finally {
    at?.source.close?.();
  }
}

/** The top level of the checkout `cwd` is in; `cwd` itself outside Git. */
export function topLevel(cwd: string): string {
  const top = runGit(cwd, ["rev-parse", "--show-toplevel"], { question: "locate-checkout" });
  return textRealPath(top.status === 0 ? top.stdout.replace(/\n$/u, "") : resolve(cwd));
}

/**
 * `rerail config check [--json] [--rules-ref <ref>] [--no-rules]`: exit 0 when the configuration is valid, 1 when it
 * is not.
 */
async function runCheck(args: readonly string[], usage: () => string, place: ConfigPlace): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("config", "check", place.out);
  const { flags, options } = parseArguments(args, { flags: ["--json", "--no-rules"], options: ["--rules-ref", "--repo"] }, argument => `Unknown config check option: ${argument}\n\n${usage()}`);
  const root = topLevel(resolve(place.cwd, options.get("--repo") ?? "."));
  const ref = options.get("--rules-ref");
  const document = await checkedDocument(root, ref, place.cwd, !flags.has("--no-rules"));
  if (flags.has("--json")) {
    place.out.write(`${JSON.stringify(document, null, 2)}\n`);
  } else {
    if (document.valid) {
      const where = ref === undefined ? "" : ` at ${clean(ref)}`;
      const packs = document.packs === null ? "it lists no packs" : `${document.packs.file} lists ${packCount(document.packs.list.length)}`;
      const rules = document.rules.checked ? `, and its ${document.rules.files === 1 ? "1 rule file loads" : `${document.rules.files} rule files load`}` : ", its rule files not checked";
      place.out.write(`This repository's Rerail configuration${where} is valid: ${packs}${rules}.\n`);
    } else {
      // A configuration file's message names its file; a rule file's is the engine's, so the file goes before it.
      for (const problem of document.problems) place.out.write(`${clean(problem.message.includes(problem.file) ? problem.message : `${problem.file}: ${problem.message}`)}\n`);
    }
    for (const warning of document.warnings) {
      place.out.write(`warning: ${clean(warning.message.includes(warning.file) ? warning.message : `${warning.file}: ${warning.message}`)}\n`);
    }
  }
  return document.valid ? 0 : 1;
}

/** Each line of `lines`, cleaned, to `out`. */
function say(out: ConfigPlace["out"], lines: readonly string[]): void {
  for (const line of lines) out.write(`${clean(line)}\n`);
}

/**
 * `rerail config migrate [--dry-run] [--every-scanner-updated] [--add-home-packs] [--repo <dir>]`: applies what
 * `planConfigMigration` plans for the checkout (`config-migrate.ts`). `--dry-run` prints the plan and the diff of each
 * file and writes nothing. A plan that removes `.rerail/packs.json` is applied only with `--every-scanner-updated`: the
 * person says every machine and CI job that scans the repository runs a Rerail that reads `.rerail/rerail.json`'s packs,
 * which no command can see. The manifest is written (a temporary file renamed over it) before `.rerail/packs.json` is
 * removed; a run stopped between the two, or a removal that failed, is finished by the next run. Before a plan that
 * writes `.rerail/rerail.json`, the repository's rule files are loaded as `rerail config check` loads them, and what the
 * running Rerail does not run is named: the move keeps the rule files as they are, so it changes none of that, and a
 * success must not read as the packs running. Exit 0 when the plan was applied or there was nothing to do, 1 when it was
 * refused or not confirmed.
 */
async function runMigrate(args: readonly string[], usage: () => string, place: ConfigPlace): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("config", "migrate", place.out);
  const { flags, options } = parseArguments(
    args,
    { flags: ["--dry-run", "--every-scanner-updated", "--add-home-packs"], options: ["--repo"] },
    argument => `Unknown config migrate option: ${argument}\n\n${usage()}`,
  );
  const root = topLevel(resolve(place.cwd, options.get("--repo") ?? "."));
  const plan = planConfigMigration(root, runningCoreVersion(), { home: place.home ?? defaultRerailHome(), addHomePacks: flags.has("--add-home-packs") });
  say(place.out, plan.lines);
  if (plan.refused) return 1;
  if (plan.writes.some(write => write.text !== null)) {
    // Rules are loaded only from configuration files that are valid now; a tree refused now (a `core` below a floor,
    // which the plan raises) has its rule files read at the next check.
    const { problems, rules } = await checkConfiguration(root, undefined, runningCoreVersion());
    if (rules.checked && problems.length > 0) {
      say(place.out, [
        `Rerail ${runningCoreVersion()} does not run all of what this repository lists, before the move or after it (the move leaves every rule file as it is); rerail config check says the same:`,
        ...problems.map(problem => problem.file === "" || problem.message.includes(problem.file) ? problem.message : `${problem.file}: ${problem.message}`),
      ]);
    }
  }
  const unconfirmed = plan.scannersFloor !== undefined && !flags.has("--every-scanner-updated");
  const addFlag = flags.has("--add-home-packs") ? " --add-home-packs" : "";
  const confirm = `Run rerail config migrate --every-scanner-updated${addFlag} once every machine and CI job that scans this repository runs Rerail ${plan.scannersFloor} or later.`;
  if (flags.has("--dry-run")) {
    for (const write of plan.writes) {
      const label = relative(root, write.path).split(sep).join("/");
      const planned = write.text === null ? plannedRemove(write.path, label) : plannedWrite(write.path, write.text, label);
      if (planned !== undefined) say(place.out, planned.diff.replace(/\n$/u, "").split("\n"));
    }
    say(place.out, [...plan.done.length === 0 ? [] : ["Would say once written:", ...plan.done], `Dry run: nothing was written.${unconfirmed ? ` ${confirm}` : ""}`]);
    return 0;
  }
  if (unconfirmed) {
    say(place.out, [`Nothing was written. ${confirm} rerail config migrate --dry-run${addFlag} shows the change.`]);
    return 1;
  }
  const writer = migrationWriter();
  for (const write of plan.writes) {
    try {
      if (write.text === null) writer.remove(write.path);
      else writer.write(write.path, write.text);
    } catch (error) {
      const why = error instanceof Error ? error.message : String(error);
      // The manifest now lists the packs, so a tree that still holds the earlier file lists them twice: every Rerail
      // that reads both refuses it until the next run removes it.
      say(place.out, [write.text === null
        ? `Wrote ${REPOSITORY_MANIFEST_FILE}, but ${PACKS_FILE} could not be removed (${why}). Run rerail config migrate --every-scanner-updated again, or remove it by hand: until then a repository that lists its packs in both files is refused.`
        : `Nothing was moved: ${REPOSITORY_MANIFEST_FILE} could not be written (${why}).`]);
      return 1;
    }
  }
  say(place.out, plan.done);
  return 0;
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
  if (hasHelpFlag(args)) return writeCommandUsage("config", "resolve", place.out);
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
  if (hasHelpFlag(args)) return writeCommandUsage("config", "install", place.out);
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
  if (isHelpAction(subcommand)) return writeCommandUsage("config", undefined, place.out);
  if (subcommand === "check") return await runCheck(rest, usage, place);
  if (subcommand === "resolve") return await runResolve(rest, usage, place);
  if (subcommand === "install") return await runInstall(rest, usage, place);
  if (subcommand === "migrate") return await runMigrate(rest, usage, place);
  throw new Error(`${CONFIG_USAGE}\n\n${usage()}`);
}
