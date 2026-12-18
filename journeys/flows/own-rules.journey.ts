/**
 * Flow 2, making rules your own. In a React and TypeScript repository with the candidate set up for Claude Code:
 *
 * 1. a person creates a rule, written as a `.rerail` file, and a coding agent creates one written as a JSON rule. Each is
 *    tested, added, shown, and listed on the dashboard's Created by you page, and a scripted Claude Code session that
 *    breaks it is steered at once and not by its fix;
 * 2. a rule that steers too often is turned down on the dashboard, with the controls a person clicks on its sheet: its
 *    switch turns it off, so the session's next write that breaks it records nothing, and on again, so the next steers;
 *    its Steer · Log only choice sets it to Log only, so the next write is recorded as logged and steers nothing, and
 *    to Steer again (from `FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD`, where an older sheet shows the mode
 *    read-only);
 * 3. the coding agent declines a steer the way the steer tells it to, `rerail feedback <rule-id> '<reason>'`: the
 *    command keeps the note, `rerail feedback list --rule <rule-id>` prints it, `GET /api/violations` gives it as the
 *    violation's declined reason, and the dashboard's session history and History by rule show the steer as declined,
 *    with the reason.
 *
 * Each section has a rule and a session of its own. Nothing asks for an approval at any point.
 *
 * How a rule is added is decided by the candidate's version (`keepsNewRulesInTheRepository`). Before
 * FIRST_CORE_WITH_RULE_MIGRATION, `rerail rules add` keeps it on this computer. From it, the rule is a file in the
 * repository's `.rerail/rules/` (`docs/writing-rules.md`, "A repository's own rules"), saved by the person or written by
 * the agent's session, uncommitted, so it runs in this checkout; `rerail packs list` lists it there. From
 * FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS until FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED a `.rerail` rule
 * added with `rules add` is listed a second or two later (#1440); a `.rerail` rule saved in `.rerail/rules/` is listed once
 * the daemon has read it, which no command waits for. In both the flow waits for the listing.
 *
 * Only a session's own (ongoing) findings count: a scan runs in Log and never steers. A candidate that predates the
 * approval guard's removal still holds a created rule in Log until a person approves it, so the steering and approval
 * checks of section 1 are skipped for it, with the reason.
 *
 * The dashboard offers no control that limits a rule to a folder: a rule's scope is changed by the coding agent
 * (`/rerail-create`, "Scope"), which the agent tier's A2 checks.
 */
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect as expectPage, type Page } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval, skippedPart } from "../support/approvals.js";
import { AUDIT_SETTLES_WITHIN_MS, auditSettled, steerOfWrite, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_ADDING_RERAIL_RULES, FIRST_CORE_CALLING_THE_MODE_LOG, FIRST_CORE_CALLING_THE_MODE_LOG_ONLY, FIRST_CORE_CALLING_THE_MODE_LOG_ONLY_AGAIN, FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED, FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS, FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD, FIRST_CORE_TOASTING_A_MODE_CHANGE_IN_ONE_LINE, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { addCreatedRule, breakingFile, keepsNewRulesInTheRepository, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import type { JourneyReview, StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Actor, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type ScriptedSession, type Steer } from "../support/scripted-agent.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 2 * AUDIT_SETTLES_WITHIN_MS + 60_000;
/** How long a dashboard page has to draw what the daemon holds after it opens. */
const DRAW_TIMEOUT_MS = 30_000;
/**
 * How long a `.rerail` rule may take to be listed after `rules add` returns, on a candidate that lists it late (#1440):
 * its file is read in a child process, in 0.4 s and 2.2 s on an idle machine.
 */
const RERAIL_RULE_LISTED_WITHIN_MS = 30_000;

type Format = "json" | "rerail";
type Who = "person" | "agent";

/** Who creates a rule, in which format: the person writes a `.rerail` file, the agent a JSON rule. */
const CREATORS: Array<{ who: Who; format: Format }> = [
  { who: "person", format: "rerail" },
  { who: "agent", format: "json" },
];

/** Section 2's rule, which steers too often, and one that stays on throughout: every write there breaks both. */
const NOISY: CreatedRule = { id: "local:journey-noisy-call", marker: "noisyCall", mode: "steer" };
const STEADY: CreatedRule = { id: "local:journey-steady-call", marker: "steadyCall", mode: "steer" };
const NOISY_SESSION = "own-rules-noisy";
/** Section 3's rule, the steer the agent declines, and its reason. */
const DECLINED: CreatedRule = { id: "local:journey-declined-call", marker: "declinedCall", mode: "steer" };
const DECLINE_SESSION = "own-rules-declined";
const REASON = "this call is part of a migration the rule does not know about yet";

/** A finding as `GET /api/violations` lists it. */
type Violation = RecordedFinding & { declinedReasons: string[] };

/**
 * Why the candidate's `rules add` takes no rule in `format`, or undefined when it does. Decided by its version, never
 * by what it prints: a candidate that drops a format it shipped fails rather than skips.
 */
async function formatNotTaken(format: Format): Promise<string | undefined> {
  if (format !== "rerail" || !predatesRelease((await journeyCandidate()).core, FIRST_CORE_ADDING_RERAIL_RULES)) return undefined;
  return `rules add takes a .rerail rule from core ${FIRST_CORE_ADDING_RERAIL_RULES}`;
}

/**
 * Whether the candidate reads a `.rerail` rule's file after `rules add` has returned, so lists the rule late (#1440).
 * Decided by its version, as {@link formatNotTaken} is.
 */
async function listsRerailRulesLate(): Promise<boolean> {
  const { core } = await journeyCandidate();
  return !predatesRelease(core, FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS) && predatesRelease(core, FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED);
}

/**
 * One rule, in one format, named for the actor that creates it. Its marker, a call to a function nothing else calls, is
 * the one thing it forbids.
 */
function ruleOf(format: Format, name: string): { id: string; marker: string; file: string; text: string; saved: string } {
  const id = `local:journey-create-${format}-${name}`;
  const marker = `legacy${format === "json" ? "Json" : "Rerail"}${name.charAt(0).toUpperCase()}${name.slice(1)}`;
  const description = `Do not call ${marker}(): it is gone.`;
  if (format === "json") {
    const draft = {
      kind: "code",
      rule: {
        format: "rerail.policy/v1",
        id,
        revision: 1,
        mode: "steer",
        title: `No ${marker} call`,
        description,
        scope: { include: ["src/**/*.ts"], exclude: [] },
        clauses: [
          {
            id: "legacy-call",
            forbid: { regex: { source: "file.content", pattern: `\\b${marker}\\(` } },
            violation: { code: "LEGACY_CALL", anchor: "witness.span", message: description },
          },
        ],
      },
      cases: {
        caught: [{ path: "src/a.ts", content: `${marker}();\n` }],
        passed: [{ path: "src/a.ts", content: "current();\n" }],
      },
    };
    return { id, marker, file: `${id.slice("local:".length)}.json`, text: JSON.stringify(draft, null, 2), saved: `${JSON.stringify(draft.rule, null, 2)}\n` };
  }
  const text = [
    `.policy "${id}" revision 1`,
    `.description "${description}"`,
    ".language typescript",
    ".mode steer",
    '.scope include "src/**/*.ts"',
    '.violation LegacyCall(at: node) code "LEGACY_CALL" "' + description + '"',
    `LegacyCall(c) :- kind(c, "call_expression"), field(c, "function", f), text(f, "${marker}").`,
    ".test legacy_call_is_reported",
    '    .fixture "src/a.ts" ```',
    `        ${marker}();`,
    "        ```",
    '    .expect LEGACY_CALL at "src/a.ts":1',
    ".end",
    "",
  ].join("\n");
  return { id, marker, file: `${id.slice("local:".length)}.rerail`, text, saved: text };
}

describe("making rules your own", () => {
  let sandbox: Sandbox | undefined;
  let repositoryKey = "";
  let predates = false;
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const api = () => daemonClient(installed());
  /** The journey review shows the person's rule; the agent's runs the same steps unrecorded. */
  const reviews = {
    recorded: sandboxReview("own-rules", () => installed(), () => core),
    unrecorded: sandboxReview("own-rules", () => installed(), () => core, { record: false }),
  };
  const review = reviews.recorded;
  const dashboardAt = (hash: string, query = ""): ReturnType<typeof openDashboard> =>
    openDashboard(installed(), `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(realpathSync(installed().repo))}${query}#${hash}`);

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    sandbox = await createSandbox({ name: "own-rules" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    predates = await candidatePredatesApprovalRemoval(sandbox);
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`own-rules failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  /** The rule `id` as the repository lists it for the checkout, or undefined while it is not listed. */
  const listedRule = async (id: string): Promise<{ on: boolean; mode: string; source: { kind: string; id: string } } | undefined> => {
    const rerail = installed();
    const { rules } = await daemonClient(rerail).get<{ rules: Array<{ rule: { id: string }; on: boolean; mode: string; source: { kind: string; id: string } }> }>("/api/repository/rules", { repository: repositoryKey, checkout: realpathSync(rerail.repo) });
    return rules.find((each) => each.rule.id === id);
  };

  /**
   * The rule `id` as the repository lists it after it is added. A `.rerail` rule added with `rules add` is waited for
   * where the candidate lists it late (#1440).
   */
  /**
   * The rule as `/api/repository/rules` lists it once it is added. The daemon reads a `.rerail` file in a child process
   * and lists it once read, so it waits for one: one saved in `.rerail/rules/`, which no command waits for, and one
   * `rules add` returned before it was read (#1440).
   */
  const listedAfterAdd = async (format: Format, id: string, saved: boolean): Promise<{ on: boolean; mode: string; source: { kind: string; id: string } } | undefined> => {
    if (format === "rerail" && (saved || (await listsRerailRulesLate()))) {
      await vi.waitFor(async () => {
        if ((await listedRule(id)) === undefined) throw new Error(`${id} is not in /api/repository/rules ${RERAIL_RULE_LISTED_WITHIN_MS / 1000} s after it was ${saved ? "saved" : "added"}`);
      }, { timeout: RERAIL_RULE_LISTED_WITHIN_MS, interval: 100 });
    }
    return await listedRule(id);
  };

  describe("1. a rule of your own", () => {
    for (const { format, who } of CREATORS) it(`a ${format} rule created by ${who === "person" ? "a person" : "an agent"} steers at once, is shown and is listed, and nothing asks for an approval`, async (context) => {
      const rerail = installed();
      const notTaken = await formatNotTaken(format);
      if (notTaken !== undefined) context.skip(notTaken);
      const { id, marker, file, text, saved } = ruleOf(format, who);
      const inRepository = await keepsNewRulesInTheRepository(rerail);
      const creatorReview: JourneyReview = who === "person" ? reviews.recorded : reviews.unrecorded;
      const sessionId = `own-rules-${format}-${who}`;
      const actor: Actor = who === "person" ? "person" : { agent: "claude-code", sessionId };
      const checkout = realpathSync(rerail.repo);
      const ran = async (args: string[]): Promise<string> => {
        const result = await rerail.rerail(args, { actor });
        expect(result.status, `rerail ${args.join(" ")}\n${result.stdout}\n${result.stderr}`).toBe(0);
        return result.stdout;
      };

      // The coding agent's session is open when the rule is created, as when a person asks for a rule mid-session.
      const session = scriptedSession(rerail, "claude-code", sessionId);
      await session.start();
      try {
        const draft = join(rerail.root, file);
        writeFileSync(draft, text);
        await creatorReview.step("test", async (step) => step.text(await step.typed(() => ran(["rules", "test", draft]))));
        await creatorReview.step("add", async (step) => {
          if (!inRepository) {
            step.text(await step.typed(() => ran(["rules", "add", draft])));
            return;
          }
          // The rule's file in the repository's `.rerail/rules/`: the draft's `rule` for a JSON rule, the file itself for a
          // `.rerail` one. The person saves it; the agent writes it with its edit tool, which Rerail checks like any edit.
          const ruleFile = `.rerail/rules/${file}`;
          if (who === "person") {
            mkdirSync(dirname(join(rerail.repo, ruleFile)), { recursive: true });
            writeFileSync(join(rerail.repo, ruleFile), saved);
          } else {
            const written = await session.write(ruleFile, saved);
            expect(written.steers, `the agent's write of ${ruleFile}:\n${written.output}`).toEqual([]);
          }
          const loaded = await step.typed(() => ran(["packs", "list"]));
          step.text(loaded);
          expect(loaded, "rerail packs list, among the repository's own rules").toContain(`${id} (`);
        });
        await creatorReview.step("show", async (step) => {
          const shown = await step.typed(() => ran(["rules", "show", id]));
          step.text(shown);
          expect(shown, "rules show").toContain(id);
        });

        // The rule is on in the checkout, and in Steer at once where nothing holds it in Log.
        const listed = await listedAfterAdd(format, id, inRepository);
        expect(listed, `${id} in /api/repository/rules`).toMatchObject({ on: true });
        if (predates) await skippedPart(context, `${id} steers at once`, APPROVAL_GUARD_SKIP_REASON);
        else expect(listed, id).toMatchObject({ mode: "steer" });
        // Where the rule is kept: the repository's own rules (the `worktree` pack), or the rules kept on this computer.
        if (inRepository) expect(listed!.source, `where ${id} comes from`).toMatchObject({ kind: "pack", id: "worktree" });
        else expect((await api().get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules")).rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(id);

        // A session that breaks it is steered by it, and the fix is not.
        if (!predates) {
          await creatorReview.step("broken", async (step) => {
            // In the write's turn, or at the next call when the check of the rules just changed outlasts the hooks' wait.
            const broken = await step.agentCall(session, () => session.write(`src/${marker}.ts`, `${marker}();\n`));
            const { steer, next } = await steerOfWrite(api(), session, sessionId, `src/${marker}.ts`, broken);
            if (next !== undefined && steer !== undefined) step.steer("late");
            expect(steer, `${id} steers the session that breaks it:\n${broken.output}\n${next?.output ?? ""}`).toBeDefined();
            expect(steer!.text).toContain(id);
          });
          await auditSettled(api(), sessionId);
          const own = await api().get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: id, since: "0", limit: "200" });
          expect(own.violations.map((violation) => violation.logged), "the session's own findings of the rule, steered").toEqual([false]);
          await creatorReview.step("fixed", async (step) => {
            const fixed = await step.agentCall(session, () => session.write(`src/${marker}.ts`, "current();\n"));
            expect(fixed.steers, fixed.output).toEqual([]);
          });
        }

        // The dashboard's Created by you page lists it. Where the Overview says which rules changed, it names it too.
        const dashboard = await openDashboard(rerail, `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout)}#created`);
        try {
          const { page } = dashboard;
          await creatorReview.step("created-page", async (step) => {
            const row = page.locator(`#content .row[data-i="${id}"]`);
            await expectPage(row).toHaveCount(1);
            step.acted(Date.now() - dashboard.openedAt);
            await step.screenshot(page, [{ locator: row, label: "The rule, as added" }]);
          });
          await page.evaluate(() => { location.hash = "overview"; });
          await expectPage(page.locator("#content .rollhead h2")).toHaveText("Overview");
          const changed = page.locator("#content").filter({ hasText: "Your rules changed" });
          if ((await changed.count()) > 0) await expectPage(changed).toContainText(id);
        } finally {
          await dashboard.close();
        }

        await assertNothingAsksForApproval(rerail, sessionId, context);
      } finally {
        await session.stop();
      }
    }, 900_000);
  });

  /**
   * Section 2. Every write that breaks the noisy rule also breaks the steady one, which stays on: its steer and finding
   * show that the write was checked, so a missing finding of the noisy rule means it was off, not that the check had not
   * run.
   */
  describe("2. a noisy rule turned down on the dashboard", () => {
    let session: ScriptedSession | undefined;
    let writes = 0;

    const open = (): ScriptedSession => {
      if (session === undefined) throw new Error("the session was not started");
      return session;
    };
    const findings = async (): Promise<RecordedFinding[]> =>
      (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { sessionId: NOISY_SESSION, since: "0", limit: "200" })).violations;

    /**
     * The session's next write: a new file that breaks both rules. Answers the steer for it in the write's turn, what
     * the turn's hooks said, and the rules of the findings it recorded, logged or steered. Recorded as `step`'s tool
     * call when given.
     */
    const breakBoth = async (step?: StepContext): Promise<{ steer: Steer | undefined; output: string; recorded: Array<{ ruleId: string; logged: boolean }> }> => {
      const before = new Set((await findings()).map((each) => each.id));
      const file = `src/noisy${++writes}.ts`;
      const write = () => open().write(file, `${NOISY.marker}();\n${STEADY.marker}();\n`);
      const turn = await (step === undefined ? write() : step.agentCall(open(), write));
      await auditSettled(api(), NOISY_SESSION);
      const recorded = (await findings()).filter((each) => !before.has(each.id)).map(({ ruleId, logged }) => ({ ruleId, logged })).sort((a, b) => a.ruleId.localeCompare(b.ruleId));
      return { steer: steerFor(file, turn), output: turn.output, recorded };
    };

    /** The noisy rule's sheet on the dashboard, drawn from the daemon's data: its switch reads `on`. */
    const openSheet = async (on: boolean): Promise<Awaited<ReturnType<typeof openDashboard>>> => {
      const dashboard = await dashboardAt(`rule/${NOISY.id}`);
      // The switch reads off until the page has read the rule, so only a drawn page shows it on.
      if (on) await expectPage(sheetSwitch(dashboard.page)).toHaveAttribute("aria-checked", "true", { timeout: DRAW_TIMEOUT_MS });
      await expectPage(dashboard.page.locator("#panel")).toContainText(NOISY.id, { timeout: DRAW_TIMEOUT_MS });
      return dashboard;
    };

    afterAll(async () => {
      await session?.stop().catch(() => undefined);
    }, 120_000);

    it("steers a session for the noisy rule the person created", async () => {
      await addCreatedRule(installed(), NOISY);
      await addCreatedRule(installed(), STEADY);
      const steeredSession = scriptedSession(installed(), "claude-code", NOISY_SESSION);
      session = steeredSession;
      await steeredSession.start();
      const file = breakingFile(NOISY);
      await review.step("noisy-steered", async (step) => {
        // In the write's turn, or at the next call when the check of the rules just added outlasts the hooks' wait.
        const broken = await step.agentCall(steeredSession, () => steeredSession.write(file.path, file.text));
        const { steer, next } = await steerOfWrite(api(), steeredSession, NOISY_SESSION, file.path, broken);
        if (next !== undefined && steer !== undefined) step.steer("late");
        expect(steer, `${NOISY.id} steers the session:\n${broken.output}\n${next?.output ?? ""}`).toBeDefined();
        expect(steer!.text).toContain(NOISY.id);
      });
      await auditSettled(api(), NOISY_SESSION);
    }, STEP_TIMEOUT_MS);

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
      if (predatesRelease(core, FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD)) context.skip(`${core}'s rule sheet shows a rule's mode read-only; its Steer · Log only choice is from ${FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD}`);
      const dashboard = await openSheet(true);
      try {
        const { page } = dashboard;
        await review.step("log-only", async (step) => {
          await step.click(() => chooseMode(page, logChoice(core), modeToast(core, "Log")));
          await step.screenshot(page, [
            { locator: page.locator("#panel .modechoice"), label: `${logChoice(core)}, chosen` },
            { locator: page.locator("#toast"), label: "What the dashboard says it did" },
          ]);
        });
        await review.step("logged", async (step) => {
          const logged = await breakBoth(step);
          expect(logged.recorded, "the findings of the write after the rule was set to Log only").toEqual([{ ruleId: NOISY.id, logged: true }, { ruleId: STEADY.id, logged: false }]);
          expect(logged.output, "the steer of the write after the rule was set to Log only").not.toContain(NOISY.id);
        });

        await chooseMode(page, "Steer", modeToast(core, "Steer"));
        const steered = await breakBoth();
        expect(steered.steer, steered.output).toBeDefined();
        expect(steered.output, "the steer of the write after the rule was set to Steer again").toContain(NOISY.id);
        expect(steered.recorded, "the findings of the write after the rule was set to Steer again").toEqual([{ ruleId: NOISY.id, logged: false }, { ruleId: STEADY.id, logged: false }]);
      } finally {
        await dashboard.close();
      }
    }, STEP_TIMEOUT_MS);
  });

  describe("3. the coding agent declines a steer, with a reason", () => {
    let session: ScriptedSession | undefined;
    const agent = { agent: "claude-code", sessionId: DECLINE_SESSION } as const;
    const ownViolations = async (): Promise<Violation[]> =>
      (await api().get<{ violations: Violation[] }>("/api/violations", { sessionId: DECLINE_SESSION, ruleId: DECLINED.id, since: "0", limit: "200" })).violations;

    afterAll(async () => {
      await session?.stop().catch(() => undefined);
    }, 120_000);

    it("is steered, and no note answers the steer yet", async () => {
      await addCreatedRule(installed(), DECLINED);
      const steeredSession = scriptedSession(installed(), "claude-code", DECLINE_SESSION);
      session = steeredSession;
      await steeredSession.start();
      const file = breakingFile(DECLINED);
      await review.step("decline-steered", async (step) => {
        // In the write's turn, or at the next call when the check of the rule just added outlasts the hooks' wait.
        const broken = await step.agentCall(steeredSession, () => steeredSession.write(file.path, file.text));
        const { steer, next } = await steerOfWrite(api(), steeredSession, DECLINE_SESSION, file.path, broken);
        if (next !== undefined && steer !== undefined) step.steer("late");
        expect(steer, `the session is steered by ${DECLINED.id}:\n${broken.output}\n${next?.output ?? ""}`).toBeDefined();
        expect(steer!.text).toContain(DECLINED.id);
      });
      await auditSettled(api(), DECLINE_SESSION);

      const violations = await ownViolations();
      expect(violations.map((violation) => violation.logged), "the session's own findings of the rule, steered").toEqual([false]);
      expect(violations[0]!.declinedReasons).toEqual([]);
    }, STEP_TIMEOUT_MS);

    it("keeps the reason the coding agent gives, and lists it", async () => {
      await review.step("decline", async (step) => {
        const recorded = await step.typed(() => installed().rerail(["feedback", DECLINED.id, REASON], { actor: agent }));
        step.text(recorded.stdout);
        expect(recorded.status, `${recorded.stdout}\n${recorded.stderr}`).toBe(0);
        expect(recorded.stdout).toContain(`Rerail kept your note on ${DECLINED.id}`);
      });

      await review.step("list", async (step) => {
        const listed = await step.typed(() => installed().rerail(["feedback", "list", "--rule", DECLINED.id]));
        step.text(listed.stdout);
        expect(listed.status, `${listed.stdout}\n${listed.stderr}`).toBe(0);
        expect(listed.stdout).toContain(DECLINED.id);
        expect(listed.stdout).toContain(REASON);
        // The note belongs to the session the rule steered, which `feedback list` leaves out of what a person pastes into an issue.
        expect(listed.stdout).not.toContain(DECLINE_SESSION);
      });
    });

    it("gives the reason as the declined steer's, and the dashboard's session history shows it", async () => {
      expect((await ownViolations()).map((violation) => violation.declinedReasons), "GET /api/violations").toEqual([[REASON]]);

      const dashboard = await dashboardAt("sessions", `&sessionId=${encodeURIComponent(DECLINE_SESSION)}&host=claude-code`);
      try {
        await review.step("session-history", async (step) => {
          // The card names its rule, so a page that has not drawn the session's violations yet matches nothing.
          const card = dashboard.page.locator("#content .corr").filter({ hasText: DECLINED.id });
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
    }, STEP_TIMEOUT_MS);

    it("shows the declined steer and its reason in History by rule", async () => {
      const dashboard = await dashboardAt(`history?rule=${encodeURIComponent(DECLINED.id)}`);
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
    }, STEP_TIMEOUT_MS);
  });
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

/** What the dashboard's toast says once a rule's mode changed to `to`, in the words of `core`'s dashboard. */
function modeToast(core: string, to: "Steer" | "Log"): RegExp {
  if (predatesRelease(core, FIRST_CORE_TOASTING_A_MODE_CHANGE_IN_ONE_LINE)) return to === "Steer" ? /steers: Rerail tells your coding agent/u : /is Log only: Rerail records its violations/u;
  const log = toastedLogName(core);
  return to === "Steer" ? new RegExp(`Changed from ${log} to Steer`, "u") : new RegExp(`Changed from Steer to ${log}(?! only)`, "u");
}

/** Whether `core` is a release whose dashboard calls the mode Log everywhere (0.3.1 only). */
const callsTheModeLog = (core: string): boolean => !predatesRelease(core, FIRST_CORE_CALLING_THE_MODE_LOG) && predatesRelease(core, FIRST_CORE_CALLING_THE_MODE_LOG_ONLY_AGAIN);

/** The name `core`'s dashboard gives the Log mode in its toast. */
const toastedLogName = (core: string): "Log" | "Log only" => (predatesRelease(core, FIRST_CORE_CALLING_THE_MODE_LOG_ONLY) || callsTheModeLog(core) ? "Log" : "Log only");

/** The label of the Log mode in `core`'s Steer · Log only choice. */
const logChoice = (core: string): "Log" | "Log only" => (callsTheModeLog(core) ? "Log" : "Log only");

/** Presses the sheet's `label` mode choice and waits for the dashboard's write to be answered, the choice to read pressed and the toast. */
async function chooseMode(page: Page, label: "Steer" | "Log" | "Log only", toast: RegExp): Promise<void> {
  const choice = page.locator("#panel .modechoice").getByRole("button", { name: label, exact: true });
  const saved = page.waitForResponse((response) => response.url().includes("/api/repository/settings") && response.request().method() === "PUT");
  await choice.click();
  const response = await saved;
  expect(response.ok(), `the dashboard's write answered ${response.status()}: ${await response.text()}`).toBe(true);
  await expectPage(choice).toHaveAttribute("aria-pressed", "true");
  await expectPage(page.locator("#toast")).toContainText(toast);
}
