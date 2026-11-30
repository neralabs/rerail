// The candidate set of a release: the versions `rerail update --channel next` installs (core at `next`, each published
// pack at its newest `next` that fits that core), and the set a user has today (everything at `latest`). The release
// journeys (journeys/) test one such set and record it; the release workflows read it to know what a pass names.
// Plain ESM with JSDoc types so a workflow calls it without tsx; journeys/support/candidate-set.ts types it for the
// journeys. It needs the repository's packages for semver, and the network only through the default `NpmView`.
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import semver from "semver";

const run = promisify(execFile);
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** Core's npm package name: the one the packs name as their peer. */
export const CORE_PACKAGE = "@neralabs/rerail";

/**
 * @typedef {{ "dist-tags": Record<string, string>, versions: Record<string, { peerDependencies?: Record<string, string> }> }} Packument
 * @typedef {(name: string) => Promise<Packument>} NpmView
 * @typedef {{ core: string, packs: Record<string, string>, leftOut: Record<string, string> }} CandidateSet
 */

/**
 * The npm packages of the packs the repository publishes: every `packs/<id>/package.json` that is not private
 * (`data-layer` and `rerail` are, and no registry takes them).
 * @param {string} [root] the repository root
 * @returns {string[]} package names, sorted
 */
export function publishedPackNames(root = ROOT) {
  const names = [];
  for (const entry of readdirSync(join(root, "packs"), { withFileTypes: true })) {
    if (!entry.isDirectory()) continue;
    let manifest;
    try {
      manifest = JSON.parse(readFileSync(join(root, "packs", entry.name, "package.json"), "utf8"));
    } catch (error) {
      if (error?.code === "ENOENT") continue;
      throw error;
    }
    if (manifest.private !== true) names.push(manifest.name);
  }
  return names.sort();
}

/**
 * What `npm view <name>` says, narrowed to what a candidate set needs: the dist-tags, and the peer dependencies of the
 * version each tag names. (`npm view <name> --json` lists versions as bare strings, with no manifests.)
 * @type {NpmView}
 */
export async function npmView(name) {
  const view = async (...fields) => {
    const { stdout } = await run("npm", ["view", ...fields, "--json"], { shell: process.platform === "win32", maxBuffer: 64 * 1024 * 1024 });
    return stdout.trim() === "" ? undefined : JSON.parse(stdout);
  };
  const tags = await view(name, "dist-tags");
  if (tags === undefined) throw new Error(`npm view ${name} printed no dist-tags`);
  const versions = {};
  for (const version of new Set(Object.values(tags))) {
    const peerDependencies = await view(`${name}@${version}`, "peerDependencies");
    versions[version] = peerDependencies === undefined ? {} : { peerDependencies };
  }
  return { "dist-tags": tags, versions };
}

/**
 * Why `core` is not a version a pack at `version` runs on, or undefined when it is: the pack's peer range on core.
 * @param {Packument} packument
 */
function rangeProblem(packument, version, core) {
  const range = packument.versions[version]?.peerDependencies?.[CORE_PACKAGE];
  if (range === undefined || semver.satisfies(core, range, { includePrerelease: true })) return undefined;
  return `${version} needs ${CORE_PACKAGE} ${range}, which leaves out ${core}`;
}

/**
 * @param {string} core
 * @param {(packument: Packument) => string | undefined} pick the version of a pack to take, or undefined for none
 * @param {NpmView} view
 * @param {string} root
 * @returns {Promise<CandidateSet>}
 */
async function resolvePacks(core, pick, view, root) {
  /** @type {CandidateSet} */
  const set = { core, packs: {}, leftOut: {} };
  for (const name of publishedPackNames(root)) {
    const packument = await view(name);
    const version = pick(packument);
    if (version === undefined) {
      set.leftOut[name] = "it has no published version to take";
      continue;
    }
    const problem = rangeProblem(packument, version, core);
    if (problem === undefined) set.packs[name] = version;
    else set.leftOut[name] = problem;
  }
  return set;
}

/**
 * The candidate set: `input.core` (a version, or "next" for core's `next`) and each published pack at its `next` when
 * that is newer than its `latest`, else at its `latest`. A pack whose peer range on core excludes `input.core` is left
 * out, with the reason in `leftOut`.
 * @param {{ core: string }} input
 * @param {NpmView} [view]
 * @param {string} [root]
 * @returns {Promise<CandidateSet>}
 */
export async function resolveCandidateSet(input, view = npmView, root = ROOT) {
  const core = input.core === "next" ? (await view(CORE_PACKAGE))["dist-tags"].next : input.core;
  if (core === undefined) throw new Error(`${CORE_PACKAGE} has no next dist-tag`);
  return resolvePacks(
    core,
    (packument) => {
      const { latest, next } = packument["dist-tags"];
      return next !== undefined && (latest === undefined || semver.gt(next, latest)) ? next : latest;
    },
    view,
    root,
  );
}

/**
 * The set a user has today: core's `latest` and each published pack's `latest`, with a pack whose peer range excludes
 * that core left out, as in `resolveCandidateSet`.
 * @param {NpmView} [view]
 * @param {string} [root]
 * @returns {Promise<CandidateSet>}
 */
export async function resolveLatestSet(view = npmView, root = ROOT) {
  const core = (await view(CORE_PACKAGE))["dist-tags"].latest;
  if (core === undefined) throw new Error(`${CORE_PACKAGE} has no latest dist-tag`);
  return resolvePacks(core, (packument) => packument["dist-tags"].latest, view, root);
}

/** The set's identity: sha256 (hex) of its core version and packs, keys sorted, so key order and `leftOut` do not change it. */
export function candidateSetHash(set) {
  const packs = Object.fromEntries(Object.entries(set.packs).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
  return createHash("sha256").update(JSON.stringify({ core: set.core, packs })).digest("hex");
}
