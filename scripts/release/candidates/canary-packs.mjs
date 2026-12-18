#!/usr/bin/env node
// Plans and checks the `canary` builds of the published rule packs, which release-canary.yml publishes beside core's
// (docs/release.md, "Automatic canary builds"; docs/pack-format.md, "Versioning and release").
//
//   plan --event <schedule|workflow_dispatch> [--after <sha>] [--core <version>]
//     Which published packs the run packs and publishes under `canary`, each at `<next>-canary.<N>` (canaryVersion in
//     canary-build.mjs): `<next>` is the version the pending changesets give the pack (`changeset status --output`),
//     `<N>` counts the pack's builds of that version, as core's count its own: 1 for the first, one past the highest
//     npm has for the next (nextCanaryNumber). A pack is left out when:
//       - npm has never had it: its first publish is made by hand, as a release's is, and gives it the trusted
//         publisher a canary needs (a notice, not a failure);
//       - no pending changeset bumps it and its current stable version is already published (or superseded). An
//         unpublished release version still gets canaries after the Release merge, so a changed peer floor can pass
//         the matching-content journeys gate before release-packs.yml publishes it under next;
//       - its `canary` build is of a later commit than `--after`, one that has it in its history: a re-run of an
//         older run, which would move `canary` back to older files (canaryAheadReason in canary-build.mjs);
//       - on a scheduled run, nothing it publishes (publishedChanges in ../packs.mjs, as the changeset check reads it)
//         changed since its newest published version: the commit its `canary` build names (`gitHead`) when that commit is an
//         ancestor at the pack's current version, else the commit of its release tag `<name>@<version>`
//         (resolveCanaryDiffBase in canary-build.mjs, core's rule). A run that failed to publish is so picked up by
//         the next; with neither commit to diff from, the pack is planned.
//     `workflow_dispatch` skips the diff, as core's plan does. A version publishRefusal refuses under `canary` (older
//     than the pack's `latest` or `canary`) is refused, and the other packs go on. `--core` is the version of the core
//     `canary` build the run publishes; without it the packs ship beside the newest core npm has on `canary`, `next`
//     or `latest` (shippedCore), so a release published since the last core `canary` build is not passed over. A
//     merge that raises the core floor a pack must target changes that pack's package.json (the pack validation's
//     check 5 fails it otherwise), so it is planned as any changed pack is.
//     Writes `packs` (the ids, space-separated), `stamps` (`<id>=<version>` each, for packs-pack.ts's --version),
//     `core` (the core they ship beside, for packs-pack.ts's --core; written with no pack planned too, as the core
//     canary build the run's downstream notification names) and `refused` (`<name>@<version>` each) to $GITHUB_OUTPUT,
//     and a line per pack to $GITHUB_STEP_SUMMARY.
//   check <folder> --core <version>
//     Loads each pack tarball in <folder> (packs-pack.ts's, with its manifest.json) with core <version> as it is
//     installed from npm (packedCoreRefusals in ../core.mjs), once npm serves that core (read every 30 s for up to
//     NPM_SERVE_WAIT_MS, as the release's read-backs wait), and fails naming each pack it refuses. Installs and runs
//     that core: run it in a job holding no write token.
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { CORE_NAME, coreInstallSpecs, packedCoreRefusals } from "../core.mjs";
import {
  CANARY_TAG,
  compareVersions,
  NEXT_TAG,
  NPM_SERVE_WAIT_MS,
  publishRefusal,
  readDistTagsOrNone,
  readPublishedManifestOrNone,
  readPublishedVersionsOrNone,
} from "../dist-tags.mjs";
import { publishedChanges, publishedPacks, releasableChanges, releaseTag } from "../packs.mjs";
import { canaryAheadReason, canaryVersion, commitOf, gitShow, nextCanaryNumber, resolveCanaryDiffBase } from "./canary-build.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** How often a check reads npm again while it does not serve a core published minutes ago, for up to NPM_SERVE_WAIT_MS. */
const SERVE_PAUSE_MS = 30_000;

/**
 * Why a run leaves out published pack `{ name, distTags, next, changed, canaryAhead }` (planCanaryPack's), as
 * `{ kind, reason }` with `kind` `first` (never published) or `skip`, or null when it builds one.
 */
export function packLeftOut({ name, distTags, next, changed = null, canaryAhead = null }, event) {
  if (Object.keys(distTags).length === 0) return { kind: "first", reason: `${name} has never been published, so it has no trusted publisher yet: its first publish is made by hand (docs/publishing-a-new-pack.md)` };
  if (next === undefined) return { kind: "skip", reason: `no pending changeset bumps ${name}` };
  if (canaryAhead !== null) return { kind: "skip", reason: `${name}: ${canaryAhead}` };
  if (event === "schedule" && changed !== null && changed.length === 0) return { kind: "skip", reason: `nothing ${name} publishes changed since its newest published version` };
  return null;
}

/**
 * What a run does with one published pack: `{ id, name, distTags, next, changed, canaryAhead, canaryNumber }`, where
 * `distTags` are its npm dist-tags (`{}` when npm never had it), `next` the version its pending changesets give it
 * (undefined for none), `changed` the paths it publishes that changed since its newest published version (null when
 * nothing tells, or on `workflow_dispatch`), `canaryAhead` why its `canary` build, of a later commit, passes this run
 * by (canaryAheadReason in canary-build.mjs; null when it does not), and `canaryNumber` the number of its build of `next` (nextCanaryNumber; read only for a
 * pack packLeftOut keeps). Returns `{ kind, version?, reason }`, `kind` one of `publish`, `first` (never published),
 * `skip` and `refused`.
 */
export function planCanaryPack(pack, { event }) {
  const leftOut = packLeftOut(pack, event);
  if (leftOut !== null) return leftOut;
  const version = canaryVersion(pack.next, pack.canaryNumber);
  const refusal = publishRefusal(version, CANARY_TAG, pack.distTags);
  if (refusal !== null) return { kind: "refused", version, reason: refusal };
  return { kind: "publish", version, reason: `publishing ${releaseTag(pack.name, version)} to ${CANARY_TAG}` };
}

/**
 * The core a run that publishes none ships its pack `canary` builds beside, given core's npm dist-tags: the highest by
 * SemVer precedence of its `canary`, `next` and `latest`, so a release published after the newest core `canary` build
 * is not passed over for it; undefined when it has none of them.
 */
export function shippedCore(distTags) {
  const versions = [distTags[CANARY_TAG], distTags[NEXT_TAG], distTags.latest].filter((version) => version !== undefined);
  return versions.reduce((newest, version) => (newest === undefined || compareVersions(version, newest) > 0 ? version : newest), undefined);
}

/** Each of `packs` (planCanaryPack's) planned, grouped by kind: `{ publish, first, skip, refused }`, each `{ id, name, version?, reason }`. */
export function planCanaryPacks(packs, context) {
  const plan = { publish: [], first: [], skip: [], refused: [] };
  for (const pack of packs) {
    const { kind, ...decision } = planCanaryPack(pack, context);
    plan[kind].push({ id: pack.id, name: pack.name, ...decision });
  }
  return plan;
}

/**
 * The commit pack `{ id, name, version }` diffs from at `after`: the commit its `canary` build was packed from
 * (`canaryCommit`, its gitHead) when that is an ancestor at the pack's current version, else the commit of its release
 * tag `<name>@<version>`, else null (resolveCanaryDiffBase).
 */
export function packDiffBase(root, { id, name, version }, { canaryCommit = null, after = "HEAD" }) {
  const released = commitOf(root, `refs/tags/${releaseTag(name, version)}`);
  return resolveCanaryDiffBase(root, { canaryCommit, released, after, currentVersion: version, file: `packs/${id}/package.json` });
}

/** `file` at `rev`, or undefined where `rev` has none. */
function showOrNone(root, rev, file) {
  try {
    return gitShow(root, rev, file);
  } catch {
    return undefined;
  }
}

/** The paths pack `{ id, files }` publishes that changed from `base` to `after` (publishedChanges), null with no `base`. */
export function packChanges(root, pack, base, after = "HEAD") {
  if (base === null) return null;
  const diff = execFileSync("git", ["diff", "-z", "--name-only", "--no-renames", base, after, "--", `packs/${pack.id}/`], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 })
    .split("\0")
    .filter((path) => path !== "");
  const changed = releasableChanges(diff, (path) => showOrNone(root, base, path), (path) => showOrNone(root, after, path));
  return publishedChanges(changed, pack);
}

/** The version the pending changesets give each package, by name (`changeset status --output`); none bumped, none listed. */
export function readNextVersions(root) {
  const scratch = mkdtempSync(join(tmpdir(), "rerail-changeset-status-"));
  try {
    const output = join(scratch, "status.json");
    const bin = fileURLToPath(import.meta.resolve("@changesets/cli/bin.js"));
    execFileSync(process.execPath, [bin, "status", "--output", output], { cwd: root, stdio: ["ignore", "ignore", "inherit"] });
    return new Map(JSON.parse(readFileSync(output, "utf8")).releases.map(({ name, newVersion }) => [name, newVersion]));
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

const USAGE = [
  "usage: node scripts/release/candidates/canary-packs.mjs plan --event <schedule|workflow_dispatch> [--after <sha>] [--core <version>]",
  "       node scripts/release/candidates/canary-packs.mjs check <folder> --core <version>",
].join("\n");

class UsageError extends Error {}

function parseOptions(argv, options, allowPositionals = false) {
  try {
    return parseArgs({ args: argv, options, allowPositionals });
  } catch (error) {
    throw new UsageError(error instanceof Error ? error.message : String(error));
  }
}

/** The run's outputs and summary for `plan` (planCanaryPacks's) and the core the packs ship beside. */
function writePlan(env, plan, core) {
  if (env.GITHUB_OUTPUT) {
    const lines = [
      `packs=${plan.publish.map(({ id }) => id).join(" ")}`,
      `stamps=${plan.publish.map(({ id, version }) => `${id}=${version}`).join(" ")}`,
      `core=${core}`,
      `refused=${plan.refused.map(({ name, version }) => releaseTag(name, version)).join(" ")}`,
    ];
    appendFileSync(env.GITHUB_OUTPUT, `${lines.join("\n")}\n`);
  }
  if (env.GITHUB_STEP_SUMMARY) {
    const lines = [
      ...plan.publish.map(({ name, version }) => `Publishing \`${releaseTag(name, version)}\` under \`${CANARY_TAG}\`, beside core ${core}.`),
      ...plan.refused.map(({ name, version, reason }) => `Refused \`${releaseTag(name, version)}\`: ${reason}`),
      ...plan.first.map(({ reason }) => `Left out: ${reason}.`),
    ];
    if (plan.publish.length === 0) lines.push(`No pack \`${CANARY_TAG}\` build to publish.`);
    appendFileSync(env.GITHUB_STEP_SUMMARY, `${lines.join("\n")}\n`);
  }
}

async function planCommand(argv, io) {
  const { values } = parseOptions(argv, { event: { type: "string" }, after: { type: "string" }, core: { type: "string" } });
  if (values.event !== "schedule" && values.event !== "workflow_dispatch") throw new UsageError("--event must be schedule or workflow_dispatch");
  const context = { event: values.event };
  const after = values.after || "HEAD";

  const core = values.core || shippedCore(await io.readDistTags(CORE_NAME));
  if (core === undefined) {
    writePlan(io.env, { publish: [], first: [], skip: [], refused: [] }, "");
    io.print(`Skipping pack ${CANARY_TAG} builds: npm has no ${CORE_NAME} for them to ship beside`);
    return 0;
  }

  const nextVersions = io.readNextVersions(io.root);
  const packs = [];
  for (const pack of publishedPacks(join(io.root, "packs"))) {
    const distTags = await io.readDistTags(pack.name);
    let next = nextVersions.get(pack.name);
    // A Release merge can change the peer floor beside its version. If its stable version is not on npm yet, it
    // still needs a matching canary before the new pack gate lets it reach next, even with no pending changeset.
    if (next === undefined && Object.keys(distTags).length > 0 &&
      Object.values(distTags).every((version) => compareVersions(version, pack.version) < 0) &&
      (await io.readPublishedManifest(pack.name, pack.version)) === null) {
      next = pack.version;
    }
    let changed = null;
    let canaryAhead = null;
    if (next !== undefined && Object.keys(distTags).length > 0) {
      const canary = distTags[CANARY_TAG];
      const canaryCommit = canary === undefined ? null : ((await io.readPublishedManifest(pack.name, canary))?.gitHead ?? null);
      canaryAhead = canaryAheadReason(io.root, canaryCommit, after);
      if (context.event === "schedule" && canaryAhead === null) {
        const base = packDiffBase(io.root, pack, { canaryCommit, after });
        const files = JSON.parse(readFileSync(join(io.root, "packs", pack.id, "package.json"), "utf8")).files ?? [];
        changed = packChanges(io.root, { id: pack.id, files }, base, after);
        io.print(`${pack.name}: ${base === null ? "no commit to diff from" : `${changed.length} published file(s) changed since ${base.slice(0, 12)}`}`);
      }
    }
    const entry = { ...pack, distTags, next, changed, canaryAhead };
    if (packLeftOut(entry, context.event) === null) entry.canaryNumber = await nextCanaryNumber(next, [pack.name], io);
    packs.push(entry);
  }
  const plan = planCanaryPacks(packs, context);
  writePlan(io.env, plan, core);
  for (const { name, version, reason } of plan.refused) io.print(`::error title=Refused::${releaseTag(name, version)}: ${reason}`);
  for (const { reason } of plan.first) io.print(`::notice::${reason}`);
  for (const { reason } of plan.skip) io.print(`Skipping: ${reason}`);
  for (const { reason } of plan.publish) io.print(`${reason}, beside core ${core}`);
  return 0;
}

/**
 * Waits until npm serves every package of `specs` (`<name>@<version>`, flags left out), reading every SERVE_PAUSE_MS
 * until NPM_SERVE_WAIT_MS has passed, however long each reading takes (`io.now()`, the time in ms).
 */
async function waitUntilServed(specs, io) {
  const packages = specs.filter((spec) => !spec.startsWith("-")).map((spec) => ({ name: spec.slice(0, spec.lastIndexOf("@")), version: spec.slice(spec.lastIndexOf("@") + 1) }));
  const deadline = io.now() + NPM_SERVE_WAIT_MS;
  for (let attempt = 1; ; attempt += 1) {
    const missing = [];
    for (const { name, version } of packages) if ((await io.readPublishedManifest(name, version)) === null) missing.push(releaseTag(name, version));
    if (missing.length === 0) return;
    if (io.now() + SERVE_PAUSE_MS > deadline) throw new Error(`npm does not serve ${missing.join(", ")} after ${NPM_SERVE_WAIT_MS / 60_000} minutes`);
    io.print(`attempt ${attempt}: npm does not serve ${missing.join(", ")} yet; reading again in ${SERVE_PAUSE_MS / 1000}s`);
    await io.sleep(SERVE_PAUSE_MS);
  }
}

async function checkCommand(argv, io) {
  const { values, positionals } = parseOptions(argv, { core: { type: "string" } }, true);
  if (positionals.length !== 1 || !values.core) throw new UsageError("check takes one folder and --core <version>");
  await waitUntilServed(coreInstallSpecs(values.core), io);
  const failures = io.packedCoreRefusals(resolve(positionals[0]), values.core);
  for (const failure of failures) io.print(`::error::${failure}`);
  return failures.length === 0 ? 0 : 1;
}

const COMMANDS = { plan: planCommand, check: checkCommand };

/**
 * Runs one command; `io` carries the repository root, environment, printer, npm readers, changesets' reading, the
 * pause and the clock. Returns the exit code.
 */
export async function main(
  argv,
  io = {
    root: ROOT,
    env: process.env,
    print: (line) => console.log(line),
    readDistTags: readDistTagsOrNone,
    readPublishedManifest: readPublishedManifestOrNone,
    readPublishedVersions: readPublishedVersionsOrNone,
    readNextVersions,
    packedCoreRefusals,
    sleep,
    now: Date.now,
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
