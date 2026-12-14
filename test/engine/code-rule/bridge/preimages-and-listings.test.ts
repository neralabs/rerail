import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, mkdir, realpath, rename, utimes, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { checkAtResult, CodeRuleBridge, ledgerPreimage, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { fileStamp } from "../../../../src/engine/file-stamp.js";
import { linkFolder } from "../../../support/platform/links.js";
import { removeFolder, runningIn } from "../../../support/platform/remove-folder.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { asyncGitCalls, decodedReads, discovery, listings } from "./support/bridge-mocks.js";
import { atMost, auditor, awaitClockAfter, changedCheckouts, commitAll, createBridge, directories, firstSightEdits, git, holdDiscovery, holdListingsAgain, holdNextListingAgain, ledgerForms, LISTING_AGAIN_WAIT_MS, LISTINGS_AGAIN_AT_ONCE, mostHoldingSlots, opened, passes, readEnded, registerBridgeCleanup, releases, response, settled, shell, windowsShortName, withoutSlotWaits, workspace, writtenBy } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

describe("CodeRuleBridge", () => {
  it("checks at the result a call that edits named files or runs a command, and nothing else", () => {
    expect(checkAtResult({ kind: "edit", files: ["/repo/src/a.py"] })).toBe("edit");
    expect(checkAtResult({ kind: "edit", files: [] })).toBeUndefined();
    expect(checkAtResult({ kind: "command", command: "ls", shell: "posix", background: false })).toBe("command");
    expect(checkAtResult({ kind: "command", command: "./write.sh &", shell: "powershell", background: true })).toBe("command");
    expect(checkAtResult({ kind: "read" })).toBeUndefined();
    expect(checkAtResult({ kind: "dispatch" })).toBeUndefined();
    expect(checkAtResult({ kind: "other" })).toBeUndefined();
  });

  it("captures and completes an edit while a repository audit remains pending", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    const entered = Promise.withResolvers<void>();
    const release = Promise.withResolvers<readonly string[]>();
    releases.push(() => release.resolve(["audit-run"]));
    const bridge = createBridge(root, {
      ...auditor(async (_sessionId, batch) => response(batch)),
      audit: async () => {
        entered.resolve();
        return await release.promise;
      },
    });
    await bridge.openWorkspace("session-1");
    let auditCompleted = false;
    const audit = bridge.audit({ scope: "repository", mode: "log" }).then(result => {
      auditCompleted = true;
      return result;
    });
    await entered.promise;
    const capture = bridge.begin("edit-1", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    try {
      await expect(capture).resolves.toEqual({ "src/a.py": { text: "before\n" } });
      await writeFile(path, "after\n");
      await expect(bridge.finish("edit-1")).resolves.toEqual([
        expect.objectContaining({ revision: 1, disposition: "continue" }),
      ]);
      expect(auditCompleted).toBe(false);
    } finally {
      release.resolve(["audit-run"]);
      await capture;
      await audit;
    }
  });

  it("captures only the digest and size of a secret-like file as its preimage, never its text", async () => {
    const root = await workspace();
    const text = "TOKEN = 'sk-live-0123456789'\n";
    await writeFile(join(root, "src", "secrets.py"), text);
    await writeFile(join(root, "src", "a.py"), "before\n");
    const bridge = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await bridge.openWorkspace("session-1");
    await expect(bridge.begin("edit-1", effectOf("write", { path: ["src/secrets.py", "src/a.py"] }), { path: ["src/secrets.py", "src/a.py"] })).resolves.toEqual({
      "src/secrets.py": { withheld: { sha256: createHash("sha256").update(text).digest("hex"), bytes: Buffer.byteLength(text) } },
      "src/a.py": { text: "before\n" },
    });
  });

  it("reads a call begun with nothing captured, as from a ledger, whole, as nothing it holds gives its file's earlier text", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    // The session's first walk has run, so what it read of the file comes before the calls' sightings, not after them.
    await bridge.checkpoint("turn");
    await bridge.begin("edit-1", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(path, "middle\n");
    await bridge.finish("edit-1");
    // The session last saw the file as the call before left it, but another write may have come since: no "before" is
    // certain without the call's own text edits, so the rules read the whole text it left.
    await expect(bridge.begin("edit-2", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" }, {})).resolves.toEqual({});
    await writeFile(path, "after\n");
    await bridge.finish("edit-2");
    expect(auditGeneratedEdits.mock.calls.at(-1)?.[1].edits).toEqual([
      { path: "src/a.py", language: "python", previousReadError: "Original source was not captured for this tool call", generatedText: "after\n" },
    ]);
  });

  // A link to a folder named like one holding secrets leads to the same files: `conf/config.py`, with `conf` a link (a
  // junction on Windows) to `.aws`, is `.aws/config.py`, and so is `src/../conf/config.py`. The session ledger in the
  // checkout holds only the file's digest, as for a direct edit, and never its text; the session keeps the text, so
  // `rewind` can still put the file back. No secret pattern matches the text, so only where the file is withholds it.
  it("records only the digest of a file a link to a secret-like folder leads to, while the session keeps its text", async () => {
    const root = await workspace();
    const text = "REGION = 'eu-west-1'\n";
    expect(ledgerPreimage({ text })).toEqual({ text });
    await mkdir(join(root, ".aws"));
    await writeFile(join(root, ".aws", "config.py"), text);
    linkFolder(".aws", join(root, "conf"));
    linkFolder(join("..", ".aws"), join(root, "src", "keys"));
    const bridge = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await bridge.openWorkspace("session-1");
    const captured = await bridge.begin("edit-1", effectOf("write", { path: ["conf/config.py", "src/keys/config.py", "src/../conf/config.py"] }), { path: ["conf/config.py", "src/keys/config.py", "src/../conf/config.py"] });
    const withheld = { withheld: { sha256: createHash("sha256").update(text).digest("hex"), bytes: Buffer.byteLength(text) } };
    expect(ledgerForms(captured)).toEqual({ "conf/config.py": withheld, "src/keys/config.py": withheld });
    expect(Object.values(captured).map(preimage => preimage.text)).toEqual([text, text]);
  });

  // A spelling named like one holding secrets keeps only the digest wherever it leads: `.aws/config.py`, with `.aws` a
  // link (a junction on Windows) to an ordinary folder, is still judged by its spelling.
  it("captures only the digest of a file spelled through a folder named like one holding secrets that links to an ordinary one", async () => {
    const root = await workspace();
    const text = "REGION = 'eu-west-1'\n";
    await mkdir(join(root, "plain"));
    await writeFile(join(root, "plain", "config.py"), text);
    linkFolder("plain", join(root, ".aws"));
    const bridge = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await bridge.openWorkspace("session-1");
    await expect(bridge.begin("edit-1", effectOf("write", { path: ".aws/config.py" }), { path: ".aws/config.py" })).resolves.toEqual({
      ".aws/config.py": { withheld: { sha256: createHash("sha256").update(text).digest("hex"), bytes: Buffer.byteLength(text) } },
    });
  });

  // Where a file really is is judged from the checkout that owns it, as its spelling is: a checkout that itself sits in a
  // folder named like one holding secrets (`.docker/app`) keeps the text of its ordinary files.
  it("captures the text of an ordinary file in a checkout that sits in a folder named like one holding secrets", async () => {
    const root = join(await workspace(), ".docker", "app");
    await mkdir(join(root, "src"), { recursive: true });
    await writeFile(join(root, "src", "a.py"), "x = 1\n");
    const bridge = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await bridge.openWorkspace("session-1");
    await expect(bridge.begin("edit-1", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" })).resolves.toEqual({ "src/a.py": { text: "x = 1\n" } });
  });

  // Windows opens a folder by its 8.3 short name too (`AWS~1` for `.aws`), which no name check knows.
  it("records only the digest of a file in a secret-like folder named by its Windows short name", async ({ skip }) => {
    skip(process.platform !== "win32", "only Windows gives a folder a short name");
    const root = await workspace();
    const text = "REGION = 'eu-west-1'\n";
    expect(ledgerPreimage({ text })).toEqual({ text });
    await mkdir(join(root, ".aws"));
    await writeFile(join(root, ".aws", "config.py"), text);
    const short = windowsShortName(root, ".aws");
    if (short === undefined) return skip("this volume makes no short names");
    const bridge = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await bridge.openWorkspace("session-1");
    const captured = await bridge.begin("edit-1", effectOf("write", { path: `${short}/config.py` }), { path: `${short}/config.py` });
    expect(ledgerForms(captured)).toEqual({
      [`${short}/config.py`]: { withheld: { sha256: createHash("sha256").update(text).digest("hex"), bytes: Buffer.byteLength(text) } },
    });
  });

  // A file named like one holding secrets has a short name of its own (`WP-CON~1.PHP` for `wp-config.php`), which no
  // name check knows either, with no link and no secret-like folder on the way.
  it("records only the digest of a file named like one holding secrets, opened by its Windows short name", async ({ skip }) => {
    skip(process.platform !== "win32", "only Windows gives a file a short name");
    const root = await workspace();
    const text = "<?php $region = 'eu-west-1';\n";
    expect(ledgerPreimage({ text })).toEqual({ text });
    await writeFile(join(root, "src", "wp-config.php"), text);
    const short = windowsShortName(join(root, "src"), "wp-config.php");
    if (short === undefined) return skip("this volume makes no short names");
    const bridge = createBridge(root, auditor(async (_sessionId, batch) => response(batch)));
    await bridge.openWorkspace("session-1");
    const captured = await bridge.begin("edit-1", effectOf("write", { path: `src/${short}` }), { path: `src/${short}` });
    expect(ledgerForms(captured)).toEqual({
      [`src/${short}`]: { withheld: { sha256: createHash("sha256").update(text).digest("hex"), bytes: Buffer.byteLength(text) } },
    });
  });

  it("opens and checks tool edits while a stale baseline read is stalled", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    await writeFile(join(root, "src", "untouched.py"), "existing\n");
    await awaitClockAfter(path, join(root, "src", "untouched.py"));
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    // Hold bytes already read from disk, not the tool's later preimage/postimage reads.
    const baseline = holdDiscovery("reads", path);
    let opened = false;
    const opening = bridge.openWorkspace("session-1").then(() => { opened = true; });
    await baseline.entered;
    await vi.waitFor(() => expect(opened).toBe(true));
    await opening;

    await expect(bridge.begin("edit-1", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" })).resolves.toEqual({
      "src/a.py": { text: "before\n" },
    });
    await writeFile(path, "tool edit\n");
    await expect(bridge.finish("edit-1")).resolves.toEqual([response({ revision: 1, checkpoints: [], edits: [] })]);
    expect(auditGeneratedEdits.mock.calls).toEqual([["session-1", {
      revision: 1,
      checkpoints: ["edit", "function"],
      edits: [{ path: "src/a.py", language: "python", previousText: "before\n", generatedText: "tool edit\n" }],
      attributed: writtenBy("session-1"),
    }]]);

    // A turn checkpoint waits for the walk instead of reporting partial coverage.
    const turn = bridge.checkpoint("turn");
    passes.push(turn.catch(() => undefined));
    expect(await settled(turn)).toBe(false);
    baseline.release();
    await expect(turn).resolves.toEqual({ revision: 1, disposition: "continue", violations: [], failures: [] });
    // A complete reconciliation must neither replay stale baseline bytes nor emit untouched code.
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);

    await writeFile(path, "external edit\n");
    await bridge.checkpoint("final");
    expect(auditGeneratedEdits.mock.calls).toEqual([
      ["session-1", {
        revision: 1,
        checkpoints: ["edit", "function"],
        edits: [{ path: "src/a.py", language: "python", previousText: "before\n", generatedText: "tool edit\n" }],
        attributed: writtenBy("session-1"),
      }],
      // Made while no call of the session ran, the external edit is no agent's: audited once in Log, as unattributed,
      // from the text the tool edit left.
      ["session-1", {
        revision: 2,
        checkpoints: ["final"],
        mode: "log",
        edits: [{ path: "src/a.py", language: "python", previousText: "tool edit\n", generatedText: "external edit\n" }],
        attributed: { attribution: "unattributed", logReason: "unattributed" },
      }],
    ]);
  });

  it("reconciles shell writes at a command tool boundary before its result returns", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "transaction.fetch_value('SELECT 1')\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    expect(auditGeneratedEdits).not.toHaveBeenCalled();

    await expect(bridge.begin("shell-1", effectOf("shell", { command: "python3 -c \"...write_text(...)\"" }), { command: "python3 -c \"...write_text(...)\"" })).resolves.toEqual({});
    await writeFile(path, "cursor.execute('SELECT 1')\n");
    await expect(bridge.finish("shell-1")).resolves.toEqual([expect.objectContaining({ revision: 1, disposition: "continue" })]);
    expect(auditGeneratedEdits.mock.calls).toEqual([["session-1", {
      revision: 1,
      checkpoints: ["edit", "function"],
      edits: [{
        path: "src/a.py", language: "python",
        previousReadError: "Source changed outside a tool with a captured preimage", generatedText: "cursor.execute('SELECT 1')\n",
      }],
      attributed: writtenBy("session-1"),
    }]]);

    // A read-only command and a read tool find nothing new.
    await bridge.begin("shell-2", effectOf("shell", { command: "sed -n '1,200p' src/a.py" }), { command: "sed -n '1,200p' src/a.py" });
    await expect(bridge.finish("shell-2")).resolves.toEqual([]);
    await bridge.begin("read-1", effectOf("read", { path: "src/a.py" }), { path: "src/a.py" });
    await expect(bridge.finish("read-1")).resolves.toEqual([]);
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);

    // A failing command may still have written before it failed.
    await bridge.begin("shell-3", effectOf("Bash", { command: "python3 write_then_crash.py" }), { command: "python3 write_then_crash.py" });
    await writeFile(path, "cursor.execute('SELECT 2')\n");
    await expect(bridge.finish("shell-3", true)).resolves.toEqual([expect.objectContaining({ revision: 2 })]);
    expect(auditGeneratedEdits).toHaveBeenLastCalledWith("session-1", expect.objectContaining({
      revision: 2,
      edits: [expect.objectContaining({ path: "src/a.py", generatedText: "cursor.execute('SELECT 2')\n" })],
    }));
  });

  it("gives a shell write the preimage the session or Git holds, including its first sight of a file Git does not hold", async () => {
    const root = await workspace();
    const clean = join(root, "src", "clean.py");
    const dirty = join(root, "src", "dirty.py");
    await writeFile(clean, "one\n");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    // Changed before the session and never staged: neither the index nor HEAD holds what the session first saw.
    await writeFile(dirty, "uncommitted\n");
    await awaitClockAfter(clean, dirty);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");

    // The session's first sight of a file Git does not hold is kept, so a shell write to it counts only its own lines.
    await bridge.begin("shell-1", effectOf("shell", { command: "./rewrite.sh" }), { command: "./rewrite.sh" });
    await writeFile(clean, "one\ntwo\n");
    await writeFile(dirty, "uncommitted\nmore\n");
    await bridge.finish("shell-1");
    expect(auditGeneratedEdits.mock.calls.at(-1)?.[1].edits).toEqual([
      { path: "src/clean.py", language: "python", previousText: "one\n", generatedText: "one\ntwo\n" },
      { path: "src/dirty.py", language: "python", previousText: "uncommitted\n", generatedText: "uncommitted\nmore\n" },
    ]);

    // The session saw what the first write made of the file, so the next write knows its preimage.
    await bridge.begin("shell-2", effectOf("shell", { command: "./rewrite.sh" }), { command: "./rewrite.sh" });
    await writeFile(dirty, "uncommitted\nmore\nagain\n");
    await bridge.finish("shell-2");
    expect(auditGeneratedEdits.mock.calls.at(-1)?.[1].edits).toEqual([
      { path: "src/dirty.py", language: "python", previousText: "uncommitted\nmore\n", generatedText: "uncommitted\nmore\nagain\n" },
    ]);
  });

  it("gives a shell write to a file untracked before the session the text the session first saw", async () => {
    const root = await workspace();
    const untracked = join(root, "src", "untracked.py");
    await writeFile(join(root, "src", "kept.py"), "kept\n");
    commitAll(root);
    await writeFile(untracked, "draft\n");
    await awaitClockAfter(untracked);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await shell(bridge, () => writeFile(untracked, "draft\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/untracked.py", language: "python", previousText: "draft\n", generatedText: "draft\nmine\n" }],
    ]);
  });

  it("gives the thread back after finding each file's checkout as a walk reads its first sights", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "kept.py"), "kept\n");
    commitAll(root);
    const drafts = Array.from({ length: 12 }, (_, index) => join(root, "src", `draft${index}.py`));
    for (const [index, draft] of drafts.entries()) await writeFile(draft, `draft ${index}\n`);
    await awaitClockAfter(...drafts);
    // Finding a file's checkout can build its rules; the walk itself asks its own view, so these are the reads' asks.
    let located = 0;
    let locatedAtTurn: number | undefined;
    const view = { acceptsPath: () => true, ignoresPath: () => false };
    const acceptsPath = (path: string): boolean => {
      if (!path.includes("draft")) return true;
      located += 1;
      if (located === 1) setImmediate(() => { locatedAtTurn = located; });
      return true;
    };
    const { auditGeneratedEdits } = await opened(root, { walkView: () => view, acceptsPath });
    expect(located).toBeGreaterThanOrEqual(drafts.length);
    // Without the turn, every file of a wave was located before anything else ran: 12.
    expect(locatedAtTurn).toBe(1);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
  });

  it("fails a first-sight read whose checkout cannot be found as the walk's error, never as an unhandled one", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "kept.py"), "kept\n");
    commitAll(root);
    const drafts = [join(root, "src", "draft0.py"), join(root, "src", "draft1.py")];
    for (const draft of drafts) await writeFile(draft, "draft\n");
    await awaitClockAfter(...drafts);
    const view = { acceptsPath: () => true, ignoresPath: () => false };
    const acceptsPath = (path: string): boolean => {
      if (path.includes("draft")) throw new Error("no owner for a draft");
      return true;
    };
    const unhandled: unknown[] = [];
    const note = (reason: unknown): void => { unhandled.push(reason); };
    process.on("unhandledRejection", note);
    try {
      const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
      const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), walkView: () => view, acceptsPath }, { worktreeWalkGapMs: 0 });
      await bridge.openWorkspace("session-1");
      const turn = await bridge.checkpoint("turn");
      expect(turn.failures.map(failure => failure.message).join("; ")).toContain("no owner for a draft");
    } finally {
      process.off("unhandledRejection", note);
    }
    expect(unhandled).toEqual([]);
  });

  it("keeps first-sight text only within its budget, and measures a shell edit past it as before", async () => {
    const root = await workspace();
    const [first, second] = [join(root, "src", "a.py"), join(root, "src", "b.py")];
    await writeFile(first, "old\n");
    await writeFile(second, "old\n");
    commitAll(root);
    await writeFile(first, "aaaa\n");
    await writeFile(second, "bbbb\n");
    await awaitClockAfter(first, second);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits), { firstSightTextBytes: 5 });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await shell(bridge, async () => {
      await writeFile(first, "aaaa\nmine\n");
      await writeFile(second, "bbbb\nmine\n");
    });
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([[
      { path: "src/a.py", language: "python", previousText: "aaaa\n", generatedText: "aaaa\nmine\n" },
      {
        path: "src/b.py", language: "python",
        previousReadError: "Source changed outside a tool with a captured preimage", generatedText: "bbbb\nmine\n",
      },
    ]]);
  });

  it("measures a shell edit from the text a later walk first saw in a folder the baseline could not read", async () => {
    const root = await realpath(await workspace());
    const draft = join(root, "deep", "draft.py");
    await writeFile(join(root, "src", "kept.py"), "kept\n");
    commitAll(root);
    await mkdir(join(root, "deep"));
    await writeFile(draft, "draft\n");
    await awaitClockAfter(draft);
    discovery.directories.set(join(root, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const { bridge, auditGeneratedEdits } = await opened(root);
    // The next walk reads the folder: its first sight of the file.
    await bridge.checkpoint("turn");
    await shell(bridge, () => writeFile(draft, "draft\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "deep/draft.py", language: "python", previousText: "draft\n", generatedText: "draft\nmine\n" }],
    ]);
  });

  it("makes no text of the files a later walk first sees, as its baseline, in a folder the baseline could not read", async () => {
    const root = await realpath(await workspace());
    await mkdir(join(root, "deep"));
    const files = Array.from({ length: 20 }, (_, index) => join(root, "deep", `f${index}.py`));
    await Promise.all(files.map((file, index) => writeFile(file, `x = ${index}\n`)));
    commitAll(root);
    await awaitClockAfter(...files);
    discovery.directories.set(join(root, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    decodedReads.count = 0;
    const { bridge, auditGeneratedEdits } = await opened(root);
    // A later walk reads the folder: its first sight of every file there, none of which can be an edit.
    await bridge.checkpoint("turn");
    expect(decodedReads.count).toBe(0);
    await shell(bridge, () => writeFile(files[0]!, "x = 0\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "deep/f0.py", language: "python", previousText: "x = 0\n", generatedText: "x = 0\nmine\n" }],
    ]);
  });

  it("audits a shell command's writes that its own walk is the first to see, in a folder the baseline could not read", async () => {
    const root = await realpath(await workspace());
    await writeFile(join(root, "src", "kept.py"), "kept\n");
    await mkdir(join(root, "deep"));
    await writeFile(join(root, "deep", "old.py"), "old\n");
    commitAll(root);
    await awaitClockAfter(join(root, "deep", "old.py"));
    // Every walk the session's opening makes fails to list the folder; the command's walk is the first to read it.
    const failing = async () => { throw new Error("EMFILE: too many open files"); };
    discovery.directories.set(join(root, "deep"), Array.from({ length: 20 }, () => failing));
    const { bridge, auditGeneratedEdits } = await opened(root);
    discovery.directories.delete(join(root, "deep"));
    await shell(bridge, async () => {
      await writeFile(join(root, "deep", "old.py"), "old\nviolation\n");
      await writeFile(join(root, "deep", "new.py"), "violation\n");
    });
    const uncaptured = "Source changed during initial discovery without a captured preimage";
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => [batch.edits, batch.mode])).toEqual([[[
      { path: "deep/new.py", language: "python", previousReadError: uncaptured, generatedText: "violation\n" },
      { path: "deep/old.py", language: "python", previousReadError: uncaptured, generatedText: "old\nviolation\n" },
    ], undefined]]);
  });

  it("measures a shell edit from the text of a file a command moved into the session folder, stamped before the session", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "a\n");
    commitAll(root);
    const outside = await workspace();
    await mkdir(join(outside, "pkg"));
    const moved = join(outside, "pkg", "m.py");
    await writeFile(moved, "moved\n");
    await awaitClockAfter(join(root, "src", "a.py"), moved);
    const { bridge, auditGeneratedEdits } = await opened(root);
    // A move keeps the stamps of the files in the folder, so the walk first sees m.py with a stamp from before the session.
    await shell(bridge, () => rename(join(outside, "pkg"), join(root, "src", "pkg")));
    await shell(bridge, () => writeFile(join(root, "src", "pkg", "m.py"), "moved\nmine\n"));
    // Whether the move itself is audited depends on the stamps the platform gives a moved folder: only the edit is pinned.
    expect(auditGeneratedEdits.mock.calls.at(-1)?.[1].edits).toEqual([
      { path: "src/pkg/m.py", language: "python", previousText: "moved\n", generatedText: "moved\nmine\n" },
    ]);
  });

  it("puts in checkpoint's answer once a checkout whose Git did not list the files changed before the session in time, and lists them again off the walks' path", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await awaitClockAfter(dirty);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    // The baseline walk's listing runs past its time limit; the listing asked again answers.
    listings.late.push(root);
    await bridge.openWorkspace("session-1");
    await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({
      failures: [expect.objectContaining({ code: "source-incomplete", message: ".: Git did not list the checkout's changed files in time" })],
    }));
    await bridge.settleListingsAgain();
    expect((await bridge.checkpoint("turn")).failures).toEqual([]);
    // The listing asked again kept the session's first sight of the file.
    await shell(bridge, () => writeFile(dirty, "uncommitted\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/dirty.py", language: "python", previousText: "uncommitted\n", generatedText: "uncommitted\nmine\n" }],
    ]);
  });

  it("checks a shell write at the boundary it reaches while Git does not list the files changed before the session in time", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    const clean = join(root, "src", "clean.py");
    await writeFile(dirty, "committed\n");
    await writeFile(clean, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await awaitClockAfter(dirty);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    // Both listings run past their time limit: the baseline walk's, then the one asked again once that walk is applied,
    // which waits until the shell write has been checked.
    const asked = holdListingsAgain();
    listings.late.push(root);
    listings.lateAgain.push(root);
    await bridge.openWorkspace("session-1");
    expect((await bridge.checkpoint("turn")).failures).toEqual([
      expect.objectContaining({ code: "source-incomplete", message: ".: Git did not list the checkout's changed files in time" }),
    ]);
    // While the listing asked again waits, the walk this shell write asks for checks it within the boundary's wait.
    await shell(bridge, () => writeFile(clean, "committed\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/clean.py", language: "python", previousText: "committed\n", generatedText: "committed\nmine\n" }],
    ]);
    asked.release();
    await bridge.settleListingsAgain();
    // The second late listing enters checkpoint's answer once, and is the last.
    expect((await bridge.checkpoint("turn")).failures).toEqual([expect.objectContaining({
      code: "source-incomplete",
      message: ".: Git did not list the checkout's changed files in time again: a shell edit to a file changed there before the session is checked against Git's text of it, or whole",
    })]);
    expect((await bridge.checkpoint("turn")).failures).toEqual([]);
    expect(listings.calls).toEqual([`walk ${root}`, `again ${root}`]);
  });

  it("puts a checkout whose listing asked again failed in checkpoint's answer once, and its files changed before the session keep no first sight", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await awaitClockAfter(dirty);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    // The baseline walk's listing runs past its time limit; the one asked again fails, as a Git that exits with an error does.
    listings.late.push(root);
    asyncGitCalls.failing = "--modified";
    const answered: string[] = [];
    try {
      await bridge.openWorkspace("session-1");
      answered.push(...(await bridge.checkpoint("turn")).failures.map(failure => failure.message));
      await bridge.settleListingsAgain();
    } finally {
      asyncGitCalls.failing = undefined;
    }
    answered.push(...(await bridge.checkpoint("turn")).failures.map(failure => failure.message));
    // In one answer: the first boundary's after it, or that one beside the late listing when it failed first.
    expect(answered.flatMap(message => message.split("; ")).filter(message => message.includes("asked again"))).toEqual([
      ".: Git could not list the checkout's changed files when asked again: a shell edit to a file changed there before the session is checked against Git's text of it, or whole",
    ]);
    expect((await bridge.checkpoint("turn")).failures).toEqual([]);
  });

  it("asks Git again at the next late listing of a checkout whose listing asked again threw, and puts the throw in checkpoint's answer once", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    const draft = join(root, "deep", "draft.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await mkdir(join(root, "deep"));
    await writeFile(draft, "draft\n");
    await awaitClockAfter(dirty, draft);
    // The baseline walk cannot read `deep`, so the walk after it is the first to see draft.py there and lists it.
    discovery.directories.set(join(root, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits), { discoveryWaitMs: 100 });
    // Both walks' listings run past their time limit. The one asked again after the first walk throws as it starts; the
    // one asked again after the second answers.
    listings.late.push(root, root);
    asyncGitCalls.throwsNext = "--modified";
    const secondWalk = holdDiscovery("reads", draft);
    await bridge.openWorkspace("session-1");
    await secondWalk.entered;
    // Taken while the second walk waits at draft.py.
    const afterThrow = await bridge.checkpoint("turn");
    secondWalk.release();
    await vi.waitFor(async () => expect((await bridge.checkpoint("turn")).failures).toEqual([
      expect.objectContaining({ code: "source-incomplete", message: ".: Git did not list the checkout's changed files in time" }),
    ]), { timeout: 10_000, interval: 20 });
    await bridge.settleListingsAgain();
    await shell(bridge, () => writeFile(draft, "draft\nmine\n"));
    // The shell call's boundary waits 100 ms for its walk; a slower walk is audited once it ends.
    await vi.waitFor(() => expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "deep/draft.py", language: "python", previousText: "draft\n", generatedText: "draft\nmine\n" }],
    ]), { timeout: 10_000, interval: 20 });
    expect(afterThrow.failures).toEqual([expect.objectContaining({
      code: "source-incomplete", message: expect.stringContaining(".: Git could not list the checkout's changed files when asked again: "),
    })]);
  });

  it("puts both in checkpoint's answer: a checkout's listing asked again failed, and a later walk's listing ran late, with no boundary between", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    const draft = join(root, "deep", "draft.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await mkdir(join(root, "deep"));
    await writeFile(draft, "draft\n");
    await awaitClockAfter(dirty, draft);
    // The baseline walk cannot read `deep`, so the walk after it is the first to see draft.py there and lists it.
    discovery.directories.set(join(root, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const bridge = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
    // Both walks' listings run past their time limit. The one asked again after the first fails, as a Git that exits with
    // an error does, while the second walk waits at draft.py.
    listings.late.push(root, root);
    asyncGitCalls.failing = "--modified";
    const secondWalk = holdDiscovery("reads", draft);
    try {
      await bridge.openWorkspace("session-1");
      await secondWalk.entered;
      await bridge.settleListingsAgain();
    } finally {
      asyncGitCalls.failing = undefined;
    }
    secondWalk.release();
    // The first boundary's answer holds what the failure cost the files changed before the session, besides the late listings.
    expect((await bridge.checkpoint("turn")).failures.map(failure => failure.message)).toEqual([
      ".: Git did not list the checkout's changed files in time; .: Git could not list the checkout's changed files when asked again: a shell edit to a file changed there before the session is checked against Git's text of it, or whole",
    ]);
    await bridge.settleListingsAgain();
    expect((await bridge.checkpoint("turn")).failures).toEqual([]);
  });

  it(`asks Git again for the checkouts a walk found late ${LISTINGS_AGAIN_AT_ONCE} at a time, each until it answers, and keeps what it first saw in each`, async () => {
    const { root, checkouts, changed, sourceRoot } = await changedCheckouts(LISTINGS_AGAIN_AT_ONCE + 2);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), sourceRoot });
    // The baseline walk's listing of each checkout runs past its time limit. Each listing asked again answers 50 ms or
    // more after it was asked: a fast Git, slower than a timer of 0 ms.
    listings.late.push(...checkouts);
    listings.delayMs = 50;
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleListingsAgain();
    expect(listings.asked).toHaveLength(checkouts.length);
    // The first ones asked filled every slot at once, and no listing was asked while every slot was held: by a listing
    // asked and not answered yet, and asked less than the wait before. This holds however slow Git is.
    expect(mostHoldingSlots(listings.asked)).toBe(LISTINGS_AGAIN_AT_ONCE - 1);
    // Each asked Git in the order the walk found its checkout late: a slot goes to the listing that has waited longest.
    const walked = listings.calls.filter(call => call.startsWith("walk ")).map(call => call.slice("walk ".length));
    expect(listings.asked.map(listing => listing.checkout)).toEqual(walked);
    await shell(bridge, async () => { await Promise.all(changed.map(path => writeFile(path, "uncommitted\nmine\n"))); });
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([firstSightEdits(root, changed)]);
  });

  it("asks Git again for the checkouts behind slow listings asked again once one has run a second in its slot, keeps what it first saw in them, and hands each slot on once", async () => {
    const { root, checkouts, changed, sourceRoot } = await changedCheckouts(2 * LISTINGS_AGAIN_AT_ONCE + 2);
    // Every walk until the last one below fails to list each checkout's `deep`, so that walk is the first to see a file
    // there and lists each checkout again.
    const deep = checkouts.map(checkout => join(checkout, "deep"));
    await Promise.all(deep.map(async folder => {
      await mkdir(folder);
      await writeFile(join(folder, "d.py"), "d\n");
    }));
    await awaitClockAfter(...deep.map(folder => join(folder, "d.py")));
    const failing = async () => { throw new Error("EMFILE: too many open files"); };
    for (const folder of deep) discovery.directories.set(folder, Array.from({ length: 20 }, () => failing));
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), sourceRoot });
    // The baseline walk's listing of each checkout runs past its time limit. The first listings asked again, one in each
    // slot, wait until the end of the test, as Gits that take long do; the six behind them answer 50 ms or more after
    // they ask.
    listings.late.push(...checkouts);
    const slow = Array.from({ length: LISTINGS_AGAIN_AT_ONCE }, () => holdNextListingAgain());
    listings.delayMs = 50;
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    const held = await Promise.all(slow.map(hold => hold.asked));
    const behind = changed.filter(path => !held.includes(sourceRoot(path)));
    // Each listing behind them reads the file the walk saw first there once a slow one has run a second: without that
    // wait, not before a slow one answered.
    await atMost(Promise.all(behind.map(path => readEnded(path))), 5_000);
    await shell(bridge, async () => { await Promise.all(behind.map(path => writeFile(path, "uncommitted\nmine\n"))); });
    const asked = listings.calls.filter(call => call.startsWith("again"));
    // Released before any check, so a failing run leaves no listing for the tests after it.
    for (const hold of slow) hold.release();
    await bridge.settleListingsAgain();
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([firstSightEdits(root, behind)]);
    expect(asked).toHaveLength(checkouts.length);
    // The four that took the slots the slow ones handed on asked Git once the first slot's wait had run out, and well
    // before a wait twice as long would have.
    const heldAt = listings.asked.slice(0, LISTINGS_AGAIN_AT_ONCE).map(listing => listing.asked);
    for (const { asked: at } of listings.asked.slice(LISTINGS_AGAIN_AT_ONCE, 2 * LISTINGS_AGAIN_AT_ONCE)) {
      expect(at - Math.min(...heldAt)).toBeGreaterThanOrEqual(LISTING_AGAIN_WAIT_MS - 50);
      expect(at - Math.max(...heldAt)).toBeLessThan(2 * LISTING_AGAIN_WAIT_MS - 100);
    }
    // Each of those four held its slot from then until its Git answered, its own wait counted from when it took the
    // slot, not from when it was asked for a second before: the last two asked only once one of the four had answered.
    expect(mostHoldingSlots(listings.asked.slice(LISTINGS_AGAIN_AT_ONCE))).toBe(LISTINGS_AGAIN_AT_ONCE - 1);
    // Each slow listing handed its slot on once, at the wait, and each behind once, at its answer: a later late walk
    // finds the four slots free again, and no more.
    const before = listings.asked.length;
    listings.late.push(...checkouts);
    for (const folder of deep) discovery.directories.delete(folder);
    await bridge.checkpoint("turn");
    await bridge.settleListingsAgain();
    expect(listings.asked).toHaveLength(before + checkouts.length);
    expect(mostHoldingSlots(listings.asked.slice(before))).toBe(LISTINGS_AGAIN_AT_ONCE - 1);
  }, 30_000);

  it("hands the slot of a slow listing asked again on once it has held it a second, and not before", async () => {
    const { root, checkouts, sourceRoot } = await changedCheckouts(LISTINGS_AGAIN_AT_ONCE + 1);
    const bridge = createBridge(root, { ...auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), sourceRoot });
    // The baseline walk's listing of each checkout runs past its time limit. The first listings asked again, one in each
    // slot, wait until the end of the test, as Gits that take long do; the last waits for a slot. Only the test moves the
    // faked timers the slots' waits run on, so a slow machine cannot move them past the second.
    listings.late.push(...checkouts);
    const slow = Array.from({ length: LISTINGS_AGAIN_AT_ONCE }, () => holdNextListingAgain());
    const askedGit = (): number => listings.calls.filter(call => call.startsWith("again ")).length;
    // Resolves at the next turn of the event loop, once what the timers just settled has run its callbacks.
    const nextTurn = async (): Promise<void> => { await new Promise(resolve => setImmediate(resolve)); };
    const asked: number[] = [];
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await Promise.all(slow.map(hold => hold.asked));
      vi.advanceTimersByTime(LISTING_AGAIN_WAIT_MS - 1);
      await nextTurn();
      asked.push(askedGit());
      vi.advanceTimersByTime(1);
      await nextTurn();
      asked.push(askedGit());
    } finally {
      vi.useRealTimers();
    }
    for (const hold of slow) hold.release();
    await bridge.settleListingsAgain();
    // A millisecond before the second, the last still waited for a slot; at the second it took one and asked Git.
    expect(asked).toEqual([LISTINGS_AGAIN_AT_ONCE, LISTINGS_AGAIN_AT_ONCE + 1]);
  });

  it("asks Git for the next checkout once a listing asked again has answered, while an audit holds the bridge's queue", async () => {
    const { root, checkouts, sourceRoot } = await changedCheckouts(LISTINGS_AGAIN_AT_ONCE + 1);
    const audited = Promise.withResolvers<void>();
    const audit = Promise.withResolvers<void>();
    releases.push(audit.resolve);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => {
      audited.resolve();
      await audit.promise;
      return response(batch);
    });
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), sourceRoot });
    // The baseline walk's listing of each checkout runs past its time limit. The listings asked again, one in each slot
    // and one waiting for a slot, wait until an edit's audit holds the bridge's queue. Until then no slot's wait runs
    // out, so only a Git's answer can hand a slot on, however long the edit and its audit take.
    listings.late.push(...checkouts);
    const asking = holdListingsAgain();
    const { edited } = await withoutSlotWaits(async () => {
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await bridge.begin("edit-1", effectOf("write", { path: "src/held.py" }), { path: "src/held.py" });
      await writeFile(join(root, "src", "held.py"), "held\n");
      const finishing = bridge.finish("edit-1");
      await audited.promise;
      expect(listings.asked).toHaveLength(LISTINGS_AGAIN_AT_ONCE);
      asking.release();
      return { edited: finishing };
    });
    // Those in a slot answer, read what they list and wait for the queue to keep it; the last asks Git once one answered.
    await vi.waitFor(() => expect(listings.asked.length).toBeGreaterThan(LISTINGS_AGAIN_AT_ONCE), { timeout: 5_000, interval: 5 }).catch(() => undefined);
    const releasedAt = performance.now();
    audit.resolve();
    await edited;
    await bridge.settleListingsAgain();
    const answered = Math.min(...listings.asked.slice(0, LISTINGS_AGAIN_AT_ONCE).map(listing => listing.answered ?? Infinity));
    expect(listings.asked).toHaveLength(checkouts.length);
    // Asked while the audit still held the queue, as soon as a slot's Git answered, not once the reads and the keep of
    // the listing in that slot were done.
    expect(listings.asked[LISTINGS_AGAIN_AT_ONCE]?.asked).toBeLessThan(releasedAt);
    expect(listings.asked[LISTINGS_AGAIN_AT_ONCE]?.asked).toBeLessThanOrEqual(answered + 100);
  }, 30_000);

  it("asks Git nothing for the listings asked again still waiting for a slot once the session closes, while an audit holds the bridge's queue", async () => {
    // Four listings in the slots and six behind them. No slot's wait runs out before the session closes, so the six
    // still wait for a slot as it closes, however long the edit and its audit take.
    const { root, checkouts, sourceRoot } = await changedCheckouts(2 * LISTINGS_AGAIN_AT_ONCE + 2);
    const audited = Promise.withResolvers<void>();
    const audit = Promise.withResolvers<void>();
    releases.push(audit.resolve);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => {
      audited.resolve();
      await audit.promise;
      return response(batch);
    });
    const bridge = createBridge(root, { ...auditor(auditGeneratedEdits), sourceRoot });
    // The baseline walk's listing of each checkout runs past its time limit. The four listings in the slots wait until the
    // session is closing; each listing asked again answers as a Git its time limit ended, starting none.
    listings.late.push(...checkouts);
    listings.lateAgain.push(...checkouts);
    const slow = Array.from({ length: LISTINGS_AGAIN_AT_ONCE }, () => holdNextListingAgain());
    const { edited, closed, askedAfter } = await withoutSlotWaits(async () => {
      await bridge.openWorkspace("session-1");
      await bridge.checkpoint("turn");
      await Promise.all(slow.map(hold => hold.asked));
      await bridge.begin("edit-1", effectOf("write", { path: "src/held.py" }), { path: "src/held.py" });
      await writeFile(join(root, "src", "held.py"), "held\n");
      const finishing = bridge.finish("edit-1");
      await audited.promise;
      // Only the four in the slots have asked Git: the six behind them still wait for a slot.
      expect(listings.calls.filter(call => call.startsWith("again "))).toHaveLength(LISTINGS_AGAIN_AT_ONCE);
      // The close cancels the session at once, then waits for the audit to leave the bridge's queue before it stops the
      // session's Git reads. Meanwhile the listings in the slots answer and hand their slots on.
      const askedBefore = listings.calls.length;
      const closing = bridge.close();
      for (const hold of slow) hold.release();
      await bridge.settleListingsAgain();
      return { edited: finishing, closed: closing, askedAfter: listings.calls.slice(askedBefore) };
    });
    audit.resolve();
    await edited;
    await closed;
    expect(askedAfter).toEqual([]);
  });

  it("keeps the first sight of a file a later walk saw first, whose listing ran late while the one asked again waited", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    const draft = join(root, "deep", "draft.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await mkdir(join(root, "deep"));
    await writeFile(draft, "draft\n");
    await awaitClockAfter(dirty, draft);
    // The baseline walk cannot read `deep`, so the walk after it is the first to see draft.py there.
    discovery.directories.set(join(root, "deep"), [async () => { throw new Error("EMFILE: too many open files"); }]);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    // Both walks' listings run past their time limit, and the listing asked again after the first waits until both walks
    // are applied: the second walk hands it draft.py rather than asking Git again.
    const asked = holdListingsAgain();
    listings.late.push(root, root);
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    asked.release();
    await bridge.settleListingsAgain();
    expect(listings.calls).toEqual([`walk ${root}`, `again ${root}`, `walk ${root}`]);
    await shell(bridge, () => writeFile(draft, "draft\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "deep/draft.py", language: "python", previousText: "draft\n", generatedText: "draft\nmine\n" }],
    ]);
  });

  it("closes with no Git a listing asked again started still running in the folder", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await awaitClockAfter(dirty);
    const bridge = new CodeRuleBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))));
    // The baseline walk's listing runs past its time limit; the one asked again starts a Git that never finishes.
    listings.late.push(root);
    asyncGitCalls.hanging = ["--modified"];
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await vi.waitFor(() => expect(runningIn(root).filter(entry => entry.includes("--batch"))).toHaveLength(1), { timeout: 10_000 });
    await bridge.close();

    expect(runningIn(root)).toEqual([]);
    // One try: on Windows a process still running in the folder keeps it from being removed.
    await removeFolder(root, { retry: false });
  });

  it("audits nothing Git wrote over a file changed before the session, and measures the next shell edit from Git's text", async () => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "uncommitted\n");
    await awaitClockAfter(dirty);
    const { bridge, auditGeneratedEdits } = await opened(root);
    // The session's first sight of the file is no change of its own, and no longer the file's text once Git wrote over it.
    await shell(bridge, () => git(root, "stash", "--quiet"));
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shell(bridge, () => writeFile(dirty, "committed\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/dirty.py", language: "python", previousText: "committed\n", generatedText: "committed\nmine\n" }],
    ]);
  });

  // #1326: a stash the session's command pops was stashed before; what it restores is the repository's, not the agent's.
  it.each(["git stash pop", "git stash apply --index", "cd src && git -C .. stash pop stash@{0}"])("audits nothing `%s` restores, and measures the next shell edit from it", async command => {
    const root = await workspace();
    const dirty = join(root, "src", "dirty.py");
    await writeFile(dirty, "committed\n");
    commitAll(root);
    await writeFile(dirty, "stashed\n");
    git(root, "stash", "--quiet");
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("pop-1", effectOf("Bash", { command }), { command });
    git(root, "stash", command.includes("apply") ? "apply" : "pop", "--quiet");
    await bridge.finish("pop-1");
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    await shell(bridge, () => writeFile(dirty, "stashed\nmine\n"));
    expect(auditGeneratedEdits.mock.calls.map(([, batch]) => batch.edits)).toEqual([
      [{ path: "src/dirty.py", language: "python", previousText: "stashed\n", generatedText: "stashed\nmine\n" }],
    ]);
  });

  it("closes and reopens without waiting for an abandoned baseline read", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "old session baseline\n");
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const engine = auditor(auditGeneratedEdits);
    const bridge = createBridge(root, engine);
    const abandoned = holdDiscovery("reads", path);
    let opened = false;
    const opening = bridge.openWorkspace("old-session").then(() => { opened = true; });
    await abandoned.entered;
    await vi.waitFor(() => expect(opened).toBe(true));
    await opening;
    await bridge.close();
    await writeFile(path, "replacement baseline\n");
    const replacement = holdDiscovery("reads", path);
    await bridge.openWorkspace("replacement-session");
    await replacement.entered;
    await bridge.begin("replacement-edit", effectOf("write", { path: "src/a.py" }), { path: "src/a.py" });
    await writeFile(path, "replacement edit\n");
    await bridge.finish("replacement-edit");

    abandoned.release();
    replacement.release();
    await bridge.checkpoint("turn");
    expect(auditGeneratedEdits.mock.calls).toEqual([["replacement-session", {
      revision: 1,
      checkpoints: ["edit", "function"],
      edits: [{
        path: "src/a.py", language: "python",
        previousText: "replacement baseline\n", generatedText: "replacement edit\n",
      }],
      attributed: writtenBy("replacement-session"),
    }]]);
    expect(engine.close).toHaveBeenCalledTimes(1);
  });

  it("reports a command's uncaptured shell writes made before baseline discovery reaches their files", async () => {
    const root = await workspace();
    await writeFile(join(root, "src", "a.py"), "existing before startup\n");
    await writeFile(join(root, "src", "untouched.py"), "existing unchanged\n");
    await awaitClockAfter(join(root, "src", "a.py"), join(root, "src", "untouched.py"));
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    const baseline = holdDiscovery("directories", root);
    await bridge.openWorkspace("session-1");
    await baseline.entered;
    await bridge.begin("shell-1", effectOf("Bash", { command: "./replace.sh" }), { command: "./replace.sh" });
    await writeFile(join(root, "src", "a.py"), "external replacement\n");
    await writeFile(join(root, "src", "new.py"), "external creation\n");
    const final = bridge.checkpoint("final");
    passes.push(final.catch(() => undefined));
    baseline.release();

    await expect(final).resolves.toEqual({ revision: 1, disposition: "continue", violations: [], failures: [] });
    expect(auditGeneratedEdits.mock.calls).toEqual([["session-1", {
      revision: 1,
      checkpoints: ["final"],
      edits: [
        {
          path: "src/a.py", language: "python",
          previousReadError: "Source changed during initial discovery without a captured preimage", generatedText: "external replacement\n",
        },
        {
          path: "src/new.py", language: "python",
          previousReadError: "Source changed during initial discovery without a captured preimage", generatedText: "external creation\n",
        },
      ],
      attributed: writtenBy("session-1"),
    }]]);
    await bridge.checkpoint("turn");
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    await expect(bridge.finish("shell-1")).resolves.toEqual([]);
  });

  it("reconciles a shell write made before the baseline reaches its file at the command boundary", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "transaction.fetch_value('SELECT 1')\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits));
    const baseline = holdDiscovery("directories", root);
    await bridge.openWorkspace("session-1");
    await baseline.entered;

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 -c \"...write_text(...)\"" }), { command: "python3 -c \"...write_text(...)\"" });
    await writeFile(path, "cursor.execute('SELECT 1')\n");
    const result = bridge.finish("shell-1");
    passes.push(result.catch(() => undefined));
    expect(await settled(result)).toBe(false);
    baseline.release();
    await expect(result).resolves.toEqual([expect.objectContaining({ revision: 1 })]);
    expect(auditGeneratedEdits.mock.calls).toEqual([["session-1", {
      revision: 1,
      checkpoints: ["edit", "function"],
      edits: [{
        path: "src/a.py", language: "python",
        previousReadError: "Source changed during initial discovery without a captured preimage", generatedText: "cursor.execute('SELECT 1')\n",
      }],
      attributed: writtenBy("session-1"),
    }]]);
  });

  it("answers a turn checkpoint once its wait runs out on a baseline walk, and audits what the walk finds behind it", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(auditGeneratedEdits), { discoveryWaitMs: 50 });
    const baseline = holdDiscovery("directories", root);
    await bridge.openWorkspace("session-1");
    await baseline.entered;
    await bridge.begin("shell-1", effectOf("Bash", { command: "./write.sh &" }), { command: "./write.sh &" });
    await writeFile(path, "shell write\n");

    await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({
      failures: [expect.objectContaining({ code: "source-incomplete", message: "Initial source discovery is still pending" })],
    }));
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    baseline.release();
    // The walk and the audit it queues, however long this machine takes: vi.waitFor's 1 s ran out on Windows runners.
    await bridge.settleWalk();
    await bridge.settle();
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    expect(auditGeneratedEdits.mock.calls).toEqual([["session-1", expect.objectContaining({
      edits: [expect.objectContaining({ path: "src/a.py", generatedText: "shell write\n" })],
    })]]);
  });

  it("answers a shell result once its wait runs out on a baseline walk, marks the command boundary, and audits the write behind it", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const pending: string[] = [];
    const bridge = createBridge(root, auditor(auditGeneratedEdits), { discoveryWaitMs: 50, onDiscoveryPending: boundary => { pending.push(boundary); } });
    const baseline = holdDiscovery("directories", root);
    await bridge.openWorkspace("session-1");
    await baseline.entered;

    await bridge.begin("shell-1", effectOf("Bash", { command: "python3 -c \"...write_text(...)\"" }), { command: "python3 -c \"...write_text(...)\"" });
    await writeFile(path, "shell write\n");
    await expect(bridge.finish("shell-1")).resolves.toEqual([]);
    expect(pending).toEqual(["command"]);
    expect(auditGeneratedEdits).not.toHaveBeenCalled();
    baseline.release();
    await bridge.settleWalk();
    await bridge.settle();
    expect(auditGeneratedEdits).toHaveBeenCalledTimes(1);
    expect(auditGeneratedEdits.mock.calls).toEqual([["session-1", expect.objectContaining({
      edits: [expect.objectContaining({ path: "src/a.py", generatedText: "shell write\n" })],
    })]]);
  });

  it("answers a boundary and still closes the evaluator when recording that the walk is still pending fails", async () => {
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const root = await workspace();
    const evaluator = auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch)));
    const onDiscoveryPending = vi.fn(() => { throw new Error("database is locked"); });
    const bridge = createBridge(root, evaluator, { discoveryWaitMs: 50, onDiscoveryPending });
    const baseline = holdDiscovery("directories", root);
    try {
      await bridge.openWorkspace("session-1");
      await baseline.entered;

      await expect(bridge.checkpoint("turn")).resolves.toEqual(expect.objectContaining({
        failures: [expect.objectContaining({ code: "source-incomplete" })],
      }));
      await expect(bridge.close()).resolves.toBeUndefined();
      expect(onDiscoveryPending.mock.calls).toEqual([["turn"], ["close"]]);
      expect(evaluator.close).toHaveBeenCalledTimes(1);
      expect(stderr).toHaveBeenCalledWith(expect.stringContaining("recording failed: database is locked"));
    } finally {
      stderr.mockRestore();
    }
  });

  it("returns immediately when checkpoint waitMs is 0 or its signal aborts, then audits edits and runs turnEnded once the walk finishes", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "before\n");
    await awaitClockAfter(path);
    const auditGeneratedEdits = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const pending: string[] = [];
    let turnEndedCalls = 0;
    const turnEnded = Promise.withResolvers<void>();
    const evaluator = {
      ...auditor(auditGeneratedEdits),
      turnEnded: () => {
        turnEndedCalls += 1;
        if (turnEndedCalls === 2) turnEnded.resolve();
      },
    };
    const bridge = createBridge(root, evaluator, { discoveryWaitMs: 10_000, onDiscoveryPending: boundary => { pending.push(boundary); } });
    const baseline = holdDiscovery("directories", root);
    try {
      await bridge.openWorkspace("session-1");
      await baseline.entered;
      await writeFile(path, "shell write\n");

      // waitMs: 0 returns immediately without firing onDiscoveryPending("turn") or turnEnded before the walk drains.
      await bridge.checkpoint("turn", { waitMs: 0 });
      expect(pending).toEqual([]);
      expect(turnEndedCalls).toBe(0);

      // An aborting signal also cuts off a waiting turn checkpoint without stalling for discoveryWaitMs.
      const controller = new AbortController();
      const waiting = bridge.checkpoint("turn", { signal: controller.signal });
      controller.abort();
      await waiting;
      expect(pending).toEqual([]);
      expect(turnEndedCalls).toBe(0);

      // Releasing the walk completes the background discovery, audits the write, and fires turnEnded in order.
      baseline.release();
      await bridge.settleWalk();
      await bridge.settle();
      await turnEnded.promise;
      expect(turnEndedCalls).toBe(2);
      expect(auditGeneratedEdits).toHaveBeenCalledWith("session-1", expect.objectContaining({
        edits: [expect.objectContaining({ path: "src/a.py", generatedText: "shell write\n" })],
      }));
    } finally {
      baseline.release();
      await bridge.close();
    }
  });

  // The walk reads each entry's ids whole and makes its other numbers as `lstat` without `bigint` gives them: a stamp
  // that differed would make the walk read again every file a tool read stamped. For a time before 1970 Node adds the
  // nanoseconds past the whole second to that second taken downward: on Linux it gives a file modified 0.1234567 s
  // before 1970 as -123.45669999999996 ms, where the same sum from seconds and nanoseconds both cut toward zero gives
  // -123.4567. Node's `utimes` takes a negative number of seconds as now, and on Windows Node reads a time before 1970 as
  // one after 2106, so the row hands that time to every `lstat` of the file through `discovery.stamps`.
  it.each<[string, number | undefined, bigint | undefined]>([
    ["it was written", undefined, undefined],
    ["0.1234567 s before 1970", -123.45669999999996, -123_456_700n],
  ])("stamps a file it walks as lstat gives its numbers, with its modified time as %s", async (_name, at, nanoseconds) => {
    const root = await workspace();
    const file = join(root, "src", "a.py");
    await writeFile(file, "a = 1\n");
    if (at !== undefined) discovery.stamps.set(file, at);
    const observations: SourceObservationCache = new Map();
    const bridge = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), {
      discoveryWaitMs: Number.POSITIVE_INFINITY, observations,
    });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    const { mtimeNs } = await lstat(file, { bigint: true });
    expect(mtimeNs < 0n ? mtimeNs : undefined).toBe(nanoseconds);
    expect(observations.get(root)?.get("src/a.py")?.stamp).toBe(fileStamp(await lstat(file)));
  });

  // An NTFS file id whose sequence number passes 32,767 is past 2^63: Node gives it negative to a stat with `bigint` and
  // positive to one without, and the walk's stamp must hold the second, as `fileStamp` of any other reader's `lstat` does.
  it("stamps a file it walks whose file id is past 2^63 as lstat gives its numbers", async () => {
    const root = await workspace();
    const file = join(root, "src", "a.py");
    await writeFile(file, "a = 1\n");
    discovery.ids.set(file, [{ dev: 7n, ino: BigInt.asIntN(64, 0x8001_0000_0000_0005n) }]);
    const observations: SourceObservationCache = new Map();
    const bridge = createBridge(root, auditor(vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch))), {
      discoveryWaitMs: Number.POSITIVE_INFINITY, observations,
    });
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    const info = await lstat(file);
    expect(info.ino).toBe(Number(0x8001_0000_0000_0005n));
    expect(observations.get(root)?.get("src/a.py")?.stamp).toBe(fileStamp(info));
  });

  // A tool's read takes a file only while its real path still names the file it opened: a link swapped in for a folder
  // mid-read brings no bytes from elsewhere. Here the two are files whose NTFS ids give one number, 103582791429957568.
  it("takes nothing from a file a tool wrote whose real path names another file by then, whose id gives the same number", async () => {
    const root = await workspace();
    const file = join(root, "src", "a.py");
    await writeFile(file, "a = 1\n");
    const audit = vi.fn(async (_sessionId: string, batch: CodeRuleEditBatch) => response(batch));
    const bridge = createBridge(root, auditor(audit), { discoveryWaitMs: Number.POSITIVE_INFINITY });
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(file, "a = 2\n");
    const opened = { dev: 7n, ino: 103582791429957566n };
    const named = { dev: 7n, ino: 103582791429957568n };
    discovery.openedIds.set(file, opened);
    // Windows has no O_NOFOLLOW: its open looks with lstat first and checks the opened file is the one that look found.
    discovery.ids.set(file, constants.O_NOFOLLOW === undefined ? [opened, named] : [named]);
    await bridge.finish("write-1");
    expect(discovery.ids.get(file)).toEqual([named]);
    expect(audit.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).not.toContain("src/a.py");
  });

  it("returns immediately from finish for a read-only call while an edit check holds the bridge queue", async () => {
    const root = await workspace();
    const file = join(root, "src", "a.py");
    await writeFile(file, "before\n");
    const editEntered = Promise.withResolvers<void>();
    const releaseEdit = Promise.withResolvers<void>();
    releases.push(() => releaseEdit.resolve());
    const bridge = createBridge(root, auditor(async (_sessionId, batch) => {
      editEntered.resolve();
      await releaseEdit.promise;
      return response(batch);
    }), { discoveryWaitMs: Number.POSITIVE_INFINITY });
    await bridge.openWorkspace("session-1");
    await bridge.begin("write-1", effectOf("write", { path: ["src/a.py"] }), { path: ["src/a.py"] });
    await writeFile(file, "after\n");
    const writeFinish = bridge.finish("write-1");
    await editEntered.promise;

    await bridge.begin("read-1", { kind: "read" }, {});
    let readDone = false;
    const readFinish = bridge.finish("read-1").then(() => { readDone = true; });
    await new Promise(resolveTimer => setTimeout(resolveTimer, 20));
    expect(readDone).toBe(true);
    await readFinish;
    releaseEdit.resolve();
    await writeFinish;
  });
});
