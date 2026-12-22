// An edit whose native check threw is checked again from the file on disk: the read takes the file only while the
// session's path still names it inside the checkout. node:fs/promises is spied on so a case can answer `realpath` as a
// disk that ignores case does, or change the file while the check looks at it.
import { lstat, mkdir, mkdtemp, open, realpath, rename, writeFile } from "node:fs/promises";
import type * as FsPromises from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { NativeCodeRuleEnforcer } from "../../../../src/engine/code-rule/code-rule-enforcer.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import type { SteerMetadata } from "../../../../src/engine/code-rule/code-rule.js";
import { loadNativeBinding } from "../../../../src/engine/native/native.js";
import { temporaryDirectories } from "../../../support/hook-events.js";
import { testCodeRuleCatalog } from "../../../support/repository-rules.js";
import { linkFolder } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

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

/** Checks `src/a.py` once, its evaluation throwing, runs `meanwhile` and ends the turn: the steers the check from disk queued. */
async function retriedFromDisk(root: string, meanwhile: () => Promise<void>): Promise<SteerMetadata[]> {
  const generatedText = "a = NEEDLE\n";
  await mkdir(join(root, "src"));
  await writeFile(join(root, "src", "a.py"), generatedText);
  const queued: SteerMetadata[] = [];
  const enforcer = new NativeCodeRuleEnforcer(NEEDLE, {
    workspaceRoot: root, scope: "ai-output", mode: "steer",
    steerDelivery: { requestSteer: async (_session, _delivery, _content, metadata) => { queued.push(metadata!); } },
  });
  try {
    await enforcer.openWorkspace("disk");
    vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply").mockImplementationOnce(() => { throw new Error("evaluation failed"); });
    await enforcer.auditGeneratedEdits("disk", {
      revision: 1, checkpoints: ["edit"], edits: [{ path: "src/a.py", language: "python", previousText: "a = 1\n", generatedText }],
    });
    await enforcer.settleGeneratedEdits();
    await meanwhile();
    enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    return queued;
  } finally {
    vi.restoreAllMocks();
    vi.mocked(realpath).mockReset();
    vi.mocked(open).mockReset();
    vi.mocked(lstat).mockReset();
    await enforcer.close();
  }
}

/** `realpath` as the system gives it, except for `path`, which it answers with `answer`. */
async function realpathOf(path: string, answer: string): Promise<void> {
  const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
  vi.mocked(realpath).mockImplementation(async (asked, options) => String(asked) === path ? answer : await actual.realpath(asked, options));
}

/** Runs `change` once, as the check from disk looks at `path` again (`lstat`) after opening it. */
async function afterOpening(path: string, change: () => Promise<void>): Promise<void> {
  const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
  let opened = false;
  vi.mocked(open).mockImplementation(async (asked, flags, mode) => {
    opened ||= String(asked) === path;
    return await actual.open(asked, flags, mode);
  });
  vi.mocked(lstat).mockImplementation(async (asked, options) => {
    if (opened && String(asked) === path) {
      opened = false;
      await change();
    }
    return await actual.lstat(asked, options);
  });
}

// Where names ignore case (Windows, and macOS by default) the realpath spells each name as the disk stores it, not as
// the session wrote it: stood in by a disk that stores the session's `src/a.py` as `Src/A.py`.
it("reads a file whose name the disk stores in another case than the session wrote it", async () => {
  const root = await realpath(await temporaryDirectory());
  const queued = await retriedFromDisk(root, () => realpathOf(join(root, "src", "a.py"), join(root, "Src", "A.py")));
  expect(queued).toMatchObject([{ revision: 1, generatedEdit: { violations: [
    { ruleId: "test:needle", path: "src/a.py", span: { startLine: 0, startColumn: 4 } },
  ] } }]);
});

it.each(["a folder of its path became a link out of the checkout", "another file took its name after it was opened"])(
  "reads nothing when %s", async change => {
    const root = await realpath(await temporaryDirectory());
    const outside = await mkdtemp(join(tmpdir(), "rerail-outside-"));
    try {
      const queued = await retriedFromDisk(root, async () => {
        if (change.startsWith("a folder")) {
          await writeFile(join(outside, "a.py"), "a = NEEDLE\n");
          await rename(join(root, "src"), join(root, "moved"));
          linkFolder(outside, join(root, "src"));
          return;
        }
        // Windows refuses to rename a file over one a handle holds open, but Node's handles let the open file move away.
        const file = join(root, "src", "a.py");
        await afterOpening(file, async () => {
          await rename(file, join(root, "src", "opened.py"));
          await writeFile(file, "a = NEEDLE\n");
        });
      });
      expect(queued).toEqual([]);
    } finally {
      await removeFolder(outside);
    }
  },
);
