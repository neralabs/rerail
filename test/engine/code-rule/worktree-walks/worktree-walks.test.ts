import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { mkdir, writeFile } from "node:fs/promises";
import { setImmediate as immediate, setTimeout as sleep } from "node:timers/promises";
import { basename, dirname, join, resolve, sep } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { WorktreeNotices } from "../../../../src/engine/code-rule/worktree-notices.js";
import { sameObservation, TextRoom, WorktreeWalks, type ReadTurn, type WatcherWalk, type WorktreeWatcher } from "../../../../src/engine/code-rule/worktree-walks.js";
import { StampTreeWatch } from "./support/stamp-tree-watch.js";
import { counted } from "./support/worktree-walks-mocks.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { attributed, audited, audits, awaitClockAfter, commanded, daemonOf, daemons, declaring, edits, git, holdListing, holdOpening, listings, opened, reads, registerWorktreeWalksCleanup, releases, repository, session, shell, texts, turn, within, type Rules, type Session } from "./support/worktree-walks-harness.js";

vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/worktree-walks-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/worktree-walks-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/worktree-walks-mocks.js")).mockGit(await importOriginal()));

// Each test opens several sessions and walks four or five checkouts many times over.
vi.setConfig({ testTimeout: 60_000 });

registerWorktreeWalksCleanup();

/** The files `twoBranches` commits in `src/`, each `TWO_BRANCH_FILE_BYTES` long on both branches. */
const TWO_BRANCH_FILES = ["f0.py", "f1.py", "f2.py", "f3.py", "f4.py", "f5.py"];
const TWO_BRANCH_FILE_BYTES = 23;
/** The files a command of `commandLook` writes in the worktree's `src/`, each `TWO_BRANCH_FILE_BYTES` long. */
const COMMAND_FILES = ["h0.py", "h1.py", "h2.py", "h3.py", "h4.py", "h5.py"];
/** Files of the same size another writer leaves in the worktree's `src/` before the command (`CommandLook.others`). */
const OTHER_FILES = ["g0.py", "g1.py", "g2.py", "g3.py", "g4.py", "g5.py"];
/** A wait past the file's `testTimeout`, so the next part has to wait for every take. */
const UNREACHED_WAIT_MS = 600_000;
/** Files under `src/` a command rewrites with the text they had: more than `UNCHANGED_ROOM` holds. */
const UNCHANGED_FILES = Array.from({ length: 40 }, (_, index) => `u${index}.py`);
/** Room for twice the sixteen files a walk reads at one time, in whatever order, and for fewer than it reads in all. */
const UNCHANGED_ROOM = 32 * TWO_BRANCH_FILE_BYTES;

describe("WorktreeWalks", () => {
  it("holds one observation of each file of the worktrees its sessions watch, however many sessions watch them", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    await session(worktrees[0]!, checkouts, walks);
    expect(walks.observations()).toBe(3);
    await session(worktrees[1]!, checkouts, walks);
    // Two sessions watch `main` and `w3`, and leave each other's folder to that folder's reader: each of their files is
    // held once, and read once.
    expect(walks.observations()).toBe(2);
    expect(reads.get(join(worktrees[2]!, "src", "a.py"))).toBe(1);
  });

  it("tells a file's own read error from its folder's, though both say the same", () => {
    const own = { path: "src/a.py", language: "python", readError: "EACCES: permission denied" } as const;
    expect(sameObservation(own, { ...own })).toBe(true);
    expect(sameObservation({ ...own, errorOfFolder: true }, own)).toBe(false);
  });

  // #534: each session watching the worktree recorded the change, sessions that never touched it included. A change no
  // agent claims is audited once, as unattributed, by the reader that hands it first, and steers no one.
  it("records a shell write in a worktree that no session made once, as unattributed, read once for every session watching it", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const second = await session(worktrees[1]!, checkouts, walks);
    const path = join(worktrees[2]!, "src", "a.py");
    // The call runs in the second session's own folder, not in `w3`: no agent claims the write there.
    await shell(second.bridge, "shell-1", () => writeFile(path, "old\nmine\n"), worktrees[1]!);
    await turn(second, first);
    // Whichever session's reader hands it first audits it: once, between them.
    expect([...attributed(first), ...attributed(second)]).toEqual([[["../w3/src/a.py"], "log", "unattributed"]]);
    expect(reads.get(path)).toBe(2);
  });

  // #535 and #534: the writer was told nothing, and every other session recorded its write.
  it("steers the session whose call ran in a worktree on its shell write there, and no other session records it", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const second = await session(worktrees[1]!, checkouts, walks);
    await shell(second.bridge, "shell-1", () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"), join(worktrees[2]!, "src"));
    await turn(second, first);
    expect([attributed(first), attributed(second)]).toEqual([[], [[["../w3/src/a.py"], undefined, "writer"]]]);
  });

  it("leaves a worktree a session is open in to that session: its shell write there steers it, and no other session records it", async () => {
    const { main, checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    // The session in the main checkout watches `w1`, which the reader of the session open there reads instead.
    const watcher = await session(main, checkouts, walks);
    const inside = await session(worktrees[0]!, checkouts, walks);
    await shell(inside.bridge, "shell-1", () => writeFile(join(worktrees[0]!, "src", "a.py"), "old\nmine\n"));
    await turn(inside, watcher);
    expect([attributed(inside), attributed(watcher)]).toEqual([[[["src/a.py"], undefined, "writer"]], []]);
  });

  it("takes an edit tool's write into another worktree as its writer's, wherever the agent was, and no session records a copy", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const watcher = await session(worktrees[1]!, checkouts, walks);
    const writer = await session(worktrees[0]!, checkouts, walks);
    const path = join(worktrees[2]!, "src", "a.py");
    // The edit tool runs where the agent is, in its own folder, and names the file it writes.
    const input = { file_path: path, content: "old\nmine\n" };
    await writer.bridge.begin("write-1", effectOf("write", input), input, undefined, worktrees[0]!);
    await writeFile(path, "old\nmine\n");
    await writer.bridge.finish("write-1");
    await turn(writer, watcher);
    expect(attributed(watcher)).toEqual([]);
    expect(attributed(writer).map(([paths]) => paths)).toEqual([["../w3/src/a.py"]]);
  });

  // Review of #738 (B1): a session opened in a subfolder judges that folder alone, not its whole checkout.
  it("audits once a session's change in its worktree outside the folder it opened in, a subfolder, and records no copy", async () => {
    const { main, checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const watcher = await session(main, checkouts, walks);
    await mkdir(join(worktrees[0]!, "pkg"), { recursive: true });
    const inside = await session(join(worktrees[0]!, "pkg"), checkouts, walks);
    // Its command runs at the top of its worktree, outside its folder, where both sessions' walks find what it wrote.
    await shell(inside.bridge, "shell-1", () => writeFile(join(worktrees[0]!, "src", "a.py"), "old\nmine\n"), worktrees[0]!);
    // The subfolder session's edit tool writes outside its folder: its result checked it, so no one records a copy.
    const edited = join(worktrees[0]!, "src", "b.py");
    const input = { file_path: edited, content: "b = 1\n" };
    await inside.bridge.begin("write-1", effectOf("write", input), input);
    await writeFile(edited, "b = 1\n");
    await inside.bridge.finish("write-1");
    await turn(inside, watcher);
    expect(attributed(watcher)).toEqual([]);
    expect(attributed(inside).flatMap(([paths]) => paths).toSorted()).toEqual(["../src/a.py", "../src/b.py"]);
  });

  // Review of #738 (F1): the session's own folder walk recorded its write before it closed.
  it("records no copy of a session's write in its own worktree once it closed before another session's walk, and takes the next change there as its writer's", async () => {
    const { main, checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const watcher = await session(main, checkouts, walks);
    const inside = await session(worktrees[0]!, checkouts, walks);
    await shell(inside.bridge, "shell-1", () => writeFile(join(worktrees[0]!, "src", "a.py"), "old\nmine\n"));
    await inside.bridge.checkpoint("turn");
    await inside.bridge.close();
    await turn(watcher);
    expect(attributed(watcher)).toEqual([]);
    // With no reader of `w1` left, the watcher's walk reads it: its own command's change there is its writer's.
    await shell(watcher.bridge, "shell-1", () => writeFile(join(worktrees[0]!, "src", "a.py"), "old\nmine\ntheirs\n"), worktrees[0]!);
    await turn(watcher);
    expect(attributed(watcher)).toEqual([[["../w1/src/a.py"], undefined, "writer"]]);
  });

  it("credits a write in a worktree to no session whose call was running elsewhere as it was made", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const second = await session(worktrees[1]!, checkouts, walks);
    // The first session's long command runs in its own folder while the second writes in `w3` from there.
    await first.bridge.begin("long-1", effectOf("shell", { command: "npm test" }), { command: "npm test" }, undefined, worktrees[0]!);
    await shell(second.bridge, "shell-1", () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"), worktrees[2]!);
    await first.bridge.finish("long-1");
    await turn(second, first);
    expect([attributed(first), attributed(second)]).toEqual([[], [[["../w3/src/a.py"], undefined, "writer"]]]);
  });

  it("reads a worktree added while two sessions in the main checkout are open once for both, from the calls there that register it, and audits a shell write there once", async () => {
    const { main, checkouts } = await repository([]);
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(main, checkouts, walks);
    const second = await session(main, checkouts, walks);
    const worktree = join(dirname(main), "w");
    git(main, "worktree", "add", "--quiet", "-b", "w", worktree);
    checkouts.push(worktree);
    const path = join(worktree, "src", "a.py");
    await awaitClockAfter(path);
    // Each session runs a command in the new worktree, which registers it, so each has read it.
    await shell(first.bridge, "shell-1", () => undefined, worktree);
    await turn(first);
    await shell(second.bridge, "shell-2", () => undefined, worktree);
    await turn(second);
    // The first appends to a file there from the shell; the other runs a command that writes nothing. The command ends
    // once the filesystem clock has passed the write's stamp: a walk that begins within the write's clock tick cannot
    // tell it from a later write of the same size in that tick, and rightly reads the file again at the next walk.
    await shell(first.bridge, "shell-3", async () => {
      await writeFile(path, "old\nmine\n");
      await awaitClockAfter(path);
    }, worktree);
    await turn(first);
    await shell(second.bridge, "shell-4", () => undefined);
    await turn(second, first);
    // One walk reads the file for both sessions, as the worktree first and after the write. The first session's call ran
    // in the worktree, so the write is its own: it alone audits it, once.
    expect(reads.get(path)).toBe(2);
    expect([attributed(first), attributed(second)]).toEqual([[[["../w/src/a.py"], undefined, "writer"]], []]);
  });

  // Every file of a worktree a command adds is stamped since the session opened. Git's listing, asked before the walk
  // reads the first of them, names each as holding HEAD's text, which the session's first sight leaves to its snapshot:
  // the walk keeps the text of none, but of a `.gitignore` whose rules the session keeps, which its first sight takes
  // whatever Git says, of a file written after the walk began, which Git cannot have judged as the walk read it, and of
  // one the command changed after its checkout, which the listing does not name at HEAD: its text is the session's edit.
  // The walk reads each other file once; a later walk reads that one again, as it does any file written as it read.
  it.each<{ held: string; keepsIgnoreRules: boolean; changed?: string; written: string[]; kept: number }>([
    { held: "no file", keepsIgnoreRules: false, written: [], kept: 0 },
    { held: "the .gitignore whose rules the session keeps", keepsIgnoreRules: true, written: [], kept: 6 },
    { held: "a file written after the walk began", keepsIgnoreRules: false, written: ["src/f0.py"], kept: 23 },
    { held: "a file the command changed after its checkout", keepsIgnoreRules: false, changed: "src/a.py", written: [], kept: 9 },
  ])("holds the text of $held of a worktree a command adds, each file read once", async ({ keepsIgnoreRules, changed, written, kept }) => {
    const { main, checkouts } = await repository([]);
    const contents = new Map([[".gitignore", "dist/\n"], ...Array.from({ length: 8 }, (_, index): [string, string] => [`src/f${index}.py`, `def f${index}():\n    return 1\n`])]);
    for (const [name, content] of contents) await writeFile(join(main, name), content);
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "files");
    const seer = await session(main, checkouts, new WorktreeWalks({ gapMs: 0 }), { keepsIgnoreRules });
    const worktree = join(dirname(main), "w");
    git(main, "worktree", "add", "--quiet", "-b", "w", worktree);
    checkouts.push(worktree);
    if (changed !== undefined) await writeFile(join(worktree, changed), "old\nmine\n");
    const names = [...contents.keys(), "src/a.py"];
    const files = names.map(name => join(worktree, name));
    // The walk begins once the filesystem clock has passed the files' stamps, so each holds what it read.
    for (const file of files) await awaitClockAfter(file);
    const hold = holdListing(join(worktree, "src"));
    const walked = shell(seer.bridge, "shell-1", () => undefined, worktree).then(async () => await turn(seer));
    await hold.entered;
    for (const name of written) await writeFile(join(worktree, name), contents.get(name)!);
    hold.release();
    await walked;
    const unwritten = names.filter(name => !written.includes(name)).map(name => join(worktree, name));
    expect({ reads: unwritten.map(file => reads.get(file)), kept: files.reduce((bytes, file) => bytes + (texts.get(file) ?? 0), 0) })
      .toEqual({ reads: unwritten.map(() => 1), kept });
  });

  // A walk keeps each text a session may take until every session has taken it, and a session takes every file of a
  // worktree Git added since it opened once a command commits there, and every file a branch switch rewrote. With room
  // for two files' text, the walk reads two, leaves the rest unread for the next walk, which begins once the session has
  // taken this one, however long its own work lasts, and the session judges each part from the HEAD it judged the
  // first from, its first sight of a new worktree open until the last: each file is read once and judged as one walk with
  // room for all judges it, the files the command wrote and committed as its own, those another writer wrote before it as
  // that writer's first sight.
  it.each<CommandLook>([
    {
      command: "writes and commits in a worktree Git added since the session opened", known: false, others: OTHER_FILES,
      read: ["a.py", ...TWO_BRANCH_FILES, ...OTHER_FILES, ...COMMAND_FILES],
      run: worktree => {
        git(worktree, "add", ...COMMAND_FILES.map(name => `src/${name}`));
        git(worktree, "commit", "--quiet", "-m", "written");
      },
    },
    {
      command: "writes and switches the branch of a worktree the session knows", known: true, others: [], read: [...TWO_BRANCH_FILES, ...COMMAND_FILES],
      run: worktree => git(worktree, "switch", "--quiet", "two"),
    },
  ])("reads no more than two files' worth of text the session has yet to take after a command $command, and judges each file as one walk would", async command => {
    const whole = await commandLook(command);
    const { held, reads, edits } = await commandLook(command, 2 * TWO_BRANCH_FILE_BYTES);
    expect(held).toBeGreaterThan(TWO_BRANCH_FILE_BYTES);
    expect(held).toBeLessThanOrEqual(2 * TWO_BRANCH_FILE_BYTES);
    expect({ reads, edits }).toEqual({ reads: whole.reads, edits: whole.edits });
  });

  // A read gives its room back when it kept no text, so a walk that keeps none reads a worktree whole though its room is
  // too small for all the files it reads: no file is refused room. The first walk reads files older than the session,
  // which take none; a later one reads the files a command rewrote with the text they had, and each takes room first.
  it("reads a worktree whole in each walk that keeps no text, with room for fewer files than it reads", async () => {
    const { main, checkouts, worktrees: [worktree] } = await repository(["w"]);
    const files = [...TWO_BRANCH_FILES, ...UNCHANGED_FILES].map(name => join(worktree!, "src", name));
    await writeSame(files);
    const fits = vi.spyOn(TextRoom.prototype, "take");
    const seer = await session(main, checkouts, new WorktreeWalks({ gapMs: 0, textBytes: UNCHANGED_ROOM }), { works: [main] });
    await shell(seer.bridge, "shell-1", () => undefined, worktree);
    await turn(seer);
    const firstSight = files.map(file => reads.get(file));
    await shell(seer.bridge, "shell-2", async () => await writeSame(files.slice(TWO_BRANCH_FILES.length)), worktree);
    await turn(seer);
    expect({ firstSight, fits: fits.mock.results.map(({ value }) => value as boolean) })
      .toEqual({ firstSight: files.map(() => 1), fits: UNCHANGED_FILES.map(() => true) });
    expect({ reads: files.map(file => reads.get(file)), audits: audited(seer) })
      .toEqual({ reads: files.map((_, index) => index < TWO_BRANCH_FILES.length ? 1 : 2), audits: [] });
  });

  // A read takes room before it reads a file whose text it may keep, and gives back what it kept no text in, as for a
  // file Git's listing names at HEAD; the first text always fits, so each walk reads on.
  it("fits a text in a walk's room beside the texts taken and not given back, and always the first", () => {
    const room = new TextRoom(2 * TWO_BRANCH_FILE_BYTES);
    const fits = [room.take(TWO_BRANCH_FILE_BYTES), room.take(TWO_BRANCH_FILE_BYTES), room.take(TWO_BRANCH_FILE_BYTES)];
    room.give(TWO_BRANCH_FILE_BYTES);
    fits.push(room.take(TWO_BRANCH_FILE_BYTES), new TextRoom(TWO_BRANCH_FILE_BYTES).take(2 * TWO_BRANCH_FILE_BYTES));
    expect(fits).toEqual([true, true, false, true, true]);
  });

  // The Write result occupies the second session's lane. Its take can read, but its audits queue behind that result.
  // With no time to wait in the queue, the first session finishes both looks before the Write returns.
  it("reads on past a hook holding another session's audits and keeps the text of each part for that session", async () => {
    const { main, checkouts, worktrees: [w1, w2, w3] } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0, textBytes: 2 * TWO_BRANCH_FILE_BYTES, takeWaitMs: 0, takeLimitMs: UNREACHED_WAIT_MS });
    // Both watch `w2`, so each walk is for both; only the held one watches `w3`, so its reader alone hands what changes there.
    const first = await session(w1!, checkouts, walks, { works: [w1!, w2!] });
    const second = await session(main, checkouts, walks, { works: [main, w2!, w3!] });
    const finishWrite = await heldWrite(second, main);
    const theirs = await commandWrites(second, w3!, ["b0", "b1", "b2"]);
    await commandWrites(first, w2!, ["a0", "a1", "a2"]);
    // Each look of the first session ends once every walk it led to has read and been handed out.
    const look = async (): Promise<void> => {
      await turn(first);
      await walks.idle();
    };
    // The hook stays held until both looks have finished. A bound for the failure alone: a look that waits for it ends here.
    expect(await within(look(), 25_000)).toBe(true);
    for (const [index, path] of theirs.entries()) await writeFile(path, twoBranchText(`b${index}`, 1));
    await awaitClockAfter(theirs.at(-1)!);
    expect(await within(look(), 25_000)).toBe(true);
    const beforeRelease = judged(first);
    await finishWrite();
    await turn(second);
    expect({ first: beforeRelease, second: judged(second) }).toEqual({
      first: ["a0", "a1", "a2"].map(name => `../w2/src/${name}.py writer ${twoBranchText(name, 0)}`),
      second: ["b0", "b1", "b2"].flatMap(name => [1, 0].map(value => `../w3/src/${name}.py ${value === 0 ? "writer" : "unattributed"} ${twoBranchText(name, value)}`)),
    });
  });

  // The bridge reports a 6 ms wait behind a Write result. Even 12 ms into the take's audit, 4 ms of its 10 ms remain.
  // Report another wait then and the next part reads on after 4 ms, while the first take still holds two texts.
  it.each([
    { queue: "one short wait", again: false, parts: 1, files: 2 },
    { queue: "two short waits", again: true, parts: 2, files: 3 },
  ])("counts only queue time with $queue in one take", async ({ again, parts, files }) => {
    const { walks, watch, watcher, seer, main, worktree, takes, held } = await pacedLook();
    const begun = vi.spyOn(watcher, "start");
    takes.hold();
    const paths = await commandWrites(seer, worktree, ["a0", "a1", "a2"]);
    await takes.entered;
    const finishWrite = await heldWrite(seer, main);
    const audit = heldFirstAudit(seer, []);
    const queued = vi.spyOn(watch, "queuedBehind");
    takes.release();
    // Wait for the take's reads to reach the queue without advancing the fake clock.
    await vi.waitUntil(() => queued.mock.calls[0], { interval: 0, timeout: 10_000 });
    vi.advanceTimersByTime(6);
    await finishWrite();
    await audit.entered;
    await vi.advanceTimersByTimeAsync(12);
    const second = Promise.withResolvers<void>();
    if (again) watch.queuedBehind(second.promise);
    await vi.advanceTimersByTimeAsync(3);
    expect(begun).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(1);
    expect(begun).toHaveBeenCalledTimes(parts);
    // Let both short waits last 6 ms. The last part can finish reading before the second wait ends.
    if (again) await walks.idle();
    vi.advanceTimersByTime(2);
    second.resolve();
    audit.release();
    await watch.settled();
    expect({ read: paths.map(path => reads.get(path)), held: held.most() })
      .toEqual({ read: [1, 1, 1], held: files * TWO_BRANCH_FILE_BYTES });
  });

  // The take's own work never ends. It holds the next part for the take's 30 ms and no longer. Another writer's three
  // files then make a look of two parts, which waits for the stuck take no more: the session keeps the walk it is taking
  // and the newest one. Once it can go on it judges every file, reading again the texts it gave up, and the next look
  // waits for its take as before.
  it("reads on past a take that is stuck once its time is over, and keeps the newest walk alone for that session", async () => {
    const { walks, watch, watcher, seer, worktree, takes } = await pacedLook({ takeLimitMs: 30 });
    const begun = vi.spyOn(watcher, "start");
    takes.hold();
    await commandWrites(seer, worktree, ["a0", "a1", "a2"]);
    await takes.entered;
    await vi.advanceTimersByTimeAsync(29);
    expect(begun).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(1);
    expect(begun).toHaveBeenCalledTimes(2);
    await walks.idle();
    await otherWrites(worktree, ["b0", "b1", "b2"]);
    watch.request();
    // The gap after the first look is as long as that look, 30 ms.
    await vi.advanceTimersByTimeAsync(30);
    // The clock stands still from here: a look that waits for the stuck take again never begins its second part.
    await vi.waitUntil(() => begun.mock.calls.length === 4, { interval: 0, timeout: 10_000 });
    await walks.idle();
    takes.release();
    await watch.settled();
    expect({ taken: takes.count(), judged: judged(seer) }).toEqual({ taken: 2, judged: judgedOnce(["a0", "a1", "a2"], ["b0", "b1", "b2"]) });
    takes.hold();
    await otherWrites(worktree, ["c0", "c1", "c2"]);
    watch.request();
    await vi.advanceTimersByTimeAsync(30);
    await vi.waitUntil(() => takes.count() === 3, { interval: 0, timeout: 10_000 });
    await vi.advanceTimersByTimeAsync(29);
    expect(begun).toHaveBeenCalledTimes(5);
    takes.release();
    await watch.settled();
    expect(judged(seer)).toEqual(judgedOnce(["a0", "a1", "a2"], ["b0", "b1", "b2", "c0", "c1", "c2"]));
  });

  // Behind a held hook the session's parts queue, three of them here. Its take then has the lane and never ends, and the
  // next look finds it stuck: its second part takes the place of all that queued.
  it("drops the parts that queued for a session before its take got stuck, once a newer walk holds their files", async () => {
    const { walks, watch, watcher, seer, worktree, takes } = await pacedLook({ takeLimitMs: 30 });
    const begun = vi.spyOn(watcher, "start");
    takes.hold();
    await commandWrites(seer, worktree, ["a0", "a1", "a2", "a3", "a4", "a5"]);
    await takes.entered;
    // Moves the clock by steps until `count` walks began, with real time between them for a part's reads, which arm its
    // waits, however long a machine takes over them. The bound is for the failure alone.
    const reach = async (count: number): Promise<void> => {
      for (const end = Date.now() + 20_000; Date.now() < end && begun.mock.calls.length < count;) {
        await vi.advanceTimersByTimeAsync(1);
        await sleep(1);
      }
      expect(begun).toHaveBeenCalledTimes(count);
    };
    const hook = Promise.withResolvers<void>();
    watch.queuedBehind(hook.promise);
    await reach(3);
    await walks.idle();
    hook.resolve();
    await otherWrites(worktree, ["b0", "b1", "b2"]);
    watch.request();
    await reach(5);
    await walks.idle();
    takes.release();
    await watch.settled();
    expect({ taken: takes.count(), judged: judged(seer) })
      .toEqual({ taken: 2, judged: judgedOnce(["a0", "a1", "a2", "a3", "a4", "a5"], ["b0", "b1", "b2"]) });
  });

  // Three 10 ms parts run without a gap. The next look waits the whole 30 ms from the end of the third part.
  it("reads on in the next part of a look once the session took the one before, and waits out the gap after the last part", async () => {
    const { walks, watch, watcher, seer, worktree } = await pacedLook();
    const start = watcher.start.bind(watcher);
    const begun = vi.spyOn(watcher, "start").mockImplementation(() => {
      vi.advanceTimersByTime(10);
      return start();
    });
    const paths = await commandWrites(seer, worktree, ["a0", "a1", "a2", "a3", "a4", "a5"]);
    await walks.idle();
    expect(paths.map(path => reads.get(path))).toEqual(paths.map(() => 1));
    expect(begun).toHaveBeenCalledTimes(3);
    watch.request();
    await vi.advanceTimersByTimeAsync(29);
    expect(begun).toHaveBeenCalledTimes(3);
    await vi.advanceTimersByTimeAsync(1);
    expect(begun).toHaveBeenCalledTimes(4);
    await watch.settled();
  });

  // A whole walk of the switch keeps the HEAD it began at. A later part still sees the HEAD before the switch,
  // but must measure a rewrite from the switched text, even when a commit has made the rewrite HEAD's own text.
  it.each<AfterSwitch>([
    {
      writer: "another writer", change: "rewrites a file",
      judged: name => [{ path: `../w/src/${name}.py`, attribution: "unattributed", previousText: twoBranchText(name, 1), generatedText: twoBranchText(name, 2) }],
      run: async (worktree, name) => {
        // A write in the last tick of the switch command still belongs to it. Pass that tick outside both checkouts.
        const tick = join(dirname(worktree), "tick");
        await writeFile(tick, "");
        await awaitClockAfter(tick);
        const path = join(worktree, "src", `${name}.py`);
        await writeFile(path, twoBranchText(name, 2));
        await awaitClockAfter(path);
      },
    },
    {
      writer: "the agent", change: "rewrites and commits a file", switchedTextToo: true,
      judged: name => [{ path: `../w/src/${name}.py`, attribution: "writer", previousText: twoBranchText(name, 1), generatedText: twoBranchText(name, 2) }],
      run: async (worktree, name) => {
        const path = join(worktree, "src", `${name}.py`);
        await writeFile(path, twoBranchText(name, 2));
        git(worktree, "commit", "--quiet", "-m", "rewrite", "--", `src/${name}.py`);
        await awaitClockAfter(path);
      },
    },
    {
      writer: "the agent", change: "writes and commits a file",
      judged: () => [{ path: "../w/src/x0.py", attribution: "writer", previousText: undefined, generatedText: twoBranchText("x0", 0) }],
      run: async worktree => {
        const committed = join(worktree, "src", "x0.py");
        await writeFile(committed, twoBranchText("x0", 0));
        git(worktree, "add", "src/x0.py");
        git(worktree, "commit", "--quiet", "-m", "x0");
        await awaitClockAfter(committed);
      },
    },
    {
      // A removal holds no text.
      writer: "the agent", change: "removes and commits a file",
      judged: () => [{ path: "../w/src/a.py", attribution: "writer", previousText: undefined, generatedText: undefined }],
      run: async worktree => {
        git(worktree, "rm", "--quiet", "src/a.py");
        git(worktree, "commit", "--quiet", "-m", "gone");
        await awaitClockAfter(join(worktree, "src"));
      },
    },
    {
      writer: "the agent", change: "switches to a third branch", judged: () => [],
      run: async worktree => {
        git(worktree, "switch", "--quiet", "three");
        await awaitClockAfter(join(worktree, "src", "y0.py"));
      },
    },
  ])("judges what happens when $writer $change after a branch switch with room for two as with room for all", async change => {
    const two = await afterSwitch(change);
    const whole = await afterSwitch(change, two.name);
    const edits = change.judged(two.name);
    const total = TWO_BRANCH_FILES.length;
    const all = change.switchedTextToo === true ? { ...whole, edits: whole.edits.slice(-edits.length) } : whole;
    expect({ all, two }).toStrictEqual({ all: { name: two.name, total, first: total, edits }, two: { name: two.name, total, first: 2, edits } });
  });

  // The evaluator still holds the text a session's edit left of a file in a worktree Git removed and added again at its
  // path: its first sight of the new worktree takes the file whatever Git's listing says, so the walk keeps its text.
  it("holds the text of a file the session edited in a worktree Git removed and added again at its path, read once", async () => {
    const { main, worktrees, checkouts } = await repository(["w"]);
    const seer = await session(main, checkouts, new WorktreeWalks({ gapMs: 0 }));
    const file = join(worktrees[0]!, "src", "a.py");
    await seer.bridge.begin("edit-1", effectOf("write", { path: file }), { path: file });
    await writeFile(file, "old\nmine\n");
    await seer.bridge.finish("edit-1");
    await turn(seer);
    git(main, "worktree", "remove", "--force", worktrees[0]!);
    await turn(seer);
    git(main, "worktree", "add", "--quiet", "--detach", worktrees[0]!);
    await awaitClockAfter(file);
    reads.clear();
    texts.clear();
    await shell(seer.bridge, "shell-1", () => undefined, worktrees[0]!);
    await turn(seer);
    expect({ reads: reads.get(file), kept: texts.get(file) }).toEqual({ reads: 1, kept: 4 });
  });

  // A session that watched a worktree before takes a file Git put back there as a change from its snapshot, and judges
  // it from the walk's text. A walk that shows another session the worktree first keeps that text too: left out, the
  // first session would read the file again as it takes the walk.
  it("holds the text of a file Git put back in a worktree a session watches, at a walk that shows another session the worktree first", async () => {
    const { main, worktrees, checkouts } = await repository(["w1", "w2"]);
    const file = join(worktrees[1]!, "src", "a.py");
    await writeFile(file, "old\ndirty\n");
    await awaitClockAfter(file);
    const walks = new WorktreeWalks({ gapMs: 0 });
    await session(worktrees[0]!, checkouts, walks);
    const seer = await session(main, checkouts, walks, { works: [main] });
    git(worktrees[1]!, "checkout", "--", "src/a.py");
    await awaitClockAfter(file);
    seer.checkouts.register(worktrees[1]!);
    texts.clear();
    await turn(seer);
    expect(texts.get(file)).toBe(4);
  });

  it("reads through another session once the one it read through closes, and drops what no session watches", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const second = await session(worktrees[1]!, checkouts, walks);
    await first.bridge.close();
    const path = join(worktrees[2]!, "src", "a.py");
    await shell(second.bridge, "shell-1", () => writeFile(path, "old\nmine\n"), worktrees[2]!);
    await second.bridge.checkpoint("turn");
    await second.bridge.settleWorktreeWalk();
    expect(second.auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).toEqual(["../w3/src/a.py"]);
    await second.bridge.close();
    expect(walks.observations()).toBe(0);
  });

  it("keeps no snapshot from a walk whose sessions all closed while it read", async () => {
    const { checkouts, worktrees } = await repository();
    await mkdir(join(worktrees[2]!, "deep"));
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const second = await session(worktrees[1]!, checkouts, walks);
    // A write in each makes the next walk read them, `w3` after `main` and `w2`.
    for (const checkout of [checkouts[0]!, worktrees[1]!, worktrees[2]!]) await writeFile(join(checkout, "src", "a.py"), "old\nmine\n");
    const hold = holdListing(join(worktrees[2]!, "deep"));
    await first.bridge.checkpoint("turn");
    await hold.entered;
    await first.bridge.close();
    await second.bridge.close();
    hold.release();
    await walks.idle();
    // The walk had read `main` and `w2` when the sessions closed; with no session left to walk again, nothing would drop them.
    expect(walks.observations()).toBe(0);
  });

  it("lists a worktree's changed files from Git once for all the sessions that first take it in one walk", async () => {
    const { checkouts, worktrees } = await repository(["w1", "w2", "w3", "w4"]);
    await mkdir(join(worktrees[3]!, "deep"));
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await opened(worktrees[0]!, checkouts, walks);
    const hold = holdListing(join(worktrees[3]!, "deep"));
    await first.bridge.checkpoint("turn");
    await hold.entered;
    // Both ask for a walk while the first session's is held, so one walk shows them the other worktrees first.
    const second = await opened(worktrees[1]!, checkouts, walks);
    await second.bridge.checkpoint("turn");
    const third = await opened(worktrees[2]!, checkouts, walks);
    await third.bridge.checkpoint("turn");
    hold.release();
    // The walk the other two share has taken `w4` for them before the first session's turn asks for another: a walk that
    // began while they were still taking it would find `w4` new to them still, and list it for them again.
    await second.bridge.settleWorktreeWalk();
    await third.bridge.settleWorktreeWalk();
    await turn(first, second, third);
    // `w4` is new to each session: listed once for the first session's walk and once for the walk the other two share.
    expect(listings.get(worktrees[3]!)).toBe(2);
  });

  it("lists a worktree's changed files from Git once for a session still taking the walk that first showed it, whatever walks begin meanwhile", async () => {
    const { checkouts, worktrees } = await repository();
    await mkdir(join(worktrees[2]!, "deep"));
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const second = await opened(worktrees[1]!, checkouts, walks);
    const walk = holdListing(join(worktrees[2]!, "deep"));
    await second.bridge.checkpoint("turn");
    await walk.entered;
    // A tool call holds the second session's lane while it reads the file it names, so the second session takes the walk
    // that first shows it the other worktrees only once that call has begun.
    const call = holdOpening(join(worktrees[1]!, "src", "held.py"));
    const begun = second.bridge.begin("write-1", effectOf("write", { path: "src/held.py" }), { path: "src/held.py" });
    await call.entered;
    walk.release();
    // The first session's next walk begins while the second still takes that one, and shows it nothing first.
    await turn(first);
    call.release();
    await begun;
    await second.bridge.finish("write-1");
    await turn(second);
    // `w3` is new to the first session's first walk and to the second session's, and to no walk after them.
    expect(listings.get(worktrees[2]!)).toBe(2);
  });

  it("walks at once for a session whose own last walk is past the gap, whatever walk another session just had", async () => {
    const { checkouts, worktrees } = await repository();
    // A gap no test waits out: it spaces the walks each session asks for, not the walks of the repository.
    const walks = new WorktreeWalks({ gapMs: 60_000 });
    const first = await opened(worktrees[0]!, checkouts, walks);
    await first.bridge.checkpoint("turn");
    await vi.waitFor(() => expect(walks.observations()).toBe(3), { timeout: 10_000, interval: 20 });
    // The first session's walk has just ended. The second asks for its first walk as its folder's walk ends.
    const second = await opened(worktrees[1]!, checkouts, walks);
    await second.bridge.checkpoint("turn");
    const firstWalk = await within(second.bridge.settleWorktreeWalk(), 10_000);
    // Its own gap holds: a walk it asks for again at once waits for it. A settle would start that walk now.
    await shell(second.bridge, "shell-1", () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"));
    const again = await within(walks.idle(), 2_000);
    expect({ firstWalk, again }).toEqual({ firstWalk: true, again: false });
  });

  it("reads a worktree by the rules its sessions hold now, whichever session it reads through", async () => {
    const { checkouts, worktrees } = await repository();
    const rules: Rules = { extensions: new Set([".py"]) };
    const walks = new WorktreeWalks({ gapMs: 0 });
    // The first session, which every walk reads through, has no event once a rule for `.ts` files is added.
    await session(worktrees[0]!, checkouts, walks, { rules });
    const other = await session(worktrees[1]!, checkouts, walks, { rules });
    rules.extensions.add(".ts");
    await shell(other.bridge, "shell-1", () => writeFile(join(worktrees[2]!, "src", "b.ts"), "export const b = 1;\n"), worktrees[2]!);
    await other.bridge.settleWorktreeWalk();
    expect(audited(other)).toEqual([[["written ../w3/src/b.ts"], undefined]]);
  });

  it("records a file that changed again after the walk it takes read it, from the text it last recorded", async () => {
    const { checkouts, worktrees } = await repository();
    const { first, second, path, release } = await heldTake(checkouts, worktrees);
    // `a.py` changes again before the first session reads it.
    await writeFile(path, "old\nmine\nmore\n");
    release();
    await first.bridge.settleWorktreeWalk();
    await turn(second);
    await first.bridge.settleWorktreeWalk();
    // It records the whole change from the text Git holds, which it saw last, as its own walk read it.
    expect(first.auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "../w3/src/g.py", language: "python", generatedText: "g = 1\n" }],
      [{ path: "../w3/src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\nmore\n" }],
    ]);
  });

  it("asks who wrote a file that changed again after the walk it takes found its command's write, at the file's last change", async () => {
    const { checkouts, worktrees } = await repository();
    const { first, second, path, release } = await heldTake(checkouts, worktrees, "command");
    // Another writer adds to `a.py` after the first session's command ended. A command of the second session in `w3`
    // begins after that, and the first session reads `a.py` again while it runs: a time taken as it reads would name
    // that command.
    const tick = join(dirname(worktrees[2]!), "tick");
    await writeFile(tick, "");
    await awaitClockAfter(tick);
    await writeFile(path, "old\nmine\nmore\n");
    await awaitClockAfter(path);
    await commanded([second], worktrees[2]!, async () => {
      release();
      await first.bridge.settleWorktreeWalk();
    });
    await turn(second);
    await first.bridge.settleWorktreeWalk();
    // `a.py` last changed between the two commands: no session claims the change.
    expect(attributions(first)).toEqual([
      [[{ path: "../w3/src/g.py", language: "python", generatedText: "g = 1\n" }], "unattributed"],
      [[{ path: "../w3/src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\nmore\n" }], "unattributed"],
    ]);
  });

  it("asks who wrote a file its command rewrote after the walk it takes found another writer's change, at the file's last change", async () => {
    const { checkouts, worktrees } = await repository();
    const { first, second, path, release } = await heldTake(checkouts, worktrees, "other");
    // The first session's next command adds to `a.py`, and the first session reads it again while that command runs.
    await commanded([first], worktrees[2]!, async () => {
      await writeFile(path, "old\nmine\nmore\n");
      release();
      await first.bridge.settleWorktreeWalk();
    });
    await turn(second);
    await first.bridge.settleWorktreeWalk();
    // The command wrote `a.py` last: the change is the first session's, though the walk it took found another writer's.
    expect(attributions(first)).toEqual([
      [[{ path: "../w3/src/g.py", language: "python", generatedText: "g = 1\n" }], "unattributed"],
      [[{ path: "../w3/src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\nmore\n" }], "writer"],
    ]);
  });

  it("takes a file it cannot read as it takes a walk at the next walk, from the text it last recorded", async () => {
    const { checkouts, worktrees } = await repository();
    const { first, second, path, release } = await heldTake(checkouts, worktrees);
    // Another process holds `a.py` as the first session reads it.
    counted.busy.add(path);
    release();
    await first.bridge.settleWorktreeWalk();
    await turn(second);
    await first.bridge.settleWorktreeWalk();
    expect(first.auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "../w3/src/g.py", language: "python", generatedText: "g = 1\n" }],
      [{ path: "../w3/src/a.py", language: "python", previousText: "old\n", generatedText: "old\nmine\n" }],
    ]);
  });
});

/**
 * Opens `first` in `w1` and `second` in `w2` of `repository()`'s `worktrees`, then holds `first`'s take of the walk
 * that finds `g.py` written in `w3`, on its audit of it; then one walk sees `a.py` there change and the next sees
 * nothing new, so `first`, still taking the first, takes only the last, which keeps no text of `a.py`. `release` lets
 * the take go on. `found` says who wrote the change of `a.py` the walk finds. With `declared`, a program declares that
 * `first` wrote every file of `w3` (`declaring`), so each change there is its own whenever made, as no call of a session
 * held on its lane could make it; with `command`, a command of `first` in `w3` writes `a.py` and ends, and the walk
 * reads it while the command runs; with `other`, a call of `second` writes it, which claims nothing. `second` works in
 * `main` beside it, not in `w3`: it writes there from calls in its own folder, which claim nothing, and its walks of
 * `main` are the ones `first` takes.
 */
async function heldTake(
  checkouts: readonly string[],
  worktrees: readonly string[],
  found: "declared" | "command" | "other" = "declared",
): Promise<{ first: Session; second: Session; path: string; release: () => void }> {
  const w3 = worktrees[2]!;
  const walks = new WorktreeWalks({ gapMs: 0 });
  const first = await session(worktrees[0]!, checkouts, walks, found === "declared" ? declaring(w3) : {});
  const second = await session(worktrees[1]!, checkouts, walks, { works: [checkouts[0]!, worktrees[1]!] });
  const entered = Promise.withResolvers<void>();
  const held = Promise.withResolvers<void>();
  releases.push(held.resolve);
  const audit = first.auditGeneratedEdits.getMockImplementation()!;
  first.auditGeneratedEdits.mockImplementationOnce(async (sessionId, batch) => {
    entered.resolve();
    await held.promise;
    return await audit(sessionId, batch);
  });
  await shell(second.bridge, "shell-1", () => writeFile(join(w3, "src", "g.py"), "g = 1\n"));
  await second.bridge.settleWorktreeWalk();
  await entered.promise;
  const path = join(w3, "src", "a.py");
  const walked = async (): Promise<void> => {
    await shell(second.bridge, "shell-2", () => found === "command" ? undefined : writeFile(path, "old\nmine\n"));
    await second.bridge.settleWorktreeWalk();
  };
  if (found === "command") await commanded([first], w3, async () => { await writeFile(path, "old\nmine\n"); await walked(); });
  else await walked();
  await turn(second);
  return { first, second, path, release: held.resolve };
}

/** The edits of each audit `seer` had, with who the audit put them to. */
function attributions(seer: Session): unknown[] {
  return seer.auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.attributed?.attribution]);
}

describe("a walk's take on the session's lane", () => {
  it("is audited one worktree at a time, and a command of the session begins while one worktree's audit is held", async () => {
    const { main, checkouts, worktrees } = await repository();
    const first = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }));
    const order: string[] = [];
    const held = heldFirstAudit(first, order);
    // Its command runs in the folder that holds every worktree: what it writes in `main` and `w3` is its own.
    await shell(first.bridge, "shell-1", async () => {
      await writeFile(join(checkouts[0]!, "src", "a.py"), "old\nmain\n");
      await writeFile(join(worktrees[2]!, "src", "a.py"), "old\nw3\n");
    }, dirname(main));
    await held.entered;
    // The first session's tool call begins while its take of that walk is held on its first worktree's audit. A
    // command's start takes no turn of the lane, so it ends while that audit is still held: released before it ended,
    // the next worktree's audit could start first on a loaded runner (CI on Linux, 2026-12-01).
    await first.bridge.begin("shell-2", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" });
    order.push("tool call begun");
    held.release();
    await first.bridge.settleWorktreeWalk();
    expect({ between: order[1], audits: order.filter(entry => entry !== "tool call begun").toSorted() }).toEqual({
      between: "tool call begun", audits: ["audit ../main/src/a.py", "audit ../w3/src/a.py"],
    });
  });

  it("is read in the walk's turn for it, and audited once that read is done", async () => {
    const { checkouts, worktrees } = await repository();
    const turns = heldTurns(new WorktreeWalks({ gapMs: 0 }));
    const watching = await session(worktrees[0]!, checkouts, turns.walks);
    turns.hold();
    await shell(watching.bridge, "shell-1", () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"), worktrees[2]!);
    // The session's take reaches its turn, or is done without one.
    await Promise.race([turns.entered, watching.bridge.settleWorktreeWalk()]);
    const auditedWhileHeld = audited(watching).length;
    turns.release();
    await watching.bridge.settleWorktreeWalk();
    expect({ held: turns.held > 0, auditedWhileHeld, audits: audited(watching) }).toEqual({
      held: true, auditedWhileHeld: 0, audits: [[["written ../w3/src/a.py"], undefined]],
    });
  });

  it("reads what the walk found only inside its turn: nothing before the turn begins, all of it before the turn ends", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const turns = heldTurns(walks);
    const second = await session(worktrees[1]!, checkouts, turns.walks);
    turns.hold();
    await shell(first.bridge, "shell-1", () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"));
    await first.bridge.settleWorktreeWalk();
    // The second session's take asks its turn and is held there, or reads without one.
    await Promise.race([turns.entered, second.bridge.settleWorktreeWalk()]);
    const whileHeld = [...turns.steps];
    turns.release();
    await second.bridge.settleWorktreeWalk();
    expect({ whileHeld, outside: readsOutsideTurns(turns.steps), first: turns.steps.slice(0, 4) }).toEqual({
      whileHeld: ["asks its turn"], outside: 0, first: ["asks its turn", "turn begins", "reads the walk", "turn ends"],
    });
  });

  it("takes a file first seen in a folder the walk before could not read as it was, whatever worktree's part comes first", async () => {
    const { checkouts, worktrees } = await repository();
    for (const worktree of [worktrees[1]!, worktrees[2]!]) {
      await mkdir(join(worktree, "deep"));
      await writeFile(join(worktree, "deep", "x.py"), "x = 1\n");
      // The first walk cannot list `deep` in `w2` and `w3`; the next one finds `x.py` there, as it was before the session opened.
      counted.denied.add(join(worktree, "deep"));
    }
    await awaitClockAfter(join(worktrees[2]!, "deep", "x.py"));
    const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }));
    const deniedOnce = counted.denied.size === 0;
    await turn(watching);
    expect({ deniedOnce, audits: audited(watching) }).toEqual({ deniedOnce: true, audits: [] });
  });

  it("records no deletion of the files of a worktree removed while the walk it takes read it", async () => {
    const { main, checkouts, worktrees } = await repository();
    await mkdir(join(worktrees[2]!, "deep"));
    const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }));
    // The walk the session's command asks for is held as it lists `w3/deep`; `w3` is removed meanwhile, and the walk
    // goes on without its files.
    const hold = holdListing(join(worktrees[2]!, "deep"));
    await shell(watching.bridge, "shell-1", () => writeFile(join(worktrees[1]!, "src", "a.py"), "old\nmine\n"), worktrees[1]!);
    await hold.entered;
    git(main, "worktree", "remove", "--force", worktrees[2]!);
    checkouts.splice(checkouts.indexOf(worktrees[2]!), 1);
    hold.release();
    await watching.bridge.settleWorktreeWalk();
    await turn(watching);
    expect(audited(watching)).toEqual([[["written ../w2/src/a.py"], undefined]]);
  });

  it("audits the worktree around the session folder first", async () => {
    const { main, worktrees } = await repository(["a1"]);
    const nest = join(main, "nest");
    await writeFile(join(main, ".git", "info", "exclude"), "nest/\n");
    git(main, "worktree", "add", "--quiet", "--detach", nest);
    await awaitClockAfter(join(nest, "src", "a.py"));
    // The walk reads `a1` before `main`; the session in `main/nest` sees `main` around its folder.
    const nested = await session(nest, [worktrees[0]!, main, nest], new WorktreeWalks({ gapMs: 0 }));
    // Its command runs in the folder that holds every worktree: what it writes in `a1` and `main` is its own.
    await shell(nested.bridge, "shell-1", async () => {
      await writeFile(join(worktrees[0]!, "src", "a.py"), "old\na1\n");
      await writeFile(join(main, "src", "a.py"), "old\nmain\n");
    }, dirname(main));
    await nested.bridge.settleWorktreeWalk();
    expect(audited(nested)).toEqual([[["written ../src/a.py"], undefined], [["written ../../a1/src/a.py"], undefined]]);
  });

  it("is applied in one turn for the worktrees with nothing to audit, and in a turn of its own for each worktree that changed", async () => {
    const { checkouts, worktrees } = await repository(["w1", "w2", "w3", "w4", "w5"]);
    const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }));
    const turns = takeTurns();
    try {
      // A walk that finds nothing changed in the five other worktrees.
      await turn(watching);
      const unchanged = turns.take();
      for (const worktree of [worktrees[2]!, worktrees[4]!]) await writeFile(join(worktree, "src", "a.py"), "old\nmine\n");
      await awaitClockAfter(join(worktrees[4]!, "src", "a.py"));
      await turn(watching);
      // `w3` and `w5` changed: a turn each, and one for `main`, `w2` and `w4`.
      expect({ unchanged, changed: turns.take().toSorted() }).toEqual({ unchanged: [5], changed: [1, 1, 3] });
    } finally {
      turns.stop();
    }
  });

  it("holds a tool call that names a file behind the worktree being audited, and lets it in before the next worktree's audit", async () => {
    const { main, checkouts, worktrees } = await repository();
    const first = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }));
    const order: string[] = [];
    const held = heldFirstAudit(first, order);
    // Its command runs in the folder that holds every worktree: what it writes in `main` and `w3` is its own.
    await shell(first.bridge, "shell-1", async () => {
      await writeFile(join(checkouts[0]!, "src", "a.py"), "old\nmain\n");
      await writeFile(join(worktrees[2]!, "src", "a.py"), "old\nw3\n");
    }, dirname(main));
    await held.entered;
    // A Write names its file, so its begin keeps what the file holds on the lane: here it holds what it was given.
    const asked = Promise.withResolvers<void>();
    first.auditor.refreshOwners = () => asked.resolve();
    const input = { file_path: join(worktrees[0]!, "src", "b.py"), content: "b = 1\n" };
    const write = first.bridge.begin("write-1", effectOf("Write", input), input, {})
      .then(() => order.push("write begun"));
    await asked.promise;
    // Every step of the begin left before the lane has run by the next turn of the event loop.
    await immediate();
    const whileHeld = [...order];
    held.release();
    await write;
    await first.bridge.settleWorktreeWalk();
    expect({ whileHeld, order }).toEqual({
      whileHeld: ["audit ../main/src/a.py"], order: ["audit ../main/src/a.py", "write begun", "audit ../w3/src/a.py"],
    });
  });

  it("applies no part of a take after its session closed, and leaves the folder's shared observations as the close left them", async () => {
    const { main, checkouts, worktrees } = await repository();
    const observations: SourceObservationCache = new Map();
    const first = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }), { observations });
    const held = heldFirstAudit(first, []);
    const turns = takeTurns();
    try {
      // Its command runs in the folder that holds every worktree: what it writes in `main` and `w3` is its own.
      await shell(first.bridge, "shell-1", async () => {
        await writeFile(join(checkouts[0]!, "src", "a.py"), "old\nmain\n");
        await writeFile(join(worktrees[2]!, "src", "a.py"), "old\nw3\n");
      }, dirname(main));
      await held.entered;
      // The first session closes while its take is held on the audit of `main`, its first part.
      turns.take();
      const closing = first.bridge.close();
      held.release();
      await closing;
      expect({ after: turns.take(), shared: [...observations.get(worktrees[0]!)?.keys() ?? []] }).toEqual({ after: [], shared: ["src/a.py"] });
    } finally {
      turns.stop();
    }
  });

  it("keeps the session's observations for the next session in its folder once the take's last part is applied", async () => {
    const { checkouts, worktrees } = await repository();
    const observations: SourceObservationCache = new Map();
    const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }), { observations });
    // Its Writes in `main` and `w3`: it keeps what each wrote as its own until a walk's snapshot holds it.
    for (const [id, worktree] of [["write-1", checkouts[0]!], ["write-2", worktrees[2]!]] as const) {
      const path = join(worktree, "src", "a.py");
      const input = { file_path: path, content: "old\nmine\n" };
      await watching.bridge.begin(id, effectOf("Write", input), input);
      await writeFile(path, "old\nmine\n");
      await watching.bridge.finish(id);
    }
    await awaitClockAfter(join(worktrees[2]!, "src", "a.py"));
    await turn(watching);
    // The walk's take of `main` and of `w3`, two parts, holds both writes: the session keeps neither as its own.
    expect([...observations.get(worktrees[0]!)?.keys() ?? []]).toEqual(["src/a.py"]);
  });

  it("keeps the records of the parts before one whose audit fails, audits the worktrees after it once at the next walk, and tells the failure at the next boundary", async () => {
    const { main, checkouts, worktrees } = await repository(["w1", "w2", "w3", "w4"]);
    await mkdir(join(worktrees[3]!, "deep"));
    const first = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }));
    const audit = first.auditGeneratedEdits.getMockImplementation()!;
    first.auditGeneratedEdits.mockImplementation(async (sessionId, batch) => {
      if (first.auditGeneratedEdits.mock.calls.length === 2) throw new Error("the evaluator refused the batch");
      return await audit(sessionId, batch);
    });
    // `main`, `w3` and `w4` change from its command in the folder that holds every worktree: the session's take has a
    // part for each, and the audit of the second fails.
    await shell(first.bridge, "shell-1", async () => {
      for (const worktree of [checkouts[0]!, worktrees[2]!, worktrees[3]!]) await writeFile(join(worktree, "src", "a.py"), "old\nmine\n");
    }, dirname(main));
    await first.bridge.settleWorktreeWalk();
    const [kept, failed, ...more] = audits(first);
    // The next walk is held as it lists `w4/deep`, so the boundary answers before its take.
    const hold = holdListing(join(worktrees[3]!, "deep"));
    const told = await first.bridge.checkpoint("turn");
    await hold.entered;
    hold.release();
    await first.bridge.settleWorktreeWalk();
    const next = audits(first).slice(2).toSorted();
    const all = ["main", "w3", "w4"].map(worktree => `written ../${worktree}/src/a.py none`);
    // The part whose audit failed and the one after it, each once; the first part's record stays and is not made again.
    expect({ more, failed: all.includes(failed!), told: told.failures.map(failure => failure.message), next }).toEqual({
      more: [], failed: true, told: ["the evaluator refused the batch"], next: all.filter(audit => audit !== kept),
    });
  });

  it("takes files first found in folders the walks before could not read as they were, after a take that applied those worktrees together", async () => {
    const { checkouts, worktrees } = await repository();
    const folders = [worktrees[1]!, worktrees[2]!].map(worktree => join(worktree, "deep"));
    for (const folder of folders) {
      await mkdir(folder);
      await writeFile(join(folder, "x.py"), "x = 1\n");
      counted.unreadable.add(folder);
    }
    await awaitClockAfter(join(folders[1]!, "x.py"));
    // Every walk reads every worktree. The first sight, then a walk that finds nothing changed in one part for all three
    // worktrees, cannot list `deep`; the walk after can, and finds `x.py` in `w2` and `w3` as it was before the session.
    const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0, fullWalkMs: 0 }));
    const turns = takeTurns();
    try {
      await turn(watching);
      const together = turns.take();
      counted.unreadable.clear();
      await turn(watching);
      const read = folders.every(folder => (reads.get(join(folder, "x.py")) ?? 0) > 0);
      expect({ together: together.includes(3), read, audits: audited(watching) }).toEqual({ together: true, read: true, audits: [] });
    } finally {
      turns.stop();
    }
  });

  it("audits a later change of a file Git listed as changed when its worktree was first seen, from the text it held then", async () => {
    const { checkouts, worktrees } = await repository();
    // `w3` holds an uncommitted change made before the session opens: its first sight keeps the text Git lists it with.
    await writeFile(join(worktrees[2]!, "src", "a.py"), "old\ndirty\n");
    await awaitClockAfter(join(worktrees[2]!, "src", "a.py"));
    const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }));
    await shell(watching.bridge, "shell-1", async () => {
      await writeFile(join(worktrees[2]!, "src", "a.py"), "old\ndirty\nmore\n");
      await awaitClockAfter(join(worktrees[2]!, "src", "a.py"));
    }, worktrees[2]!);
    await turn(watching);
    expect(edits(watching)).toEqual([
      [[{ path: "../w3/src/a.py", language: "python", previousText: "old\ndirty\n", generatedText: "old\ndirty\nmore\n" }], undefined],
    ]);
  });

  // A checkout inside the worktree is listed by its own Git, though the worktree's first read asked the worktree's
  // listing before it read a file stamped since the session opened: that listing names none of the checkout's files.
  it("audits a later change of a file a checkout inside a worktree listed as changed when the worktree was first seen, from the text it held then", async () => {
    const { checkouts, worktrees } = await repository();
    const nested = join(worktrees[2]!, "lib");
    const file = join(nested, "x.py");
    await mkdir(nested);
    await writeFile(file, "x = 1\n");
    git(nested, "init", "--quiet");
    git(nested, "add", ".");
    git(nested, "commit", "--quiet", "-m", "seed");
    await writeFile(file, "x = 1\ndirty\n");
    await awaitClockAfter(file);
    const watching = await session(worktrees[0]!, checkouts, new WorktreeWalks({ gapMs: 0 }), { nested: [nested], works: [worktrees[0]!] });
    // HEAD's own text, written again after the session opened, before the session first works in the worktree.
    const own = join(worktrees[2]!, "src", "a.py");
    await writeFile(own, "old\n");
    await awaitClockAfter(own);
    watching.checkouts.register(worktrees[2]!);
    await turn(watching);
    await shell(watching.bridge, "shell-1", async () => {
      await writeFile(file, "x = 1\ndirty\nmore\n");
      await awaitClockAfter(file);
    }, nested);
    await turn(watching);
    expect(edits(watching)).toEqual([
      [[{ path: "../w3/lib/x.py", language: "python", previousText: "x = 1\ndirty\n", generatedText: "x = 1\ndirty\nmore\n" }], undefined],
    ]);
  });
});

describe("the read turn of a session's take", () => {
  it("reads nothing of the walk for a session that closed while its take waited for the turn", async () => {
    const { checkouts, worktrees } = await repository();
    const walks = new WorktreeWalks({ gapMs: 0 });
    const first = await session(worktrees[0]!, checkouts, walks);
    const turns = heldTurns(walks);
    const second = await session(worktrees[1]!, checkouts, turns.walks);
    turns.hold();
    await shell(first.bridge, "shell-1", () => writeFile(join(worktrees[2]!, "src", "a.py"), "old\nmine\n"));
    await first.bridge.settleWorktreeWalk();
    await Promise.race([turns.entered, second.bridge.settleWorktreeWalk()]);
    const closing = second.bridge.close();
    turns.release();
    await closing;
    await vi.waitFor(() => expect(turns.steps).toContain("turn ends"), { timeout: 10_000, interval: 20 });
    expect(turns.steps).toEqual(["asks its turn", "turn begins", "turn ends"]);
  });
});

/** The worktrees each turn of a session's lane that applies a walk's take held, in order, as the walks' channel tells them. */
function takeTurns(): { take: () => number[]; stop: () => void } {
  const turns: number[] = [];
  const listener = (message: unknown): void => {
    const event = message as { readonly kind?: string; readonly worktrees?: number };
    if (event.kind === "take-turn" && event.worktrees !== undefined) turns.push(event.worktrees);
  };
  subscribe("rerail:worktree-walks", listener);
  return { take: () => turns.splice(0), stop: () => unsubscribe("rerail:worktree-walks", listener) };
}

/** A Python file defining `name` to return `value`: `TWO_BRANCH_FILE_BYTES` long for a name of two characters and a digit. */
function twoBranchText(name: string, value: number): string {
  return `def ${name}():\n    return ${value}\n`;
}

/** Commits `TWO_BRANCH_FILES` on the branch checked out at `main`, and on a new branch `two` each with other text of the same size. */
async function twoBranches(main: string): Promise<void> {
  const commit = async (value: number): Promise<void> => {
    for (const name of TWO_BRANCH_FILES) await writeFile(join(main, "src", name), twoBranchText(name.slice(0, 2), value));
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", `files ${value}`);
  };
  await commit(0);
  git(main, "switch", "--quiet", "-c", "two");
  await commit(1);
  git(main, "switch", "--quiet", "-");
}

interface SwitchEdit {
  readonly path: string;
  readonly attribution: string;
  readonly previousText: string | undefined;
  readonly generatedText: string | undefined;
}

/** A change while the first take after a switch waits, and what the session audits. */
interface AfterSwitch {
  readonly writer: "the agent" | "another writer";
  readonly change: string;
  /**
   * A walk that read the switch whole may first take the switched text for the agent's edit too, as without parts
   * (#1956). The case then compares its last edits alone, so a mend of #1956 passes it.
   */
  readonly switchedTextToo?: true;
  readonly judged: (name: string) => readonly SwitchEdit[];
  readonly run: (worktree: string, name: string) => Promise<void>;
}

/**
 * Switch `w` to `two`, then change it while the first take waits. With room for two, choose a file that part left
 * unread, whatever order the filesystem listed them in. With room for all, use the same file (`chosen`).
 */
async function afterSwitch({ writer, run }: AfterSwitch, chosen?: string) {
  const { main, checkouts } = await repository([]);
  const worktree = join(dirname(main), "w");
  await twoBranches(main);
  git(main, "switch", "--quiet", "-c", "three", "two");
  await writeFile(join(main, "src", "y0.py"), twoBranchText("y0", 0));
  git(main, "add", ".");
  git(main, "commit", "--quiet", "-m", "y0");
  git(main, "switch", "--quiet", "-");
  git(main, "worktree", "add", "--quiet", "-b", "w", worktree);
  checkouts.push(worktree);
  const walks = new WorktreeWalks({ gapMs: 0, takeWaitMs: UNREACHED_WAIT_MS, takeLimitMs: UNREACHED_WAIT_MS, ...(chosen === undefined ? { textBytes: 2 * TWO_BRANCH_FILE_BYTES } : {}) });
  const takes = heldTakes(walks);
  const seer = await session(main, checkouts, takes.walks);
  const read = (file: string): boolean => reads.has(join(worktree, "src", file));
  reads.clear();
  takes.hold();
  await shell(seer.bridge, "shell-1", async () => {
    git(worktree, "switch", "--quiet", "two");
    for (const name of TWO_BRANCH_FILES) await awaitClockAfter(join(worktree, "src", name));
  }, worktree);
  const looked = turn(seer);
  await takes.entered;
  const first = TWO_BRANCH_FILES.filter(read).length;
  const name = chosen ?? TWO_BRANCH_FILES.find(file => !read(file))!.slice(0, 2);
  if (writer === "the agent") await shell(seer.bridge, "shell-2", () => run(worktree, name), worktree);
  else await run(worktree, name);
  takes.release();
  await looked;
  await turn(seer);
  const edits = seer.auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(({ path, previousText, generatedText }) =>
    ({ path, attribution: batch.attributed?.attribution, previousText, generatedText })));
  return { name, first, total: TWO_BRANCH_FILES.filter(read).length, edits };
}

/**
 * A command of a session in the main checkout of a repository of `twoBranches`, run in the worktree `w` of its branch:
 * it writes `COMMAND_FILES`, then runs `run`. The session knew the worktree before (`known`), else Git added it after the
 * session opened. Another writer, no command of the session, wrote `others` there before. `read` names the files under
 * the worktree's `src/` written since or that Git wrote.
 */
interface CommandLook {
  readonly command: string;
  readonly known: boolean;
  readonly others: readonly string[];
  readonly read: readonly string[];
  readonly run: (worktree: string) => void;
}

/**
 * What the session meets after `command`, with walks that take change notices as the daemon's do and whose room for text
 * is `textBytes` (the default when none): the most text the walks held at once (`heldTexts`), how many times each file
 * of `read` was read, and each edit the session audited, by path. Even with no time to wait behind another caller, the
 * walk must wait out the take's own reads, Git verdicts and audits.
 */
async function commandLook({ known, others, read, run }: CommandLook, textBytes?: number) {
  const { main, checkouts } = await repository([]);
  const worktree = join(dirname(main), "w");
  await twoBranches(main);
  const added = (): void => {
    git(main, "worktree", "add", "--quiet", "-b", "w", worktree);
    checkouts.push(worktree);
  };
  if (known) added();
  const watch = new StampTreeWatch();
  const notices = new WorktreeNotices({ treeWatch: watch, platform: "darwin" });
  const walks = new WorktreeWalks({ gapMs: 0, notices, takeWaitMs: 0, ...(textBytes === undefined ? {} : { textBytes }) });
  const held = heldTexts(walks);
  const seer = await session(main, checkouts, held.walks);
  if (!known) added();
  for (const name of others) await writeFile(join(worktree, "src", name), twoBranchText(name.slice(0, 2), 0));
  // The command's start is read on the filesystem's clock, and a change stamped in that tick is the command's: each of
  // the other writer's files is stamped before it. The folder's stamp would not do: it holds a file's creation, and the
  // text written into the file next stamps the file alone.
  for (const name of others) await awaitClockAfter(join(worktree, "src", name));
  const files = read.map(name => join(worktree, "src", name));
  reads.clear();
  texts.clear();
  held.count(worktree);
  // No walk runs while the command does: the notices of the worktree wait until it ended, as in the notices cases.
  watch.hold(worktree);
  try {
    await shell(seer.bridge, "shell-1", async () => {
      await walks.idle();
      for (const name of COMMAND_FILES) await writeFile(join(worktree, "src", name), twoBranchText(name.slice(0, 2), 0));
      run(worktree);
      // The walk begins once the filesystem clock has passed the files' stamps, so each holds what it read.
      for (const file of files) await awaitClockAfter(file);
    }, worktree);
    watch.release(worktree);
    await turn(seer);
  } finally {
    watch.release(worktree);
  }
  const audited = seer.auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => ({ ...edit, mode: batch.mode, attribution: batch.attributed?.attribution })));
  return { held: held.most(), reads: files.map(file => reads.get(file)), edits: audited.sort((left, right) => left.path.localeCompare(right.path)) };
}

/**
 * `walks` as a session sees them, measuring, once `count` names a folder, the most text of its files read and not yet
 * taken at one time: what the reads kept (`texts`), less what was read before a take began once that take has ended, its
 * audits done. So a part read while the part before is still being taken counts beside it. Read as each take begins and
 * ends. It sees no text that something still refers to after its take: only a daemon's memory shows that.
 */
function heldTexts(walks: WorktreeWalks): { walks: WorktreeWalks; count: (folder: string) => void; most: () => number } {
  const state = { folder: "", taken: 0, most: 0 };
  const kept = (): number => [...texts].filter(([file]) => file.startsWith(`${state.folder}${sep}`)).reduce((bytes, [, size]) => bytes + size, 0);
  const now = (): number => {
    state.most = Math.max(state.most, kept() - state.taken);
    return kept();
  };
  const counted = (walk: WatcherWalk | undefined): WatcherWalk | undefined => walk === undefined ? undefined : {
    ...walk,
    take: async (taken, turn) => {
      const before = now();
      try {
        await walk.take(taken, turn);
      } finally {
        now();
        state.taken = before;
      }
    },
  };
  // The session asks the walks to watch it and for their session watch (`CodeRuleBridge` calls nothing else on them).
  const through = {
    watch: (watcher: WorktreeWatcher) => walks.watch({ ...watcher, start: () => counted(watcher.start()) }),
    sessionWatch: () => walks.sessionWatch(),
  } as unknown as WorktreeWalks;
  // A session through them is one of the daemon of the sessions given `walks` itself.
  daemons.set(through, daemonOf(walks));
  const count = (folder: string): void => {
    Object.assign(state, { folder, taken: 0, most: 0 });
  };
  return { walks: through, count, most: () => state.most };
}

/**
 * Writes `src/<name>.py` for each of `names` in `worktree` (`twoBranchText`, `TWO_BRANCH_FILE_BYTES` long) from a
 * command `session` runs there, which the writes are attributed to; returns their paths.
 */
async function commandWrites(session: Session, worktree: string, names: readonly string[]): Promise<string[]> {
  const paths = names.map(name => join(worktree, "src", `${name}.py`));
  await shell(session.bridge, `shell-${names[0]}`, async () => {
    for (const [index, path] of paths.entries()) await writeFile(path, twoBranchText(names[index]!, 0));
    await awaitClockAfter(paths.at(-1)!);
  }, worktree);
  return paths;
}

/** Writes each of `paths` with `twoBranchText` of its name's first two characters, then waits for the clock past the last. */
async function writeSame(paths: readonly string[]): Promise<void> {
  for (const path of paths) {
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, twoBranchText(basename(path).slice(0, 2), 0));
  }
  await awaitClockAfter(paths.at(-1)!);
}

/** Each edit `session` audited, as its path, who the change is attributed to, and its text, in path order. */
function judged({ auditGeneratedEdits }: Session): string[] {
  return auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => `${edit.path} ${batch.attributed?.attribution} ${edit.generatedText}`)).sort();
}

/** Holds a Write on its audit until the returned function lets the result finish. Leave that audit out of `judged`. */
async function heldWrite(seer: Session, folder: string): Promise<() => Promise<void>> {
  const held = heldFirstAudit(seer, []);
  const input = { file_path: join(folder, "src", "hook.py"), content: "hook = 1\n" };
  await seer.bridge.begin("write-1", effectOf("write", input), input);
  await writeFile(input.file_path, input.content);
  const hook = seer.bridge.finish("write-1");
  await held.entered;
  seer.auditGeneratedEdits.mockClear();
  return async () => {
    held.release();
    await hook;
  };
}

/** Hold each take before its first read from `hold` until `release`. `entered` resolves as the first take is held. */
function heldTakes(walks: WorktreeWalks): { walks: WorktreeWalks; hold: () => void; entered: Promise<void>; release: () => void; count: () => number } {
  const entered = Promise.withResolvers<void>();
  const state = { holding: false, count: 0, released: Promise.withResolvers<void>() };
  const release = (): void => { state.released.resolve(); };
  releases.push(release);
  const held = (walk: WatcherWalk | undefined): WatcherWalk | undefined => walk === undefined ? undefined : {
    ...walk,
    take: async (taken, turn) => {
      if (state.holding) {
        state.count += 1;
        entered.resolve();
        await state.released.promise;
      }
      await walk.take(taken, turn);
    },
  };
  // The session asks the walks to watch it and for their session watch (`CodeRuleBridge` calls nothing else on them).
  const through = {
    watch: (watcher: WorktreeWatcher) => walks.watch({ ...watcher, start: () => held(watcher.start()) }),
    sessionWatch: () => walks.sessionWatch(),
  } as unknown as WorktreeWalks;
  // A session through them is one of the daemon of the sessions given `walks` itself.
  daemons.set(through, daemonOf(walks));
  const hold = (): void => {
    state.holding = true;
    state.released = Promise.withResolvers<void>();
  };
  return { walks: through, hold, entered: entered.promise, release, count: () => state.count };
}

/** Another writer's files in the worktree's `src/`, written outside any command, once the clock is past the last. */
async function otherWrites(worktree: string, names: readonly string[]): Promise<void> {
  const paths = names.map(name => join(worktree, "src", `${name}.py`));
  for (const [index, path] of paths.entries()) await writeFile(path, twoBranchText(names[index]!, 0));
  await awaitClockAfter(paths.at(-1)!);
}

/** `judged` of a session that judged each of its command's files (`own`) and of another writer's (`others`) once. */
function judgedOnce(own: readonly string[], others: readonly string[]): string[] {
  return [
    ...own.map(name => `../w/src/${name}.py writer ${twoBranchText(name, 0)}`),
    ...others.map(name => `../w/src/${name}.py unattributed ${twoBranchText(name, 0)}`),
  ];
}

/** A session past its first walk and gap. Only the walks' pacing clock and timers advance by hand, not file stamps. */
async function pacedLook(options: { readonly takeLimitMs?: number } = {}) {
  const { main, checkouts, worktrees } = await repository(["w"]);
  const worktree = worktrees[0]!;
  vi.useFakeTimers({ toFake: ["performance", "setTimeout", "clearTimeout"] });
  const walks = new WorktreeWalks({ gapMs: 5, textBytes: 2 * TWO_BRANCH_FILE_BYTES, takeWaitMs: 10, ...options });
  const watching = vi.spyOn(walks, "watch");
  const held = heldTexts(walks);
  const takes = heldTakes(held.walks);
  const seer = await session(main, checkouts, takes.walks);
  await walks.idle();
  vi.advanceTimersByTime(5);
  texts.clear();
  held.count(worktree);
  const watcher = watching.mock.calls[0]![0];
  const watch = watching.mock.results.find(result => result.type === "return")!.value;
  return { walks, watch, watcher, seer, main, worktree, takes, held };
}

/**
 * `walks` as a session sees them, with the turns they hand its takes watched: once `hold` is called, each read a take
 * asks a turn for waits for `release` before it asks the walks' own turn; `entered` resolves as the first one asks, and
 * `held` counts them. From then on `steps` notes each turn asked, begun and ended, and each time a take reads what its
 * walk found.
 */
function heldTurns(walks: WorktreeWalks) {
  const entered = Promise.withResolvers<void>();
  const released = Promise.withResolvers<void>();
  releases.push(released.resolve);
  const state = { holding: false, held: 0 };
  const steps: string[] = [];
  const note = (step: string): void => {
    if (state.holding && steps.at(-1) !== step) steps.push(step);
  };
  const spied = (turn: ReadTurn): ReadTurn => async read => {
    if (!state.holding) return await turn(read);
    state.held += 1;
    note("asks its turn");
    entered.resolve();
    await released.promise;
    return await turn(async () => {
      note("turn begins");
      try {
        return await read();
      } finally {
        note("turn ends");
      }
    });
  };
  const seen = (taken: TakenWalk): TakenWalk => "found" in taken ? { ...taken, found: new NotedMap(taken.found, () => note("reads the walk")) } : taken;
  const watched = (walk: WatcherWalk | undefined): WatcherWalk | undefined =>
    walk === undefined ? undefined : { ...walk, take: async (taken, turn) => await walk.take(seen(taken), spied(turn)) };
  // The session asks the walks to watch it and for their session watch (`CodeRuleBridge` calls nothing else on them).
  const through = {
    watch: (watcher: WorktreeWatcher) => walks.watch({ ...watcher, start: () => watched(watcher.start()) }),
    sessionWatch: () => walks.sessionWatch(),
  } as unknown as WorktreeWalks;
  // A session through them is one of the daemon of the sessions given `walks` itself.
  daemons.set(through, daemonOf(walks));
  return {
    walks: through,
    hold: () => { state.holding = true; },
    entered: entered.promise,
    release: released.resolve,
    steps,
    get held() { return state.held; },
  };
}

/** What a walk hands a session's take. */
type TakenWalk = Parameters<WatcherWalk["take"]>[0];

/** A copy of a map that calls `note` each time it is iterated: the take reads what its walk found by iterating it. */
class NotedMap<K, V> extends Map<K, V> {
  readonly #note: () => void;

  constructor(entries: ReadonlyMap<K, V>, note: () => void) {
    super(entries);
    this.#note = note;
  }

  override [Symbol.iterator](): MapIterator<[K, V]> {
    this.#note();
    return super[Symbol.iterator]();
  }
}

/** How many of `steps` read a walk outside a turn (`heldTurns`). */
function readsOutsideTurns(steps: readonly string[]): number {
  let inTurn = false;
  let outside = 0;
  for (const step of steps) {
    if (step === "turn begins" || step === "turn ends") inTurn = step === "turn begins";
    else if (step === "reads the walk" && !inTurn) outside += 1;
  }
  return outside;
}

/** Holds `held`'s first audit until `release`, noting each audit's paths in `order`; `entered` resolves as it starts. */
function heldFirstAudit(held: Session, order: string[]): { entered: Promise<void>; release: () => void } {
  const entered = Promise.withResolvers<void>();
  const released = Promise.withResolvers<void>();
  releases.push(released.resolve);
  const audit = held.auditGeneratedEdits.getMockImplementation()!;
  held.auditGeneratedEdits.mockImplementation(async (sessionId, batch) => {
    order.push(`audit ${batch.edits.map(edit => edit.path).join(" ")}`);
    if (order.length === 1) {
      entered.resolve();
      await released.promise;
    }
    return await audit(sessionId, batch);
  });
  return { entered: entered.promise, release: released.resolve };
}
