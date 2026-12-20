import { execFileSync } from "node:child_process";
import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { defaultBaseRef, mergeBaseOf } from "../../../src/engine/audit/merge-base.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(async () => {
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.email=test@example.com", "-c", "user.name=Test", ...args], { cwd, encoding: "utf8" }).trim();
}

/** A repository with one commit on `branch`. */
function repository(branch: string): string {
  const root = realpathSync.native(mkdtempSync(join(tmpdir(), "rerail-merge-base-")));
  roots.push(root);
  git(root, "init", "--quiet", `--initial-branch=${branch}`);
  writeFileSync(join(root, "a.txt"), "a\n");
  git(root, "add", "a.txt");
  git(root, "commit", "--quiet", "-m", "seed");
  return root;
}

/** Records `remote`'s default branch as `branch`, at `HEAD`, as a fetch from it does. */
function remoteDefault(root: string, remote: string, branch: string): void {
  git(root, "update-ref", `refs/remotes/${remote}/${branch}`, "HEAD");
  git(root, "symbolic-ref", `refs/remotes/${remote}/HEAD`, `refs/remotes/${remote}/${branch}`);
}

describe("the base branch (decision 0801)", () => {
  it("is origin's default branch first, then the tracked remote's, then a local main, then master", () => {
    const root = repository("main");
    git(root, "checkout", "--quiet", "-b", "feature");
    git(root, "config", "branch.feature.remote", "upstream");
    expect(defaultBaseRef(root)).toBe("refs/heads/main");
    remoteDefault(root, "upstream", "trunk");
    expect(defaultBaseRef(root)).toBe("refs/remotes/upstream/trunk");
    remoteDefault(root, "origin", "develop");
    expect(defaultBaseRef(root)).toBe("refs/remotes/origin/develop");

    const older = repository("master");
    expect(defaultBaseRef(older)).toBe("refs/heads/master");
  });

  it("goes by origin and the local branches from a detached HEAD", () => {
    const root = repository("main");
    git(root, "checkout", "--quiet", "--detach");
    expect(defaultBaseRef(root)).toBe("refs/heads/main");
  });

  it("is the branch's fork point, HEAD on the base branch, and none without a base branch or a commit", () => {
    const root = repository("main");
    const fork = git(root, "rev-parse", "HEAD");
    expect(mergeBaseOf(root)).toEqual({ ref: "refs/heads/main", commit: fork });
    git(root, "checkout", "--quiet", "-b", "feature");
    git(root, "commit", "--quiet", "--allow-empty", "-m", "on the branch");
    expect(mergeBaseOf(root)).toEqual({ ref: "refs/heads/main", commit: fork });

    const trunk = repository("trunk");
    expect(defaultBaseRef(trunk)).toBeUndefined();
    expect(mergeBaseOf(trunk)).toBeUndefined();

    const empty = realpathSync.native(mkdtempSync(join(tmpdir(), "rerail-merge-base-")));
    roots.push(empty);
    git(empty, "init", "--quiet", "--initial-branch=main");
    expect(mergeBaseOf(empty)).toBeUndefined();
  });
});
