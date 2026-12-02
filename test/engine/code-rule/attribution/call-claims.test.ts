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
    expect(asA(100)).toEqual({ agents: [{ sessionId: "s" }], covering: [{ sessionId: "s" }] });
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
