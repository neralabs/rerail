/**
 * The state `rerail migrate`'s property tests (`test/upgrade/migrate-*.test.ts`) run over: a drawn 0.2.x repository and
 * Rerail home planted in new folders (`planted`), the whole upgrade applied to it (`migrated`), and what a reader reads
 * of it before and after (`snapshot`). A file of those tests calls `useMigrationFolders()` once, at its top.
 */
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { subset, validRange } from "semver";
import { afterAll, afterEach, beforeAll, expect } from "vitest";
import { HOME_PACKS, UPGRADE_STEPS } from "../../../src/cli/index.js";
import { applyMigration, planMigration, type MigrationDocument } from "../../../src/engine/index.js";
import { removeFolderSync } from "../platform/remove-folder.js";
import { emptyDatabase027, filledDatabase027, rowsOf027, type HomeWorld } from "./homes.js";
import { redactPaths, type Snapshot } from "./losses.js";
import { random } from "./random.js";
import { readTree, writeTree, type Tree, type TreeEntry } from "./trees.js";
import { repositoryWorld, type RepositoryWorld } from "./worlds.js";

/** Reading `.rerail` rules starts the engine's runner; a run over a drawn state reads several. */
export const RUN_TIMEOUT = 240_000;
export const REPOSITORY_KEY = "remote:github.com/acme/app";

const folders: string[] = [];

/**
 * The hooks of a file of these tests: `RERAIL_TAPE_CACHE=off` while it runs, and each case's folders removed after it.
 *
 * Each generated seed runs `testRr` against ephemeral temp checkouts and scratch copies whose paths are never reused.
 * Without `RERAIL_TAPE_CACHE=off`, `testing_store()` accumulates a distinct corpus root per call and degrades O(N^2)
 * past Windows CI's 45-minute shard timeout.
 */
export function useMigrationFolders(): void {
  let previousTapeCache: string | undefined;
  beforeAll(() => {
    previousTapeCache = process.env.RERAIL_TAPE_CACHE;
    process.env.RERAIL_TAPE_CACHE = "off";
  });
  afterAll(() => {
    if (previousTapeCache === undefined) delete process.env.RERAIL_TAPE_CACHE;
    else process.env.RERAIL_TAPE_CACHE = previousTapeCache;
  });
  afterEach(() => {
    for (const folder of folders.splice(0)) removeFolderSync(folder);
  });
}

/** A new folder, removed after the case, to plant one state in again and again (`planted`'s `sandbox`). */
export function sandboxFolder(): string {
  const sandbox = realpathSync(mkdtempSync(join(tmpdir(), "rerail-upgrade-path-")));
  folders.push(sandbox);
  return sandbox;
}

/** One drawn 0.2.x state: the repository's root, the home, and what was drawn into each. */
export interface State {
  readonly root: string;
  readonly home: string;
  readonly world: RepositoryWorld;
  readonly homeWorld: HomeWorld;
  /** Explicitly malformed inputs that block configuration, classified before any planner or executor runs. */
  readonly blocked: BlockedInput;
  /** The person's answers to the steps' questions. */
  readonly answers: ReadonlyMap<string, string>;
}

interface RefusedRuleExpectation {
  readonly kind: "rule" | "file";
  readonly id: string;
  readonly path: string;
  readonly mutation: "no-end" | "nul" | "engine-future" | "bom";
}

interface TruncatedRuleCandidate {
  readonly id: string;
  readonly path: string;
}

export interface BlockedInput {
  readonly missingPeerPacks: readonly string[];
  readonly bomPackagePacks: readonly string[];
  readonly channelFloor: string | undefined;
  readonly refusedRules: readonly RefusedRuleExpectation[];
  readonly truncatedRules: readonly TruncatedRuleCandidate[];
}

const NOT_BLOCKED: BlockedInput = {
  missingPeerPacks: [],
  bomPackagePacks: [],
  channelFloor: undefined,
  refusedRules: [],
  truncatedRules: [],
};

/** Whether a drawn UTF-8 tree file starts with a UTF-8 byte order mark (`U+FEFF`). */
function hasBom(entry: TreeEntry | undefined): boolean {
  return typeof entry === "string" && entry.startsWith("\uFEFF");
}

/** Only generated input facts: invalid legacy configuration itself refuses, rather than waiting to cut over. */
function blockedInput(world: RepositoryWorld): BlockedInput {
  if (world.packsBreak !== undefined || world.packsEntries === undefined) return NOT_BLOCKED;
  if (hasBom(world.tree[".rerail/packs.json"]) || hasBom(world.tree[".rerail/rerail.json"])) return NOT_BLOCKED;
  let channelFloor: string | undefined;
  if (world.manifest !== undefined) {
    const core = world.manifest.core;
    if (Object.keys(world.manifest).some(key => key !== "core" && key !== "channel")
      || typeof core !== "string" || validRange(core) === null) return NOT_BLOCKED;
    if (world.manifest.channel !== undefined && !subset(core, ">=0.3.3-0", { includePrerelease: true })) channelFloor = core;
  }
  const paths = new Set<string>();
  for (const entry of world.packsEntries) {
    if (typeof entry === "object" && entry !== null && "path" in entry && typeof entry.path === "string") paths.add(entry.path);
  }
  const packs = world.packs.filter(pack => paths.has(pack.path));
  const bomPackagePacks = packs
    .filter(pack => pack.layout === "pack" && hasBom(world.tree[`${pack.path}/package.json`]))
    .map(pack => pack.path)
    .sort();
  const bomSet = new Set(bomPackagePacks);
  const refusedRules: RefusedRuleExpectation[] = [];
  const truncatedRules: TruncatedRuleCandidate[] = [];
  for (const pack of packs) {
    for (const rule of pack.rules) {
      const path = `${pack.path}/${rule.file}`;
      if (rule.mutation === "no-end" || rule.mutation === "nul" || rule.mutation === "engine-future") {
        refusedRules.push({ kind: "rule", id: rule.id, path, mutation: rule.mutation });
      } else if (rule.mutation === "bom") {
        refusedRules.push({ kind: "file", id: path, path, mutation: "bom" });
      } else if (rule.mutation === "truncated") {
        truncatedRules.push({ id: rule.id, path });
      }
    }
  }
  return {
    missingPeerPacks: packs.filter(pack => pack.layout === "pack" && pack.coreRange === undefined && !bomSet.has(pack.path)).map(pack => pack.path).sort(),
    bomPackagePacks,
    channelFloor,
    refusedRules,
    truncatedRules,
  };
}

/** No configuration file may cut over while an earlier migration waits or refuses. */
export function expectConfigurationUnchanged(before: Tree, after: Tree): void {
  for (const path of new Set([...Object.keys(before), ...Object.keys(after)])) {
    if (/(^|\/)\.rerail\/(packs|rerail)\.json$/u.test(path)) expect(after[path], `configuration still waiting: ${path}`).toEqual(before[path]);
  }
}

/** The state of `seed`, planted in new folders (or in `sandbox`, when reusing one path across crash comparisons). */
export async function planted(seed: number, layout: "normal" | "linked" | "bare" = "normal", sandbox?: string): Promise<State> {
  const base = sandbox ?? realpathSync(mkdtempSync(join(tmpdir(), "rerail-upgrade-path-")));
  if (sandbox === undefined) folders.push(base);
  const draw = random(seed);
  const world = repositoryWorld(draw, seed);
  const blocked = blockedInput(world);
  let root = join(base, "app");
  mkdirSync(root);
  const git = (...args: string[]): void => void execFileSync("git", ["-c", "user.email=t@example.com", "-c", "user.name=T", ...args], { cwd: root, stdio: "ignore" });
  git("init", "--quiet", "--initial-branch=main");
  git("remote", "add", "origin", "https://github.com/acme/app.git");
  // The 0.2.7 rows below belong to this clone, not a different checkout that replaced it at the same path.
  git("config", "rerail.repository-id", "clone-1");
  writeTree(root, world.tree);
  git("add", "-A");
  git("commit", "--quiet", "-m", "0.2.x");
  const mainRoot = root;
  let checkouts = [root];
  if (layout === "linked") {
    const linked = join(base, "linked");
    git("worktree", "add", "--quiet", "-b", "feature", linked);
    root = linked;
    checkouts = [mainRoot, root];
  } else if (layout === "bare") {
    const bare = join(base, "store.git");
    git("clone", "--bare", "--quiet", ".", bare);
    git("--git-dir", bare, "remote", "set-url", "origin", "https://github.com/acme/app.git");
    git("--git-dir", bare, "config", "rerail.repository-id", "clone-1");
    const seedRoot = join(base, "seed");
    fs.renameSync(root, seedRoot);
    root = seedRoot;
    git("--git-dir", bare, "worktree", "add", "--quiet", mainRoot, "main");
    root = mainRoot;
    checkouts = [bare, root];
  }
  const home = join(base, "home");
  mkdirSync(home);
  emptyDatabase027(join(home, "rerail.sqlite"));
  const projects = world.packs.map(pack => pack.path.slice(0, -"/.rerail".length));
  const homeWorld = filledDatabase027(draw, join(home, "rerail.sqlite"), [{ repositoryKey: REPOSITORY_KEY, checkouts, folders: projects, ruleIds: world.ruleIds }]);
  // Half the people list this machine's packs for the repository in its file; half keep them this machine's.
  const answers = new Map(draw.chance(0.5) ? [[HOME_PACKS, "add"]] : []);
  // Answer the questions the public plan actually declares, using only its offered choices. Unanswered choices have
  // their own safety case; generated convergence cases must not silently leave any choice unresolved.
  const questionnaire = await planMigration({ home, repository: root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true, answers });
  for (const step of questionnaire.steps) {
    for (const question of step.questions) answers.set(question.id, question.choices[draw.int(0, question.choices.length - 1)]!);
  }
  return { root, home, world, homeWorld, blocked, answers };
}

export async function migrated(state: State): Promise<MigrationDocument> {
  return await applyMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true, answers: state.answers }, { backup: true });
}

/**
 * What of the home a run leaves that a reader reads: not its backups, its locks, SQLite's side files, the engine's
 * copies of `.rerail` library rules, or a schema upgrade's record naming no live process (one that is gone, or a record
 * cut off before its pid), which every reader takes for no upgrade (`schemaUpgradeUnderway`; U-F4 in the slice's notes).
 */
function homeTree(home: string): Record<string, TreeEntry> {
  return readTree(home, path => path.startsWith("backups/") || path.startsWith("locks/") || /rerail\.sqlite(-wal|-shm)?$/u.test(path) || path.startsWith("created-rules/")
    || (path === "rerail.sqlite.upgrading" && !readFileSync(join(home, path), "utf8").includes(`"pid":${process.pid}`)));
}

/** The state's repository, home and database rows, its folders written as `<root>` and `<home>` so states compare. */
export function snapshot(state: State, normalizeSyncTime = false): Snapshot {
  const path = join(state.home, "rerail.sqlite");
  const rows = rowsOf027(path);
  const database = new Database(path, { readonly: true });
  try {
    if (database.prepare("SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'home_rule_records'").get() !== undefined) {
      const records = database.prepare("SELECT * FROM home_rule_records").all() as Record<string, unknown>[];
      // Independent crash runs complete at different times. Keep the clock in same-home idempotence checks, but not
      // crash equivalence; every projection, fingerprint, pending write and downgrade marker still compares exactly.
      rows.home_rule_records = records.map(row => JSON.stringify(normalizeSyncTime ? { ...row, synced_at: 0 } : row)).sort();
    }
  } finally {
    database.close();
  }
  const placed = (row: string): string => redactPaths(row, state);
  return { tree: readTree(state.root), home: homeTree(state.home), rows: Object.fromEntries(Object.entries(rows).map(([table, list]) => [table, list.map(placed).sort()])) };
}
