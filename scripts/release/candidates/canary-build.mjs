#!/usr/bin/env node
// Plans automatic `canary` builds published from `main` (release-canary.yml), nightly and on demand.
//
//   plan --event <schedule|workflow_dispatch> [--after <sha>] --run-number <N>
//     Decides whether the run should build and publish `<next>-canary.<N>` to npm under the `canary` dist-tag, where
//     `<next>` is core's next release version (`nextCoreVersion` in ../core.mjs) and `<N>` is the workflow's strictly
//     increasing `github.run_number`. Writes `publish=true|false`, `version=<version>`, and `reason=<reason>` to
//     `$GITHUB_OUTPUT`, and appends a short summary line to `$GITHUB_STEP_SUMMARY`.
//
//     Skips (`publish=false`, exit 0) when:
//       - on `schedule`, nothing core ships (`coreChanges` in ../core-paths.mjs) changed since the newest published
//         build: the commit the `canary` build names (`gitHead`) when that commit is an ancestor at core's current
//         version, else the commit of the release tag `v<version>` (resolveCanaryDiffBase), so a night after a
//         Release pull request merge with nothing else core ships publishes nothing. With neither commit to diff
//         from, the run publishes;
//       - the planned version is already published on npm (`readPublishedManifestOrNone`).
//     Refuses (`publish=false`, exit 1) when `publishRefusal` rejects the planned version (older than `latest`, or
//     older than `canary`). Does not inspect or block on `next`, so in-flight curated `vX.Y.Z` releases on `next` never
//     collide with automatic `canary` builds. On `workflow_dispatch`, the diff check is skipped so maintainers can
//     trigger a publish on demand, while `publishRefusal` and already-published checks still apply.
import { execFileSync } from "node:child_process";
import { appendFileSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { CORE_NAME, nextCoreVersion } from "../core.mjs";
import { coreChanges } from "../core-paths.mjs";
import { CANARY_TAG, publishRefusal, readPublicDistTags, readPublishedManifestOrNone } from "../dist-tags.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** What marks a version as a `canary` build of main: the first identifier of its prerelease. */
export const CANARY_BUILD = CANARY_TAG;

const POSITIVE_INT = /^[1-9]\d*$/u;
const FULL_SHA = /^[0-9a-f]{40}$/u;
const PLAIN_VERSION = /^\d+\.\d+\.\d+$/u;

/**
 * The version of a `canary` build of a package whose next release is `next`, for workflow run `runNumber`:
 * `<next>-canary.<N>`, strictly older than `next` and newer with each run. Throws on a non-positive-integer `runNumber`
 * or a non-plain `next`.
 */
export function canaryVersion(next, runNumber) {
  const number = typeof runNumber === "number" ? (Number.isSafeInteger(runNumber) && runNumber > 0 ? String(runNumber) : "") : String(runNumber ?? "");
  if (!POSITIVE_INT.test(number)) throw new Error(`${runNumber} is not a positive integer run number`);
  if (!PLAIN_VERSION.test(next)) throw new Error(`next release version ${next} is not a plain X.Y.Z version`);
  return `${next}-${CANARY_BUILD}.${number}`;
}

/**
 * The version of core's `canary` build from `main` for workflow run `runNumber`: `<nextCoreVersion>-canary.<N>`
 * (canaryVersion), strictly newer than `current`. Matches `nextCoreVersion(current, changelog)`.
 */
export const canaryBuildVersion = (current, changelog, runNumber) => canaryVersion(nextCoreVersion(current, changelog), runNumber);

/**
 * Why a scheduled run needs no `canary` build, or null when it should be considered: nothing core ships changed in
 * `changedPaths` (null when there is no commit to diff from).
 */
export function scheduleSkipReason({ changedPaths = null, readLock = () => "" }) {
  if (changedPaths === null) return null;
  const shipped = coreChanges(changedPaths, readLock);
  return shipped.length === 0 ? `nothing core ships changed since the last ${CANARY_TAG} build (${changedPaths.length} file(s) changed)` : null;
}

/**
 * Decides whether a run of `release-canary.yml` should build and publish a `canary` build:
 * `{ publish: true, refused: false, version, reason }`, `{ publish: false, refused: false, version?, reason }` (skip),
 * or `{ publish: false, refused: true, version, reason }` (refusal).
 */
export function planCanaryBuild({
  event,
  currentVersion,
  changelog = "",
  runNumber,
  distTags,
  changedPaths = null,
  readLock = () => "",
  alreadyPublished = false,
}) {
  if (event !== "schedule" && event !== "workflow_dispatch") {
    throw new Error(`unsupported event ${event}: expected schedule or workflow_dispatch`);
  }
  if (event === "schedule") {
    const skip = scheduleSkipReason({ changedPaths, readLock });
    if (skip !== null) return { publish: false, refused: false, reason: skip };
  }
  const version = canaryBuildVersion(currentVersion, changelog, runNumber);
  const refusal = publishRefusal(version, CANARY_TAG, distTags);
  if (refusal !== null) return { publish: false, refused: true, version, reason: refusal };
  if (alreadyPublished) {
    return { publish: false, refused: false, version, reason: `${CORE_NAME}@${version} is already published on npm` };
  }
  return { publish: true, refused: false, version, reason: `publishing ${version} to ${CANARY_TAG}` };
}

const USAGE = [
  "usage: node scripts/release/candidates/canary-build.mjs plan --event <schedule|workflow_dispatch> [--after <sha>] --run-number <N>",
].join("\n");

class UsageError extends Error {}

function parsePlanArgs(argv) {
  let values;
  try {
    ({ values } = parseArgs({
      args: argv,
      options: {
        event: { type: "string" },
        after: { type: "string" },
        "run-number": { type: "string" },
      },
    }));
  } catch (error) {
    throw new UsageError(error instanceof Error ? error.message : String(error));
  }
  if (values.event !== "schedule" && values.event !== "workflow_dispatch") {
    throw new UsageError("--event must be schedule or workflow_dispatch");
  }
  const runNumber = values["run-number"];
  if (runNumber === undefined || !POSITIVE_INT.test(runNumber)) {
    throw new UsageError("--run-number must be a positive integer");
  }
  return {
    event: values.event,
    after: values.after ?? "HEAD",
    runNumber,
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

/** The commit `ref` names in `root`, or undefined where it names none. */
export function commitOf(root, ref) {
  try {
    return execFileSync("git", ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`], { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch {
    return undefined;
  }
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
 * Resolves the git diff base of a scheduled run: `canaryCommit` (from the published `canary` build's `gitHead`) when
 * it is a valid 40-hex commit SHA, an ancestor of `after`, and the version its `file` (`package.json`: core's; a pack's,
 * canary-packs.mjs) names equals `currentVersion` (never walking back across a Release PR version bump). Otherwise
 * `released`, the commit of the current version's release tag (core: `v<version>`; a pack: `<name>@<version>`), or null.
 */
export function resolveCanaryDiffBase(root, { canaryCommit = null, released = null, after = "HEAD", currentVersion, file = "package.json" }) {
  if (typeof canaryCommit === "string" && FULL_SHA.test(canaryCommit) && isGitAncestor(root, canaryCommit, after)) {
    try {
      const canaryVersion = JSON.parse(gitShow(root, canaryCommit, file)).version;
      if (canaryVersion === currentVersion) return canaryCommit;
    } catch {
      // Fall back to the release tag if `file` at canaryCommit cannot be read.
    }
  }
  return released;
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
  const { event, after, runNumber } = parsePlanArgs(argv);
  const afterRef = after || "HEAD";
  const read = (file) => readFileSync(join(io.root, file), "utf8");
  const currentVersion = JSON.parse(read("package.json")).version;
  const changelog = read("CHANGELOG.md");

  const readDistTags = io.readDistTags ?? readPublicDistTags;
  const readPublishedManifest = io.readPublishedManifest ?? io.readManifest ?? readPublishedManifestOrNone;
  const distTags = await readDistTags(CORE_NAME);

  let changedPaths = null;
  let readLock = () => "";
  if (event === "schedule") {
    let canaryCommit = null;
    const currentCanary = distTags[CANARY_TAG];
    if (typeof currentCanary === "string" && currentCanary !== "") {
      const canaryManifest = await readPublishedManifest(CORE_NAME, currentCanary);
      canaryCommit = canaryManifest?.gitHead ?? null;
    }
    const released = commitOf(io.root, `refs/tags/v${currentVersion}`) ?? null;
    const diffBase = resolveCanaryDiffBase(io.root, { canaryCommit, released, after: afterRef, currentVersion });
    if (diffBase !== null) {
      ({ changedPaths, readLock } = readGitDiff(io.root, diffBase, afterRef));
    }
    io.print(diffBase === null ? "No commit to diff from: planning a build" : `${changedPaths.length} file(s) changed since ${diffBase.slice(0, 12)}`);
  }

  let decision = planCanaryBuild({ event, currentVersion, changelog, runNumber, distTags, changedPaths, readLock });
  if (decision.publish) {
    const manifest = await readPublishedManifest(CORE_NAME, decision.version);
    if (manifest !== null) {
      decision = planCanaryBuild({
        event,
        currentVersion,
        changelog,
        runNumber,
        distTags,
        changedPaths,
        readLock,
        alreadyPublished: true,
      });
    }
  }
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
