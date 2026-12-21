#!/usr/bin/env node
// The release journeys' pass record (docs/release.md, "Before promoting"). journeys.yml tests one candidate set (core,
// and each published pack at the version `rerail update --channel next` installs with it) and, when every journey
// passes, uploads that set as the artifact `journeys-pass-<hash>`. Both promotions read it back once approved:
//
//   resolve --core <version|next|latest|canary> [--channel <next|canary>] [--out <file>]
//     Resolves the candidate set now, writes it with its hash to <file> (candidate-set.json), prints the hash, and,
//     in a workflow, sets the step outputs `hash` and `core` (core's version, a dist-tag resolved). The packs are those
//     main publishes as origin holds it then, whichever checkout runs this, so every job and every rerun on main names
//     the same set for the same npm; a pack not on npm yet is left out, with that reason. Each pack is taken from
//     `--channel`: `next` (the default) as `rerail update --channel next` installs it, or `canary`, the first of its
//     `canary`, `next` and `latest` tags (decision 0807's ladder), as a consumer on `canary` installs it.
//   check --core <version|next|latest> [--channel <next|canary>] [--hash <tested hash>]
//     On canary, requires `journeys-pass-canary-<hash>`; with --hash, refuses a set that moved since that tested hash,
//     including pack-only canaries under an unchanged core. notify-downstream uses both before dispatching.
//     Resolves the set now and looks up `journeys-pass-<hash>` (GET /repos/{owner}/{repo}/actions/artifacts), then
//     each record's run (GET .../actions/runs/{id}). Exits 0 when a record has not expired and its run is a push or
//     dispatch run of this repository's code, of journeys.yml, release.yml or release-packs.yml, that succeeded (or is
//     the run checking, whose promote job starts only once its journeys passed), or a nightly or dispatch run of
//     release-canary.yml whose journeys' record job succeeded (the run as a whole can fail in a pack job or in its
//     downstream notice), on main or a release tag still at the run's commit, with that commit on main and no tag named
//     main. Any run can upload an artifact of any name, so no other counts. With `--promote` (the packs' promote plan), whether each promotion is a put-back is read from npm
//     as this runs, not taken from the plan: a hold at or below the pack's `latest` now. A promotion of put-backs alone
//     needs no pass, so exits 0; otherwise it first refuses a promotion, other than a put-back, to a version the set
//     does not hold, since no pass covers it. The refusal is the whole promotion's: no pack moves. Exits 1 otherwise,
//     naming the set, its hash, why each record does not count and the command that runs the journeys on it: a pass on
//     another set is stale, since `next` moved after it ran. Exits 2 when the GitHub API cannot be read.
//   canary --version <version> [--commit <sha>]
//     The gate before `next` (release.yml, decision 0808): exits 0 when a `canary` build of core carried the core that a
//     release of <version> built from <commit> (HEAD when not given) ships through the release journeys. Each canary
//     build npm has of core from `<X.Y.Z>-canary.1` on, <X.Y.Z> being <version>'s release (later versions' too: a canary built after the Release pull
//     request merged takes the version after it) is read, newest first: it counts when the commit npm says it was built
//     from (its `gitHead`) ships the same core as <commit>, the Release pull request's write of <version> aside
//     (coreChangesBesideVersion in ../core.mjs; the checkout needs both commits), and a run that counts, as for
//     `check`, recorded a pass on its full current canary set (the artifact `journeys-pass-canary-<hash>`). Exits 1 otherwise, naming each
//     canary and why it does not count, and the commands that make one; 2 when the GitHub API cannot be read.
//   packs-canary --packs <id,...> [--commit <sha>]
//     Refuses a rule-pack release to next unless every named pack's source contents match its canary's recorded
//     gitHead (only package version may differ), and a trusted run passed the exact full current canary set. The set's
//     core is shippedCore's newest of canary, next and latest, as pack-only canary runs choose it. Exits 1 on refusal,
//     2 when pass records cannot be read. The publish job still needs the protected release approval.
//   summary --results <folder> --jobs <job,...> [--set <candidate-set.json>] [--run-url <url>] [--recorded <result>]
//     The run summary, in Markdown: the failures of each job (one folder `journeys-results-<job>` holding vitest's
//     JSON report `results.json` and the run's log `journeys.log`), among them a journey whose set-up (`beforeAll`)
//     failed, which vitest reports as skipped tests in a failed file, or whose teardown (`afterAll`) failed after its
//     tests passed; a job that wrote no report; each agent journey that passed only on its retry (from the `Agent journey retried` annotations in the log); the packs the set left
//     out, and why; and the passed count. Passing tests are not listed. `--recorded` is the record job's result: any
//     but `success` says no pass was recorded, so jobs that all passed never read as a pass the promotion will find. It
//     never fails: a report it cannot read is named in the summary.
//   ran --report <results.json>
//     Fails unless vitest's JSON report exists and says at least one journey ran (passed or failed): a job that ran
//     nothing, every journey skipped, must not count as passed.
//   redact --folder <folder> --variables <NAME,...>
//     Replaces the value of each named environment variable with `***` in every file under <folder>, before the agent
//     jobs upload their transcripts and logs: the repository is public, and an agent can print a key it was given.
//
// The set comes from candidate-set.mjs, the one implementation the journeys themselves resolve with. The GitHub API is
// read with GH_TOKEN (or GITHUB_TOKEN) for GITHUB_REPOSITORY (or GH_REPO), at GITHUB_API_URL when set.
//
//   node scripts/release/candidates/journeys-record.mjs resolve --core next --out candidate-set.json
//   node scripts/release/candidates/journeys-record.mjs check --core 0.2.3
//   node scripts/release/candidates/journeys-record.mjs canary --version 0.3.3 --commit "$GITHUB_SHA"
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";
import semver from "semver";
import { isDeepStrictEqual } from "node:util";
import { packIds, publishedChanges, publishedPacks } from "../packs.mjs";
import { shippedCore } from "./canary-packs.mjs";
import { CANDIDATE_CHANNELS, CORE_PACKAGE, candidateSetHash, npmView, resolveCandidateSet } from "./candidate-set.mjs";
import { coreChangesBesideVersion } from "../core.mjs";
import { CANARY_TAG, compareVersions, readPublishedManifestOrNone, readPublishedVersionsOrNone } from "../dist-tags.mjs";

/** The artifact a passing run uploads for the set whose hash is `hash`. */
export function passArtifactName(hash) {
  return `journeys-pass-${hash}`;
}

/** A pass on the canary channel, keyed by the entire tested set, including every pack version. */
export function canaryPassArtifactName(hash) {
  return `journeys-pass-canary-${hash}`;
}

/** The command that runs the journeys on the set of canary build `core` as it stands, from main. */
export function canaryRerunCommand(core) {
  return `gh workflow run journeys.yml --ref main -f core=${core} -f channel=canary`;
}

/** The command that runs the journeys on the candidate set of `core` as it stands, from main. */
export function rerunCommand(core) {
  return `gh workflow run journeys.yml --ref main -f core=${core}`;
}

const USAGE = [
  "usage: node scripts/release/candidates/journeys-record.mjs resolve --core <version|next|latest|canary> [--channel <next|canary>] [--out <file>]",
  "       node scripts/release/candidates/journeys-record.mjs check --core <version|next|latest> [--promote <plan JSON>] [--channel <next|canary>] [--hash <tested hash>]",
  "       node scripts/release/candidates/journeys-record.mjs canary --version <version> [--commit <sha>]",
  "       node scripts/release/candidates/journeys-record.mjs packs-canary --packs <id,...> [--commit <sha>]",
  "       node scripts/release/candidates/journeys-record.mjs summary --results <folder> --jobs <job,...> [--set <candidate-set.json>] [--run-url <url>] [--recorded <result>]",
  "       node scripts/release/candidates/journeys-record.mjs redact --folder <folder> --variables <NAME,...>",
  "       node scripts/release/candidates/journeys-record.mjs ran --report <results.json>",
].join("\n");

class UsageError extends Error {}

/** `--name value` pairs after the command; each of `names` may be given once. */
function options(argv, names) {
  const found = {};
  for (let index = 0; index < argv.length; index += 2) {
    const name = argv[index]?.replace(/^--/u, "");
    const value = argv[index + 1];
    if (!argv[index]?.startsWith("--") || !names.includes(name)) throw new UsageError(`unknown argument ${argv[index]}`);
    if (value === undefined || value.startsWith("--")) throw new UsageError(`--${name} needs a value`);
    found[name] = value;
  }
  return found;
}

function required(found, name) {
  if (found[name] === undefined || found[name] === "") throw new UsageError(`--${name} is required`);
  return found[name];
}

/** The set's lines for a person: core, then each pack with its version, then each pack left out and why. */
function describeSet(set) {
  const lines = [`  ${CORE_PACKAGE} ${set.core}`, ...Object.entries(set.packs).sort(([a], [b]) => a.localeCompare(b)).map(([name, version]) => `  ${name} ${version}`)];
  for (const [name, reason] of Object.entries(set.leftOut ?? {})) lines.push(`  left out: ${name} (${reason})`);
  return lines.join("\n");
}

async function resolveCommand(argv, io) {
  const found = options(argv, ["core", "channel", "out"]);
  const channel = found.channel ?? "next";
  if (!CANDIDATE_CHANNELS.includes(channel)) throw new UsageError(`--channel takes ${CANDIDATE_CHANNELS.join(" or ")}, not ${channel}`);
  const set = await resolveCandidateSet({ core: required(found, "core"), channel }, io.view, io.packNames);
  const hash = candidateSetHash(set);
  writeFileSync(resolvePath(io.cwd, found.out ?? "candidate-set.json"), `${JSON.stringify({ ...set, hash }, null, 2)}\n`);
  if (io.env.GITHUB_OUTPUT) appendFileSync(io.env.GITHUB_OUTPUT, `hash=${hash}\ncore=${set.core}\n`);
  io.print(hash);
  return 0;
}

/** The workflow that runs the journeys on each canary build it publishes, nightly and on demand (decision 0808). */
export const CANARY_WORKFLOW = ".github/workflows/release-canary.yml";

/**
 * The workflows whose runs record a pass: journeys.yml run by hand, or as release.yml, release-packs.yml and
 * release-canary.yml call it.
 */
export const RECORDING_WORKFLOWS = [".github/workflows/journeys.yml", ".github/workflows/release.yml", ".github/workflows/release-packs.yml", CANARY_WORKFLOW];

/** The name of journeys.yml's job that uploads the pass records; a caller's run lists it as `<caller's job> / <this>`. */
export const RECORD_JOB = "Record the pass";

/** The refs a recording run may be on: main, or a release tag, `v<version>` with an optional prerelease. */
const RECORDING_REF = /^(?:main|v\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?)$/u;

/** The repository the pass records are read from, and the GitHub API's address and request headers. */
function githubApi(env) {
  const repository = env.GITHUB_REPOSITORY || env.GH_REPO;
  if (!repository) throw new Error("GITHUB_REPOSITORY (or GH_REPO) must name the repository whose runs recorded the pass");
  const token = env.GH_TOKEN || env.GITHUB_TOKEN;
  const headers = { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28", ...(token ? { authorization: `Bearer ${token}` } : {}) };
  return { repository, api: env.GITHUB_API_URL || "https://api.github.com", headers };
}

/** A read of the GitHub API that failed: `check` cannot tell whether a pass exists, so it fails closed with exit 2. */
class ApiError extends Error {}

/**
 * GETs `path` of the repository's API and answers its JSON, or undefined for a 404 when `missingOk` (a tag or a commit
 * that does not exist). Any other failure throws an ApiError.
 */
async function getJson(path, io, { missingOk = false } = {}) {
  const { repository, api, headers } = githubApi(io.env);
  const url = `${api}/repos/${repository}/${path}`;
  const response = await io.fetch(url, { headers });
  if (response.status === 404 && missingOk) return undefined;
  if (!response.ok) throw new ApiError(`GET ${url} answered ${response.status} ${await response.text()}`);
  return response.json();
}

/** The commit the tag `name` points at, or undefined when there is no such tag (an annotated tag is followed). */
async function taggedCommit(name, io) {
  const ref = await getJson(`git/ref/tags/${encodeURIComponent(name)}`, io, { missingOk: true });
  if (ref?.object?.type !== "tag") return ref?.object?.sha;
  return (await getJson(`git/tags/${ref.object.sha}`, io)).object?.sha;
}

/** Whether `sha` is on main: main is the commit or descends from it (GET compare/main...{sha}). */
async function onMain(sha, io) {
  const comparison = await getJson(`compare/main...${encodeURIComponent(sha)}`, io, { missingOk: true });
  return comparison?.status === "behind" || comparison?.status === "identical";
}

/**
 * Why `run`'s ref cannot record a pass, or undefined when it can: main, or a release tag (`v<version>`, an optional
 * prerelease) that still points at the run's commit. A branch can carry a tag's name, and a tag can be named `main`;
 * head_branch tells neither apart, so a tag named `main` refuses every run.
 */
async function refRefusal(run, io) {
  const refusal = `a run on ${run.head_branch}, not main or a release tag`;
  if (!RECORDING_REF.test(run.head_branch ?? "")) return refusal;
  if ((await taggedCommit("main", io)) !== undefined) return "a run on main while a tag named main exists, so its ref cannot be told from the branch";
  if (run.head_branch === "main") return undefined;
  const commit = await taggedCommit(run.head_branch, io);
  // A missing tag must never match a run that names no commit.
  return commit !== undefined && commit === run.head_sha ? undefined : `a run on ${run.head_branch}, which is not a release tag at the run's commit`;
}

/**
 * The events of the runs that record a pass: release.yml's and release-packs.yml's, journeys.yml run by hand, and
 * release-canary.yml's nightly and manual runs.
 */
const RECORDING_EVENTS = ["push", "workflow_dispatch", "schedule"];

/**
 * Why `run` is not a run of the journeys' own workflows in this repository that succeeded, or undefined when it is. A
 * release-canary.yml run is judged by its journeys' record job instead (recordRefusal): a pack job or the downstream
 * notice can fail the run after its journeys passed.
 */
function workflowRefusal(run, io) {
  if (run.head_repository?.full_name !== githubApi(io.env).repository) return `a run of ${run.head_repository?.full_name ?? "another repository"}'s code`;
  if (!RECORDING_EVENTS.includes(run.event)) return `a ${run.event} run`;
  if (!RECORDING_WORKFLOWS.includes(run.path)) return `a run of ${run.path}, which does not run the journeys`;
  if (run.event === "schedule" && run.path !== CANARY_WORKFLOW) return `a scheduled run of ${run.path}`;
  if (run.path === CANARY_WORKFLOW) return undefined;
  if (run.conclusion !== "success" && String(run.id) !== io.env.GITHUB_RUN_ID) return `a run that did not succeed (${run.conclusion ?? run.status})`;
  return undefined;
}

/**
 * Why release-canary.yml's run `run` recorded no pass, or undefined when it did: the journeys' record job (RECORD_JOB,
 * under the job that calls journeys.yml) succeeded in the run's latest attempt. That job uploads the records only once
 * every journeys job passed.
 */
async function recordRefusal(run, io) {
  if (run.path !== CANARY_WORKFLOW) return undefined;
  for (let page = 1; ; page++) {
    const { jobs = [] } = await getJson(`actions/runs/${run.id}/jobs?per_page=100&filter=latest${page === 1 ? "" : `&page=${page}`}`, io);
    if (jobs.some((job) => String(job.name ?? "").endsWith(` / ${RECORD_JOB}`) && job.conclusion === "success")) return undefined;
    if (jobs.length < 100) return "a canary run whose release journeys recorded no pass";
  }
}

/**
 * Why the workflow run `run` cannot have recorded a pass, or undefined when it can: a push or dispatch run of this
 * repository's code, of one of RECORDING_WORKFLOWS, that succeeded, or a nightly or dispatch run of release-canary.yml
 * whose journeys recorded a pass, on main or a release tag, at a commit on main. The run checking is the exception to
 * "succeeded": a release run's promote job starts only after its own journeys passed, while the run itself still waits
 * for approval.
 */
async function runRefusal(run, io) {
  const refusal = workflowRefusal(run, io) ?? (await refRefusal(run, io)) ?? (await recordRefusal(run, io));
  if (refusal !== undefined) return refusal;
  return (await onMain(run.head_sha, io)) ? undefined : `a run at ${run.head_sha}, which is not on main`;
}

/** The first of `artifacts` a run that may record a pass uploaded, and why each other one does not count. */
async function findPass(artifacts, io) {
  const refusals = [];
  for (const artifact of artifacts) {
    if (artifact.expired) {
      refusals.push(`run ${artifact.workflow_run?.id}: its record has expired`);
      continue;
    }
    const refusal = await runRefusal(await getJson(`actions/runs/${artifact.workflow_run?.id}`, io), io);
    if (refusal === undefined) return { pass: artifact, refusals };
    refusals.push(`run ${artifact.workflow_run?.id}: ${refusal}`);
  }
  return { refusals };
}

/** The message of a check that found no pass: why, the set, and the command that runs the journeys on it. */
function noPassMessage(hash, set, core, refusals) {
  const why = refusals.length === 0 ? "no run of the release journeys passed on it: none ran since npm last moved, or the last one failed" : "no record of it counts";
  return [
    `::error::No release journeys pass for the candidate set npm holds now (${hash}): ${why}.`,
    ...refusals.map((refusal) => `  not counted: ${refusal}`),
    describeSet(set),
    "Run the journeys on it, and promote once they pass:",
    `  ${rerunCommand(core)}`,
  ].join("\n");
}

const REPOSITORY_ROOT = resolvePath(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/**
 * The pack promotions in `promotions` (the packs' promote plan: `{ id, version, hold }`) that move `latest` forward,
 * each with its npm name: all but the put-backs, a hold at or below the pack's `latest` as npm holds it now. The plan's
 * own `putBack` is not trusted: `latest` can move between the plan and the approval, and a hold above it then moves
 * `latest` forward like any promotion.
 */
async function forwardPromotions(promotions, io) {
  const root = io.root ?? REPOSITORY_ROOT;
  const forward = [];
  for (const { id, version, hold } of promotions) {
    const name = JSON.parse(readFileSync(join(root, "packs", id, "package.json"), "utf8")).name;
    if (hold === true) {
      const latest = (await io.view(name))?.["dist-tags"]?.latest;
      if (latest !== undefined && compareVersions(version, latest) <= 0) continue;
    }
    forward.push({ name, version });
  }
  return forward;
}

/** Each of `forward` that moves `latest` to a version the set does not hold: a pass vouches only for what it tested. */
function untestedPromotions(forward, set) {
  return forward.filter(({ name, version }) => set.packs[name] !== version).map(({ name, version }) => `${name} ${version}: the set holds ${set.packs[name] ?? "no version of it"}`);
}

/** Answers `promote` read as the plan's JSON list, throwing a usage error on anything else. */
function promotionsOption(promote) {
  if (promote === undefined) return [];
  try {
    const promotions = JSON.parse(promote);
    if (Array.isArray(promotions)) return promotions;
  } catch {
    // Reported below.
  }
  throw new UsageError("--promote takes the promote plan's JSON list");
}

/** The pass record for `hash`, and why each other record does not count; undefined, once said, when the API cannot be read. */
const readPass = (hash, io) => readNamedPass(passArtifactName(hash), io);

/** The pass record named `name`, and why each other record of that name does not count; undefined, once said, when the API cannot be read. */
async function readNamedPass(name, io) {
  try {
    const refusals = [];
    for (let page = 1; ; page++) {
      const listed = await getJson(`actions/artifacts?name=${encodeURIComponent(name)}&per_page=100${page === 1 ? "" : `&page=${page}`}`, io);
      const artifacts = listed.artifacts ?? [];
      const found = await findPass(artifacts.filter((artifact) => artifact.name === name), io);
      refusals.push(...found.refusals);
      if (found.pass !== undefined) return { pass: found.pass, refusals };
      if (artifacts.length < 100) return { refusals };
    }
  } catch (error) {
    if (!(error instanceof ApiError)) throw error;
    io.print(`::error::Reading the journeys' pass records failed: ${error.message}`);
    return undefined;
  }
}

/** Whether a promotion of `forward` moves a version the set does not hold, having said which; such a promotion moves nothing. */
function refusedUntested(forward, set, hash, io) {
  const untested = untestedPromotions(forward, set);
  if (untested.length === 0) return false;
  io.print([`::error::This promotion moves versions the candidate set npm holds now (${hash}) does not hold, so no journeys pass covers them, and no pack is promoted:`, ...untested.map((line) => `  ${line}`), describeSet(set)].join("\n"));
  return true;
}

/** Whether every promotion is a put-back, having said so: a promotion of put-backs alone needs no pass. */
function onlyPutBacks(promotions, forward, io) {
  if (promotions.length === 0 || forward.length > 0) return false;
  io.print("Every pack this promotes is put back to a version at or below its latest, so no journeys pass is needed.");
  return true;
}

/** What a check that found `pass` prints: the set, and the run that recorded it. */
function passMessage(hash, set, pass, env) {
  const server = env.GITHUB_SERVER_URL || "https://github.com";
  return `The release journeys passed on this candidate set (${hash}):\n${describeSet(set)}\nRecorded by ${server}/${githubApi(env).repository}/actions/runs/${pass.workflow_run.id}`;
}

async function checkCommand(argv, io) {
  const found = options(argv, ["core", "promote", "channel", "hash"]);
  const core = required(found, "core");
  const promotions = promotionsOption(found.promote);
  const forward = await forwardPromotions(promotions, io);
  if (onlyPutBacks(promotions, forward, io)) return 0;
  const channel = found.channel ?? "next";
  if (!CANDIDATE_CHANNELS.includes(channel)) throw new UsageError(`--channel takes ${CANDIDATE_CHANNELS.join(" or ")}, not ${channel}`);
  const set = await resolveCandidateSet({ core, channel }, io.view, io.packNames);
  const hash = candidateSetHash(set);
  if (found.hash !== undefined && found.hash !== hash) {
    io.print(`::error::The candidate set moved since the journeys passed (${found.hash} tested, ${hash} now), so nothing is dispatched.`);
    return 1;
  }
  if (refusedUntested(forward, set, hash, io)) return 1;
  const pass = await (channel === "canary" ? readNamedPass(canaryPassArtifactName(hash), io) : readPass(hash, io));
  if (pass === undefined) return 2;
  if (pass.pass === undefined) {
    io.print(noPassMessage(hash, set, core, pass.refusals));
    return 1;
  }
  io.print(passMessage(hash, set, pass.pass, io.env));
  return 0;
}

/** The `canary` builds of core among `versions` from `version`'s first on (`<version>-canary.1`, and later versions'), newest first. */
function canariesFrom(versions, version) {
  return versions.filter((one) => semver.valid(one) !== null && semver.prerelease(one)?.[0] === CANARY_TAG && semver.gte(one, `${version}-0`)).sort(semver.rcompare);
}

/**
 * Why a canary build from `gitHead` did not carry the core a release of `version` built from `commit` ships, or
 * undefined when it did: the paths that differ between the two commits that change what core ships, the Release pull
 * request's write of `version` aside (coreChangesBesideVersion).
 */
function sameCoreRefusal(gitHead, commit, version, git) {
  if (typeof gitHead !== "string" || !/^[0-9a-f]{40}$/u.test(gitHead)) return "npm names no commit it was built from (gitHead)";
  let changed;
  try {
    changed = git(["diff", "--name-only", "--no-renames", gitHead, commit]).split("\n").filter((path) => path !== "");
  } catch {
    return `its commit ${gitHead} is not in this checkout's history`;
  }
  let differing;
  try {
    differing = coreChangesBesideVersion(changed, (side, path) => git(["show", `${side === "base" ? gitHead : commit}:${path}`]), version);
  } catch (error) {
    return `built from ${gitHead}, whose core cannot be compared with ${commit}'s: ${firstLine(error instanceof Error ? error.message : String(error))}`;
  }
  if (differing.length === 0) return undefined;
  const shown = differing.slice(0, 10).join(", ");
  return `built from ${gitHead}, whose core differs from ${commit}'s beyond the version: ${shown}${differing.length > 10 ? ` and ${differing.length - 10} more` : ""}`;
}

/** What a canary check that found no canary carrying the release's core through the journeys prints. */
function noCanaryMessage(version, commit, refusals) {
  return [
    `::error::No canary build of core carried what ${version} ships (from ${commit}) through the release journeys, so ${version} does not go to next.`,
    ...(refusals.length === 0 ? [`  npm has no canary build of ${CORE_PACKAGE} of ${version}'s release or later.`] : refusals.map((refusal) => `  ${refusal}`)),
    "Publish a canary of this core, whose run runs the journeys on it, while main still ships it:",
    "  gh workflow run release-canary.yml --ref main",
    "or run the journeys again on a canary above whose core matched:",
    `  ${canaryRerunCommand("<canary version>")}`,
    "Then re-run this release's failed jobs.",
  ].join("\n");
}

async function canaryCommand(argv, io) {
  const found = options(argv, ["version", "commit"]);
  const version = required(found, "version");
  const parsed = semver.parse(version);
  if (parsed === null) throw new UsageError(`--version takes the version the release publishes, not ${version}`);
  const commit = found.commit ?? "HEAD";
  const refusals = [];
  for (const canary of canariesFrom(await io.npm.readPublishedVersions(CORE_PACKAGE), `${parsed.major}.${parsed.minor}.${parsed.patch}`)) {
    const gitHead = (await io.npm.readPublishedManifest(CORE_PACKAGE, canary))?.gitHead;
    const differs = sameCoreRefusal(gitHead, commit, version, io.git);
    if (differs !== undefined) {
      refusals.push(`${canary}: ${differs}`);
      continue;
    }
    const set = await resolveCandidateSet({ core: canary, channel: "canary" }, io.view, io.packNames);
    const hash = candidateSetHash(set);
    const pass = await readNamedPass(canaryPassArtifactName(hash), io);
    if (pass === undefined) return 2;
    if (pass.pass === undefined) {
      const why = pass.refusals.length === 0 ? `no run of the release journeys recorded a pass on the current canary set (${hash})` : `no record of a pass on the current canary set (${hash}) counts (${pass.refusals.join("; ")})`;
      refusals.push(`${canary}: built from ${gitHead}, which ships the same core, but ${why}`);
      continue;
    }
    const server = io.env.GITHUB_SERVER_URL || "https://github.com";
    io.print(`${version} ships the core canary build ${canary} carried (built from ${gitHead}), and the release journeys passed on it: ${server}/${githubApi(io.env).repository}/actions/runs/${pass.pass.workflow_run.id}`);
    return 0;
  }
  io.print(noCanaryMessage(version, commit, refusals));
  return 1;
}

/**
 * Why a pack's tested canary does not ship this release's contents. Only the package version may differ between the
 * two source commits: a changed peer range, rule, published file list or other metadata needs another canary.
 */
function samePackRefusal(pack, canary, manifest, commit, git) {
  if (semver.prerelease(canary)?.[0] !== CANARY_TAG) return `${canary} is not a canary build`;
  if (manifest?.name !== pack.name || manifest?.version !== canary) return "npm does not identify the selected canary manifest";
  const source = manifest.gitHead;
  if (typeof source !== "string" || !/^[0-9a-f]{40}$/u.test(source)) return "npm names no commit it was built from (gitHead)";
  try {
    const prefix = `packs/${pack.id}/`;
    const base = JSON.parse(git(["show", `${source}:${prefix}package.json`]));
    const head = JSON.parse(git(["show", `${commit}:${prefix}package.json`]));
    if (base.name !== pack.name || head.name !== pack.name || head.version !== pack.version) return "the source manifests do not identify this pack release";
    if (!Array.isArray(head.files) || head.files.some((file) => typeof file !== "string")) return "the release names no published file list";
    const { version: _baseVersion, ...before } = base;
    const { version: _headVersion, ...after } = head;
    const changed = git(["diff", "--name-only", "--no-renames", source, commit, "--", prefix]).split("\n").filter(Boolean);
    const differing = publishedChanges(changed, { id: pack.id, files: head.files })
      .filter((path) => path !== "package.json" || !isDeepStrictEqual(before, after));
    return differing.length === 0 ? undefined : `published contents differ from ${source} beyond the version: ${differing.join(", ")}`;
  } catch (error) {
    return `cannot compare its recorded source ${source}: ${firstLine(error instanceof Error ? error.message : String(error))}`;
  }
}

/** The pack gate before protected `next` publishing: matching canary source contents and a pass on the exact full set. */
async function packsCanaryCommand(argv, io) {
  const found = options(argv, ["packs", "commit"]);
  const root = io.root ?? REPOSITORY_ROOT;
  const packs = publishedPacks(join(root, "packs"));
  const ids = packIds(required(found, "packs").split(/[,\s]+/u).filter(Boolean), packs);
  if (ids.length === 0) throw new UsageError("--packs must name at least one pack");
  const core = shippedCore((await io.view(CORE_PACKAGE))?.["dist-tags"] ?? {});
  if (core === undefined) {
    io.print("::error::npm names no core for the canary set, so no pack goes to next.");
    return 1;
  }
  const set = await resolveCandidateSet({ core, channel: "canary" }, io.view, io.packNames);
  const refusals = [];
  for (const pack of packs.filter(({ id }) => ids.includes(id))) {
    const canary = set.packs[pack.name];
    const refusal = canary === undefined
      ? `the canary set holds no version: ${set.leftOut[pack.name] ?? "not listed"}`
      : samePackRefusal(pack, canary, await io.npm.readPublishedManifest(pack.name, canary), found.commit ?? "HEAD", io.git);
    if (refusal !== undefined) refusals.push(`${pack.name}: ${refusal}`);
  }
  if (refusals.length > 0) {
    io.print(`::error::No pack goes to next: its contents have not passed on a matching canary.\n${refusals.map((line) => `  ${line}`).join("\n")}\nPublish a matching canary with gh workflow run release-canary.yml --ref main, then re-run this release's failed jobs.`);
    return 1;
  }
  const hash = candidateSetHash(set);
  const pass = await readNamedPass(canaryPassArtifactName(hash), io);
  if (pass === undefined) return 2;
  if (pass.pass === undefined) {
    io.print(noPassMessage(hash, set, core, pass.refusals).replace(rerunCommand(core), canaryRerunCommand(core)));
    return 1;
  }
  io.print(passMessage(hash, set, pass.pass, io.env));
  return 0;
}

/** `ran --report <file>`: fails unless vitest's JSON report exists and says at least one test ran (passed or failed). */
function ranCommand(argv, io) {
  const report = resolvePath(io.cwd, required(options(argv, ["report"]), "report"));
  let counts;
  try {
    const json = JSON.parse(readFileSync(report, "utf8"));
    counts = { passed: json.numPassedTests ?? 0, failed: json.numFailedTests ?? 0, skipped: (json.numPendingTests ?? 0) + (json.numTodoTests ?? 0) };
  } catch (error) {
    io.print(`::error::The journeys wrote no readable report at ${report}: ${error instanceof Error ? error.message : String(error)}`);
    return 1;
  }
  if (counts.passed + counts.failed === 0) {
    io.print(`::error::No journey ran (${counts.skipped} skipped): a job that runs nothing must not count as passed.`);
    return 1;
  }
  io.print(`${counts.passed + counts.failed} journeys ran: ${counts.passed} passed, ${counts.failed} failed, ${counts.skipped} skipped.`);
  return 0;
}

/** Decodes a workflow command's data (`%25`, `%0D`, `%0A`). */
function unescapeAnnotation(text) {
  return text.replaceAll("%0A", "\n").replaceAll("%0D", "\r").replaceAll("%25", "%");
}

const RETRIED = /^::warning title=Agent journey retried::(.*?): attempt \d+ of \d+ failed, so another runs in a fresh sandbox: (.*)$/u;
/** A colour or style sequence of a terminal; GitHub's runners get vitest's coloured output in the log. */
const TERMINAL_STYLE = /\u001b\[[0-9;]*m/gu;

/** The first line of `text` that is not blank; a lone carriage return ends a line too, as it does for GitHub's Markdown. */
const firstLine = (text) => String(text).split(/\r\n|\r|\n/u).find((line) => line.trim() !== "")?.trim() ?? "";
/** A table cell's text: one line, with no pipe to end the cell early. */
const cell = (text) => text.replaceAll("|", "\\|");
/** A failure's row of the summary's table; a failure of no one journey or test leaves those cells empty. */
const failureRow = ({ job, file, test, error }) => `| ${[job, file === "" ? "" : `\`${file}\``, cell(test), cell(error)].map((text) => (text === "" ? "" : `${text} `)).join("| ")}|`;

/** A journey file's path from the repository root, whichever checkout ran it. */
function journeyPath(path) {
  const normal = path.replaceAll("\\", "/");
  return /(?:^|\/)(journeys\/.*)$/u.exec(normal)?.[1] ?? normal;
}

/**
 * The tests of vitest's JSON report (file, title, full name, status and first failure message), and its files that
 * failed with no failed test: a file that did not load; one whose set-up (`beforeAll`) threw, after which vitest
 * reports each of its tests skipped; or one whose teardown (`afterAll`) threw after its tests passed. Its `message`
 * holds the error only for a load failure or a file-level hook; for a `describe`'s hook it is empty, and the error is
 * only in the run's log.
 */
function readReport(report) {
  const tests = [];
  const setUpFailed = [];
  for (const file of report.testResults ?? []) {
    const path = journeyPath(file.name);
    const results = file.assertionResults ?? [];
    for (const result of results) tests.push({ file: path, title: result.title ?? "", name: result.fullName ?? result.title, status: result.status, failure: result.failureMessages?.[0] ?? "" });
    if (file.status === "failed" && !results.some((result) => result.status === "failed")) {
      const suites = results.map((result) => ({ suite: (result.ancestorTitles ?? []).join(" > "), ran: result.status === "passed" }));
      setUpFailed.push({ file: path, loaded: results.length > 0, tests: suites, message: file.message ?? "" });
    }
  }
  return { tests, setUpFailed, success: report.success !== false, ran: (report.numPassedTests ?? 0) + (report.numFailedTests ?? 0) };
}

/**
 * The failed suites the run's log names, by file: each "FAIL <file> > <suite>" (or "FAIL <file> [ <file> ]" for the
 * file itself) of vitest's "Failed Suites" section, with the first line of the error under it.
 */
function readFailedSuites(log) {
  const lines = log.replace(TERMINAL_STYLE, "").split(/\r?\n/u);
  const suites = new Map();
  for (const [index, line] of lines.entries()) {
    const match = /^\s*FAIL\s+(\S+)\s*(?:>\s*(.*?)|\[.*\])?\s*$/u.exec(line);
    if (match === null) continue;
    const file = journeyPath(match[1]);
    const error = lines.slice(index + 1).find((next) => next.trim() !== "")?.trim() ?? "";
    suites.set(file, [...(suites.get(file) ?? []), { suite: match[2] ?? "", error }]);
  }
  return suites;
}

/** The agent journeys a run's log says were retried, named as vitest's JSON report names them, with the first failure. */
function readRetries(log) {
  const retried = [];
  for (const line of log.split(/\r?\n/u)) {
    const match = RETRIED.exec(line.trim());
    if (match !== null) retried.push({ name: unescapeAnnotation(match[1]).split(" > ").join(" "), failure: firstLine(unescapeAnnotation(match[2])) });
  }
  return retried;
}

/** One job's results (vitest's report and the run's log), or undefined when the job wrote no report. */
function readJob(results, job) {
  const folder = join(results, `journeys-results-${job}`);
  if (!existsSync(join(folder, "results.json"))) return undefined;
  const logPath = join(folder, "journeys.log");
  const log = existsSync(logPath) ? readFileSync(logPath, "utf8") : "";
  return { ...readReport(JSON.parse(readFileSync(join(folder, "results.json"), "utf8"))), retried: readRetries(log), failedSuites: readFailedSuites(log) };
}

/** Files a failed test under `part` as a failure. */
function addFailure(part, job, test) {
  part.failures.push({ job, file: test.file, test: test.name, error: firstLine(test.failure) });
}

/**
 * Files under `part` a file that failed with no failed test, one row per failed suite the log names (the test column
 * names what failed: its set-up, or the file's load), each counted as a failure. The error is the report's message, or
 * the log's; when neither has it, the row says where to look.
 */
function addSetUpFailure(part, job, failed, suites) {
  const named = suites.length > 0 ? suites : [{ suite: "", error: "" }];
  for (const { suite, error } of named) {
    const why = firstLine(failed.message) || firstLine(error) || "the error is in the job's log";
    part.failures.push({ job, file: failed.file, test: setUpWhat(failed, suite), error: why });
  }
}

/** What failed in a file with no failed test: its load, a suite's set-up, or a suite's teardown. */
function setUpWhat(failed, suite) {
  if (!failed.loaded) return "the file did not load";
  const where = suite === "" ? "" : ` in ${suite}`;
  // The suite's own tests (every test, when the log names no suite): skipped after a failed set-up, run before a failed
  // teardown. Some of each, with no suite to tell them apart, is a hook of one or the other.
  const own = failed.tests.filter((test) => suite === "" || test.suite === suite || test.suite.startsWith(`${suite} > `));
  if (own.every((test) => !test.ran)) return `set-up failed (beforeAll)${where}, so its tests did not run`;
  if (own.every((test) => test.ran)) return `teardown failed (afterAll)${where}, after its tests passed`;
  return `a set-up or teardown hook failed${where}, so some of its tests did not run`;
}

/**
 * The failure of a job whose vitest failed with no failure to show for it, an error outside every test or no journey
 * run at all; undefined when the job has a failure, or vitest did not fail.
 */
function unexplainedFailure(job, read, part) {
  if (part.failures.length > 0 || (read.success && read.ran > 0)) return undefined;
  return { job, file: "", test: "", error: `${read.ran === 0 ? "no journey ran: every one was skipped" : "vitest failed outside any test (an unhandled error)"}; see the job's log` };
}

/**
 * A job's part of the summary: passed count, failures (each its job, journey file, test and error's first line), retries
 * that passed, and no report.
 */
function summarizeJob(job, read) {
  const part = { passed: 0, failures: [], retriedPasses: [], unreported: [] };
  if (read === undefined) {
    part.unreported.push({ job, file: "", test: "", error: "no results: the job ended before the journeys wrote their report; see its log" });
    return part;
  }
  const passed = read.tests.filter((test) => test.status === "passed");
  part.passed = passed.length;
  for (const test of read.tests.filter((one) => one.status === "failed")) addFailure(part, job, test);
  for (const failed of read.setUpFailed) addSetUpFailure(part, job, failed, read.failedSuites.get(failed.file) ?? []);
  part.failures.push(...[unexplainedFailure(job, read, part)].filter((failure) => failure !== undefined));
  const passedNames = new Set(passed.map((test) => test.name));
  for (const retry of read.retried.filter((one) => passedNames.has(one.name))) part.retriedPasses.push(`- ${job}: ${retry.name} (first attempt: ${retry.failure})`);
  return part;
}

/** The packs the candidate set left out, and why, from its `candidate-set.json`; a line saying so when it cannot be read. */
function leftOutLines(setPath) {
  if (setPath === undefined) return [];
  try {
    return Object.entries(JSON.parse(readFileSync(setPath, "utf8")).leftOut ?? {}).sort(([a], [b]) => a.localeCompare(b)).map(([name, reason]) => `- ${name}: ${reason}`);
  } catch (error) {
    return [`- the candidate set could not be read: ${firstLine(error instanceof Error ? error.message : String(error))}`];
  }
}

/** A heading and its lines, or nothing when it has none. */
const section = (heading, lines) => (lines.length === 0 ? [] : ["", `### ${heading}`, "", ...lines]);

/** The summary's first line: the passed count, the failed count, and the jobs that wrote no report. */
export function countsLine(passed, failed, unreported) {
  const counts = [`**${passed} passed**`, failed === 0 ? "none failed" : `${failed} failed`];
  if (unreported > 0) counts.push(`${unreported} ${unreported === 1 ? "job" : "jobs"} wrote no results`);
  return `${counts.join(", ")}.`;
}

/** The summary's Markdown from a run's results ({@link summarizeRun}): the counts, then only what needs a person's attention. */
function renderSummary(run, runUrl, leftOut, recorded) {
  const failed = run.failures.length;
  const unreported = run.unreported.length;
  const failures = [...run.failures, ...run.unreported].map(failureRow);
  const table = failures.length === 0 ? [] : ["| Job | Journey | Test | Error |", "|---|---|---|---|", ...failures];
  const link = failed + unreported > 0 && runUrl ? ["", `Each job's kept sandboxes (their \`artifacts\` folders) are in the run's artifacts: ${runUrl}`] : [];
  return [
    "## Release journeys",
    "",
    countsLine(run.passed, failed, unreported),
    ...(recorded === undefined || recorded === "success" ? [] : ["", `**No pass was recorded** (the record job: ${recorded}), so no promotion counts this run.`]),
    ...section("Failures", table),
    ...section("Agent journeys that passed on retry", run.retriedPasses),
    ...section("Packs left out of the candidate set, so not tested", leftOut),
    ...link,
  ].join("\n");
}

/** A job's part of the summary; a report it cannot read (a truncated file, say) is a failure naming why, never a throw. */
function summarizeJobSafely(results, job) {
  try {
    return summarizeJob(job, readJob(results, job));
  } catch (error) {
    const part = summarizeJob(job, undefined);
    part.unreported = [{ job, file: "", test: "", error: `its results could not be read: ${firstLine(error instanceof Error ? error.message : String(error))}` }];
    return part;
  }
}

/**
 * A run's results, from each of `jobs`' folder `journeys-results-<job>` under `results`: the passed count; `failures`
 * and `unreported` (a job that wrote no report it could read), each `{ job, file, test, error }` with `file` and `test`
 * empty when the failure is of no one journey or test; and the agent journeys that passed only on their retry. It never
 * throws.
 */
export function summarizeRun(results, jobs) {
  const parts = jobs.map((job) => summarizeJobSafely(results, job));
  const all = (key) => parts.flatMap((part) => part[key]);
  return { passed: parts.reduce((sum, part) => sum + part.passed, 0), failures: all("failures"), unreported: all("unreported"), retriedPasses: all("retriedPasses") };
}

// The summary never fails its job: the recording run must conclude successfully for its pass to count, so a summary
// that threw would block a promotion whose journeys passed. Anything it cannot read is named in the summary instead.
function summaryCommand(argv, io) {
  const found = options(argv, ["results", "jobs", "set", "run-url", "recorded"]);
  const results = resolvePath(io.cwd, required(found, "results"));
  const jobs = required(found, "jobs").split(",").map((job) => job.trim()).filter((job) => job !== "");
  try {
    io.print(renderSummary(summarizeRun(results, jobs), found["run-url"], leftOutLines(found.set === undefined ? undefined : resolvePath(io.cwd, found.set)), found.recorded));
  } catch (error) {
    io.print(`## Release journeys\n\nThe summary could not be written: ${error instanceof Error ? error.message : String(error)}. Each job's log and its \`journeys-results-*\` artifact hold the results.`);
  }
  return 0;
}

/** `bytes` with each of `secrets` replaced by `***`, or undefined when none occurs. */
function blanked(bytes, secrets) {
  let text = bytes.toString("latin1");
  let changed = false;
  for (const secret of secrets) {
    if (!text.includes(secret)) continue;
    text = text.replaceAll(secret, "***");
    changed = true;
  }
  return changed ? Buffer.from(text, "latin1") : undefined;
}

/** The files under `folder`, at any depth. */
function filesUnder(folder) {
  if (!existsSync(folder)) return [];
  return readdirSync(folder, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile()).map((entry) => join(entry.parentPath, entry.name));
}

function redactCommand(argv, io) {
  const found = options(argv, ["folder", "variables"]);
  const folder = resolvePath(io.cwd, required(found, "folder"));
  // A value this short would blank ordinary text; no provider key is. Compared as latin1, so any file's bytes survive.
  const names = required(found, "variables").split(",").map((name) => name.trim());
  const secrets = names.map((name) => io.env[name] ?? "").filter((value) => value.length >= 8).map((value) => Buffer.from(value, "utf8").toString("latin1"));
  let files = 0;
  for (const path of secrets.length === 0 ? [] : filesUnder(folder)) {
    const replaced = blanked(readFileSync(path), secrets);
    if (replaced === undefined) continue;
    writeFileSync(path, replaced);
    files += 1;
  }
  if (files > 0) io.print(`::warning::Blanked a provider key in ${files} file(s) under ${folder} before the upload.`);
  return 0;
}

const COMMANDS = { resolve: resolveCommand, check: checkCommand, canary: canaryCommand, "packs-canary": packsCanaryCommand, summary: summaryCommand, redact: redactCommand, ran: ranCommand };

/**
 * Runs `argv` (the command and its options) and answers the exit code. `io` stands in for npm (`view`), main's list of
 * published packs (`packNames`), the GitHub API (`fetch`), the environment, the repository root whose packs/ names a
 * promotion's pack ids, the working folder and the output, so the tests reach no network.
 */
export async function main(argv, io = {}) {
  const resolved = {
    view: io.view ?? npmView,
    packNames: io.packNames,
    fetch: io.fetch ?? globalThis.fetch,
    env: io.env ?? process.env,
    root: io.root,
    npm: io.npm ?? { readPublishedVersions: readPublishedVersionsOrNone, readPublishedManifest: readPublishedManifestOrNone },
    git: io.git ?? ((args) => execFileSync("git", args, { cwd: io.root ?? REPOSITORY_ROOT, encoding: "utf8", maxBuffer: 64 * 1024 * 1024, stdio: ["ignore", "pipe", "pipe"] })),
    cwd: io.cwd ?? process.cwd(),
    print: io.print ?? ((line) => console.log(line)),
  };
  const [command, ...rest] = argv;
  try {
    if (!Object.hasOwn(COMMANDS, command ?? "")) throw new UsageError(command === undefined ? "a command is required" : `unknown command ${command}`);
    return await COMMANDS[command](rest, resolved);
  } catch (error) {
    if (!(error instanceof UsageError)) throw error;
    resolved.print(`${error.message}\n${USAGE}`);
    return 2;
  }
}

if (process.argv[1] !== undefined && resolvePath(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = await main(process.argv.slice(2));
}
