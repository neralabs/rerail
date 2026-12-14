import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import type * as FileSystem from "node:fs/promises";
import { mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, filesystemClock, inputTextEdits, ledgerPreimage, undoTextEdits, unreadAfter, type TextEdit } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { MAX_FINISHED_CALLS, ToolCallWindows } from "../../../../src/engine/code-rule/tool-call-windows.js";
import type { ReportedPreimage } from "../../../../src/engine/code-rule/tool-result/reported-preimage.js";
import { claudeCodeReportedPreimage } from "../../../../src/hosts/claude/index.js";
import { holdRemovals } from "../../../support/platform/held-removal.js";
import { linkFolder } from "../../../support/platform/links.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { auditor, awaitClockAfter, commitAll, opened, registerBridgeCleanup, reportsOf, shell, workspace } from "./support/bridge-harness.js";

vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));
vi.mock("node:child_process", async importOriginal => (await import("./support/bridge-mocks.js")).mockChildProcess(await importOriginal()));
vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockWalkReadBuffers(await importOriginal()));
vi.mock("../../../../src/engine/git.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGit(await importOriginal()));

registerBridgeCleanup();

describe("CodeRuleBridge and a call it takes up only after its tool wrote the file", () => {
  /**
   * `src/<file>` holding `before` when the session opens, in a repository's one commit with `committed`, then `after`
   * written by a Claude Code Edit whose call the bridge begins only once the tool ran, as a daemon too busy to answer the
   * hook in time does; the call finishes with the tool's result, `output`, once something else has written `then`, when
   * given (a formatter, the next edit). The edits the auditor was given.
   */
  async function lateEdit(
    before: string,
    after: string,
    output: (path: string) => unknown,
    { file = "a.py", committed = false, then }: { file?: string; committed?: boolean; then?: string } = {},
  ) {
    const root = await workspace();
    const path = join(root, "src", file);
    await writeFile(path, before);
    if (committed) commitAll(root);
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await writeFile(path, after);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    if (then !== undefined) {
      await awaitClockAfter(path);
      await writeFile(path, then);
    }
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output(path))) });
    return auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits);
  }
  /** Claude Code's Edit result with the line diff it made (`structuredPatch`) and no copy of the text it replaced. */
  const editResult = (lines: readonly string[]) => (path: string) => ({
    filePath: path, oldString: "two", newString: "TWO", originalFile: null, userModified: false, replaceAll: false,
    structuredPatch: [{ oldStart: 1, oldLines: 2, newStart: 1, newLines: 2, lines }],
  });

  it("reads the edit against the text the result's line diff rebuilds when the result leaves out the text it replaced", async () => {
    const before = "one\ntwo\nthree\n";
    const after = "one\nTWO\nthree\nfour\n";
    const output = (path: string) => ({
      ...editResult([])(path),
      structuredPatch: [{ oldStart: 1, oldLines: 3, newStart: 1, newLines: 4, lines: [" one", "-two", "+TWO", " three", "+four"] }],
    });
    expect(await lateEdit(before, after, output)).toEqual([{ path: "src/a.py", language: "python", previousText: before, generatedText: after }]);
  });

  it.each([
    { carriageReturns: "without", lines: [" one", "-two", "+TWO"] },
    { carriageReturns: "with", lines: [" one\r", "-two\r", "+TWO\r"] },
  ])("rebuilds a file with CRLF line endings from a line diff $carriageReturns carriage returns", async ({ lines }) => {
    expect(await lateEdit("one\r\ntwo\r\n", "one\r\nTWO\r\n", editResult(lines))).toEqual([
      { path: "src/a.py", language: "python", previousText: "one\r\ntwo\r\n", generatedText: "one\r\nTWO\r\n" },
    ]);
  });

  it("rebuilds a last line with no line feed", async () => {
    const lines = [" one", "-two", "\\ No newline at end of file", "+TWO", "\\ No newline at end of file"];
    expect(await lateEdit("one\ntwo", "one\nTWO", editResult(lines))).toEqual([
      { path: "src/a.py", language: "python", previousText: "one\ntwo", generatedText: "one\nTWO" },
    ]);
  });

  // Claude Code's line diff shows each tab of the run a line starts with as two spaces: the file's own lines are matched
  // through that, and a line only the diff holds gets its tabs back where the hunk's lines in the file have them.
  it.each([
    {
      indents: "one tab",
      before: "if a:\n\tone\n\ttwo\n", after: "if a:\n\tone\n\tTWO\n",
      lines: [" if a:", "   one", "-  two", "+  TWO"], newStart: 1,
    },
    {
      indents: "two tabs, under a line with one",
      before: "class A:\n\tdef f(self):\n\t\treturn 1\n\t# note\n", after: "class A:\n\tdef f(self):\n\t\treturn 2\n\t# note\n",
      lines: ["   def f(self):", "-    return 1", "+    return 2", "   # note"], newStart: 2,
    },
    {
      indents: "one tab, beside a line indented tab, space, tab, which the diff shows as three spaces and a tab",
      before: "if a:\n\t \t# note\n\tone\n\ttwo\n", after: "if a:\n\t \t# note\n\tone\n\tTWO\n",
      lines: [" if a:", "    \t# note", "   one", "-  two", "+  TWO"], newStart: 1,
    },
  ])("rebuilds a file indented with tabs ($indents) from a line diff that shows them as spaces", async ({ before, after, lines, newStart }) => {
    const output = (path: string) => ({
      ...editResult([])(path),
      structuredPatch: [{ oldStart: newStart, oldLines: 3, newStart, newLines: 3, lines }],
    });
    expect(await lateEdit(before, after, output)).toEqual([{ path: "src/a.py", language: "python", previousText: before, generatedText: after }]);
  });

  // A file that starts with a byte order mark, whose line diff may show its first line with or without the mark: the
  // file's first line is matched either way, and the text rebuilt holds the mark once, as the file does.
  it.each([
    { edit: "beside line 1", after: "﻿one\nTWO\nthree\n", lines: [" one", "-two", "+TWO", " three"] },
    { edit: "beside line 1, which the diff shows with the mark", after: "﻿one\nTWO\nthree\n", lines: [" ﻿one", "-two", "+TWO", " three"] },
    { edit: "of line 1", after: "﻿ONE\ntwo\nthree\n", lines: ["-one", "+ONE", " two", " three"] },
    { edit: "of line 1, which the diff shows with the mark", after: "﻿ONE\ntwo\nthree\n", lines: ["-﻿one", "+﻿ONE", " two", " three"] },
  ])("rebuilds a file with a byte order mark from a line diff $edit", async ({ after, lines }) => {
    const before = "﻿one\ntwo\nthree\n";
    const output = (path: string) => ({ ...editResult([])(path), structuredPatch: [{ oldStart: 1, oldLines: 3, newStart: 1, newLines: 3, lines }] });
    expect(await lateEdit(before, after, output)).toEqual([{ path: "src/a.py", language: "python", previousText: before, generatedText: after }]);
    const then = `${after}four\n`;
    expect(await lateEdit(before, after, output, { then })).toEqual([{ path: "src/a.py", language: "python", previousText: before, generatedText: then }]);
  });

  it("checks the edit over its whole file, saying why, when the file no longer holds the diff's lines and the result gives no text it replaced", async () => {
    // Changed again after the tool wrote it, and `originalFile` is null: nothing says what the file held, so the edit is
    // read as one whose earlier text is unknown, as a shell write to a file never seen is, not as no change.
    expect(await lateEdit("one\ntwo\n", "one\nTWO, then changed\n", editResult([" one", "-two", "+TWO"]))).toEqual([{
      path: "src/a.py", language: "python", generatedText: "one\nTWO, then changed\n",
      previousReadError: "The tool's result no longer fits the file, so what it held before the tool ran is unknown",
    }]);
  });

  // Changed again after the tool wrote it (a formatter, another edit): the diff no longer fits, so the edit is read
  // against the text the result gives, as an edit whose call came on time is read against its capture whatever wrote
  // the file since. That text takes the file's CRLF line endings where it has none of its own.
  it.each([
    { endings: "LF", before: "one\ntwo\n", after: "one\nTWO, then changed\n" },
    { endings: "CRLF", before: "one\r\ntwo\r\n", after: "one\r\nTWO, then changed\r\n" },
  ])("reads the edit against the text the result gives where the $endings file no longer holds the diff's lines", async ({ before, after }) => {
    const output = (path: string) => ({ ...editResult([" one", "-two", "+TWO"])(path), originalFile: "one\ntwo\n" });
    expect(await lateEdit(before, after, output)).toEqual([{ path: "src/a.py", language: "python", previousText: before, generatedText: after }]);
  });

  // Changed again after the call's capture took the tool's write (a formatter, the next edit): the line diff fits that
  // capture, as no capture taken before the tool ran does, so the edit is read against the text it rebuilds from it,
  // the tool's own lines with whatever changed since, as an edit whose call came on time is read.
  it.each([
    { changed: "by a formatter", then: "ONE\nTWO\nthree\n", originalFile: null },
    { changed: "by a formatter, its result giving the text it replaced", then: "ONE\nTWO\nthree\n", originalFile: "one\ntwo\nthree\n" },
    { changed: "by the next edit", then: "one\nTWO\nTHREE\n", originalFile: null },
  ])("reads the edit against the text the diff rebuilds from its capture when the file changed $changed after it", async ({ then, originalFile }) => {
    const output = (path: string) => ({ ...editResult([" one", "-two", "+TWO", " three"])(path), originalFile });
    expect(await lateEdit("one\ntwo\nthree\n", "one\nTWO\nthree\n", output, { then })).toEqual([
      { path: "src/a.py", language: "python", previousText: "one\ntwo\nthree\n", generatedText: then },
    ]);
  });

  // An Edit that added a line at the file's end: its line diff holds only the lines before the one it added, which a
  // capture taken after the tool wrote holds too, so where the file changed again only what the capture holds of the
  // tool's line tells when it was taken.
  const threeLines = "a = 0\nb = 1\nc = 2\n";
  const appendResult = (path: string) => ({
    ...editResult([])(path),
    structuredPatch: [{ oldStart: 1, oldLines: 3, newStart: 1, newLines: 4, lines: [" a = 0", " b = 1", " c = 2", "+mine = 3"] }],
  });

  it("reads the edit against the text the diff rebuilds from its capture when the next edit wrote the tool's line again", async () => {
    const then = `${threeLines}mine = 3\nmine = 3\n`;
    expect(await lateEdit(threeLines, `${threeLines}mine = 3\n`, appendResult, { then })).toEqual([
      { path: "src/a.py", language: "python", previousText: threeLines, generatedText: then },
    ]);
  });

  it("reads the edit against its capture when a formatter rewrote the tool's line before the call was read and the file changed again", async () => {
    // Nothing in the result rebuilds what the tool replaced, and its line diff does not place the capture before the
    // tool: it shows nothing about the capture, which another writer between the call and the tool would leave the
    // same way. Read against the capture, as an edit whose result says nothing is. A call that came while the rules
    // opened is read the other way (`deferredEdit` below).
    const then = `${threeLines}mine = 3  # fmt\nx = 4\n`;
    expect(await lateEdit(threeLines, `${threeLines}mine = 3  # fmt\n`, appendResult, { then })).toEqual([
      { path: "src/a.py", language: "python", previousText: `${threeLines}mine = 3  # fmt\n`, generatedText: then },
    ]);
  });

  it("finds no edit where an on-time Edit's file was put back before its result, which gives no text it replaced", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, threeLines);
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await writeFile(path, `${threeLines}mine = 3\n`);
    await writeFile(path, threeLines);
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(appendResult(path))) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([]);
  });

  it("reads an on-time edit against its capture where the next edit changed the file and the capture holds a line like the tool's", async () => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "mine\na\nb\n");
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await writeFile(path, "mine\na\nmine\nb\n");
    await writeFile(path, "MINE\na\nmine\nb\n");
    const output = { ...editResult([])(path), structuredPatch: [{ oldStart: 1, oldLines: 3, newStart: 1, newLines: 4, lines: [" mine", " a", "+mine", " b"] }] };
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output)) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", previousText: "mine\na\nb\n", generatedText: "MINE\na\nmine\nb\n" },
    ]);
  });

  it("leaves the edit unchecked when the result names another file", async () => {
    const output = (path: string) => ({ ...editResult([" one", "+TWO"])(path), filePath: join(path, "..", "b.py") });
    expect(await lateEdit("one\n", "one\nTWO\n", output)).toEqual([]);
  });

  // A file named like one holding secrets keeps only the digest of what the result says it held, as a capture does: the
  // edit is read against that text only where the session or Git holds text with that digest.
  it.each([
    { holds: "Git holds it", committed: true, previous: { previousText: "one\n" } },
    { holds: "nothing holds it", committed: false, previous: { previousReadError: "Rerail keeps no copy of a file holding secrets" } },
  ])("keeps only the digest of what a secret-like file held, and reads the edit against it where $holds", async ({ committed, previous }) => {
    expect(await lateEdit("one\n", "one\nTWO\n", editResult([" one", "+TWO"]), { file: "secrets.py", committed })).toEqual([
      { path: "src/secrets.py", language: "python", ...previous, generatedText: "one\nTWO\n" },
    ]);
  });

  // `conf/config.py`, with `conf` a link (a junction on Windows) to `.aws`, is `.aws/config.py`: what the result says
  // that file held keeps only its digest however the call spells the file, so the edit is read as one of `.aws/config.py`.
  // A spelling named like one holding secrets keeps only the digest wherever it leads: `.aws/config.py` with no link,
  // and with `.aws` a link to an ordinary folder.
  it.each([
    { spelled: "conf/config.py", folder: ".aws", link: "conf", where: "with conf a link to .aws" },
    { spelled: ".aws/config.py", folder: ".aws", link: undefined, where: "with no link" },
    { spelled: ".aws/config.py", folder: "plain", link: ".aws", where: "with .aws a link to plain" },
  ])("keeps only the digest of what the result says $spelled held, $where", async ({ spelled, folder, link }) => {
    const root = await workspace();
    const real = join(root, folder, "config.py");
    await mkdir(join(root, folder));
    await writeFile(real, "one\n");
    if (link !== undefined) linkFolder(folder, join(root, link));
    await awaitClockAfter(real);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await writeFile(real, "one\nTWO\n");
    const path = join(root, spelled);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(editResult([" one", "+TWO"])(path))) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: spelled, language: "python", previousReadError: "Rerail keeps no copy of a file holding secrets", generatedText: "one\nTWO\n" },
    ]);
  });

  // The same late call through `conf`, the file written again after the call's capture took the tool's write (a
  // formatter, the next edit): what the result says `.aws/config.py` held keeps only its digest, whether the line diff
  // rebuilds it from that capture or the result gives the text the tool replaced.
  it.each([
    {
      says: "its line diff rebuilds from the capture", tool: "Edit", before: "one\ntwo\nthree\n", atCall: "one\nTWO\nthree\n",
      then: "one\nTWO\nTHREE\n", input: (path: string) => ({ file_path: path }), output: editResult([" one", "-two", "+TWO", " three"]),
    },
    {
      says: "it gives the text the tool replaced", tool: "Write", before: "one\n", atCall: "one\nmine = 1\n", then: "one\nmine = 1\nx = 2\n",
      input: (path: string) => ({ file_path: path, content: "one\nmine = 1\n" }),
      output: (path: string) => ({ type: "update", filePath: path, content: "one\nmine = 1\n", originalFile: "one\n" }),
    },
  ])("keeps only the digest of what conf/config.py held, with conf a link to .aws, where $says and the file changed again", async ({ tool, before, atCall, then, input, output }) => {
    const root = await workspace();
    const real = join(root, ".aws", "config.py");
    await mkdir(join(root, ".aws"));
    await writeFile(real, before);
    linkFolder(".aws", join(root, "conf"));
    await awaitClockAfter(real);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await writeFile(real, atCall);
    const path = join(root, "conf", "config.py");
    await bridge.begin("edit-1", effectOf(tool, input(path)), input(path));
    await awaitClockAfter(real);
    await writeFile(real, then);
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output(path))) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "conf/config.py", language: "python", previousReadError: "Rerail keeps no copy of a file holding secrets", generatedText: then },
    ]);
  });

  // A result with no line diff cannot show that the call's capture is the file before the tool: a capture taken after the
  // tool wrote holds what it wrote, and an edit read against it would show none of the tool's lines. What the result says
  // the file held is read instead: nothing, for a file the tool made where the result does not say what it wrote, or the
  // text the tool replaced, whatever wrote the file between the call and the tool. A Write that made a file the call read
  // another text of than it wrote came after that capture: the file was removed between the call and the tool, and the
  // edit is read against the capture, as an edit whose result says nothing is.
  it.each([
    {
      says: "the tool made the file", then: "one\nTWO\n", reported: (path: string): ReportedPreimage => ({ kind: "created", path }),
      previous: {},
    },
    {
      says: "the tool made again the file it removed after the call", then: "one\nTWO\n",
      reported: (path: string) => claudeCodeReportedPreimage({ type: "create", filePath: path, content: "one\nTWO\n", structuredPatch: [], originalFile: null }),
      previous: { previousText: "one\n" },
    },
    {
      says: "the text the tool replaced", then: "other\nTWO\n", reported: (path: string): ReportedPreimage => ({ kind: "text", path, text: "other\n" }),
      previous: { previousText: "other\n" },
    },
  ])("reads an edit whose result has no line diff against what the result says the file held, where it says $says", async ({ then, reported, previous }) => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "one\n");
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await writeFile(path, then);
    await bridge.finish("edit-1", false, { reported: reportsOf(reported(path)) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", ...previous, generatedText: then },
    ]);
  });

  // A call taken up only after its tool wrote, its file written again before the result (a formatter, the next edit),
  // whose result has no line diff: its capture holds what the tool wrote, in whatever form the file had when the call
  // read it, so a Write that made the file is read against an empty file where that capture is its `content`.
  const madeFile = (content: string) => (path: string) => ({ type: "create", filePath: path, content, structuredPatch: [], originalFile: null });
  it.each([
    { says: "a Write made the file", before: undefined, atCall: "mine = 1\n", previous: {}, output: madeFile("mine = 1\n") },
    { says: "a Write made the file, held with CRLF line endings", before: undefined, atCall: "mine = 1\r\n", previous: {}, output: madeFile("mine = 1\n") },
    { says: "a Write made the file, held with a byte order mark", before: undefined, atCall: "﻿mine = 1\n", previous: {}, output: madeFile("mine = 1\n") },
    { says: "a Write made the file, held with a last line feed", before: undefined, atCall: "mine = 1\n", previous: {}, output: madeFile("mine = 1") },
    {
      says: "a Write replaced the text it gives", before: "one\n", atCall: "one\nmine = 1\n", previous: { previousText: "one\n" },
      output: (path: string) => ({ type: "update", filePath: path, content: "one\nmine = 1\n", originalFile: "one\n" }),
    },
  ])("reads a late call's edit against what its result says the file held where $says and the file changed again", async ({ before, atCall, previous, output }) => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    if (before !== undefined) {
      await writeFile(path, before);
      await awaitClockAfter(path);
    }
    const { bridge, auditGeneratedEdits } = await opened(root);
    await writeFile(path, atCall);
    await bridge.begin("write-1", effectOf("Write", { file_path: path, content: atCall }), { file_path: path, content: atCall });
    await awaitClockAfter(path);
    await writeFile(path, `${atCall}x = 2\n`);
    await bridge.finish("write-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output(path))) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", ...previous, generatedText: `${atCall}x = 2\n` },
    ]);
  });

  // A Write whose result says it made the file, where the call's capture holds other text than its `content`: the call
  // read the file before the tool ran and another process removed it between the call and the tool, or the call was
  // taken up only after a formatter changed the made file. No result tells the two apart, so once the file changed again
  // the edit is read against that capture, as an edit whose result says nothing is, and the lines the file held before
  // the Write are not read as the Write's.
  it.each([
    { capture: "the file before another process removed it after the call", before: "one\n", atTool: "one\nTWO\n", early: true },
    { capture: "the made file once a formatter changed it", before: undefined, atTool: "mine = 1  # fmt\n", early: false },
  ])("reads a Write that made its file against its capture where that capture is $capture and the file changed again", async ({ before, atTool, early }) => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    if (before !== undefined) {
      await writeFile(path, before);
      await awaitClockAfter(path);
    }
    const { bridge, auditGeneratedEdits } = await opened(root);
    if (early) {
      await bridge.begin("write-1", effectOf("Write", { file_path: path, content: atTool }), { file_path: path, content: atTool });
      await rm(path);
    }
    await writeFile(path, atTool);
    if (!early) await bridge.begin("write-1", effectOf("Write", { file_path: path, content: atTool }), { file_path: path, content: atTool });
    await awaitClockAfter(path);
    await writeFile(path, `${atTool}x = 2\n`);
    await bridge.finish("write-1", false, { reported: reportsOf(claudeCodeReportedPreimage(madeFile(early ? atTool : "mine = 1\n")(path))) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", previousText: before ?? atTool, generatedText: `${atTool}x = 2\n` },
    ]);
  });

  it("reads an on-time edit against its capture where nothing in its result rebuilds what the tool replaced", async () => {
    // Another writer put a line at the top between the call and the tool, so the diff's lines are not where its
    // `oldStart` places them in the capture; the tool added a line the file already holds, and a formatter rewrote the
    // file before the result, which gives no `originalFile`. Read against the capture, as on a call no result describes.
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "a\nb\nc\n");
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await writeFile(path, "top\na\nb\nc\n");
    await writeFile(path, "top\na\nb\na\nc\n");
    await writeFile(path, "top\na\nb\na\nC\n");
    const output = { ...editResult([])(path), structuredPatch: [{ oldStart: 1, oldLines: 4, newStart: 1, newLines: 5, lines: [" top", " a", " b", "+a", " c"] }] };
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output)) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", previousText: "a\nb\nc\n", generatedText: "top\na\nb\na\nC\n" },
    ]);
  });

  it("reads an edit whose call came before its tool against the call's own capture, though the result's line diff also fits that capture", async () => {
    // Removing one of three like lines: the diff's lines fit the file before the tool as well as after it.
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, "x\nx\nx\n");
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await writeFile(path, "x\nx\n");
    const output = { filePath: path, originalFile: null, structuredPatch: [{ oldStart: 1, oldLines: 3, newStart: 1, newLines: 2, lines: [" x", "-x", " x"] }] };
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output)) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", previousText: "x\nx\nx\n", generatedText: "x\nx\n" },
    ]);
  });

  it.each([
    { then: undefined },
    { then: "﻿ONE\ntwo\nthree  # fmt\n" },
  ])("reads an on-time Edit of line 1 of a file with a byte order mark against its capture (then $then)", async ({ then }) => {
    const before = "﻿one\ntwo\nthree\n";
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, before);
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("edit-1", effectOf("Edit", { file_path: path }), { file_path: path });
    await writeFile(path, "﻿ONE\ntwo\nthree\n");
    if (then !== undefined) await writeFile(path, then);
    const output = { ...editResult([])(path), structuredPatch: [{ oldStart: 1, oldLines: 3, newStart: 1, newLines: 3, lines: ["-one", "+ONE", " two", " three"] }] };
    await bridge.finish("edit-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output)) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([
      { path: "src/a.py", language: "python", previousText: before, generatedText: then ?? "﻿ONE\ntwo\nthree\n" },
    ]);
  });

  // The result of a Write that left the file as it was may give the text it replaced without the file's byte order
  // mark, or with LF where the file has CRLF: that difference is no edit.
  it.each([
    { differs: "CRLF line endings", file: "one\r\ntwo\r\n" },
    { differs: "byte order mark", file: "\uFEFFone\ntwo\n" },
  ])("finds no edit where a Write left the file as it was and its result gives the text without the file's $differs", async ({ file }) => {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, file);
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    await bridge.begin("write-1", effectOf("Write", { file_path: path, content: file }), { file_path: path, content: file });
    await writeFile(path, file);
    const output = { type: "update", filePath: path, content: file, structuredPatch: [], originalFile: "one\ntwo\n" };
    await bridge.finish("write-1", false, { reported: reportsOf(claudeCodeReportedPreimage(output)) });
    expect(auditGeneratedEdits.mock.calls.flatMap(([, batch]) => batch.edits)).toEqual([]);
  });
});

// Several Claude Code Edits of one file whose tools all ran before a busy daemon took any of their calls up, the
// common case under load.
describe("CodeRuleBridge and a burst of late calls on one file", () => {
  const numbered = (index: number) => `line${String(index).padStart(2, "0")}`;
  /** Twenty numbered lines with `ending`, those in `change` replaced. */
  const text = (ending: string, change: Record<number, string> = {}) =>
    Array.from({ length: 20 }, (_, index) => `${change[index + 1] ?? numbered(index + 1)}${ending}`).join("");
  /** Claude Code's Edit result: its line diff, one hunk from `newStart`, and `originalFile`. */
  const editResult = (newStart: number, lines: readonly string[], originalFile: string | null) => (path: string) => ({
    filePath: path, oldString: "x", newString: "y", originalFile, userModified: false, replaceAll: false,
    structuredPatch: [{ oldStart: newStart, oldLines: 0, newStart, newLines: 0, lines }],
  });
  /** Each tool writes its text in turn; only then are the calls begun and finished in order. The edits of each call. */
  async function burst(before: string, edits: ReadonlyArray<{ after: string; output: (path: string) => unknown }>) {
    const root = await workspace();
    const path = join(root, "src", "a.py");
    await writeFile(path, before);
    await awaitClockAfter(path);
    const { bridge, auditGeneratedEdits } = await opened(root);
    for (const edit of edits) await writeFile(path, edit.after);
    const perCall: unknown[][] = [];
    for (const [index, edit] of edits.entries()) {
      const seen = auditGeneratedEdits.mock.calls.length;
      await bridge.begin(`edit-${index}`, effectOf("Edit", { file_path: path }), { file_path: path });
      await bridge.finish(`edit-${index}`, false, { reported: reportsOf(claudeCodeReportedPreimage(edit.output(path))) });
      perCall.push(auditGeneratedEdits.mock.calls.slice(seen).flatMap(([, batch]) => batch.edits));
    }
    return perCall;
  }
  const edit = (previousText: string, generatedText: string) => ({ path: "src/a.py", language: "python", previousText, generatedText });

  it.each([{ ending: "\n" }, { ending: "\r\n" }])("reads each of two late edits far apart against its own lines ($ending)", async ({ ending }) => {
    const before = text(ending);
    const afterFirst = text(ending, { 3: "LINE03" });
    const after = text(ending, { 3: "LINE03", 17: "LINE17" });
    const first = editResult(1, [" line01", " line02", "-line03", "+LINE03", " line04", " line05", " line06"], null);
    const second = editResult(14, [" line14", " line15", " line16", "-line17", "+LINE17", " line18", " line19", " line20"], null);
    expect(await burst(before, [{ after: afterFirst, output: first }, { after, output: second }])).toEqual([
      [edit(text(ending, { 17: "LINE17" }), after)],
      [edit(afterFirst, after)],
    ]);
  });

  it("reads the first of two late edits of one line against originalFile, holding the second's line too", async () => {
    const before = text("\n");
    const afterFirst = text("\n", { 3: "LINE03" });
    const after = text("\n", { 3: "LINE03B" });
    const first = editResult(1, [" line01", " line02", "-line03", "+LINE03", " line04", " line05", " line06"], before);
    const second = editResult(1, [" line01", " line02", "-LINE03", "+LINE03B", " line04", " line05", " line06"], afterFirst);
    expect(await burst(before, [{ after: afterFirst, output: first }, { after, output: second }])).toEqual([
      [edit(before, after)],
      [edit(afterFirst, after)],
    ]);
  });

  it("checks the first of two late edits of one line over its whole file where its result gives no originalFile", async () => {
    const before = text("\n");
    const afterFirst = text("\n", { 3: "LINE03" });
    const after = text("\n", { 3: "LINE03B" });
    const first = editResult(1, [" line01", " line02", "-line03", "+LINE03", " line04", " line05", " line06"], null);
    const second = editResult(1, [" line01", " line02", "-LINE03", "+LINE03B", " line04", " line05", " line06"], null);
    expect(await burst(before, [{ after: afterFirst, output: first }, { after, output: second }])).toEqual([
      [{
        path: "src/a.py", language: "python", generatedText: after,
        previousReadError: "The tool's result no longer fits the file, so what it held before the tool ran is unknown",
      }],
      [edit(afterFirst, after)],
    ]);
  });
});

describe("ledgerPreimage", () => {
  it("keeps the text of a source that only names a token, and withholds one that assigns one", () => {
    const source = "import { getAuthTokenFromHeader } from './auth';\n\nconst token = getAuthTokenFromHeader;\nexport default token;\n";
    expect(ledgerPreimage({ text: source })).toEqual({ text: source });
    const leaky = "const token = 'Zk9xQ2mP7vLw8s';\n";
    expect(ledgerPreimage({ text: leaky })).toEqual({
      withheld: { sha256: createHash("sha256").update(leaky).digest("hex"), bytes: Buffer.byteLength(leaky) },
    });
  });
});

const once = (oldString: string, newString: string): TextEdit => ({ oldString, newString, replaceAll: false });
const everywhere = (oldString: string, newString: string): TextEdit => ({ oldString, newString, replaceAll: true });

describe("the text edits a tool call's input asks for", () => {
  it("reads an Edit's one edit, made once unless it asks for every place", () => {
    expect(inputTextEdits({ file_path: "a.py", old_string: "1", new_string: "2" })).toEqual([once("1", "2")]);
    expect(inputTextEdits({ file_path: "a.py", old_string: "1", new_string: "2", replace_all: true })).toEqual([everywhere("1", "2")]);
  });

  it("reads a MultiEdit's edits in the order they are made", () => {
    const input = { file_path: "a.py", edits: [{ old_string: "a", new_string: "b" }, { old_string: "b", new_string: "c", replace_all: true }] };
    expect(inputTextEdits(input)).toEqual([once("a", "b"), everywhere("b", "c")]);
  });

  it("reads none from an input that asks for no text edit, or one whose fields are not of their kind", () => {
    expect(inputTextEdits({ file_path: "a.py", content: "x" })).toBeUndefined();
    expect(inputTextEdits({ file_path: "a.py", edits: [] })).toBeUndefined();
    expect(inputTextEdits({ file_path: "a.py", edits: [{ old_string: "a", new_string: "b" }, { old_string: "b" }] })).toBeUndefined();
    expect(inputTextEdits({ file_path: "a.py", old_string: "1", new_string: 2 })).toBeUndefined();
    expect(inputTextEdits({ file_path: "a.py", old_string: "1", new_string: "2", replace_all: "yes" })).toBeUndefined();
    expect(inputTextEdits("a.py")).toBeUndefined();
    expect(inputTextEdits(null)).toBeUndefined();
  });
});

describe("the text a tool call's edits were made on, from the text they left", () => {
  it("puts an edit's old text back where the text holds its new text once", () => {
    expect(undoTextEdits("def a():\n    print(1)\n    return 1\n", [once("    return 1", "    print(1)\n    return 1")])).toBe("def a():\n    return 1\n");
  });

  it("gives none where the text holds the new text more than once, or not at all, as the place is then unknown", () => {
    expect(undoTextEdits("print(1)\nx\nprint(1)\n", [once("pass", "print(1)")])).toBeUndefined();
    expect(undoTextEdits("aaa\n", [once("b", "aa")])).toBeUndefined();
    expect(undoTextEdits("print(3)\n", [once("pass", "print(2)")])).toBeUndefined();
  });

  it("puts an edit made at every place back at every place, and gives none where the text no longer holds it", () => {
    expect(undoTextEdits("y = 2\nz = 2\n", [everywhere("1", "2")])).toBe("y = 1\nz = 1\n");
    expect(undoTextEdits("y = 3\n", [everywhere("1", "2")])).toBeUndefined();
  });

  it("gives none for an edit that removed its old text, as nothing marks where it was", () => {
    expect(undoTextEdits("a\nb\n", [once("x\n", "")])).toBeUndefined();
    expect(undoTextEdits("a\nb\n", [everywhere("x\n", "")])).toBeUndefined();
  });

  it("gives none where the tool could not have made the edits on the text undoing gives", () => {
    // Undone, the text holds the old text twice, where the tool makes an edit of one place only on a text holding it once.
    expect(undoTextEdits("b\nx\na\n", [once("a", "b")])).toBeUndefined();
    // An Edit with an empty old text created its file: nothing was there to make it on.
    expect(undoTextEdits("def a():\n", [once("", "def a():\n")])).toBeUndefined();
  });

  it("undoes a MultiEdit's edits from the last to the first", () => {
    expect(undoTextEdits("c\n", [once("a", "b"), once("b", "c")])).toBe("a\n");
    expect(undoTextEdits("b\n", [once("a", "b"), once("x", "y")])).toBeUndefined();
  });

  it("matches the edit's lines with CRLF in a text with CRLF line breaks, as an editor keeping them writes them", () => {
    const edit = once("    return 1", "    print(1)\n    return 1");
    expect(undoTextEdits("def a():\r\n    print(1)\r\n    return 1\r\n", [edit])).toBe("def a():\r\n    return 1\r\n");
    expect(undoTextEdits("x = 2\r\n", [once("x = 1\ny = 1", "x = 2")])).toBe("x = 1\r\ny = 1\r\n");
  });
});

describe("the files a session could not read, after a pass of noticed paths", () => {
  const tooLarge = (stamp: string): { stamp: string; readError: string } => ({ stamp, readError: "too large to read" });

  it("takes out each path the pass read, keeps the others as the last walk found them, and adds what the pass found unread", () => {
    const unread = new Map([["src/big.ts", tooLarge("1")], ["src/other.ts", tooLarge("2")]]);

    const after = unreadAfter(unread, new Map([["src/big.ts", undefined], ["src/new.ts", undefined]]), new Map([["src/new.ts", tooLarge("3")]]));

    expect([...after].sort()).toEqual([["src/new.ts", tooLarge("3")], ["src/other.ts", tooLarge("2")]]);
  });
});

describe("ToolCallWindows", () => {
  it("ends at a turn's end only the session's own calls still running, and none it left running in the background", () => {
    const windows = new ToolCallWindows();
    windows.begin("a\0edit", 10, { command: true });
    windows.begin("a\0server", 10, { command: true });
    windows.begin("b\0edit", 10, { command: true });
    const walk = windows.ends;
    expect(windows.finishAll(50, "a\0", new Set(["a\0server"]))).toBe(true);
    expect(windows.ends).toBe(walk + 1);
    // The other session's command and the one left in the background still run.
    expect(windows.commandSince(windows.ends)).toBe(10);
    expect(windows.finishAll(60, "a\0", new Set(["a\0server"]))).toBe(false);
  });

  it("says when the first command still running as a walk began started, ordering ends and the walk by count, not by the clock", () => {
    const windows = new ToolCallWindows();
    windows.begin("edit", 5);
    windows.begin("before", 10, { command: true });
    windows.finish("before", 20);
    const walk = windows.ends;
    expect(windows.commandSince(walk)).toBeUndefined();
    windows.begin("running", 30, { command: true });
    expect(windows.commandSince(walk)).toBe(30);
    // Its end reads the same on the clock as the end of the call before the walk, yet it ended after the walk began.
    windows.begin("ending", 15, { command: true });
    windows.finish("ending", 20);
    expect(windows.commandSince(walk)).toBe(15);
    windows.finish("running", 40);
    expect(windows.commandSince(walk)).toBe(15);
    expect(windows.commandSince(windows.ends)).toBeUndefined();
  });

  it(`keeps the newest ${MAX_FINISHED_CALLS} finished calls`, () => {
    const windows = new ToolCallWindows();
    for (let call = 0; call <= MAX_FINISHED_CALLS; call += 1) {
      windows.begin(`call-${call}`, call * 10, { unwatched: true, paths: ["src/a.py"] });
      windows.finish(`call-${call}`, call * 10 + 1);
    }
    expect(windows.namedAt("src/a.py", 0)).toBe(false);
    expect(windows.namedAt("src/a.py", 10)).toBe(true);
    expect(windows.namedAt("src/a.py", MAX_FINISHED_CALLS * 10)).toBe(true);
  });

  it("takes another's calls as its own, each finished one as ending now, so a walk already reading leaves what it wrote", () => {
    const windows = new ToolCallWindows();
    const walk = windows.ends;
    const opening = new ToolCallWindows();
    opening.begin("b\0shell", 5, { command: true, unwatched: true });
    opening.finish("b\0shell", 8);
    opening.begin("b\0write", 6, { unwatched: true, paths: ["src/b.py"] });
    windows.takeFrom(opening);
    expect(windows.commandSince(walk)).toBe(5);
    expect(windows.namedAt("src/b.py", 7)).toBe(true);
    expect(windows.finish("b\0write", 9)).toBe(true);
    expect(windows.commandSince(windows.ends)).toBeUndefined();
  });

  it("says a call answered while the evaluator opened named a file and ran when it was written, from its start to its end, and only for the files it named", () => {
    const windows = new ToolCallWindows();
    windows.begin("write", 10, { unwatched: true, paths: ["src/a.py"] });
    windows.begin("command", 10, { command: true, unwatched: true });
    windows.begin("begun", 10, { paths: ["src/b.py"] });
    expect(windows.namedAt("src/a.py", 9)).toBe(false);
    expect(windows.namedAt("src/a.py", 10)).toBe(true);
    expect(windows.namedAt("src/b.py", 12)).toBe(false);
    windows.finish("write", 20);
    expect(windows.namedAt("src/a.py", 20)).toBe(true);
    expect(windows.namedAt("src/a.py", 21)).toBe(false);
    expect(windows.namedAt("src/a.py", 9)).toBe(false);
  });
});

describe("the file system's clock", () => {
  afterEach(() => {
    vi.mocked(rm).mockReset();
    vi.useRealTimers();
  });

  it("is sampled from its probe folder even while Windows holds that folder for a moment", async () => {
    const { rm: actualRm } = await vi.importActual<typeof FileSystem>("node:fs/promises");
    // Date.now() far from the file system's clock, so a sample that fell back to it shows.
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(0);
    const refused = holdRemovals(vi.mocked(rm), actualRm, 2, path => /rerail-clock-[^\\/]+$/u.test(path));

    const clock = await filesystemClock();

    expect(refused).toHaveLength(2);
    expect(clock).toBeGreaterThan(0);
    expect(existsSync(refused[0]!)).toBe(false);
  });

  it("batches concurrent filesystemClock calls into one probe while staying linearizable across sequential writes", async () => {
    const { lstat, rm: actualRm } = await vi.importActual<typeof FileSystem>("node:fs/promises");
    let clockProbes = 0;
    vi.mocked(rm).mockImplementation(async (path, options) => {
      if (/rerail-clock-[^\\/]+$/u.test(String(path))) clockProbes += 1;
      return await actualRm(path, options);
    });
    const concurrent = await Promise.all(Array.from({ length: 16 }, () => filesystemClock()));
    expect(clockProbes).toBe(1);
    expect(new Set(concurrent).size).toBe(1);
    expect(concurrent[0]).toBeGreaterThan(0);

    // A sequential call after a file write must take a fresh probe whose timestamp is at least the file's mtime.
    const root = await workspace();
    const target = join(root, "src", "clock-order.ts");
    await writeFile(target, "export const x = 1;\n");
    const fileStat = await lstat(target);
    const afterWrite = await filesystemClock();
    expect(clockProbes).toBe(2);
    expect(afterWrite).toBeGreaterThanOrEqual(Math.min(fileStat.mtimeMs, fileStat.ctimeMs));
  });
});
