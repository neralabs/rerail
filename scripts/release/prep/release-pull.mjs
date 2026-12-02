// The Release pull request as the plan and push steps of a release-prep run read it (docs/release.md, "Release pull
// request"): the open one on this repository's Release branch, the commits on its head, the status comment Reviewer's
// bot keeps on it, and the stable core version. Each function takes the step's own runners, so the push step reads
// with its hardened git: `git(args)` returns trimmed output, `gitOk(args)` whether git exits 0, `gh(args)` parsed JSON.
import { COMMITS_FORMAT, mergedPullRequests, PREP_BOT, RELEASE_BOT, RELEASE_BRANCH, releaseCommits, statusComment } from "./rules.mjs";

/* v8 ignore start: reads GitHub, npm and git, exercised by running plan.mjs and push.mjs against a throwaway repository. */
/** The first of `pulls` from this repository's own branch, or null: a fork's pull request is never the Release one. */
const ownPull = (pulls) => pulls.find((pull) => !pull.isCrossRepository) ?? null;

/** The Release pull requests on this repository's Release branch in `state`, newest first. */
const releasePulls = (gh, state) => gh(["pr", "list", "--head", RELEASE_BRANCH, "--base", "main", "--state", state, "--limit", "20", "--json", "number,headRefOid,isCrossRepository"]);

/** The open Release pull request (`{ number, headRefOid }`), or null. */
export const openReleasePull = (gh) => ownPull(releasePulls(gh, "open"));

/**
 * The comments on pull request `number`, as `statusComment` reads them. The REST API's, not GraphQL's: it names an app's
 * bot by its login with `[bot]`, and gives the id a comment is edited by.
 */
function comments(gh, number) {
  const pages = gh(["api", "--paginate", "--slurp", `repos/{owner}/{repo}/issues/${number}/comments`]);
  return pages.flat().map((comment) => ({ id: comment.id, author: comment.user?.login ?? "", body: comment.body ?? "", createdAt: comment.created_at ?? "" }));
}

/**
 * The status comment the run reads its markers from: `open`, the one on the open Release pull request `pull` (null with
 * none), and `markers`, that one or, with none, the last merged Release pull request's (null with neither), with
 * `markersPull`, the number of the pull request `markers` is on (null with none). A merged one's edit set is already
 * on main: plan.mjs's runStart reads it so.
 */
export function statusComments(gh, pull) {
  const open = statusComment(comments(gh, pull.number), PREP_BOT);
  if (open !== null) return { open, markers: open, markersPull: pull.number };
  const merged = ownPull(releasePulls(gh, "merged"));
  const markers = merged === null ? null : statusComment(comments(gh, merged.number), PREP_BOT);
  return { open: null, markers, markersPull: markers === null ? null : merged.number };
}

/**
 * The Release pull request's commits (`releaseCommits`: the Release commit neralabs-ci's bot's, the prep commit
 * Reviewer's) from its `head`, which `fetch(head)` fetches when the checkout lacks it. Throws unless the watermark is
 * on origin/main: the Release commit is release-pr.yml's, built on main.
 */
export function headCommits({ git, gitOk, fetch }, head) {
  if (!/^[0-9a-f]{40}$/u.test(head)) throw new Error(`the Release pull request's head is not a commit: ${head}`);
  if (!gitOk(["cat-file", "-e", `${head}^{commit}`])) fetch(head);
  const commits = releaseCommits(git(["log", "--first-parent", "-2", `--format=${COMMITS_FORMAT}`, head]), RELEASE_BOT, PREP_BOT);
  if (commits.kind === "release" && !gitOk(["merge-base", "--is-ancestor", commits.watermark, "refs/remotes/origin/main"])) {
    throw new Error(`the Release commit ${commits.release} is not built on origin/main (its parent ${commits.watermark} is not on it)`);
  }
  return commits;
}

/** A pull request's head branch as `relevantPullRequests` reads it: a fork's is prefixed, so it is never the Release branch. */
function headBranch(gh, number) {
  const { headRefName, isCrossRepository } = gh(["pr", "view", String(number), "--json", "headRefName,isCrossRepository"]);
  return isCrossRepository ? `fork:${headRefName}` : headRefName;
}

/**
 * The pull requests merged on main from `since` (exclusive) through `watermark`, as `relevantPullRequests` takes them:
 * each with its commit on main's first parent, its head branch and the files that commit changed.
 */
export function mergedSince({ git, gh }, since, watermark) {
  const log = git(["log", "--first-parent", "--format=%H%x09%s", `${since}..${watermark}`]);
  return mergedPullRequests(log).map((pr) => ({
    ...pr,
    head: headBranch(gh, pr.number),
    // Against the first parent, not with diff-tree, which lists nothing for a merge commit.
    files: git(["diff", "--name-only", "-z", "--no-renames", `${pr.sha}^1`, pr.sha, "--"]).split("\0").filter((path) => path !== ""),
  }));
}

/** The npm `latest` of core: the stable release. */
export function npmStable(run) {
  const { latest } = JSON.parse(run("npm", ["view", "@neralabs/rerail", "dist-tags", "--json"]));
  if (typeof latest !== "string" || latest === "") throw new Error("npm has no `latest` dist-tag for @neralabs/rerail");
  return latest;
}
/* v8 ignore stop */
