import { type ChildProcess, spawn } from "node:child_process";
import { describe, expect, it, vi } from "vitest";
import { recordCheckout, setUpRepository } from "../../../../src/engine/index.js";
import { setRepositoryStarted } from "../../../../src/runtime/index.js";
import { readConflicts, writeConflicts } from "../../../../src/runtime/merge-assist/conflict-store.js";
import { withExperiments } from "../../../support/environment/experiments.js";
import { git } from "../../../support/merge-assist/git.js";
import { FakeGithub, mergeAssistWorkspaces } from "../../../support/merge-assist/workspace.js";
import { actualSpawn, addCheckout, addPeers, byConflict, CHANGES, commandLine, commitPeer, conflictsNew, conflictsStored, HELD_READ, HeldGithub, holdAccessTo, holdWriteLock, keptEntries, keptRows, keepUnreadable, LOCK_OUTLASTS_WAIT_MS, LOCK_PAST_STOP_WAIT_MS, loggedHook, nextPass, openConflicts, ownConnection, PEERS, peersBack, peersElsewhere, running, scanEndingWithinStop, stopDuring, stopWhileScanWaits, times, UNREACHED_MS } from "../support/service-stop-helpers.js";

vi.mock("node:child_process", { spy: true });
vi.mock("node:fs/promises", { spy: true });

// Merge Assist is experimental: every test here runs with it on, as a daemon started with the variable does.
withExperiments("MERGE_ASSIST");

const workspace = mergeAssistWorkspaces();

describe("Merge Assist's stop and a detection pass in flight", { timeout: 60_000 }, () => {
  it("keeps the kept events it can read beside the events of a scan that ends within the stop's wait when one kept entry has a shape this build does not know, and leaves that entry out", async () => {
    const ws = await workspace();
    const heard = await loggedHook(ws);
    await conflictsStored(ws);
    peersElsewhere(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    keepUnreadable(ws);
    peersBack(ws);

    await scanEndingWithinStop(ws, "--name-only", []);

    expect(keptEntries(ws).map(({ event }) => event)).toEqual([...times(PEERS, "closed"), ...times(PEERS, "detected")]);
    await nextPass(ws, []);
    const events = byConflict(heard());
    expect({ conflicts: events.size, kept: keptRows(ws) }).toEqual({ conflicts: PEERS, kept: 0 });
    for (const sequence of events.values()) expect(sequence).toEqual(["detected", "closed", "detected"]);
  });

  it.each([
    ["new", "gone", peersElsewhere],
    ["gone", "open again", peersBack],
  ] as const)("hands the hook no kept event the store contradicts: a scan that ends within the stop's wait finds the conflicts %s, then a build without the kept events' key stores them %s", async (change, _, undo) => {
    const ws = await workspace();
    const pullRequests = await CHANGES[change](ws);
    const heard = await loggedHook(ws);
    const before = readConflicts(ws.database, ws.repo);
    await scanEndingWithinStop(ws, "--name-only", pullRequests);
    // As a pass of a build without the key: it finds the conflicts as they were before the scan and stores them,
    // neither reading the key nor clearing it.
    undo(ws);
    writeConflicts(ws.database, ws.repo, before, Date.now());

    await nextPass(ws, pullRequests);

    expect({ heard: heard(), open: await openConflicts(ws), kept: keptRows(ws) }).toEqual({ heard: [], open: change === "new" ? 0 : PEERS, kept: 0 });
  });

  it("keeps the `closed` of a conflict dismissed during the stop's wait, and a service opened after hands it to its hook", async () => {
    const ws = await workspace({ remote: "https://github.com/acme/app.git" });
    const { pullRequests, ids } = await conflictsStored(ws);
    const heard = await loggedHook(ws);
    const github = new HeldGithub({ pullRequests });
    const { service, scan, stopped } = await stopWhileScanWaits(ws, github);

    await service.dismissConflict(ws.repo, ids[0] ?? "");
    github.release();
    await scan;
    await stopped;

    expect(heard()).toEqual([]);
    await nextPass(ws, pullRequests);
    expect(heard()).toEqual([{ event: "closed", id: ids[0] }]);
  });

  it("keeps the `closed` of each conflict open when Merge Assist is turned off during the stop's wait, and the first pass once it is on again hands each to its hook before its own `detected`", async () => {
    const ws = await workspace({ remote: "https://github.com/acme/app.git" });
    const { pullRequests } = await conflictsStored(ws);
    const heard = await loggedHook(ws);
    const github = new HeldGithub({ pullRequests });
    const { service, scan, stopped } = await stopWhileScanWaits(ws, github);

    await service.setEnabled(ws.repo, false);
    github.release();
    await scan;
    await stopped;

    expect(heard()).toEqual([]);
    await ws.service().setEnabled(ws.repo, true);
    await nextPass(ws, pullRequests);
    const events = byConflict(heard());
    expect(events.size).toBe(PEERS);
    for (const sequence of events.values()) expect(sequence).toEqual(["closed", "detected"]);
  });

  it.each(["dismissal", "turn-off"] as const)("hands the kept `detected` of a scan that ended within the stop's wait before the `closed` of a %s in a service opened after", async change => {
    const ws = await workspace();
    await conflictsNew(ws);
    const heard = await loggedHook(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    const next = ws.service();
    const [dismissed = ""] = (await next.status(ws.repo)).conflicts.map(conflict => conflict.id);

    await (change === "dismissal" ? next.dismissConflict(ws.repo, dismissed) : next.setEnabled(ws.repo, false));
    await next.settled();

    const events = byConflict(heard());
    expect(events.size).toBe(PEERS);
    for (const [id, sequence] of events) expect(sequence).toEqual(change === "turn-off" || id === dismissed ? ["detected", "closed"] : ["detected"]);
  });

  it.each([
    ["the `closed` events of scans that found the conflicts gone within the stop's wait", "with no wait", true, 0],
    ["the `closed` of each conflict still open", "with a wait", false, UNREACHED_MS],
  ] as const)("keeps in two checkouts %s when a stop %s lands while turning Merge Assist off reads the first one's branches, and the next turn-off hands each to the hook once", async (_, _wait, gone, waitMs) => {
    const ws = await workspace();
    // A second checkout with the main checkout's work: every peer conflicts with it too.
    const checkouts = [ws.repo, addCheckout(ws, "mine-too", "mine")];
    const heard = await loggedHook(ws);
    addPeers(ws);
    const first = ws.service();
    await first.setEnabled(ws.repo, true);
    for (const checkout of checkouts) expect((await first.scan(checkout)).conflicts).toHaveLength(PEERS);
    await first.settled();
    if (gone) {
      peersElsewhere(ws);
      for (const checkout of checkouts) await scanEndingWithinStop(ws, "--name-only", [], checkout);
    }
    const { service, close } = ownConnection(ws, new FakeGithub());
    // Once the stop has resolved: a second stop with no wait, as a runtime's stores give as they close, and the close.
    const stopAgainAndClose = (): void => {
      void service.stop(0);
      close();
    };

    // The first branch read answers only once the database has closed. The turn-off's answer, read after, meets the
    // closed database, as before.
    const turnOff = (): Promise<unknown> => service.setEnabled(ws.repo, false).catch(() => undefined);
    await stopDuring(service, turnOff, { at: "symbolic-ref", waitMs, held: true, afterStop: stopAgainAndClose });

    const kept = (): number[] => checkouts.map(checkout => keptRows(ws, checkout));
    expect({ heard: heard().length, kept: kept() }).toEqual({ heard: 2 * PEERS, kept: [1, 1] });
    const next = ws.service();
    await next.setEnabled(ws.repo, true);
    await next.setEnabled(ws.repo, false);
    await next.settled();
    await next.stop();
    expect({ closed: heard().filter(({ event }) => event === "closed").length, kept: kept() }).toEqual({ closed: 2 * PEERS, kept: [0, 0] });
  });

  it("goes on with a stop with no wait that meets another process's write lock as it keeps the events turning Merge Assist off has not handed yet, and says they are not kept", async () => {
    const ws = await workspace();
    const heard = await loggedHook(ws);
    await conflictsStored(ws);
    const { service, close } = ownConnection(ws, new FakeGithub());
    const reading = Promise.withResolvers<ChildProcess>();
    let held = false;
    // The turn-off's first branch read is held until the test ends it.
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      if (held || !commandLine(args).includes("symbolic-ref")) return actualSpawn(...args);
      held = true;
      const child = actualSpawn(process.execPath, HELD_READ, { stdio: ["pipe", "pipe", "pipe"] });
      reading.resolve(child);
      return child;
    });
    try {
      const turnOff = service.setEnabled(ws.repo, false).catch(() => undefined);
      const read = await reading.promise;
      const holder = holdWriteLock(ws.databasePath, ws.folder);
      await holder.held;
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      // As `DatabaseApiStores.close()` does. A stop that waited for the lock would hold this thread until the other
      // process's bound is over, then get the lock and keep the events.
      const stopped = service.stop(0);
      close();
      const written = stderr.mock.calls.map(([text]) => String(text));
      stderr.mockRestore();
      await holder.release();
      read.kill("SIGKILL");
      await turnOff;

      await expect(stopped).resolves.toBeUndefined();
      const lost = "rerail: Merge Assist could not keep the conflict events it had not handed: database is locked\n";
      expect({ written, kept: keptRows(ws), closed: heard().filter(({ event }) => event === "closed") }).toEqual({ written: [lost], kept: 0, closed: [] });
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }
  });

  it("keeps in two checkouts the events turning Merge Assist off has not handed yet when a stop with a wait meets another process's write lock: it waits for the lock, which frees within Rerail's wait for one", async () => {
    const ws = await workspace();
    // A second checkout with the main checkout's work: every peer conflicts with it too.
    const checkouts = [ws.repo, addCheckout(ws, "mine-too", "mine")];
    addPeers(ws);
    const first = ws.service();
    await first.setEnabled(ws.repo, true);
    for (const checkout of checkouts) expect((await first.scan(checkout)).conflicts).toHaveLength(PEERS);
    // Rerail's own connection, which waits five seconds for a lock.
    const { service, close } = ownConnection(ws, new FakeGithub());
    const reading = Promise.withResolvers<ChildProcess>();
    let held = false;
    // The turn-off's first branch read is held until the test ends it.
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      if (held || !commandLine(args).includes("symbolic-ref")) return actualSpawn(...args);
      held = true;
      const child = actualSpawn(process.execPath, HELD_READ, { stdio: ["pipe", "pipe", "pipe"] });
      reading.resolve(child);
      return child;
    });
    let written: string[] = [];
    try {
      const turnOff = service.setEnabled(ws.repo, false).catch(() => undefined);
      const read = await reading.promise;
      const holder = holdWriteLock(ws.databasePath, ws.folder);
      await holder.held;
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      // The other process gives the lock back at its bound, within the five seconds: a stop that waits for the lock holds
      // this thread until then and keeps the events; one that did not wait would meet the lock held and lose them.
      try {
        await service.stop(UNREACHED_MS);
      } finally {
        written = stderr.mock.calls.map(([text]) => String(text)).filter(text => text.includes("Merge Assist"));
        stderr.mockRestore();
      }
      await holder.release();
      read.kill("SIGKILL");
      await turnOff;
      // Closed before the workspace's folder goes: Windows refuses to remove a database a connection holds open.
      close();
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }

    expect({ written, kept: checkouts.map(checkout => keptRows(ws, checkout)) }).toEqual({ written: [], kept: [1, 1] });
  });

  it("ends a running hook command before it waits for another process's write lock when a stop with a wait lands while turning Merge Assist off reads the first checkout's branches, then keeps the events in two checkouts", async () => {
    const ws = await workspace();
    const { ids } = await conflictsStored(ws);
    // A second checkout holding the main checkout's conflicts, as its own scan would store them.
    const checkouts = [ws.repo, addCheckout(ws, "mine-too", "mine")];
    writeConflicts(ws.database, checkouts[1] ?? "", readConflicts(ws.database, ws.repo), Date.now());
    // A hook command that runs until it is ended; its own time limit is past the case's.
    await ws.service().updateSettings(ws.repo, { hook: { command: [process.execPath, ...HELD_READ, "held-hook-command"], timeoutSeconds: 60 } });
    // Rerail's own connection, which waits five seconds for a lock.
    const { service, close } = ownConnection(ws, new FakeGithub());
    const hookCommand = Promise.withResolvers<ChildProcess>();
    const reading = Promise.withResolvers<ChildProcess>();
    let holdNextBranchRead = false;
    // The hook command is seen as it starts; the turn-off's first branch read is held until the test ends it.
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      if (commandLine(args).includes("held-hook-command")) {
        const child = actualSpawn(...args);
        hookCommand.resolve(child);
        return child;
      }
      if (!holdNextBranchRead || !commandLine(args).includes("symbolic-ref")) return actualSpawn(...args);
      holdNextBranchRead = false;
      const child = actualSpawn(process.execPath, HELD_READ, { stdio: ["pipe", "pipe", "pipe"] });
      reading.resolve(child);
      return child;
    });
    let written: string[] = [];
    try {
      // A dismissal hands its `closed` to the hook, whose command then runs.
      await service.dismissConflict(ws.repo, ids[0] ?? "");
      const command = await hookCommand.promise;
      holdNextBranchRead = true;
      const turnOff = service.setEnabled(ws.repo, false);
      const read = await reading.promise;
      // The other process gives the lock back once the hook command has exited, as it sees for itself, and not by
      // itself within Rerail's five seconds: a stop that waits for the lock before it ends the command meets the lock
      // held all that wait.
      const holder = holdWriteLock(ws.databasePath, ws.folder, { boundMs: LOCK_OUTLASTS_WAIT_MS, untilExitOf: command.pid ?? 0 });
      await holder.held;
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      try {
        await service.stop(UNREACHED_MS);
      } finally {
        written = stderr.mock.calls.map(([text]) => String(text)).filter(text => text.includes("could not keep"));
        stderr.mockRestore();
      }
      await holder.release();
      read.kill("SIGKILL");
      await turnOff;
      // Closed before the workspace's folder goes: Windows refuses to remove a database a connection holds open.
      close();

      expect({ written, kept: checkouts.map(checkout => keptRows(ws, checkout)) }).toEqual({ written: [], kept: [1, 1] });
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }
  });

  it("lets a scan in another repository that ends within the stop's wait store what it found when a stop with a wait first waits for another process's write lock to keep the events turning Merge Assist off has not handed: the scan's wait leaves out the keep's", async () => {
    const ws = await workspace();
    await conflictsStored(ws);
    // Another repository in the same database with Merge Assist on, its checkout's work conflicting with one peer: a
    // scan there stores what it found once Merge Assist is off in the first.
    const other = await workspace();
    const { repositoryKey } = recordCheckout(ws.database, other.repo, "person");
    setUpRepository(ws.database, repositoryKey, { packs: [] });
    setRepositoryStarted(ws.database, repositoryKey, true);
    commitPeer(other, 0, "Orders, take 0");
    await ws.service().setEnabled(other.repo, true);
    // Rerail's own connection, which waits five seconds for a lock.
    const { service, close } = ownConnection(ws, new FakeGithub());
    // The other repository's scan is held at its check that the checkout's folder is there; Git reads follow it.
    const checking = Promise.withResolvers<void>();
    const folderCheck = holdAccessTo(other.repo, () => checking.resolve());
    const scan = service.openSession(other.repo, "claude-code", "session-1");
    await checking.promise;
    const reading = Promise.withResolvers<ChildProcess>();
    let held = false;
    // The turn-off's first branch read is held until the test ends it.
    vi.mocked(spawn).mockImplementation((...args: Parameters<typeof spawn>) => {
      const line = commandLine(args);
      if (held || !line.includes("symbolic-ref") || !line.includes(ws.repo)) return actualSpawn(...args);
      held = true;
      const child = actualSpawn(process.execPath, HELD_READ, { stdio: ["pipe", "pipe", "pipe"] });
      reading.resolve(child);
      return child;
    });
    let written: string[] = [];
    try {
      const turnOff = service.setEnabled(ws.repo, false);
      const read = await reading.promise;
      // The other process gives the lock back at its bound, past the stop's wait and within Rerail's five seconds for a
      // lock. The scan's folder check answers once that process has exited, which this thread hears only after the keep.
      const holder = holdWriteLock(ws.databasePath, ws.folder, { boundMs: LOCK_PAST_STOP_WAIT_MS });
      holder.child.once("exit", () => folderCheck.release());
      await holder.held;
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      try {
        // The default wait, as the daemon stops Merge Assist.
        await service.stop();
      } finally {
        written = stderr.mock.calls.map(([text]) => String(text)).filter(text => text.includes("could not keep"));
        stderr.mockRestore();
      }
      read.kill("SIGKILL");
      await turnOff;
      await scan;
      // Closed before the workspace's folder goes: Windows refuses to remove a database a connection holds open.
      close();

      const { lastScan, conflicts } = await ws.service().status(other.repo);
      expect({ written, kept: keptRows(ws), scanned: lastScan !== null, conflicts: conflicts.length }).toEqual({ written: [], kept: 1, scanned: true, conflicts: 1 });
    } finally {
      vi.mocked(spawn).mockImplementation(actualSpawn);
    }
  });
});
