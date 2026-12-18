/**
 * The exact Rerail a repository runs (Decision 0807): its `.rerail/rerail.json`'s `core` range and `channel`, and the
 * packs it lists, resolved against the registry to one core version and one version of each published pack.
 * `rerail config resolve` prints it, `rerail config install` installs it, and a scan and set-up take the version of a
 * pack that follows the channel from here, for the core that runs: one function, so no two of them disagree.
 *
 * Each slot (`channel`, `core`, `packs`) is filled in one order: what the file names, then what the caller passes
 * (`--channel`, or `RERAIL_CHANNEL` in the environment), then the built-in default (`latest`, any core, no packs).
 */
import semver from "semver";
import type { PublishedPack } from "../engine/catalog/packs-file/packs-file.js";
import { RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { satisfiesCoreRange } from "../engine/catalog/rule-catalog.js";
import { runGit } from "../engine/git.js";
import {
  checkRepositoryManifest,
  DEFAULT_RERAIL_CHANNEL,
  isRerailChannel,
  REPOSITORY_MANIFEST_FILE,
  RERAIL_CHANNELS,
  type RerailChannel,
} from "../engine/catalog/repository-rules/repository-manifest.js";
import type { ConfigurationProblem, TreeConfiguration } from "../engine/catalog/repository-rules/tree-configuration.js";
import { fetchProblemReason, fitsCore, type ResolutionRegistry } from "./rule-pack-store.js";

/** The schema id of `rerail config resolve --json`'s document. */
export const RESOLVE_SCHEMA = "rerail.resolve/1";

/** The environment variable that fills the channel slot as `--channel` does, when the file names none. */
export const CHANNEL_VARIABLE = "RERAIL_CHANNEL";

/**
 * The channel the caller passes for a file that names none: `--channel` (`flag`), else `RERAIL_CHANNEL`; undefined
 * for neither. Throws for a value that is no channel.
 */
export function callerChannel(flag: string | undefined, env: NodeJS.ProcessEnv = process.env): RerailChannel | undefined {
  const [value, from] = flag !== undefined ? [flag, "--channel"] : [env[CHANNEL_VARIABLE] || undefined, CHANNEL_VARIABLE];
  if (value === undefined) return undefined;
  if (!isRerailChannel(value)) throw new Error(`${from} takes ${RERAIL_CHANNELS.join(", ")}, not ${value}`);
  return value;
}

/** The channel slot: the one the file names, else the caller's, else `latest`. */
export const channelSlot = (file: RerailChannel | undefined, caller: RerailChannel | undefined): RerailChannel => file ?? caller ?? DEFAULT_RERAIL_CHANNEL;

/**
 * The channel the `.rerail/rerail.json` of the checkout `cwd` is in names, whichever Rerail runs: what `rerail update`
 * and `rerail packs update` take before their caller's channel. Undefined outside a checkout, without the file or the
 * key, or for a file that cannot be read: its problem is `rerail config check`'s to report, not an update's.
 */
export function checkoutChannel(cwd: string): RerailChannel | undefined {
  const top = runGit(cwd, ["rev-parse", "--show-toplevel"]);
  if (top.status !== 0) return undefined;
  const read = checkRepositoryManifest(top.stdout.replace(/\n$/u, ""), null);
  return read.ok ? read.manifest?.channel : read.floored?.channel;
}

/** A published pack as a resolution gives it: `version` null when none could be resolved, with a problem saying why. */
export interface ResolvedPack {
  readonly id: string;
  readonly packageName: string;
  readonly version: string | null;
  /** Whether the file names the version (it stays as written), or the pack follows the channel. */
  readonly pinned: boolean;
}

/** `rerail config resolve --json`'s document: exact versions only, or null with a problem naming why. */
export interface Resolution {
  readonly schema: typeof RESOLVE_SCHEMA;
  /** The channel resolved on: the file's, else the caller's, else `latest`. */
  readonly channel: RerailChannel;
  /** The file's `core` range (null without a manifest, which admits any core) and the core version it resolved to. */
  readonly core: { readonly range: string | null; readonly version: string | null };
  /** Each published pack the configuration lists, once, in its order. Packs in the repository need no install. */
  readonly packs: readonly ResolvedPack[];
  readonly problems: readonly ConfigurationProblem[];
}

/** One package's version resolved, or the problem that left it unresolved. */
export type ResolvedVersion = { readonly version: string } | { readonly problem: ConfigurationProblem };

/** The version `packageName` has under the dist-tag `channel`; undefined when it has none semver reads. */
async function channelVersion(registry: ResolutionRegistry, packageName: string, channel: RerailChannel): Promise<string | undefined> {
  const tagged = (await registry.listing(packageName)).distTags.get(channel);
  return tagged !== undefined && semver.valid(tagged) !== null ? tagged : undefined;
}

/**
 * The version of the published pack `pack` that runs on core `core` on `channel`: the version the file pins, or, for a
 * pack that follows the channel, its version under the channel's dist-tag. Either must name a core range that admits
 * `core`. A problem, naming `file` and the pack, says why there is none.
 */
export async function resolvePackVersion(
  pack: PublishedPack, channel: RerailChannel, core: string, registry: ResolutionRegistry, file: string,
): Promise<ResolvedVersion> {
  const problem = (message: string) => ({ problem: { file, message } });
  try {
    const version = pack.version ?? await channelVersion(registry, pack.packageName, channel);
    if (version === undefined) return problem(`${file} lists ${pack.packageName}, which has no version on the ${channel} channel. Pin a version, or change channel.`);
    const viewed = (await registry.viewed(pack.packageName, [version])).get(version);
    if (viewed === undefined) return problem(`${file} pins ${pack.packageName}@${version}, which npm does not have`);
    if (fitsCore(viewed, core, pack.packageName)) return { version };
    return problem(pack.version === undefined
      ? `${file} lists ${pack.packageName}, whose ${channel} version ${version} needs Rerail ${viewed.coreRange}, not ${core}. Pin a version for ${core}, or change channel.`
      : `${file} pins ${pack.packageName}@${version}, which needs Rerail ${viewed.coreRange}, not ${core}. Pin a version for ${core}, or leave "version" out for the channel's.`);
  } catch (error) {
    return problem(fetchProblemReason(pack.packageName, error));
  }
}

/**
 * The core version `channel` gives: its dist-tag's version, which the `core` range `range` (undefined: any) must
 * admit. A channel at a version the range leaves out is a problem, never a fallback to another version: the file
 * then names the channel or the range it means.
 */
async function resolveCore(range: string | undefined, channel: RerailChannel, registry: ResolutionRegistry): Promise<ResolvedVersion> {
  const file = range === undefined ? "" : REPOSITORY_MANIFEST_FILE;
  try {
    const version = await channelVersion(registry, RERAIL_PACKAGE_NAME, channel);
    if (version === undefined) return { problem: { file, message: `npm has no ${RERAIL_PACKAGE_NAME} on the ${channel} channel` } };
    if (range !== undefined && !satisfiesCoreRange(version, range)) {
      return { problem: { file, message: `The ${channel} channel is at ${version}, which this file's core (${range}) doesn't admit. Change channel, or widen core.` } };
    }
    return { version };
  } catch (error) {
    return { problem: { file, message: fetchProblemReason(RERAIL_PACKAGE_NAME, error) } };
  }
}

/**
 * The exact Rerail `configuration` (a tree's, read with `anyCore`) runs: on the channel slot (`channelSlot`: the
 * file's, else `caller`, else `latest`), the core that channel is at, and each published pack the configuration lists
 * at the version it pins, or at its version on the channel. A configuration that cannot be read, a package npm cannot
 * give, a channel `core` leaves out, and a pack whose version needs another core are each a problem, never a throw,
 * and leave the versions they stop at null.
 */
export async function resolveConfiguration(configuration: TreeConfiguration, registry: ResolutionRegistry, caller?: RerailChannel): Promise<Resolution> {
  const channel = channelSlot(configuration.channel, caller);
  const range = configuration.core?.range;
  const declared = configuration.packs;
  const listed = new Map<string, { pack: PublishedPack; file: string }>();
  for (const pack of declared?.packs ?? []) {
    if (pack.kind === "published" && !listed.has(pack.packageName)) listed.set(pack.packageName, { pack, file: declared!.fileOf.get(pack) ?? declared!.file });
  }
  const unresolved = (pack: PublishedPack): ResolvedPack => ({ id: pack.id, packageName: pack.packageName, version: pack.version ?? null, pinned: pack.version !== undefined });
  const document = (core: string | null, packs: readonly ResolvedPack[], problems: readonly ConfigurationProblem[]): Resolution =>
    ({ schema: RESOLVE_SCHEMA, channel, core: { range: range ?? null, version: core }, packs, problems });
  if (configuration.problem !== undefined) {
    return document(null, [...listed.values()].map(({ pack }) => unresolved(pack)), [{ file: configuration.problem.file, message: configuration.problem.message }]);
  }
  const core = await resolveCore(range, channel, registry);
  if ("problem" in core) return document(null, [...listed.values()].map(({ pack }) => unresolved(pack)), [core.problem]);
  const resolved = await Promise.all([...listed.values()].map(async ({ pack, file }) => ({ pack, found: await resolvePackVersion(pack, channel, core.version, registry, file) })));
  return document(
    core.version,
    resolved.map(({ pack, found }) => ({ ...unresolved(pack), version: "version" in found ? found.version : null })),
    resolved.flatMap(({ found }) => "problem" in found ? [found.problem] : []),
  );
}
