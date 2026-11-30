/**
 * F2, core and pack upgrade (`.design-release-journeys.md`, "5. Hand-written flows"). The candidate registry's
 * `latest` is today's npm `latest` set, the state users are in now. A person sets Rerail up in a React and TypeScript
 * repository, adds a rule and approves it, and a scripted session breaks it once and is steered. The dashboard's API is
 * read, and then Rerail is updated to the candidate in two ways, each from the same start in its own sandbox:
 *
 * - on stable: the registry's `latest` moves to the candidate set, as npm's does on promotion, and a person runs
 *   `rerail update`;
 * - on the `next` channel: a person runs `rerail update --channel next`, the path a release candidate tester takes.
 *
 * Either way the candidate is what runs, its packs are at their candidate versions, what the dashboard's API listed
 * before still reads the same, and a new session is steered by the rule.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { CORE_PACKAGE, resolveLatestSet, type CandidateSet } from "../support/candidate-set.js";
import { apiSnapshot, daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { assertCandidateInstalled, setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession } from "../support/scripted-agent.js";

const PACK_PREFIX = "@neralabs/rerail-pack-";

/** npx downloads core and its engine package, and set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;

/** An update downloads the candidate's core, its engine package and its packs. */
const UPDATE_TIMEOUT_MS = 1_200_000;

/**
 * A person's environment: the sandbox sets `RERAIL_AUTOSTART=0` so no step starts a daemon behind its back, but with
 * it nothing replaces a daemon that runs the old version (docs/how-setup-works.md, "How updates hand over"). A person's
 * has no such variable: the update, or at the latest the next coding-agent hook, restarts the daemon on the new version.
 */
const AUTOSTART_ALLOWED: NodeJS.ProcessEnv = { RERAIL_AUTOSTART: undefined };

const RULE_ID = "local:no-console-log";

/**
 * The rule a person adds: no `console.log` call in the repository's TypeScript source. The draft envelope is
 * `docs/writing-rules.md`'s ("Testing a draft"), with a case it catches and cases it passes, one of them a near miss.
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

/** The sandbox with `AUTOSTART_ALLOWED` laid over the environment of the coding agent's hooks, as on a person's computer. */
function personsAgent(sandbox: Sandbox): Sandbox {
  return {
    ...sandbox,
    env: (actor) => Object.fromEntries(Object.entries({ ...sandbox.env(actor), ...AUTOSTART_ALLOWED }).filter(([, value]) => value !== undefined)),
  };
}

/** The file a session writes, and what: a call the rule forbids. */
const BREAKS_RULE = "console.log('debugging');\n";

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

describe.each(VARIANTS)("upgrade from today's latest: $name", (variant) => {
  let sandbox: Sandbox | undefined;
  let previous: CandidateSet;
  let candidate: CandidateSet;
  let before: Record<string, unknown>;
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

  /** The installed packs: their ids and versions, from the daemon. */
  const packs = async (): Promise<PackListed[]> => (await daemonClient(installed()).get<{ packs: PackListed[] }>("/api/rule-packs")).packs;

  beforeAll(async () => {
    // Failed until the start state is built: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    previous = await resolveLatestSet();
    sandbox = await createSandbox({ name: variant.promote ? "upgrade-stable" : "upgrade-next" });
    const rerail = installed();
    rerail.registry.setLatest({ [CORE_PACKAGE]: previous.core, ...previous.packs });
    await setUpRerail(rerail, { version: previous.core, agents: ["claude-code"] });

    // A person adds a rule, checks it first, and approves it.
    const draft = join(rerail.root, "draft.json");
    writeFileSync(draft, JSON.stringify(DRAFT, null, 2));
    const tested = await rerail.rerail(["rules", "test", draft]);
    expect(tested.status, `${tested.stdout}\n${tested.stderr}`).toBe(0);
    const added = await rerail.rerail(["rules", "add", draft]);
    expect(added.status, `${added.stdout}\n${added.stderr}`).toBe(0);
    const approved = await rerail.rerail(["rules", "approve", RULE_ID]);
    expect(approved.status, `${approved.stdout}\n${approved.stderr}`).toBe(0);

    // A session breaks it once, and is steered.
    const session = scriptedSession(rerail, "claude-code", "upgrade-before");
    await session.start();
    const steered = await session.write("src/debug.ts", BREAKS_RULE);
    expect(steered.steered, steered.output).toBe(true);
    expect(steered.output).toContain(RULE_ID);
    await session.stop();

    before = await snapshot("before");
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    // A failed journey keeps its sandbox: set-up's steps, the API snapshots, the daemon's log and database.
    if (failed) console.error(`upgrade (${variant.name}) failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("starts from today's latest, with the rule approved and a steer recorded", async () => {
    await assertCandidateInstalled(installed(), previous.core);
    const status = await installed().rerail(["update", "status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain(`Current: ${previous.core}`);
    const rule = JSON.stringify((before["/api/repository/rules"] as { rules: unknown[] }).rules.find((each) => JSON.stringify(each).includes(RULE_ID)));
    expect(rule).toBeDefined();
    expect((before["/api/violations"] as { violations: unknown[] }).violations.length).toBeGreaterThan(0);
  });

  it("updates to the candidate: its core and engine are installed, and every pack is at its candidate version", async () => {
    if (variant.promote) installed().registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    const updated = await installed().rerail(variant.args, { env: AUTOSTART_ALLOWED });
    mkdirSync(join(installed().root, "artifacts"), { recursive: true });
    writeFileSync(join(installed().root, "artifacts", "update.txt"), `${updated.stdout}\n--- stderr ---\n${updated.stderr}`);
    expect(updated.status, `${updated.stdout}\n${updated.stderr}`).toBe(0);

    const status = await installed().rerail(["update", "status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain(`Current: ${candidate.core}`);
    expect(status.stdout).toContain(`Previous: ${previous.core}`);

    // The packs the person had, at their candidate versions: a pack whose candidate is the version it already was
    // stays at it, and none is dropped or left behind. Read from the installed files and `packs list`, which need no daemon.
    const list = await installed().rerail(["packs", "list"]);
    expect(list.status, list.stderr).toBe(0);
    const had = (before["/api/rule-packs"] as { packs: PackListed[] }).packs.map((pack) => pack.id).sort();
    expect(had.length).toBeGreaterThan(0);
    for (const id of had) {
      const want = candidate.packs[`${PACK_PREFIX}${id}`];
      expect(want, `a candidate version for ${id}`).toBeDefined();
      expect(list.stdout, id).toContain(`  ${id}@${want}  `);
      const installedVersion = JSON.parse(readFileSync(join(installed().rerailHome, "packs", "node_modules", `${PACK_PREFIX}${id}`, "package.json"), "utf8")) as { version: string };
      expect(installedVersion.version, id).toBe(want);
    }
  }, UPDATE_TIMEOUT_MS);

  it("runs the candidate's daemon, on the port it had, once a coding agent's next session starts", async () => {
    // The daemon that ran before the update serves its version until a hook of the new one replaces it (a candidate
    // whose update restarts it has done so already). A person's coding agent starts hooks with autostart on.
    const session = scriptedSession(personsAgent(installed()), "claude-code", "upgrade-after");
    await session.start();
    await assertCandidateInstalled(installed(), candidate.core);
    expect(readDaemonFile(installed()).port).toBe(installed().ports.first);
    const listed = (await packs()).map((pack) => pack.id).sort();
    expect(listed).toEqual((before["/api/rule-packs"] as { packs: PackListed[] }).packs.map((pack) => pack.id).sort());
    for (const pack of await packs()) expect(pack.version, pack.id).toBe(candidate.packs[`${PACK_PREFIX}${pack.id}`]);
    await session.stop();
  });

  it("keeps what the dashboard's API listed before, the rule still approved and its steer still in the history", async () => {
    const after = await snapshot("after");
    // What the update and the new session change, and nothing else: a pack's version moves to its candidate version,
    // and the session the previous test started is listed and counted, with no violation.
    const expected = structuredClone(before);
    for (const pack of (expected["/api/rule-packs"] as { packs: PackListed[] }).packs) pack.version = candidate.packs[`${PACK_PREFIX}${pack.id}`]!;
    const sessions = expected["/api/sessions"] as { sessions: Array<{ sessionId: string }>; total: number };
    const started = (after["/api/sessions"] as { sessions: Array<{ sessionId: string; violationCount: number }> }).sessions.find((session) => session.sessionId === "upgrade-after");
    expect(started, "the session the daemon test started").toMatchObject({ violationCount: 0 });
    sessions.sessions.unshift(started!);
    sessions.total += 1;
    (expected["/api/rules/activity"] as { sessions: { started: number } }).sessions.started += 1;
    expect(after).toMatchObject(expected);
  });

  it("steers a new session that breaks the rule", async () => {
    const session = scriptedSession(personsAgent(installed()), "claude-code", "upgrade-steer");
    await session.start();
    const steered = await session.write("src/after.ts", BREAKS_RULE);
    expect(steered.steered, steered.output).toBe(true);
    expect(steered.output).toContain(RULE_ID);
    const fixed = await session.write("src/after.ts", "logger.info('debugging');\n");
    expect(fixed.steered, fixed.output).toBe(false);
    await session.stop();
  });
});
