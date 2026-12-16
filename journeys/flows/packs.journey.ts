/**
 * Flow 3, packs. In a new repository with the candidate set up for Claude Code, set-up adds no pack (the repository has
 * no files yet), and a person:
 *
 * 1. adds a published pack at an earlier version (`rerail packs add <pack>@<earlier version>`), updates it (`rerail packs
 *    update`) and removes it (`rerail packs remove <pack>`). After each, `rerail packs list`, `GET /api/rule-packs` and
 *    the dashboard's Rule packs page agree on the pack's version (or that it is gone), and the pack's rules, the ones its
 *    installed `pack.json` lists, are in `GET /api/repository/rules` or not. The pack is the first of the candidate
 *    set's, by npm name, that has an earlier release the candidate's core accepts (`earlierRelease`); the flow fails,
 *    rather than skips, when no pack has one;
 * 2. writes the repository's first TypeScript file, then makes a pack in the repository: a folder holding `pack.json`,
 *    `package.json` and a rule document per rule, each rule with the example it catches and the fix that passes
 *    (`docs/language-packs.md`, "Start a pack"), and adds it with `rerail packs add ./<folder>` from the repository's
 *    root. The pack is installed, listed, recommended for the repository, added to it and on; removed from the
 *    repository and added back as the dashboard's Rule packs page does; a scripted Claude Code session that breaks each
 *    rule is steered by it, and the fix is not; the Rule packs page shows it and the Sessions page counts the session's
 *    findings; and nothing asks for an approval.
 *
 * Only a session's own (ongoing) findings count: a scan runs in Log and never steers. A candidate that predates the
 * approval guard's removal may hold a folder pack in Log until a person approves it, so the steering and approval checks
 * are skipped for it, with the reason; the pack being added, listed, on and shown holds on every candidate.
 */
import { execFile } from "node:child_process";
import { mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { expect as expectPage, type Page } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { RERAIL_PACK_CORE_FLOOR } from "../../src/engine/index.js";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval, skippedPart } from "../support/approvals.js";
import { auditSettled } from "../support/audit.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { addPack, awaitingPostBreakingPackRelease, compatibleEarlierRelease } from "../support/pack-add.js";
import { setUpRerail } from "../support/install.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor } from "../support/scripted-agent.js";
import { commitFiles } from "../support/situations.js";
import type { EffectiveRule } from "../support/state-checks.js";

/** npx downloads core and its engine package; a pack downloads on add. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 600_000;

const PACK_PREFIX = "@neralabs/rerail-pack-";

/**
 * How long the Rule packs page has to draw what the daemon holds: its first read, or the read the change stream asks for
 * after a pack changes (the stream's 5 s beat, then at most the 5 s read pace), with room to spare.
 */
const REDRAW_TIMEOUT_MS = 30_000;

const run = promisify(execFile);

/** What `npm view <spec> <field> --json` prints, parsed; undefined when npm prints nothing. */
async function npmField<T>(spec: string, field: string): Promise<T | undefined> {
  const { stdout } = await run("npm", ["view", spec, field, "--json"], { shell: process.platform === "win32", maxBuffer: 64 * 1024 * 1024 });
  return stdout.trim() === "" ? undefined : (JSON.parse(stdout) as T);
}

/**
 * The newest release of `npmName` older than `version` whose peer range on core takes `core` (excluding pre-0.3.0 packs
 * rejected on 0.3.0+ cores), or undefined when there is none. A prerelease is never an earlier release: it is no state
 * a user is upgrading from.
 */
async function earlierRelease(npmName: string, version: string, core: string): Promise<string | undefined> {
  const published = await npmField<string | string[]>(npmName, "versions");
  return compatibleEarlierRelease([published ?? []].flat(), version, core, (each) => npmField<string>(`${npmName}@${each}`, `peerDependencies.${CORE_PACKAGE}`));
}

/**
 * The pack this run upgrades: the first of the candidate set's packs, in npm name order, with an earlier release the
 * candidate's core takes. Picking by order keeps the choice the same from run to run while the set does not change.
 * Returns undefined only during the post-breaking-floor window when every pack is still at `RERAIL_PACK_CORE_FLOOR`.
 */
async function pickPack(candidate: CandidateSet): Promise<{ id: string; npmName: string; earlier: string; latest: string } | undefined> {
  for (const [npmName, latest] of Object.entries(candidate.packs).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))) {
    const earlier = await earlierRelease(npmName, latest, candidate.core);
    if (earlier !== undefined) return { id: npmName.slice(PACK_PREFIX.length), npmName, earlier, latest };
  }
  if (awaitingPostBreakingPackRelease(candidate.core, candidate.packs)) return undefined;
  throw new Error(`no pack of the candidate set has an earlier release that core ${candidate.core} takes, so there is no pack to upgrade: ${Object.entries(candidate.packs).map(([name, version]) => `${name}@${version}`).join(", ")}`);
}

/** The pack the person makes in the repository. */
const PACK_ID = "journey-lint";
const PACKAGE_NAME = "rerail-pack-journey-lint";
const PACK_VERSION = "1.0.0";
/** Where the pack lives in the repository, relative to its root. */
const PACK_FOLDER = "packs/journey-lint";
/** How soon the daemon's recommendations see a file committed after it last scanned the checkout: its minute, and a margin. */
const RESCAN_WITHIN_MS = 75_000;

/** A rule of the pack: it forbids a call to one function, and ships the example that calls it and the fix that does not. */
interface PackRule {
  id: string;
  title: string;
  marker: string;
  /** The example's path, inside the rule's scope. */
  path: string;
}

const RULES: PackRule[] = [
  { id: "journey-no-legacy-fetch", title: "No legacyFetch call", marker: "legacyFetch", path: "src/legacy-fetch.ts" },
  { id: "journey-no-debug-dump", title: "No debugDump call", marker: "debugDump", path: "src/debug-dump.ts" },
];

const caughtText = (rule: PackRule): string => `${rule.marker}();\n`;
const passesText = (): string => "current();\n";

/** The rule document, in `rerail.policy/v1` as `docs/language-packs.md` shows one. */
function ruleDocument(rule: PackRule): unknown {
  const message = `Do not call ${rule.marker}(): it is gone.`;
  return {
    format: "rerail.policy/v1",
    id: rule.id,
    revision: 1,
    mode: "steer",
    description: message,
    scope: { include: ["src/**/*.ts"], exclude: [] },
    clauses: [
      {
        id: "gone-call",
        forbid: { regex: { source: "file.content", pattern: `\\b${rule.marker}\\(` } },
        violation: { code: `${rule.marker.toUpperCase()}_CALL`, anchor: "witness.span", message },
      },
    ],
  };
}

/** Writes the pack's folder: `package.json`, `pack.json` and `rules/<id>.json` per rule. */
function writePackFolder(folder: string): void {
  mkdirSync(join(folder, "rules"), { recursive: true });
  const write = (file: string, content: unknown): void => writeFileSync(join(folder, file), `${JSON.stringify(content, null, 2)}\n`);
  write("package.json", {
    name: PACKAGE_NAME,
    version: PACK_VERSION,
    license: "Apache-2.0",
    files: ["pack.json", "rules"],
    peerDependencies: { [CORE_PACKAGE]: ">=0.1.0-0" },
    peerDependenciesMeta: { [CORE_PACKAGE]: { optional: true } },
  });
  write("pack.json", {
    format: "rerail.rule-pack/v1",
    id: PACK_ID,
    name: "Journey lint",
    category: "framework",
    covers: "A project's own rules: no calls to the functions it retired.",
    reason: "matches TypeScript source",
    match: { any: [{ files: ["src/**/*.ts"], label: "TypeScript source" }] },
    rules: RULES.map((rule) => ({
      id: rule.id,
      document: `rules/${rule.id}.json`,
      title: rule.title,
      group: "Journey lint",
      examples: { caught: { path: rule.path, text: caughtText(rule) }, passes: { path: rule.path, text: passesText() } },
    })),
  });
  for (const rule of RULES) write(`rules/${rule.id}.json`, ruleDocument(rule));
}

describe("packs: a published pack updated and removed, and a pack made in the repository", () => {
  let sandbox: Sandbox | undefined;
  let repositoryKey = "";
  let core = "";
  let failed = false;
  let predates = false;
  let pack = { id: "", npmName: "", earlier: "", latest: "" };
  let skipUpgradeReason: string | undefined;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const checkout = (): string => realpathSync(installed().repo);
  const packFolder = (): string => join(installed().rerailHome, "packs", "node_modules", pack.npmName);
  const ownRules = async (): Promise<EffectiveRule[]> =>
    (await daemonClient(installed()).get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repositoryKey, checkout: checkout() })).rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === pack.id);
  const review = sandboxReview("packs", () => installed(), () => core);

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    const picked = await pickPack(candidate);
    if (picked === undefined) {
      skipUpgradeReason = `no published pack has an earlier release compatible with ${RERAIL_PACK_CORE_FLOOR}+ core ${candidate.core} yet`;
      console.warn(`pack upgrade skipped: ${skipUpgradeReason}`);
    } else {
      pack = picked;
      console.warn(`pack upgrade: ${pack.npmName} from ${pack.earlier} to ${pack.latest}`);
    }
    sandbox = await createSandbox({ name: "packs", repo: "empty" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    predates = await candidatePredatesApprovalRemoval(sandbox);
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`packs failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  /** Runs `rerail packs <args>` as a person and expects it to succeed. */
  const packs = async (...args: string[]): Promise<string> => {
    const result = await installed().rerail(["packs", ...args]);
    expect(result.status, `rerail packs ${args.join(" ")}\n${result.stdout}\n${result.stderr}`).toBe(0);
    return result.stdout;
  };

  /**
   * What the command line and the daemon say about the pack now: `version`, or that it is gone (`null`). `packs list`
   * and `GET /api/rule-packs` name the version; the repository's rules are the installed `pack.json`'s, or none.
   */
  async function expectPackAt(version: string | null): Promise<void> {
    const list = await packs("list");
    const listed = new RegExp(`^\\s+${pack.id}@(\\S+)`, "mu").exec(list)?.[1];
    expect(listed ?? null, "the version `packs list` shows").toBe(version);
    const { packs: loaded } = await daemonClient(installed()).get<{ packs: Array<{ id: string; version: string }> }>("/api/rule-packs");
    expect(loaded.find((each) => each.id === pack.id)?.version ?? null, "the version GET /api/rule-packs shows").toBe(version);

    // Retried: the daemon picks a pack change up without a restart, a moment after the command returns.
    const wanted = version === null ? [] : (JSON.parse(readFileSync(join(packFolder(), "pack.json"), "utf8")) as { rules: Array<{ id: string }> }).rules.map((rule) => rule.id).sort();
    await expect.poll(async () => (await ownRules()).map((rule) => rule.rule.id).sort(), { message: `the pack's rules in /api/repository/rules at ${version ?? "none"}` }).toEqual(wanted);
  }

  /** The dashboard's Rule packs page for the repository, opened fresh. */
  const openPacksPage = (): ReturnType<typeof openDashboard> =>
    openDashboard(installed(), `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout())}#packs`);
  const addedCount = (page: Page) => page.locator("#content .ghead h2 .n2").first();
  const packRow = (page: Page) => page.locator(`[data-act="viewpack"][data-i="${pack.id}"]`).first();

  /**
   * The Rule packs page shows the pack installed at `version` and added. Only a page that drew loaded data can: it
   * draws "0 of 0 added" before its first read answers, so the count waits for the page's data.
   */
  async function expectPageShowsAdded(page: Page, version: string): Promise<void> {
    await expectPage(addedCount(page)).toHaveText("1 of 1 added", { timeout: REDRAW_TIMEOUT_MS });
    await expectPage(packRow(page).locator(`[title$="on this computer"]`)).toHaveText(`v${version}`);
    await expectPage(packRow(page).locator(".added")).toHaveCount(1);
  }

  /** A fresh Rule packs page shows the pack at `version`, added: the journey review's step `stepId`. */
  async function expectFreshPageShowsAdded(version: string, stepId: "added-page" | "updated-page"): Promise<void> {
    const dashboard = await openPacksPage();
    try {
      const { page } = dashboard;
      await review.step(stepId, async (step) => {
        await expectPageShowsAdded(page, version);
        step.acted(Date.now() - dashboard.openedAt);
        await step.screenshot(page, [
          { locator: packRow(page).locator(`[title$="on this computer"]`), label: "The version installed" },
          { locator: addedCount(page), label: "The pack, added" },
        ]);
      });
    } finally {
      await dashboard.close();
    }
  }

  describe("1. a published pack", () => {
    it("is added at the earlier version, with its rules in the repository", async (context) => {
      if (skipUpgradeReason !== undefined) context.skip(skipUpgradeReason);
      // No page is asked here: a page with no pack draws what a page that has not read yet draws.
      await expectPackAt(null);
      // Only `packs add` is timed: the wait for its rules to be listed after it is the journey's check.
      await review.step("add", async (step) => step.text(await addPack(installed(), { args: [`${pack.id}@${pack.earlier}`], packId: pack.id, repositoryKey, run: step.typed })));
      await expectPackAt(pack.earlier);
      await expectFreshPageShowsAdded(pack.earlier, "added-page");
    }, STEP_TIMEOUT_MS);

    it("is updated to the candidate's version, keeping its rules in the repository", async (context) => {
      if (skipUpgradeReason !== undefined) context.skip(skipUpgradeReason);
      await review.step("update", async (step) => step.text(await step.typed(() => packs("update"))));
      await expectPackAt(pack.latest);
      await expectFreshPageShowsAdded(pack.latest, "updated-page");
    }, STEP_TIMEOUT_MS);

    it("is removed, and its rules leave the repository", async (context) => {
      if (skipUpgradeReason !== undefined) context.skip(skipUpgradeReason);
      // The page is opened before the removal and seen to draw the pack added, so the empty state it then reaches can only
      // come from a later read of the daemon's: the page's first draw, before any data, is the same empty state.
      const dashboard = await openPacksPage();
      try {
        await expectPageShowsAdded(dashboard.page, pack.latest);
        await review.step("remove", async (step) => step.text(await step.typed(() => packs("remove", pack.id))));
        await expectPackAt(null);
        // The page reads again when the daemon's change stream says the installed packs changed (at most every 5 s), and
        // only that read sets the listed packs to none. The sandbox's page lists no published packs, so none is left.
        await expectPage(addedCount(dashboard.page)).toHaveText("0 of 0 added", { timeout: REDRAW_TIMEOUT_MS });
        await expectPage(packRow(dashboard.page)).toHaveCount(0);
      } finally {
        await dashboard.close();
      }
    }, STEP_TIMEOUT_MS);
  });

  describe("2. a pack made in the repository", () => {
    /** The review shows the first rule's edit and fix, as a person meets them; the other rule's are the same steps, unrecorded. */
    const unrecorded = sandboxReview("packs", () => installed(), () => core, { record: false });
    const folderPackRules = async (): Promise<EffectiveRule[]> =>
      (await daemonClient(installed()).get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repositoryKey, checkout: checkout() })).rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === PACK_ID);

    it("is added and on, steers a session on each rule's example, is shown on the dashboard, and nothing asks for an approval", async (context) => {
      const rerail = installed();
      const api = daemonClient(rerail);
      // The person's project gets its first TypeScript file, which the pack's rules and its recommendation match.
      commitFiles(rerail, { "src/index.ts": "export const answer = 42;\n" }, "The first source file");
      writePackFolder(join(rerail.repo, PACK_FOLDER));

      // Only `packs add` is timed: the wait for its rules to be listed after it is the journey's check.
      await review.step("add-own", async (step) => step.text(await addPack(rerail, { args: [`./${PACK_FOLDER}`], packId: PACK_ID, repositoryKey, cwd: rerail.repo, run: step.typed })));

      // Installed, at its folder's version, and listed by its package name with the folder it came from.
      await review.step("list-own", async (step) => {
        const list = await step.typed(() => rerail.rerail(["packs", "list"]));
        step.text(list.stdout);
        expect(list.status, list.stderr).toBe(0);
        expect(list.stdout).toContain(`${PACKAGE_NAME}@${PACK_VERSION}`);
      });
      const loaded = await api.get<{ packs: Array<{ id: string; version: string }>; skipped?: unknown[] }>("/api/rule-packs");
      expect(loaded.skipped ?? [], "packs left out").toEqual([]);
      expect(loaded.packs.find((each) => each.id === PACK_ID)).toMatchObject({ version: PACK_VERSION });

      const attachment = { sourceKind: "pack", sourceId: PACK_ID };

      // Added to the repository: both rules are listed, on and loaded.
      const own = await folderPackRules();
      expect(own.map((rule) => rule.rule.id).sort(), `${PACK_ID}'s rules in /api/repository/rules`).toEqual(RULES.map((rule) => rule.id).sort());
      expect(own.filter((rule) => !rule.on || rule.inactive !== undefined || rule.configError !== null).map((rule) => `${rule.rule.id}: ${rule.inactive?.reason ?? rule.configError ?? "off"}`)).toEqual([]);

      // The pack's files match this repository, so it is recommended for it, and the recommendation command runs. The
      // daemon rescans a checkout's files at most once a minute (RECOMMENDATION_CACHE_MS, src/engine/catalog/rule-packs.ts),
      // and a read in section 1 may predate src/index.ts: the recommendation can take that long.
      await vi.waitFor(async () => {
        const { recommendations } = await api.get<{ recommendations: Array<{ packId: string; ruleCount: number }> }>("/api/rule-packs/recommendations", { repository: repositoryKey, checkout: checkout() });
        expect(recommendations.find((each) => each.packId === PACK_ID), "the pack among the recommendations").toMatchObject({ ruleCount: RULES.length });
      }, { timeout: RESCAN_WITHIN_MS, interval: 2_000 });
      const recommended = await rerail.rerail(["packs", "recommend"]);
      expect(recommended.status, `${recommended.stdout}\n${recommended.stderr}`).toBe(0);

      // A person removes the pack from the repository and adds it back, as the dashboard's Rule packs page does.
      await api.put("/api/repository/attachments", { repository: repositoryKey, checkout: checkout(), remove: [attachment] });
      expect((await folderPackRules()).map((rule) => rule.rule.id), "rules after the pack is removed from the repository").toEqual([]);
      await api.put("/api/repository/attachments", { repository: repositoryKey, checkout: checkout(), add: [attachment] });
      expect((await folderPackRules()).filter((rule) => rule.on).map((rule) => rule.rule.id).sort(), "rules after the pack is added back").toEqual(RULES.map((rule) => rule.id).sort());

      // Each rule steers a session that breaks it, and the fix is not steered.
      const sessionId = "packs-own";
      if (predates) await skippedPart(context, `${PACK_ID} steers`, APPROVAL_GUARD_SKIP_REASON);
      const session = scriptedSession(rerail, "claude-code", sessionId);
      await session.start();
      try {
        if (!predates) {
          for (const rule of RULES) {
            const ruleReview = rule === RULES[0] ? review : unrecorded;
            await ruleReview.step("broken", async (step) => {
              const broken = await step.agentCall(session, () => session.write(rule.path, caughtText(rule)));
              expect(steerFor(rule.path, broken), `${rule.id} steers the session that breaks it:\n${broken.output}`).toBeDefined();
              expect(broken.output).toContain(`[${rule.id}]`);
            });
            await auditSettled(api, sessionId);
            const own = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: rule.id, since: "0", limit: "200" });
            expect(own.violations.map((violation) => violation.logged), `${rule.id}: the session's own findings, steered`).toEqual([false]);
            await ruleReview.step("fixed", async (step) => {
              const fixed = await step.agentCall(session, () => session.write(rule.path, passesText()));
              expect(fixed.steers, `${rule.id}'s fix is not steered:\n${fixed.output}`).toEqual([]);
            });
          }
        }

        // The dashboard's Rule packs page lists the pack as added, at its version, with its rules.
        const dashboard = await openDashboard(rerail, `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout())}#packs`);
        try {
          const { page } = dashboard;
          const row = page.locator(`[data-act="viewpack"][data-i="${PACK_ID}"]`).first();
          await review.step("packs-page", async (step) => {
            await expectPage(row).toContainText(`v${PACK_VERSION}`);
            await expectPage(row).toContainText("Added");
            await expectPage(row).toContainText(`${RULES.length} rules`);
            step.acted(Date.now() - dashboard.openedAt);
            await step.screenshot(page, [{ locator: row, label: "The pack, added, at its version, with its rules" }]);
          });
        } finally {
          await dashboard.close();
        }

        // The Sessions page counts the session's own findings, one per rule.
        if (!predates) {
          const sessions = await openDashboard(rerail, `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout())}&sessionId=${encodeURIComponent(sessionId)}#sessions`);
          try {
            await expectPage(sessions.page.locator(".shead")).toContainText(`${RULES.length} violations`);
          } finally {
            await sessions.close();
          }
        }

        await assertNothingAsksForApproval(rerail, sessionId, context);
      } finally {
        await session.stop();
      }
    }, 1_800_000);
  });
});
