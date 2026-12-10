/**
 * C5, two sessions at once (`.plan-release-journeys.md`, Task 13). In a React and TypeScript repository with the
 * candidate set up in Claude Code, a person creates a rule and adds a worktree of the repository beside the checkout.
 * Two Claude Code sessions are open in the checkout at once:
 *
 * - their calls interleave, each writing files of its own that break the rule: each session is steered only for its own
 *   writes, and `/api/violations` records each finding for the session that wrote it;
 * - a change one session makes in the other worktree is stored once, on that session, though the other session's
 *   calls read the worktree too (#534);
 * - when one session writes a file with its edit tool while the other's shell call is running, the file is the first
 *   session's alone, and the other session is not steered for it (#1028; checked from
 *   `FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT`);
 * - a program's write to a file claimed for the first session with `rerail provenance claim` is recorded for it, and
 *   `rerail provenance dispatch` records the first session as the one that started the second (both from that release).
 *
 * Only each session's own (ongoing) findings count: a scan runs in Log and never steers. Each "only its own" is read
 * after a write of the other session's that does break the rule and is recorded, so the other session's audits have run.
 */
import { realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled, awaitFindings, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { addCreatedRule, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type HookRun, type ScriptedSession, type ShellResult, type TurnResult } from "../support/scripted-agent.js";
import { gitAsPerson, useGitIdentity } from "../support/situations.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;

const RULE: CreatedRule = { id: "local:journey-two-call", marker: "twoCall", mode: "steer" };
const BREAKS = `${RULE.marker}();\n`;
const FIRST = "two-sessions-first";
const SECOND = "two-sessions-second";
/** The journey review's step for each session's start (`journeys/review/steps/two-sessions.ts`). */
const START_STEP: Record<string, string> = { [FIRST]: "first-start", [SECOND]: "second-start" };
/** How long the second session's shell call runs while the first session writes with its edit tool (#1028). */
const LONG_CALL_SECONDS = 4;

/** Whose a finding is, and whether it was only logged. */
const owner = (finding: { sessionId: string | null; logged: boolean }): { sessionId: string | null; logged: boolean } => ({ sessionId: finding.sessionId, logged: finding.logged });

describe("two sessions open in one checkout", () => {
  let sandbox: Sandbox | undefined;
  const open = new Map<string, ScriptedSession>();
  let sentinels = 0;
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const session = (sessionId: string): ScriptedSession => {
    const found = open.get(sessionId);
    if (found === undefined) throw new Error(`the session ${sessionId} was not started`);
    return found;
  };
  /** The worktree of the repository beside the checkout. */
  const other = (): string => realpathSync(join(installed().root, "other"));
  const api = () => daemonClient(installed());
  const review = sandboxReview("two-sessions", () => installed(), () => core);
  const own = async (sessionId: string): Promise<RecordedFinding[]> =>
    (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { sessionId, ruleId: RULE.id, since: "0", limit: "200" })).violations;
  const ownIn = async (sessionId: string, file: string): Promise<RecordedFinding[]> => (await own(sessionId)).filter((each) => each.path?.endsWith(file) === true);

  /**
   * `sessionId` writes a new file that breaks the rule and is steered for it, and its audit is waited for: what is read
   * of its findings after this includes whatever its earlier calls recorded.
   */
  const sentinel = async (sessionId: string): Promise<void> => {
    const file = `src/sentinel${++sentinels}.ts`;
    const written = await session(sessionId).write(file, BREAKS);
    expect(steerFor(file, written), `the sentinel write ${file} steers ${sessionId}:\n${written.output}`).toBeDefined();
    await auditSettled(api(), sessionId);
    expect(await ownIn(sessionId, `sentinel${sentinels}.ts`), `the sentinel ${file}'s finding, recorded for ${sessionId}`).toHaveLength(1);
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    sandbox = await createSandbox({ name: "two-sessions" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    useGitIdentity(sandbox);
    // Committed, so the other worktree added at that commit holds the rule too.
    await addCreatedRule(sandbox, RULE, { commit: true });
    gitAsPerson(sandbox, ["worktree", "add", "-q", "--detach", join(sandbox.root, "other"), "HEAD"]);
    for (const sessionId of [FIRST, SECOND]) {
      const started = scriptedSession(sandbox, "claude-code", sessionId);
      await review.step(START_STEP[sessionId]!, (step) => step.sessionEvent(started, () => started.start()));
      open.set(sessionId, started);
    }
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    for (const started of open.values()) await started.stop().catch(() => undefined);
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`two-sessions failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("steers each session only for its own writes when their calls interleave, and records each finding for its writer", async () => {
    // Each session's files are named after it: `src/interleaved-first-1.ts`, and so on.
    const name: Record<string, string> = { [FIRST]: "first", [SECOND]: "second" };
    for (const round of [1, 2]) {
      for (const [sessionId, otherId] of [[FIRST, SECOND], [SECOND, FIRST]] as const) {
        const file = `src/interleaved-${name[sessionId]}-${round}.ts`;
        // The review's steps are named as the files are: `first-edit-1`, and so on.
        await review.step(`${name[sessionId]}-edit-${round}`, async (step) => {
          const turn = await step.agentCall(session(sessionId), () => session(sessionId).write(file, BREAKS));
          expect(steerFor(file, turn), `${RULE.id} steers ${sessionId} for ${file}:\n${turn.output}`).toBeDefined();
          expect(turn.output, `${sessionId}'s steer names no file of ${otherId}'s`).not.toContain(`interleaved-${name[otherId]}-`);
        });
      }
    }
    for (const sessionId of [FIRST, SECOND]) {
      await auditSettled(api(), sessionId);
      const recorded = (await own(sessionId)).map((each) => ({ file: each.path?.replace(/^.*[\\/]/u, "") ?? null, logged: each.logged }));
      expect(recorded.sort((a, b) => String(a.file).localeCompare(String(b.file))), `the findings recorded for ${sessionId}`)
        .toEqual([1, 2].map((round) => ({ file: `interleaved-${name[sessionId]}-${round}.ts`, logged: false })));
    }
  }, STEP_TIMEOUT_MS);

  it("stores a change in another worktree once, on the session that made it, though the other session read the worktree too (#534)", async () => {
    const since = Date.now();
    // Each session runs a command after the worktree was added, so each has read it.
    for (const sessionId of [FIRST, SECOND]) {
      const listed = await session(sessionId).shell("git worktree list");
      expect(listed.status, `${sessionId}: git worktree list:\n${listed.stdout}\n${listed.stderr}`).toBe(0);
    }

    // The first session writes a file that breaks the rule in the other worktree, by a shell call that runs there.
    const writtenThere = await session(FIRST).write("src/elsewhere.ts", BREAKS, { via: "shell", cwd: other() });
    await awaitFindings(api(), { ruleId: RULE.id, since }, "elsewhere.ts");
    // The second session runs a command, then a write of its own whose finding is recorded: its walk of the
    // repository's worktrees has run since the first session's write.
    const looked = await session(SECOND).shell("git log --oneline -1");
    expect(looked.status, `git log:\n${looked.stdout}\n${looked.stderr}`).toBe(0);
    expect(looked.steers, `the second session's command steers it for the first session's write:\n${looked.output}`).toEqual([]);
    await sentinel(SECOND);
    // The first session's next call there, where its steer for the write may come.
    const next = await session(FIRST).shell("git status --short", { cwd: other() });
    await auditSettled(api(), FIRST);

    const { violations } = await api().get<{ violations: RecordedFinding[] }>("/api/violations", { ruleId: RULE.id, since: String(since), limit: "200" });
    expect(violations.filter((each) => each.path?.endsWith("elsewhere.ts") === true).map(owner), "the findings of src/elsewhere.ts, for any session or the repository").toEqual([{ sessionId: FIRST, logged: false }]);
    expect(steerFor("src/elsewhere.ts", writtenThere, next), `${RULE.id} steers the first session for its write in the other worktree:\n${writtenThere.output}\n${next.output}`).toBeDefined();
  }, STEP_TIMEOUT_MS);

  it("gives a file one session writes with its edit tool while the other session's shell call runs to the first session alone", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${core}) predates a write during another session's shell call being only its writer's (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT}, #1028)`);
    const file = "src/overlap.ts";
    const longCall = `sleep ${LONG_CALL_SECONDS}`;
    const before = session(SECOND).hookRuns().length;
    // The second session's shell call writes nothing in the checkout, and runs while the first session writes.
    const running: Promise<ShellResult> = session(SECOND).shell(longCall);
    const callStarted = await callStartedIn(SECOND, () => session(SECOND).hookRuns().slice(before));
    const writeStarted = Date.now();
    const written: TurnResult = await session(FIRST).write(file, BREAKS);
    const writeEnded = Date.now();
    const longTurn = await running;
    const longRuns = session(SECOND).hookRuns().slice(before);

    // The write fell inside the second session's call, from the end of its pre-call hook to the start of its post-call
    // hook; the first session was steered for it, and its finding is the first session's.
    expect(longTurn.status, `${longCall}:\n${longTurn.stdout}\n${longTurn.stderr}`).toBe(0);
    const post = longRuns.find((run) => run.event === "PostToolUse");
    expect({ preEnded: callStarted <= writeStarted, postStarted: post !== undefined && post.startedAt >= writeEnded }, "the write ran inside the second session's call").toEqual({ preEnded: true, postStarted: true });
    expect(steerFor(file, written), `${RULE.id} steers the first session for ${file}:\n${written.output}`).toBeDefined();
    await auditSettled(api(), FIRST);
    await auditSettled(api(), SECOND);
    expect((await ownIn(FIRST, "overlap.ts")).map(owner), `the first session's finding of ${file}`).toEqual([{ sessionId: FIRST, logged: false }]);
    await sentinel(SECOND);
    const taken = (await ownIn(SECOND, "overlap.ts")).map(owner);

    expect(taken, `findings of ${file}, which the first session wrote, recorded for the second session`).toEqual([]);
    expect(longTurn.steers, `the second session is steered for ${file}, which it did not write:\n${longTurn.output}`).toEqual([]);
  }, STEP_TIMEOUT_MS);

  it("records a program's write to a file claimed with `rerail provenance claim` for the session the claim names", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${core}) predates \`rerail provenance claim\` (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT})`);
    const since = Date.now();
    const file = join(installed().repo, "src", "generated.ts");
    const claimed = await installed().rerail(["provenance", "claim", "--session", FIRST, file]);
    expect(claimed.status, `rerail provenance claim:\n${claimed.stdout}\n${claimed.stderr}`).toBe(0);
    expect(claimed.stdout).toContain("Recorded 1 file.");
    // A program writes the file, as a code generator does: no call of either session names it.
    writeFileSync(file, BREAKS);
    const next = await session(FIRST).shell("git status --short");
    expect(next.status, `git status:\n${next.stdout}\n${next.stderr}`).toBe(0);
    const found = await awaitFindings(api(), { ruleId: RULE.id, since }, "generated.ts");
    expect(found.map(owner), `who ${file}'s finding is recorded for`).toEqual([{ sessionId: FIRST, logged: false }]);
  }, STEP_TIMEOUT_MS);

  // Last: a session's lineage applies from its next start or reopen, so no other step meets it.
  it("records the session that started another with `rerail provenance dispatch`", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${core}) predates \`rerail provenance dispatch\` (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT})`);
    const dispatched = await installed().rerail(["provenance", "dispatch", "--session", SECOND, "--by", FIRST]);
    expect(dispatched.status, `rerail provenance dispatch:\n${dispatched.stdout}\n${dispatched.stderr}`).toBe(0);
    expect(dispatched.stdout).toContain(`Recorded who started ${SECOND}.`);
    const { session: recorded } = await api().get<{ session: { dispatchedBy: unknown } }>(`/api/sessions/${SECOND}`);
    expect(recorded.dispatchedBy, `${SECOND}'s lineage`).toEqual({ sessionId: FIRST });
  }, STEP_TIMEOUT_MS);

  /** Waits for the pre-call hook of `sessionId`'s running call (among `runs`) to end, and answers when it ended. */
  async function callStartedIn(sessionId: string, runs: () => HookRun[]): Promise<number> {
    const deadline = Date.now() + 30_000;
    while (Date.now() < deadline) {
      const pre = runs().find((run) => run.event === "PreToolUse");
      if (pre !== undefined) return pre.endedAt;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    throw new Error(`${sessionId}'s shell call did not reach its PreToolUse hook's answer within 30 s`);
  }
});
