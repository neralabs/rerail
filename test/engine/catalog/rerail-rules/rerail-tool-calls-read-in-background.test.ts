/**
 * A pack's `.rerail` rule that reads tool calls, in a runtime that reads rule files off its thread, as the daemon does
 * (`readRuleFilesInBackground`): a session's call waits for the reading of a rule file that changed before it
 * (`withRuleFilesRead`), so the rule runs at that call, not only at a later one.
 */
import { appendFileSync, cpSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { readRuleFilesInBackground } from "../../../../src/engine/rr/rr-rule-reads.js";
import { RerailRuntime } from "../../../../src/runtime/index.js";
import { withExperiments } from "../../../support/environment/experiments.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { fixturesPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";

withExperiments("CONVERSATION_RULES");

const TOOL_CALLS = fixturesPath("packs", "rr-tool-calls");
const PUBLISH = "rerail-pack-data-through-publish";
const PUSH = "npm run fixtures:push -- --pack react --tool eslint-plugin-react";
/** Each read of a `.rerail` rule starts the runner's child, which reads core's library with no kept store. */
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

/** A runtime for the checkout at `root`, whose edits no auditor checks. */
function runtimeAt(root: string, databasePath: string): RerailRuntime {
  return new RerailRuntime({
    autostart: false, workspaceRoot: root, storageRoot: join(root, "sessions"), modelPath: resolve("model"), databasePath,
    createAuditor: () => ({
      openWorkspace: async () => undefined,
      acceptsPath: () => false,
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
      close: async () => undefined,
    }),
  });
}

describe("a .rerail rule that reads tool calls, read off the daemon's thread", { timeout: CHILD_TIMEOUT }, () => {
  it("runs at a session's first call when its file changed just before, the session waiting for the rule's reading", async () => {
    const pack = join(folder("rerail-rr-background-"), basename(TOOL_CALLS));
    cpSync(TOOL_CALLS, pack, { recursive: true });
    installPackDirectory(pack, "rr-tool-calls", undefined, "0.1.0");
    const root = folder("rerail-rr-background-session-");
    const databasePath = join(root, "rerail.sqlite");
    setUpTestRepository(root, { packs: ["rr-tool-calls"] }, databasePath);
    const rule = join(pack, "rules", `${PUBLISH}.rerail`);
    // Changed since set-up read it, so the session's start finds it not read yet.
    appendFileSync(rule, "// changed before the session\n");
    readRuleFilesInBackground();
    const runtime = runtimeAt(root, databasePath);
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "calls", cwd: root } });
      const first = await runtime.ingest({ kind: "call", eventId: "first", sessionId: "calls", toolCallId: "first", toolName: "Bash", input: { command: PUSH } });
      expect(first).toEqual([expect.objectContaining({ requested: "steer", ruleIds: [PUBLISH] })]);
    } finally {
      await runtime.dispose();
    }
  });
});
