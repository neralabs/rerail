// The Release pull request's merge guard (docs/release.md, "Release pull request"): CI's `lint` job runs this on the
// pull request's head, so the required check `CI result` fails until the release-prep agent's commit sits on top of
// the bot's Release commit. A person's commit, a bare Release commit and a rebuilt branch all fail it alike.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { RELEASE_BOT, releaseCommits } from "./rules.mjs";

const NEXT_STEP = "Run the release-prep workflow (`gh workflow run release-prep.yml`), or wait for it after the rebuild.";

/** What the head commit is, in a sentence, from the first line of `git log -2 --format=%H%x09%P%x09%an%x09%s <head>`. */
function describeHead(log) {
  const [sha = "", , author = "", ...subject] = (log.split("\n").find((line) => line !== "") ?? "").split("\t");
  return `${sha.slice(0, 10)} "${subject.join("\t")}" by ${author}`;
}

/**
 * Why the Release pull request may not merge yet, from `git log -2 --format=%H%x09%P%x09%an%x09%s <head>`, or null
 * when its head is the bot's `Release prep through <sha>` commit directly on top of the bot's `Release` commit.
 */
export function guardRefusal(log) {
  const commits = releaseCommits(log, RELEASE_BOT);
  if (commits.kind === "release" && commits.head !== commits.release) return null;
  const top = commits.kind === "release" ? "only the Release commit" : "a commit that is not the release-prep agent's";
  return `The Release pull request has ${top} on top (${describeHead(log)}), not the release-prep commit. ${NEXT_STEP}`;
}

/* v8 ignore start -- the CLI is a thin shell over guardRefusal, run by CI's lint job. */
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const head = process.argv[2];
  if (head === undefined) throw new Error("usage: node scripts/release/prep/guard.mjs <head-sha>");
  const refusal = guardRefusal(execFileSync("git", ["log", "-2", "--format=%H%x09%P%x09%an%x09%s", head], { encoding: "utf8" }));
  if (refusal !== null) {
    process.stderr.write(`${refusal}\n`);
    process.exit(1);
  }
}
/* v8 ignore stop */
