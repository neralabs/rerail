// The candidate set of a release: the versions `rerail update --channel next` installs (core at `next`, each published
// pack at its newest `next` that fits that core), a canary's set (a core canary build, each pack at the version a
// consumer on `canary` installs), the packs' promotion's set (core at `latest`, each pack likewise),
// and the set a user has today (everything at `latest`). The release
// journeys (journeys/) test one such set and record it; the release workflows read it to know what a pass names. The
// journeys also start an upgrade from the set an older core runs (`resolveSetFittingCore`), which no pass names.
// Plain ESM with JSDoc types so a workflow calls it without tsx; journeys/support/candidate-set.ts types it for the
// journeys. It needs the repository's packages for semver, and the network only through the default `NpmView` and the
// default pack list, which reads main from the remote `origin`.
import { execFile } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { mkdtempSync, readdirSync, readFileSync, renameSync, rmdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { setTimeout as wait } from "node:timers/promises";
import semver from "semver";
export { readPublishedManifest } from "../dist-tags.mjs";

const run = promisify(execFile);
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** Core's npm package name: the one the packs name as their peer. */
export const CORE_PACKAGE = "@neralabs/rerail";

/**
 * @typedef {{ "dist-tags": Record<string, string>, versions: Record<string, { peerDependencies?: Record<string, string> }> }} Packument
 * @typedef {(name: string) => Promise<Packument | undefined>} NpmView what npm has of a package, undefined when it has none
 * @typedef {() => Promise<string[]>} PackNames the npm names of the published packs, sorted
 * @typedef {{ core: string, packs: Record<string, string>, leftOut: Record<string, string> }} CandidateSet
 */

/** Why a pack is left out of the set when npm has never published it: it merged to main before its first release. */
export const NOT_ON_NPM = "not on npm yet";

/**
 * The npm packages of the packs a checkout publishes: every `packs/<id>/package.json` in `root` that is not private
 * (`data-layer` and `rerail` are, and no registry takes them). The candidate set reads main's instead (`mainPackNames`).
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

/** Runs `git <args>` in `cwd` and answers its standard output; a failure rejects with git's message. */
const runGit = async (cwd, args) => (await run("git", args, { cwd, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 })).stdout;

/** A slow fetch may hold a shallow clone's metadata for this long before another worker gives up waiting. */
const FETCH_LOCK_WAIT_MS = 300_000;
const FETCH_ATTEMPTS = 3;

// Plain Node cannot import file-replace.ts's .js imports from source. These mirror its nameTaken/heldOnWindows.
const heldOnWindows = error => process.platform === "win32" && ["EPERM", "EACCES", "EBUSY"].includes(error?.code);
const nameTaken = error => ["EEXIST", "ENOTEMPTY"].includes(error?.code) || heldOnWindows(error);

/** Removes only this owner's marker; a new holder's nonempty folder is never removed. */
async function releaseFetchLock(folder, owner) {
  const deadline = Date.now() + FETCH_LOCK_WAIT_MS;
  for (;;) {
    try {
      rmSync(join(folder, owner), { force: true });
      break;
    } catch (error) {
      if (!heldOnWindows(error) || Date.now() >= deadline) throw error;
      await wait(25);
    }
  }
  try {
    rmdirSync(folder);
  } catch (error) {
    if (error?.code !== "ENOENT" && !nameTaken(error)) throw error;
  }
}

/**
 * The owner-folder protocol of takeFolderLock in src/engine/native/file-lock.ts.
 * A dead holder whose PID was reused looks live: the lock remains until someone verifies no fetch owns it and
 * removes <git-common-dir>/rerail-candidate-fetch.lock; waiting alone times out without removing it.
 */
function clearDeadFetchLock(folder) {
  let files;
  try {
    files = readdirSync(folder);
  } catch (error) {
    if (error?.code === "ENOENT" || heldOnWindows(error)) return;
    throw error;
  }
  if (files.length === 0) {
    try { rmdirSync(folder); } catch (error) {
      if (error?.code !== "ENOENT" && !nameTaken(error)) throw error;
    }
    return;
  }
  if (files.length !== 1 || !/^owner-[0-9a-f-]+$/u.test(files[0])) return;
  let text;
  try {
    text = readFileSync(join(folder, files[0]), "utf8").trim();
  } catch (error) {
    if (error?.code === "ENOENT" || heldOnWindows(error)) return;
    throw error;
  }
  const pid = Number(text);
  if (!/^[0-9]+$/u.test(text) || !Number.isSafeInteger(pid) || pid <= 0) return;
  try {
    process.kill(pid, 0);
    return;
  } catch (error) {
    if (error?.code !== "ESRCH") return;
  }
  // Try removing the dead holder's marker once; on Windows lock contention return and let the acquire loop's deadline wait.
  try {
    rmSync(join(folder, files[0]), { force: true });
  } catch (error) {
    if (heldOnWindows(error)) return;
    throw error;
  }
  try {
    rmdirSync(folder);
  } catch (error) {
    if (error?.code !== "ENOENT" && !nameTaken(error)) throw error;
  }
}

/** Fetches one commit holding the clone's lock: different refs share shallow metadata, even without FETCH_HEAD. */
async function fetchCommit(root, commit, git) {
  const common = resolve(root, (await git(root, ["rev-parse", "--git-common-dir"])).trim());
  const folder = join(common, "rerail-candidate-fetch.lock");
  // Publish the owner with the folder atomically: no waiter can mistake a live, not-yet-recorded owner for a crash.
  const staged = mkdtempSync(`${folder}.`);
  const owner = `owner-${randomUUID()}`;
  let held = false;
  let primaryError;
  let threw = false;
  try {
    writeFileSync(join(staged, owner), String(process.pid), { mode: 0o600, flag: "wx" });
    const deadline = Date.now() + FETCH_LOCK_WAIT_MS;
    while (!held) {
      try {
        renameSync(staged, folder);
        held = true;
      } catch (error) {
        if (!nameTaken(error)) throw error;
        clearDeadFetchLock(folder);
        if (Date.now() >= deadline) throw new Error(`Timed out waiting for the candidate fetch lock ${folder}`);
        await wait(25);
      }
    }
    // A worker ahead of us may have fetched the same object while this process waited.
    if (await git(root, ["cat-file", "-e", commit]).then(() => true, () => false)) return;
    // A shallow checkout (CI's) stays shallow; a full one is never made shallow.
    const depth = (await git(root, ["rev-parse", "--is-shallow-repository"])).trim() === "true" ? ["--depth=1"] : [];
    let failure;
    for (let attempt = 1; attempt <= FETCH_ATTEMPTS; attempt++) {
      try {
        await git(root, ["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", ...depth, "origin", commit]);
        return;
      } catch (error) {
        failure = error;
        if (attempt < FETCH_ATTEMPTS) await wait(1000 * attempt);
      }
    }
    throw new Error(`Fetching ${commit} failed after ${FETCH_ATTEMPTS} attempts: ${String(failure)}`, { cause: failure });
  } catch (error) {
    primaryError = error;
    threw = true;
    throw error;
  } finally {
    if (held) {
      try {
        await releaseFetchLock(folder, owner);
      } catch (releaseError) {
        if (threw) {
          if (primaryError instanceof Error && Object.isExtensible(primaryError)) {
            primaryError.releaseError = releaseError;
          } else {
            throw new AggregateError([primaryError, releaseError], "Candidate fetch and lock release both failed");
          }
        } else {
          throw releaseError;
        }
      }
    } else {
      try {
        rmSync(staged, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
      } catch (cleanupError) {
        if (threw) {
          if (primaryError instanceof Error && Object.isExtensible(primaryError)) {
            primaryError.cleanupError = cleanupError;
          }
        } else {
          throw cleanupError;
        }
      }
    }
  }
}

/**
 * The commit `ref` (`refs/heads/main`, `refs/tags/v0.2.1`) names on `origin` now, fetched into the repository's objects
 * when they lack it; a tag is followed to its commit.
 * @param {string} root the repository root
 * @param {string} ref a full ref name
 * @param {(cwd: string, args: string[]) => Promise<string>} [git]
 * @returns {Promise<string>} the commit's id
 */
export async function remoteCommit(root, ref, git = runGit) {
  const listed = new Map((await git(root, ["ls-remote", "origin", ref])).split("\n").map((line) => line.split("\t")).filter((parts) => parts.length === 2).map(([sha, name]) => [name.trim(), sha.trim()]));
  const named = listed.get(`${ref}^{}`) ?? listed.get(ref);
  if (named === undefined || !/^[0-9a-f]{40,64}$/u.test(named)) throw new Error(`git ls-remote origin ${ref} named no commit`);
  const present = await git(root, ["cat-file", "-e", named]).then(() => true, () => false);
  if (!present) await fetchCommit(root, named, git);
  return (await git(root, ["rev-parse", `${named}^{commit}`])).trim();
}

/** The manifest of the pack in `folder` at `commit`, or undefined when the folder holds none (it is not a pack). */
async function manifestAt(root, git, commit, folder) {
  try {
    return JSON.parse(await git(root, ["show", `${commit}:${folder}/package.json`]));
  } catch (error) {
    // git show names the missing path.
    if (/does not exist|exists on disk, but not in/u.test(error instanceof Error ? error.message : String(error))) return undefined;
    throw error;
  }
}

/**
 * The npm packages of the packs main publishes, as the remote `origin` holds main now: every `packs/<id>/package.json`
 * at main's head that is not private. Read from main, never the checkout that resolves the set, so a release tag's run,
 * a run on main and a promotion on main name the same set for the same npm, and a pass recorded on main counts for each.
 * @param {string} [root] the repository root: any checkout of the repository, with `origin` its GitHub remote
 * @param {(cwd: string, args: string[]) => Promise<string>} [git] runs git and answers its standard output
 * @returns {Promise<string[]>} package names, sorted
 */
export async function mainPackNames(root = ROOT, git = runGit) {
  const head = await remoteCommit(root, "refs/heads/main", git);
  const names = [];
  for (const folder of (await git(root, ["ls-tree", "-d", "--name-only", head, "packs/"])).split("\n").filter((line) => line !== "")) {
    const manifest = await manifestAt(root, git, head, folder);
    if (manifest !== undefined && manifest.private !== true) names.push(manifest.name);
  }
  return names.sort();
}

/** The pack list of main, read once per process: every set a process resolves names the same packs. */
let mainPacks;
const memoizedMainPackNames = () => (mainPacks ??= mainPackNames());

/** The `code` of the error `npm view --json` prints on its standard output when it fails (`E404` for no such package). */
export function npmErrorCode(stdout) {
  try {
    return JSON.parse(String(stdout ?? "")).error?.code;
  } catch {
    return undefined;
  }
}

/**
 * What `npm view <name>` says, narrowed to what a candidate set needs: the dist-tags, and the peer dependencies of the
 * version each tag names. (`npm view <name> --json` lists versions as bare strings, with no manifests.) Undefined when
 * npm has no such package (E404); any other failure throws.
 * @param {(file: string, args: string[], options: object) => Promise<{ stdout: string }>} exec execFile, promisified
 * @returns {NpmView}
 */
export function createNpmView(exec) {
  const view = async (...fields) => {
    const { stdout } = await exec("npm", ["view", ...fields, "--json"], { shell: process.platform === "win32", maxBuffer: 64 * 1024 * 1024 });
    return stdout.trim() === "" ? undefined : JSON.parse(stdout);
  };
  return async (name) => {
    let tags;
    try {
      tags = await view(name, "dist-tags");
    } catch (error) {
      if (npmErrorCode(error?.stdout) === "E404") return undefined;
      throw error;
    }
    if (tags === undefined) throw new Error(`npm view ${name} printed no dist-tags`);
    const versions = {};
    for (const version of new Set(Object.values(tags))) {
      const peerDependencies = await view(`${name}@${version}`, "peerDependencies");
      versions[version] = peerDependencies === undefined ? {} : { peerDependencies };
    }
    return { "dist-tags": tags, versions };
  };
}

/** @type {NpmView} */
export const npmView = createNpmView(run);

/**
 * What npm has of a package, with every stable version it published and no dist-tags: `createNpmView` reads only the
 * versions the dist-tags name. One `npm view <name>@x --json`: the range `x` is every stable version (npm reads `*` as
 * `latest` alone, and a range written with `>` or `^` would not survive the shell npm needs on Windows), and npm
 * prints one manifest for one version and a list for several. The whole manifests are read, not the two fields: asked
 * for `version peerDependencies`, npm prints bare version strings when no version has a peer range. Undefined when
 * npm has no such package, or no stable version of it (E404 both); any other failure throws.
 * @param {(file: string, args: string[], options: object) => Promise<{ stdout: string }>} exec execFile, promisified
 * @returns {NpmView}
 */
export function createNpmVersionsView(exec) {
  return async (name) => {
    let stdout;
    try {
      ({ stdout } = await exec("npm", ["view", `${name}@x`, "--json"], { shell: process.platform === "win32", maxBuffer: 64 * 1024 * 1024 }));
    } catch (error) {
      if (npmErrorCode(error?.stdout) === "E404") return undefined;
      throw error;
    }
    const versions = [JSON.parse(stdout)].flat().map(({ version, peerDependencies }) => [version, peerDependencies === undefined ? {} : { peerDependencies }]);
    return { "dist-tags": {}, versions: Object.fromEntries(versions) };
  };
}

/** @type {NpmView} */
export const npmVersionsView = createNpmVersionsView(run);

/** Core's packument; core is never left out, so npm not having it fails the resolution. */
async function corePackument(view) {
  const packument = await view(CORE_PACKAGE);
  if (packument === undefined) throw new Error(`npm has no ${CORE_PACKAGE}`);
  return packument;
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
 * @param {PackNames} packNames
 * @returns {Promise<CandidateSet>}
 */
async function resolvePacks(core, pick, view, packNames) {
  /** @type {CandidateSet} */
  const set = { core, packs: {}, leftOut: {} };
  for (const name of await packNames()) {
    const packument = await view(name);
    if (packument === undefined) {
      set.leftOut[name] = NOT_ON_NPM;
      continue;
    }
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

/** The channels a candidate set takes its packs from: `next`, the release's, and `canary`, the canary builds'. */
export const CANDIDATE_CHANNELS = Object.freeze(["next", "canary"]);

/**
 * The version of a pack a candidate set on `channel` takes. On `next`: its `next` when that is newer than its `latest`,
 * else its `latest`, as `rerail update --channel next` installs it. On `canary`: the first of its `canary`, `next` and
 * `latest` tags it has, the ladder Rerail itself resolves a following pack on `canary` with (decision 0807,
 * `CHANNEL_LADDER` in src/setup/configuration-resolution.ts), so the set is what a consumer on `canary` installs.
 * @param {string} channel
 * @returns {(packument: Packument) => string | undefined}
 */
function channelPick(channel) {
  if (channel === "canary") {
    return (packument) => {
      const tags = packument["dist-tags"];
      return ["canary", "next", "latest"].map((tag) => tags[tag]).find((version) => version !== undefined && semver.valid(version) !== null);
    };
  }
  return (packument) => {
    const { latest, next } = packument["dist-tags"];
    return next !== undefined && (latest === undefined || semver.gt(next, latest)) ? next : latest;
  };
}

/**
 * The candidate set: `input.core` (a version, or a dist-tag: "next" for core's release, "latest" for the packs'
 * promotion, which meets the core on `latest`, "canary" for the newest canary build) and each published pack at its
 * version on `input.channel` (`next` when
 * not given; `channelPick`). A pack whose peer range on core excludes `input.core` is left out, with the reason in
 * `leftOut`, as is one npm has not published yet. The packs are main's (`mainPackNames`).
 * @param {{ core: string, channel?: string }} input
 * @param {NpmView} [view]
 * @param {PackNames} [packNames]
 * @returns {Promise<CandidateSet>}
 */
export async function resolveCandidateSet(input, view = npmView, packNames = memoizedMainPackNames) {
  const channel = input.channel ?? "next";
  if (!CANDIDATE_CHANNELS.includes(channel)) throw new Error(`A candidate set takes its packs from ${CANDIDATE_CHANNELS.join(" or ")}, not ${channel}`);
  const tag = ["next", "latest", "canary"].includes(input.core) ? input.core : undefined;
  const core = tag === undefined ? input.core : (await corePackument(view))["dist-tags"][tag];
  if (core === undefined) throw new Error(`${CORE_PACKAGE} has no ${tag} dist-tag`);
  return resolvePacks(core, channelPick(channel), view, packNames);
}

/**
 * The set a user has today: core's `latest` and each published pack's `latest`, with a pack whose peer range excludes
 * that core left out, as in `resolveCandidateSet`.
 * @param {NpmView} [view]
 * @param {PackNames} [packNames]
 * @returns {Promise<CandidateSet>}
 */
export async function resolveLatestSet(view = npmView, packNames = memoizedMainPackNames) {
  const core = (await corePackument(view))["dist-tags"].latest;
  if (core === undefined) throw new Error(`${CORE_PACKAGE} has no latest dist-tag`);
  return resolvePacks(core, (packument) => packument["dist-tags"].latest, view, packNames);
}

/**
 * The set an older core release runs: `core`, and each published pack at its newest stable version whose peer range
 * admits that core, which is the newest that release can load. Today's `latest` of a pack may need a newer core, so
 * `resolveCandidateSet` would leave it out; a person still on `core` has an older version of it. A pack none of whose
 * stable versions admits `core` is left out, with its newest version's range as the reason.
 * @param {string} core a published core version
 * @param {NpmView} [view] what npm has of a package, with every stable version (`createNpmVersionsView`)
 * @param {PackNames} [packNames]
 * @returns {Promise<CandidateSet>}
 */
export async function resolveSetFittingCore(core, view = npmVersionsView, packNames = memoizedMainPackNames) {
  return resolvePacks(
    core,
    (packument) => {
      const newestFirst = semver.rsort(Object.keys(packument.versions));
      return newestFirst.find((version) => rangeProblem(packument, version, core) === undefined) ?? newestFirst[0];
    },
    view,
    packNames,
  );
}

/**
 * The older stable core releases to test upgrades from: the newest `count` published stable releases strictly older
 * than `latest` and at or above `floor`, followed by `floor` itself when published, older than `latest`, and not
 * already in that window. Moves forward automatically as new releases ship while keeping `floor` covered.
 * @param {{ latest: string, count: number, floor: string }} input
 * @param {NpmView} [view]
 * @returns {Promise<string[]>}
 */
export async function resolveRollingUpgradeCores({ latest, count, floor }, view = npmVersionsView) {
  const packument = await corePackument(view);
  const eligible = semver.rsort(
    Object.keys(packument.versions).filter(
      (version) => semver.valid(version) !== null && semver.prerelease(version) === null && semver.gte(version, floor) && semver.lt(version, latest),
    ),
  );
  const window = eligible.slice(0, Math.max(0, count));
  if (eligible.includes(floor) && !window.includes(floor)) window.push(floor);
  return window;
}

/** The set's identity: sha256 (hex) of its core version and packs, keys sorted, so key order and `leftOut` do not change it. */
export function candidateSetHash(set) {
  const packs = Object.fromEntries(Object.entries(set.packs).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
  return createHash("sha256").update(JSON.stringify({ core: set.core, packs })).digest("hex");
}
