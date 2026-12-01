/**
 * C7, a teammate's clone (`.plan-release-journeys.md`, Task 13). A teammate, in sandbox A, commits a rule in the
 * repository's `.rerail/rules/` and a file that already breaks it. A person, in sandbox B with a home of its own, clones
 * the repository and runs `npx @neralabs/rerail setup` in the clone, answering as a person, for Claude Code:
 *
 * - the committed rule runs in the clone in the mode its document sets, Steer, with no approval asked;
 * - neither set-up nor its first repository audit, a scan, steers anyone, though the committed file breaks the rule;
 *   a session that starts in the clone is not steered for that file;
 * - the session's own edit that breaks the committed rule steers it, and its finding is recorded for it.
 *
 * A candidate that predates the approval guard's removal holds the committed rule in Log until a person approves it in
 * the checkout (`rerail rules approve <id>`, `docs/writing-rules.md` at that release). There the person approves it, as a
 * person on that release does, and the approval-free assertions are skipped, decided by the candidate's version alone.
 */
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval } from "../support/approvals.js";
import { auditSettled } from "../support/audit.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { approveWhereAsked, draftOf, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type ScriptedSession } from "../support/scripted-agent.js";
import { gitAsPerson, useGitIdentity } from "../support/situations.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;

const RULE: CreatedRule = { id: "local:journey-teammate-call", marker: "teammateCall", mode: "steer" };
const BREAKS = `${RULE.marker}();\n`;
/** Where the teammate commits the rule, and the file from before it that already breaks it. */
const RULE_FILE = ".rerail/rules/teammate-call.json";
const COMMITTED = "src/teammate.ts";
const SESSION_ID = "teammate-clone";

interface Violation {
  path: string | null;
  sessionId: string | null;
  logged: boolean;
}

interface EffectiveRule {
  rule: { id: string };
  source: { kind: string; id: string };
  on: boolean;
  mode: string;
  approval?: { approved: boolean };
}

describe("a teammate's clone of a repository with a committed rule", () => {
  let teammate: Sandbox | undefined;
  let person: Sandbox | undefined;
  let session: ScriptedSession | undefined;
  let failed = false;

  const clone = (): Sandbox => {
    if (person === undefined) throw new Error("the clone was not set up");
    return person;
  };
  const api = () => daemonClient(clone());
  const violations = async (query: Record<string, string> = {}): Promise<Violation[]> =>
    (await api().get<{ violations: Violation[] }>("/api/violations", { ruleId: RULE.id, since: "0", limit: "200", ...query })).violations;
  /** The committed rule, as the daemon lists it for the clone's checkout. */
  const committedRule = async (): Promise<EffectiveRule | undefined> => {
    const { repositories } = await api().get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories, "the repositories the clone's daemon lists").toHaveLength(1);
    const { rules } = await api().get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repositories[0]!.repositoryKey, checkout: realpathSync(clone().repo) });
    return rules.find((each) => each.rule.id === RULE.id);
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandboxes.
    failed = true;
    const candidate = await journeyCandidate();

    // The teammate commits the rule document (the draft's `rule`, `docs/writing-rules.md`) and a file that breaks it.
    teammate = await createSandbox({ name: "teammate" });
    useGitIdentity(teammate);
    const { rule } = draftOf(RULE) as { rule: object };
    mkdirSync(join(teammate.repo, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(teammate.repo, RULE_FILE), `${JSON.stringify(rule, null, 2)}\n`);
    mkdirSync(join(teammate.repo, "src"), { recursive: true });
    writeFileSync(join(teammate.repo, COMMITTED), BREAKS);
    gitAsPerson(teammate, ["add", "--", RULE_FILE, COMMITTED]);
    gitAsPerson(teammate, ["commit", "-q", "-m", "A rule for the team, and a call from before it"]);

    // The person clones it into a sandbox of their own and sets Rerail up there.
    person = await createSandbox({ name: "teammate-clone", cloneOf: teammate.repo });
    person.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(person, { version: candidate.core, agents: ["claude-code"] });
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    await session?.stop().catch(() => undefined);
    if (person !== undefined) {
      await person.rerail(["daemon", "stop"]);
      if (failed) console.error(`teammate-clone failed; the clone's sandbox is kept at ${person.root}`);
      await person.close({ keepFiles: failed });
    }
    if (teammate !== undefined) await teammate.close({ keepFiles: failed });
  }, 120_000);

  it("runs the committed rule in the clone in Steer, as its document sets, with no approval asked", async () => {
    const listed = await committedRule();
    expect(listed, `${RULE.id} in the clone`).toBeDefined();
    expect({ source: listed!.source.kind === "pack" ? listed!.source.id : listed!.source.kind, on: listed!.on }, "where the rule comes from, and whether it is on").toEqual({ source: "worktree", on: true });
    if (await candidatePredatesApprovalRemoval(clone())) {
      console.warn(`teammate-clone: the rule runs in Steer with no approval: skipped: ${APPROVAL_GUARD_SKIP_REASON}`);
      return;
    }
    expect({ mode: listed!.mode, approval: listed!.approval?.approved ?? true }, "the rule's mode, and whether it waits for an approval").toEqual({ mode: RULE.mode, approval: true });
  }, STEP_TIMEOUT_MS);

  it("steers no one at set-up or its first repository audit, nor a session for the committed file", async () => {
    expect((await violations()).filter((each) => !each.logged), "findings of the rule that steered, after set-up").toEqual([]);
    // The step a person on a candidate with the approval guard takes before the rule steers.
    await approveWhereAsked(clone(), RULE);
    session = scriptedSession(clone(), "claude-code", SESSION_ID);
    await session.start();
    const plain = await session.write("src/plain.ts", "export const plain = 1;\n");
    expect(plain.steered, `a write that breaks no rule steers the session in a checkout whose committed file breaks one:\n${plain.output}`).toBe(false);
    await auditSettled(api(), SESSION_ID);
    expect((await violations({ sessionId: SESSION_ID })).map((each) => each.path), "the session's findings of the rule").toEqual([]);
  }, STEP_TIMEOUT_MS);

  it("steers the session for its own edit that breaks the committed rule, and records the finding for it", async () => {
    if (session === undefined) throw new Error("the session was not started");
    const broken = await session.write("src/own.ts", BREAKS);
    const next = broken.steered ? undefined : await session.shell("git status --short");
    expect(broken.steered || next?.steered === true, `${RULE.id} steers the session for its own edit:\n${broken.output}\n${next?.output ?? ""}`).toBe(true);
    await auditSettled(api(), SESSION_ID);
    const own = await violations({ sessionId: SESSION_ID });
    expect(own.map((each) => ({ file: each.path?.replace(/^.*[\\/]/u, "") ?? null, logged: each.logged })), "the session's findings of the rule").toEqual([{ file: "own.ts", logged: false }]);
    expect((await violations()).filter((each) => !each.logged && each.path?.endsWith("teammate.ts") === true), `findings of ${COMMITTED} that steered`).toEqual([]);
    await assertNothingAsksForApproval(clone(), SESSION_ID);
  }, STEP_TIMEOUT_MS);
});
