import { mkdir, mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve, sep } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { CodeRuleBridge } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleAuditor } from "../../../../src/engine/code-rule/code-rule.js";
import { RELEASED_CALLS_MS, RepositoryClaims } from "../../../../src/engine/code-rule/attribution/claims.js";

const bridges: CodeRuleBridge[] = [];
const folders: string[] = [];

afterEach(async () => {
  await Promise.all(bridges.splice(0).map(async bridge => await bridge.close()));
  await Promise.all(folders.splice(0).map(async folder => await removeFolder(folder)));
});

/** Two repositories' checkouts, `a` and `b`, beside a folder no repository owns, each with a `pkg` folder. */
async function places(): Promise<{ a: string; b: string; plain: string }> {
  const base = await realpath(await mkdtemp(join(tmpdir(), "rerail-call-claims-")));
  folders.push(base);
  const [a, b, plain] = [join(base, "a"), join(base, "b"), join(base, "plain")];
  for (const folder of [a, b, plain]) await mkdir(join(folder, "pkg"), { recursive: true });
  return { a, b, plain };
}

/**
 * A session opened in `folder`, whose auditor owns each path by the innermost of `checkouts` holding it, as the router
 * does, its calls stamped at what `clock` says.
 */
async function opened(
  sessionId: string,
  folder: string,
  checkouts: readonly string[],
  clock: { now: number },
  options: ConstructorParameters<typeof CodeRuleBridge>[2] = {},
): Promise<CodeRuleBridge> {
  const checkoutOf = (path: string): string | undefined => {
    const absolute = resolve(folder, path);
    return checkouts.filter(checkout => absolute === checkout || absolute.startsWith(`${checkout}${sep}`)).sort((x, y) => y.length - x.length)[0];
  };
  const auditor: CodeRuleAuditor = {
    openWorkspace: async () => undefined,
    acceptsPath: () => true,
    refreshCodeRules: () => undefined,
    auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
    close: async () => undefined,
    sourceRoot: checkoutOf,
    workingCheckout: checkoutOf,
  };
  const bridge = new CodeRuleBridge(folder, auditor, { eventTime: () => clock.now, ...options });
  bridges.push(bridge);
  await bridge.openWorkspace(sessionId);
  return bridge;
}

async function shell(bridge: CodeRuleBridge, toolCallId: string, command: string, cwd?: string): Promise<void> {
  await bridge.begin(toolCallId, effectOf("Bash", { command }), { command }, undefined, cwd);
}

describe("the claims a session's calls are recorded in", () => {
  // Review of #1295 (F5): the command's targets were read from the top of the checkout.
  it("reads the files a command with no folder writes from the session's folder, not its checkout's top", async () => {
    const { b } = await places();
    const claims = new RepositoryClaims();
    const clock = { now: 100 };
    const bridge = await opened("s", join(b, "pkg"), [b], clock, { readerRoot: b, claims });
    await shell(bridge, "shell-1", "echo x > a.ts");
    expect(claims.claimsOn({ path: join(b, "pkg", "a.ts"), checkout: b, stamp: 100 }).agents).toEqual([{ sessionId: "s" }]);
    expect(claims.claimsOn({ path: join(b, "a.ts"), checkout: b, stamp: 100 }).agents).toEqual([]);
  });

  // Review of #1295 (F2): another session's reader of the checkout reached into asks its own repository's claims.
  it("records a call that reaches another repository's checkout in that repository's claims, until the session goes", async () => {
    const { a, b, plain } = await places();
    const [claimsOfA, claimsOfB] = [new RepositoryClaims(), new RepositoryClaims()];
    const claimsOfCheckout = (checkout: string): RepositoryClaims | undefined => (checkout === a ? claimsOfA : checkout === b ? claimsOfB : undefined);
    const clock = { now: 100 };
    const bridge = await opened("s", b, [a, b], clock, { claims: claimsOfB, claimsOfCheckout });
    const file = join(a, "pkg", "f.ts");
    const asA = (stamp: number) => claimsOfA.claimsOn({ path: file, checkout: a, stamp });
    await shell(bridge, "shell-1", `cd ${a.replaceAll("\\", "/")}/pkg && sed -i 's/a/b/' f.ts`);
    expect(asA(100)).toEqual({
      agents: [{ sessionId: "s" }], evidence: [{ agent: { sessionId: "s" }, basis: "command-target", callId: "shell-1" }], covering: [{ sessionId: "s" }],
    });
    // Its repository's claims hold it too, for the session's own walk of the checkouts it works in.
    expect(claimsOfB.claimsOn({ path: file, checkout: a, stamp: 100 }).agents).toEqual([{ sessionId: "s" }]);
    clock.now = 200;
    await bridge.finish("shell-1");
    expect(asA(150).agents).toEqual([{ sessionId: "s" }]);
    expect(asA(250).covering).toEqual([]);
    // A call into a folder no repository is known for is recorded in no other repository's claims.
    clock.now = 260;
    await shell(bridge, "shell-2", "touch x.ts", plain);
    expect(asA(260).covering).toEqual([]);
    // Released there with the session, its calls go when the session's own claims let theirs go.
    clock.now = 300;
    await bridge.close();
    bridges.splice(bridges.indexOf(bridge), 1);
    expect(asA(150).agents).toEqual([{ sessionId: "s" }]);
    claimsOfA.begin({ sessionId: "other" }, "later", 300 + RELEASED_CALLS_MS, { kind: "read", named: [], targets: [], folders: [] });
    expect(asA(150).covering).toEqual([]);
  });
});

// #1459: a call made while the session's evaluator opened was kept out of the repository's claims until it had, so
// another session's reader that found its write first recorded it as no agent's.
describe("a call made while the session's evaluator still opens", () => {
  /** A session's bridge in `folder`, its evaluator held in its open until `release`, or failing with `fail`. */
  function opening(folder: string, clock: { now: number }, options: ConstructorParameters<typeof CodeRuleBridge>[2]) {
    const gate = Promise.withResolvers<void>();
    // A failure set before the open asks for the evaluator is the open's, raised there.
    gate.promise.catch(() => undefined);
    const auditor: CodeRuleAuditor = {
      openWorkspace: async () => await gate.promise,
      acceptsPath: () => true,
      refreshCodeRules: () => undefined,
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
      close: async () => undefined,
    };
    const bridge = new CodeRuleBridge(folder, auditor, { eventTime: () => clock.now, ...options });
    bridges.push(bridge);
    return { bridge, release: () => gate.resolve(), fail: (error: Error) => gate.reject(error) };
  }

  const command = (bridge: CodeRuleBridge, toolCallId: string, cwd: string) =>
    bridge.unwatchedCall(toolCallId, { effect: effectOf("Bash", { command: "python3 gen.py" }), cwd });

  it("is claimed for the session it was built for at once, though no reader holds that session yet", async () => {
    const { b } = await places();
    const claims = new RepositoryClaims();
    const clock = { now: 100 };
    const { bridge, release } = opening(b, clock, { claims, sessionId: "s" });
    const open = bridge.openWorkspace("s");
    await command(bridge, "shell-1", b);
    const at = (stamp: number) => claims.claimsOn({ path: join(b, "pkg", "made.py"), checkout: b, stamp });
    expect(at(100).agents).toEqual([{ sessionId: "s" }]);
    // Still opening: another session's reader audits the change for it and owes it the steer (`steerTied`).
    expect(claims.live("s")).toBe(false);
    release();
    await open;
    expect(claims.live("s")).toBe(true);
    clock.now = 200;
    await bridge.unwatchedResult("shell-1");
    expect(at(150).agents).toEqual([{ sessionId: "s" }]);
    expect(at(250).covering).toEqual([]);
  });

  it("waits for the open to be claimed where the bridge was not told its session", async () => {
    const { b } = await places();
    const claims = new RepositoryClaims();
    const clock = { now: 100 };
    const { bridge, release } = opening(b, clock, { claims });
    const open = bridge.openWorkspace("s");
    await command(bridge, "shell-1", b);
    const at = (stamp: number) => claims.claimsOn({ path: join(b, "pkg", "made.py"), checkout: b, stamp });
    expect(at(100).covering).toEqual([]);
    release();
    await open;
    expect(at(100).agents).toEqual([{ sessionId: "s" }]);
  });

  it("lets its calls go where the evaluator cannot open, so they claim no later change", async () => {
    const { b } = await places();
    const claims = new RepositoryClaims();
    const clock = { now: 100 };
    const { bridge, fail } = opening(b, clock, { claims, sessionId: "s" });
    const open = bridge.openWorkspace("s");
    await command(bridge, "shell-1", b);
    clock.now = 200;
    fail(new Error("Workspace unavailable"));
    await expect(open).rejects.toThrow("Workspace unavailable");
    const at = (stamp: number) => claims.claimsOn({ path: join(b, "pkg", "made.py"), checkout: b, stamp });
    // Interrupted as the open failed: its window ends there.
    expect(at(150).agents).toEqual([{ sessionId: "s" }]);
    expect(at(300).covering).toEqual([]);
    // Released, its calls go once the readers have read past them.
    claims.begin({ sessionId: "other" }, "later", 200 + RELEASED_CALLS_MS, { kind: "read", named: [], targets: [], folders: [] });
    expect(at(150).covering).toEqual([]);
  });
});
