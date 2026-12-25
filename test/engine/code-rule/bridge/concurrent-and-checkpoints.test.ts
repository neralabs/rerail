import { createHash } from "node:crypto";
import type * as FileSystem from "node:fs/promises";
import { lstat, mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join, resolve, sep } from "node:path";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import { CheckoutReaders } from "../../../../src/engine/code-rule/attribution/checkout-reader.js";
import { CodeRuleBridge, type SessionReaders, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { ToolCallWindows } from "../../../../src/engine/code-rule/tool-call-windows.js";
import type { CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { readGitHead } from "../../../../src/engine/git-head-reader.js";
import { codeRuleDialectForPath } from "../../../../src/engine/code-rule/code-rule-languages.js";
import { removeFolder, runningIn } from "../../../support/platform/remove-folder.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { discovery, heldGit } from "./support/bridge-mocks.js";
import { auditor, awaitClockAfter, bridges, commitAll, createBridge, directories, git, heapInUse, holdDiscovery, holdTimes, opened, passes, registerBridgeCleanup, releases, requestDiscovery, response, settled, shell, workspace, writtenBy } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

describe("CodeRuleBridge", () => {
  it("discovers a command's shell write that races the startup snapshot read", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    // The command's result waits for its walk however long it takes: the case is the race with the startup read, not
    // the boundary's 10 s budget, which the walk outlasted on a loaded Windows runner.
    const bridge = createBridge(root, auditor(auditGeneratedEdits), { discoveryWaitMs: Number.POSITIVE_INFINITY });
    const reading = holdDiscovery("reads", path);
    await bridge.openWorkspace("session-1");
    await reading.entered;
    await bridge.begin("shell-race", effectOf("Bash", { command: "./write.sh" }), { command: "./write.sh" });
    await writeFile(path, "after\n");
    reading.release();
    await bridge.finish("shell-race");
    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", expect.objectContaining({
      edits: [expect.objectContaining({ path: "src/a.py", generatedText: "after\n" })],
    }));
    await bridge.checkpoint("turn");
    // Each audit is the session's own discovery, never a Log audit of another writer's change.
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.mode)).not.toContain("log");
    expect(auditGeneratedEdits).toHaveBeenLastCalledWith("session-1", expect.objectContaining({
      edits: [expect.objectContaining({ path: "src/a.py", generatedText: "after\n" })],
    }));
  });

  // Claude Code runs a turn's commands side by side. The walk at one's result found the file the other was still
  // writing, emptied and not yet written again, audited that as the session's edit, and measured the other's change
  // from the empty file, so every line of it read as the agent's. So too for a command answered while the evaluator
  // opened, as a reopened session's first one in OMP, whose writes the turn's end reports.
  it.each([
    ["begun", false, (bridge: CodeRuleBridge) => bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" }), (bridge: CodeRuleBridge) => bridge.finish("shell-1")],
    ["answered while the evaluator opened", true, (bridge: CodeRuleBridge) => bridge.unwatchedCall("shell-1", { effect: effectOf("Bash", undefined) }), async (bridge: CodeRuleBridge) => {
      await bridge.unwatchedResult("shell-1");
      await bridge.checkpoint("turn");
    }],
  ] as const)("leaves a file a command %s is still writing to the walk after it ends, though another command's result walks first", async (_kind, whileOpening, start, end) => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const opening = Promise.withResolvers<void>();
    const entered = Promise.withResolvers<void>();
    const bridge = createBridge(root, {
      ...auditor(auditGeneratedEdits),
      openWorkspace: async () => {
        entered.resolve();
        await opening.promise;
      },
    });
    const open = bridge.openWorkspace("session-1");
    passes.push(open);
    await entered.promise;
    if (whileOpening) await start(bridge);
    opening.resolve();
    await open;
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await bridge.finish("write-1");
    await awaitClockAfter(path);

    if (!whileOpening) await start(bridge);
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await writeFile(path, "");
    await bridge.finish("shell-2");
    await writeFile(path, "x = 2\ny = 3\n");
    await end(bridge);
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, previousText, previousReadError }) => ({ generatedText, previousText, previousReadError }))).toEqual([
      { generatedText: "x = 2\n", previousText: "x = 1\n", previousReadError: undefined },
      { generatedText: "x = 2\ny = 3\n", previousText: "x = 2\n", previousReadError: undefined },
    ]);
  });

  /**
   * A session's first start opens its evaluator, for seconds on a large repository, without holding its agent up: a call
   * answered meanwhile is never begun (`unwatchedCall`), so its edit is left to the evaluator's first walk. The first
   * walk is held at its read of the file, so the next edit of the file begins before the walk has taken it.
   */
  async function editedWhileOpening(root: string, edit: (bridge: CodeRuleBridge, path: string) => Promise<void>) {
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const opening = Promise.withResolvers<void>();
    const entered = Promise.withResolvers<void>();
    const bridge = createBridge(root, {
      ...auditor(auditGeneratedEdits),
      openWorkspace: async () => {
        entered.resolve();
        await opening.promise;
      },
    });
    const open = bridge.openWorkspace("session-1");
    passes.push(open);
    await entered.promise;
    await edit(bridge, path);
    const reading = holdDiscovery("reads", path);
    opening.resolve();
    await open;
    await reading.entered;
    const edits = () => auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)
      .map(({ generatedText, previousText, previousReadError }) => ({ generatedText, previousText, previousReadError }));
    return { bridge, path, reading, edits };
  }

  // The next edit's capture took the file holding the first edit as its earlier state: the walk then found no change,
  // the next edit reported only its own lines, and a rule the first edit's lines broke gave no steer and no record.
  it.each([
    ["Write", { file_path: "src/a.py", content: "x = NEEDLE\n" }],
    ["edit", { path: "src/a.py" }],
  ] as const)("checks once, over its whole file, an edit a %s call answered while the evaluator opened made, at the next edit of the file before the first walk took it", async (tool, input) => {
    const root = await workspace();
    const test = await editedWhileOpening(root, async (bridge, path) => {
      const named = { ...input, ...("file_path" in input ? { file_path: path } : {}) };
      await bridge.unwatchedCall("first", { effect: effectOf(tool, named), input: named });
      await writeFile(path, "x = NEEDLE\n");
      await bridge.unwatchedResult("first");
    });
    await test.bridge.begin("second", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(test.path, "x = NEEDLE\ny = 2\n");
    await test.bridge.finish("second");
    test.reading.release();
    await test.bridge.checkpoint("turn");
    // From here on the file is observed as the session's: the next edit is measured from it.
    await test.bridge.begin("third", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(test.path, "x = NEEDLE\ny = 3\n");
    await test.bridge.finish("third");
    await test.bridge.checkpoint("turn");
    expect(test.edits()).toEqual([
      { generatedText: "x = NEEDLE\ny = 2\n", previousText: undefined, previousReadError: "Source changed during initial discovery without a captured preimage" },
      { generatedText: "x = NEEDLE\ny = 3\n", previousText: "x = NEEDLE\ny = 2\n", previousReadError: undefined },
    ]);
  });

  // A call answered while the evaluator opened may still run (a subagent's result comes late): once the next edit has
  // checked the file, the session has observed it, and the edit after is measured from what that edit left.
  it("measures an edit from what the last checked edit left, though the call answered while the evaluator opened still runs", async () => {
    const root = await workspace();
    const test = await editedWhileOpening(root, async (bridge, path) => {
      const input = { file_path: path, content: "x = NEEDLE\n" };
      await bridge.unwatchedCall("first", { effect: effectOf("Write", input), input });
      await writeFile(path, "x = NEEDLE\n");
    });
    await test.bridge.begin("second", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(test.path, "x = NEEDLE\ny = 2\n");
    await test.bridge.finish("second");
    await test.bridge.begin("third", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(test.path, "x = NEEDLE\ny = 3\n");
    await test.bridge.finish("third");
    await test.bridge.finish("first");
    test.reading.release();
    await test.bridge.checkpoint("turn");
    expect(test.edits()).toEqual([
      { generatedText: "x = NEEDLE\ny = 2\n", previousText: undefined, previousReadError: "Source changed during initial discovery without a captured preimage" },
      { generatedText: "x = NEEDLE\ny = 3\n", previousText: "x = NEEDLE\ny = 2\n", previousReadError: undefined },
    ]);
  });

  it("answers a call while the evaluator opens though the session's folder is gone", async () => {
    const root = await workspace();
    const bridge = createBridge(join(root, "gone"), auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
    const input = { file_path: "a.py", content: "x = 1\n" };
    await expect(bridge.unwatchedCall("first", { effect: effectOf("Write", input), input })).resolves.toBeUndefined();
  });

  // A file a call answered while the evaluator opened did not name, or that changed after that call ended, is not the
  // call's edit: the next edit of it is measured from what it holds, as before.
  it.each([
    ["another writer changed while the call ran", "src/b.py", false],
    ["changed after the call ended", "src/a.py", true],
  ] as const)("measures the next edit of a file %s from what it holds", async (_kind, named, after) => {
    const root = await workspace();
    const test = await editedWhileOpening(root, async (bridge, path) => {
      await bridge.unwatchedCall("first", { effect: effectOf("edit", { path: named }), input: { path: named } });
      if (!after) await writeFile(path, "x = OTHER\n");
      await bridge.unwatchedResult("first");
      if (after) {
        // Past the call's end on the filesystem's clock, which stamped a file written after it.
        const clock = await mkdtemp(join(tmpdir(), "rerail-policy-clock-"));
        directories.push(clock);
        await writeFile(join(clock, "ended"), "");
        await awaitClockAfter(join(clock, "ended"));
        await writeFile(path, "x = OTHER\n");
      }
    });
    await test.bridge.begin("second", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(test.path, "x = OTHER\ny = 2\n");
    await test.bridge.finish("second");
    test.reading.release();
    await test.bridge.checkpoint("turn");
    expect(test.edits()).toEqual([{ generatedText: "x = OTHER\ny = 2\n", previousText: "x = OTHER\n", previousReadError: undefined }]);
  });

  // The walk at one command's result looks at the file while no command runs, so it reads it. The other command begins
  // before that read, which meets its text half written, and ends before the walk is audited: the file is still left to
  // the walk after.
  it("leaves a file to the walk after a command ends, though the command begins after a walk looked at the file and ends before the walk is audited", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await bridge.finish("write-1");
    // Every walk so far has run, so the look and the read held below are those of the walk at shell-2's result.
    await bridge.checkpoint("turn");
    await awaitClockAfter(path);

    const finished = vi.spyOn(ToolCallWindows.prototype, "finish");
    try {
      // The same text at new times, so the walk at this command's result reads the file.
      await bridge.begin("shell-2", effectOf("Bash", { command: "touch src/a.py" }), { command: "touch src/a.py" });
      await writeFile(path, "x = 2\n");
      const look = holdDiscovery("looks", path);
      const read = holdDiscovery("reads", path);
      const walked = bridge.finish("shell-2");
      await look.entered;
      await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
      await writeFile(path, "x = 2\ny");
      look.release();
      await read.entered;
      await writeFile(path, "x = 2\ny = 3\n");
      const ended = bridge.finish("shell-1");
      // The bridge names each call in the windows with its session's prefix.
      await vi.waitFor(() => expect(finished).toHaveBeenCalledWith(expect.stringMatching(/shell-1$/u), expect.any(Number)));
      read.release();
      await Promise.all([walked, ended]);
    } finally {
      finished.mockRestore();
    }
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, previousText }) => ({ generatedText, previousText }))).toEqual([
      { generatedText: "x = 2\n", previousText: "x = 1\n" },
      { generatedText: "x = 2\ny = 3\n", previousText: "x = 2\n" },
    ]);
  });

  // A session's evaluator opens while its command writes a file, as another session in the folder runs a later command
  // and a walk looks at the file. The walk began knowing the later command alone, which began after the write, so it
  // reads the file half written. The session joins the folder before the walk is applied and brings its command, which
  // began before the write: the file is left to the walk after.
  it("leaves a file to a command of a session that joins the folder while a walk looks at it, though the walk began with a later command running", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    const audited: Array<readonly [session: string, text: string | undefined]> = [];
    const audit = vi.fn(async (sessionId: string, batch: CodeRuleEditBatch) => {
      for (const edit of batch.edits) audited.push([sessionId, edit.generatedText]);
      return response(batch);
    });
    const readers: SessionReaders = new CheckoutReaders();
    const first = createBridge(root, auditor(audit), { readers });
    await first.openWorkspace("session-1");
    await first.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await first.finish("write-1");
    await first.checkpoint("turn");
    await awaitClockAfter(path);

    const [opening, entered] = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
    releases.push(opening.resolve);
    const joining = createBridge(root, {
      ...auditor(audit),
      openWorkspace: async () => {
        entered.resolve();
        await opening.promise;
      },
    }, { readers });
    const open = joining.openWorkspace("session-2");
    passes.push(open);
    await entered.promise;
    await joining.unwatchedCall("shell-2", { effect: effectOf("Bash", undefined) });
    await writeFile(path, "x = 2\ny");
    await awaitClockAfter(path);

    await first.begin("shell-1", effectOf("Bash", { command: "npm test" }), { command: "npm test" });
    await first.begin("shell-3", effectOf("Bash", { command: "ls" }), { command: "ls" });
    const look = holdDiscovery("looks", path);
    const walked = first.finish("shell-3");
    await look.entered;
    opening.resolve();
    await open;
    look.release();
    await walked;
    await writeFile(path, "x = 2\ny = 3\n");
    await joining.unwatchedResult("shell-2");
    await joining.checkpoint("turn");
    await first.finish("shell-1");
    await first.checkpoint("turn");
    expect(audited).toEqual([["session-1", "x = 2\n"], ["session-1", "x = 2\ny = 3\n"]]);
  });

  /** Each of the next `times` opens of `path` fails as Windows fails one while another program holds the file with no sharing. */
  function heldFromReads(path: string, times = 1): void {
    const busy = async (): Promise<void> => { throw Object.assign(new Error(`EBUSY: resource busy or locked, open '${path}'`), { code: "EBUSY" }); };
    discovery.opens.set(path, Array.from({ length: times }, () => busy));
  }
  /** Each audit's mode and, per edit, its text and read error. */
  function audited(auditGeneratedEdits: { readonly mock: { readonly calls: ReadonlyArray<readonly [string, CodeRuleEditBatch]> } }) {
    return auditGeneratedEdits.mock.calls.map(([, batch]) => ({
      mode: batch.mode, edits: batch.edits.map(({ path, generatedText, readError }) => ({ path, generatedText, readError })),
    }));
  }
  /** Each edit an audit read, with its audit's mode, by path; read errors left out. */
  function readEdits(auditGeneratedEdits: Parameters<typeof audited>[0]) {
    return audited(auditGeneratedEdits)
      .flatMap(({ mode, edits }) => edits.filter(edit => edit.readError === undefined).map(({ path, generatedText }) => ({ mode, path, generatedText })))
      .sort((left, right) => left.path.localeCompare(right.path));
  }

  // The walk at a command's result could not read the file the command wrote (on Windows another program may hold it
  // open with no sharing). That walk has not seen the write: the next walk that reads the file attributes it by its
  // stamp, against the calls the repository's claims keep, to the session, and checks it, whether or not the session had
  // seen the file before.
  it.each([
    ["a file it creates", false],
    ["a file the session edited before", true],
  ] as const)("checks a command's write the walk at its result could not read at the next walk, as the session's: %s", async (_kind, edited) => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    if (edited) {
      await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
      await writeFile(path, "x = 1\n");
      await bridge.finish("write-1");
    }
    await bridge.checkpoint("turn");
    auditGeneratedEdits.mockClear();

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 2\n");
    heldFromReads(path);
    await bridge.finish("shell-1");
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-2");
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: undefined, readError: expect.stringContaining("EBUSY") }] },
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: "x = 2\n", readError: undefined }] },
    ]);
  });

  // So too for a folder the walk at a command's result could not list, as at main.
  it("checks a command's write in a folder the walk at its result could not list at the next walk, as the session's", async () => {
    const root = await workspace();
    const deep = join(root, "deep");
    await mkdir(deep);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(join(deep, "a.py"), "x = 1\n");
    discovery.directories.set(deep, [async () => { throw new Error(`EMFILE: too many open files, opendir '${deep}'`); }]);
    await bridge.finish("shell-1");
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-2");
    expect(audited(auditGeneratedEdits)).toEqual([{ mode: undefined, edits: [{ path: "deep/a.py", generatedText: "x = 1\n", readError: undefined }] }]);
  });

  // Another program moves the folder the command wrote in as the walk at the command's result examines it: the walk
  // finds the folder, or a file it listed there, gone, which is no place, but it did not see the write where it went,
  // so the next walk takes it as the session's. Moving the folder leaves the file's stamp as the command left it.
  it.each([
    ["the folder, as the walk lists it", "directories", "deep"],
    ["a file the walk listed there, as it examines the file", "lstats", "deep/a.py"],
  ] as const)("checks a command's write in a folder another program moves at the walk at its result at the next walk, as the session's: gone, %s", async (_kind, hook, examined) => {
    const root = await workspace();
    await mkdir(join(root, "deep"));
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(join(root, "deep", "a.py"), "x = 1\n");
    const path = join(root, examined);
    discovery[hook].set(path, [async () => { await rename(join(root, "deep"), join(root, "moved")); }]);
    await bridge.finish("shell-1");
    expect(discovery[hook].get(path)).toEqual([]);
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-2");
    expect(audited(auditGeneratedEdits)).toEqual([{ mode: undefined, edits: [{ path: "moved/a.py", generatedText: "x = 1\n", readError: undefined }] }]);
  });

  // So too for a file that refused that walk with EPERM, as Windows refuses one whose delete is pending, and was gone
  // when the walk looked at it again: another program had moved its folder.
  it("checks a command's write to a file that refused the walk at its result and whose folder moved before its look again, at the next walk", async () => {
    const root = await workspace();
    await mkdir(join(root, "deep"));
    const path = join(root, "deep", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 1\n");
    discovery.lstats.set(path, [async () => {
      await rename(join(root, "deep"), join(root, "moved"));
      throw Object.assign(new Error(`EPERM: operation not permitted, lstat '${path}'`), { code: "EPERM", syscall: "lstat", path });
    }]);
    await bridge.finish("shell-1");
    expect(discovery.lstats.get(path)).toEqual([]);
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-2");
    expect(audited(auditGeneratedEdits)).toEqual([{ mode: undefined, edits: [{ path: "moved/a.py", generatedText: "x = 1\n", readError: undefined }] }]);
  });

  // A program writes the file after the command whose result's walk could not read it, while no call of the session
  // runs: its stamp says so, and the walk that reads it takes the write for no agent's, as for any file: audited in Log.
  it("takes a write made after the command whose result's walk could not read the file for no agent's", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 1\n");
    heldFromReads(path);
    await bridge.finish("shell-1");
    const now = await mkdtemp(join(tmpdir(), "rerail-policy-now-"));
    directories.push(now);
    await awaitClockAfter(now);
    await writeFile(path, "x = 2\n");
    await awaitClockAfter(path);
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-2");
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: undefined, readError: expect.stringContaining("EBUSY") }] },
      { mode: "log", edits: [{ path: "src/a.py", generatedText: "x = 2\n", readError: undefined }] },
    ]);
  });

  // A file no walk can read, as a database another program keeps open, is attributed only once a walk reads it, by its
  // stamp against the calls the repository's claims keep, which do not go as walks pass. Its read error is audited once,
  // and each write a command makes to another file is checked at its result.
  it("checks each command's writes while a file stays unreadable, and audits that file's read error once", async () => {
    const root = await workspace();
    const held = join(root, "src", "held.py");
    const path = join(root, "src", "a.py");
    await writeFile(held, "x = 0\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await awaitClockAfter(held);

    await bridge.begin("shell-0", effectOf("Bash", { command: "python3 hold.py" }), { command: "python3 hold.py" });
    await writeFile(held, "x = 1\n");
    // More than every walk from here on opens.
    heldFromReads(held, 20);
    await bridge.finish("shell-0");
    for (const [index, text] of ["y = 1\n", "y = 2\n", "y = 3\n"].entries()) {
      await bridge.begin(`shell-${index + 1}`, effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
      await writeFile(path, text);
      await bridge.finish(`shell-${index + 1}`);
    }
    await bridge.close();
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "src/held.py", generatedText: undefined, readError: expect.stringContaining("EBUSY") }] },
      ...["y = 1\n", "y = 2\n", "y = 3\n"].map(text => ({ mode: undefined, edits: [{ path: "src/a.py", generatedText: text, readError: undefined }] })),
    ]);
  });

  // The repository's claims keep a finished call however many walks read past its end, while a file stays unreadable
  // or not. A write stamped while one of the session's commands ran in its folder (a copy that keeps its source's
  // times) is that command's, however late a walk reads it: steered, not recorded in Log as another writer's.
  it("takes a write stamped in a finished command's run for the session's, though walks read past the command since, while a file stays unreadable", async () => {
    const root = await workspace();
    const held = join(root, "src", "held.py");
    const path = join(root, "src", "a.py");
    await writeFile(held, "x = 0\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-0", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "y = 0\n");
    await bridge.finish("write-0");
    await bridge.checkpoint("turn");
    const clock = await mkdtemp(join(tmpdir(), "rerail-policy-stamp-"));
    directories.push(clock);

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 hold.py" }), { command: "python3 hold.py" });
    await writeFile(held, "x = 1\n");
    heldFromReads(held, 20);
    await bridge.finish("shell-1");
    await writeFile(join(clock, "after-1"), "");
    await awaitClockAfter(join(clock, "after-1"));
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await writeFile(join(clock, "during-2"), "");
    const during = await lstat(join(clock, "during-2"));
    await awaitClockAfter(join(clock, "during-2"));
    await bridge.finish("shell-2");

    await writeFile(path, "y = 9\n");
    discovery.stamps.set(path, Math.max(during.mtimeMs, during.ctimeMs));
    await bridge.begin("shell-3", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-3");
    expect(audited(auditGeneratedEdits).at(-1)).toEqual({ mode: undefined, edits: [{ path: "src/a.py", generatedText: "y = 9\n", readError: undefined }] });
  });

  // A command's write that the walk at its result and the walks after it missed: the walk that reads it takes it as the
  // session's, by its stamp, and checks it.
  it("checks the write of the command whose result's walk first missed a file once a walk reads it, though the walks after missed it too", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 1\n");
    heldFromReads(path, 20);
    await bridge.finish("shell-1");
    for (const id of ["shell-2", "shell-3"]) {
      await bridge.begin(id, effectOf("Bash", { command: "ls" }), { command: "ls" });
      await bridge.finish(id);
    }
    discovery.opens.delete(path);
    await bridge.begin("shell-4", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-4");
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: undefined, readError: expect.stringContaining("EBUSY") }] },
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: "x = 1\n", readError: undefined }] },
    ]);
  });

  // A command still runs as the first walk to miss the file it wrote begins: the walk at the result of a command run
  // beside it. The walk at its own result misses the file again, as does each walk after, and the walk that reads the
  // file takes the write as the session's, by its stamp, and checks it.
  it("checks the write of a command still running as the first walk to miss the file began, though the walk at its result missed it too", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 1\n");
    heldFromReads(path, 20);
    // The command beside it begins after the write's stamp: only the first command ran when the file was written.
    await awaitClockAfter(path);
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-2");
    await bridge.finish("shell-1");
    await bridge.begin("shell-4", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-4");
    discovery.opens.delete(path);
    await bridge.begin("shell-3", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-3");
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: undefined, readError: expect.stringContaining("EBUSY") }] },
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: "x = 1\n", readError: undefined }] },
    ]);
  });

  // A walk misses a file while no call runs. The program holding it lets it go, a command writes it, and the program
  // holds it again through the command's result: the walk that reads it takes the write as the session's, by its stamp,
  // and checks it.
  it("checks the write of a command to a file held again after a walk missed it while no call ran, once a walk reads it", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 1\n");
    heldFromReads(path);
    await bridge.finish("shell-1");
    // The second command begins after the first one ended: only it ran when the file was written again.
    const now = await mkdtemp(join(tmpdir(), "rerail-policy-now-"));
    directories.push(now);
    await awaitClockAfter(now);
    await bridge.begin("shell-2", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 2\n");
    heldFromReads(path);
    await bridge.finish("shell-2");
    await bridge.begin("shell-3", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-3");
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: undefined, readError: expect.stringContaining("EBUSY") }] },
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: "x = 2\n", readError: undefined }] },
    ]);
  });

  // A walk misses a file, the next one reads it, and the walk at a later command's result misses it again: the walk
  // that reads it next takes the later write as the session's.
  it("checks the write of a command to a file a walk missed again after another walk read it", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    for (const [index, text] of ["x = 1\n", "x = 2\n"].entries()) {
      await bridge.begin(`shell-${index * 2 + 1}`, effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
      await writeFile(path, text);
      heldFromReads(path);
      await bridge.finish(`shell-${index * 2 + 1}`);
      await bridge.begin(`shell-${index * 2 + 2}`, effectOf("Bash", { command: "ls" }), { command: "ls" });
      await bridge.finish(`shell-${index * 2 + 2}`);
    }
    expect(readEdits(auditGeneratedEdits)).toEqual([
      { mode: undefined, path: "src/a.py", generatedText: "x = 1\n" },
      { mode: undefined, path: "src/a.py", generatedText: "x = 2\n" },
    ]);
  });

  // Two files first missed at different walks, each written by the command at whose result it was first missed, stay
  // unread through a third command's result: the walk that reads them takes each write as the session's.
  it("checks the writes of two commands to two files first missed at different walks, once a walk reads them", async () => {
    const root = await workspace();
    const paths = [join(root, "src", "a.py"), join(root, "src", "b.py")];
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    for (const [index, path] of paths.entries()) {
      await bridge.begin(`shell-${index + 1}`, effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
      await writeFile(path, `x = ${index + 1}\n`);
      heldFromReads(path, 20);
      await bridge.finish(`shell-${index + 1}`);
    }
    await bridge.begin("shell-3", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-3");
    for (const path of paths) discovery.opens.delete(path);
    await bridge.begin("shell-4", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-4");
    expect(readEdits(auditGeneratedEdits)).toEqual([
      { mode: undefined, path: "src/a.py", generatedText: "x = 1\n" },
      { mode: undefined, path: "src/b.py", generatedText: "x = 2\n" },
    ]);
  });

  // A walk that could not list a folder tried no read of a file the session had seen there, and audits the folder's error
  // for it. The walk after it lists the folder but cannot read the file, which a command wrote meanwhile. The file stays
  // unread from the one walk to the other, with nothing new read of it to hand, so its read error is audited once; the
  // walk that reads the file takes the write as the session's, by its stamp, and checks it.
  it("checks the write of a command that ended after a walk could not list the file's folder, though the next walk could not read the file", async () => {
    const root = await workspace();
    const deep = join(root, "deep");
    const path = join(deep, "a.py");
    await mkdir(deep);
    await writeFile(path, "x = 0\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    discovery.directories.set(deep, [async () => { throw new Error(`EMFILE: too many open files, opendir '${deep}'`); }]);
    await bridge.begin("shell-1", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-1");
    const now = await mkdtemp(join(tmpdir(), "rerail-policy-now-"));
    directories.push(now);
    await awaitClockAfter(now);
    await bridge.begin("shell-2", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 1\n");
    heldFromReads(path, 20);
    await bridge.finish("shell-2");
    discovery.opens.delete(path);
    await bridge.begin("shell-3", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-3");
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "deep/a.py", generatedText: undefined, readError: expect.stringContaining("EMFILE") }] },
      // No second read error: the reader hands a file's change once until a walk reads something new of it.
      { mode: undefined, edits: [{ path: "deep/a.py", generatedText: "x = 1\n", readError: undefined }] },
    ]);
  });

  // A command writes a file the session has not seen, held as the walk at its result opens it, while an edit tool call
  // on the file is pending: the session holds no observation of the file. The next walk cannot list the file's folder,
  // so it finds no source of the file; the walk after it lists the folder and misses the file again. The walk that reads
  // the file takes the command's write as the session's, by its stamp.
  it("checks the write of a command to a file an edit tool call was pending on, though a walk could not list its folder and the next missed it", async () => {
    const root = await workspace();
    const folder = join(root, "src");
    const path = join(folder, "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 1\n");
    heldFromReads(path, 20);
    // The edit tool call begins after the write's stamp: only the command ran when the file was written.
    await awaitClockAfter(path);
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await bridge.finish("shell-1");
    await bridge.finish("write-1");
    discovery.directories.set(folder, [async () => { throw new Error(`EMFILE: too many open files, opendir '${folder}'`); }]);
    for (const id of ["shell-2", "shell-3"]) {
      await bridge.begin(id, effectOf("Bash", { command: "ls" }), { command: "ls" });
      await bridge.finish(id);
    }
    discovery.opens.delete(path);
    await bridge.begin("shell-4", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-4");
    expect(readEdits(auditGeneratedEdits)).toEqual([{ mode: undefined, path: "src/a.py", generatedText: "x = 1\n" }]);
  });

  // An edit tool's result could not read the file it wrote, nor could the walk after it: the next walk that reads the
  // file takes the write as the session's, by its stamp, and checks it.
  it("checks an edit tool's write that neither its result nor the walk after it could read at the next walk, as the session's", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 1\n");
    heldFromReads(path, 2);
    await bridge.finish("write-1");
    await bridge.begin("shell-1", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-1");
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    await bridge.finish("shell-2");
    expect(audited(auditGeneratedEdits).at(-1)).toEqual({ mode: undefined, edits: [{ path: "src/a.py", generatedText: "x = 1\n", readError: undefined }] });
  });

  // Another program rewrites a file the session edited, and holds it as the next walk opens it. The evaluator keeps
  // the session's text through the read error, so the walk that reads the file records that program's write in Log,
  // as it does when nothing held the file.
  it("records another program's write to a file the session edited in Log, though a walk could not read it first", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 1\n");
    await bridge.finish("write-1");
    await bridge.checkpoint("turn");
    const now = await mkdtemp(join(tmpdir(), "rerail-policy-now-"));
    directories.push(now);
    await awaitClockAfter(now);

    await writeFile(path, "x = 2\n");
    heldFromReads(path);
    await bridge.checkpoint("turn");
    await bridge.checkpoint("turn");
    expect(audited(auditGeneratedEdits)).toEqual([
      { mode: undefined, edits: [{ path: "src/a.py", generatedText: "x = 1\n", readError: undefined }] },
      { mode: "log", edits: [{ path: "src/a.py", generatedText: undefined, readError: expect.stringContaining("EBUSY") }] },
      { mode: "log", edits: [{ path: "src/a.py", generatedText: "x = 2\n", readError: undefined }] },
    ]);
  });

  // A walk looked at a file one command had written, and read it only after a second command, begun meanwhile, emptied
  // it: its text was the emptied file, while the stamp it looked at said the change came before the second command. So
  // too when the command then removed the file before the walk could stamp it again.
  it.each([
    ["empties", false],
    ["empties and then removes", true],
  ] as const)("leaves a file a command %s while a walk reads it to the walk after that command ends", async (_kind, removed) => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await bridge.finish("write-1");
    // No walk runs from here until the first command's result.
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "./first.sh" }), { command: "./first.sh" });
    await writeFile(path, "x = 3\n");
    await awaitClockAfter(path);
    // The walk at the first command's result has looked at the file, and waits to open it.
    const opening = holdDiscovery("opens", path);
    const reading = holdDiscovery("reads", path);
    const firstResult = bridge.finish("shell-1");
    await opening.entered;
    await bridge.begin("shell-2", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "");
    opening.release();
    await reading.entered;
    if (removed) await rm(path);
    reading.release();
    await firstResult;
    await writeFile(path, "x = 3\ny = 4\n");
    await bridge.finish("shell-2");
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, previousText }) => ({ generatedText, previousText }))).toEqual([
      { generatedText: "x = 2\n", previousText: "x = 1\n" },
      { generatedText: "x = 3\ny = 4\n", previousText: "x = 2\n" },
    ]);
  });

  // A walk can follow an edit at once (Linux tells of a write as it is made). One that read the file while the edit
  // tool's result was reading it found the call already ended and the file no longer pending, took the edit for a
  // change no result had checked, and audited it a second time: a steer from that audit named no tool call.
  it("audits an edit tool's write once, by its result, when a walk reads the file while the result does", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const attributed = Promise.withResolvers<void>();
    const bridge = createBridge(root, auditor(auditGeneratedEdits), {
      // Asked of each change a walk attributes: the walk took the edit for a change of its own.
      declaredWriters: written => {
        if (written === path) attributed.resolve();
        return [];
      },
    });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await awaitClockAfter(path);
    const opening = holdDiscovery("opens", path);
    const finishing = bridge.finish("write-1");
    await opening.entered;
    // The result waits to open the file while a walk reads it: from there the walk either attributes the edit, or ends.
    const reading = holdDiscovery("reads", path);
    const turn = bridge.checkpoint("turn");
    await reading.entered;
    reading.release();
    await Promise.race([attributed.promise, bridge.settleWalk()]);
    opening.release();
    await finishing;
    await turn;
    expect(audited(auditGeneratedEdits)).toEqual([{ mode: undefined, edits: [{ path: "src/a.py", generatedText: "x = 2\n", readError: undefined }] }]);
  });

  // A walk that began while a command ran left the file the command wrote to the walk after it, but read the clock as it
  // began only after the command had ended. Taken as answered by that walk, the command's run was forgotten, so the walk
  // after took its write for another writer's: audited in Log, as if the agent wrote none of it.
  it("credits a command with the file a walk left to the walk after it, though that walk read the clock after the command ended", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await bridge.finish("write-1");
    // No walk runs from here until the second command's result.
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 2\ny = 3\n");
    await awaitClockAfter(path);
    const { rm: actualRm } = await vi.importActual<typeof FileSystem>("node:fs/promises");
    // The first command's end is sampled from the clock, and counted once its probe is removed. The clean-up lets the
    // removal go on before the bridges close, and puts `rm` and `finish` back, though this test times out.
    const sampled = Promise.withResolvers<void>();
    const counted = Promise.withResolvers<void>();
    releases.push(counted.resolve);
    let held = false;
    vi.mocked(rm).mockImplementation(async (target, options) => {
      if (!held && /rerail-clock-[^\\/]+$/u.test(String(target))) {
        held = true;
        sampled.resolve();
        await counted.promise;
      }
      return await actualRm(target, options);
    });
    const finished = vi.spyOn(ToolCallWindows.prototype, "finish");
    onTestFinished(() => {
      finished.mockRestore();
      vi.mocked(rm).mockReset();
    });
    const firstResult = bridge.finish("shell-1");
    await sampled.promise;
    const now = await mkdtemp(join(tmpdir(), "rerail-policy-now-"));
    directories.push(now);
    await awaitClockAfter(now);
    // The walk at the second command's result begins while the first still runs, and reads the clock after its end.
    const looking = holdDiscovery("looks", path);
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    const secondResult = bridge.finish("shell-2");
    await looking.entered;
    counted.resolve();
    // The bridge names each call in the windows with its session's prefix.
    await vi.waitFor(() => expect(finished).toHaveBeenCalledWith(expect.stringMatching(/shell-1$/u), expect.any(Number)));
    looking.release();
    await Promise.all([firstResult, secondResult]);
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, previousText }) => ({ generatedText, previousText }))).toEqual([
      { generatedText: "x = 2\n", previousText: "x = 1\n" },
      { generatedText: "x = 2\ny = 3\n", previousText: "x = 2\n" },
    ]);
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.mode)).not.toContain("log");
  });

  // Linux empties a file it truncates before it gives the file its new times. A walk that read the file between the two
  // found it empty, with the times of the write before, which came before the command that empties it began, and took
  // the empty file as the session's edit. Here the file keeps those times while the walk at the other command's result
  // reads it, as it did in the walk the session's open leaves running.
  it("leaves a file a command empties to the walk after it ends, though the file's times still say it changed before the command began", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await bridge.finish("write-1");
    // Every walk so far has run, so the walk below is the one at shell-2's result.
    await bridge.checkpoint("turn");
    const written = await lstat(path);
    await awaitClockAfter(path);

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await bridge.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    const stamping = holdTimes(path, written);
    await writeFile(path, "");
    await bridge.finish("shell-2");
    stamping.release();
    await writeFile(path, "x = 2\ny = 3\n");
    await bridge.finish("shell-1");
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, previousText }) => ({ generatedText, previousText }))).toEqual([
      { generatedText: "x = 2\n", previousText: "x = 1\n" },
      { generatedText: "x = 2\ny = 3\n", previousText: "x = 2\n" },
    ]);
  });

  // A command still running holds back only what changed once it had begun: a change made before is checked at the walk
  // that finds it, and a file the walk finds as the session last saw it is kept as that walk saw it, as before.
  it("checks a file a command changed before another command began at that command's result, while the other still runs", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    const kept = join(root, "src", "b.py");
    await writeFile(path, "x = 1\n");
    await writeFile(kept, "y = 1\n");
    // Written before the session's start, so its first walk takes both files as they are.
    await awaitClockAfter(path, kept);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const observations: SourceObservationCache = new Map();
    const bridge = createBridge(root, auditor(auditGeneratedEdits), { observations });
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await bridge.finish("write-1");
    await bridge.checkpoint("turn");
    // An edit tool's own read of what it wrote is the session's last sight of the file, until a walk reads it again.
    await bridge.begin("write-2", effectOf("write", { path: ["src/b.py"] }), { path: ["src/b.py"] });
    await writeFile(kept, "y = 2\n");
    await bridge.finish("write-2");
    await awaitClockAfter(path, kept);

    await bridge.begin("shell-2", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 3\n");
    await awaitClockAfter(path);
    await bridge.begin("shell-1", effectOf("Bash", { command: "sleep 60" }), { command: "sleep 60" });
    await bridge.finish("shell-2");
    const edits = () => auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ path: edited, generatedText, previousText }) => ({ path: edited, generatedText, previousText }));
    expect(edits()).toEqual([
      { path: "src/a.py", generatedText: "x = 2\n", previousText: "x = 1\n" },
      { path: "src/b.py", generatedText: "y = 2\n", previousText: "y = 1\n" },
      { path: "src/a.py", generatedText: "x = 3\n", previousText: "x = 2\n" },
    ]);
    expect(observations.get(root)?.get("src/b.py")?.observedAt).toEqual(expect.any(Number));
    await bridge.finish("shell-1");
    expect(edits()).toHaveLength(3);
  });

  // A walk that cannot read a file (on Windows another program may hold it open: EBUSY) keeps neither its stamp nor its
  // digest. A later walk that reads the file while a command runs has no stamp to compare the file's times with, so
  // those times date what it reads, as for any file: a change made before the running command began is checked at that
  // walk, and taken as the session's when one of its calls made it.
  it("checks a file a walk could not read at the next walk that reads it, while a command runs that began after the file last changed", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(path, "x = 2\n");
    await bridge.finish("write-1");
    // Another program holds the file as the next walk opens it.
    discovery.opens.set(path, [async () => { throw Object.assign(new Error(`EBUSY: resource busy or locked, open '${path}'`), { code: "EBUSY" }); }]);
    await bridge.checkpoint("turn");

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await writeFile(path, "x = 3\n");
    await awaitClockAfter(path);
    await bridge.begin("shell-2", effectOf("Bash", { command: "sleep 60" }), { command: "sleep 60" });
    await bridge.finish("shell-1");
    const edits = () => auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, readError }) => ({ generatedText, readError }));
    expect(edits()).toEqual([
      { generatedText: "x = 2\n" },
      { readError: expect.stringContaining("EBUSY") },
      { generatedText: "x = 3\n" },
    ]);
    await bridge.finish("shell-2");
    expect(edits()).toHaveLength(3);
  });

  /**
   * A session that edited `src/a.py` to `x = 2` and was then suspended, with the times of that write, and what it kept
   * for its runtime to open it again; `observations` is the folder's shared cache, if any.
   */
  async function quietAfterEdit(observations?: SourceObservationCache) {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 1\n");
    await awaitClockAfter(path);
    const first = createBridge(root, auditor(async (_sessionId, batch) => response(batch)), observations === undefined ? {} : { observations });
    await first.openWorkspace("session-1");
    await first.checkpoint("turn");
    await first.begin("write-1", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(path, "x = 2\n");
    await first.finish("write-1");
    // The session's last walk before the quiet comes after the write, as a turn's end does.
    await awaitClockAfter(path);
    await first.checkpoint("turn");
    const resume = await first.walkResume();
    await first.close();
    const written = await lstat(path);
    await awaitClockAfter(path);
    return { root, path, written, resume: resume === undefined ? {} : { resume } };
  }

  /** Holds the next walk of `root`'s `src` folder before it lists the folder, until `release`. */
  function holdWalkAtSource(root: string): { release(): void } {
    const listed = Promise.withResolvers<void>();
    discovery.directories.set(join(root, "src"), [async () => await listed.promise]);
    releases.push(listed.resolve);
    return { release: listed.resolve };
  }

  // After a quiet spell the agent's first command can rewrite a file it edited before, while the reopened session's
  // first walk reads it. Linux empties a file it truncates before it gives the file its new times, so that walk found it
  // empty with the times of the agent's write before the quiet: it took the empty file as what the file held, and the
  // command's result measured its whole text as the agent's. Here the file keeps those times while that walk reads it.
  it("leaves a file a command empties to the walk after it ends, though the reopened session's first walk reads it with the times of the write before the quiet", async () => {
    const { root, path, written, resume } = await quietAfterEdit();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const second = createBridge(root, auditor(auditGeneratedEdits), resume);
    const firstWalk = holdWalkAtSource(root);
    await second.openWorkspace("session-1");
    await second.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await second.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    const stamping = holdTimes(path, written);
    await writeFile(path, "");
    firstWalk.release();
    // Its result waits for the first walk and the one after it, both of which read the emptied file.
    await second.finish("shell-2");
    stamping.release();
    await writeFile(path, "x = 2\ny = 3\n");
    await second.finish("shell-1");
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, previousText }) => ({ generatedText, previousText }))).toEqual([
      { generatedText: "x = 2\ny = 3\n", previousText: "x = 2\n" },
    ]);
  });

  // Only a file the times do not date waits for the command: another program's change, made while the session was
  // quiet, is recorded by the reopened session's first walk, though a command of the agent runs: no agent's, in Log.
  it("records another program's change made while the session was quiet at the reopened session's first walk, while a command runs", async () => {
    const { root, path, resume } = await quietAfterEdit();
    await writeFile(path, "x = 3\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const second = createBridge(root, auditor(auditGeneratedEdits), resume);
    const firstWalk = holdWalkAtSource(root);
    await second.openWorkspace("session-1");
    await second.begin("shell-1", effectOf("Bash", { command: "sleep 60" }), { command: "sleep 60" });
    await second.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    firstWalk.release();
    await second.finish("shell-2");
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => ({ mode: batch.mode, attribution: batch.attributed?.attribution, edits: batch.edits.map(({ generatedText }) => generatedText) }))).toEqual([
      { mode: "log", attribution: "unattributed", edits: ["x = 3\n"] },
    ]);
    await second.finish("shell-1");
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
  });

  // A session opened fresh holds no sight of its own, and the folder's shared observations date its first walk's read
  // instead: there the file a command empties is still what an earlier session saw, which Git holds, and the command's
  // result measures its change from that text, as an open session's would.
  it("leaves a file a command empties to the walk after it ends, though a fresh session's first walk reads it with the times the folder's shared observations saw", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x = 2\n");
    commitAll(root);
    await awaitClockAfter(path);
    const observations: SourceObservationCache = new Map();
    const earlier = createBridge(root, auditor(async (_sessionId, batch) => response(batch)), { observations });
    await earlier.openWorkspace("session-1");
    await earlier.checkpoint("turn");
    await earlier.close();
    const written = await lstat(path);
    await awaitClockAfter(path);

    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const fresh = createBridge(root, auditor(auditGeneratedEdits), { observations });
    const firstWalk = holdWalkAtSource(root);
    await fresh.openWorkspace("session-2");
    await fresh.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" });
    await fresh.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    const stamping = holdTimes(path, written);
    await writeFile(path, "");
    firstWalk.release();
    await fresh.finish("shell-2");
    stamping.release();
    await writeFile(path, "x = 2\ny = 3\n");
    await fresh.finish("shell-1");
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits).map(({ generatedText, previousText }) => ({ generatedText, previousText }))).toEqual([
      { generatedText: "x = 2\ny = 3\n", previousText: "x = 2\n" },
    ]);
  });

  // Another program that rewrote a file within the clock tick of an earlier session's sight of it, before a fresh
  // session, left times that do not date its bytes either: that first walk keeps the earlier sight, and the walk at the
  // command's result, with no command running, dates the change by its times, before the session: never the agent's,
  // it is no agent's, audited in Log.
  it("never takes another program's change from before a fresh session as the agent's, though its first walk reads it while a command runs with the times the shared observations saw", async () => {
    const observations: SourceObservationCache = new Map();
    const { root, path, written } = await quietAfterEdit(observations);
    // The rewrite keeps the times of the write before it for good, as one within that write's clock tick does.
    holdTimes(path, written);
    await writeFile(path, "x = 22\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const fresh = createBridge(root, auditor(auditGeneratedEdits), { observations });
    const firstWalk = holdWalkAtSource(root);
    await fresh.openWorkspace("session-2");
    await fresh.begin("shell-1", effectOf("Bash", { command: "sleep 60" }), { command: "sleep 60" });
    await fresh.begin("shell-2", effectOf("Bash", { command: "ls" }), { command: "ls" });
    firstWalk.release();
    await fresh.finish("shell-2");
    await fresh.finish("shell-1");
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.mode, batch.attributed?.attribution])).toEqual([["log", "unattributed"]]);
    expect(fresh.observedDigest("src/a.py")).toBe(createHash("sha256").update("x = 22\n").digest("hex"));
  });

  // A file whose times moved past the shared observations' sight of it is a fresh session's baseline at its first walk,
  // as before, though a command runs.
  it("takes a file another program changed before a fresh session as that session's baseline at its first walk, while a command runs", async () => {
    const observations: SourceObservationCache = new Map();
    const { root, path } = await quietAfterEdit(observations);
    await writeFile(path, "x = 3\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const fresh = createBridge(root, auditor(auditGeneratedEdits), { observations });
    await fresh.openWorkspace("session-2");
    await fresh.begin("shell-1", effectOf("Bash", { command: "sleep 60" }), { command: "sleep 60" });
    await fresh.finish("shell-1");
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    expect(fresh.observedDigest("src/a.py")).toBe(createHash("sha256").update("x = 3\n").digest("hex"));
  });

  it("delivers committed full-file snapshots in deterministic batches", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "before\n");
    await writeFile(join(root, "src", "b.rs"), "fn before() {}\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));

    await bridge.openWorkspace("session-1");
    await bridge.begin("call-1", effectOf("write", { path: ["src/b.rs", "src/a.py"] }), { path: ["src/b.rs", "src/a.py"] });
    await writeFile(join(root, "src", "a.py"), "after\n");
    await writeFile(join(root, "src", "b.rs"), "fn after() {}\n");
    await bridge.finish("call-1");
    await bridge.close();

    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", {
      revision: 1,
      checkpoints: ["edit", "function"],
      edits: [
        { path: "src/a.py", language: "python", previousText: "before\n", generatedText: "after\n" },
        { path: "src/b.rs", language: "rust", previousText: "fn before() {}\n", generatedText: "fn after() {}\n" },
      ],
      attributed: writtenBy("session-1"),
    });
  });

  it("labels React files with the tsx language so the engine selects the JSX grammar", async () => {
    const root = await workspace();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = new CodeRuleBridge(root, auditor(auditGeneratedEdits));

    await bridge.openWorkspace("session-1");
    await bridge.begin("call-1", effectOf("write", { path: ["src/view.tsx", "src/plain.ts"] }), { path: ["src/view.tsx", "src/plain.ts"] });
    await writeFile(join(root, "src", "view.tsx"), "export const View = () => <div />;\n");
    await writeFile(join(root, "src", "plain.ts"), "export const plain = 1;\n");
    await bridge.finish("call-1");
    await bridge.close();

    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", expect.objectContaining({
      edits: [
        { path: "src/plain.ts", language: "typescript", generatedText: "export const plain = 1;\n" },
        { path: "src/view.tsx", language: "tsx", generatedText: "export const View = () => <div />;\n" },
      ],
    }));
  });

  it("labels Blade templates with the blade language, not php, suffix-only basenames by their extname, and an unlisted name as text", async () => {
    const root = await workspace();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = new CodeRuleBridge(root, auditor(auditGeneratedEdits));

    await bridge.openWorkspace("session-1");
    await bridge.begin("call-1", effectOf("write", { path: ["src/page.blade.php", "src/Kernel.php", "src/.blade.php", "src/.php"] }), { path: ["src/page.blade.php", "src/Kernel.php", "src/.blade.php", "src/.php"] });
    await writeFile(join(root, "src", "page.blade.php"), "{{ $title }}\n");
    await writeFile(join(root, "src", "Kernel.php"), "<?php\necho 1;\n");
    await writeFile(join(root, "src", ".blade.php"), "<?php\necho 2;\n");
    await writeFile(join(root, "src", ".php"), "<?php\necho 3;\n");
    await bridge.finish("call-1");
    await bridge.close();

    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", expect.objectContaining({
      edits: [
        { path: "src/.blade.php", language: "php", generatedText: "<?php\necho 2;\n" },
        { path: "src/.php", language: "text", generatedText: "<?php\necho 3;\n" },
        { path: "src/Kernel.php", language: "php", generatedText: "<?php\necho 1;\n" },
        { path: "src/page.blade.php", language: "blade", generatedText: "{{ $title }}\n" },
      ],
    }));
  });

  it("classifies benchmark dialects by the same basename suffix rule as the bridge", () => {
    expect(codeRuleDialectForPath("src/page.blade.php")).toBe("blade");
    expect(codeRuleDialectForPath("src/Page.Blade.PHP")).toBe("blade");
    expect(codeRuleDialectForPath("src/.blade.php")).toBe("php");
    expect(codeRuleDialectForPath("src/.php")).toBeUndefined();
  });

  it("does not consume revisions for failed, unsupported, or no-op transactions", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "before\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));

    await bridge.openWorkspace("session-1");
    // The baseline walk, and the pass that follows it, end before the first call: one still running once the failed call
    // has answered finds the file that call wrote, stamped while it ran, and audits it as the session's change. What this
    // test pins is that no call's own result is audited but the committed one's.
    await bridge.checkpoint("turn");
    await bridge.begin("failed", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(join(root, "src", "a.py"), "failed\n");
    await bridge.finish("failed", true);
    await bridge.begin("unsupported", effectOf("read", { path: "src/a.py" }), { path: "src/a.py" });
    await bridge.finish("unsupported");
    await bridge.begin("noop", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(join(root, "src", "a.py"), "failed\n");
    await bridge.finish("noop");
    await bridge.begin("committed", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(join(root, "src", "a.py"), "after\n");
    await bridge.finish("committed");

    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", expect.objectContaining({ revision: 1, edits: [expect.objectContaining({ path: "src/a.py", generatedText: "after\n" })] }));
  });

  it("discovers shell changes without treating scope changes or identical rewrites as edits", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "before\n");
    await awaitClockAfter(join(root, "src", "a.py"));
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const onRevision = vi.fn();
    let enabled = false;
    const bridge = createBridge(root, {
      ...auditor(auditGeneratedEdits), acceptsPath: () => enabled,
    }, { onRevision });

    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    enabled = true;
    await bridge.checkpoint("final");
    expect(auditGeneratedEdits).not.toHaveBeenCalled();

    await bridge.begin("shell-1", effectOf("Bash", { command: "./write.sh &" }), { command: "./write.sh &" });
    await writeFile(join(root, "src", "a.py"), "after\n");
    await bridge.checkpoint("final");
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    // Rewriting identical bytes changes the stamp but not the source.
    const rewrite = holdDiscovery("directories", root);
    const { pass } = await requestDiscovery(bridge, rewrite);
    await writeFile(join(root, "src", "a.py"), "after\n");
    rewrite.release();
    await pass;
    await bridge.checkpoint("turn");

    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", expect.objectContaining({
      revision: 1,
      checkpoints: ["final"],
      edits: [expect.objectContaining({ path: "src/a.py", previousReadError: expect.any(String), generatedText: "after\n" })],
    }));
    expect(onRevision).toHaveBeenCalledWith("session-1", 1, ["src/a.py"]);
    await expect(bridge.finish("shell-1")).resolves.toEqual([]);
  });

  it("opens the workspace before the baseline walk and publishes the walk once settled", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "before\n");
    const observations: SourceObservationCache = new Map();
    const bridge = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { observations });

    const baseline = holdDiscovery("reads", join(root, "src", "a.py"));
    await bridge.openWorkspace("session-1");
    await baseline.entered;
    expect(observations.size).toBe(0);
    baseline.release();

    await bridge.settleWalk();
    expect([...observations.get(root)?.keys() ?? []]).toEqual(["src/a.py"]);
    expect(observations.get(root)?.get("src/a.py")).toMatchObject({ language: "python", digest: expect.any(String), stamp: expect.any(String) });
  });

  it("still discovers sources changed between sessions that share baseline observations", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "before\n");
    await writeFile(join(root, "src", "b.py"), "stable\n");
    // A stamp from the same tick as the first walk is racy and would be re-read, so let the clock pass it.
    await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "b.py"));
    const observations: SourceObservationCache = new Map();
    const first = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { observations });
    await first.openWorkspace("session-1");
    await first.settleWalk();
    expect(observations.get(root)?.get("src/b.py")?.digest).toBeDefined();
    const shared = new Map(observations.get(root));
    await first.close();

    await writeFile(join(root, "src", "a.py"), "after\n");
    await awaitClockAfter(join(root, "src", "a.py"));
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const second = createBridge(root, auditor(auditGeneratedEdits), { observations });
    const unchangedRead = holdDiscovery("reads", join(root, "src", "b.py"));
    await second.openWorkspace("session-2");
    // The second baseline reuses b.py's digest by stamp and re-reads only the changed a.py.
    await second.settleWalk();
    expect(observations.get(root)?.get("src/a.py")?.digest).not.toBe(shared.get("src/a.py")?.digest);
    expect(observations.get(root)?.get("src/b.py")).toEqual(shared.get("src/b.py"));
    expect(unchangedRead.started).toBe(false);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();

    await shell(second, () => writeFile(join(root, "src", "a.py"), "after again\n"));
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-2", expect.objectContaining({
      edits: [expect.objectContaining({ path: "src/a.py", previousReadError: expect.any(String), generatedText: "after again\n" })],
    }));
  });

  it("keeps one observation of an unchanged source for all the sessions that share baseline observations", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "read.py"), "stable\n");
    await writeFile(join(root, "src", "skipped.py"), "stable\n");
    await awaitClockAfter(join(root, "src", "read.py"), join(root, "src", "skipped.py"));
    const observations: SourceObservationCache = new Map();
    // A source no rule reads is observed by its stamp alone.
    const open = async (sessionId: string): Promise<void> => {
      const bridge = createBridge(root, {
        ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))),
        acceptsPath: path => path !== "src/skipped.py",
      }, { observations });
      await bridge.openWorkspace(sessionId);
      // The baseline walk publishes what it observed as it is applied, however long it takes on a busy machine.
      await bridge.settleWalk();
    };
    await open("session-1");
    expect(observations.get(root)?.get("src/read.py")?.digest).toBeDefined();
    const first = observations.get(root)!;
    await open("session-2");
    expect(observations.get(root)).not.toBe(first);
    // Each live session keeps a baseline of every source of its checkout, so a copy each would cost a whole checkout's
    // observations a session.
    expect(observations.get(root)?.get("src/read.py")).toBe(first.get("src/read.py"));
    expect(observations.get(root)?.get("src/skipped.py")).toBe(first.get("src/skipped.py"));
  });

  it("costs each session a table of the shared observations, not copies of them or of their paths", { timeout: 60_000 }, async () => {
    const root = await workspace();
    const files = 2_000;
    // Names of about 165 characters: a path string of a session's own then costs more than the session's table, so a
    // session that keys its table by the walk's own path strings fails the bound by a wide margin.
    const name = (index: number): string => `module_${index}_${"x".repeat(150)}.py`;
    for (let index = 0; index < files; index += 1) await writeFile(join(root, "src", name(index)), "stable\n");
    await awaitClockAfter(join(root, "src", name(files - 1)));
    const observations: SourceObservationCache = new Map();
    const open = async (sessionId: string): Promise<void> => {
      const published = observations.get(root);
      const bridge = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { observations });
      await bridge.openWorkspace(sessionId);
      await vi.waitFor(() => expect(observations.get(root)).not.toBe(published), { timeout: 20_000 });
      // The walk that follows a baseline has finished too: nothing a walk holds while it runs is counted.
      await bridge.checkpoint("turn");
    };
    // The first sessions read every source and pay for the compiled code.
    await open("session-1");
    await open("session-2");
    const before = await heapInUse();
    const sessions = 5;
    for (let index = 0; index < sessions; index += 1) await open(`session-${index + 3}`);
    // Each session's tables hold 60 to 69 bytes a source. A path string of its own brings that to about 250, and an
    // observation of its own, which "keeps one observation of an unchanged source" also catches, to about 195.
    expect((await heapInUse() - before) / sessions / files).toBeLessThan(105);
  });

  it("abandons the baseline walk of an interrupted session", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "before\n");
    const observations: SourceObservationCache = new Map();
    const bridge = new CodeRuleBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), { observations });

    await bridge.openWorkspace("session-1");
    bridge.interrupt();
    await bridge.close();

    expect(observations.size).toBe(0);
  });

  it("closes mid-walk with no Git it started still running in the folder, which can then be removed at once", async () => {
    // The daemon's one HEAD reader asks Git once per process where Git's configuration files are (`git var`), a Git no
    // session owns: asked here first, in another repository, so the Git held below is one the session started.
    const other = await workspace();
    git(other, "init", "--quiet");
    await readGitHead(other);
    const root = await workspace();
    git(root, "init", "--quiet");
    const bridge = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), {
      onIgnoreRulesChanged: () => undefined,
    });

    // The ignore rules ask Git for their exclude files and the baseline walk reads HEAD, neither waited for by the open.
    // That Git answers in milliseconds, often before the open returns, so the session's first Git runs here until it is
    // ended, and the close meets it running.
    heldGit.reads = 1;
    const heldStarted = new Promise<void>(resolve => { heldGit.started = resolve; });
    await bridge.openWorkspace("session-1");
    await heldStarted;
    expect(runningIn(root)).not.toEqual([]);
    await bridge.close();

    expect(runningIn(root)).toEqual([]);
    // One try: on Windows a process still running in the folder keeps it from being removed.
    await removeFolder(root, { retry: false });
  });

  it("reopens with no Git the earlier session started still running in the folder", async () => {
    // The daemon's one HEAD reader asks Git once per process where Git's configuration files are (`git var`): asked
    // here first, in another repository, so the Git held below is the first session's own HEAD read.
    const other = await workspace();
    git(other, "init", "--quiet");
    await readGitHead(other);
    const root = await workspace();
    git(root, "init", "--quiet");
    const bridge = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
    // The first session's walk reads HEAD first, through a Git that runs until it is ended. The read looks at Git's own
    // files before it starts that Git, so the Git starts a moment after the open returns.
    heldGit.reads = 1;
    const heldStarted = new Promise<void>(resolve => { heldGit.started = resolve; });
    await bridge.openWorkspace("session-1");
    await heldStarted;
    const first = runningIn(root);
    expect(first).not.toEqual([]);

    await bridge.openWorkspace("session-2");
    // The second session's own Git may still run; none of the first session's does.
    expect(runningIn(root).filter(entry => first.includes(entry))).toEqual([]);
  });

  it("sends a deletion with its preimage instead of an unreadable workspace scan", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "before\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));

    await bridge.openWorkspace("session-1");
    await bridge.begin("delete", effectOf("edit", { path: "src/a.py" }), { path: "src/a.py" });
    await rm(join(root, "src", "a.py"));
    await bridge.finish("delete");

    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", {
      revision: 1,
      checkpoints: ["edit", "function"],
      edits: [{ path: "src/a.py", language: "python", previousText: "before\n", deleted: true }],
      attributed: writtenBy("session-1"),
    });
  });

  it("reports a failed preimage capture instead of treating it as a new file", async () => {
    const root = await workspace();
    await mkdir(join(root, "src", "a.py"));
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));

    await bridge.openWorkspace("session-1");
    await bridge.begin("replace", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await removeFolder(join(root, "src", "a.py"));
    await writeFile(join(root, "src", "a.py"), "after\n");
    await bridge.finish("replace");
    expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", expect.objectContaining({ edits: [expect.objectContaining({ path: "src/a.py", previousReadError: expect.any(String), generatedText: "after\n" })] }));
  });

  it("audits a write outside the session folder and never reports it deleted by a later walk of the folder", async () => {
    const base = await workspace();
    const session = join(base, "session");
    const sibling = join(base, "sibling");
    await mkdir(join(session, "src"), { recursive: true });
    await mkdir(sibling);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(session, {
      ...auditor(auditGeneratedEdits),
      sourceRoot: path => resolve(session, path).startsWith(`${sibling}${sep}`) ? sibling : session,
    });

    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.begin("call-1", effectOf("write", { path: join(sibling, "x.py") }), { path: join(sibling, "x.py") });
    await writeFile(join(sibling, "x.py"), "after\n");
    await bridge.finish("call-1");
    // The walk covers the session folder only; the sibling file it never sees is not a deletion.
    await bridge.checkpoint("turn");
    await bridge.checkpoint("final");

    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "../sibling/x.py", language: "python", generatedText: "after\n" },
    ]);
  });

  it("does not read a file the auditor finds no owner for", async () => {
    const root = await workspace();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    // The owner can change between `acceptsPath` and the read; no owner must never mean "the session folder".
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), sourceRoot: () => undefined });

    await bridge.openWorkspace("session-1");
    await bridge.begin("call-1", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(join(root, "src", "a.py"), "after\n");
    await bridge.finish("call-1");

    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([]);
  });

  // A session suspended while a tool call waited is opened again by that call's result, and the call is begun again
  // once the evaluator is open. The reopened session's first walk could read the call's edit before that, as another
  // writer's change (Log mode), so the edit was read twice and the call's steer could miss the next answer.
  it("leaves the files of a call the ledger held open out of the reopened session's first walk, for the call's own check", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    const first = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await first.openWorkspace("session-1");
    await first.checkpoint("turn");
    // The session's own edit, so the suspension holds the file as the session's, then a call that waits on a person.
    await first.begin("edit-0", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(path, "mine\n");
    await first.finish("edit-0");
    const preimages = await first.begin("edit-1", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    const resume = await first.walkResume();
    await first.close();
    // The call's write lands while the session is closed.
    await writeFile(path, "mine\nlater\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const second = createBridge(root, auditor(auditGeneratedEdits), {
      ...(resume === undefined ? {} : { resume }),
      heldCalls: [{ toolCallId: "edit-1", paths: ["src/a.py"], preimages }],
    });
    await second.openWorkspace("session-1");
    await second.checkpoint("turn");
    await second.begin("edit-1", effectOf("write", { paths: ["src/a.py"] }), { paths: ["src/a.py"] }, preimages);
    await second.finish("edit-1");

    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => ({ mode: batch.mode ?? "session", edits: batch.edits }))).toEqual([
      { mode: "session", edits: [{ path: "src/a.py", language: "python", previousText: "mine\n", generatedText: "mine\nlater\n" }] },
    ]);
  });

  // The open session holds a source as its own until the text budget drops its text. A source held before a suspension
  // stayed held after the budget dropped its text: another writer's change to it was checked as the open session would
  // not have, and every later suspension carried it on.
  it("lets go of a source held before a suspension once the session's text budget drops its text, as the open session does", async () => {
    const root = await workspace();
    const [held, other] = [join(root, "src", "a.py"), join(root, "src", "b.py")];
    await writeFile(held, "before\n");
    const first = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await first.openWorkspace("session-1");
    await first.checkpoint("turn");
    await first.begin("edit-0", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(held, "mine\n");
    await first.finish("edit-0");
    const resume = await first.walkResume();
    await first.close();
    expect([...resume?.held.keys() ?? []]).toEqual(["src/a.py"]);
    // Room for the five bytes of a.py's text, read back as the session opens again, and not for b.py's nine as well.
    const second = createBridge(root, auditor(async (_sessionId, batch) => response(batch)), {
      ...(resume === undefined ? {} : { resume }),
      sessionTextBytes: 8,
    });
    await second.openWorkspace("session-1");
    await second.checkpoint("turn");
    await second.begin("edit-1", effectOf("write", { path: "src/b.py" }), { path: "src/b.py" });
    await writeFile(other, "mine too\n");
    await second.finish("edit-1");

    expect([...(await second.walkResume())?.held.keys() ?? []]).toEqual([]);
  });

  // Held on after the budget dropped its text, a source was compared at the next open with what was last observed of it,
  // so that open's first walk read no text of it: the agent's next shell write there was measured from nothing, where
  // a session opened fresh measures it from the text the agent left.
  it("measures the agent's shell write to a source the budget let go of from the text it left there, at a later open too", async () => {
    const root = await workspace();
    const [held, other] = [join(root, "src", "a.py"), join(root, "src", "b.py")];
    await writeFile(held, "before\n");
    git(root, "init", "--quiet");
    git(root, "config", "core.autocrlf", "false");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "seed");
    const first = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await first.openWorkspace("session-1");
    await first.checkpoint("turn");
    await first.begin("edit-0", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(held, "mine\n");
    await first.finish("edit-0");
    const quiet = await first.walkResume();
    await first.close();
    // Room for the five bytes of a.py's text or the nine of b.py's, not both: b.py's edit drops a.py's text.
    const second = createBridge(root, auditor(async (_sessionId, batch) => response(batch)), { ...(quiet === undefined ? {} : { resume: quiet }), sessionTextBytes: 12 });
    await second.openWorkspace("session-1");
    await second.checkpoint("turn");
    await second.begin("edit-1", effectOf("write", { path: "src/b.py" }), { path: "src/b.py" });
    await writeFile(other, "mine too\n");
    await second.finish("edit-1");
    const quietAgain = await second.walkResume();
    await second.close();
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const third = createBridge(root, auditor(auditGeneratedEdits), { ...(quietAgain === undefined ? {} : { resume: quietAgain }), sessionTextBytes: 12 });
    await third.openWorkspace("session-1");
    await third.checkpoint("turn");
    await shell(third, async () => await writeFile(held, "mine\nmore\n"));

    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => ({ mode: batch.mode ?? "session", ...edit })))).toEqual([
      { mode: "session", path: "src/a.py", language: "python", previousText: "mine\n", generatedText: "mine\nmore\n" },
    ]);
  });
});
