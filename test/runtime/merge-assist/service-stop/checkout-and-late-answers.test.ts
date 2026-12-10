import { type ChildProcess, spawn } from "node:child_process";
import { describe, expect, it, vi } from "vitest";
import { mergeAssistState } from "../../../../src/engine/index.js";
import { readConflicts, writeConflicts } from "../../../../src/runtime/merge-assist/conflict-store.js";
import { withExperiments } from "../../../support/environment/experiments.js";
import { git } from "../../../support/merge-assist/git.js";
import { FakeGithub, mergeAssistWorkspaces } from "../../../support/merge-assist/workspace.js";
import { actualSpawn, addCheckout, addPeers, commandLine, conflictsStored, HELD_READ, HeldGithub, holdAccessTo, holdWriteLock, isGit, keptRows, loggedHook, ownConnection, PEERS, running, stopDuring, stored, times, type LockHolder } from "../support/service-stop-helpers.js";

vi.mock("node:child_process", { spy: true });
vi.mock("node:fs/promises", { spy: true });

// Merge Assist is experimental: every test here runs with it on, as a daemon started with the variable does.
withExperiments("MERGE_ASSIST");

const workspace = mergeAssistWorkspaces();

describe("Merge Assist's stop and a detection pass in flight", { timeout: 60_000 }, () => {
  it("hands the `closed` of conflicts another pass stores in a checkout as Merge Assist is being turned off, as it hands those of the other checkouts", async () => {
    const ws = await workspace();
    const heard = await loggedHook(ws);
    await conflictsStored(ws);
    const other = addCheckout(ws, "other", "main");
    const service = ws.service();
    // As another process's pass would, while the turn-off locates its checkout, before it changes the store.
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      if (commandLine(args).includes("--show-toplevel") && readConflicts(ws.database, ws.repo).length > 0 && readConflicts(ws.database, other).length === 0) {
        writeConflicts(ws.database, other, readConflicts(ws.database, ws.repo), Date.now());
      }
      return actualSpawn(...args);
    });
    try {
      await service.setEnabled(ws.repo, false);
      await service.settled();
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }

    expect({ closed: heard().filter(({ event }) => event === "closed").length, other: readConflicts(ws.database, other), kept: keptRows(ws, other) })
      .toEqual({ closed: 2 * PEERS, other: [], kept: 0 });
  });

  it("reads the branches only of the checkouts it hands events in when Merge Assist is turned on or off, none of those passes scanned and found nothing in", async () => {
    const ws = await workspace();
    await ws.service().setEnabled(ws.repo, true);
    // Scanned before any peer is there: each pass finds nothing, and stores that it found nothing.
    const idle = ["idle-1", "idle-2", "idle-3", "idle-4"].map(name => addCheckout(ws, name, "main"));
    for (const checkout of idle) expect((await ws.service().scan(checkout)).conflicts).toEqual([]);
    const found = ws.database.select().from(mergeAssistState).all().filter(({ key }) => idle.some(checkout => key === `conflicts:${checkout}`));
    expect(found.map(({ valueJson }) => valueJson)).toEqual(times(idle.length, "[]"));
    await conflictsStored(ws);
    const reads = { on: [] as string[], off: [] as string[] };
    let turn: "on" | "off" = "on";
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      if (isGit(args)) reads[turn].push(commandLine(args));
      return actualSpawn(...args);
    });
    try {
      // Already on, asked from a checkout with nothing found: no event to hand.
      await ws.service().setEnabled(idle[0] ?? "", true);
      turn = "off";
      await ws.service().setEnabled(ws.repo, false);
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }

    const idleReads = reads.off.filter(line => idle.some(checkout => line.includes(checkout)));
    expect({ on: reads.on.filter(line => line.includes(ws.repo)), off: idleReads }).toEqual({ on: [], off: [] });
  });

  it("reads no other checkout's branches once a stop lands while turning Merge Assist off reads the first one's, keeps the events of all three, and answers the status", async () => {
    const ws = await workspace();
    await conflictsStored(ws);
    // Two more checkouts holding the main checkout's conflicts, as their own scans would store them: one scan in all
    // keeps the case within its time on a busy machine.
    const checkouts = [ws.repo, addCheckout(ws, "second", "mine"), addCheckout(ws, "third", "mine")];
    for (const checkout of checkouts.slice(1)) writeConflicts(ws.database, checkout, readConflicts(ws.database, ws.repo), Date.now());
    const service = ws.service();
    const reading = Promise.withResolvers<{ child: ChildProcess; line: string }>();
    const reads: string[] = [];
    let held = false;
    // Every Git the turn-off starts is counted; its first branch read is held until the test ends it.
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      const line = commandLine(args);
      if (isGit(args)) reads.push(line);
      if (held || !line.includes("symbolic-ref")) return actualSpawn(...args);
      held = true;
      const child = actualSpawn(process.execPath, HELD_READ, { stdio: ["pipe", "pipe", "pipe"] });
      reading.resolve({ child, line });
      return child;
    });
    try {
      const turnOff = service.setEnabled(ws.repo, false);
      const read = await reading.promise;
      await service.stop();
      read.child.kill("SIGKILL");

      // The database is open: the turn-off answers the checkout's status, as one that ends before the stop does.
      await expect(turnOff).resolves.toMatchObject({ enabled: false, conflicts: [] });
      const others = checkouts.slice(1);
      expect({ held: read.line.includes(ws.repo), others: reads.filter(line => others.some(checkout => line.includes(checkout))), kept: checkouts.map(checkout => keptRows(ws, checkout)) })
        .toEqual({ held: true, others: [], kept: [1, 1, 1] });
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }
  });

  it("resolves a stop with no wait whose release of a scan's mark meets another process's write lock without waiting for the lock, and leaves the mark to go stale, as when its process ends", async () => {
    const ws = await workspace({ remote: "https://github.com/acme/app.git" });
    addPeers(ws);
    await ws.service().setEnabled(ws.repo, true);
    const github = new HeldGithub();
    // Rerail's own connection, which waits five seconds for a lock.
    const { service, close, database } = ownConnection(ws, github);
    const busyTimeout: unknown = database.$client.pragma("busy_timeout", { simple: true });
    const asked = Promise.withResolvers<void>();
    github.onHeld = () => asked.resolve();
    const scan = service.openSession(ws.repo, "claude-code", "session-1");
    await asked.promise;
    const holder = holdWriteLock(ws.databasePath, ws.folder);
    await holder.held;
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    // As `DatabaseApiStores.close()` does: the stop, then the database closed in the same call. The other process gives
    // the lock back only once the test writes its file, after the close. A release that waited for the lock would hold
    // this thread until the other process's bound is over, then get the lock and remove the mark.
    const stopped = service.stop(0);
    const busyTimeoutAfter: unknown = database.$client.pragma("busy_timeout", { simple: true });
    close();
    const written = stderr.mock.calls.map(([text]) => String(text));
    stderr.mockRestore();
    await holder.release();
    github.release();
    await scan;

    await expect(stopped).resolves.toBeUndefined();
    expect({ written, busyTimeoutAfter }).toEqual({ written: [`rerail: Merge Assist could not give up its scan of ${ws.repo}: database is locked\n`], busyTimeoutAfter: busyTimeout });
    expect(await stored(ws)).toEqual({ lastScan: null, scanning: true, conflicts: [] });
  });

  it("resolves a stop with no wait whose caller keeps the database open until it resolves without waiting for another process's write lock at either release of a scan's mark", async () => {
    const ws = await workspace({ remote: "https://github.com/acme/app.git" });
    addPeers(ws);
    await ws.service().setEnabled(ws.repo, true);
    const github = new HeldGithub();
    const { service, close } = ownConnection(ws, github);
    const asked = Promise.withResolvers<void>();
    github.onHeld = () => asked.resolve();
    const scan = service.openSession(ws.repo, "claude-code", "session-1");
    await asked.promise;
    const holder = holdWriteLock(ws.databasePath, ws.folder);
    await holder.held;
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    // The other process gives the lock back only once the stop has resolved and the database has closed. A release that
    // waited for the lock would hold this thread until the other process's bound is over, then get it and remove the mark.
    await service.stop(0);
    const written = stderr.mock.calls.map(([text]) => String(text));
    stderr.mockRestore();
    close();
    await holder.release();
    github.release();
    await scan;

    const busy = `rerail: Merge Assist could not give up its scan of ${ws.repo}: database is locked\n`;
    expect({ written, stored: await stored(ws) }).toEqual({ written: [busy, busy], stored: { lastScan: null, scanning: true, conflicts: [] } });
  });

  it("gives up the mark of a scan still running when a stop's wait is over once another process's write lock frees, as before", async () => {
    const ws = await workspace();
    addPeers(ws);
    await ws.service().setEnabled(ws.repo, true);
    const { service, close } = ownConnection(ws, new FakeGithub());
    // In place of the scan's first comparing read runs another process holding the write lock. Once the stop's wait is
    // over, the stop ends every read still running, this one with it, right before it gives up the scan's mark on this
    // thread: the lock frees while that release waits for it, and a release that did not wait would meet it held.
    const holding = Promise.withResolvers<LockHolder>();
    let holder: LockHolder | undefined;
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      if (holder !== undefined || !commandLine(args).includes("--name-only")) return actualSpawn(...args);
      holder = holdWriteLock(ws.databasePath, ws.folder);
      holding.resolve(holder);
      return holder.child;
    });
    let written: string[] = [];
    try {
      const scan = service.openSession(ws.repo, "claude-code", "session-1");
      await (await holding.promise).held;
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      try {
        await service.stop(10);
      } finally {
        written = stderr.mock.calls.map(([text]) => String(text)).filter(text => text.includes("Merge Assist"));
        stderr.mockRestore();
      }
      await scan;
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }
    close();

    expect(written).toEqual([]);
    expect(await stored(ws)).toEqual({ lastScan: null, scanning: false, conflicts: [] });
  });

  it("returns once the Git it ended has exited while a scan waits for a file call that never answers, and the scan then writes nothing to the closed database and starts no Git", async () => {
    const ws = await workspace();
    addPeers(ws);
    await ws.service().setEnabled(ws.repo, true);
    const { service, close } = ownConnection(ws, new FakeGithub());
    let release = (): void => undefined;

    const { runningAtStop, startedAfter } = await stopDuring(service, () => service.openSession(ws.repo, "claude-code", "session-1"), {
      trigger: stop => {
        release = holdAccessTo(ws.repo, stop).release;
      },
      waitMs: 0,
      held: false,
      // The call answers only once the stop has resolved and the database has closed.
      afterStop: () => {
        close();
        release();
      },
    });

    expect(startedAfter).toEqual([]);
    expect(runningAtStop).toEqual([]);
    expect(await stored(ws)).toEqual({ lastScan: null, scanning: false, conflicts: [] });
  });

  it("lets a scan that `gh` answers once the stop has resolved and the database has closed write nothing", async () => {
    const ws = await workspace({ remote: "https://github.com/acme/app.git" });
    addPeers(ws);
    await ws.service().setEnabled(ws.repo, true);
    const github = new HeldGithub();
    const { service, close } = ownConnection(ws, github);

    const { runningAtStop, startedAfter } = await stopDuring(service, () => service.openSession(ws.repo, "claude-code", "session-1"), {
      trigger: stop => {
        github.onHeld = stop;
      },
      waitMs: 0,
      held: false,
      afterStop: () => {
        close();
        github.release();
      },
    });

    expect(startedAfter).toEqual([]);
    expect(runningAtStop).toEqual([]);
    expect(await stored(ws)).toEqual({ lastScan: null, scanning: false, conflicts: [] });
  });

  it("lets a scan that `gh` answers right after a stop with no wait, whose caller closed the database without awaiting it, write nothing and start no Git", async () => {
    const ws = await workspace({ remote: "https://github.com/acme/app.git" });
    addPeers(ws);
    await ws.service().setEnabled(ws.repo, true);
    const github = new HeldGithub();
    const { service, close } = ownConnection(ws, github);
    const asked = Promise.withResolvers<void>();
    github.onHeld = () => asked.resolve();
    const scan = service.openSession(ws.repo, "claude-code", "session-1");
    await asked.promise;
    const started: string[] = [];
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      if (isGit(args)) started.push(commandLine(args));
      return actualSpawn(...args);
    });
    try {
      // As `DatabaseApiStores.close()` does: the stop, then the database closed in the same call.
      const stopped = service.stop(0);
      close();
      github.release();
      await scan;
      await stopped;
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }

    expect(started).toEqual([]);
    expect(await stored(ws)).toEqual({ lastScan: null, scanning: false, conflicts: [] });
  });

  it("ends a session's locating of its checkout still running when the stop's wait is over: no Git runs once the stop resolves, and nothing is written", async () => {
    const ws = await workspace();
    addPeers(ws);
    await ws.service().setEnabled(ws.repo, true);
    const { service, close } = ownConnection(ws, new FakeGithub());

    const { runningAtStop, startedAfter } = await stopDuring(service, () => service.openSession(ws.repo, "claude-code", "session-1"), {
      at: "--show-toplevel", waitMs: 0, held: true, afterStop: close,
    });

    expect(startedAfter).toEqual([]);
    expect(runningAtStop).toEqual([]);
    expect(await stored(ws)).toEqual({ lastScan: null, scanning: false, conflicts: [] });
  });
});
