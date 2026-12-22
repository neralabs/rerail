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
 * - Idempotence: a second run changes no bytes or rows; admitted inputs finish, while input-classified malformed
 *   metadata or unclosed tests keep exactly configuration waiting behind the matching explicit dependency refusals.
 * - A modelled synchronous filesystem fault, then a run: what a run without the fault leaves (`crash.ts` lists limits).
 * - Determinism: the same state elsewhere migrates to the same files and the same report.
 * - `rerail update`'s part (`pendingMigrations`, `migrateLibraryRulesOnRefresh`) writes no file of the repository.
 */
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import Database from "better-sqlite3";
import { subset, validRange } from "semver";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
import { HOME_PACKS, migrateLibraryRulesOnRefresh, UPGRADE_STEPS } from "../../src/cli/index.js";
import { applyMigration, openRerailDatabase, pendingMigrations, planMigration, recordCheckout, ruleIdOfText, runningCoreVersion, type MigrationDocument } from "../../src/engine/index.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";
import { crashes } from "../support/upgrade/crash.js";
import { emptyDatabase027, filledDatabase027, rowsOf027, type HomeWorld } from "../support/upgrade/homes.js";
import { random, upgradeSeeds } from "../support/upgrade/random.js";
import { readTree, treeChanges, writeTree, type Tree, type TreeEntry } from "../support/upgrade/trees.js";
import { repositoryWorld, type RepositoryWorld } from "../support/upgrade/worlds.js";

/** Reading `.rerail` rules starts the engine's runner; a run over a drawn state reads several. */
const RUN_TIMEOUT = 240_000;
const REPOSITORY_KEY = "remote:github.com/acme/app";

// Each generated seed runs `testRr` against ephemeral temp checkouts and scratch copies whose paths are never reused.
// Without `RERAIL_TAPE_CACHE=off`, `testing_store()` accumulates a distinct corpus root per call and degrades O(N^2)
// past Windows CI's 45-minute shard timeout.
let previousTapeCache: string | undefined;
beforeAll(() => {
  previousTapeCache = process.env.RERAIL_TAPE_CACHE;
  process.env.RERAIL_TAPE_CACHE = "off";
});
afterAll(() => {
  if (previousTapeCache === undefined) delete process.env.RERAIL_TAPE_CACHE;
  else process.env.RERAIL_TAPE_CACHE = previousTapeCache;
});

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

interface BlockedInput {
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
function expectConfigurationUnchanged(before: Tree, after: Tree): void {
  for (const path of new Set([...Object.keys(before), ...Object.keys(after)])) {
    if (/(^|\/)\.rerail\/(packs|rerail)\.json$/u.test(path)) expect(after[path], `configuration still waiting: ${path}`).toEqual(before[path]);
  }
}

/** The state of `seed`, planted in new folders (or in `sandbox`, when reusing one path across crash comparisons). */
async function planted(seed: number, layout: "normal" | "linked" | "bare" = "normal", sandbox?: string): Promise<State> {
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
  // their own safety case below; generated convergence cases must not silently leave any choice unresolved.
  const questionnaire = await planMigration({ home, repository: root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true, answers });
  for (const step of questionnaire.steps) {
    for (const question of step.questions) answers.set(question.id, question.choices[draw.int(0, question.choices.length - 1)]!);
  }
  return { root, home, world, homeWorld, blocked, answers };
}

async function migrated(state: State): Promise<MigrationDocument> {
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

/** A file of a tree `readTree` read, as UTF-8 text. */
function textOf(entry: TreeEntry | undefined): string | undefined {
  return typeof entry === "string" ? Buffer.from(entry, "latin1").toString("utf8") : undefined;
}

/** The rule ids the rule files of `tree` name (`.rerail` and `.json` under a `.rerail` folder's `rules/`), by file. */
function ruleIdsIn(tree: Tree): Map<string, string> {
  const ids = new Map<string, string>();
  for (const [path, entry] of Object.entries(tree)) {
    if (!/(^|\/)rules\/[^/]+\.(rerail|json)$/u.test(path)) continue;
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
function losses(
  state: { root: string; home: string; world: Pick<RepositoryWorld, "ruleIds">; homeWorld: Pick<HomeWorld, "libraryRuleIds"> },
  before: { tree: Tree; home: Tree; rows: Record<string, string[]> },
  after: { tree: Tree; home: Tree; rows: Record<string, string[]> },
  items: readonly (MigrationDocument["steps"][number]["items"][number] & { applied: boolean })[],
): string[] {
  const found: string[] = [];
  const reported = new Set(items.filter(item => item.outcome === "refuse" && (item.reason ?? "").trim() !== "").map(item => `${item.kind}:${item.id}`));
  for (const item of items) if (item.outcome === "refuse" && (item.reason ?? "").trim() === "") found.push(`${item.kind} ${item.id} refused without a reason`);
  // Files: only `.rerail` folders change.
  for (const path of new Set([...Object.keys(before.tree), ...Object.keys(after.tree)])) {
    if (!isDeepStrictEqual(before.tree[path], after.tree[path]) && !/(^|\/)\.rerail(\/|$)/u.test(path)) found.push(`changed a file outside .rerail: ${path}`);
  }
  // Rule ids: each one in a file before is in a file after, or reported.
  const repositoryIds = ruleIdsIn(after.tree);
  const homeIds = ruleIdsIn(after.home);
  const homeRuleIds = new Set(homeIds.values());
  const idsAfter = new Set(repositoryIds.values());
  for (const id of homeRuleIds) idsAfter.add(id);
  const rulesAfter = new Set(after.rows.library_rules!.map(row => (JSON.parse(row) as unknown[])[0]));
  for (const id of new Set([...ruleIdsIn(before.tree).values(), ...ruleIdsIn(before.home).values()])) {
    if (!idsAfter.has(id) && !rulesAfter.has(id) && !reported.has(`rule:${id}`)) found.push(`rule ${id} was in a file and is in none, unreported`);
  }
  for (const item of items) {
    if (!item.applied || item.kind !== "rule" || item.outcome === "refuse" || item.to === undefined) continue;
    const repositoryPath = item.to.startsWith(`${state.root}/`) ? item.to.slice(state.root.length + 1) : item.to;
    const homePath = item.to.startsWith(`${state.home}/`) ? item.to.slice(state.home.length + 1) : item.to;
    const destinationId = repositoryIds.get(repositoryPath) ?? homeIds.get(homePath);
    // "home" names the personal catalog, including its preserved database rows; explicit paths still name one file.
    const destinationHasId = item.to === "database" ? rulesAfter.has(item.id)
      : item.to === "home" ? rulesAfter.has(item.id) || homeRuleIds.has(item.id)
        : destinationId === item.id;
    if (!destinationHasId) found.push(`rule ${item.id} reported ${item.outcome} to ${item.to}, but that destination does not hold its id`);
  }
  // Pack entries: each one listed before is listed after, or reported (the configuration file refused).
  const packsAfter = packEntriesIn(after.tree);
  for (const id of packEntriesIn(before.tree)) {
    const owningFileRefused = [".rerail/packs.json", ".rerail/rerail.json"].some(file =>
      packEntriesIn({ [file]: before.tree[file]! }).has(id) && reported.has(`file:${file}`));
    if (!packsAfter.has(id) && !reported.has(`pack:${id}`) && !owningFileRefused) found.push(`pack ${id} was listed and is not, unreported`);
  }
  // Database rows: settings, attachments and custom rules keep every row, or the row's rule is reported.
  for (const table of ["rule_settings", "rule_attachments", "repositories", "checkouts"] as const) {
    const kept = new Set(after.rows[table]);
    for (const row of before.rows[table]!) if (!kept.has(row)) found.push(`${table} lost ${row}`);
  }
  for (const id of state.homeWorld.libraryRuleIds) if (!rulesAfter.has(id) && !idsAfter.has(id) && !reported.has(`rule:${id}`)) found.push(`custom rule ${id} is in no row and no file, unreported`);
  // Ids kept: every rule file the run added names an id the state held.
  const known = new Set([...state.world.ruleIds, ...state.homeWorld.libraryRuleIds, ...ruleIdsIn(before.tree).values(), ...ruleIdsIn(before.home).values()]);
  for (const [beforeFiles, afterFiles] of [[ruleIdsIn(before.tree), repositoryIds], [ruleIdsIn(before.home), homeIds]] as const) {
    for (const [path, id] of afterFiles) if (!beforeFiles.has(path) && !known.has(id)) found.push(`${path} names ${id}, which the state did not hold`);
  }
  return found;
}

/** Replaces raw, POSIX-slash, and JSON-escaped occurrences of `state.root` and `state.home` (for Windows `\\` paths). */
function redactPaths(text: string, state: Pick<State, "root" | "home">): string {
  const pairs: readonly [string, string][] = [
    [JSON.stringify(state.root).slice(1, -1), "<root>"],
    [JSON.stringify(state.home).slice(1, -1), "<home>"],
    [state.root.replaceAll("\\", "/"), "<root>"],
    [state.home.replaceAll("\\", "/"), "<home>"],
    [state.root, "<root>"],
    [state.home, "<home>"],
  ];
  let out = text;
  for (const [needle, token] of pairs) out = out.replaceAll(needle, token);
  return out;
}

/** A report with what differs between two runs elsewhere taken out: the folders, and the backup's name. */
function comparable(document: MigrationDocument, state: Pick<State, "root" | "home">): string {
  return JSON.stringify(
    { ...document, home: "<home>", repository: "<root>", backup: document.backup === null ? null : "<backup>" },
    (_key, value) => (typeof value === "string" ? redactPaths(value, state) : value),
  );
}

/** The state's repository, home and database rows, its folders written as `<root>` and `<home>` so states compare. */
function snapshot(state: State, normalizeSyncTime = false): { tree: Tree; home: Tree; rows: Record<string, string[]> } {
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

describe("the no-loss oracle rejects lying reports", () => {
  const state = { root: "/repo", home: "/home", world: { ruleIds: ["kept"] }, homeWorld: { libraryRuleIds: [] } };
  const rows = { library_rules: [], rule_settings: [], rule_attachments: [], repositories: [], checkouts: [] };
  const before = { tree: { ".rerail/rules/kept.json": '{"id":"kept"}' }, home: {}, rows };
  const missing = { tree: {}, home: {}, rows };

  it.each(["keep", "move", "rewrite"] as const)("%s cannot excuse a missing rule or destination", outcome => {
    const lost = losses(state, before, missing, [{ kind: "rule", id: "kept", outcome, to: ".rerail/rules/kept.json", applied: true }]);
    expect(lost).toContain("rule kept was in a file and is in none, unreported");
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("checks a home destination's actual id, even when the database still holds the rule", () => {
    const database = { ...rows, library_rules: ['["kept"]'] };
    const after = { tree: {}, home: { "rules/kept.json": '{"id":"other"}' }, rows: database };
    const lost = losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "move", to: "/home/rules/kept.json", applied: true }]);
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("redacts Windows backslash root and home paths inside comparable reports", () => {
    const first = { root: String.raw`D:\a\_temp\run-1\app`, home: String.raw`D:\a\_temp\run-1\home` };
    const second = { root: String.raw`D:\a\_temp\run-2\app`, home: String.raw`D:\a\_temp\run-2\home` };
    const doc = (where: typeof first): MigrationDocument => ({
      schema: "rerail.migrate/1",
      applied: true,
      repositoryFiles: true,
      home: where.home,
      repository: where.root,
      backup: `${where.home}\\backups\\migrate-1`,
      pending: false,
      repositoryPending: false,
      refused: [],
      steps: [{
        step: "configuration",
        title: "Configuration",
        scope: "repository",
        pending: true,
        lines: [`Saved in ${where.home}\\rules`],
        files: [{ path: `${where.root}\\.rerail\\rerail.json`, action: "write", diff: "" }],
        database: false,
        items: [],
        questions: [],
        applied: true,
        converged: true,
        result: [],
        waiting: null,
        stopped: null,
      }],
    });
    const rendered = comparable(doc(first), first);
    expect(rendered).toBe(comparable(doc(second), second));
    expect(rendered).not.toContain("run-1");
  });

  it.each(["row", "file"] as const)("checks symbolic home retention against the actual %s", location => {
    const home: Tree = location === "file" ? { "rules/kept.json": '{"id":"kept"}' } : {};
    const after = { tree: {}, home, rows: { ...rows, library_rules: location === "row" ? ['["kept"]'] : [] } };
    expect(losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "keep", to: "home", applied: true }])).toEqual([]);
  });

  it("does not accept a repository-only rule as a home destination", () => {
    const after = { tree: before.tree, home: {}, rows };
    const lost = losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "keep", to: "home", applied: true }]);
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("does not accept a home file as a database destination", () => {
    const after = { tree: {}, home: { "rules/kept.json": '{"id":"kept"}' }, rows };
    const lost = losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "keep", to: "database", applied: true }]);
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("tracks rules already in the home and settings independently of a successful report", () => {
    const homeBefore = { tree: {}, home: { "rules/kept.json": '{"id":"kept"}' }, rows: { ...rows, rule_settings: ['["repo","rule","kept",0,"log"]'] } };
    const lost = losses(state, homeBefore, missing, [{ kind: "rule", id: "kept", outcome: "keep", applied: true }]);
    expect(lost).toContain("rule kept was in a file and is in none, unreported");
    expect(lost.some(line => line.startsWith("rule_settings lost "))).toBe(true);
  });

  it("only accepts an explicit refusal with a reason for absent data", () => {
    expect(losses(state, before, missing, [{ kind: "rule", id: "kept", outcome: "refuse", reason: "The engine cannot read it.", applied: false }])).toEqual([]);
    expect(losses(state, before, missing, [{ kind: "rule", id: "kept", outcome: "refuse", reason: "", applied: false }])).toContain("rule kept was in a file and is in none, unreported");
  });

  it.each([
    ["apps/admin console/.rerail/package.json", false],
    ["apps/admin console/package.json", true],
  ] as const)("checks the complete filename, including spaces: %s", (path, outside) => {
    const initial = { tree: { [path]: '{"version":"0.2.7"}' }, home: {}, rows };
    const after = { tree: { [path]: '{"version":"0.3.3"}' }, home: {}, rows };
    expect(losses(state, initial, after, []).some(line => line.startsWith("changed a file outside .rerail:"))).toBe(outside);
  });

  it("an unrelated refused file cannot excuse a removed pack", () => {
    const packed = { tree: { ".rerail/packs.json": '{"packs":[{"id":"react","version":"0.1.9"}]}' }, home: {}, rows };
    const unrelated = losses(state, packed, missing, [{ kind: "file", id: ".rerail/rules/broken.rerail", outcome: "refuse", reason: "Invalid syntax.", applied: false }]);
    expect(unrelated).toContain("pack react was listed and is not, unreported");
    expect(losses(state, packed, missing, [{ kind: "file", id: ".rerail/packs.json", outcome: "refuse", reason: "Invalid configuration.", applied: false }])).toEqual([]);
  });
});

describe("rerail migrate over drawn 0.2.x repositories and homes", () => {
  it("keeps repository files untouched when team answers lack repository-file consent", { timeout: RUN_TIMEOUT }, async () => {
    const state = await planted(2);
    const answers = new Map(state.answers);
    for (const id of state.homeWorld.libraryRuleIds) answers.set(`team:${id}`, "team");
    const before = readTree(state.root);
    await applyMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: false, answers }, { backup: true });
    expect(treeChanges(before, readTree(state.root))).toEqual([]);
  });

  it("waits for unanswered team/personal choices without cutting over repository configuration", { timeout: RUN_TIMEOUT }, async () => {
    const state = await planted(3);
    const questionnaire = await planMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true });
    const questions = questionnaire.steps.find(step => step.step === "custom-rules")!.questions;
    expect(questions.length).toBeGreaterThan(0);
    const answers = new Map(state.answers);
    for (const question of questions) {
      expect(question.choices).toEqual(["team", "personal"]);
      answers.delete(question.id);
    }
    const before = readTree(state.root);
    expect(before[".rerail/packs.json"]).toBeDefined();
    const document = await applyMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true, answers }, { backup: true });
    const custom = document.steps.find(step => step.step === "custom-rules")!;
    const configuration = document.steps.find(step => step.step === "configuration")!;
    expect(custom.pending).toBe(true);
    expect(custom.applied).toBe(false);
    expect(custom.waiting?.trim()).toBeTruthy();
    expect(custom.questions.map(question => question.id)).toEqual(questions.map(question => question.id));
    expect(configuration.pending).toBe(true);
    expect(configuration.applied).toBe(false);
    expect(configuration.waiting?.trim()).toBeTruthy();
    expect(document.pending).toBe(true);
    expectConfigurationUnchanged(before, readTree(state.root));
  });

  it.each(["normal", "linked", "bare"] as const)("keeps settings and attachment owners resolvable from a real %s clone", { timeout: RUN_TIMEOUT }, async layout => {
    const state = await planted(2, layout);
    const path = join(state.home, "rerail.sqlite");
    const before = rowsOf027(path, ["rule_settings", "rule_attachments"]);
    for (const migratedAlready of [false, true]) {
      if (migratedAlready) await migrated(state);
      const db = openRerailDatabase(path);
      try {
        expect(recordCheckout(db, state.root, "person").repositoryKey).toBe(REPOSITORY_KEY);
      } finally {
        db.$client.close();
      }
      expect(rowsOf027(path, ["rule_settings", "rule_attachments"])).toEqual(before);
    }
  });

  it.each(upgradeSeeds(12))("loses nothing, keeps ids, is idempotent and deterministic, and update writes no repository file (seed %i)", { timeout: RUN_TIMEOUT }, async seed => {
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
  });

  it.each(upgradeSeeds(4))("leaves, after a crash at any change and a run, what a run without the crash leaves (seed %i)", { timeout: RUN_TIMEOUT * 4 }, async seed => {
    // Reuse one sandbox path across clean and crash runs so checkout-scoped settings hash to the exact same `row_digest`.
    // Run one uninstrumented pass first so content-keyed rule caches are warm before recording crash points.
    const sandbox = realpathSync(mkdtempSync(join(tmpdir(), "rerail-upgrade-path-")));
    folders.push(sandbox);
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
  });
});

