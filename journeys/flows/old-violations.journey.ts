/**
 * C2, old violations (`.plan-release-journeys.md`, Task 12). In a React and TypeScript repository with the candidate set
 * up in Claude Code, a person creates a rule and commits files that already break it, then prepares a branch, a
 * rebase and a stash that rewrite one of them. Two Claude Code sessions are open in the checkout:
 *
 * - the committed files steer no one when the sessions start;
 * - a one-line edit of such a file, by the edit tool and by a shell command, reports only the changed line, also in a
 *   file the person had already changed and not staged (#473);
 * - `git checkout`, `git rebase` and `git stash pop`, run by the first session as shell commands, rewrite the file with
 *   more lines that break the rule, and steer neither session (#411; `git stash pop` from
 *   `FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT`, #1326).
 *
 * Each "steers no one" is read after a write that does break the rule, in the same session: its finding is recorded,
 * so the audits after the Git command have run when the session's findings are read. Only the session's own (ongoing)
 * findings count: a scan runs in Log and never steers.
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { addCreatedRule, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import type { StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type ScriptedSession, type ShellResult, type TurnResult } from "../support/scripted-agent.js";
import { commitFiles, currentBranch, gitAsPerson, useGitIdentity } from "../support/situations.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;

const RULE: CreatedRule = { id: "local:journey-old-call", marker: "oldCall", mode: "steer" };
const CALL = `${RULE.marker}()`;
const WRITER = "old-violations-writer";
const BYSTANDER = "old-violations-bystander";

/** A committed file whose first line breaks the rule; the session's one-line edit adds a break on line 3. */
const before = `${CALL};\nexport const a = 1;\nexport const b = 2;\n`;
const edited = `${CALL};\nexport const a = 1;\nexport const b = ${CALL};\n`;
/** The same, in a file the person changed on line 2 before the session and did not stage. */
const dirtyBefore = `${CALL};\nexport const a = 10;\nexport const b = 2;\n`;
const dirtyEdited = `${CALL};\nexport const a = 10;\nexport const b = ${CALL};\n`;

/** The file the Git commands rewrite, on each branch and in the stash: every version breaks the rule more. */
const MOVED = "src/moved.ts";
const MOVED_BASE = `${CALL};\nexport const v = 1;\n`;
const MOVED_OTHER = `${CALL};\nexport const v = 1;\nexport const w = ${CALL};\n`;
const MOVED_MAIN = `${CALL};\nexport const v = 1;\nexport const u = ${CALL};\n`;
const MOVED_STASHED = `${MOVED_MAIN}export const s = ${CALL};\n`;

describe("old violations in a repository", () => {
  let sandbox: Sandbox | undefined;
  let writer: ScriptedSession | undefined;
  let bystander: ScriptedSession | undefined;
  let main = "";
  let sentinels = 0;
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const api = () => daemonClient(installed());
  const review = sandboxReview("old-violations", () => installed(), () => core);
  const own = async (sessionId: string): Promise<RecordedFinding[]> =>
    (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { sessionId, ruleId: RULE.id, since: "0", limit: "200" })).violations;
  const ownIn = async (sessionId: string, file: string): Promise<RecordedFinding[]> => (await own(sessionId)).filter((each) => each.path?.endsWith(file) === true);
  const session = (which: ScriptedSession | undefined): ScriptedSession => {
    if (which === undefined) throw new Error("the session was not started");
    return which;
  };

  /**
   * `sessionId` writes a new file that breaks the rule and is steered for it, and its audit is waited for: the
   * session's findings read after it include whatever the steps before it recorded.
   */
  const sentinel = async (open: ScriptedSession, sessionId: string): Promise<void> => {
    const file = `src/sentinel${++sentinels}.ts`;
    const written = await open.write(file, `${CALL};\n`);
    expect(steerFor(file, written), `the sentinel write ${file} steers:\n${written.output}`).toBeDefined();
    await auditSettled(api(), sessionId);
    expect(await ownIn(sessionId, `sentinel${sentinels}.ts`), `the sentinel ${file}'s finding`).toHaveLength(1);
  };

  /**
   * The session's one-line edit is steered in its own turn and reported on line 3 of `file` alone, never on its line 1.
   * Which lead the steer opens with is not this check's subject.
   */
  const expectOnlyChangedLine = async (file: string, turn: TurnResult): Promise<void> => {
    const steer = steerFor(file, turn);
    expect(steer, `the edit of ${file} steers:\n${turn.output}`).toBeDefined();
    expect(steer!.text, "the steer names the changed line").toContain(`${file}:3:`);
    expect(turn.output, "the steer names no line the edit did not change (an edit made while the session's code rules open is reported whole: #1439)").not.toContain(`${file}:1:`);
    await auditSettled(api(), WRITER);
    expect(await ownIn(WRITER, file), `the session's findings in ${file}`).toHaveLength(1);
  };

  /**
   * Runs `command` as the writer's shell call, then a write of the writer's that breaks the rule. Answers the command's
   * turn and the findings the session recorded from the command to that write, which are the write's alone when the
   * command's rewrite is no write of the session's. The command is recorded as `step`'s tool call when given: only one
   * Git command is a step of the review.
   */
  const rewrite = async (command: string, step?: StepContext): Promise<{ ran: ShellResult; recorded: Array<string | null>; sentinelFile: RegExp }> => {
    const before = new Set((await own(WRITER)).map((each) => each.id));
    const writing = session(writer);
    const run = () => writing.shell(command);
    const ran = await (step === undefined ? run() : step.agentCall(writing, run));
    expect(ran.status, `${command}:\n${ran.stdout}\n${ran.stderr}`).toBe(0);
    await sentinel(session(writer), WRITER);
    const recorded = (await own(WRITER)).filter((each) => !before.has(each.id)).map((each) => each.path);
    return { ran, recorded, sentinelFile: new RegExp(`sentinel${sentinels}\\.ts$`, "u") };
  };

  /** What `rewrite` answers when the command steered no one: no steer in its turn, and no finding but the next write's. */
  const expectSteeredNoOne = (command: string, { ran, recorded, sentinelFile }: Awaited<ReturnType<typeof rewrite>>): void => {
    expect(ran.steers, `${command} steers the session that ran it:\n${ran.output}`).toEqual([]);
    expect(recorded, `findings recorded for the session from ${command} to its next write`).toEqual([expect.stringMatching(sentinelFile)]);
  };

  const expectRewriteSteersNoOne = async (command: string, step?: StepContext): Promise<void> => {
    expectSteeredNoOne(command, await rewrite(command, step));
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    sandbox = await createSandbox({ name: "old-violations" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    useGitIdentity(sandbox);
    // Committed before the branches, so every branch the Git commands switch to holds the rule.
    await addCreatedRule(sandbox, RULE, { commit: true });

    // The person's history: files that already break the rule, and the branches, the rebase and the stash that rewrite one.
    main = currentBranch(sandbox);
    commitFiles(sandbox, { "src/legacyTool.ts": before, "src/legacyShell.ts": before, "src/legacyDirty.ts": before, [MOVED]: MOVED_BASE }, "Code from before the rule");
    gitAsPerson(sandbox, ["checkout", "-q", "-b", "other"]);
    commitFiles(sandbox, { [MOVED]: MOVED_OTHER }, "More calls on another branch");
    gitAsPerson(sandbox, ["checkout", "-q", "-b", "topic", main]);
    commitFiles(sandbox, { "src/topic.ts": "export const t = 1;\n" }, "A topic branch");
    gitAsPerson(sandbox, ["checkout", "-q", main]);
    commitFiles(sandbox, { [MOVED]: MOVED_MAIN }, "More calls on the main branch");
    writeFileSync(join(sandbox.repo, MOVED), MOVED_STASHED);
    gitAsPerson(sandbox, ["stash", "push", "-q", "-m", "journey work"]);
    // A change the person makes on line 2 and does not stage, before any session (#473's first case).
    writeFileSync(join(sandbox.repo, "src", "legacyDirty.ts"), dirtyBefore);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await writer?.stop().catch(() => undefined);
    await bystander?.stop().catch(() => undefined);
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`old-violations failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("steers neither session when they start in a checkout whose committed files break the rule", async () => {
    const writing = scriptedSession(installed(), "claude-code", WRITER);
    writer = writing;
    bystander = scriptedSession(installed(), "claude-code", BYSTANDER);
    await review.step("session-start", (step) => step.sessionEvent(writing, () => writing.start()));
    await bystander.start();
    await sentinel(writer, WRITER);
    await sentinel(bystander, BYSTANDER);
    for (const sessionId of [WRITER, BYSTANDER]) {
      const legacy = (await own(sessionId)).filter((each) => /legacy|moved/u.test(each.path ?? ""));
      expect(legacy, `findings of the committed files recorded for ${sessionId}`).toEqual([]);
    }
  }, STEP_TIMEOUT_MS);

  it("reports only the changed line of a one-line edit by the edit tool", async () => {
    await review.step("one-line-edit", async (step) => {
      const writing = session(writer);
      await expectOnlyChangedLine("src/legacyTool.ts", await step.agentCall(writing, () => writing.write("src/legacyTool.ts", edited)));
    });
  }, STEP_TIMEOUT_MS);

  it("reports only the changed line of a one-line edit by a shell command (#473)", async () => {
    await expectOnlyChangedLine("src/legacyShell.ts", await session(writer).write("src/legacyShell.ts", edited, { via: "shell" }));
  }, STEP_TIMEOUT_MS);

  it("reports only the changed line of a shell edit to a file the person had changed and not staged (#473)", async () => {
    await expectOnlyChangedLine("src/legacyDirty.ts", await session(writer).write("src/legacyDirty.ts", dirtyEdited, { via: "shell" }));
  }, STEP_TIMEOUT_MS);

  it("steers no one when `git checkout` rewrites the file (#411)", async () => {
    // The session commits its edits, as an agent does before it changes branch; a commit rewrites no file.
    await expectRewriteSteersNoOne("git add -A && git commit -q -m edits");
    await review.step("switch-branch", (step) => expectRewriteSteersNoOne("git checkout -q other", step));
  }, STEP_TIMEOUT_MS);

  it("steers no one when `git rebase` rewrites the file, and brings back the session's committed edits (#411)", async () => {
    await expectRewriteSteersNoOne("git checkout -q topic");
    await expectRewriteSteersNoOne(`git rebase -q ${main}`);
  }, STEP_TIMEOUT_MS);

  it("steers no one when `git stash pop` rewrites the file (#411)", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${core}) predates \`git stash pop\` steering no one (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT}, #1326)`);
    const popped = await rewrite("git stash pop -q");
    expectSteeredNoOne("git stash pop -q", popped);
  }, STEP_TIMEOUT_MS);

  it("steers the other open session for none of it", async () => {
    const turn = await session(bystander).shell("git status --short");
    expect(turn.steers, `the bystander's next command:\n${turn.output}`).toEqual([]);
    await sentinel(session(bystander), BYSTANDER);
    expect((await own(BYSTANDER)).filter((each) => !/sentinel/u.test(each.path ?? "")), "the bystander's findings other than its own writes").toEqual([]);
  }, STEP_TIMEOUT_MS);
});
