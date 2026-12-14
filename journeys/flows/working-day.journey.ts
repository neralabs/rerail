/**
 * Flow 5, a working day. The candidate was set up on an earlier day in a React and TypeScript repository, for Claude
 * Code, Codex and Cursor, with a rule a person created and committed, code from before the rule that already breaks it,
 * a branch, a worktree Claude Code adds under `.claude/worktrees/` (left out of Git), and a worktree of the repository
 * beside the checkout. The daemon stopped since, as when the computer restarts. Then, in order:
 *
 * 1. the morning: a new session's start starts the stopped daemon (every hook here may start it, as on a person's
 *    computer, where nothing turns autostart off), the candidate's, on the port set-up was given, and the session's
 *    edit is steered;
 * 2. a session started in the linked worktree is steered on its edit; its violation names the session, and the audit
 *    that found it names the worktree; `rerail session claude-code <id>` reads the session as on and steered; and a rule
 *    the person writes in the main checkout's `.rerail/rules/` and does not commit steers a session in the linked
 *    worktree too (from `FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT`, #1568);
 * 3. files the coding agent writes with a command in its shell are steered: in the checkout, by Claude Code and by
 *    Cursor; in the worktree beside the checkout, by a Claude Code command that runs there (the walk of the
 *    repository's worktrees finds it after the hook answers, so the steer may come with the session's next call); and
 *    a file Codex's edit tool, `apply_patch`, writes (from `FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT`);
 * 4. two Claude Code sessions open in the checkout at once, their calls interleaving, are each steered only for their
 *    own writes, and `/api/violations` records each finding for the session that wrote it;
 * 5. old code steers no one: a session that starts in the checkout is not steered for the committed files that break
 *    the rule, a one-line edit of such a file reports only the changed line, and `git checkout` to a branch whose file
 *    breaks the rule more steers no one.
 *
 * Each section has sessions of its own; the one rule is the person's, committed before the branch and the worktrees,
 * so every one of them has it. Only a session's own (ongoing) findings count: a scan runs in Log and never steers.
 */
import { existsSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { auditSettled, awaitFindings, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT, FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { addCreatedRule, writeRuleFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { assertCandidateInstalled, AUTOSTART_ALLOWED, setUpRerail } from "../support/install.js";
import type { JourneyReview, StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type Host, type ScriptedSession, type ShellResult, type TurnResult } from "../support/scripted-agent.js";
import { commitFiles, currentBranch, excludeFromGit, gitAsPerson, useGitIdentity } from "../support/situations.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;
/** How long a daemon a hook started in the background may take to answer. */
const DAEMON_UP_WITHIN_MS = 60_000;

const HOSTS: Host[] = ["claude-code", "codex", "cursor"];
const RULE: CreatedRule = { id: "local:journey-working-day-call", marker: "workingDayCall", mode: "steer" };
/** A second rule, written in the main checkout's `.rerail/rules/` in section 2 and never committed. */
const UNCOMMITTED: CreatedRule = { id: "local:journey-working-day-uncommitted", marker: "uncommittedCall", mode: "steer" };
const CALL = `${RULE.marker}()`;
const BREAKS = `${CALL};\n`;

/** Where Claude Code puts the worktrees it adds, relative to the repository. */
const WORKTREES = join(".claude", "worktrees");
/** A committed file whose first line breaks the rule; section 5's one-line edit adds a break on line 3. */
const LEGACY = "src/legacyTool.ts";
const LEGACY_BEFORE = `${CALL};\nexport const a = 1;\nexport const b = 2;\n`;
const LEGACY_EDITED = `${CALL};\nexport const a = 1;\nexport const b = ${CALL};\n`;
/** The file `git checkout other` rewrites: the branch `other` breaks the rule more in it. */
const MOVED = "src/moved.ts";
const MOVED_BASE = `${CALL};\nexport const v = 1;\n`;
const MOVED_OTHER = `${CALL};\nexport const v = 1;\nexport const w = ${CALL};\n`;

/** Whose a finding is, and whether it was only logged. */
const owner = (finding: { sessionId: string | null; logged: boolean }): { sessionId: string | null; logged: boolean } => ({ sessionId: finding.sessionId, logged: finding.logged });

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

describe("a working day with Rerail", () => {
  let sandbox: Sandbox | undefined;
  let candidate: CandidateSet;
  let repositoryKey = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const api = () => daemonClient(installed());
  /** The journey review shows Claude Code; the other coding agents run the same steps unrecorded. */
  const reviews = {
    recorded: sandboxReview("working-day", () => installed(), () => candidate.core),
    unrecorded: sandboxReview("working-day", () => installed(), () => candidate.core, { record: false }),
  };
  const review = (host: Host = "claude-code"): JourneyReview => (host === "claude-code" ? reviews.recorded : reviews.unrecorded);
  /** The worktree Claude Code added under `.claude/worktrees/`, and the worktree beside the checkout. */
  const linked = (): string => realpathSync(join(installed().repo, WORKTREES, "linked"));
  const other = (): string => realpathSync(join(installed().root, "other"));
  const violations = async (query: Record<string, string>): Promise<RecordedFinding[]> =>
    (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { ruleId: RULE.id, since: "0", limit: "200", ...query })).violations;
  const own = (sessionId: string): Promise<RecordedFinding[]> => violations({ sessionId });
  const ownIn = async (sessionId: string, file: string): Promise<RecordedFinding[]> => (await own(sessionId)).filter((each) => each.path?.endsWith(file) === true);
  /** Opens a session of `host` in `cwd` (the main checkout by default), its start `start` when given; `run` gets it, and it is ended after. */
  const inSession = async (host: Host, sessionId: string, options: { cwd?: string; env?: NodeJS.ProcessEnv; start?: (session: ScriptedSession) => Promise<unknown> }, run: (session: ScriptedSession) => Promise<void>): Promise<void> => {
    const session = scriptedSession(installed(), host, sessionId, { ...(options.cwd === undefined ? {} : { cwd: options.cwd }), ...(options.env === undefined ? {} : { env: options.env }) });
    await (options.start?.(session) ?? session.start());
    try {
      await run(session);
    } finally {
      await session.stop();
    }
  };

  /**
   * `session` writes `file` with `text`, which breaks the rule, and is steered for it in the write's turn or, when the
   * audit outlasts the hook's wait, at its next call (a late steer, marked on `step`); the finding is recorded for the
   * session. `via` and `cwd` as `ScriptedSession.write` takes them.
   */
  const expectSteered = async (step: StepContext, session: ScriptedSession, sessionId: string, file: string, options: { via?: "shell" | "edit-tool"; cwd?: string } = {}): Promise<void> => {
    const since = Date.now() - 1_000;
    const name = file.replace(/^.*\//u, "");
    const written: TurnResult = await step.agentCall(session, () => session.write(file, BREAKS, options));
    let next: TurnResult | undefined;
    if (steerFor(file, written) === undefined) {
      // A walk the hook did not wait for records the finding after the answer (another worktree's, an audit that
      // outlasts the hook's wait): the next call carries the steer once it is recorded.
      await awaitFindings(api(), { ruleId: RULE.id, since }, name);
      next = await session.shell("git status --short", options.cwd === undefined ? {} : { cwd: options.cwd });
    }
    const steer = steerFor(file, written, next);
    if (next !== undefined && steer !== undefined) step.steer("late");
    expect(steer, `${RULE.id} steers ${sessionId} for ${file}:\n${written.output}\n${next?.output ?? ""}`).toBeDefined();
    expect(steer!.text).toContain(RULE.id);
    await auditSettled(api(), sessionId);
    const found = await awaitFindings(api(), { ruleId: RULE.id, since }, name);
    expect(found.map(owner), `who ${file}'s finding is recorded for`).toEqual([{ sessionId, logged: false }]);
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: "working-day" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: HOSTS });
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;

    // The earlier day: the person's rule, committed; code from before it that breaks it, and a branch that breaks it
    // more; the worktree Claude Code added, and one beside the checkout.
    await addCreatedRule(sandbox, RULE);
    useGitIdentity(sandbox);
    const main = currentBranch(sandbox);
    commitFiles(sandbox, { [LEGACY]: LEGACY_BEFORE, [MOVED]: MOVED_BASE }, "Code from before the rule");
    gitAsPerson(sandbox, ["checkout", "-q", "-b", "other"]);
    commitFiles(sandbox, { [MOVED]: MOVED_OTHER }, "More calls on another branch");
    gitAsPerson(sandbox, ["checkout", "-q", main]);
    excludeFromGit(sandbox, ".claude/worktrees/");
    gitAsPerson(sandbox, ["worktree", "add", "-q", "--detach", join(WORKTREES, "linked"), "HEAD"]);
    gitAsPerson(sandbox, ["worktree", "add", "-q", "--detach", join(sandbox.root, "other"), "HEAD"]);

    // The linked worktree runs the repository's rules: it has no settings of its own.
    const { rules } = await daemonClient(sandbox).get<{ rules: Array<{ rule: { id: string }; on: boolean }> }>("/api/repository/rules", { repository: repositoryKey, checkout: linked() });
    expect(rules.find((each) => each.rule.id === RULE.id), `${RULE.id} in the linked worktree`).toMatchObject({ on: true });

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
    if (failed) console.error(`working-day failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("1. the morning: starts the stopped daemon at a new session's start, the candidate's on set-up's port, and steers the session", async () => {
    expect(recordedPid(installed()), "daemon.json while the daemon is stopped").toBeUndefined();
    const sessionId = "working-day-morning";
    await inSession("claude-code", sessionId, {
      env: AUTOSTART_ALLOWED,
      start: (session) => review().step("morning-start", async (step) => {
        const note = await step.sessionEvent(session, () => session.start());
        expect(note, "the session's start says Rerail is on").toContain("Rerail is on in this repo");
      }),
    }, async (session) => {
      // The daemon writes daemon.json once it listens, which may come after the hook's answer.
      await vi.waitFor(() => assertCandidateInstalled(installed(), candidate.core), { timeout: DAEMON_UP_WITHIN_MS, interval: 250 });
      expect(readDaemonFile(installed()).port, "the port the daemon the hook started listens on").toBe(installed().ports.first);
      const pid = recordedPid(installed());
      expect(pid !== undefined && running(pid), "the daemon the hook started runs").toBe(true);
      await review().step("morning-edit", (step) => expectSteered(step, session, sessionId, "src/morning.ts"));
    });
  }, STEP_TIMEOUT_MS);

  it("2. steers a session started in the linked worktree on its edit, and names the session and the worktree", async () => {
    const sessionId = "working-day-linked";
    await inSession("claude-code", sessionId, {
      cwd: linked(),
      start: (session) => review().step("linked-start", (step) => step.sessionEvent(session, () => session.start())),
    }, async (session) => {
      await review().step("linked-edit", async (step) => {
        const broken = await step.agentCall(session, () => session.write("src/inLinked.ts", BREAKS));
        expect(steerFor("src/inLinked.ts", broken), `${RULE.id} steers the session in the linked worktree:\n${broken.output}`).toBeDefined();
        expect(broken.output).toContain(RULE.id);
      });
      await auditSettled(api(), sessionId);
    });

    // Its own edit alone: the committed files the worktree holds too are no edit of the session's.
    const found = await own(sessionId);
    expect(found.map((each) => ({ path: each.path, sessionId: each.sessionId, logged: each.logged })), "the session's own findings of the rule").toEqual([{ path: expect.stringMatching(/inLinked\.ts$/u), sessionId, logged: false }]);
    const { audits } = await api().get<{ audits: Array<{ workspaceRoot: string }> }>("/api/audits", { auditId: found[0]!.auditId });
    expect(audits, `the audit ${found[0]!.auditId}`).toHaveLength(1);
    expect(realpathSync(audits[0]!.workspaceRoot), "the checkout the audit that found it checked").toBe(linked());

    const cwd = linked();
    await review().step("session-summary", async (step) => {
      const summary = await step.typed(() => installed().rerail(["session", "claude-code", sessionId], { cwd }));
      step.text(summary.stdout);
      expect(summary.status, `${summary.stdout}\n${summary.stderr}`).toBe(0);
      expect(summary.stdout).toContain("Rerail is on in this repo");
      expect(summary.stdout).toContain("steered 1× in this session");
    });
  }, STEP_TIMEOUT_MS);

  it("2b. steers a session in the linked worktree for a rule the main checkout holds and has not committed", async (context) => {
    if (predatesRelease(candidate.core, FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT)) {
      context.skip(`the candidate (${candidate.core}) predates a main checkout's .rerail/rules/ running in its worktrees (first in ${FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT}, #1568)`);
    }
    // The person writes a second rule in the main checkout and commits nothing: the linked worktree has no such file.
    const file = writeRuleFile(installed().repo, UNCOMMITTED);
    expect(existsSync(join(linked(), file)), `${file} in the linked worktree`).toBe(false);
    await vi.waitFor(async () => {
      const { rules } = await api().get<{ rules: Array<{ rule: { id: string }; source: { id: string }; on: boolean; mode: string }> }>("/api/repository/rules", { repository: repositoryKey, checkout: linked() });
      const listed = rules.find((each) => each.rule.id === UNCOMMITTED.id);
      expect(listed === undefined ? undefined : { source: listed.source.id, on: listed.on, mode: listed.mode }, `${UNCOMMITTED.id} in the linked worktree`).toEqual({ source: "worktree", on: true, mode: "steer" });
    }, { timeout: DAEMON_UP_WITHIN_MS, interval: 500 });

    const sessionId = "working-day-uncommitted";
    const since = Date.now() - 1_000;
    await inSession("claude-code", sessionId, { cwd: linked() }, async (session) => {
      const broken = await session.write("src/uncommitted.ts", `${UNCOMMITTED.marker}();\n`);
      const next = steerFor("src/uncommitted.ts", broken) === undefined ? await session.shell("git status --short") : undefined;
      expect(steerFor("src/uncommitted.ts", broken, next), `${UNCOMMITTED.id} steers the session in the linked worktree:\n${broken.output}\n${next?.output ?? ""}`).toBeDefined();
      await auditSettled(api(), sessionId);
    });
    const found = await awaitFindings(api(), { ruleId: UNCOMMITTED.id, since }, "uncommitted.ts");
    expect(found.map(owner), "who the uncommitted rule's finding is recorded for").toEqual([{ sessionId, logged: false }]);
  }, STEP_TIMEOUT_MS);

  describe("3. files the coding agent writes with a command in its shell", () => {
    for (const host of ["claude-code", "cursor"] as const) {
      it(`${host}: a file a shell command writes in the checkout steers the session`, async () => {
        const sessionId = `working-day-shell-${host}`;
        await inSession(host, sessionId, {}, async (session) => {
          await review(host).step("shell-write", (step) => expectSteered(step, session, sessionId, `src/shell-${host}.ts`, { via: "shell" }));
        });
      }, STEP_TIMEOUT_MS);
    }

    it("claude-code: a file a shell command writes in the worktree beside the checkout, running there, is the session's and steers it", async () => {
      const sessionId = "working-day-other-worktree";
      await inSession("claude-code", sessionId, {}, async (session) => {
        await review().step("other-worktree", (step) => expectSteered(step, session, sessionId, "src/other-claude-code.ts", { via: "shell", cwd: other() }));
      });
    }, STEP_TIMEOUT_MS);

    // Codex writes through its shell on every version (first-day's Codex session does); its edit tool, `apply_patch`,
    // reaches its hooks from Codex 0.124.0, and Rerail reads that call's files from the patch.
    it("codex: a file its edit tool (apply_patch) writes steers the session", async (context) => {
      if (predatesRelease(candidate.core, FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT)) context.skip(`the candidate (${candidate.core}) predates reading Codex's apply_patch calls (first in ${FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT})`);
      const sessionId = "working-day-codex-patch";
      await inSession("codex", sessionId, {}, async (session) => {
        await review("codex").step("shell-write", (step) => expectSteered(step, session, sessionId, "src/patch-codex.ts", { via: "edit-tool" }));
      });
    }, STEP_TIMEOUT_MS);
  });

  describe("4. two sessions open in the checkout at once", () => {
    const FIRST = "working-day-first";
    const SECOND = "working-day-second";
    /** Each session's files and steps are named after it: `src/interleaved-first-1.ts`, `first-edit-1`, and so on. */
    const NAME: Record<string, string> = { [FIRST]: "first", [SECOND]: "second" };
    const open = new Map<string, ScriptedSession>();
    const session = (sessionId: string): ScriptedSession => {
      const found = open.get(sessionId);
      if (found === undefined) throw new Error(`the session ${sessionId} was not started`);
      return found;
    };

    afterAll(async () => {
      for (const started of open.values()) await started.stop().catch(() => undefined);
    }, 120_000);

    it("steers each session only for its own writes when their calls interleave, and records each finding for its writer", async () => {
      for (const sessionId of [FIRST, SECOND]) {
        const started = scriptedSession(installed(), "claude-code", sessionId);
        await review().step(`${NAME[sessionId]}-start`, (step) => step.sessionEvent(started, () => started.start()));
        open.set(sessionId, started);
      }
      for (const round of [1, 2]) {
        for (const [sessionId, otherId] of [[FIRST, SECOND], [SECOND, FIRST]] as const) {
          const file = `src/interleaved-${NAME[sessionId]}-${round}.ts`;
          await review().step(`${NAME[sessionId]}-edit-${round}`, async (step) => {
            const turn = await step.agentCall(session(sessionId), () => session(sessionId).write(file, BREAKS));
            expect(steerFor(file, turn), `${RULE.id} steers ${sessionId} for ${file}:\n${turn.output}`).toBeDefined();
            expect(turn.output, `${sessionId}'s steer names no file of ${otherId}'s`).not.toContain(`interleaved-${NAME[otherId]}-`);
          });
        }
      }
      for (const sessionId of [FIRST, SECOND]) {
        await auditSettled(api(), sessionId);
        const recorded = (await own(sessionId)).map((each) => ({ file: each.path?.replace(/^.*[\\/]/u, "") ?? null, logged: each.logged }));
        expect(recorded.sort((a, b) => String(a.file).localeCompare(String(b.file))), `the findings recorded for ${sessionId}`)
          .toEqual([1, 2].map((round) => ({ file: `interleaved-${NAME[sessionId]}-${round}.ts`, logged: false })));
      }
    }, STEP_TIMEOUT_MS);
  });

  /**
   * Section 5. Each "steers no one" is read after a write that does break the rule, in the same session: its finding is
   * recorded, so the audits after the Git command have run when the session's findings are read.
   */
  describe("5. old code that already breaks the rule", () => {
    const WRITER = "working-day-old-code";
    let writer: ScriptedSession | undefined;
    let sentinels = 0;
    const writing = (): ScriptedSession => {
      if (writer === undefined) throw new Error("the session was not started");
      return writer;
    };

    /** The session writes a new file that breaks the rule and is steered for it, and its audit is waited for. */
    const sentinel = async (): Promise<void> => {
      const file = `src/sentinel${++sentinels}.ts`;
      const written = await writing().write(file, BREAKS);
      expect(steerFor(file, written), `the sentinel write ${file} steers:\n${written.output}`).toBeDefined();
      await auditSettled(api(), WRITER);
      expect(await ownIn(WRITER, `sentinel${sentinels}.ts`), `the sentinel ${file}'s finding`).toHaveLength(1);
    };

    /**
     * Runs `command` as the session's shell call, recorded as `step`'s tool call when given, then a write of the
     * session's that breaks the rule: the command steered no one when its turn has no steer and the session recorded
     * no finding from it to that write but the write's own.
     */
    const expectRewriteSteersNoOne = async (command: string, step?: StepContext): Promise<void> => {
      const before = new Set((await own(WRITER)).map((each) => each.id));
      const run = () => writing().shell(command);
      const ran: ShellResult = await (step === undefined ? run() : step.agentCall(writing(), run));
      expect(ran.status, `${command}:\n${ran.stdout}\n${ran.stderr}`).toBe(0);
      await sentinel();
      const recorded = (await own(WRITER)).filter((each) => !before.has(each.id)).map((each) => each.path);
      expect(ran.steers, `${command} steers the session that ran it:\n${ran.output}`).toEqual([]);
      expect(recorded, `findings recorded for the session from ${command} to its next write`).toEqual([expect.stringMatching(new RegExp(`sentinel${sentinels}\\.ts$`, "u"))]);
    };

    afterAll(async () => {
      await writer?.stop().catch(() => undefined);
    }, 120_000);

    it("steers no session that starts in a checkout whose committed files break the rule", async () => {
      const started = scriptedSession(installed(), "claude-code", WRITER);
      writer = started;
      await review().step("old-code-start", (step) => step.sessionEvent(started, () => started.start()));
      await sentinel();
      const legacy = (await own(WRITER)).filter((each) => /legacy|moved/u.test(each.path ?? ""));
      expect(legacy, "findings of the committed files recorded for the session").toEqual([]);
    }, STEP_TIMEOUT_MS);

    it("reports only the changed line of a one-line edit of such a file", async () => {
      await review().step("one-line-edit", async (step) => {
        const turn = await step.agentCall(writing(), () => writing().write(LEGACY, LEGACY_EDITED));
        const steer = steerFor(LEGACY, turn);
        expect(steer, `the edit of ${LEGACY} steers:\n${turn.output}`).toBeDefined();
        expect(steer!.text, "the steer names the changed line").toContain(`${LEGACY}:3:`);
        expect(turn.output, "the steer names no line the edit did not change (an edit made while the session's code rules open is reported whole: #1439)").not.toContain(`${LEGACY}:1:`);
      });
      await auditSettled(api(), WRITER);
      expect(await ownIn(WRITER, LEGACY), `the session's findings in ${LEGACY}`).toHaveLength(1);
    }, STEP_TIMEOUT_MS);

    it("steers no one when `git checkout` rewrites the file", async () => {
      // The session commits its edit, as an agent does before it changes branch; a commit rewrites no file. Only the
      // files Git tracks: the other sessions' new files stay as they are.
      await expectRewriteSteersNoOne("git commit -q -a -m edits");
      await review().step("switch-branch", (step) => expectRewriteSteersNoOne("git checkout -q other", step));
    }, STEP_TIMEOUT_MS);
  });
});
