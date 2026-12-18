/**
 * Properties of the whole upgrade path, `rerail migrate` (`applyMigration` with every step, `UPGRADE_STEPS`), over a
 * repository and a Rerail home as 0.2.x left them: the repository's `.rerail/packs.json`, its packs' folders, rules
 * and cases (`worlds.ts`), and a 0.2.7 database whose custom rules, attachments and settings name that repository and
 * its checkout (`homes.ts`). A failure names its seed; `RERAIL_UPGRADE_SEEDS=<seed>-<seed>` runs that case alone, and
 * the fuzz workflow runs many more (`scripts/dev/upgrade-fuzz/run.sh`).
 *
 * - No loss: every rule id, pack entry and setting the 0.2.x state held is, after, where a reader finds it (a file of the
 *   repository, `.rerail/rerail.json` or `.rerail/packs.json`, a database row), or an item of the report; every item
 *   refused says why. No file outside `.rerail` folders changes.
 * - Ids kept: every rule file the run wrote names a rule id the state held.
 * - Idempotence: a second run has nothing pending and changes no byte of the repository or the database's rows.
 * - A crash at any change of the file system, then a run: what a run without the crash leaves.
 * - Determinism: the same state elsewhere migrates to the same files and the same report.
 * - `rerail update`'s part (`pendingMigrations`, `migrateLibraryRulesOnRefresh`) writes no file of the repository.
 */
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
import { migrateLibraryRulesOnRefresh } from "../../src/cli/migration/rule-migration-cli.js";
import { pendingMigrations } from "../../src/engine/migration/pending-migrations.js";
import { applyMigration, planMigration, type MigrationDocument } from "../../src/engine/migration/upgrade-migration.js";
import { UPGRADE_STEPS } from "../../src/cli/migration/upgrade-steps.js";
import { runningCoreVersion } from "../../src/engine/catalog/rule-catalog.js";
import { ruleIdOfText } from "../../src/engine/catalog/worktree-pack.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";
import { crashes } from "../support/upgrade/crash.js";
import { emptyDatabase027, filledDatabase027, rowsOf027, type HomeWorld } from "../support/upgrade/homes.js";
import { random, upgradeSeeds } from "../support/upgrade/random.js";
import { readTree, treeChanges, writeTree, type Tree, type TreeEntry } from "../support/upgrade/trees.js";
import { repositoryWorld, type RepositoryWorld } from "../support/upgrade/worlds.js";

/** Reading `.rerail` rules starts the engine's runner; a run over a drawn state reads several. */
const RUN_TIMEOUT = 240_000;
const REPOSITORY_KEY = "remote:github.com/acme/app";

const folders: string[] = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

/** One drawn 0.2.x state: the repository's root, the home, and what was drawn into each. */
interface State {
  readonly root: string;
  readonly home: string;
  readonly world: RepositoryWorld;
  readonly homeWorld: HomeWorld;
}

/** The state of `seed`, planted in new folders: a Git repository with its files committed, and a home beside it. */
function planted(seed: number): State {
  const base = realpathSync(mkdtempSync(join(tmpdir(), "rerail-upgrade-path-")));
  folders.push(base);
  const draw = random(seed);
  const world = repositoryWorld(draw, seed);
  const root = join(base, "app");
  mkdirSync(root);
  const git = (...args: string[]): void => void execFileSync("git", ["-c", "user.email=t@example.com", "-c", "user.name=T", ...args], { cwd: root, stdio: "ignore" });
  git("init", "--quiet", "--initial-branch=main");
  git("remote", "add", "origin", "https://github.com/acme/app.git");
  writeTree(root, world.tree);
  git("add", "-A");
  git("commit", "--quiet", "-m", "0.2.x");
  const home = join(base, "home");
  mkdirSync(home);
  emptyDatabase027(join(home, "rerail.sqlite"));
  const projects = world.packs.map(pack => pack.path.slice(0, -"/.rerail".length));
  const homeWorld = filledDatabase027(draw, join(home, "rerail.sqlite"), [{ repositoryKey: REPOSITORY_KEY, checkouts: [root], folders: projects, ruleIds: world.ruleIds }]);
  return { root, home, world, homeWorld };
}

async function migrated(state: State): Promise<MigrationDocument> {
  return await applyMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true }, { backup: true });
}

/** What of the home a run leaves that a reader reads: not its backups, its locks, or SQLite's side files. */
function homeTree(home: string): Record<string, TreeEntry> {
  return readTree(home, path => path.startsWith("backups/") || path.startsWith("locks/") || /rerail\.sqlite(-wal|-shm)?$/u.test(path) || path.startsWith("created-rules/"));
}

/** Every item of every step, planned and applied. */
function itemsOf(document: MigrationDocument): { kind: string; id: string; outcome: string; reason?: string }[] {
  return document.steps.flatMap(step => [...step.items]);
}

/** A file of a tree `readTree` read, as UTF-8 text. */
function textOf(entry: TreeEntry | undefined): string | undefined {
  return typeof entry === "string" ? Buffer.from(entry, "latin1").toString("utf8") : undefined;
}

/** The rule ids the rule files of `tree` name (`.rerail` and `.json` under a `.rerail` folder's `rules/`), by file. */
function ruleIdsIn(tree: Tree): Map<string, string> {
  const ids = new Map<string, string>();
  for (const [path, entry] of Object.entries(tree)) {
    if (!/(^|\/)\.rerail\/rules\/[^/]+\.(rerail|json)$/u.test(path)) continue;
    const text = textOf(entry);
    if (text === undefined) continue;
    try {
      const id = ruleIdOfText(path, text);
      if (typeof id === "string") ids.set(path, id);
    } catch {
      // A broken file names no id; it is the same file before and after, which the tree comparison checks.
    }
  }
  return ids;
}

/** The pack entries a tree's configuration lists, by `id` or `path`, from either file. */
function packEntriesIn(tree: Tree): Set<string> {
  const listed = new Set<string>();
  for (const file of [".rerail/packs.json", ".rerail/rerail.json"]) {
    try {
      const parsed = JSON.parse((textOf(tree[file]) ?? "null").replace(/^\uFEFF/u, "")) as { packs?: { id?: string; path?: string }[] } | null;
      for (const entry of parsed?.packs ?? []) listed.add(entry.id ?? entry.path ?? "");
    } catch {
      // Broken: the file itself must then be kept, which the tree comparison checks.
    }
  }
  return listed;
}

/** Why the run from `before` to `after` lost something, one line each. */
function losses(state: State, before: { tree: Tree; rows: Record<string, string[]> }, after: { tree: Tree; rows: Record<string, string[]> }, document: MigrationDocument): string[] {
  const found: string[] = [];
  const items = itemsOf(document);
  const reported = new Set(items.map(item => `${item.kind}:${item.id}`));
  for (const item of items) if (item.outcome === "refuse" && (item.reason ?? "").trim() === "") found.push(`${item.kind} ${item.id} refused without a reason`);
  // Files: only `.rerail` folders change.
  for (const line of treeChanges(before.tree, after.tree)) {
    const path = line.slice(2).split(" ")[0]!;
    if (!/(^|\/)\.rerail(\/|$)/u.test(path)) found.push(`changed a file outside .rerail: ${line.slice(0, 200)}`);
  }
  // Rule ids: each one in a file before is in a file after, or reported.
  const idsAfter = new Set(ruleIdsIn(after.tree).values());
  for (const id of new Set(ruleIdsIn(before.tree).values())) if (!idsAfter.has(id) && !reported.has(`rule:${id}`)) found.push(`rule ${id} was in a file and is in none, unreported`);
  // Pack entries: each one listed before is listed after, or reported (the configuration file refused).
  const packsAfter = packEntriesIn(after.tree);
  const configurationRefused = items.some(item => item.kind === "file" && item.outcome === "refuse");
  for (const id of packEntriesIn(before.tree)) if (!packsAfter.has(id) && !reported.has(`pack:${id}`) && !configurationRefused) found.push(`pack ${id} was listed and is not, unreported`);
  // Database rows: settings, attachments and custom rules keep every row, or the row's rule is reported.
  for (const table of ["rule_settings", "rule_attachments", "repositories", "checkouts"] as const) {
    const kept = new Set(after.rows[table]);
    for (const row of before.rows[table]!) if (!kept.has(row)) found.push(`${table} lost ${row}`);
  }
  const rulesAfter = new Set(after.rows.library_rules!.map(row => (JSON.parse(row) as unknown[])[0]));
  for (const id of state.homeWorld.libraryRuleIds) if (!rulesAfter.has(id) && !idsAfter.has(id) && !reported.has(`rule:${id}`)) found.push(`custom rule ${id} is in no row and no file, unreported`);
  // Ids kept: every rule file the run added names an id the state held.
  const known = new Set([...state.world.ruleIds, ...state.homeWorld.libraryRuleIds, ...ruleIdsIn(before.tree).values()]);
  const beforeFiles = ruleIdsIn(before.tree);
  for (const [path, id] of ruleIdsIn(after.tree)) if (!beforeFiles.has(path) && !known.has(id)) found.push(`${path} names ${id}, which the state did not hold`);
  return found;
}

/** A report with what differs between two runs elsewhere taken out: the folders, and the backup's name. */
function comparable(document: MigrationDocument, state: State): string {
  return JSON.stringify({ ...document, home: "<home>", repository: "<root>", backup: document.backup === null ? null : "<backup>" })
    .replaceAll(state.root, "<root>").replaceAll(state.home, "<home>");
}

/** The state's repository, home and database rows, its folders written as `<root>` and `<home>` so states compare. */
function snapshot(state: State): { tree: Tree; home: Tree; rows: Record<string, string[]> } {
  const rows = rowsOf027(join(state.home, "rerail.sqlite"));
  const placed = (row: string): string => row.replaceAll(state.root, "<root>").replaceAll(state.home, "<home>");
  return { tree: readTree(state.root), home: homeTree(state.home), rows: Object.fromEntries(Object.entries(rows).map(([table, list]) => [table, list.map(placed).sort()])) };
}

describe("rerail migrate over drawn 0.2.x repositories and homes", () => {
  it.each(upgradeSeeds(12))("loses nothing, keeps ids, is idempotent and deterministic, and update writes no repository file (seed %i)", { timeout: RUN_TIMEOUT }, async seed => {
    const state = planted(seed);
    const before = snapshot(state);

    // `rerail update`'s part writes nothing in the repository.
    pendingMigrations({ home: state.home, repository: state.root, coreVersion: runningCoreVersion() });
    await migrateLibraryRulesOnRefresh(state.home, { io: { interactive: false, say: () => undefined, warn: () => undefined } });
    expect(treeChanges(before.tree, readTree(state.root)), `seed ${seed}: update's part`).toEqual([]);

    // A plan writes nothing anywhere.
    await planMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true });
    expect(treeChanges(before.tree, readTree(state.root)), `seed ${seed}: the plan`).toEqual([]);

    const document = await migrated(state);
    const after = snapshot(state);
    expect(losses(state, before, after, document), `seed ${seed}`).toEqual([]);
    expect(document.steps.filter(step => step.converged === false).map(step => step.step), `seed ${seed}: steps that did not converge`).toEqual([]);

    const again = await migrated(state);
    expect(again.steps.filter(step => step.pending).map(step => `${step.step}: ${step.lines.join(" ")}`), `seed ${seed}: pending after a run`).toEqual([]);
    const twice = snapshot(state);
    expect(treeChanges(after.tree, twice.tree), `seed ${seed}: a second run, the repository`).toEqual([]);
    expect(treeChanges(after.home, twice.home), `seed ${seed}: a second run, the home`).toEqual([]);
    expect(twice.rows, `seed ${seed}: a second run, the database`).toEqual(after.rows);

    const elsewhere = planted(seed);
    const there = await migrated(elsewhere);
    expect(comparable(there, elsewhere), `seed ${seed}: the same state elsewhere`).toBe(comparable(document, state));
    expect(treeChanges(after.tree, readTree(elsewhere.root)), `seed ${seed}: the same state elsewhere`).toEqual([]);
  });

  it.each(upgradeSeeds(4))("leaves, after a crash at any change and a run, what a run without the crash leaves (seed %i)", { timeout: RUN_TIMEOUT * 4 }, async seed => {
    const clean = planted(seed);
    const { record } = await crashes(fs, () => migrated(clean), { reads: [clean.root, clean.home] });
    const expected = snapshot(clean);
    // The fast tier tries a few points of each seed; the fuzz workflow every point (RERAIL_UPGRADE_CRASH_POINTS=all).
    const every = process.env.RERAIL_UPGRADE_CRASH_POINTS === "all";
    const draw = random(seed * 7_919);
    const points = every ? record.points.map((_, at) => at) : [...new Set(Array.from({ length: Math.min(4, record.points.length) }, () => draw.int(0, record.points.length - 1)))];
    const differing: string[] = [];
    for (const at of points) {
      const state = planted(seed);
      const crashed = await crashes(fs, () => migrated(state), { at, partial: draw.chance(0.5), reads: [state.root, state.home] });
      expect(crashed.record.died).toBe(true);
      let rerun: MigrationDocument;
      try {
        rerun = await migrated(state);
      } catch (error) {
        differing.push(`crash at ${record.points[at]}: the run after it threw ${error instanceof Error ? error.message : String(error)}`);
        continue;
      }
      const after = snapshot(state);
      const changes = [...treeChanges(expected.tree, after.tree), ...treeChanges(expected.home, after.home).map(line => `home: ${line}`)];
      for (const [table, rows] of Object.entries(after.rows)) {
        const was = new Set(expected.rows[table]);
        const is = new Set(rows);
        for (const row of rows) if (!was.has(row)) changes.push(`database: + ${table} ${row.slice(0, 160)}`);
        for (const row of expected.rows[table] ?? []) if (!is.has(row)) changes.push(`database: - ${table} ${row.slice(0, 160)}`);
      }
      if (changes.length > 0) differing.push(`crash at ${record.points[at]}, then a run (pending: ${rerun.pending}): ${changes.join("; ").slice(0, 600)}`);
    }
    expect(differing, `seed ${seed}`).toEqual([]);
  });
});
