/**
 * Generated pack journeys (`.design-release-journeys.md`, "4a. Pack accuracy"): one per pack the candidate set
 * publishes, so a new pack is covered with no edit here. Each runs in a sandbox of its own with the candidate
 * installed from npm and the pack added to a new repository, and checks what can differ between the repository and the
 * published bytes, never what a rule finds (the conformance gate scores that):
 *
 * - every rule in the installed `pack.json` is listed as running, with nothing awaiting approval;
 * - every rule that ships examples of code, switched on alone, steers a scripted coding-agent session on its `caught`
 *   example, gets no new violation from its `passes` fix, and is listed once, and only it, by the session's violations, the rules'
 *   activity and the dashboard's Sessions page. The pack's other rules report on the same code, so one rule runs at a
 *   time. Only the session's own (ongoing) findings count: the dashboard shows no scan's.
 *
 * A pack with no rule that ships examples gets the load check only.
 */
import { mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect as expectPage } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { APPROVAL_GUARD_SKIP_REASON, candidateHasApprovalGuard } from "../support/approvals.js";
import { daemonClient, type DaemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import { sampleRules, shippedExamples, type ExampleFile, type ShippedExample } from "../support/pack-examples.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type Host } from "../support/scripted-agent.js";

const PACK_PREFIX = "@neralabs/rerail-pack-";
const HOSTS: Host[] = ["claude-code", "codex", "cursor"];

/** npx downloads core and its engine package; the packs add to it. */
const SETUP_TIMEOUT_MS = 1_200_000;
/** Every example of a large pack is two turns of six hooks each. */
const EXAMPLES_TIMEOUT_MS = 3_600_000;

/** How many rules of a pack a sampled run checks. */
const SAMPLE_SIZE = 3;

/**
 * Linux runs every rule that ships examples through Claude Code's hooks, and a sample through Codex's and Cursor's.
 * macOS and Windows run a sample through Claude Code's. `RERAIL_JOURNEY_FULL=1` runs the Linux plan on any system, to
 * try it where Linux is not at hand.
 */
const FULL_PLAN = process.platform === "linux" || process.env.RERAIL_JOURNEY_FULL === "1";

interface HostRun {
  host: Host;
  /** `all` or a `sample`. */
  kind: "all" | "sample";
}

const HOST_RUNS: HostRun[] = FULL_PLAN
  ? [{ host: "claude-code", kind: "all" }, { host: "codex", kind: "sample" }, { host: "cursor", kind: "sample" }]
  : [{ host: "claude-code", kind: "sample" }];

interface EffectiveRule {
  rule: { id: string };
  source: { kind: string; id: string };
  on: boolean;
  mode: string;
  configError: string | null;
  inactive?: { code: string; reason: string };
  approval?: { approved: boolean };
}

interface ViolationRecord {
  ruleId: string;
  sessionId: string | null;
  logged: boolean;
  path: string | null;
}

interface ViolationPage {
  total: number;
  violations: ViolationRecord[];
  nextCursor: string | null;
}

/** The violations of a session's ongoing audits, which are what the dashboard counts (a scan's never are), of one rule or all. */
const ongoing = (api: DaemonClient, sessionId: string, ruleId?: string): Promise<ViolationPage> =>
  api.get<ViolationPage>("/api/violations", { sessionId, since: "0", limit: "200", ...(ruleId === undefined ? {} : { ruleId }) });

/** The dashboard's own cut of a long title in its rule filter (`truncate` in `ui/format.js`). */
const truncate = (text: string, length: number): string => (text.length > length ? `${text.slice(0, length - 1)}…` : text);

/**
 * Waits for the session's audit of its last edit to finish. A hook returns after a short wait whether or not the audit
 * is done (a Python rule set takes a second or more), and the violations an audit finds are written when it ends.
 */
async function auditSettled(api: DaemonClient, sessionId: string): Promise<void> {
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    const { audit } = await api.get<{ audit: { status: string } | null }>(`/api/sessions/${sessionId}`);
    if (audit === null || audit.status !== "running") return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`the audit of session ${sessionId} was still running after 60 s`);
}

const candidate = await journeyCandidate();
const PACKS = Object.entries(candidate.packs).map(([npmName, version]) => ({ id: npmName.slice(PACK_PREFIX.length), npmName, version }));

describe.each(PACKS)("pack $id", ({ id, npmName, version }) => {
  let sandbox: Sandbox | undefined;
  let failed = false;
  let repositoryKey = "";
  const packRules: Array<{ id: string; title: string; on?: boolean }> = [];
  let examples: ShippedExample[] = [];

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const checkout = (): string => realpathSync(installed().repo);
  const packFolder = (): string => join(installed().rerailHome, "packs", "node_modules", npmName);

  /** The rules of `/api/repository/rules`, as the dashboard lists them for this checkout. */
  const repositoryRules = async (): Promise<{ rules: EffectiveRule[]; unavailable: unknown[] }> =>
    daemonClient(installed()).get("/api/repository/rules", { repository: repositoryKey, checkout: checkout() });

  /** The count of rules awaiting approval in a session's HUD, as F1 reads it. */
  const awaitingApproval = async (host: Host, sessionId: string): Promise<number | null | undefined> => {
    const presented = await daemonClient(installed()).get<{ context?: { session: { hud: { awaitingApproval?: number | null } } | null } }>("/api/presentation", {
      repository: checkout(),
      host,
      sessionId,
      onDemand: "true",
    });
    return presented.context?.session?.hud.awaitingApproval;
  };

  beforeAll(async () => {
    // Failed until the pack is added and its rules are on: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    sandbox = await createSandbox({ name: `pack-${id}`, repo: "empty" });
    const rerail = installed();
    rerail.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(rerail, { version: candidate.core, agents: HOSTS });

    const added = await rerail.rerail(["packs", "add", `${id}@${version}`]);
    expect(added.status, `${added.stdout}\n${added.stderr}`).toBe(0);
    const { rules } = JSON.parse(readFileSync(join(packFolder(), "pack.json"), "utf8")) as { rules: Array<{ id: string; title: string; on?: boolean }> };
    packRules.push(...rules);
    examples = shippedExamples(packFolder());

    const api = daemonClient(rerail);
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;

    // `rerail packs add` installs the pack on this machine and, on 0.2.2, does not add it to the repository. A person
    // adds it there as the docs say (docs/rule-packs.md, "Using it like the study"): `PUT /api/repository/attachments`,
    // what the dashboard's Add rule packs does. A release whose `packs add` adds it too has nothing left to add.
    if ((await repositoryRules()).rules.every((rule) => rule.source.id !== id)) {
      await api.put("/api/repository/attachments", { repository: repositoryKey, checkout: checkout(), add: [{ sourceKind: "pack", sourceId: id }] });
    }
    // Every rule on and steering, as a person sets them in the dashboard: some of a pack's rules start off or in Log.
    await api.put("/api/repository/settings", {
      repository: repositoryKey,
      owner: "repository",
      targets: packRules.map((rule) => ({ kind: "rule", id: rule.id })),
      on: true,
      mode: "steer",
    });
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`pack ${id} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("loads every rule of the installed pack, running, with nothing awaiting approval", async () => {
    const { rules, unavailable } = await repositoryRules();
    const listed = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === id).map((rule) => [rule.rule.id, rule]));
    expect([...listed.keys()].sort(), `${id}'s rules in /api/repository/rules`).toEqual(packRules.map((rule) => rule.id).sort());
    const notRunning = [...listed.values()]
      .filter((rule) => !rule.on || rule.inactive !== undefined || rule.configError !== null)
      .map((rule) => `${rule.rule.id}: on ${rule.on}, ${rule.inactive?.reason ?? rule.configError ?? ""}`);
    expect(notRunning).toEqual([]);
    expect(unavailable, "references the repository cannot resolve").toEqual([]);

    const { packs, skipped } = await daemonClient(installed()).get<{ packs: Array<{ id: string; version: string; approval?: { approved: boolean } }>; skipped?: unknown[] }>("/api/rule-packs");
    expect(skipped ?? [], "packs left out").toEqual([]);
    expect(packs.find((pack) => pack.id === id)).toMatchObject({ version });

    // `packs list` shows the pack at the candidate version.
    const list = await installed().rerail(["packs", "list"]);
    expect(list.status, list.stderr).toBe(0);
    expect(list.stdout).toContain(`  ${id}@${version}  `);

    // Nothing awaits approval: no pack, no rule, and the count a session's HUD shows is known and exactly 0.
    if (await candidateHasApprovalGuard(installed())) {
      console.warn(`pack ${id}: approval assertions skipped: ${APPROVAL_GUARD_SKIP_REASON}`);
      return;
    }
    expect(packs.filter((pack) => pack.approval !== undefined && !pack.approval.approved).map((pack) => pack.id)).toEqual([]);
    expect(rules.filter((rule) => rule.on && rule.approval !== undefined && !rule.approval.approved).map((rule) => rule.rule.id)).toEqual([]);
    const session = scriptedSession(installed(), "claude-code", `pack-${id}-load`);
    await session.start();
    try {
      expect(await awaitingApproval("claude-code", `pack-${id}-load`), "rules awaiting approval").toBe(0);
    } finally {
      await session.stop();
    }
  });

  /** The examples' files, and the others they read across. */
  const filesOf = (example: ShippedExample): ExampleFile[] => [example.caught, example.passes, ...(example.caught.with ?? []), ...(example.passes.with ?? [])];
  /** Removes what an earlier session wrote: an edit that changes nothing is not audited. */
  const clean = (): void => {
    for (const example of examples) for (const file of filesOf(example)) rmSync(join(installed().repo, file.path), { force: true });
  };
  /** The files an example reads across, in the repository before the edit that the session makes. */
  const place = (example: ExampleFile): void => {
    for (const other of example.with ?? []) {
      mkdirSync(dirname(join(installed().repo, other.path)), { recursive: true });
      writeFileSync(join(installed().repo, other.path), other.text);
    }
  };
  /** How a steer prints a finding's rule: its id in brackets, so a rule whose id starts another's is not mistaken for it. */
  const names = (output: string, ruleId: string): boolean => output.includes(`[${ruleId}]`);

  it("steers on a sample of the rule's examples with every rule on, which may report beside them", async (context) => {
    if (examples.length === 0) context.skip();
    clean();
    const api = daemonClient(installed());
    const sessionId = `pack-${id}-all-on`;
    const session = scriptedSession(installed(), "claude-code", sessionId);
    const problems: string[] = [];
    let started = false;
    try {
      await session.start();
      started = true;
      for (const example of sampleRules(examples, SAMPLE_SIZE)) {
        place(example.caught);
        const caught = await session.write(example.caught.path, example.caught.text);
        await auditSettled(api, sessionId);
        place(example.passes);
        const next = await session.write(example.passes.path, example.passes.text);
        await auditSettled(api, sessionId);
        // The steer names the rule in the edit's turn, or a turn later when the audit outlasts the hook's wait.
        if (!(caught.steered && names(caught.output, example.ruleId)) && !(next.steered && names(next.output, example.ruleId))) {
          problems.push(`${example.ruleId}: no steer naming it came back for its caught example ${example.caught.path}, in its turn or the next:\n${caught.output}\n${next.output}`);
        }
        const found = await ongoing(api, sessionId, example.ruleId);
        if (found.total < 1) problems.push(`${example.ruleId}: /api/violations lists none of its own for the session`);
        else if (!found.violations.some((violation) => violation.logged === false)) problems.push(`${example.ruleId}: its violations were logged only, not steered`);
      }
    } finally {
      if (started) await session.stop();
    }
    expect(problems, `${id} with every rule on`).toEqual([]);
  }, EXAMPLES_TIMEOUT_MS);

  for (const { host, kind } of HOST_RUNS) {
    it(`steers on ${kind === "all" ? "every" : "a sample of the"} rule's examples through ${host}, and the dashboard shows it`, async (context) => {
      if (examples.length === 0) context.skip();
      const run = kind === "all" ? examples : sampleRules(examples, SAMPLE_SIZE);
      const expected = run.map((example) => example.ruleId).sort();
      const sessionId = `pack-${id}-${host}`;
      const api = daemonClient(installed());
      clean();
      // One rule on at a time, so each example is judged by its own rule: the pack's other rules (style rules, other
      // examples' rules) report on the same code, and the conformance gate scores what a rule finds.
      const setRules = (ruleIds: string[], on: boolean): Promise<unknown> =>
        api.put("/api/repository/settings", { repository: repositoryKey, owner: "repository", targets: ruleIds.map((rule) => ({ kind: "rule", id: rule })), on, mode: "steer" });
      await setRules(packRules.map((rule) => rule.id), false);
      const session = scriptedSession(installed(), host, sessionId);
      const problems: string[] = [];
      const late: string[] = [];
      let started = false;
      try {
        await session.start();
        started = true;
        for (const example of run) {
          await setRules([example.ruleId], true);
          place(example.caught);
          const caught = await session.write(example.caught.path, example.caught.text);
          await auditSettled(api, sessionId);
          const found = await ongoing(api, sessionId, example.ruleId);
          if (found.total !== 1) problems.push(`${example.ruleId}: ${found.total} violations after its caught example, expected 1`);
          else if (found.violations[0]?.logged !== false) problems.push(`${example.ruleId}: its violation was logged only, not steered`);
          place(example.passes);
          const fix = await session.write(example.passes.path, example.passes.text);
          await auditSettled(api, sessionId);
          const fixed = await ongoing(api, sessionId, example.ruleId);
          if (fixed.total !== 1) problems.push(`${example.ruleId}: ${fixed.total} violations after its fix, expected the 1 from the caught example`);
          // The steer names the rule in the turn of the edit; an audit that outlasts the hook's wait is steered a turn later.
          const inTurn = caught.steered && names(caught.output, example.ruleId);
          if (!inTurn) {
            if (fix.steered && names(fix.output, example.ruleId)) late.push(example.ruleId);
            else problems.push(`${example.ruleId}: no steer naming it came back for its caught example ${example.caught.path}, in its turn or the next:\n${caught.output}`);
          }
          await setRules([example.ruleId], false);
        }
      } finally {
        if (started) await session.stop();
        await setRules(packRules.map((rule) => rule.id), true);
      }
      if (late.length > 0) console.warn(`${id} through ${host}: ${late.length} of ${run.length} steers came a turn late, after the hook's wait for the audit: ${late.join(", ")}`);

      // Only the session's own (ongoing) findings count: exactly the examples' rules, once each.
      const all = await ongoing(api, sessionId);
      const listed = all.violations.map((violation) => violation.ruleId).sort();
      if (JSON.stringify(listed) !== JSON.stringify(expected)) problems.push(`/api/violations lists ${JSON.stringify(listed)}, expected ${JSON.stringify(expected)}`);
      expect(problems, `${id} through ${host}`).toEqual([]);
      expect(all.nextCursor, "every violation is on the first page").toBeNull();

      const { session: recorded } = await api.get<{ session: { startedAt: number } }>(`/api/sessions/${sessionId}`);
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string; violationCount: number }> }>("/api/sessions");
      expect(sessions.find((each) => each.sessionId === sessionId)?.violationCount, "the session's violation count").toBe(run.length);
      const { rules: activity, sessions: sessionActivity } = await api.get<{ rules: Record<string, { distinctViolations: number; sessions: number }>; sessions: { withViolations: number } }>("/api/rules/activity", { since: String(recorded.startedAt), repository: repositoryKey });
      expect(Object.entries(activity).filter(([, each]) => each.distinctViolations > 0).map(([rule]) => rule).sort(), "rules with activity since the session started").toEqual(expected);
      for (const rule of expected) expect(activity[rule], rule).toMatchObject({ distinctViolations: 1, sessions: 1 });
      expect(sessionActivity.withViolations, "sessions with violations").toBe(1);

      // The dashboard's Sessions page for the session: its violation count, and its rule filter lists each rule once.
      const titles = new Map(packRules.map((rule) => [rule.id, rule.title]));
      const dashboard = await openDashboard(installed(), `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout())}&sessionId=${encodeURIComponent(sessionId)}#sessions`);
      try {
        const { page } = dashboard;
        await expectPage(page.locator(".shead")).toContainText(`${run.length} ${run.length === 1 ? "violation" : "violations"}`);
        // The page loads the transcript a page at a time, newest first, and lists the rules of the violations in what it loaded.
        const earlier = page.locator('[data-act="earlier"]');
        for (let pages = 0; pages < 500 && await earlier.isVisible(); pages++) {
          await earlier.click();
          await page.waitForTimeout(200);
        }
        await expectPage(page.locator("#srule option")).toHaveCount(run.length + 1);
        const options = await page.locator("#srule option").allTextContents();
        expect(options[0], "the rule filter's first option").toBe(`All rules · ${run.length}`);
        const wanted = expected.map((rule) => `${truncate(titles.get(rule) ?? rule, 60)} · 1`).sort();
        expect(options.slice(1).sort(), "the rules the dashboard lists for the session").toEqual(wanted);
      } finally {
        await dashboard.close();
      }
    }, EXAMPLES_TIMEOUT_MS);
  }
});
