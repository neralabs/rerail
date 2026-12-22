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
import { localWorkerBudgets, preparationBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { CheckoutRerailRuns } from "../../../src/engine/rr/rr-checkout-runs.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
import { prepareRequestedPrograms } from "../../../src/engine/rr/programs/rr-checkout-programs.js";
import * as programs from "../../../src/engine/rr/programs/rr-pack-program.js";
import { localProgram, prepareLocalProgram } from "../../../src/engine/rr/programs/rr-pack-program.js";
import { activeLocalGroups } from "../../../src/engine/rr/rr-local-checks.js";
import { RrSession } from "../../../src/engine/rr/rr-session.js";
import { addPackSpecs } from "../../../src/setup/index.js";
import { PACK_RULE_TIMEOUT } from "../../support/engine/pack-rerail-rule.js";
import { profileRequests } from "../../support/engine/rr-profile.js";
import { installPack, linkingPackStore, pythonPackOf } from "../../support/installed-packs.js";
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
 */
async function whileAnotherPrepares<T>(work: () => Promise<T>, publish?: () => void): Promise<T> {
  const take = fileLock.withHomeLock;
  const [holds, letGo] = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
  const holder = take(home, { name: "rr-programs", busy: () => new Error("held") }, async () => {
    holds.resolve();
    await letGo.promise;
    publish?.();
  });
  await holds.promise;
  const native = loadNativeBinding();
  const lockExclusive = (path: string, waitMs: number) => {
    const waiting = native.lockExclusive(path, waitMs);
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
});
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
});
afterAll(() => removeFolder(home));

/** Profile the actual workers, never the separate process building an image at open. */
function workers(root: string) {
  const folder = join(root, "reports");
  const reports = profileRequests(folder);
  vi.stubEnv("RERAIL_PROFILE", undefined);
  const pool = new RrLocalPool(reported => {
    vi.stubEnv("RERAIL_PROFILE", folder);
    const session = new RrSession(localWorkerBudgets(), reported);
    vi.stubEnv("RERAIL_PROFILE", undefined);
    return session;
  }, undefined, () => 1);
  return { pool, reports };
}

/** Opening can answer before a worker finishes warming. Keep its store reads separate from the edit's. */
async function openBeforeEdit(runs: CheckoutRerailRuns, pool: RrLocalPool, root: string, reports: () => string[]): Promise<string[]> {
  const preparing = vi.spyOn(programs, "prepareLocalProgram");
  const warming = vi.spyOn(pool, "warm");
  await runs.open();
  await Promise.all(preparing.mock.results.map(result => result.value));
  await Promise.all(warming.mock.results.map(result => result.value));
  const profiled = readdirSync(join(root, "reports"), { recursive: true, encoding: "utf8" }).some(name => name.endsWith("profile.txt"));
  return profiled ? reports() : [];
}

/** A worker report's decision that it compiled a program rather than read one. */
const compiled = (line: string): boolean => line === "  - prepared" || line.startsWith("  - prepared,");

// A private preparation can itself be followed by a store read. Check both decisions in every worker report.
function expectStoredRead(decisions: string[]): void {
  expect(decisions.filter(compiled)).toEqual([]);
  expect(decisions.some(line => line.startsWith("  - read from the store:"))).toBe(true);
}

/** How many of the workers' engine runs at `root` (`workers`) compiled a program: each run writes its own report. */
function compilingRuns(root: string): number {
  const folder = join(root, "reports");
  return readdirSync(folder, { recursive: true, encoding: "utf8" }).filter(name => name.endsWith("profile.txt"))
    .filter(name => readFileSync(join(folder, name), "utf8").split("\n").some(compiled)).length;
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

it("waits for the daemon's preparation of the installed pack and reads it on the first edit", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const root = mkdtempSync(join(home, "checkout-"));
  setUpTestRepository(root, { packs: ["python"] });
  const catalogs = new CheckoutCatalogs();
  const { pool } = workers(root);
  const { runs, edit } = checkout(root, catalogs, pool, true);
  const release = Promise.withResolvers<void>();
  const child = childProcess.runChild;
  vi.spyOn(checks, "engineBuild").mockReturnValue("not stored yet");
  const [group] = activeLocalGroups(catalogs.catalog(root).snapshot().rerailRules);
  let shared = 0;
  vi.spyOn(childProcess, "runChild").mockImplementation(async (requestOf, ...rest) => {
    if (requestOf("").kind === "prepare") {
      shared += 1;
      await release.promise;
    }
    return child(requestOf, ...rest);
  });
  const preparing = prepareLocalProgram(home, localProgram(group!), {});
  const ask = programs.prepareLocalProgram;
  const asked = Promise.withResolvers<void>();
  vi.spyOn(programs, "prepareLocalProgram").mockImplementation(async (...args) => {
    asked.resolve();
    return await ask(...args);
  });
  const first = edit("first.py", source);
  try {
    // Hold the daemon's build until the edit has asked for its program, or has ended without it.
    await Promise.race([asked.promise, first]);
    release.resolve();
    expect(await first).toEqual(expected);
    // One preparation of the program: the daemon's, which the edit waited for, and none in a worker beside it.
    expect([shared, compilingRuns(root)]).toEqual([1, 0]);
  } finally {
    release.resolve();
    await Promise.allSettled([preparing, first]);
    await runs.close();
    catalogs.close();
  }
});

it("returns from packs add before preparing and reads the daemon's program on the first edit", { timeout: PACK_RULE_TIMEOUT }, async () => {
  expect(storedAtInstall).toEqual([]);
  const root = mkdtempSync(join(home, "checkout-"));
  mkdirSync(join(root, "app"));
  setUpTestRepository(root, { packs: ["python"] });
  const before = stored();
  const catalogs = new CheckoutCatalogs();
  const { pool, reports } = workers(root);
  const { runs, edit } = checkout(root, catalogs, pool, true);
  try {
    await runs.open();
    expect(await edit("app/first.py", source)).toEqual(expected);
    expectStoredRead(reports());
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
  const { pool, reports } = workers(root);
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
    expectStoredRead(reports());
    // The repository's own program, stored by that preparation, is the one its opening asked for.
    expect([calibrated.filter(image => !before.some(([key]) => key === image[0])).map(([, pack]) => pack), stored()]).toEqual([[undefined], calibrated]);
    expect(progress.mock.calls.filter(([line]) => String(line).startsWith("Preparing pack rules for "))).toEqual([[`Preparing pack rules for ${root}…\n`]]);
  } finally {
    await runs.close();
    catalogs.close();
  }
});

it("reads the four JavaScript packs at their defaults without preparing a program on the first edit", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const jsHome = mkdtempSync(join(home, "js-"));
  vi.stubEnv("RERAIL_HOME", jsHome);
  const packs = ["javascript", "typescript", "react", "node"];
  for (const id of packs) installPack(id);
  const root = mkdtempSync(join(jsHome, "checkout-"));
  setUpTestRepository(root, { packs });
  const catalogs = new CheckoutCatalogs();
  const { pool, reports } = workers(root);
  const { runs, edit } = checkout(root, catalogs, pool, true, ["eslint-no-debugger"]);
  try {
    await openBeforeEdit(runs, pool, root, reports);
    expect(await edit("bad.js", "debugger;\n")).toContain("eslint-no-debugger");
    expectStoredRead(reports());
  } finally {
    await runs.close();
    catalogs.close();
  }
});

it("uses the program another process publishes as it releases the opening's lock", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const root = mkdtempSync(join(home, "checkout-"));
  setUpTestRepository(root, { packs: ["python"] });
  const catalogs = new CheckoutCatalogs();
  const { pool, reports } = workers(root);
  const { runs, edit } = checkout(root, catalogs, pool, true);
  const image = join(home, "rr-programs", storedByDaemon[0]![0]);
  const stage = join(home, "publishing");
  renameSync(image, stage);
  try {
    await whileAnotherPrepares(async () => {
      await runs.open();
      expect(await edit("first.py", source)).toEqual(expected);
      expectStoredRead(reports());
    }, () => renameSync(stage, image));
  } finally {
    await runs.close();
    catalogs.close();
  }
});

it.each(["bad.py", "test_bad.py", "__init__.py", "bad.pyi", "reused.py", "configured.py", "upgraded.py"])(
  "reads a prepared Python program on the first edit of %s", { timeout: PACK_RULE_TIMEOUT }, async name => {
    const root = mkdtempSync(join(home, "checkout-"));
    mkdirSync(join(root, "app"));
    const repositoryKey = setUpTestRepository(root, { packs: ["python"] });
    const catalogs = new CheckoutCatalogs();
    const { pool, reports } = workers(root);
    if (name === "configured.py") {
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
      setRuleSetting(catalogs.database, {
        owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: "ruff-c901-complex-structure",
        on: true, mode: null, config: { "mccabe.max-complexity": 1 },
      });
    }
    if (name === "upgraded.py") vi.spyOn(checks, "engineBuild").mockReturnValue("new engine");
    const { runs, edit } = checkout(root, catalogs, pool, name === "upgraded.py" || name === "configured.py");
    try {
      if (name === "reused.py") {
        const other = mkdtempSync(join(home, "other-"));
        const own = join(other, ".rerail", "rules");
        mkdirSync(own, { recursive: true });
        const rule = readFileSync(join(home, "python", "rules", "ruff-e722-bare-except.rerail"), "utf8");
        writeFileSync(join(own, "own-except.rerail"), rule.replace("ruff-e722-bare-except", "own-except"));
        // The stub rule belongs to the opening's program but does not take this edit.
        setUpTestRepository(other, { rerailRules: ["bandit-b307-eval", "ruff-pyi010-non-empty-stub-body"] });
        const first = checkout(other, catalogs, pool, true);
        try {
          const opening = await openBeforeEdit(first.runs, pool, root, reports);
          expect(await first.edit("other.py", source)).toEqual(["bandit-b307-eval", "own-except"]);
          const editReports = reports();
          expectStoredRead([...opening, ...editReports]);
          expect(editReports).toContainEqual(expect.stringMatching(/^  - reused: this process prepared the same program/u));
        } finally {
          await first.runs.close();
        }
      }
      let opening: string[] = [];
      if (name === "configured.py" || name === "upgraded.py") opening = await openBeforeEdit(runs, pool, root, reports);
      else await runs.open();
      const findings = name === "configured.py" ? [...expected, "ruff-c901-complex-structure"].sort() : expected;
      expect(await edit(`app/${name}`, source)).toEqual(name.endsWith(".pyi") ? ["ruff-e722-bare-except", "ruff-pyi010-non-empty-stub-body"] : findings);
      // The opening measures the stored program, so the edit can find it already open in the worker.
      expectStoredRead([...opening, ...reports()]);
      if (name === "configured.py") {
        const images = join(home, "rr-programs");
        expect(stored().some(([key]) => ["0", "1"].every(side => existsSync(join(images, key, side, "digest"))))).toBe(true);
      }
    } finally {
      await runs.close();
      catalogs.close();
    }
  },
);

// A stored program holds no file of a checkout, and a file-local check reads only the file the hook reported: another
// writer's file cannot change what it finds, and a full run finds that file's own.
it("finds what a full run without the stored program finds in the reported file, beside a file no hook reported", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const root = mkdtempSync(join(home, "checkout-"));
  mkdirSync(join(root, "app"));
  setUpTestRepository(root, { packs: ["python"] });
  const catalogs = new CheckoutCatalogs();
  const { pool, reports } = workers(root);
  const { runs, edit } = checkout(root, catalogs, pool, false);
  try {
    await runs.open();
    writeFileSync(join(root, "app", "other.py"), source);
    const checked = await edit("app/bad.py", source);
    expectStoredRead(reports());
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
