/**
 * The rule catalog: every rule and pack Rerail can run, read from the packs installed in the Rerail home
 * (`$RERAIL_HOME/packs/node_modules`: `rerail-pack-<id>` and `@<scope>/rerail-pack-<id>`, Rerail's own under
 * `@neralabs`). Core ships no packs. The installed files are the rules (docs/rule-packs.md, "Where a pack's rules
 * live"): nothing copies them into the database, which names packs and rules by id. Each pack is checked on its own,
 * and one that fails a check is reported in `skipped` and left out while the others load.
 */
import { createHash } from "node:crypto";
import { readFileSync, type Dirent } from "node:fs";
import { basename, dirname, extname, join, resolve } from "node:path";
import semver from "semver";
import { shellWord } from "../command-line.js";
import { sentence } from "../diagnostics/sentence.js";
import { CodeRuleCompileError, EngineUnavailableError, readsLeftOutToken, relationalRulesOff, storableCodeRule } from "../code-rule/code-rule-compile.js";
import type { CodeRule } from "../code-rule/code-rule-schema.js";
import { describeRerailRules, rerailRuleFiles } from "./rerail-rules/rerail-rule.js";
import { PACKAGE_ROOT, RERAIL_PACKAGE_NAME } from "../package-root.js";
import { compareDeterministicStrings, ruleDocumentDigest, stableJsonText } from "../stable-json.js";
import { CURRENT_LINK, defaultRerailHome } from "../storage/rerail-home.js";
import { ruleFileDigest, ruleFilesGeneration } from "../rr/rr-rule-reads.js";
import { diskRuleFileReads, ruleFileReads, type RuleFileReads } from "./watch/rule-file-reads.js";
import { packCoreRange, packInstallReason, type RuleCatalog, type SkippedRulePack } from "./repository-model.js";
import {
  compareRulePacks,
  mergedPackSuccessor,
  PackSchemaError,
  packIdOfPackage,
  readRulePack,
  RERAIL_PUBLISHER,
  RULE_PACK_PACKAGE_NAME,
  rulePackPublisher,
  RulePackBeingReadError,
  type LeftOutPackRule,
  type LoadedRulePack,
  type RulePack,
  type RulePackLocalSource,
} from "./rule-packs.js";
import { packCompileChecks, type PackCompileChecks, type PackVerdict } from "./pack-compile-checks.js";
import { readRuleFileText } from "./rule-documents.js";
import { engineRegexIssues } from "./rule-regexes.js";
import type { ConversationRule } from "./rule-schema.js";
import type { RuleDocument } from "./rule-store.js";

/** In the Rerail home: the npm prefix rule packs are installed into. */
export const INSTALLED_PACKS_DIR = "packs";

/** The npm prefix packs are installed into: `$RERAIL_HOME/packs`. */
export function installedPacksPrefix(home: string = defaultRerailHome()): string {
  return join(home, INSTALLED_PACKS_DIR);
}

/**
 * Every pack package's directory in the prefix's own `node_modules`, by package name: `rerail-pack-<id>` and
 * `@<scope>/rerail-pack-<id>`, whoever publishes them and however npm put them there (a dependency of another package
 * is hoisted beside the ones the person installed). Only the prefix's own `node_modules` is read, so one version of a
 * package is there at a time.
 */
export function packDirectoriesOnDisk(home: string = defaultRerailHome(), reads: RuleFileReads = diskRuleFileReads()): string[] {
  return installedPackages(home, reads).directories;
}

/** A pack recorded at a version can still be a link or junction. Keep that fact from the directory read. */
function installedPackages(home: string, reads: RuleFileReads) {
  const modules = join(installedPacksPrefix(home), "node_modules");
  const linked = new Set<string>();
  if (!exists(modules, reads)) return { directories: [], linked };
  const packages = namesIn(modules, reads).flatMap(entry => {
    if (!entry.name.startsWith("@")) return [{ name: entry.name, linked: entry.isSymbolicLink() }];
    if (!entry.isDirectory()) return [];
    return namesIn(join(modules, entry.name), reads).map(child => ({
      name: `${entry.name}/${child.name}`, linked: child.isSymbolicLink(),
    }));
  });
  const directories = packages.filter(pack => RULE_PACK_PACKAGE_NAME.test(pack.name))
    .sort((a, b) => compareDeterministicStrings(a.name, b.name)).map(pack => {
      if (pack.linked) linked.add(pack.name);
      return join(modules, pack.name);
    });
  return { directories, linked };
}

/** Whether something is at `path`, through a link too (`existsSync`). */
function exists(path: string, reads: RuleFileReads): boolean {
  try {
    reads.stat(path);
    return true;
  } catch {
    return false;
  }
}

/** Every entry of the folder at `path` (`readdirSync`'s, with no bound). */
const namesIn = (path: string, reads: RuleFileReads): readonly Dirent[] => reads.list(path, Number.MAX_SAFE_INTEGER).entries;

/** The packs folder's own `package.json`, which npm writes as it installs: the list of what the person installed. */
const recordFile = (home: string): string => join(installedPacksPrefix(home), "package.json");

/**
 * The pack packages the person installed, each with the spec npm recorded: what the prefix's `package.json` lists.
 * `problem` says why that list could not be read, when it could not (lost or broken), and the list is then empty.
 */
function readRecorded(home: string): { readonly dependencies: ReadonlyMap<string, string>; readonly problem?: string | undefined } {
  const { value: manifest, problem } = readList(recordFile(home));
  const dependencies = typeof manifest === "object" && manifest !== null && "dependencies" in manifest ? manifest.dependencies : undefined;
  if (typeof dependencies !== "object" || dependencies === null) return { dependencies: new Map(), problem };
  return { dependencies: new Map(Object.entries(dependencies).flatMap(([name, spec]) => (typeof spec === "string" ? [[name, spec] as const] : []))) };
}

/**
 * The JSON value of the list of installed packs at `file`, or, with no value (`JSON.parse` never gives undefined), the
 * problem that kept it from being read. A list that is no JSON gets a fixed reason: the parser's message quotes the
 * list's characters around where it stopped (a package's name, the folder or tarball a pack came from), and the reason
 * goes to `daemon.log`, `rerail packs list`, `GET /api/rule-packs` and `rerail support-bundle`'s file. A file that
 * cannot be read keeps its own error's message, which quotes none of its text.
 */
function readList(file: string): { readonly value: unknown; readonly problem?: string } {
  let text: string;
  try {
    text = readFileSync(file, "utf8");
  } catch (error) {
    const missing = (error as NodeJS.ErrnoException).code === "ENOENT";
    return { value: undefined, problem: missing ? `${file} is missing` : `${file} cannot be read: ${error instanceof Error ? error.message : String(error)}` };
  }
  try {
    return { value: JSON.parse(text) as unknown };
  } catch {
    return { value: undefined, problem: `${file} cannot be read: it is no JSON` };
  }
}

function recordedDependencies(home: string): ReadonlyMap<string, string> {
  return readRecorded(home).dependencies;
}

/**
 * Each installed pack's directory: the packs on disk (`packDirectoriesOnDisk`) the person installed, which the
 * prefix's `package.json` lists. A pack npm put there only as another package's dependency is never read, so no
 * package brings in a pack, or a package name, the person did not ask for.
 */
export function installedPackDirectories(home: string = defaultRerailHome()): string[] {
  const recorded = recordedDependencies(home);
  return packDirectoriesOnDisk(home).filter(directory => recorded.has(installedPackageName(directory)));
}

/**
 * The packs on disk that `installedPackDirectories` does not read, each left out with why, so `rerail packs list` tells
 * a pack npm brought in as another's dependency, or a list of installed packs that was lost, from no packs at all.
 */
function unrecordedPacks(home: string): SkippedRulePack[] {
  const { dependencies, problem } = readRecorded(home);
  return packDirectoriesOnDisk(home).filter(directory => !dependencies.has(installedPackageName(directory))).map(directory => {
    const add = `\`rerail packs add ${installedPackageName(directory)}\` installs it as yours`;
    return skippedPack(directory, problem === undefined
      ? `it is not in ${recordFile(home)}, the list of packs you installed (npm also puts there a pack another package needs); ${add}`
      : `${problem}, so Rerail cannot tell which packs you installed; ${add}`);
  });
}

/** A tarball npm installs from (`.tgz`, `.tar.gz`, `.tar`), as against a folder. */
const TARBALL = /\.(?:tgz|tar\.gz|tar)$/iu;

/**
 * The folder or tarball each installed pack came from, by its directory, for the packs npm recorded as `file:<path>`
 * (`rerail packs add <folder | tarball>`): every other pack came from the registry.
 */
export function localSources(home: string, directories: readonly string[]): ReadonlyMap<string, RulePackLocalSource> {
  const recorded = recordedDependencies(home);
  const prefix = installedPacksPrefix(home);
  return new Map(directories.flatMap(directory => {
    const spec = recorded.get(installedPackageName(directory));
    if (spec === undefined || !spec.startsWith("file:")) return [];
    const path = resolve(prefix, spec.slice("file:".length));
    return [[directory, { kind: TARBALL.test(path) ? "tarball" : "folder", path }] as const];
  }));
}

/** The package an installed pack's directory holds: `…/node_modules/@acme/rerail-pack-sql` → `@acme/rerail-pack-sql`. */
export function installedPackageName(directory: string): string {
  const scope = basename(dirname(directory));
  return scope.startsWith("@") ? `${scope}/${basename(directory)}` : basename(directory);
}

/**
 * The package npm installed into `directory` when it is a `node_modules` package folder (`…/node_modules/<name>` or
 * `…/node_modules/@<scope>/<name>`): the name npm installed it under, which its `package.json` must repeat. Undefined
 * for any other folder, such as a Rerail checkout's `packs/<id>/`.
 */
function installedAs(directory: string): string | undefined {
  const parent = dirname(directory);
  if (basename(parent) === "node_modules") return basename(directory);
  return basename(parent).startsWith("@") && basename(dirname(parent)) === "node_modules" ? installedPackageName(directory) : undefined;
}

/**
 * The package that publishes the pack in `directory`, as far as it can be trusted: the name npm installed it under,
 * else its `package.json`'s name (`packageName`), for a folder outside `node_modules`.
 */
function trustedPackageName(directory: string, packageName: string | null): string | null {
  return installedAs(directory) ?? packageName;
}

/** The version in `package.json` at `root`, when it is core's. */
function coreVersionAt(root: string): string | undefined {
  try {
    const manifest = JSON.parse(readFileSync(join(root, "package.json"), "utf8")) as unknown;
    if (typeof manifest !== "object" || manifest === null || !("name" in manifest) || !("version" in manifest)) return undefined;
    return manifest.name === RERAIL_PACKAGE_NAME && typeof manifest.version === "string" ? manifest.version : undefined;
  } catch {
    return undefined;
  }
}

/**
 * Which file is at `path` and when it last changed (`-` when nothing is there), read from the disk: making another core
 * active points `current` at another file (another device, number or change time), and an edit in place moves its
 * times and size.
 */
function manifestStamp(path: string): string {
  try {
    const info = diskRuleFileReads().stat(path);
    return `${info.dev}:${info.ino}:${info.size}:${info.mtimeMs}:${info.ctimeMs}`;
  } catch {
    return "-";
  }
}

let runningVersion: string | undefined;

/**
 * The version of the core that is running: this package's own `package.json`, however it was launched (npx, a
 * `rerail config install` prefix, the managed install, an in-tree build). A repository's `core` range, and the packs a
 * checkout or a scan declares, are checked against it by default (`rerail config check` and `migrate`, the channel
 * floor, a scan's packs), not against the managed install, which may be another version (decision 0807). What shows
 * the managed daemon's sessions (`rerail packs`, set-up) passes `managedCoreVersion(home)` itself.
 */
export function runningCoreVersion(): string {
  if (runningVersion !== undefined) return runningVersion;
  const version = coreVersionAt(PACKAGE_ROOT);
  if (version === undefined) throw new Error(`${PACKAGE_ROOT}/package.json is not ${RERAIL_PACKAGE_NAME}'s`);
  runningVersion = version;
  return version;
}

/** The managed core version as last read: the path of `current`'s manifest, its stamp, and the version. */
interface CoreReading {
  readonly current: string;
  readonly stamp: string;
  readonly version: string;
}

let coreReading: CoreReading | undefined;

/**
 * The managed install's core version (`$RERAIL_HOME/current`), which the daemon runs and the home's installed packs
 * must fit; the running core's (`runningCoreVersion`) for a home with no managed install. A coding agent's extension
 * may run an older package than the managed one after an update. Each call stamps `current`'s manifest (one `stat`)
 * and reads it again only when the stamp moved, so a hook that asks at each check reads no file while no core is made
 * active.
 */
export function managedCoreVersion(home: string = defaultRerailHome()): string {
  const current = join(home, CURRENT_LINK, "package.json");
  const stamp = manifestStamp(current);
  if (coreReading?.current === current && coreReading.stamp === stamp) return coreReading.version;
  const version = coreVersionAt(join(home, CURRENT_LINK)) ?? runningCoreVersion();
  coreReading = { current, stamp, version };
  return version;
}

export interface RuleCatalogOptions {
  /** Skip a pack whose core range (`peerDependencies["@neralabs/rerail"]`) excludes this core version. */
  readonly coreVersion?: string;
  /**
   * Skip a pack with a code rule the engine rejects. A rule refused only as `language-not-supported` loads and stays
   * inactive; one that reads a token parsed files leave out loads and is listed in `notRun`. Without the native engine
   * nothing is compiled here; the checkout catalog quarantines such rules.
   */
  readonly compile?: boolean;
  /**
   * With `compile`, verdicts kept from earlier reads: a pack with one is not compiled again, and one compiled adds its
   * own. With or without it, the engine's kept readings of the packs' `.rerail` rules answer for those unchanged.
   */
  readonly compileChecks?: PackCompileChecks;
  /** The folder or tarball a pack directory was installed from, where it was (`localSources`). */
  readonly localSources?: ReadonlyMap<string, RulePackLocalSource>;
  /**
   * The pack directories a repository keeps (a `path` entry of its configuration). Their core range is checked as
   * semver reads it and nothing more ({@link repositoryPackCoreProblem}): no newer version of such a pack exists to
   * update to, and the engine has read every one of its rules against this core by the time its range is checked.
   */
  readonly repositoryPacks?: ReadonlySet<string>;
}

/**
 * The oldest core release whose `.rerail` rule packs this engine loads: 0.3.0 made breaking changes to the `.rerail`
 * language (declared cross-file placement, typed `doc`/`place`/`line`/`token` columns, explicit guest relations, and
 * removal of legacy line helpers). Earlier packs published open ranges (`>=0.2.3-0`), so semver alone admits 0.3.0
 * even though this engine refuses their rules.
 */
export const RERAIL_PACK_CORE_FLOOR = "0.3.0";

/** Whether `range` admits a Rerail core older than `RERAIL_PACK_CORE_FLOOR` (a pack targeting pre-0.3.0 `.rerail`). */
export function admitsPreBreakingCore(range: string): boolean {
  return semver.validRange(range) !== null && semver.intersects(range, `<${RERAIL_PACK_CORE_FLOOR}-0`, { includePrerelease: true });
}

/** Whether `coreVersion` is at or past `RERAIL_PACK_CORE_FLOOR` (including its prereleases). */
export function atOrPastBreakingCore(coreVersion: string): boolean {
  return semver.valid(coreVersion) !== null && semver.gte(coreVersion, `${RERAIL_PACK_CORE_FLOOR}-0`);
}

/** Why a `.rerail` pack carrying pre-0.3.0 `range` cannot load in this Rerail, in words for the person. */
function preBreakingCoreProblem(range: string): string {
  return `it was written for an earlier Rerail (${range}) before ${RERAIL_PACK_CORE_FLOOR}'s rule-language changes; \`rerail packs update\` installs a ${RERAIL_PACK_CORE_FLOOR}+ pack`;
}

/**
 * The command that migrates a repository to the running Rerail, run in one of its checkouts: it ports its `.rerail`
 * rules, its repository packs' among them, and widens a repository pack's core range that leaves this Rerail out.
 */
export const MIGRATE_COMMAND = "rerail migrate";

/**
 * Why a repository pack's `.rerail` rule the engine refused (`engineSays`) cannot load, when its `range` admits a core
 * before 0.3.0's rule-language changes: the rule was written for that language, and the repository ports it.
 */
function preBreakingRepositoryRuleProblem(range: string, engineSays: string): string {
  return `its package.json says it is for Rerail ${range}, from before ${RERAIL_PACK_CORE_FLOOR}'s rule-language changes, and this Rerail cannot read one of its rules: ${engineSays}. Run \`${MIGRATE_COMMAND}\` in this repository to port its .rerail rules to this Rerail`;
}

/** `version`'s release, without a prerelease or build, as the lowest bound of a range admitting its prereleases: `0.3.4-0`. */
const releaseFloor = (version: string): string => {
  const parsed = semver.parse(version);
  return parsed === null ? version : `${parsed.major}.${parsed.minor}.${parsed.patch}-0`;
};

/**
 * Why core `coreVersion` cannot load a pack a repository keeps whose `package.json` names core `range`, or undefined
 * when it can. The range alone decides, as semver reads it (prereleases included): a range that admits this core
 * loads the pack, whichever releases before it the range admits too, since the engine has read each of its rules
 * against this core; a pack with no `package.json` sets no bound. A range whose lowest version is past this core says
 * the pack needs a newer Rerail, which `rerail update` installs; one that leaves this core out otherwise, or is no
 * range, is widened by `rerail migrate` ({@link widenedRepositoryPackRange}).
 */
export function repositoryPackCoreProblem(range: string | undefined, coreVersion: string): string | undefined {
  if (range === undefined) return undefined;
  if (semver.validRange(range) === null) {
    return `its package.json names Rerail ${JSON.stringify(range)}, which is no version range. Write the range of Rerail versions its rules run on there, or run \`${MIGRATE_COMMAND}\` in this repository, which writes "${widenedRepositoryPackRange(range, coreVersion)}"`;
  }
  if (satisfiesCoreRange(coreVersion, range)) return undefined;
  if (isOlderThanCoreRange(coreVersion, range)) return `it needs a newer Rerail (${range}) than this one (${coreVersion}); \`rerail update\` installs the newest`;
  return `its package.json says it is for Rerail ${range}, and this Rerail is ${coreVersion}. Run \`${MIGRATE_COMMAND}\` in this repository: it widens the range to "${widenedRepositoryPackRange(range, coreVersion)}", which keeps every release it admits now, and ports the pack's .rerail rules to this Rerail`;
}

/**
 * The core range a repository pack's `package.json` should name so core `coreVersion` loads it, keeping every release
 * `range` admits: undefined when `range` already admits `coreVersion`, names no bound, or needs a newer Rerail (a
 * rewrite must never hide that). A range every version of which is older than `coreVersion` becomes `>=` its lowest
 * version, admitting that one and every later one; a range with versions on both sides of `coreVersion` keeps them,
 * with `|| >=` this release added. A range that is no range becomes `>=` this release.
 */
export function widenedRepositoryPackRange(range: string | undefined, coreVersion: string): string | undefined {
  if (range === undefined) return undefined;
  if (semver.validRange(range) === null) return `>=${releaseFloor(coreVersion)}`;
  if (satisfiesCoreRange(coreVersion, range) || isOlderThanCoreRange(coreVersion, range)) return undefined;
  const lowest = semver.minVersion(range);
  if (lowest === null) return `>=${releaseFloor(coreVersion)}`;
  return semver.gtr(coreVersion, range, { includePrerelease: true }) ? `>=${lowest.version}` : `${range} || >=${releaseFloor(coreVersion)}`;
}

/** Whether `loaded` ships at least one rule written in `.rerail`. */
const shipsRerailRules = (loaded: LoadedRulePack): boolean => loaded.documents.some(document => document.kind === "rerail");

/** Whether `coreVersion` satisfies the semver `range` (prereleases included), as packs and repository manifests check it. */
export function satisfiesCoreRange(coreVersion: string, range: string): boolean {
  return semver.validRange(range) !== null && semver.satisfies(coreVersion, range, { includePrerelease: true });
}

/** Whether `coreVersion` is strictly older than the lowest version in the valid semver `range` (prereleases included). */
export function isOlderThanCoreRange(coreVersion: string, range: string): boolean {
  return semver.validRange(range) !== null && semver.ltr(coreVersion, range, { includePrerelease: true });
}

/**
 * Why a core `version` outside `range` cannot load a pack, in words for the person: which Rerail the pack is for, and
 * what to do when theirs is the older one.
 */
function coreRangeProblem(range: string | undefined, version: string): string {
  if (range === undefined) return `its package.json does not say which versions of Rerail it is for`;
  if (isOlderThanCoreRange(version, range)) {
    return `it needs a newer Rerail (${range}) than this one (${version}); \`rerail update\` installs the newest`;
  }
  return `it is for Rerail ${range}, and this Rerail is ${version}`;
}

/**
 * Why `loaded` cannot join a catalog whose loaded packs `holders` names by pack id (each one's package name, else its
 * directory), whose rules `owner` maps to their pack's id, and whose pack ids `reserved` keeps for Rerail's own packs
 * that are installed but left out (each one's package name), or undefined.
 */
function packProblem(
  loaded: LoadedRulePack,
  directory: string,
  claims: { readonly holders: ReadonlyMap<string, string>; readonly owner: ReadonlyMap<string, string>; readonly reserved: ReadonlyMap<string, string> },
  options: RuleCatalogOptions,
): { readonly reason: string; readonly coreRange?: true } | undefined {
  const { pack, packageJson } = loaded;
  const { holders, owner, reserved } = claims;
  // A package.json that names another package than npm installed would borrow that package's publisher and precedence.
  const as = installedAs(directory);
  if (as !== undefined && packageJson?.name !== as) return { reason: `it is installed as ${as}, but its package.json names ${packageJson?.name ?? "no package"}` };
  const holder = holders.get(pack.id);
  if (holder !== undefined) return { reason: `pack id ${pack.id} is taken by ${holder}` };
  // Repositories add packs by id: while Rerail's own pack for an id is installed, no other pack runs in its place.
  const keeper = reserved.get(pack.id);
  if (keeper !== undefined && pack.publisher !== RERAIL_PUBLISHER) return { reason: `pack id ${pack.id} is kept for ${keeper}, which is installed but left out` };
  if (options.coreVersion !== undefined && options.repositoryPacks?.has(directory) === true) {
    const problem = repositoryPackCoreProblem(packageJson?.peerDependencies[RERAIL_PACKAGE_NAME], options.coreVersion);
    if (problem !== undefined) return { reason: problem, coreRange: true };
  } else if (options.coreVersion !== undefined) {
    if (packageJson === undefined) return { reason: `pack ${pack.id} has no package.json naming the core versions it fits` };
    const range = packageJson.peerDependencies[RERAIL_PACKAGE_NAME];
    if (range === undefined || !satisfiesCoreRange(options.coreVersion, range)) return { reason: coreRangeProblem(range, options.coreVersion), coreRange: true };
    if (pack.localSource === undefined && atOrPastBreakingCore(options.coreVersion) && shipsRerailRules(loaded) && admitsPreBreakingCore(range)) return { reason: preBreakingCoreProblem(range), coreRange: true };
  }
  const clash = ruleClash(pack, holders, owner);
  return clash === undefined ? undefined : { reason: clash };
}

/**
 * Why `pack` cannot load beside the packs whose rules `owner` maps to their pack's id (`holders` naming each), when one
 * of its rule ids is taken: for a retired pack of Rerail's own beside the pack its rules moved into, that it is replaced.
 */
function ruleClash(pack: RulePack, holders: ReadonlyMap<string, string>, owner: ReadonlyMap<string, string>): string | undefined {
  const taken = pack.rules.find(rule => owner.has(rule.id));
  if (taken === undefined) return undefined;
  const into = owner.get(taken.id)!;
  if (pack.packageName !== null && mergedPackSuccessor(pack.packageName) === into) {
    return `its rules are in the ${into} pack now, which replaces it; \`rerail packs update\` removes it`;
  }
  return `rule ${taken.id} is already in ${holders.get(into)}`;
}

/**
 * The order packs claim their pack id and rule ids in, so which of two clashing packs loads never depends on where
 * they were found: Rerail's own first, then by package name. Packs without a package keep the order they were given.
 */
function comparePackPrecedence(left: LoadedRulePack, right: LoadedRulePack): number {
  const rank = ({ pack }: LoadedRulePack): number => (pack.publisher === RERAIL_PUBLISHER ? 0 : 1);
  return rank(left) - rank(right) || compareDeterministicStrings(left.pack.packageName ?? "", right.pack.packageName ?? "");
}

/** What the engine says of one rule of a pack: it leaves the pack out, with why, or it loads but never runs. */
type EngineRefusal = { readonly leavesPackOut: string } | { readonly notRun: true };

/** Why the engine refuses conversation rule `rule`'s patterns, or undefined. */
function conversationRefusal(rule: ConversationRule): EngineRefusal | undefined {
  // Internal testing: conversation rules in a pack, as every conversation rule (docs/internal-testing.md).
  const [issue] = engineRegexIssues(rule);
  return issue === undefined ? undefined : { leavesPackOut: `${issue.path.join(".")} ${issue.message}` };
}

/**
 * What the engine says of code rule `rule`, or undefined when it compiles. Two refusals are no problem of the pack. A
 * code rule reading a token a tape may leave out (`readsLeftOutToken`) is an older pack's form this engine no longer
 * answers: `notRun`, so its pack loads and the catalog lists the rule as not run. A `relational` clause waits for its
 * experiment (`relationalRulesOff`): its pack loads, and the live catalog skips that rule alone and reports it with the
 * reason, as it does every rule that fails to compile when it loads.
 */
function codeRuleRefusal(rule: CodeRule): EngineRefusal | undefined {
  try {
    storableCodeRule(rule);
    return undefined;
  } catch (error) {
    if (!(error instanceof CodeRuleCompileError)) throw error;
    if (readsLeftOutToken(error.reason)) return { notRun: true };
    return error.reason === relationalRulesOff(rule) ? undefined : { leavesPackOut: error.reason };
  }
}

/**
 * Whether the engine rejects `document`, or undefined; throws `EngineUnavailableError` without the engine. A code rule
 * must compile; a conversation rule's patterns must be ones the engine accepts, so a bad pattern leaves the pack out
 * here, in the engine's own words, rather than failing a session when it loads the rule. A `.rerail` rule was read and
 * checked by the engine when its pack was read (`readRulePack`), which fails for one the engine refuses.
 */
function engineRefusal(document: RuleDocument): EngineRefusal | undefined {
  switch (document.kind) {
    case "conversation": return conversationRefusal(document.rule);
    case "code": return codeRuleRefusal(document.rule);
    case "rerail": return undefined;
  }
}

/**
 * The engine's verdict on `loaded` (`engineRefusal`): why its first rule the engine rejects leaves the pack out, and the
 * rules it loads without running.
 * A published pack passed the engine of the core it was released with, so on a person's machine a rule that does not
 * compile almost always means their Rerail is older than the pack: the reason says so before the engine's own words.
 */
function compileVerdict(loaded: LoadedRulePack, coreVersion: string | undefined): PackVerdict {
  const rerail = coreVersion === undefined ? "this Rerail" : `this Rerail (${coreVersion})`;
  const notRun: string[] = [];
  for (const document of loaded.documents) {
    const engineSays = engineRefusal(document);
    if (engineSays === undefined) continue;
    if ("notRun" in engineSays) {
      notRun.push(document.rule.id);
      continue;
    }
    const problem = `${rerail} cannot run its rule ${document.rule.id}, so the pack may need a newer Rerail (\`rerail update\` installs the newest). The engine says: ${engineSays.leavesPackOut}`;
    return { problem, notRun: [] };
  }
  return { problem: null, notRun };
}

/** {@link compileVerdict}, from the verdict `options.compileChecks` kept on this pack's content when there is one. */
function checkedCompileVerdict(loaded: LoadedRulePack, options: RuleCatalogOptions): PackVerdict {
  const { compileChecks: checks, coreVersion } = options;
  if (checks === undefined) return compileVerdict(loaded, coreVersion);
  // The core version is in the key because the reason names it.
  const packKey = `${coreVersion ?? "-"} ${catalogDigest([loaded])}`;
  const kept = checks.verdict(packKey);
  if (kept !== undefined) return kept;
  const verdict = compileVerdict(loaded, coreVersion);
  checks.record(packKey, verdict);
  return verdict;
}

/**
 * Why this Rerail does not run a rule of `pack` it lists in `notRun`, in words for the person: the pack's next version
 * runs it again.
 */
export function notRunReason(pack: { readonly name: string; readonly version: string | null }): string {
  const which = pack.version === null ? pack.name : `${pack.name} ${pack.version}`;
  return `This Rerail no longer runs the rule as ${which} writes it: it tests a token that parsed files now leave out. The pack's next version runs it again.`;
}

/** The loaded packs with rules this Rerail does not run (`notRun`), and how many, whether those rules start on or off. */
export function packsWithRulesNotRun(catalog: RuleCatalog): { readonly name: string; readonly version: string | null; readonly ruleCount: number }[] {
  return [...catalog.packs.values()].flatMap(pack => {
    const ruleCount = pack.rules.filter(rule => catalog.notRun.has(rule.id)).length;
    return ruleCount === 0 ? [] : [{ name: pack.name, version: pack.version, ruleCount }];
  });
}

/**
 * Why core `coreVersion` is outside the core range the pack in `directory` names, or undefined when it is inside, the
 * pack names none, or no version is given. Read from `package.json` alone, so it answers for a pack whose `pack.json` or
 * rule documents this core cannot read: a pack made for a newer Rerail, which is then told so and not shown the
 * schema's refusal of what it does not know.
 */
function unreadCoreRangeProblem(directory: string, coreVersion: string | undefined, errorMessage?: string, repository = false, localSource?: RulePackLocalSource): string | undefined {
  if (coreVersion === undefined) return undefined;
  let range: unknown;
  try {
    const manifest = JSON.parse(readRuleFileText(join(directory, "package.json"))) as { peerDependencies?: Record<string, unknown> } | null;
    range = manifest?.peerDependencies?.[RERAIL_PACKAGE_NAME];
  } catch {
    return undefined;
  }
  if (typeof range !== "string" || semver.validRange(range) === null) return undefined;
  if (!satisfiesCoreRange(coreVersion, range)) return repository ? repositoryPackCoreProblem(range, coreVersion) : coreRangeProblem(range, coreVersion);
  // A 0.2.x pack published with an open range (`>=0.2.3-0`) whose `.rerail` rules this 0.3.0 engine refuses: tell the
  // person it predates 0.3.0's rule-language changes rather than showing raw compiler diagnostics. Never mislabel a
  // runner timeout, memory stop, or child-process failure as a pre-0.3.0 rule-language mismatch.
  if (
    errorMessage !== undefined
    && /\.rerail the engine refuses:/u.test(errorMessage)
    && !/(?:was stopped past its|did not finish reading it|it was not read|deadline|memory|child process)/iu.test(errorMessage)
    && admitsPreBreakingCore(range)
    && localSource === undefined
  ) {
    return repository ? preBreakingRepositoryRuleProblem(range, errorMessage) : preBreakingCoreProblem(range);
  }
  return undefined;
}

/**
 * What a skipped pack's `package.json` says about it, as far as it can be read, named by the package npm installed it
 * as where there is one: a package.json naming another package is not taken at its word.
 */
function skippedPack(path: string, reason: string): SkippedRulePack {
  let packageName: string | null = null;
  let version: string | null = null;
  try {
    const manifest = JSON.parse(readRuleFileText(join(path, "package.json"))) as unknown;
    if (typeof manifest === "object" && manifest !== null) {
      if ("name" in manifest && typeof manifest.name === "string") packageName = manifest.name;
      if ("version" in manifest && typeof manifest.version === "string") version = manifest.version;
    }
  } catch {
    // A pack without a readable package.json is reported by its path alone.
  }
  return { path, packageName: installedAs(path) ?? packageName, version, reason };
}

function installReasonOf(coreRange: string | undefined, error: unknown, localSource?: RulePackLocalSource): { [packInstallReason]?: string } {
  if (coreRange === undefined && error instanceof PackSchemaError) return { [packInstallReason]: error.installReason };
  if (localSource !== undefined) return { [packInstallReason]: coreRange ?? (error instanceof Error ? error.message : String(error)) };
  return {};
}

/**
 * Changes whenever a pack is added, removed, changes version or package, or any of its rule documents or `pack.json`
 * changes.
 */
export function catalogDigest(packs: readonly LoadedRulePack[]): string {
  const hash = createHash("sha256");
  for (const { pack, packJson, documents } of packs) {
    hash.update(`pack\0${pack.id}\0${String(pack.packageName)}\0${String(pack.version)}\0${stableJsonText(packJson) ?? ""}\n`);
    const digests = documents.map(document => [document.rule.id, ruleDocumentDigest(document)] as const)
      .sort(([left], [right]) => compareDeterministicStrings(left, right));
    for (const [id, digest] of digests) hash.update(`rule\0${id}\0${digest}\n`);
  }
  return `sha256:${hash.digest("hex")}`;
}

/**
 * {@link checkedCompileVerdict} while `engine.compile` holds. Without the engine nothing compiles: the first pack to
 * find that turns `engine.compile` off, so the packs after it are not asked either.
 */
function engineVerdict(loaded: LoadedRulePack, options: RuleCatalogOptions, engine: { compile: boolean }): PackVerdict {
  const unchecked = { problem: null, notRun: [] };
  if (!engine.compile) return unchecked;
  try {
    return checkedCompileVerdict(loaded, options);
  } catch (error) {
    if (!(error instanceof EngineUnavailableError)) throw error;
    engine.compile = false;
    return unchecked;
  }
}

/** What the catalog makes of an individually checked pack's rules ({@link perRulePackVerdict}). */
interface PerRulePackVerdict {
  /** The pack without the rules left out. */
  readonly loaded: LoadedRulePack;
  /** Each rule left out, with its document's path and why. */
  readonly leftOut: readonly LeftOutPackRule[];
  /** Never a problem: what the engine refuses is in `leftOut`. */
  readonly verdict: PackVerdict;
}

/** The path of the document `pack.json` lists for rule `ruleId` of the pack in `directory`, else the directory. */
function listedDocumentPath(loaded: LoadedRulePack, directory: string, ruleId: string): string {
  const rules = (loaded.packJson as { rules?: unknown } | null)?.rules;
  const listed = Array.isArray(rules) ? (rules as Array<{ id?: unknown; document?: unknown }>).find(rule => rule.id === ruleId)?.document : undefined;
  return typeof listed === "string" ? join(directory, ...listed.split("/")) : directory;
}

/**
 * The rules of `loaded`, retained in a repository or installed from a local source, judged one by one: a
 * rule the engine refuses (`engineRefusal`, while `engine.compile` holds) is left out beside those `readRulePack` left
 * out, and the pack loads with the others. A rule the engine loads without running is in `notRun`, as in any pack.
 */
function perRulePackVerdict(loaded: LoadedRulePack, directory: string, options: RuleCatalogOptions, engine: { compile: boolean }): PerRulePackVerdict {
  const leftOut: LeftOutPackRule[] = [...loaded.leftOut ?? []];
  // Most local packs load whole. Reuse the persisted compile verdict instead of recompiling every JSON rule at
  // every CLI/daemon start; only a refused pack needs the per-rule pass to keep its readable rules running.
  const whole = engineVerdict(loaded, options, engine);
  if (whole.problem === null) return { loaded, leftOut, verdict: whole };
  const notRun: string[] = [];
  const refused = new Set<string>();
  const rerail = options.coreVersion === undefined ? "this Rerail" : `this Rerail (${options.coreVersion})`;
  for (const document of engine.compile ? loaded.documents : []) {
    let says: EngineRefusal | undefined;
    try {
      says = engineRefusal(document);
    } catch (error) {
      if (!(error instanceof EngineUnavailableError)) throw error;
      engine.compile = false;
      break;
    }
    if (says === undefined) continue;
    if ("notRun" in says) {
      notRun.push(document.rule.id);
      continue;
    }
    refused.add(document.rule.id);
    leftOut.push({ ruleId: document.rule.id, path: listedDocumentPath(loaded, directory, document.rule.id), reason: `${rerail} cannot run rule ${document.rule.id} of pack ${loaded.pack.id}. The engine says: ${says.leavesPackOut}` });
  }
  const kept = refused.size === 0 ? loaded : {
    ...loaded,
    pack: { ...loaded.pack, rules: loaded.pack.rules.filter(rule => !refused.has(rule.id)) },
    documents: loaded.documents.filter(document => !refused.has(document.rule.id)),
    sources: new Map([...loaded.sources].filter(([id]) => !refused.has(id))),
  };
  return { loaded: kept, leftOut, verdict: { problem: null, notRun } };
}

/** A local install is repaired at its retained source, not by migrating the unrelated invoking repository. */
function localSourceProblem(reason: string, source: RulePackLocalSource): string {
  const command = `rerail packs add ${shellWord(process.platform === "win32" ? "powershell" : "posix", source.path)}`;
  return `${sentence(reason)} It was installed from the ${source.kind} ${source.path}; correct that source and reinstall with \`${command}\`.`;
}

/**
 * Why rule `left` of repository pack `pack` is left out, with what fixes it: a `.engine` newer than this engine is
 * fixed by `rerail update`; a `.rerail` rule of a pack whose range admits a Rerail before 0.3.0's rule-language changes
 * was written for that language, and `rerail migrate` ports it. Otherwise the engine's words say what to change.
 */
function leftOutRuleReason(left: LeftOutPackRule, pack: LoadedRulePack, coreVersion: string | undefined): string {
  const needsNewerEngine = /\.engine "[^"]*" requires Rerail engine/u.test(left.reason);
  const reason = needsNewerEngine ? `${left.reason}. \`rerail update\` installs the newest Rerail` : left.reason;
  if (pack.pack.localSource !== undefined) return localSourceProblem(reason, pack.pack.localSource);
  if (needsNewerEngine) return reason;
  const range = pack.packageJson?.peerDependencies[RERAIL_PACKAGE_NAME];
  if (extname(left.path) === ".rerail" && range !== undefined && coreVersion !== undefined && atOrPastBreakingCore(coreVersion) && admitsPreBreakingCore(range)) {
    return `${left.reason}. The pack's package.json says it is for Rerail ${range}, from before ${RERAIL_PACK_CORE_FLOOR}'s rule-language changes: run \`${MIGRATE_COMMAND}\` in this repository to port its .rerail rules to this Rerail`;
  }
  return left.reason;
}

/**
 * The catalog of the packs in `packDirectories`, read from disk on every call. Each pack is read and checked on its
 * own (`readRulePack`, its package name against the one npm installed it under, then the core range and the engine
 * with `options`). A pack that cannot be read and whose core range leaves this core out is skipped for its core range:
 * it was made for a newer Rerail, which is why this one cannot read it. Two packs may not share a pack id or a rule
 * id: Rerail's own pack loads and the other is skipped, and between two others the first by package name loads
 * (`comparePackPrecedence`), wherever each was found. While Rerail's own pack for an id is there but left out, no
 * other pack takes that id. A skipped pack is listed with its reason, in the order given, and the others load; one
 * skipped only while the daemon reads a `.rerail` document of it (`RulePackBeingReadError`) is marked `beingRead`.
 */
export function readRuleCatalog(packDirectories: readonly string[], options: RuleCatalogOptions = {}): RuleCatalog {
  const read: { at: number; directory: string; loaded: LoadedRulePack }[] = [];
  const skipped: { at: number; entry: SkippedRulePack }[] = [];
  const reserved = new Map<string, string>();
  // Rerail's own pack by the package it is installed as, so its id stays its own however it fails.
  const reserve = (directory: string, packageName: string | null): void => {
    const trusted = trustedPackageName(directory, packageName);
    const id = trusted === null ? undefined : packIdOfPackage(trusted);
    if (trusted !== null && id !== undefined && rulePackPublisher(trusted) === RERAIL_PUBLISHER && !reserved.has(id)) reserved.set(id, trusted);
  };
  // Retained file: provenance, not the installed copy's path, distinguishes local packs from published packages.
  const usesPerRuleChecks = (directory: string): boolean => options.repositoryPacks?.has(directory) === true || options.localSources?.has(directory) === true;
  packDirectories.forEach((directory, at) => {
    try {
      const loaded = readRulePack(directory, options.compileChecks?.describe ?? describeRerailRules, usesPerRuleChecks(directory));
      const localSource = options.localSources?.get(directory);
      read.push({ at, directory, loaded: localSource === undefined ? loaded : { ...loaded, pack: { ...loaded.pack, localSource } } });
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      const localSource = options.localSources?.get(directory);
      const coreRange = unreadCoreRangeProblem(directory, options.coreVersion, errorMessage, options.repositoryPacks?.has(directory) === true, localSource);
      const reason = localSource === undefined ? coreRange ?? errorMessage : localSourceProblem(coreRange ?? errorMessage, localSource);
      const entry = coreRange === undefined && error instanceof RulePackBeingReadError ? { ...skippedPack(directory, reason), beingRead: true as const } : skippedPack(directory, reason);
      reserve(directory, entry.packageName);
      skipped.push({ at, entry: { ...entry, ...installReasonOf(coreRange, error, localSource), ...(coreRange === undefined ? {} : { [packCoreRange]: true as const }) } });
    }
  });
  const loaded: LoadedRulePack[] = [];
  const holders = new Map<string, string>();
  const owner = new Map<string, string>();
  const notRun = new Map<string, string>();
  const engine = { compile: options.compile === true };
  for (const { at, directory, loaded: asRead } of read.sort((left, right) => comparePackPrecedence(left.loaded, right.loaded))) {
    // Repository and locally installed packs keep their readable rules, but their repair routes differ.
    const judged = usesPerRuleChecks(directory) ? perRulePackVerdict(asRead, directory, options, engine) : undefined;
    const pack = judged?.loaded ?? asRead;
    const claimed = packProblem(pack, directory, { holders, owner, reserved }, options);
    const verdict = claimed === undefined ? judged?.verdict ?? engineVerdict(pack, options, engine) : undefined;
    const problem = claimed?.reason ?? verdict?.problem ?? undefined;
    if (problem !== undefined) {
      reserve(directory, pack.pack.packageName);
      const localSource = claimed?.coreRange === true ? pack.pack.localSource : undefined;
      const reason = localSource === undefined ? problem : localSourceProblem(problem, localSource);
      skipped.push({
        at,
        entry: {
          ...skippedPack(directory, reason),
          ...(localSource === undefined ? {} : { [packInstallReason]: problem }),
          ...(claimed?.coreRange === true ? { [packCoreRange]: true as const } : {}),
        },
      });
      continue;
    }
    for (const left of judged?.leftOut ?? []) {
      skipped.push({ at, entry: { path: left.path, packageName: pack.pack.packageName, version: pack.pack.version, reason: leftOutRuleReason(left, pack, options.coreVersion) } });
    }
    holders.set(pack.pack.id, pack.pack.packageName ?? directory);
    for (const rule of pack.pack.rules) owner.set(rule.id, pack.pack.id);
    for (const id of verdict?.notRun ?? []) notRun.set(id, notRunReason(pack.pack));
    loaded.push(pack);
  }
  loaded.sort((left, right) => compareRulePacks(left.pack, right.pack));
  return {
    documents: new Map(loaded.flatMap(({ documents }) => documents.map(document => [document.rule.id, document] as const))),
    packs: new Map(loaded.map(({ pack }) => [pack.id, pack])),
    packOf: new Map(owner),
    sources: new Map(loaded.flatMap(({ sources }) => [...sources])),
    digest: catalogDigest(loaded),
    skipped: skipped.sort((left, right) => left.at - right.at).map(({ entry }) => entry),
    notRun,
  };
}

/** A file's modification time and size, or `-` when it cannot be read. */
function fileStamp(path: string, reads: RuleFileReads): string {
  try {
    const info = reads.stat(path);
    return `${info.mtimeMs}:${info.size}`;
  } catch {
    return "-";
  }
}

/**
 * A cheap stamp of what is installed and what checks it: changes when npm installs, removes or updates a pack, a pack's
 * files move, or another core version becomes active (its range decides which packs load). It does not see an edit to
 * a JSON rule document inside a pack linked from a folder (`rerail packs add <folder>`); touch its `pack.json` to
 * reload. An edit to a `.rerail` rule's files is seen by `rerailFilesUnchanged`.
 */
function installedStamp(home: string, directories: readonly string[], coreVersion: string, reads: RuleFileReads): string {
  const prefix = installedPacksPrefix(home);
  const lock = join(prefix, "node_modules", ".package-lock.json");
  const stampOf = (path: string): string => fileStamp(path, reads);
  return [home, coreVersion, stampOf(lock), stampOf(join(prefix, "package.json")), ...directories.flatMap(directory => [directory, stampOf(join(directory, "package.json")), stampOf(join(directory, "pack.json"))])].join("\0");
}

interface RerailFileStamp {
  readonly path: string;
  readonly mtimeMs: number;
  readonly size: number;
  readonly missing: boolean;
}

/** Whether every `.rerail` rule file of `catalog`, and every file it includes, still has the bytes the engine read. */
function rerailFilesAsRead(catalog: RuleCatalog, reads: RuleFileReads): boolean {
  return [...catalog.documents.values()].every(document => document.kind !== "rerail" || rerailRuleFiles(document.rule).every(file => ruleFileDigest(file.path, reads) === file.sha256));
}

/**
 * Every `.rerail` rule file and include of a catalog just read, with its modification time and size, checked against
 * the bytes the engine read: of every pack, a registry copy too, so a rule file edited in place reloads the catalog.
 * A file edited between the engine's read and the stamp would otherwise pin the older reading under the newer stamp;
 * then `undefined` is kept, and the next load reads the packs again.
 */
function readRerailFileStamps(catalog: RuleCatalog, reads: RuleFileReads): readonly RerailFileStamp[] | undefined {
  const paths = new Set([...catalog.documents.values()].flatMap(document => (document.kind === "rerail" ? rerailRuleFiles(document.rule).map(file => file.path) : [])));
  const entries = [...paths].map(path => rerailFileStamp(path, reads));
  return rerailFilesAsRead(catalog, reads) ? entries : undefined;
}

function rerailFileStamp(path: string, reads: RuleFileReads): RerailFileStamp {
  try {
    const { mtimeMs, size } = reads.stat(path);
    return { path, mtimeMs, size, missing: false };
  } catch {
    return { path, mtimeMs: -1, size: -1, missing: true };
  }
}

/** Whether every `.rerail` file kept in `entries` still has the same modification time, size, and presence on disk. */
function rerailFilesUnchanged(entries: readonly RerailFileStamp[] | undefined, reads: RuleFileReads): boolean {
  return entries !== undefined && entries.every(entry => {
    const now = rerailFileStamp(entry.path, reads);
    return now.missing === entry.missing && now.mtimeMs === entry.mtimeMs && now.size === entry.size;
  });
}

/**
 * The installed catalog as last loaded: the home it was read from, its stamps, the readings it was read with, and what
 * the rule file reads had seen when its stamps last matched (`seen`; undefined when the next load must stamp again).
 */
interface InstalledCatalog {
  readonly home: string;
  readonly coreVersion: string;
  readonly seen: number | undefined;
  readonly stamp: string;
  readonly rerailFiles: readonly RerailFileStamp[] | undefined;
  readonly readings: number;
  readonly catalog: RuleCatalog;
}

/**
 * The catalog last read, with what it was read from. This module is its one owner: `loadRuleCatalog` reads it again when
 * a pack is installed, removed or updated, the active core version changes, a pack link moves, or any `.rerail` rule
 * file or include changes (`stampsHold`).
 */
let installed: InstalledCatalog | undefined;

/**
 * Whether `kept` was read from `home` for `coreVersion`, and nothing it read changed since: no rule file the reads keep
 * (`seen`), and no reading (`ruleFilesGeneration`).
 */
function installedHolds(kept: InstalledCatalog, home: string, coreVersion: string, reads: RuleFileReads): boolean {
  return kept.home === home && kept.coreVersion === coreVersion && kept.seen === reads.seen && kept.readings === ruleFilesGeneration();
}

/** Whether `kept` still holds for `home`: the same stamps, and no reading landed since (`ruleFilesGeneration`). */
function stampsHold(kept: InstalledCatalog | undefined, home: string, stamp: string, reads: RuleFileReads): kept is InstalledCatalog {
  return kept?.home === home && kept.stamp === stamp && kept.readings === ruleFilesGeneration() && rerailFilesUnchanged(kept.rerailFiles, reads);
}

/**
 * The catalog read now from the packs of `home` the person installed, of those `packages` lists, with its stamps. Its
 * `.rerail` files are watched only from their stamp, after the read, so it is returned unstamped (`seen`) only once a
 * later load finds its stamps unchanged.
 */
function readInstalled(
  home: string,
  packages: ReturnType<typeof installedPackages>,
  { stamp, coreVersion }: Pick<InstalledCatalog, "stamp" | "coreVersion">,
  reads: RuleFileReads,
): InstalledCatalog {
  const recorded = recordedDependencies(home);
  const directories = packages.directories.filter(directory => recorded.has(installedPackageName(directory)));
  const readings = ruleFilesGeneration();
  const compileChecks = packCompileChecks(home);
  const catalog = readRuleCatalog(directories, { coreVersion, compile: true, compileChecks, localSources: localSources(home, directories) });
  compileChecks.save();
  const rerailFiles = readRerailFileStamps(catalog, reads);
  return { home, coreVersion, seen: undefined, stamp, rerailFiles, readings, catalog: { ...catalog, skipped: [...catalog.skipped, ...unrecordedPacks(home)] } };
}

/**
 * The catalog of the packs installed in the Rerail home `home`, checked against its active core and the engine. It is
 * read again whenever the installed packs, a `.rerail` rule's files or the active core change (`rerail packs add`,
 * `remove`, set-up installing them, `rerail update`), so a running daemon and every catalog built on it follow an
 * install without a restart;
 * otherwise each call returns the same one. A pack on disk the person did not install is left out with why
 * (`unrecordedPacks`), after those the catalog read. The engine's verdict on each pack is kept in the home
 * (`packCompileChecks`), so only a pack it has not seen under this engine is compiled. The stamps are taken through
 * the rule file reads (`ruleFileReads`): in the daemon, while its watch reports no change to anything they read and the
 * managed core version is the same (`managedCoreVersion`, which stamps the core's manifest from the disk at each call:
 * the home's top folder, where `current` is, is never watched), the last load's catalog is returned without stamping
 * a file.
 */
export function loadRuleCatalog(home: string = defaultRerailHome(), coreVersion: string = managedCoreVersion(home)): RuleCatalog {
  const reads = ruleFileReads();
  if (installed !== undefined && installedHolds(installed, home, coreVersion, reads)) return installed.catalog;
  const packages = installedPackages(home, reads);
  const stamp = [installedStamp(home, packages.directories, coreVersion, reads), ...packages.linked].join("\0");
  // A reading the daemon took off its thread landed since (`ruleFilesGeneration`): a rule left out as being read loads
  // now, and every catalog built on this one is read again with it.
  installed = stampsHold(installed, home, stamp, reads) ? { ...installed, seen: reads.seen } : readInstalled(home, packages, { stamp, coreVersion }, reads);
  return installed.catalog;
}
