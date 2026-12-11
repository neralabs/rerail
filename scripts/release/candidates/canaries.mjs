#!/usr/bin/env node
// The consumer canaries (docs/release-canaries.md): before a promotion, each consumer repository runs its own test
// workflow on the release candidate set, and the result is shown where the promotion is approved. It never blocks the
// promotion: a consumer may need to catch up with a deliberate breaking change.
//
// The consumers are the repository secret RERAIL_CANARY_CONSUMERS, a JSON array of
// `{ "label", "repository": "<owner>/<name>", "workflow", "ref" }`: a secret, not a variable, because a step's
// environment is printed in its log and only a secret is masked there. This repository is public and a consumer may be
// private, so nothing this writes where anyone can read it (the run summary, the log, the artifact) names a consumer's
// repository or links to its run: a line gives the consumer's label and the request id, which a member finds in the
// consumer's Actions as the run `rerail canary <request id>`.
//
//   repositories
//     Masks each consumer's repository and name in the log (`::add-mask::`), then writes `repositories=<name,...>` to
//     GITHUB_OUTPUT: the repositories the release App's token is limited to, so it can start no other repository's
//     workflows. Writes none when no consumer is configured, the list is not valid, or a consumer is not in
//     GITHUB_REPOSITORY_OWNER's repositories.
//   run --set <candidate-set.json> --out <canaries.json>
//     Starts each consumer's canary workflow on the set (`gh workflow run`, with GH_TOKEN), finds the run it started by
//     its name within 2 minutes, waits up to 45 minutes for it, downloads its `rerail-canary` artifact and judges it:
//     passed, failed, or no result, with the reason. Prints the summary in Markdown, writes it with the set and hash to
//     <canaries.json> (the artifact `journeys-canaries-<hash>`), and exits 0 whatever the results.
//   show --core <version|next|latest>
//     Resolves the candidate set now and prints the newest canary results for it, from a run whose pass record
//     journeys-record.mjs would accept, or that there are none. Exits 0 whatever it finds.
import { execFile } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";
import { candidateSetHash, npmView, resolveCandidateSet } from "./candidate-set.mjs";
import { findRecord } from "./journeys-record.mjs";

/** How long a started run may take to be listed, how long it may run, and how often each is asked. */
const FIND_MS = 2 * 60_000;
const RUN_MS = 45 * 60_000;
const POLL_MS = 15_000;

/** The artifact a consumer's canary run uploads, holding `result.json`. */
export const CONSUMER_ARTIFACT = "rerail-canary";

/** The artifact a release run uploads with the canary results for the set whose hash is `hash`. */
export function canaryArtifactName(hash) {
  return `journeys-canaries-${hash}`;
}

const REPOSITORY = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/u;

const nonEmpty = (value) => typeof value === "string" && value !== "";

/** Why one entry of RERAIL_CANARY_CONSUMERS is not a consumer, or undefined. */
function consumerProblem(consumer, index) {
  const name = nonEmpty(consumer?.label) ? consumer.label : `entry ${index}`;
  const missing = ["label", "repository", "workflow", "ref"].find((field) => !nonEmpty(consumer?.[field]));
  if (missing !== undefined) return `${name} has no ${missing}`;
  return REPOSITORY.test(consumer.repository) ? undefined : `${name}'s repository must be owner/name`;
}

/** The consumers RERAIL_CANARY_CONSUMERS lists; throws naming the first entry that is not one. */
export function parseConsumers(json) {
  let consumers;
  try {
    consumers = JSON.parse(json);
  } catch {
    // JSON.parse's message quotes the text around the fault: a part of a secret, which the log does not mask.
    throw new Error("RERAIL_CANARY_CONSUMERS is not valid JSON");
  }
  if (!Array.isArray(consumers)) throw new Error("RERAIL_CANARY_CONSUMERS must be a JSON array of consumers");
  const problem = consumers.map(consumerProblem).find((found) => found !== undefined);
  if (problem !== undefined) throw new Error(`RERAIL_CANARY_CONSUMERS: ${problem}`);
  return consumers.map(({ label, repository, workflow, ref }) => ({ label, repository, workflow, ref }));
}

/** A version as npm and run-agent.mjs take one: nothing that could write Markdown into the summary. */
const VERSION = /^[0-9A-Za-z.+-]+$/u;
/** An npm package name, scoped or not. */
const PACKAGE_NAME = /^(@[a-z0-9-~][a-z0-9-._~]*\/)?[a-z0-9-~][a-z0-9-._~]*$/u;

/**
 * Why a parsed result.json is not one, or undefined. Its versions and pack names go into the reason the summary prints
 * where the promotion is approved, so each must have the shape of one.
 */
function resultProblem(parsed) {
  if (!nonEmpty(parsed?.core)) return "no core";
  if (!VERSION.test(parsed.core)) return "core is not a version";
  const { packs } = parsed;
  if (typeof packs !== "object" || packs === null || Array.isArray(packs)) return "packs is not an object";
  for (const [name, version] of Object.entries(packs)) {
    if (!PACKAGE_NAME.test(name)) return "a pack name is not a package name";
    if (typeof version !== "string" || !VERSION.test(version)) return "a pack version is not a version";
  }
  return undefined;
}

/** A consumer's `result.json`: the versions its run installed, or why it cannot be read. */
export function readResult(path) {
  let parsed;
  try {
    parsed = JSON.parse(readFileSync(path, "utf8"));
  } catch {
    return { problem: `unreadable result.json: ${existsSync(path) ? "not JSON" : "the artifact holds none"}` };
  }
  const problem = resultProblem(parsed);
  return problem === undefined ? { result: { core: parsed.core, packs: parsed.packs } } : { problem: `unreadable result.json: ${problem}` };
}

/** Why the versions a consumer ran are not the candidate set's, or undefined. */
function versionProblem(set, { core, packs }) {
  if (core !== set.core) return `ran core ${core}, not the candidate ${set.core}`;
  for (const [name, version] of Object.entries(packs)) {
    if (!Object.hasOwn(set.packs, name)) return `ran ${name}, which the candidate set does not hold`;
    if (set.packs[name] !== version) return `ran ${name} ${version}, not the candidate's ${set.packs[name]}`;
  }
  return undefined;
}

/**
 * Judges one consumer's canary run against the candidate set. `run` is undefined when no run was found or finished, and
 * `missing` says why; `read` is what readResult gave for its artifact. A consumer may install only some of the set's
 * packs; each it reports must be one the set holds, at the set's version.
 */
export function verdict(set, run, read, missing = "no run") {
  if (run === undefined) return { result: "no result", reason: missing };
  if (run.conclusion !== "success") return { result: "failed", reason: `its run concluded ${run.conclusion}` };
  if (read.result === undefined) return { result: "no result", reason: read.problem ?? "unreadable result.json" };
  const problem = versionProblem(set, read.result);
  return problem === undefined ? { result: "passed", reason: "" } : { result: "failed", reason: problem };
}

/**
 * The run summary's section: one line per consumer, by label, with no repository and no link (this repository is public).
 * `problem` is why no canary ran, when the consumer list could not be used.
 */
export function canarySummary(entries, hash, problem) {
  const lines = ["### Consumer canaries", "", `Informational: they never block a promotion. Candidate set \`${hash}\`.`, ""];
  if (problem !== undefined) lines.push(`No canary ran: ${problem}.`);
  else if (entries.length === 0) lines.push("No consumers are configured (RERAIL_CANARY_CONSUMERS).");
  for (const { label, requestId, verdict: { result, reason } } of entries) {
    lines.push(`- **${label}**: ${result}${reason === "" ? "" : ` — ${reason}`} (run \`rerail canary ${requestId}\`)`);
  }
  return `${lines.join("\n")}\n`;
}

const firstLine = (text) => String(text ?? "").split(/\r?\n/u).find((line) => line.trim() !== "")?.trim() ?? "";

/**
 * `text` with any GitHub address, the consumer's repository and its name replaced by the consumer's label, so a reason
 * taken from `gh`'s output names no consumer where anyone can read it.
 */
export function redact(text, consumer) {
  const name = consumer.repository.split("/")[1];
  return String(text)
    .replace(/https?:\/\/[^\s)]*github\.com\/[^\s)]*/gu, consumer.label)
    .replaceAll(consumer.repository, consumer.label)
    .replaceAll(name, consumer.label);
}

/** `gh` as the process runs it: never throws, answers the exit code and both streams. */
function ghProcess(args) {
  return new Promise((resolve) => {
    execFile("gh", args, { maxBuffer: 16 * 1024 * 1024 }, (error, stdout, stderr) => {
      resolve({ code: error ? (typeof error.code === "number" ? error.code : 1) : 0, stdout, stderr });
    });
  });
}

/** The `gh` calls a canary run needs, each against the consumer's repository. */
export function createGh(exec = ghProcess) {
  const json = async (args) => {
    const answer = await exec(args);
    if (answer.code !== 0) throw new Error(firstLine(answer.stderr) || `gh exited ${answer.code}`);
    return JSON.parse(answer.stdout);
  };
  return {
    start: (consumer, inputs) =>
      exec(["workflow", "run", consumer.workflow, "-R", consumer.repository, "--ref", consumer.ref, ...Object.entries(inputs).flatMap(([key, value]) => ["-f", `${key}=${value}`])]),
    list: (consumer) =>
      json(["run", "list", "-R", consumer.repository, "--workflow", consumer.workflow, "--event", "workflow_dispatch", "--limit", "20", "--json", "databaseId,displayTitle,url"]),
    view: (consumer, id) => json(["run", "view", String(id), "-R", consumer.repository, "--json", "status,conclusion,url"]),
    download: (consumer, id, dir) => exec(["run", "download", String(id), "-R", consumer.repository, "-n", CONSUMER_ARTIFACT, "-D", dir]),
  };
}

/** How many `gh` calls in a row may fail while waiting, as GitHub's API answers 502 now and then, before it gives up. */
const MOST_FAILED_CALLS = 5;

/** What `ask` answered, or undefined when it threw and fewer than MOST_FAILED_CALLS calls in a row have. */
async function askOnce(ask, failures) {
  try {
    const answer = await ask();
    failures.count = 0;
    return answer;
  } catch (error) {
    failures.count += 1;
    if (failures.count >= MOST_FAILED_CALLS) throw error;
    return undefined;
  }
}

/** Asks until it answers something other than undefined, or the clock passes `deadline`: then undefined. */
async function poll(clock, deadline, ask) {
  const failures = { count: 0 };
  for (;;) {
    const answer = await askOnce(ask, failures);
    if (answer !== undefined || clock.now() >= deadline) return answer;
    await clock.sleep(POLL_MS);
  }
}

function startProblem(stderr) {
  const line = firstLine(stderr);
  return /could not find any workflows|HTTP 404/u.test(line) ? `no canary workflow (gh: ${line})` : `could not start its canary workflow (gh: ${line})`;
}

/** The result.json a successful run uploaded, or why there is none. */
async function downloadResult(consumer, id, gh, dir) {
  mkdirSync(dir, { recursive: true });
  const got = await gh.download(consumer, id, dir);
  if (got.code !== 0) return { problem: `no rerail-canary artifact (gh: ${firstLine(got.stderr)})` };
  return readResult(join(dir, "result.json"));
}

/** Starts one consumer's canary run, finds it by its name, waits for it and judges it. */
async function judgeRun(consumer, requestId, { set, gh, clock, runUrl, scratch }) {
  const began = clock.now();
  const started = await gh.start(consumer, { core: set.core, packs: JSON.stringify(set.packs), request_id: requestId, rerail_run: runUrl });
  if (started.code !== 0) return verdict(set, undefined, {}, startProblem(started.stderr));
  const name = `rerail canary ${requestId}`;
  const listed = await poll(clock, began + FIND_MS, async () => (await gh.list(consumer)).find((run) => run.displayTitle === name));
  if (listed === undefined) return verdict(set, undefined, {}, "not found within 2 minutes");
  const run = await poll(clock, began + RUN_MS, async () => {
    const viewed = await gh.view(consumer, listed.databaseId);
    return viewed.status === "completed" ? viewed : undefined;
  });
  if (run === undefined) return verdict(set, undefined, {}, "timed out after 45 minutes");
  if (run.conclusion !== "success") return verdict(set, run, {});
  return verdict(set, run, await downloadResult(consumer, listed.databaseId, gh, join(scratch, requestId)));
}

/**
 * Runs every consumer's canary at once and judges each: `[{ label, requestId, verdict }]`, in the consumers' order. One
 * consumer's failure never loses another's result, and no reason names a consumer's repository.
 */
export function runCanaries(context) {
  return Promise.all(
    context.consumers.map(async (consumer, index) => {
      const requestId = context.requestId(index);
      let judged;
      try {
        judged = await judgeRun(consumer, requestId, context);
      } catch (error) {
        judged = { result: "no result", reason: `could not follow its run (${firstLine(error.message)})` };
      }
      return { label: consumer.label, requestId, verdict: { ...judged, reason: redact(judged.reason, consumer) } };
    }),
  );
}

/** A canary run's request id: unique per run and attempt, so a re-run never finds an earlier attempt's run. */
export function requestIdOf(env, index) {
  return `${env.GITHUB_RUN_ID ?? "local"}-${env.GITHUB_RUN_ATTEMPT ?? "1"}-${index}`;
}

const USAGE = [
  "usage: node scripts/release/candidates/canaries.mjs repositories",
  "       node scripts/release/candidates/canaries.mjs run --set <candidate-set.json> --out <canaries.json>",
  "       node scripts/release/candidates/canaries.mjs show --core <version|next|latest>",
].join("\n");

class UsageError extends Error {}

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

/** `options`, each of them required. */
function requiredOptions(argv, names) {
  const found = options(argv, names);
  const missing = names.find((name) => found[name] === undefined);
  if (missing !== undefined) throw new UsageError(`--${missing} is required`);
  return found;
}

/**
 * The consumers the secret lists, or why it lists none this run can start: `{ consumers, problem }`. `repositories` and
 * `run` share it, so a list the App token cannot reach (a consumer of another owner) starts nothing, and says why.
 */
function consumersOf(env) {
  if (!nonEmpty(env.RERAIL_CANARY_CONSUMERS)) return { consumers: [] };
  let consumers;
  try {
    consumers = parseConsumers(env.RERAIL_CANARY_CONSUMERS);
  } catch (error) {
    return { consumers: [], problem: error.message };
  }
  const problem = ownerProblem(consumers, env.GITHUB_REPOSITORY_OWNER ?? "")
    // journeys.yml's token step, which may fail without failing the job (`continue-on-error`).
    ?? (env.RERAIL_CANARY_TOKEN_OUTCOME === "failure" ? "the App token for the consumers could not be made" : undefined);
  return problem === undefined ? { consumers } : { consumers: [], problem };
}

const runUrlOf = (env) => (env.GITHUB_RUN_ID ? `${env.GITHUB_SERVER_URL ?? "https://github.com"}/${env.GITHUB_REPOSITORY}/actions/runs/${env.GITHUB_RUN_ID}` : "");

async function runCommand(argv, io) {
  const found = requiredOptions(argv, ["set", "out"]);
  const { hash, ...set } = JSON.parse(readFileSync(resolvePath(io.cwd, found.set), "utf8"));
  const { consumers, problem } = consumersOf(io.env);
  const entries = await runCanaries({
    set,
    hash,
    consumers,
    gh: createGh(io.exec),
    clock: io.clock,
    requestId: (index) => requestIdOf(io.env, index),
    runUrl: runUrlOf(io.env),
    scratch: mkdtempSync(join(tmpdir(), "rerail-canaries-")),
  });
  writeFileSync(resolvePath(io.cwd, found.out), `${JSON.stringify({ hash, set: { core: set.core, packs: set.packs }, entries, problem }, null, 2)}\n`);
  io.print(canarySummary(entries, hash, problem));
  return 0;
}

/**
 * Why `consumers` cannot share one App token, minted for `owner`: the first consumer in another owner's repository,
 * by its label, or undefined.
 */
function ownerProblem(consumers, owner) {
  const other = consumers.find((consumer) => consumer.repository.split("/")[0].toLowerCase() !== owner.toLowerCase());
  return other === undefined ? undefined : `${other.label}'s repository is not ${owner}'s`;
}

/**
 * Masks each consumer's repository and name in the log, then writes `repositories=<name,...>` to GITHUB_OUTPUT: the
 * repositories the App token is limited to. Writes none, so no token is made, when none are configured or the list
 * cannot be used; says why, by label only.
 */
async function repositoriesCommand(argv, io) {
  if (argv.length > 0) throw new UsageError(`unknown argument ${argv[0]}`);
  const { consumers, problem } = consumersOf(io.env);
  if (problem !== undefined) io.print(`canaries: no token: ${problem}`);
  for (const { repository } of consumers) io.print(`::add-mask::${repository}\n::add-mask::${repository.split("/")[1]}`);
  const names = consumers.map(({ repository }) => repository.split("/")[1]);
  appendFileSync(io.env.GITHUB_OUTPUT, `repositories=${names.join(",")}\n`);
  return 0;
}

/** The summary of the canary results recorded for the candidate set of `core` as npm holds it now. */
async function summaryForSet(core, io) {
  const set = await resolveCandidateSet({ core }, io.view, io.packNames);
  const hash = candidateSetHash(set);
  const name = canaryArtifactName(hash);
  const { pass } = await io.findRecord(name, io);
  if (pass === undefined) return `### Consumer canaries\n\nNo canary result for this set (${hash}).\n`;
  const dir = mkdtempSync(join(tmpdir(), "rerail-canaries-"));
  const got = await (io.exec ?? ghProcess)(["run", "download", String(pass.workflow_run.id), "-R", io.env.GITHUB_REPOSITORY, "-n", name, "-D", dir]);
  if (got.code !== 0) throw new Error(`gh run download: ${firstLine(got.stderr)}`);
  const { entries, problem } = JSON.parse(readFileSync(join(dir, "canaries.json"), "utf8"));
  return canarySummary(entries, hash, problem);
}

async function showCommand(argv, io) {
  const { core } = requiredOptions(argv, ["core"]);
  try {
    io.print(await summaryForSet(core, io));
  } catch (error) {
    io.print(`### Consumer canaries\n\nCould not read the canary results: ${firstLine(error.message)}\n`);
  }
  return 0;
}

const COMMANDS = { repositories: repositoriesCommand, run: runCommand, show: showCommand };

const systemClock = { now: () => Date.now(), sleep: (ms) => new Promise((resolve) => setTimeout(resolve, ms)) };

export async function main(argv, io = {}) {
  const resolved = {
    env: io.env ?? process.env,
    cwd: io.cwd ?? process.cwd(),
    print: io.print ?? ((line) => console.log(line)),
    exec: io.exec,
    clock: io.clock ?? systemClock,
    view: io.view ?? npmView,
    packNames: io.packNames,
    fetch: io.fetch ?? globalThis.fetch,
    findRecord: io.findRecord ?? findRecord,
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
