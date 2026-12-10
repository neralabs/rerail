/**
 * C1, a session in a worktree (`.plan-release-journeys.md`, Task 12). In a React and TypeScript repository with the
 * candidate set up in Claude Code, a person creates a rule, commits a file that already breaks it, leaves
 * `.claude/worktrees/` out of Git and adds a linked worktree there, as Claude Code does for its own. Then:
 *
 * - a session started in the linked worktree is steered on its edit; its violation names the session, and the audit
 *   that found it names the worktree; `rerail session claude-code <id>` reads the session as on and steered;
 * - a session started in the main checkout that edits the linked worktree is checked there too (#460);
 * - a session that adds a worktree with Git and commits its own write there records only that write, none of the
 *   worktree's existing files (#533);
 * - the status line of a session whose latest audit ran in another worktree draws that audit, where it read
 *   "audit unavailable" until the fix of #642;
 * - a rule the person writes in the main checkout's `.rerail/rules/` and does not commit, which the linked worktree's
 *   folder does not hold, steers a session in the linked worktree (#1568).
 *
 * Only the session's own (ongoing) findings count: a scan runs in Log and never steers, and the file committed before
 * the session steers no one.
 */
import { existsSync, readFileSync, realpathSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { auditSettled, awaitFindings, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_DRAWING_AN_AUDIT_ELSEWHERE, FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { addCreatedRule, writeRuleFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { runProgram } from "../support/process.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type ScriptedSession } from "../support/scripted-agent.js";
import { commitFiles, excludeFromGit, gitAsPerson, useGitIdentity } from "../support/situations.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;
/** How long the daemon may take to draw a session's status line after a change: it looks every second. */
const REDRAWN_WITHIN_MS = 30_000;
/** How long the daemon may take to list, for another checkout, a rule file written in the main checkout. */
const LISTED_WITHIN_MS = 30_000;

const RULE: CreatedRule = { id: "local:journey-worktree-call", marker: "worktreeCall", mode: "steer" };
const BREAKS = `${RULE.marker}();\n`;
/** Where Claude Code puts the worktrees it adds, relative to the repository. */
const WORKTREES = join(".claude", "worktrees");
/** The file the person committed before any session, which already breaks the rule. */
const COMMITTED = "src/committed.ts";
/** A rule the person writes in the main checkout's `.rerail/rules/` after the linked worktree is added, and never commits (#1568). */
const MAIN_RULE: CreatedRule = { id: "local:journey-worktree-main-file", marker: "mainFileCall", mode: "steer" };

describe("a session in a worktree", () => {
  let sandbox: Sandbox | undefined;
  let repositoryKey = "";
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const linked = (): string => realpathSync(join(installed().repo, WORKTREES, "linked"));
  const api = () => daemonClient(installed());
  const review = sandboxReview("worktree", () => installed(), () => core);
  const violationsOf = async (query: Record<string, string>): Promise<RecordedFinding[]> =>
    (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { ruleId: RULE.id, since: "0", limit: "200", ...query })).violations;
  /** The folder the audit that found `violation` checked. */
  const auditedFolder = async (violation: RecordedFinding): Promise<string> => {
    const { audits } = await api().get<{ audits: Array<{ workspaceRoot: string }> }>("/api/audits", { auditId: violation.auditId });
    expect(audits, `the audit ${violation.auditId}`).toHaveLength(1);
    return realpathSync(audits[0]!.workspaceRoot);
  };
  /** `session`'s start, as the review's step `stepId` when given. */
  const start = (session: ScriptedSession, stepId?: string): Promise<string> =>
    stepId === undefined ? session.start() : review.step(stepId, (step) => step.sessionEvent(session, () => session.start()));
  /**
   * Opens a Claude Code session in `cwd` (the main checkout by default), its start the review's step `startStep` when
   * given; `run` gets it, and it is ended after.
   */
  const inSession = async (sessionId: string, cwd: string | undefined, run: (session: ScriptedSession) => Promise<void>, startStep?: string): Promise<void> => {
    const session = scriptedSession(installed(), "claude-code", sessionId, cwd === undefined ? {} : { cwd });
    await start(session, startStep);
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
    sandbox = await createSandbox({ name: "worktree" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;

    useGitIdentity(sandbox);
    // Committed, so the linked worktree added at that commit holds the rule too: a candidate before #1568 runs a rule in
    // a checkout's `.rerail/rules/` only in the checkout that holds it.
    await addCreatedRule(sandbox, RULE, { commit: true });
    commitFiles(sandbox, { [COMMITTED]: BREAKS }, "A call the rule forbids, from before the rule");
    excludeFromGit(sandbox, ".claude/worktrees/");
    gitAsPerson(sandbox, ["worktree", "add", "--detach", join(WORKTREES, "linked"), "HEAD"]);

    // The linked worktree runs the repository's rules: it has no settings of its own.
    const { rules } = await daemonClient(sandbox).get<{ rules: Array<{ rule: { id: string }; on: boolean }> }>("/api/repository/rules", { repository: repositoryKey, checkout: linked() });
    expect(rules.find((each) => each.rule.id === RULE.id), `${RULE.id} in the linked worktree`).toMatchObject({ on: true });
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`worktree failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("steers a session started in a linked worktree on its edit, and names the session and the worktree", async () => {
    const sessionId = "worktree-in-linked";
    await inSession(sessionId, linked(), async (session) => {
      await review.step("edit", async (step) => {
        const broken = await step.agentCall(session, () => session.write("src/inLinked.ts", BREAKS));
        expect(steerFor("src/inLinked.ts", broken), `${RULE.id} steers the session in the linked worktree:\n${broken.output}`).toBeDefined();
        expect(broken.output).toContain(RULE.id);
      });
      await auditSettled(api(), sessionId);
    }, "session-start");

    // Its own edit alone: the committed file the worktree holds too is no edit of the session's.
    const own = await violationsOf({ sessionId });
    expect(own.map((each) => ({ path: each.path, sessionId: each.sessionId, logged: each.logged })), "the session's own findings of the rule").toEqual([{ path: expect.stringMatching(/inLinked\.ts$/u), sessionId, logged: false }]);
    expect(await auditedFolder(own[0]!), "the checkout the audit that found it checked").toBe(linked());

    const cwd = linked();
    await review.step("session-summary", async (step) => {
      const summary = await step.typed(() => installed().rerail(["session", "claude-code", sessionId], { cwd }));
      step.text(summary.stdout);
      expect(summary.status, `${summary.stdout}\n${summary.stderr}`).toBe(0);
      expect(summary.stdout).toContain("Rerail is on in this repo");
      expect(summary.stdout).toContain("steered 1× in this session");
    });
  }, STEP_TIMEOUT_MS);

  it("checks an edit in the linked worktree by a session started in the main checkout (#460)", async () => {
    const sessionId = "worktree-from-main";
    await inSession(sessionId, undefined, async (session) => {
      const file = join(linked(), "src", "fromMain.ts");
      await review.step("from-main", async (step) => {
        const broken = await step.agentCall(session, () => session.write(file, BREAKS));
        expect(steerFor("src/fromMain.ts", broken), `${RULE.id} steers the main checkout's session for its edit in the linked worktree:\n${broken.output}`).toBeDefined();
      });
      await auditSettled(api(), sessionId);
    });
    const own = await violationsOf({ sessionId });
    expect(own.map((each) => ({ path: each.path, logged: each.logged })), "the session's own findings of the rule").toEqual([{ path: expect.stringMatching(/fromMain\.ts$/u), logged: false }]);
    expect(await auditedFolder(own[0]!), "the checkout the audit that found it checked").toBe(linked());
  }, STEP_TIMEOUT_MS);

  it("records only its own writes in a worktree a session adds and commits in, none of the worktree's existing files (#533)", async () => {
    const sessionId = "worktree-added";
    const since = Date.now();
    await inSession(sessionId, undefined, async (session) => {
      const added = await session.shell(`git worktree add -q -b fresh ${[".claude", "worktrees", "fresh"].join("/")} HEAD`);
      expect(added.status, `git worktree add:\n${added.stdout}\n${added.stderr}`).toBe(0);
      expect(added.steers, `adding the worktree steers no one:\n${added.output}`).toEqual([]);
      const fresh = realpathSync(join(installed().repo, WORKTREES, "fresh"));
      expect(existsSync(join(fresh, COMMITTED)), "the new worktree holds the committed file that breaks the rule").toBe(true);

      // The session's own write there, which breaks the rule, then committed. The walk of the repository's worktrees
      // finds it after the hook answers, and steers the session at a later call.
      const written = await session.write("src/notes.ts", BREAKS, { via: "shell", cwd: fresh });
      expect((await awaitFindings(api(), { ruleId: RULE.id, since }, "notes.ts")).map((each) => each.sessionId), "who src/notes.ts's finding is recorded for").toEqual([sessionId]);
      const committed = await session.shell("git add src/notes.ts && git commit -q -m notes", { cwd: fresh });
      expect(committed.status, `git commit:\n${committed.stdout}\n${committed.stderr}`).toBe(0);
      expect(steerFor("src/notes.ts", written, committed), `${RULE.id} steers the session for its own write in the new worktree:\n${written.output}\n${committed.output}`).toBeDefined();
      // A write after the commit, recorded once a walk after the commit has run.
      await session.write("src/after.ts", BREAKS, { via: "shell", cwd: fresh });
      await awaitFindings(api(), { ruleId: RULE.id, since }, "after.ts");
    });

    const own = await violationsOf({ sessionId });
    expect(own.map((each) => each.path).sort(), "the session's own findings of the rule").toEqual([expect.stringMatching(/after\.ts$/u), expect.stringMatching(/notes\.ts$/u)]);
    const existing = (await violationsOf({ since: String(since) })).filter((each) => each.path?.endsWith("committed.ts") === true);
    expect(existing, `findings of ${COMMITTED}, recorded for any session or the repository, since the session started`).toEqual([]);
  }, STEP_TIMEOUT_MS);

  it("draws the status line of a session whose latest audit ran in another worktree, not \"audit unavailable\" (#642)", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_DRAWING_AN_AUDIT_ELSEWHERE)) context.skip(`the candidate (${core}) predates the status line reading an audit that ran outside the session's folder (first in ${FIRST_CORE_DRAWING_AN_AUDIT_ELSEWHERE}, #642)`);
    const rerail = installed();
    const sessionId = "worktree-status-line";
    await inSession(sessionId, undefined, async (session) => {
      const since = Date.now();
      await session.write(join(linked(), "src", "statusLine.ts"), BREAKS);
      // The write's check may start after the write's hooks have answered, so its finding is waited for: the session
      // has an audit to settle from then on.
      await awaitFindings(api(), { ruleId: RULE.id, since }, "statusLine.ts");
      await auditSettled(api(), sessionId);

      // What the check needs next: the session's latest audit is done and ran in the linked worktree, not its own
      // folder, and the daemon has drawn the session's line since it finished. The status command prints the line the
      // daemon keeps in `<Rerail home>/claude-status-lines/<session id>` (`claude-status.sh`).
      const { audit } = await api().get<{ audit: { workspaceRoot: string; status: string } | null }>(`/api/sessions/${sessionId}`);
      expect(audit, "the session's latest audit").not.toBeNull();
      expect({ folder: realpathSync(audit!.workspaceRoot), status: audit!.status }).toEqual({ folder: linked(), status: "completed" });
      const { audits } = await api().get<{ audits: Array<{ finishedAt: number | null }> }>("/api/audits", { sessionId, limit: "200" });
      const finished = Math.max(...audits.map((each) => each.finishedAt ?? Number.POSITIVE_INFINITY));
      // The daemon writes the file only when the line's text changes, and an audit that reads well leaves the text as it
      // was, so the file's time alone cannot say the line was drawn since. The file is removed here, after the audit:
      // the daemon writes a removed file again at its next pass (`#forgetRemovedFiles` in
      // `src/presentation/claude-status-files.ts`), which the session's next call brings on.
      const drawn = join(rerail.rerailHome, "claude-status-lines", sessionId);
      rmSync(drawn, { force: true });
      await session.shell("git status --short");
      await vi.waitFor(() => {
        if (!existsSync(drawn) || statSync(drawn).mtimeMs < finished) throw new Error(`the daemon has not drawn ${drawn} since the session's last audit finished (at ${finished}; the file: ${existsSync(drawn) ? `drawn at ${statSync(drawn).mtimeMs}` : "none"}; the audits: ${JSON.stringify(audits.map((each) => each.finishedAt))})`);
      }, { timeout: REDRAWN_WITHIN_MS, interval: 250 });
      // The call above started no audit in the session's own folder: the line drawn is of the audit in the linked worktree.
      const latest = (await api().get<{ audit: { workspaceRoot: string } | null }>(`/api/sessions/${sessionId}`)).audit;
      expect(latest === null ? null : realpathSync(latest.workspaceRoot), "where the session's latest audit ran when its line is read").toBe(linked());

      const line = await statusLine(rerail, sessionId, realpathSync(rerail.repo));
      expect(line.status, `the status line command:\n${line.stdout}\n${line.stderr}`).toBe(0);
      expect(line.stdout, "the status line draws the session's rules").toMatch(/\d+ rules?/u);
      expect(line.stdout, "the session's status line").not.toContain("audit unavailable");
    });
  }, STEP_TIMEOUT_MS);

  it("steers a session in the linked worktree by a rule written in the main checkout's .rerail/rules/ and not committed (#1568)", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT)) context.skip(`the candidate (${core}) predates the rules of one checkout's .rerail/rules/ running in every checkout of the repository (first in ${FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT}, #1568)`);
    const file = writeRuleFile(installed().repo, MAIN_RULE);
    expect(existsSync(join(linked(), file)), `the linked worktree's own ${file}`).toBe(false);

    // The linked worktree lists the main checkout's rule as Rerail recorded it, on, and `rerail packs list` there says
    // where it comes from.
    await vi.waitFor(async () => {
      const { rules } = await api().get<{ rules: Array<{ rule: { id: string }; source: { kind: string; id: string }; on: boolean; mode: string }> }>("/api/repository/rules", { repository: repositoryKey, checkout: linked() });
      const listed = rules.find((each) => each.rule.id === MAIN_RULE.id);
      expect(listed === undefined ? undefined : { source: listed.source.id, on: listed.on, mode: listed.mode }, `${MAIN_RULE.id} in the linked worktree`).toEqual({ source: "worktree", on: true, mode: MAIN_RULE.mode });
    }, { timeout: LISTED_WITHIN_MS, interval: 250 });
    const packs = await installed().rerail(["packs", "list"], { cwd: linked() });
    expect(packs.status, `rerail packs list in the linked worktree\n${packs.stdout}\n${packs.stderr}`).toBe(0);
    expect(packs.stdout, "rerail packs list in the linked worktree").toContain(`${MAIN_RULE.id} (code, ${MAIN_RULE.mode}, from `);

    const sessionId = "worktree-main-file";
    const breaks = `${MAIN_RULE.marker}();\n`;
    await inSession(sessionId, linked(), async (session) => {
      const broken = await session.write("src/mainFile.ts", breaks);
      const next = steerFor("src/mainFile.ts", broken) === undefined ? await session.shell("git status --short") : undefined;
      expect(steerFor("src/mainFile.ts", broken, next), `${MAIN_RULE.id} steers the session in the linked worktree:\n${broken.output}\n${next?.output ?? ""}`).toBeDefined();
      await auditSettled(api(), sessionId);
    });
    const { violations } = await api().get<{ violations: RecordedFinding[] }>("/api/violations", { ruleId: MAIN_RULE.id, sessionId, since: "0", limit: "200" });
    expect(violations.map((each) => ({ path: each.path, sessionId: each.sessionId, logged: each.logged })), "the session's own findings of the main checkout's rule").toEqual([{ path: expect.stringMatching(/mainFile\.ts$/u), sessionId, logged: false }]);
    expect(await auditedFolder(violations[0]!), "the checkout the audit that found it checked").toBe(linked());
  }, STEP_TIMEOUT_MS);
});

/**
 * Draws the session's status line as Claude Code does: the command set-up registered (`statusLine.command` in the home's
 * `.claude/settings.json`), run through the shell Claude Code runs commands in (Git Bash on Windows), with the session's
 * status payload on stdin. The session has had a reply, so the line does not wait for its start.
 */
async function statusLine(sandbox: Sandbox, sessionId: string, cwd: string): Promise<{ status: number; stdout: string; stderr: string }> {
  const settings = JSON.parse(readFileSync(join(sandbox.home, ".claude", "settings.json"), "utf8")) as { statusLine?: { command?: string } };
  const command = settings.statusLine?.command;
  if (command === undefined) throw new Error("set-up registered no Claude Code status line");
  const payload = { session_id: sessionId, cwd, workspace: { project_dir: cwd }, cost: { total_api_duration_ms: 1_000 } };
  return await runProgram(process.platform === "win32" ? "bash" : "sh", ["-c", command], {
    cwd,
    env: sandbox.env({ agent: "claude-code", sessionId }),
    input: JSON.stringify(payload),
    timeoutMs: 30_000,
  });
}
