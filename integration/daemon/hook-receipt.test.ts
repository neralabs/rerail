import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { Readable } from "node:stream";
import { afterEach, expect, it, vi } from "vitest";
import { sessionStartNote, type AdapterDelivery } from "../../src/engine/index.js";
import { pendingPath, type serveHook } from "../../src/harness/index.js";
import type { runClaudeHook } from "../../src/hosts/claude/index.js";
import { damageTable } from "../../test/support/engine/damaged-page.js";
import { hookOptions, sessionDatabaseQuery, temporaryDirectories } from "../../test/support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-built-hook-");
afterEach(() => vi.unstubAllEnvs());

type ClaudeHook = { serveHook: typeof serveHook; runClaudeHook: typeof runClaudeHook };

const entry = new URL("../../dist/hosts/claude/claude-hook.js", import.meta.url);
const built: ClaudeHook = await import(/* @vite-ignore */ entry.href);

it("names the damaged database when the built hook reads the checkout through its separate fallback bundle", async () => {
  const cwd = await temporaryDirectory();
  const options = hookOptions(cwd);
  damageTable(options.databasePath!, "checkouts");
  const input = { cwd, session_id: "a", hook_event_name: "SessionStart", source: "startup" };
  await expect(built.runClaudeHook(input, options)).resolves.toEqual({
    systemMessage: `SQLite reported damage in ${options.databasePath}: database disk image is malformed. Pause coding agents, then run rerail daemon stop. Before trying recovery, keep the original database and any -wal and -shm files together. Work on a copy or restore a known-good backup. Restart the daemon to clear the warning if SQLite's quick check passes.`,
  });
});

it("records the steer printed by the built Claude Code hook with an explicit embedder", async () => {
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
  await built.serveHook(input => built.runClaudeHook(input, options), {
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
