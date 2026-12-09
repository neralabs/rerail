#!/usr/bin/env node
// The consumer canaries (docs/release-canaries.md): before a promotion, each consumer repository runs its own test
// workflow on the release candidate set, and the result is shown where the promotion is approved. It never blocks the
// promotion: a consumer may need to catch up with a deliberate breaking change.
//
// The consumers are the repository variable RERAIL_CANARY_CONSUMERS, a JSON array of
// `{ "label", "repository": "<owner>/<name>", "workflow", "ref" }`. This repository is public and a consumer may be
// private, so nothing this writes where anyone can read it (the run summary, the log, the artifact) names a consumer's
// repository or links to its run: a line gives the consumer's label and the request id, which a member finds in the
// consumer's Actions as the run `rerail canary <request id>`.
//
//   run --set <candidate-set.json> --out <canaries.json>
//     Starts each consumer's canary workflow on the set (`gh workflow run`, with GH_TOKEN), finds the run it started by
//     its name within 2 minutes, waits up to 45 minutes for it, downloads its `rerail-canary` artifact and judges it:
//     passed, failed, or no result, with the reason. Prints the summary in Markdown, writes it with the set and hash to
//     <canaries.json> (the artifact `journeys-canaries-<hash>`), and exits 0 whatever the results.
//   repositories
//     The consumers' repository names without the owner, comma-separated, for the GitHub App token's `repositories`.
//   show --core <version|next|latest>
//     Resolves the candidate set now and prints the newest canary results for it, from a run whose pass record
//     journeys-record.mjs would accept, or that there are none. Exits 0 whatever it finds.
import { existsSync, readFileSync } from "node:fs";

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
  const consumers = JSON.parse(json);
  if (!Array.isArray(consumers)) throw new Error("RERAIL_CANARY_CONSUMERS must be a JSON array of consumers");
  const problem = consumers.map(consumerProblem).find((found) => found !== undefined);
  if (problem !== undefined) throw new Error(`RERAIL_CANARY_CONSUMERS: ${problem}`);
  return consumers.map(({ label, repository, workflow, ref }) => ({ label, repository, workflow, ref }));
}

/** Why a parsed result.json is not one, or undefined. */
function resultProblem(parsed) {
  if (!nonEmpty(parsed?.core)) return "no core";
  const { packs } = parsed;
  return typeof packs === "object" && packs !== null && !Array.isArray(packs) ? undefined : "packs is not an object";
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
    if (!(name in set.packs)) return `ran ${name}, which the candidate set does not hold`;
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

/** The run summary's section: one line per consumer, by label, with no repository and no link (this repository is public). */
export function canarySummary(entries, hash) {
  const lines = ["### Consumer canaries", "", `Informational: they never block a promotion. Candidate set \`${hash}\`.`, ""];
  if (entries.length === 0) lines.push("No consumers are configured (RERAIL_CANARY_CONSUMERS).");
  for (const { label, requestId, verdict: { result, reason } } of entries) {
    lines.push(`- **${label}**: ${result}${reason === "" ? "" : ` — ${reason}`} (run \`rerail canary ${requestId}\`)`);
  }
  return `${lines.join("\n")}\n`;
}
