import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { rerailRuleDocuments, rerailRuleFiles } from "../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { loadRuleCatalog } from "../../../src/engine/catalog/rule-catalog.js";
import { localWorkerBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
import { RrSession } from "../../../src/engine/rr/rr-session.js";
import { inRuleScope } from "../../../src/engine/rr/rr-rule-scope.js";
import { addPackSpecs } from "../../../src/setup/index.js";
import { PACK_RULE_TIMEOUT } from "../../support/engine/pack-rerail-rule.js";
import { profileRequests } from "../../support/engine/rr-profile.js";
import { linkingPackStore } from "../../support/installed-packs.js";
import { repositoryPath } from "../../support/oracles.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

function matchingRules(home: string, path: string) {
  const { documents, packs } = loadRuleCatalog(home);
  return packs.get("python")!.rules.filter(rule => rule.on).map(rule => rule.id).sort().flatMap(id => {
    const document = documents.get(id);
    if (document?.kind !== "rerail") return [];
    const parts = rerailRuleDocuments(document.rule);
    return parts.every(part => part.fileLocal) && parts.some(part => inRuleScope(part, path)) ? [document.rule] : [];
  });
}

it("reads the installed Python program and reports three findings on a new worker's first edit", async () => {
  const home = realpathSync(mkdtempSync(join(tmpdir(), "rr-local-python-")));
  let session: RrSession | undefined;
  const pool = new RrLocalPool(reported => session = new RrSession(localWorkerBudgets(), reported));
  try {
    vi.stubEnv("RERAIL_HOME", home);
    // Installing a pack must not spend a file check's deadline. Restore the normal limit for the edit.
    const deadline = process.env.RERAIL_RR_DEADLINE_MS;
    vi.stubEnv("RERAIL_RR_DEADLINE_MS", "1");
    const added = await addPackSpecs([repositoryPath("packs", "python")], linkingPackStore(home, {}));
    vi.stubEnv("RERAIL_RR_DEADLINE_MS", deadline);
    expect(added).not.toHaveProperty("problem");
    const root = join(home, "checkout");
    const path = "app/bad.py";
    mkdirSync(join(root, "app"), { recursive: true });
    writeFileSync(join(root, path), "def run(code):\n    try:\n        return eval(code)\n    except:\n        pass\n");
    const rules = matchingRules(home, path);
    const policies = rules.flatMap(rerailRuleDocuments).map(part => part.path);
    const request = { root, policies, inputFiles: [path], options: {}, files: rules.flatMap(rerailRuleFiles) };
    const reports = profileRequests(join(home, "profile"));
    const result = await pool.run(request);
    if (result.status !== "completed") throw new Error(`${policies.length} policies: ${JSON.stringify(result)}`);
    expect(result.failures).toEqual([]);
    expect(result.findings.map(f => f.policy).sort()).toEqual(["bandit-b110-try-except-pass", "bandit-b307-eval", "ruff-e722-bare-except"]);
    const decisions = reports();
    expect(decisions.some(line => line.startsWith("  - read from the store: an earlier process prepared the same program and additions (decision 0073)"))).toBe(true);
    expect(decisions.filter(line => line.startsWith("  - prepared, and stored for later processes (decision 0073)"))).toEqual([]);
  } finally {
    await pool.closeAll();
    // A deadline removes the worker from the pool before the process exits.
    await session?.close();
    vi.unstubAllEnvs();
    await removeFolder(home);
  }
}, PACK_RULE_TIMEOUT);
