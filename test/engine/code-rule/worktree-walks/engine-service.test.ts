import { execFileSync } from "node:child_process";
import type * as FileSystem from "node:fs/promises";
import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CheckoutCodeRuleRouter } from "../../../../src/engine/code-rule/checkout-code-rule-router.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { CodeRuleBridge } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type * as WalkReads from "../../../../src/engine/code-rule/walk-read-buffers.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import { nativeGitAccess } from "../../../../src/engine/native/git-access.js";
import { runGit } from "../../../../src/engine/git.js";
import { startEngineService } from "../../../../src/runtime/index.js";
import { testEmbedder } from "../../../support/hook-events.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { effectOf } from "../../../support/engine/tool-effects.js";

/**
 * How many times a walk read each file whole (`WalkReadBuffers.lend`), by the path it was read at, and the listings held
 * back until a test lets them go, by folder.
 */
const counted = vi.hoisted(() => ({ reads: new Map<string, number>(), held: new Map<string, () => Promise<void>>() }));
vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => {
  const actual = await importOriginal<typeof WalkReads>();
  class CountedReadBuffers extends actual.WalkReadBuffers {
    override async lend<T>(absolute: string, size: number, use: (read: WalkReads.LentBytes) => Promise<T>): Promise<T> {
      counted.reads.set(absolute, (counted.reads.get(absolute) ?? 0) + 1);
      return await super.lend(absolute, size, use);
    }
  }
  return { ...actual, WalkReadBuffers: CountedReadBuffers };
});
vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof FileSystem>();
  return {
    ...actual,
    opendir: async (...args: Parameters<typeof actual.opendir>) => {
      const hold = counted.held.get(String(args[0]));
      counted.held.delete(String(args[0]));
      await hold?.();
      return await actual.opendir(...args);
    },
  };
});
// Every runGit another module calls passes through, so a case can count the Git the daemon's thread waits on; Git
// that git.ts starts itself does not.
vi.mock("../../../../src/engine/git.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../../src/engine/git.js")>();
  return { ...actual, runGit: vi.fn(actual.runGit) };
});
const { reads } = counted;

const directories: string[] = [];
const releases: Array<() => void> = [];
afterEach(async () => {
  releases.splice(0).forEach(release => release());
  counted.held.clear();
  vi.restoreAllMocks();
  counted.reads.clear();
  await Promise.all(directories.splice(0).map(async path => await removeFolder(path)));
});

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

const printRule = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:print", revision: 1, mode: "steer", scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "print", violation: { code: "P", anchor: "witness.span", message: "No print" }, forbid: { ast: { language: "python", rule: { pattern: "print($ARG)" } } } }],
});

/** A set-up repository at `<root>/main` holding `src/x.py`, with worktrees named `names` beside it; physical paths. */
function repository(root: string, databasePath: string, names: readonly string[]): { main: string; worktrees: string[] } {
  const main = join(root, "main");
  git(main, "init", "--quiet");
  git(main, "add", ".");
  git(main, "commit", "--quiet", "-m", "seed");
  setUpTestRepository(main, { library: [{ kind: "code", rule: printRule }] }, databasePath);
  const worktrees = names.map(name => join(root, name));
  for (const worktree of worktrees) git(main, "worktree", "add", "--quiet", "--detach", worktree);
  return { main, worktrees };
}

async function folder(): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-shared-walk-")));
  directories.push(root);
  await mkdir(join(root, "main", "src"), { recursive: true });
  await writeFile(join(root, "main", "src", "x.py"), "x = 1\n");
  return root;
}

function socketPathIn(root: string, name: string): string {
  return process.platform === "win32" ? `\\\\.\\pipe\\rerail-${name}-${process.pid}` : join(root, "engine.sock");
}

describe("the engine service and the other worktrees of a repository", () => {
  it("reads a worktree's files once for all the live sessions that registered it, each in a worktree of its own", { timeout: 60_000 }, async () => {
    const root = await folder();
    const databasePath = join(root, "rerail.sqlite");
    const { worktrees } = repository(root, databasePath, ["w1", "w2", "w3", "w4"]);
    const opens = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
    const service = await startEngineService({ socketPath: socketPathIn(root, "shared-walk"), storageRoot: join(root, "sessions"), databasePath, embedder: testEmbedder });
    const sessions = worktrees.slice(0, 3).map((cwd, index) => ({ host: "claude-code" as const, sessionId: `session-${index + 1}`, cwd }));
    try {
      for (const session of sessions) await service.ingest({ kind: "session-start", eventId: `${session.sessionId}:start`, session });
      await vi.waitFor(() => expect(opens.mock.results).toHaveLength(sessions.length), { timeout: 30_000, interval: 20 });
      await Promise.all(opens.mock.results.map(result => result.value));
      // `w4` is no session's folder: a call of each session that ran there registers it for that session's walks.
      for (const [index, bridge] of (opens.mock.contexts as CodeRuleBridge[]).entries()) {
        await bridge.begin(`shell-${index}`, effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" }, undefined, worktrees[3]);
        await bridge.finish(`shell-${index}`);
      }
      // A turn waits for the session folder's walk, which then asks for a walk of the other worktrees that runs behind it.
      for (const bridge of opens.mock.contexts as CodeRuleBridge[]) {
        await bridge.checkpoint("turn");
        await bridge.settleWorktreeWalk();
      }

      // Every session registered `w4`: the walk they share read its file once, and the daemon held one observation of it.
      expect(counted.reads.get(join(worktrees[3]!, "src", "x.py"))).toBe(1);
    } finally {
      await service.close();
    }
  });

  it("reads no worktree no session registered", { timeout: 60_000 }, async () => {
    const root = await folder();
    const databasePath = join(root, "rerail.sqlite");
    const { worktrees } = repository(root, databasePath, ["w1", "w2"]);
    const opens = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
    const service = await startEngineService({ socketPath: socketPathIn(root, "unregistered"), storageRoot: join(root, "sessions"), databasePath, embedder: testEmbedder });
    const session = { host: "claude-code" as const, sessionId: "session-1", cwd: worktrees[0]! };
    try {
      await service.ingest({ kind: "session-start", eventId: "session-1:start", session });
      await vi.waitFor(() => expect(opens.mock.results).toHaveLength(1), { timeout: 30_000, interval: 20 });
      await opens.mock.results[0]!.value;
      const bridge = opens.mock.contexts[0] as CodeRuleBridge;
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();

      // Git lists `main` and `w2` beside the session's `w1`; no call ran in them, so no walk reads them.
      expect([join(root, "main", "src", "x.py"), join(worktrees[1]!, "src", "x.py")].map(path => reads.get(path))).toEqual([undefined, undefined]);
    } finally {
      await service.close();
    }
  });

  it("opens one Git ignore matcher for a worktree whose changes the live sessions audit, each session in a worktree of its own", { timeout: 60_000 }, async () => {
    const root = await folder();
    const databasePath = join(root, "rerail.sqlite");
    const { worktrees } = repository(root, databasePath, ["w1", "w2", "w3", "w4"]);
    const opens = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
    const audits = vi.spyOn(CheckoutCodeRuleRouter.prototype, "auditGeneratedEdits");
    const matchers = vi.spyOn(nativeGitAccess(), "openGitIgnoreMatcher");
    const service = await startEngineService({ socketPath: socketPathIn(root, "shared-ignore"), storageRoot: join(root, "sessions"), databasePath, embedder: testEmbedder });
    const sessions = worktrees.slice(0, 3).map((cwd, index) => ({ host: "claude-code" as const, sessionId: `session-${index + 1}`, cwd }));
    const turns = async () => {
      for (const bridge of opens.mock.contexts as CodeRuleBridge[]) {
        await bridge.checkpoint("turn");
        await bridge.settleWorktreeWalk();
      }
    };
    try {
      for (const session of sessions) await service.ingest({ kind: "session-start", eventId: `${session.sessionId}:start`, session });
      await vi.waitFor(() => expect(opens.mock.results).toHaveLength(sessions.length), { timeout: 30_000, interval: 20 });
      await Promise.all(opens.mock.results.map(result => result.value));
      await turns();
      // A change in `w4`, which no session works in, by a command of each session that ran there: each session's runtime
      // audits its own in its own router, which asks Git's ignore rules there.
      for (const [index, bridge] of (opens.mock.contexts as CodeRuleBridge[]).entries()) {
        await bridge.begin(`shell-${index}`, effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" }, undefined, worktrees[3]);
        await writeFile(join(worktrees[3]!, "src", `x${index}.py`), "print(1)\n");
        await bridge.finish(`shell-${index}`);
      }
      await turns();
      const audited = () => audits.mock.calls.filter(([, batch]) => batch.edits.some(edit => /w4\/src\/x\d\.py$/u.test(edit.path)));
      await vi.waitFor(() => expect(new Set(audited().map(([sessionId]) => sessionId)).size).toBe(sessions.length), { timeout: 30_000, interval: 20 });
      await Promise.all(audits.mock.results.map(result => result.value));

      // A matcher holds the worktree's index: the runtimes share the daemon's one.
      expect(matchers.mock.calls.filter(([path]) => path === worktrees[3])).toHaveLength(1);
    } finally {
      await service.close();
    }
  });

  it("records a shell write in another worktree of one repository while a walk of another repository's worktrees is held", { timeout: 60_000 }, async () => {
    const [held, quick] = [await folder(), await folder()];
    const databasePath = join(held, "rerail.sqlite");
    const slow = repository(held, databasePath, ["w1"]);
    const fast = repository(quick, databasePath, ["w1"]);
    await mkdir(join(slow.worktrees[0]!, "deep"));
    const opens = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
    const audits = vi.spyOn(CheckoutCodeRuleRouter.prototype, "auditGeneratedEdits");
    const service = await startEngineService({ socketPath: socketPathIn(held, "two-repositories"), storageRoot: join(held, "sessions"), databasePath, embedder: testEmbedder });
    try {
      // One session in each repository's main checkout, opened one after the other so each bridge is known.
      for (const [index, cwd] of [slow.main, fast.main].entries()) {
        const session = { host: "claude-code" as const, sessionId: `session-${index + 1}`, cwd };
        await service.ingest({ kind: "session-start", eventId: `${session.sessionId}:start`, session });
        await vi.waitFor(() => expect(opens.mock.results).toHaveLength(index + 1), { timeout: 30_000, interval: 20 });
        await opens.mock.results[index]!.value;
      }
      const [slowBridge, fastBridge] = opens.mock.contexts as CodeRuleBridge[];
      // A call of the first session in its repository's worktree registers it, so the session's walks read it.
      await slowBridge!.begin("shell-0", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, slow.worktrees[0]);
      await slowBridge!.finish("shell-0");
      for (const bridge of [slowBridge!, fastBridge!]) {
        await bridge.checkpoint("turn");
        await bridge.settleWorktreeWalk();
      }
      const entered = Promise.withResolvers<void>();
      const released = Promise.withResolvers<void>();
      releases.push(released.resolve);
      // A write in the first repository's worktree: its next walk reads that worktree, and is held there. The hold is in
      // place before the write, as the walk its change notice asks for can begin while the write is still being made.
      counted.held.set(join(slow.worktrees[0]!, "deep"), async () => {
        entered.resolve();
        await released.promise;
      });
      await writeFile(join(slow.worktrees[0]!, "deep", "d.py"), "d = 1\n");
      await slowBridge!.checkpoint("turn");
      await entered.promise;
      // The command runs in the second repository's worktree, which registers it for the session's walks.
      await fastBridge!.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, fast.worktrees[0]);
      await writeFile(join(fast.worktrees[0]!, "src", "x.py"), "x = 2\n");
      await fastBridge!.finish("shell-1");
      await fastBridge!.checkpoint("turn");
      // The walk gap is 5 s, so a walk of the second repository's worktree is due within it.
      const settled = await Promise.race([
        fastBridge!.settleWorktreeWalk().then(() => true),
        new Promise<boolean>(wake => { setTimeout(() => wake(false), 20_000); }),
      ]);
      const audited = audits.mock.calls.flatMap(([, batch]) => batch.edits.map(edit => edit.path));
      expect({ settled, audited }).toEqual({ settled: true, audited: ["../w1/src/x.py"] });
    } finally {
      releases.splice(0).forEach(release => release());
      await service.close();
    }
  });

  it("walks a worktree added while a session runs once a call of the session runs there, placing it off the daemon's thread", { timeout: 60_000 }, async () => {
    const root = await folder();
    const databasePath = join(root, "rerail.sqlite");
    const { main, worktrees } = repository(root, databasePath, ["w1", "w2"]);
    const opens = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
    const service = await startEngineService({ socketPath: socketPathIn(root, "registered-off-thread"), storageRoot: join(root, "sessions"), databasePath, embedder: testEmbedder });
    const session = { host: "claude-code" as const, sessionId: "session-1", cwd: worktrees[0]! };
    try {
      await service.ingest({ kind: "session-start", eventId: "session-1:start", session });
      await vi.waitFor(() => expect(opens.mock.results).toHaveLength(1), { timeout: 30_000, interval: 20 });
      await opens.mock.results[0]!.value;
      const bridge = opens.mock.contexts[0] as CodeRuleBridge;
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
      const added = join(root, "w3");
      git(main, "worktree", "add", "--quiet", "--detach", added);
      // How many `git worktree list` the daemon's thread waited on.
      const lists = () => vi.mocked(runGit).mock.calls.filter(([, args]) => args.join(" ") === "worktree list --porcelain").length;
      const blocking = lists();

      // Git's adding it asks for no walk of it: no call of the session ran there yet.
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
      expect(reads.get(join(added, "src", "x.py"))).toBeUndefined();

      // The first call that runs there registers it, placed by Git no thread waits on: the next walk reads it.
      await bridge.begin("shell-1", effectOf("Bash", { command: "python3 generate.py" }), { command: "python3 generate.py" }, undefined, added);
      await bridge.finish("shell-1");
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
      expect({ blocking: lists() - blocking, read: reads.get(join(added, "src", "x.py")) }).toEqual({ blocking: 0, read: 1 });
    } finally {
      await service.close();
    }
  });
});
