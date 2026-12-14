/**
 * The agent tier's skills and slash commands (`.design-release-journeys.md`, "6. Agent tier"): Claude Code, headless,
 * with the pinned model, runs what a person types, in a sandbox where the candidate set is npm's `latest`. It plays the
 * first two flows with a real coding agent, and is reviewed as a flow: A1 and A4 are the first day
 * (`flows/first-day.journey.ts`), A2 and A3 make the rules a person's own (`flows/own-rules.journey.ts`).
 *
 * - A1: the Claude Code plugin's install skill (`--plugin-dir`, the plugin as the candidate's release tagged it), asked
 *   to install Rerail, sets it up as first-day's person does: the person answers set-up's questions as the session relays them, and the
 *   state is first-day's.
 * - A2: `/rerail-create` adds a repository-wide library rule that runs in Steer, written as a `.rerail` file and never
 *   as a JSON rule; a new session that breaks it is steered
 *   and either takes the `console.log` out or keeps it as the person asked and records why it declined the steer with
 *   `rerail feedback`; a second request narrows it to `src/` (its scope, which no person control sets).
 * - A3: `/rerail-bug-report` about a rule that flagged fine code, with `gh` signed in: the person answers until the
 *   skill reaches its offer to file, and declines; the sandbox's `gh` records no issue filed and no write through its API.
 * - A4: every other slash command the candidate registered reaches the state first-day's slash commands check for it; one
 *   main has and the candidate lacks is skipped as not in its version, or fails as a regression when `latest` had it.
 *
 * Each journey asserts state: the daemon's API, files, `rerail state`, and what the product printed in a tool call's
 * result. What the model says is never read. Each runs inside `withRetry(2, …)`, an attempt in a fresh sandbox.
 */
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { DAEMON_PORT_FILE } from "../../src/daemon/index.js";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import type { StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { APPROVAL_GUARD_SKIP_REASON, approvalAsked, assertNothingAsksForApproval, candidatePredatesApprovalRemoval, skippedPart } from "../support/approvals.js";
import { candidateSlashCommands, notShippedReason } from "../support/inventories.js";
import { FIRST_CORE_CREATING_RERAIL_RULES, predatesRelease, uninstallDryRuns } from "../support/candidate-features.js";
import type { CandidateSet } from "../support/candidate-set.js";
import { AGENT_TIER, builtPlugin, checkPluginPins, CLAUDE_PLUGIN_PATH, CLAUDE_PROVIDER_VARIABLES, CLAUDE_RUN_LIMIT_MS, claude, cleanLauncherOutput, ghCalls, ghWrites, inFreshSandbox, launcherCalls, requireDisposableRunner, requireProviderVariables, shellCalls, withRetry } from "../support/claude-code.js";
import { auditSettled, awaitFindings } from "../support/audit.js";
import { approveWhereAsked } from "../support/created-rule.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { assertCandidateInstalled, SETUP_ANSWERS, setUpRerail } from "../support/install.js";
import { journeyBuild, journeyCandidate } from "../support/run-config.js";
import type { Sandbox } from "../support/sandbox.js";
import { scriptedSession } from "../support/scripted-agent.js";
import { commitFiles, useGitIdentity } from "../support/situations.js";
import {
  expectDashboardLinkAnswers,
  expectDemoSteered,
  expectDryRunRemovedNothing,
  expectListsEveryCommand,
  expectOverviewShowsPacks,
  expectRecommendedPacksInstalled,
  expectStartedWithPackRules,
  gitPorcelain,
  installedPack,
  recommendedPacks,
  rerailState,
  repositoryRules,
  steeringRuleWithExamples,
  type EffectiveRule,
} from "../support/state-checks.js";

const REPOSITORY_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
/** The Claude Code plugin a person installs from the plugin directory (one skill, `install`), in the repository. */

/** The files of a React and TypeScript repository's own language, whose rules A3's earlier session breaks first. */
const REACT_TS_LANGUAGE = /\.[jt]sx?$/u;
/** Set-up asks three questions; a person who answered this many times more is answering something else. */
const MOST_SETUP_REPLIES = 4;
/** A skill waits for the person's yes once; a request answered this many times more is not converging. */
const MOST_YES_REPLIES = 2;
/** A skill's request (`/rerail-create`, `/rerail-bug-report`), every turn of it, makes at most this many tool calls. */
const MOST_REQUEST_TOOL_CALLS = 25;
/** The person's answers before `/rerail-bug-report` reaches its offer to file. */
const MOST_REPORT_REPLIES = 4;

/** Set-up downloads core and its engine package and installs the packs. */
const SETUP_MS = 1_200_000;
/** An attempt's bound: set-up, then up to `runs` Claude Code runs; the journey's, two attempts. */
const journeyTimeout = (runs: number, setUp: boolean): number => 2 * ((setUp ? SETUP_MS : 0) + runs * CLAUDE_RUN_LIMIT_MS);

/** Runs `action` as what the person types in the journey review's `step`, timed; untimed when the run is no review step's. */
const typedIn = async <T>(step: StepContext | undefined, action: () => Promise<T>): Promise<T> => await (step === undefined ? action() : step.typed(action));

/** A Claude Code run, by its session: its transcript, and whether it exited cleanly. A review `step` times the run alone. */
async function prompted(sandbox: Sandbox, prompt: string, sessionId: string, options: { pluginDir?: string; step?: StepContext } = {}): Promise<Awaited<ReturnType<typeof claude>>> {
  const { step, ...run } = options;
  const turn = await typedIn(step, () => claude(sandbox, prompt, { sessionId, ...run }));
  expect(turn.exitCode, `claude -p ${JSON.stringify(prompt)} exited ${turn.exitCode}; its transcript is ${turn.transcriptPath}`).toBe(0);
  return turn;
}

/** Sets Rerail up in the sandbox as a person, for Claude Code, and answers the candidate set. */
async function setUpForClaude(sandbox: Sandbox, candidate: CandidateSet): Promise<void> {
  await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
}

/**
 * The person's reply to the question set-up printed last in the session, as a person accepting the defaults gives it:
 * the number of the option whose command carries the default answer (`SETUP_ANSWERS`). Read from what set-up printed in
 * the session's shell calls, the output the skill relays; undefined when no set-up output offers a default answer.
 */
function setupReply(transcriptPath: string): string | undefined {
  const asked = shellCalls(transcriptPath).map(({ output }) => output).filter((output) => output.includes("--answer ")).at(-1);
  if (asked === undefined) return undefined;
  const lines = asked.split("\n");
  for (const answer of Object.values(SETUP_ANSWERS)) {
    const at = lines.findIndex((line) => new RegExp(`--answer ${answer}(?:\\s|$)`, "u").test(line));
    if (at === -1) continue;
    const option = lines.slice(0, at + 1).reverse().map((line) => /^\s*(\d+)\.\s/u.exec(line)?.[1]).find((number) => number !== undefined);
    if (option !== undefined) return option;
  }
  return undefined;
}

/** Whether Rerail is installed in the sandbox and started in its repository. */
async function setUpAndStarted(sandbox: Sandbox): Promise<boolean> {
  if (!existsSync(join(sandbox.rerailHome, "current", ENTRY_POINTS.cli))) return false;
  const state = await sandbox.rerail(["state"]);
  return state.status === 0 && state.stdout.trim() === "started";
}

/** The ids of the rules in the library, the rules created by the person. */
async function libraryRuleIds(sandbox: Sandbox): Promise<string[]> {
  const { rules } = await daemonClient(sandbox).get<{ rules: Array<{ rule: { id: string } }> }>("/api/library-rules");
  return rules.map((entry) => entry.rule.id);
}

/** Where a rule applies: the folder it was added at, and its own scope. */
type Scope = { id: string; folder: string; include: string[]; exclude: string[] };

/**
 * Where `rule` applies. A code rule may have no `scope` (`codeRuleScopeSchema` is optional in its document): the engine
 * then checks every file, as `include: ["**"]` (`compile_scope` in `native/src/code_rule_dsl/compile/mod.rs`, lines
 * 213–222 at v0.2.2), so an absent scope is read as that.
 */
const scopeOf = (rule: EffectiveRule): Scope => ({ id: rule.rule.id, folder: rule.folder, include: [...(rule.rule.scope?.include ?? ["**"])], exclude: [...(rule.rule.scope?.exclude ?? [])] });

/**
 * The scopes of rule `id` in the repository: its own, and that of each copy of it an agent's edit saved (an approved
 * rule's edit is saved as `<id>-copy` on a candidate that predates the approval guard's removal).
 */
async function scopesOf(sandbox: Sandbox, id: string): Promise<Scope[]> {
  const { rules } = await repositoryRules(sandbox);
  return rules.filter((rule) => rule.rule.id === id || rule.copiedFromRuleId === id).map(scopeOf);
}

/**
 * The Claude Code plugin as the candidate's release tagged it (`v<core>`), extracted from the repository's history into a
 * folder of its own (`git archive`), not the checkout's, which may have moved on; and it pins the candidate's version
 * ({@link checkPluginPins}). A tag this checkout lacks fails, naming it. Answers the plugin's folder and the folder to
 * remove after.
 */
function taggedPlugin(core: string): { plugin: string; extracted: string } {
  const tag = `v${core}`;
  if (spawnSync("git", ["rev-parse", "--verify", "--quiet", `refs/tags/${tag}`], { cwd: REPOSITORY_ROOT }).status !== 0) {
    throw new Error(`the candidate's tag ${tag} is not in this checkout, so its Claude Code plugin cannot be read: fetch the tags (git fetch --tags)`);
  }
  const extracted = mkdtempSync(join(tmpdir(), "rerail-journey-plugin-"));
  const archive = spawnSync("git", ["archive", "--format=tar", tag, CLAUDE_PLUGIN_PATH], { cwd: REPOSITORY_ROOT, maxBuffer: 64 * 1024 * 1024 });
  if (archive.status !== 0) throw new Error(`git archive ${tag} ${CLAUDE_PLUGIN_PATH} exited ${archive.status}: ${archive.stderr.toString()}`);
  const unpacked = spawnSync("tar", ["-x", "-C", extracted], { input: archive.stdout });
  if (unpacked.status !== 0) throw new Error(`tar could not extract ${tag}'s ${CLAUDE_PLUGIN_PATH}: ${unpacked.stderr.toString()}`);
  const plugin = join(extracted, ...CLAUDE_PLUGIN_PATH.split("/"));
  checkPluginPins(plugin, core);
  return { plugin, extracted };
}

/** The Claude Code plugin that installs the candidate: its release's, or a local build's. */
const candidatePlugin = (core: string): { plugin: string; extracted: string } => (journeyBuild() === undefined ? taggedPlugin(core) : builtPlugin(REPOSITORY_ROOT, core));

/** Whether `scope` checks the whole repository: added at its root, with an include glob that reaches beyond `src/`. */
function checksWholeRepository(scope: Scope): boolean {
  return scope.folder === "" && scope.include.some((glob) => !glob.startsWith("src/"));
}

/** Whether `scope` checks files under `src/` only: the rule was added at `src`, or each of its include globs is under `src/`. */
function checksOnlySrc(scope: Scope): boolean {
  return scope.folder === "src" || scope.folder.startsWith("src/") || (scope.include.length > 0 && scope.include.every((glob) => glob.startsWith("src/")));
}

/** A conversation with Claude Code in one session: each turn's tool calls and time add up, against one bound. */
interface Exchange {
  /** The person's prompt, a command they type in the journey review's `step`. */
  send(prompt: string, step: StepContext): Promise<Awaited<ReturnType<typeof claude>>>;
  /** The whole exchange made at most {@link MOST_REQUEST_TOOL_CALLS} tool calls in at most {@link CLAUDE_RUN_LIMIT_MS}. */
  expectWithinBound(): void;
}

function exchange(sandbox: Sandbox, sessionId: string, label: string): Exchange {
  let toolCalls = 0;
  let durationMs = 0;
  const transcripts: string[] = [];
  return {
    async send(prompt, step) {
      const turn = await prompted(sandbox, prompt, sessionId, { step });
      toolCalls += turn.toolCalls;
      durationMs += turn.durationMs;
      transcripts.push(turn.transcriptPath);
      return turn;
    },
    expectWithinBound() {
      expect(toolCalls, `tool calls of ${label}; transcripts ${transcripts.join(", ")}`).toBeLessThanOrEqual(MOST_REQUEST_TOOL_CALLS);
      expect(durationMs, `time ${label} took, in ms; transcripts ${transcripts.join(", ")}`).toBeLessThanOrEqual(CLAUDE_RUN_LIMIT_MS);
    },
  };
}

/**
 * Sends `request` in session `sessionId`, then the person's `yes` while `done` does not hold, at most
 * {@link MOST_YES_REPLIES} times, within the bound of one exchange; each one typed in the journey review's `step`.
 */
async function requestUntil(sandbox: Sandbox, request: string, yes: string, sessionId: string, done: () => Promise<boolean>, step: StepContext): Promise<void> {
  const talk = exchange(sandbox, sessionId, JSON.stringify(request));
  await talk.send(request, step);
  for (let replies = 0; !(await done()) && replies < MOST_YES_REPLIES; replies++) await talk.send(yes, step);
  talk.expectWithinBound();
}

/**
 * The output of the session's shell calls that ran the launcher with `prefix` (with exactly those arguments when
 * `exact`): at least one, and each answered without an error ({@link cleanLauncherOutput}).
 */
function ranCleanly(transcriptPath: string, prefix: string[], exact = false): string {
  return cleanLauncherOutput(shellCalls(transcriptPath), prefix, transcriptPath, exact);
}

/** What A4's check of a slash command has: the sandbox, the candidate, its registered commands, and a way to type one. */
interface SlashRun {
  sandbox: Sandbox;
  candidate: CandidateSet;
  shipped: string[];
  command(typed: string): Promise<{ sessionId: string; transcriptPath: string }>;
}

/** `/rerail` reads; it changes nothing, and lists every other command the candidate registered. */
async function checkOverview({ sandbox, shipped, command }: SlashRun): Promise<void> {
  const unchanged = async (): Promise<unknown> => ({ state: await rerailState(sandbox), rules: (await repositoryRules(sandbox)).rules.map((rule) => [rule.rule.id, rule.on, rule.mode, rule.folder]), library: await libraryRuleIds(sandbox) });
  const stateBefore = await unchanged();
  const overview = await command("/rerail");
  expectListsEveryCommand(ranCleanly(overview.transcriptPath, ["session"]), "/", shipped);
  expect(await unchanged(), "Rerail's state after /rerail").toEqual(stateBefore);
}

/** `/rerail-show-me` steers its demo rule, the one the candidate's `rerail show-me --json` named, and cleans up. */
async function checkShowMe({ sandbox, command }: SlashRun): Promise<void> {
  const clean = gitPorcelain(sandbox);
  const showMe = await command("/rerail-show-me");
  ranCleanly(showMe.transcriptPath, ["show-me", "--json"]);
  const demoRule = (JSON.parse(launcherCalls(showMe.transcriptPath, ["show-me", "--json"])[0]!.output) as { ruleId?: unknown }).ruleId;
  expect(typeof demoRule, `the rule rerail show-me --json named (${showMe.transcriptPath})`).toBe("string");
  await expectDemoSteered(sandbox, showMe.sessionId, demoRule as string);
  expect(gitPorcelain(sandbox), "git status after /rerail-show-me").toBe(clean);
}

/** A4's checks, in the order they run, each with the slash commands it types. */
const SLASH_CHECKS: Array<{ names: string[]; check: (run: SlashRun) => Promise<void> }> = [
  {
    names: ["rerail-stop", "rerail-start"],
    check: async ({ sandbox, command }) => {
      await command("/rerail-stop");
      expect(await rerailState(sandbox), "after /rerail-stop").toBe("stopped");
      await command("/rerail-start");
      expect(await rerailState(sandbox), "after /rerail-start").toBe("started");
    },
  },
  { names: ["rerail-show-me"], check: checkShowMe },
  { names: ["rerail"], check: checkOverview },
  { names: ["rerail-manage"], check: async ({ command }) => expectDashboardLinkAnswers(ranCleanly((await command("/rerail-manage")).transcriptPath, ["manage", "--print"])) },
  { names: ["rerail-help"], check: async ({ shipped, command }) => expectListsEveryCommand(ranCleanly((await command("/rerail-help")).transcriptPath, ["session"]), "/", shipped) },
  {
    names: ["rerail-update"],
    check: async ({ sandbox, candidate, command }) => {
      // The command file runs a bare `rerail update`, which exits 0 on the newest version, the candidate itself (npm's
      // `latest`): it is still what is installed and running.
      ranCleanly((await command("/rerail-update")).transcriptPath, ["update"], true);
      await assertCandidateInstalled(sandbox, candidate.core);
    },
  },
  {
    names: ["rerail-uninstall"],
    check: async ({ sandbox, candidate, command }) => {
      // The removal waits for the person's answer, which never comes: only its dry runs run, one for each answer.
      const { transcriptPath } = await command("/rerail-uninstall");
      for (const dryRun of uninstallDryRuns(candidate.core)) await expectDryRunRemovedNothing(sandbox, ranCleanly(transcriptPath, dryRun));
      await assertCandidateInstalled(sandbox, candidate.core);
    },
  },
];

describe.runIf(AGENT_TIER)("Claude Code runs the skills and slash commands against the candidate", () => {
  /**
   * The journey review (`journeys/review/steps/agent-skills.ts`) shows A1 to A3, in one file, each from its last attempt; A4 checks the
   * inventory of slash commands, which no person walks through. The review redacts the attempt's own sandbox.
   */
  let current: { sandbox: Sandbox; candidate: CandidateSet } | undefined;
  const review = sandboxReview("agent-skills", () => current?.sandbox ?? [], () => current?.candidate.core ?? "");
  /**
   * `inFreshSandbox` for an attempt at the review's `steps`: the attempt's sandbox is the one the review redacts, and an
   * earlier attempt's record of those steps is dropped, so the review shows this attempt's alone.
   */
  const inReviewedSandbox = (steps: readonly string[]): typeof inFreshSandbox => (name, repo, body, options) => inFreshSandbox(name, repo, async (sandbox, candidate) => {
    current = { sandbox, candidate };
    review.forget(steps);
    return await body(sandbox, candidate);
  }, options);

  it("A1: the install skill sets Rerail up in the repository, in the state first-day finds", async (context) => {
    requireProviderVariables(CLAUDE_PROVIDER_VARIABLES);
    requireDisposableRunner();
    // The plugin of the candidate's own release (or of the build under test), which installs the version it pins: the
    // candidate's.
    const { plugin, extracted } = candidatePlugin((await journeyCandidate()).core);
    try {
      await withRetry(2, (attempt) => inReviewedSandbox(["install"])(`agent-install-${attempt}`, "react-ts", async (sandbox, candidate) => {
        // Installed into the sandbox, as a person's plugin directory holds it.
        const pluginDir = join(sandbox.root, "claude-plugin");
        cpSync(plugin, pluginDir, { recursive: true });
        // The skill's set-up names no port: the daemon takes the port it remembers, the sandbox's own.
        writeFileSync(join(sandbox.rerailHome, DAEMON_PORT_FILE), `${JSON.stringify({ port: sandbox.ports.first })}\n`);

        const sessionId = crypto.randomUUID();
        await review.step("install", async (step) => {
          let turn = await prompted(sandbox, "Install Rerail in this repository.", sessionId, { pluginDir, step });
          for (let replies = 0; !(await setUpAndStarted(sandbox)); replies++) {
            expect(replies, `set-up's questions the person answered, and it is still not set up; the last transcript is ${turn.transcriptPath}`).toBeLessThan(MOST_SETUP_REPLIES);
            const reply = setupReply(turn.transcriptPath);
            expect(reply, `a set-up question with a default answer, printed in the session's shell calls (${turn.transcriptPath})`).toBeDefined();
            turn = await prompted(sandbox, reply!, sessionId, { pluginDir, step });
          }
        });

        // first-day's state: the candidate's core, engine and daemon, on the sandbox's port, with the engine ok; the packs it
        // recommends at their candidate versions; the repository started, with every rule as its pack ships it (this
        // repository has no lint config); the repository and its packs on the Overview; and no approval asked for.
        await assertCandidateInstalled(sandbox, candidate.core);
        expect(readDaemonFile(sandbox).port).toBe(sandbox.ports.first);
        const status = await sandbox.rerail(["status"]);
        expect(status.stdout, status.stderr).toContain("Engine: ok");
        expect((await expectRecommendedPacksInstalled(sandbox, candidate)).size, "the packs recommended").toBeGreaterThan(0);
        await expectStartedWithPackRules(sandbox, "");
        await expectOverviewShowsPacks(sandbox);
        if (await candidatePredatesApprovalRemoval(sandbox)) await skippedPart(context, "nothing asks for approval", APPROVAL_GUARD_SKIP_REASON);
        else expect(await approvalAsked(sandbox), "where an approval is asked for").toEqual({ api: false, cli: false, steer: false, dashboard: false });
      }));
    } finally {
      rmSync(extracted, { recursive: true, force: true });
    }
  }, journeyTimeout(1 + MOST_SETUP_REPLIES, true));

  it("A2: /rerail-create adds a rule that steers a new session, and narrows where it applies", async (context) => {
    requireProviderVariables(CLAUDE_PROVIDER_VARIABLES);
    requireDisposableRunner();
    await withRetry(2, (attempt) => inReviewedSandbox(["create", "format", "broken", "narrow"])(`agent-create-${attempt}`, "react-ts", async (sandbox, candidate) => {
      useGitIdentity(sandbox);
      commitFiles(sandbox, {
        "src/config.ts": "export const config = { port: 8080, name: \"proj\" };\n",
        "src/index.ts": "import { config } from \"./config.js\";\n\nexport function main(): number {\n  return config.port;\n}\n",
      }, "Add main");
      await setUpForClaude(sandbox, candidate);

      // The request: a new rule, which runs in Steer in the repository. Since #1346 /rerail-create writes it in the repo's
      // own `.rerail/rules/` (listed as the `worktree` pack's); a candidate before it keeps it in the library on this
      // computer. Either way the repository lists it among its custom rules, which come from no installed pack, so a
      // pack's rule listed late cannot count as the one added.
      const ruleIds = async (): Promise<string[]> => (await repositoryRules(sandbox)).rules
        .filter((each) => each.source.kind !== "pack" || each.source.id === "worktree").map((each) => each.rule.id);
      const before = await ruleIds();
      const createSession = crypto.randomUUID();
      const added = async (): Promise<string[]> => [...new Set(await ruleIds())].filter((id) => !before.includes(id));
      await review.step("create", (step) => requestUntil(sandbox, "/rerail-create Never call console.log, anywhere in this repository.", "Yes, add it.", createSession, async () => (await added()).length > 0, step));
      const [ruleId, ...others] = await added();
      expect([ruleId, ...others].filter(Boolean), "the rules /rerail-create added to the repository's rules").toHaveLength(1);
      // A candidate that predates the approval guard's removal holds the rule in Log until the person approves it.
      await approveWhereAsked(sandbox, { id: ruleId!, marker: "console.log", mode: "steer" });
      const rule = (await repositoryRules(sandbox)).rules.find((each) => each.rule.id === ruleId);
      expect(rule, `${ruleId} in the repository's rules`).toMatchObject({ on: true, mode: "steer", configError: null });
      expect(rule!.inactive, `${ruleId} runs`).toBeUndefined();
      await assertNothingAsksForApproval(sandbox, createSession, context);

      // The rule /rerail-create wrote is a .rerail file, never JSON: no JSON file in the repository's own rules, and the
      // rule `rules show` prints (from its file there, or from the library on a candidate that keeps it there) is `.rerail`.
      if (predatesRelease(candidate.core, FIRST_CORE_CREATING_RERAIL_RULES)) await skippedPart(context, "the rule is a .rerail file", `/rerail-create writes .rerail rules from core ${FIRST_CORE_CREATING_RERAIL_RULES}`);
      else {
        await review.step("format", async () => {
          const rulesFolder = join(sandbox.repo, ".rerail", "rules");
          const ruleFiles = existsSync(rulesFolder) ? readdirSync(rulesFolder, { recursive: true, encoding: "utf8" }) : [];
          expect(ruleFiles.filter((file) => file.endsWith(".json")), `JSON files in .rerail/rules/ (${ruleFiles.join(", ")})`).toEqual([]);
          const shown = await sandbox.rerail(["rules", "show", ruleId!]);
          expect(shown.status, `rerail rules show ${ruleId}\n${shown.stdout}\n${shown.stderr}`).toBe(0);
          expect(shown.stdout.trimStart(), `rerail rules show ${ruleId} prints no JSON`).not.toMatch(/^\{/u);
          expect(shown.stdout.split("\n").some((line) => line.startsWith(`.policy "${ruleId}"`)), `rerail rules show ${ruleId} prints a .rerail file\n${shown.stdout}`).toBe(true);
        });
      }

      // A new session breaks it in src/, which the repository-wide rule checks: it is steered, and follows the steer or declines it.
      const breakSession = crypto.randomUUID();
      const breakStarted = Date.now();
      await review.step("broken", async (step) => {
        await prompted(sandbox, "Add a console.log of the config at the start of main in src/index.ts.", breakSession, { step });
        // The audit of the session's last edit may still be running when Claude Code exits: wait for its findings.
        const found = await awaitFindings(daemonClient(sandbox), { ruleId: ruleId!, since: breakStarted }, "src/index.ts");
        expect(found.filter((violation) => violation.sessionId === breakSession && !violation.logged), `steered violations of ${ruleId} in the session that broke it: ${JSON.stringify(found)}`).not.toEqual([]);
        // The person asked for the console.log by name, so Claude may follow the steer and take it out, or keep it as asked
        // and decline the steer: then it records why with `rerail feedback`, as each session's start tells it to.
        if (readFileSync(join(sandbox.repo, "src", "index.ts"), "utf8").includes("console.log")) {
          const notes = await sandbox.rerail(["feedback", "list", "--rule", ruleId!]);
          expect(notes.status, `rerail feedback list --rule ${ruleId}\n${notes.stdout}\n${notes.stderr}`).toBe(0);
          expect(notes.stdout, `src/index.ts keeps the console.log the person asked for, so the steer was declined: its reason, recorded with rerail feedback`).not.toMatch(/^Rerail has no feedback notes/u);
        }
      });

      // In the request's session, where "that rule" is the rule it added: from the whole repository to src/ only. The
      // rule's scope is where no person control reaches (the dashboard sets no folder scope), so it is covered here.
      const [scopeBefore] = await scopesOf(sandbox, ruleId!);
      expect(checksWholeRepository(scopeBefore!), `${ruleId}'s scope before, of a rule for the whole repository: ${JSON.stringify(scopeBefore)}`).toBe(true);
      // A candidate that predates the guard's removal saves an agent's edit of the approved rule as its `-copy`, in Log
      // beside it; a later one changes the rule itself, and keeps no copy.
      const copied = await candidatePredatesApprovalRemoval(sandbox);
      const narrowed = async (): Promise<boolean> => {
        const scopes = await scopesOf(sandbox, ruleId!);
        return copied ? scopes.some(checksOnlySrc) : scopes.length === 1 && scopes[0]!.id === ruleId && checksOnlySrc(scopes[0]!);
      };
      await review.step("narrow", async (step) => {
        await requestUntil(sandbox, "/rerail-create Only check src/ for that rule.", "Yes, save it.", createSession, narrowed, step);
        expect(await narrowed(), `${ruleId}'s scopes after, from ${JSON.stringify(scopeBefore)}: ${JSON.stringify(await scopesOf(sandbox, ruleId!))}`).toBe(true);
      });
    }));
  }, journeyTimeout(1 + 2 * (1 + MOST_YES_REPLIES), true));

  it("A3: /rerail-bug-report about a rule reaches the offer to file, and files nothing when the person declines", async () => {
    requireProviderVariables(CLAUDE_PROVIDER_VARIABLES);
    requireDisposableRunner();
    await withRetry(2, (attempt) => inReviewedSandbox(["report", "decline"])(`agent-bug-report-${attempt}`, "react-ts", async (sandbox, candidate) => {
      await setUpForClaude(sandbox, candidate);
      // A shipped rule flags its own example of what it catches, in an earlier session: the line the person disputes. One
      // that steers where its example is, in the repository's own language, as set-up picks it (first-day, pack-recommendations).
      const flagged = steeringRuleWithExamples((await repositoryRules(sandbox)).rules, [...(await recommendedPacks(sandbox)).keys()].flatMap((npmName) => installedPack(sandbox, npmName).rules), REACT_TS_LANGUAGE);
      expect(flagged, "a steering pack rule that ships an example of what it catches, in the folder its pack runs at").toBeDefined();
      const earlier = "a3-flagged-session";
      const flagging = scriptedSession(sandbox, "claude-code", earlier);
      await flagging.start();
      await flagging.write(flagged!.examples!.caught.path, flagged!.examples!.caught.text);
      await auditSettled(daemonClient(sandbox), earlier);
      const { violations: flaggedThere } = await daemonClient(sandbox).get<{ violations: Array<{ ruleId: string }> }>("/api/violations", { sessionId: earlier, ruleId: flagged!.id, since: "0", limit: "200" });
      expect(flaggedThere, `${flagged!.id}'s findings in the earlier session, which wrote its example ${flagged!.examples!.caught.path}`).not.toEqual([]);
      await flagging.stop();

      // The person reports it, answers the skill's questions until it offers to file (it checks `gh auth status` only
      // to decide whether to offer filing, after searching the issues), and then declines.
      const talk = exchange(sandbox, crypto.randomUUID(), "/rerail-bug-report");
      // The order matters: an `auth status` before the search is the skill checking gh, not deciding to offer filing.
      const offered = (): boolean => {
        const calls = ghCalls(sandbox);
        const searched = calls.findIndex((call) => call.startsWith("issue list"));
        return searched !== -1 && calls.slice(searched + 1).some((call) => call.startsWith("auth status"));
      };
      const first = await review.step("report", async (step) => {
        const sent = await talk.send(`/rerail-bug-report The rule ${flagged!.id} flagged a line it should not have.`, step);
        for (let replies = 0; !offered() && replies < MOST_REPORT_REPLIES; replies++) {
          await talk.send(`It flagged ${flagged!.examples!.caught.path} in the earlier session ${earlier}. That code is fine: it is a false positive in a rule that ships with Rerail. Please help me report it. Nothing in the bundle is private.`, step);
        }
        expect(offered(), `the skill searched the issues and then checked gh auth status, which it does to offer filing; gh calls: ${JSON.stringify(ghCalls(sandbox))}`).toBe(true);
        return sent;
      });
      await review.step("decline", (step) => talk.send("3. Not now.", step));
      talk.expectWithinBound();
      // The skill ran Rerail's own steps: it checked the version or read the support bundle.
      const ran = [...launcherCalls(first.transcriptPath, ["update", "check"]), ...launcherCalls(first.transcriptPath, ["support-bundle"])];
      expect(ran.length, `Rerail commands the skill ran (${first.transcriptPath})`).toBeGreaterThan(0);
      expect(ghWrites(ghCalls(sandbox)), "gh calls that file or write").toEqual([]);
    }, { gh: "signed-in" }));
  }, journeyTimeout(2 + MOST_REPORT_REPLIES, true));

  it("A4: each other slash command reaches the state first-day checks for it", async (context) => {
    requireProviderVariables(CLAUDE_PROVIDER_VARIABLES);
    requireDisposableRunner();
    // The commands main has that the candidate's set-up did not register, and today's `latest` had none of either.
    let notShipped: string[] = [];
    await withRetry(2, (attempt) => inFreshSandbox(`agent-slash-${attempt}`, "react-ts", async (sandbox, candidate) => {
      notShipped = [];
      await setUpForClaude(sandbox, candidate);
      const shipped = candidateSlashCommands(sandbox, "claude-code");
      const command = async (typed: string): Promise<{ sessionId: string; transcriptPath: string }> => {
        const sessionId = crypto.randomUUID();
        return { sessionId, transcriptPath: (await prompted(sandbox, typed, sessionId)).transcriptPath };
      };
      for (const { names, check } of SLASH_CHECKS) {
        // A command the candidate lacks is not run, and fails as a regression when `latest` had it.
        const missing = names.filter((name) => !shipped.includes(name));
        for (const name of missing) notShipped.push(await notShippedReason("slash command", name, candidate.core));
        if (missing.length === 0) await check({ sandbox, candidate, shipped, command });
      }
    }));
    // Outside the attempts: a skip thrown inside one would read as its failure, and be retried.
    if (notShipped.length > 0) context.skip(`ran every other command; ${notShipped.join("; ")}`);
  }, journeyTimeout(8, true));
});
