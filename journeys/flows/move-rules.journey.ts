/**
 * F9, moving rules to another machine (`.design-release-journeys.md`, "5. Hand-written flows"). On machine A a person
 * has a rule kept on this computer that logs and one that steers, and turns one rule of a pack off. `rerail rules export`
 * writes them and the repository's rule settings to a file. On machine B, a fresh sandbox with the candidate set up and
 * a clone of the same repository (the same remote, so the same repository), `rerail rules import <file>` brings them:
 * the same rules are there with the same modes and the same on or off, and a session that breaks the created rules is
 * steered by the one that steers and only logged by the one that logs.
 *
 * From FIRST_CORE_NEW_RULES_IN_REPO `rules add` refuses a new rule, so machine A's rules kept on this computer come from
 * a rules dump it imports, as a person brings them from an older install, and are added to the repository. From
 * FIRST_CORE_MOVING_REPOSITORY_RULES the person also has a rule in machine A's `.rerail/rules/`, not committed: the
 * export carries it, the import writes it in machine B's checkout, and it steers a session there (#1569).
 *
 * Only the session's own (ongoing) findings count: a scan runs in Log and never steers.
 */
import { existsSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { auditSettled } from "../support/audit.js";
import { FIRST_CORE_MOVING_REPOSITORY_RULES, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import {
  addCreatedRule,
  approveWhereAsked,
  breakingFile,
  candidateKeepsNewRulesInRepo,
  draftOf,
  ruleFileName,
  writeRuleFile,
  type CreatedRule,
} from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor } from "../support/scripted-agent.js";
import type { EffectiveRule } from "../support/state-checks.js";

/** npx downloads core and its engine package; set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;
/** How long the daemon may take to list a rule file written in a checkout's `.rerail/rules/`. */
const LISTED_WITHIN_MS = 30_000;

const LOGS: CreatedRule = { id: "local:journey-moved-logs", marker: "movedLogging", mode: "log" };
const STEERS: CreatedRule = { id: "local:journey-moved-steers", marker: "movedSteering", mode: "steer" };
/** The rule the person keeps in machine A's `.rerail/rules/`, not committed (#1569). */
const IN_REPO: CreatedRule = { id: "local:journey-moved-in-repo", marker: "movedInRepo", mode: "steer" };
/** The repository's remote on both machines: a repository is the same one by its remote. */
const REMOTE = "https://github.com/example-org/journey-moved-rules.git";

/** What a person sees of each rule in the repository: whether it is on, and its mode, by rule id. */
type Settings = Record<string, { on: boolean; mode: string }>;

/** A machine: a sandbox with the candidate set up in a clone of the repository. */
interface Machine {
  sandbox: Sandbox;
  repositoryKey: string;
}

describe("rules moved to another machine", () => {
  let a: Machine | undefined;
  let b: Machine | undefined;
  let turnedOff = "";
  let exported = "";
  let core = "";
  let failed = false;

  const machine = (which: Machine | undefined): Machine => {
    if (which === undefined) throw new Error("the sandbox was not set up");
    return which;
  };
  /** Both machines' sandboxes are redacted, machine B's from the step after it is made. */
  const review = sandboxReview("move-rules", () => [a, b].flatMap((each) => (each === undefined ? [] : [each.sandbox])), () => core);

  /**
   * A sandbox whose repository has the shared remote, with the candidate set up. One whose set-up throws is closed
   * here and kept, its daemon stopped: it is never assigned, so `afterAll` cannot reach it.
   */
  async function setUpMachine(name: string): Promise<Machine> {
    const candidate = await journeyCandidate();
    core = candidate.core;
    const sandbox = await createSandbox({ name });
    try {
      sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
      const remote = spawnSync("git", ["remote", "add", "origin", REMOTE], { cwd: sandbox.repo, encoding: "utf8" });
      if (remote.status !== 0) throw new Error(`git remote add failed: ${remote.stderr}`);
      await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
      const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
      expect(repositories).toHaveLength(1);
      return { sandbox, repositoryKey: repositories[0]!.repositoryKey };
    } catch (error) {
      console.error(`move-rules failed; a sandbox is kept at ${sandbox.root}`);
      await sandbox.rerail(["daemon", "stop"]).catch(() => undefined);
      // A close that fails too is logged, so the set-up error it was cleaning up after is the one thrown.
      await sandbox.close({ keepFiles: true }).catch((closeError: unknown) => {
        console.error(`move-rules: closing its sandbox failed too: ${closeError instanceof Error ? closeError.message : String(closeError)}`);
      });
      throw error;
    }
  }

  const rulesOf = async ({ sandbox, repositoryKey }: Machine): Promise<EffectiveRule[]> =>
    (await daemonClient(sandbox).get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repositoryKey, checkout: realpathSync(sandbox.repo) })).rules;
  const settingsOf = async (which: Machine): Promise<Settings> =>
    Object.fromEntries((await rulesOf(which)).map((each) => [each.rule.id, { on: each.on, mode: each.mode }]));
  /** Whether the candidate carries a repository's `.rerail/rules/` in `rules export` and `rules import` (#1569). */
  const movesRulesInRepo = (): boolean => !predatesRelease(core, FIRST_CORE_MOVING_REPOSITORY_RULES);
  /** Waits until machine `which`'s checkout lists `rule` from its `.rerail/rules/`, on and in its mode. */
  const expectListedInRepo = async (which: Machine, rule: CreatedRule): Promise<void> => {
    await vi.waitFor(async () => {
      const listed = (await rulesOf(which)).find((each) => each.rule.id === rule.id);
      expect(listed === undefined ? undefined : { source: listed.source.id, on: listed.on, mode: listed.mode }, `${rule.id} in ${which.sandbox.repo}`).toEqual({ source: "worktree", on: true, mode: rule.mode });
    }, { timeout: LISTED_WITHIN_MS, interval: 250 });
  };

  /**
   * Keeps `rules` in machine `which`'s library on this computer and adds each to its repository, on a candidate whose
   * `rules add` refuses a new rule: a rules dump of the library alone, imported as from an older install, then each rule
   * added to the repository (`PUT /api/library-rules/{id}` with `attach`).
   */
  async function keepOnThisComputer({ sandbox, repositoryKey }: Machine, rules: readonly CreatedRule[]): Promise<void> {
    const now = Date.now();
    const documents = rules.map((each) => draftOf(each).rule);
    const dump = join(sandbox.root, "kept-rules.json");
    const library = documents.map((rule) => ({ kind: "code", rule, revision: 1, copiedFromRuleId: null, createdAt: now, updatedAt: now }));
    writeFileSync(dump, JSON.stringify({ version: 1, exportedAt: new Date(now).toISOString(), library, repositories: [] }, null, 2));
    try {
      const imported = await sandbox.rerail(["rules", "import", dump]);
      expect(imported.status, `rerail rules import ${dump}\n${imported.stdout}\n${imported.stderr}`).toBe(0);
    } finally {
      rmSync(dump, { force: true });
    }
    for (const rule of documents) {
      const added = await daemonClient(sandbox).put<{ attached: unknown }>(`/api/library-rules/${encodeURIComponent(rule.id)}`, { kind: "code", rule, repository: repositoryKey, attach: true });
      expect(added.attached, `${rule.id} added to the repository`).not.toBeNull();
    }
  }

  beforeAll(async () => {
    // Failed until both machines are ready: a set-up that throws, or that the hook's timeout cuts short, keeps the sandboxes.
    failed = true;
    try {
      a = await setUpMachine("move-rules-a");
      b = await setUpMachine("move-rules-b");
    } catch (error) {
      for (const each of [a, b]) if (each !== undefined) console.error(`move-rules failed; a sandbox is kept at ${each.sandbox.root}`);
      throw error;
    }
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    for (const each of [a, b]) {
      if (each === undefined) continue;
      await each.sandbox.rerail(["daemon", "stop"]);
      if (failed) console.error(`move-rules failed; its sandbox is kept at ${each.sandbox.root}`);
      await each.sandbox.close({ keepFiles: failed });
    }
  }, 240_000);

  it("on machine A: a created rule that logs, one that steers, and a pack rule turned off, exported", async () => {
    const { sandbox, repositoryKey } = machine(a);
    if (await candidateKeepsNewRulesInRepo(sandbox)) {
      await keepOnThisComputer(machine(a), [LOGS, STEERS]);
    } else {
      await addCreatedRule(sandbox, LOGS);
      await addCreatedRule(sandbox, STEERS);
    }
    if (movesRulesInRepo()) {
      writeRuleFile(sandbox.repo, IN_REPO);
      await expectListedInRepo(machine(a), IN_REPO);
    }

    // A rule of a pack set-up started, on: a person turns it off in the dashboard (`PUT /api/repository/settings`).
    const packRule = (await rulesOf(machine(a))).find((each) => each.source.kind === "pack" && each.on);
    expect(packRule, "a pack rule that is on after set-up").toBeDefined();
    turnedOff = packRule!.rule.id;
    await daemonClient(sandbox).put("/api/repository/settings", { repository: repositoryKey, owner: "repository", targets: [{ kind: "rule", id: turnedOff }], on: false });

    const settings = await settingsOf(machine(a));
    expect(settings[turnedOff]).toMatchObject({ on: false });
    expect(settings[LOGS.id]).toEqual({ on: true, mode: "log" });
    expect(settings[STEERS.id]).toMatchObject({ on: true, mode: "steer" });

    exported = join(sandbox.root, "moved-rules.json");
    await review.step("export", async (step) => {
      const dumped = await step.typed(() => sandbox.rerail(["rules", "export", "--output", exported]));
      step.text(dumped.stdout);
      expect(dumped.status, `${dumped.stdout}\n${dumped.stderr}`).toBe(0);
      expect(dumped.stdout).toMatch(/^Exported 2 rules created by you/u);
    });
    if (movesRulesInRepo()) {
      // The repository's entry carries the rule files its checkouts hold, by name.
      const dump = JSON.parse(readFileSync(exported, "utf8")) as { repositories: Array<{ repositoryKey: string; rules?: Array<{ fileName: string }> }> };
      const entry = dump.repositories.find((each) => each.repositoryKey === repositoryKey);
      expect(entry?.rules?.map((each) => each.fileName), `the .rerail/rules/ files the export carries for ${repositoryKey}`).toEqual([ruleFileName(IN_REPO)]);
    }
  }, 600_000);

  it("on machine B: starts without them, then `rules import` brings them with the same modes and on or off", async () => {
    const { sandbox } = machine(b);
    const before = await settingsOf(machine(b));
    expect(Object.keys(before), "machine B before the import").not.toContain(LOGS.id);
    expect(Object.keys(before)).not.toContain(STEERS.id);
    expect(Object.keys(before)).not.toContain(IN_REPO.id);
    expect(before[turnedOff], "the pack rule is on before the import").toMatchObject({ on: true });

    await review.step("import", async (step) => {
      const imported = await step.typed(() => sandbox.rerail(["rules", "import", exported]));
      step.text(imported.stdout);
      expect(imported.status, `${imported.stdout}\n${imported.stderr}`).toBe(0);
      expect(imported.stdout).toMatch(/^Imported 2 rules created by you/u);
    });
    // A person approves the steering rule where this release holds an imported rule in Log until then.
    await approveWhereAsked(sandbox, STEERS);

    if (movesRulesInRepo()) {
      // The import wrote the rule in machine B's checkout, where `rerail packs list` lists it as its own.
      const file = join(sandbox.repo, ".rerail", "rules", ruleFileName(IN_REPO));
      expect(existsSync(file), `${file} after the import`).toBe(true);
      await expectListedInRepo(machine(b), IN_REPO);
      const packs = await sandbox.rerail(["packs", "list"]);
      expect(packs.status, `rerail packs list\n${packs.stdout}\n${packs.stderr}`).toBe(0);
      expect(packs.stdout, "rerail packs list on machine B").toContain(`${IN_REPO.id} (code, ${IN_REPO.mode})`);
    }
    expect(await settingsOf(machine(b))).toEqual(await settingsOf(machine(a)));
    const shown = await sandbox.rerail(["rules", "show", LOGS.id]);
    expect(shown.status, `${shown.stdout}\n${shown.stderr}`).toBe(0);
    expect(JSON.parse(shown.stdout)).toMatchObject({ rule: { id: LOGS.id, mode: "log" } });
  }, 600_000);

  it("on machine B: a session that breaks both created rules is steered by the one that steers, and the other only logs", async () => {
    const { sandbox } = machine(b);
    const api = daemonClient(sandbox);
    const sessionId = "move-rules-b";
    const session = scriptedSession(sandbox, "claude-code", sessionId);
    await session.start();
    try {
      const logging = breakingFile(LOGS);
      const steering = breakingFile(STEERS);
      await review.step("logged", async (step) => {
        const first = await step.agentCall(session, () => session.write(logging.path, logging.text));
        expect(first.steers, `${LOGS.id} only logs:\n${first.output}`).toEqual([]);
      });
      await auditSettled(api, sessionId);
      await review.step("steered", async (step) => {
        const second = await step.agentCall(session, () => session.write(steering.path, steering.text));
        expect(steerFor(steering.path, second), `${STEERS.id} steers:\n${second.output}`).toBeDefined();
        expect(second.output).toContain(STEERS.id);
      });
      await auditSettled(api, sessionId);

      const { violations } = await api.get<{ violations: Array<{ ruleId: string; logged: boolean }> }>("/api/violations", { sessionId, since: "0", limit: "200" });
      const byRule = (id: string): boolean[] => violations.filter((violation) => violation.ruleId === id).map((violation) => violation.logged);
      expect(byRule(LOGS.id), "the session's findings of the rule that logs").toEqual([true]);
      expect(byRule(STEERS.id), "the session's findings of the rule that steers").toEqual([false]);
    } finally {
      await session.stop();
    }
  }, 600_000);

  it("on machine B: a session that breaks the rule from machine A's .rerail/rules/ is steered by it (#1569)", async (context) => {
    if (!movesRulesInRepo()) context.skip(`the candidate (${core}) predates rules export and import carrying .rerail/rules/ (first in ${FIRST_CORE_MOVING_REPOSITORY_RULES}, #1569)`);
    const { sandbox } = machine(b);
    const api = daemonClient(sandbox);
    const sessionId = "move-rules-b-in-repo";
    const session = scriptedSession(sandbox, "claude-code", sessionId);
    await session.start();
    try {
      const breaking = breakingFile(IN_REPO);
      const broken = await session.write(breaking.path, breaking.text);
      expect(steerFor(breaking.path, broken), `${IN_REPO.id} steers:\n${broken.output}`).toBeDefined();
      expect(broken.output).toContain(IN_REPO.id);
      await auditSettled(api, sessionId);

      const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: IN_REPO.id, since: "0", limit: "200" });
      expect(violations.map((violation) => violation.logged), "the session's findings of the rule from .rerail/rules/").toEqual([false]);
    } finally {
      await session.stop();
    }
  }, 600_000);
});
