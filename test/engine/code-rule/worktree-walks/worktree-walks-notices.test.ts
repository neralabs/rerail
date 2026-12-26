import { execFileSync } from "node:child_process";
import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { writeFileSync } from "node:fs";
import { cp, lstat, mkdir, rename, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve, sep } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { removeFolder, runningIn } from "../../../support/platform/remove-folder.js";
import { lookMoved, WorktreeLooks } from "../../../../src/engine/code-rule/worktree-look.js";
import { WorktreeNotices } from "../../../../src/engine/code-rule/worktree-notices.js";
import { RepositoryWorktreeWalks, WorktreeWalks, type WorktreeWatch, type WorktreeWatcher } from "../../../../src/engine/code-rule/worktree-walks.js";
import { GitReads } from "../../../../src/engine/git.js";
import { StampTreeWatch } from "./support/stamp-tree-watch.js";
import { counted } from "./support/worktree-walks-mocks.js";
import { attributed, audited, audits, awaitClockAfter, blobReads, commanded, declaring, edits, git, gitNamesItsConfigFiles, holdListing, nextAudit, opened, reads, registerWorktreeWalksCleanup, repository, session, shell, stats, turn, type Session } from "./support/worktree-walks-harness.js";

vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/worktree-walks-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/worktree-walks-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/worktree-walks-mocks.js")).mockGit(await importOriginal()));

// Each test opens several sessions and walks four or five checkouts many times over.
vi.setConfig({ testTimeout: 60_000 });

registerWorktreeWalksCleanup();

/** How many times `lstat` was asked about each of `roots` or anything in it. */
function statsUnder(...roots: string[]): number[] {
  // The entries of each root's tree: the HEAD reader's look at its `.git` entry and at what is inside a `.git` folder
  // (the owners Git checks, `git-head-reader.ts`) is no look at an entry.
  const inGit = (path: string): boolean => path.split(sep).includes(".git");
  return roots.map(root => stats.filter(path => (path === root || path.startsWith(`${root}${sep}`)) && !inGit(path.slice(root.length))).length);
}

/**
 * Walks whose notices come from `watch`, which sees every write, watching each worktree whole as on macOS and Windows;
 * `looks` stands in for what each walk looks at.
 */
function noticedWalks(watch = new StampTreeWatch(), options: { fullWalkMs?: number; looks?: WorktreeLooks } = {}): WorktreeWalks {
  return new WorktreeWalks({ gapMs: 0, ...options, notices: new WorktreeNotices({ treeWatch: watch, platform: "darwin" }) });
}

/** Walks with change notices (`noticedWalks`) and the watch they take them from. */
interface Noticing {
  readonly walks: WorktreeWalks;
  readonly watch: StampTreeWatch;
}

/** New walks with change notices from a new watch (`noticedWalks`), with that watch. */
function noticingWalks(): Noticing {
  const watch = new StampTreeWatch();
  return { watch, walks: noticedWalks(watch) };
}

/**
 * Writes `text` to `path`, in the watched worktree `root`, as one change made by a command of each of `sessions` running
 * in `cwd` (`commanded`). A write opens the file empty (it empties the file, or makes it) before it writes the text, and
 * on a loaded machine the two are far enough apart that a walk a notice asks for can read the file empty and record
 * that too, then the text as a second edit. No walk runs as the write begins, and the notices of `root` wait until the
 * command ended: a walk the notice pump asked for between the write and the command's end would find the change while
 * the command still ran, which a session holds back from that walk and reads from the file at the walk after.
 */
async function commandWrites(sessions: readonly Session[], cwd: string, { walks, watch }: Noticing, root: string, path: string, text: string): Promise<void> {
  watch.hold(root);
  try {
    await commanded(sessions, cwd, async () => {
      await walks.idle();
      await writeFile(path, text);
    });
  } finally {
    watch.release(root);
  }
}

/**
 * Two sessions in `folder`: one whose walks read only the worktrees a change notice named (through `noticing`), and one
 * whose walks read every worktree, as all walks did before notices. Each has had two walks.
 */
async function bothWays(folder: string, checkouts: readonly string[]): Promise<{ noticed: Session; everyWorktree: Session; noticing: Noticing }> {
  const noticing = noticingWalks();
  const noticed = await session(folder, checkouts, noticing.walks);
  const everyWorktree = await session(folder, checkouts, new WorktreeWalks({ gapMs: 0, fullWalkMs: 0 }));
  await turn(noticed, everyWorktree);
  return { noticed, everyWorktree, noticing };
}

describe("a walk of the other worktrees with change notices", () => {
  it("stats no entry of the other worktrees when nothing changed in them since the last walk", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks());
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([0, 0, 0]);
  });

  // A walk keeps what it read of a worktree while no notice tells of a change there, and hands that read to a session
  // that first sees the worktree at a later walk: here one that registers it only after another session's walk read it.
  // Git added the worktree after that session opened, so each of its files is stamped since, and the walk lists the
  // kept read's index against `HEAD` for that first sight.
  it("reads no blob of a worktree's files for a session that first sees it from a kept read, Git having added it after the session opened", async () => {
    const { main, worktrees, checkouts } = await repository(["w1"]);
    const walks = noticedWalks();
    const seer = await session(main, checkouts, walks, { works: [main] });
    const other = await session(worktrees[0]!, checkouts, walks);
    const added = join(dirname(main), "w2");
    git(main, "worktree", "add", "--quiet", "--detach", added);
    checkouts.push(added);
    other.checkouts.register(added);
    await turn(other);
    seer.checkouts.register(added);
    reads.clear();
    await turn(seer);
    expect({ read: reads.get(join(added, "src", "a.py")) ?? 0, blobs: blobReads.get(added) ?? 0, audits: seer.auditGeneratedEdits.mock.calls.length })
      .toEqual({ read: 0, blobs: 0, audits: 0 });
  });

  // A kept read pairs what the walk read before with Git's listing of the worktree now. A file the session's command
  // changed there before that read, put back to HEAD's text for the listing and written again after it (`git stash`,
  // then `git stash pop`), is one Git names as holding that text, though the kept read and the file hold the command's.
  // The command still runs as the session first sees the worktree, so no walk of the session answered for it before.
  // The kept read begins once the filesystem clock has passed the command's write, so it holds a stamp older than its
  // start: only the file's stamp after the listing shows the put-back. Were it taken for `HEAD`'s text at that first
  // sight, the walk after would record it a second time, as no one's.
  it("records once a file its command changed in a worktree it first sees from a kept read, put back for the walk's listing and written again", async () => {
    const { main, worktrees, checkouts } = await repository(["w1"]);
    const walks = noticedWalks();
    const seer = await session(main, checkouts, walks, { works: [main] });
    const other = await session(worktrees[0]!, checkouts, walks);
    const added = join(dirname(main), "w2");
    git(main, "worktree", "add", "--quiet", "--detach", added);
    const file = join(added, "src", "a.py");
    // Begun before the session's auditor names the worktree a checkout: the call registers nothing.
    await seer.bridge.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, added);
    await writeFile(file, "old\nmine\n");
    await awaitClockAfter(file);
    checkouts.push(added);
    other.checkouts.register(added);
    await turn(other);
    seer.checkouts.register(added);
    counted.aroundListing.set(added, { before: () => writeFileSync(file, "old\n"), after: () => writeFileSync(file, "old\nmine\n") });
    await seer.bridge.finish("shell-1");
    await turn(seer);
    expect(audited(seer).flatMap(([paths]) => paths)).toEqual(["written ../w2/src/a.py"]);
  });

  // A stamp proves a file unchanged since a walk read it only where the walk read a stamp older than its own start: a
  // write in the clock tick of the read can leave the stamp as it was. So a file written after the walk began goes to
  // Git's reading, though Git names it as holding HEAD's text and its stamp holds after the listing.
  it("reads Git's verdict of a file written after the walk began, for a session that first sees its worktree", async () => {
    const { main, checkouts } = await repository([]);
    const walks = noticedWalks();
    const seer = await session(main, checkouts, walks);
    const added = join(dirname(main), "w2");
    git(main, "worktree", "add", "--quiet", "--detach", added);
    checkouts.push(added);
    seer.checkouts.register(added);
    const listing = holdListing(join(added, "src"));
    const walked = turn(seer);
    await listing.entered;
    await writeFile(join(added, "src", "a.py"), "old\n");
    listing.release();
    await walked;
    expect(blobReads.get(added) ?? 0).toBe(1);
  });

  it("stats no entry when a file Git ignores changes after a walk that read no worktree", async () => {
    const { main, worktrees, checkouts } = await repository();
    const cache = join(worktrees[2]!, "src", "cache.tmp");
    await writeFile(cache, "x\n");
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(), { ignores: path => path.endsWith(".tmp") });
    await turn(watching);
    await writeFile(cache, "y\n");
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([0, 0, 0]);
  });

  it("records a file Git ignored, once the index tracks it, and a shell write to it, as walks of every worktree do", async () => {
    const { worktrees, checkouts } = await repository();
    const w3 = worktrees[2]!;
    const generated = join(w3, "src", "gen.py");
    await writeFile(generated, "x = 1\n");
    // Git ignores it, by a rule of its own: the index tracking it is what tells a walk it counts.
    await writeFile(join(w3, ".gitignore"), "src/gen.py\n");
    await awaitClockAfter(join(w3, ".gitignore"));
    // As Git answers: a path the index tracks is never ignored.
    let tracked = false;
    const ignores = (path: string): boolean => path.endsWith("gen.py") && !tracked;
    const noticing = noticingWalks();
    const noticed = await session(worktrees[0]!, checkouts, noticing.walks, { ignores });
    const everyWorktree = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0, fullWalkMs: 0 }), { ignores });
    await turn(noticed, everyWorktree);
    git(w3, "add", "--force", "src/gen.py");
    tracked = true;
    // Nothing in `w3` changed: only its index tells that the file counts now.
    await turn(noticed, everyWorktree);
    await commandWrites([noticed, everyWorktree], w3, noticing, w3, generated, "x = 2\n");
    await turn(noticed, everyWorktree);
    expect(audited(noticed).at(-1)).toEqual([["written ../w3/src/gen.py"], undefined]);
    expect(edits(noticed)).toEqual(edits(everyWorktree));
  });

  it("stats only the worktree a file changed in, once for both sessions watching it, and audits the change for the one whose command made it", async () => {
    const { main, worktrees, checkouts } = await repository();
    const noticing = noticingWalks();
    const first = await session(worktrees[0]!, checkouts, noticing.walks);
    const second = await session(worktrees[1]!, checkouts, noticing.walks);
    await turn(first, second);
    stats.length = 0;
    await commandWrites([second], worktrees[2]!, noticing, worktrees[2]!, join(worktrees[2]!, "src", "a.py"), "old\nmine\n");
    await turn(first, second);
    // `w3`, its `src` and `src/a.py`, once for both sessions.
    expect(statsUnder(main, worktrees[2]!)).toEqual([0, 3]);
    expect([attributed(first), attributed(second)]).toEqual([[], [[["../w3/src/a.py"], undefined, "writer"]]]);
  });

  it.skipIf(!gitNamesItsConfigFiles())("asks Git for no worktree's HEAD at the walks after their first, while the files Git reads it from hold", async () => {
    const { worktrees, checkouts } = await repository();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks());
    // A configuration file vouches for a checkout's files only once it is the reader's settle time (2 s) old: the clock
    // the reader measures that on runs 2.1 s ahead from here on, as after a wait.
    const now = Date.now.bind(Date);
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now() + 2_100);
    try {
      await turn(watching);
      counted.heads = 0;
      for (const round of [1, 2, 3]) {
        await commanded([watching], worktrees[2]!, () => writeFile(join(worktrees[2]!, "src", "a.py"), `old\n${round}\n`));
        await turn(watching);
      }
    } finally {
      clock.mockRestore();
    }
    // The walks still follow the worktree: its last write, which the session's command made, is audited.
    expect(audited(watching).at(-1)).toEqual([["written ../w3/src/a.py"], undefined]);
    expect(counted.heads).toBe(0);
  });

  it("reads a worktree whose HEAD moved though no file in it changed", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks());
    stats.length = 0;
    git(worktrees[2]!, "commit", "--quiet", "--allow-empty", "-m", "empty");
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([0, 0, 3]);
  });

  it("records a file created in another worktree as walks of every worktree do", async () => {
    const { worktrees, checkouts } = await repository();
    const { noticed, everyWorktree, noticing } = await bothWays(worktrees[0]!, checkouts);
    await commandWrites([noticed, everyWorktree], worktrees[2]!, noticing, worktrees[2]!, join(worktrees[2]!, "src", "new.py"), "n = 1\n");
    await turn(noticed, everyWorktree);
    expect(audited(noticed)).toEqual([[["written ../w3/src/new.py"], undefined]]);
    expect(edits(noticed)).toEqual(edits(everyWorktree));
  });

  it("records a file removed from another worktree as walks of every worktree do", async () => {
    const { worktrees, checkouts } = await repository();
    const { noticed, everyWorktree } = await bothWays(worktrees[0]!, checkouts);
    await commanded([noticed, everyWorktree], worktrees[2]!, () => rm(join(worktrees[2]!, "src", "a.py")));
    await turn(noticed, everyWorktree);
    expect(audited(noticed)).toEqual([[["deleted ../w3/src/a.py"], undefined]]);
    expect(edits(noticed)).toEqual(edits(everyWorktree));
  });

  it("follows a branch switch in another worktree as walks of every worktree do", async () => {
    const { worktrees, checkouts } = await repository();
    const w3 = worktrees[2]!;
    git(w3, "checkout", "--quiet", "-b", "other");
    await writeFile(join(w3, "src", "a.py"), "other\n");
    git(w3, "commit", "--quiet", "-am", "other");
    git(w3, "checkout", "--quiet", "--detach", "HEAD~1");
    await awaitClockAfter(join(w3, "src", "a.py"));
    const { noticed, everyWorktree, noticing } = await bothWays(worktrees[0]!, checkouts);
    git(w3, "checkout", "--quiet", "other");
    await turn(noticed, everyWorktree);
    await awaitClockAfter(join(w3, "src", "a.py"));
    await commandWrites([noticed, everyWorktree], w3, noticing, w3, join(w3, "src", "a.py"), "other\nmine\n");
    await turn(noticed, everyWorktree);
    // The write after the switch is measured against the branch's text.
    expect(edits(noticed).at(-1)).toEqual([[{ path: "../w3/src/a.py", language: "python", previousText: "other\n", generatedText: "other\nmine\n" }], undefined]);
    expect(edits(noticed)).toEqual(edits(everyWorktree));
  });

  it("records nothing a merge wrote beside a modify/delete conflict in a checkout inside another worktree, and a shell edit of the conflicted file, as walks of every worktree do", async () => {
    const { worktrees, checkouts } = await repository();
    const nested = join(worktrees[2]!, "lib");
    await mkdir(nested);
    await writeFile(join(nested, "gone.py"), "gone\n");
    await writeFile(join(nested, "both.py"), "1\n2\n3\n4\n5\n6\n7\n");
    git(nested, "init", "--quiet", "--initial-branch=main");
    git(nested, "add", ".");
    git(nested, "commit", "--quiet", "-m", "seed");
    git(nested, "switch", "--quiet", "-c", "other");
    git(nested, "rm", "--quiet", "gone.py");
    await writeFile(join(nested, "both.py"), "theirs\n2\n3\n4\n5\n6\n7\n");
    git(nested, "commit", "--quiet", "-am", "other");
    git(nested, "switch", "--quiet", "-c", "ours", "main");
    await writeFile(join(nested, "gone.py"), "gone\nours\n");
    await writeFile(join(nested, "both.py"), "1\n2\n3\n4\n5\n6\nours\n");
    git(nested, "commit", "--quiet", "-am", "ours");
    await awaitClockAfter(join(nested, "both.py"));
    const noticing = noticingWalks();
    const sessions = await Promise.all([
      session(worktrees[0]!, checkouts, noticing.walks, { nested: [nested] }),
      session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0, fullWalkMs: 0 }), { nested: [nested] }),
    ]);
    const [noticed, everyWorktree] = sessions;
    // A change found there first, so each walk after it reads the checkout's `HEAD` too.
    await writeFile(join(nested, "note.py"), "mine\n");
    await turn(...sessions);
    for (const { auditGeneratedEdits } of sessions) auditGeneratedEdits.mockClear();
    expect(() => git(nested, "merge", "--quiet", "other")).toThrow();
    await turn(...sessions);
    expect(edits(noticed)).toEqual([]);
    await awaitClockAfter(join(nested, "both.py"));
    await commandWrites(sessions, nested, noticing, worktrees[2]!, join(nested, "gone.py"), "gone\nours\nmine\n");
    await turn(...sessions);
    expect(edits(noticed)).toEqual([
      [[{ path: "../w3/lib/gone.py", language: "python", previousText: "gone\nours\n", generatedText: "gone\nours\nmine\n" }], undefined],
    ]);
    expect(edits(noticed)).toEqual(edits(everyWorktree));
  });

  it("walks a worktree added since from the call that registers it, and records a write in it, as walks of every worktree do", async () => {
    const { main, worktrees, checkouts } = await repository();
    const { noticed, everyWorktree, noticing } = await bothWays(worktrees[0]!, checkouts);
    const added = join(main, "..", "w4");
    git(main, "worktree", "add", "--quiet", "--detach", added);
    checkouts.push(added);
    // A command of each session that runs there and writes nothing.
    for (const { bridge } of [noticed, everyWorktree]) await shell(bridge, "shell-1", () => undefined, added);
    await turn(noticed, everyWorktree);
    await awaitClockAfter(join(added, "src", "a.py"));
    await commandWrites([noticed, everyWorktree], added, noticing, added, join(added, "src", "a.py"), "old\nmine\n");
    await turn(noticed, everyWorktree);
    expect(audited(noticed).at(-1)).toEqual([["written ../w4/src/a.py"], undefined]);
    expect(edits(noticed)).toEqual(edits(everyWorktree));
  });

  it("drops a worktree removed since without recording its files, and lets go of its watch, as walks of every worktree do", async () => {
    const { main, worktrees, checkouts } = await repository();
    const noticing = noticingWalks();
    const noticed = await session(worktrees[0]!, checkouts, noticing.walks);
    const everyWorktree = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0, fullWalkMs: 0 }));
    git(main, "worktree", "remove", "--force", worktrees[2]!);
    checkouts.splice(checkouts.indexOf(worktrees[2]!), 1);
    await turn(noticed, everyWorktree);
    expect(noticing.watch.unwatched).toEqual([worktrees[2]!]);
    await commandWrites([noticed, everyWorktree], worktrees[1]!, noticing, worktrees[1]!, join(worktrees[1]!, "src", "a.py"), "old\nmine\n");
    await turn(noticed, everyWorktree);
    expect(audited(noticed)).toEqual([[["written ../w2/src/a.py"], undefined]]);
    expect(edits(noticed)).toEqual(edits(everyWorktree));
  });

  it("finds a change made while a read ran, after the read passed the file", async () => {
    const { worktrees, checkouts } = await repository();
    const most = join(worktrees[2]!, "deep", "inner", "most");
    await mkdir(most, { recursive: true });
    const watching = await opened(worktrees[0]!, checkouts, noticedWalks());
    const hold = holdListing(most);
    await watching.bridge.checkpoint("turn");
    // `w3` is read last; its listing of `most` waits until the read has observed `src/a.py`.
    await hold.entered;
    await commanded([watching], worktrees[2]!, () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"));
    hold.release();
    await watching.bridge.settleWorktreeWalk();
    await turn(watching);
    expect(audited(watching)).toEqual([[["written ../w3/src/a.py"], undefined]]);
  });

  it("reads on every walk a worktree it cannot watch, and a change there reaches the session", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    for (const checkout of checkouts) watch.unwatchable(checkout);
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch));
    await commanded([watching], worktrees[2]!, () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"));
    await watching.bridge.settleWorktreeWalk();
    // The walk the command asked for read every worktree for its change, and so does the next, though nothing changed.
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([3, 3, 3]);
    expect(audited(watching)).toEqual([[["written ../w3/src/a.py"], undefined]]);
  });

  it("reads every worktree on every walk with no period to trust notices for", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(new StampTreeWatch(), { fullWalkMs: 0 }));
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([3, 3, 3]);
  });

  it("reads a worktree again when the system says it lost notices, or the watch of it ended", async () => {
    // Only the walks the session's events ask for take the notices: the notice pump, every `WORKTREE_NOTICE_MS` of the
    // machine's clock, would take them at any point of the case, a walk it asks for counting its looks from before
    // the count was reset or after it was read.
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    try {
      const { main, worktrees, checkouts } = await repository();
      const watch = new StampTreeWatch();
      const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch));
      // The write's notice is lost: no take hands it, and the next says notices were lost. The session's command that
      // makes it ends only then, so the walk it asks for reads `w3` for that.
      await watching.bridge.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, worktrees[2]!);
      await watch.unnoticed(worktrees[2]!, () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"));
      watch.lose(worktrees[2]!);
      stats.length = 0;
      await watching.bridge.finish("shell-1");
      // Settle the command's walk before the turn asks for another: a slow preceding walk paces the next (`nextWalkAt`)
      // by its own duration even with `gapMs: 0`, so without settling, the two asks coalesce into one walk.
      await watching.bridge.settleWorktreeWalk();
      await turn(watching);
      expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([0, 0, 3]);
      await watching.bridge.begin("shell-2", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, worktrees[1]!);
      await watch.unnoticed(worktrees[1]!, () => writeFile(join(worktrees[1]!, "src", "a.py"), "old\nmine\n"));
      watch.end(worktrees[1]!);
      stats.length = 0;
      await watching.bridge.finish("shell-2");
      await watching.bridge.settleWorktreeWalk();
      await turn(watching);
      // An ended watch has `w2` read whole (three looks), with a look at its folder first to tell another folder there
      // (`folderAt`), on every walk until it is watched again: the command's end's and the turn's. The other worktrees
      // stay unread.
      expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([0, 8, 0]);
      expect(audited(watching)).toEqual([[["written ../w3/src/a.py"], undefined], [["written ../w2/src/a.py"], undefined]]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("records a shell write in another worktree whose notice came after the walk took the notices, with no later event of the session", async () => {
    const { worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch));
    const w3 = worktrees[2]!;
    watch.hold(w3);
    await shell(watching.bridge, "shell-1", () => writeFile(join(w3, "src", "a.py"), "old\nmine\n"), w3);
    await turn(watching);
    // The walk the command asked for took the notices before this one came.
    expect(audited(watching)).toEqual([]);
    // No event of the session asks for a walk from here on: the notice pump asks for the walk that records the write,
    // which waits as long as the walk before it took (the walks' gap) and then reads, so the case waits for the
    // session's next audit, not for a set time.
    const delivered = nextAudit(watching);
    watch.release(w3);
    await delivered;
    expect(audited(watching)).toEqual([[["written ../w3/src/a.py"], undefined]]);
  });

  it("reads a worktree removed and added again at its path at the session's next walk after one while its folder was gone, and records a later write there, with no later event of the session", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    const w3 = worktrees[2]!;
    // A program declares that the session wrote every file of `w3`: a write there is its own with no call of its own.
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch), declaring(w3));
    // Its watch ends once its folder is gone, as the engine's does, and tells of nothing before.
    watch.hold(w3);
    await removeFolder(w3);
    watch.end(w3);
    watch.release(w3);
    // The session still works in the worktree; the walk finds no folder there and lets go of it.
    await turn(watching);
    expect(watch.folders.has(w3)).toBe(false);
    git(main, "worktree", "add", "--quiet", "--force", "--detach", w3);
    // Nothing watches the folder: the session's next walk finds it again. It let go of the worktree, so that walk is its
    // first read there, its baseline, and watches it: the write comes after it, and its change notice alone starts the
    // walk that finds it.
    await turn(watching);
    expect(watch.folders.has(w3)).toBe(true);
    const delivered = nextAudit(watching);
    await writeFile(join(w3, "src", "a.py"), "old\nmine\n");
    await delivered;
    expect(attributed(watching)).toEqual([[["../w3/src/a.py"], undefined, "writer"]]);
  });

  it("watches a worktree removed and added again at its path as the next walk reads it, and records a later write there, with no later event of the session", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    const w3 = worktrees[2]!;
    // A program declares that the session wrote every file of `w3`: a write there is its own with no call of its own.
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch), declaring(w3));
    // The watch of the folder that went tells of nothing until it ends, after the new folder is made.
    watch.hold(w3);
    await removeFolder(w3);
    git(main, "worktree", "add", "--quiet", "--force", "--detach", w3);
    watch.end(w3);
    watch.release(w3);
    // Its watch let go, then watched again: the new folder.
    await watch.until(() => watch.unwatched.includes(w3) && watch.folders.has(w3));
    const delivered = nextAudit(watching);
    await writeFile(join(w3, "src", "a.py"), "old\nmine\n");
    await delivered;
    expect(audited(watching)).toEqual([[["written ../w3/src/a.py"], undefined]]);
  });

  it("records no deletion of a file its tool call made in another worktree when the walk after it had no notice of it yet", async () => {
    const { worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch));
    const w3 = worktrees[2]!;
    const path = join(w3, "src", "new.py");
    watch.hold(w3);
    await watching.bridge.begin("write-1", effectOf("write", { path }), { path });
    await writeFile(path, "n = 1\n");
    await watching.bridge.finish("write-1");
    await turn(watching);
    const recorded = [[["written ../w3/src/new.py"], undefined]];
    expect(audited(watching)).toEqual(recorded);
    watch.release(w3);
    await turn(watching);
    await turn(watching);
    expect(audited(watching)).toEqual(recorded);
  });
});

describe("a session's close and the watches of the other worktrees", () => {
  it("lets go of the watch of each worktree no session left watches it, so Git can remove it at once", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    const walks = noticedWalks(watch);
    const first = await session(worktrees[0]!, checkouts, walks);
    const second = await session(worktrees[1]!, checkouts, walks);
    await first.bridge.close();
    // The first session's walks watched `w2` until the second opened there, whose reader reads it; the open one still
    // watches the others.
    expect(watch.unwatched).toEqual([worktrees[1]!]);
    await second.bridge.close();
    // `w1`, the closed session's folder, its reader read: no walk watched it.
    expect(watch.unwatched.sort()).toEqual([main, worktrees[1]!, worktrees[2]!].sort());
    expect(runningIn(worktrees[2]!)).toEqual([]);
    git(main, "worktree", "remove", worktrees[2]!);
  });
});

describe("what a walk looks at in a watched worktree that no notice tells of", () => {
  it("reads a worktree whose folder was put in place of another though no notice came", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch));
    const w3 = worktrees[2]!;
    await watch.unnoticed(w3, async () => {
      await rename(w3, `${w3}-moved`);
      await cp(`${w3}-moved`, w3, { recursive: true });
    });
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, w3)).toEqual([0, 0, 3]);
  });

  it("reads every worktree once the repository's info/exclude stops ignoring a file, though no notice counted", async () => {
    const { main, worktrees, checkouts } = await repository();
    const w3 = worktrees[2]!;
    await writeFile(join(w3, "src", "gen.py"), "x = 1\n");
    const exclude = join(main, ".git", "info", "exclude");
    await writeFile(exclude, "gen.py\n");
    let excluded = true;
    const watch = new StampTreeWatch();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch), { ignores: path => excluded && path.endsWith("gen.py") });
    await writeFile(exclude, "");
    excluded = false;
    stats.length = 0;
    await turn(watching);
    // Each worktree's `src/gen.py` or `src/a.py` as Git now sees it, `main` included.
    expect(statsUnder(main, worktrees[1]!, w3)).toEqual([3, 3, 4]);
  });

  it("reads a worktree once its configuration names another excludes file, though no notice counted", async () => {
    const { main, worktrees, checkouts } = await repository();
    const watching = await session(worktrees[0]!, checkouts, noticedWalks());
    git(main, "config", "core.excludesFile", join(dirname(main), "global-ignore"));
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, worktrees[2]!)).toEqual([3, 3, 3]);
  });

  it("drops both nested index answers when the walk releases a worktree but keeps its parent", async () => {
    const { main, worktrees, checkouts } = await repository(["outer", "outer/lib"]);
    const root = worktrees[0]!;
    const nested = worktrees[1]!;
    const looks = new WorktreeLooks();
    const watching = await session(main, checkouts, noticedWalks(undefined, { looks }));
    const reads = new GitReads();
    const look = async () => {
      const result = await looks.look(reads, looks.begin(), root, [nested]);
      return [Array.from(result.nested.get(nested)!.keys()), result.forced.get(nested)];
    };
    expect(await look()).toEqual([[], ""]);
    // Moving the checkout leaves its index intact under main. The replacement has a different index.
    git(main, "worktree", "move", nested, join(dirname(main), "aside"));
    await turn(watching);
    expect(watching.checkouts.registered()).toEqual(new Set([main, root]));
    git(main, "worktree", "add", "--quiet", "--detach", nested);
    await writeFile(join(nested, ".gitignore"), "src/a.py\n");
    const blob = execFileSync("git", ["rev-parse", "HEAD:src/a.py"], { cwd: nested, encoding: "utf8" }).trim();
    execFileSync("git", ["update-index", "--index-info"], { cwd: nested, input: `100644 ${blob} 2\tconflict.py\n` });
    expect(await look()).toEqual([["conflict.py"], "src/a.py\0"]);
  });

  it("asks Git for the ignore files again after it could not name them, so a later change to one counts", async () => {
    const { main } = await repository();
    const looks = new WorktreeLooks();
    // A stopped `GitReads` starts no Git: each read answers as one past its time limit.
    const stopped = new GitReads();
    await stopped.stop();
    const failed = await looks.look(stopped, looks.begin(), main, []);
    const git = new GitReads();
    const named = await looks.look(git, looks.begin(), main, []);
    expect(failed.ignores).toBeUndefined();
    expect(lookMoved(failed, named)).toBe(true);
    expect(lookMoved(named, await looks.look(git, looks.begin(), main, []))).toBe(false);
    await writeFile(join(main, ".git", "info", "exclude"), "gen.py\n");
    expect(lookMoved(named, await looks.look(git, looks.begin(), main, []))).toBe(true);
  });

  // Only Linux has a mount table: the look reads one there alone, and its mount points are POSIX paths.
  it.runIf(process.platform === "linux")("reads a worktree a filesystem was mounted in, named as the mount table escapes it", async () => {
    const { main, worktrees, checkouts } = await repository();
    const w3 = worktrees[2]!;
    let table = "22 1 8:1 / / rw - ext4 /dev/sda1 rw\n";
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(new StampTreeWatch(), { looks: new WorktreeLooks({ mountInfo: () => table }) }));
    // A folder whose name holds a space, which the table writes as `\040`.
    table += `40 22 0:42 / ${join(w3, "build out").replaceAll(" ", "\\040")} rw - tmpfs tmpfs rw\n`;
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, w3)).toEqual([0, 0, 3]);
    table += `41 22 0:43 / ${join(dirname(w3), "elsewhere")} rw - tmpfs tmpfs rw\n`;
    stats.length = 0;
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, w3)).toEqual([0, 0, 0]);
  });

  it("reads a worktree whose nested checkout's merge stopped on a conflict that changed no file, though no notice counted", async () => {
    const { main, worktrees, checkouts } = await repository();
    const w3 = worktrees[2]!;
    const nested = join(w3, "lib");
    await mkdir(nested);
    await writeFile(join(nested, "b.py"), "b = 1\n");
    await writeFile(join(nested, "gone.py"), "gone = 1\n");
    git(nested, "init", "--quiet", "--initial-branch=main");
    git(nested, "add", ".");
    git(nested, "commit", "--quiet", "-m", "vendor");
    git(nested, "switch", "--quiet", "-c", "other");
    git(nested, "rm", "--quiet", "gone.py");
    git(nested, "commit", "--quiet", "-m", "other");
    git(nested, "switch", "--quiet", "-c", "ours", "main");
    await writeFile(join(nested, "gone.py"), "gone = 2\n");
    git(nested, "commit", "--quiet", "-am", "ours");
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(), { nested: [nested] });
    await turn(watching);
    stats.length = 0;
    // A modify/delete conflict keeps `gone.py` as it was: only the nested index's unmerged entries tell of it.
    expect(() => git(nested, "merge", "--quiet", "other")).toThrow();
    await turn(watching);
    const [mainStats, w2Stats, w3Stats] = statsUnder(main, worktrees[1]!, w3);
    expect({ mainStats, w2Stats, w3Read: w3Stats! > 0 }).toEqual({ mainStats: 0, w2Stats: 0, w3Read: true });
  });

  it("reads no worktree whose nested checkout's index was written again with nothing in it changed", async () => {
    const { main, worktrees, checkouts } = await repository();
    const w3 = worktrees[2]!;
    const nested = join(w3, "lib");
    await mkdir(nested);
    await writeFile(join(nested, "b.py"), "b = 1\n");
    git(nested, "init", "--quiet");
    git(nested, "add", ".");
    git(nested, "commit", "--quiet", "-m", "vendor");
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(), { nested: [nested] });
    await turn(watching);
    stats.length = 0;
    // As an editor's `git status` does when it refreshes the files' stat data.
    git(nested, "read-tree", "HEAD");
    git(nested, "status", "--porcelain");
    await turn(watching);
    expect(statsUnder(main, worktrees[1]!, w3)).toEqual([0, 0, 0]);
  });
});

/**
 * A session watching `roots` whose reads find nothing, each read of a root put in `scans`, and which takes nothing. With
 * `gaveUp`, each read gave up on a path it met (`SourceScan.gaveUp`).
 */
function watcherOf(roots: readonly string[], scans: string[], gaveUp = false): WorktreeWatcher {
  return {
    clock: async () => Date.now(),
    start: () => ({
      worktrees: new Set(roots), checkout: undefined, firstSight: new Set(), startedAt: 0, heads: new Set(), unmerged: new Set(),
      scan: async ({ root }) => {
        scans.push(root);
        return {
          sources: new Map(), failedRoots: new Set(), errors: [], unread: new Map(), firstSeen: new Map(), checkouts: new Set([root]),
          unmerged: new Map(), lateListings: new Map(), seen: { folders: new Set([""]), leftOut: new Set() }, ...(gaveUp ? { gaveUp: true as const } : {}),
        };
      },
      holdsRefusal: () => false,
      take: async () => undefined,
    }),
  };
}

/**
 * Resolves `ms` after `startedAt` (`Date.now()`). The reread is timed by the walks' own timers against the wall clock,
 * between reads that spawn Git: fake timers would hold those back, so these tests wait in real time.
 */
function until(startedAt: number, ms: number): Promise<void> {
  const { promise, resolve } = Promise.withResolvers<void>();
  setTimeout(resolve, Math.max(0, startedAt + ms - Date.now()));
  return promise;
}

describe("the reread of a worktree no notice told of a change in", () => {
  it("reads a worktree whose last read is the period old though every session watching it is idle", async () => {
    const { worktrees, checkouts } = await repository();
    const watch = new StampTreeWatch();
    // A program declares that the session wrote every file of `w3`: a write there is its own with no call of its own.
    const watching = await session(worktrees[0]!, checkouts, noticedWalks(watch, { fullWalkMs: 300 }), declaring(worktrees[2]!));
    // The edit the reread finds reaches the session's auditor. That reread is due 300 ms after the last read, and its
    // walk then waits as long as the walk before it took (the walks' gap): on a loaded Windows runner that was more
    // than the 5 s this test once waited. So the test waits for the delivery itself, up to the test's own limit.
    const delivered = Promise.withResolvers<void>();
    const audit = watching.auditGeneratedEdits.getMockImplementation()!;
    watching.auditGeneratedEdits.mockImplementation(async (sessionId, batch) => {
      delivered.resolve();
      return await audit(sessionId, batch);
    });
    // A write through a hard link: the system tells of none.
    await watch.unnoticed(worktrees[2]!, () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"));
    // No event of the session's asks for a walk from here on.
    await delivered.promise;
    expect(audited(watching)).toEqual([[["written ../w3/src/a.py"], undefined]]);
  });

  it("walks no worktree while every session is idle when no notice tells of a change, as every walk reads them all", async () => {
    const { worktrees } = await repository(["w1"]);
    const scans: string[] = [];
    const watch = new WorktreeWalks({ gapMs: 0, fullWalkMs: 300 }).watch(watcherOf([worktrees[0]!], scans));
    watch.request();
    await watch.settled();
    await until(Date.now(), 1_000);
    expect(scans).toHaveLength(1);
    await watch.close();
  });

  // A path gone as the read looked, no place, may have moved where it did not look: the next walk reads the worktree
  // again, as after a folder it could not list.
  it("reads a watched worktree again at the next walk, though no notice tells of a change, after a read that gave up on a path it met", async () => {
    const { worktrees } = await repository(["w1"]);
    for (const gaveUp of [false, true]) {
      const scans: string[] = [];
      const watch = noticedWalks().watch(watcherOf([worktrees[0]!], scans, gaveUp));
      watch.request();
      await watch.settled();
      watch.request();
      await watch.settled();
      expect(scans).toHaveLength(gaveUp ? 2 : 1);
      await watch.close();
    }
  });

  it("rereads in time though the timer fired before the read was due", async () => {
    const { worktrees } = await repository(["w1"]);
    const scans: string[] = [];
    const watch = noticedWalks(new StampTreeWatch(), { fullWalkMs: 600 }).watch(watcherOf([worktrees[0]!], scans));
    watch.request();
    await watch.settled();
    // The clock the reads are timed by runs 300 ms behind the timer from here on.
    const now = Date.now.bind(Date);
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now() - 300);
    try {
      await vi.waitFor(() => expect(scans).toHaveLength(2), { timeout: 3_000 });
    } finally {
      clock.mockRestore();
      await watch.close();
    }
  });

  it("rereads for the sessions left when the one a reread was timed for closes before its walk began", async () => {
    const { worktrees } = await repository(["w1", "w2"]);
    const [w1, w2] = [worktrees[0]!, worktrees[1]!];
    const scans: string[] = [];
    const walks = new WorktreeWalks({
      gapMs: 1_500, fullWalkMs: 3_000, notices: new WorktreeNotices({ treeWatch: new StampTreeWatch(), platform: "darwin" }),
    });
    const [first, second] = [walks.watch(watcherOf([w1], scans)), walks.watch(watcherOf([w2], scans))];
    const startedAt = Date.now();
    const at = (ms: number): Promise<void> => until(startedAt, ms);
    first.request();
    await first.settled();
    await at(750);
    second.request();
    await second.settled();
    // A walk that reads nothing: the first session's next may begin only once its gap is over, at 3,750 ms.
    await at(2_250);
    first.request();
    await first.settled();
    // At 3,000 ms the first session's worktree is due, and the reread waits for its gap; it closes meanwhile.
    await at(3_350);
    await first.close();
    // The second session's worktree is due at 3,750 ms.
    await vi.waitFor(() => expect(scans.filter(root => root === w2)).toHaveLength(2), { timeout: 3_000 });
    expect(Date.now() - startedAt).toBeGreaterThan(3_700);
    await second.close();
  });
});

describe("the time between a session's walks", () => {
  /**
   * The wait the walk after one of the worktree in `roots` is timed for (`setTimeout`'s delay, in ms), its session
   * asking for it as that walk ends. That walk works `work` ms on every clock, then the time of day moves on `stood` ms
   * while the clock timers run on stands still: a suspend inside the walk on Linux, or the system's clock set on.
   */
  async function waitAfter(roots: readonly string[], { work, stood }: { work: number; stood: number }): Promise<unknown[]> {
    const walks = new WorktreeWalks({ gapMs: 0 });
    let walked = 0;
    const watch = walks.watch(scanning(watcherOf(roots, []), () => {
      if (walked++ > 0) return;
      vi.advanceTimersByTime(work);
      vi.setSystemTime(Date.now() + stood);
    }));
    const timed = vi.spyOn(globalThis, "setTimeout");
    try {
      vi.useFakeTimers({ toFake: ["Date", "performance"] });
      watch.request();
      await walks.idle();
      timed.mockClear();
      watch.request();
      return timed.mock.calls.map(([, ms]) => ms);
    } finally {
      timed.mockRestore();
      vi.useRealTimers();
      await watch.close();
    }
  }

  it("waits as long after a walk as the walk took", async () => {
    const { worktrees } = await repository(["w1"]);
    expect(await waitAfter(worktrees, { work: 300, stood: 0 })).toEqual([300]);
  });

  it("waits as long after a walk as the walk took though the time of day moved on an hour more inside it", async () => {
    const { worktrees } = await repository(["w1"]);
    expect(await waitAfter(worktrees, { work: 300, stood: 3_600_000 })).toEqual([300]);
  });

  // What settles a session is what the walk it asked for finds. Its gap is the walks' pace, and a machine that stood
  // still inside the walk before it lengthens that gap by as long as it stood.
  it("settles a session's ask once the walk for it has run, with no wait for its gap", async () => {
    const { worktrees } = await repository(["w1"]);
    const scans: string[] = [];
    const watch = new WorktreeWalks({ gapMs: 3_600_000 }).watch(watcherOf(worktrees, scans));
    try {
      watch.request();
      await watch.settled();
      watch.request();
      await watch.settled();
      expect(scans).toHaveLength(2);
    } finally {
      await watch.close();
    }
  });

  it("keeps the gap of a session that settles while it takes a walk it did not ask for", async () => {
    const { worktrees } = await repository(["w1"]);
    const walks = new WorktreeWalks({ gapMs: 3_600_000 });
    const held = Promise.withResolvers<void>();
    const taking = Promise.withResolvers<void>();
    let takes = 0;
    const first = walks.watch(taken(watcherOf(worktrees, []), async () => {
      if (takes++ === 0) return;
      taking.resolve();
      await held.promise;
    }));
    const timed = vi.spyOn(globalThis, "setTimeout");
    let second: WorktreeWatch | undefined;
    try {
      first.request();
      await first.settled();
      // The second session's first walk reads the worktree the first watches, so the first takes it too.
      second = walks.watch(watcherOf(worktrees, []));
      second.request();
      await taking.promise;
      const settled = first.settled();
      held.resolve();
      await settled;
      timed.mockClear();
      first.request();
      const delays = timed.mock.calls.map(([, ms]) => Number(ms));
      expect(delays.filter(ms => ms > 3_000_000)).toHaveLength(1);
    } finally {
      timed.mockRestore();
      await Promise.all([first.close(), second?.close()]);
    }
  });
});

/** `watcher`, calling `during` as each read of a worktree begins. */
function scanning(watcher: WorktreeWatcher, during: () => void): WorktreeWatcher {
  return { ...watcher, start: () => {
    const walk = watcher.start()!;
    return { ...walk, scan: async request => {
      during();
      return await walk.scan(request);
    } };
  } };
}

/** `watcher`, taking each walk through `take`. */
function taken(watcher: WorktreeWatcher, take: () => Promise<void>): WorktreeWatcher {
  return { ...watcher, start: () => ({ ...watcher.start()!, take }) };
}

describe("the walks of each repository", () => {
  it("drops a repository's walk once no session watches it, and takes it back for a session it was handed to", async () => {
    const repositories = new RepositoryWorktreeWalks();
    const walks = repositories.of("r");
    const watch = walks.watch(watcherOf([], []));
    expect(repositories.of("r")).toBe(walks);
    await watch.close();
    const handed = repositories.of("r");
    expect(handed).not.toBe(walks);
    await handed.watch(watcherOf([], [])).close();
    // Dropped again, then watched by a session it was handed to before that.
    handed.watch(watcherOf([], []));
    expect(repositories.of("r")).toBe(handed);
  });
});

/** What a test learns of a take (`takerOf`), and what holds its read once it started. */
interface TakeSteps {
  /** Called as the take asks the walks for its turn to read. */
  readonly asked?: () => void;
  /** Called as its read starts. */
  readonly entered?: () => void;
  readonly until?: Promise<void>;
}

/**
 * A session like {@link watcherOf}'s whose take reads in the walk's turn for it: it puts `<name> reads` in `takes`, waits
 * for `until`, then puts `<name> read`; a read whose `until` rejects fails.
 */
function takerOf(roots: readonly string[], name: string, takes: string[], steps: TakeSteps = {}): WorktreeWatcher {
  const watcher = watcherOf(roots, []);
  return {
    clock: watcher.clock,
    start: () => {
      const walk = watcher.start()!;
      return {
        ...walk,
        take: async (_walk, inTurn) => {
          const read = inTurn(async () => {
            takes.push(`${name} reads`);
            steps.entered?.();
            await steps.until;
            takes.push(`${name} read`);
          });
          steps.asked?.();
          await read;
        },
      };
    },
  };
}

describe("the sessions taking one walk", () => {
  // At the end of the first pass over a repository of many worktrees, every session that joined while the first walk
  // read took its first sight of all of them at once: on Windows the reads held each other, and every session's hooks,
  // for seconds. What each then audits on its own lane takes no turn: a session held there holds back no other.
  it("has the sessions taking a walk read it one after another: each reads once the last one's read ended", async () => {
    const { worktrees } = await repository(["w1"]);
    const walks = new WorktreeWalks({ gapMs: 0 });
    const takes: string[] = [];
    const first = Promise.withResolvers<void>();
    const reading = Promise.withResolvers<void>();
    const asked = Promise.withResolvers<void>();
    const a = walks.watch(takerOf([worktrees[0]!], "a", takes, { until: first.promise, entered: reading.resolve }));
    const b = walks.watch(takerOf([worktrees[0]!], "b", takes, { asked: asked.resolve }));
    a.request();
    // The first read has started and is held; the second take has asked for its turn: it has not started reading.
    await Promise.all([reading.promise, asked.promise]);
    expect(takes).toEqual(["a reads"]);
    first.resolve();
    await a.settled();
    await b.settled();
    expect(takes).toEqual(["a reads", "a read", "b reads", "b read"]);
    await Promise.all([a.close(), b.close()]);
  });

  it("hands the next session its turn when a read fails", async () => {
    const { worktrees } = await repository(["w1"]);
    const walks = new WorktreeWalks({ gapMs: 0 });
    const takes: string[] = [];
    const failing = Promise.withResolvers<void>();
    const reading = Promise.withResolvers<void>();
    const asked = Promise.withResolvers<void>();
    const a = walks.watch(takerOf([worktrees[0]!], "a", takes, { until: failing.promise, entered: reading.resolve }));
    const b = walks.watch(takerOf([worktrees[0]!], "b", takes, { asked: asked.resolve }));
    a.request();
    // The first read is held while the second take asks its turn; then the first read fails.
    await Promise.all([reading.promise, asked.promise]);
    failing.reject(new Error("the read failed"));
    await a.settled();
    await b.settled();
    expect(takes).toEqual(["a reads", "b reads", "b read"]);
    await Promise.all([a.close(), b.close()]);
  });

  // The first walk fails `a`'s preparation; a walk failed whole would be walked again, preparing again.
  it.each([
    ["throws", (): Promise<void> => { throw new Error("the preparation failed"); }],
    ["rejects", (): Promise<void> => Promise.reject(new Error("the preparation failed"))],
  ])("walks once for every session when one session's preparation %s", async (_how, fail) => {
    const { worktrees } = await repository(["w1"]);
    const walks = new WorktreeWalks({ gapMs: 0 });
    const took: string[] = [];
    let tries = 0;
    const a = walks.watch({
      ...taken(watcherOf([worktrees[0]!], []), async () => { took.push("a"); }),
      prepare: () => (tries++ === 0 ? fail() : undefined),
    });
    const b = walks.watch(taken(watcherOf([worktrees[0]!], []), async () => { took.push("b"); }));
    a.request();
    await a.settled();
    await b.settled();
    expect({ tries, took: took.toSorted() }).toEqual({ tries: 1, took: ["a", "b"] });
    await Promise.all([a.close(), b.close()]);
  });
});


describe("walks of sessions out of step", () => {
  it("reads a worktree for the first time once, though a session asks for a walk while another's walk reads it", async () => {
    const { worktrees, checkouts } = await repository();
    const deep = join(worktrees[2]!, "deep");
    await mkdir(deep);
    const walks = noticedWalks();
    const first = await opened(worktrees[0]!, checkouts, walks);
    const hold = holdListing(deep);
    await first.bridge.checkpoint("turn");
    // The first session's walk is reading `w3` for the first time as the second session opens and asks for its own.
    await hold.entered;
    const second = await opened(worktrees[1]!, checkouts, walks);
    await second.bridge.checkpoint("turn");
    hold.release();
    await first.bridge.settleWorktreeWalk();
    await second.bridge.settleWorktreeWalk();
    await turn(second);
    expect(reads.get(join(worktrees[2]!, "src", "a.py"))).toBe(1);
  });
});

describe("the other worktrees of a session in a nested worktree", () => {
  it("records no change of its checkout's other files when a session in another worktree starts or closes", async () => {
    const { main, worktrees, checkouts } = await repository(["w1"]);
    await mkdir(join(main, "lib"), { recursive: true });
    await mkdir(join(main, "pkg"), { recursive: true });
    await writeFile(join(main, "lib", "c.py"), "c = 1\n");
    await writeFile(join(main, "pkg", "b.py"), "b = 1\n");
    // The nested worktree is untracked in `main`, as a coding agent's worktrees in `.claude/worktrees` are.
    await writeFile(join(main, ".gitignore"), "nested/\n");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "more");
    const nested = join(main, "nested");
    git(main, "worktree", "add", "--quiet", "--detach", nested);
    checkouts.push(nested);
    await awaitClockAfter(join(nested, "lib", "c.py"));
    const walks = new WorktreeWalks({ gapMs: 0 });
    // Opened in `nested/pkg`: its checkout is `nested`, which it does not watch, and `main` holds it.
    const inner = await session(join(nested, "pkg"), checkouts, walks);
    const steps: Array<[string, unknown]> = [];
    const record = (step: string): void => {
      steps.push([step, audited(inner)]);
      inner.auditGeneratedEdits.mockClear();
    };
    const other = await session(worktrees[0]!, checkouts, walks);
    await turn(inner, other, inner);
    record("another session started");
    await other.bridge.close();
    await turn(inner, inner);
    record("it closed");
    const again = await session(worktrees[0]!, checkouts, walks);
    await turn(inner, again, inner);
    record("another started again");
    await shell(inner.bridge, "shell-1", () => writeFile(join(main, "lib", "c.py"), "c = 1\nmain\n"), main);
    // The write reaches the session at a turn's walk, though not always the first after it (on Windows a later walk
    // finds it), so the session turns until one does; the case still asks that it is the call's own.
    await turn(inner, inner);
    while (inner.auditGeneratedEdits.mock.calls.length === 0) await turn(inner, inner);
    record("it wrote in main");
    expect(steps).toEqual([
      ["another session started", []],
      ["it closed", []],
      ["another started again", []],
      ["it wrote in main", [[["written ../../lib/c.py"], undefined]]],
    ]);
  });

  it("records its own edit of a file in the folder that holds its worktree once, as its tool call made it", async () => {
    const { main, checkouts } = await repository([]);
    await mkdir(join(main, ".agent"));
    await writeFile(join(main, ".agent", "notes.py"), "n = 1\n");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "notes");
    const nested = join(main, ".agent", "worktrees", "a");
    git(main, "worktree", "add", "--quiet", "--detach", nested);
    checkouts.push(nested);
    await awaitClockAfter(join(nested, "src", "a.py"));
    const inA = await session(nested, checkouts, new WorktreeWalks({ gapMs: 0 }));
    const path = join(main, ".agent", "notes.py");
    await inA.bridge.begin("write-1", effectOf("write", { path }), { path });
    await writeFile(path, "n = 1\nmine\n");
    await inA.bridge.finish("write-1");
    await turn(inA, inA);
    // Its walk of `main` named the file `../../../.agent/notes.py`, and recorded the edit again under that name.
    expect(audited(inA)).toEqual([[["written ../../notes.py"], undefined]]);
  });
});

describe("what the walks tell whoever counts their reads", () => {
  it("tells of each first read of a worktree, each read that found every file as before, and each that found a change", async () => {
    const { worktrees, checkouts } = await repository();
    const counts = countedReads();
    try {
      // Every walk reads every worktree, so a walk after nothing changed reads each again.
      const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0, fullWalkMs: 0 }));
      // However many walks the session's opening asked for, `main`, `w2` and `w3` were each read first once.
      expect(counts.take().first).toBe(3);
      await turn(watching);
      const idle = counts.take();
      expect({ first: idle.first, changed: idle.changed, threeByWalk: idle.unchanged > 0 && idle.unchanged % 3 === 0 }).toEqual({ first: 0, changed: 0, threeByWalk: true });
      await writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n");
      await awaitClockAfter(join(worktrees[2]!, "src", "a.py"));
      await turn(watching);
      const written = counts.take();
      expect({ first: written.first, changed: written.changed }).toEqual({ first: 0, changed: 1 });
    } finally {
      counts.stop();
    }
  });

  it("tells of no read of a worktree a walk hands on as it kept it", async () => {
    const { worktrees, checkouts } = await repository();
    const counts = countedReads();
    try {
      const watching = await session(worktrees[0]!, checkouts, noticedWalks());
      counts.take();
      await writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n");
      await awaitClockAfter(join(worktrees[2]!, "src", "a.py"));
      await turn(watching);
      // Only `w3` had a notice: `main` and `w2` are handed on as kept, unread.
      expect(counts.take()).toEqual({ first: 0, unchanged: 0, changed: 1 });
    } finally {
      counts.stop();
    }
  });
});

interface ReadCounts {
  first: number;
  unchanged: number;
  changed: number;
}

/**
 * Counts what the walks tell of their reads on the channel a load test subscribes to through the inspector, as it
 * does: a read is a first read, else one that found every file as before or one that found a change.
 */
function countedReads(): { take: () => ReadCounts; stop: () => void } {
  let counts: ReadCounts = { first: 0, unchanged: 0, changed: 0 };
  const listener = (message: unknown): void => {
    const read = message as { readonly kind?: string; readonly first?: boolean; readonly changed?: boolean };
    if (read.kind !== "read") return;
    if (read.first === true) counts.first += 1;
    else if (read.changed === true) counts.changed += 1;
    else counts.unchanged += 1;
  };
  subscribe("rerail:worktree-walks", listener);
  return {
    take: () => {
      const taken = counts;
      counts = { first: 0, unchanged: 0, changed: 0 };
      return taken;
    },
    stop: () => unsubscribe("rerail:worktree-walks", listener),
  };
}
