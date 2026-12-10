/**
 * C6, day two (`.plan-release-journeys.md`, Task 13). The candidate was set up in a Python repository on an earlier day,
 * for Claude Code, with a rule a person created; the daemon stopped since, as when the computer restarts.
 * Every hook here starts the daemon as on a person's computer, where nothing turns autostart off:
 *
 * - a new session's start starts the stopped daemon, the candidate's, on the port set-up was given, and the session is
 *   checked;
 * - a session goes on when its daemon is killed: the next hook lets its call go and starts a new daemon, and the
 *   session is checked again;
 * - a second repository is set up, React and TypeScript, with packs the first does not run: after a daemon restart, a
 *   session in the first repository edits a file in the second, which is checked by the second's rules, and another
 *   session's hooks do not wait for that edit's compile (#933);
 * - a session in a worktree of the second repository whose main checkout was deleted is told Rerail is on only as it is
 *   checked: its write steers it and is recorded (#799).
 *
 * Only each session's own (ongoing) findings count: a scan runs in Log and never steers.
 */
import { spawnSync } from "node:child_process";
import { realpathSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { auditSettled, awaitFindings } from "../support/audit.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { addCreatedRule, type CreatedRule } from "../support/created-rule.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { assertCandidateInstalled, AUTOSTART_ALLOWED, setUpRerail, startRerailIn } from "../support/install.js";
import type { StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { buildRepository, createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type HookRun, type ScriptedSession, type TurnResult } from "../support/scripted-agent.js";
import { gitAsPerson, useGitIdentity } from "../support/situations.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;
/** How long a daemon a hook started in the background may take to answer. */
const DAEMON_UP_WITHIN_MS = 60_000;
/** How much longer than the warm median the cold edit's PreToolUse must take, or the run shows no compile to wait on (#933). */
const LEAST_COLD_EXTRA_MS = 200;
/** The share of the cold edit's extra time the other session's hooks may rise by while it runs (#933). */
const MOST_RISE_SHARE = 0.5;
/** The first repository's calls timed alone, for its hooks' own round trip. */
const BASELINE_CALLS = 5;

const RULE: CreatedRule = { id: "local:journey-day-two-call", marker: "dayTwoCall", mode: "steer" };
const BREAKS = `${RULE.marker}();\n`;
/** The second repository's own rule, created there: it runs in that repository and not the first. */
const SECOND_RULE: CreatedRule = { id: "local:journey-second-call", marker: "secondCall", mode: "steer" };
const SECOND_BREAKS = `${SECOND_RULE.marker}();\n`;

/** Whether a process with this id runs. */
function running(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    // EPERM: it runs, as another user's process.
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

/** The pid the Rerail home's `daemon.json` records, or none while the file is absent, as while no daemon runs. */
function recordedPid(sandbox: Sandbox): number | undefined {
  let state: ReturnType<typeof readDaemonFile>;
  try {
    state = readDaemonFile(sandbox);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    throw error;
  }
  const { pid } = state;
  if (typeof pid !== "number") throw new Error(`daemon.json records no pid: ${JSON.stringify(pid)}`);
  return pid;
}

/** How long a hook took, from its spawn to its answer. */
const took = (run: HookRun): number => run.endedAt - run.startedAt;

/** `session`'s write, as `step`'s tool call when given: not every write is a step of the review. */
const writeAs = (session: ScriptedSession, file: string, text: string, options: { cwd?: string }, step?: StepContext): Promise<TurnResult> =>
  step === undefined ? session.write(file, text, options) : step.agentCall(session, () => session.write(file, text, options));

/** Marks `step`'s steer late when it came only at the call after the write. */
const markLate = (step: StepContext | undefined, next: TurnResult | undefined, steer: unknown): void => {
  if (next !== undefined && steer !== undefined) step?.steer("late");
};

describe("Rerail on day two", () => {
  let sandbox: Sandbox | undefined;
  let candidate: CandidateSet;
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const api = () => daemonClient(installed());
  const review = sandboxReview("day-two", () => installed(), () => candidate.core);
  /** The second repository's main checkout, and a worktree of it beside it. */
  const second = (): string => join(installed().root, "second");
  const feature = (): string => join(installed().root, "second-feature");
  /** A Claude Code session whose hooks may start the daemon, as on a person's computer. */
  const autostarting = (sessionId: string, cwd?: string): ScriptedSession =>
    scriptedSession(installed(), "claude-code", sessionId, { env: AUTOSTART_ALLOWED, ...(cwd === undefined ? {} : { cwd }) });
  const inSession = async (open: ScriptedSession, run: (session: ScriptedSession) => Promise<void>): Promise<void> => {
    try {
      await run(open);
    } finally {
      await open.stop();
    }
  };
  /**
   * `session` writes `file` with `text`, which breaks a rule, and is steered for it in the write's turn or, when the
   * audit outlasts the hook's wait, at its next call; the finding is recorded for the session. The write is `step`'s
   * tool call when given.
   */
  const expectSteered = async (session: ScriptedSession, sessionId: string, file: string, text: string, ruleId: string, cwd?: string, step?: StepContext): Promise<void> => {
    const since = Date.now() - 1_000;
    const written: TurnResult = await writeAs(session, file, text, cwd === undefined ? {} : { cwd }, step);
    const next = steerFor(file, written) === undefined ? await session.shell("git status --short", cwd === undefined ? {} : { cwd }) : undefined;
    const steer = steerFor(file, written, next);
    markLate(step, next, steer);
    expect(steer, `${ruleId} steers ${sessionId} for ${file}:\n${written.output}\n${next?.output ?? ""}`).toBeDefined();
    await auditSettled(api(), sessionId);
    const found = await awaitFindings(api(), { ruleId, since }, file.replace(/^.*\//u, ""));
    expect(found.map((each) => ({ sessionId: each.sessionId, logged: each.logged })), `who ${file}'s finding is recorded for`).toEqual([{ sessionId, logged: false }]);
  };

  let secondReady: Promise<void> | undefined;
  /**
   * The person sets up a second repository, a React and TypeScript one whose packs the first, Python, repository does
   * not run, and adds a rule there. Once per run, for whichever case needs it first.
   */
  const secondRepository = (): Promise<void> => {
    secondReady ??= (async () => {
      buildRepository(second(), "react-ts");
      const { summary } = await startRerailIn(installed(), second());
      expect(summary, "rerail start's summary in the second repository").toContain(`Rerail is on in ${basename(second())}`);
      // Committed, so the worktree added from the second repository later holds the rule too.
      await addCreatedRule(installed(), SECOND_RULE, { cwd: second(), commit: true });
      const firstPacks = await packsOn(installed().repo);
      const onlySecond = [...(await packsOn(second()))].filter((pack) => !firstPacks.has(pack));
      expect(onlySecond.length, `packs on in the second repository and not the first (the first runs ${[...firstPacks].join(", ")})`).toBeGreaterThan(0);
    })();
    return secondReady;
  };
  /** The packs whose rules are on in the repository of `checkout`. */
  const packsOn = async (checkout: string): Promise<Set<string>> => {
    const { repositories } = await api().get<{ repositories: Array<{ repositoryKey: string; name: string }> }>("/api/repositories");
    const repository = repositories.find((each) => each.name === basename(checkout));
    expect(repository, `the repository ${basename(checkout)} among ${JSON.stringify(repositories)}`).toBeDefined();
    const { rules } = await api().get<{ rules: Array<{ source: { kind: string; id: string }; on: boolean }> }>("/api/repository/rules", { repository: repository!.repositoryKey, checkout: realpathSync(checkout) });
    return new Set(rules.filter((rule) => rule.on && rule.source.kind === "pack").map((rule) => rule.source.id));
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: "day-two", repo: "python" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    await addCreatedRule(sandbox, RULE);
    useGitIdentity(sandbox);
    // The day ends: the daemon stops, as when the computer shuts down.
    const stopped = await sandbox.rerail(["daemon", "stop"]);
    expect(stopped.status, `rerail daemon stop\n${stopped.stdout}\n${stopped.stderr}`).toBe(0);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`day-two failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("starts the stopped daemon at a new session's start, the candidate's on set-up's port, and checks the session", async () => {
    expect(recordedPid(installed()), "daemon.json while the daemon is stopped").toBeUndefined();
    const sessionId = "day-two-morning";
    await inSession(autostarting(sessionId), async (session) => {
      await review.step("session-start", async (step) => {
        const note = await step.sessionEvent(session, () => session.start());
        expect(note, "the session's start says Rerail is on").toContain("Rerail is on in this repo");
      });
      // The daemon writes daemon.json once it listens, which may come after the hook's answer.
      await vi.waitFor(() => assertCandidateInstalled(installed(), candidate.core), { timeout: DAEMON_UP_WITHIN_MS, interval: 250 });
      expect(readDaemonFile(installed()).port, "the port the daemon the hook started listens on").toBe(installed().ports.first);
      await review.step("edit", (step) => expectSteered(session, sessionId, "src/morning.ts", BREAKS, RULE.id, undefined, step));
    });
  }, STEP_TIMEOUT_MS);

  it("lets a session go on when its daemon is killed, and checks it again once its hook has started a new one", async () => {
    const sessionId = "day-two-killed";
    await inSession(autostarting(sessionId), async (session) => {
      await session.start();
      await expectSteered(session, sessionId, "src/beforeKill.ts", BREAKS, RULE.id);

      // The sandbox's own daemon, by the pid its Rerail home records, is killed with no chance to clean up.
      const killed = recordedPid(installed());
      expect(killed, "the pid daemon.json records").toBeDefined();
      process.kill(killed!, "SIGKILL");
      await vi.waitFor(() => {
        if (running(killed!)) throw new Error(`the daemon ${killed} still runs`);
      }, { timeout: 10_000, interval: 100 });

      // The next call goes ahead: its hooks answer (a hook that fails throws) and it runs.
      await review.step("after-kill", async (step) => {
        const next = await step.agentCall(session, () => session.shell("git status --short"));
        expect(next.status, `git status after the kill:\n${next.stdout}\n${next.stderr}`).toBe(0);
      });
      // A hook started a new daemon in the background, for the session's next event.
      await vi.waitFor(async () => {
        const pid = recordedPid(installed());
        if (pid === undefined || pid === killed || !running(pid)) throw new Error(`no new daemon runs yet (daemon.json records ${String(pid)})`);
        await api().get("/api/repositories");
      }, { timeout: DAEMON_UP_WITHIN_MS, interval: 250 });
      await assertCandidateInstalled(installed(), candidate.core);
      expect(readDaemonFile(installed()).port, "the port the new daemon listens on").toBe(installed().ports.first);
      await review.step("steered-again", (step) => expectSteered(session, sessionId, "src/afterKill.ts", BREAKS, RULE.id, undefined, step));
    });
  }, STEP_TIMEOUT_MS);

  /**
   * The measurement, as #933 reproduces it: right after a daemon restart, a session in the first repository edits a
   * file in the second repository, whose rules no one has loaded since (the edit's capture of the file's prior text is
   * where they compile), while another session in the first repository keeps making calls. Each hook's round trip is
   * timed from its spawn to its answer (wall-clock timestamps around each spawn). The edit breaks the second repository's
   * rule and is steered and recorded, so its rules are known to have loaded.
   *
   * The bound is relative to the cold edit, so it scales with the runner's speed. The issue is a hook waiting on another
   * repository's compile; a fixed bound cannot tell waiting from not waiting when the compile is fast (about 0.5 s on a
   * fast Mac, about 3 s in the issue). The cold edit's extra time is its PreToolUse less the timed session's warm median
   * alone; it must be at least 200 ms, or the run had no compile to wait on and proves nothing. The timed session's rise
   * is its slowest hook that overlaps the edit's hooks less its slowest hook alone; it must stay under half the cold
   * edit's extra time. A hook that waits for the compile rises by about all of it.
   */
  it("does not make another session's hooks wait for a first edit's compile in a second repository after a restart (#933)", async () => {
    await secondRepository();
    // A restart: no repository's rules are loaded.
    for (const step of [["daemon", "stop"], ["daemon", "start"]]) {
      const ran = await installed().rerail(step);
      expect(ran.status, `rerail ${step.join(" ")}\n${ran.stdout}\n${ran.stderr}`).toBe(0);
    }

    const timedId = "day-two-timed";
    const editorId = "day-two-editor";
    const timed = scriptedSession(installed(), "claude-code", timedId);
    const editor = scriptedSession(installed(), "claude-code", editorId);
    await inSession(timed, async () => {
      await inSession(editor, async () => {
        await timed.start();
        await editor.start();
        // The first repository's rules load again, then the timed session's calls are timed alone.
        await expectSteered(timed, timedId, "src/warm.ts", BREAKS, RULE.id);
        await editor.shell("git status --short");
        const baselineFrom = timed.hookRuns().length;
        for (let call = 0; call < BASELINE_CALLS; call++) await timed.shell("git status --short");
        const alone = timed.hookRuns().slice(baselineFrom);
        const slowestAlone = Math.max(...alone.map(took));

        // The editor's first edit in the second repository; the timed session's calls go on until it is done.
        const since = Date.now() - 1_000;
        const editFrom = editor.hookRuns().length;
        const duringFrom = timed.hookRuns().length;
        let done = false;
        const coldEdit = editor.write(join(second(), "src", "cold.ts"), SECOND_BREAKS).finally(() => {
          done = true;
        });
        while (!done) await timed.shell("git status --short");
        const edited = await coldEdit;

        const editRuns = editor.hookRuns().slice(editFrom);
        const windowStart = Math.min(...editRuns.map((run) => run.startedAt));
        const windowEnd = Math.max(...editRuns.map((run) => run.endedAt));
        const overlapping = timed.hookRuns().slice(duringFrom).filter((run) => run.startedAt < windowEnd && run.endedAt > windowStart);
        const report = {
          timedAloneMs: alone.map(took),
          coldEditMs: editRuns.map((run) => `${run.event} ${took(run)}`),
          timedDuringMs: overlapping.map((run) => `${run.event} ${took(run)}`),
        };
        console.info(`day-two #933 timings: ${JSON.stringify(report)}`);

        // The edit was checked by the second repository's rules: steered in its turn or at the editor's next call.
        const next = steerFor("src/cold.ts", edited) === undefined ? await editor.shell("git status --short") : undefined;
        expect(steerFor("src/cold.ts", edited, next), `${SECOND_RULE.id} steers the editor for its edit in the second repository:\n${edited.output}\n${next?.output ?? ""}`).toBeDefined();
        const found = await awaitFindings(api(), { ruleId: SECOND_RULE.id, since }, "cold.ts");
        expect(found.map((each) => ({ sessionId: each.sessionId, logged: each.logged })), "who the cold edit's finding is recorded for").toEqual([{ sessionId: editorId, logged: false }]);

        expect(overlapping.length, `the timed session's hooks that ran while the edit's did: ${JSON.stringify(report)}`).toBeGreaterThan(0);
        const sorted = alone.map(took).sort((a, b) => a - b);
        const warmMedian = sorted[Math.floor(sorted.length / 2)]!;
        const coldPre = editRuns.find((run) => run.event === "PreToolUse");
        expect(coldPre, "the cold edit's PreToolUse hook").toBeDefined();
        const coldExtra = took(coldPre!) - warmMedian;
        const rise = Math.max(...overlapping.map(took)) - slowestAlone;
        const measured = `rise ${rise} ms, cold extra ${coldExtra} ms (cold PreToolUse ${took(coldPre!)} ms, warm median ${warmMedian} ms), ratio ${(rise / coldExtra).toFixed(2)}: ${JSON.stringify(report)}`;
        console.info(`day-two #933: ${measured}`);
        expect(coldExtra, `the cold edit's PreToolUse over the warm median: without ${LEAST_COLD_EXTRA_MS} ms of compile to wait on, the run proves nothing; ${measured}`).toBeGreaterThanOrEqual(LEAST_COLD_EXTRA_MS);
        expect(rise, `the timed session's rise while the cold edit ran, against half its extra time; ${measured}`).toBeLessThan(coldExtra * MOST_RISE_SHARE);
      });
    });
  }, STEP_TIMEOUT_MS);

  it("checks a session in a worktree whose main checkout was deleted, as it tells the session (#799)", async () => {
    await secondRepository();
    // The second repository's worktree, recorded by a session there.
    gitAsPerson(installed(), ["worktree", "add", "-q", "-b", "feature", feature(), "HEAD"], second());
    const recordedId = "day-two-feature-recorded";
    await inSession(scriptedSession(installed(), "claude-code", recordedId, { cwd: feature() }), async (session) => {
      await session.start();
      await expectSteered(session, recordedId, "src/recorded.ts", SECOND_BREAKS, SECOND_RULE.id);
    });
    const worktree = realpathSync(feature());

    // The main checkout is deleted, its Git folder with it: Git refuses the worktree now.
    rmSync(second(), { recursive: true, force: true });
    const refused = spawnSync("git", ["rev-parse", "--show-toplevel"], { cwd: worktree, env: installed().env("person"), encoding: "utf8" });
    expect(refused.status, "git rev-parse in the worktree whose main checkout was deleted").not.toBe(0);

    const sessionId = "day-two-feature-orphaned";
    await inSession(scriptedSession(installed(), "claude-code", sessionId, { cwd: worktree }), async (session) => {
      const note = await session.start();
      expect(note, "the session's start says Rerail is on and how many rules are").toMatch(/Rerail is on in this repo: \d+ rules?/u);
      await expectSteered(session, sessionId, "src/orphaned.ts", SECOND_BREAKS, SECOND_RULE.id);
    });
  }, STEP_TIMEOUT_MS);
});
