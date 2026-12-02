/**
 * F2, core and pack upgrade (`.design-release-journeys.md`, "5. Hand-written flows"), and C9, the upgrade from an older
 * release (`.plan-release-journeys.md`, Task 14). Each journey starts from one of two releases, with the candidate
 * registry's `latest` set to it and the packs that fit it:
 *
 * - today's npm `latest` set, the state most users are in now;
 * - 0.1.4, the last release before two changes an update from it must bridge: its daemon offers no proof of who it is,
 *   so a later release finds and replaces it another way (PR #975, for Windows), and its database predates upgrade
 *   steps a later release runs on it (PR #1174).
 *
 * A person sets Rerail up in a React and TypeScript repository, adds a rule (approving it where that release still
 * asks for approval), and a scripted session breaks it once and is steered. The dashboard's API is read, and then,
 * with that release's daemon still running, Rerail is updated to the candidate in two ways, each from the same start in
 * its own sandbox:
 *
 * - on stable: the registry's `latest` moves to the candidate set, as npm's does on promotion, and a person runs
 *   `rerail update`;
 * - on the `next` channel: a person runs `rerail update --channel next`, the path a release candidate tester takes.
 *
 * Either way the candidate's daemon replaces the one that ran before (the old process is gone, and only the new one
 * listens on the port), the candidate is what runs, its packs are at their candidate versions, what the dashboard's
 * API listed before still reads the same (so the candidate upgraded the database it found), and a new session is
 * steered by the rule. From 0.1.4 a last case damages one audit of the database before the update, and the candidate
 * upgrades it all the same (PR #1174).
 */
import { mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { assertNothingAsksForApproval, predatesApprovalRemoval } from "../support/approvals.js";
import { FIRST_CORE_SURVIVING_DAMAGED_UPGRADE_ROWS, FIRST_CORE_WITH_ENGINE_PACKAGES, FIRST_CORE_WITH_RULE_TITLE, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE, resolveCandidateSet, resolveLatestSet, type CandidateSet } from "../support/candidate-set.js";
import { apiSnapshot, daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { assertCandidateInstalled, AUTOSTART_ALLOWED, enginePackagesHeld, setUpRerail } from "../support/install.js";
import { unfiledBug } from "../support/known-bugs.js";
import { listenerPids } from "../support/port-listeners.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession } from "../support/scripted-agent.js";

const PACK_PREFIX = "@neralabs/rerail-pack-";

/** npx downloads core and its engine package, and set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;

/** An update downloads the candidate's core, its engine package and its packs. */
const UPDATE_TIMEOUT_MS = 1_200_000;

const RULE_ID = "local:no-console-log";

/**
 * The rule a person adds: no `console.log` call in the repository's TypeScript source. The draft envelope is
 * `docs/writing-rules.md`'s ("Testing a draft"), with a case it catches and cases it passes, one of them a near miss.
 * A release before {@link FIRST_CORE_WITH_RULE_TITLE} takes no `title` ({@link draftFor}).
 */
const DRAFT = {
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

/** The draft a person on core `version` writes: without the rule's `title` where that release rejects the key. */
function draftFor(version: string): typeof DRAFT {
  if (!predatesRelease(version, FIRST_CORE_WITH_RULE_TITLE)) return DRAFT;
  const { title: _title, ...rule } = DRAFT.rule;
  return { ...DRAFT, rule: rule as typeof DRAFT.rule };
}

/** The sandbox with `AUTOSTART_ALLOWED` laid over the environment of the coding agent's hooks, as on a person's computer. */
function personsAgent(sandbox: Sandbox): Sandbox {
  return {
    ...sandbox,
    env: (actor) => Object.fromEntries(Object.entries({ ...sandbox.env(actor), ...AUTOSTART_ALLOWED }).filter(([, value]) => value !== undefined)),
  };
}

/** The file a session writes, and what: a call the rule forbids. */
const BREAKS_RULE = "console.log('debugging');\n";

/** The release a person updates from: its core and the packs that fit it, as the registry's `latest` offers them. */
interface Start {
  name: string;
  /** A short name for the sandbox. */
  label: string;
  /** The release's core, where it is fixed rather than read from npm. */
  core?: string;
  set(): Promise<CandidateSet>;
}

const OLDER_RELEASE = "0.1.4";

const STARTS: Start[] = [
  { name: "today's latest", label: "latest", set: resolveLatestSet },
  // The packs that fit 0.1.4, of today's `latest` and `next` versions; a pack whose every version needs a later core is left out.
  { name: OLDER_RELEASE, label: OLDER_RELEASE.replaceAll(".", ""), core: OLDER_RELEASE, set: () => resolveCandidateSet({ core: OLDER_RELEASE }) },
];

/**
 * Whether the update from core `version` is run by an updater older than the engine packages, which installs the
 * candidate with plain `npm install`: npm then installs every engine package core's shrinkwrap lists, each system's,
 * where the updater of {@link FIRST_CORE_WITH_ENGINE_PACKAGES} and later installs only this machine's.
 */
const updaterPredatesEnginePackages = (version: string): boolean => predatesRelease(version, FIRST_CORE_WITH_ENGINE_PACKAGES);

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

/** How `rerail update` is run, and what the registry offers when it is. */
interface Variant {
  name: string;
  args: string[];
  /** Whether the registry's `latest` moves to the candidate set first, as it does on promotion. */
  promote: boolean;
}

const VARIANTS: Variant[] = [
  { name: "update on stable, after the registry's latest moves to the candidate", args: ["update"], promote: true },
  { name: "update --channel next", args: ["update", "--channel", "next"], promote: false },
];

interface PackListed {
  id: string;
  version: string;
  npm?: string;
  [field: string]: unknown;
}

/** One rule of `/api/repository/rules`, as far as this journey reads it. */
interface EffectiveRule {
  rule: { id: string };
  source: { kind: string; id: string };
  on: boolean;
  mode: string;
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
const packsOf = (snapshot: Record<string, unknown>): PackListed[] => (snapshot["/api/rule-packs"] as { packs: PackListed[] }).packs;
const createdRule = (snapshot: Record<string, unknown>): EffectiveRule | undefined => rulesOf(snapshot).find((each) => each.rule.id === RULE_ID);

/**
 * Builds the start in `rerail` on the release `previous`, which the registry's `latest` offers: set up as a person
 * accepting the defaults; a rule added after its test (and approved where that release asks for it); and a session
 * that broke the rule once and was steered.
 */
async function buildStart(rerail: Sandbox, previous: CandidateSet): Promise<void> {
  rerail.registry.setLatest({ [CORE_PACKAGE]: previous.core, ...previous.packs });
  await setUpRerail(rerail, { version: previous.core, agents: ["claude-code"] });

  // A person adds a rule and checks it first. A release that still has the approval guard holds the rule in Log until a
  // person approves it; one without runs it in Steer at once.
  const draft = join(rerail.root, "draft.json");
  writeFileSync(draft, JSON.stringify(draftFor(previous.core), null, 2));
  const tested = await rerail.rerail(["rules", "test", draft]);
  expect(tested.status, `${tested.stdout}\n${tested.stderr}`).toBe(0);
  const added = await rerail.rerail(["rules", "add", draft]);
  expect(added.status, `${added.stdout}\n${added.stderr}`).toBe(0);
  if (predatesApprovalRemoval(previous.core)) {
    const approved = await rerail.rerail(["rules", "approve", RULE_ID]);
    expect(approved.status, `${approved.stdout}\n${approved.stderr}`).toBe(0);
  }

  // A session breaks it once, and is steered.
  const session = scriptedSession(rerail, "claude-code", "upgrade-before");
  await session.start();
  const steered = await session.write("src/debug.ts", BREAKS_RULE);
  expect(steered.steered, steered.output).toBe(true);
  expect(steered.output).toContain(RULE_ID);
  await session.stop();
}

describe.each(STARTS)("upgrade from $name", (start) => describe.each(VARIANTS)("$name", (variant) => {
  let sandbox: Sandbox | undefined;
  let previous: CandidateSet;
  let candidate: CandidateSet;
  let before: Record<string, unknown>;
  /** The daemon that ran before the update. */
  let oldDaemon: { pid: number; port: number };
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  /** The snapshot, kept under the sandbox's artifacts so a failed run shows what the API said. */
  const snapshot = async (label: string): Promise<Record<string, unknown>> => {
    const taken = await apiSnapshot(installed());
    mkdirSync(join(installed().root, "artifacts"), { recursive: true });
    writeFileSync(join(installed().root, "artifacts", `api-${label}.json`), JSON.stringify(taken, null, 2));
    return taken;
  };

  /** An update an older updater ran leaves the other systems' engine packages to their own check (the known bug below). */
  const enginesApart = (): { otherEnginePackages?: "checked apart" } => (updaterPredatesEnginePackages(previous.core) ? { otherEnginePackages: "checked apart" } : {});

  /** The daemon's installed packs: their ids and versions. */
  const packs = async (): Promise<PackListed[]> => (await daemonClient(installed()).get<{ packs: PackListed[] }>("/api/rule-packs")).packs;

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
    previous = await start.set();
    // The content store where a person has it: a release whose store format is newer starts its own after the update.
    sandbox = await createSandbox({ name: `upgrade-${start.label}-${variant.promote ? "stable" : "next"}`, contentStore: "default" });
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
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    // A failed journey keeps its sandbox: set-up's steps, the API snapshots, the daemon's log and database.
    if (failed) console.error(`upgrade from ${start.name} (${variant.name}) failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  /** One test for the whole upgrade: each step builds on the one before, so none runs after another failed. */
  it("updates to the candidate and keeps the person's rule, history and steering", async () => {
    // The update, on the path the variant takes.
    if (variant.promote) installed().registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    const updated = await installed().rerail(variant.args, { env: AUTOSTART_ALLOWED });
    mkdirSync(join(installed().root, "artifacts"), { recursive: true });
    writeFileSync(join(installed().root, "artifacts", "update.txt"), `${updated.stdout}\n--- stderr ---\n${updated.stderr}`);
    expect(updated.status, `${updated.stdout}\n${updated.stderr}`).toBe(0);

    // It took the path the variant names: `latest`, which npm's `latest` now points at the candidate, or `next`.
    const status = await installed().rerail(["update", "status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain(`Channel: ${variant.promote ? "latest" : "next"}`);
    expect(status.stdout).toContain(`Current: ${candidate.core}`);
    expect(status.stdout).toContain(`Previous: ${previous.core}`);

    // The packs the person had, at their candidate versions: a pack whose candidate is the version it already was
    // stays at it, and none is dropped or left behind. Read from the installed files and `packs list`, which need no daemon.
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
    const session = scriptedSession(personsAgent(installed()), "claude-code", "upgrade-after");
    await session.start();
    await assertCandidateInstalled(installed(), candidate.core, enginesApart());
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
    const started = (after["/api/sessions"] as { sessions: Array<{ sessionId: string; violationCount: number }> }).sessions.find((each) => each.sessionId === "upgrade-after");
    expect(started, "the session just started, listed").toMatchObject({ violationCount: 0 });
    sessions.sessions.unshift(started!);
    sessions.total += 1;
    const activityOf = (taken: Record<string, unknown>): { rules: Record<string, unknown>; sessions: { started: number; withViolations: number } } => taken["/api/rules/activity"] as never;
    expect(activityOf(before).rules[RULE_ID], "the rule's activity before").toBeDefined();
    expect(createdRule(after)).toMatchObject(withoutApproval(createdRule(before)) as object);
    expect(after["/api/library-rules"]).toMatchObject(withoutApproval(before["/api/library-rules"]) as object);
    expect(after["/api/sessions"]).toMatchObject(sessions);
    expect(after["/api/violations"]).toMatchObject(before["/api/violations"] as object);
    expect(activityOf(after).rules[RULE_ID]).toMatchObject(activityOf(before).rules[RULE_ID] as object);
    expect(activityOf(after).sessions).toMatchObject({ started: activityOf(before).sessions.started + 1, withViolations: activityOf(before).sessions.withViolations });
    const listedPackRules = new Set(rulesOf(after).filter((each) => each.source.kind === "pack").map((each) => `${each.source.id}/${each.rule.id}`));
    for (const [id, pack] of packJson) {
      expect(pack.rules.map((rule) => rule.id).filter((rule) => !listedPackRules.has(`${id}/${rule}`)), `${id}'s rules missing from /api/repository/rules`).toEqual([]);
    }

    // The candidate steers: its daemon is what answers, and the rule is still on in Steer.
    await assertCandidateInstalled(installed(), candidate.core, enginesApart());
    const steered = await session.write("src/after.ts", BREAKS_RULE);
    expect(steered.steered, steered.output).toBe(true);
    expect(steered.output).toContain(RULE_ID);
    const fixed = await session.write("src/after.ts", "logger.info('debugging');\n");
    expect(fixed.steered, fixed.output).toBe(false);
    assertSteers(await snapshot("after-steer"));
    await session.stop();
    // From the first release without the approval guard, nothing asks for an approval after the upgrade either.
    await assertNothingAsksForApproval(installed(), "upgrade-after");
  }, UPDATE_TIMEOUT_MS);

  // TODO: knownBug(<issue>) once filed. 0.1.4's updater runs `npm install @neralabs/rerail@<candidate>` with optional
  // dependencies, and npm 11 installs every engine package core's shrinkwrap lists, nested under core, whatever their
  // `os` and `cpu`; a plain `npm install` of 0.2.2 does the same.
  if (start.core !== undefined && updaterPredatesEnginePackages(start.core)) {
    unfiledBug(`the update from ${start.core} installs only this machine's engine package, not every system's (about 750 MB)`, async (bug) => {
      const engines = enginePackagesHeld(installed(), candidate.core);
      // The update installed the candidate with this machine's engine package, which the test above ran on.
      expect(engines.own, "this machine's engine package").toHaveLength(1);
      bug.expectFixed(() => expect(engines.held, "the candidate's engine packages installed").toEqual(engines.own));
    });
  }
}));

/**
 * Damages the one audit row of the database at `path`, as a damaged file or a hand edit leaves it: the paths it stored
 * are cut short by their last character, so they no longer read as JSON. Rerail's CHECKs refuse such a write, so they
 * are off for it. (Its stored violations and rule revisions feed triggers that refuse such text, which no step reads on
 * its own; the paths go through the CHECK every row meets when a later release's step adds a column, PR #1174.)
 */
function damageTheAudit(path: string): void {
  const database = new DatabaseSync(path);
  try {
    const audits = database.prepare("SELECT audit_id FROM audits").all() as Array<{ audit_id: string }>;
    expect(audits, "the audits the steered session recorded").toHaveLength(1);
    const auditId = audits[0]!.audit_id;
    database.exec("PRAGMA ignore_check_constraints = ON");
    database.prepare("UPDATE audits SET paths_json = substr(paths_json, 1, length(paths_json) - 1) WHERE audit_id = ?").run(auditId);
  } finally {
    database.close();
  }
}

/**
 * C9 with a damaged database: one audit of a 0.1.4 database is damaged ({@link damageTheAudit}) before the update. A
 * candidate's upgrade of the database goes through all the same, and its daemon runs and serves the person's sessions.
 * Before {@link FIRST_CORE_SURVIVING_DAMAGED_UPGRADE_ROWS} the damaged row stops every open of the database (#1157), so
 * the case is skipped for such a candidate.
 */
describe(`upgrade from ${OLDER_RELEASE} with one audit row damaged`, () => {
  let sandbox: Sandbox | undefined;
  let failed = false;

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`upgrade from ${OLDER_RELEASE} with a damaged audit failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("upgrades the database all the same, and serves the person's sessions", async (context) => {
    const candidate = await journeyCandidate();
    if (predatesRelease(candidate.core, FIRST_CORE_SURVIVING_DAMAGED_UPGRADE_ROWS)) context.skip(`the candidate predates the upgrade that survives a damaged row (${FIRST_CORE_SURVIVING_DAMAGED_UPGRADE_ROWS}, PR #1174)`);
    failed = true;
    const previous = await resolveCandidateSet({ core: OLDER_RELEASE });
    sandbox = await createSandbox({ name: "upgrade-014-damaged", contentStore: "default" });
    await buildStart(sandbox, previous);

    // The daemon stops, so nothing writes the database while one of its rows is damaged.
    const stopped = await sandbox.rerail(["daemon", "stop"]);
    expect(stopped.status, `${stopped.stdout}\n${stopped.stderr}`).toBe(0);
    damageTheAudit(join(sandbox.rerailHome, "rerail.sqlite"));

    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    const updated = await sandbox.rerail(["update"], { env: AUTOSTART_ALLOWED });
    expect(updated.status, `${updated.stdout}\n${updated.stderr}`).toBe(0);

    // A session's start: the candidate's hook starts its daemon, whose open upgrades the database.
    const session = scriptedSession(personsAgent(sandbox), "claude-code", "upgrade-after");
    await session.start();
    await assertCandidateInstalled(sandbox, candidate.core, { otherEnginePackages: "checked apart" });
    const { sessions } = await daemonClient(sandbox).get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
    expect(sessions.map((each) => each.sessionId)).toContain("upgrade-before");
    await session.stop();
    failed = false;
  }, SETUP_TIMEOUT_MS + UPDATE_TIMEOUT_MS);
});
