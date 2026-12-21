/**
 * What `rerail config migrate` (Decisions 0800 §6, 0807 §3 and §8) does to a working tree, decided without writing:
 * `.rerail/packs.json`'s entries moved, as written and in order, into `packs` of `.rerail/rerail.json`, and the earlier
 * file removed; `core` set to the floor the file needs; with the person's consent, the packs this machine attaches to
 * the repository listed too. `rerail config migrate` and `rerail migrate`'s configuration step apply what it plans.
 *
 * The plan is a target state, read from what is on disk now, so a second run plans nothing (the file is byte for byte
 * the same), and a run that stopped between writing `.rerail/rerail.json` and removing `.rerail/packs.json`, or a merge
 * that brought `.rerail/packs.json` back with the same entries, is finished by the next: the two files listing the same
 * packs is the state the move leaves, and removing the earlier file completes it. Two files that list different packs
 * are refused, naming the entries that differ: which list is right is the person's call.
 *
 * Every result is checked as `rerail config check --no-rules` reads one, through the same reader, before anything is
 * written; nothing is written into a file or folder this user may not write, so a refusal leaves both files as they
 * were.
 */
import { accessSync, constants, lstatSync, type Stats } from "node:fs";
import { dirname, join, posix } from "node:path";
import semver from "semver";
import { PACKS_FILE, PacksFileError, parseDeclaredPacks, parsePacksFile, readPacksFileText, type DeclaredPack } from "../../engine/catalog/packs-file/packs-file.js";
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
} from "../../engine/catalog/repository-rules/repository-manifest.js";
import { declaredFolderProblems, packsListedTwiceMessage, referencedConfigurationProblem } from "../../engine/catalog/repository-rules/tree-configuration.js";
import { RERAIL_PACK_CORE_FLOOR } from "../../engine/catalog/rule-catalog.js";
import { readRuleFileText } from "../../engine/catalog/rule-documents.js";
import { RERAIL_PUBLISHER, rulePackPackageOf, rulePackPublisher } from "../../engine/catalog/rule-packs.js";
import { runGit } from "../../engine/git.js";
import { parseJsonWithoutDuplicateKeys } from "../../engine/json-duplicate-keys.js";
import { stableJsonText } from "../../engine/stable-json.js";
import { homePackEntry, homePackLabel, homePackSelection, type HomePack } from "./home-pack-selection.js";

/** What the person chose: whether to list this machine's packs in the file, and how they ask for it, for the hint. */
export interface ConfigMigrationOptions {
  /** The Rerail home whose pack selection for the repository is read; none is read when undefined. */
  readonly home?: string;
  /** List the packs this machine attaches to the repository in `.rerail/rerail.json`, following its channel. */
  readonly addHomePacks?: boolean;
  /** How the person asks for that, named in the hint; `rerail config migrate --add-home-packs` by default. */
  readonly addHomePacksHow?: string;
}

/** One pack entry the plan saw, and what it does with it: every entry of either file, and every pack this machine attaches. */
export interface ConfigMigrationPack {
  /** The entry's `id` or `path`. */
  readonly id: string;
  readonly outcome: "move" | "keep";
  /** A file, or `database` for this machine's attachment. */
  readonly from: string;
  readonly to?: string;
  readonly reason?: string;
}

/**
 * What `rerail config migrate` does to the working tree, decided without writing: the lines it says first, whether it
 * refuses, the files it writes (`text`) or removes (`null`) in that order, and what it says once they are done.
 */
export interface ConfigMigrationPlan {
  readonly lines: readonly string[];
  /** Nothing is written and the command exits 1. */
  readonly refused: boolean;
  readonly writes: readonly { readonly path: string; readonly text: string | null }[];
  readonly done: readonly string[];
  /**
   * When the plan removes `.rerail/packs.json` or adds home packs to `.rerail/rerail.json`: the Rerail every machine
   * and CI job that scans the repository must run before it is applied, since an earlier one scans without the packs
   * (0.2.x) or stops (0.3.0..before `scannersFloor`). The person confirms it (`--every-scanner-updated`); the command
   * cannot see the other machines.
   */
  readonly scannersFloor?: string;
  readonly packs: readonly ConfigMigrationPack[];
}

/** The keys `.rerail/rerail.json` has, in the order the command writes them. */
const MANIFEST_KEYS = ["core", "channel", "packs", "configs"] as const;

const NOT_VALID = "Nothing was moved: this repository's Rerail configuration is not valid.";

/** How many packs, in words. */
export const packCount = (count: number): string => count === 1 ? "1 pack" : `${count} packs`;

/** `entry`'s `key`, when `entry` is an object that has it: an entry of either file, as written. */
function field(entry: unknown, key: string): unknown {
  return typeof entry === "object" && entry !== null && key in entry ? Reflect.get(entry, key) : undefined;
}

/** The id an item names an entry by: its `path`, or its `id`. */
function entryId(entry: unknown): string {
  const path = field(entry, "path");
  const id = field(entry, "id");
  return typeof path === "string" ? path : typeof id === "string" ? id : JSON.stringify(entry);
}

/** How messages name an entry of either file: its `path`, or its `id` with its version. */
function entryLabel(entry: unknown): string {
  const version = field(entry, "version");
  return typeof field(entry, "path") !== "string" && typeof version === "string" ? `${entryId(entry)} ${version}` : entryId(entry);
}

/** The lstat of `path`, or undefined when nothing is there. */
function lstatOrMissing(path: string): Stats | undefined {
  try {
    return lstatSync(path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT" || (error as NodeJS.ErrnoException).code === "ENOTDIR") return undefined;
    throw error;
  }
}

/** Why the entries of the two files differ, in lines: those only one lists, or the same entries in another order. */
function differences(manifestEntries: readonly unknown[], fileEntries: readonly unknown[]): string[] {
  const keyed = (entries: readonly unknown[]): string[] => entries.map(entry => stableJsonText(entry) ?? "");
  const inManifest = keyed(manifestEntries);
  const inFile = keyed(fileEntries);
  const onlyManifest = manifestEntries.filter((_, index) => !inFile.includes(inManifest[index]!)).map(entryLabel);
  const onlyFile = fileEntries.filter((_, index) => !inManifest.includes(inFile[index]!)).map(entryLabel);
  if (onlyManifest.length === 0 && onlyFile.length === 0) return [`They list the same entries in another order.`];
  return [
    ...onlyFile.length === 0 ? [] : [`Only ${PACKS_FILE} lists: ${onlyFile.join(", ")}.`],
    ...onlyManifest.length === 0 ? [] : [`Only ${REPOSITORY_MANIFEST_FILE} lists: ${onlyManifest.join(", ")}.`],
  ];
}

/**
 * For a list naming a `path` that is not in the tree (a folder renamed or moved since): the tracked folders holding a
 * `pack.json` that no entry lists, at most five, so the person can correct the entry. Never guessed into the file.
 */
function unlistedPackFolders(root: string, entries: readonly unknown[]): string[] {
  const paths = entries.flatMap(entry => {
    const path = field(entry, "path");
    return typeof path === "string" ? [path] : [];
  });
  if (!paths.some(path => lstatOrMissing(join(root, ...path.split("/"))) === undefined)) return [];
  const listed = runGit(root, ["ls-files", "-z", "--", ":(glob)**/pack.json"], { question: "list-files" });
  if (listed.status !== 0) return [];
  const folders = listed.stdout.split("\0").filter(file => posix.basename(file) === "pack.json").map(file => posix.dirname(file)).filter(folder => folder !== "." && !paths.includes(folder));
  if (folders.length === 0) return [];
  return [
    `Folders in this repository that hold a pack no entry lists: ${folders.slice(0, 5).join(", ")}${folders.length > 5 ? `, and ${folders.length - 5} more` : ""}.`
      + ` If an entry means one of them (a folder renamed or moved), correct its "path", then run rerail config migrate again.`,
  ];
}

/** Whether `packageName`@`version` is a Rerail-published pack pinned to a release before `RERAIL_PACK_CORE_FLOOR` (0.3.0). */
export function isPreBreakingRerailPackPin(packageName: string, version: string): boolean {
  return rulePackPublisher(packageName) === RERAIL_PUBLISHER
    && semver.valid(version) !== null
    && semver.lt(version, `${RERAIL_PACK_CORE_FLOOR}-0`);
}

/**
 * The Rerail packs `entries` pin at a version published before Rerail 0.3.0: Rerail 0.3.0 and later refuse such a pack
 * when it ships `.rerail` rules written for an earlier Rerail, which only its package tells (a scan names it). Said,
 * never rewritten: which 0.3 version to pin is the person's to choose.
 */
function prerelease0_3Pins(entries: readonly unknown[]): string[] {
  const pins = entries.flatMap(entry => {
    const id = field(entry, "id");
    const version = field(entry, "version");
    if (typeof id !== "string" || typeof version !== "string") return [];
    const packageName = rulePackPackageOf(id);
    return packageName !== undefined && isPreBreakingRerailPackPin(packageName, version) ? [`${id} ${version}`] : [];
  });
  return pins.length === 0 ? [] : [
    `Pinned at a version published before Rerail ${RERAIL_PACK_CORE_FLOOR}: ${pins.join(", ")}. Rerail ${RERAIL_PACK_CORE_FLOOR} and later refuse such a pack when its rules were written for an earlier Rerail (a scan names each); pin a version published for 0.3 (npm view @neralabs/rerail-pack-<id> version), or leave out "version" to follow the channel.`,
  ];
}

/**
 * The CI workflows in the repository that install a Rerail before `floor` by exact version: each scans without the
 * packs once they move (0.2.x), or stops (0.3.0, 0.3.1). What the command can see of the scanners; the rest is said.
 */
function earlierWorkflowPins(root: string, floor: string): string[] {
  const listed = runGit(root, ["ls-files", "-z", "--", ".github/workflows"], { question: "list-files" });
  if (listed.status !== 0) return [];
  return listed.stdout.split("\0").filter(file => /\.ya?ml$/u.test(file)).flatMap(file => {
    let text: string;
    try {
      text = readRuleFileText(join(root, ...file.split("/")));
    } catch {
      return [];
    }
    const earlier = [...text.matchAll(/@neralabs\/rerail@(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)/gu)].map(match => match[1]!).filter(version => semver.valid(version) !== null && semver.lt(version, `${floor}-0`));
    return earlier.length === 0 ? [] : [`${file} installs @neralabs/rerail@${[...new Set(earlier)].join(", ")}: move it to ${floor} or later first.`];
  });
}

/**
 * Why the user may not make the plan's writes: a file it replaces or removes that is read-only, or a folder it cannot
 * create a file in. Checked before anything is written, so a refusal leaves both files as they were.
 */
function writeProblems(root: string, writes: readonly { readonly path: string }[]): string[] {
  const problems: string[] = [];
  for (const { path } of writes) {
    const label = posix.join(...path.slice(root.length + 1).split(/[\\/]/u));
    if (lstatOrMissing(path) !== undefined) {
      try {
        accessSync(path, constants.W_OK);
      } catch {
        problems.push(`${label} is read-only: make it writable, then run rerail config migrate again.`);
        continue;
      }
    }
    let folder = dirname(path);
    while (lstatOrMissing(folder) === undefined && dirname(folder) !== folder) folder = dirname(folder);
    try {
      accessSync(folder, constants.W_OK);
    } catch {
      problems.push(`${label} cannot be written: this user may not write in ${posix.join(...folder.slice(root.length + 1).split(/[\\/]/u)) || "the repository's folder"}.`);
    }
  }
  return [...new Set(problems)];
}

/**
 * Why `text`, written as the top level's `.rerail/rerail.json` at `root`, would not be a valid configuration, as
 * `rerail config check --no-rules` reads one once `.rerail/packs.json` is gone: its size, the file itself under
 * `coreVersion`, the folders its packs name, and the folders it references.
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
  try {
    const referenced = referencedConfigurationProblem(root, written.configs ?? [], written.packs ?? [], written.core);
    if (referenced !== undefined) problems.push(referenced.message);
  } catch (error) {
    if (!(error instanceof PacksFileError)) throw error;
    problems.push(error.message);
  }
  return problems;
}

/**
 * Whether the folders `configs` references read only under the channel floor: one of them lists a pack that follows
 * the channel, which a `core` admitting releases before the floor refuses.
 */
function referencesNeedChannelFloor(root: string, configs: readonly string[] | undefined, entries: readonly unknown[] | undefined): boolean {
  if (configs === undefined || configs.length === 0) return false;
  let packs: DeclaredPack[];
  try {
    packs = parseDeclaredPacks((entries ?? []) as Record<string, unknown>[], REPOSITORY_MANIFEST_FILE, { following: true });
  } catch {
    return false;
  }
  return referencedConfigurationProblem(root, configs, packs, REPOSITORY_MANIFEST_PACKS_CORE) !== undefined
    && referencedConfigurationProblem(root, configs, packs, REPOSITORY_MANIFEST_CHANNEL_CORE) === undefined;
}

/** What the command says of the packs this machine attaches to the repository that no file lists, when it lists none of them. */
function homePackLines(unlisted: readonly HomePack[], how: string): string[] {
  if (unlisted.length === 0) return [];
  const listable = unlisted.filter(pack => pack.unlistable === undefined);
  return [
    `This machine's Rerail also runs ${packCount(unlisted.length)} in this repository that no file lists: ${unlisted.map(homePackLabel).join(", ")}.`,
    ...unlisted.filter(pack => pack.unlistable !== undefined).map(pack => `${pack.id} stays this machine's own: ${pack.unlistable}.`),
    `They stay this machine's choice, kept in its Rerail database: its sessions keep running them, other machines and CI do not, and a scan of a repository that lists its packs in a file does not run them.`
      + (listable.length === 0 ? "" : ` To run them for everyone, ${how} lists them in ${REPOSITORY_MANIFEST_FILE}, following the channel; the installed versions above are not pins.`),
  ];
}

/** The machine's unlisted packs, with additions separated from the repository's existing entries. */
function homePackMigration(root: string, entries: unknown[] | undefined, options: ConfigMigrationOptions): {
  entries: unknown[] | undefined;
  adding: readonly HomePack[];
  lines: string[];
  items: ConfigMigrationPack[];
} {
  const selection = options.home === undefined ? { packs: [] } : homePackSelection(options.home, root);
  const listedPackages = new Set((entries ?? []).flatMap(entry => {
    const id = field(entry, "id");
    const packageName = typeof id === "string" ? rulePackPackageOf(id) : undefined;
    return packageName === undefined ? [] : [packageName];
  }));
  const unlisted = selection.packs.filter(pack => pack.installed === undefined || !listedPackages.has(pack.installed.packageName));
  const adding = options.addHomePacks === true ? unlisted.filter((pack): pack is HomePack & { installed: NonNullable<HomePack["installed"]> } => pack.unlistable === undefined) : [];
  return {
    entries: adding.length > 0 ? [...entries ?? [], ...adding.map(homePackEntry)] : entries,
    adding,
    lines: [
      ...selection.problem === undefined ? [] : [`This machine's pack selection for this repository could not be read (${selection.problem}); nothing here changes it.`],
      ...homePackLines(adding.length > 0 ? unlisted.filter(pack => pack.unlistable !== undefined) : unlisted, options.addHomePacksHow ?? "rerail config migrate --add-home-packs"),
    ],
    items: unlisted.map(pack => adding.includes(pack as never)
      ? { id: pack.id, outcome: "move", from: "database", to: REPOSITORY_MANIFEST_FILE }
      : { id: pack.id, outcome: "keep", from: "database", reason: pack.unlistable ?? "this machine's own choice" }),
  };
}

/** Keep the authored range unless it still admits readers below the resulting file's minimum. */
function coreForReaderFloor(before: string | undefined, floor: string | undefined, following: boolean): string | undefined {
  if (floor === undefined) return before;
  const below = before === undefined || (following ? admitsCoreBeforeChannelFloor(before) : admitsCoreBeforePacksFloor(before));
  if (!below) return before;
  return following ? REPOSITORY_MANIFEST_CHANNEL_CORE : REPOSITORY_MANIFEST_PACKS_CORE;
}

/** Explain a raised reader floor without changing a range that already satisfies it. */
function raisedCoreLines(core: string | undefined, before: string | undefined, following: boolean): string[] {
  if (core === before) return [];
  const raised = before !== undefined;
  return following
    ? [`Set "core" to "${core}"${raised ? ` (it was "${before}")` : ""}: the oldest Rerail that reads "channel", or a pack without "version", is ${REPOSITORY_MANIFEST_CHANNEL_FLOOR}.`]
    : raised ? [`Set "core" to "${core}" (it was "${before}"): the oldest Rerail that reads "packs" from ${REPOSITORY_MANIFEST_FILE} is ${REPOSITORY_MANIFEST_PACKS_FLOOR}.`] : [];
}

/** The completed move, in the same order as its reader-floor and pack-selection changes. */
function completedConfigurationLines(finishing: boolean, fileEntries: readonly unknown[] | undefined, adding: readonly HomePack[], raised: readonly string[], hadManifest: boolean): string[] {
  const added = adding.length === 0 ? [] : [`Listed ${packCount(adding.length)} this machine runs here in ${REPOSITORY_MANIFEST_FILE}, following the channel (installed here: ${adding.map(homePackLabel).join(", ")}). Existing version pins are unchanged.`];
  const moved = finishing
    ? [`Removed ${PACKS_FILE}: ${REPOSITORY_MANIFEST_FILE} already lists the same packs (a move that stopped before removing it, or a merge that brought it back). Commit the change.`]
    : fileEntries !== undefined
      ? [`Moved ${packCount(fileEntries.length)} from ${PACKS_FILE} into ${REPOSITORY_MANIFEST_FILE} and removed ${PACKS_FILE}. Commit both changes.`]
      : adding.length > 0
        ? [`${hadManifest ? "Updated" : "Wrote"} ${REPOSITORY_MANIFEST_FILE}. Commit the change.`]
        : [`No other value in ${REPOSITORY_MANIFEST_FILE} changed; it is written back as indented JSON. Commit the change.`];
  return [...raised, ...added, ...moved];
}

/** Reads `.rerail/packs.json`'s entries as written, or returns the refusal message lines if invalid. */
function readLegacyPacksFile(root: string): { ok: true; entries: unknown[] | undefined } | { ok: false; lines: readonly string[] } {
  let fileText: string | undefined;
  try {
    fileText = readPacksFileText(root);
    if (fileText === undefined) return { ok: true, entries: undefined };
    parsePacksFile(fileText);
    // Parsed already, so a `packs` list: the entries as written, which the reader's `DeclaredPack`s are not.
    return { ok: true, entries: field(parseJsonWithoutDuplicateKeys(fileText, PACKS_FILE), "packs") as unknown[] };
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    const bom = fileText?.startsWith("\uFEFF") === true
      ? [`${PACKS_FILE} starts with a byte order mark (U+FEFF), which no Rerail reads: save it as UTF-8 without one, then run rerail config migrate again.`]
      : [];
    return { ok: false, lines: [NOT_VALID, message, ...bom] };
  }
}

/** Reconciles packs listed in `.rerail/packs.json` and `.rerail/rerail.json`, refusing differing dual lists. */
function resolvePackEntries(
  fileEntries: unknown[] | undefined,
  manifestEntries: unknown[] | undefined,
): { ok: true; entries: unknown[] | undefined; finishing: boolean } | { ok: false; lines: readonly string[]; packs: readonly ConfigMigrationPack[] } {
  if (fileEntries === undefined) return { ok: true, entries: manifestEntries, finishing: false };
  if (manifestEntries === undefined) return { ok: true, entries: fileEntries, finishing: false };
  if (stableJsonText(fileEntries) !== stableJsonText(manifestEntries)) {
    return {
      ok: false,
      lines: [
        `Nothing was moved: ${REPOSITORY_MANIFEST_FILE} and ${PACKS_FILE} both list packs, and the lists differ. A repository lists its packs in one file, so every Rerail from ${REPOSITORY_MANIFEST_PACKS_FLOOR} refuses this tree.`,
        ...differences(manifestEntries, fileEntries),
        `Make ${REPOSITORY_MANIFEST_FILE}'s "packs" the list the repository runs, remove ${PACKS_FILE}, and commit both.`,
      ],
      packs: [...manifestEntries, ...fileEntries].map(entry => ({ id: entryId(entry), outcome: "keep" as const, from: REPOSITORY_MANIFEST_FILE, reason: "the two files list different packs" })),
    };
  }
  // The move stopped after writing the manifest, or a merge brought the earlier file back unchanged: removing it finishes.
  return { ok: true, entries: manifestEntries, finishing: true };
}

/** Builds the target manifest object in canonical key order while preserving any unrecognized keys for validation. */
function buildTargetManifest(
  raw: Record<string, unknown> | undefined,
  core: string | undefined,
  channel: unknown,
  entries: readonly unknown[] | undefined,
  configs: readonly string[] | undefined,
): Record<string, unknown> {
  return {
    ...core === undefined ? {} : { core },
    ...channel === undefined ? {} : { channel },
    ...entries === undefined ? {} : { packs: entries },
    ...configs === undefined ? {} : { configs },
    ...Object.fromEntries(Object.entries(raw ?? {}).filter(([key]) => !(MANIFEST_KEYS as readonly string[]).includes(key))),
  };
}

/** The plan for the working tree at `root` under core `coreVersion`, with what the person chose (`options`). Writes nothing. */
export function planConfigMigration(root: string, coreVersion: string, options: ConfigMigrationOptions = {}): ConfigMigrationPlan {
  const refuse = (lines: readonly string[], packs: readonly ConfigMigrationPack[] = []): ConfigMigrationPlan => ({ lines, refused: true, writes: [], done: [], packs });
  if (lstatOrMissing(join(root, ".rerail"))?.isSymbolicLink() === true) {
    return refuse([
      `Nothing was moved: .rerail is a symbolic link. No Rerail reads a repository's configuration through one, so neither ${PACKS_FILE} nor ${REPOSITORY_MANIFEST_FILE} behind it has run.`,
      `Make .rerail a folder of the repository, then run rerail config migrate again.`,
    ]);
  }

  // The manifest as written. One the reader refuses is rewritten only when the refusal is its `core` below a floor: the
  // result is checked below, and any other refusal is the reader's own message.
  const manifestPath = join(root, REPOSITORY_MANIFEST_FILE);
  const read = checkRepositoryManifest(root, coreVersion);
  if (!read.ok && (read.unsatisfiedCore !== undefined || read.core === undefined)) return refuse([NOT_VALID, read.reason]);
  const raw = lstatOrMissing(manifestPath) === undefined
    ? undefined
    : parseJsonWithoutDuplicateKeys(readRuleFileText(manifestPath, MAX_REPOSITORY_MANIFEST_BYTES), REPOSITORY_MANIFEST_FILE) as Record<string, unknown>;

  const legacy = readLegacyPacksFile(root);
  if (!legacy.ok) return refuse(legacy.lines);
  const fileEntries = legacy.entries;

  const manifestEntries: unknown[] | undefined = Array.isArray(raw?.packs) ? raw.packs : undefined;
  const resolved = resolvePackEntries(fileEntries, manifestEntries);
  if (!resolved.ok) return refuse(resolved.lines, resolved.packs);
  const { finishing } = resolved;
  const removesPacksFile = fileEntries !== undefined;

  const home = homePackMigration(root, resolved.entries, options);
  const entries = home.entries;
  const homeLines = home.lines;

  // `core`: the one written, raised to the floor the file needs (Decision 0807 §3: `core` is the oldest Rerail that
  // reads the file, and a file with these keys is read by none before the floor).
  const channel = raw?.channel;
  // Checked below as the reader checks the file: until then, the values as written.
  const configs = Array.isArray(raw?.configs) ? raw.configs as string[] : undefined;
  const following = channel !== undefined
    || (entries ?? []).some(entry => field(entry, "id") !== undefined && field(entry, "version") === undefined)
    || referencesNeedChannelFloor(root, configs, entries);
  const floor = following ? REPOSITORY_MANIFEST_CHANNEL_FLOOR : entries !== undefined || configs !== undefined ? REPOSITORY_MANIFEST_PACKS_FLOOR : undefined;
  const before = typeof raw?.core === "string" ? raw.core : undefined;
  const core = coreForReaderFloor(before, floor, following);

  const manifestItems: ConfigMigrationPack[] = finishing || fileEntries === undefined
    ? (manifestEntries ?? []).map(entry => ({ id: entryId(entry), outcome: "keep", from: REPOSITORY_MANIFEST_FILE }))
    : fileEntries.map(entry => ({ id: entryId(entry), outcome: "move", from: PACKS_FILE, to: REPOSITORY_MANIFEST_FILE }));
  const items = [...manifestItems, ...home.items];

  if (raw === undefined && entries === undefined) {
    return { lines: [`There is nothing to move: this repository has no ${PACKS_FILE}.`, ...homeLines], refused: false, writes: [], done: [], packs: items };
  }
  const target = buildTargetManifest(raw, core, channel, entries, configs);
  const rewrites = raw === undefined || stableJsonText(target) !== stableJsonText(raw);
  if (!rewrites && !removesPacksFile) {
    const why = manifestEntries !== undefined ? `${REPOSITORY_MANIFEST_FILE} already lists this repository's packs` : `this repository has no ${PACKS_FILE}`;
    if (!read.ok) return refuse([NOT_VALID, read.reason, ...homeLines], items);
    return { lines: [`There is nothing to move: ${why}.`, ...homeLines], refused: false, writes: [], done: [], packs: items };
  }

  const text = `${JSON.stringify(target, null, 2)}\n`;
  // A file the reader refused for more than its `core` is refused by it with `core` raised too: its own message says
  // what to fix. One refused only for its `core` is the one this command rewrites.
  if (!read.ok && !checkRepositoryManifestText(text, manifestPath, coreVersion).ok) return refuse([NOT_VALID, read.reason, ...homeLines], items);
  const problems = writtenManifestProblems(root, text, coreVersion, false);
  if (problems.length > 0) {
    const what = removesPacksFile ? "Nothing was moved" : "Nothing was changed";
    return refuse([`${what}: the result would not be a valid configuration.`, ...problems, ...unlistedPackFolders(root, entries ?? []), ...homeLines], items);
  }
  const writes = [
    ...rewrites ? [{ path: manifestPath, text }] : [],
    ...removesPacksFile ? [{ path: join(root, PACKS_FILE), text: null }] : [],
  ];
  const unwritable = writeProblems(root, writes);
  if (unwritable.length > 0) return refuse([removesPacksFile ? "Nothing was moved:" : "Nothing was changed:", ...unwritable], items);

  const addsHomePacks = home.adding.length > 0;
  const scannersFloor = removesPacksFile || addsHomePacks ? floor ?? REPOSITORY_MANIFEST_PACKS_FLOOR : undefined;
  return {
    lines: [
      ...scannersFloor === undefined ? [] : removesPacksFile ? scannersLimit(scannersFloor) : addedPacksLimit(scannersFloor),
      ...scannersFloor === undefined ? [] : earlierWorkflowPins(root, scannersFloor),
      ...prerelease0_3Pins(removesPacksFile && !finishing ? fileEntries! : []),
      ...homeLines,
    ],
    refused: false,
    writes,
    done: completedConfigurationLines(finishing, fileEntries, home.adding, raisedCoreLines(core, before, following), raw !== undefined),
    ...scannersFloor === undefined ? {} : { scannersFloor },
    packs: items,
  };
}

/**
 * What a release before `floor` does with the migrated repository (Decision 0800 §7), said before the move: no file
 * can gate a reader that predates the gate, so the order is the person's to keep.
 */
export function scannersLimit(floor: string): string[] {
  return [
    `Rerail 0.2.x and earlier read neither ${REPOSITORY_MANIFEST_FILE} nor the packs it lists: once ${PACKS_FILE} is gone they scan this repository with .rerail/rules/ alone, and pass without its packs.`,
    `Releases from 0.3.0 and before ${floor} stop instead, asking for an update. So commit this only once every machine and CI job that scans this repository runs Rerail ${floor} or later; until then ${PACKS_FILE} is read by every release.`,
  ];
}

/**
 * What a release before `floor` does when home packs are written into `.rerail/rerail.json` without removing
 * `.rerail/packs.json` (Decision 0809 §3): 0.2.x scans without them, and 0.3.0..before `floor` stop asking for an
 * update, so adding them requires every scanner to be updated first.
 */
function addedPacksLimit(floor: string): string[] {
  return [
    `Rerail 0.2.x and earlier read neither ${REPOSITORY_MANIFEST_FILE} nor the packs it lists: they scan this repository with .rerail/rules/ alone, and pass without these packs.`,
    `Releases from 0.3.0 and before ${floor} stop instead, asking for an update. So commit this only once every machine and CI job that scans this repository runs Rerail ${floor} or later.`,
  ];
}
