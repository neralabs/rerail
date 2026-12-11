import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { Readable } from "node:stream";
import { afterEach, expect, it, vi } from "vitest";
import { sessionStartNote, type AdapterDelivery } from "../../src/engine/index.js";
import { pendingPath, type serveHook } from "../../src/harness/index.js";
import type { runClaudeHook } from "../../src/hosts/claude/index.js";
import { hookOptions, sessionDatabaseQuery, temporaryDirectories } from "../../test/support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-built-hook-");
afterEach(() => vi.unstubAllEnvs());

type ClaudeHook = { serveHook: typeof serveHook; runClaudeHook: typeof runClaudeHook };

it("records the steer printed by the built Claude Code hook with an explicit embedder", async () => {
  const entry = new URL("../../dist/hosts/claude/claude-hook.js", import.meta.url);
  const { serveHook, runClaudeHook } = await import(/* @vite-ignore */ entry.href) as ClaudeHook;
  const root = await temporaryDirectory();
  const callerEnv = join(root, "caller.env");
  const callerExport = "export RERAIL_SESSION_ID=caller\n";
  await writeFile(callerEnv, callerExport);
  vi.stubEnv("CLAUDE_ENV_FILE", callerEnv);
  vi.stubEnv("CLAUDE_PROJECT_DIR", root);
  const options = hookOptions(root);
  const pending = pendingPath(options.storageRoot!, "claude-code", "session-1");
  const steer: AdapterDelivery = {
    sessionId: "session-1", requested: "steer", mechanism: "deferred-context", content: "Use the project logger.", ruleIds: ["rule:logger"], rules: [],
  };
  await mkdir(dirname(pending), { recursive: true });
  await writeFile(pending, JSON.stringify([steer]));

  const written = { stdout: "", stderr: "" };
  vi.stubEnv("CLAUDE_ENV_FILE", undefined);
  await serveHook(input => runClaudeHook(input, options), {
    stdin: Readable.from([JSON.stringify({ cwd: root, session_id: "session-1", hook_event_name: "SessionStart", source: "startup" })]),
    stdout: { write(chunk, callback) { written.stdout += chunk; callback(); } },
    stderr: { write(chunk) { written.stderr += chunk; } },
  });

  expect(await readFile(callerEnv, "utf8")).toBe(callerExport);
  expect(written.stderr).toBe("");
  const note = sessionStartNote(undefined, "claude-code", "session-1", { setUp: true, ruleCount: null });
  expect(JSON.parse(written.stdout)).toEqual({
    hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: `${note}\n\nUse the project logger.` },
  });
  const rows = sessionDatabaseQuery<{ sessionId: string; payload: string }>(
    root, "SELECT session_id AS sessionId, payload_json AS payload FROM events WHERE kind = 'steering-delivered'",
  );
  expect(rows).toHaveLength(1);
  expect(rows[0]!.sessionId).toBe("session-1");
  expect(JSON.parse(rows[0]!.payload)).toEqual({ ruleIds: ["rule:logger"] });
});
