// An edit whose native check threw is checked again from the file on disk: the read takes the file only while the
// session's path still names it inside the checkout. node:fs is spied on so a case can answer `realpath` as a disk
// that ignores case does, or change the file while the check looks at it; node:fs/promises too, where a case stands in
// for a realpath whichever form the reader calls.
import { lstatSync, openSync, readFileSync, realpathSync, renameSync, writeFileSync } from "node:fs";
import type * as Fs from "node:fs";
import { mkdir, mkdtemp, realpath, rename, rm, writeFile } from "node:fs/promises";
import type * as FsPromises from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { MAX_SOURCE_BYTES, NativeCodeRuleEnforcer } from "../../../../src/engine/code-rule/code-rule-enforcer.js";
import { readInCheckout } from "../../../../src/engine/code-rule/edit-findings/checkout-file.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import type { AuditResult } from "../../../../src/engine/audit/audit.js";
import type { SteerMetadata } from "../../../../src/engine/code-rule/code-rule.js";
import { loadNativeBinding } from "../../../../src/engine/native/native.js";
import { temporaryDirectories } from "../../../support/hook-events.js";
import { testCodeRuleCatalog } from "../../../support/repository-rules.js";
import { linkFolder } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

vi.mock("node:fs", { spy: true });
vi.mock("node:fs/promises", { spy: true });

const temporaryDirectory = temporaryDirectories("rerail-retry-read-");

const NEEDLE = testCodeRuleCatalog([codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "steer",
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{
    id: "needle",
    violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" },
    forbid: { regex: { pattern: "NEEDLE", source: "file.content" } },
  }],
})]);

/** What the check from disk did: the steers it queued, the audits recorded after the edit's own, how often it opened `src/a.py`. */
interface Retried {
  readonly queued: SteerMetadata[];
  readonly ended: AuditResult[];
  readonly opened: number;
}

/**
 * Checks `src/a.py` once, its evaluation throwing, runs `meanwhile` and ends the turn; with `events`, lets that many
 * events and one more turn end pass.
 */
async function retriedFromDisk(root: string, meanwhile: (enforcer: NativeCodeRuleEnforcer) => Promise<void>, events = 0): Promise<Retried> {
  const generatedText = "a = NEEDLE\n";
  const file = join(root, "src", "a.py");
  await mkdir(join(root, "src"));
  await writeFile(file, generatedText);
  const queued: SteerMetadata[] = [];
  const ended: AuditResult[] = [];
  let started = 0;
  const enforcer = new NativeCodeRuleEnforcer(NEEDLE, {
    workspaceRoot: root, scope: "ai-output", mode: "steer",
    audits: { start: () => `audit-${(started += 1)}`, finish: (_id, result) => void ended.push(result), progress() {}, interrupt() {} },
    steerDelivery: { requestSteer: async (_session, _delivery, _content, metadata) => { queued.push(metadata!); } },
  });
  try {
    await enforcer.openWorkspace("disk");
    vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply").mockImplementationOnce(() => { throw new Error("evaluation failed"); });
    await enforcer.auditGeneratedEdits("disk", {
      revision: 1, checkpoints: ["edit"], edits: [{ path: "src/a.py", language: "python", previousText: "a = 1\n", generatedText }],
    });
    await enforcer.settleGeneratedEdits();
    await meanwhile(enforcer);
    vi.mocked(openSync).mockClear();
    enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    for (let event = 0; event < events; event += 1) {
      enforcer.refreshCodeRules();
      await enforcer.settleGeneratedEdits();
    }
    if (events > 0) enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    return { queued, ended: ended.slice(1), opened: vi.mocked(openSync).mock.calls.filter(([asked]) => String(asked) === file).length };
  } finally {
    vi.restoreAllMocks();
    for (const spied of [realpathSync, openSync, lstatSync, realpath]) vi.mocked(spied).mockReset();
    await enforcer.close();
  }
}

/** `realpath`, in either form, as the system gives it, except for `path`, which it answers with `answer`, `times` times. */
async function realpathOf(path: string, answer: string, times = Number.POSITIVE_INFINITY): Promise<void> {
  const actual = await vi.importActual<typeof Fs>("node:fs");
  const actualPromises = await vi.importActual<typeof FsPromises>("node:fs/promises");
  let left = times;
  const answered = (asked: Fs.PathLike): boolean => String(asked) === path && left-- > 0;
  vi.mocked(realpathSync).mockImplementation((asked, options) => answered(asked) ? answer : actual.realpathSync(asked, options));
  vi.mocked(realpath).mockImplementation(async (asked, options) => answered(asked) ? answer : await actualPromises.realpath(asked, options));
}

/** Runs `change` once, as the check from disk looks at `path` again (`lstatSync`) after opening it. */
async function afterOpening(path: string, change: () => void): Promise<void> {
  const actual = await vi.importActual<typeof Fs>("node:fs");
  let opened = false;
  vi.mocked(openSync).mockImplementation((asked, flags, mode) => {
    opened ||= String(asked) === path;
    return actual.openSync(asked, flags, mode);
  });
  vi.mocked(lstatSync).mockImplementation(((asked: Fs.PathLike, options?: Fs.StatSyncOptions) => {
    if (opened && String(asked) === path) {
      opened = false;
      change();
    }
    return actual.lstatSync(asked, options);
  }) as typeof lstatSync);
}

/** `openSync` as the system gives it, except for `path`, which it refuses as a file this account may not read. */
async function refuseOpen(path: string): Promise<void> {
  const actual = await vi.importActual<typeof Fs>("node:fs");
  vi.mocked(openSync).mockImplementation((asked, flags, mode) => {
    if (String(asked) === path) throw Object.assign(new Error("EACCES: permission denied"), { code: "EACCES" });
    return actual.openSync(asked, flags, mode);
  });
}

// Where names ignore case (Windows, and macOS by default) the realpath spells each name as the disk stores it, not as
// the session wrote it: stood in by a disk that stores the session's `src/a.py` as `Src/A.py`.
it("reads a file whose name the disk stores in another case than the session wrote it", async () => {
  const root = await realpath(await temporaryDirectory());
  const { queued } = await retriedFromDisk(root, () => realpathOf(join(root, "src", "a.py"), join(root, "Src", "A.py")));
  expect(queued).toMatchObject([{ revision: 1, generatedEdit: { violations: [
    { ruleId: "test:needle", path: "src/a.py", span: { startLine: 0, startColumn: 4 } },
  ] } }]);
});

// A folder of the path swapped twice: a link out of the checkout when the file is opened, the checkout's own folder
// when the path is first resolved (a realpath that answers the checkout's path once stands in), and the link again.
it.each([
  "a folder of its path became a link out of the checkout",
  "a folder of its path is a link out of the checkout but at the first look at it",
  "another file took its name after it was opened",
])("reads nothing when %s", async change => {
  const root = await realpath(await temporaryDirectory());
  const outside = await mkdtemp(join(tmpdir(), "rerail-outside-"));
  try {
    const { queued } = await retriedFromDisk(root, async () => {
      if (change.startsWith("a folder")) {
        await writeFile(join(outside, "a.py"), "a = NEEDLE\n");
        await rename(join(root, "src"), join(root, "moved"));
        linkFolder(outside, join(root, "src"));
        if (change.endsWith("first look at it")) await realpathOf(join(root, "src", "a.py"), join(root, "src", "a.py"), 1);
        return;
      }
      // Windows refuses to rename a file over one a handle holds open, but Node's handles let the open file move away.
      const file = join(root, "src", "a.py");
      await afterOpening(file, () => {
        renameSync(file, join(root, "src", "opened.py"));
        writeFileSync(file, "a = NEEDLE\n");
      });
    });
    expect(queued).toEqual([]);
  } finally {
    await removeFolder(outside);
  }
});

// When the check from disk comes, the file is gone, holds no line the agent wrote, or cannot be read: it is read once
// and owed no more, and one that cannot be read is recorded with the failure the edit's own check records.
it.each([
  { change: "it was deleted", failures: [] },
  { change: "another program rewrote the line the agent wrote", failures: [] },
  { change: "it cannot be read", failures: [[{ clauseId: "source", code: "source-incomplete", message: "EACCES: permission denied", path: "src/a.py", stage: "read" }]] },
])("opens the file once and checks it no more when $change", async ({ change, failures }) => {
  const root = await realpath(await temporaryDirectory());
  const file = join(root, "src", "a.py");
  const { ended, opened } = await retriedFromDisk(root, async () => {
    if (change === "it was deleted") await rm(file);
    else if (change === "it cannot be read") await refuseOpen(file);
    else await writeFile(file, "a = 2\n");
  }, 2);
  expect({ opened, failures: ended.map(result => result.failures) }).toEqual({ opened: 1, failures });
});

// A log batch's check of the file holds the queue at the event it brings, where the check from disk of the agent's
// first write waits for it; the agent writes the file again meanwhile, and that write's check throws too.
it("tries a newer write's failed check again when it lands while the check from disk of an older one waits", async () => {
  const root = await realpath(await temporaryDirectory());
  const { queued } = await retriedFromDisk(root, async enforcer => {
    const tryApply = vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply").mockImplementation(() => { throw new Error("evaluation failed"); });
    await enforcer.auditGeneratedEdits("disk", { revision: 2, mode: "log", checkpoints: ["edit"], edits: [{ path: "src/a.py", language: "python", generatedText: "a = NEEDLE\n" }] });
    writeFileSync(join(root, "src", "a.py"), "c = NEEDLE\n");
    await enforcer.auditGeneratedEdits("disk", {
      revision: 3, checkpoints: ["edit"], edits: [{ path: "src/a.py", language: "python", previousText: "a = NEEDLE\n", generatedText: "c = NEEDLE\n" }],
    });
    await enforcer.settleGeneratedEdits();
    tryApply.mockRestore();
  });
  expect(queued).toMatchObject([{ revision: 3, generatedEdit: { violations: [
    { ruleId: "test:needle", path: "src/a.py", span: { startLine: 0, startColumn: 4 } },
  ] } }]);
});

// Where the system cannot say where an open file lies (Windows, macOS), the reader resolves its path again after the
// read: asked for Windows here, with a realpath that answers a place outside the checkout once the file was read, as a
// folder of its path swapped for a link out of the checkout while it was read would.
it("reads nothing where the system cannot say where the open file lies and its path leads out of the checkout once read", async () => {
  const root = await realpath(await temporaryDirectory());
  const file = join(root, "src", "a.py");
  await mkdir(join(root, "src"));
  await writeFile(file, "a = NEEDLE\n");
  const actual = await vi.importActual<typeof Fs>("node:fs");
  vi.mocked(readFileSync).mockImplementationOnce(((fd: number) => {
    vi.mocked(realpathSync).mockImplementation((asked, options) => String(asked) === file ? join(tmpdir(), "a.py") : actual.realpathSync(asked, options));
    return actual.readFileSync(fd);
  }) as typeof readFileSync);
  try {
    expect(() => readInCheckout(root, "src/a.py", MAX_SOURCE_BYTES, "win32")).toThrow(new Error("Source changed location before it could be checked"));
  } finally {
    for (const spied of [readFileSync, realpathSync]) vi.mocked(spied).mockReset();
  }
});
