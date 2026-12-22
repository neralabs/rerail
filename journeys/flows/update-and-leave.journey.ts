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
 *      `rerail update --channel next` (`--channel canary` on a canary's set, `RERAIL_JOURNEY_CHANNEL`). The window
 *      moves forward automatically as new releases publish. An update from a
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
 * 1b. updates from {@link UPGRADE_FROM}, the last 0.2 release, as a team whose repository holds its own rule packs
 *    (`support/upgrade-corpus.ts`: a root `.rerail/packs.json` listing two `<folder>/.rerail/` packs whose
 *    `package.json` admits `>=0.2.1`) and that also runs Rerail's packs, keeps rules on this computer (in the database)
 *    and turned rules off and to Log. A person and a teammate (a clone, another home) both start there. The person
 *    updates and runs `rerail migrate` for this computer while the teammate stays on 0.2.7. Only after the teammate
 *    updates too does the person consent to migrating the repository's files, commit and push; the teammate pulls. At each
 *    step every pack rule's tests, a scan's findings, the listed rules with their on/off and mode, the kept rules and
 *    the steers read as they did on the old release, and `rerail update` writes nothing in either repository.
 *    `RERAIL_JOURNEY_UPGRADE_CORPUS` runs it on a folder of the same shape instead (a team's own packs, never
 *    committed here), and `RERAIL_JOURNEY_UPGRADE_RECORDS` copies every record and difference there;
 * 2. leaves, first keeping the data and then for good, in one sandbox with the Rerail home where a person has it
 *    (`~/.rerail`), the candidate set up in Claude Code, Codex and Cursor, a rule kept on this computer
 *    (`keepOnThisComputer`: from the release that keeps a new rule in the repository's `.rerail/rules/`, one a person
 *    brought from an earlier release) and a session it steered. Each removal is the command the installed
 *    `rerail-uninstall` file runs for the person's answer to its question:
 *    - "Uninstall and keep my data" (`--keep-data`) takes Rerail out of every coding agent and the Rerail home, prints
 *      where the rules, history and settings are kept and the commands that give them back or delete them, exactly;
 *      `npx @neralabs/rerail setup`, the first of those, brings the rules and history back with nothing restored by
 *      hand, and the rule steers a new session;
 *    - "Remove everything" (`--delete-data`) prints exactly what it removed, and leaves no Rerail file in the home, the
 *      Rerail home or any coding agent's configuration, apart from the `<file>.<timestamp>.bak` copies of the agents'
 *      own configuration, which the removal keeps for the person (`docs/how-setup-works.md`, "What each removal leaves
 *      behind") and names, each with the command that deletes it.
 *
 *    A candidate older than the question (`FIRST_CORE_ASKING_TO_KEEP_OR_REMOVE_DATA`) only removes everything, and its
 *    output is not checked line by line.
 *
 * Everything runs in the sandboxes: their homes are not the real one, and part 1's Rerail home is `RERAIL_HOME`.
 */
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { commandLine, describeDeadlineMs } from "../../src/engine/index.js";
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from "vitest";
import { assertNothingAsksForApproval, predatesApprovalRemoval } from "../support/approvals.js";
import { AUDIT_SETTLES_WITHIN_MS, auditSettled, steerOfWrite, untilRulesRun } from "../support/audit.js";
import {
  FIRST_CORE_ASKING_TO_KEEP_OR_REMOVE_DATA,
  FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT,
  FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT,
  FIRST_CORE_WITH_UPGRADE_MIGRATIONS,
  predatesRelease,
} from "../support/candidate-features.js";
import { CORE_PACKAGE, resolveLatestSet, resolveRollingUpgradeCores, resolveSetFittingCore, type CandidateSet } from "../support/candidate-set.js";
import { installedInvocations } from "../support/command-files.js";
import { addDraft, breakingFile, importToLibrary, keepOnThisComputer, writeRuleFile, type CreatedRule, type RuleDraft } from "../support/created-rule.js";
import { apiSnapshot, daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { assertCandidateInstalled, AUTOSTART_ALLOWED, setUpRerail } from "../support/install.js";
import { fileHashes } from "../support/file-hashes.js";
import { candidateSlashCommands, slashCommands } from "../support/inventories.js";
import { listenerPids } from "../support/port-listeners.js";
import { runProgram } from "../support/process.js";
import type { StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { reviewedSetUp } from "../review/setup-steps.js";
import { journeyCandidate, journeyChannel } from "../support/run-config.js";
import { createSandbox, pollUntil, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type Host } from "../support/scripted-agent.js";
import { gitAsPerson, useGitIdentity } from "../support/situations.js";
import { withCurrentNames, type EffectiveRule, type RuleActivity } from "../support/state-checks.js";
import {
  compareRecords,
  keepRecord,
  KEPT_RULE,
  keptRuleBreaks,
  keptRuleDraft,
  layOutCorpus,
  packRuleFiles,
  PERSONAL_RERAIL_RULE,
  RERAIL_PACKS_ADDED,
  recordState,
  UNATTACHED_RULE,
  UPGRADE_FROM,
  upgradeCorpus,
  writePersonalRerailRule,
  type Difference,
  type RepositoryPack,
  type StateRecord,
} from "../support/upgrade-corpus.js";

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

/** The channel the candidate is on, which an update from an older release asks for: `next`, or `canary` for a canary's set. */
const CHANNEL = journeyChannel();

const UPDATES: Update[] = [
  { name: "from today's latest, with rerail update on stable once the registry's latest moves to the candidate", label: "latest-stable", set: cachedLatestSet, args: ["update"], promote: true, reviewed: true },
  ...Array.from({ length: UPGRADE_WINDOW_RELEASES }, (_, index): Update => ({
    name: `from rolling window release -${index + 1} before latest, with rerail update --channel ${CHANNEL}`,
    label: `rolling-${index + 1}-${CHANNEL}`,
    set: () => rollingSlotSet(index),
    args: ["update", "--channel", CHANNEL],
    promote: false,
    reviewed: false,
  })),
  // Floor release when older than the rolling window; skipped automatically if already inside the rolling slots above.
  { name: `from floor ${OLDER_RELEASE}, with rerail update --channel ${CHANNEL}`, label: `${OLDER_RELEASE.replaceAll(".", "")}-${CHANNEL}`, set: () => rollingSlotSet(UPGRADE_WINDOW_RELEASES), args: ["update", "--channel", CHANNEL], promote: false, reviewed: false },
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

  // A session breaks it once, and is steered: in the write's own turn, or at the next call when its check outlasts the
  // hooks' wait. A release before FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT may still be opening the new session's
  // rules at its first write (#623), so the session works on until they run before it breaks the rule.
  const api = daemonClient(rerail);
  const session = scriptedSession(rerail, "claude-code", "update-before");
  await session.start();
  if (predatesRelease(previous.core, FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT)) await untilRulesRun(api, session, "update-before");
  const broken = await session.write("src/debug.ts", BREAKS_RULE);
  const { steer, next } = await steerOfWrite(api, session, "update-before", "src/debug.ts", broken);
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

    // The update, on the path the case names: `latest`, which npm's `latest` now points at the candidate, or the
    // candidate's channel (`next`, or `canary` for a canary's set), which the registry points at the candidate too, so
    // the update installs the set under test though npm's tag has moved on (a run on an older canary).
    if (update.promote) installed().registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    else installed().registry.setTag(CHANNEL, { [CORE_PACKAGE]: candidate.core, ...candidate.packs });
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
    expect(status.stdout).toContain(`Channel: ${update.promote ? "latest" : CHANNEL}`);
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
// 1b. The update from the last 0.2 release, with a team's own packs, rules kept on this computer and settings
// ---------------------------------------------------------------------------------------------------------------------

/** Two set-ups, the update, the migrations and the teammate's update, each downloading a release and its packs. */
const TEAM_UPDATE_TIMEOUT_MS = 3_600_000;

/** What a person changes in the repository's settings on the dashboard: one owner, targets, values, and a folder. */
interface SettingChange {
  owner: "repository" | "checkout";
  targets: Array<{ kind: "rule" | "pack"; id: string }>;
  on?: boolean;
  mode?: "log" | "steer";
  folder?: string;
}

/**
 * The settings a person makes, chosen from the rules the dashboard lists so any corpus gets the same kinds: a rule of
 * the repository's packs off and another to Log, one its pack turns off turned on; a rule of a Rerail pack off and
 * another to Log; a whole pack off; a rule off in one folder alone; a rule to Log in this checkout alone.
 */
function settingChanges(rules: readonly EffectiveRule[], repositoryPacks: readonly RepositoryPack[]): SettingChange[] {
  const own = new Set(repositoryPacks.map((pack) => pack.id));
  const ofPack = (pack: (id: string) => boolean, on = true): string[] =>
    rules.filter((each) => each.source.kind === "pack" && pack(each.source.id) && each.on === on && each.folder === "").map((each) => each.rule.id).sort();
  const repositoryRules = ofPack((id) => own.has(id));
  const typescript = ofPack((id) => id === "typescript");
  const javascript = ofPack((id) => id === "javascript");
  const react = ofPack((id) => id === "react");
  const offInPack = ofPack((id) => own.has(id), false);
  const rule = (id: string | undefined): Array<{ kind: "rule"; id: string }> => (id === undefined ? [] : [{ kind: "rule", id }]);
  return [
    { owner: "repository" as const, targets: rule(repositoryRules[0]), on: false },
    { owner: "repository" as const, targets: rule(repositoryRules[1]), mode: "log" as const },
    { owner: "repository" as const, targets: rule(offInPack[0]), on: true },
    { owner: "repository" as const, targets: rule(typescript[0]), on: false },
    { owner: "repository" as const, targets: rule(typescript[1]), mode: "log" as const },
    { owner: "repository" as const, targets: [{ kind: "pack" as const, id: "python" }], on: false },
    { owner: "repository" as const, targets: rule(react[0]), on: false, folder: repositoryPacks[1]?.path.replace(/\/\.rerail$/u, "") ?? "" },
    { owner: "checkout" as const, targets: rule(javascript[0]), mode: "log" as const },
  ].filter((change) => change.targets.length > 0);
}

/** `rerail <args>`, which must exit 0; answers what it printed. */
async function ranOk(sandbox: Sandbox, args: string[], env?: NodeJS.ProcessEnv): Promise<string> {
  const ran = await sandbox.rerail(args, env === undefined ? {} : { env });
  expect(ran.status, `rerail ${args.join(" ")}\n${ran.stdout}\n${ran.stderr}`).toBe(0);
  return ran.stdout;
}

/**
 * Sets the start up on `previous` in `sandbox`, whose repository holds the corpus: set-up as a person accepting the
 * defaults, Rerail's packs added, and (`keepRules`) the rules a person keeps on this computer and the settings.
 */
async function teamStart(sandbox: Sandbox, previous: CandidateSet, repositoryPacks: readonly RepositoryPack[], keepRules: boolean): Promise<void> {
  sandbox.registry.setLatest({ [CORE_PACKAGE]: previous.core, ...previous.packs });
  await setUpRerail(sandbox, { version: previous.core, agents: ["claude-code"], global: true });
  await ranOk(sandbox, ["packs", "add", ...RERAIL_PACKS_ADDED]);
  if (!keepRules) return;

  // A rule kept on this computer and added to the repository, and one kept and added nowhere: on 0.2.6 and 0.2.7 a
  // rule enters the library by `rerail rules import`, and `rules add` of its tested draft adds it to the repository.
  await importToLibrary(sandbox, keptRuleDraft(UNATTACHED_RULE).rule as RuleDraft["rule"]);
  await importToLibrary(sandbox, keptRuleDraft(KEPT_RULE).rule as RuleDraft["rule"]);
  const draft = join(sandbox.root, "kept-rule.json");
  writeFileSync(draft, JSON.stringify(keptRuleDraft(KEPT_RULE), null, 2));
  await ranOk(sandbox, ["rules", "test", draft]);
  await ranOk(sandbox, ["rules", "add", draft]);
  // A `.rerail` rule kept on this computer, as personal rules (an experiment of 0.2.7) add one.
  const personal = writePersonalRerailRule(join(sandbox.root, "personal"));
  await ranOk(sandbox, ["rules", "add", personal], { RERAIL_EXPERIMENTAL_PERSONAL_RULES: "1" });
  // A person's copy of a By Rerail rule, kept on this computer: `rules show` prints it, the person puts it in Log.
  const original = await ranOk(sandbox, ["rules", "show", BY_RERAIL_COPIED]);
  const copy = join(sandbox.root, `${BY_RERAIL_COPIED}.rerail`);
  writeFileSync(copy, original.replace(/^\.mode steer$/mu, ".mode log"));
  await ranOk(sandbox, ["rules", "add", copy]);

  const api = daemonClient(sandbox);
  const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
  const repository = repositories[0]!.repositoryKey;
  // The daemon reads the repository packs' `.rerail` files in a child process: their rules are listed once read.
  const wanted = repositoryPacks.flatMap((pack) => pack.rules.map((rule) => rule.id));
  let rules: EffectiveRule[] = [];
  const read = await pollUntil(async () => {
    rules = (await api.get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository, checkout: realpathSync(sandbox.repo) })).rules;
    return wanted.every((id) => rules.some((each) => each.rule.id === id));
  }, describeDeadlineMs(sandbox.env("person")) + 30_000);
  expect(read, `the repository packs' rules listed: ${wanted.filter((id) => !rules.some((each) => each.rule.id === id)).join(", ")} missing`).toBe(true);
  const changes = settingChanges(rules, repositoryPacks);
  // Every kind of setting but turning on a rule its pack turns off, which a corpus whose packs turn none off has not.
  expect(changes.length, "a rule for every kind of setting").toBeGreaterThanOrEqual(7);
  for (const { owner, targets, on, mode, folder } of changes) {
    await api.put("/api/repository/settings", { repository, ...(owner === "checkout" ? { checkout: realpathSync(sandbox.repo) } : {}), ...(folder === undefined ? {} : { folder }), owner, targets, on, mode });
  }
}

/** The By Rerail rule the person keeps a copy of: one of the javascript pack's, written in `.rerail`. */
const BY_RERAIL_COPIED = "eslint-no-debugger";

/**
 * Compare unchanged behavior, not release versions or a mechanical source projection's derived hash. Target APIs
 * expose converted `.rerail` source; actual 0.2.7 `rules show` separately proves the original authored bytes survive.
 * Only the known engine stamp and retired guests-off default normalize; all other source and rule fields compare.
 */
function keptOf(record: StateRecord): Omit<StateRecord, "version" | "packs" | "packsList"> & { packs: string[] } {
  const { version: _version, packs, packsList: _packsList, ...kept } = record;
  const library = Object.fromEntries(Object.entries(kept.library).map(([id, value]) => {
    const document = value as { kind?: string; rule?: { source?: string; [key: string]: unknown }; payloadHash?: string; [key: string]: unknown };
    if (document.kind !== "rerail" || typeof document.rule?.source !== "string") return [id, value];
    const { payloadHash: _derivedHash, ...entry } = document;
    const source = document.rule.source.replace(/^\.engine "0\.3\.0"\r?\n/gmu, "").replace(/^\.guests off\r?\n/gmu, "");
    return [id, { ...entry, rule: { ...document.rule, source } }];
  }));
  return { ...kept, library, packs: Object.keys(packs) };
}

/** The repository's bytes and links, including ignored files but not Git's own changing index and metadata. */
function repositoryFiles(sandbox: Sandbox): Map<string, string> {
  return fileHashes(readdirSync(sandbox.repo).filter((name) => name !== ".git").map((name) => join(sandbox.repo, name)));
}

/**
 * `rerail update` in `sandbox` once the registry's `latest` is the candidate, as on promotion: it exits 0 and writes
 * nothing in the repository (tracked, untracked or ignored); a hook of the person's coding agent then starts the
 * candidate's daemon. What the update printed is kept as `<name>-update`.
 */
async function updateTo(sandbox: Sandbox, candidate: CandidateSet, name: string): Promise<void> {
  const treeBefore = repositoryFiles(sandbox);
  sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
  const updated = await sandbox.rerail(["update"], { env: AUTOSTART_ALLOWED });
  keepRecord(sandbox, `${name}-update`, { status: updated.status, stdout: updated.stdout, stderr: updated.stderr });
  expect(updated.status, `${updated.stdout}\n${updated.stderr}`).toBe(0);
  expect(repositoryFiles(sandbox), "rerail update writes nothing in the repository").toEqual(treeBefore);
  const session = scriptedSession(personsAgent(sandbox), "claude-code", `${name}-after-update-start`);
  await session.start();
  await session.stop();
  await assertCandidateInstalled(sandbox, candidate.core);
}

/** The standalone syntax command gets a tiny synthetic sibling checkout, never another run over an external corpus. */
async function migrateRuleSyntax(sandbox: Sandbox): Promise<void> {
  const root = join(sandbox.root, "syntax-command");
  const folder = join(root, ".rerail", "rules");
  mkdirSync(folder, { recursive: true });
  gitAsPerson(sandbox, ["-C", root, "init", "-q"]);
  const file = join(folder, "sleep.rerail");
  const original = readFileSync(join(sandbox.root, "personal", `${PERSONAL_RERAIL_RULE.id}.rerail`), "utf8");
  writeFileSync(file, original);
  const records: Record<string, unknown> = {};
  for (const mode of ["--dry-run", "--apply", "--check"]) {
    const command = ["rules", "migrate", mode, "--repository-files", "--repo", root, "--json"];
    const ran = await sandbox.rerail(command);
    records[mode] = ran;
    keepRecord(sandbox, "standalone-rule-syntax-migration", records);
    expect(ran.status, `${command.join(" ")}\n${ran.stdout}\n${ran.stderr}`).toBe(0);
    const report = JSON.parse(ran.stdout) as { refused: unknown[]; pending: boolean; steps: Array<{ step: string; items: Array<{ from: string; outcome: string }> }> };
    expect(report.refused).toEqual([]);
    expect(report.steps.map(step => step.step), "the syntax command touches no other migration step").toEqual(["rule-syntax"]);
    if (mode === "--dry-run") {
      expect(report.steps[0]!.items).toContainEqual(expect.objectContaining({ from: ".rerail/rules/sleep.rerail", outcome: "rewrite" }));
      expect(readFileSync(file, "utf8"), "planning keeps the authored legacy file").toBe(original);
    } else {
      expect(report.pending, "apply completes, and --check sees no remaining syntax work").toBe(false);
      expect(readFileSync(file, "utf8")).not.toContain(".guests off");
    }
  }
  const tested = await sandbox.rerail(["rules", "test", file, "--json"]);
  records.tests = tested;
  keepRecord(sandbox, "standalone-rule-syntax-migration", records);
  expect(tested.status, `${tested.stdout}\n${tested.stderr}`).toBe(0);
  expect(JSON.parse(tested.stdout)).toMatchObject({ valid: true, tests: [
    { test: "caught_sleep", status: "pass", findings: ['SleepCall at "src/wait.ts":1'] },
    { test: "passes_event", status: "pass", findings: [] },
  ] });
}

/**
 * Plans and applies the candidate's migrations through its installed CLI, retaining both reports. Planning never
 * writes repository files; applying without the team's consent never writes them either. Custom rules stay personal:
 * sharing one with the team is a separate choice, not part of upgrading the repository's packs and configuration.
 */
async function migrate(sandbox: Sandbox, args: string[], name: string): Promise<void> {
  const kept: Record<string, unknown> = {};
  const before = repositoryFiles(sandbox);
  for (const mode of ["--dry-run", "--apply"]) {
    const command = ["migrate", mode, "--json", ...args];
    const ran = await sandbox.rerail(command);
    kept[command.join(" ")] = { status: ran.status, stdout: ran.stdout, stderr: ran.stderr };
    keepRecord(sandbox, `${name}-migration`, kept);
    expect(ran.status, `${command.join(" ")}\n${ran.stdout}\n${ran.stderr}`).toBe(0);
    const document = JSON.parse(ran.stdout) as { schema: string; refused: unknown[]; steps: Array<{ stopped: string | null; converged: boolean | null }> };
    expect(document.schema).toBe("rerail.migrate/1");
    expect(document.refused, "no rule or setting is refused").toEqual([]);
    expect(document.steps.filter((step) => step.stopped !== null || step.converged === false), "every applied step finishes").toEqual([]);
    if (mode === "--dry-run" || !args.includes("--repository-files")) {
      expect(repositoryFiles(sandbox), `${command.join(" ")} writes no repository file`).toEqual(before);
    }
  }
  const checked = await sandbox.rerail(["config", "check", "--json"]);
  kept.checkAfter = { status: checked.status, stdout: checked.stdout, stderr: checked.stderr };
  kept.changed = gitAsPerson(sandbox, ["status", "--porcelain", "--untracked-files=all"]);
  const pending = await daemonClient(sandbox).get<{ checkoutPath: string; pending: Array<{ step: string; scope: string }> }>("/api/migrations", { checkout: realpathSync(sandbox.repo) });
  kept.pending = pending;
  expect(realpathSync(pending.checkoutPath), "the migration endpoint describes the requested checkout").toBe(realpathSync(sandbox.repo));
  expect(pending.pending.filter(item => item.step === "configuration").map(item => item.scope), "the API tracks the legacy configuration before and after the explicit move")
    .toEqual(existsSync(join(sandbox.repo, ".rerail", "packs.json")) ? ["repository"] : []);
  keepRecord(sandbox, `${name}-migration`, kept);
  expect(checked.status, `${checked.stdout}\n${checked.stderr}`).toBe(0);
  expect(JSON.parse(checked.stdout)).toMatchObject({ valid: true });
}

describe(`1b. update from ${UPGRADE_FROM} with a team's own packs, rules kept on this computer and settings`, () => {
  const sandboxes: Sandbox[] = [];
  let failed = false;

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    for (const sandbox of sandboxes) {
      await sandbox.rerail(["daemon", "stop"]);
      if (failed) console.error(`the team update failed; its sandbox is kept at ${sandbox.root}`);
      await sandbox.close({ keepFiles: failed });
    }
  }, 120_000);

  /**
   * One person (A) and a teammate (B) share the repository, both on the last 0.2 release. A updates, and everything A
   * had reads the same: the repository's packs and their rules' tests, a scan's findings, the rules kept on this
   * computer, every setting, the steers. B stays on 0.2.7 while A migrates this computer; after B updates too, A
   * explicitly migrates the repository's files and pushes the commit, and B pulls it without losing any rule.
   */
  it("keeps the team's packs, the kept rules, the settings and the findings, and writes nothing in the repository", async (context) => {
    const candidate = await journeyCandidate();
    if (predatesRelease(candidate.core, FIRST_CORE_WITH_UPGRADE_MIGRATIONS)) context.skip("the consented upgrade migrations are not in this release");
    failed = true;
    const previous = await resolveSetFittingCore(UPGRADE_FROM);
    const corpus = upgradeCorpus();

    const a = await createSandbox({ name: "team-update-a", repo: "empty", rerailHome: "default", contentStore: "default" });
    sandboxes.push(a);
    useGitIdentity(a);
    const repositoryPacks = layOutCorpus(a, corpus);
    const remote = join(a.root, "team.git");
    gitAsPerson(a, ["clone", "--bare", "-q", a.repo, remote]);
    gitAsPerson(a, ["remote", "add", "origin", remote]);
    gitAsPerson(a, ["push", "-qu", "origin", "HEAD"]);
    const files = packRuleFiles(repositoryPacks);
    expect(files.length, "the corpus has repository rule files").toBeGreaterThan(0);
    const breaks = keptRuleBreaks();
    const rules = repositoryPacks.flatMap((pack) => pack.rules.map((rule) => rule.id));
    await teamStart(a, previous, repositoryPacks, true);
    const before = await recordState(a, { files, breaks, sessionId: "team-before", rules });
    keepRecord(a, "a-before", before);
    expect(Object.keys(before.library).sort(), "attached, unattached, personal and edited-copy rules all exist").toEqual(
      [KEPT_RULE.id, UNATTACHED_RULE.id, PERSONAL_RERAIL_RULE.id, `${BY_RERAIL_COPIED}-copy`].sort(),
    );
    for (const id of [KEPT_RULE.id, PERSONAL_RERAIL_RULE.id]) expect(Object.values(before.steered).flat(), `${id} steers on the old release`).toContain(id);

    // The teammate clones the repository and sets the same release up.
    const b = await createSandbox({ name: "team-update-b", cloneOf: remote, rerailHome: "default", contentStore: "default" });
    sandboxes.push(b);
    useGitIdentity(b);
    await teamStart(b, previous, repositoryPacks, false);
    const bBefore = await recordState(b, { files, breaks: {}, sessionId: "team-b-before", rules });
    keepRecord(b, "b-before", bBefore);

    // An external corpus supplies its known totals; the committed corpus has 16 tests and 5 findings. Equality
    // after an upgrade is no proof if both observations started empty or failed.
    const external = (process.env.RERAIL_JOURNEY_UPGRADE_CORPUS ?? "") !== "";
    const expectedTests = Number(process.env.RERAIL_JOURNEY_UPGRADE_EXPECTED_TESTS ?? (external ? NaN : 16));
    const expectedFindings = Number(process.env.RERAIL_JOURNEY_UPGRADE_EXPECTED_FINDINGS ?? (external ? NaN : 5));
    expect(Number.isSafeInteger(expectedTests) && expectedTests > 0, "set RERAIL_JOURNEY_UPGRADE_EXPECTED_TESTS for an external corpus").toBe(true);
    expect(Number.isSafeInteger(expectedFindings) && expectedFindings > 0, "set RERAIL_JOURNEY_UPGRADE_EXPECTED_FINDINGS for an external corpus").toBe(true);
    for (const [who, record] of [["a", before], ["b", bBefore]] as const) {
      expect(record.ruleTestErrors, `${who}: every rule file's tests run on 0.2.7`).toEqual({});
      const tested = Object.values(record.ruleTests).flat();
      expect(tested, `${who}: the known number of test blocks ran`).toHaveLength(expectedTests);
      expect(tested.filter((test) => test.status !== "pass"), `${who}: all baseline rule tests pass`).toEqual([]);
      const listed = new Set(Object.values(record.rules).map((rule) => rule.id));
      for (const id of rules) expect(listed.has(id), `${who}: repository rule ${id} is listed`).toBe(true);
      expect(record.scan.status, `${who}: the baseline scan completes`).toBe("completed");
      expect(record.scan.findings, `${who}: the baseline scan finds the known violations`).toHaveLength(expectedFindings);
      expect(record.scan.rules.length, `${who}: the baseline scan runs rules`).toBeGreaterThan(0);
      for (const id of RERAIL_PACKS_ADDED) expect(record.packs, `${who}: the chosen Rerail pack ${id} is installed`).toHaveProperty(id);
    }

    /** The record of `sandbox` now, kept as `<name>`, and its differences from `base`, kept as `<name>-diff`. */
    const phase = async (sandbox: Sandbox, name: string, base: StateRecord, phaseBreaks: Record<string, string>): Promise<Difference[]> => {
      const record = await recordState(sandbox, { files, breaks: phaseBreaks, sessionId: name, rules });
      keepRecord(sandbox, name, record);
      const diff = compareRecords(keptOf(base), keptOf(record));
      keepRecord(sandbox, `${name}-diff`, diff);
      return diff;
    };

    // A updates. `rerail update` writes nothing in the repository, tracked, untracked or ignored, and A's daemon is
    // the candidate's once a hook of A's coding agent starts it. Then the steps `rerail migrate` runs on this computer.
    await updateTo(a, candidate, "a");
    expect.soft(await phase(a, "a-after-update", before, breaks), "what the person had reads the same after the update").toEqual([]);
    await migrate(a, [], "a-machine");
    expect.soft(await phase(a, "a-after-machine-migration", before, breaks), "what the person had reads the same after the migration of this computer").toEqual([]);

    // The target must execute a real conversion, not just an engine-header stamp: raw `.guests off` is retired.
    // Its canonical file runs on the target; an actual 0.2.7 reader of the same database still gets the authored bytes.
    const rawPersonal = join(a.root, "personal", `${PERSONAL_RERAIL_RULE.id}.rerail`);
    const rawTarget = await a.rerail(["rules", "test", rawPersonal, "--json"]);
    keepRecord(a, "a-personal-raw-target-tests", rawTarget);
    expect(rawTarget.status, `${rawTarget.stdout}\n${rawTarget.stderr}`).toBe(1);
    expect(JSON.parse(rawTarget.stdout)).toMatchObject({ valid: false, error: expect.stringContaining(".guests off: retired") });
    const canonicalFolder = join(a.rerailHome, "rules");
    const canonical = readdirSync(canonicalFolder).filter((name) => name.endsWith(".rerail"))
      .map((name) => join(canonicalFolder, name))
      .find((path) => readFileSync(path, "utf8").includes(`.policy "${PERSONAL_RERAIL_RULE.id}"`));
    expect(canonical, "the personal rule has a canonical filesystem source").toBeDefined();
    expect(readFileSync(canonical!, "utf8")).not.toContain(".guests off");
    const projected = await a.rerail(["rules", "test", canonical!, "--json"]);
    keepRecord(a, "a-personal-canonical-tests", projected);
    expect(projected.status, `${projected.stdout}\n${projected.stderr}`).toBe(0);

    const oldCli = join(a.rerailHome, "versions", UPGRADE_FROM, "node_modules", "@neralabs", "rerail", "dist", "cli", "cli.js");
    const oldRead = await runProgram(process.execPath, [oldCli, "rules", "show", PERSONAL_RERAIL_RULE.id], { cwd: a.repo, env: a.env("person"), timeoutMs: 60_000 });
    keepRecord(a, "a-personal-old-reader", oldRead);
    expect(oldRead.status, `${oldRead.stdout}\n${oldRead.stderr}`).toBe(0);
    expect(oldRead.stdout.trim()).toBe(readFileSync(rawPersonal, "utf8").trim());
    const oldCopy = join(a.root, "personal", "old-reader.rerail");
    writeFileSync(oldCopy, oldRead.stdout);
    const oldTest = await runProgram(process.execPath, [oldCli, "rules", "test", oldCopy, "--json"], { cwd: a.repo, env: a.env("person"), timeoutMs: 60_000 });
    keepRecord(a, "a-personal-old-reader-tests", oldTest);
    expect(oldTest.status, `${oldTest.stdout}\n${oldTest.stderr}`).toBe(0);
    for (const result of [projected, oldTest]) {
      expect(JSON.parse(result.stdout)).toMatchObject({ valid: true, tests: [
        { test: "caught_sleep", status: "pass", findings: ['SleepCall at "src/wait.ts":1'] },
        { test: "passes_event", status: "pass", findings: [] },
      ] });
    }

    await migrateRuleSyntax(a);

    // Neither the machine migration nor a direct configuration migration without consent may strand a 0.2.7 scanner.
    const beforeConsent = repositoryFiles(a);
    const unconfirmed = await a.rerail(["config", "migrate"]);
    keepRecord(a, "a-unconfirmed-config-migration", unconfirmed);
    expect(unconfirmed.status, `${unconfirmed.stdout}\n${unconfirmed.stderr}`).toBe(1);
    expect(`${unconfirmed.stdout}\n${unconfirmed.stderr}`).toContain("--every-scanner-updated");
    expect(repositoryFiles(a), "configuration migration needs explicit all-scanners consent").toEqual(beforeConsent);
    gitAsPerson(b, ["pull", "-q", "--no-rebase"]);
    expect.soft(await phase(b, "b-still-old", bBefore, {}), "the teammate on 0.2.7 still runs the unchanged repository").toEqual([]);

    // Everyone updates before any shared file changes. Personal rules are not implicitly shared with the team.
    await updateTo(b, candidate, "b");
    await migrate(b, [], "b-machine");
    expect.soft(await phase(b, "b-after-update", bBefore, {}), "the teammate's rules read the same after their update").toEqual([]);

    await migrate(a, ["--repository-files", "--only", "repository-packs,rule-syntax,configuration"], "a-repository");
    expect(existsSync(join(a.repo, ".rerail", "packs.json")), "legacy configuration moved only after both scanners updated").toBe(false);
    expect(existsSync(join(a.repo, ".rerail", "rerail.json")), "the migrated configuration exists").toBe(true);
    gitAsPerson(a, ["add", "-A"]);
    gitAsPerson(a, ["commit", "-q", "-m", "Rerail: migrate the repository's files"]);
    gitAsPerson(a, ["push", "-q", "origin", "HEAD"]);
    expect.soft(await phase(a, "a-after-repository-migration", before, breaks), "what the person had reads the same after the repository's migration").toEqual([]);

    gitAsPerson(b, ["pull", "-q", "--no-rebase"]);
    expect.soft(await phase(b, "b-after-pull", bBefore, {}), "the updated teammate keeps the repository's rules after pulling the migration").toEqual([]);
    failed = false;
  }, TEAM_UPDATE_TIMEOUT_MS);
});

// ---------------------------------------------------------------------------------------------------------------------
// 2. Leaving: uninstall keeping the data, set Rerail up again, then remove everything
// ---------------------------------------------------------------------------------------------------------------------

const HOSTS: Host[] = ["claude-code", "codex", "cursor"];
const RULE: CreatedRule = { id: "local:journey-uninstall-call", marker: "uninstallCall", mode: "steer" };
const BEFORE_SESSION = "uninstall-before";
const AFTER_SESSION = "uninstall-after";

/** The rules and history the uninstall keeps and the full removal deletes: the created rule, a session of it and its steered violation. */
interface Kept {
  candidate: string;
  repositoryKey: string;
}

/**
 * A sandbox with the candidate set up in every coding agent, the Rerail home where a person has it (`~/.rerail`), a
 * created rule kept on this computer, and a session that broke it and was steered.
 */
async function sandboxWithData(name: string): Promise<{ sandbox: Sandbox; kept: Kept }> {
  const candidate = await journeyCandidate();
  const sandbox = await createSandbox({ name, rerailHome: "default" });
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
 * Runs the removal the installed `/rerail-uninstall` file tells the agent to run for the answer the person gives: the
 * file's command line with exactly `args`. Fails when the file has no such line. Recorded as `step`'s command, and kept
 * under the sandbox's artifacts as `<label>.txt`.
 */
async function removeAsAgentDoes(sandbox: Sandbox, args: string[], step: StepContext, label: string): Promise<{ stdout: string; stderr: string }> {
  const forms = installedInvocations(sandbox.home, "claude-code", "rerail-uninstall", BEFORE_SESSION);
  const form = forms.find((each) => each.length === args.length && args.every((word, index) => each[index] === word));
  expect(form, `the installed rerail-uninstall file runs rerail ${args.join(" ")}; its commands: ${forms.map((each) => each.join(" ")).join(" | ")}`).toBeDefined();
  const removed = await step.typed(() => sandbox.rerail(form!, { actor: { agent: "claude-code", sessionId: BEFORE_SESSION } }));
  step.text(removed.stdout);
  mkdirSync(join(sandbox.root, "artifacts"), { recursive: true });
  writeFileSync(join(sandbox.root, "artifacts", `${label}.txt`), `${removed.stdout}\n--- stderr ---\n${removed.stderr}`);
  expect(removed.status, `rerail ${args.join(" ")}\n${removed.stdout}\n${removed.stderr}`).toBe(0);
  return removed;
}

/**
 * `printed`, line by line, is `expected`: each a line as printed, or a pattern for one whose words vary, such as the
 * time in a `.bak` copy's name. A pattern that matches its line reads as that line, so a failure diffs only the lines
 * that differ.
 */
function expectPrinted(printed: string, expected: ReadonlyArray<string | RegExp>, what: string): void {
  const lines = printed.replace(/\n$/u, "").split("\n");
  const read = expected.map((each, index) => (typeof each === "string" || !each.test(lines[index] ?? "") ? String(each) : lines[index]!));
  expect(lines, `${what}, printed:\n${printed}`).toEqual(read);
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
  return running(pid);
}

/** Whether the file `path` holds the text "rerail", in any case; a folder or a file over 4 MB holds none. */
function contentMentionsRerail(path: string): boolean {
  const stat = lstatSync(path);
  return !stat.isDirectory() && stat.size < 4_000_000 && /rerail/iu.test(readFileSync(path, "utf8"));
}

/** Whether the file or folder `path` under `home` has Rerail in its name or, for a file, its content. */
function mentionsRerail(path: string, home: string): boolean {
  return /rerail/iu.test(path.slice(home.length)) || contentMentionsRerail(path);
}

/** What the removal's output is made of, read from the sandbox just before the removal runs. */
interface BeforeRemoval {
  /** The slash commands set-up registered for each coding agent, in the order the removal names them. */
  commands: Record<Host, string[]>;
  /** The Rerail home's entries, without those the removal takes out before it deletes the data ({@link GONE_FIRST}). */
  homeEntries: string[];
  /** The content store's files: the store and each file named after it. */
  contentStore: string[];
  /** The cache folder an earlier release kept on Windows (`~\.cache\rerail`), when there is one: the removal takes it too. */
  legacyCache: string | undefined;
}

/**
 * What the removal takes out of the Rerail home before it deletes the data, naming none of it: the daemon's state file
 * and the databases' WAL sidecars, which the daemon's stop removes, and the record of the launcher on PATH, which goes
 * with the launcher's PATH line.
 */
const GONE_FIRST = /^(?:daemon\.json|launcher-path\.json|.+\.sqlite-(?:wal|shm))$/u;

/** A database of the Rerail home, which the removal that deletes the data deletes: `harness.sqlite`, `rerail.sqlite`, and each named after one. */
const HOME_DATABASE = /^(?:rerail|harness)\.sqlite/u;

/** The content store the sandbox gives the candidate (`RERAIL_CONTENT_STORE_PATH`, `createSandbox`'s default). */
const contentStorePath = (sandbox: Sandbox): string => join(sandbox.root, "content-store");

function beforeRemoval(sandbox: Sandbox): BeforeRemoval {
  const commands = Object.fromEntries(HOSTS.map((host) => [host, slashCommands().filter((name) => candidateSlashCommands(sandbox, host).includes(name))])) as Record<Host, string[]>;
  const store = contentStorePath(sandbox);
  const legacyCache = join(sandbox.home, ".cache", "rerail");
  return {
    commands,
    homeEntries: readdirSync(sandbox.rerailHome).filter((entry) => !GONE_FIRST.test(entry)).sort(),
    contentStore: readdirSync(sandbox.root).filter((entry) => entry.startsWith("content-store")).map((entry) => join(sandbox.root, entry)),
    legacyCache: process.platform === "win32" && existsSync(legacyCache) ? legacyCache : undefined,
  };
}

/** The command the removal prints to delete `path`, in the shell of this platform's terminal. */
function deleteCommand(path: string): string {
  return process.platform === "win32" ? `Remove-Item -LiteralPath '${path.replace(/['\u2018-\u201b]/gu, "$&$&")}' -Recurse -Force` : commandLine("posix", ["rm", "-rf", path]);
}

/** A pattern for one line of text, `text` read as it is. */
function literal(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
}

/** How both removals start: Rerail out of each coding agent, row by row as the registration report prints them, and the daemon stopped. */
function removedFromAgents(sandbox: Sandbox, { commands }: BeforeRemoval): string[] {
  const row = (host: string, status: string, path: string, detail: string): string => `  ${host.padEnd(11)} ${status.padEnd(12)} ${path}  (${detail})`;
  const home = sandbox.home;
  return [
    `Removing Rerail from coding agents for ${join(sandbox.rerailHome, "current")}`,
    row("omp", "skipped", join(home, ".omp", "agent"), "config directory not found"),
    row("pi", "skipped", join(home, ".pi", "agent"), "config directory not found"),
    row("claude-code", "updated", join(home, ".claude", "settings.json"), "remove rerail hooks and data denies and restore the Claude Code status line"),
    ...commands["claude-code"].map((name) => row("claude-code", "updated", join(home, ".claude", "commands", `${name}.md`), `remove the /${name} command`)),
    row("codex", "updated", join(home, ".codex", "hooks.json"), "remove rerail hooks from Codex settings"),
    ...commands.codex.map((name) => row("codex", "updated", join(home, ".codex", "skills", name, "SKILL.md"), `remove the $${name} skill`)),
    row("cursor", "updated", join(home, ".cursor", "hooks.json"), "remove rerail hooks from Cursor hooks.json"),
    ...commands.cursor.map((name) => row("cursor", "updated", join(home, ".cursor", "commands", `${name}.md`), `remove the /${name} command`)),
    "  note: Harness sessions pick up registration changes when they next start.",
    "Stopped the Rerail daemon.",
  ];
}

/** The installation's entries in the Rerail home, in the order the removal takes them out, each with what it is. */
const INSTALLATION: ReadonlyArray<readonly [string, string]> = [
  ["current", "the active version's link"],
  ["bin", "the rerail command"],
  ["versions", "the installed versions"],
  ["update-state.json", "the record of the installed versions"],
  ["packs", "the installed rule packs"],
  ["kernels", "the installed GPU kernels"],
  ["claude-status-lines", "the Claude Code status lines"],
];

/**
 * The installation removed, as both removals print it: the entries there were, then the cache, wherever this platform
 * keeps it, and on Windows the cache folder an earlier release kept, when there is one.
 */
function removedInstallation(sandbox: Sandbox, { homeEntries, legacyCache }: BeforeRemoval): Array<string | RegExp> {
  return [
    ...INSTALLATION.filter(([name]) => homeEntries.includes(name)).map(([name, what]) => `Removed ${join(sandbox.rerailHome, name)} (${what}).`),
    /^Removed .+ \(the cache\)\.$/u,
    ...(legacyCache === undefined ? [] : [`Removed ${legacyCache} (the cache an earlier release kept).`]),
  ];
}

/**
 * The output of the uninstall that keeps the data. Its last lines name every entry left in the Rerail home, which is
 * read once the removal is done, and the two commands that give the data back or delete it.
 */
function keptDataOutput(sandbox: Sandbox, before: BeforeRemoval): Array<string | RegExp> {
  const left = readdirSync(sandbox.rerailHome).sort();
  const databases = left.filter((entry) => entry.startsWith("rerail.sqlite"));
  return [
    ...removedFromAgents(sandbox, before),
    ...removedInstallation(sandbox, before),
    `Kept your data in ${sandbox.rerailHome}:`,
    `  ${databases.join(", ")}: the rules kept on this computer and every repository's history`,
    `  ${left.filter((entry) => !databases.includes(entry)).join(", ")}: Rerail's settings, logs and records`,
    "Each repository's session ledgers stay in its .rerail/sessions folder.",
    "To get your data back, set Rerail up again: npx @neralabs/rerail setup",
    "To delete it instead: npx @neralabs/rerail install --remove --delete-data",
  ];
}

/**
 * The output of the uninstall that removes everything: what it deleted, each with what it is, then each `.bak` copy of
 * a coding agent's configuration it kept, with the command that deletes it. The copies are read once the removal is
 * done, since it may make one of its own.
 */
function removedEverythingOutput(sandbox: Sandbox, before: BeforeRemoval): Array<string | RegExp> {
  const { rerailHome, repo } = sandbox;
  const [store, ...storeFiles] = [contentStorePath(sandbox), ...before.contentStore.filter((path) => path !== contentStorePath(sandbox))];
  // The Rerail home's databases, in name order: the coding agents' recovery records, and the Rerail database with the
  // databases named after it (`rerail.sqlite.analysis-stores.sqlite`, the registry of its analysis stores, among them).
  const databases = before.homeEntries.filter((entry) => HOME_DATABASE.test(entry));
  const installation = new Set(INSTALLATION.map(([name]) => name));
  const settings = before.homeEntries.filter((entry) => !installation.has(entry) && !databases.includes(entry));
  const copies = [".claude", ".codex", ".cursor"].flatMap((folder) => walk(join(sandbox.home, folder))).filter((path) => path.endsWith(".bak")).sort();
  return [
    ...removedFromAgents(sandbox, before),
    // Rerail records a checkout by its real path: under macOS's /var/folders, its /private/var one.
    `Deleted ${join(realpathSync(repo), ".rerail", "sessions")} (the session ledgers of ${realpathSync(repo)}).`,
    `Deleted ${store} (the content cache).`,
    // The store's WAL, shared memory and lock files, in the order the removal finds them.
    ...storeFiles.map(() => new RegExp(`^Deleted ${literal(store)}\\S+ \\(the content cache\\)\\.$`, "u")),
    ...databases.map((name) => `Deleted ${join(rerailHome, name)} (${name.startsWith("harness.") ? "the coding agents' recovery records" : "rules and every repository's history"}).`),
    ...removedInstallation(sandbox, before),
    ...settings.map((entry) => `Deleted ${join(rerailHome, entry)} (Rerail's settings, logs and records).`),
    `Deleted ${rerailHome} (the Rerail home).`,
    `Session ledgers in a checkout Rerail never recorded are not found. Delete each checkout's with: ${deleteCommand(join("<checkout>", ".rerail", "sessions"))}`,
    ...copies.map((copy) => `Kept ${copy} (a copy of ${copy.replace(/\.[^.]+\.[^.]+\.bak$/u, "")} from before Rerail changed it). Delete it with: ${deleteCommand(copy)}`),
  ];
}

describe("2. uninstall keeping the data, set Rerail up again, then remove everything", () => {
  const name = "update-and-leave-uninstall";
  let kept: Kept | undefined;
  let failed = false;
  /**
   * Why the candidate's uninstall is not tested keeping the data, nor its output line by line: it predates the question
   * this part answers. Its full removal is still checked to leave nothing of Rerail.
   */
  let predates: string | undefined;
  /** Skips a step of the uninstall that keeps the data, for a candidate older than it. */
  const keepingTheData = (context: { skip: (note?: string) => void }): void => {
    if (predates !== undefined) context.skip(predates);
  };

  const installed = (): Sandbox => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  beforeAll(async () => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_ASKING_TO_KEEP_OR_REMOVE_DATA)) {
      predates = `${core} predates ${FIRST_CORE_ASKING_TO_KEEP_OR_REMOVE_DATA}, whose uninstall asks whether to keep the data or remove everything`;
    }
    failed = true;
    const made = await sandboxWithData(name);
    machines.set(name, made.sandbox);
    kept = made.kept;
    reviewedCore = kept.candidate;
    failed = false;
  }, SETUP_TIMEOUT_MS);

  // Each step builds on the one before: once one fails, the rest are skipped rather than failing for it.
  beforeEach((context) => {
    if (failed) context.skip();
  });

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    const sandbox = machines.get(name);
    if (sandbox === undefined) return;
    // The full removal took the launcher with it; a daemon left by a step that failed is stopped by the installed one.
    if (existsSync(join(sandbox.rerailHome, "current"))) await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`${name} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 240_000);

  it("uninstalls keeping the data, as the person answers /rerail-uninstall, and says where it is and what brings it back", async (context) => {
    keepingTheData(context);
    const rerail = installed();
    expect(commandFilesOf(rerail).filter(existsSync), "the command files set-up registered").not.toEqual([]);
    await review.step("remove", async (step) => {
      const before = beforeRemoval(rerail);
      const removed = await removeAsAgentDoes(rerail, ["install", "--remove", "--keep-data"], step, "uninstall-keep-data");
      expectPrinted(removed.stdout, keptDataOutput(rerail, before), "the uninstall that keeps the data");

      expect(commandFilesOf(rerail).filter(existsSync), "command files left in the coding agents").toEqual([]);
      for (const left of ["current", "versions", "bin"]) expect(existsSync(join(rerail.rerailHome, left)), `${left} in the Rerail home`).toBe(false);
      expect(daemonRuns(rerail), "the daemon").toBe(false);
      // The data is where the output says, and nowhere else: no backup folder.
      expect(existsSync(join(rerail.rerailHome, "rerail.sqlite")), "rerail.sqlite in the Rerail home").toBe(true);
      expect(readdirSync(rerail.home).filter((entry) => entry.startsWith(".rerail-clean-")), "backups in the home").toEqual([]);
    });
  }, 300_000);

  it("is set up again with the command the uninstall named", async (context) => {
    keepingTheData(context);
    const rerail = installed();
    // Only set-up's run is a step: its questions are first-day's.
    await reviewedSetUp(review, { install: "set-up-again", answers: {} }, (progress) => setUpRerail(rerail, { version: kept!.candidate, agents: HOSTS, progress }));
    expect(commandFilesOf(rerail).filter(existsSync).length, "command files after set-up").toBeGreaterThan(0);
  }, 900_000);

  it("has the rules and history back, as the uninstall said", async (context) => {
    keepingTheData(context);
    const rerail = installed();
    const api = daemonClient(rerail);
    await review.step("restored", async () => {
      const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
      expect(repositories.map((each) => each.repositoryKey), "the repository").toEqual([kept!.repositoryKey]);
      const { rules } = await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules");
      expect(rules.map((each) => each.rule?.id ?? each.id), "the rules kept on this computer").toContain(RULE.id);
      const shown = await rerail.rerail(["rules", "show", RULE.id]);
      expect(shown.status, `${shown.stdout}\n${shown.stderr}`).toBe(0);
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions", { limit: "200" });
      expect(sessions.map((each) => each.sessionId), "the sessions").toContain(BEFORE_SESSION);
      const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId: BEFORE_SESSION, ruleId: RULE.id, since: "0", limit: "200" });
      expect(violations.map((each) => each.logged), "the session's own steered findings of the rule").toEqual([false]);
    });
  }, 300_000);

  it("steers a new session by the rule it kept", async (context) => {
    keepingTheData(context);
    const rerail = installed();
    const api = daemonClient(rerail);
    const session = scriptedSession(rerail, "claude-code", AFTER_SESSION);
    await review.step("reinstalled-session", (step) => step.sessionEvent(session, () => session.start()));
    try {
      // Another file than the first session broke: the same text again in the same file is no edit to check.
      const file = { path: `src/${RULE.marker}Again.ts`, text: breakingFile(RULE).text };
      await review.step("reinstalled-steered", async (step) => {
        const broken = await step.agentCall(session, () => session.write(file.path, file.text));
        await auditSettled(api, AFTER_SESSION);
        const fixed = await session.write(file.path, "current();\n");
        await auditSettled(api, AFTER_SESSION);
        // The steer comes in the edit's turn, or in the next when the first audit of a daemon that just started outlasts the hook's wait.
        const steer = steerFor(file.path, broken, fixed);
        if (steerFor(file.path, broken) === undefined && steer !== undefined) step.steer("late");
        expect(steer, `${RULE.id} steers:\n${broken.output}\n${fixed.output}`).toBeDefined();
        expect(steer!.text).toContain(RULE.id);
      });
      const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId: AFTER_SESSION, ruleId: RULE.id, since: "0", limit: "200" });
      expect(violations.map((each) => each.logged), "the session's own findings of the rule, steered").toEqual([false]);
    } finally {
      await session.stop();
    }
  }, 2 * AUDIT_SETTLES_WITHIN_MS + 60_000);

  /**
   * Then nothing of Rerail's is left in the sandbox's home, the Rerail home or any coding agent's configuration: the
   * Rerail home, `~/.rerail`, is gone, with the coding agents' recovery records it holds, and so is every command file
   * and the checkout's session ledgers, and no name or content under the home mentions Rerail. Only the `.bak` copies
   * of a coding agent's own configuration stay (`docs/how-setup-works.md`, "What each removal leaves behind"), each
   * named by the output with the command that deletes it. A candidate older than the question removes everything from
   * the Rerail home set-up made, and its output, worded otherwise, is not checked line by line.
   */
  it("removes everything, as the person answers /rerail-uninstall, and leaves nothing of Rerail but what it names", async () => {
    const rerail = installed();
    const home = rerail.home;
    await review.step("remove-everything", async (step) => {
      const before = beforeRemoval(rerail);
      const removed = await removeAsAgentDoes(rerail, ["install", "--remove", "--delete-data"], step, "uninstall-remove-everything");
      if (predates === undefined) expectPrinted(removed.stdout, removedEverythingOutput(rerail, before), "the uninstall that removes everything");

      expect(existsSync(rerail.rerailHome), `the Rerail home ${rerail.rerailHome}`).toBe(false);
      expect(readdirSync(rerail.root).filter((entry) => entry.startsWith("content-store")), `the content cache's files left in ${rerail.root}`).toEqual([]);
      expect(daemonRuns(rerail), "the daemon").toBe(false);
      expect(readdirSync(home).filter((entry) => /rerail/iu.test(entry)), `entries in ${home}`).toEqual([]);
      expect(commandFilesOf(rerail).filter(existsSync), "command files left in the coding agents").toEqual([]);
      expect(existsSync(join(rerail.repo, ".rerail")), "the checkout's .rerail folder").toBe(false);

      const mentioning = walk(home).filter((path) => mentionsRerail(path, home));
      const copies = mentioning.filter((path) => /\.bak$/u.test(path));
      const unnamed = copies.filter((path) => !removed.stdout.includes(`Kept ${path} `));
      expect(unnamed, `.bak copies the removal kept without naming them:\n${removed.stdout}`).toEqual([]);
      expect(mentioning.filter((path) => !copies.includes(path)), `files under ${home} that mention Rerail`).toEqual([]);
    });
  }, 300_000);
});
