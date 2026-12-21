/**
 * `rerail packs`: the rule packs installed on this machine (docs/rule-packs.md, "Installing packs"). Packs are npm
 * packages installed into the Rerail home, Rerail's own (`@neralabs/rerail-pack-<id>`) or a third party's
 * (`rerail-pack-<id>`, `@<scope>/rerail-pack-<id>`); a running daemon follows an install or removal without a restart.
 * `rerail packs add` also adds the packs it names to the repository of the checkout it is run in.
 */
import { existsSync, realpathSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { and, eq } from "drizzle-orm";
import { parseArguments } from "../daemon/daemon.js";
import { shellWord } from "../engine/command-line.js";
import { sentence } from "../engine/diagnostics/sentence.js";
import { gitExecutable, GitUnavailableError } from "../engine/git.js";
import { agentSession, type AgentSession } from "../engine/agent-session.js";
import { isHomeFolder, physicalPath } from "../engine/catalog/checkout-control.js";
import { repositoryIdentityLocation, repositoryName, type RepositoryIdentityLocation } from "../engine/catalog/repository-identity.js";
import { checkoutStatus, lookupCheckout, lookupCheckoutAt, recordCheckout, refuseUnacceptedForAgent, type RecordedBy } from "../engine/catalog/repository-registry.js";
import { packCoreRange, type CheckoutContext, type RuleCatalog } from "../engine/catalog/repository-model.js";
import { addAttachment, recordSetUp } from "../engine/catalog/rule-configuration.js";
import { ruleAttachments } from "../engine/storage/schema.js";
import { managedCoreVersion, installedPackDirectories, loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { isRepositoryManifestPath, REPOSITORY_MANIFEST_FILE } from "../engine/catalog/repository-rules/repository-manifest.js";
import { isWorktreePack, WORKTREE_PACK_ID, worktreeRuleCatalog, worktreeRulesDirectory, type RuleFile } from "../engine/catalog/worktree-pack.js";
import { recordedRepositoryRules, recordedRuleFiles } from "../engine/catalog/repository-rules/recorded-rules.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE, type RerailDatabase } from "../engine/storage/database.js";
import { requestPreparation } from "../engine/rr/programs/rr-preparation-requests.js";
import { streamProgress } from "../runtime/progress.js";
import { workspacePacks, workspaceStartState, type WorkspacePacks } from "../runtime/repository-start.js";
import {
  packIdOfPackage,
  RERAIL_PUBLISHER,
  RULE_PACK_ID,
  RULE_PACK_PACKAGE_NAME,
  rulePackPackageOf,
  rulePackPublisher,
  rulePackShortName,
  rulesStartingOn,
  type NoFitExplanation,
  type RulePackLocalSource,
} from "../engine/catalog/rule-packs.js";
import { clean, looksForText, noFitScanLines } from "../harness/setup-screens.js";
import {
  addPackSpecs,
  discoverPacks,
  installedPackagesOf,
  npmPackStore,
  recordedRemovalTargets,
  updateChannel,
  updatePacks,
  type DiscoveredPack,
  type MergedPack,
  type PackDiscovery,
  type PackStore,
  type PackUpdate,
  type PackUpdateRun,
  type PackVersion,
} from "../setup/rule-pack-store.js";
import { checkoutChannel, packsUpdateChannelSlot } from "../setup/configuration-resolution.js";
import { withPacksLock } from "../setup/packs-lock.js";
import { refreshInstalledPacks } from "../setup/installed-pack-refresh.js";
import { runPacksCalibrateCommand } from "./packs-calibrate.js";
import { folderFromAnswer } from "./repository-setup.js";
import { hasHelpFlag, isHelpAction, writeCommandUsage } from "./usage/usage.js";

/**
 * A version (`0.1.1`, `0.1.2-next.0`), a range (`^0.1.0`) or a dist-tag (`next`): what may follow a pack's name. Not
 * npm's other specs, `npm:` aliases, git, URLs or `file:` paths, which would install something else under its name.
 */
const VERSION_OR_TAG = String.raw`[0-9A-Za-z^~<>=.*+-][0-9A-Za-z^~<>=.*+ -]*`;
/** A pack id or package name (`rulePackPackageOf` tells which), then a version or tag if any. */
const PACK_AT_VERSION = new RegExp(String.raw`^((?:@[a-z0-9][a-z0-9._-]*\/)?[a-z][a-z0-9-]*)(?:@(${VERSION_OR_TAG}))?$`, "u");

/**
 * What npm installs for one `rerail packs add` argument: a pack id (`typescript`) or id at a version or tag
 * (`typescript@0.1.1`) is Rerail's own pack of that id; a pack's package name (`rerail-pack-<id>`,
 * `@<scope>/rerail-pack-<id>`), at a version or tag, is itself; a tarball or folder on disk is its absolute path.
 * Anything else, an npm option (`--ignore-scripts=false`) or another kind of npm spec, is refused, so the install keeps
 * its own options and installs only a rule pack.
 */
export function packAddSpec(argument: string): string {
  if (argument.startsWith("-")) throw new Error(`rerail packs add takes rule packs, not npm options: ${argument}`);
  const named = PACK_AT_VERSION.exec(argument);
  const packageName = named === null ? undefined : rulePackPackageOf(named[1]!);
  if (packageName !== undefined) return named![2] === undefined ? packageName : `${packageName}@${named![2]}`;
  // A folder or tarball that exists: npm is given its absolute path, never the argument, so it reads no other spec.
  const path = resolve(argument);
  if (existsSync(path)) return path;
  throw new Error(`${argument} is not a rule pack id, a rerail-pack-<id> or @<scope>/rerail-pack-<id> package, or a tarball or folder that exists`);
}

/** Whether a name for `packs remove` is a pack id or a package name. */
function isRemovalTarget(argument: string): boolean {
  return RULE_PACK_ID.test(argument) || RULE_PACK_PACKAGE_NAME.test(argument);
}

/** A removal target must match at least one pack npm recorded. */
function packagesToRemove(argument: string, home: string): string[] {
  const packages = recordedRemovalTargets(argument, home);
  if (packages.length === 0) {
    throw new Error(`Rule pack ${clean(argument)} is not installed. Run \`rerail packs list\` to see what's installed.`);
  }
  return packages;
}

/**
 * Why removing `removed` would let another installed package take a pack id in every repository that adds it, or
 * undefined: a package removed by name that holds its id (it loads under it, or is Rerail's own, which keeps the id
 * while left out) while another package holding the same id stays.
 */
function takeoverProblem(removed: readonly string[], home: string): string | undefined {
  const catalog = loadRuleCatalog(home);
  const going = new Set(removed);
  for (const packageName of removed) {
    const id = packIdOfPackage(packageName)!;
    const holds = catalog.packs.get(id)?.packageName === packageName || rulePackPublisher(packageName) === RERAIL_PUBLISHER;
    const staying = installedPackagesOf(id, home).filter(name => !going.has(name));
    if (!holds || staying.length === 0) continue;
    return `Removing ${clean(packageName)} would let ${staying.map(clean).join(" or ")} run as pack ${id} in every repository that adds ${id}. `
      + `Remove them all with \`rerail packs remove ${id}\`, or remove ${staying.map(clean).join(" and ")} first.`;
  }
  return undefined;
}

/**
 * The warning `rerail packs add` prints for a pack it installed that is not one of Rerail's own, or that came from a
 * folder or tarball whatever its `package.json` calls it: nothing has vetted it, and its rules' steer text reaches the
 * coding agent at once.
 */
function unreviewedWarning(pack: PackVersion, localSource: RulePackLocalSource | undefined): string {
  const what = localSource === undefined ? "is not one of Rerail's packs" : `was installed from the ${localSource.kind} ${clean(localSource.path)}, not from npm`;
  return `${clean(pack.packageName)}@${clean(pack.version)} ${what}, and Rerail has not reviewed it. `
    + "Its rules run as they are set, so in every repository that adds it, their steer text reaches the coding agent.";
}

function write(lines: readonly string[]): void {
  process.stdout.write(lines.length === 0 ? "" : `${lines.join("\n")}\n`);
}

/** The line under a pack whose rules `ids` this Rerail no longer runs: how many, which, and what runs them again. */
function notRunNote(ids: readonly string[]): string {
  const [count, they, them] = ids.length === 1 ? ["1 rule does", "it tests", "it"] : [`${ids.length} rules do`, "they test", "them"];
  return `${count} not run on this Rerail: ${they} a token parsed files now leave out, and the pack's next version runs ${them} again: ${ids.map(clean).join(", ")}`;
}

/**
 * The packs installed in `home` and those left out, as `rerail packs list` prints them. A pack installed from a folder
 * or tarball says so, with its path: its name is whatever that folder's `package.json` says, published by no one.
 */
function installedLines(home: string): string[] {
  const catalog = loadRuleCatalog(home);
  const packs = [...catalog.packs.values()];
  const lines = packs.length === 0
    ? [catalog.skipped.length === 0
      ? "No rule packs are installed. `rerail packs recommend` suggests them for what a repository is built with."
      : "No rule pack loads:"]
    : packs.flatMap(pack => {
      const name = pack.packageName === null ? pack.id : rulePackShortName(pack.packageName);
      const from = pack.localSource === undefined ? "" : `  (from the ${pack.localSource.kind} ${clean(pack.localSource.path)})`;
      const notRun = pack.rules.filter(rule => catalog.notRun.has(rule.id)).map(rule => rule.id);
      const startOn = rulesStartingOn(pack, catalog.notRun);
      return [
        `  ${clean(name)}@${clean(pack.version ?? "?")}  ${clean(pack.name)}: ${startOn} of ${pack.rules.length} rules start on${from}`,
        ...(notRun.length === 0 ? [] : [`    ${notRunNote(notRun)}`]),
      ];
    });
  for (const skipped of catalog.skipped) {
    lines.push(`  left out: ${clean(skipped.packageName ?? skipped.path)}${skipped.version === null ? "" : `@${clean(skipped.version)}`}: ${clean(skipped.reason)}`);
  }
  return lines;
}

/**
 * Why the checkout at `checkoutRoot` runs no rules, in `home`'s database; undefined when it runs them. Said of "this
 * checkout" when the command runs in it, else of the checkout at its path.
 */
function notRunningLine(home: string, checkoutRoot: string, inIt = true): string | undefined {
  const state = workspaceStartState(checkoutRoot, join(home, RERAIL_DATABASE_FILE));
  const there = clean(checkoutRoot);
  const lines: Partial<Record<typeof state, string>> = inIt
    ? {
      "stopped": "Rerail is not on in this checkout. `rerail start` turns it on.",
      "not-set-up": "this repo is not set up yet, so no rule runs here. `rerail start` sets it up.",
    }
    : {
      "stopped": `Rerail is not on in ${there}. \`rerail start\` there turns it on.`,
      "not-set-up": `${there} is not set up yet, so no rule runs there. \`rerail start\` there sets it up.`,
    };
  const line = lines[state];
  return line === undefined ? undefined : `  Not running: ${line}`;
}

/**
 * The rules its repository's other checkouts hold that the checkout at `checkoutRoot` runs as Rerail recorded them
 * (`recorded-rules.ts`), with the checkout each came from by rule id; none where Rerail has no record of it.
 */
function recordedFor(home: string, checkoutRoot: string, installed: RuleCatalog, coreVersion: string): { files: RuleFile[]; from: Map<string, string> } {
  const databasePath = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(databasePath)) return { files: [], from: new Map() };
  const database = openRerailDatabase(databasePath);
  try {
    const checkout = lookupCheckoutAt(database, repositoryIdentityLocation(checkoutRoot));
    if (checkout === undefined) return { files: [], from: new Map() };
    const files = recordedRuleFiles(database, installed, checkout, coreVersion);
    const from = new Map(recordedRepositoryRules(database, checkout.repositoryKey).map(rule => [rule.ruleId, rule.checkoutPath]));
    return { files, from };
  } finally {
    database.$client.close();
  }
}

/** Label a skipped worktree or manifest path cleanly relative to `checkoutRoot` / `directory`. */
function worktreeSkippedLabel(checkoutRoot: string, directory: string, skippedPath: string): string {
  if (skippedPath === join(checkoutRoot, REPOSITORY_MANIFEST_FILE)) return REPOSITORY_MANIFEST_FILE;
  if (isRepositoryManifestPath(skippedPath)) return skippedPath;
  return relative(directory, skippedPath) || skippedPath;
}

/**
 * The rules of the checkout at `checkoutRoot` in its own `.rerail/rules` and those other checkouts of its repository
 * hold, whether they run, and the documents left out, as `rerail packs list` prints them in a checkout; nothing without
 * such rules.
 */
function worktreeLines(home: string, checkoutRoot: string): string[] {
  const coreVersion = managedCoreVersion(home);
  const installed = loadRuleCatalog(home);
  const recorded = recordedFor(home, checkoutRoot, installed, coreVersion);
  const catalog = worktreeRuleCatalog(installed, checkoutRoot, undefined, recorded.files, coreVersion);
  if (catalog === installed) return [];
  const pack = catalog.packs.get(WORKTREE_PACK_ID);
  const rules = pack !== undefined && isWorktreePack(pack) ? pack.rules : [];
  const ownPack = worktreeRuleCatalog(installed, checkoutRoot, undefined, [], coreVersion).packs.get(WORKTREE_PACK_ID);
  const own = new Set(isWorktreePack(ownPack) ? ownPack!.rules.map(rule => rule.id) : []);
  const directory = worktreeRulesDirectory(checkoutRoot);
  const notRunning = rules.length === 0 ? undefined : notRunningLine(home, checkoutRoot);
  const fromElsewhere = (id: string): string => {
    const checkout = own.has(id) ? undefined : recorded.from.get(id);
    return checkout === undefined ? "" : `, from ${clean(worktreeRulesDirectory(checkout))}`;
  };
  return [
    `This repository's own rules, in ${clean(directory)} and its other checkouts (pack ${WORKTREE_PACK_ID}): ${rules.length}`,
    ...(notRunning === undefined ? [] : [notRunning]),
    ...rules.map(rule => `  ${clean(rule.id)} (${rule.kind}, ${rule.mode}${fromElsewhere(rule.id)})`),
    ...catalog.skipped.slice(installed.skipped.length)
      .map(skipped => `  left out: ${clean(worktreeSkippedLabel(checkoutRoot, directory, skipped.path))}: ${clean(skipped.reason)}`),
  ];
}

/**
 * One discovered pack, with why it fits, or what it looks for when `looksFor` is given; its name, reason and version
 * come from the pack, so they are printed without control characters.
 */
function discoveredLine(found: DiscoveredPack, looksFor?: NoFitExplanation["packs"][number], added = false): string {
  const installed = found.installed === null ? "" : found.installed === found.version ? "  (installed" : `  (${clean(found.installed)} installed`;
  const state = installed === "" ? "" : `${installed}${added ? ", added here)" : ")"}`;
  // The reason names where each signal matched; the folder is where set-up would add the pack.
  const why = found.match !== undefined ? `: ${clean(found.match.reason)}${found.match.folder === "" ? "" : `; added in ${clean(found.match.folder)}/`}`
    : looksFor === undefined ? "" : `: looks for ${looksForText(looksFor)}`;
  return `  ${clean(found.packageName)}@${clean(found.version)} (${found.ruleCount} ${found.ruleCount === 1 ? "rule" : "rules"})${why}${state}`;
}

/** What `recommend` says first: the packs suggested, or that none matches and why. */
function recommendHeading(discovery: PackDiscovery, workspaceRoot: string): string[] {
  if (discovery.recommended.length > 0) return [`Rule packs suggested for ${workspaceRoot}:`];
  return [`No rule pack matches what ${workspaceRoot} is built with.`, ...(discovery.nothingFits === undefined ? [] : noFitScanLines(discovery.nothingFits))];
}

/** The packs that do not fit; when none fits, each says what it looks for. */
function otherPackLines(discovery: PackDiscovery): string[] {
  const others = discovery.available.filter(found => found.match === undefined);
  if (others.length === 0) return [];
  const looksFor = new Map(discovery.nothingFits?.packs.map(pack => [pack.id, pack]));
  return ["Other rule packs:", ...others.map(found => discoveredLine(found, looksFor.get(found.pack.id)))];
}

/**
 * The `rerail packs add` argument for `found`, as one word of the person's shell: the folder or tarball a pack was
 * installed from, the version installed, so adding it to a repository changes no version (`rerail packs update`
 * does), or else the version suggested. `installedFrom` maps each installed package to the folder or tarball it came
 * from: discovery offers npm's copy of a pack whose installed version is no newer, and that copy has none.
 */
function packAddArgument(found: DiscoveredPack, installedFrom: ReadonlyMap<string, string>): string {
  const argument = (found.installed === null ? undefined : installedFrom.get(found.packageName))
    ?? found.pack.localSource?.path ?? `${rulePackShortName(found.packageName)}@${found.installed ?? found.version}`;
  return shellWord(process.platform === "win32" ? "powershell" : "posix", clean(argument));
}

/** The folder or tarball each pack installed in `home` came from, by its package; packs from npm are left out. */
function installedSources(home: string): ReadonlyMap<string, string> {
  return new Map([...loadRuleCatalog(home).packs.values()]
    .flatMap(pack => (pack.packageName === null || pack.localSource === undefined ? [] : [[pack.packageName, pack.localSource.path] as const])));
}

/**
 * What `recommend` says last: how to turn on the suggested packs the repository `here` does not run, nothing once
 * every one is installed and added. In a checkout Rerail knows, `rerail packs add` installs a pack and adds it to the
 * repository, so one command does both. Anywhere else it only installs, and `rerail start`'s set-up adds them.
 */
function recommendNextSteps(recommended: readonly DiscoveredPack[], here: WorkspacePacks, home: string): string[] {
  const names = (packs: readonly DiscoveredPack[]): string => packs.map(found => clean(found.pack.id)).join(", ");
  const command = (packs: readonly DiscoveredPack[]): string => {
    const installedFrom = installedSources(home);
    return `rerail packs add ${packs.map(found => packAddArgument(found, installedFrom)).join(" ")}`;
  };
  if (here.recorded) {
    const left = recommended.filter(found => found.installed === null || !here.packs.has(found.pack.id));
    return left.length === 0 ? [] : [`To turn on ${names(left)}, run in this repository: ${command(left)}`];
  }
  if (recommended.length === 0) return [];
  const toInstall = recommended.filter(found => found.installed === null);
  return [
    ...(toInstall.length === 0 ? [] : [`Install with: ${command(toInstall)}`]),
    `${toInstall.length === 0 ? "To" : "Then, to"} turn on ${names(recommended)}, run rerail start in this repository: its set-up offers them`,
  ];
}

/**
 * Why `recommend` reads nothing in the home folder, as set-up starts nothing there (`isHomeFolder`): no repository,
 * and read whole it holds every project and other tools' caches, so a coding agent's plugin cache would suggest packs.
 */
const HOME_FOLDER_REFUSED = "Run rerail packs recommend inside a repository, or name one with --repo <dir>. It does not read your home folder, so nothing was read.";

async function recommend(args: readonly string[], usage: () => string, store: PackStore): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("packs", "recommend");
  const { options } = parseArguments(args, { flags: [], options: ["--repo"] }, argument => `Unknown packs recommend option: ${argument}\n\n${usage()}`);
  // `~` read as set-up reads a folder named to it: Windows PowerShell passes it to `rerail` as it is.
  const repo = options.get("--repo");
  const { workspaceRoot } = repositoryIdentityLocation(repo === undefined ? process.cwd() : folderFromAnswer(repo, homedir()));
  if (isHomeFolder(workspaceRoot)) throw new Error(HOME_FOLDER_REFUSED);
  const discovery = await discoverPacks(workspaceRoot, store, streamProgress(process.stderr));
  const here = workspacePacks(workspaceRoot, join(store.home, RERAIL_DATABASE_FILE));
  write([
    ...recommendHeading(discovery, workspaceRoot),
    ...discovery.recommended.map(found => discoveredLine(found, undefined, here.packs.has(found.pack.id))),
    ...otherPackLines(discovery),
    // Never offered, since adding one would run nothing; listed so a pack that fits is not simply missing.
    ...(discovery.withoutRules.length === 0 ? [] : ["No rules yet, so not offered:", ...discovery.withoutRules.map(found => discoveredLine(found))]),
    ...(discovery.problems.length === 0 ? [] : ["Not available:", ...discovery.problems.map(problem => `  ${clean(problem)}`)]),
    ...recommendNextSteps(discovery.recommended, here, store.home),
  ]);
  return 0;
}

/** `path` with its links followed, or as it is when it cannot be read: `/tmp/pack` and `/private/tmp/pack` are one folder. */
function realPath(path: string): string {
  try {
    return realpathSync(path);
  } catch {
    return path;
  }
}

/** The package a package spec names, without the version, range or tag after it: `@acme/rerail-pack-sql@1.0.0` → `@acme/rerail-pack-sql`. */
function specPackage(spec: string): string {
  const at = spec.indexOf("@", 1);
  return at === -1 ? spec : spec.slice(0, at);
}

/** A pack `rerail packs add` names: its id, and for a folder or tarball, the folder it is in on disk. */
interface NamedPack {
  readonly id: string;
  readonly folder?: string;
}

/**
 * The loaded packs that `specs` (`packAddSpec`'s) name, whether or not the install changed them, once each: a folder or
 * tarball is the pack installed from it, a package name at any version is the pack that package holds.
 */
function namedPacks(specs: readonly string[], catalog: RuleCatalog): NamedPack[] {
  const packs = [...catalog.packs.values()];
  const named = (spec: string): NamedPack[] => {
    if (!isAbsolute(spec)) return packs.filter(pack => pack.packageName === specPackage(spec)).map(pack => ({ id: pack.id }));
    const pack = packs.find(candidate => candidate.localSource !== undefined && realPath(candidate.localSource.path) === realPath(spec));
    return pack === undefined ? [] : [{ id: pack.id, folder: statSync(spec).isDirectory() ? spec : dirname(spec) }];
  };
  const found = specs.flatMap(named);
  return found.filter((pack, index) => found.findIndex(other => other.id === pack.id) === index);
}

/** What `addToCheckout` did in a checkout's repository: the packs it added, those added there already, and whether it was set up before. */
interface CheckoutPacksAdded {
  readonly adding: readonly string[];
  readonly already: readonly string[];
  readonly setUp: boolean;
}

/** Why `placeByFolder` changed nothing in a repository: the coding agent of `refused` runs the command outside it. */
interface AgentRefused {
  readonly refused: AgentSession;
}

/**
 * Adds packs `ids` to `checkout`'s repository for the whole repository, in one transaction: setting it up with them
 * when it is not set up, and leaving a pack added there already where it is.
 */
function addPacksTo(database: RerailDatabase, checkout: CheckoutContext, ids: readonly string[]): CheckoutPacksAdded {
  const { repositoryKey } = checkout;
  return database.transaction((tx): CheckoutPacksAdded => {
    const setUp = checkoutStatus(tx, checkout).setUp;
    const attached = new Set(tx.select({ id: ruleAttachments.sourceId }).from(ruleAttachments)
      .where(and(eq(ruleAttachments.repositoryKey, repositoryKey), eq(ruleAttachments.sourceKind, "pack"))).all().map(row => row.id));
    const adding = ids.filter(id => !attached.has(id));
    if (setUp) for (const sourceId of adding) addAttachment(tx, { repositoryKey, sourceKind: "pack", sourceId, folder: "" });
    else recordSetUp(tx, repositoryKey, { packs: adding.map(packId => ({ packId, folder: "" })) });
    return { adding, already: ids.filter(id => attached.has(id)), setUp };
  }, { behavior: "immediate" });
}

/**
 * What `rerail packs add` prints of what it added to repository `name`, and why each checkout at `checkoutRoots` runs
 * no rules yet, said of the checkout it runs in unless `inIt` is false.
 */
function addedLines(name: string, { adding, already, setUp }: CheckoutPacksAdded, home: string, checkoutRoots: readonly string[], inIt: boolean): string[] {
  return [
    ...(adding.length === 0 ? [] : [`Added to ${clean(name)}, for the whole repository: ${adding.map(clean).join(", ")}${setUp ? "" : `. ${clean(name)} is set up with it now.`}`]),
    ...(already.length === 0 ? [] : [`Added to ${clean(name)} already: ${already.map(clean).join(", ")}`]),
    ...checkoutRoots.flatMap(root => notRunningLine(home, root, inIt) ?? []),
  ];
}

/** Checkouts of one repository, the first named for it: at least one. */
type RepositoryCheckouts = readonly [CheckoutContext, ...CheckoutContext[]];

/** A Git repository Rerail does not know, its top folder `root`, holding `folders`, the folders packs came from. */
interface UnknownRepository {
  readonly root: string;
  readonly folders: readonly string[];
}

/**
 * Where `addInDatabase` put packs: a repository, with its checkouts the packs came from, what `addPacksTo` did there
 * and, when the command does not run in it, the pack folders it is the repository of; or the packs it could put nowhere,
 * with the Git repository Rerail does not know that holds their folders, when one does.
 */
type Placement =
  | { readonly checkouts: RepositoryCheckouts; readonly added: CheckoutPacksAdded | AgentRefused; readonly folders?: readonly string[] }
  | { readonly unplaced: readonly string[]; readonly repository?: UnknownRepository };

/** What holds a pack's folder: a checkout Rerail knows, or the top folder of a Git repository it does not. */
type Holder = { readonly checkout: CheckoutContext } | { readonly root: string };

/**
 * What holds the folder at `location` (`checkoutHolding`): a checkout Rerail knows, the top folder of the Git
 * repository it does not know that Git places it in, or `"outside"` for a folder outside Git it has not recorded, whose
 * parent is asked next. Nothing holds a folder Git gave no answer for, nor one of a linked worktree whose Git folder is
 * gone: its repository cannot be told, and no parent is taken in its place.
 */
function holderAt(database: RerailDatabase, location: RepositoryIdentityLocation): Holder | "outside" | undefined {
  if (location.unanswered !== undefined) return undefined;
  const checkout = lookupCheckoutAt(database, location);
  if (checkout !== undefined) return { checkout };
  if (location.git) return { root: physicalPath(location.workspaceRoot) };
  return location.gitFolderGone === true ? undefined : "outside";
}

/**
 * What holds `path`. Inside Git that is the checkout Git places it in, known to Rerail or not: a folder in a clone or
 * submodule Rerail does not know is that repository's, never the one around it. Outside Git `lookupCheckout` takes a
 * folder for its own checkout, so the nearest parent folder Rerail recorded as one holds it, up to the first folder Git
 * places. Each folder up to that one is placed by Git, as `lookupCheckout` places it.
 */
function checkoutHolding(database: RerailDatabase, path: string): Holder | undefined {
  for (let folder = path; ; folder = dirname(folder)) {
    const holder = holderAt(database, repositoryIdentityLocation(folder));
    if (holder !== "outside") return holder;
    if (dirname(folder) === folder) return undefined;
  }
}

/** Whether Git is found: without it, as for `lookupCheckout`, no folder is placed in a checkout. */
function gitFound(): boolean {
  try {
    gitExecutable();
    return true;
  } catch (error) {
    if (error instanceof GitUnavailableError) return false;
    throw error;
  }
}

/** What holds the folder `pack` came from (`checkoutHolding`), with that folder; undefined for a pack from npm or a folder nothing holds. */
function holdingOf(database: RerailDatabase, { folder }: NamedPack): (Holder & { readonly folder: string }) | undefined {
  if (folder === undefined || !gitFound()) return undefined;
  const holder = checkoutHolding(database, folder);
  return holder === undefined ? undefined : { ...holder, folder };
}

/** The packs `placeByFolder` adds to one repository: the checkouts and folders they came from, and their ids. */
interface RepositoryGroup {
  readonly checkouts: RepositoryCheckouts;
  readonly folders: readonly string[];
  readonly ids: readonly string[];
}

/** `group` with pack `id`, from `folder` in `checkout`, added: each checkout and folder once. */
function withPack(group: RepositoryGroup | undefined, { checkout, folder }: { checkout: CheckoutContext; folder: string }, id: string): RepositoryGroup {
  if (group === undefined) return { checkouts: [checkout], folders: [folder], ids: [id] };
  const known = group.checkouts.some(other => other.checkoutPath === checkout.checkoutPath);
  return {
    checkouts: known ? group.checkouts : [...group.checkouts, checkout],
    folders: group.folders.includes(folder) ? group.folders : [...group.folders, folder],
    ids: [...group.ids, id],
  };
}

/**
 * The packs a Git repository Rerail does not know holds, `held`, with pack `id` from `folder` added: each folder once,
 * by its physical path, as the repository's top folder is named.
 */
function withUnknownPack(held: { folders: readonly string[]; ids: readonly string[] } | undefined, folder: string, id: string): { folders: readonly string[]; ids: readonly string[] } {
  const folders = held?.folders ?? [];
  const physical = physicalPath(folder);
  return { folders: folders.includes(physical) ? folders : [...folders, physical], ids: [...(held?.ids ?? []), id] };
}

/**
 * Adds each of `packs` to the repository of the checkout holding the folder it came from, for when the command runs in
 * no checkout Rerail knows: a pack kept in a repository is that repository's. Packs from npm, from a Git repository
 * Rerail does not know, and from a folder outside every checkout are unplaced. Every repository is written in one
 * transaction, so a failure adds the packs to none of them. From a coding agent's session none is changed: run in no
 * checkout, the agent works in none of them, and a coding agent adds packs only to the repository it works in, as the
 * API holds it to.
 */
function placeByFolder(database: RerailDatabase, packs: readonly NamedPack[], session: AgentSession | undefined): Placement[] {
  // By repository, so packs kept in two worktrees of one are added together.
  const held = new Map<string, RepositoryGroup>();
  const unknown = new Map<string, { folders: readonly string[]; ids: readonly string[] }>();
  const unplaced: string[] = [];
  for (const pack of packs) {
    const holding = holdingOf(database, pack);
    if (holding === undefined) unplaced.push(pack.id);
    else if ("root" in holding) unknown.set(holding.root, withUnknownPack(unknown.get(holding.root), holding.folder, pack.id));
    else held.set(holding.checkout.repositoryKey, withPack(held.get(holding.checkout.repositoryKey), holding, pack.id));
  }
  const added = held.size === 0 ? [] : session !== undefined
    ? [...held.values()].map(({ checkouts, folders }): Placement => ({ checkouts, added: { refused: session }, folders }))
    : database.transaction(() => [...held.values()].map(({ checkouts, folders, ids }): Placement =>
      ({ checkouts, added: addPacksTo(database, checkouts[0], ids), folders })), { behavior: "immediate" });
  return [
    ...added,
    ...[...unknown].map(([root, { folders, ids }]): Placement => ({ unplaced: ids, repository: { root, folders } })),
    ...(unplaced.length === 0 ? [] : [{ unplaced }]),
  ];
}

/**
 * The Git checkout at `cwd`, recorded, for a folder of a Git repository Rerail does not know yet, as `rules add`
 * records it; undefined outside Git, without Git, where Git gave no answer, or in a linked worktree whose Git folder
 * is gone.
 */
function recordedGitCheckout(database: RerailDatabase, cwd: string, by: RecordedBy): CheckoutContext | undefined {
  if (!gitFound()) return undefined;
  const location = repositoryIdentityLocation(cwd);
  if (!location.git || location.unanswered !== undefined || location.gitFolderGone === true) return undefined;
  return recordCheckout(database, cwd, by);
}

/**
 * Adds `packs` in the database at `databasePath` (`addPacksTo`): to the repository of the checkout at `cwd`, recorded
 * first when it is a Git checkout Rerail does not know, or, when `cwd` is in no checkout, to the repository holding
 * each pack's folder (`placeByFolder`). The checkout at `cwd` is the repository a coding agent works in, so its
 * session adds there, set up or not. Throws what the database throws.
 */
function addInDatabase(databasePath: string, packs: readonly NamedPack[], cwd: string, session: AgentSession | undefined): Placement[] {
  const database = openRerailDatabase(databasePath);
  try {
    // A coding agent's session records as a session's start does, and adds nothing where its checkout is not accepted
    // into the repository it is filed under: a checkout its remote alone placed there is no checkout of that repository.
    // Its checkout is recorded first, so a linked worktree an accepted checkout of its clone lists is accepted, as a
    // session's start there accepts it; a person's run adds where the lookup places the folder, recording only one
    // Rerail does not know.
    const by: RecordedBy = session === undefined ? "person" : "automatic";
    const checkout = by === "person"
      ? lookupCheckout(database, cwd) ?? recordedGitCheckout(database, cwd, by)
      : recordedGitCheckout(database, cwd, by) ?? lookupCheckout(database, cwd);
    if (checkout === undefined) return placeByFolder(database, packs, session);
    refuseUnacceptedForAgent(database, checkout, by);
    return [{ checkouts: [checkout], added: addPacksTo(database, checkout, packs.map(pack => pack.id)) }];
  } finally {
    database.$client.close();
  }
}

/** Why `rerail packs add`, run in `cwd`, added packs `ids` (every pack named, when undefined) to no repository. */
function unknownLine(cwd: string, ids?: readonly string[]): string {
  return `Not added to a repository${ids === undefined ? "" : `: ${ids.map(clean).join(", ")}`}: Rerail does not know ${clean(cwd)}. `
    + "Run `rerail packs add` in the Git repository the pack is for, which it sets up with the pack, or add the pack on the dashboard's Rule packs page (rerail manage).";
}

/**
 * Why `rerail packs add` added the packs to no repository on a machine where Rerail keeps no database, as on a CI
 * machine that installs packs for `rerail scan --pack`: running it again anywhere changes nothing.
 */
const NO_DATABASE_LINE = "Only installed: Rerail is not set up on this machine, so the pack is added to no repository. "
  + "`rerail start` in a repository sets Rerail up there; `rerail packs add` there then adds the pack.";

/**
 * Why `rerail packs add` added packs `ids` to no repository: Git repository `root` holds their `folders`, and Rerail
 * does not know it.
 */
function unknownRepositoryLine(ids: readonly string[], { root, folders }: UnknownRepository): string {
  return `Not added to a repository: ${ids.map(clean).join(", ")}: ${folders.map(clean).join(" and ")} ${folders.length === 1 ? "is" : "are"} in ${clean(root)}, `
    + "a Git repository Rerail does not know. Run `rerail packs add` in it, which sets it up with the pack.";
}

/** Why `rerail packs add` added nothing after installing: the database's `error`, and what adds the pack then. */
function notAddedProblem(error: unknown): string {
  return `${sentence(`Not added to a repository: ${clean(error instanceof Error ? error.message : String(error))}`)} `
    + "The pack is installed: run `rerail packs add` again, or add it on the dashboard's Rule packs page (rerail manage).";
}

/** Why `rerail packs add`, run by `refused`'s coding agent outside repository `name`, did not add to it, and what the person can run: `args`. */
function refusedLine(name: string, { refused }: AgentRefused, args: readonly string[]): string {
  return `Not added to ${clean(name)}: a coding agent adds a pack only to the repository it runs in, which ${clean(name)} is not (${refused.agent} runs this command, ${refused.variable} is set). `
    + `Ask the person to add it on the dashboard's Rule packs page, or to run rerail packs add ${args.map(clean).join(" ")} in their own terminal.`;
}

/**
 * What `rerail packs add`, run in `cwd` with `args`, prints of `placement`: `others` says whether there are other
 * placements, so the packs put nowhere are named.
 */
function placementLines(placement: Placement, { args, home, cwd, others }: { args: readonly string[]; home: string; cwd: string; others: boolean }): string[] {
  if ("unplaced" in placement) {
    return [placement.repository === undefined ? unknownLine(cwd, others ? placement.unplaced : undefined) : unknownRepositoryLine(placement.unplaced, placement.repository)];
  }
  const { checkouts, added, folders } = placement;
  const name = repositoryName(checkouts[0].checkoutPath);
  const roots = checkouts.map(checkout => checkout.checkoutPath);
  return [
    ...(folders === undefined ? [] : [`Rerail does not know ${clean(cwd)}; ${folders.map(clean).join(" and ")} ${folders.length === 1 ? "is" : "are"} in ${clean(name)}:`]),
    ...("refused" in added ? [refusedLine(name, added, args)] : addedLines(name, added, home, roots, folders === undefined)),
  ];
}

/**
 * Adds `packs` to the repository of the checkout at `cwd`, for the whole repository, as `repository_attachments_set`
 * does (`addPacksTo`), recording a Git checkout Rerail does not know yet. Run in no checkout, a pack from a folder or
 * tarball inside one Rerail has recorded in `home` is added to that checkout's repository; any other pack (from npm, or
 * a folder outside one, as on a CI machine installing packs for `rerail scan --pack`) is only installed, and no
 * database is made. A coding agent's session adds to the repository it runs in, as `rules add` does, and changes no
 * other set-up repository. Returns what `rerail packs add` prints of it, and the problem when the database could not
 * be read or written (`SQLITE_BUSY` past its wait while another Rerail process writes, say); `args` are the
 * command's, for the person to run. `added`: the checkout of each repository it added a pack to (`addedRoots`).
 */
function addToCheckout(packs: readonly NamedPack[], args: readonly string[], home: string, cwd: string, session = agentSession()): { lines: string[]; problem?: string; added?: readonly string[] } {
  if (packs.length === 0) return { lines: [] };
  const databasePath = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(databasePath)) return { lines: [NO_DATABASE_LINE] };
  let placements: Placement[];
  try {
    placements = addInDatabase(databasePath, packs, cwd, session);
  } catch (error) {
    return { lines: [], problem: notAddedProblem(error) };
  }
  const others = placements.length > 1;
  return { lines: placements.flatMap(placement => placementLines(placement, { args, home, cwd, others })), added: addedRoots(placements) };
}

/**
 * The checkout of each repository `placements` added a pack to: the repository's packs together, or its settings of the
 * pack added, can select a different program from the pack's defaults.
 */
function addedRoots(placements: readonly Placement[]): string[] {
  return placements.flatMap(placement => "checkouts" in placement && "adding" in placement.added && placement.added.adding.length > 0 ? [placement.checkouts[0].checkoutPath] : []);
}

/** Ask the daemon for the selections that include the new placements. */
function prepareAdded(home: string, roots: readonly string[] | undefined): void {
  for (const root of roots ?? []) requestPreparation(home, root);
}

/**
 * `rerail packs add`: installs the packs named, adds them to the repository of the checkout it is run in, or of the one
 * holding a pack's folder (`addToCheckout`), then lists what is installed and each retired pack the install took out,
 * warning of each pack Rerail has not reviewed. It fails, after that list, when the database kept it from adding the packs.
 */
async function add(args: readonly string[], usage: () => string, store: PackStore): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("packs", "add");
  if (args.length === 0) throw new Error(`Name a rule pack to add, for example rerail packs add typescript\n\n${usage()}`);
  const specs = args.map(packAddSpec);
  // Checked as set-up's install is: a pack that installs but is left out is put back, and the command fails.
  const added = await addPackSpecs(specs, store);
  if ("problem" in added) throw new Error(added.problem);
  const catalog = loadRuleCatalog(store.home);
  const warnings = added.installed.flatMap(pack => {
    const localSource = catalog.packs.get(pack.id)?.localSource;
    return rulePackPublisher(pack.packageName) === RERAIL_PUBLISHER && localSource === undefined ? [] : [unreviewedWarning(pack, localSource)];
  });
  const here = addToCheckout(namedPacks(specs, catalog), args, store.home, process.cwd());
  write([...installedLines(store.home), ...mergedPackLines(added.merged), ...warnings, ...here.lines]);
  if (here.problem !== undefined) throw new Error(here.problem);
  prepareAdded(store.home, here.added);
  const leftOut = leftOutNamedPacks(specs, catalog);
  if (leftOut.length > 0) throw new Error(leftOut.join("\n"));
  return 0;
}

/**
 * Why each pack `rerail packs add` named by id or package name is still left out for its core range after the install
 * (`packCoreRange`, a range that cannot be read included):
 * npm keeps the version a pack is pinned to (`--save-exact`), so naming an installed pack again changes nothing, and
 * that version stays left out and is added to no repository. Says what moves it. A pack skipped for another reason
 * (an id it cannot take, a document it cannot read) is left to the list, whose line names that reason.
 */
function leftOutNamedPacks(specs: readonly string[], catalog: RuleCatalog): string[] {
  const lines = new Map<string, string>();
  for (const spec of specs.filter(spec => !isAbsolute(spec))) {
    const skipped = catalog.skipped.find(found => found.packageName === specPackage(spec));
    if (skipped === undefined || skipped.packageName === null || lines.has(skipped.packageName)) continue;
    if (skipped[packCoreRange] !== true) continue;
    const name = clean(rulePackShortName(skipped.packageName));
    const installed = skipped.version === null ? "" : `@${clean(skipped.version)}`;
    const byName = spec === specPackage(spec) ? "Adding a pack by its name keeps the version installed: " : "";
    lines.set(skipped.packageName, `${name}${installed} was not added: Rerail leaves it out, since ${clean(skipped.reason)}. `
      + `${byName}\`rerail packs update\` moves it to the newest version that fits, `
      + `or \`rerail packs add ${name}@<version>\` installs the version you name.`);
  }
  return [...lines.values()];
}

/** `rerail packs remove`: uninstalls the packs named under the packs lock, then lists what is installed. */
async function remove(args: readonly string[], usage: () => string, store: PackStore): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("packs", "remove");
  if (args.length === 0 || !args.every(isRemovalTarget)) {
    throw new Error(`Name the rule packs to remove by id or package, for example rerail packs remove typescript\n\n${usage()}`);
  }
  await withPacksLock(store.home, async () => {
    // Resolve every target before removing any, under the same lock as the uninstall.
    const removed = [...new Set(args.flatMap(argument => packagesToRemove(argument, store.home)))];
    const problem = takeoverProblem(removed, store.home);
    if (problem !== undefined) throw new Error(problem);
    await store.remove(removed);
  });
  // The daemon removes obsolete images under the preparation lock.
  requestPreparation(store.home);
  write(installedLines(store.home));
  return 0;
}

/** `rerail packs list`: the packs installed, and the rules of this checkout's own `.rerail/rules`. */
function list(args: readonly string[], usage: () => string, store: PackStore): number {
  if (hasHelpFlag(args)) return writeCommandUsage("packs", "list");
  parseArguments(args, { flags: [], options: [] }, argument => `Unknown packs list option: ${argument}\n\n${usage()}`);
  write([...installedLines(store.home), ...worktreeLines(store.home, repositoryIdentityLocation(process.cwd()).workspaceRoot)]);
  return 0;
}

/**
 * What a moved pack's line adds, in parentheses: the tag npm has it under when that is not the update channel (`next`,
 * for a pack the channel has no version of), and, for a third party's pack, that Rerail has not reviewed its new version.
 */
function packUpdateNotes(pack: PackUpdate, channel: string): string {
  const notes = [
    ...pack.tag === channel ? [] : [`from ${clean(pack.tag)}`],
    ...rulePackPublisher(pack.packageName) === RERAIL_PUBLISHER
      ? []
      : ["Rerail has not reviewed it"],
  ];
  return notes.length === 0 ? "" : ` (${notes.join("; ")})`;
}

/**
 * What `rerail packs update` says on stdout: each pack it moved and each retired pack it took out, or that every pack it
 * could check is the newest that fits.
 */
function packUpdateLines({ updated, failed, merged, problems }: PackUpdateRun, channel: string, coreVersion: string): string[] {
  if (updated.length === 0 && merged.length === 0) {
    return failed.length === 0 && problems.length === 0 ? [`Your rule packs are the newest versions that fit Rerail ${coreVersion}.`] : [];
  }
  const one = updated.length === 1;
  return [
    ...updated.length === 0 ? [] : [`Updated ${one ? "a rule pack" : `${updated.length} rule packs`}; every repository that adds ${one ? "it" : "one"} runs its new rules:`],
    ...updated.map(pack => `  ${clean(rulePackShortName(pack.packageName))} ${clean(pack.installed)} → ${clean(pack.available)}${packUpdateNotes(pack, channel)}`),
    ...mergedPackLines(merged),
  ];
}

/**
 * The retired packs `rerail packs update` or `rerail packs add` took out, each with the pack its rules are in now, under the same rule ids, so
 * a repository's settings and history for them carry over.
 */
function mergedPackLines(merged: readonly MergedPack[]): string[] {
  if (merged.length === 0) return [];
  return [
    `Removed ${merged.length === 1 ? "a retired rule pack" : `${merged.length} retired rule packs`}; each one's rules, with their settings, are in the pack named:`,
    ...merged.map(pack => `  ${clean(rulePackShortName(pack.packageName))} → ${clean(pack.into)}${pack.installed === undefined ? "" : ` (installed ${clean(pack.installed)})`}`),
  ];
}

/**
 * `rerail packs update`: moves each installed pack to the newest version on the update channel that the active core
 * loads, one at a time, each step on stderr as it starts. A registry check that failed fails the explicit command too,
 * so it stays pending for retry. A pack that could not be installed or does not load is put back, with why.
 */
async function update(args: readonly string[], usage: () => string, store: PackStore, restricted: boolean, force = true): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("packs", "update");
  parseArguments(args, { flags: [], options: [] }, argument => `Unknown packs update option: ${argument}\n\n${usage()}`);
  if (installedPackDirectories(store.home).length === 0) {
    write(["No rule packs are installed. `rerail packs recommend` suggests them for what a repository is built with."]);
    return 0;
  }
  // The channel slot (Decision 0807): this checkout's `.rerail/rerail.json`'s, else `RERAIL_CHANNEL`, else the update
  // channel `rerail update` recorded; under a signed profile, the recorded one.
  const channel = packsUpdateChannelSlot(restricted ? undefined : checkoutChannel(process.cwd()), process.env, updateChannel(store.home), restricted);
  return await refreshInstalledPacks(store.home, store.coreVersion ?? managedCoreVersion(store.home), async () => await updateInstalled(store, channel, force ? process.stdout : process.stderr), { force });
}

/** First use of a core: the same update and channel policy as packs update, once after success. */
export async function refreshPacksForCore(store: PackStore, restricted: boolean): Promise<number> {
  if (installedPackDirectories(store.home).length === 0) return 0;
  return await update([], () => "", store, restricted, false);
}

/** Reports the existing pack update's failures as failures, including an offline registry. */
async function updateInstalled(store: PackStore, channel: string, out: NodeJS.WritableStream): Promise<number> {
  const run = await updatePacks(store, streamProgress(process.stderr), undefined, channel);
  // A core update can change the engine even when every pack is current.
  requestPreparation(store.home);
  if (run.problems.length > 0) {
    process.stderr.write(`warning: could not check every rule pack for a newer version: ${run.problems.map(clean).join("; ")}\n`);
  }
  const lines = packUpdateLines(run, channel, store.coreVersion ?? managedCoreVersion(store.home));
  if (lines.length > 0) out.write(`${lines.join("\n")}\n`);
  for (const { update: pack, problem } of run.failed) {
    process.stderr.write(`rerail: could not update ${clean(rulePackShortName(pack.packageName))} to ${clean(pack.available)}: ${clean(problem)}\n`);
  }
  if (run.failed.length === 0 && run.problems.length === 0) return 0;
  process.stderr.write("Run `rerail packs update` to try again.\n");
  return 1;
}

/** Only a calibration that writes settings can change the checkout's program. */
function calibrate(args: readonly string[], usage: () => string, store: PackStore): number {
  const code = runPacksCalibrateCommand(args, usage, { home: store.home });
  if (hasHelpFlag(args)) return code;
  const { flags, options } = parseArguments(args, { flags: ["--dry-run", "--json"], options: ["--repo"] }, usage);
  if (!flags.has("--dry-run")) requestPreparation(store.home, resolve(options.get("--repo") ?? process.cwd()));
  return code;
}

type PacksSubcommand = (args: readonly string[], usage: () => string, store: PackStore, restricted: boolean) => number | Promise<number>;

/** By the word a person types: a Map, so a word like `toString` is no subcommand. */
const PACKS_SUBCOMMANDS: ReadonlyMap<string, PacksSubcommand> = new Map<string, PacksSubcommand>([
  ["list", list],
  ["add", add],
  ["remove", remove],
  ["update", update],
  ["recommend", recommend],
  ["calibrate", calibrate],
]);

/**
 * `rerail packs list|add|remove|update|recommend|calibrate`, on `store`'s home (`list` without a subcommand). `add`,
 * `remove` and `update` hold the packs lock while npm installs or removes. `restricted`: a signed profile restricts
 * updates to a channel, which `packs update` then keeps (the channel `rerail update` recorded) whatever a checkout's
 * file or the environment names.
 */
export async function runPacksCommand(args: readonly string[], usage: () => string, store: PackStore = npmPackStore(), restricted = false): Promise<number> {
  const [subcommand = "list", ...rest] = args;
  if (isHelpAction(subcommand)) return writeCommandUsage("packs");
  const run = PACKS_SUBCOMMANDS.get(subcommand);
  if (run === undefined) throw new Error(`Unknown packs command: ${subcommand}\n\n${usage()}`);
  return await run(rest, usage, store, restricted);
}
