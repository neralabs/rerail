import * as childProcess from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import * as fs from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, type MockInstance, vi } from "vitest";

vi.mock("node:child_process", { spy: true });
vi.mock("node:fs/promises", { spy: true });

/** What each placement's submodule read waits for first, by the checkout it reads: nothing unless a case sets it. */
const submoduleReads = vi.hoisted(() => ({ before: (_checkout: string): Promise<void> | undefined => undefined }));
vi.mock("../../../src/engine/catalog/checkouts/declared-submodules.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/engine/catalog/checkouts/declared-submodules.js")>(
    "../../../src/engine/catalog/checkouts/declared-submodules.js",
  );
  return {
    ...actual,
    learnDeclaredSubmodules: async (...args: Parameters<typeof actual.learnDeclaredSubmodules>) => {
      await submoduleReads.before(args[0]);
      return await actual.learnDeclaredSubmodules(...args);
    },
  };
});

/** An edit batch a session's router audited, as far as a case reads it. */
interface AuditedBatch {
  readonly owner?: string | undefined;
  readonly edits: ReadonlyArray<{ readonly path: string }>;
}
/** Each batch a router audited (`auditGeneratedEdits`), with the session whose evaluator ran it. */
const audited = vi.hoisted(() => ({ calls: [] as Array<readonly [string, AuditedBatch]> }));
vi.mock("../../../src/engine/code-rule/checkout-code-rule-router.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/engine/code-rule/checkout-code-rule-router.js")>(
    "../../../src/engine/code-rule/checkout-code-rule-router.js",
  );
  const { prototype } = actual.CheckoutCodeRuleRouter;
  const audit = prototype.auditGeneratedEdits;
  prototype.auditGeneratedEdits = async function (this: typeof prototype, ...args: Parameters<typeof audit>) {
    audited.calls.push([args[0], args[1]]);
    return await audit.apply(this, args);
  };
  return actual;
});

import { CodeRuleBridge, codeRuleSchema, RepositoryWorktreeWalks, SqliteAuditReader } from "../../../src/engine/index.js";
import { StampTreeWatch } from "../../engine/code-rule/worktree-walks/support/stamp-tree-watch.js";
import { RerailRuntime, SqliteSessionReader } from "../../../src/runtime/index.js";
import { testEmbedder } from "../../support/hook-events.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { startTestRepository } from "../../support/started-repository.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { effectOf } from "../../support/engine/tool-effects.js";

const printRule = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:print", revision: 1, mode: "steer", scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "print", violation: { code: "P", anchor: "witness.span", message: "No print" }, forbid: { ast: { language: "python", rule: { pattern: "print($ARG)" } } } }],
});

const folders: string[] = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

function git(cwd: string, args: readonly string[]): void {
  childProcess.execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "-c", "protocol.file.allow=always", ...args], { cwd, stdio: "ignore" });
}

function repository(path: string): void {
  mkdirSync(path, { recursive: true });
  git(path, ["init", "--quiet", "-b", "main"]);
  writeFileSync(join(path, "app.py"), "def total(value):\n    return value * 2\n");
  git(path, ["add", "app.py"]);
  git(path, ["commit", "--quiet", "-m", "one"]);
}

/**
 * A started repository with no remote, a declared submodule, and `count` linked worktrees beside its main checkout,
 * and the database it is recorded in.
 */
function startedRepository(count: number): { root: string; checkouts: string[]; databasePath: string } {
  const root = realpathSync.native(mkdtempSync(join(tmpdir(), "rerail-first-events-")));
  folders.push(root);
  repository(join(root, "library"));
  const main = join(root, "main");
  repository(main);
  git(main, ["submodule", "add", "--quiet", join(root, "library"), "lib"]);
  git(main, ["commit", "--quiet", "-m", "lib"]);
  const worktrees = Array.from({ length: count }, (_, i) => join(root, `wt-${i}`));
  for (const [i, worktree] of worktrees.entries()) git(main, ["worktree", "add", "--quiet", "-b", `wt-${i}`, worktree]);
  const databasePath = join(root, "rerail.sqlite");
  startTestRepository(main, databasePath);
  return { root, checkouts: [main, ...worktrees], databasePath };
}

const isGit = ([file]: readonly unknown[]): boolean => /^git(\.exe)?$/iu.test(basename(String(file)));

/** The null device as Rerail names it to Git (`--git-dir`) to ask it outside any repository. */
const NULL_DEVICE = process.platform === "win32" ? "nul" : "/dev/null";

/**
 * The arguments of each Git process the caller's thread waited on (`spawnSync`) while `act` ran. With `installation`
 * false, Git asked outside any repository (`--git-dir` the null device) is left out: a process reads its Git's
 * installation that way once, at its first engine read, and under GIT_CONFIG_NOSYSTEM the remote does not need it.
 */
async function blockingGitStarts(act: () => Promise<unknown>, installation: boolean): Promise<string[][]> {
  const calls = vi.mocked(childProcess.spawnSync).mock.calls;
  const before = calls.length;
  await act();
  const counted = (call: readonly unknown[]): boolean => isGit(call) && (installation || !(call[1] as string[]).includes(`--git-dir=${NULL_DEVICE}`));
  return calls.slice(before).filter(counted).map(([, args]) => (args as string[]).filter((arg, i, all) => arg !== "-c" && all[i - 1] !== "-c"));
}

function openedBridge(opened: MockInstance<CodeRuleBridge["openWorkspace"]>, sessionId: string): CodeRuleBridge {
  const bridge = opened.mock.contexts[opened.mock.calls.findIndex(([id]) => id === sessionId)];
  if (!(bridge instanceof CodeRuleBridge)) throw new Error(`Code rules did not open for ${sessionId}`);
  return bridge;
}

describe("a repository's first events in a daemon", () => {
  describe("with six worktrees", () => {
    let started: ReturnType<typeof startedRepository>;
    // Built before the case, so the case's 5 s covers the sessions alone: built inside it, one run in 20 passed 5 s on a
    // busy Linux machine.
    beforeEach(() => {
      started = startedRepository(6);
    });
    afterEach(() => {
      vi.unstubAllEnvs();
    });

    // The first runs before any engine read of the process, as a daemon's first sessions do; the test home sets
    // GIT_CONFIG_NOSYSTEM, under which the remote names no system file.
    it.each([
      ["with the system file read, before the process read Git's installation", undefined],
      ["with GIT_CONFIG_NOSYSTEM set", "1"],
    ])("open sessions in the main checkout and six worktrees, each writing a file in another, record each one's events in order, and start no Git the daemon waits on, %s", async (_, noSystem) => {
      vi.stubEnv("GIT_CONFIG_NOSYSTEM", noSystem);
      const { root, checkouts, databasePath } = started;
      const runtime = new RerailRuntime({ storageRoot: join(root, "sessions"), databasePath, workspaceRoot: checkouts[0]!, autostart: false, embedder: testEmbedder });
      const reader = new SqliteSessionReader(databasePath);
      // Eight sessions: two in the main checkout, one in each worktree; each writes a file in another worktree, which the
      // router finds the checkout of, and that checkout's submodules.
      const sessions = [checkouts[0]!, ...checkouts].slice(0, 8).map((cwd, i) => ({ sessionId: `first-${i}`, cwd, file: join(checkouts[(i + 1) % 7]!, `written_${i}.py`) }));
      try {
        const blocking = await blockingGitStarts(() => Promise.all(sessions.map(async ({ sessionId, cwd, file }) => {
          const call = { sessionId, toolCallId: `call-${sessionId}`, toolName: "Write", input: { file_path: file, content: "x = 1\n" } };
          await Promise.all([
            runtime.ingest({ kind: "session-start", eventId: `${sessionId}-start`, session: { host: "claude-code", sessionId, cwd } }),
            // Sent before the start is answered: it waits for its session, in order.
            runtime.ingest({ kind: "call", eventId: `${sessionId}-call`, ...call, effect: effectOf(call.toolName, call.input) }),
          ]);
          writeFileSync(file, "x = 1\n");
          await runtime.ingest({ kind: "result", eventId: `${sessionId}-result`, ...call, output: "" });
        })), noSystem === undefined);
        expect(blocking).toEqual([]);
        for (const { sessionId } of sessions) {
          const kinds = reader.events(sessionId).map(event => event.kind).filter(kind => ["session-start", "call", "result"].includes(kind));
          expect(kinds).toEqual(["session-start", "call", "result"]);
        }
      } finally {
        await runtime.dispose();
        reader.close();
      }
    });
  });

  it("answers a session's start once its own checkout is placed, and places another worktree only once a call reaches it", { timeout: 30_000 }, async () => {
    const { root, checkouts, databasePath } = startedRepository(3);
    const [main, worktree] = checkouts as [string, string];
    const runtime = new RerailRuntime({ storageRoot: join(root, "sessions"), databasePath, workspaceRoot: main, autostart: false, embedder: testEmbedder });
    // Each placement learns the submodules of the checkout it places.
    const learnt: string[] = [];
    submoduleReads.before = checkout => {
      learnt.push(basename(checkout));
      return undefined;
    };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "own-start", session: { host: "claude-code", sessionId: "own", cwd: main } });
      expect(learnt).toEqual(["main"]);
      const call = { sessionId: "own", toolCallId: "call-there", toolName: "Bash", input: { command: "ls" }, cwd: worktree };
      await runtime.ingest({ kind: "call", eventId: "own-call", ...call, effect: effectOf(call.toolName, call.input) });
      expect(learnt.toSorted()).toEqual(["main", basename(worktree)].toSorted());
    } finally {
      submoduleReads.before = () => undefined;
      await runtime.dispose();
    }
  });

  // The call that first reaches a worktree waits for its placement, off the daemon's thread; once the walk of the
  // checkouts the session works in reads it, the write there is that session's own (`cwd`), as a write by one of its
  // calls is.
  it("takes a shell write in a worktree a call first reaches as the session's own whose command ran there, and starts no Git the daemon waits on", { timeout: 60_000 }, async () => {
    const { root, checkouts, databasePath } = startedRepository(2);
    const [main, worktree] = checkouts as [string, string];
    setUpTestRepository(main, { library: [{ kind: "code", rule: printRule }] }, databasePath);
    const runtime = new RerailRuntime({ storageRoot: join(root, "sessions"), databasePath, workspaceRoot: main, autostart: false, embedder: testEmbedder });
    const placing = Promise.withResolvers<void>();
    const held: string[] = [];
    submoduleReads.before = async checkout => {
      if (!basename(checkout).startsWith("wt-")) return;
      held.push(basename(checkout));
      await placing.promise;
    };
    audited.calls.length = 0;
    const file = join(worktree, "shell_there.py");
    const writes = (batch: AuditedBatch): boolean => batch.edits.some(edit => edit.path.endsWith(`${basename(worktree)}/shell_there.py`));
    const call = { sessionId: "own", toolCallId: "call-shell", toolName: "Bash", input: { command: "python3 write.py" }, cwd: worktree };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "own-start", session: { host: "claude-code", sessionId: "own", cwd: main } });
      await runtime.codeRulesOpened("own");
      const blocking = await blockingGitStarts(async () => {
        // The call is answered once the worktree it reaches is placed, which waits here until the case lets it go.
        const calling = runtime.ingest({ kind: "call", eventId: "own-call", ...call, effect: effectOf(call.toolName, call.input) });
        await vi.waitFor(() => expect(held).toEqual([basename(worktree)]), { timeout: 10_000, interval: 20 });
        placing.resolve();
        await calling;
        writeFileSync(file, "print(1)\n");
        await runtime.ingest({ kind: "result", eventId: "own-result", ...call, output: "" });
        await vi.waitFor(() => expect(audited.calls.some(([, batch]) => writes(batch))).toBe(true), { timeout: 30_000, interval: 20 });
      }, false);
      const owners = audited.calls.filter(([, batch]) => writes(batch)).map(([sessionId, batch]) => [sessionId, batch.owner ?? "session"]);
      expect({ blocking, owners }).toEqual({ blocking: [], owners: [["own", "session"]] });
    } finally {
      placing.resolve();
      submoduleReads.before = () => undefined;
      await runtime.dispose();
    }
  });

  it("uses the daemon's session watch for the first shell result without looking up a clone walk during the baseline", { timeout: 30_000 }, async () => {
    const { root, checkouts: [main], databasePath } = startedRepository(0);
    const cwd = main!;
    setUpTestRepository(cwd, { library: [{ kind: "code", rule: printRule }] }, databasePath);
    const watch = new StampTreeWatch({ byFolder: process.platform === "linux" });
    const worktreeWalks = new RepositoryWorktreeWalks({ gapMs: 0, treeWatch: watch });
    const runtime = new RerailRuntime({ storageRoot: join(root, "sessions"), databasePath, workspaceRoot: cwd, autostart: false, embedder: testEmbedder, worktreeWalks, discoveryWaitMs: Infinity });
    const sharedWalk = vi.spyOn(worktreeWalks, "of");
    const opened = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
    const opendir = vi.mocked(fs.opendir);
    const { opendir: realOpendir } = await vi.importActual<typeof fs>("node:fs/promises");
    let lookupsAtBaseline: number | undefined;
    opendir.mockImplementation(async (...args) => {
      if (args[0] === cwd) lookupsAtBaseline ??= sharedWalk.mock.calls.length;
      return await realOpendir(...args);
    });
    try {
      const sessionId = "first-result";
      await runtime.ingest({ kind: "session-start", eventId: "first-start", session: { host: "claude-code", sessionId, cwd } });
      await runtime.codeRulesOpened(sessionId);
      await openedBridge(opened, sessionId).settleWalk();
      const before = opendir.mock.calls.length;
      audited.calls.length = 0;
      const tool = { sessionId, toolCallId: "shell", toolName: "Bash", input: { command: "python3 write.py" }, cwd };
      await runtime.ingest({ kind: "call", eventId: "first-call", ...tool, effect: effectOf(tool.toolName, tool.input) });
      writeFileSync(join(cwd, "app.py"), "print(1)\n");
      await runtime.ingest({ kind: "result", eventId: "first-result", ...tool, output: "" });
      expect({ lookupsAtBaseline, resultListings: opendir.mock.calls.slice(before).filter(([path]) => path === cwd).length }).toEqual({
        lookupsAtBaseline: 0, resultListings: 0,
      });
      expect(audited.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path))).toEqual(["app.py"]);
    } finally {
      opened.mockRestore();
      sharedWalk.mockRestore();
      opendir.mockReset();
      await runtime.dispose();
      worktreeWalks.close();
    }
  });

  it("shares the scan after a session closes during the baseline and sees both writers as a full scan does", { timeout: 30_000 }, async () => {
    const { root, checkouts, databasePath } = startedRepository(2);
    const [main, second, third] = checkouts as [string, string, string];
    const budget = codeRuleSchema.parse({
      ...printRule, id: "test:one-print",
      clauses: [{
        id: "budget", violation: { code: "BUDGET", anchor: "witness.span", message: "One print at most" },
        budget: {
          query: { evidence: { as: "n", query: { ast: { language: "python", rule: { pattern: "print($ARG)" } } }, project: { path: "file.path" } } },
          count: { lte: 1 },
        },
      }],
    });
    setUpTestRepository(main, { library: [{ kind: "code", rule: budget }] }, databasePath);
    const audits = new SqliteAuditReader(databasePath);
    const findings = (ids: readonly string[]) => ids.flatMap(id => {
      const audit = audits.get(id)!;
      expect(audit).toMatchObject({ status: "completed", failures: [] });
      return audit.violations.map(({ ruleId, clauseId, code, path, span }) => ({ ruleId, clauseId, code, path, span }));
    });
    const worktreeWalks = new RepositoryWorktreeWalks({ gapMs: 0, treeWatch: new StampTreeWatch({ byFolder: process.platform === "linux" }) });
    const runtime = new RerailRuntime({ storageRoot: join(root, "sessions"), databasePath, workspaceRoot: main, autostart: false, embedder: testEmbedder, worktreeWalks, discoveryWaitMs: Infinity });
    const opens = async (sessionId: string, cwd: string): Promise<void> => {
      await runtime.ingest({ kind: "session-start", eventId: `${sessionId}-start`, session: { host: "claude-code", sessionId, cwd } });
      await runtime.codeRulesOpened(sessionId);
    };
    const stops = (sessionId: string, eventId: string) => runtime.ingest({ kind: "agent-stop", eventId, sessionId, agentId: "helper" });
    const visits = async (sessionId: string): Promise<void> => {
      const call = { sessionId, toolCallId: `${sessionId}-visit`, toolName: "Bash", input: { command: "pwd" }, cwd: main };
      await runtime.ingest({ kind: "call", eventId: `${sessionId}-call`, ...call, effect: effectOf(call.toolName, call.input) });
      await runtime.ingest({ kind: "result", eventId: `${sessionId}-result`, ...call, output: "" });
    };
    const listing = Promise.withResolvers<void>();
    const release = Promise.withResolvers<void>();
    const opened = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
    const opendir = vi.mocked(fs.opendir);
    const { opendir: realOpendir } = await vi.importActual<typeof fs>("node:fs/promises");
    const mainListings = (): number => opendir.mock.calls.filter(([path]) => path === main).length;
    try {
      await opens("first", main);
      await stops("first", "first-stop");
      opendir.mockImplementation(async (...args) => {
        if (args[0] === second) {
          listing.resolve();
          await release.promise;
        }
        return await realOpendir(...args);
      });
      await opens("second", second);
      await listing.promise;
      await runtime.closeSession("first");
      await opens("third", third);
      // Both sessions have worked in the first checkout, which no longer has a reader of its own.
      const before = mainListings();
      await visits("third");
      await stops("third", "third-stop");
      const scannedByThird = mainListings();
      expect(scannedByThird).toBeGreaterThan(before);
      const secondBridge = openedBridge(opened, "second");
      expect(secondBridge.observedDigest("../main/app.py")).toBeUndefined();

      release.resolve();
      await visits("second");
      await stops("second", "second-stop");
      expect(mainListings() - scannedByThird).toBe(0);

      // Leave second as the sole reader. Otherwise third can record the unclaimed write.
      await runtime.closeSession("third");
      const input = { file_path: join(main, "writer.py"), content: "print(1)\n" };
      const call = { sessionId: "second", toolCallId: "write", toolName: "Write", input, cwd: main };
      await runtime.ingest({ kind: "call", eventId: "write-call", ...call, effect: effectOf(call.toolName, input) });
      writeFileSync(input.file_path, input.content);
      await runtime.ingest({ kind: "result", eventId: "write-result", ...call, output: "" });
      await secondBridge.settleWorktreeWalk();
      // Another writer changes an existing file without a hook. Only the pair exceeds the budget.
      writeFileSync(join(main, "app.py"), "print(2)\n");
      await stops("second", "after-writes");
      await secondBridge.settleWorktreeWalk();
      await secondBridge.settle();
      const incremental = findings(audits.list().audits.filter(audit =>
        audit.sessionId === "second" || audit.recordedBy === "second",
      ).map(audit => audit.auditId));
      await opens("fresh", main);
      const full = findings(await openedBridge(opened, "fresh").audit({ scope: "repository", mode: "log" }));
      expect(full).toMatchObject([{ ruleId: "test:one-print", code: "BUDGET", path: "app.py" }]);
      expect(incremental).toEqual(full);
    } finally {
      audits.close();
      release.resolve();
      opened.mockRestore();
      await runtime.dispose();
      worktreeWalks.close();
      opendir.mockReset();
    }
  });

  it("leaves none of its placement's Git running in the checkout when the session's open fails", async () => {
    const { checkouts, databasePath } = startedRepository(2);
    const checkout = checkouts[0]!;
    // Session records kept in the checkout, where a committed .gitignore folder makes the open fail.
    const storageRoot = join(checkout, ".rerail", "sessions");
    mkdirSync(join(storageRoot, ".gitignore"), { recursive: true });
    writeFileSync(join(storageRoot, ".gitignore", "README"), "committed\n");
    const runtime = new RerailRuntime({ storageRoot, databasePath, workspaceRoot: checkout, autostart: false, embedder: testEmbedder });
    const spawn = vi.mocked(childProcess.spawn);
    const before = spawn.mock.calls.length;
    try {
      await expect(runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "fails", cwd: checkout } })).rejects.toThrow();
      const started = spawn.mock.calls.slice(before).map((call, i) => ({ call, child: spawn.mock.results[before + i]?.value as childProcess.ChildProcess }));
      const running = started.filter(({ call, child }) => isGit(call) && child.exitCode === null && child.signalCode === null);
      expect(started.filter(({ call }) => isGit(call)).length).toBeGreaterThan(0);
      expect(running.map(({ call }) => call[1])).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  });

  /**
   * Disposes a runtime over a repository with twelve worktrees as soon as `open`, given the runtime and the main checkout,
   * has led it to start a Git `picks` takes by its arguments. Resolves with the arguments of each Git started since `open`
   * began that still runs once dispose returned, then, `open` settled, how many Git started after the dispose began, those
   * the caller's thread waited on (`spawnSync`) apart. An `open` that settles before that Git starts fails it at once, the
   * runtime disposed: with the open's own error when it rejected.
   */
  async function disposedAtGit(open: (runtime: RerailRuntime, main: string) => Promise<unknown>, picks: (args: readonly string[]) => boolean): Promise<unknown> {
    const { root, checkouts, databasePath } = startedRepository(12);
    // Git reads each worktree's own config once this is set, so placing the worktrees asks Git for each.
    git(checkouts[0]!, ["config", "extensions.worktreeConfig", "true"]);
    const runtime = new RerailRuntime({ storageRoot: join(root, "sessions"), databasePath, workspaceRoot: checkouts[0]!, autostart: false, embedder: testEmbedder });
    const spawn = vi.mocked(childProcess.spawn);
    const { spawn: realSpawn } = await vi.importActual<typeof childProcess>("node:child_process");
    const placing = Promise.withResolvers<void>();
    spawn.mockImplementation((...args: Parameters<typeof childProcess.spawn>) => {
      if (isGit(args) && picks(args[1])) placing.resolve();
      return realSpawn(...args);
    });
    const before = spawn.mock.calls.length;
    const opening = open(runtime, checkouts[0]!);
    try {
      await Promise.race([placing.promise, opening.then(() => { throw new Error("the open settled before the chosen Git started"); })]);
    } catch (error) {
      await runtime.dispose();
      throw error;
    } finally {
      spawn.mockImplementation(realSpawn);
    }
    const disposing = runtime.dispose();
    const [spawned, blocked] = [spawn.mock.calls.length, vi.mocked(childProcess.spawnSync).mock.calls.length];
    await disposing;
    // Every Git the placement started has exited once dispose returns: none is left running in a checkout.
    const running = spawn.mock.calls.slice(before).filter((call, i) => {
      const child = spawn.mock.results[before + i]?.value as childProcess.ChildProcess;
      return isGit(call) && child.exitCode === null && child.signalCode === null;
    });
    await opening.catch(() => undefined);
    return {
      running: running.map(([, args]) => args),
      spawned: spawn.mock.calls.slice(spawned).filter(isGit).length,
      blocked: vi.mocked(childProcess.spawnSync).mock.calls.slice(blocked).filter(isGit).length,
    };
  }

  it("starts no Git once it is disposed while a session's checkout is being placed", async () => {
    const opened = (runtime: RerailRuntime, main: string): Promise<unknown> =>
      runtime.ingest({ kind: "session-start", eventId: "late-start", session: { host: "claude-code", sessionId: "late", cwd: main } });
    expect(await disposedAtGit(opened, () => true)).toEqual({ running: [], spawned: 0, blocked: 0 });
  });

  // A call's placement of the worktree it first reaches asks Git there (each worktree's own config is read), and the
  // runtime is disposed at that Git: the placement ends with it, and the call looks nothing up after, which would ask Git
  // on the daemon's thread. The open ends once that Git started, as the helper takes an open to.
  it("ends the placement of a worktree a call reaches, its Git exited, and starts no Git once it is disposed while that placement runs", { timeout: 30_000 }, async () => {
    const chosen = Promise.withResolvers<void>();
    const inWorktree = (args: readonly string[]): boolean => {
      const picked = args.some((arg, i) => args[i - 1] === "-C" && basename(arg).startsWith("wt-"));
      if (picked) chosen.resolve();
      return picked;
    };
    const opened = async (runtime: RerailRuntime, main: string): Promise<void> => {
      const session = { host: "claude-code", sessionId: "own", cwd: main } as const;
      await runtime.ingest({ kind: "session-start", eventId: "own-start", session });
      // The evaluator opens, and the turn's end waits for the session folder's walk: the Git they ask is no placement's.
      await runtime.codeRulesOpened("own");
      await runtime.ingest({ kind: "turn-end", eventId: "own-turn", sessionId: "own", session, text: "" });
      const call = { sessionId: "own", toolCallId: "call-there", toolName: "Bash", input: { command: "ls" }, cwd: join(dirname(main), "wt-0") };
      void runtime.ingest({ kind: "call", eventId: "own-call", ...call, effect: effectOf(call.toolName, call.input) }).catch(() => undefined);
      await chosen.promise;
    };
    expect(await disposedAtGit(opened, inWorktree)).toEqual({ running: [], spawned: 0, blocked: 0 });
  });
});
