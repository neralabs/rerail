// The context the release-prep plan step precomputes for the model (docs/release.md, "Release pull request"). The model
// runs no git, gh or npm: what the /release-prep skill and its agents need from history, GitHub and npm is written to
// <out-dir>/context/ before the model step starts, by plan.mjs, in the job's trusted checkout. These are the pure parts:
// reading `git log` output and shaping what is written.
import { shipsWithCore } from "../core-paths.mjs";

/** The most files one commit's line in commits.md names. */
const LISTED_FILES = 30;

/**
 * Each commit of `git log --first-parent --name-only --format=@%h%x09%s <range>` output (or `%H`), newest first: its
 * `sha`, `subject` and the `files` it changed against its first parent.
 */
export function firstParentCommits(log) {
  return log
    .split(/^@/mu)
    .slice(1)
    .map((block) => {
      const [head, ...files] = block.split("\n").filter((line) => line !== "");
      const [sha, ...subject] = head.split("\t");
      return { sha, subject: subject.join("\t"), files };
    });
}

/** What `files` ship: up to five core paths, a count of the rest, and each pack once. */
function shipping(files) {
  const core = files.filter(shipsWithCore);
  const packs = [...new Set(files.flatMap((path) => /^packs\/([^/]+)\//u.exec(path)?.[1] ?? []))].map((id) => `pack ${id}`);
  return [...core.slice(0, 5), ...(core.length > 5 ? [`${core.length - 5} more core paths`] : []), ...packs].join(", ") || "ships nothing";
}

/**
 * shipping-prs.md's lines: each pull request merged in `commits` (`firstParentCommits`), as `- #<n> <sha> <title>: <what
 * it ships>`, leaving out the Release pull requests and commits that name no pull request.
 */
export function shippingLines(commits) {
  return commits.flatMap(({ sha, subject, files }) => {
    const pr = / \(#(\d+)\)$/u.exec(subject);
    if (pr === null || subject.startsWith("Release (#")) return [];
    return [`- #${pr[1]} ${sha} ${subject.slice(0, pr.index)}: ${shipping(files)}`];
  });
}

/**
 * commits.md: each commit since the stable release, newest first, with the first core release `tag` that has it (empty:
 * none yet), whether it is `fresh` (merged since the last run's watermark), and up to LISTED_FILES of its `files`.
 */
export function commitList(commits) {
  const lines = commits.map(({ sha, subject, files, tag, fresh }) => {
    const where = tag === "" ? "In no release yet" : `In ${tag}`;
    const listed = files.length === 0 ? "none" : `${files.slice(0, LISTED_FILES).join(", ")}${files.length > LISTED_FILES ? `, and ${files.length - LISTED_FILES} more` : ""}`;
    return `- ${sha} ${subject}. ${where}${fresh ? "; merged since the last run" : ""}. Files: ${listed}`;
  });
  return `# Commits on main since the stable release, newest first\n\n${lines.join("\n")}\n`;
}

/** What an agent reads of a pull request, from `gh pr view --json number,title,body,files,mergeCommit`. */
export const prContext = ({ number, title, body, files, mergeCommit }) => ({ number, title, body, files: (files ?? []).map(({ path }) => path), mergeCommit: mergeCommit?.oid ?? "" });

/** `text` cut to `limit` characters, saying how many were cut. */
export const capped = (text, limit) => (text.length <= limit ? text : `${text.slice(0, limit)}\n[cut: ${text.length - limit} more characters]\n`);
