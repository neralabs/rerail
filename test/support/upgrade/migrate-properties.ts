/**
 * The two seeded properties of the whole upgrade path, `rerail migrate` (`applyMigration` with every step,
 * `UPGRADE_STEPS`), each run for one seed, over a repository and a Rerail home as 0.2.x left them
 * (`migration-state.ts`). The files of test/upgrade/ that run them share their seeds (`seed-shares.ts`).
 *
 * - No loss: every rule id, pack entry and setting the 0.2.x state held is, after, where a reader finds it (a file of the
 *   repository, `.rerail/rerail.json` or `.rerail/packs.json`, a database row), or an item of the report; every item
 *   refused says why. No file outside `.rerail` folders changes.
 * - Ids kept: every rule file the run wrote names a rule id the state held.
 * - Idempotence: a second run changes no bytes or rows; admitted inputs finish, while input-classified malformed
 *   metadata or unclosed tests keep exactly configuration waiting behind the matching explicit dependency refusals.
 * - A modelled synchronous filesystem fault, then a run: what a run without the fault leaves (`crash.ts` lists limits).
 * - Determinism: the same state elsewhere migrates to the same files and the same report.
 * - `rerail update`'s part (`pendingMigrations`, `migrateLibraryRulesOnRefresh`) writes no file of the repository.
 */
import type * as Fs from "node:fs";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import { migrateLibraryRulesOnRefresh, UPGRADE_STEPS } from "../../../src/cli/index.js";
import { pendingMigrations, planMigration, runningCoreVersion, type MigrationDocument } from "../../../src/engine/index.js";
import { removeFolderSync } from "../platform/remove-folder.js";
import { crashes } from "./crash.js";
import { comparable, losses } from "./losses.js";
import { expectConfigurationUnchanged, migrated, planted, RUN_TIMEOUT, sandboxFolder, snapshot } from "./migration-state.js";
import { random } from "./random.js";
import { readTree, treeChanges } from "./trees.js";

/** Loses nothing, keeps ids, is idempotent and deterministic, and update writes no repository file, from `seed`'s state. */
export async function expectNoLoss(seed: number): Promise<void> {
  const state = await planted(seed);
  const before = snapshot(state);

  // `rerail update`'s part writes nothing in the repository.
  pendingMigrations({ home: state.home, repository: state.root, coreVersion: runningCoreVersion() });
  await migrateLibraryRulesOnRefresh(state.home, { io: { interactive: false, say: () => undefined, warn: () => undefined } });
  expect(treeChanges(before.tree, readTree(state.root)), `seed ${seed}: update's part`).toEqual([]);

  // A plan writes nothing anywhere.
  await planMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true, answers: state.answers });
  expect(treeChanges(before.tree, readTree(state.root)), `seed ${seed}: the plan`).toEqual([]);

  const document = await migrated(state);
  const after = snapshot(state);
  expect(losses(state, before, after, document.steps.flatMap(step => step.items.map(item => ({ ...item, applied: step.applied })))), `seed ${seed}`).toEqual([]);
  expect(document.steps.filter(step => step.converged === false).map(step => step.step), `seed ${seed}: steps that did not converge: ${JSON.stringify(document.steps.filter(step => step.converged === false))}`).toEqual([]);

  const again = await migrated(state);
  const { missingPeerPacks, bomPackagePacks, channelFloor, refusedRules, truncatedRules } = state.blocked;
  const truncatedByPath = new Map(truncatedRules.map(rule => [rule.path, rule]));
  // `truncated` slices at a random byte offset that can land on a valid prefix (for example, a clause-less policy
  // or between `.test` blocks), so only cross-run consistency and valid refusal metadata are checked for it here;
  // deterministic fatal mutations (`no-end`, `nul`, `engine-future`, `bom`) are strictly derived from input facts.
  const firstSyntaxRefused = document.steps.find(step => step.step === "rule-syntax")!.items.filter(item => item.outcome === "refuse");
  const truncatedRefused = firstSyntaxRefused.filter(item => item.from !== undefined && truncatedByPath.has(item.from));
  const barriers = [
    ...(channelFloor === undefined ? [] : ["custom-rules"]),
    ...(missingPeerPacks.length === 0 && bomPackagePacks.length === 0 ? [] : ["repository-packs"]),
    ...(refusedRules.length === 0 && truncatedRefused.length === 0 ? [] : ["rule-syntax"]),
  ];
  const expectedPending = barriers.length === 0 ? [] : ["configuration"];
  expect(again.steps.filter(step => step.pending).map(step => step.step),
    `seed ${seed}: pending after a run; refusals: ${JSON.stringify(again.refused)}`).toEqual(expectedPending);
  expect(again.pending).toBe(barriers.length > 0);
  for (const report of [document, again]) {
    expect(report.steps.filter(step => step.waiting !== null).map(step => step.step), `seed ${seed}: waiting frontier`).toEqual(expectedPending);
    expect(report.steps.flatMap(step => step.questions), `seed ${seed}: unanswered questions`).toEqual([]);
    expect(report.steps.filter(step => step.stopped !== null || step.converged === false), `seed ${seed}: failed steps`).toEqual([]);
    if (barriers.length === 0) continue;
    expect(report.steps.filter(step => step.scope === "repository" && step.items.some(item => item.outcome === "refuse")).map(step => step.step)).toEqual(barriers);
    const packs = report.steps.find(step => step.step === "repository-packs")!;
    const packRefusals = packs.items.filter(item => item.outcome === "refuse");
    expect(packRefusals.map(item => JSON.stringify([item.kind, item.id, item.from])).sort())
      .toEqual([...missingPeerPacks, ...bomPackagePacks].map(path => JSON.stringify(["pack", path, `${path}/package.json`])).sort());
    for (const item of packRefusals) {
      if (missingPeerPacks.includes(item.id)) {
        expect(item.reason).toBe(`${item.id}/package.json names no range of Rerail versions, so no release loads the pack`);
      } else {
        expect(item.reason).toContain(`${item.id}/package.json is not valid JSON:`);
      }
    }
    if (channelFloor !== undefined) {
      const custom = report.steps.find(step => step.step === "custom-rules")!;
      expect(custom.items.filter(item => item.outcome === "refuse").map(item => [item.kind, item.id, item.from, item.reason])).toEqual([[
        "file", ".rerail/rerail.json", join(state.root, ".rerail/rerail.json"),
        `.rerail/rerail.json names a channel, which Rerail reads from 0.3.3, but its core ${channelFloor} admits earlier releases, which would refuse it. Write "core": ">=0.3.3-0" in .rerail/rerail.json.`,
      ]]);
    }
    const syntax = report.steps.find(step => step.step === "rule-syntax")!;
    const refused = syntax.items.filter(item => item.outcome === "refuse");
    const refusedByPath = new Map(refusedRules.map(rule => [rule.path, rule]));
    const expectedSyntaxKeys = [
      ...refusedRules.map(rule => JSON.stringify([rule.kind, rule.id, rule.path])),
      ...truncatedRefused.map(item => JSON.stringify([item.kind, item.id, item.from])),
    ].sort();
    expect(refused.map(item => JSON.stringify([item.kind, item.id, item.from])).sort()).toEqual(expectedSyntaxKeys);
    for (const item of refused) {
      const known = item.from === undefined ? undefined : refusedByPath.get(item.from);
      if (known !== undefined) {
        if (known.mutation === "no-end") {
          expect(item.reason).toContain("cannot load it");
          expect(item.reason).toContain("nor its automatic port");
          expect(item.reason).toContain("expected `.end`");
          expect(item.reason).toContain(item.from);
        } else if (known.mutation === "nul") {
          expect(item.reason).toContain("cannot load it");
          expect(item.reason).toContain("does not read as .rerail");
        } else if (known.mutation === "engine-future") {
          expect(item.reason).toContain("written for a later Rerail");
        } else {
          expect(item.reason).toContain("does not read as .rerail");
        }
      } else {
        const candidate = item.from === undefined ? undefined : truncatedByPath.get(item.from);
        expect(candidate, `seed ${seed}: unexpected rule-syntax refusal ${JSON.stringify(item)}`).toBeDefined();
        expect(item.kind === "rule" ? item.id === candidate!.id : item.kind === "file" && item.id === candidate!.path).toBe(true);
        expect((item.reason ?? "").trim()).not.toBe("");
      }
    }
    const configuration = report.steps.find(step => step.step === "configuration")!;
    expect(configuration.pending).toBe(true);
    expect(configuration.applied).toBe(false);
    expect(configuration.waiting).toBe(`Configuration waits for unresolved repository migrations: ${barriers.join(", ")}. Resolve their reports before rerunning. If an invalid manifest is their only blocker, review rerail migrate --only configuration, then repair it first with rerail migrate --apply --repository-files --only configuration.`);
  }
  if (barriers.length > 0) {
    expectConfigurationUnchanged(before.tree, after.tree);
    for (const path of [...missingPeerPacks, ...bomPackagePacks]) expect(after.tree[`${path}/package.json`]).toEqual(before.tree[`${path}/package.json`]);
  }
  const twice = snapshot(state);
  expect(treeChanges(after.tree, twice.tree), `seed ${seed}: a second run, the repository`).toEqual([]);
  expect(treeChanges(after.home, twice.home), `seed ${seed}: a second run, the home`).toEqual([]);
  expect(twice.rows, `seed ${seed}: a second run, the database`).toEqual(after.rows);

  const elsewhere = await planted(seed);
  // The update and plan can change machine-owned state; compare the same operation sequence in both homes.
  pendingMigrations({ home: elsewhere.home, repository: elsewhere.root, coreVersion: runningCoreVersion() });
  await migrateLibraryRulesOnRefresh(elsewhere.home, { io: { interactive: false, say: () => undefined, warn: () => undefined } });
  await planMigration({ home: elsewhere.home, repository: elsewhere.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true, answers: elsewhere.answers });
  const there = await migrated(elsewhere);
  expect(comparable(there, elsewhere), `seed ${seed}: the same state elsewhere`).toBe(comparable(document, state));
  expect(treeChanges(after.tree, readTree(elsewhere.root)), `seed ${seed}: the same state elsewhere`).toEqual([]);
}

/**
 * Leaves, after a crash at any change and a run, what a run without the crash leaves, from `seed`'s state. `fs` is the
 * calling file's spied `node:fs` (`vi.mock("node:fs", { spy: true })`), which `crashes` needs.
 */
export async function expectCrashRecovery(fs: typeof Fs, seed: number): Promise<void> {
  // Reuse one sandbox path across clean and crash runs so checkout-scoped settings hash to the exact same `row_digest`.
  // Run one uninstrumented pass first so content-keyed rule caches are warm before recording crash points.
  const sandbox = sandboxFolder();
  const warm = await planted(seed, "normal", sandbox);
  await migrated(warm);
  const expected = snapshot(warm, true);
  removeFolderSync(sandbox);
  mkdirSync(sandbox, { recursive: true });
  const clean = await planted(seed, "normal", sandbox);
  const { record } = await crashes(fs, () => migrated(clean), { reads: [clean.root, clean.home] });
  // The fast tier tries a few points of each seed; the fuzz workflow tries every point (`all`), deterministically
  // shuffled so a run cut short by the budget samples points across all stages, not only the earliest.
  const every = process.env.RERAIL_UPGRADE_CRASH_POINTS === "all";
  const draw = random(seed * 7_919);
  const points = every
    ? draw.shuffle(record.points.map((_, at) => at))
    : [...new Set(Array.from({ length: Math.min(4, record.points.length) }, () => draw.int(0, record.points.length - 1)))];
  const rawBudget = process.env.RERAIL_UPGRADE_CRASH_BUDGET_MS;
  const budgetMs = rawBudget !== undefined && /^\d+$/u.test(rawBudget) && Number(rawBudget) > 0
    ? Number(rawBudget)
    : RUN_TIMEOUT * 2;
  // Measure the crash-loop budget after warm-up and recording, capped at 2x RUN_TIMEOUT so an in-flight point has
  // headroom before the 4x RUN_TIMEOUT test timeout.
  const crashDeadline = Date.now() + Math.min(budgetMs, RUN_TIMEOUT * 2);
  const differing: string[] = [];
  let tried = 0;
  for (let index = 0; index < points.length; index += 1) {
    if (index > 0 && Date.now() >= crashDeadline) break;
    tried += 1;
    const at = points[index]!;
    removeFolderSync(sandbox);
    mkdirSync(sandbox, { recursive: true });
    const state = await planted(seed, "normal", sandbox);
    const crashed = await crashes(fs, () => migrated(state), { at, partial: draw.chance(0.5), reads: [state.root, state.home] });
    expect(crashed.record.died, `seed ${seed} at=${at}/${record.points.length} (${record.points[at]}), state points=${crashed.record.points.length}`).toBe(true);
    let rerun: MigrationDocument;
    try {
      rerun = await migrated(state);
    } catch (error) {
      differing.push(`crash at ${record.points[at]}: the run after it threw ${error instanceof Error ? error.message : String(error)}`);
      continue;
    }
    const after = snapshot(state, true);
    const changes = [...treeChanges(expected.tree, after.tree), ...treeChanges(expected.home, after.home).map(line => `home: ${line}`)];
    for (const [table, rows] of Object.entries(after.rows)) {
      const was = new Set(expected.rows[table]);
      const is = new Set(rows);
      for (const row of rows) if (!was.has(row)) changes.push(`database: + ${table} ${row.slice(0, 160)}`);
      for (const row of expected.rows[table] ?? []) if (!is.has(row)) changes.push(`database: - ${table} ${row.slice(0, 160)}`);
    }
    if (changes.length > 0) differing.push(`crash at ${record.points[at]}, then a run (pending: ${rerun.pending}): ${changes.join("; ").slice(0, 600)}`);
  }
  expect(differing, `seed ${seed} (tried ${tried}/${points.length} crash points)`).toEqual([]);
}
