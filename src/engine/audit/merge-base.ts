/**
 * The base a checkout's findings are compared with (decision 0801, "The base branch"): the merge base of `HEAD` with the
 * repository's default branch. A finding the merge base holds was there before the branch; one it does not hold, the
 * branch introduced.
 */

import { runGit } from "../git.js";

/** What the checkout's work is compared with: the base branch's ref and the commit `HEAD` left it at. */
export interface MergeBase {
  /** The base branch, as a full ref (`refs/remotes/origin/main`, `refs/heads/main`) or as the caller named it. */
  ref: string;
  /** The merge base of `ref` and `HEAD`: `HEAD` itself on the base branch. */
  commit: string;
}

function gitLine(root: string, args: readonly string[]): string | undefined {
  const result = runGit(root, args);
  const line = result.status === 0 ? result.stdout.trim() : "";
  return line === "" ? undefined : line;
}

/** Whether `ref` names a commit in the repository at `root`. */
const isCommit = (root: string, ref: string): boolean => gitLine(root, ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`]) !== undefined;

/** The remotes whose `HEAD` names the default branch, in order: `origin`, then the one the current branch tracks. */
function remotesToAsk(root: string): string[] {
  const branch = gitLine(root, ["symbolic-ref", "--quiet", "--short", "HEAD"]);
  const tracked = branch === undefined ? undefined : gitLine(root, ["config", "--get", `branch.${branch}.remote`]);
  return tracked === undefined || tracked === "." || tracked === "origin" ? ["origin"] : ["origin", tracked];
}

/**
 * The repository's default branch, as a full ref: the remote's (`refs/remotes/origin/HEAD`, else the `HEAD` of the
 * remote the current branch tracks), else a local `main`, else a local `master`. Undefined when none is there, or Git
 * does not answer. A detached `HEAD` tracks nothing, so it goes by `origin` and the local branches.
 */
export function defaultBaseRef(root: string): string | undefined {
  const remoteHeads = remotesToAsk(root).map(remote => gitLine(root, ["symbolic-ref", "--quiet", `refs/remotes/${remote}/HEAD`]));
  const candidates = [...remoteHeads.filter(head => head !== undefined), "refs/heads/main", "refs/heads/master"];
  return candidates.find(ref => isCommit(root, ref));
}

/**
 * The merge base of `ref` (the default branch's when undefined, `defaultBaseRef`) and `HEAD`, or undefined when there
 * is no such branch, `HEAD` has no commit yet, or they share no history.
 */
export function mergeBaseOf(root: string, ref = defaultBaseRef(root)): MergeBase | undefined {
  if (ref === undefined) return undefined;
  const commit = gitLine(root, ["merge-base", ref, "HEAD"]);
  return commit === undefined ? undefined : { ref, commit };
}
