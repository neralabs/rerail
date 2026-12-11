import * as childProcess from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("node:child_process", { spy: true });
vi.mock("../../../../src/engine/catalog/checkouts/declared-submodules.js", { spy: true });
vi.mock("../../../../src/engine/native/native.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../../src/engine/native/native.js")>();
  return { ...actual, pathsOwnedByCurrentUser: vi.fn(actual.pathsOwnedByCurrentUser) };
});

import { placeCheckout, placeReached, PLACING_AT_ONCE } from "../../../../src/engine/catalog/checkouts/checkout-placement.js";
import { learnDeclaredSubmodules } from "../../../../src/engine/catalog/checkouts/declared-submodules.js";
import { CheckoutOwners } from "../../../../src/engine/catalog/checkout-owner.js";
import { readRemoteAddress, repositoryIdentityLocation, worktreeRegistry } from "../../../../src/engine/catalog/repository-identity.js";
import { standingGitAccess } from "../../../../src/engine/native/git-access.js";
import { pathsOwnedByCurrentUser } from "../../../../src/engine/native/native.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

const folders: string[] = [];
const restores: Array<() => void> = [];
afterEach(() => {
  vi.unstubAllEnvs();
  vi.mocked(pathsOwnedByCurrentUser).mockReset();
  for (const restore of restores.splice(0)) restore();
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

/** Makes Rerail's owner read say another account owns every folder, as `chown` or `takeown` would; Git still reads the user's. */
function takeOwnersAway(): void {
  if (process.platform === "win32") {
    vi.mocked(pathsOwnedByCurrentUser).mockReturnValue(false);
    return;
  }
  const spy = vi.spyOn(process, "geteuid").mockReturnValue((process.geteuid?.() ?? 0) + 1);
  restores.push(() => spy.mockRestore());
}

function git(cwd: string, args: readonly string[]): string {
  return childProcess.execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "-c", "protocol.file.allow=always", ...args], { cwd, encoding: "utf8" }).trim();
}

function temporaryRoot(): string {
  const root = realpathSync.native(mkdtempSync(join(tmpdir(), "rerail-placement-")));
  folders.push(root);
  return root;
}

/** A repository at `path` with one commit; its real path. */
function repository(path: string): string {
  mkdirSync(path, { recursive: true });
  git(path, ["init", "--quiet", "-b", "main"]);
  writeFileSync(join(path, "a.py"), "x = 1\n");
  git(path, ["add", "a.py"]);
  git(path, ["commit", "--quiet", "-m", "one"]);
  return realpathSync.native(path);
}

/** A repository with a declared submodule and `count` linked worktrees beside it, each holding the submodule's declaration; the main checkout first. */
function repositoryWithWorktrees(count: number): { root: string; checkouts: string[] } {
  const root = temporaryRoot();
  const library = repository(join(root, "library"));
  const main = repository(join(root, "main"));
  git(main, ["submodule", "add", "--quiet", library, "lib"]);
  git(main, ["commit", "--quiet", "-m", "lib"]);
  // Declared and in the index, not checked out: the checkout declares it, and no checkout of it is there to confirm.
  git(main, ["submodule", "deinit", "--quiet", "--force", "lib"]);
  const worktrees = Array.from({ length: count }, (_, i) => join(root, `wt-${i}`));
  for (const [i, worktree] of worktrees.entries()) git(main, ["worktree", "add", "--quiet", "-b", `wt-${i}`, worktree]);
  return { root, checkouts: [main, ...worktrees] };
}

/** The Git processes started while `act` ran: blocking the caller (`spawnSync`) or not (`spawn`), by their arguments. */
async function gitStarts(act: () => unknown): Promise<{ blocking: string[][]; notBlocking: string[][] }> {
  const blocking = vi.mocked(childProcess.spawnSync);
  const started = vi.mocked(childProcess.spawn);
  const [blockingBefore, startedBefore] = [blocking.mock.calls.length, started.mock.calls.length];
  await act();
  const gitOnly = (calls: readonly unknown[][]): string[][] => calls
    .filter(([file]) => /^git(\.exe)?$/iu.test(basename(String(file))))
    .map(([, args]) => (args as string[]).filter((arg, i, all) => arg !== "-c" && all[i - 1] !== "-c" && all[i - 1] !== "-C"));
  return { blocking: gitOnly(blocking.mock.calls.slice(blockingBefore)), notBlocking: gitOnly(started.mock.calls.slice(startedBefore)) };
}

/**
 * How many checkouts' submodules `act` learnt (one per checkout placed, in the order placed), with `onCall` told the
 * count at each call before it runs.
 */
async function learntWhile(act: () => Promise<unknown>, onCall: (calls: number) => void): Promise<number> {
  const learn = vi.mocked(learnDeclaredSubmodules);
  const { learnDeclaredSubmodules: actual } = await vi.importActual<typeof import("../../../../src/engine/catalog/checkouts/declared-submodules.js")>(
    "../../../../src/engine/catalog/checkouts/declared-submodules.js",
  );
  const before = learn.mock.calls.length;
  learn.mockImplementation(async (root, options) => {
    onCall(learn.mock.calls.length - before);
    return await actual(root, options);
  });
  try {
    await act();
  } finally {
    learn.mockImplementation(actual);
  }
  return learn.mock.calls.length - before;
}

/**
 * A repository whose index declares `count` submodules, each checked out as a repository of its own, which Git places by
 * asking it, and a linked worktree with the same submodules checked out.
 */
function repositoryWithCheckedOutSubmodules(count: number): { main: string; linked: string; paths: string[] } {
  const root = temporaryRoot();
  const main = repository(join(root, "main"));
  const paths = Array.from({ length: count }, (_, i) => `lib-${i}`);
  writeFileSync(join(main, ".gitmodules"), paths.map(path => `[submodule "${path}"]\n\tpath = ${path}\n\turl = ./${path}\n`).join(""));
  const commit = git(main, ["rev-parse", "HEAD"]);
  for (const path of paths) git(main, ["update-index", "--add", "--cacheinfo", `160000,${commit},${path}`]);
  git(main, ["add", ".gitmodules"]);
  git(main, ["commit", "--quiet", "-m", "libs"]);
  const linked = join(root, "linked");
  git(main, ["worktree", "add", "--quiet", "-b", "linked", linked]);
  for (const checkout of [main, linked]) for (const path of paths) git(checkout, ["init", "--quiet", path]);
  return { main, linked: realpathSync.native(linked), paths };
}

/** Counts the `--show-toplevel` Git processes `spawn` starts while `act` runs: how many at most at once, and each one's arguments. */
async function placementsWhile(act: () => Promise<unknown>, onStart: (args: string) => void = () => undefined): Promise<{ most: number; started: string[] }> {
  const spawn = vi.mocked(childProcess.spawn);
  const { spawn: realSpawn } = await vi.importActual<typeof childProcess>("node:child_process");
  let [running, most] = [0, 0];
  const started: string[] = [];
  spawn.mockImplementation((...args: Parameters<typeof childProcess.spawn>) => {
    const placement = /^git(\.exe)?$/iu.test(basename(String(args[0]))) && String(args[1]).includes("--show-toplevel");
    if (placement) onStart(JSON.stringify(args.slice(1)));
    const child = realSpawn(...args);
    if (placement) {
      started.push(JSON.stringify(args.slice(1)));
      most = Math.max(most, (running += 1));
      child.once("exit", () => (running -= 1));
    }
    return child;
  });
  try {
    await act();
  } finally {
    spawn.mockImplementation(realSpawn);
  }
  return { most, started };
}

/** What the first events of a session ask of each checkout: where it sits, its registry, its remote and its submodules. */
function firstEventAsks(checkouts: readonly string[]): void {
  const owners = new CheckoutOwners();
  for (const checkout of checkouts) {
    expect(repositoryIdentityLocation(checkout).git).toBe(true);
    expect(worktreeRegistry(checkout)?.worktrees).toHaveLength(checkouts.length);
    expect(readRemoteAddress(checkout)).toBeUndefined();
    expect(owners.declaredSubmodules(checkout)).toEqual([]);
  }
}

describe("placeCheckout and placeReached", () => {
  it("learns what a checkout's first events ask Git, for it and each checkout a call reaches, with no Git the caller waits on", async () => {
    const { checkouts } = repositoryWithWorktrees(3);
    const [main, opened, reached, last] = checkouts as [string, string, string, string];
    const folder = join(reached, "api");
    mkdirSync(folder);
    const placing = await gitStarts(async () => {
      await placeCheckout(opened);
      for (const reach of [main, folder, last]) await placeReached(reach);
    });
    expect(placing.blocking).toEqual([]);
    expect(placing.notBlocking.length).toBeGreaterThan(0);

    expect(await gitStarts(() => firstEventAsks(checkouts))).toEqual({ blocking: [], notBlocking: [] });
    expect(await gitStarts(() => repositoryIdentityLocation(folder))).toEqual({ blocking: [], notBlocking: [] });
    // A session opening there later finds each answer kept, its submodules' among them.
    expect(await gitStarts(() => placeCheckout(reached))).toEqual({ blocking: [], notBlocking: [] });
  });

  it("learns the session's own checkout alone as it opens, and another checkout as a call first reaches it", async () => {
    const { checkouts } = repositoryWithWorktrees(3);
    const [main, worktree] = checkouts as [string, string];
    const learn = vi.mocked(learnDeclaredSubmodules);
    const before = learn.mock.calls.length;
    const learnt = (): string[] => learn.mock.calls.slice(before).map(([folder]) => basename(folder));
    await placeCheckout(main);
    expect(learnt()).toEqual(["main"]);
    await placeReached(worktree);
    expect(learnt()).toEqual(["main", basename(worktree)]);
  });

  it("asks Git again once what an answer rested on changes: a remote added, a submodule checked out", async () => {
    const { checkouts } = repositoryWithWorktrees(1);
    const [main, worktree] = checkouts as [string, string];
    await placeCheckout(main);
    await placeReached(worktree);
    expect(await gitStarts(() => firstEventAsks(checkouts))).toEqual({ blocking: [], notBlocking: [] });

    git(main, ["remote", "add", "origin", "https://example.invalid/team/main.git"]);
    expect(readRemoteAddress(worktree)).toEqual({ name: "origin", url: "https://example.invalid/team/main.git" });
    git(main, ["-c", "protocol.file.allow=always", "submodule", "update", "--init", "--quiet"]);
    expect(new CheckoutOwners().declaredSubmodules(main)).toEqual([join(main, "lib")]);
    git(main, ["rm", "--quiet", "-r", "--cached", "lib"]);
    expect(new CheckoutOwners().declaredSubmodules(main)).toEqual([]);
  });

  it("asks Git each time for the remote of a configuration that includes another file, which no kept answer reads", async () => {
    const root = temporaryRoot();
    const main = repository(join(root, "main"));
    const included = join(root, "remote.gitconfig");
    writeFileSync(included, "[remote \"origin\"]\n\turl = https://example.invalid/team/one.git\n");
    git(main, ["config", "include.path", included]);
    expect(readRemoteAddress(main)).toEqual({ name: "origin", url: "https://example.invalid/team/one.git" });
    writeFileSync(included, "[remote \"origin\"]\n\turl = https://example.invalid/team/two.git\n");
    expect(readRemoteAddress(main)).toEqual({ name: "origin", url: "https://example.invalid/team/two.git" });
  });

  it("asks Git again once the .gitmodules file stops declaring a submodule, with nothing staged", async () => {
    const { checkouts } = repositoryWithWorktrees(0);
    const [main] = checkouts as [string];
    git(main, ["-c", "protocol.file.allow=always", "submodule", "update", "--init", "--quiet"]);
    expect(new CheckoutOwners().declaredSubmodules(main)).toEqual([join(main, "lib")]);
    // Git reads the file as it stands; the index still holds the submodule.
    writeFileSync(join(main, ".gitmodules"), "");
    expect(new CheckoutOwners().declaredSubmodules(main)).toEqual([]);
  });

  it("starts at most four Git processes at once to place the submodules checked out in a checkout", async () => {
    const { main, linked, paths } = repositoryWithCheckedOutSubmodules(6);
    const placing = await placementsWhile(async () => {
      await placeCheckout(main);
      await placeReached(linked);
    });
    // The main checkout, then each submodule in it and in the linked worktree, which is placed from its files.
    expect(placing.started.length).toBeGreaterThanOrEqual(1 + 2 * paths.length);
    expect(placing.most).toBeLessThanOrEqual(PLACING_AT_ONCE);
  });

  it("places no further submodule once its signal is aborted midway", async () => {
    const { main } = repositoryWithCheckedOutSubmodules(12);
    const stopping = new AbortController();
    const placing = await placementsWhile(() => placeCheckout(main, { signal: stopping.signal }), args => {
      if (args.includes("lib-")) stopping.abort();
    });
    // The submodules the four workers had begun when the signal came, and none after.
    const submodules = placing.started.filter(args => args.includes("lib-"));
    expect(submodules.length).toBeGreaterThan(0);
    expect(submodules.length).toBeLessThanOrEqual(PLACING_AT_ONCE);
  });

  it("asks Git nothing while a lookup variable moves Git's lookup, as no placement holds Git's answer then", async () => {
    const { checkouts } = repositoryWithWorktrees(4);
    // The variables a hook names a repository by (`GIT_DIR`, `GIT_OBJECT_DIRECTORY`, ...) never reach Rerail's Git, so they
    // move no lookup (`isRepositoryVariable`); this one still does.
    for (const [name, value] of [["GIT_TEST_ASSUME_DIFFERENT_OWNER", "1"]] as const) {
      vi.stubEnv(name, value);
      const placing = await gitStarts(async () => {
        await placeCheckout(checkouts[1]!);
        await placeReached(checkouts[2]!);
      });
      expect(placing, name).toEqual({ blocking: [], notBlocking: [] });
      vi.unstubAllEnvs();
    }
  });

  it("asks Git nothing for a checkout another account owns, each of whose placements asks Git", async () => {
    const { checkouts } = repositoryWithWorktrees(4);
    const subfolder = join(checkouts[1]!, "sub");
    const reachedSubfolder = join(checkouts[2]!, "sub");
    mkdirSync(subfolder);
    mkdirSync(reachedSubfolder);
    takeOwnersAway();
    // No owner of the engine's Git reads stands, so a remote read ahead would read Git's installation first.
    expect(standingGitAccess()).toBeUndefined();
    expect(await gitStarts(() => placeCheckout(checkouts[1]!))).toEqual({ blocking: [], notBlocking: [] });
    expect(await gitStarts(() => placeReached(checkouts[0]!))).toEqual({ blocking: [], notBlocking: [] });
    // A session in a subfolder, or a call reaching one: Git places the subfolder, whose answer names the checkout above,
    // and nothing more.
    for (const place of [() => placeCheckout(subfolder), () => placeReached(reachedSubfolder)]) {
      const placing = await gitStarts(place);
      expect({ blocking: placing.blocking, placements: placing.notBlocking.map(args => args.includes("--show-toplevel")) }).toEqual({ blocking: [], placements: [true] });
    }
  });

  it("returns once every Git it started has exited when one of its reads fails, and places the other checkouts", async () => {
    const { checkouts } = repositoryWithWorktrees(4);
    const [main, failing] = [checkouts[0]!, checkouts[1]!];
    // The top level's submodule read and one reached worktree's fail, while the worktree list and the remote ask Git.
    const learnt = await learntWhile(async () => {
      vi.mocked(learnDeclaredSubmodules).mockImplementation(async (root, options) => {
        if (root === main || root === failing) throw new Error("the submodule read failed");
        const { learnDeclaredSubmodules: actual } = await vi.importActual<typeof import("../../../../src/engine/catalog/checkouts/declared-submodules.js")>(
          "../../../../src/engine/catalog/checkouts/declared-submodules.js",
        );
        return await actual(root, options);
      });
      const spawn = vi.mocked(childProcess.spawn);
      const before = spawn.mock.calls.length;
      await placeCheckout(main);
      for (const checkout of checkouts.slice(1)) await placeReached(checkout);
      const placedAt = spawn.mock.calls.length;
      const running = spawn.mock.results.slice(before, placedAt).filter((result, i) => {
        const child = result.value as childProcess.ChildProcess;
        return /^git(\.exe)?$/iu.test(basename(String(spawn.mock.calls[before + i]![0]))) && child.exitCode === null && child.signalCode === null;
      });
      await new Promise<void>(resolve => setImmediate(() => setImmediate(resolve)));
      expect({ running: running.length, startedAfter: spawn.mock.calls.length - placedAt }).toEqual({ running: 0, startedAfter: 0 });
      // The sibling reads beside the failing submodule read finished and cached their answers before placement returned.
      expect(await gitStarts(() => {
        worktreeRegistry(main);
        readRemoteAddress(main);
      })).toEqual({ blocking: [], notBlocking: [] });
    }, () => undefined);
    // Each checkout placed, the top level and the failing worktree among them.
    expect(learnt).toBe(checkouts.length);
  });

  it("starts no Git once its signal is aborted, and fails nothing for a folder that is gone or outside Git", async () => {
    const { root, checkouts } = repositoryWithWorktrees(2);
    const stopped = new AbortController();
    stopped.abort();
    const placing = await gitStarts(async () => {
      await placeCheckout(checkouts[0]!, { signal: stopped.signal });
      await placeReached(checkouts[1]!, { signal: stopped.signal });
    });
    expect(placing).toEqual({ blocking: [], notBlocking: [] });

    const gone = join(root, "gone");
    mkdirSync(gone);
    removeFolderSync(gone);
    await expect(placeCheckout(gone)).resolves.toBeUndefined();
    await expect(placeReached(gone)).resolves.toBeUndefined();
    const outside = join(temporaryRoot(), "plain");
    mkdirSync(outside);
    const outsideGit = await gitStarts(async () => {
      await placeCheckout(outside);
      await placeReached(outside);
    });
    expect(outsideGit).toEqual({ blocking: [], notBlocking: [] });
  });
});
