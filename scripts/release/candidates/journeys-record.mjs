#!/usr/bin/env node
// The release journeys' pass record (docs/release.md, "Before promoting"). journeys.yml tests one candidate set (core,
// and each published pack at the version `rerail update --channel next` installs with it) and, when every journey
// passes, uploads that set as the artifact `journeys-pass-<hash>`. Both promotions read it back once approved:
//
//   resolve --core <version|next> [--out <file>]
//     Resolves the candidate set now, writes it with its hash to <file> (candidate-set.json), prints the hash, and,
//     in a workflow, sets the step outputs `hash` and `core` (core's version, `next` resolved). The packs are those
//     main publishes as origin holds it then, whichever checkout runs this, so every job and every rerun on main names
//     the same set for the same npm; a pack not on npm yet is left out, with that reason.
//   check --core <version|next>
//     Resolves the set now and looks up `journeys-pass-<hash>` (GET /repos/{owner}/{repo}/actions/artifacts), then
//     each record's run (GET .../actions/runs/{id}). Exits 0 when a record has not expired and its run is a push or
//     dispatch run of this repository's code, of journeys.yml, release.yml or release-packs.yml, that succeeded (or is
//     the run checking, whose promote job starts only once its journeys passed), on main or a release tag still at the
//     run's commit, with that commit on main and no tag named main. Any run can upload an artifact of any name, so no
//     other counts. With `--promote` (the packs' promote plan), it first refuses a pack promotion, other than a
//     put-back, to a version the set does not hold, since no pass covers it. Exits 1 otherwise, naming the set, its hash, why each record does not count and the
//     command that runs the journeys on it: a pass on another set is stale, since `next` moved after it ran. Exits 2
//     when the GitHub API cannot be read.
//   summary --results <folder> --lanes <lane,...> [--run-url <url>]
//     The run summary, in Markdown: the failures of each lane (one folder `journeys-results-<lane>` holding vitest's
//     JSON report `results.json` and the run's log `journeys.log`), a lane that wrote no report, each known bug whose
//     check found it fixed ("fixed: switch on"), each agent journey that passed only on its retry (from the
//     `Agent journey retried` annotations in the log), and the passed count. Passing tests are not listed. It never
//     fails: a report it cannot read is named in the summary.
//   ran --report <results.json>
//     Fails unless vitest's JSON report exists and says at least one journey ran (passed or failed): a job that ran
//     nothing, every journey skipped, must not count as passed.
//   redact --folder <folder> --variables <NAME,...>
//     Replaces the value of each named environment variable with `***` in every file under <folder>, before the agent
//     lanes upload their transcripts and logs: the repository is public, and an agent can print a key it was given.
//
// The set comes from candidate-set.mjs, the one implementation the journeys themselves resolve with. The GitHub API is
// read with GH_TOKEN (or GITHUB_TOKEN) for GITHUB_REPOSITORY (or GH_REPO), at GITHUB_API_URL when set.
//
//   node scripts/release/candidates/journeys-record.mjs resolve --core next --out candidate-set.json
//   node scripts/release/candidates/journeys-record.mjs check --core 0.2.3
import { appendFileSync, existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";
import { CORE_PACKAGE, candidateSetHash, npmView, resolveCandidateSet } from "./candidate-set.mjs";

/** The artifact a passing run uploads for the set whose hash is `hash`. */
export function passArtifactName(hash) {
  return `journeys-pass-${hash}`;
}

/** The command that runs the journeys on the candidate set of `core` as it stands, from main. */
export function rerunCommand(core) {
  return `gh workflow run journeys.yml --ref main -f core=${core}`;
}

const USAGE = [
  "usage: node scripts/release/candidates/journeys-record.mjs resolve --core <version|next> [--out <file>]",
  "       node scripts/release/candidates/journeys-record.mjs check --core <version|next> [--promote <plan JSON>]",
  "       node scripts/release/candidates/journeys-record.mjs summary --results <folder> --lanes <lane,...> [--run-url <url>]",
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
  const found = options(argv, ["core", "out"]);
  const set = await resolveCandidateSet({ core: required(found, "core") }, io.view, io.packNames);
  const hash = candidateSetHash(set);
  writeFileSync(resolvePath(io.cwd, found.out ?? "candidate-set.json"), `${JSON.stringify({ ...set, hash }, null, 2)}\n`);
  if (io.env.GITHUB_OUTPUT) appendFileSync(io.env.GITHUB_OUTPUT, `hash=${hash}\ncore=${set.core}\n`);
  io.print(hash);
  return 0;
}

/** The workflows whose runs record a pass: journeys.yml run by hand, or as release.yml and release-packs.yml call it. */
export const RECORDING_WORKFLOWS = [".github/workflows/journeys.yml", ".github/workflows/release.yml", ".github/workflows/release-packs.yml"];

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

/** The events of the runs that record a pass: release.yml's and release-packs.yml's, and journeys.yml run by hand. */
const RECORDING_EVENTS = ["push", "workflow_dispatch"];

/** Why `run` is not a successful run of the journeys' own workflows in this repository, or undefined when it is. */
function workflowRefusal(run, io) {
  if (run.head_repository?.full_name !== githubApi(io.env).repository) return `a run of ${run.head_repository?.full_name ?? "another repository"}'s code`;
  if (!RECORDING_EVENTS.includes(run.event)) return `a ${run.event} run`;
  if (!RECORDING_WORKFLOWS.includes(run.path)) return `a run of ${run.path}, which does not run the journeys`;
  if (run.conclusion !== "success" && String(run.id) !== io.env.GITHUB_RUN_ID) return `a run that did not succeed (${run.conclusion ?? run.status})`;
  return undefined;
}

/**
 * Why the workflow run `run` cannot have recorded a pass, or undefined when it can: a push or dispatch run of this
 * repository's code, of one of RECORDING_WORKFLOWS, that succeeded, on main or a release tag, at a commit on main. The
 * run checking is the exception to "succeeded": a release run's promote job starts only after its own journeys passed,
 * while the run itself still waits for approval.
 */
async function runRefusal(run, io) {
  const refusal = workflowRefusal(run, io) ?? (await refRefusal(run, io));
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
 * Each pack promotion in `promotions` (the packs' promote plan: `{ id, version, putBack }`) that moves `latest` to a
 * version the set does not hold: a pass vouches only for what it tested. A put-back needs no pass.
 */
function untestedPromotions(promotions, set, root) {
  const untested = [];
  for (const { id, version, putBack } of promotions) {
    if (putBack === true) continue;
    const name = JSON.parse(readFileSync(join(root, "packs", id, "package.json"), "utf8")).name;
    if (set.packs[name] !== version) untested.push(`${name} ${version}: the set holds ${set.packs[name] ?? "no version of it"}`);
  }
  return untested;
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

async function checkCommand(argv, io) {
  const found = options(argv, ["core", "promote"]);
  const core = required(found, "core");
  const promotions = promotionsOption(found.promote);
  const set = await resolveCandidateSet({ core }, io.view, io.packNames);
  const hash = candidateSetHash(set);
  const untested = untestedPromotions(promotions, set, io.root ?? REPOSITORY_ROOT);
  if (untested.length > 0) {
    io.print([`::error::This promotion moves versions the candidate set npm holds now (${hash}) does not hold, so no journeys pass covers them:`, ...untested.map((line) => `  ${line}`), describeSet(set)].join("\n"));
    return 1;
  }
  const name = passArtifactName(hash);
  let pass;
  try {
    const listed = await getJson(`actions/artifacts?name=${encodeURIComponent(name)}&per_page=100`, io);
    // Only the first 100 records are read; a pass beyond them fails closed, as a missing one.
    pass = await findPass((listed.artifacts ?? []).filter((artifact) => artifact.name === name), io);
  } catch (error) {
    if (!(error instanceof ApiError)) throw error;
    io.print(`::error::Reading the journeys' pass records failed: ${error.message}`);
    return 2;
  }
  if (pass.pass === undefined) {
    io.print(noPassMessage(hash, set, core, pass.refusals));
    return 1;
  }
  const server = io.env.GITHUB_SERVER_URL || "https://github.com";
  io.print(`The release journeys passed on this candidate set (${hash}):\n${describeSet(set)}\nRecorded by ${server}/${githubApi(io.env).repository}/actions/runs/${pass.pass.workflow_run.id}`);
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
const KNOWN_BUG_FIXED = /^(?:Error: )?(known bug #\d+|the known bug) no longer holds: its assertion passed/u;

const firstLine = (text) => String(text).split("\n").find((line) => line.trim() !== "")?.trim() ?? "";
/** A table cell's text: one line, with no pipe to end the cell early. */
const cell = (text) => text.replaceAll("|", "\\|");

/** A journey file's path from the repository root, whichever checkout ran it. */
function journeyPath(path) {
  const normal = path.replaceAll("\\", "/");
  return /(?:^|\/)(journeys\/.*)$/u.exec(normal)?.[1] ?? normal;
}

/** The tests of vitest's JSON report: file, name, status and first failure message; a file that did not load is one. */
function readTests(report) {
  const tests = [];
  for (const file of report.testResults ?? []) {
    const path = journeyPath(file.name);
    const results = file.assertionResults ?? [];
    for (const result of results) tests.push({ file: path, name: result.fullName ?? result.title, status: result.status, failure: result.failureMessages?.[0] ?? "" });
    if (results.length === 0 && file.status === "failed") tests.push({ file: path, name: "(the file did not load)", status: "failed", failure: file.message ?? "" });
  }
  return tests;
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

/** One lane's results (vitest's report and the run's log), or undefined when the lane wrote no report. */
function readLane(results, lane) {
  const folder = join(results, `journeys-results-${lane}`);
  if (!existsSync(join(folder, "results.json"))) return undefined;
  const log = join(folder, "journeys.log");
  return {
    tests: readTests(JSON.parse(readFileSync(join(folder, "results.json"), "utf8"))),
    retried: existsSync(log) ? readRetries(readFileSync(log, "utf8")) : [],
  };
}

/** Files a failed test under `part`: a known bug's check that found the bug fixed, or a failure. */
function addFailure(part, lane, test) {
  const bug = KNOWN_BUG_FIXED.exec(firstLine(test.failure));
  if (bug === null) part.failures.push(`| ${lane} | \`${test.file}\` | ${cell(test.name)} | ${cell(firstLine(test.failure))} |`);
  else part.fixed.push(`- fixed: switch on. ${lane}: \`${test.file}\` › ${test.name}: ${bug[1]} no longer reproduces. Make the check a plain test and take the issue out of \`KNOWN_BUGS\`.`);
}

/** A lane's part of the summary: passed count, failure rows, fixed known bugs, retries that passed, and no report. */
function summarizeLane(lane, read) {
  const part = { passed: 0, failures: [], fixed: [], retriedPasses: [], unreported: [] };
  if (read === undefined) {
    part.unreported.push(`| ${lane} | | | no results: the job ended before the journeys wrote their report; see its log |`);
    return part;
  }
  const passed = new Set(read.tests.filter((test) => test.status === "passed").map((test) => test.name));
  part.passed = read.tests.filter((test) => test.status === "passed").length;
  for (const test of read.tests.filter((one) => one.status === "failed")) addFailure(part, lane, test);
  for (const retry of read.retried.filter((one) => passed.has(one.name))) part.retriedPasses.push(`- ${lane}: ${retry.name} (first attempt: ${retry.failure})`);
  return part;
}

/** A heading and its lines, or nothing when it has none. */
const section = (heading, lines) => (lines.length === 0 ? [] : ["", `### ${heading}`, "", ...lines]);

/** The summary's first line: the passed count, the failed count, and the lanes that wrote no report. */
function countsLine(passed, failed, unreported) {
  const counts = [`**${passed} passed**`, failed === 0 ? "none failed" : `${failed} failed`];
  if (unreported > 0) counts.push(`${unreported} ${unreported === 1 ? "lane" : "lanes"} wrote no results`);
  return `${counts.join(", ")}.`;
}

/** The summary's Markdown from every lane's part: the counts, then only what needs a person's attention. */
function renderSummary(parts, runUrl) {
  const all = (key) => parts.flatMap((part) => part[key]);
  const failed = all("failures").length + all("fixed").length;
  const unreported = all("unreported").length;
  const failures = [...all("failures"), ...all("unreported")];
  const table = failures.length === 0 ? [] : ["| Lane | Journey | Test | Error |", "|---|---|---|---|", ...failures];
  const link = failed + unreported > 0 && runUrl ? ["", `Each lane's kept sandboxes (their \`artifacts\` folders) are in the run's artifacts: ${runUrl}`] : [];
  return [
    "## Release journeys",
    "",
    countsLine(parts.reduce((sum, part) => sum + part.passed, 0), failed, unreported),
    ...section("Failures", table),
    ...section("Known bugs fixed", all("fixed")),
    ...section("Agent journeys that passed on retry", all("retriedPasses")),
    ...link,
  ].join("\n");
}

/** A lane's part of the summary; a report it cannot read (a truncated file, say) is a row naming why, never a throw. */
function summarizeLaneSafely(results, lane) {
  try {
    return summarizeLane(lane, readLane(results, lane));
  } catch (error) {
    const part = summarizeLane(lane, undefined);
    part.unreported = [`| ${lane} | | | its results could not be read: ${cell(firstLine(error instanceof Error ? error.message : String(error)))} |`];
    return part;
  }
}

// The summary never fails its job: the recording run must conclude successfully for its pass to count, so a summary
// that threw would block a promotion whose journeys passed. Anything it cannot read is named in the summary instead.
function summaryCommand(argv, io) {
  const found = options(argv, ["results", "lanes", "run-url"]);
  const results = resolvePath(io.cwd, required(found, "results"));
  const lanes = required(found, "lanes").split(",").map((lane) => lane.trim()).filter((lane) => lane !== "");
  try {
    io.print(renderSummary(lanes.map((lane) => summarizeLaneSafely(results, lane)), found["run-url"]));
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

const COMMANDS = { resolve: resolveCommand, check: checkCommand, summary: summaryCommand, redact: redactCommand, ran: ranCommand };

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
