/**
 * F8, declining a steer (`.design-release-journeys.md`, "5. Hand-written flows"). In a new React and TypeScript
 * repository with the candidate set up, a scripted Claude Code session breaks a rule a person created and is steered.
 * The coding agent then declines the steer the way the steer tells it to: `rerail feedback <rule-id> '<reason>'`. The
 * command keeps the note, `rerail feedback list --rule <rule-id>` prints it, `GET /api/violations` gives it as the
 * violation's declined reason, and the dashboard's session history and History by rule show the steer as declined, with
 * the reason.
 *
 * Only the session's own (ongoing) findings count: a scan runs in Log and never steers.
 */
import { realpathSync } from "node:fs";
import { expect as expectPage } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled, type RecordedFinding } from "../support/audit.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { addCreatedRule, breakingFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type ScriptedSession } from "../support/scripted-agent.js";

/** A finding as `GET /api/violations` lists it. */
type Violation = RecordedFinding & { declinedReasons: string[] };

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
/** How long a dashboard page has to draw what the daemon holds after it opens. */
const DRAW_TIMEOUT_MS = 30_000;

const SESSION_ID = "feedback-declined";
const RULE: CreatedRule = { id: "local:journey-declined-call", marker: "declinedCall", mode: "steer" };
const REASON = "this call is part of a migration the rule does not know about yet";

describe("declining a steer with a reason", () => {
  let sandbox: Sandbox | undefined;
  let session: ScriptedSession | undefined;
  let repositoryKey = "";
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const review = sandboxReview("feedback", () => installed(), () => core);
  const agent = { agent: "claude-code", sessionId: SESSION_ID } as const;
  const ownViolations = async (): Promise<Violation[]> =>
    (await daemonClient(installed()).get<{ violations: Violation[] }>("/api/violations", { sessionId: SESSION_ID, ruleId: RULE.id, since: "0", limit: "200" })).violations;
  const dashboardAt = (hash: string, query = ""): ReturnType<typeof openDashboard> =>
    openDashboard(installed(), `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(realpathSync(installed().repo))}${query}#${hash}`);

  beforeAll(async () => {
    // Failed until the steer is recorded: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    sandbox = await createSandbox({ name: "feedback" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    const api = daemonClient(sandbox);
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;

    await addCreatedRule(sandbox, RULE);
    const steeredSession = scriptedSession(sandbox, "claude-code", SESSION_ID);
    session = steeredSession;
    await steeredSession.start();
    const file = breakingFile(RULE);
    await review.step("steered", async (step) => {
      const broken = await step.agentCall(steeredSession, () => steeredSession.write(file.path, file.text));
      expect(steerFor(file.path, broken), `the session is steered by ${RULE.id}:\n${broken.output}`).toBeDefined();
      expect(broken.output).toContain(RULE.id);
    });
    await auditSettled(api, SESSION_ID);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await session?.stop().catch(() => undefined);
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`feedback failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("is steered, and no note answers the steer yet", async () => {
    const violations = await ownViolations();
    expect(violations.map((violation) => violation.logged), "the session's own findings of the rule, steered").toEqual([false]);
    expect(violations[0]!.declinedReasons).toEqual([]);
  });

  it("keeps the reason the coding agent gives, and lists it", async () => {
    await review.step("decline", async (step) => {
      const recorded = await step.typed(() => installed().rerail(["feedback", RULE.id, REASON], { actor: agent }));
      step.text(recorded.stdout);
      expect(recorded.status, `${recorded.stdout}\n${recorded.stderr}`).toBe(0);
      expect(recorded.stdout).toContain(`Rerail kept your note on ${RULE.id}`);
    });

    await review.step("list", async (step) => {
      const listed = await step.typed(() => installed().rerail(["feedback", "list", "--rule", RULE.id]));
      step.text(listed.stdout);
      expect(listed.status, `${listed.stdout}\n${listed.stderr}`).toBe(0);
      expect(listed.stdout).toContain(RULE.id);
      expect(listed.stdout).toContain(REASON);
      // The note belongs to the session the rule steered, which `feedback list` leaves out of what a person pastes into an issue.
      expect(listed.stdout).not.toContain(SESSION_ID);
    });
  });

  it("gives the reason as the declined steer's, and the dashboard's session history shows it", async () => {
    expect((await ownViolations()).map((violation) => violation.declinedReasons), "GET /api/violations").toEqual([[REASON]]);

    const dashboard = await dashboardAt("sessions", `&sessionId=${encodeURIComponent(SESSION_ID)}&host=claude-code`);
    try {
      await review.step("session-history", async (step) => {
        // The card names its rule, so a page that has not drawn the session's violations yet matches nothing.
        const card = dashboard.page.locator("#content .corr").filter({ hasText: RULE.id });
        await expectPage(card).toHaveCount(1, { timeout: DRAW_TIMEOUT_MS });
        await expectPage(card.locator(".badge.declined")).toBeVisible();
        await expectPage(card.locator("dd.reason")).toHaveText(REASON);
        step.acted(Date.now() - dashboard.openedAt);
        await step.screenshot(dashboard.page, [
          { locator: card.locator(".badge.declined"), label: "The steer, marked declined" },
          { locator: card.locator("dd.reason"), label: "The coding agent's reason" },
        ]);
      });
    } finally {
      await dashboard.close();
    }
  }, 300_000);

  it("shows the declined steer and its reason in History by rule", async () => {
    const dashboard = await dashboardAt(`history?rule=${encodeURIComponent(RULE.id)}`);
    try {
      await review.step("history-by-rule", async (step) => {
        const row = dashboard.page.locator('#content .ev.hr[data-outcome="declined"]');
        await expectPage(row).toHaveCount(1, { timeout: DRAW_TIMEOUT_MS });
        await expectPage(row.locator(".hsaid .v")).toHaveText(REASON);
        step.acted(Date.now() - dashboard.openedAt);
        await step.screenshot(dashboard.page, [
          { locator: row, label: "The declined steer" },
          { locator: row.locator(".hsaid .v"), label: "The coding agent's reason" },
        ]);
      });
    } finally {
      await dashboard.close();
    }
  }, 300_000);
});
