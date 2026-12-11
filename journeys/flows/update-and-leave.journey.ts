/**
 * Flow 6, updating Rerail and leaving it. A person who set Rerail up, added a rule of their own and was steered by it:
 *
 * 1. updates to the candidate, with the earlier release's daemon still running, and keeps their rule, history and
 *    steering, without `rerail update` writing any files into the repository. Each update starts from a published
 *    stable release with the packs that fit it, in its own sandbox, across a rolling window:
 *    - from today's npm `latest` set, the state most users are in now, with `rerail update` on stable once the
 *      registry's `latest` moves to the candidate, as npm's does on promotion (the update the review shows);
 *    - from the {@link UPGRADE_WINDOW_RELEASES} published stable releases immediately before `latest`, and from
 *      {@link OLDER_RELEASE} (the oldest supported updater floor when older than the window), with
 *      `rerail update --channel next`. The window moves forward automatically as new releases publish. An update from a
 *      release before {@link OLDER_RELEASE} is not tested: that updater installs every system's engine package (#1483,
 *      a known issue). So no journey replaces a daemon of 0.1.4 or earlier, which offers no proof of who it is and is
 *      found and replaced another way (PR #975, docs/windows.md). The unit tests cover that path against a stand-in for
 *      such a daemon (`test/runtime/daemon-control.test.ts`, `test/cli/setup-cli.test.ts`), not against the published
 *      releases.
 *
 *    Either way the candidate's daemon replaces the one that ran before (the old process is gone, and only the new one
 *    listens on the port), the candidate is what runs, its packs are at their candidate versions, `rerail update` leaves
 *    the repository's files untouched, what the dashboard's API listed before still reads the same (so the candidate
 *    upgraded the database it found), a new session is steered by the rule, and from
 *    {@link FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT} an uncommitted rule in the main checkout's
 *    `.rerail/rules/` also steers a linked worktree after the update;
 * 2. uninstalls, keeping a backup, then sets Rerail up again: in a sandbox with the candidate set up in Claude Code,
 *    Codex and Cursor, a rule kept on this computer (`keepOnThisComputer`: from the release that keeps a new rule in the
 *    repository's `.rerail/rules/`, one a person brought from an earlier release) and a session it steered, the removal
 *    the installed `rerail-uninstall` command file names takes Rerail out of every coding agent and the Rerail home and
 *    backs the rules and history up. `npx @neralabs/rerail setup` sets it up again; the rules and history are not back
 *    (#732, a known bug), the backup holds them, and the rule read out of it steers a new session;
 * 3. leaves for good: in a sandbox of its own, with the Rerail home where a person has it, the removal that deletes
 *    everything leaves no Rerail file in the home, the Rerail home or any coding agent's configuration, apart from the
 *    `<file>.<timestamp>.bak` copies of the agents' own configuration, which the removal keeps for the person
 *    (`docs/how-setup-works.md`, "What each removal leaves behind") and names, each with the command that deletes it.
 *
 * Everything runs in the sandboxes: their homes are not the real one, and their Rerail home is `RERAIL_HOME`.
 */
import { copyFileSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { assertNothingAsksForApproval, predatesApprovalRemoval } from "../support/approvals.js";
import { auditSettled } from "../support/audit.js";
import { FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT, FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE, resolveLatestSet, resolveRollingUpgradeCores, resolveSetFittingCore, type CandidateSet } from "../support/candidate-set.js";
import { installedInvocations } from "../support/command-files.js";
import { addDraft, breakingFile, keepOnThisComputer, writeRuleFile, type CreatedRule, type RuleDraft } from "../support/created-rule.js";
import { apiSnapshot, daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { assertCandidateInstalled, AUTOSTART_ALLOWED, setUpRerail } from "../support/install.js";
import { slashCommands } from "../support/inventories.js";
import { knownBug } from "../support/known-bugs.js";
import { listenerPids } from "../support/port-listeners.js";
import type { StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { reviewedSetUp } from "../review/setup-steps.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type Host } from "../support/scripted-agent.js";
import { gitAsPerson } from "../support/situations.js";
import { withCurrentNames, type EffectiveRule, type RuleActivity } from "../support/state-checks.js";

const PACK_PREFIX = "@neralabs/rerail-pack-";

/** npx downloads core and its engine package, and set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;

/** An update downloads the candidate's core, its engine package and its packs. */
const UPDATE_TIMEOUT_MS = 1_200_000;

/**
 * Every sandbox of the flow, by name, for the review's redaction: the review is one record per platform, so one
 * recorded review serves the update's sandbox and the uninstall's, each redacted once it is made.
 */
const machines = new Map<string, Sandbox>();
let reviewedCore = "";
const review = sandboxReview("update-and-leave", () => [...machines.values()], () => reviewedCore);
const unrecorded = sandboxReview("update-and-leave", () => [...machines.values()], () => reviewedCore, { record: false });

// ---------------------------------------------------------------------------------------------------------------------
// 1. The update
// ---------------------------------------------------------------------------------------------------------------------

const RULE_ID = "local:no-console-log";

/**
 * The rule a person adds: no `console.log` call in the repository's TypeScript source. The draft envelope is
 * `docs/writing-rules.md`'s ("Testing a draft"), with a case it catches and cases it passes, one of them a near miss.
 */
const DRAFT: RuleDraft = {
  kind: "code",
  rule: {
    format: "rerail.policy/v1",
    id: RULE_ID,
    revision: 1,
    mode: "steer",
    title: "No console.log in source",
    description: "Use the project's logger, not console.log, in src/.",
    scope: { include: ["src/**/*.ts"], exclude: [] },
    clauses: [
      {
        id: "console-log",
        forbid: { regex: { source: "file.content", pattern: "\\bconsole\\.log\\(" } },
        violation: { code: "NO_CONSOLE_LOG", anchor: "witness.span", message: "Use the logger instead of console.log." },
      },
    ],
  },
  cases: {
    caught: [{ path: "src/a.ts", content: "console.log('hello');\n" }],
    passed: [
      { path: "src/a.ts", content: "logger.info('hello');\n" },
      { path: "src/a.ts", content: "console.error('hello');\n" },
    ],
  },
};

/** The sandbox with `AUTOSTART_ALLOWED` laid over the environment of the coding agent's hooks, as on a person's computer. */
function personsAgent(sandbox: Sandbox): Sandbox {
  return {
    ...sandbox,
    env: (actor) => Object.fromEntries(Object.entries({ ...sandbox.env(actor), ...AUTOSTART_ALLOWED }).filter(([, value]) => value !== undefined)),
  };
}

/** The file a session writes, and what: a call the rule forbids. */
const BREAKS_RULE = "console.log('debugging');\n";

/**
 * The oldest release an update is tested from: the first whose updater installs only this machine's engine package
 * (`FIRST_CORE_WITH_ENGINE_PACKAGES`). The updater of a release before it installs the candidate with plain
 * `npm install`, and npm then installs every system's engine package (#1483, a known issue that will not be fixed).
 */
const OLDER_RELEASE = "0.2.1";

/** How many stable releases immediately before `latest` are tested in the rolling upgrade window (plus `OLDER_RELEASE`). */
const UPGRADE_WINDOW_RELEASES = 2;

let latestSetPromise: Promise<CandidateSet> | undefined;
const cachedLatestSet = (): Promise<CandidateSet> => (latestSetPromise ??= resolveLatestSet());

let rollingCoresPromise: Promise<string[]> | undefined;
const cachedRollingCores = (): Promise<string[]> => (
  rollingCoresPromise ??= cachedLatestSet().then((latest) =>
    resolveRollingUpgradeCores({ latest: latest.core, count: UPGRADE_WINDOW_RELEASES, floor: OLDER_RELEASE }),
  )
);

/** Uncommitted rule written in the main checkout after an update to verify main → linked worktree propagation (#1568). */
const POST_UPDATE_WORKTREE_RULE: CreatedRule = { id: "local:post-update-worktree-call", marker: "postUpdateWorktreeCall", mode: "steer" };

/** Every file under `<repo>/.rerail/rules/` (relative path → contents), sorted, so an update is proven to touch none. */
function repositoryRuleSnapshot(repo: string): Array<readonly [string, string]> {
  const folder = join(repo, ".rerail", "rules");
  if (!existsSync(folder)) return [];
  const entries: Array<readonly [string, string]> = [];
  const visit = (dir: string, prefix: string): void => {
    for (const name of readdirSync(dir).sort()) {
      const path = join(dir, name);
      const rel = prefix === "" ? name : `${prefix}/${name}`;
      if (lstatSync(path).isDirectory()) visit(path, rel);
      else entries.push([rel, readFileSync(path, "utf8")]);
    }
  };
  visit(folder, "");
  return entries;
}

/** One update the flow runs: the release it starts from, and how `rerail update` is run. */
interface Update {
  name: string;
  /** A short name for the sandbox. */
  label: string;
  /** The starting release: its core and the packs that fit it, or undefined when this rolling slot has no distinct release. */
  set(): Promise<CandidateSet | undefined>;
  args: string[];
  /** Whether the registry's `latest` moves to the candidate set first, as it does on promotion: `rerail update` on stable. */
  promote: boolean;
  /** Whether the review shows it. */
  reviewed: boolean;
}

/** Resolves the `index`th release from the rolling upgrade window, or undefined when fewer distinct releases exist. */
async function rollingSlotSet(index: number): Promise<CandidateSet | undefined> {
  const cores = await cachedRollingCores();
  const core = cores[index];
  return core === undefined ? undefined : resolveSetFittingCore(core);
}

const UPDATES: Update[] = [
  { name: "from today's latest, with rerail update on stable once the registry's latest moves to the candidate", label: "latest-stable", set: cachedLatestSet, args: ["update"], promote: true, reviewed: true },
  ...Array.from({ length: UPGRADE_WINDOW_RELEASES }, (_, index): Update => ({
    name: `from rolling window release -${index + 1} before latest, with rerail update --channel next`,
    label: `rolling-${index + 1}-next`,
    set: () => rollingSlotSet(index),
    args: ["update", "--channel", "next"],
    promote: false,
    reviewed: false,
  })),
  // Floor release when older than the rolling window; skipped automatically if already inside the rolling slots above.
  { name: `from floor ${OLDER_RELEASE}, with rerail update --channel next`, label: `${OLDER_RELEASE.replaceAll(".", "")}-next`, set: () => rollingSlotSet(UPGRADE_WINDOW_RELEASES), args: ["update", "--channel", "next"], promote: false, reviewed: false },
];

/** Whether the process `pid` runs (signal 0 checks without sending one; a process of another user still runs). */
function running(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

/** How long the old daemon may take to end once a hook of the candidate has started its own. */
const OLD_DAEMON_ENDS_WITHIN_MS = 20_000;

interface PackListed {
  id: string;
  version: string;
  npm?: string;
  [field: string]: unknown;
}

/**
 * `value` without the `approval` fields, at any depth. A release that still has the approval guard lists them and one
 * without does not, so what an earlier release listed is compared without them.
 */
const withoutApproval = (value: unknown): unknown => {
  if (Array.isArray(value)) return value.map(withoutApproval);
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(Object.entries(value).filter(([name]) => name !== "approval").map(([name, inner]) => [name, withoutApproval(inner)]));
};

const rulesOf = (snapshot: Record<string, unknown>): EffectiveRule[] => (snapshot["/api/repository/rules"] as { rules: EffectiveRule[] }).rules;
/**
 * The pack a repository's own rules in `.rerail/rules/` make (`WORKTREE_PACK_ID`, src/engine/catalog/worktree-pack.ts).
 * It is no published package, so an update has no version of it: its rule is checked as the person's own instead.
 */
const REPOSITORY_PACK = "worktree";
/** The published packs `/api/rule-packs` lists: every pack but the repository's own. */
const publishedPacks = (packs: readonly PackListed[]): PackListed[] => packs.filter((pack) => pack.id !== REPOSITORY_PACK);
const packsOf = (snapshot: Record<string, unknown>): PackListed[] => publishedPacks((snapshot["/api/rule-packs"] as { packs: PackListed[] }).packs);
const createdRule = (snapshot: Record<string, unknown>): EffectiveRule | undefined => rulesOf(snapshot).find((each) => each.rule.id === RULE_ID);

/**
 * Builds the start in `rerail` on the release `previous`, which the registry's `latest` offers: set up as a person
 * accepting the defaults; a rule added after its test (and approved where that release asks for it); and a session
 * that broke the rule once and was steered.
 */
async function buildStart(rerail: Sandbox, previous: CandidateSet): Promise<void> {
  rerail.registry.setLatest({ [CORE_PACKAGE]: previous.core, ...previous.packs });
  await setUpRerail(rerail, { version: previous.core, agents: ["claude-code"] });

  // A person adds a rule and checks it first, as that release takes a new rule (`addDraft`). A release that still has
  // the approval guard holds the rule in Log until a person approves it; one without runs it in Steer at once.
  await addDraft(rerail, DRAFT);
  if (predatesApprovalRemoval(previous.core)) {
    const approved = await rerail.rerail(["rules", "approve", RULE_ID]);
    expect(approved.status, `${approved.stdout}\n${approved.stderr}`).toBe(0);
  }

  // A session breaks it once, and is steered: in the write's own turn from FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT.
  // An older release may still be opening the new session's rules at its first write (#623), and steers at its next call.
  const session = scriptedSession(rerail, "claude-code", "update-before");
  await session.start();
  const broken = await session.write("src/debug.ts", BREAKS_RULE);
  const steersLate = predatesRelease(previous.core, FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT);
  const next = steersLate && steerFor("src/debug.ts", broken) === undefined ? await session.shell("git status --short") : undefined;
  const steer = steerFor("src/debug.ts", broken, next);
  expect(steer, `${broken.output}\n${next?.output ?? ""}`).toBeDefined();
  expect(steer!.text).toContain(RULE_ID);
  await session.stop();
}

describe.each(UPDATES)("1. update $name", (update) => {
  const name = `update-and-leave-${update.label}`;
  let previous: CandidateSet;
  let candidate: CandidateSet;
  let before: Record<string, unknown>;
  /** The daemon that ran before the update. */
  let oldDaemon: { pid: number; port: number };
  let skippedReason: string | undefined;
  let failed = false;

  const installed = (): Sandbox => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const steps = update.reviewed ? review : unrecorded;

  /** The snapshot, kept under the sandbox's artifacts so a failed run shows what the API said. */
  const snapshot = async (label: string): Promise<Record<string, unknown>> => {
    const taken = await apiSnapshot(installed());
    mkdirSync(join(installed().root, "artifacts"), { recursive: true });
    writeFileSync(join(installed().root, "artifacts", `api-${label}.json`), JSON.stringify(taken, null, 2));
    return taken;
  };

  /** The daemon's installed packs: their ids and versions. */
  const packs = async (): Promise<PackListed[]> => publishedPacks((await daemonClient(installed()).get<{ packs: PackListed[] }>("/api/rule-packs")).packs);

  /** The rule the person created is on in Steer. */
  const assertSteers = (snapshotted: Record<string, unknown>): void => {
    const rule = createdRule(snapshotted);
    expect(rule, `${RULE_ID} in /api/repository/rules`).toBeDefined();
    expect(rule).toMatchObject({ on: true, mode: "steer" });
  };

  beforeAll(async () => {
    // Failed until the start state is built: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    reviewedCore = candidate.core;
    const resolved = await update.set();
    if (resolved === undefined) {
      skippedReason = `no distinct release for ${update.label}`;
      failed = false;
      return;
    }
    previous = resolved;
    // The content store where a person has it: a release whose store format is newer starts its own after the update.
    machines.set(name, await createSandbox({ name, contentStore: "default" }));
    const rerail = installed();
    await buildStart(rerail, previous);

    // The start state: the starting release runs, its daemon too, the rule is on in Steer, a steer is recorded.
    await assertCandidateInstalled(rerail, previous.core);
    const daemon = readDaemonFile(rerail);
    oldDaemon = { pid: daemon.pid as number, port: daemon.port };
    expect(running(oldDaemon.pid), `the ${previous.core} daemon (pid ${oldDaemon.pid}) runs`).toBe(true);
    const status = await rerail.rerail(["update", "status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain(`Current: ${previous.core}`);
    before = await snapshot("before");
    assertSteers(before);
    expect((before["/api/violations"] as { violations: unknown[] }).violations.length).toBeGreaterThan(0);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    // A failed journey keeps its sandbox: set-up's steps, the API snapshots, the daemon's log and database.
    if (failed) console.error(`update ${update.name} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  /** One test for the whole update: each step builds on the one before, so none runs after another failed. */
  it("updates to the candidate and keeps the person's rule, history and steering", async (context) => {
    if (skippedReason !== undefined) {
      context.skip(skippedReason);
      return;
    }
    const gitStatusBefore = gitAsPerson(installed(), ["status", "--porcelain"]);
    const ruleFilesBefore = repositoryRuleSnapshot(installed().repo);

    // The update, on the path the case names: `latest`, which npm's `latest` now points at the candidate, or `next`.
    if (update.promote) installed().registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await steps.step("update", async (step) => {
      const updated = await step.typed(() => installed().rerail(update.args, { env: AUTOSTART_ALLOWED }));
      step.text(updated.stdout);
      mkdirSync(join(installed().root, "artifacts"), { recursive: true });
      writeFileSync(join(installed().root, "artifacts", "update.txt"), `${updated.stdout}\n--- stderr ---\n${updated.stderr}`);
      expect(updated.status, `${updated.stdout}\n${updated.stderr}`).toBe(0);
    });

    // `rerail update` never writes or rewrites files inside any repository.
    expect(gitAsPerson(installed(), ["status", "--porcelain"]), "rerail update leaves git status untouched").toBe(gitStatusBefore);
    expect(repositoryRuleSnapshot(installed().repo), "rerail update writes no files in .rerail/rules").toEqual(ruleFilesBefore);

    const status = await installed().rerail(["update", "status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain(`Channel: ${update.promote ? "latest" : "next"}`);
    expect(status.stdout).toContain(`Current: ${candidate.core}`);
    expect(status.stdout).toContain(`Previous: ${previous.core}`);

    // The published packs the person had, at their candidate versions: a pack whose candidate is the version it already
    // was stays at it, and none is dropped or left behind. The repository's own pack is the person's rule, checked below. Read from the installed files and `packs list`, which need no daemon.
    const list = await installed().rerail(["packs", "list"]);
    expect(list.status, list.stderr).toBe(0);
    const had = packsOf(before).map((pack) => pack.id).sort();
    expect(had.length).toBeGreaterThan(0);
    const packJson = new Map<string, { rules: Array<{ id: string }> }>();
    for (const id of had) {
      const want = candidate.packs[`${PACK_PREFIX}${id}`];
      expect(want, `a candidate version for ${id}`).toBeDefined();
      expect(list.stdout, id).toContain(`  ${id}@${want}  `);
      const folder = join(installed().rerailHome, "packs", "node_modules", `${PACK_PREFIX}${id}`);
      expect((JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) as { version: string }).version, id).toBe(want);
      packJson.set(id, JSON.parse(readFileSync(join(folder, "pack.json"), "utf8")) as { rules: Array<{ id: string }> });
    }

    // The daemon that ran before the update serves its version until a hook of the new one replaces it (a candidate
    // whose update restarts it has done so already). A person's coding agent starts hooks with autostart on. The old
    // daemon ends, and the candidate's alone listens on the port: never two daemons side by side (PR #975).
    const session = scriptedSession(personsAgent(installed()), "claude-code", "update-after");
    await steps.step("updated-session", (step) => step.sessionEvent(session, () => session.start()));
    await assertCandidateInstalled(installed(), candidate.core);
    const replaced = readDaemonFile(installed());
    expect(replaced.port).toBe(installed().ports.first);
    expect(replaced.port).toBe(oldDaemon.port);
    expect(replaced.pid, "the daemon after the update is another process").not.toBe(oldDaemon.pid);
    await expect.poll(() => running(oldDaemon.pid), { timeout: OLD_DAEMON_ENDS_WITHIN_MS, message: `the ${previous.core} daemon (pid ${oldDaemon.pid}) ended` }).toBe(false);
    expect(listenerPids(replaced.port), `what listens on port ${replaced.port}`).toEqual([replaced.pid]);
    expect((await packs()).map((pack) => pack.id).sort()).toEqual(had);
    for (const pack of await packs()) expect(pack.version, pack.id).toBe(candidate.packs[`${PACK_PREFIX}${pack.id}`]);

    // What the person owns reads as it did: their rule and its mode, the library, the sessions, the
    // violations and the rule's activity. The candidate may add fields, and its packs may add or drop rules, so the
    // packs' own rules are checked against the packs instead: every rule each installed pack.json ships is listed.
    const after = await snapshot("after");
    const sessions = structuredClone(before["/api/sessions"]) as { sessions: Array<{ sessionId: string }>; total: number };
    const started = (after["/api/sessions"] as { sessions: Array<{ sessionId: string; violationCount: number }> }).sessions.find((each) => each.sessionId === "update-after");
    expect(started, "the session just started, listed").toMatchObject({ violationCount: 0 });
    sessions.sessions.unshift(started!);
    sessions.total += 1;
    const activityOf = (taken: Record<string, unknown>): { rules: Record<string, RuleActivity>; sessions: { started: number; withViolations: number } } => taken["/api/rules/activity"] as never;
    expect(activityOf(before).rules[RULE_ID], "the rule's activity before").toBeDefined();
    expect(createdRule(after)).toMatchObject(withoutApproval(createdRule(before)) as object);
    expect(after["/api/library-rules"]).toMatchObject(withoutApproval(before["/api/library-rules"]) as object);
    expect(after["/api/sessions"]).toMatchObject(sessions);
    expect(after["/api/violations"]).toMatchObject(before["/api/violations"] as object);
    // An older start names the rule's violations `distinctViolations`; the candidate names them `violations` (#1430).
    expect(activityOf(after).rules[RULE_ID]).toMatchObject(withCurrentNames(activityOf(before).rules[RULE_ID]!));
    expect(activityOf(after).sessions).toMatchObject({ started: activityOf(before).sessions.started + 1, withViolations: activityOf(before).sessions.withViolations });
    const listedPackRules = new Set(rulesOf(after).filter((each) => each.source.kind === "pack").map((each) => `${each.source.id}/${each.rule.id}`));
    for (const [id, pack] of packJson) {
      expect(pack.rules.map((rule) => rule.id).filter((rule) => !listedPackRules.has(`${id}/${rule}`)), `${id}'s rules missing from /api/repository/rules`).toEqual([]);
    }

    // The candidate steers: its daemon is what answers, and the rule is still on in Steer.
    await assertCandidateInstalled(installed(), candidate.core);
    await steps.step("updated-steered", async (step) => {
      const broken = await step.agentCall(session, () => session.write("src/after.ts", BREAKS_RULE));
      expect(steerFor("src/after.ts", broken), broken.output).toBeDefined();
      expect(broken.output).toContain(RULE_ID);
    });
    await steps.step("updated-fix", async (step) => {
      const fixed = await step.agentCall(session, () => session.write("src/after.ts", "logger.info('debugging');\n"));
      expect(fixed.steers, fixed.output).toEqual([]);
    });
    assertSteers(await snapshot("after-steer"));
    await session.stop();
    // From the first release without the approval guard, nothing asks for an approval after the update either.
    await assertNothingAsksForApproval(installed(), "update-after", context);

    // From FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT, an uncommitted rule in the main checkout's
    // `.rerail/rules/` runs in a linked worktree after the update (verified after upgrading the database).
    if (!predatesRelease(candidate.core, FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT)) {
      writeRuleFile(installed().repo, POST_UPDATE_WORKTREE_RULE);
      const worktreePath = join(installed().root, "post-update-worktree");
      gitAsPerson(installed(), ["worktree", "add", "--quiet", "-b", "post-update-worktree", worktreePath]);
      const worktreeSession = scriptedSession(personsAgent(installed()), "claude-code", "update-after-worktree", { cwd: worktreePath });
      await worktreeSession.start();
      try {
        const file = breakingFile(POST_UPDATE_WORKTREE_RULE);
        const broken = await worktreeSession.write(file.path, file.text);
        const steer = steerFor(file.path, broken);
        expect(steer, `${POST_UPDATE_WORKTREE_RULE.id} steers linked worktree after update:\n${broken.output}`).toBeDefined();
        expect(steer!.text).toContain(POST_UPDATE_WORKTREE_RULE.id);

        const repositories = (await daemonClient(installed()).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories")).repositories;
        const listed = await daemonClient(installed()).get<{ checkouts: Array<{ main: boolean }> }>("/api/repository/checkouts", { repository: repositories[0]!.repositoryKey });
        expect(listed.checkouts.some((entry) => entry.main), "main checkout in /api/repository/checkouts").toBe(true);
        expect(listed.checkouts.some((entry) => !entry.main), "linked worktree in /api/repository/checkouts").toBe(true);
      } finally {
        await worktreeSession.stop();
      }
    }
  }, UPDATE_TIMEOUT_MS);
});

// ---------------------------------------------------------------------------------------------------------------------
// 2. and 3. Leaving: the removals
// ---------------------------------------------------------------------------------------------------------------------

const HOSTS: Host[] = ["claude-code", "codex", "cursor"];
const RULE: CreatedRule = { id: "local:journey-uninstall-call", marker: "uninstallCall", mode: "steer" };
const BEFORE_SESSION = "uninstall-before";

/** The rules and history the removal must keep or delete: the created rule, a session of it and its steered violation. */
interface Kept {
  candidate: string;
  repositoryKey: string;
}

/** A sandbox with the candidate set up in every coding agent, a created rule, and a session that broke it and was steered. */
async function sandboxWithData(name: string, rerailHome?: "default"): Promise<{ sandbox: Sandbox; kept: Kept }> {
  const candidate = await journeyCandidate();
  const sandbox = await createSandbox({ name, ...(rerailHome === undefined ? {} : { rerailHome }) });
  try {
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: HOSTS });
    const api = daemonClient(sandbox);
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);

    await keepOnThisComputer(sandbox, RULE);
    const session = scriptedSession(sandbox, "claude-code", BEFORE_SESSION);
    await session.start();
    try {
      const file = breakingFile(RULE);
      const broken = await session.write(file.path, file.text);
      expect(steerFor(file.path, broken), `${RULE.id} steers the session that breaks it:\n${broken.output}`).toBeDefined();
      await auditSettled(api, BEFORE_SESSION);
    } finally {
      await session.stop();
    }
    return { sandbox, kept: { candidate: candidate.core, repositoryKey: repositories[0]!.repositoryKey } };
  } catch (error) {
    console.error(`${name} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.rerail(["daemon", "stop"]).catch(() => undefined);
    // A close that fails too is logged, so the set-up error it was cleaning up after is the one thrown.
    await sandbox.close({ keepFiles: true }).catch((closeError: unknown) => {
      console.error(`${name}: closing its sandbox failed too: ${closeError instanceof Error ? closeError.message : String(closeError)}`);
    });
    throw error;
  }
}

/**
 * Runs the removal the installed `/rerail-uninstall` file tells the agent to run when the person picks it: the file's
 * command line with exactly `args`. Fails when the file has no such line. Recorded as `step`'s command when given: only
 * the removal that keeps a backup is a step of the review.
 */
async function removeAsAgentDoes(sandbox: Sandbox, args: string[], step?: StepContext): Promise<{ stdout: string; stderr: string }> {
  const forms = installedInvocations(sandbox.home, "claude-code", "rerail-uninstall", BEFORE_SESSION);
  const form = forms.find((each) => each.length === args.length && args.every((word, index) => each[index] === word));
  expect(form, `the installed rerail-uninstall file runs rerail ${args.join(" ")}; its commands: ${forms.map((each) => each.join(" ")).join(" | ")}`).toBeDefined();
  const remove = () => sandbox.rerail(form!, { actor: { agent: "claude-code", sessionId: BEFORE_SESSION } });
  const removed = await (step === undefined ? remove() : step.typed(remove));
  step?.text(removed.stdout);
  expect(removed.status, `rerail ${args.join(" ")}\n${removed.stdout}\n${removed.stderr}`).toBe(0);
  return removed;
}

/** Every file and folder under `folder`, as paths, links not followed. */
function walk(folder: string): string[] {
  if (!existsSync(folder)) return [];
  return readdirSync(folder).flatMap((entry) => {
    const path = join(folder, entry);
    return lstatSync(path).isDirectory() ? [path, ...walk(path)] : [path];
  });
}

/** The command files and skills set-up registers for each host, which a removal takes out. */
function commandFilesOf(sandbox: Sandbox): string[] {
  const paths: string[] = [];
  for (const command of slashCommands()) {
    paths.push(join(sandbox.home, ".claude", "commands", `${command}.md`), join(sandbox.home, ".cursor", "commands", `${command}.md`), join(sandbox.home, ".codex", "skills", command, "SKILL.md"));
  }
  return paths;
}

/** Whether the process the sandbox's `daemon.json` names runs. */
function daemonRuns(sandbox: Sandbox): boolean {
  if (!existsSync(join(sandbox.rerailHome, "daemon.json"))) return false;
  const { pid } = readDaemonFile(sandbox) as { pid?: unknown };
  if (typeof pid !== "number") return true;
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

describe("2. uninstall keeping a backup, then set Rerail up again", () => {
  const name = "update-and-leave-backup";
  let kept: Kept | undefined;
  let backup = "";
  let failed = false;

  const installed = (): Sandbox => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  beforeAll(async () => {
    failed = true;
    const made = await sandboxWithData(name);
    machines.set(name, made.sandbox);
    kept = made.kept;
    reviewedCore = kept.candidate;
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) return;
    // The removal took the launcher with it; a daemon the reinstall started is stopped by the installed one.
    if (existsSync(join(sandbox.rerailHome, "current"))) await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`${name} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 240_000);

  it("removes Rerail from every coding agent and the computer, and backs up the rules and history", async () => {
    const rerail = installed();
    expect(commandFilesOf(rerail).filter(existsSync), "the command files set-up registered").not.toEqual([]);
    await review.step("remove", async (step) => {
      const removed = await removeAsAgentDoes(rerail, ["install", "--remove"], step);

      const folder = /^Backup: (.+) holds your rules and history/mu.exec(removed.stdout)?.[1];
      expect(folder, `the removal names its backup:\n${removed.stdout}`).toBeDefined();
      backup = folder!;
      expect(existsSync(join(backup, "rerail.sqlite")), `the database in the backup ${backup}`).toBe(true);

      expect(commandFilesOf(rerail).filter(existsSync), "command files left in the coding agents").toEqual([]);
      for (const left of ["current", "versions", "bin", "rerail.sqlite"]) expect(existsSync(join(rerail.rerailHome, left)), `${left} in the Rerail home`).toBe(false);
      expect(daemonRuns(rerail), "the daemon").toBe(false);
    });
  }, 300_000);

  it("is set up again with `npx @neralabs/rerail setup`", async () => {
    const rerail = installed();
    // Only set-up's run is a step: its questions are first-day's.
    await reviewedSetUp(review, { install: "set-up-again", answers: {} }, (progress) => setUpRerail(rerail, { version: kept!.candidate, agents: HOSTS, progress }));
    expect(commandFilesOf(rerail).filter(existsSync).length, "command files after set-up").toBeGreaterThan(0);
  }, 900_000);

  // No documented way restores the uninstall backup, and set-up does not restore it. The removal says "Install Rerail again
  // and restore this backup" and the skill says "ask it to restore the backup", but set-up brings nothing back, and no
  // document says how. This asserts the user path: uninstall keeping a backup, set up again, and the rules and history are
  // back, with no step of our own.
  knownBug(732, "the rules and history are not back once Rerail is set up again after an uninstall that kept a backup", async (bug) => {
    const rerail = installed();
    // The bug's preconditions: set-up ran again and its daemon answers.
    expect(commandFilesOf(rerail).filter(existsSync).length, "command files after set-up").toBeGreaterThan(0);
    const api = daemonClient(rerail);
    const { rules } = await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules");
    const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions", { limit: "200" });
    await review.step("restored", async (step) => {
      step.knownBug(732);
      bug.expectFixed(() => {
        expect(rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(RULE.id);
        expect(sessions.map((each) => each.sessionId), "the sessions").toContain(BEFORE_SESSION);
      });
    });
  }, 300_000);

  // This checks what the backup holds, not a step a person can take: nothing documents how to restore it. The database
  // files are put back by hand, with the daemon stopped, only to read the rules and history out of them.
  it("the uninstall backup holds the rules and history", async () => {
    const rerail = installed();
    const { repositoryKey } = kept!;
    const stopped = await rerail.rerail(["daemon", "stop"]);
    expect(stopped.status, `${stopped.stdout}\n${stopped.stderr}`).toBe(0);
    for (const file of readdirSync(rerail.rerailHome).filter((each) => each.startsWith("rerail.sqlite"))) rmSync(join(rerail.rerailHome, file), { force: true });
    for (const file of readdirSync(backup)) copyFileSync(join(backup, file), join(rerail.rerailHome, file));
    const started = await rerail.rerail(["daemon", "start", "--port", String(rerail.ports.first)]);
    expect(started.status, `${started.stdout}\n${started.stderr}`).toBe(0);

    const api = daemonClient(rerail);
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories.map((each) => each.repositoryKey), "the repository").toEqual([repositoryKey]);
    const { rules } = await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules");
    expect(rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(RULE.id);
    const shown = await rerail.rerail(["rules", "show", RULE.id]);
    expect(shown.status, `${shown.stdout}\n${shown.stderr}`).toBe(0);

    const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions", { limit: "200" });
    expect(sessions.map((each) => each.sessionId), "the sessions").toContain(BEFORE_SESSION);
    const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId: BEFORE_SESSION, ruleId: RULE.id, since: "0", limit: "200" });
    expect(violations.map((each) => each.logged), "the session's own steered findings of the rule").toEqual([false]);
  }, 600_000);

  it("steers a new session by the rule read out of the backup", async () => {
    const rerail = installed();
    const sessionId = "uninstall-after";
    const api = daemonClient(rerail);
    const session = scriptedSession(rerail, "claude-code", sessionId);
    await review.step("reinstalled-session", (step) => step.sessionEvent(session, () => session.start()));
    try {
      // Another file than the first session broke: the same text again in the same file is no edit to check.
      const file = { path: `src/${RULE.marker}Again.ts`, text: breakingFile(RULE).text };
      await review.step("reinstalled-steered", async (step) => {
        const broken = await step.agentCall(session, () => session.write(file.path, file.text));
        await auditSettled(api, sessionId);
        const fixed = await session.write(file.path, "current();\n");
        await auditSettled(api, sessionId);
        // The steer comes in the edit's turn, or in the next when the first audit of a daemon that just started outlasts the hook's wait.
        const steer = steerFor(file.path, broken, fixed);
        if (steerFor(file.path, broken) === undefined && steer !== undefined) step.steer("late");
        expect(steer, `${RULE.id} steers:\n${broken.output}\n${fixed.output}`).toBeDefined();
        expect(steer!.text).toContain(RULE.id);
      });
      const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: RULE.id, since: "0", limit: "200" });
      expect(violations.map((each) => each.logged), "the session's own findings of the rule, steered").toEqual([false]);
    } finally {
      await session.stop();
    }
  }, 300_000);
});

/** Whether the file `path` holds the text "rerail", in any case; a folder or a file over 4 MB holds none. */
function contentMentionsRerail(path: string): boolean {
  const stat = lstatSync(path);
  return !stat.isDirectory() && stat.size < 4_000_000 && /rerail/iu.test(readFileSync(path, "utf8"));
}

/** Whether the file or folder `path` under `home` has Rerail in its name or, for a file, its content. */
function mentionsRerail(path: string, home: string): boolean {
  return /rerail/iu.test(path.slice(home.length)) || contentMentionsRerail(path);
}

describe("3. uninstall deleting everything, with the Rerail home where a person has it", () => {
  const name = "update-and-leave-delete";
  let removed: { stdout: string } | undefined;
  let failed = false;

  const installed = (): Sandbox => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  beforeAll(async () => {
    failed = true;
    const { sandbox } = await sandboxWithData(name, "default");
    machines.set(name, sandbox);
    removed = await removeAsAgentDoes(sandbox, ["install", "--remove", "--delete-data"]);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) return;
    if (existsSync(join(sandbox.rerailHome, "current"))) await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`${name} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 240_000);

  /**
   * Nothing of Rerail's is left in the sandbox's home, the Rerail home or any coding agent's configuration: the Rerail
   * home, `~/.rerail`, is gone, with the coding agents' recovery records it holds, and so is any backup, command file
   * or checkout ledger, and no name or content under the home mentions Rerail. A `.bak` copy of a coding agent's
   * configuration is kept for the person (`docs/how-setup-works.md`, "What each removal leaves behind"); the removal
   * names each with the command that deletes it.
   */
  it("leaves no Rerail file in the home, the coding agents' configuration or the checkout, and no backup", () => {
    const sandbox = installed();
    const home = sandbox.home;
    const { stdout } = removed!;
    expect(existsSync(join(home, ".rerail")), "~/.rerail").toBe(false);
    expect(daemonRuns(sandbox), "the daemon").toBe(false);
    expect(existsSync(sandbox.rerailHome) ? readdirSync(sandbox.rerailHome) : [], `the Rerail home ${sandbox.rerailHome}`).toEqual([]);
    // No backup, and nothing else of Rerail's at the top of the home, such as `~/.rerail-clean-*`.
    expect(readdirSync(home).filter((entry) => /rerail/iu.test(entry)), `entries in ${home}`).toEqual([]);
    expect(commandFilesOf(sandbox).filter(existsSync), "command files left in the coding agents").toEqual([]);
    // The checkout's session ledgers, which the database recorded, go with the rest.
    expect(existsSync(join(sandbox.repo, ".rerail")), "the checkout's .rerail folder").toBe(false);

    const mentioning = walk(home).filter((path) => mentionsRerail(path, home));
    const copies = mentioning.filter((path) => /\.bak$/u.test(path));
    const unnamed = copies.filter((path) => !stdout.includes(`Kept ${path} `));
    expect(unnamed, `.bak copies the removal kept without naming them:\n${stdout}`).toEqual([]);
    expect(mentioning.filter((path) => !copies.includes(path)), `files under ${home} that mention Rerail`).toEqual([]);
  });
});
