/**
 * F1, fresh install (`.design-release-journeys.md`, "5. Hand-written flows"). The candidate registry's `latest` is the
 * candidate set, as npm will be the day after promotion. A person runs `npx @neralabs/rerail setup` in a new repository
 * and accepts the defaults, in each kind of first repository: React and TypeScript, Python, a JavaScript project with
 * its own ESLint config, and a Go module that no rule pack covers. The candidate's core and engine install, the packs
 * set-up recommends install at their candidate versions, set-up's summary says how many it added, the engine is ok, a
 * session in each coding agent is checked by those packs' rules, and the dashboard's Overview shows the repository and
 * its packs. In the repository no pack covers, set-up adds none, says so, and a session is checked by no rule.
 *
 * The expectations come from the product: the recommended packs from `rerail packs recommend`, the rules from each
 * installed pack's own `pack.json`, the names from the daemon's API.
 */
import { basename } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval } from "../support/approvals.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { setUpRerail, type SetupScreens } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type RepositoryKind, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type Host } from "../support/scripted-agent.js";
import { expectOverviewShowsPacks, expectRecommendedPacksInstalled, expectStartedWithPackRules, installedPack as installedPackOf, recommendedPacks, repositoryRules as repositoryRulesOf, type EffectiveRule, type PackRule } from "../support/state-checks.js";

const HOSTS: Host[] = ["claude-code", "codex", "cursor"];
/** What set-up's summary says in place of the packs' count when it added none. */
const NO_PACKS_ADDED = "no rule packs on yet";

/** npx downloads core and its engine package, and set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;

/** Whether a file at `path`, relative to the repository, is in `folder` (`""` is the whole repository). */
const inFolder = (path: string, folder: string): boolean => folder === "" || path.startsWith(`${folder}/`);

/**
 * Each kind of first repository: whether a pack covers it, and the file extensions of its own language, whose rules a
 * session is checked with first. The Go module has none: no pack covers it. The ESLint project's config turns on
 * `no-var` (`eslint.config.js` in `support/sandbox.ts`), so set-up must say it read it: that the pack rule porting it
 * starts on.
 */
const FIRST_REPOSITORIES: Array<{ kind: RepositoryKind; covered: boolean; language: RegExp; lintTurnsOn?: string }> = [
  { kind: "react-ts", covered: true, language: /\.[jt]sx?$/u },
  { kind: "python", covered: true, language: /\.py$/u },
  { kind: "eslint", covered: true, language: /\.[jt]sx?$/u, lintTurnsOn: "eslint-no-var" },
  { kind: "no-pack", covered: false, language: /\.go$/u },
];

describe.each(FIRST_REPOSITORIES)("fresh install of the candidate in a $kind repository", ({ kind, covered, language, lintTurnsOn }) => {
  let sandbox: Sandbox | undefined;
  let candidate: CandidateSet;
  let screens: SetupScreens = { questions: {}, summary: "", firstRunStderr: [], firstRunEndedAt: 0 };
  let failed = false;

  /** The sandbox, once set-up has finished in it. */
  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  /** The installed copy of a pack's `pack.json`. */
  const installedPack = (npmName: string): { version: string; rules: PackRule[] } => installedPackOf(installed(), npmName);
  /** The packs recommended for the repository, by npm name, with the version it would install. */
  const recommended = (): Promise<Map<string, string>> => recommendedPacks(installed());
  /** The repository set-up started, as the daemon lists it, and its rules there. */
  const repositoryRules = (): Promise<{ repositoryKey: string; name: string; rules: EffectiveRule[] }> => repositoryRulesOf(installed());

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: `fresh-install-${kind}`, repo: kind });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    screens = await setUpRerail(sandbox, { version: candidate.core, agents: HOSTS });
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    // A failed journey keeps its sandbox: set-up's steps, the daemon's log and database, the dashboard's trace.
    if (failed) console.error(`fresh-install (${kind}) failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("runs the candidate's daemon on the port set-up was given, and status says the engine is ok", async () => {
    expect(readDaemonFile(installed()).port).toBe(installed().ports.first);
    const status = await installed().rerail(["status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain("Engine: ok");
  });

  it("installs every pack recommended for the repository at its candidate version, and set-up's summary says how many it added", async () => {
    const packs = await expectRecommendedPacksInstalled(installed(), candidate);
    if (covered) expect(packs.size, "the packs recommended").toBeGreaterThan(0);
    else expect([...packs.keys()], "the packs recommended for a repository no pack covers").toEqual([]);
    // The summary's first line: `Rerail is on in <repository> · <n> rule packs, <m> rules`, or, with none, that none is on.
    const added = packs.size === 0 ? NO_PACKS_ADDED : `${packs.size} rule pack${packs.size === 1 ? "" : "s"}, `;
    expect(screens.summary, "set-up's summary").toContain(`Rerail is on in ${basename(installed().repo)} · ${added}`);
  });

  it("starts the repository in its checkout and runs there every rule the recommended packs start on, as its lint config sets them", async () => {
    await expectStartedWithPackRules(installed(), screens.questions["confirm-packs"] ?? "", lintTurnsOn);
  });

  it.runIf(covered)("checks a session in each coding agent with a rule of the recommended packs, in the repository's own language", async () => {
    const api = daemonClient(installed());
    const { rules } = await repositoryRules();
    // A rule that steers here and ships, in the installed pack, an example of what it catches and its fix, both in the
    // folder its pack was added at. One whose examples are in the repository's own language, so a grammar of its that
    // does not load fails here; another language only when no such rule ships.
    const steering = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.on && rule.mode === "steer" && rule.inactive === undefined).map((rule) => [rule.rule.id, rule.folder]));
    const checked = (rule: PackRule): boolean => {
      const folder = steering.get(rule.id);
      return folder !== undefined && rule.examples !== undefined && inFolder(rule.examples.caught.path, folder) && inFolder(rule.examples.passes.path, folder);
    };
    const languageRank = (rule: PackRule): number => ([rule.examples!.caught.path, rule.examples!.passes.path].every((path) => language.test(path)) ? 0 : 1);
    const [rule] = [...(await recommended()).keys()]
      .flatMap((npmName) => installedPack(npmName).rules)
      .filter(checked)
      .sort((a, b) => languageRank(a) - languageRank(b) || a.id.localeCompare(b.id));
    expect(rule, "a steering rule with examples in the recommended packs").toBeDefined();
    const ruleLanguage = languageRank(rule!) === 0 ? `a rule in the ${kind} repository's own language` : `no rule in the ${kind} repository's own language ships examples, so another language's rule`;
    if (languageRank(rule!) === 1) console.warn(`fresh-install: ${ruleLanguage}: ${rule!.id}`);
    const { caught, passes } = rule!.examples!;

    for (const host of HOSTS) {
      const sessionId = `fresh-install-${host}`;
      const session = scriptedSession(installed(), host, sessionId);
      await session.start();
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
      expect(sessions.map((recorded) => recorded.sessionId), host).toContain(sessionId);

      // The steer comes in the edit's turn, or at the next call when the audit outlasts the hook's wait.
      const caughtTurn = await session.write(caught.path, caught.text);
      const next = steerFor(caught.path, caughtTurn) === undefined ? await session.shell("git status --short") : undefined;
      const steer = steerFor(caught.path, caughtTurn, next);
      expect(steer, `${host} on ${ruleLanguage}, ${rule!.id}'s caught example ${caught.path}:\n${caughtTurn.output}\n${next?.output ?? ""}`).toBeDefined();
      expect(steer!.text, host).toContain(rule!.id);
      const fixed = await session.write(passes.path, passes.text);
      expect(fixed.steers, `${host} on ${ruleLanguage}, ${rule!.id}'s fix ${passes.path}:\n${fixed.output}`).toEqual([]);
      await session.stop();
    }

    const summary = await installed().rerail(["session", "claude-code", "fresh-install-claude-code"]);
    expect(summary.status, summary.stderr).toBe(0);
    expect(summary.stdout).toContain("Rerail is on in this repo");
  });

  it.runIf(!covered)("checks a session in each coding agent in the repository no pack covers, with no rule to steer it", async () => {
    const api = daemonClient(installed());
    const { rules } = await repositoryRules();
    expect(rules.filter((rule) => rule.on).map((rule) => rule.rule.id), "the rules on in the repository").toEqual([]);
    for (const host of HOSTS) {
      const sessionId = `fresh-install-${host}`;
      const session = scriptedSession(installed(), host, sessionId);
      await session.start();
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
      expect(sessions.map((recorded) => recorded.sessionId), host).toContain(sessionId);
      const written = await session.write(`cmd/${host}/main.go`, "package main\n\nfunc main() { println(1) }\n");
      expect(written.steers, `${host}'s write in a repository with no rule on:\n${written.output}`).toEqual([]);
      await session.stop();
    }
    const summary = await installed().rerail(["session", "claude-code", "fresh-install-claude-code"]);
    expect(summary.status, summary.stderr).toBe(0);
    expect(summary.stdout).toContain("Rerail is on in this repo");
  });

  it("shows the repository and each of its packs on the dashboard's Overview", async () => {
    await expectOverviewShowsPacks(installed());
  });

  it("asks for no approval in the API, the CLI, the steer or the dashboard", async (context) => {
    if (await candidatePredatesApprovalRemoval(installed())) context.skip(APPROVAL_GUARD_SKIP_REASON);
    await assertNothingAsksForApproval(installed(), "fresh-install-claude-code", context);
  });
});
