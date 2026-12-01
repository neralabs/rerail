/**
 * F5, a pack made in the repository (`.design-release-journeys.md`, "5. Hand-written flows"). A person writes a pack as a
 * folder inside the repository (`pack.json`, `package.json` and a rule document per rule, each rule with the example it
 * catches and the fix that passes; `docs/language-packs.md`, "Start a pack") and adds it with `rerail packs add <folder>`,
 * once from the repository's root and once, in a sandbox of its own, from the folder that holds the checkout
 * (`docs/rule-packs.md`, "Where `add` adds it"). Either way the pack is installed, listed, added to the repository and on;
 * a scripted Claude Code session that breaks each rule is steered by it, and the fix is not; the dashboard's Rule packs
 * page shows it and the Sessions page counts the session's findings; and nothing asks for an approval.
 *
 * Only the session's own (ongoing) findings count: a scan runs in Log and never steers. A candidate that predates the
 * approval guard's removal may hold a folder pack in Log until a person approves it, so the steering and approval checks
 * are skipped for it, with the reason; the pack being added, listed, on and shown holds on every candidate.
 */
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect as expectPage } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval } from "../support/approvals.js";
import { auditSettled } from "../support/audit.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession } from "../support/scripted-agent.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;

const PACK_ID = "journey-lint";
const PACKAGE_NAME = "rerail-pack-journey-lint";
const PACK_VERSION = "1.0.0";
/** Where the pack lives in the repository, relative to its root. */
const PACK_FOLDER = "packs/journey-lint";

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

interface EffectiveRule {
  rule: { id: string };
  source: { kind: string; id: string };
  on: boolean;
  inactive?: { code: string; reason: string };
  configError: string | null;
}

/** Where `packs add` is run, and the argument that names the pack's folder from there. */
interface Where {
  name: string;
  /** The working directory of `packs add`, from the sandbox. */
  cwd: (sandbox: Sandbox) => string;
  argument: string;
}

const WHERE: Where[] = [
  { name: "the repository's root", cwd: (sandbox) => sandbox.repo, argument: `./${PACK_FOLDER}` },
  { name: "the folder holding the checkout", cwd: (sandbox) => dirname(sandbox.repo), argument: `./repo/${PACK_FOLDER}` },
];

describe.each(WHERE)("a pack made in the repository, added from $name", ({ cwd, argument }) => {
  let sandbox: Sandbox | undefined;
  let repositoryKey = "";
  let predates = false;
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const checkout = (): string => realpathSync(installed().repo);
  const repositoryRules = async (): Promise<EffectiveRule[]> =>
    (await daemonClient(installed()).get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repositoryKey, checkout: checkout() })).rules;
  const ownRules = async (): Promise<EffectiveRule[]> => (await repositoryRules()).filter((rule) => rule.source.kind === "pack" && rule.source.id === PACK_ID);

  beforeAll(async () => {
    // Failed until the pack is added: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: "pack-creation" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    predates = await candidatePredatesApprovalRemoval(sandbox);
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;
    writePackFolder(join(sandbox.repo, PACK_FOLDER));
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`pack-creation failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("is added and on, steers a session on each rule's example, is shown on the dashboard, and nothing asks for an approval", async () => {
    const rerail = installed();
    const api = daemonClient(rerail);

    const added = await rerail.rerail(["packs", "add", argument], { cwd: cwd(rerail) });
    expect(added.status, `${added.stdout}\n${added.stderr}`).toBe(0);

    // Installed, at its folder's version, and listed by its package name with the folder it came from.
    const list = await rerail.rerail(["packs", "list"]);
    expect(list.status, list.stderr).toBe(0);
    expect(list.stdout).toContain(`${PACKAGE_NAME}@${PACK_VERSION}`);
    const { packs, skipped } = await api.get<{ packs: Array<{ id: string; version: string }>; skipped?: unknown[] }>("/api/rule-packs");
    expect(skipped ?? [], "packs left out").toEqual([]);
    expect(packs.find((pack) => pack.id === PACK_ID)).toMatchObject({ version: PACK_VERSION });

    // `packs add` adds the pack to the repository of the checkout it is run in (docs/rule-packs.md, "Where `add` adds it"). The
    // daemon picks the change up a moment after the command returns, so the rules are polled for; nothing adds the pack for it.
    const attachment = { sourceKind: "pack", sourceId: PACK_ID };
    await expect.poll(async () => (await ownRules()).length, { timeout: 30_000, message: `rerail packs add did not add ${PACK_ID} to the repository, as docs/rule-packs.md says it does: no rule of it in /api/repository/rules after 30 s` }).toBeGreaterThan(0);

    // Added to the repository: both rules are listed, on and loaded.
    const own = await ownRules();
    expect(own.map((rule) => rule.rule.id).sort(), `${PACK_ID}'s rules in /api/repository/rules`).toEqual(RULES.map((rule) => rule.id).sort());
    expect(own.filter((rule) => !rule.on || rule.inactive !== undefined || rule.configError !== null).map((rule) => `${rule.rule.id}: ${rule.inactive?.reason ?? rule.configError ?? "off"}`)).toEqual([]);

    // The pack's files match this repository, so it is recommended for it, and the recommendation command runs.
    const { recommendations } = await api.get<{ recommendations: Array<{ packId: string; ruleCount: number }> }>("/api/rule-packs/recommendations", { repository: repositoryKey, checkout: checkout() });
    expect(recommendations.find((each) => each.packId === PACK_ID), "the pack among the recommendations").toMatchObject({ ruleCount: RULES.length });
    const recommended = await rerail.rerail(["packs", "recommend"]);
    expect(recommended.status, `${recommended.stdout}\n${recommended.stderr}`).toBe(0);

    // A person removes the pack from the repository and adds it back, as the dashboard's Rule packs page does.
    await api.put("/api/repository/attachments", { repository: repositoryKey, checkout: checkout(), remove: [attachment] });
    expect((await ownRules()).map((rule) => rule.rule.id), "rules after the pack is removed from the repository").toEqual([]);
    await api.put("/api/repository/attachments", { repository: repositoryKey, checkout: checkout(), add: [attachment] });
    expect((await ownRules()).filter((rule) => rule.on).map((rule) => rule.rule.id).sort(), "rules after the pack is added back").toEqual(RULES.map((rule) => rule.id).sort());

    // Each rule steers a session that breaks it, and the fix is not steered.
    const sessionId = "pack-creation";
    if (predates) console.warn(`${PACK_ID}: steering skipped: ${APPROVAL_GUARD_SKIP_REASON}`);
    const session = scriptedSession(rerail, "claude-code", sessionId);
    await session.start();
    try {
      if (!predates) {
        for (const rule of RULES) {
          const broken = await session.write(rule.path, caughtText(rule));
          expect(broken.steered, `${rule.id} steers the session that breaks it:\n${broken.output}`).toBe(true);
          expect(broken.output).toContain(`[${rule.id}]`);
          await auditSettled(api, sessionId);
          const own = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: rule.id, since: "0", limit: "200" });
          expect(own.violations.map((violation) => violation.logged), `${rule.id}: the session's own findings, steered`).toEqual([false]);
          const fixed = await session.write(rule.path, passesText());
          expect(fixed.steered, `${rule.id}'s fix is not steered:\n${fixed.output}`).toBe(false);
        }
      }

      // The dashboard's Rule packs page lists the pack as added, at its version, with its rules.
      const dashboard = await openDashboard(rerail, `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout())}#packs`);
      try {
        const { page } = dashboard;
        const row = page.locator(`[data-act="viewpack"][data-i="${PACK_ID}"]`).first();
        await expectPage(row).toContainText(`v${PACK_VERSION}`);
        await expectPage(row).toContainText("Added");
        await expectPage(row).toContainText(`${RULES.length} rules`);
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

      await assertNothingAsksForApproval(rerail, sessionId);
    } finally {
      await session.stop();
    }
  }, 1_800_000);
});
