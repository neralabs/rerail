// The Release pull request's merge guard (docs/release.md, "Release pull request"): CI's `lint` job runs this on the
// pull request's head, so the required check `CI result` fails until release prep's commit, which Reviewer's task
// workflow writes as neralabs-reviewer's bot, sits on top of the Release commit neralabs-ci's bot writes, each written
// and committed by its bot. A person's commit, a bot commit a person amended, a bare Release commit and a rebuilt
// branch all fail it alike.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { commitLine, COMMITS_FORMAT, PREP_BOT, RELEASE_BOT, releaseCommits } from "./rules.mjs";

const NEXT_STEP = "Run the release-prep workflow (`gh workflow run release-prep.yml`), or wait for it after the rebuild.";

/**
 * What the head commit is, in a sentence, from the first line of `git log -2 --format=COMMITS_FORMAT <head>`: its
 * author, and its committer when that is someone else.
 */
function describeHead(log) {
  const { sha, author, committer, subject } = commitLine(log.split("\n").find((line) => line !== "") ?? "");
  return `${sha.slice(0, 10)} "${subject}" by ${author}${committer === author ? "" : `, committed by ${committer}`}`;
}

/**
 * Why the Release pull request may not merge yet, from `git log -2 --format=COMMITS_FORMAT <head>`, or null when its
 * head is Reviewer's bot's `Release prep through <sha>` commit directly on top of neralabs-ci's bot's `Release` commit,
 * each written and committed by its bot.
 */
export function guardRefusal(log) {
  const commits = releaseCommits(log, RELEASE_BOT, PREP_BOT);
  if (commits.kind === "release" && commits.head !== commits.release) return null;
  return `The Release pull request has no release-prep commit on top; its head is ${describeHead(log)}. ${NEXT_STEP}`;
}

/* v8 ignore start -- the CLI is a thin shell over guardRefusal, run by CI's lint job. */
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const head = process.argv[2];
  if (head === undefined) throw new Error("usage: node scripts/release/prep/guard.mjs <head-sha>");
  const refusal = guardRefusal(execFileSync("git", ["log", "-2", `--format=${COMMITS_FORMAT}`, head], { encoding: "utf8" }));
  if (refusal !== null) {
    process.stderr.write(`${refusal}\n`);
    process.exit(1);
  }
}
/* v8 ignore stop */
