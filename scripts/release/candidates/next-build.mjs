#!/usr/bin/env node
// Plans automatic `next` release candidates published from `main` (release-next.yml).
//
//   plan --event <push|workflow_dispatch> [--before <sha>] [--after <sha>] --run-number <N>
//     Decides whether the run should build and publish `<next>-next.<N>` to npm under the `next` dist-tag, where
//     `<next>` is core's next release version (`nextCoreVersion` in ../core.mjs) and `<N>` is the workflow's strictly
//     increasing `github.run_number`. Writes `publish=true|false` (and `version=<version>` when publishing) to
//     `$GITHUB_OUTPUT`, and appends a short summary line to `$GITHUB_STEP_SUMMARY`.
//
//     Skips (`publish=false`, exit 0) when:
//       - on `push` with a valid non-zero `--before`, `package.json`'s version changed (Release PR merge: release.yml
//         handles `v<version>`) or nothing core ships changed (`coreChanges` in ../core-paths.mjs);
//       - `package.json`'s current version has not reached npm's `next` dist-tag yet (`nextInFlightRefusal`: a plain
//         release `v<current>` is still in flight, and publishing `<next>-next.<N>` first would move `next` past it).
//     Refuses (`publish=false`, exit 1) when `publishRefusal` rejects the planned version (for example, `next` already
//     holds a newer preview). On `workflow_dispatch`, the `before..after` diff check is skipped so maintainers can
//     trigger a publish on demand, while the in-flight and `publishRefusal` guards still apply.
import { execFileSync } from "node:child_process";
import { appendFileSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import semver from "semver";
import { CORE_NAME, nextCoreVersion } from "../core.mjs";
import { coreChanges } from "../core-paths.mjs";
import { NEXT_TAG, nextInFlightRefusal, publishRefusal, readPublicDistTags } from "../dist-tags.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** What marks a version as a `next` build of main: the first identifier of its prerelease. */
export const NEXT_BUILD = NEXT_TAG;

const POSITIVE_INT = /^[1-9]\d*$/u;
const ZERO_SHA = /^0+$/u;
const PLAIN_VERSION = /^\d+\.\d+\.\d+$/u;
const NEXT_BUILD_VERSION = /^\d+\.\d+\.\d+-next\.[1-9]\d*$/u;

/**
 * The version of a `next` candidate built from `main` for workflow run `runNumber`: `<nextCoreVersion>-next.<N>`,
 * strictly newer than `current` and strictly older than `<nextCoreVersion>`, so merging the Release pull request for
 * `<nextCoreVersion>` moves `next` forward cleanly. Throws on a non-positive-integer `runNumber` or a non-plain next
 * release version.
 */
export function nextBuildVersion(current, changelog, runNumber) {
  const number = typeof runNumber === "number" ? (Number.isSafeInteger(runNumber) && runNumber > 0 ? String(runNumber) : "") : String(runNumber ?? "");
  if (!POSITIVE_INT.test(number)) throw new Error(`${runNumber} is not a positive integer run number`);
  const next = nextCoreVersion(current, changelog);
  if (!PLAIN_VERSION.test(next)) throw new Error(`next release version ${next} is not a plain X.Y.Z version`);
  return `${next}-${NEXT_BUILD}.${number}`;
}

/** Whether `version` is a `next` build version (`<X.Y.Z>-next.<N>` with positive integer `N`). */
export function isNextBuildVersion(version) {
  return typeof version === "string" && NEXT_BUILD_VERSION.test(version) && semver.valid(version) === version;
}

/**
 * Why a `push` to `main` needs no `next` build based on its commit diff alone, or null when it should be considered:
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

/**
 * Decides whether a run of `release-next.yml` should build and publish a `next` candidate:
 * `{ publish: true, version, reason }`, `{ publish: false, refused: false, reason }` (skip), or
 * `{ publish: false, refused: true, version, reason }` (refusal).
 */
export function planNextBuild({
  event,
  currentVersion,
  beforeVersion = null,
  changelog,
  runNumber,
  distTags,
  changedPaths = null,
  readLock = () => "",
}) {
  if (event !== "push" && event !== "workflow_dispatch") {
    throw new Error(`unsupported event ${event}: expected push or workflow_dispatch`);
  }
  if (event === "push") {
    const skip = pushSkipReason({ currentVersion, beforeVersion, changedPaths, readLock });
    if (skip !== null) return { publish: false, refused: false, reason: skip };
  }
  const inFlight = nextInFlightRefusal(currentVersion, distTags);
  if (inFlight !== null) return { publish: false, refused: false, reason: inFlight };
  const version = nextBuildVersion(currentVersion, changelog, runNumber);
  const refusal = publishRefusal(version, NEXT_TAG, distTags);
  if (refusal !== null) return { publish: false, refused: true, version, reason: refusal };
  return { publish: true, refused: false, version, reason: `publishing ${version} to ${NEXT_TAG}` };
}

const USAGE = [
  "usage: node scripts/release/candidates/next-build.mjs plan --event <push|workflow_dispatch> [--before <sha>] [--after <sha>] --run-number <N>",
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
        "run-number": { type: "string" },
      },
    }));
  } catch (error) {
    throw new UsageError(error instanceof Error ? error.message : String(error));
  }
  if (values.event !== "push" && values.event !== "workflow_dispatch") {
    throw new UsageError("--event must be push or workflow_dispatch");
  }
  const runNumber = values["run-number"];
  if (runNumber === undefined || !POSITIVE_INT.test(runNumber)) {
    throw new UsageError("--run-number must be a positive integer");
  }
  return {
    event: values.event,
    before: values.before ?? "",
    after: values.after ?? "HEAD",
    runNumber,
  };
}

function readGitDiff(root, before, after) {
  const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  const beforeVersion = JSON.parse(git("show", `${before}:package.json`)).version;
  const changedPaths = git("diff", "--name-only", "--no-renames", before, after).split("\n").filter(Boolean);
  const lockCache = new Map();
  const readLock = (ref) => {
    const rev = ref === "release" ? before : after;
    if (!lockCache.has(rev)) lockCache.set(rev, git("show", `${rev}:package-lock.json`));
    return lockCache.get(rev);
  };
  return { beforeVersion, changedPaths, readLock };
}

function writeOutputs(env, decision) {
  if (env.GITHUB_OUTPUT) {
    const lines = [`publish=${decision.publish}`];
    if (decision.publish) lines.push(`version=${decision.version}`);
    appendFileSync(env.GITHUB_OUTPUT, `${lines.join("\n")}\n`);
  }
  if (env.GITHUB_STEP_SUMMARY) {
    const line = decision.publish
      ? `Publishing \`${CORE_NAME}@${decision.version}\` under \`${NEXT_TAG}\`.`
      : decision.refused
        ? `Refused \`${CORE_NAME}@${decision.version}\`: ${decision.reason}`
        : `Skipping \`${NEXT_TAG}\` publish: ${decision.reason}`;
    appendFileSync(env.GITHUB_STEP_SUMMARY, `${line}\n`);
  }
}

async function planCommand(argv, io) {
  const { event, before, after, runNumber } = parsePlanArgs(argv);
  const read = (file) => readFileSync(join(io.root, file), "utf8");
  const currentVersion = JSON.parse(read("package.json")).version;
  const changelog = read("CHANGELOG.md");

  let beforeVersion = null;
  let changedPaths = null;
  let readLock = () => "";
  if (event === "push" && before !== "" && !ZERO_SHA.test(before)) {
    ({ beforeVersion, changedPaths, readLock } = readGitDiff(io.root, before, after || "HEAD"));
    // Skip local-only no-ops without contacting npm.
    const skip = pushSkipReason({ currentVersion, beforeVersion, changedPaths, readLock });
    if (skip !== null) {
      const decision = { publish: false, refused: false, reason: skip };
      writeOutputs(io.env, decision);
      io.print(`Skipping next publish: ${decision.reason}`);
      return 0;
    }
  }

  const distTags = await io.readDistTags(CORE_NAME);
  const decision = planNextBuild({ event, currentVersion, beforeVersion, changelog, runNumber, distTags, changedPaths, readLock });
  writeOutputs(io.env, decision);
  if (decision.refused) {
    io.print(`::error::${decision.reason}`);
    return 1;
  }
  io.print(decision.publish ? `Publishing ${decision.version} to ${NEXT_TAG}` : `Skipping next publish: ${decision.reason}`);
  return 0;
}

const COMMANDS = { plan: planCommand };

/** Runs one command; `io` carries the repository root, environment, printer and npm reader. Returns the exit code. */
export async function main(
  argv,
  io = { root: ROOT, env: process.env, print: (line) => console.log(line), readDistTags: readPublicDistTags },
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
