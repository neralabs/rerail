import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, renameSync, truncateSync, writeFileSync } from "node:fs";
import * as childProcess from "../../../src/engine/rr/rr-child-process.js";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, beforeEach, expect, it, vi } from "vitest";
import type { AuditResult } from "../../../src/engine/audit/audit.js";
import * as checks from "../../../src/engine/catalog/pack-compile-checks.js";
import { runRulesCommand } from "../../../src/cli/index.js";
import { exportRulesDump } from "../../../src/engine/catalog/rule-bootstrap.js";
import { setRuleSetting } from "../../../src/engine/catalog/rule-configuration.js";
import { CheckoutCatalogs } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import * as fileLock from "../../../src/engine/native/file-lock.js";
import { loadNativeBinding } from "../../../src/engine/native/native.js";
import { localWorkerBudgets, preparationBudgets, type RrBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { CheckoutRerailRuns } from "../../../src/engine/rr/rr-checkout-runs.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
import { prepareRequestedPrograms } from "../../../src/engine/rr/programs/rr-checkout-programs.js";
import * as programs from "../../../src/engine/rr/programs/rr-pack-program.js";
import { localProgram, prepareLocalProgram } from "../../../src/engine/rr/programs/rr-pack-program.js";
import { activeLocalGroups } from "../../../src/engine/rr/rr-local-checks.js";
import { RrSession } from "../../../src/engine/rr/rr-session.js";
import { addPackSpecs } from "../../../src/setup/index.js";
import { PACK_RULE_TIMEOUT } from "../../support/engine/pack-rerail-rule.js";
import type { RrSessionRequest } from "../../../src/engine/rr/rr-messages.js";
import { linkingPackStore, pythonPackOf } from "../../support/installed-packs.js";
import { repositoryPath } from "../../support/oracles.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

const home = realpathSync(mkdtempSync(join(tmpdir(), "rr-local-python-")));
const source = "def run(code):\n    try:\n        return eval(code)\n    except:\n        pass\n";
const expected = ["bandit-b110-try-except-pass", "bandit-b307-eval", "ruff-e722-bare-except"];
/** Each stored program's key, and the pack whose installation prepared it: none for a session's or set-up's. */
function stored(): [string, string | undefined][] {
  const programs = join(home, "rr-programs");
  if (!existsSync(programs)) return [];
  return readdirSync(programs).sort().map(key => [key, existsSync(join(programs, key, "pack")) ? readFileSync(join(programs, key, "pack"), "utf8") : undefined]);
}
/** The programs stored once the pack was added, read before any case prepares one itself. */
let storedAtInstall: [string, string | undefined][] = [];
let storedByDaemon: [string, string | undefined][] = [];

/**
 * Runs `work` while another process's preparation holds the home's lock, as a daemon's opening of another repository
 * would: the holder lets go once a preparation waits for the lock, so one that tries it only once finds it held.
 * `publish` runs as the holder lets go, told whether a preparation waited for the lock by then.
 */
async function whileAnotherPrepares<T>(work: () => Promise<T>, publish?: (waited: boolean) => void): Promise<T> {
  const take = fileLock.withHomeLock;
  const [holds, letGo] = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
  let waited = false;
  const holder = take(home, { name: "rr-programs", busy: () => new Error("held") }, async () => {
    holds.resolve();
    await letGo.promise;
    publish?.(waited);
  });
  await holds.promise;
  const native = loadNativeBinding();
  const lockExclusive = (path: string, waitMs: number) => {
    const waiting = native.lockExclusive(path, waitMs);
    waited ||= waitMs > 0;
    if (waitMs > 0) letGo.resolve();
    return waiting;
  };
  vi.spyOn(fileLock, "withHomeLock").mockImplementation(async (lockHome, request, action) =>
    await take(lockHome, request.name === "rr-programs" ? { ...request, engine: () => ({ lockExclusive }) } : request, action));
  try {
    return await work();
  } finally {
    letGo.resolve();
    await holder;
    vi.restoreAllMocks();
  }
}

beforeAll(async () => {
  vi.stubEnv("RERAIL_HOME", home);
  // Keep the test, package and stub scopes distinct alongside the configurable and imported rules.
  const python = pythonPackOf(join(home, "python"), [
    ...expected, "bandit-b101-assert-used", "ruff-f822-undefined-export", "ruff-pyi010-non-empty-stub-body", "ruff-c901-complex-structure",
  ]);
  const added = await addPackSpecs([python], linkingPackStore(home, {}));
  expect(added).not.toHaveProperty("problem");
  storedAtInstall = stored();
  await whileAnotherPrepares(() => prepareRequestedPrograms());
  storedByDaemon = stored();
}, PACK_RULE_TIMEOUT);

// Each case's sessions, catalogs and preparations use the test's home.
beforeEach(() => {
  vi.stubEnv("RERAIL_HOME", home);
  vi.stubEnv("RERAIL_PREPARED_TRACE", "1");
});
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
});
afterAll(() => removeFolder(home));

/** A worker's request to its child: a stored program it opened and whether the store held it, or a run in a program. */
type Asked = { readonly opened: string; readonly read: boolean } | { readonly ran: string | null; readonly prepares: boolean };

/**
 * Records each request a worker sends its child, as the child's protocol states it: an opened program and its answer
 * (`openProgram`), and a run, the program it runs in, and whether it carries samples, which only a private preparation
 * of the program does. A memory report carries no id.
 */
function recorded(started: childProcess.StartedSessionChild, asked: Asked[]): childProcess.StartedSessionChild {
  const { child } = started;
  const opening = new Map<number, string>();
  const send = child.send.bind(child) as (request: RrSessionRequest, sent?: (error: Error | null) => void) => boolean;
  child.send = ((request: RrSessionRequest, sent?: (error: Error | null) => void) => {
    if ("openProgram" in request) opening.set(request.id, request.openProgram);
    if ("run" in request) asked.push({ ran: request.program ?? null, prepares: request.samples !== undefined });
    return send(request, sent);
  }) as typeof child.send;
  child.on("message", (answer: { id?: number; ok?: boolean; value?: unknown }) => {
    const key = answer.id === undefined ? undefined : opening.get(answer.id);
    if (key !== undefined) asked.push({ opened: key, read: answer.ok === true && answer.value === true });
  });
  return started;
}

/**
 * The engine's line for each program it prepares itself, under `RERAIL_PREPARED_TRACE`: one it reads from the store
 * or holds from an earlier run in its process ends otherwise ("read", "not in the store") or prints none.
 */
const PREPARED = /^RERAIL_PREPARED_TRACE \(.*?\) [0-9a-f]{12} .*: prepared, durable /u;

/**
 * The pool's workers, never the separate process building an image at open; `asked` takes their requests so far,
 * `folders` holds each worker's own folder, and `prepared` counts the programs their engines prepared (`PREPARED`).
 */
function workers() {
  const asked: Asked[] = [];
  const folders: string[] = [];
  let stderr = "";
  const start = (budgets: RrBudgets) => {
    const started = recorded(childProcess.startSessionChild(budgets), asked);
    folders.push(started.directory);
    started.child.stderr?.on("data", (chunk: Buffer) => { stderr += chunk.toString("utf8"); });
    return started;
  };
  const pool = new RrLocalPool(reported => new RrSession(localWorkerBudgets(), reported, { start }), undefined, () => 1);
  const prepared = () => stderr.split("\n").filter(line => PREPARED.test(line)).length;
  return { pool, asked: () => asked.splice(0), folders, prepared };
}

/** Opening can answer before a worker finishes warming: wait for its warm-ups, so the edit finds the program open. */
async function openBeforeEdit(runs: CheckoutRerailRuns, pool: RrLocalPool): Promise<void> {
  const preparing = vi.spyOn(programs, "prepareLocalProgram");
  const warming = vi.spyOn(pool, "warm");
  await runs.open();
  await Promise.all(preparing.mock.results.map(result => result.value));
  await Promise.all(warming.mock.results.map(result => result.value));
}

/**
 * The workers read a stored program and prepared none of their own: a miss would be followed by a preparation, and the
 * engine's count (`PREPARED`) takes in the programs a copy lacks, such as another dialect's. The engine session of each
 * program a worker opened keeps its store in the restored copy, its folder's one entry: a session opened on that folder
 * instead would compile the program there and find the same.
 */
function expectStoredRead(asked: readonly Asked[], folders: readonly string[], prepared: number): void {
  expect(prepared).toBe(0);
  expect(asked.filter(request => "prepares" in request && request.prepares)).toEqual([]);
  expect(asked.some(request => "read" in request && request.read)).toBe(true);
  const opened = folders.filter(folder => existsSync(folder)).flatMap(folder =>
    readdirSync(folder).filter(name => name.startsWith("store-")).map(name => readdirSync(join(folder, name)).join(" ")));
  expect(new Set(opened)).toEqual(new Set(["program"]));
}

function checkout(root: string, catalogs: CheckoutCatalogs, pool: RrLocalPool, opening: boolean, watched = expected) {
  const results: AuditResult[] = [];
  const runs = new CheckoutRerailRuns({
    sessionId: "python", workspaceRoot: root, catalog: catalogs.catalog(root), nestedCheckouts: () => [],
    editCheckWaitMs: opening ? 1000 : undefined,
    audits: {
      // The whole-checkout audit can also finish while the local worker runs.
      start: audit => audit.ruleRevisions.some(rule => watched.includes(rule.ruleId)) ? "edit" : "other",
      finish(id, result) { if (id === "edit") results.push(result); }, progress() {}, interrupt() {},
    },
    steerTarget: { sessionId: "python", workspaceRoot: root, presentPath: path => path, steerShell: undefined, delivery: { async requestSteer() {} } },
  }, pool);
  async function edit(path: string, generatedText: string) {
    writeFileSync(join(root, path), generatedText);
    const language = path.endsWith(".js") ? "typescript" : "python";
    await runs.gather([{ path, language, previousText: "", generatedText }], 1, "touched-files", "steer", "session");
    await runs.settleUnwaited();
    expect(results.map(result => result.failures)).toEqual([[]]);
    return results.flatMap(result => result.violations?.map(item => item.ruleId) ?? []).sort();
  }
  return { runs, edit };
}

/**
 * Store each program the opening of `root` asks for, as installation, a setting's change or an earlier session does
 * before it: a small program nothing stored is its worker's to compile, and these cases read a stored one.
 */
async function storeOpening(rerailHome: string, root: string, catalogs: CheckoutCatalogs): Promise<void> {
  for (const group of activeLocalGroups(catalogs.catalog(root).snapshot().rerailRules)) {
    await prepareLocalProgram(rerailHome, programs.groupProgram(root, group), {});
  }
}

it("returns from packs add before preparing and reads the daemon's program on the first edit", { timeout: PACK_RULE_TIMEOUT }, async () => {
  expect(storedAtInstall).toEqual([]);
  const root = mkdtempSync(join(home, "checkout-"));
  mkdirSync(join(root, "app"));
  setUpTestRepository(root, { packs: ["python"] });
  const before = stored();
  const catalogs = new CheckoutCatalogs();
  const { pool, asked, folders, prepared } = workers();
  const { runs, edit } = checkout(root, catalogs, pool, true);
  try {
    await runs.open();
    expect(await edit("app/first.py", source)).toEqual(expected);
    expectStoredRead(asked(), folders, prepared());
    // The daemon stored one program. The opening and the edit both used its key.
    expect([storedByDaemon.map(([, pack]) => pack), stored()]).toEqual([["python"], before]);
  } finally {
    await runs.close();
    catalogs.close();
  }
});

it("prepares the program when rules import turns a Ruff rule off, and the first edit's opening builds none", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const root = mkdtempSync(join(home, "checkout-"));
  mkdirSync(join(root, "app"));
  const repositoryKey = setUpTestRepository(root, { packs: ["python"] });
  const before = stored();
  const catalogs = new CheckoutCatalogs();
  const { pool, asked, folders, prepared } = workers();
  const { runs, edit } = checkout(root, catalogs, pool, true);
  try {
    const dump = exportRulesDump(catalogs.database);
    const repository = dump.repositories.find(row => row.repositoryKey === repositoryKey)!;
    repository.settings.push({ folder: "", targetKind: "rule", targetId: "ruff-f822-undefined-export", on: false, mode: null, origin: "lint-config" });
    const file = join(root, "rules.json");
    const renamed = { ...repository, repositoryKey: "example.org/renamed", aliases: [repositoryKey] };
    writeFileSync(file, JSON.stringify({ ...dump, repositories: [renamed] }));
    const progress = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    expect(await runRulesCommand(["import", file], () => "usage", { stdout: { write: () => true } }, {})).toBe(0);
    expect(stored()).toEqual(before);
    await prepareRequestedPrograms();
    const calibrated = stored();
    await runs.open();
    expect(await edit("app/calibrated.py", source)).toEqual(expected);
    expectStoredRead(asked(), folders, prepared());
    // The repository's own program, stored by that preparation, is the one its opening asked for.
    expect([calibrated.filter(image => !before.some(([key]) => key === image[0])).map(([, pack]) => pack), stored()]).toEqual([[undefined], calibrated]);
    expect(progress.mock.calls.filter(([line]) => String(line).startsWith("Preparing pack rules for "))).toEqual([[`Preparing pack rules for ${root}…\n`]]);
  } finally {
    await runs.close();
    catalogs.close();
  }
});

it("reads a stored program of TypeScript-language rules on the first edit of a JavaScript file", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const root = mkdtempSync(join(home, "dialects-"));
  const own = join(root, ".rerail", "rules");
  mkdirSync(own, { recursive: true });
  // The shipped rule reads every TypeScript and JavaScript suffix, so its engine prepares a program for each dialect;
  // its copy reads JavaScript files alone, so the edit's programs are ones only a JavaScript sample prepares.
  const rule = readFileSync(repositoryPath("packs", "javascript", "rules", "eslint-no-debugger.rerail"), "utf8");
  const ids = ["own-debugger", "own-debugger-js"];
  writeFileSync(join(own, `${ids[0]}.rerail`), rule.replace("eslint-no-debugger", ids[0]!));
  writeFileSync(join(own, `${ids[1]}.rerail`), rule.replace("eslint-no-debugger", ids[1]!).replace(/^\.scope include .*$/mu, `.scope include "**/*.js"`));
  setUpTestRepository(root, {});
  const catalogs = new CheckoutCatalogs();
  const { pool, asked, folders, prepared } = workers();
  const { runs, edit } = checkout(root, catalogs, pool, true, ids);
  try {
    await storeOpening(home, root, catalogs);
    await openBeforeEdit(runs, pool);
    expect(await edit("bad.js", "debugger;\n")).toEqual(ids);
    expectStoredRead(asked(), folders, prepared());
  } finally {
    await runs.close();
    catalogs.close();
  }
});

it("uses the program another process publishes as it releases the lock its warm-up's build waits for", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const root = mkdtempSync(join(home, "checkout-"));
  setUpTestRepository(root, { packs: ["python"] });
  const catalogs = new CheckoutCatalogs();
  const { pool } = workers();
  const { runs, edit } = checkout(root, catalogs, pool, true);
  const image = join(home, "rr-programs", storedByDaemon[0]![0]);
  const stage = join(home, "publishing");
  renameSync(image, stage);
  let closed = false;
  // Whether the warm-up's build waited for the lock before the other process published: without a build, none did.
  let waited = false;
  try {
    const children = await whileAnotherPrepares(async () => {
      const child = vi.spyOn(childProcess, "runChild");
      const builds = vi.spyOn(programs, "prepareLocalProgram");
      // Nothing stored: the worker compiles this small program as main's does, and the build waits for the lock.
      await runs.open();
      expect(await edit("first.py", source)).toEqual(expected);
      await runs.close();
      closed = true;
      // The build its warm-up asked for goes on past the close, and ends once the other process publishes.
      await Promise.all(builds.mock.results.map(result => result.value));
      return child.mock.calls.filter(([request]) => request("out").kind === "prepare").length;
    }, asked => {
      waited = asked;
      renameSync(stage, image);
    });
    expect({ waited, children, stored: existsSync(image) }).toEqual({ waited: true, children: 0, stored: true });
  } finally {
    if (!closed) await runs.close();
    catalogs.close();
  }
});

/** A new checkout of the Python pack, its catalogs and workers; `set` changes its settings before its session opens. */
function pythonCheckout(opening: boolean, set?: (catalogs: CheckoutCatalogs, repositoryKey: string) => void) {
  const root = mkdtempSync(join(home, "checkout-"));
  mkdirSync(join(root, "app"));
  const repositoryKey = setUpTestRepository(root, { packs: ["python"] });
  const catalogs = new CheckoutCatalogs();
  set?.(catalogs, repositoryKey);
  const used = workers();
  const session = checkout(root, catalogs, used.pool, opening);
  const close = async (): Promise<void> => {
    await session.runs.close();
    catalogs.close();
  };
  return { root, catalogs, ...used, ...session, close };
}

it.each(["bad.py", "bad.pyi", "test_bad.py"])("reads a prepared Python program on the first edit of %s", { timeout: PACK_RULE_TIMEOUT }, async name => {
  const { runs, edit, asked, folders, prepared, close } = pythonCheckout(false);
  try {
    await runs.open();
    expect(await edit(`app/${name}`, source)).toEqual(name.endsWith(".pyi") ? ["ruff-e722-bare-except", "ruff-pyi010-non-empty-stub-body"] : expected);
    // The opening measures the stored program, so the edit can find it already open in the worker.
    expectStoredRead(asked(), folders, prepared());
  } finally {
    await close();
  }
});

it("reads both stores of a program split past the byte limit, a setting's options included, on the first edit", { timeout: PACK_RULE_TIMEOUT }, async () => {
  // Force only the combined store over its byte limit. The worker must read both smaller stores, options included.
  const run = childProcess.runChild;
  vi.spyOn(childProcess, "runChild").mockImplementation(async (request, options, afterExit) =>
    run(request, options, async (directory, ended) => {
      const input = request("");
      if (input.kind === "prepare" && input.policies.length > 4) {
        truncateSync(join(directory, "image", "store", "session.sqlite"), 512 * 1024 ** 2 + 1);
      }
      await afterExit?.(directory, ended);
    }));
  const { root, catalogs, pool, runs, edit, asked, folders, prepared, close } = pythonCheckout(true, (settings, repositoryKey) => setRuleSetting(settings.database, {
    owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: "ruff-c901-complex-structure",
    on: true, mode: null, config: { "mccabe.max-complexity": 1 },
  }));
  try {
    // A setting makes a new program, stored before the opening that reads it.
    await storeOpening(home, root, catalogs);
    await openBeforeEdit(runs, pool);
    expect(await edit("app/configured.py", source)).toEqual([...expected, "ruff-c901-complex-structure"].sort());
    expectStoredRead(asked(), folders, prepared());
    const images = join(home, "rr-programs");
    expect(stored().some(([key]) => ["0", "1"].every(side => existsSync(join(images, key, side, "digest"))))).toBe(true);
  } finally {
    await close();
  }
});

it("reads the program stored for a new engine on the first edit", { timeout: PACK_RULE_TIMEOUT }, async () => {
  vi.spyOn(checks, "engineBuild").mockReturnValue("new engine");
  const { root, catalogs, pool, runs, edit, asked, folders, prepared, close } = pythonCheckout(true);
  try {
    // An engine upgrade makes a new program, stored before the opening that reads it.
    await storeOpening(home, root, catalogs);
    await openBeforeEdit(runs, pool);
    expect(await edit("app/upgraded.py", source)).toEqual(expected);
    expectStoredRead(asked(), folders, prepared());
  } finally {
    await close();
  }
});

it("reads the pack's program on workers that ran another checkout's own and individual rules", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const { catalogs, pool, runs, edit, asked, folders, prepared, close } = pythonCheckout(false);
  const other = mkdtempSync(join(home, "other-"));
  const own = join(other, ".rerail", "rules");
  mkdirSync(own, { recursive: true });
  const rule = readFileSync(join(home, "python", "rules", "ruff-e722-bare-except.rerail"), "utf8");
  writeFileSync(join(own, "own-except.rerail"), rule.replace("ruff-e722-bare-except", "own-except"));
  // The stub rule belongs to the opening's program but does not take this edit.
  setUpTestRepository(other, { rerailRules: ["bandit-b307-eval", "ruff-pyi010-non-empty-stub-body"] });
  const first = checkout(other, catalogs, pool, true);
  try {
    try {
      await storeOpening(home, other, catalogs);
      await openBeforeEdit(first.runs, pool);
      const opening = asked();
      expectStoredRead(opening, folders, prepared());
      expect(await first.edit("other.py", source)).toEqual(["bandit-b307-eval", "own-except"]);
      // The edit runs once in each program the opening read, and opens and prepares nothing more.
      const read = opening.flatMap(request => "read" in request && request.read ? [request.opened] : []);
      expect(asked().map(request => "ran" in request && !request.prepares ? request.ran : request).sort()).toEqual(read.sort());
    } finally {
      await first.runs.close();
    }
    await runs.open();
    expect(await edit("app/reused.py", source)).toEqual(expected);
    expectStoredRead(asked(), folders, prepared());
  } finally {
    await close();
  }
});

// A stored program holds no file of a checkout, and a file-local check reads only the file the hook reported: another
// writer's file cannot change what it finds, and a full run finds that file's own.
it("finds what a full run without the stored program finds in the reported file, beside a file no hook reported", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const root = mkdtempSync(join(home, "checkout-"));
  mkdirSync(join(root, "app"));
  setUpTestRepository(root, { packs: ["python"] });
  const catalogs = new CheckoutCatalogs();
  const { pool, asked, folders, prepared } = workers();
  const { runs, edit } = checkout(root, catalogs, pool, false);
  try {
    await runs.open();
    writeFileSync(join(root, "app", "other.py"), source);
    const checked = await edit("app/bad.py", source);
    expectStoredRead(asked(), folders, prepared());
    const rules = catalogs.catalog(root).snapshot().rerailRules.filter(rule => rule.fileLocal && rule.placement.some(entry => entry.mode !== null));
    const { policies, options } = localProgram(rules);
    const full = new RrSession(preparationBudgets());
    try {
      const outcome = await full.run(root, { policies: [...policies], options: { ...options } }, preparationBudgets().deadlineMs);
      const found = (path: string) => outcome.status === "completed" ? outcome.findings.filter(finding => finding.path === path).map(finding => finding.policy).sort() : outcome;
      expect([found("app/bad.py"), found("app/other.py")]).toEqual([checked, expected]);
    } finally {
      await full.close();
    }
  } finally {
    await runs.close();
    catalogs.close();
  }
});

// The engine's own trace counts the programs it prepares: a worker that opens the stored copy reads them from it, and
// one with nothing stored prepares them all, as main's workers do. A copy the engine cannot use costs the same as none.
it("prepares far fewer engine programs for a first edit whose program is stored than for one whose program is not", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const counts: number[] = [];
  // The same rules and file each time: the daemon stored their program for this engine, and nothing for another.
  for (const engine of [undefined, "an engine nothing stored a program for"]) {
    if (engine !== undefined) vi.spyOn(checks, "engineBuild").mockReturnValue(engine);
    const { runs, edit, prepared, close } = pythonCheckout(false);
    try {
      await runs.open();
      expect(await edit("app/bad.py", source)).toEqual(expected);
      counts.push(prepared());
    } finally {
      await close();
    }
  }
  const [fromStore, withoutStore] = counts;
  expect({ fromStore, fewer: fromStore! * 4 < withoutStore! }).toEqual({ fromStore: 0, fewer: true });
});

// A large program (128 rules or more), stored whole or, past the byte limit, in halves, read on the first edit.
it.each([["whole", false], ["in halves", true]])("reads a stored program of 128 rules %s on the first edit", { timeout: PACK_RULE_TIMEOUT }, async (_name, split) => {
  const run = childProcess.runChild;
  vi.spyOn(childProcess, "runChild").mockImplementation(async (request, options, afterExit) =>
    run(request, options, async (directory, ended) => {
      const input = request("");
      if (split && input.kind === "prepare" && input.policies.length > 64) {
        truncateSync(join(directory, "image", "store", "session.sqlite"), 512 * 1024 ** 2 + 1);
      }
      await afterExit?.(directory, ended);
    }));
  const root = mkdtempSync(join(home, "many-"));
  const own = join(root, ".rerail", "rules");
  mkdirSync(own, { recursive: true });
  const rule = readFileSync(join(home, "python", "rules", "ruff-e722-bare-except.rerail"), "utf8");
  const ids = Array.from({ length: 128 }, (_, index) => `own-except-${index}`);
  for (const id of ids) writeFileSync(join(own, `${id}.rerail`), rule.replace("ruff-e722-bare-except", id));
  setUpTestRepository(root, {});
  const catalogs = new CheckoutCatalogs();
  const { pool, asked, folders, prepared } = workers();
  const { runs, edit } = checkout(root, catalogs, pool, true, ids);
  try {
    await storeOpening(home, root, catalogs);
    await openBeforeEdit(runs, pool);
    expect(await edit("many.py", source)).toEqual(ids.toSorted());
    const [group] = activeLocalGroups(catalogs.catalog(root).snapshot().rerailRules);
    expect(existsSync(join(home, "rr-programs", programs.programKey(programs.groupProgram(root, group!))!, "0", "digest"))).toBe(split);
    expectStoredRead(asked(), folders, prepared());
  } finally {
    await runs.close();
    catalogs.close();
  }
});
