/**
 * A session's conversation rules as the daemon reads rule files off its thread (`rr-rule-reads.ts`): a rule whose file
 * is still being read is left out, and the session's rules take it once the read is done, whether or not anything in
 * the configuration changed (`ConversationRuleSource.readings`). This file reads rule files in the background, as the
 * daemon does, once its first test has set its repository up.
 */
import { execFileSync } from "node:child_process";
import { appendFileSync, cpSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { LiveConversationRules } from "../../../../src/engine/catalog/conversation-rule-sync.js";
import { ConversationRuleRegistry } from "../../../../src/engine/catalog/registry.js";
import { CheckoutCatalogs, type ConversationRuleSource } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { readRuleFilesInBackground, ruleFilesGeneration, withRuleFilesRead } from "../../../../src/engine/rr/rr-rule-reads.js";
import type { RerailToolCallRule } from "../../../../src/engine/rr/rr-tool-calls.js";
import { withExperiments } from "../../../support/environment/experiments.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { fixturesPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";

withExperiments("CONVERSATION_RULES");

const TOOL_CALLS = fixturesPath("packs", "rr-tool-calls");
const PUBLISH = "rerail-pack-data-through-publish";
/** Reading a `.rerail` rule starts the runner's child, which reads core's library with no kept store. */
const CHILD_TIMEOUT = 120_000;

const temporary: string[] = [];
afterEach(() => {
  for (const directory of temporary.splice(0)) removeFolderSync(directory);
});

function folder(prefix: string): string {
  const path = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  temporary.push(path);
  return path;
}

describe("a session's conversation rules while the daemon reads rule files", () => {
  it("leave out a tool-call rule whose file is being read, and take it once the read is done", { timeout: CHILD_TIMEOUT }, async () => {
    const pack = join(folder("rerail-readings-pack-"), "rr-tool-calls");
    cpSync(TOOL_CALLS, pack, { recursive: true });
    installPackDirectory(pack, "rr-tool-calls", undefined, "0.1.0");
    const root = folder("rerail-readings-checkout-");
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    const databasePath = join(root, "rerail.sqlite");
    // Set up as a command sets it up, reading the pack's rules; then the rule is edited, so the daemon reads it again.
    setUpTestRepository(root, { packs: ["rr-tool-calls"] }, databasePath);
    appendFileSync(join(pack, "rules", `${PUBLISH}.rerail`), "// edited after set-up\n");
    readRuleFilesInBackground();

    const catalogs = new CheckoutCatalogs(databasePath);
    const registry = new ConversationRuleRegistry({ modelPath: resolve("model") });
    try {
      const source = catalogs.conversationRules(root, "");
      const sync = new LiveConversationRules(source, registry);
      const before = ruleFilesGeneration();
      // The session's first load while the read runs, and the wait for that read (`withRuleFilesRead`'s second round
      // asks for nothing more).
      let pending: string[] | undefined;
      await withRuleFilesRead(() => {
        if (pending !== undefined) return;
        sync.prime();
        pending = sync.toolCallRules.map(rule => rule.id);
      });
      expect(pending).toEqual([]);
      expect(ruleFilesGeneration()).toBeGreaterThan(before);
      expect(sync.refresh()).toBe(true);
      expect(sync.toolCallRules.map(rule => rule.id)).toEqual([PUBLISH]);
    } finally {
      catalogs.close();
    }
  });

  it("reads them again when a rule file was read, though the configuration they come from is unchanged", () => {
    const rule: RerailToolCallRule = { id: PUBLISH, mode: "steer", documents: [{ path: join(TOOL_CALLS, "rules", `${PUBLISH}.rerail`) }], files: [], config: null, calls: { tools: null, inputs: null } };
    let readings = 0;
    let read: readonly RerailToolCallRule[] = [];
    const source: ConversationRuleSource = {
      signature: () => "ok\0the configuration",
      readings: () => readings,
      rules: () => [],
      toolCallRules: () => read,
      close: () => undefined,
    };
    const sync = new LiveConversationRules(source, new ConversationRuleRegistry({ modelPath: resolve("model") }));
    sync.prime();
    // The read lands: the source now gives the rule, under the same configuration.
    read = [rule];
    expect(sync.refresh()).toBe(false);
    expect(sync.toolCallRules).toEqual([]);
    readings += 1;
    expect(sync.refresh()).toBe(true);
    expect(sync.toolCallRules).toEqual([rule]);
    // What the coverage compares with the catalog's is the configuration alone.
    expect(sync.sourceSignature).toBe("ok\0the configuration");
  });
});
