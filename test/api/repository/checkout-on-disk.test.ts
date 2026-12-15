import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { checkoutOnDisk } from "../../../src/api/repository-operations.js";
import { runProgram } from "../../support/processes/run-program.js";
import { fixture, removeFixtures } from "../../support/repository-setup.js";

afterEach(async () => {
  vi.restoreAllMocks();
  await removeFixtures();
});

/** Old rows can all have main=false. Git cannot place the first checkout in path order. */
async function unmarkedCheckouts() {
  const { root, repo } = await fixture();
  const linked = join(root, "a-wt");
  runProgram("git", ["worktree", "add", "-q", "--detach", linked], { cwd: repo });
  const git = await vi.importActual<typeof import("../../../src/engine/git.js")>("../../../src/engine/git.js");
  const { runGitAsync } = git;
  vi.spyOn(git, "runGitAsync").mockImplementation(async (cwd, args, options) => cwd === linked
    ? { status: 127, stdout: "", stderr: "loader failed" } : runGitAsync(cwd, args, options));
  const repositoryKey = "clone:app";
  const repository = {
    repositoryKey, displayName: "app", aliases: [], configuredAt: 1, started: true, followGitignore: true, mergeAssist: false, createdAt: 1, updatedAt: 1,
    checkouts: [linked, repo].map((checkoutPath, i) => ({
      checkoutPath, repositoryKey, cloneId: "app", rowid: i + 1, main: false, accepted: true, started: null, createdAt: 1, lastSeenAt: 2 - i,
    })),
  };
  return { linked, repo, target: { repository, checkout: undefined, recorded: true, folder: "" } };
}

it("uses the main checkout even when Git cannot locate an earlier worktree", async () => {
  const { repo, target } = await unmarkedCheckouts();
  expect(await checkoutOnDisk(target)).toBe(repo);
});

it("reports an unanswered lookup rather than scanning the most recent worktree", async () => {
  const { linked, target } = await unmarkedCheckouts();
  target.repository.checkouts.pop();
  await expect(checkoutOnDisk(target)).rejects.toMatchObject({
    status: 503, code: "git-could-not-answer",
    message: `Git could not say where the repository of ${linked} is: exit status 127 (0x0000007F), signal none, stderr: loader failed`,
  });
});
