/**
 * `rerail packs`: the rule packs installed on this machine (docs/rule-packs.md, "Installing packs"). Packs are npm
 * packages installed into the Rerail home, Rerail's own (`@neralabs/rerail-pack-<id>`) or a third party's
 * (`rerail-pack-<id>`, `@<scope>/rerail-pack-<id>`); a running daemon follows an install or removal without a restart.
 * `rerail packs add` also adds the packs it names to the repository of the checkout it is run in.
 */
import { existsSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { and, eq } from "drizzle-orm";
import { parseArguments } from "../daemon/daemon.js";
import { shellWord } from "../engine/command-line.js";
import { agentSession, type AgentSession } from "../engine/agent-session.js";
import { repositoryIdentityLocation, repositoryName } from "../engine/catalog/repository-identity.js";
import { checkoutStatus, lookupCheckout } from "../engine/catalog/repository-registry.js";
import type { CheckoutContext, RuleCatalog } from "../engine/catalog/repository-model.js";
import { addAttachment, recordSetUp } from "../engine/catalog/rule-configuration.js";
import { ruleAttachments } from "../engine/storage/schema.js";
import { activeCoreVersion, installedPackDirectories, loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { isWorktreePack, WORKTREE_PACK_ID, worktreeRuleCatalog, worktreeRulesDirectory } from "../engine/catalog/worktree-pack.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE, type RerailDatabase } from "../engine/storage/database.js";
import { approvalKey, packSubject, readApprovals, ruleSubject, type RuleApprovalSubject } from "../engine/catalog/rule-approval.js";
import { ruleDocumentDigest } from "../engine/stable-json.js";
import { streamProgress } from "../runtime/progress.js";
import { workspacePacks, workspaceStartState, type WorkspacePacks } from "../runtime/repository-start.js";
import {
  packIdOfPackage,
  RERAIL_PUBLISHER,
  RULE_PACK_ID,
  RULE_PACK_PACKAGE_NAME,
  rulePackPackageName,
  rulePackPackageOf,
  rulePackPublisher,
  rulePackShortName,
  rulesStartingOn,
  type NoFitExplanation,
  type RulePack,
  type RulePackLocalSource,
} from "../engine/catalog/rule-packs.js";
import { clean, looksForText, noFitScanLines } from "../harness/setup-screens.js";
import {
  addPackSpecs,
  discoverPacks,
  installedPackagesOf,
  npmPackStore,
  updateChannel,
  updatePacks,
  type DiscoveredPack,
  type PackDiscovery,
  type PackStore,
  type PackUpdate,
  type PackUpdateRun,
  type PackVersion,
} from "../setup/rule-pack-store.js";
import { withPacksLock } from "../setup/packs-lock.js";
import { runPacksCalibrateCommand } from "./packs-calibrate.js";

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

/**
 * The packages `rerail packs remove` uninstalls for one argument: a pack's package name is itself; a pack id is every
 * installed package that holds it, Rerail's own and any other, so no other pack takes the id once it is gone (with
 * none installed, Rerail's own package, which npm finds nothing to remove of). Undefined for anything else.
 */
function packagesToRemove(argument: string, home: string): string[] | undefined {
  if (RULE_PACK_PACKAGE_NAME.test(argument)) return [argument];
  if (!RULE_PACK_ID.test(argument)) return undefined;
  const installed = installedPackagesOf(argument, home);
  return installed.length === 0 ? [rulePackPackageName(argument)] : installed;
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
 * folder or tarball whatever its `package.json` calls it: nothing has vetted it, so its rules run in Log until a person
 * approves this version, and from then on what it says reaches the coding agent.
 */
function unreviewedWarning(pack: PackVersion, localSource: RulePackLocalSource | undefined): string {
  const what = localSource === undefined ? "is not one of Rerail's packs" : `was installed from the ${localSource.kind} ${clean(localSource.path)}, not from npm`;
  return `${clean(pack.packageName)}@${clean(pack.version)} ${what}, and Rerail has not reviewed it. `
    + "Its rules run in Log until a person reads them and approves this version "
    + `(rerail rules approve ${clean(pack.packageName)}); from then on, in every repository that adds it, their steer text reaches the coding agent.`;
}

function write(lines: readonly string[]): void {
  process.stdout.write(lines.length === 0 ? "" : `${lines.join("\n")}\n`);
}

/** The approvals recorded in `home`'s database, without creating it; none when there is no database yet. */
function approvalsIn(home: string): ReadonlySet<string> {
  const path = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(path)) return new Set();
  const database = openRerailDatabase(path, { readonly: true });
  try {
    return readApprovals(database);
  } finally {
    database.$client.close();
  }
}

/** Why `subject` steers no one yet, with what approves it, or "" when it needs no approval or has it. */
function waitingNote(subject: RuleApprovalSubject | undefined, name: string, approvals: ReadonlySet<string>): string {
  return subject === undefined || approvals.has(approvalKey(subject)) ? "" : `  waiting for approval, runs in Log until then: rerail rules approve ${clean(name)}`;
}

/** The line under a pack whose rules `ids` this Rerail no longer runs: how many, which, and what runs them again. */
function notRunNote(ids: readonly string[]): string {
  const [count, they, them] = ids.length === 1 ? ["1 rule does", "it tests", "it"] : [`${ids.length} rules do`, "they test", "them"];
  return `${count} not run on this Rerail: ${they} a token parsed files now leave out, and the pack's next version runs ${them} again: ${ids.map(clean).join(", ")}`;
}

/**
 * The packs installed in `home` and those left out, as `rerail packs list` prints them. A pack installed from a folder
 * or tarball says so, with its path: its name is whatever that folder's `package.json` says, published by no one. A
 * pack waiting for a person's approval says so, with the command that approves it.
 */
function installedLines(home: string): string[] {
  const catalog = loadRuleCatalog(home);
  const packs = [...catalog.packs.values()];
  const approvals = approvalsIn(home);
  const lines = packs.length === 0
    ? [catalog.skipped.length === 0
      ? "No rule packs are installed. `rerail packs recommend` suggests them for what a repository is built with."
      : "No rule pack loads:"]
    : packs.flatMap(pack => {
      const name = pack.packageName === null ? pack.id : rulePackShortName(pack.packageName);
      const from = pack.localSource === undefined ? "" : `  (from the ${pack.localSource.kind} ${clean(pack.localSource.path)})`;
      const waiting = waitingNote(packSubject(catalog, pack), pack.packageName ?? pack.id, approvals);
      const notRun = pack.rules.filter(rule => catalog.notRun.has(rule.id)).map(rule => rule.id);
      const startOn = rulesStartingOn(pack, catalog.notRun);
      return [
        `  ${clean(name)}@${clean(pack.version ?? "?")}  ${clean(pack.name)}: ${startOn} of ${pack.rules.length} rules start on${from}`,
        ...(waiting === "" ? [] : [`  ${waiting}`]),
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
 * The rules of the checkout at `checkoutRoot` in its own `.rerail/rules`, whether they run, and the documents there
 * left out, as `rerail packs list` prints them in a checkout; nothing without such rules.
 */
function worktreeLines(home: string, checkoutRoot: string): string[] {
  const installed = loadRuleCatalog(home);
  const catalog = worktreeRuleCatalog(installed, checkoutRoot);
  if (catalog === installed) return [];
  const pack = catalog.packs.get(WORKTREE_PACK_ID);
  const rules = pack !== undefined && isWorktreePack(pack) ? pack.rules : [];
  const directory = worktreeRulesDirectory(checkoutRoot);
  const notRunning = rules.length === 0 ? undefined : notRunningLine(home, checkoutRoot);
  const approvals = approvalsIn(home);
  return [
    `This worktree's own rules, in ${clean(directory)} (pack ${WORKTREE_PACK_ID}, here only): ${rules.length}`,
    ...(notRunning === undefined ? [] : [notRunning]),
    ...rules.map(rule => {
      const document = catalog.documents.get(rule.id);
      const waiting = waitingNote(document === undefined ? undefined : ruleSubject(rule.id, ruleDocumentDigest(document)), rule.id, approvals);
      return `  ${clean(rule.id)} (${rule.kind}, ${rule.mode})${waiting === "" ? "" : `\n  ${waiting}`}`;
    }),
    ...catalog.skipped.slice(installed.skipped.length)
      .map(skipped => `  left out: ${clean(relative(directory, skipped.path) || skipped.path)}: ${clean(skipped.reason)}`),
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

async function recommend(args: readonly string[], usage: () => string, store: PackStore): Promise<number> {
  const { options } = parseArguments(args, { flags: [], options: ["--repo"] }, argument => `Unknown packs recommend option: ${argument}\n\n${usage()}`);
  const { workspaceRoot } = repositoryIdentityLocation(resolve(options.get("--repo") ?? process.cwd()));
  const discovery = await discoverPacks(workspaceRoot, store);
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

/**
 * The loaded packs that `specs` (`packAddSpec`'s) name, each once, whether or not the install changed them: a folder or
 * tarball is the pack installed from it, a package name at any version is the pack that package holds.
 */
function namedPacks(specs: readonly string[], catalog: RuleCatalog): RulePack[] {
  const packs = [...catalog.packs.values()];
  const named = (spec: string): RulePack | undefined => (isAbsolute(spec)
    ? packs.find(pack => pack.localSource !== undefined && realPath(pack.localSource.path) === realPath(spec))
    : packs.find(pack => pack.packageName === specPackage(spec)));
  return [...new Map(specs.flatMap(spec => named(spec) ?? []).map(pack => [pack.id, pack])).values()];
}

/** What `addToCheckout` did in a checkout's repository: the packs it added, those added there already, and whether it was set up before. */
interface CheckoutPacksAdded {
  readonly adding: readonly string[];
  readonly already: readonly string[];
  readonly setUp: boolean;
}

/** Why `addPacksTo` changed nothing: the repository is set up, and the coding agent of `session` runs the command. */
interface AgentRefused {
  readonly refused: AgentSession;
}

/**
 * Adds packs `ids` to `checkout`'s repository for the whole repository, in one transaction: setting it up with them
 * when it is not set up, and leaving a pack added there already where it is. Changes nothing when it is set up and
 * `session` is a coding agent's.
 */
function addPacksTo(database: RerailDatabase, checkout: CheckoutContext, ids: readonly string[], session: AgentSession | undefined): CheckoutPacksAdded | AgentRefused {
  const { repositoryKey } = checkout;
  return database.transaction((tx): CheckoutPacksAdded | AgentRefused => {
    const setUp = checkoutStatus(tx, checkout).setUp;
    if (setUp && session !== undefined) return { refused: session };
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

/** Why `rerail packs add` added nothing after installing: the database's `error`, and what adds the pack then. */
function notAddedProblem(error: unknown): string {
  return `Not added to a repository: ${clean(error instanceof Error ? error.message : String(error))}. `
    + "The pack is installed: run `rerail packs add` again, or add it on the dashboard's Rule packs page (rerail manage).";
}

/** Why `rerail packs add`, run by `refused`'s coding agent, did not add to set-up repository `name`, and what the person can run: `args`. */
function refusedLine(name: string, { refused }: AgentRefused, args: readonly string[]): string {
  return `Not added to ${clean(name)}: it is set up, so a coding agent can't add a pack to the whole repository (${refused.agent} runs this command, ${refused.variable} is set). `
    + `Ask the person to add it on the dashboard's Rule packs page, or to run rerail packs add ${args.map(clean).join(" ")} in their own terminal.`;
}

/**
 * What `rerail packs add` prints of adding packs `ids` to the repository of `checkouts` (`addPacksTo`), run in the
 * checkout unless `inIt` is false; `args` are the command's, for the person to run.
 */
function addToRepository(database: RerailDatabase, checkouts: RepositoryCheckouts, ids: readonly string[], args: readonly string[], home: string, session: AgentSession | undefined, inIt: boolean): string[] {
  const name = repositoryName(checkouts[0].checkoutPath);
  const added = addPacksTo(database, checkouts[0], ids, session);
  return "refused" in added ? [refusedLine(name, added, args)] : addedLines(name, added, home, checkouts.map(checkout => checkout.checkoutPath), inIt);
}

/**
 * The checkout Rerail knows that holds `path`. Inside Git that is the checkout Git places it in. Outside Git
 * `lookupCheckout` takes a folder for its own checkout, so the nearest parent folder Rerail recorded as one holds it.
 */
function checkoutHolding(database: RerailDatabase, path: string): CheckoutContext | undefined {
  for (let folder = path; ; folder = dirname(folder)) {
    const checkout = lookupCheckout(database, folder);
    if (checkout !== undefined || dirname(folder) === folder) return checkout;
  }
}

/**
 * The repositories whose checkouts Rerail knows hold the folder or tarball each of `packs` was installed from, each
 * with those checkouts and the packs they hold, and the packs no such checkout holds: a pack installed by name, or from
 * a folder outside every checkout. Packs in two worktrees of one repository are added to it together.
 */
function checkoutsHolding(database: RerailDatabase, packs: readonly RulePack[]): { held: Array<{ checkouts: RepositoryCheckouts; ids: string[] }>; unheld: string[] } {
  const held = new Map<string, { checkouts: RepositoryCheckouts; ids: string[] }>();
  const unheld: string[] = [];
  for (const pack of packs) {
    const source = pack.localSource;
    const checkout = source === undefined ? undefined : checkoutHolding(database, source.kind === "folder" ? source.path : dirname(source.path));
    if (checkout === undefined) {
      unheld.push(pack.id);
      continue;
    }
    held.set(checkout.repositoryKey, withPack(held.get(checkout.repositoryKey), checkout, pack.id));
  }
  return { held: [...held.values()], unheld };
}

/** A repository's `entry` in `checkoutsHolding` with pack `id`, held by `checkout`, added. */
function withPack(entry: { checkouts: RepositoryCheckouts; ids: string[] } | undefined, checkout: CheckoutContext, id: string): { checkouts: RepositoryCheckouts; ids: string[] } {
  if (entry === undefined) return { checkouts: [checkout], ids: [id] };
  const known = entry.checkouts.some(other => other.checkoutPath === checkout.checkoutPath);
  return { checkouts: known ? entry.checkouts : [...entry.checkouts, checkout], ids: [...entry.ids, id] };
}

/**
 * Adds `packs` to repositories in the database at `databasePath`, as `addToCheckout` says, pushing onto `lines` what
 * `rerail packs add` prints of each repository as it is added to. Returns the ids of the packs added to no repository;
 * throws what the database throws, with `lines` holding what was added before it did.
 */
function addInDatabase(databasePath: string, packs: readonly RulePack[], args: readonly string[], home: string, cwd: string, session: AgentSession | undefined, lines: string[]): string[] {
  const database = openRerailDatabase(databasePath);
  try {
    const checkout = lookupCheckout(database, cwd);
    if (checkout !== undefined) {
      lines.push(...addToRepository(database, [checkout], packs.map(pack => pack.id), args, home, session, true));
      return [];
    }
    const { held, unheld } = checkoutsHolding(database, packs);
    for (const { checkouts, ids } of held) lines.push(...addToRepository(database, checkouts, ids, args, home, session, false));
    return unheld;
  } finally {
    database.$client.close();
  }
}

/**
 * Adds `packs` to the repository of the checkout at `cwd`, for the whole repository, as `repository_attachments_set`
 * does (`addPacksTo`). Run in a folder Rerail has not recorded in `home`, a pack installed from a folder or tarball kept
 * in a checkout Rerail knows is added to that checkout's repository, as `rerail packs add ./web-client/.rerail` from
 * the folder holding `web-client`; any other pack is only installed, and where no database is, none is made (a CI
 * machine installing packs for `rerail scan --pack`). From a coding agent's session a set-up repository is not changed,
 * as the API refuses it. Returns what `rerail packs add` prints of it, and the problem when the database could not be
 * read or written (`SQLITE_BUSY` past its wait while another Rerail process writes, say); `args` are the command's, for
 * the person to run.
 */
function addToCheckout(packs: readonly RulePack[], args: readonly string[], home: string, cwd: string, session = agentSession()): { lines: string[]; problem?: string } {
  if (packs.length === 0) return { lines: [] };
  const databasePath = join(home, RERAIL_DATABASE_FILE);
  const unknown = (unheld: readonly string[]): string => `Not added to a repository: ${unheld.length === packs.length ? "" : `${unheld.map(clean).join(", ")}. `}`
    + `Rerail does not know ${clean(cwd)}. Run \`rerail packs add\` in a repository Rerail is set up or started in, or add the pack on the dashboard's Rule packs page (rerail manage).`;
  if (!existsSync(databasePath)) return { lines: [unknown(packs.map(pack => pack.id))] };
  const lines: string[] = [];
  try {
    const unheld = addInDatabase(databasePath, packs, args, home, cwd, session, lines);
    return { lines: unheld.length === 0 ? lines : [...lines, unknown(unheld)] };
  } catch (error) {
    return { lines, problem: notAddedProblem(error) };
  }
}

/**
 * `rerail packs add`: installs the packs named, adds them to the repository of the checkout it is run in
 * (`addToCheckout`), then lists what is installed, warning of each pack Rerail has not reviewed. It fails, after that
 * list, when the database kept it from adding the packs.
 */
async function add(args: readonly string[], usage: () => string, store: PackStore): Promise<number> {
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
  write([...installedLines(store.home), ...warnings, ...here.lines]);
  if (here.problem !== undefined) throw new Error(here.problem);
  return 0;
}

/** `rerail packs remove`: uninstalls the packs named under the packs lock, then lists what is installed. */
async function remove(args: readonly string[], usage: () => string, store: PackStore): Promise<number> {
  if (args.length === 0 || args.some(argument => packagesToRemove(argument, store.home) === undefined)) {
    throw new Error(`Name the rule packs to remove by id or package, for example rerail packs remove typescript\n\n${usage()}`);
  }
  const removed = [...new Set(args.flatMap(argument => packagesToRemove(argument, store.home)!))];
  await withPacksLock(store.home, async () => {
    // Read under the lock, so no install in between changes which package holds an id.
    const problem = takeoverProblem(removed, store.home);
    if (problem !== undefined) throw new Error(problem);
    await store.remove(removed);
  });
  write(installedLines(store.home));
  return 0;
}

/** `rerail packs list`: the packs installed, and the rules of this checkout's own `.rerail/rules`. */
function list(args: readonly string[], usage: () => string, store: PackStore): number {
  parseArguments(args, { flags: [], options: [] }, argument => `Unknown packs list option: ${argument}\n\n${usage()}`);
  write([...installedLines(store.home), ...worktreeLines(store.home, repositoryIdentityLocation(process.cwd()).workspaceRoot)]);
  return 0;
}

/**
 * What a moved pack's line adds, in parentheses: the tag npm has it under when that is not the update channel (`next`,
 * for a pack the channel has no version of), and, for a third party's pack, that its new version waits for a person's
 * approval, its rules running in Log until then.
 */
function packUpdateNotes(pack: PackUpdate, channel: string): string {
  const notes = [
    ...pack.tag === channel ? [] : [`from ${clean(pack.tag)}`],
    ...rulePackPublisher(pack.packageName) === RERAIL_PUBLISHER
      ? []
      : [`Rerail has not reviewed it: its rules run in Log until you approve this version, rerail rules approve ${clean(pack.packageName)}`],
  ];
  return notes.length === 0 ? "" : ` (${notes.join("; ")})`;
}

/** What `rerail packs update` says on stdout: each pack it moved, or that every pack it could check is the newest that fits. */
function packUpdateLines({ updated, failed, problems }: PackUpdateRun, channel: string, coreVersion: string): string[] {
  if (updated.length === 0) {
    return failed.length === 0 && problems.length === 0 ? [`Your rule packs are the newest versions that fit Rerail ${coreVersion}.`] : [];
  }
  const one = updated.length === 1;
  return [
    `Updated ${one ? "a rule pack" : `${updated.length} rule packs`}; every repository that adds ${one ? "it" : "one"} runs its new rules:`,
    ...updated.map(pack => `  ${clean(rulePackShortName(pack.packageName))} ${clean(pack.installed)} → ${clean(pack.available)}${packUpdateNotes(pack, channel)}`),
  ];
}

/**
 * `rerail packs update`: moves each installed pack to the newest version on the update channel that the active core
 * loads, one at a time, each step on stderr as it starts. A pack npm could not be asked about is a warning; one that
 * could not be installed, or does not load, is put back and fails the command, naming why.
 */
async function update(args: readonly string[], usage: () => string, store: PackStore): Promise<number> {
  parseArguments(args, { flags: [], options: [] }, argument => `Unknown packs update option: ${argument}\n\n${usage()}`);
  if (installedPackDirectories(store.home).length === 0) {
    write(["No rule packs are installed. `rerail packs recommend` suggests them for what a repository is built with."]);
    return 0;
  }
  const run = await updatePacks(store, streamProgress(process.stderr));
  if (run.problems.length > 0) {
    process.stderr.write(`warning: could not check every rule pack for a newer version: ${run.problems.map(clean).join("; ")}\n`);
  }
  write(packUpdateLines(run, updateChannel(store.home), activeCoreVersion(store.home)));
  for (const { update: pack, problem } of run.failed) {
    process.stderr.write(`rerail: could not update ${clean(rulePackShortName(pack.packageName))} to ${clean(pack.available)}: ${clean(problem)}\n`);
  }
  if (run.failed.length === 0) return 0;
  process.stderr.write("Run `rerail packs update` to try again.\n");
  return 1;
}

type PacksSubcommand = (args: readonly string[], usage: () => string, store: PackStore) => number | Promise<number>;

/** By the word a person types: a Map, so a word like `toString` is no subcommand. */
const PACKS_SUBCOMMANDS: ReadonlyMap<string, PacksSubcommand> = new Map<string, PacksSubcommand>([
  ["list", list],
  ["add", add],
  ["remove", remove],
  ["update", update],
  ["recommend", recommend],
  ["calibrate", (args, usage, store) => runPacksCalibrateCommand(args, usage, { home: store.home })],
]);

/**
 * `rerail packs list|add|remove|update|recommend|calibrate`, on `store`'s home (`list` without a subcommand). `add`,
 * `remove` and `update` hold the packs lock while npm installs or removes.
 */
export async function runPacksCommand(args: readonly string[], usage: () => string, store: PackStore = npmPackStore()): Promise<number> {
  const [subcommand = "list", ...rest] = args;
  const run = PACKS_SUBCOMMANDS.get(subcommand);
  if (run === undefined) throw new Error(`Unknown packs command: ${subcommand}\n\n${usage()}`);
  return await run(rest, usage, store);
}
