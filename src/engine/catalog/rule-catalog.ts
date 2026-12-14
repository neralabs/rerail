/**
 * The rule catalog: every rule and pack Rerail can run, read from the packs installed in the Rerail home
 * (`$RERAIL_HOME/packs/node_modules`: `rerail-pack-<id>` and `@<scope>/rerail-pack-<id>`, Rerail's own under
 * `@neralabs`). Core ships no packs. The installed files are the rules (docs/rule-packs.md, "Where a pack's rules
 * live"): nothing copies them into the database, which names packs and rules by id. Each pack is checked on its own,
 * and one that fails a check is reported in `skipped` and left out while the others load.
 */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import semver from "semver";
import { CodeRuleCompileError, EngineUnavailableError, readsLeftOutToken, relationalRulesOff, storableCodeRule } from "../code-rule/code-rule-compile.js";
import type { CodeRule } from "../code-rule/code-rule-schema.js";
import { nativeTreeWatch, type TreeNotice, type TreeWatch } from "../code-rule/tree-watch.js";
import { checkoutRealpath } from "./checkout-control.js";
import { describeRerailRules, rerailRuleFiles } from "./rerail-rules/rerail-rule.js";
import { PACKAGE_ROOT, RERAIL_PACKAGE_NAME } from "../package-root.js";
import { compareDeterministicStrings, ruleDocumentDigest, stableJsonText } from "../stable-json.js";
import { CURRENT_LINK, defaultRerailHome } from "../storage/rerail-home.js";
import { ruleFileSha256, ruleFilesGeneration, setWatchedRuleFileDigestLookup } from "../rr/rr-rule-reads.js";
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
export function packDirectoriesOnDisk(home: string = defaultRerailHome()): string[] {
  const modules = join(installedPacksPrefix(home), "node_modules");
  if (!existsSync(modules)) return [];
  const names = readdirSync(modules, { withFileTypes: true }).flatMap(entry => {
    if (!entry.name.startsWith("@")) return [entry.name];
    return entry.isDirectory() ? readdirSync(join(modules, entry.name)).map(name => `${entry.name}/${name}`) : [];
  });
  return names.filter(name => RULE_PACK_PACKAGE_NAME.test(name)).sort(compareDeterministicStrings).map(name => join(modules, name));
}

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

/** Cached core version per package root, invalidated whenever package.json mtime or size changes. */
const coreVersionCache = new Map<string, { readonly stamp: string; readonly version: string | undefined }>();

/** The version in `package.json` at `root`, when it is core's. */
function coreVersionAt(root: string): string | undefined {
  const manifestPath = join(root, "package.json");
  const stamp = fileStamp(manifestPath);
  const cached = coreVersionCache.get(root);
  if (cached !== undefined && cached.stamp === stamp) return cached.version;
  let version: string | undefined;
  if (stamp !== "-") {
    try {
      const manifest = JSON.parse(readFileSync(manifestPath, "utf8")) as unknown;
      if (typeof manifest === "object" && manifest !== null && "name" in manifest && "version" in manifest) {
        version = manifest.name === RERAIL_PACKAGE_NAME && typeof manifest.version === "string" ? manifest.version : undefined;
      }
    } catch {
      version = undefined;
    }
  }
  coreVersionCache.set(root, { stamp, version });
  return version;
}

/**
 * The core version installed packs must fit: the active install's (`$RERAIL_HOME/current`), which the daemon runs,
 * else this package's. A coding agent's extension may run an older package than the active one after an update.
 */
export function activeCoreVersion(home: string = defaultRerailHome()): string {
  const version = coreVersionAt(join(home, CURRENT_LINK)) ?? coreVersionAt(PACKAGE_ROOT);
  if (version === undefined) throw new Error(`${PACKAGE_ROOT}/package.json is not ${RERAIL_PACKAGE_NAME}'s`);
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
}

/**
 * Why a core `version` outside `range` cannot load a pack, in words for the person: which Rerail the pack is for, and
 * what to do when theirs is the older one.
 */
function coreRangeProblem(range: string | undefined, version: string): string {
  if (range === undefined) return `its package.json does not say which versions of Rerail it is for`;
  if (semver.validRange(range) !== null && semver.ltr(version, range, { includePrerelease: true })) {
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
  if (options.coreVersion !== undefined) {
    if (packageJson === undefined) return { reason: `pack ${pack.id} has no package.json naming the core versions it fits` };
    const range = packageJson.peerDependencies[RERAIL_PACKAGE_NAME];
    if (range === undefined || !semver.satisfies(options.coreVersion, range, { includePrerelease: true })) return { reason: coreRangeProblem(range, options.coreVersion), coreRange: true };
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
function unreadCoreRangeProblem(directory: string, coreVersion: string | undefined): string | undefined {
  if (coreVersion === undefined) return undefined;
  let range: unknown;
  try {
    const manifest = JSON.parse(readRuleFileText(join(directory, "package.json"))) as { peerDependencies?: Record<string, unknown> } | null;
    range = manifest?.peerDependencies?.[RERAIL_PACKAGE_NAME];
  } catch {
    return undefined;
  }
  if (typeof range !== "string" || semver.validRange(range) === null) return undefined;
  return semver.satisfies(coreVersion, range, { includePrerelease: true }) ? undefined : coreRangeProblem(range, coreVersion);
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

function installReasonOf(coreRange: string | undefined, error: unknown): { [packInstallReason]?: string } {
  return coreRange === undefined && error instanceof PackSchemaError ? { [packInstallReason]: error.installReason } : {};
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
  packDirectories.forEach((directory, at) => {
    try {
      const loaded = readRulePack(directory, options.compileChecks?.describe ?? describeRerailRules);
      const localSource = options.localSources?.get(directory);
      read.push({ at, directory, loaded: localSource === undefined ? loaded : { ...loaded, pack: { ...loaded.pack, localSource } } });
    } catch (error) {
      const coreRange = unreadCoreRangeProblem(directory, options.coreVersion);
      const reason = coreRange ?? (error instanceof Error ? error.message : String(error));
      const entry = coreRange === undefined && error instanceof RulePackBeingReadError ? { ...skippedPack(directory, reason), beingRead: true as const } : skippedPack(directory, reason);
      reserve(directory, entry.packageName);
      skipped.push({ at, entry: { ...entry, ...installReasonOf(coreRange, error), ...(coreRange === undefined ? {} : { [packCoreRange]: true as const }) } });
    }
  });
  const loaded: LoadedRulePack[] = [];
  const holders = new Map<string, string>();
  const owner = new Map<string, string>();
  const notRun = new Map<string, string>();
  const engine = { compile: options.compile === true };
  for (const { at, directory, loaded: pack } of read.sort((left, right) => comparePackPrecedence(left.loaded, right.loaded))) {
    const claimed = packProblem(pack, directory, { holders, owner, reserved }, options);
    const verdict = claimed === undefined ? engineVerdict(pack, options, engine) : undefined;
    const problem = claimed?.reason ?? verdict?.problem ?? undefined;
    if (problem !== undefined) {
      reserve(directory, pack.pack.packageName);
      skipped.push({ at, entry: { ...skippedPack(directory, problem), ...(claimed?.coreRange === true ? { [packCoreRange]: true as const } : {}) } });
      continue;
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
function fileStamp(path: string): string {
  try {
    const info = statSync(path);
    return `${info.mtimeMs}:${info.size}`;
  } catch {
    return "-";
  }
}

/**
 * A cheap stamp of what is installed and what checks it: changes when npm installs, removes or updates a pack, a pack's
 * files move, or another core version becomes active (its range decides which packs load). It does not see an edit to
 * a JSON rule document inside a pack linked from a folder (`rerail packs add <folder>`); touch its `pack.json` to
 * reload. An edit to a `.rerail` rule's files is seen by `rerailFilesStamp`.
 */
function installedStamp(home: string, directories: readonly string[], coreVersion: string): string {
  const prefix = installedPacksPrefix(home);
  const lock = join(prefix, "node_modules", ".package-lock.json");
  return [home, coreVersion, fileStamp(lock), fileStamp(join(prefix, "package.json")), ...directories.flatMap(directory => [directory, fileStamp(join(directory, "package.json")), fileStamp(join(directory, "pack.json"))])].join("\0");
}

/** Distinct file paths and catalog-read SHA-256 digests of every `.rerail` rule and include in `catalog`. */
function rerailFileDigests(catalog: RuleCatalog): { readonly paths: readonly string[]; readonly digests: ReadonlyMap<string, string> } {
  const digests = new Map<string, string>();
  for (const document of catalog.documents.values()) {
    if (document.kind !== "rerail") continue;
    for (const file of rerailRuleFiles(document.rule)) {
      if (!digests.has(file.path)) digests.set(file.path, file.sha256);
    }
  }
  return { paths: [...digests.keys()], digests };
}

/**
 * A stamp of every file the catalog's `.rerail` rules were read from: each rule file and each file it includes. The
 * `.rerail` runner reads them from disk, so an edit to any of them reloads the catalog, which gives the rule a new
 * digest, as an edit of a JSON rule does.
 */
function rerailFilesStampForPaths(paths: readonly string[]): string {
  return paths.map(path => `${path}\0${fileStamp(path)}`).join("\0");
}

/** Whether every `.rerail` rule file of `catalog`, and every file it includes, still has the bytes the engine read. */
function rerailFilesAsRead(catalog: RuleCatalog): boolean {
  return [...catalog.documents.values()].every(
    document => document.kind !== "rerail" || rerailRuleFiles(document.rule).every(file => ruleFileSha256(file.path, { bypassWatch: true }) === file.sha256),
  );
}

/**
 * The `.rerail` files' stamp for a catalog just read: taken first, then the files checked against the bytes the engine
 * read. A file edited between the engine's read and the stamp would otherwise pin the older reading under the newer
 * stamp; then no stamp is kept (empty), and the next load reads the packs again.
 */
function readRerailFilesStamp(catalog: RuleCatalog, paths: readonly string[]): string {
  const stamp = rerailFilesStampForPaths(paths);
  return rerailFilesAsRead(catalog) ? stamp : "";
}

let installed: {
  readonly home: string;
  readonly stamp: string;
  readonly onDisk: readonly string[];
  readonly rerailPaths: readonly string[];
  readonly rerailDigests: ReadonlyMap<string, string>;
  readonly rerailFiles: string;
  readonly readings: number;
  readonly catalog: RuleCatalog;
} | undefined;

interface CatalogWatch {
  readonly watch: TreeWatch;
  readonly ownsWatch: boolean;
  readonly roots: Set<string>;
  homeRoot: string | undefined;
  coveringHome: string | undefined;
  coveringDigest: string | undefined;
  dirty: boolean;
  refCount: number;
}

/** Active file-system watches per Rerail home so daemon hot paths skip per-file statSync/readdirSync on unchanged catalogs. */
const catalogWatches = new Map<string, CatalogWatch>();

function physicalCatalogFolders(
  home: string,
  onDisk: readonly string[],
  rerailPaths: readonly string[],
): { readonly homeRoot: string; readonly roots: readonly string[] } | undefined {
  if (!existsSync(home)) return undefined;
  const folders = new Set<string>();
  try {
    const homeRoot = checkoutRealpath(home);
    folders.add(homeRoot);
    const currentLink = join(home, CURRENT_LINK);
    if (existsSync(currentLink)) folders.add(checkoutRealpath(currentLink));
    const packsPrefix = installedPacksPrefix(home);
    if (existsSync(packsPrefix)) {
      folders.add(checkoutRealpath(packsPrefix));
      const modules = join(packsPrefix, "node_modules");
      if (existsSync(modules)) {
        folders.add(checkoutRealpath(modules));
        for (const entry of readdirSync(modules, { withFileTypes: true })) {
          if (entry.name.startsWith("@") && entry.isDirectory()) {
            folders.add(checkoutRealpath(join(modules, entry.name)));
          }
        }
      }
    }
    for (const dir of onDisk) folders.add(checkoutRealpath(dir));
    for (const path of rerailPaths) {
      folders.add(checkoutRealpath(dirname(path)));
      folders.add(dirname(checkoutRealpath(path)));
    }
    return { homeRoot, roots: [...folders] };
  } catch {
    return undefined;
  }
}

function attachCatalogWatch(
  entry: CatalogWatch,
  home: string,
  catalog: RuleCatalog,
  onDisk: readonly string[],
  paths: readonly string[],
): void {
  const layout = physicalCatalogFolders(home, onDisk, paths);
  if (layout === undefined) {
    entry.homeRoot = undefined;
    entry.coveringHome = undefined;
    entry.coveringDigest = undefined;
    return;
  }
  const nextSet = new Set(layout.roots);
  for (const existing of [...entry.roots]) {
    if (!nextSet.has(existing)) {
      entry.watch.unwatch(existing);
      entry.roots.delete(existing);
    }
  }
  for (const root of layout.roots) {
    if (!entry.roots.has(root)) {
      if (!entry.watch.watch(root, [""])) {
        entry.homeRoot = undefined;
        entry.coveringHome = undefined;
        entry.coveringDigest = undefined;
        return;
      }
      entry.roots.add(root);
    }
  }
  entry.watch.take();
  entry.homeRoot = layout.homeRoot;
  entry.coveringHome = home;
  entry.coveringDigest = catalog.digest;
  entry.dirty = false;
}

/**
 * Watches the physical folders holding installed packs and `.rerail` rule/library files for `home` using `watch`
 * (or the engine's native `TreeWatch` when omitted). While every folder is watched and `watch.take()` reports
 * no catalog notices, `loadRuleCatalog(home)` returns its cached catalog with zero filesystem reads or stats. Returns a
 * disposer that releases the watch once its last caller closes.
 */
export function watchInstalledRuleCatalog(home: string = defaultRerailHome(), watch?: TreeWatch): () => void {
  const existing = catalogWatches.get(home);
  if (existing !== undefined && watch === undefined) {
    existing.refCount += 1;
    let disposed = false;
    return () => {
      if (disposed) return;
      disposed = true;
      releaseCatalogWatch(home, existing);
    };
  }
  let resolvedWatch = watch;
  let ownsWatch = false;
  if (resolvedWatch === undefined) {
    try {
      resolvedWatch = nativeTreeWatch();
      ownsWatch = resolvedWatch !== undefined;
    } catch {
      return () => undefined;
    }
  }
  if (resolvedWatch === undefined) return () => undefined;
  const entry: CatalogWatch = {
    watch: resolvedWatch,
    ownsWatch,
    roots: new Set(),
    homeRoot: undefined,
    coveringHome: undefined,
    coveringDigest: undefined,
    dirty: false,
    refCount: 1,
  };
  catalogWatches.set(home, entry);
  if (installed !== undefined && installed.home === home && (installed.rerailPaths.length === 0 || installed.rerailFiles !== "")) {
    attachCatalogWatch(entry, home, installed.catalog, installed.onDisk, installed.rerailPaths);
    const onDiskNow = packDirectoriesOnDisk(home);
    const stampNow = installedStamp(home, onDiskNow, activeCoreVersion(home));
    if (installed.stamp !== stampNow || installed.rerailFiles !== rerailFilesStampForPaths(installed.rerailPaths)) {
      entry.homeRoot = undefined;
      entry.coveringHome = undefined;
      entry.coveringDigest = undefined;
    }
  }
  let disposed = false;
  return () => {
    if (disposed) return;
    disposed = true;
    releaseCatalogWatch(home, entry);
  };
}

function releaseCatalogWatch(home: string, entry: CatalogWatch): void {
  entry.refCount -= 1;
  if (entry.refCount > 0) return;
  if (catalogWatches.get(home) === entry) catalogWatches.delete(home);
  if (entry.ownsWatch) {
    entry.watch.close();
  } else {
    for (const root of entry.roots) entry.watch.unwatch(root);
    entry.roots.clear();
  }
}

/**
 * In the Rerail home folder itself, only `packs` and `current` affect the installed catalog; writes to
 * `rerail.sqlite-wal`, `rerail.sqlite-shm`, or `daemon.json` must not trigger catalog re-stats.
 */
function isRelevantCatalogNotice(watched: CatalogWatch, notice: TreeNotice): boolean {
  if (notice.root !== watched.homeRoot) return true;
  if (notice.ended || notice.lost) return true;
  const affectsCatalog = (entry: string): boolean =>
    entry === CURRENT_LINK || entry.startsWith(`${CURRENT_LINK}/`)
    || entry === INSTALLED_PACKS_DIR || entry.startsWith(`${INSTALLED_PACKS_DIR}/`);
  return notice.changed.some(affectsCatalog) || notice.renamed.some(affectsCatalog);
}

/**
 * Returns true when `home`'s catalog watch covers `current` and has no pending relevant filesystem notices.
 * Marks `watched.dirty` on any relevant notice so both `unchangedRules` and the next `loadRuleCatalog` observe it.
 */
function watchedCatalogUnchanged(home: string, current: NonNullable<typeof installed>): boolean {
  const watched = catalogWatches.get(home);
  if (watched === undefined || watched.coveringHome !== home || watched.coveringDigest !== current.catalog.digest) return false;
  if (current.rerailPaths.length > 0 && current.rerailFiles === "") return false;
  if (watched.dirty) return false;
  const notices = watched.watch.take();
  for (const notice of notices) {
    if (!watched.roots.has(notice.root) || !isRelevantCatalogNotice(watched, notice)) continue;
    watched.dirty = true;
    if (notice.ended) {
      watched.roots.delete(notice.root);
      watched.homeRoot = undefined;
      watched.coveringHome = undefined;
      watched.coveringDigest = undefined;
    }
  }
  return !watched.dirty;
}

setWatchedRuleFileDigestLookup(path => {
  if (installed === undefined || catalogWatches.size === 0) return undefined;
  const expected = installed.rerailDigests.get(path);
  if (expected === undefined) return undefined;
  return watchedCatalogUnchanged(installed.home, installed) ? expected : undefined;
});

/**
 * The catalog of the packs installed in the Rerail home `home`, checked against its active core and the engine. It is
 * read again whenever the installed packs, a `.rerail` rule's files or the active core change (`rerail packs add`,
 * `remove`, set-up installing them, `rerail update`), so a running daemon and every catalog built on it follow an
 * install without a restart;
 * otherwise each call returns the same one. A pack on disk the person did not install is left out with why
 * (`unrecordedPacks`), after those the catalog read. The engine's verdict on each pack is kept in the home
 * (`packCompileChecks`), so only a pack it has not seen under this engine is compiled.
 */
export function loadRuleCatalog(home: string = defaultRerailHome()): RuleCatalog {
  const readingsNow = ruleFilesGeneration();
  if (installed !== undefined && installed.home === home && installed.readings === readingsNow && watchedCatalogUnchanged(home, installed)) {
    return installed.catalog;
  }
  const onDisk = packDirectoriesOnDisk(home);
  const coreVersion = activeCoreVersion(home);
  const stamp = installedStamp(home, onDisk, coreVersion);
  // A reading the daemon took off its thread landed since (`ruleFilesGeneration`): a rule left out as being read loads
  // now, and every catalog built on this one is read again with it.
  if (
    installed?.stamp !== stamp
    || installed.readings !== readingsNow
    || installed.rerailFiles !== rerailFilesStampForPaths(installed.rerailPaths)
  ) {
    const recorded = recordedDependencies(home);
    const directories = onDisk.filter(directory => recorded.has(installedPackageName(directory)));
    const compileChecks = packCompileChecks(home);
    const catalog = readRuleCatalog(directories, { coreVersion, compile: true, compileChecks, localSources: localSources(home, directories) });
    compileChecks.save();
    const { paths: rerailPaths, digests: rerailDigests } = rerailFileDigests(catalog);
    const watched = catalogWatches.get(home);
    if (watched !== undefined) attachCatalogWatch(watched, home, catalog, onDisk, rerailPaths);
    const rerailFiles = readRerailFilesStamp(catalog, rerailPaths);
    if (watched !== undefined && rerailPaths.length > 0 && rerailFiles === "") {
      watched.homeRoot = undefined;
      watched.coveringHome = undefined;
      watched.coveringDigest = undefined;
    }
    installed = {
      home,
      stamp,
      onDisk,
      rerailPaths,
      rerailDigests,
      rerailFiles,
      readings: readingsNow,
      catalog: { ...catalog, skipped: [...catalog.skipped, ...unrecordedPacks(home)] },
    };
  } else {
    const watched = catalogWatches.get(home);
    if (watched !== undefined) {
      if (watched.coveringHome !== home || watched.coveringDigest !== installed.catalog.digest) {
        attachCatalogWatch(watched, home, installed.catalog, onDisk, installed.rerailPaths);
      } else {
        watched.dirty = false;
      }
    }
  }
  return installed.catalog;
}
