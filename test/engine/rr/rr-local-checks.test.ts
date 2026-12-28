import { mkdirSync, mkdtempSync, readdirSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import type { CodeRuleEdit, RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import type { ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { QUICK_MARGIN_MS, RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import * as compileChecks from "../../../src/engine/catalog/pack-compile-checks.js";
import * as programs from "../../../src/engine/rr/programs/rr-pack-program.js";
import * as childProcess from "../../../src/engine/rr/rr-child-process.js";
import * as fileLock from "../../../src/engine/native/file-lock.js";
import { defaultRerailHome } from "../../../src/engine/storage/rerail-home.js";
import { RrLocalPool, type RrLocalOutcome, type RrLocalRequest } from "../../../src/engine/rr/rr-local-pool.js";
import { PoolMemory } from "../../../src/engine/rr/rr-run-slots.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import type { RrSourceGap } from "../../../src/engine/rr/rr-runner.js";
import { localWorkerBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { removedCheckoutResult } from "../../../src/engine/rr/rr-removed-checkout.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const tempDirs: string[] = [];

// These checks run on fake pools: a shared preparation stores nothing, so each program is a worker's to prepare.
beforeEach(() => {
  vi.spyOn(programs, "prepareLocalProgram").mockResolvedValue(false);
});

afterEach(async () => {
  vi.restoreAllMocks();
  while (tempDirs.length > 0) await removeFolder(tempDirs.pop()!);
});

function tempDir(prefix: string): string {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  tempDirs.push(dir);
  return dir;
}

function makeRule(dir: string, id: string, include: string[], language: string): RerailRuleEntry {
  const policyPath = join(dir, `${id}.rerail`);
  writeFileSync(policyPath, `.policy "${id}" revision 1\n`);
  return {
    id,
    fileLocal: true,
    documents: [{ path: policyPath, scope: { include, exclude: [], text: [] }, language }],
    files: [{ path: policyPath, sha256: ruleFileSha256(policyPath)! }],
    config: null,
    placement: [{ folder: "", mode: "steer" }],
    provenance: { ruleId: id, revision: 1, payloadHash: "h", source: { kind: "pack", id: "worktree", packId: "worktree" }, repositoryKey: "repo", checkoutPath: dir, placement: [] },
  };
}

describe("RerailLocalChecks", () => {
  it("runs the checkout program on the edited file and delivers steers only for matching rules", async () => {
    const root = tempDir("rr-local-checks-");
    const ruleDir = tempDir("rr-local-rules-");
    writeFileSync(join(root, "a.ts"), "const bad = 1;\n");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    const library = join(ruleDir, "shared.rr");
    writeFileSync(library, ".library \"shared\"\n");
    const python = makeRule(ruleDir, "no-bad-py", ["**/*.py"], "python");
    const pyRule = { ...python, files: [...python.files, { path: library, sha256: ruleFileSha256(library)! }] };

    const ranRequests: RrLocalRequest[] = [];
    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => {
        ranRequests.push(request);
        return {
          status: "completed",
          files: 1,
          wallMs: 18,
          peakRssBytes: 50 * 1024 ** 2,
          failures: [],
          findings: ["no-bad-ts", "no-bad-py"].map(policy => ({
            policy,
            clause: "Bad",
            code: policy,
            message: "avoid bad",
            path: "a.ts",
            line: 1,
            tag: null,
            parameters: {},
            span: { startByte: 0, endByte: 14, startLine: 0, startColumn: 0, endLine: 0, endColumn: 14 },
            fix: null,
          })),
        };
      },
    } as unknown as RrLocalPool;

    const results: AuditResult[] = [];
    const steers: { message: string; metadata?: SteerMetadata }[] = [];
    const audits: AuditRecorder = {
      start: () => "audit-1",
      finish: (_id, result) => { results.push(result); },
      progress: () => undefined,
      interrupt: () => undefined,
    };
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_sessionId, _delivery, content, metadata) => { steers.push({ message: content, ...(metadata === undefined ? {} : { metadata }) }); },
    };

    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule, pyRule],
      catalogRevision: () => "v1",
      audits,
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    const edit: CodeRuleEdit = { path: "a.ts", language: "typescript", generatedText: "const bad = 1;\n", previousText: "" };
    await checks.check([edit], 1, "ai-output", "steer", "session");

    expect(ranRequests).toHaveLength(1);
    expect(ranRequests[0]!.policies).toEqual([tsRule.documents[0]!.path, pyRule.documents[0]!.path]);
    expect(ranRequests[0]!.inputFiles).toEqual(["a.ts"]);
    expect(results).toHaveLength(1);
    expect(results[0]!.status).toBe("completed");
    expect(results[0]!.violations).toHaveLength(1);
    expect(steers).toHaveLength(1);
    expect(steers[0]!.metadata?.ruleIds).toContain("no-bad-ts");
    // Before its first check nothing says a check is quick; after one of 18 ms, a 1 s wait may wait for the next.
    expect(checks.quickWithin(10_000)).toBe(true);
    expect(checks.quickWithin(100)).toBe(false);
  });

  it.each<[string, (local: RerailLocalChecks) => Promise<void>, string[], number]>([
    ["an edit's check of a large program", local => local.check([{ path: "a.ts", language: "typescript", generatedText: "const x = 1;\n", previousText: "" }], 1, "ai-output", "steer", "session"), ["a.ts"], 128],
    ["a session's opening with one rule on", local => local.warm(), [], 1],
    ["a session's opening of a large program", local => local.warm(), [], 128],
  ])("ends at once while the daemon prepares another program, its own program left in line: %s", async (_name, act, files, size) => {
    vi.mocked(programs.prepareLocalProgram).mockRestore();
    const root = tempDir("rr-local-line-");
    const ruleDir = tempDir("rr-local-line-rules-");
    const home = tempDir("rr-local-line-home-");
    vi.stubEnv("RERAIL_HOME", home);
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    vi.spyOn(compileChecks, "engineBuild").mockReturnValue("engine");
    const release = Promise.withResolvers<void>();
    let builds = 0;
    // The other program's build holds the line and fails; the next one in line stores what it prepared.
    vi.spyOn(childProcess, "runChild").mockImplementation(async (_request, _options, afterExit) => {
      if (++builds === 1) {
        await release.promise;
        return { status: "failed", message: "held" };
      }
      const directory = mkdtempSync(join(home, "child-"));
      mkdirSync(join(directory, "image", "store"), { recursive: true });
      writeFileSync(join(directory, "image", "store", "session.sqlite"), "prepared");
      const outcome = { status: "completed", value: true, wallMs: 1, peakRssBytes: 0 } as const;
      await afterExit?.(directory, outcome);
      return outcome;
    });
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    // The daemon prepares another pack's defaults, one build at a time.
    const other = programs.prepareLocalProgram(defaultRerailHome(), { policies: [join(ruleDir, "other.rerail")], options: {}, files: [] }, { pack: "other" });
    const ran: string[][] = [];
    const pool = {
      canDivide: false,
      warm: async () => { ran.push([]); },
      run: async (request: RrLocalRequest) => {
        ran.push([...request.inputFiles]);
        return { status: "completed", files: 1, wallMs: 1, peakRssBytes: 0, failures: [], findings: [] };
      },
    } as unknown as RrLocalPool;
    const rules = Array.from({ length: size }, (_, index) => makeRule(ruleDir, `no-bad-ts-${index}`, ["**/*.ts"], "typescript"));
    const local = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => rules, catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool,
    });
    let ended = false;
    const acted = act(local).then(() => { ended = true; });
    try {
      await vi.waitFor(() => expect({ ran, ended }).toEqual({ ran: [files], ended: true }));
      release.resolve();
      // Its own program stays in line: its build starts once the other ends, and is joined here as a later session joins it.
      await vi.waitFor(() => expect(builds).toBe(2));
      await programs.prepareLocalProgram(home, programs.groupProgram(root, rules));
      expect(readdirSync(join(home, "rr-programs"))).toEqual([programs.programKey(programs.groupProgram(root, rules))]);
    } finally {
      release.resolve();
      await Promise.all([acted, other]);
      local.close();
      vi.unstubAllEnvs();
    }
  });

  const tsEdit = (local: RerailLocalChecks): Promise<void> => local.check([{ path: "a.ts", language: "typescript", generatedText: "const x = 1;\n", previousText: "" }], 1, "ai-output", "steer", "session");
  // Another session's opening waits for the build (no command), or the daemon's start asked for it ({}): its child gives way.
  it.each<[string, (local: RerailLocalChecks) => Promise<void>, number, (policies: number) => boolean, string | undefined, programs.CommandPreparation | undefined]>([
    ["an edit's check, a worker holding it", tsEdit, 128, () => true, undefined, undefined],
    ["an opening, a worker holding it", local => local.warm(), 128, () => true, undefined, undefined],
    ["an edit's check of a small program", tsEdit, 1, () => false, undefined, undefined],
    // An earlier edit, behind another program's build, ran the pack in two halves: a worker holds each half.
    ["an edit's check of an installed pack, workers holding its halves", tsEdit, 252, policies => policies === 126, "typescript", undefined],
    ["an edit's check while the daemon's start builds its program below the daemon's priority", tsEdit, 128, () => false, undefined, {}],
  ])("does not wait for the daemon's build of its own program: %s", async (_name, act, size, holds, pack, command) => {
    vi.mocked(programs.prepareLocalProgram).mockRestore();
    const root = tempDir("rr-local-held-");
    const ruleDir = tempDir("rr-local-held-rules-");
    vi.stubEnv("RERAIL_HOME", tempDir("rr-local-held-home-"));
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    vi.spyOn(compileChecks, "engineBuild").mockReturnValue("engine");
    const release = Promise.withResolvers<void>();
    vi.spyOn(childProcess, "runChild").mockImplementation(async () => {
      await release.promise;
      return { status: "failed", message: "held" };
    });
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    // The daemon builds this checkout's program now: a large one that a worker already checked a file with, or a small one.
    const source = { kind: "pack", id: pack ?? "worktree", packId: pack ?? "worktree" } as const;
    const rules = Array.from({ length: size }, (_, index) => {
      const rule = makeRule(ruleDir, `no-bad-ts-${index}`, ["**/*.ts"], "typescript");
      return { ...rule, provenance: { ...rule.provenance, source } };
    });
    const build = programs.prepareLocalProgram(defaultRerailHome(), programs.groupProgram(root, rules), command);
    if (command === undefined) programs.waitedFor(defaultRerailHome(), programs.groupProgram(root, rules));
    await vi.waitFor(() => expect(childProcess.runChild).toHaveBeenCalled());
    const ran: (readonly string[])[] = [];
    const pool = {
      canDivide: pack !== undefined,
      holds: (program: RrLocalRequest) => holds(program.policies.length),
      warm: async () => { ran.push([]); },
      run: async (request: RrLocalRequest) => {
        ran.push(request.inputFiles);
        return { status: "completed", files: 1, wallMs: 1, peakRssBytes: 0, failures: [], findings: [] };
      },
    } as unknown as RrLocalPool;
    const local = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => rules, catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool,
    });
    const acted = act(local);
    try {
      await vi.waitFor(() => expect(ran).toHaveLength(pack === undefined ? 1 : 2));
    } finally {
      release.resolve();
      await Promise.all([acted, build]);
      local.close();
      vi.unstubAllEnvs();
    }
  });

  const pyEdit = (local: RerailLocalChecks): Promise<void> => local.check([{ path: "a.py", language: "python", generatedText: "x = 1\n", previousText: "" }], 1, "ai-output", "steer", "session");
  // A program of 128 rules or more runs with its key, so one part of 252 rules is the stored whole, which its worker
  // opens; parts picked before the wait would run the cold pack in halves, each compiled by its worker.
  it.each<[string, (local: RerailLocalChecks) => Promise<void>, number[], (policies: readonly string[]) => boolean, boolean]>([
    ["an edit's check, divided between workers", pyEdit, [126, 126], () => false, false],
    ["an edit's check, a worker holding one of its halves", pyEdit, [126, 126], policies => policies.length === 126 && policies[0]!.endsWith("python-0.rerail"), false],
    ["an opening", local => local.warm(), [252], () => false, false],
    ["an edit's check, which then opens the program the build stored", pyEdit, [252], () => false, true],
  ])("waits for the daemon's build of a large installed pack: %s", async (_name, act, sizes, holds, stores) => {
    vi.mocked(programs.prepareLocalProgram).mockRestore();
    const root = tempDir("rr-local-large-");
    const ruleDir = tempDir("rr-local-large-rules-");
    const home = tempDir("rr-local-large-home-");
    vi.stubEnv("RERAIL_HOME", home);
    writeFileSync(join(root, "a.py"), "x = 1\n");
    vi.spyOn(compileChecks, "engineBuild").mockReturnValue("engine");
    const release = Promise.withResolvers<void>();
    // The build fails, or stores what it prepared as the engine's child does.
    vi.spyOn(childProcess, "runChild").mockImplementation(async (_request, _options, afterExit) => {
      await release.promise;
      if (!stores) return { status: "failed", message: "held" };
      const directory = mkdtempSync(join(home, "child-"));
      mkdirSync(join(directory, "image", "store"), { recursive: true });
      writeFileSync(join(directory, "image", "store", "session.sqlite"), "prepared");
      const outcome = { status: "completed", value: true, wallMs: 1, peakRssBytes: 0 } as const;
      await afterExit?.(directory, outcome);
      return outcome;
    });
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const source = { kind: "pack", id: "python", packId: "python" } as const;
    const rules = Array.from({ length: 252 }, (_, index) => {
      const rule = makeRule(ruleDir, `python-${index}`, ["**/*.py"], "python");
      return { ...rule, provenance: { ...rule.provenance, source } };
    });
    // The daemon builds the pack's defaults, the program this checkout runs, as large as the Python pack. Its child has
    // not started when the edit or the opening comes, which waits for it and so runs it at the daemon's priority.
    const build = programs.prepareLocalProgram(defaultRerailHome(), programs.localProgram(rules, programs.groupName("", "python")), { pack: "python" });
    const ran: number[] = [];
    const pool = {
      canDivide: true,
      holds: (program: RrLocalRequest) => holds(program.policies),
      warm: async (request: RrLocalRequest) => { ran.push(request.policies.length); },
      run: async (request: RrLocalRequest) => {
        ran.push(request.policies.length);
        return { status: "completed", files: 1, wallMs: 1, peakRssBytes: 0, failures: [], findings: [] };
      },
    } as unknown as RrLocalPool;
    const local = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => rules, catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool,
    });
    const acted = act(local);
    try {
      // A run that does not wait for the build starts before the build's child does.
      await vi.waitFor(() => expect(childProcess.runChild).toHaveBeenCalled());
      const waiting = [...ran];
      release.resolve();
      await acted;
      const givesWay = vi.mocked(childProcess.runChild).mock.calls.map(([, options]) => options.budgets.givesWay);
      expect({ waiting, ran, givesWay }).toEqual({ waiting: [], ran: sizes, givesWay: [false] });
    } finally {
      release.resolve();
      await Promise.allSettled([acted, build]);
      local.close();
      vi.unstubAllEnvs();
    }
  });

  it.each<[string, boolean, (rules: number, key: string) => unknown[]]>([
    ["runs on the workers holding its halves, opening nothing", false, (half, key) => [[0, half, { resident: `${key}/0` }], [1, half, { resident: `${key}/1` }]]],
    ["opens the stored whole where a half's worker is gone", true, (half, key) => [[0, half * 2, key]]],
  ])("an edit after the daemon stores the program an earlier edit ran in halves %s", async (_name, gone, expected) => {
    vi.mocked(programs.prepareLocalProgram).mockRestore();
    const root = tempDir("rr-local-halves-");
    const ruleDir = tempDir("rr-local-halves-rules-");
    const home = tempDir("rr-local-halves-home-");
    vi.stubEnv("RERAIL_HOME", home);
    writeFileSync(join(root, "a.py"), "x = 1\n");
    vi.spyOn(compileChecks, "engineBuild").mockReturnValue("engine");
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const release = Promise.withResolvers<void>();
    // The daemon's build after `packs add`, its child started below the daemon's priority, stores the whole program.
    vi.spyOn(childProcess, "runChild").mockImplementation(async (_request, _options, afterExit) => {
      await release.promise;
      const directory = mkdtempSync(join(home, "child-"));
      mkdirSync(join(directory, "image", "store"), { recursive: true });
      writeFileSync(join(directory, "image", "store", "session.sqlite"), "prepared");
      const outcome = { status: "completed", value: true, wallMs: 1, peakRssBytes: 0 } as const;
      await afterExit?.(directory, outcome);
      return outcome;
    });
    const source = { kind: "pack", id: "python", packId: "python" } as const;
    const rules = Array.from({ length: 252 }, (_, index) => {
      const rule = makeRule(ruleDir, `python-${index}`, ["**/*.py"], "python");
      return { ...rule, provenance: { ...rule.provenance, source } };
    });
    const build = programs.prepareLocalProgram(home, programs.localProgram(rules, programs.groupName("", "python")), { pack: "python" });
    await vi.waitFor(() => expect(childProcess.runChild).toHaveBeenCalled());
    const runs: unknown[][] = [];
    const workers: { lost: string | undefined }[] = [];
    const pool = new RrLocalPool(() => {
      const index = workers.length;
      const worker: ResidentRrSession = {
        lost: undefined,
        async run(_root, run) {
          runs.push([index, run.policies.length, run.programKey]);
          return { status: "completed", files: 1, wallMs: 1, peakRssBytes: 0, failures: [], findings: [] };
        },
        forget: () => undefined,
        async close() { return undefined; },
      };
      workers.push(worker);
      return worker;
    }, new PoolMemory(), () => 2, () => 5_000);
    pool.hold();
    const local = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => rules, catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool,
    });
    const write: CodeRuleEdit = { path: "a.py", language: "python", generatedText: "x = 1\n", previousText: "" };
    const edit = (revision: number): Promise<void> => local.check([write], revision, "ai-output", "steer", "session");
    try {
      await edit(1);
      release.resolve();
      expect(await build).toBe(true);
      if (gone) workers[1]!.lost = "exited";
      // The hook waits for the edit by the halves' measured times, while workers hold both.
      const quick = local.quickWithin(1_000, [write]);
      runs.length = 0;
      await edit(2);
      const builds = vi.mocked(childProcess.runChild).mock.calls.length;
      expect({ quick, runs, builds }).toEqual({ quick: !gone, runs: expected(126, programs.programKey(programs.localProgram(rules))!), builds: 1 });
    } finally {
      release.resolve();
      local.close();
      await pool.release();
      vi.unstubAllEnvs();
    }
  });

  it("asks for a small program's build as its opening ends, a build that gives way to the sessions", async () => {
    vi.mocked(programs.prepareLocalProgram).mockRestore();
    const root = tempDir("rr-local-small-");
    const ruleDir = tempDir("rr-local-small-rules-");
    vi.stubEnv("RERAIL_HOME", tempDir("rr-local-small-home-"));
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    vi.spyOn(compileChecks, "engineBuild").mockReturnValue("engine");
    vi.spyOn(childProcess, "runChild").mockResolvedValue({ status: "failed", message: "held" });
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const rules = [makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript")];
    const local = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => rules, catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool: {
        canDivide: false, holds: () => false, warm: async () => undefined,
        run: async () => ({ status: "completed", files: 1, wallMs: 1, peakRssBytes: 0, failures: [], findings: [] }),
      } as unknown as RrLocalPool,
    });
    try {
      await local.warm();
      // The build the opening's end asked for, joined here as a later session joins it.
      await programs.prepareLocalProgram(defaultRerailHome(), programs.groupProgram(root, rules));
      const givesWay = vi.mocked(childProcess.runChild).mock.calls.map(([, options]) => options.budgets.givesWay);
      // Nobody waits for a small program's build, so its child gives way to the sessions.
      expect(givesWay).toEqual([true]);
    } finally {
      local.close();
      vi.unstubAllEnvs();
    }
  });

  /** A session in `root` with one TypeScript rule on, whose pool warms it by `warm`. */
  function warmingSession(root: string, ruleDir: string, warm: () => Promise<void>): RerailLocalChecks {
    const rules = [makeRule(ruleDir, basename(root), ["**/*.ts"], "typescript")];
    return new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => rules, catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool: {
        canDivide: false, holds: () => false, warm,
        run: async () => ({ status: "completed", files: 1, wallMs: 1, peakRssBytes: 0, failures: [], findings: [] }),
      } as unknown as RrLocalPool,
    });
  }

  /** A warm-up that goes on until `end` is settled; `started` settles as the pool begins it. */
  function heldWarmUp(): { warm: () => Promise<void>; started: Promise<void>; end: PromiseWithResolvers<void> } {
    const [started, end] = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
    return { warm: () => { started.resolve(); return end.promise; }, started: started.promise, end };
  }

  /** The home's builds stand in for the engine's child at once and store nothing; returns how many children started. */
  function countedBuilds(): () => number {
    vi.mocked(programs.prepareLocalProgram).mockRestore();
    vi.spyOn(compileChecks, "engineBuild").mockReturnValue("engine");
    vi.spyOn(fileLock, "withHomeLock").mockImplementation((_home, _request, run) => run());
    const child = vi.spyOn(childProcess, "runChild").mockResolvedValue({ status: "completed", value: false, wallMs: 1, peakRssBytes: 0 });
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    return () => child.mock.calls.length;
  }

  it.each<[string, (warmUp: PromiseWithResolvers<void>, local: RerailLocalChecks) => Promise<void>]>([
    ["ends", async warmUp => warmUp.resolve()],
    ["fails", async warmUp => warmUp.reject(new Error("the worker ended"))],
    ["ends after its session closed", async (warmUp, local) => {
      local.close();
      warmUp.resolve();
    }],
  ])("asks for a small program's build once its warm-up %s, and not before, its edits included", async (_name, end) => {
    const children = countedBuilds();
    vi.stubEnv("RERAIL_HOME", tempDir("rr-local-warm-end-home-"));
    const root = tempDir("rr-local-warm-end-");
    writeFileSync(join(root, "a.ts"), "x;\n");
    const warmUp = heldWarmUp();
    const local = warmingSession(root, tempDir("rr-local-warm-end-rules-"), warmUp.warm);
    const warmed = local.warm().catch(() => undefined);
    try {
      await warmUp.started;
      await local.check([{ path: "a.ts", language: "typescript", generatedText: "x;\n", previousText: "" }], 1, "ai-output", "steer", "session");
      // One turn: the build's line runs on promises alone here, so a build asked for has started its child.
      await new Promise(resolve => setImmediate(resolve));
      const during = children();
      await end(warmUp.end, local);
      await vi.waitFor(() => expect({ during, after: children() }).toEqual({ during: 0, after: 1 }));
      await warmed;
    } finally {
      warmUp.end.resolve();
      local.close();
      vi.unstubAllEnvs();
    }
  });

  it("gives a small program's worker no key while nothing is stored, at the warm-up and the edit, and a new session the stored copy's", async () => {
    vi.mocked(programs.prepareLocalProgram).mockRestore();
    const root = tempDir("rr-local-key-");
    const ruleDir = tempDir("rr-local-key-rules-");
    const home = tempDir("rr-local-key-home-");
    vi.stubEnv("RERAIL_HOME", home);
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    vi.spyOn(compileChecks, "engineBuild").mockReturnValue("engine");
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const release = Promise.withResolvers<void>();
    // The build the warm-up's end asks for stores the program once released.
    vi.spyOn(childProcess, "runChild").mockImplementation(async (_request, _options, afterExit) => {
      await release.promise;
      const directory = mkdtempSync(join(home, "child-"));
      mkdirSync(join(directory, "image", "store"), { recursive: true });
      writeFileSync(join(directory, "image", "store", "session.sqlite"), "prepared");
      const outcome = { status: "completed", value: true, wallMs: 1, peakRssBytes: 0 } as const;
      await afterExit?.(directory, outcome);
      return outcome;
    });
    const library = join(ruleDir, "shared.rr");
    writeFileSync(library, ".library \"shared\"\n");
    const own = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    const rule = { ...own, files: [...own.files, { path: library, sha256: ruleFileSha256(library)! }] };
    const keys: unknown[] = [];
    const session = (): RerailLocalChecks => new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => [rule], catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool: {
        canDivide: false, holds: () => false,
        warm: async (request: RrLocalRequest) => { keys.push(request.programKey); },
        run: async (request: RrLocalRequest) => {
          keys.push(request.programKey);
          return { status: "completed", files: 1, wallMs: 1, peakRssBytes: 0, failures: [], findings: [] };
        },
      } as unknown as RrLocalPool,
    });
    const [first, next] = [session(), session()];
    try {
      await first.warm();
      await first.check([{ path: "a.ts", language: "typescript", generatedText: "const x = 1;\n", previousText: "" }], 1, "ai-output", "steer", "session");
      release.resolve();
      // The build the warm-up's end asked for stores the program: joined here as the next session's opening joins it.
      await programs.prepareLocalProgram(home, programs.groupProgram(root, [rule]));
      first.close();
      await next.warm();
      // The key covers the libraries a rule reads, not only its documents.
      const stored = programs.programKey({ policies: [rule.documents[0]!.path], options: {}, files: rule.files, rules: [rule] });
      expect(keys).toEqual([undefined, undefined, stored]);
    } finally {
      release.resolve();
      first.close();
      next.close();
      vi.unstubAllEnvs();
    }
  });

  it("is not quick before its first completed check", () => {
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: "/nowhere",
      rules: () => [],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: "/nowhere", presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool: {} as RrLocalPool,
    });
    expect(checks.quickWithin(1_000_000)).toBe(false);
  });

  it("keeps the oldest unreported base on !asWritten without spawning a cold fallback", async () => {
    const root = tempDir("rr-local-race-");
    const ruleDir = tempDir("rr-local-race-rules-");
    writeFileSync(join(root, "a.ts"), "const v2 = 2;\n");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    let runs = 0;
    const pool = {
      run: async (): Promise<RrLocalOutcome> => {
        runs += 1;
        return {
          status: "completed",
          files: 1,
          wallMs: 10,
          peakRssBytes: 1024,
          failures: [],
          findings: [{
            policy: "no-bad-ts",
            clause: "Bad",
            code: "no-bad-ts",
            message: "avoid v2",
            path: "a.ts",
            line: 1,
            tag: null,
            parameters: {},
            span: { startByte: 0, endByte: 13, startLine: 0, startColumn: 0, endLine: 0, endColumn: 13 },
            fix: null,
          }],
        };
      },
    } as unknown as RrLocalPool;

    const results: AuditResult[] = [];
    const audits: AuditRecorder = { start: () => "audit", finish: (_id, r) => { results.push(r); }, progress: () => undefined, interrupt: () => undefined };
    const delivery: RuleSteerDelivery = { requestSteer: async () => undefined };
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule],
      catalogRevision: () => "v1",
      audits,
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    // Edit 1 is already overwritten on disk by edit 2 -> skipped cleanly without running.
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const v1 = 1;\n", previousText: "" }], 1, "ai-output", "steer", "session");
    expect(runs).toBe(0);

    // Edit 2 matches disk -> runs and reports using edit 1's base.
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const v2 = 2;\n", previousText: "const v1 = 1;\n" }], 2, "ai-output", "steer", "session");
    expect(runs).toBe(1);
    expect(results[0]!.violations).toHaveLength(1);
  });

  it("uses the same measured checkout program for edits with different scopes", async () => {
    vi.spyOn(programs, "prepareLocalProgram").mockResolvedValue(true);
    const root = tempDir("rr-local-warm-");
    const ruleDir = tempDir("rr-local-warm-rules-");
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    const jsOnlyRule = makeRule(ruleDir, "no-bad-js", ["**/*.js"], "typescript");
    const pyRule = makeRule(ruleDir, "no-bad-py", ["**/*.py"], "python");
    const calls: { policies: readonly string[]; inputFiles: readonly string[] | undefined }[] = [];
    const wallTimes = [250, 42, 35];
    const worker: ResidentRrSession = {
      lost: undefined,
      async run(_root, run) {
        calls.push({ policies: run.policies, inputFiles: run.inputFiles });
        const wallMs = wallTimes[calls.length - 1] ?? 35;
        return { status: "completed", files: run.inputFiles?.length ?? 0, wallMs, peakRssBytes: 1024, failures: [], findings: [] };
      },
      forget: () => undefined,
      async close() { return undefined; },
    };
    const pool = new RrLocalPool(() => worker, new PoolMemory(), () => 1, () => 5_000);
    let activeRules = [tsRule, jsOnlyRule, pyRule];
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => activeRules,
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });
    pool.hold();
    vi.stubEnv("RERAIL_HOME", ruleDir);
    try {
      const tsEdit: CodeRuleEdit = { path: "a.ts", language: "typescript", generatedText: "const x = 1;\n", previousText: "" };
      const pyEdit: CodeRuleEdit = { path: "a.py", language: "python", generatedText: "x = 1\n", previousText: "" };
      expect(checks.quickWithin(1_000, [tsEdit])).toBe(false);
      await checks.warm();
      expect(calls.map(c => c.inputFiles)).toEqual([[], []]);
      // The .ts and .js rules have different scopes but the worker runs the same stored selection.
      expect(checks.quickWithin(1_000, [pyEdit])).toBe(true);
      expect(checks.quickWithin(42 + QUICK_MARGIN_MS, [tsEdit])).toBe(true);
      expect(checks.quickWithin(41 + QUICK_MARGIN_MS, [tsEdit])).toBe(false);
      await checks.check([tsEdit], 1, "ai-output", "steer", "session");
      expect(checks.quickWithin(35 + QUICK_MARGIN_MS, [tsEdit])).toBe(true);
      // Editing a rule file in place changes its content fingerprint and invalidates the warm measurement.
      writeFileSync(tsRule.documents[0]!.path, `.policy "no-bad-ts" revision 2\n`);
      activeRules = [{ ...tsRule, files: [{ path: tsRule.documents[0]!.path, sha256: ruleFileSha256(tsRule.documents[0]!.path)! }] }, jsOnlyRule, pyRule];
      expect(checks.quickWithin(1_000, [tsEdit])).toBe(false);
      await checks.warm();
      expect(calls).toHaveLength(5);
    } finally {
      checks.close();
      vi.unstubAllEnvs();
      await pool.release();
    }
  });

  it("waits for an edit whose rules run in two groups once both were measured, by their sum", async () => {
    const root = tempDir("rr-local-groups-");
    const ruleDir = tempDir("rr-local-groups-rules-");
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    // The two worktree rules run together, separately from the installed pack.
    const pack = Array.from({ length: 2 }, (_, index) => makeRule(ruleDir, `own-${index}`, ["**/*.ts"], "typescript"));
    const own = makeRule(ruleDir, "small-ts", ["**/*.ts"], "typescript");
    const small: RerailRuleEntry = { ...own, provenance: { ...own.provenance, source: { kind: "pack", id: "small", packId: "small" } } };
    const worker: ResidentRrSession = {
      lost: undefined,
      async run(_root, run) {
        const wallMs = run.policies.length === 1 ? 4_000 : 3_000;
        return { status: "completed", files: 1, wallMs, peakRssBytes: 1024, failures: [], findings: [] };
      },
      forget: () => undefined,
      async close() { return undefined; },
    };
    const pool = new RrLocalPool(() => worker, new PoolMemory(), () => 1, () => 5_000);
    pool.hold();
    try {
      const checks = new RerailLocalChecks({
        sessionId: "s1",
        workspaceRoot: root,
        rules: () => [...pack, small],
        catalogRevision: () => "v1",
        audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
        steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
        nestedCheckouts: () => [],
        pool,
      });
      const edit: CodeRuleEdit = { path: "a.ts", language: "typescript", generatedText: "const x = 1;\n", previousText: "" };
      await checks.check([edit], 1, "ai-output", "steer", "session");
      const required = 7_000 + QUICK_MARGIN_MS;
      expect([checks.quickWithin(required, [edit]), checks.quickWithin(required - 1, [edit])]).toEqual([true, false]);
    } finally {
      await pool.release();
    }
  });

  it.each(["own-ts", "small-ts"])("reports a file its groups could not parse once, the incomplete read over the partial one, %s stopped", async stopped => {
    const root = tempDir("rr-local-gaps-");
    const ruleDir = tempDir("rr-local-gaps-rules-");
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    const own = makeRule(ruleDir, "own-ts", ["**/*.ts"], "typescript");
    const other = makeRule(ruleDir, "small-ts", ["**/*.ts"], "typescript");
    const small: RerailRuleEntry = { ...other, provenance: { ...other.provenance, source: { kind: "pack", id: "small", packId: "small" } } };
    // One group's read stops in the file and the other keeps part of it: the stopped read stands, in either order.
    const gap = (policies: readonly string[]): RrSourceGap => policies.includes(join(ruleDir, `${stopped}.rerail`))
      ? { path: "a.ts", code: "source-incomplete", message: "file has syntax errors at line 1" }
      : { path: "a.ts", code: "source-partial", message: "partial" };
    const runs: string[][] = [];
    const pool = {
      run: async ({ policies }: RrLocalRequest): Promise<RrLocalOutcome> => {
        runs.push([...policies]);
        return { status: "completed", files: 1, wallMs: 1, peakRssBytes: 1, failures: [], findings: [], sourceGaps: [gap(policies)] };
      },
    } as unknown as RrLocalPool;
    const results: AuditResult[] = [];
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [own, small],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: (_id, result) => { results.push(result); }, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });
    const edit: CodeRuleEdit = { path: "a.ts", language: "typescript", generatedText: "const x = 1;\n", previousText: "" };
    await checks.check([edit], 1, "ai-output", "steer", "session");
    expect(runs).toEqual([[own.documents[0]!.path], [small.documents[0]!.path]]);
    expect(results.map(result => [result.status, result.failures])).toEqual([["completed", [
      { clauseId: "source", code: "source-incomplete", message: "file has syntax errors at line 1", path: "a.ts", stage: "parse" },
    ]]]);
  });

  // A part of an edit's check stops while the other completes, at two edits: the other's finding is steered at once,
  // and the first check the part completes reports its finding in the first edit's line, not the other's again.
  it.each<[string, RrLocalOutcome]>([
    ["killed", { status: "killed", reason: "deadline", wallMs: 9_000, peakRssBytes: 1, budgets: localWorkerBudgets() }],
    ["waited", { status: "waited", waitedMs: 1_000, waitMs: 1_000, behind: 1 }],
  ])("reports the lines of edits whose other part was %s at the file's next completed check", async (_name, stoppedOutcome) => {
    const root = tempDir("rr-local-stopped-");
    const ruleDir = tempDir("rr-local-stopped-rules-");
    const own = makeRule(ruleDir, "own-ts", ["**/*.ts"], "typescript");
    const other = makeRule(ruleDir, "small-ts", ["**/*.ts"], "typescript");
    const small: RerailRuleEntry = { ...other, provenance: { ...other.provenance, source: { kind: "pack", id: "small", packId: "small" } } };
    const span = { startByte: 0, endByte: 14, startLine: 0, startColumn: 0, endLine: 0, endColumn: 14 };
    const finding = (policy: string) => ({ policy, clause: "Bad", code: policy, message: "avoid bad", path: "a.ts", line: 1, tag: null, parameters: {}, span, fix: null });
    let smallRuns = 0;
    const pool = {
      run: async ({ policies }: RrLocalRequest): Promise<RrLocalOutcome> => {
        const policy = policies.includes(small.documents[0]!.path) ? "small-ts" : "own-ts";
        if (policy === "small-ts" && ++smallRuns < 3) return stoppedOutcome;
        return { status: "completed", files: 1, wallMs: 10, peakRssBytes: 1, failures: [], findings: [finding(policy)] };
      },
    } as unknown as RrLocalPool;
    const steered: (readonly string[] | undefined)[] = [];
    const checks = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => [own, small], catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async (_s, _d, _c, metadata) => { steered.push(metadata?.ruleIds); } }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool,
    });
    const texts = ["", "const bad = 1;\n", "const bad = 1;\nconst ok = 2;\n", "const bad = 1;\nconst ok = 2;\nconst ok = 3;\n"];
    const edit = async (revision: number): Promise<void> => {
      writeFileSync(join(root, "a.ts"), texts[revision]!);
      await checks.check([{ path: "a.ts", language: "typescript", generatedText: texts[revision]!, previousText: texts[revision - 1]! }], revision, "ai-output", "steer", "session");
    };
    await edit(1);
    // No run took the stopped part's time: the checkout's last check is not one a hook may wait for.
    expect([steered, checks.quickWithin(1_000_000)]).toEqual([[["own-ts"]], false]);
    await edit(2);
    await edit(3);
    expect(steered).toEqual([["own-ts"], ["small-ts"]]);
  });

  it("ends an edit's check as nothing checked when its checkout was removed while one of its parts stopped", async () => {
    const root = tempDir("rr-local-gone-");
    const ruleDir = tempDir("rr-local-gone-rules-");
    writeFileSync(join(root, "a.ts"), "const bad = 1;\n");
    const own = makeRule(ruleDir, "own-ts", ["**/*.ts"], "typescript");
    const other = makeRule(ruleDir, "small-ts", ["**/*.ts"], "typescript");
    const small: RerailRuleEntry = { ...other, provenance: { ...other.provenance, source: { kind: "pack", id: "small", packId: "small" } } };
    const span = { startByte: 0, endByte: 14, startLine: 0, startColumn: 0, endLine: 0, endColumn: 14 };
    const pool = {
      run: async ({ policies }: RrLocalRequest): Promise<RrLocalOutcome> => {
        if (!policies.includes(small.documents[0]!.path)) {
          const findings = [{ policy: "own-ts", clause: "Bad", code: "own-ts", message: "avoid bad", path: "a.ts", line: 1, tag: null, parameters: {}, span, fix: null }];
          return { status: "completed", files: 1, wallMs: 10, peakRssBytes: 1, failures: [], findings };
        }
        await removeFolder(root);
        return { status: "killed", reason: "deadline", wallMs: 9_000, peakRssBytes: 1, budgets: localWorkerBudgets() };
      },
    } as unknown as RrLocalPool;
    const results: AuditResult[] = [];
    const steered: unknown[] = [];
    const checks = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => [own, small], catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: (_id, result) => { results.push(result); }, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async (...steer) => { steered.push(steer); } }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool,
    });
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 1;\n", previousText: "" }], 1, "ai-output", "steer", "session");
    expect([results, steered]).toEqual([[removedCheckoutResult(root)], []]);
  });

  it("drops the preimage a stopped part reports from with the file's own once its checkout was removed", async () => {
    const root = tempDir("rr-local-owed-gone-");
    const ruleDir = tempDir("rr-local-owed-gone-rules-");
    const own = makeRule(ruleDir, "own-ts", ["**/*.ts"], "typescript");
    const other = makeRule(ruleDir, "small-ts", ["**/*.ts"], "typescript");
    const small: RerailRuleEntry = { ...other, provenance: { ...other.provenance, source: { kind: "pack", id: "small", packId: "small" } } };
    const span = { startByte: 0, endByte: 14, startLine: 0, startColumn: 0, endLine: 0, endColumn: 14 };
    let smallRuns = 0;
    const pool = {
      run: async ({ policies }: RrLocalRequest): Promise<RrLocalOutcome> => {
        const policy = policies.includes(small.documents[0]!.path) ? "small-ts" : "own-ts";
        // The small part stops at the first check, and at the second while that check's checkout is removed.
        if (policy === "small-ts" && ++smallRuns < 3) {
          if (smallRuns === 2) await removeFolder(root);
          return { status: "killed", reason: "deadline", wallMs: 9_000, peakRssBytes: 1, budgets: localWorkerBudgets() };
        }
        const findings = [{ policy, clause: "Bad", code: policy, message: "avoid bad", path: "a.ts", line: 1, tag: null, parameters: {}, span, fix: null }];
        return { status: "completed", files: 1, wallMs: 10, peakRssBytes: 1, failures: [], findings };
      },
    } as unknown as RrLocalPool;
    const steered: (readonly string[] | undefined)[] = [];
    const checks = new RerailLocalChecks({
      sessionId: "s1", workspaceRoot: root, rules: () => [own, small], catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async (_s, _d, _c, metadata) => { steered.push(metadata?.ruleIds); } }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [], pool,
    });
    const edit = async (revision: number, previousText: string, generatedText: string): Promise<void> => {
      mkdirSync(root, { recursive: true });
      writeFileSync(join(root, "a.ts"), generatedText);
      await checks.check([{ path: "a.ts", language: "typescript", generatedText, previousText }], revision, "ai-output", "steer", "session");
    };
    await edit(1, "", "const bad = 1;\n");
    await edit(2, "const bad = 1;\n", "const bad = 1;\nconst ok = 2;\n");
    // The checkout made again holds the first line already: the edit there writes only the second.
    await edit(3, "const bad = 1;\n", "const bad = 1;\nconst ok = 3;\n");
    expect(steered).toEqual([["own-ts"]]);
  });

  it("isolates session preimages from repository edits and retries deferred !asWritten session edits at turn end", async () => {
    const root = tempDir("rr-local-owner-");
    const ruleDir = tempDir("rr-local-owner-rules-");
    const tsRule = makeRule(ruleDir, "no-bad", ["**/*.ts"], "typescript");
    const ran: RrLocalRequest[] = [];
    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => {
        ran.push(request);
        return {
          status: "completed",
          files: 1,
          wallMs: 10,
          peakRssBytes: 1024,
          failures: [],
          findings: [{
            policy: "no-bad",
            clause: "Bad",
            code: "no-bad",
            message: "avoid bad",
            path: "a.ts",
            line: 1,
            tag: null,
            parameters: {},
            span: { startByte: 0, endByte: 15, startLine: 0, startColumn: 0, endLine: 0, endColumn: 15 },
            fix: null,
          }],
        };
      },
    } as unknown as RrLocalPool;

    const started: { owner: string | undefined }[] = [];
    const results: AuditResult[] = [];
    const steers: string[] = [];
    const audits: AuditRecorder = {
      start: record => { started.push({ owner: record.owner }); return `audit-${started.length}`; },
      finish: (_id, result) => { results.push(result); },
      progress: () => undefined,
      interrupt: () => undefined,
    };
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_sessionId, _delivery, content) => { steers.push(content); },
    };
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule],
      catalogRevision: () => "v1",
      audits,
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    // Session writes a bad line; a formatter rewrites disk before the check reads it.
    writeFileSync(join(root, "a.ts"), "const bad = 1;\n");
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 1\n", previousText: "" }], 1, "ai-output", "steer", "session");
    expect(ran).toHaveLength(0);

    // Formatter's write arrives as owner "repository": it must NOT consume or delete the session's preimage.
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 1;\n", previousText: "const bad = 1\n" }], 2, "ai-output", "steer", "repository");
    expect(started).toEqual([{ owner: "repository" }]);
    expect(steers).toEqual([]);

    // Session's next write still uses its original preimage (previousText: "") and steers on the earlier bad line.
    writeFileSync(join(root, "a.ts"), "const bad = 1;\nconst ok = 2;\n");
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 1;\nconst ok = 2;\n", previousText: "const bad = 1;\n" }], 3, "ai-output", "steer", "session");
    expect(started).toEqual([{ owner: "repository" }, { owner: "session" }]);
    expect(results[1]!.violations).toHaveLength(1);
    expect(steers).toHaveLength(1);

    // Transient mismatch that matches disk again by turn end is retried on turnEnded() and steers.
    writeFileSync(join(root, "a.ts"), "const tmp = 0;\n");
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 2;\n", previousText: "const bad = 1;\nconst ok = 2;\n" }], 4, "ai-output", "steer", "session");
    expect(ran).toHaveLength(2);
    writeFileSync(join(root, "a.ts"), "const bad = 2;\n");
    const retried = checks.turnEnded();
    expect(retried).toBeDefined();
    await retried;
    expect(ran).toHaveLength(3);
    expect(steers).toHaveLength(2);
  });
});
