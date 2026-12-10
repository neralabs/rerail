import { describe, expect, it, vi } from "vitest";
import { withExperiments } from "../../../support/environment/experiments.js";
import { git } from "../../../support/merge-assist/git.js";
import { FakeGithub, mergeAssistWorkspaces, takeNotes } from "../../../support/merge-assist/workspace.js";
import { addPeers, byConflict, CHANGES, commitPeer, conflictsNew, conflictsStored, keptRows, keepUnreadable, knownConflictsMoved, loggedHook, nextPass, openConflicts, ownConnection, PEERS, peersBack, peersElsewhere, peerTip, pullOf, running, scanEndingWithinStop, stopDuring, stored, times, UNREACHED_MS } from "../support/service-stop-helpers.js";

vi.mock("node:child_process", { spy: true });
vi.mock("node:fs/promises", { spy: true });

// Merge Assist is experimental: every test here runs with it on, as a daemon started with the variable does.
withExperiments("MERGE_ASSIST");

const workspace = mergeAssistWorkspaces();

describe("Merge Assist's stop and a detection pass in flight", { timeout: 60_000 }, () => {
  it.each([
    ["reads the checkout's own branch and base", "refs/heads/master", false],
    ["compares the checkout's work with other branches", "--name-only", false],
    ["checks which open pull requests are work of their own", "--is-ancestor", true],
  ])("ends a scan that %s, still running when the stop's wait is over, at its next Git read: no Git runs once the stop resolves, and what was found stays", async (_, at, pulls) => {
    const ws = await workspace(pulls ? { remote: "https://github.com/acme/app.git" } : {});
    const tips = addPeers(ws);
    const github = new FakeGithub(pulls ? { pullRequests: tips.map(pullOf) } : {});
    const first = ws.service({ github });
    await first.setEnabled(ws.repo, true);
    const found = await first.scan(ws.repo);
    expect(found.conflicts).toHaveLength(PEERS);

    const service = ws.service({ github });
    const { runningAtStop, startedAfter } = await stopDuring(service, () => service.openSession(ws.repo, "claude-code", "session-1"), { at, waitMs: 0, held: true });

    expect(startedAfter).toEqual([]);
    expect(runningAtStop).toEqual([]);
    expect(await stored(ws)).toEqual({ lastScan: found.lastScan, scanning: false, conflicts: found.conflicts });
  });

  it("lets a scan that ends within the stop's wait store what it found, as a scan that ends before the stop does", async () => {
    const ws = await workspace();
    const tip = await knownConflictsMoved(ws);
    const service = ws.service();

    const { runningAtStop } = await stopDuring(service, () => service.openSession(ws.repo, "claude-code", "session-1"), { at: "--name-only", waitMs: UNREACHED_MS, held: false });

    expect(runningAtStop).toEqual([]);
    const scan = await stored(ws);
    expect({ peers: scan.lastScan?.peers, scanning: scan.scanning, conflicts: scan.conflicts.length, tip: peerTip(scan.conflicts) })
      .toEqual({ peers: { branches: PEERS, pullRequests: 0 }, scanning: false, conflicts: PEERS, tip });
  });

  it("lets the detection after an edit that ends within the stop's wait store what it found", async () => {
    const ws = await workspace();
    const tip = await knownConflictsMoved(ws);
    const service = ws.service();

    const { runningAtStop } = await stopDuring(service, () => service.detectAfterEdit(ws.repo, "session-1", "claude-code"), { at: "--name-only", waitMs: UNREACHED_MS, held: false });

    expect(runningAtStop).toEqual([]);
    const { conflicts } = await stored(ws);
    expect({ conflicts: conflicts.length, tip: peerTip(conflicts) }).toEqual({ conflicts: PEERS, tip });
  });

  it("lets a session's scan whose checkout Git was still locating when the stop came store what it found within the stop's wait", async () => {
    const ws = await workspace();
    const tip = await knownConflictsMoved(ws);
    const service = ws.service();

    const { runningAtStop } = await stopDuring(service, () => service.openSession(ws.repo, "claude-code", "session-1"), { at: "--show-toplevel", waitMs: UNREACHED_MS, held: false });

    expect(runningAtStop).toEqual([]);
    const scan = await stored(ws);
    expect({ peers: scan.lastScan?.peers, scanning: scan.scanning, conflicts: scan.conflicts.length, tip: peerTip(scan.conflicts) })
      .toEqual({ peers: { branches: PEERS, pullRequests: 0 }, scanning: false, conflicts: PEERS, tip });
  });

  it.each([
    ["whose `gh` listing answers within the stop's wait", "new", "gh"],
    ["already comparing the checkout's work with other branches when the stop came", "new", "--name-only"],
    ["whose `gh` listing answers within the stop's wait", "gone", "gh"],
    ["already comparing the checkout's work with other branches when the stop came", "gone", "--name-only"],
  ] as const)("stores what a scan %s finds %s, as a scan that ends before the stop does, and a service opened after hands its hook each event the stopped hook did not hear", async (_, change, at) => {
    const ws = await workspace({ remote: "https://github.com/acme/app.git" });
    const pullRequests = await CHANGES[change](ws);
    const heard = await loggedHook(ws);

    const { runningAtStop, startedAfter } = await scanEndingWithinStop(ws, at, pullRequests);

    expect(startedAfter).toEqual([]);
    expect(runningAtStop).toEqual([]);
    expect(heard()).toEqual([]);
    const scan = await stored(ws);
    expect({ scanned: scan.lastScan !== null, scanning: scan.scanning, open: await openConflicts(ws) })
      .toEqual({ scanned: true, scanning: false, open: change === "new" ? PEERS : 0 });
    await nextPass(ws, pullRequests);
    expect(heard().map(({ event }) => event)).toEqual(Array.from({ length: PEERS }, () => (change === "new" ? "detected" : "closed")));
  });

  it.each(["new", "gone"] as const)("with no hook command, stores what a scan already comparing when the stop came finds %s, and a service opened after shows it before any pass: the agents' notes and the page's conflicts", async change => {
    const ws = await workspace();
    const pullRequests = await CHANGES[change](ws);

    await scanEndingWithinStop(ws, "--name-only", pullRequests);

    const next = ws.service();
    expect({ open: await openConflicts(ws), notes: takeNotes(next, "session-2", ws.repo).length })
      .toEqual(change === "new" ? { open: PEERS, notes: PEERS } : { open: 0, notes: 0 });
  });

  it("hands the kept events to the hook once when two services pass at once", async () => {
    const ws = await workspace();
    await conflictsNew(ws);
    const heard = await loggedHook(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    expect(await openConflicts(ws)).toBe(PEERS);

    const own = [ownConnection(ws, new FakeGithub()), ownConnection(ws, new FakeGithub())];
    const passes = own.map(({ service }) => service);
    expect(await Promise.all(passes.map(async pass => await pass.detectAfterEdit(ws.repo)))).toEqual([true, true]);
    await Promise.all(passes.map(async pass => await pass.settled()));
    // Closed now, before the workspace's folder is removed: Windows refuses to remove a database a connection holds.
    for (const { close } of own) close();

    expect(heard().map(({ event }) => event)).toEqual(Array.from({ length: PEERS }, () => "detected"));
  });

  it("hands a kept `detected` before the next pass's `closed` of the same conflict when its conflict went before that pass", async () => {
    const ws = await workspace();
    await conflictsNew(ws);
    const heard = await loggedHook(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    for (let index = 0; index < PEERS; index += 1) commitPeer(ws, index, `Peer ${index}, elsewhere`, `src/peer-${index}.ts`);

    await nextPass(ws, []);

    const events = byConflict(heard());
    expect({ conflicts: events.size, open: await openConflicts(ws) }).toEqual({ conflicts: PEERS, open: 0 });
    for (const sequence of events.values()) expect(sequence).toEqual(["detected", "closed"]);
  });

  it("keeps nothing of a conflict one stopped scan found and a later stopped scan found gone: the hook never heard it open, and it is not open", async () => {
    const ws = await workspace();
    await conflictsNew(ws);
    const heard = await loggedHook(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    for (let index = 0; index < PEERS; index += 1) commitPeer(ws, index, `Peer ${index}, elsewhere`, `src/peer-${index}.ts`);
    await scanEndingWithinStop(ws, "--name-only", []);
    expect(await openConflicts(ws)).toBe(0);

    await nextPass(ws, []);

    expect(heard()).toEqual([]);
  });

  it("hands a conflict that three stopped scans found gone, found again and found gone as `closed`, then the `detected` of the pass that finds it once more: never one event twice in a row", async () => {
    const ws = await workspace();
    const heard = await loggedHook(ws);
    await conflictsStored(ws);
    for (const move of [peersElsewhere, peersBack, peersElsewhere]) {
      move(ws);
      await scanEndingWithinStop(ws, "--name-only", []);
    }
    expect(await openConflicts(ws)).toBe(0);
    peersBack(ws);

    await nextPass(ws, []);

    const events = byConflict(heard());
    expect({ conflicts: events.size, open: await openConflicts(ws) }).toEqual({ conflicts: PEERS, open: PEERS });
    for (const sequence of events.values()) expect(sequence).toEqual(["detected", "closed", "detected"]);
  });

  it("judges a conflict by its last kept event: one stopped scan found it gone and the next found it again, so a pass that finds it still open hands the kept `closed` then `detected`", async () => {
    const ws = await workspace();
    const heard = await loggedHook(ws);
    await conflictsStored(ws);
    peersElsewhere(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    peersBack(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    expect(await openConflicts(ws)).toBe(PEERS);

    await nextPass(ws, []);

    const events = byConflict(heard());
    expect({ conflicts: events.size, open: await openConflicts(ws), kept: keptRows(ws) }).toEqual({ conflicts: PEERS, open: PEERS, kept: 0 });
    for (const sequence of events.values()) expect(sequence).toEqual(["detected", "closed", "detected"]);
  });

  it.each([
    ["beside the kept events it can read", false],
    ["alone", true],
  ] as const)("hands the hook every kept event it can read and removes the key at the next pass when one kept entry has a shape this build does not know, %s", async (_, alone) => {
    const ws = await workspace();
    await conflictsNew(ws);
    const heard = await loggedHook(ws);
    await scanEndingWithinStop(ws, "--name-only", []);
    keepUnreadable(ws, alone);

    await nextPass(ws, []);

    expect({ heard: heard().map(({ event }) => event), kept: keptRows(ws) }).toEqual({ heard: alone ? [] : times(PEERS, "detected"), kept: 0 });
  });
});
