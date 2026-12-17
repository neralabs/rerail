#!/usr/bin/env node
// Plans automatic `canary` builds published from `main` (release-canary.yml).
//
//   plan --event <push|workflow_dispatch> [--before <sha>] [--after <sha>]
//     Decides whether the run should build and publish `<next>-canary.<N>` to npm under the `canary` dist-tag, where
//     `<next>` is core's next release version (`nextCoreVersion` in ../core.mjs) and `<N>` counts that version's
//     builds: 1 for its first, one past the highest npm has of it for the next (nextCanaryNumber). Writes
//     `publish=true|false`, `version=<version>`, and `reason=<reason>` to `$GITHUB_OUTPUT`, and appends a short summary
//     line to `$GITHUB_STEP_SUMMARY`.
//
//     Skips (`publish=false`, exit 0) when the `canary` build is of a later commit than `--after`, one that has it in its
//     history (a re-run of an older run: canaryAheadReason), and on `push` with a valid non-zero `--before` when
//     `package.json`'s version changed (Release PR merge: release.yml handles `v<version>` on `next`) or nothing core
//     ships changed (`coreChanges` in ../core-paths.mjs).
//     Refuses (`publish=false`, exit 1) when `publishRefusal` rejects the planned version (older than `latest`, or
//     older than `canary`). Does not inspect or block on `next`, so in-flight curated `vX.Y.Z` releases on `next` never
//     collide with automatic `canary` builds. On `workflow_dispatch`, the `before..after` diff check is skipped so
//     maintainers can trigger a publish on demand, while `publishRefusal` still applies and the build still takes the
//     next number. A re-run of a push whose build is the `canary` build is skipped as unchanged since its own commit
//     (resolveCanaryDiffBase); a re-run of one a later build has passed is skipped as behind it (canaryAheadReason).
import { execFileSync } from "node:child_process";
import { appendFileSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { CORE_NAME, nextCoreVersion } from "../core.mjs";
import { coreChanges } from "../core-paths.mjs";
import { CANARY_TAG, publishRefusal, readPublicDistTags, readPublishedManifestOrNone, readPublishedVersionsOrNone } from "../dist-tags.mjs";
import { ENGINE_PACKAGES } from "../engine/packages.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** What marks a version as a `canary` build of main: the first identifier of its prerelease. */
export const CANARY_BUILD = CANARY_TAG;

const POSITIVE_INT = /^[1-9]\d*$/u;
const ZERO_SHA = /^0+$/u;
const FULL_SHA = /^[0-9a-f]{40}$/u;
const PLAIN_VERSION = /^\d+\.\d+\.\d+$/u;

/**
 * What a core `canary` build publishes, each at the build's version: the six engine packages first, then the GPU kernels
 * packages and core (release-canary.yml's publish job). A run that fails partway can leave some of them on npm at a
 * version core never reached, so a build's number is read from all of these. The kernels packages are left out: a run
 * publishes them only once all six engine packages are on npm, so their versions never run ahead of the engines'.
 */
export const CANARY_BUILD_PACKAGES = Object.freeze([...ENGINE_PACKAGES.map(({ name }) => name), CORE_NAME]);

/**
 * The version of `canary` build `number` of a package whose next release is `next`: `<next>-canary.<N>`, strictly
 * older than `next` and newer with each number. Throws on a non-positive-integer `number` or a non-plain `next`.
 */
export function canaryVersion(next, number) {
  const text = typeof number === "number" ? (Number.isSafeInteger(number) && number > 0 ? String(number) : "") : String(number ?? "");
  if (!POSITIVE_INT.test(text)) throw new Error(`${number} is not a positive integer canary number`);
  if (!PLAIN_VERSION.test(next)) throw new Error(`next release version ${next} is not a plain X.Y.Z version`);
  return `${next}-${CANARY_BUILD}.${text}`;
}

/**
 * The version of core's `canary` build `number` from `main`: `<nextCoreVersion>-canary.<N>` (canaryVersion), strictly
 * newer than `current`. Matches `nextCoreVersion(current, changelog)`.
 */
export const canaryBuildVersion = (current, changelog, number) => canaryVersion(nextCoreVersion(current, changelog), number);

/** The highest `N` of a `<next>-canary.<N>` among `versions` (undefined entries ignored), 0 when there is none. */
export function highestCanaryNumber(next, versions) {
  const prefix = `${next}-${CANARY_BUILD}.`;
  let highest = 0;
  for (const version of versions) {
    if (typeof version !== "string" || !version.startsWith(prefix)) continue;
    const number = version.slice(prefix.length);
    if (POSITIVE_INT.test(number)) highest = Math.max(highest, Number(number));
  }
  return highest;
}

/**
 * The number of the next `canary` build of `<next>` for the packages `names` publish together: 1 for the version's
 * first build, else one past the highest `<next>-canary.<N>` npm has for any of them, in its version list or as its
 * `canary` dist-tag, which npm moves as soon as a publish lands. The list and a version's own page can trail a publish
 * by minutes, so the version that number gives is then read for each name too, and the number moves past one npm
 * already serves for any. `npm` reads npm: `readPublishedVersions(name)`, `readDistTags(name)` and
 * `readPublishedManifest(name, version)` (null when npm has none).
 */
export async function nextCanaryNumber(next, names, npm) {
  const read = async (name) => [...(await npm.readPublishedVersions(name)), (await npm.readDistTags(name))[CANARY_TAG]];
  let number = highestCanaryNumber(next, (await Promise.all(names.map(read))).flat()) + 1;
  const taken = async () => (await Promise.all(names.map((name) => npm.readPublishedManifest(name, canaryVersion(next, number))))).some((manifest) => manifest !== null);
  while (await taken()) number += 1;
  return number;
}

/**
 * Why a `push` to `main` needs no `canary` build based on its commit diff alone, or null when it should be considered:
 * skips a Release pull request merge (package.json's version moved) and any push that changes nothing core ships.
 */
export function pushSkipReason({ currentVersion, beforeVersion = null, changedPaths = null, readLock = () => "" }) {
  if (beforeVersion !== null && beforeVersion !== currentVersion) {
    return `package.json version changed (${beforeVersion} -> ${currentVersion}): Release pull request merge is handled by release.yml`;
  }
  if (changedPaths !== null) {
    const shipped = coreChanges(changedPaths, readLock);
    if (shipped.length === 0) return `nothing core ships changed (${changedPaths.length} file(s) changed)`;
  }
  return null;
}

/** The commit `ref` names in `root`, or null when it names none there. */
export function commitOf(root, ref) {
  try {
    return execFileSync("git", ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`], { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch {
    return null;
  }
}

/**
 * Why a run building `after` publishes nothing because the `canary` build is newer, or null: when `canaryCommit` (that
 * build's `gitHead`, core's or a pack's) is another commit that has `after` in its history. A re-run of an older run
 * would otherwise take the next number and move `canary` back to older code under a higher version.
 */
export function canaryAheadReason(root, canaryCommit, after = "HEAD") {
  if (typeof canaryCommit !== "string" || !FULL_SHA.test(canaryCommit)) return null;
  const commit = commitOf(root, after);
  if (commit === null || commit === canaryCommit || !isGitAncestor(root, commit, canaryCommit)) return null;
  return `the ${CANARY_TAG} build is of ${canaryCommit.slice(0, 12)}, a later commit than ${commit.slice(0, 12)}: a re-run of an older run publishes nothing`;
}

/**
 * Why a run publishes no build, or null when it builds one: `canaryAhead` (canaryAheadReason's) on any event, else on
 * a push pushSkipReason's.
 */
export function planSkipReason({ event, canaryAhead = null, ...push }) {
  if (canaryAhead !== null) return canaryAhead;
  return event === "push" ? pushSkipReason(push) : null;
}

/**
 * Decides whether a run of `release-canary.yml` should build and publish a `canary` build, numbered `canaryNumber`
 * (nextCanaryNumber; read only when the push is not skipped): `{ publish: true, refused: false, version, reason }`,
 * `{ publish: false, refused: false, reason }` (skip), or `{ publish: false, refused: true, version, reason }` (refusal).
 */
export function planCanaryBuild({
  event,
  currentVersion,
  beforeVersion = null,
  changelog = "",
  canaryNumber,
  distTags,
  changedPaths = null,
  readLock = () => "",
  canaryAhead = null,
}) {
  if (event !== "push" && event !== "workflow_dispatch") {
    throw new Error(`unsupported event ${event}: expected push or workflow_dispatch`);
  }
  const skip = planSkipReason({ event, canaryAhead, currentVersion, beforeVersion, changedPaths, readLock });
  if (skip !== null) return { publish: false, refused: false, reason: skip };
  const version = canaryBuildVersion(currentVersion, changelog, canaryNumber);
  const refusal = publishRefusal(version, CANARY_TAG, distTags);
  if (refusal !== null) return { publish: false, refused: true, version, reason: refusal };
  return { publish: true, refused: false, version, reason: `publishing ${version} to ${CANARY_TAG}` };
}

const USAGE = [
  "usage: node scripts/release/candidates/canary-build.mjs plan --event <push|workflow_dispatch> [--before <sha>] [--after <sha>]",
].join("\n");

class UsageError extends Error {}

function parsePlanArgs(argv) {
  let values;
  try {
    ({ values } = parseArgs({
      args: argv,
      options: {
        event: { type: "string" },
        before: { type: "string" },
        after: { type: "string" },
      },
    }));
  } catch (error) {
    throw new UsageError(error instanceof Error ? error.message : String(error));
  }
  if (values.event !== "push" && values.event !== "workflow_dispatch") {
    throw new UsageError("--event must be push or workflow_dispatch");
  }
  return {
    event: values.event,
    before: values.before ?? "",
    after: values.after ?? "HEAD",
  };
}

/** `file` at git revision `rev` in `root`, as text; throws when the revision has no such file. */
export function gitShow(root, rev, file) {
  return execFileSync("git", ["show", `${rev}:${file}`], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    stdio: ["ignore", "pipe", "ignore"],
  });
}

function isGitAncestor(root, ancestor, descendant) {
  try {
    execFileSync("git", ["merge-base", "--is-ancestor", ancestor, descendant], { cwd: root, stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

/**
 * Resolves the git diff base for a `push`: uses `canaryCommit` (from the published `canary` build's `gitHead`) when it
 * is a valid 40-hex commit SHA, an ancestor of `after`, and the version its `file` (`package.json`: core's; a pack's,
 * canary-packs.mjs) names equals `currentVersion` (never walking back across a Release PR version bump). Otherwise falls
 * back to `before` when non-empty and non-zero (core: the push's; a pack: its last release's tag), or null.
 */
export function resolveCanaryDiffBase(root, { canaryCommit = null, before = "", after = "HEAD", currentVersion, file = "package.json" }) {
  if (typeof canaryCommit === "string" && FULL_SHA.test(canaryCommit) && isGitAncestor(root, canaryCommit, after)) {
    try {
      const canaryVersion = JSON.parse(gitShow(root, canaryCommit, file)).version;
      if (canaryVersion === currentVersion) return canaryCommit;
    } catch {
      // Fall back to `before` if package.json at canaryCommit cannot be read.
    }
  }
  return before !== "" && !ZERO_SHA.test(before) ? before : null;
}

function readGitDiff(root, base, after) {
  const changedPaths = execFileSync("git", ["diff", "--name-only", "--no-renames", base, after], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  })
    .split("\n")
    .filter(Boolean);
  const lockCache = new Map();
  const readLock = (ref) => {
    const rev = ref === "release" ? base : after;
    if (!lockCache.has(rev)) lockCache.set(rev, gitShow(root, rev, "package-lock.json"));
    return lockCache.get(rev);
  };
  return { changedPaths, readLock };
}

function writeOutputs(env, decision) {
  if (env.GITHUB_OUTPUT) {
    const lines = [
      `publish=${decision.publish}`,
      `version=${decision.publish ? decision.version : ""}`,
      `reason=${String(decision.reason ?? "").replace(/[\r\n]+/gu, " ")}`,
    ];
    appendFileSync(env.GITHUB_OUTPUT, `${lines.join("\n")}\n`);
  }
  if (env.GITHUB_STEP_SUMMARY) {
    const line = decision.publish
      ? `Publishing \`${CORE_NAME}@${decision.version}\` under \`${CANARY_TAG}\`.`
      : decision.refused
        ? `Refused \`${CORE_NAME}@${decision.version}\`: ${decision.reason}`
        : `Skipping \`${CANARY_TAG}\` publish: ${decision.reason}`;
    appendFileSync(env.GITHUB_STEP_SUMMARY, `${line}\n`);
  }
}

async function planCommand(argv, io) {
  const { event, before, after } = parsePlanArgs(argv);
  const afterRef = after || "HEAD";
  const read = (file) => readFileSync(join(io.root, file), "utf8");
  const currentVersion = JSON.parse(read("package.json")).version;
  const changelog = read("CHANGELOG.md");

  let beforeVersion = null;
  if (event === "push" && before !== "" && !ZERO_SHA.test(before)) {
    beforeVersion = JSON.parse(gitShow(io.root, before, "package.json")).version;
    // Skip a Release PR version bump on the triggering push without contacting npm.
    if (beforeVersion !== currentVersion) {
      const skip = pushSkipReason({ currentVersion, beforeVersion });
      const decision = { publish: false, refused: false, reason: skip };
      writeOutputs(io.env, decision);
      io.print(`Skipping ${CANARY_TAG} publish: ${decision.reason}`);
      return 0;
    }
  }

  const readDistTags = io.readDistTags ?? readPublicDistTags;
  const readPublishedManifest = io.readPublishedManifest ?? io.readManifest ?? readPublishedManifestOrNone;
  const distTags = await readDistTags(CORE_NAME);

  let canaryCommit = null;
  const currentCanary = distTags[CANARY_TAG];
  if (typeof currentCanary === "string" && currentCanary !== "") {
    canaryCommit = (await readPublishedManifest(CORE_NAME, currentCanary))?.gitHead ?? null;
  }
  const canaryAhead = canaryAheadReason(io.root, canaryCommit, afterRef);

  let changedPaths = null;
  let readLock = () => "";
  if (event === "push" && canaryAhead === null) {
    const diffBase = resolveCanaryDiffBase(io.root, { canaryCommit, before, after: afterRef, currentVersion });
    if (diffBase !== null) {
      ({ changedPaths, readLock } = readGitDiff(io.root, diffBase, afterRef));
    }
  }

  const skip = planSkipReason({ event, canaryAhead, currentVersion, beforeVersion, changedPaths, readLock });
  const npm = { readPublishedVersions: io.readPublishedVersions ?? readPublishedVersionsOrNone, readDistTags, readPublishedManifest };
  const canaryNumber = skip === null ? await nextCanaryNumber(nextCoreVersion(currentVersion, changelog), CANARY_BUILD_PACKAGES, npm) : undefined;
  const decision = planCanaryBuild({ event, currentVersion, beforeVersion, changelog, canaryNumber, distTags, changedPaths, readLock, canaryAhead });
  writeOutputs(io.env, decision);
  if (decision.refused) {
    io.print(`::error::${decision.reason}`);
    return 1;
  }
  io.print(decision.publish ? `Publishing ${decision.version} to ${CANARY_TAG}` : `Skipping ${CANARY_TAG} publish: ${decision.reason}`);
  return 0;
}

const COMMANDS = { plan: planCommand };

/** Runs one command; `io` carries the repository root, environment, printer and npm readers. Returns the exit code. */
export async function main(
  argv,
  io = {
    root: ROOT,
    env: process.env,
    print: (line) => console.log(line),
    readDistTags: readPublicDistTags,
    readPublishedManifest: readPublishedManifestOrNone,
    readPublishedVersions: readPublishedVersionsOrNone,
  },
) {
  const [command, ...rest] = argv;
  try {
    const run = COMMANDS[command];
    if (run === undefined) throw new UsageError(command === undefined ? "a command is required" : `unknown command ${command}`);
    return await run(rest, io);
  } catch (error) {
    if (!(error instanceof UsageError)) throw error;
    io.print(`${error.message}\n${USAGE}`);
    return 2;
  }
}

function startedOnThisFile() {
  if (process.argv[1] === undefined) return false;
  try {
    return realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1]);
  } catch {
    return false;
  }
}

if (startedOnThisFile()) {
  process.exitCode = await main(process.argv.slice(2));
}
