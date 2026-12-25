import { existsSync, readdirSync } from "node:fs";
import { lstat, mkdir, realpath, rename, writeFile } from "node:fs/promises";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { physicalPath } from "../../../../src/engine/catalog/checkout-control.js";
import { CodeRuleBridge, MAX_TOLD_AT_ONCE, MAX_TOLD_GAPS, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { holdDeletePending } from "../../../support/platform/delete-pending.js";
import { denyAccess, restoreAccess } from "../../../support/platform/deny-access.js";
import { startChurn } from "../../../support/processes/churn.js";
import { releasedInOrder } from "../../../support/platform/released-in-order.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { discovery, gitFileReads, listings } from "./support/bridge-mocks.js";
import { auditor, awaitClockAfter, createBridge, directories, git, holdDiscovery, opened, passes, registerBridgeCleanup, response, settled, shell, twoBranches, withWorktree, workingIn, workspace } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

describe("CodeRuleBridge", () => {
  describe("a walk that cannot read part of the folder", () => {
    /**
     * A bridge whose boundaries wait for their walk however long this machine takes, unless `options` set another wait:
     * each answer is its own walk's.
     */
    const gapBridge = (...[root, evaluator, options]: ConstructorParameters<typeof CodeRuleBridge>): CodeRuleBridge =>
      createBridge(root, evaluator, { discoveryWaitMs: Number.POSITIVE_INFINITY, ...options });
    const OVERSIZE = "Source exceeds 1000000 byte policy limit";
    /** A gap as the bridge tells it: keyed by its path and its reason's kind (the error's code, else the reason). */
    const toldGap = (path: string, reason: string, kind: string) => ({ boundary: "turn", path, reason, key: JSON.stringify([path, kind]) });
    const failedWith = (message: string) => expect.objectContaining({
      failures: [{ clauseId: "source-discovery", code: "source-incomplete", message, stage: "scan" }],
    });
    /**
     * Makes each later walk fail to open `folder` as a folder the user may not read does, until the test ends; with
     * `held`, once `held(call)` resolves (the walk's first call is 0). Returns the error's text.
     */
    function denyFolder(folder: string, code = "EACCES", held?: (call: number) => Promise<void>): string {
      const message = `${code}: permission denied, opendir '${folder}'`;
      discovery.directories.set(folder, Array.from({ length: 50 }, (_, call) => async (): Promise<void> => {
        await held?.(call);
        throw Object.assign(new Error(message), { code, syscall: "opendir", path: folder });
      }));
      return message;
    }
    /** An error as Node gives it for a path that is not there. */
    const gone = (syscall: string, path: string) => async (): Promise<void> => {
      throw Object.assign(new Error(`ENOENT: no such file or directory, ${syscall} '${path}'`), { code: "ENOENT", syscall, path });
    };
    /** An error as Node gives it for a path that is no folder, or one of whose folders is a file. */
    const notAFolder = (syscall: string, path: string) => async (): Promise<void> => {
      throw Object.assign(new Error(`ENOTDIR: not a directory, ${syscall} '${path}'`), { code: "ENOTDIR", syscall, path });
    };

    it("tells the gap callback each place once, keyed by its path and its error's code, and says them in path order", async () => {
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      const denial = denyFolder(locked);
      // An unlisted file too large to read is said once at its stamp; the folder at each turn the walk cannot read it.
      await writeFile(join(root, "dump.raw"), "x\n".repeat(500_001));
      const gaps: unknown[] = [];
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), {
        onDiscoveryGaps: told => { gaps.push(...told); },
      });
      await bridge.openWorkspace("session-1");

      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`dump.raw: ${OVERSIZE}; src/locked: ${denial}`));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
      expect(gaps).toEqual([toldGap("dump.raw", OVERSIZE, OVERSIZE), toldGap("src/locked", denial, "EACCES")]);
      discovery.directories.delete(locked);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(gaps).toHaveLength(2);
    });

    // A generated source of a listed language past the limit, such as an OpenAPI document a command writes, is a place the
    // rules could not check: no edit of it reaches the auditor, which would fail its audit for every rule, and the file
    // beside it is checked.
    it("says a source a command wrote past the byte limit once at its stamp, and audits only the file beside it", async () => {
      const root = await workspace();
      const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const gaps: unknown[] = [];
      const bridge = gapBridge(root, auditor(audit), { onDiscoveryGaps: told => { gaps.push(...told); } });
      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));

      await shell(bridge, async () => {
        await writeFile(join(root, "src", "openapi.py"), "x = 1\n".repeat(200_000));
        await writeFile(join(root, "src", "beside.py"), "violation\n");
      });
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/openapi.py: ${OVERSIZE}`));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(audit.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).toEqual(["src/beside.py"]);
      expect(gaps).toEqual([toldGap("src/openapi.py", OVERSIZE, OVERSIZE)]);
    });

    // Its size alone says that no rule can check it, so the session hears at the pass that finds it, not once the command
    // that may still be writing it ends.
    it("says a source the session saw, once a command still running writes it past the byte limit", async () => {
      const root = await workspace();
      await writeFile(join(root, "src", "openapi.py"), "x = 1\n");
      const gaps: unknown[] = [];
      const audited = auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch)));
      const bridge = gapBridge(root, audited, { onDiscoveryGaps: told => { gaps.push(...told); } });
      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));

      // Left in the background: the turn's end finishes every other call of the session, and this one still runs.
      const command = "python3 generate.py";
      await bridge.begin("shell-1", { kind: "command", command, shell: "posix", background: true }, { command });
      await writeFile(join(root, "src", "openapi.py"), "x = 1\n".repeat(200_000));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/openapi.py: ${OVERSIZE}`));
      expect(gaps).toEqual([toldGap("src/openapi.py", OVERSIZE, OVERSIZE)]);
      await bridge.backgroundEnded("shell-1");
    });

    // The walk leaves the file to the command unread, so what the session last met there stands until the command ends.
    it("still says a source no walk could read, without another read, while a command that writes it runs", async () => {
      const root = await workspace();
      const path = join(root, "src", "held.py");
      await writeFile(path, "x = 1\n");
      const message = `EBUSY: resource busy or locked, open '${path}'`;
      const held = Array.from({ length: 50 }, () => async (): Promise<void> => { throw Object.assign(new Error(message), { code: "EBUSY" }); });
      discovery.opens.set(path, held);
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/held.py: ${message}`));

      const command = "python3 generate.py";
      await bridge.begin("shell-1", { kind: "command", command, shell: "posix", background: true }, { command });
      await writeFile(path, "x = 2\n");
      const unused = held.length;
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/held.py: ${message}`));
      expect(held).toHaveLength(unused);
      discovery.opens.delete(path);
      await bridge.backgroundEnded("shell-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
    });

    it("says nothing of a file whose folder lists again, at each look while a command that writes the file runs", async () => {
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      const path = join(locked, "a.py");
      await writeFile(path, "x = 1\n");
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      const denial = denyFolder(locked);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
      discovery.directories.delete(locked);

      const command = "python3 generate.py";
      await bridge.begin("shell-1", { kind: "command", command, shell: "posix", background: true }, { command });
      await writeFile(path, "x = 2\n");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      await bridge.backgroundEnded("shell-1");
    });

    it("says an unlisted file past the byte limit again at each stamp a running command gives it, until it fits", async () => {
      const root = await workspace();
      const path = join(root, "dump.raw");
      await writeFile(path, "x\n".repeat(500_001));
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`dump.raw: ${OVERSIZE}`));

      const command = "python3 dump.py";
      await bridge.begin("shell-1", { kind: "command", command, shell: "posix", background: true }, { command });
      await writeFile(path, "x\n".repeat(500_002));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`dump.raw: ${OVERSIZE}`));
      await writeFile(path, "x\n");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      await bridge.backgroundEnded("shell-1");
    });

    it("tells nothing new when later walks meet the same places in other orders, and says them the same way", async () => {
      const root = await workspace();
      const folders = ["a", "b", "c"].map(name => join(root, "src", name));
      // Each walk meets the three denials in another order: walk k ends folder k % 3's first, then the next ones in turn.
      const released = releasedInOrder(3, walk => [0, 1, 2].map(turn => (turn + walk) % 3));
      const denials = await Promise.all(folders.map(async (folder, index) => {
        await mkdir(folder);
        return denyFolder(folder, "EACCES", async call => await released(call, index));
      }));
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");

      const said = denials.map((denial, index) => `src/${"abc"[index]}: ${denial}`).join("; ");
      try {
        for (let turn = 0; turn < 3; turn += 1) await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(said));
      } finally {
        released.drain();
      }
      expect(onDiscoveryGaps.mock.calls.flatMap(([told]) => told)).toEqual(denials.map((denial, index) => toldGap(`src/${"abc"[index]}`, denial, "EACCES")));
    });

    it("tells a folder whose files it saw before as the folder alone, as a walk that never saw them does", async () => {
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      await writeFile(join(locked, "a.py"), "a = 1\n");
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));

      const denial = denyFolder(locked);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src/locked", denial, "EACCES")]]]);
    });

    it("tells a place that heals and breaks again once, and again when it breaks for another reason", async () => {
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");

      const denial = denyFolder(locked);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
      discovery.directories.delete(locked);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      denyFolder(locked);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
      // The same place for the same reason is the gap already on the record; another reason is a new fact.
      expect(onDiscoveryGaps).toHaveBeenCalledTimes(1);
      const tooMany = denyFolder(locked, "EMFILE");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${tooMany}`));
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src/locked", denial, "EACCES")]], [[toldGap("src/locked", tooMany, "EMFILE")]]]);
    });

    it("leaves out a path its folder's listing named that is gone when the walk examines it, as a read does", async () => {
      const root = await workspace();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      // Listed, then gone by the walk's lstat or opendir: a file, a folder, and a folder that goes between the two.
      const file = join(root, "src", "temp.py");
      const folder = join(root, "src", "temp");
      const listed = join(root, "src", "listed");
      await writeFile(file, "t = 1\n");
      await mkdir(folder);
      await mkdir(listed);
      discovery.lstats.set(file, [gone("lstat", file)]);
      discovery.lstats.set(folder, [gone("lstat", folder)]);
      discovery.directories.set(listed, [gone("opendir", listed)]);

      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
      expect(discovery.lstats.get(file)).toEqual([]);
      expect(discovery.directories.get(listed)).toEqual([]);
      // The folder the session works in is no listed path: one Rerail cannot find stays a gap, as before.
      discovery.lstats.set(root, [gone("lstat", root)]);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`.: ENOENT: no such file or directory, lstat '${root}'`));
    });

    it("leaves out a path its folder's listing named that a file replaced, or whose folder a file replaced, when the walk examines it", async () => {
      const root = await workspace();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      // Listed, then ENOTDIR: a folder that is a file by the walk's opendir, a file whose folder is a file by its lstat.
      const listed = join(root, "src", "listed");
      const file = join(root, "src", "temp.py");
      await mkdir(listed);
      await writeFile(file, "t = 1\n");
      discovery.directories.set(listed, [notAFolder("opendir", listed)]);
      discovery.lstats.set(file, [notAFolder("lstat", file)]);

      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
      expect(discovery.directories.get(listed)).toEqual([]);
      expect(discovery.lstats.get(file)).toEqual([]);
    });

    it("looks again at a path that refused it with EPERM, as Windows refuses one being removed: gone then is absent, refused again is a gap", async () => {
      const root = await workspace();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      // A file being removed: refused while the delete is pending, gone by the look.
      const removed = join(root, "src", "removed.py");
      await writeFile(removed, "r = 1\n");
      const pending = async (): Promise<void> => {
        throw Object.assign(new Error(`EPERM: operation not permitted, lstat '${removed}'`), { code: "EPERM", syscall: "lstat", path: removed });
      };
      discovery.lstats.set(removed, [pending]);
      discovery.accesses.set(removed, [gone("access", removed)]);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(discovery.lstats.get(removed)).toEqual([]);
      expect(discovery.accesses.get(removed)).toEqual([]);
      // A folder the user is denied refuses every look.
      const denied = join(root, "src", "denied");
      await mkdir(denied);
      const refusal = denyFolder(denied, "EPERM");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/denied: ${refusal}`));
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src/denied", refusal, "EPERM")]]]);
    });

    it("says nothing of the folders and files a running process makes and removes while 30 checkpoints walk", async () => {
      const root = await workspace();
      const churn = join(root, "src", "churn");
      await mkdir(churn);
      // As the router's walk view does: each folder's owner is looked up from its real path.
      const owner = (path: string): boolean => { physicalPath(resolve(root, path)); return false; };
      const view = { acceptsPath: (path: string) => !owner(dirname(path)), ignoresPath: (path: string) => owner(path) };
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, {
        ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), walkView: () => view,
      }, { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const loop = startChurn(churn);
      const said: string[] = [];
      let rounds = 0;
      try {
        for (let turn = 0; turn < 30; turn += 1) {
          said.push(...(await bridge.checkpoint("turn")).failures.map(failure => failure.message));
          // The next walk meets folders and files the process made and removed since this one.
          await loop.after(1);
        }
      } finally {
        rounds = await loop.stop();
      }
      expect(rounds).toBeGreaterThan(30);
      expect(said.filter(message => message.includes("churn"))).toEqual([]);
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
    }, 60_000);

    // EPERM is how Windows refuses a folder the user is denied, EACCES how Linux and macOS do: the same places are kept.
    it.each(["EACCES", "EPERM"])(`tells at most ${MAX_TOLD_AT_ONCE} places a checkpoint and the first ${MAX_TOLD_GAPS} in path order in all, then once that the rest are not recorded, while the checkpoint says them all: %s`, async code => {
      const root = await workspace();
      const folders = Array.from({ length: MAX_TOLD_GAPS + 5 }, (_, index) => join(root, "src", `f${String(index).padStart(4, "0")}`));
      // Listed in name order, as Windows lists them: the walk examines the last listed first.
      discovery.inNameOrder = true;
      for (const folder of folders) {
        await mkdir(folder);
        denyFolder(folder, code);
      }
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      // The first walk whole, however long this machine takes: each checkpoint then says what it met.
      await bridge.settleWalk();

      const [failure] = (await bridge.checkpoint("turn")).failures;
      expect(failure?.message.split("; ")).toHaveLength(MAX_TOLD_GAPS + 5);
      for (let turn = 0; turn <= MAX_TOLD_GAPS / MAX_TOLD_AT_ONCE; turn += 1) await bridge.checkpoint("turn");
      // One call a checkpoint, its places written together, at most MAX_TOLD_AT_ONCE of them, the next ones at the next.
      const calls = onDiscoveryGaps.mock.calls.map(([gaps]) => gaps as Array<{ path?: string; reason: string }>);
      expect(calls.map(gaps => gaps.length)).toEqual([...Array.from({ length: MAX_TOLD_GAPS / MAX_TOLD_AT_ONCE }, () => MAX_TOLD_AT_ONCE), 1]);
      const told = calls.flat();
      expect(told).toHaveLength(MAX_TOLD_GAPS + 1);
      expect(told.slice(0, MAX_TOLD_GAPS).map(gap => gap.path)).toEqual(folders.slice(0, MAX_TOLD_GAPS).map(folder => `src/${basename(folder)}`));
      expect(told.at(-1)).toEqual({
        boundary: "turn", reason: `The walks could not check more than ${MAX_TOLD_GAPS} places; the rest are not recorded`,
        key: JSON.stringify(["", `The walks could not check more than ${MAX_TOLD_GAPS} places; the rest are not recorded`]), more: true,
      });
    }, 60_000);

    it("leaves a boundary that answered before its walk finished to the pending callback alone", async () => {
      const root = await workspace();
      const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const pending: string[] = [];
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(auditGeneratedEdits), {
        discoveryWaitMs: 50, onDiscoveryPending: boundary => { pending.push(boundary); }, onDiscoveryGaps,
      });
      const baseline = holdDiscovery("directories", root);
      await bridge.openWorkspace("session-1");
      await baseline.entered;

      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({
        failures: [expect.objectContaining({ message: "Initial source discovery is still pending" })],
      }));
      baseline.release();
      await bridge.checkpoint("turn");
      const reconciling = holdDiscovery("directories", root);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({
        failures: [expect.objectContaining({ message: "Source reconciliation is still pending" })],
      }));
      reconciling.release();
      // The walk between the two may outlast its wait on a slow machine too: every boundary pending is a turn's.
      expect(pending.length).toBeGreaterThanOrEqual(2);
      expect(new Set(pending)).toEqual(new Set(["turn"]));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
    });

    it("settles a walk that outlasted its checkpoint's wait only once it ends, and the next checkpoint says what it met", async () => {
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      const pending: string[] = [];
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), {
        discoveryWaitMs: 50, onDiscoveryPending: boundary => { pending.push(boundary); }, onDiscoveryGaps,
      });
      await bridge.openWorkspace("session-1");
      await bridge.settleWalk();
      const denial = denyFolder(locked);
      // The walk stops at src's listing until the test lets it go, past the checkpoint's wait.
      const held = holdDiscovery("directories", join(root, "src"));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({
        failures: [expect.objectContaining({ message: "Source reconciliation is still pending" })],
      }));
      expect(pending).toEqual(["turn"]);
      await held.entered;
      let settled = false;
      const settling = bridge.settleWalk().then(() => { settled = true; });
      await new Promise(resolve => setImmediate(resolve));
      expect(settled).toBe(false);
      held.release();
      await settling;
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src/locked", denial, "EACCES")]]]);
    });

    it("sets no timer for a boundary's wait without end, so it waits for its walk and Node warns of no timer cut short", async () => {
      const root = await workspace();
      const emitWarning = vi.spyOn(process, "emitWarning");
      try {
        const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
        await bridge.openWorkspace("session-1");
        await bridge.heldTextsRead();
        await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
        // Node fires a timer past 2^31 - 1 ms after 1 ms, and says so.
        expect(emitWarning.mock.calls.filter(([warning]) => String(warning).includes("32-bit signed integer"))).toEqual([]);
      } finally {
        emitWarning.mockRestore();
      }
    });

    it("answers a turn checkpoint with its gap when recording the gap fails", async () => {
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      const denial = denyFolder(locked);
      const onDiscoveryGaps = vi.fn((_gaps: unknown) => { throw new Error("database is locked"); });
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      try {
        await bridge.openWorkspace("session-1");

        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
        expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src/locked", denial, "EACCES")]]]);
        // A record that failed is tried again at the next checkpoint.
        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
        expect(onDiscoveryGaps).toHaveBeenCalledTimes(2);
        expect(stderr).toHaveBeenCalledWith(expect.stringContaining("recording failed: database is locked"));
      } finally {
        stderr.mockRestore();
      }
    });

    it("tells an unlisted file too large to read at the next checkpoint when the record could not take it, though the text says it once", async () => {
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      const denial = denyFolder(locked);
      await writeFile(join(root, "big.raw"), "x\n".repeat(500_001));
      let refuse = true;
      const told: unknown[] = [];
      const onDiscoveryGaps = vi.fn((gaps: readonly unknown[]) => {
        if (refuse) throw new Error("database is locked");
        told.push(...gaps);
      });
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      try {
        await bridge.openWorkspace("session-1");
        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`big.raw: ${OVERSIZE}; src/locked: ${denial}`));
        refuse = false;
        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
        expect(told).toEqual([toldGap("big.raw", OVERSIZE, OVERSIZE), toldGap("src/locked", denial, "EACCES")]);
        await bridge.checkpoint("turn");
        expect(onDiscoveryGaps).toHaveBeenCalledTimes(2);
      } finally {
        stderr.mockRestore();
      }
    });

    it(`tells at the next checkpoint the places past the first ${MAX_TOLD_AT_ONCE}, an unlisted file too large to read among them`, async () => {
      const root = await workspace();
      const folders = Array.from({ length: MAX_TOLD_AT_ONCE + 3 }, (_, index) => join(root, "src", `a${String(index).padStart(3, "0")}`));
      for (const folder of folders) {
        await mkdir(folder);
        denyFolder(folder);
      }
      // After every folder in path order.
      await writeFile(join(root, "zz.raw"), "x\n".repeat(500_001));
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");

      for (let turn = 0; turn < 3; turn += 1) await bridge.checkpoint("turn");
      const told = onDiscoveryGaps.mock.calls.map(([gaps]) => (gaps as Array<{ path?: string }>).map(gap => gap.path));
      expect(told.map(paths => paths.length)).toEqual([MAX_TOLD_AT_ONCE, 4]);
      expect(told[1]).toEqual([...folders.slice(MAX_TOLD_AT_ONCE).map(folder => `src/${basename(folder)}`), "zz.raw"]);
    });

    it("tells nothing the session's record held as the workspace opened, on whatever bridge, nor past the record's bound", async () => {
      const root = await workspace();
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      const denial = denyFolder(locked);
      const untold = `The walks could not check more than ${MAX_TOLD_GAPS} places; the rest are not recorded`;
      const records = new Map<string, Array<{ path?: string; reason: string }>>([
        // The same place, though the walk was told it in other words (another call), as after a restart.
        ["session-1", [{ path: "src/locked", reason: `EACCES: permission denied, open '${locked}'` }]],
        ["session-2", []],
        ["session-3", [...Array.from({ length: MAX_TOLD_GAPS }, (_, index) => ({ path: `src/x${index}`, reason: "EACCES: permission denied" })), { reason: untold }]],
      ]);
      const onDiscoveryGaps = vi.fn();
      const recordedDiscoveryGaps = vi.fn((sessionId: string, limit: number) => records.get(sessionId)?.slice(0, limit) ?? []);
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), {
        onDiscoveryGaps, recordedDiscoveryGaps,
      });

      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/locked: ${denial}`));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
      expect(recordedDiscoveryGaps).toHaveBeenCalledWith("session-1", MAX_TOLD_GAPS + 1);
      // Another session on the same bridge goes on from its own record.
      await bridge.openWorkspace("session-2");
      await bridge.checkpoint("turn");
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src/locked", denial, "EACCES")]]]);
      // A record that holds all it will takes no more.
      await bridge.openWorkspace("session-3");
      await bridge.checkpoint("turn");
      expect(onDiscoveryGaps).toHaveBeenCalledTimes(1);
    });

    it("fails nothing when a child folder, or the .git in one, is removed as the walk asks for its real path", async () => {
      const root = await workspace();
      const sub = join(root, "src", "sub");
      await mkdir(sub);
      await writeFile(join(root, "src", "a.py"), "a = 1\n");
      await writeFile(join(sub, ".git"), "gitdir: elsewhere\n");
      await writeFile(join(sub, "b.py"), "b = 1\n");
      await awaitClockAfter(join(root, "src", "a.py"), join(sub, "b.py"));
      // `.git` before `b.py`, as Windows lists them: a folder that failed at its `.git` would not have walked `b.py` yet.
      discovery.inNameOrder = true;
      // As the router's walk view and owner lookup throw for a path removed as they ask.
      const removed: Array<{ path: string; error: Error }> = [];
      const askedOf = (path: string): void => {
        const at = removed.findIndex(entry => entry.path === path);
        if (at >= 0) throw removed.splice(at, 1)[0]!.error;
      };
      const removedAs = (path: string, code: string, syscall: string): { path: string; error: Error } => {
        const absolute = resolve(root, path);
        return { path, error: Object.assign(new Error(`${code}: gone, ${syscall} '${absolute}'`), { code, syscall, path: absolute }) };
      };
      const view = { acceptsPath: () => true, ignoresPath: (path: string) => { askedOf(path); return false; } };
      const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const onDiscoveryGaps = vi.fn();
      // What the bridge holds of each file after each walk.
      const observations: SourceObservationCache = new Map();
      const bridge = gapBridge(root, {
        ...auditor(auditGeneratedEdits), walkView: () => view, sourceRoot: (path: string) => { askedOf(path); return root; },
      }, { onDiscoveryGaps, observations });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const observed = (): string[] => [...observations.get(root)?.keys() ?? []].filter(path => path.endsWith(".py")).sort();
      expect(observed()).toEqual(["src/a.py", "src/sub/b.py"]);

      for (const gone of [removedAs("src/sub", "ENOENT", "realpath"), removedAs("src/sub/.git", "ENOENT", "lstat")]) {
        removed.push(gone);
        await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
        expect(removed).toEqual([]);
        // No file of the folder that listed it read as deleted.
        expect(observed()).toEqual(["src/a.py", "src/sub/b.py"]);
      }
      // A shell edit of each is found as a change of the file the walks held, not as a new file.
      await bridge.begin("shell-1", effectOf("shell", { command: "python3 edit.py" }), { command: "python3 edit.py" });
      await writeFile(join(root, "src", "a.py"), "a = 2\n");
      await writeFile(join(sub, "b.py"), "b = 2\n");
      await bridge.finish("shell-1");
      expect(auditGeneratedEdits.mock.calls.at(-1)?.[1].edits.map(edit => [edit.path, edit.previousReadError, edit.generatedText])).toEqual([
        ["src/a.py", "Source changed outside a tool with a captured preimage", "a = 2\n"],
        ["src/sub/b.py", "Source changed outside a tool with a captured preimage", "b = 2\n"],
      ]);
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
    });

    it("records the folder that listed a child folder still there whose owner lookup fails with EBADF", async () => {
      const root = await workspace();
      const sub = join(root, "src", "sub");
      await mkdir(sub);
      await writeFile(join(sub, "b.py"), "b = 1\n");
      // The lookup answers for a folder gone as it resolves it (`physicalPath`): one still there that fails is no removal.
      const failure = Object.assign(new Error(`EBADF: bad file descriptor, realpath '${sub}'`), { code: "EBADF", syscall: "realpath", path: sub });
      let failing = false;
      const view = { acceptsPath: () => true, ignoresPath: (path: string) => { if (failing && path === "src/sub") throw failure; return false; } };
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, {
        ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), walkView: () => view,
      }, { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      failing = true;
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src: ${failure.message}`));
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src", failure.message, "EBADF")]]]);
    });

    /** An error as Windows gives it for a path it refuses. */
    const refusal = (syscall: string, path: string): Error =>
      Object.assign(new Error(`EPERM: operation not permitted, ${syscall} '${path}'`), { code: "EPERM", syscall, path });
    /**
     * What the walks asked of the filesystem and of `looks`, the walk view, at one checkpoint: its walk whole, even one
     * that outlasts the checkpoint's wait on a slow machine.
     */
    async function checkpointWork(bridge: CodeRuleBridge, looks: () => number): Promise<number> {
      const total = (): number => discovery.calls.lstat + discovery.calls.opendir + discovery.calls.read + discovery.calls.access + looks();
      const before = total();
      await bridge.checkpoint("turn");
      await bridge.settleWalk();
      return total() - before;
    }
    async function writeFiles(folder: string, count: number): Promise<void> {
      for (let start = 0; start < count; start += 500)
        await Promise.all(Array.from({ length: Math.min(500, count - start) }, async (_, offset) =>
          await writeFile(join(folder, `f${String(start + offset).padStart(5, "0")}.py`), "x = 1\n")));
    }
    /**
     * A walk view that looks each path up by its real path, as the router's does (`physicalPath`), and refuses with EPERM
     * the look of each path `deny` names: a folder, or with `files` the files in it. The router's look keeps such a refusal
     * on Windows for a link the user is denied; it passes over any other path whose real path is refused, which the walk
     * then meets in its own listing or open, so a real denial would not reach this path. Counts its looks.
     */
    function refusingView(root: string) {
      const refused: Array<(absolute: string) => boolean> = [];
      let looks = 0;
      const view = {
        acceptsPath: () => true,
        ignoresPath: (path: string) => {
          looks += 1;
          const absolute = resolve(root, path);
          if (refused.some(refuses => refuses(absolute))) throw refusal("realpath", absolute);
          physicalPath(absolute);
          return false;
        },
      };
      return {
        view,
        looks: () => looks,
        deny(folder: string, files = false): void {
          refused.push(files ? absolute => dirname(absolute) === folder : absolute => absolute === folder);
        },
      };
    }

    it("lists no folder again and walks no entry twice when a child folder refuses its folder's listing with EPERM, and looks again at its attributes alone", async () => {
      const root = await workspace();
      const child = join(root, "src", "child");
      await mkdir(child);
      const refusing = new Set<string>();
      const view = {
        acceptsPath: () => true,
        ignoresPath: (path: string) => {
          if (refusing.has(path)) throw refusal("realpath", resolve(root, path));
          return false;
        },
      };
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), walkView: () => view }, { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const listings = async (): Promise<number> => {
        const before = discovery.calls.opendir;
        await bridge.checkpoint("turn");
        return discovery.calls.opendir - before;
      };
      const clean = await listings();

      // Being removed: a look at its attributes finds it gone, and the folder that listed it is no gap.
      refusing.add("src/child");
      discovery.accesses.set(child, [gone("access", child)]);
      // The session folder and src are listed once each, the child never.
      expect(await listings()).toBe(clean - 1);
      expect(discovery.accesses.get(child)).toEqual([]);
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
      // Denied: still there, so the folder whose listing it refused is the gap, as before.
      const message = `src: EPERM: operation not permitted, realpath '${child}'`;
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(message));
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap("src", message.slice("src: ".length), "EPERM")]]]);
      // Once the record holds it, it is not looked at again.
      const looked = vi.fn(async () => undefined);
      discovery.accesses.set(child, [looked]);
      expect(await listings()).toBe(clean - 1);
      expect(looked).not.toHaveBeenCalled();
    });

    it("looks again at a folder of the session folder whose real path refuses its listing with EPERM: gone, the session folder is no gap", async () => {
      const root = await workspace();
      const top = join(root, "top");
      await mkdir(top);
      const refusing = new Set<string>();
      const view = {
        acceptsPath: () => true,
        ignoresPath: (path: string) => {
          if (refusing.has(path)) throw refusal("realpath", resolve(root, path));
          return false;
        },
      };
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), walkView: () => view }, { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");

      refusing.add("top");
      discovery.accesses.set(top, [gone("access", top)]);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
      // Denied, the session folder whose listing it refused is the gap, as before.
      const reason = `EPERM: operation not permitted, realpath '${top}'`;
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`.: ${reason}`));
      expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap(".", reason, "EPERM")]]]);
      // Once the record holds it, it is not looked at again.
      const looked = vi.fn(async () => undefined);
      discovery.accesses.set(top, [looked]);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`.: ${reason}`));
      expect(looked).not.toHaveBeenCalled();
    });

    it("walks 10,000 files with a folder that refuses its listing with EPERM after them at what they cost without it, the first walk but one look more", { timeout: 240_000 }, async () => {
      const root = await workspace();
      await writeFiles(join(root, "src"), 10_000);
      const locked = join(root, "src", "locked");
      await mkdir(locked);
      // The folder comes after every file, as Windows lists them.
      discovery.inNameOrder = true;
      const refusing = refusingView(root);
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), walkView: () => refusing.view }, { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await bridge.checkpoint("turn");
      const clean = await checkpointWork(bridge, refusing.looks);
      refusing.deny(locked);
      const extra: number[] = [];
      for (let turn = 0; turn < 4; turn += 1) extra.push(await checkpointWork(bridge, refusing.looks) - clean);
      expect(extra[0]).toBeLessThanOrEqual(1);
      expect(extra.slice(1).filter(more => more > 0)).toEqual([]);
      expect(onDiscoveryGaps.mock.calls.map(([gaps]) => (gaps as Array<{ path?: string }>).map(gap => gap.path))).toEqual([["src"]]);
    });

    // A walk looks again at no more refusals than a checkpoint records, each by its attributes and its lstat.
    it(`walks 10,000 files that refuse it with EPERM at what they cost readable, but ${2 * MAX_TOLD_AT_ONCE} looks more a walk at the most, and none once the record holds all it will`, { timeout: 240_000 }, async () => {
      const root = await workspace();
      const denied = join(root, "src", "denied");
      await mkdir(denied);
      await writeFiles(denied, 10_000);
      const refusing = refusingView(root);
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), walkView: () => refusing.view }, { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await bridge.checkpoint("turn");
      const clean = await checkpointWork(bridge, refusing.looks);
      refusing.deny(denied, true);
      const extra: number[] = [];
      const turns = MAX_TOLD_GAPS / MAX_TOLD_AT_ONCE + 2;
      for (let turn = 0; turn < turns; turn += 1) extra.push(await checkpointWork(bridge, refusing.looks) - clean);
      expect(extra.filter(more => more > 2 * MAX_TOLD_AT_ONCE)).toEqual([]);
      expect(extra.at(-1)).toBeLessThanOrEqual(0);
      expect(onDiscoveryGaps.mock.calls.flatMap(([gaps]) => gaps as unknown[])).toHaveLength(MAX_TOLD_GAPS + 1);
    });

    it("counts a walk's lstats of the entries beside a checkout's .git while a reader of Git's files reads that checkout", async () => {
      const root = await workspace();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const lstats = async (): Promise<number> => {
        const before = discovery.calls.lstat;
        await bridge.checkpoint("turn");
        await bridge.settleWalk();
        return discovery.calls.lstat - before;
      };
      const alone = await lstats();
      const read = Promise.withResolvers<void>();
      const reading = gitFileReads.during(root, async () => await read.promise);
      const beside = await lstats();
      read.resolve();
      await reading;
      expect(beside).toBe(alone);
    });

    /** The path of each place told, in the order told. */
    const toldPaths = (onDiscoveryGaps: ReturnType<typeof vi.fn>): Array<string | undefined> =>
      onDiscoveryGaps.mock.calls.flatMap(([gaps]) => (gaps as Array<{ path?: string }>).map(gap => gap.path));
    /** A look at the attributes of `path` as Windows answers one whose delete is pending. */
    const deletePending = (path: string) => async (): Promise<void> => { throw refusal("access", path); };
    /** Makes the walk's reads of `file` fail with EPERM, as Windows refuses a file the user is denied or one whose delete is pending. */
    function refuseReads(file: string): void {
      discovery.reads.set(file, Array.from({ length: 50 }, () => async (): Promise<void> => { throw refusal("open", file); }));
    }

    it("says nothing of a file whose delete is pending, whose attributes Windows refuses, and keeps what it held of it until it is gone; a file the user is denied is one place", async () => {
      const root = await workspace();
      const going = join(root, "src", "going.py");
      const denied = join(root, "src", "denied.py");
      await writeFile(going, "g = 1\n");
      await writeFile(denied, "d = 1\n");
      const observations: SourceObservationCache = new Map();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps, observations });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const observed = (): string[] => [...observations.get(root)?.keys() ?? []].filter(path => path.endsWith(".py")).sort();
      expect(observed()).toEqual(["src/denied.py", "src/going.py"]);

      // A new stamp, so the walk reads each again; each read is refused, and only the denied file's attributes are given.
      await writeFile(going, "g = 22\n");
      await writeFile(denied, "d = 22\n");
      refuseReads(going);
      refuseReads(denied);
      discovery.accesses.set(going, [deletePending(going), deletePending(going)]);
      const said = failedWith(`src/denied.py: EPERM: operation not permitted, open '${denied}'`);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(said);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(said);
      expect(toldPaths(onDiscoveryGaps)).toEqual(["src/denied.py"]);
      // Not read as deleted while it is going: a later walk finds it gone.
      expect(observed()).toEqual(["src/denied.py", "src/going.py"]);
      discovery.reads.delete(going);
      await removeFolder(going);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(said);
      expect(observed()).toEqual(["src/denied.py"]);
      expect(toldPaths(onDiscoveryGaps)).toEqual(["src/denied.py"]);
    });

    it.runIf(process.platform === "win32")("says nothing of a file whose delete is pending while another handle holds it, nor once it is gone, and one place for a file the user is denied, on Windows for real", { timeout: 120_000 }, async () => {
      const root = await workspace();
      const going = join(root, "src", "going.py");
      const posix = join(root, "src", "posix.py");
      const locked = join(root, "src", "locked");
      const denied = join(locked, "denied.py");
      await writeFile(going, "g = 1\n");
      await writeFile(posix, "p = 1\n");
      await mkdir(locked);
      await writeFile(denied, "d = 1\n");
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");

      // A new stamp, so the walk reads each again, then a delete while its handle stays open: one not POSIX, one POSIX.
      await writeFile(going, "g = 22\n");
      await writeFile(posix, "p = 22\n");
      const held = [await holdDeletePending(going), await holdDeletePending(posix, { posix: true })];
      try {
        expect(readdirSync(join(root, "src"))).toEqual(expect.arrayContaining(["going.py", "posix.py"]));
        for (let turn = 0; turn < 3; turn += 1) await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      } finally {
        for (const handle of held) await handle.release();
      }
      expect([existsSync(going), existsSync(posix)]).toEqual([false, false]);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();

      await writeFile(denied, "d = 22\n");
      try {
        // A token holding the backup privilege, as an administrator's on a CI runner, reads through the deny rule: there the
        // denied file is left to the cases above and below that make Windows' refusal themselves.
        if (!await denyAccess(locked, { files: true, probe: denied })) {
          console.info("The denied file's part did not run: this process reads a file its user is denied, a Windows token holding the backup privilege");
          return;
        }
        for (let turn = 0; turn < 3; turn += 1) await bridge.checkpoint("turn");
        expect(toldPaths(onDiscoveryGaps)).toEqual(["src/locked/denied.py"]);
      } finally {
        await restoreAccess(locked);
      }
    });

    it("looks again at the path a walk that fails whole on EPERM names: gone or its delete pending, nothing is recorded; there, one place", async () => {
      for (const [look, told] of [["gone", 0], ["going", 0], ["there", 1]] as const) {
        const root = await workspace();
        const file = join(root, "src", "a.py");
        await writeFile(file, "a = 1\n");
        // As the router's owner lookup refuses, on Windows, a file the walk saw first whose real path is refused and that
        // lstat cannot tell from a link: one denied, or one whose delete is pending.
        const sourceRoot = (path: string): string => {
          if (path === "src/a.py") throw refusal("realpath", file);
          return root;
        };
        if (look !== "there") discovery.accesses.set(file, Array.from({ length: 5 }, () => (look === "gone" ? gone("access", file) : deletePending(file))));
        const onDiscoveryGaps = vi.fn();
        const bridge = gapBridge(root, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), sourceRoot }, { onDiscoveryGaps });
        await bridge.openWorkspace(`session-${look}`);
        const reason = `EPERM: operation not permitted, realpath '${file}'`;
        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(reason));
        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(reason));
        expect(onDiscoveryGaps.mock.calls.flatMap(([gaps]) => gaps as unknown[])).toEqual(told === 0 ? [] : [{ boundary: "turn", reason, key: JSON.stringify(["", "EPERM"]) }]);
        discovery.accesses.delete(file);
      }
    });

    it("keeps the session folder a gap, with the files it held, when its own listing refuses it with EPERM, whatever a look at it would find", async () => {
      for (const look of ["going", "gone"] as const) {
        const root = await workspace();
        await writeFile(join(root, "src", "a.py"), "a = 1\n");
        const observations: SourceObservationCache = new Map();
        const onDiscoveryGaps = vi.fn();
        const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps, observations });
        await bridge.openWorkspace(`session-${look}`);
        await bridge.checkpoint("turn");
        const denial = denyFolder(root, "EPERM");
        discovery.accesses.set(root, Array.from({ length: 5 }, () => (look === "gone" ? gone("access", root) : deletePending(root))));
        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`.: ${denial}`));
        expect(onDiscoveryGaps.mock.calls).toEqual([[[toldGap(".", denial, "EPERM")]]]);
        expect([...observations.get(root)?.keys() ?? []].filter(path => path.endsWith(".py"))).toEqual(["src/a.py"]);
        discovery.directories.delete(root);
        discovery.accesses.delete(root);
      }
    });

    it(`tells none of the refusals past the first ${MAX_TOLD_AT_ONCE} in path order, which it had no room to look at, though the record has room: removed by the next walk, they are never told`, async () => {
      const root = await workspace();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await bridge.settleWalk();
      // Made after the session's first walks, so one walk meets them before some go. Being removed: the first ten in path
      // order, whose delete is pending at every look until they are gone, which leaves the record room, and the five past
      // the hundredth, which the walk has no room to look at.
      const folders = Array.from({ length: MAX_TOLD_AT_ONCE + 5 }, (_, index) => join(root, "src", `a${String(index).padStart(3, "0")}`));
      for (const folder of folders) {
        await mkdir(folder);
        denyFolder(folder, "EPERM");
      }
      for (const folder of folders.slice(0, 10)) discovery.accesses.set(folder, Array.from({ length: 50 }, () => deletePending(folder)));

      await bridge.checkpoint("turn");
      for (const folder of [...folders.slice(0, 10), ...folders.slice(MAX_TOLD_AT_ONCE)]) {
        discovery.directories.delete(folder);
        await removeFolder(folder);
      }
      await bridge.checkpoint("turn");
      expect(toldPaths(onDiscoveryGaps)).toEqual(folders.slice(10, MAX_TOLD_AT_ONCE).map(folder => `src/${basename(folder)}`));
    });

    it(`records a denied file that ${MAX_TOLD_AT_ONCE + 1} files whose deletes stay pending sort before: a walk looks first at the refusals no earlier walk withdrew`, async () => {
      const root = await workspace();
      const going = Array.from({ length: MAX_TOLD_AT_ONCE + 1 }, (_, index) => join(root, "src", `a${String(index).padStart(3, "0")}.py`));
      const denied = join(root, "src", "z.py");
      for (const file of [...going, denied]) {
        await writeFile(file, "x = 1\n");
        refuseReads(file);
      }
      for (const file of going) discovery.accesses.set(file, Array.from({ length: 50 }, () => deletePending(file)));
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");

      await bridge.checkpoint("turn");
      await bridge.checkpoint("turn");
      expect(toldPaths(onDiscoveryGaps)).toEqual(["src/z.py"]);
    });

    it(`records at once a file an earlier walk found being deleted, denied now ahead of ${MAX_TOLD_AT_ONCE} files being deleted, when a walk between met no refusal`, async () => {
      const root = await workspace();
      const earlier = join(root, "src", "a.py");
      await writeFile(earlier, "x = 1\n");
      refuseReads(earlier);
      discovery.accesses.set(earlier, Array.from({ length: 50 }, () => deletePending(earlier)));
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      // Read again, by its new size: no refusal this walk.
      discovery.reads.delete(earlier);
      discovery.accesses.delete(earlier);
      await writeFile(earlier, "x = 22\n");
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      // Denied now, and 100 files whose deletes stay pending sort after it.
      await writeFile(earlier, "x = 333\n");
      refuseReads(earlier);
      const going = Array.from({ length: MAX_TOLD_AT_ONCE }, (_, index) => join(root, "src", `b${String(index).padStart(3, "0")}.py`));
      for (const file of going) {
        await writeFile(file, "x = 1\n");
        refuseReads(file);
        discovery.accesses.set(file, Array.from({ length: 50 }, () => deletePending(file)));
      }
      await bridge.checkpoint("turn");
      expect(toldPaths(onDiscoveryGaps)).toEqual(["src/a.py"]);
    });

    it("orders a session's looks by its own walks alone: a file an earlier session on the bridge found being deleted, denied now, is recorded at the first turn end", async () => {
      const root = await workspace();
      const earlier = join(root, "src", "a.py");
      await writeFile(earlier, "x = 1\n");
      refuseReads(earlier);
      discovery.accesses.set(earlier, Array.from({ length: 50 }, () => deletePending(earlier)));
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await bridge.settleWalk();
      expect(toldPaths(onDiscoveryGaps)).toEqual([]);
      // Denied now, and 300 files whose deletes stay pending sort after it: the next session's walks look at it first.
      discovery.accesses.delete(earlier);
      const going = Array.from({ length: 3 * MAX_TOLD_AT_ONCE }, (_, index) => join(root, "src", `b${String(index).padStart(3, "0")}.py`));
      for (const file of going) {
        await writeFile(file, "x = 1\n");
        refuseReads(file);
        discovery.accesses.set(file, Array.from({ length: 50 }, () => deletePending(file)));
      }
      await bridge.openWorkspace("session-2");
      await bridge.checkpoint("turn");
      expect(toldPaths(onDiscoveryGaps)).toEqual(["src/a.py"]);
    });

    // The walk of the other worktrees is shared by every session watching them; what it had no room to look at again
    // reaches each session marked so, and is said, not recorded, until a later walk looks at it, as in the session folder.
    it(`tells the refusals past the first ${MAX_TOLD_AT_ONCE} in path order in another worktree once a later walk looked at them, none whose delete is pending`, async () => {
      const root = await twoBranches();
      const { worktree, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
      const folders = Array.from({ length: MAX_TOLD_AT_ONCE + 5 }, (_, index) => join(worktree, "src", `a${String(index).padStart(3, "0")}`));
      for (const folder of folders) {
        await mkdir(folder);
        denyFolder(folder, "EPERM");
      }
      // Being removed: the first ten in path order and the last three, whose delete is pending at every look, so never told.
      // The first walk has no room to look at the five past the hundredth; the next one spares the ninety the session's
      // record holds and looks at them: two denied, told, and three being removed.
      for (const folder of [...folders.slice(0, 10), ...folders.slice(-3)]) discovery.accesses.set(folder, Array.from({ length: 50 }, () => deletePending(folder)));
      const onDiscoveryGaps = vi.fn();
      const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const bridge = gapBridge(root, { ...auditor(audit), ...extra }, { worktreeWalkGapMs: 0, onDiscoveryGaps, checkouts });
      await bridge.openWorkspace("session-1");
      for (let turn = 0; turn < 2; turn += 1) {
        await bridge.checkpoint("turn");
        await bridge.settleWorktreeWalk();
      }
      await bridge.checkpoint("turn");
      const named = relative(root, worktree).split(sep).join("/");
      expect(toldPaths(onDiscoveryGaps)).toEqual(folders.slice(10, -3).map(folder => `${named}/src/${basename(folder)}`));
    });

    it("looks again, for a session that opens later, at a refusal in another worktree that an earlier session recorded: one being removed is not told to it", async () => {
      const root = await twoBranches();
      const { worktree, extra } = await withWorktree(root, join(await workspace(), "w"));
      const folder = join(worktree, "src", "locked");
      await mkdir(folder);
      denyFolder(folder, "EPERM");
      const walks = new WorktreeWalks({ gapMs: 0 });
      /** A session's told places after two turn ends, each followed by the read of the worktree its walk asks for. */
      const told = async (sessionId: string): Promise<Array<string | undefined>> => {
        const onDiscoveryGaps = vi.fn();
        const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
        const bridge = gapBridge(root, { ...auditor(audit), ...extra }, { worktreeWalks: walks, onDiscoveryGaps, checkouts: workingIn(worktree) });
        await bridge.openWorkspace(sessionId);
        for (let turn = 0; turn < 2; turn += 1) {
          await bridge.checkpoint("turn");
          await bridge.settleWorktreeWalk();
        }
        return toldPaths(onDiscoveryGaps);
      };
      expect(await told("session-1")).toEqual([`${relative(root, worktree).split(sep).join("/")}/src/locked`]);
      // Then deleted while another program holds it open: its delete is pending at every look. The first session's record
      // holds it; the second's does not, so the read it takes part in looks again.
      discovery.accesses.set(folder, Array.from({ length: 50 }, () => deletePending(folder)));
      expect(await told("session-2")).toEqual([]);
    });

    it(`records a denied folder in another worktree that ${MAX_TOLD_AT_ONCE + 1} folders being deleted sort before, when the next read goes through another session`, async () => {
      const root = await twoBranches();
      const { worktree, extra } = await withWorktree(root, join(await workspace(), "w"));
      const walks = new WorktreeWalks({ gapMs: 0 });
      /** A turn end, and the read of the worktree its walk asks for. */
      const turn = async (bridge: CodeRuleBridge): Promise<void> => {
        await bridge.checkpoint("turn");
        await bridge.settleWorktreeWalk();
      };
      const watching = async (sessionId: string) => {
        const onDiscoveryGaps = vi.fn();
        const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
        const bridge = gapBridge(root, { ...auditor(audit), ...extra }, { worktreeWalks: walks, onDiscoveryGaps, checkouts: workingIn(worktree) });
        await bridge.openWorkspace(sessionId);
        await turn(bridge);
        return { bridge, onDiscoveryGaps };
      };
      const first = await watching("session-1");
      const second = await watching("session-2");
      // Made once both sessions watch, so the first, which watched first, reads them; the first 101 in path order are
      // being deleted at every look.
      const going = Array.from({ length: MAX_TOLD_AT_ONCE + 1 }, (_, index) => join(worktree, "src", `a${String(index).padStart(3, "0")}`));
      const denied = join(worktree, "src", "z");
      for (const folder of [...going, denied]) {
        await mkdir(folder);
        denyFolder(folder, "EPERM");
      }
      for (const folder of going) discovery.accesses.set(folder, Array.from({ length: 50 }, () => deletePending(folder)));
      await turn(first.bridge);
      // The next read goes through the second session, the first having closed.
      await first.bridge.close();
      await turn(second.bridge);
      await second.bridge.checkpoint("turn");
      expect(toldPaths(second.onDiscoveryGaps)).toEqual([`${relative(root, worktree).split(sep).join("/")}/src/z`]);
    });

    // `git worktree remove` takes a worktree's folder, so a walk that began with the worktree in place can find its folder
    // gone, or on Windows its delete pending, when it reads it, and no checkout that runs rules stands there any more
    // (`roots`). The folder went with the worktree: no place anyone can act on.
    it.each([
      ["gone", (worktree: string, root: string) => async (): Promise<void> => { git(root, "worktree", "remove", worktree); }],
      ["its delete pending, as Windows refuses it", (worktree: string) => async (): Promise<void> => { throw refusal("lstat", worktree); }],
    ])("records no place of a worktree whose folder its walk finds %s, removed since the walk began", async (_name, removal) => {
      const root = await twoBranches();
      const { worktree, roots, extra, checkouts } = await withWorktree(root, join(await workspace(), "w"));
      const onDiscoveryGaps = vi.fn();
      const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const bridge = gapBridge(root, { ...auditor(audit), ...extra }, { worktreeWalkGapMs: 0, onDiscoveryGaps, checkouts });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
      const removed = removal(worktree, root);
      discovery.lstats.set(worktree, [async () => {
        roots.length = 0;
        await removed();
      }]);
      for (let turn = 0; turn < 2; turn += 1) {
        await bridge.checkpoint("turn");
        await bridge.settleWorktreeWalk();
      }
      expect(discovery.lstats.get(worktree)).toEqual([]);
      expect(toldPaths(onDiscoveryGaps)).toEqual([]);
    });

    it("reads the files it held in a folder as deleted when the folder refused it with EPERM and was gone by the look, as when its lstat finds it gone", async () => {
      const root = await workspace();
      const sub = join(root, "src", "sub");
      await mkdir(sub);
      await writeFile(join(root, "src", "a.py"), "a = 1\n");
      await writeFile(join(sub, "b.py"), "b = 1\n");
      const observations: SourceObservationCache = new Map();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps, observations });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const observed = (): string[] => [...observations.get(root)?.keys() ?? []].filter(path => path.endsWith(".py")).sort();
      expect(observed()).toEqual(["src/a.py", "src/sub/b.py"]);

      denyFolder(sub, "EPERM");
      discovery.accesses.set(sub, [gone("access", sub)]);
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(observed()).toEqual(["src/a.py"]);
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
    });

    it("says nothing of a file that refused it with EPERM and was another file by the look, as one removed and made again", async () => {
      const root = await workspace();
      const elsewhere = await workspace();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const file = join(root, "src", "x.py");
      const next = join(elsewhere, "x.py");
      await writeFile(file, "x = 1\n");
      await writeFile(next, "x = 2\n");
      // Removed and made again between the walk's lstat and its read, which is refused.
      discovery.reads.set(file, [async () => {
        await rename(next, file);
        throw refusal("open", file);
      }]);

      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
    });

    // NTFS gives file ids past 2^53, where a number holds only some of the values: a Windows 11 machine gave the first two
    // ids to two files made one after the other, and Node gives both as 103582791429957568. Each order is a row, so a
    // walk that reads either look's id as a number reads one file as the other.
    it.each([
      ["whose id rounds to the number of the first", { dev: 7n, ino: 103582791429957566n }, { dev: 7n, ino: 103582791429957568n }],
      ["whose id is the number the first rounds to", { dev: 7n, ino: 103582791429957568n }, { dev: 7n, ino: 103582791429957566n }],
      ["with the same file id on another device", { dev: 7n, ino: 5n }, { dev: 8n, ino: 5n }],
    ])("says nothing of a file that refused it with EPERM and was another file %s, as one removed and made again", async (_name, found, made) => {
      expect(Number(found.ino)).toBe(Number(made.ino));
      expect(found).not.toEqual(made);
      const root = await workspace();
      const elsewhere = await workspace();
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const file = join(root, "src", "x.py");
      const next = join(elsewhere, "x.py");
      await writeFile(file, "x = 1\n");
      await writeFile(next, "x = 2\n");
      // The walk's lstat finds the first file's ids, and every lstat after it the second's.
      discovery.ids.set(file, [found, made]);
      discovery.reads.set(file, [async () => {
        await rename(next, file);
        throw refusal("open", file);
      }]);

      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({ failures: [] }));
      expect(onDiscoveryGaps).not.toHaveBeenCalled();
      expect(discovery.ids.get(file)).toEqual([made]);
    });

    it("ends a walk that met an EPERM in its usual time when the wall clock steps back 10 minutes during it", async () => {
      const root = await workspace();
      const denied = join(root, "src", "denied");
      const slow = join(root, "src", "slow.py");
      await mkdir(denied);
      await writeFile(slow, "s = 1\n");
      const onDiscoveryGaps = vi.fn();
      const bridge = gapBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { onDiscoveryGaps });
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      const wallClock = Date.now.bind(Date);
      let stepped = false;
      const now = vi.spyOn(Date, "now").mockImplementation(() => wallClock() - (stepped ? 10 * 60_000 : 0));
      try {
        // The clock steps back as the folder refuses the walk, and the walk goes on with the file beside it only then.
        const message = `EPERM: operation not permitted, opendir '${denied}'`;
        const refused = Promise.withResolvers<void>();
        discovery.directories.set(denied, [async (): Promise<void> => {
          stepped = true;
          refused.resolve();
          throw Object.assign(new Error(message), { code: "EPERM", syscall: "opendir", path: denied });
        }]);
        discovery.lstats.set(slow, [async () => { await refused.promise; }]);
        // The checkpoint waits for its walk: one the clock's step held would keep it past the test's time limit.
        await expect(bridge.checkpoint("turn")).resolves.toEqual(failedWith(`src/denied: ${message}`));
        expect(stepped).toBe(true);
        expect(toldPaths(onDiscoveryGaps)).toEqual(["src/denied"]);
      } finally {
        now.mockRestore();
      }
    });
  });
});
