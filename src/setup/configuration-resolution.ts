/**
 * The exact Rerail a repository runs (Decision 0807): its `.rerail/rerail.json`'s `core` range and `channel`, and the
 * packs it lists, resolved against the registry to one core version and one version of each published pack.
 * `rerail config resolve` prints it, `rerail config install` installs it, and a scan and set-up take the version of a
 * pack that follows the channel from here, for the core that runs: one function, so no two of them disagree.
 */
import semver from "semver";
import type { PublishedPack } from "../engine/catalog/packs-file/packs-file.js";
import { RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { satisfiesCoreRange } from "../engine/catalog/rule-catalog.js";
import { DEFAULT_RERAIL_CHANNEL, REPOSITORY_MANIFEST_FILE, type RerailChannel } from "../engine/catalog/repository-rules/repository-manifest.js";
import type { ConfigurationProblem, TreeConfiguration } from "../engine/catalog/repository-rules/tree-configuration.js";
import { fetchProblemReason, fitsCore, type PackListing, type ResolutionRegistry } from "./rule-pack-store.js";

/** The schema id of `rerail config resolve --json`'s document. */
export const RESOLVE_SCHEMA = "rerail.resolve/1";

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
  /** The channel resolved on: the file's, else the caller's default, else `latest`. */
  readonly channel: RerailChannel;
  /** The file's `core` range (null without a manifest, which admits any core) and the core version it resolved to. */
  readonly core: { readonly range: string | null; readonly version: string | null };
  /** Each published pack the configuration lists, once, in its order. Packs in the repository need no install. */
  readonly packs: readonly ResolvedPack[];
  readonly problems: readonly ConfigurationProblem[];
}

/** One package's version resolved, or the problem that left it unresolved. */
export type ResolvedVersion = { readonly version: string } | { readonly problem: ConfigurationProblem };

/** Whether `channel` carries `version`: `canary` carries prereleases, `next` and `latest` releases only. */
const channelAdmits = (channel: RerailChannel, version: string): boolean => channel === "canary" || semver.prerelease(version) === null;

/**
 * The version of `listing` that `channel` gives among those `fits` takes: its dist-tag's when that fits, else the
 * newest the channel admits that does, else undefined. `fits` sees each candidate newest first, the tagged one first.
 */
async function channelVersion(listing: PackListing, channel: RerailChannel, fits: (versions: readonly string[]) => Promise<string | undefined>): Promise<string | undefined> {
  const tagged = listing.distTags.get(channel);
  const valid = tagged !== undefined && semver.valid(tagged) !== null ? tagged : undefined;
  if (valid !== undefined) {
    const found = await fits([valid]);
    if (found !== undefined) return found;
  }
  const others = listing.versions.filter(version => version !== valid && semver.valid(version) !== null && channelAdmits(channel, version)).sort(semver.rcompare);
  return others.length === 0 ? undefined : await fits(others);
}

/**
 * The version of the published pack `pack` that runs on core `core` on `channel`: the version the file pins, when its
 * core range admits `core`; for a pack that follows the channel, the pack's version under the channel's dist-tag when
 * its core range admits `core`, else the newest the channel admits whose range does. A problem, naming `file`, says
 * why there is none.
 */
export async function resolvePackVersion(
  pack: PublishedPack, channel: RerailChannel, core: string, registry: ResolutionRegistry, file: string,
): Promise<ResolvedVersion> {
  const problem = (message: string) => ({ problem: { file, message } });
  try {
    if (pack.version !== undefined) {
      const viewed = (await registry.viewed(pack.packageName, [pack.version])).get(pack.version);
      if (viewed === undefined) return problem(`${file} pins ${pack.packageName}@${pack.version}, which npm does not have`);
      if (!fitsCore(viewed, core, pack.packageName)) {
        return problem(`${file} pins ${pack.packageName}@${pack.version}, which needs Rerail ${viewed.coreRange}, not ${core}: pin a version for ${core}, or leave "version" out for the channel's`);
      }
      return { version: pack.version };
    }
    const fits = async (versions: readonly string[]): Promise<string | undefined> => {
      const viewed = await registry.viewed(pack.packageName, versions);
      return versions.find(version => viewed.has(version) && fitsCore(viewed.get(version)!, core, pack.packageName));
    };
    const version = await channelVersion(await registry.listing(pack.packageName), channel, fits);
    if (version === undefined) return problem(`${file} lists ${pack.packageName}, and npm has no version of it on the ${channel} channel for Rerail ${core}`);
    return { version };
  } catch (error) {
    return problem(fetchProblemReason(pack.packageName, error));
  }
}

/**
 * The core version `channel` gives for the `core` range `range` (undefined: any): the channel's dist-tag version when
 * `range` admits it, else the newest version the channel admits that `range` does. A problem says why there is none.
 */
async function resolveCore(range: string | undefined, channel: RerailChannel, registry: ResolutionRegistry): Promise<ResolvedVersion> {
  const file = range === undefined ? "" : REPOSITORY_MANIFEST_FILE;
  try {
    const inRange = async (versions: readonly string[]) => versions.find(version => range === undefined || satisfiesCoreRange(version, range));
    const version = await channelVersion(await registry.listing(RERAIL_PACKAGE_NAME), channel, inRange);
    if (version !== undefined) return { version };
    const admitted = range === undefined ? "" : ` that ${file}'s core ${range} admits`;
    return { problem: { file, message: `npm has no version of ${RERAIL_PACKAGE_NAME} on the ${channel} channel${admitted}` } };
  } catch (error) {
    return { problem: { file, message: fetchProblemReason(RERAIL_PACKAGE_NAME, error) } };
  }
}

/**
 * The exact Rerail `configuration` (a tree's, read with `anyCore`) runs: the channel its file names, else
 * `defaultChannel` (a deployment's), else `latest`; the core that channel gives for its `core` range; and each
 * published pack it lists at the version it pins, or the version the channel gives for that core. A configuration that
 * cannot be read, a package npm cannot give, and a version nothing fits are each a problem, never a throw, and leave the
 * versions they stop at null.
 */
export async function resolveConfiguration(configuration: TreeConfiguration, registry: ResolutionRegistry, defaultChannel?: RerailChannel): Promise<Resolution> {
  const channel = configuration.channel ?? defaultChannel ?? DEFAULT_RERAIL_CHANNEL;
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
