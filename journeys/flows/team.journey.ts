/**
 * Flow 4, the team. A teammate, in sandbox A, commits the packs the team runs in `.rerail/packs.json`, a rule in the
 * repository's `.rerail/rules/` and a file that already breaks it, sets the candidate up for Claude Code using that
 * configuration, and turns a pack rule off for the repository. A person,
 * in sandbox B with a home of its own, clones the repository and runs `npx @neralabs/rerail setup` in the clone, answering
 * as a person, who uses the repository's configuration too:
 *
 * - the committed rule runs in the clone in the mode its document sets, Steer, with no approval asked;
 * - a session in the clone is steered for its own edit that breaks the committed rule, and the finding is recorded for
 *   it, and in the same run it is never steered, nor has a finding, for the committed file that already breaks it;
 * - what Git does not carry, the repository's rule settings, moves with `rerail rules export` on A and `rerail rules
 *   import` on B: the pack rule the teammate turned off is off in the clone too, and every rule's mode and on or off
 *   match; and a rule the teammate keeps in their checkout's `.rerail/rules/` without committing it goes with the export,
 *   is written into the clone's `.rerail/rules/` by the import, and steers a session there (from
 *   `FIRST_CORE_MOVING_REPOSITORY_RULES`, #1569);
 * - a second clone of the repository that a coding agent's session reaches before the person does runs none of the
 *   repository's rules until the person accepts it (`POST /api/checkouts/accept`), and runs them from then on.
 *
 * Both clones' remote is the address of the team's host, never contacted, so Rerail knows the repository by it on both
 * machines, as it does a repository cloned from a host.
 *
 * Set-up runs no session, and its first repository audit is experimental and off by default
 * (`RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT`), so nothing of set-up's could steer anyone: no case claims it.
 *
 * A candidate that predates the approval guard's removal holds the committed rule in Log until a person approves it in
 * the checkout (`rerail rules approve <id>`, `docs/writing-rules.md` at that release). There the person approves it, as a
 * person on that release does, and the approval-free assertions are skipped, decided by the candidate's version alone.
 */
import { mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval } from "../support/approvals.js";
import { auditSettled, awaitFindings, type RecordedFinding } from "../support/audit.js";
import { FIRST_CORE_ACCEPTING_RECORDED_CHECKOUTS, FIRST_CORE_MOVING_REPOSITORY_RULES, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { approveWhereAsked, draftOf, writeRuleFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { reviewedSetUp } from "../review/setup-steps.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type ScriptedSession } from "../support/scripted-agent.js";
import { gitAsPerson, useGitIdentity } from "../support/situations.js";
import { PACK_PREFIX, type EffectiveRule } from "../support/state-checks.js";

/** npx downloads core and its engine package, on each of the two machines. */
const SETUP_TIMEOUT_MS = 2_400_000;
const STEP_TIMEOUT_MS = 300_000;

const RULE: CreatedRule = { id: "local:journey-teammate-call", marker: "teammateCall", mode: "steer" };
/** A rule the teammate keeps uncommitted in their checkout's `.rerail/rules/`, which `rules export` carries to the clone. */
const UNCOMMITTED: CreatedRule = { id: "local:journey-teammate-uncommitted", marker: "teammateUncommitted", mode: "steer" };
const BREAKS = `${RULE.marker}();\n`;
/** Where the teammate commits the rule, and the file from before it that already breaks it. */
const RULE_FILE = ".rerail/rules/teammate-call.json";
/** The packs the team runs, as `docs/repository-packs.md` has a repository declare them. */
const PACKS_FILE = ".rerail/packs.json";
/** The published pack the team's `.rerail/packs.json` lists, at its candidate version. */
const TEAM_PACK = "typescript";
const COMMITTED = "src/teammate.ts";
const SESSION_ID = "team-clone";
/** The repository's address on the team's host, which each clone has as its remote. No step contacts it. */
const TEAM_REMOTE = "https://git.example.test/team/app.git";
/** Set-up's run in the clone and the questions it asks there, as the journey review's steps. */
const SETUP_STEPS = { install: "install", answers: { sessions: "sessions", "repo-config": "use-config" } };

describe("the team: a teammate's clone of a repository with a committed rule", () => {
  let teammate: Sandbox | undefined;
  let person: Sandbox | undefined;
  let session: ScriptedSession | undefined;
  let core = "";
  let failed = false;

  const clone = (): Sandbox => {
    if (person === undefined) throw new Error("the clone was not set up");
    return person;
  };
  const api = () => daemonClient(clone());
  /** The review redacts both machines: the teammate's and the person's. */
  const review = sandboxReview("team", () => [teammate, person].filter((each): each is Sandbox => each !== undefined), () => core);
  const violations = async (query: Record<string, string> = {}): Promise<RecordedFinding[]> =>
    (await api().get<{ violations: RecordedFinding[] }>("/api/violations", { ruleId: RULE.id, since: "0", limit: "200", ...query })).violations;
  /** The committed rule, as the daemon lists it for the clone's checkout. */
  const committedRule = async (): Promise<EffectiveRule | undefined> => (await rulesOf(clone())).find((each) => each.rule.id === RULE.id);
  /** The rules a sandbox's daemon lists for its one repository, in its checkout. */
  const rulesOf = async (sandbox: Sandbox): Promise<EffectiveRule[]> => {
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories, "the repositories the daemon lists").toHaveLength(1);
    return (await daemonClient(sandbox).get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repositories[0]!.repositoryKey, checkout: realpathSync(sandbox.repo) })).rules;
  };
  /** What a person sees of each rule in the repository: whether it is on, and its mode, by rule id. */
  const settingsOf = async (sandbox: Sandbox): Promise<Record<string, { on: boolean; mode: string }>> =>
    Object.fromEntries((await rulesOf(sandbox)).map((each) => [each.rule.id, { on: each.on, mode: each.mode }]));

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandboxes.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;

    // The teammate, in their clone, whose remote is the team's host, commits the packs the team runs, the rule document
    // (the draft's `rule`, `docs/writing-rules.md`) and a file that breaks it, then sets Rerail up using that
    // configuration, as the person does in their clone: both machines run the same packs at the same versions.
    teammate = await createSandbox({ name: "team-teammate" });
    useGitIdentity(teammate);
    gitAsPerson(teammate, ["remote", "add", "origin", TEAM_REMOTE]);
    const teamPackVersion = candidate.packs[`${PACK_PREFIX}${TEAM_PACK}`];
    if (teamPackVersion === undefined) throw new Error(`the candidate set has no version of the ${TEAM_PACK} pack`);
    const { rule } = draftOf(RULE) as { rule: object };
    mkdirSync(join(teammate.repo, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(teammate.repo, PACKS_FILE), `${JSON.stringify({ schema: "rerail.packs/1", packs: [{ id: TEAM_PACK, version: teamPackVersion }] }, null, 2)}\n`);
    writeFileSync(join(teammate.repo, RULE_FILE), `${JSON.stringify(rule, null, 2)}\n`);
    mkdirSync(join(teammate.repo, "src"), { recursive: true });
    writeFileSync(join(teammate.repo, COMMITTED), BREAKS);
    gitAsPerson(teammate, ["add", "--", PACKS_FILE, RULE_FILE, COMMITTED]);
    gitAsPerson(teammate, ["commit", "-q", "-m", "The team's packs, a rule for the team, and a call from before it"]);
    teammate.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(teammate, { version: candidate.core, agents: ["claude-code"] });

    // The person clones it into a sandbox of their own and sets Rerail up there.
    person = await createSandbox({ name: "team-clone", cloneOf: teammate.repo });
    gitAsPerson(person, ["remote", "set-url", "origin", TEAM_REMOTE]);
    person.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    const settingUp = person;
    await reviewedSetUp(review, SETUP_STEPS, (progress) => setUpRerail(settingUp, { version: candidate.core, agents: ["claude-code"], progress }));
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    await session?.stop().catch(() => undefined);
    for (const [machine, which] of [[person, "the clone's"], [teammate, "the teammate's"]] as const) {
      if (machine === undefined) continue;
      await machine.rerail(["daemon", "stop"]);
      if (failed) console.error(`team failed; ${which} sandbox is kept at ${machine.root}`);
      await machine.close({ keepFiles: failed });
    }
  }, 240_000);

  it("runs the committed rule in the clone, from the worktree, on", async () => {
    const listed = await committedRule();
    expect(listed, `${RULE.id} in the clone`).toBeDefined();
    expect({ source: listed!.source.kind === "pack" ? listed!.source.id : listed!.source.kind, on: listed!.on }, "where the rule comes from, and whether it is on").toEqual({ source: "worktree", on: true });
  }, STEP_TIMEOUT_MS);

  it("runs the committed rule in Steer, as its document sets, with no approval asked", async (context) => {
    if (await candidatePredatesApprovalRemoval(clone())) context.skip(APPROVAL_GUARD_SKIP_REASON);
    const listed = await committedRule();
    expect({ mode: listed?.mode, approval: listed?.approval?.approved ?? true }, "the rule's mode, and whether it waits for an approval").toEqual({ mode: RULE.mode, approval: true });
  }, STEP_TIMEOUT_MS);

  it("steers a session in the clone for its own edit that breaks the committed rule, never for the committed file", async (context) => {
    // The step a person on a candidate with the approval guard takes before the rule steers.
    await approveWhereAsked(clone(), RULE);
    const agent = scriptedSession(clone(), "claude-code", SESSION_ID);
    session = agent;
    await review.step("session-start", (step) => step.sessionEvent(agent, () => agent.start()));
    const plain = await review.step("plain-edit", async (step) => {
      const written = await step.agentCall(agent, () => agent.write("src/plain.ts", "export const plain = 1;\n"));
      expect(written.steers, `a write that breaks no rule steers the session in a checkout whose committed file breaks one:\n${written.output}`).toEqual([]);
      return written;
    });

    // The positive half, in the same session: the rule runs and steers here, so the committed file's absence below is
    // read from a session the rule checks, after its own finding is recorded.
    const { broken, next } = await review.step("steered", async (step) => {
      const turn = await step.agentCall(agent, () => agent.write("src/own.ts", BREAKS));
      const following = steerFor("src/own.ts", turn) === undefined ? await agent.shell("git status --short") : undefined;
      const steer = steerFor("src/own.ts", turn, following);
      if (following !== undefined && steer !== undefined) step.steer("late");
      expect(steer, `${RULE.id} steers the session for its own edit:\n${turn.output}\n${following?.output ?? ""}`).toBeDefined();
      return { broken: turn, next: following };
    });
    await auditSettled(api(), SESSION_ID);
    const own = await violations({ sessionId: SESSION_ID });
    expect(own.map((each) => ({ file: each.path?.replace(/^.*[\\/]/u, "") ?? null, logged: each.logged })), "the session's findings of the rule").toEqual([{ file: "own.ts", logged: false }]);
    expect(`${plain.output}\n${broken.output}\n${next?.output ?? ""}`, `the session's steers name ${COMMITTED}`).not.toContain("teammate.ts");
    expect((await violations()).filter((each) => !each.logged && each.path?.endsWith("teammate.ts") === true), `findings of ${COMMITTED} that steered anyone`).toEqual([]);
    await assertNothingAsksForApproval(clone(), SESSION_ID, context);
  }, STEP_TIMEOUT_MS);

  it("brings the repository's rule settings from the teammate's machine with `rules export` and `rules import`", async () => {
    const machineA = teammate!;
    // A rule of the pack `.rerail/packs.json` lists, on in both clones: the teammate turns it off in the dashboard
    // (`PUT /api/repository/settings`).
    const packRule = (await rulesOf(machineA)).find((each) => each.source.kind === "pack" && each.source.id === TEAM_PACK && each.on);
    expect(packRule, `a rule of the ${TEAM_PACK} pack that is on after the teammate's set-up`).toBeDefined();
    const turnedOff = packRule!.rule.id;
    const { repositories } = await daemonClient(machineA).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    await daemonClient(machineA).put("/api/repository/settings", { repository: repositories[0]!.repositoryKey, owner: "repository", targets: [{ kind: "rule", id: turnedOff }], on: false });
    expect((await settingsOf(machineA))[turnedOff], "the pack rule on the teammate's machine").toMatchObject({ on: false });
    expect((await settingsOf(clone()))[turnedOff], "the pack rule in the clone before the import").toMatchObject({ on: true });
    // A rule the teammate keeps in their checkout's `.rerail/rules/` and has not committed: Git does not carry it, the
    // export does (from FIRST_CORE_MOVING_REPOSITORY_RULES, #1569).
    const movesOwnRules = !predatesRelease(core, FIRST_CORE_MOVING_REPOSITORY_RULES);
    const ownFile = movesOwnRules ? writeRuleFile(machineA.repo, UNCOMMITTED) : undefined;
    if (ownFile !== undefined) {
      await vi.waitFor(async () => expect((await settingsOf(machineA))[UNCOMMITTED.id], `${UNCOMMITTED.id} on the teammate's machine`).toEqual({ on: true, mode: "steer" }), { timeout: 30_000, interval: 500 });
    }

    const exported = join(machineA.root, "team-settings.json");
    const dumped = await machineA.rerail(["rules", "export", "--output", exported]);
    expect(dumped.status, `${dumped.stdout}\n${dumped.stderr}`).toBe(0);
    expect(dumped.stdout).toMatch(/^Exported \d+ rules created by you and [1-9]\d* repositories/u);
    if (ownFile !== undefined) {
      const dump = JSON.parse(readFileSync(exported, "utf8")) as { repositories: Array<{ rules?: Array<{ ruleId: string; fileName: string }> }> };
      expect(dump.repositories.flatMap((each) => each.rules ?? []).map((each) => [each.ruleId, each.fileName]), "the repository's own rules the export carries")
        .toContainEqual([UNCOMMITTED.id, basename(ownFile)]);
    }

    await review.step("import", async (step) => {
      const imported = await step.typed(() => clone().rerail(["rules", "import", exported]));
      step.text(imported.stdout);
      expect(imported.status, `${imported.stdout}\n${imported.stderr}`).toBe(0);
      expect(imported.stdout).toMatch(/^Imported \d+ rules created by you and [1-9]\d* repositories/u);
    });
    if (ownFile !== undefined) expect(readFileSync(join(clone().repo, ownFile), "utf8"), `${ownFile} in the clone after the import`).toContain(UNCOMMITTED.id);
    expect(await settingsOf(clone()), "every rule's mode and on or off in the clone, against the teammate's").toEqual(await settingsOf(machineA));
    if (ownFile === undefined) return;

    // The imported rule steers a session in the clone.
    const sessionId = "team-imported-rule";
    const since = Date.now() - 1_000;
    const agent = scriptedSession(clone(), "claude-code", sessionId);
    await agent.start();
    try {
      const broken = await agent.write("src/imported.ts", `${UNCOMMITTED.marker}();\n`);
      const next = steerFor("src/imported.ts", broken) === undefined ? await agent.shell("git status --short") : undefined;
      expect(steerFor("src/imported.ts", broken, next), `${UNCOMMITTED.id} steers a session in the clone:\n${broken.output}\n${next?.output ?? ""}`).toBeDefined();
      await auditSettled(api(), sessionId);
    } finally {
      await agent.stop();
    }
    expect((await awaitFindings(api(), { ruleId: UNCOMMITTED.id, since }, "imported.ts")).map((each) => ({ sessionId: each.sessionId, logged: each.logged })), "who the imported rule's finding is recorded for").toEqual([{ sessionId, logged: false }]);
  }, STEP_TIMEOUT_MS);

  it("runs none of the repository's rules in a second clone a session reaches first, until the person accepts it", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ACCEPTING_RECORDED_CHECKOUTS)) context.skip(`the candidate (${core}) predates a checkout that waits for a person to accept it (first in ${FIRST_CORE_ACCEPTING_RECORDED_CHECKOUTS})`);
    const { repositories } = await api().get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories, "the repositories the daemon lists before the second clone").toHaveLength(1);
    const repositoryKey = repositories[0]!.repositoryKey;

    // A second clone of the team's repository beside the first, with the same remote. No one runs `rerail start` in it.
    const second = join(clone().root, "second");
    gitAsPerson(clone(), ["clone", "-q", clone().repo, second], clone().root);
    gitAsPerson(clone(), ["remote", "set-url", "origin", TEAM_REMOTE], second);
    const checkout = realpathSync(second);
    const read = (sessionId: string): Promise<{ repositoryState: string; accepted?: false }> =>
      api().get("/api/presentation", { repository: checkout, host: "claude-code", sessionId });
    const since = Date.now() - 1_000;

    // A coding agent's session reaches it first: Rerail files the checkout under the repository its remote names, not
    // accepted, so the session runs none of the repository's rules.
    const before = scriptedSession(clone(), "claude-code", "team-second-before", { cwd: second });
    await before.start();
    try {
      const broken = await before.write("src/unaccepted.ts", BREAKS);
      const next = await before.shell("git status --short");
      expect([...broken.steers, ...next.steers], `steers in a checkout no person accepted:\n${broken.output}\n${next.output}`).toEqual([]);
      expect(await read("team-second-before"), "what a hook reads of the checkout before it is accepted").toMatchObject({ repositoryState: "not-set-up", accepted: false });
    } finally {
      await before.stop();
    }
    // An audit a candidate wrongly ran there records its findings when it ends, so the read waits for it.
    await auditSettled(api(), "team-second-before");
    expect((await violations({ since: String(since) })).filter((each) => each.path?.endsWith("unaccepted.ts") === true), "findings of the write in the checkout no person accepted").toEqual([]);

    // The person accepts it, as `rerail start` there does: the checkout is the repository's, and its rules run there.
    expect(await api().post("/api/checkouts/accept", { checkout })).toEqual({ checkoutPath: checkout, repositoryKey });
    const after = scriptedSession(clone(), "claude-code", "team-second-after", { cwd: second });
    await after.start();
    try {
      const accepted = await read("team-second-after");
      expect({ repositoryState: accepted.repositoryState, accepted: accepted.accepted }, "what a hook reads of the checkout once it is accepted").toEqual({ repositoryState: "started", accepted: undefined });
      const broken = await after.write("src/accepted.ts", BREAKS);
      const next = steerFor("src/accepted.ts", broken) === undefined ? await after.shell("git status --short") : undefined;
      expect(steerFor("src/accepted.ts", broken, next), `${RULE.id} steers a session in the accepted checkout:\n${broken.output}\n${next?.output ?? ""}`).toBeDefined();
      expect((await awaitFindings(api(), { ruleId: RULE.id, since }, "accepted.ts")).map((each) => ({ sessionId: each.sessionId, logged: each.logged })), "who the finding in the accepted checkout is recorded for").toEqual([{ sessionId: "team-second-after", logged: false }]);
    } finally {
      await after.stop();
    }
  }, STEP_TIMEOUT_MS);
});
