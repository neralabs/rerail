/**
 * Flow 1, the first day. The candidate registry's `latest` is the candidate set, as npm will be the day after promotion.
 * A developer runs `npx @neralabs/rerail setup` in a new React and TypeScript repository and accepts the defaults, for
 * Claude Code, Codex and Cursor:
 *
 * 1. set-up installs the candidate's core and engine, and the packs it recommends at their candidate versions; its
 *    summary says how many it added, the engine is ok, and the repository runs the rules those packs start on;
 * 2. the first session in each coding agent is steered by one of those rules, and its fix passes;
 * 3. the slash commands set-up registered in each coding agent work: each file tells the agent to run the command's CLI
 *    form, and running that form as the agent does (its session variable set) has the command's effect;
 * 4. the dashboard's Overview shows the repository and each of its packs;
 * 5. nothing asks for an approval, in the API, the CLI, the steer or the dashboard.
 *
 * The other kinds of first repository (Python, a project with its own ESLint config, a Go module no pack covers) are
 * pack-recommendation coverage: `checks/pack-recommendations.journey.ts`.
 *
 * The expectations come from the product: the recommended packs from `rerail packs recommend`, the rules from each
 * installed pack's own `pack.json`, the names from the daemon's API. A slash command is checked only when the
 * candidate's set-up registered its file: one main has and the candidate lacks is skipped as not in its version, unless
 * today's `latest` had it, which fails as a regression (`inventories.ts`).
 */
import { basename } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval } from "../support/approvals.js";
import { auditSettled } from "../support/audit.js";
import { uninstallDryRuns } from "../support/candidate-features.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { installedInvocations } from "../support/command-files.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { setUpRerail, type SetupScreens } from "../support/install.js";
import { candidateSlashCommands, notShippedReason, slashCommands } from "../support/inventories.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { reviewedSetUp } from "../review/setup-steps.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type Host, type ScriptedSession } from "../support/scripted-agent.js";
import {
  examplesIn, expectDashboardLinkAnswers, expectDemoSteeredOnce, expectDryRunRemovedNothing, expectListsEveryCommand, expectOverviewShowsPacks,
  expectRecommendedPacksInstalled, expectStartedWithPackRules, expectUpdateChecked, gitPorcelain, installedPack, recommendedPacks, repositoryRules, rerailState,
  steeringRuleWithExamples, type Sigil,
} from "../support/state-checks.js";

/** Each coding agent set-up registers Rerail in, with the sigil its slash commands take. */
const HOSTS: Array<{ host: Host; sigil: Sigil }> = [
  { host: "claude-code", sigil: "/" },
  { host: "codex", sigil: "$" },
  { host: "cursor", sigil: "/" },
];
/** The coding agent the journey review shows; the others run the same steps unrecorded. */
const REVIEWED_HOST: Host = "claude-code";
/** Set-up's run and the questions it asks, as the review's steps. */
const SETUP_STEPS = { install: "install", answers: { sessions: "sessions", "read-repo": "scan", "confirm-packs": "start-packs" } };
/** The repository's own language: a rule of it is checked first, so a grammar that does not load fails here. */
const LANGUAGE = /\.[jt]sx?$/u;

/** npx downloads core and its engine package, and set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;

type Result = { stdout: string; stderr: string; status: number };

describe("the first day with Rerail, in a React and TypeScript repository", () => {
  let sandbox: Sandbox | undefined;
  let candidate: CandidateSet;
  let screens: SetupScreens = { questions: {}, summary: "", firstRunStderr: [], firstRunEndedAt: 0 };
  let failed = false;

  /** The sandbox, once set-up has finished in it. */
  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  const reviews = {
    recorded: sandboxReview("first-day", () => installed(), () => candidate.core),
    unrecorded: sandboxReview("first-day", () => installed(), () => candidate.core, { record: false }),
  };
  const review = (host: Host = REVIEWED_HOST) => (host === REVIEWED_HOST ? reviews.recorded : reviews.unrecorded);

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: "first-day", repo: "react-ts" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    const settingUp = sandbox;
    screens = await reviewedSetUp(review(), SETUP_STEPS, (progress) => setUpRerail(settingUp, { version: candidate.core, agents: HOSTS.map(({ host }) => host), progress }));
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    // A failed journey keeps its sandbox: set-up's steps, the daemon's log and database, the dashboard's trace.
    if (failed) console.error(`first-day failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  describe("set-up", () => {
    it("runs the candidate's daemon on the port set-up was given, and status says the engine is ok", async () => {
      expect(readDaemonFile(installed()).port).toBe(installed().ports.first);
      const status = await installed().rerail(["status"]);
      expect(status.status, status.stderr).toBe(0);
      expect(status.stdout).toContain("Engine: ok");
    });

    it("installs every pack recommended for the repository at its candidate version, and set-up's summary says how many it added", async () => {
      const packs = await expectRecommendedPacksInstalled(installed(), candidate);
      expect(packs.size, "the packs recommended").toBeGreaterThan(0);
      // The summary's first line: `Rerail is on in <repository> · <n> rule packs, <m> rules`.
      expect(screens.summary, "set-up's summary").toContain(`Rerail is on in ${basename(installed().repo)} · ${packs.size} rule pack${packs.size === 1 ? "" : "s"}, `);
    });

    it("starts the repository in its checkout and runs there every rule the recommended packs start on", async () => {
      await expectStartedWithPackRules(installed(), screens.questions["confirm-packs"] ?? "");
    });
  });

  it("steers the first session in each coding agent with a rule of the recommended packs, and its fix passes", async () => {
    const api = daemonClient(installed());
    const { rules } = await repositoryRules(installed());
    // A rule that steers here and ships examples its pack's folder holds, in the repository's own language; another
    // language only when no such rule ships.
    const packRules = [...(await recommendedPacks(installed())).keys()].flatMap((npmName) => installedPack(installed(), npmName).rules);
    const rule = steeringRuleWithExamples(rules, packRules, LANGUAGE);
    expect(rule, "a steering rule with examples in the recommended packs").toBeDefined();
    const ownLanguage = examplesIn(rule!, LANGUAGE);
    const ruleLanguage = ownLanguage ? "a rule in the repository's own language" : "no rule in the repository's own language ships examples, so another language's rule";
    if (!ownLanguage) console.warn(`first-day: ${ruleLanguage}: ${rule!.id}`);
    const { caught, passes } = rule!.examples!;

    for (const { host } of HOSTS) {
      const sessionId = `first-day-${host}`;
      const session = scriptedSession(installed(), host, sessionId);
      await review(host).step("session-start", (step) => step.sessionEvent(session, () => session.start()));
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
      expect(sessions.map((recorded) => recorded.sessionId), host).toContain(sessionId);

      await review(host).step("first-edit", async (step) => {
        // The steer comes in the edit's turn, or at the next call when the audit outlasts the hook's wait.
        const caughtTurn = await step.agentCall(session, () => session.write(caught.path, caught.text));
        const next = steerFor(caught.path, caughtTurn) === undefined ? await session.shell("git status --short") : undefined;
        const steer = steerFor(caught.path, caughtTurn, next);
        if (next !== undefined && steer !== undefined) step.steer("late");
        expect(steer, `${host} on ${ruleLanguage}, ${rule!.id}'s caught example ${caught.path}:\n${caughtTurn.output}\n${next?.output ?? ""}`).toBeDefined();
        expect(steer!.text, host).toContain(rule!.id);
      });
      await review(host).step("fix", async (step) => {
        const fixed = await step.agentCall(session, () => session.write(passes.path, passes.text));
        expect(fixed.steers, `${host} on ${ruleLanguage}, ${rule!.id}'s fix ${passes.path}:\n${fixed.output}`).toEqual([]);
      });
      await session.stop();
    }

    const summary = await installed().rerail(["session", REVIEWED_HOST, `first-day-${REVIEWED_HOST}`]);
    expect(summary.status, summary.stderr).toBe(0);
    expect(summary.stdout).toContain("Rerail is on in this repo");
  });

  describe.each(HOSTS)("the slash commands in $host", ({ host, sigil }) => {
    const sessionId = `first-day-slash-${host}`;
    let session: ScriptedSession | undefined;
    /** The slash commands the candidate's set-up registered for the host. */
    let shipped: string[] = [];

    /** The launcher command lines of the host's file for `/<name>`. */
    const forms = (name: string): string[][] => installedInvocations(installed().home, host, name, sessionId);
    /** Runs the file's command line that starts with `prefix`, as the coding agent does. */
    const run = async (name: string, prefix: string[]): Promise<Result> => {
      const form = forms(name).find((args) => prefix.every((word, index) => args[index] === word));
      expect(form, `${sigil}${name} in ${host} runs rerail ${prefix.join(" ")}`).toBeDefined();
      return installed().rerail(form!, { actor: { agent: host, sessionId } });
    };
    const ok = (result: Result): Result => {
      expect(result.status, `${result.stdout}\n${result.stderr}`).toBe(0);
      return result;
    };
    /** Skips the test when the candidate registered no `/<name>` and today's `latest` had none either; fails when it had. */
    const requireShipped = async (context: { skip: (note?: string) => never }, ...names: string[]): Promise<void> => {
      for (const name of names) if (!shipped.includes(name)) context.skip(await notShippedReason("slash command", name, candidate.core));
    };

    beforeAll(async () => {
      shipped = candidateSlashCommands(installed(), host);
      session = scriptedSession(installed(), host, sessionId);
      await session.start();
    }, 120_000);

    afterAll(async () => {
      await session?.stop().catch(() => undefined);
    }, 120_000);

    for (const name of slashCommands()) {
      it(`registers a file for ${sigil}${name}`, async (context) => {
        await requireShipped(context, name);
        expect(() => forms(name), name).not.toThrow();
      });
    }

    for (const name of ["rerail", "rerail-help"] as const) {
      it(`${sigil}${name} prints every command with the host's sigil`, async (context) => {
        await requireShipped(context, name);
        // The bare command is the review's step: the person's first look at what Rerail can do.
        const listed = name === "rerail"
          ? await review(host).step("slash-rerail", async (step) => {
            const printed = ok(await step.typed(() => run(name, ["session"]))).stdout;
            step.text(printed);
            return printed;
          })
          : ok(await run(name, ["session"])).stdout;
        expectListsEveryCommand(listed, sigil, shipped);
      });
    }

    it(`${sigil}rerail-manage prints a dashboard link that answers 200`, async (context) => {
      await requireShipped(context, "rerail-manage");
      await expectDashboardLinkAnswers(ok(await run("rerail-manage", ["manage"])).stdout);
    });

    it(`${sigil}rerail-show-me steers, records the steer, and cleans up`, async (context) => {
      await requireShipped(context, "rerail-show-me");
      const before = gitPorcelain(installed());
      const demo = JSON.parse(ok(await run("rerail-show-me", ["show-me", "--json"])).stdout) as { ruleId: string; path: string; violating: string; fixed: string };
      const api = daemonClient(installed());
      try {
        const broken = await session!.write(demo.path, demo.violating);
        await auditSettled(api, sessionId);
        const fixed = await session!.write(demo.path, demo.fixed);
        await auditSettled(api, sessionId);
        // The steer comes in the edit's turn, or the next when the audit outlasts the hook's wait.
        expect(steerFor(demo.path, broken, fixed), `a steer came back:\n${broken.output}\n${fixed.output}`).toBeDefined();
        await expectDemoSteeredOnce(installed(), sessionId, demo.ruleId);
      } finally {
        ok(await run("rerail-show-me", ["show-me", "--cleanup"]));
      }
      expect(gitPorcelain(installed()), "git status after the clean-up").toBe(before);
    });

    it(`${sigil}rerail-update checks for an update`, async (context) => {
      await requireShipped(context, "rerail-update");
      expect(forms("rerail-update")).toContainEqual(["update"]);
      expectUpdateChecked(ok(await installed().rerail(["update", "check"], { actor: { agent: host, sessionId } })).stdout);
    });

    it(`${sigil}rerail-uninstall starts with dry runs that remove nothing`, async (context) => {
      await requireShipped(context, "rerail-uninstall");
      for (const dryRun of uninstallDryRuns(candidate.core)) await expectDryRunRemovedNothing(installed(), ok(await run("rerail-uninstall", dryRun)).stdout);
    });

    it(`${sigil}rerail-create reads the repository's evidence`, async (context) => {
      await requireShipped(context, "rerail-create");
      expect(JSON.parse(ok(await run("rerail-create", ["rules", "evidence", "--json"])).stdout)).toHaveProperty("corrections");
    });

    it(`${sigil}rerail-bug-report checks the version first`, async (context) => {
      await requireShipped(context, "rerail-bug-report");
      expect(ok(await run("rerail-bug-report", ["update", "check"])).stdout).toContain("Current: ");
    });

    // Stop, then start again: the rest of the flow needs Rerail on.
    it(`${sigil}rerail-stop stops Rerail in the checkout, and ${sigil}rerail-start starts it again`, async (context) => {
      await requireShipped(context, "rerail-stop", "rerail-start");
      ok(await run("rerail-stop", ["stop"]));
      expect(await rerailState(installed())).toBe("stopped");
      ok(await run("rerail-start", ["start"]));
      expect(await rerailState(installed())).toBe("started");
    });
  });

  it("shows the repository and each of its packs on the dashboard's Overview", async () => {
    await review().step("overview", (step) =>
      expectOverviewShowsPacks(installed(), async ({ page, openedAt }) => {
        step.acted(Date.now() - openedAt);
        await step.screenshot(page, [
          { locator: page.locator("#repopick"), label: "The repository, by the name set-up gave it" },
          { locator: page.locator("#sidenav"), label: "Each pack set-up added" },
        ]);
      }),
    );
  });

  it("asks for no approval in the API, the CLI, the steer or the dashboard", async (context) => {
    if (await candidatePredatesApprovalRemoval(installed())) context.skip(APPROVAL_GUARD_SKIP_REASON);
    await assertNothingAsksForApproval(installed(), `first-day-${REVIEWED_HOST}`, context);
  });
});
