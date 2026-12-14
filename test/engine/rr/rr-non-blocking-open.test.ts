import { mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditRecorder } from "../../../src/engine/audit/audit.js";
import type { RuleSteerDelivery } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { NativeCodeRuleEnforcer } from "../../../src/engine/code-rule/code-rule-enforcer.js";
import * as native from "../../../src/engine/native/native.js";
import type { NativeBinding, NativeCodeRuleDslWorkspace } from "../../../src/engine/native/native.js";
import { CheckoutRerailRuns } from "../../../src/engine/rr/rr-checkout-runs.js";
import { CheckoutRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { testCodeRuleCatalog } from "../../support/repository-rules.js";

const tempDirs: string[] = [];

afterEach(async () => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  while (tempDirs.length > 0) await removeFolder(tempDirs.pop()!);
});

function makeRule(id: string, fileLocal: boolean, root: string): RerailRuleEntry {
  return {
    id,
    fileLocal,
    documents: [{ path: `/rules/${id}.rerail`, scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
    files: [],
    config: null,
    placement: [{ folder: "", mode: "steer" }],
    provenance: {
      ruleId: id,
      revision: 1,
      payloadHash: `hash-${id}`,
      source: { kind: "pack", id: "sample", packId: "sample" },
      repositoryKey: "repo",
      checkoutPath: root,
      placement: [],
    },
  };
}

function makeCatalog(rules: readonly RerailRuleEntry[]) {
  const catalog = testCodeRuleCatalog([]);
  const base = catalog.snapshot();
  vi.spyOn(catalog, "snapshot").mockReturnValue({ ...base, rerailRules: rules });
  return catalog;
}

function stubNativeWorkspace(): NativeCodeRuleDslWorkspace {
  return {
    registerRuleJson: () => undefined,
    enableStorageAsync: async () => ({ attached: true, discoveryMilliseconds: 1, publicationMilliseconds: 1 }),
    applyEdit: () => ({ violations: [], failures: [] }),
    close: () => undefined,
  } as unknown as NativeCodeRuleDslWorkspace;
}

describe("non-blocking session open for .rerail warmup", () => {
  it("CheckoutRerailRuns.open(0) starts cross and local warmups in the background and resolves without waiting", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-open-noblock-")));
    tempDirs.push(root);
    const localRule = makeRule("local-a", true, root);
    const crossRule = makeRule("cross-a", false, root);
    const crossWarm = vi.spyOn(CheckoutRrSession.prototype, "warm").mockReturnValue(new Promise<void>(() => undefined));
    const localWarm = vi.spyOn(RerailLocalChecks.prototype, "warm").mockReturnValue(new Promise<void>(() => undefined));
    const pool = new RrLocalPool();
    const audits: AuditRecorder = { start: () => "a1", finish: () => undefined, progress: () => undefined, interrupt: () => undefined };
    const delivery: RuleSteerDelivery = { requestSteer: async () => undefined };
    const runs = new CheckoutRerailRuns({
      sessionId: "s1",
      workspaceRoot: root,
      catalog: makeCatalog([localRule, crossRule]),
      audits,
      nestedCheckouts: () => [],
      editCheckWaitMs: 1_000,
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: p => p, steerShell: undefined },
    }, pool);

    try {
      let resolved = false;
      const opening = runs.open(0).then(() => { resolved = true; });
      for (let i = 0; i < 6; i += 1) await Promise.resolve();
      expect(resolved).toBe(true);
      await opening;
      expect(crossWarm).toHaveBeenCalledTimes(1);
      expect(localWarm).toHaveBeenCalledTimes(1);
    } finally {
      await runs.close();
    }
  });

  it("NativeCodeRuleEnforcer.openWorkspace resolves once storage attaches without waiting for .rerail warmup", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-enforcer-open-")));
    tempDirs.push(root);
    const localRule = makeRule("local-b", true, root);
    const crossRule = makeRule("cross-b", false, root);
    const crossWarm = vi.spyOn(CheckoutRrSession.prototype, "warm").mockReturnValue(new Promise<void>(() => undefined));
    const localWarm = vi.spyOn(RerailLocalChecks.prototype, "warm").mockReturnValue(new Promise<void>(() => undefined));
    const binding = vi.spyOn(native, "loadNativeBinding").mockReturnValue({
      createCodeRuleDslWorkspace: () => stubNativeWorkspace(),
    } as unknown as NativeBinding);

    const enforcer = new NativeCodeRuleEnforcer(makeCatalog([localRule, crossRule]), {
      workspaceRoot: root,
      steerDelivery: { requestSteer: async () => undefined },
      editCheckWaitMs: 1_000,
    });

    try {
      let opened = false;
      const opening = enforcer.openWorkspace("session-nonblock").then(() => { opened = true; });
      // Drain microtasks only; do NOT advance timers (OPEN_WAIT_MS = 5000 ms must not block openWorkspace).
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
      expect(opened).toBe(true);
      expect(crossWarm).toHaveBeenCalledTimes(1);
      expect(localWarm).toHaveBeenCalledTimes(1);
      await opening;
    } finally {
      binding.mockRestore();
      await enforcer.close();
    }
  });
});
