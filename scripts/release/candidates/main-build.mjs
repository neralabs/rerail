#!/usr/bin/env node
// The version of a build of main that the release journeys test nightly (journeys-nightly.yml), so that a journey main
// has broken is found before a release candidate is cut. Nothing publishes such a build: package.yml packs it at this
// version, and the journeys install it from a registry of their own (journeys/support/registry/local-build.ts).
//
//   version --commit <sha>
//     Prints `<next>-main.g<sha, 7 characters>`, and in a workflow sets the step output `version`. `<next>` is the
//     version core's next release takes (nextCoreVersion in ../core.mjs: a patch bump of package.json's, or the version
//     CHANGELOG.md's unreleased heading names). So the build is:
//       - a version npm does not hold, whatever main's package.json says (it names the last release until the Release
//         pull request raises it);
//       - newer than every release, so `rerail update` moves to it from today's `latest` (a `<next>-next.N` preview
//         of the same release sorts after it, which no journey depends on: a sandbox's registry names the build as
//         its `next`);
//       - a prerelease of the release that will first hold what main holds, which is the release the journeys' feature
//         gates name (journeys/support/candidate-features.ts counts a prerelease as its release), and which a pack's
//         core range written for that release (`>=<next>-0`) admits.
//     The `g` keeps the identifier from being read as a number: semver refuses a numeric one with a leading zero.
//   stamp --version <version>
//     Writes <version> as core's version into package.json and package-lock.json's root entries, as the Release pull
//     request writes a release's (setPackageVersion and setLockVersion in ../core.mjs). Run in the job that packs the
//     build, never committed.
//
//   node scripts/release/candidates/main-build.mjs version --commit "$GITHUB_SHA"
import { appendFileSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import semver from "semver";
import { nextCoreVersion, setLockVersion, setPackageVersion } from "../core.mjs";
import { isCanaryBuildVersion } from "./canary-build.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** What marks a version as a build of main: the first identifier of its prerelease. */
const MAIN_BUILD = "main";

/**
 * The version of the build of main at `commit`: a prerelease of core's next release after `current`, as `changelog`
 * (CHANGELOG.md's text) names it. Throws on a commit that is not a Git commit id.
 */
export function mainBuildVersion(current, changelog, commit) {
  if (!/^[0-9a-f]{7,64}$/u.test(commit)) throw new Error(`${commit} is not a commit id`);
  return `${nextCoreVersion(current, changelog)}-${MAIN_BUILD}.g${commit.slice(0, 7)}`;
}

/** Whether `version` is a build of main's ({@link mainBuildVersion}), not a release or a release's preview. */
export function isMainBuildVersion(version) {
  return semver.valid(version) === version && semver.prerelease(version)?.[0] === MAIN_BUILD;
}

const USAGE = [
  "usage: node scripts/release/candidates/main-build.mjs version --commit <sha>",
  "       node scripts/release/candidates/main-build.mjs stamp --version <version>",
].join("\n");

class UsageError extends Error {}

function option(argv, name) {
  let values;
  try {
    ({ values } = parseArgs({ args: argv, options: { [name]: { type: "string" } } }));
  } catch (error) {
    throw new UsageError(error instanceof Error ? error.message : String(error));
  }
  if (values[name] === undefined || values[name] === "") throw new UsageError(`--${name} is required`);
  return values[name];
}

function versionCommand(argv, io) {
  const read = (file) => readFileSync(join(io.root, file), "utf8");
  const version = mainBuildVersion(JSON.parse(read("package.json")).version, read("CHANGELOG.md"), option(argv, "commit"));
  if (io.env.GITHUB_OUTPUT) appendFileSync(io.env.GITHUB_OUTPUT, `version=${version}\n`);
  io.print(version);
}

function stampCommand(argv, io) {
  const version = option(argv, "version");
  // Only a build of main (`<version>-main.g<commit>` or `<version>-canary.<N>`) is stamped: a plain release's version
  // is written by the Release pull request, and reviewed.
  if (!isMainBuildVersion(version) && !isCanaryBuildVersion(version)) {
    throw new UsageError(`${version} is not the version of a build of main (<version>-${MAIN_BUILD}.g<commit> or <version>-canary.<run>)`);
  }
  const packagePath = join(io.root, "package.json");
  const lockPath = join(io.root, "package-lock.json");
  writeFileSync(packagePath, setPackageVersion(readFileSync(packagePath, "utf8"), version));
  writeFileSync(lockPath, `${JSON.stringify(setLockVersion(JSON.parse(readFileSync(lockPath, "utf8")), version), null, 2)}\n`);
  io.print(`core is ${version} in package.json and package-lock.json`);
}

const COMMANDS = { version: versionCommand, stamp: stampCommand };

/** Runs one command; `io` carries the repository root, the environment and where lines are printed. Returns the exit code. */
export function main(argv, io = { root: ROOT, env: process.env, print: (line) => console.log(line) }) {
  const [command, ...rest] = argv;
  try {
    const run = COMMANDS[command];
    if (run === undefined) throw new UsageError(command === undefined ? "a command is required" : `unknown command ${command}`);
    run(rest, io);
    return 0;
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

if (startedOnThisFile()) process.exitCode = main(process.argv.slice(2));
