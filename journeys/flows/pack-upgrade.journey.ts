/**
 * F3, a published pack added at an earlier version, updated and removed (`.design-release-journeys.md`, "5. Hand-written
 * flows"). In a new repository with the candidate set up, a person runs `rerail packs add <pack>@<earlier version>`, then
 * `rerail packs update`, then `rerail packs remove <pack>`. After each, `rerail packs list`, `GET /api/rule-packs` and the
 * dashboard's Rule packs page agree on the pack's version (or that it is gone), and the pack's rules, the ones its
 * installed `pack.json` lists, are in `GET /api/repository/rules` or not.
 *
 * The pack is the first of the candidate set's, by npm name, that has an earlier release the candidate's core accepts
 * (`earlierRelease`). The journey fails, rather than skips, when no pack has one: it would then check nothing of an upgrade.
 */
import { execFile } from "node:child_process";
import { readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { expect as expectPage, type Page } from "@playwright/test";
import { gt, lt, prerelease, satisfies } from "semver";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { addPack } from "../support/pack-add.js";
import { setUpRerail } from "../support/install.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import type { EffectiveRule } from "../support/state-checks.js";

const PACK_PREFIX = "@neralabs/rerail-pack-";

/** npx downloads core and its engine package; the pack downloads on add. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 600_000;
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
 * The newest release of `npmName` older than `version` whose peer range on core takes `core`, or undefined when there is
 * none. A prerelease is never an earlier release: it is no state a user is upgrading from.
 */
async function earlierRelease(npmName: string, version: string, core: string): Promise<string | undefined> {
  const published = await npmField<string | string[]>(npmName, "versions");
  const earlier = [published ?? []].flat().filter((each) => prerelease(each) === null && lt(each, version)).sort((a, b) => (gt(a, b) ? -1 : 1));
  for (const each of earlier) {
    const range = (await npmField<string>(`${npmName}@${each}`, `peerDependencies.${CORE_PACKAGE}`)) ?? "*";
    if (satisfies(core, range, { includePrerelease: true })) return each;
  }
  return undefined;
}

/**
 * The pack this run upgrades: the first of the candidate set's packs, in npm name order, with an earlier release the
 * candidate's core takes. Picking by order keeps the choice the same from run to run while the set does not change.
 */
async function pickPack(candidate: CandidateSet): Promise<{ id: string; npmName: string; earlier: string; latest: string }> {
  for (const [npmName, latest] of Object.entries(candidate.packs).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))) {
    const earlier = await earlierRelease(npmName, latest, candidate.core);
    if (earlier !== undefined) return { id: npmName.slice(PACK_PREFIX.length), npmName, earlier, latest };
  }
  throw new Error(`no pack of the candidate set has an earlier release that core ${candidate.core} takes, so there is no pack to upgrade: ${Object.entries(candidate.packs).map(([name, version]) => `${name}@${version}`).join(", ")}`);
}

describe("a published pack, added at an earlier version, updated and removed", () => {
  let sandbox: Sandbox | undefined;
  let repositoryKey = "";
  let core = "";
  let failed = false;
  let pack = { id: "", npmName: "", earlier: "", latest: "" };

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const checkout = (): string => realpathSync(installed().repo);
  const packFolder = (): string => join(installed().rerailHome, "packs", "node_modules", pack.npmName);
  const ownRules = async (): Promise<EffectiveRule[]> =>
    (await daemonClient(installed()).get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repositoryKey, checkout: checkout() })).rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === pack.id);
  const review = sandboxReview("pack-upgrade", () => installed(), () => core);

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    pack = await pickPack(candidate);
    console.warn(`pack upgrade: ${pack.npmName} from ${pack.earlier} to ${pack.latest}`);
    sandbox = await createSandbox({ name: "pack-upgrade", repo: "empty" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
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
    if (failed) console.error(`pack-upgrade failed; its sandbox is kept at ${sandbox.root}`);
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

  it("is added at the earlier version, with its rules in the repository", async () => {
    // No page is asked here: a page with no pack draws what a page that has not read yet draws.
    await expectPackAt(null);
    // Only `packs add` is timed: the wait for its rules to be listed after it is the journey's check.
    await review.step("add", async (step) => step.text(await addPack(installed(), { args: [`${pack.id}@${pack.earlier}`], packId: pack.id, repositoryKey, run: step.typed })));
    await expectPackAt(pack.earlier);
    await expectFreshPageShowsAdded(pack.earlier, "added-page");
  }, STEP_TIMEOUT_MS);

  it("is updated to the candidate's version, keeping its rules in the repository", async () => {
    await review.step("update", async (step) => step.text(await step.typed(() => packs("update"))));
    await expectPackAt(pack.latest);
    await expectFreshPageShowsAdded(pack.latest, "updated-page");
  }, STEP_TIMEOUT_MS);

  it("is removed, and its rules leave the repository", async () => {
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
