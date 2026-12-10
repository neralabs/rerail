/**
 * C3, shell writes (`.plan-release-journeys.md`, Task 12). In a React and TypeScript repository with the candidate set
 * up in Claude Code, Cursor and Codex, a person creates a rule and adds a worktree of the repository beside the checkout. Each
 * coding agent's session, started in the main checkout, writes files with a command in its shell:
 *
 * - a file in the checkout is checked at the command's result, and the steer comes in the answer to that result (#865);
 * - a file in the other worktree, by a command that runs there (the hook names that folder), is recorded as the
 *   session's and steers it: the walk of the repository's worktrees finds it after the hook answers, so the steer
 *   comes with the session's next call;
 * - for Cursor too, whose hook names each call's folder by its `cwd` (#1325);
 * - a command that runs in the checkout and starts with `cd <other worktree> &&` writes a file there, and Rerail records
 *   it for the session that ran it, in Steer (#1030).
 *
 * The last two are checked from the first core release with that fix (`FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT`).
 *
 * Codex's edit tool, `apply_patch`, writes a file in the checkout: it is checked at the patch's result and steers the
 * session (from `FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT`).
 *
 * Only the session's own (ongoing) findings count: a scan runs in Log and never steers.
 */
import { existsSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled, awaitFindings, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { addCreatedRule, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import type { JourneyReview, StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { inFolderCommand, scriptedSession, shellWriteCommand, steerFor, type Host, type ScriptedSession, type Steer, type TurnResult } from "../support/scripted-agent.js";
import { gitAsPerson, useGitIdentity } from "../support/situations.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;

const HOSTS: Host[] = ["claude-code", "cursor"];
/** The coding agent the journey review shows (`journeys/review/steps/shell-writes.ts`); Cursor runs the same steps unrecorded. */
const REVIEWED_HOST: Host = "claude-code";
const RULE: CreatedRule = { id: "local:journey-shell-call", marker: "shellCall", mode: "steer" };
const BREAKS = `${RULE.marker}();\n`;

/**
 * Records on `step` a steer for `file` that came with the session's next call and not in the write's own turn: a late
 * steer.
 */
const markLateSteer = (step: StepContext, file: string, written: TurnResult, next: TurnResult): void => {
  if (steerFor(file, written) === undefined && steerFor(file, next) !== undefined) step.steer("late");
};

/** Whose a finding is, and whether it was only logged. */
const owner = (finding: { sessionId: string | null; logged: boolean }): { sessionId: string | null; logged: boolean } => ({ sessionId: finding.sessionId, logged: finding.logged });

describe("files a coding agent writes with a shell command", () => {
  let sandbox: Sandbox | undefined;
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  /** The worktree of the repository beside the checkout. */
  const other = (): string => realpathSync(join(installed().root, "other"));
  const api = () => daemonClient(installed());
  /** The journey review's steps: recorded for the reviewed coding agent, run unrecorded for the others. */
  const reviews = {
    recorded: sandboxReview("shell-writes", () => installed(), () => core),
    unrecorded: sandboxReview("shell-writes", () => installed(), () => core, { record: false }),
  };
  const review = (host: Host): JourneyReview => (host === REVIEWED_HOST ? reviews.recorded : reviews.unrecorded);
  const violations = async (query: Record<string, string>): Promise<RecordedFinding[]> =>
    (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { ruleId: RULE.id, since: "0", limit: "200", ...query })).violations;
  const inSession = async (host: Host, sessionId: string, run: (session: ScriptedSession) => Promise<void>): Promise<void> => {
    const session = scriptedSession(installed(), host, sessionId);
    await session.start();
    try {
      await run(session);
    } finally {
      await session.stop();
    }
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    sandbox = await createSandbox({ name: "shell-writes" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: [...HOSTS, "codex"] });
    useGitIdentity(sandbox);
    // Committed, so the other worktree added at that commit holds the rule too.
    await addCreatedRule(sandbox, RULE, { commit: true });
    gitAsPerson(sandbox, ["worktree", "add", "-q", "--detach", join(sandbox.root, "other"), "HEAD"]);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`shell-writes failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  for (const host of HOSTS) {
    it(`${host}: a file written by a shell command is checked at the command's result, and steers the session (#865)`, async () => {
      const sessionId = `shell-writes-${host}`;
      await inSession(host, sessionId, async (session) => {
        await review(host).step("shell-write", async (step) => {
          const written = await step.agentCall(session, () => session.write(`src/shell-${host}.ts`, BREAKS, { via: "shell" }));
          expect(written.steeredAtResult, `${RULE.id} steers ${host} in the answer to the command's result:\n${written.output}`).toBe(true);
          expect(written.output).toContain(RULE.id);
        });
        await auditSettled(api(), sessionId);
      });
      const own = await violations({ sessionId });
      expect(own.map((each) => ({ path: each.path, logged: each.logged })), "the session's own findings of the rule").toEqual([{ path: expect.stringMatching(new RegExp(`shell-${host}\\.ts$`, "u")), logged: false }]);
    }, STEP_TIMEOUT_MS);
  }

  // Codex writes through its shell on every version (each journey's Codex session does); its edit tool, `apply_patch`,
  // reaches its hooks from Codex 0.124.0, and Rerail reads that call's files from the patch.
  it("codex: a file its edit tool (apply_patch) writes is checked at the patch's result, and steers the session", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${core}) predates reading Codex's apply_patch calls (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT})`);
    const sessionId = "shell-writes-codex-patch";
    await inSession("codex", sessionId, async (session) => {
      const written = await session.write("src/patch-codex.ts", BREAKS, { via: "edit-tool" });
      expect(written.steeredAtResult, `${RULE.id} steers codex in the answer to the patch's result:\n${written.output}`).toBe(true);
      await auditSettled(api(), sessionId);
    });
    const own = await violations({ sessionId });
    expect(own.map((each) => ({ path: each.path, logged: each.logged })), "the session's own findings of the rule").toEqual([{ path: expect.stringMatching(/patch-codex\.ts$/u), logged: false }]);
  }, STEP_TIMEOUT_MS);

  /**
   * The session writes a file that breaks the rule in the other worktree, by a shell call that runs there, and makes one
   * more call there. Answers who the finding is recorded for and the steer for the write, from either call. The write is
   * `step`'s tool call; the call after it only brings a late steer.
   */
  const writeInOtherWorktree = async (host: Host, step: StepContext): Promise<{ sessionId: string; owners: Array<ReturnType<typeof owner>>; steer: Steer | undefined; output: string }> => {
    const sessionId = `shell-writes-other-${host}`;
    const since = Date.now();
    const file = `src/other-${host}.ts`;
    let result = { sessionId, owners: [] as Array<ReturnType<typeof owner>>, steer: undefined as Steer | undefined, output: "" };
    await inSession(host, sessionId, async (session) => {
      const written = await step.agentCall(session, () => session.write(file, BREAKS, { via: "shell", cwd: other() }));
      // The write is checked and recorded, for whoever Rerail takes it to be, before the next call.
      const owners = (await awaitFindings(api(), { ruleId: RULE.id, since }, `other-${host}.ts`)).map(owner);
      const next = await session.shell("git status --short", { cwd: other() });
      markLateSteer(step, file, written, next);
      result = { sessionId, owners, steer: steerFor(file, written, next), output: `${written.output}\n${next.output}` };
    });
    return result;
  };

  it("claude-code: a file a shell command writes in another worktree, running there, is the session's and steers it", async () => {
    await review("claude-code").step("other-worktree", async (step) => {
      const { sessionId, owners, steer, output } = await writeInOtherWorktree("claude-code", step);
      expect(owners, "who the finding is recorded for").toEqual([{ sessionId, logged: false }]);
      expect(steer, `${RULE.id} steers claude-code for its write in the other worktree:\n${output}`).toBeDefined();
    });
  }, STEP_TIMEOUT_MS);

  it("cursor: a file a shell command writes in another worktree, running there, is the session's and steers it", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${core}) predates a Cursor session's write in another worktree being its own (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT}, #1325)`);
    await review("cursor").step("other-worktree", async (step) => {
      const { sessionId, owners, steer, output } = await writeInOtherWorktree("cursor", step);
      expect(owners, "who the finding is recorded for").toEqual([{ sessionId, logged: false }]);
      expect(steer, `${RULE.id} steers cursor for its write in the other worktree:\n${output}`).toBeDefined();
    });
  }, STEP_TIMEOUT_MS);

  it("records a `cd <other worktree> && …` shell write for the session that ran it, in Steer", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${core}) predates a \`cd <other worktree> && …\` write being its writer's (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT}, #1030)`);
    const sessionId = "shell-writes-cd";
    const since = Date.now();
    const file = join(other(), "src", "cdWrite.ts");
    let found: RecordedFinding[] = [];
    await review("claude-code").step("cd-write", async (step) => {
      await inSession("claude-code", sessionId, async (session) => {
        // One command, run where the session started: it moves to the other worktree, then writes there.
        const ran = await step.agentCall(session, () => session.shell(inFolderCommand("claude-code", other(), shellWriteCommand("claude-code", join("src", "cdWrite.ts"), BREAKS))));
        expect(ran.status, `${ran.stdout}\n${ran.stderr}`).toBe(0);
        expect(existsSync(file), `the command wrote ${file}`).toBe(true);
        found = await awaitFindings(api(), { ruleId: RULE.id, since }, "cdWrite.ts");
      });
      expect(found.map(owner), `who ${file}'s finding is recorded for`).toEqual([{ sessionId, logged: false }]);
    });
  }, STEP_TIMEOUT_MS);
});
