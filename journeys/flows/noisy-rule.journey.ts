/**
 * C4, turning a noisy rule down (`.plan-release-journeys.md`, Task 12). In a React and TypeScript repository with the
 * candidate set up in Claude Code, a person creates two rules, and a Claude Code session breaks the first and is
 * steered. Then the person uses the first rule's sheet on the dashboard, with the controls a person clicks:
 *
 * - its switch turns it off: the session's very next write that breaks it records nothing, and turned on again, the
 *   next write that breaks it steers;
 * - its Steer · Log only choice, which set-up's tips send a person to, sets it to Log only: the session's next write
 *   that breaks it is recorded as logged and steers nothing, and set to Steer again, the next write steers (#731; from
 *   `FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD`, where an older sheet shows the mode read-only).
 *
 * The dashboard offers no control that limits a rule to a folder either, and nothing documents one: a rule's scope
 * is changed by the coding agent (`/rerail-create`, "Scope"). That step of the noisy-rule situation is left to the
 * agent tier.
 *
 * Every write that breaks the first rule also breaks the second, which stays on: its steer and finding show that the
 * write was checked, so a missing finding of the first rule means it was off, not that the check had not run.
 */
import { realpathSync } from "node:fs";
import { expect as expectPage, type Page } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { addCreatedRule, breakingFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import type { StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type ScriptedSession, type Steer } from "../support/scripted-agent.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;
/** How long the dashboard has to draw what the daemon holds after it opens. */
const DRAW_TIMEOUT_MS = 30_000;

const SESSION_ID = "noisy-rule";
const NOISY: CreatedRule = { id: "local:journey-noisy-call", marker: "noisyCall", mode: "steer" };
/** The rule that stays on throughout: every write breaks it too. */
const STEADY: CreatedRule = { id: "local:journey-steady-call", marker: "steadyCall", mode: "steer" };

describe("turning a noisy rule down from the dashboard", () => {
  let sandbox: Sandbox | undefined;
  let session: ScriptedSession | undefined;
  let repositoryKey = "";
  let writes = 0;
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const open = (): ScriptedSession => {
    if (session === undefined) throw new Error("the session was not started");
    return session;
  };
  const api = () => daemonClient(installed());
  const review = sandboxReview("noisy-rule", () => installed(), () => core);
  const findings = async (): Promise<RecordedFinding[]> =>
    (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { sessionId: SESSION_ID, since: "0", limit: "200" })).violations;

  /**
   * The session's next write: a new file that breaks both rules. Answers the steer for it in the write's turn, what
   * the turn's hooks said, and the rules of the findings it recorded, logged or steered. Recorded as `step`'s tool call
   * when given: the Log only test is not a step of the review.
   */
  const breakBoth = async (step?: StepContext): Promise<{ steer: Steer | undefined; output: string; recorded: Array<{ ruleId: string; logged: boolean }> }> => {
    const before = new Set((await findings()).map((each) => each.id));
    const file = `src/noisy${++writes}.ts`;
    const write = () => open().write(file, `${NOISY.marker}();\n${STEADY.marker}();\n`);
    const turn = await (step === undefined ? write() : step.agentCall(open(), write));
    await auditSettled(api(), SESSION_ID);
    const recorded = (await findings()).filter((each) => !before.has(each.id)).map(({ ruleId, logged }) => ({ ruleId, logged })).sort((a, b) => a.ruleId.localeCompare(b.ruleId));
    return { steer: steerFor(file, turn), output: turn.output, recorded };
  };

  /** The noisy rule's sheet on the dashboard, drawn from the daemon's data: its switch reads `on`. */
  const openSheet = async (on: boolean): Promise<Awaited<ReturnType<typeof openDashboard>>> => {
    const checkout = realpathSync(installed().repo);
    const dashboard = await openDashboard(installed(), `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout)}#rule/${NOISY.id}`);
    // The switch reads off until the page has read the rule, so only a drawn page shows it on.
    if (on) await expectPage(sheetSwitch(dashboard.page)).toHaveAttribute("aria-checked", "true", { timeout: DRAW_TIMEOUT_MS });
    await expectPage(dashboard.page.locator("#panel")).toContainText(NOISY.id, { timeout: DRAW_TIMEOUT_MS });
    return dashboard;
  };

  beforeAll(async () => {
    // Failed until the first steer is recorded: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    sandbox = await createSandbox({ name: "noisy-rule" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;
    await addCreatedRule(sandbox, NOISY);
    await addCreatedRule(sandbox, STEADY);

    const steeredSession = scriptedSession(sandbox, "claude-code", SESSION_ID);
    session = steeredSession;
    await steeredSession.start();
    const file = breakingFile(NOISY);
    await review.step("steered", async (step) => {
      const broken = await step.agentCall(steeredSession, () => steeredSession.write(file.path, file.text));
      expect(steerFor(file.path, broken), `${NOISY.id} steers the session:\n${broken.output}`).toBeDefined();
      expect(broken.output).toContain(NOISY.id);
    });
    await auditSettled(daemonClient(sandbox), SESSION_ID);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await session?.stop().catch(() => undefined);
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`noisy-rule failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("turned off with its switch, records nothing at the next write; turned on again, steers at the next", async () => {
    const dashboard = await openSheet(true);
    try {
      const { page } = dashboard;
      await review.step("open-sheet", async (step) => {
        step.acted(Date.now() - dashboard.openedAt);
        await step.screenshot(page, [{ locator: sheetSwitch(page), label: "The rule's switch" }]);
      });
      await review.step("turn-off", async (step) => {
        await step.click(() => flipSwitch(page, "false", /is off\./u));
        await step.screenshot(page, [
          { locator: sheetSwitch(page), label: "The switch, off" },
          { locator: page.locator("#toast"), label: "What the dashboard says it did" },
        ]);
      });
      await review.step("quiet", async (step) => {
        const off = await breakBoth(step);
        expect(off.recorded, "the findings of the write after the rule was turned off").toEqual([{ ruleId: STEADY.id, logged: false }]);
        expect(off.output, "the steer of the write after the rule was turned off").not.toContain(NOISY.id);
      });

      await review.step("turn-on", async (step) => {
        await step.click(() => flipSwitch(page, "true", /is on from the coding agent.s next turn\./u));
        await step.screenshot(page, [{ locator: page.locator("#toast"), label: "When the rule is on again" }]);
      });
      await review.step("steers-again", async (step) => {
        const on = await breakBoth(step);
        expect(on.steer, on.output).toBeDefined();
        expect(on.output, "the steer of the write after the rule was turned on again").toContain(NOISY.id);
        expect(on.recorded, "the findings of the write after the rule was turned on again").toEqual([{ ruleId: NOISY.id, logged: false }, { ruleId: STEADY.id, logged: false }]);
      });
    } finally {
      await dashboard.close();
    }
  }, STEP_TIMEOUT_MS);

  it("set to Log only with its Steer · Log only choice, only logs at the next write; set to Steer again, steers at the next (#731)", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD)) context.skip(`${core}'s rule sheet shows a rule's mode read-only; its Steer · Log only choice is from ${FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD}`);
    const dashboard = await openSheet(true);
    try {
      const { page } = dashboard;
      await chooseMode(page, "Log only", /is Log only: Rerail records its violations/u);
      const logged = await breakBoth();
      expect(logged.recorded, "the findings of the write after the rule was set to Log only").toEqual([{ ruleId: NOISY.id, logged: true }, { ruleId: STEADY.id, logged: false }]);
      expect(logged.output, "the steer of the write after the rule was set to Log only").not.toContain(NOISY.id);

      await chooseMode(page, "Steer", /steers: Rerail tells your coding agent/u);
      const steered = await breakBoth();
      expect(steered.steer, steered.output).toBeDefined();
      expect(steered.output, "the steer of the write after the rule was set to Steer again").toContain(NOISY.id);
      expect(steered.recorded, "the findings of the write after the rule was set to Steer again").toEqual([{ ruleId: NOISY.id, logged: false }, { ruleId: STEADY.id, logged: false }]);
    } finally {
      await dashboard.close();
    }
  }, STEP_TIMEOUT_MS);
});

const sheetSwitch = (page: Page) => page.locator('#panel [role="switch"]');

/** Clicks the sheet's switch and waits for the dashboard's write to be answered, the switch to read `to` and the toast. */
async function flipSwitch(page: Page, to: "true" | "false", toast: RegExp): Promise<void> {
  const saved = page.waitForResponse((response) => response.url().includes("/api/repository/settings") && response.request().method() === "PUT");
  await sheetSwitch(page).click();
  const response = await saved;
  expect(response.ok(), `the dashboard's write answered ${response.status()}: ${await response.text()}`).toBe(true);
  await expectPage(sheetSwitch(page)).toHaveAttribute("aria-checked", to);
  await expectPage(page.locator("#toast")).toContainText(toast);
}

/** Presses the sheet's `label` mode choice and waits for the dashboard's write to be answered, the choice to read pressed and the toast. */
async function chooseMode(page: Page, label: "Steer" | "Log only", toast: RegExp): Promise<void> {
  const choice = page.locator("#panel .modechoice").getByRole("button", { name: label, exact: true });
  const saved = page.waitForResponse((response) => response.url().includes("/api/repository/settings") && response.request().method() === "PUT");
  await choice.click();
  const response = await saved;
  expect(response.ok(), `the dashboard's write answered ${response.status()}: ${await response.text()}`).toBe(true);
  await expectPage(choice).toHaveAttribute("aria-pressed", "true");
  await expectPage(page.locator("#toast")).toContainText(toast);
}
