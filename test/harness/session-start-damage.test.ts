import { afterEach, expect, it, vi } from "vitest";
import { runClaudeHook } from "../../src/hosts/claude/index.js";
import { runCodexHook } from "../../src/hosts/codex/index.js";
import { runCursorHook } from "../../src/hosts/cursor/index.js";
import { RerailRuntime } from "../../src/runtime/index.js";
import { hookOptions, temporaryDirectories } from "../support/hook-events.js";

const directory = temporaryDirectories("rerail-start-damage-");
afterEach(() => { vi.restoreAllMocks(); });

it.each([
  { host: "Claude Code", hook: runClaudeHook },
  { host: "Codex", hook: runCodexHook },
  { host: "Cursor", hook: runCursorHook },
])("gives recovery advice when database damage prevents a $host session start", async ({ host, hook }) => {
  const cwd = await directory();
  const options = hookOptions(cwd);
  const message = `SQLite reported damage in ${options.databasePath}: database disk image is malformed`;
  vi.spyOn(RerailRuntime.prototype, "ingest").mockRejectedValue(Object.assign(new Error(message), { code: "database-corrupt" }));
  const line = `${message}. Pause coding agents, then run rerail daemon stop. Before trying recovery, keep the original database and any -wal and -shm files together. Work on a copy or restore a known-good backup.`;
  const cursor = host === "Cursor";
  const input = cursor ? { cwd, hook_event_name: "sessionStart", conversation_id: "a" } : { cwd, hook_event_name: "SessionStart", session_id: "a", source: "startup" };
  await expect(hook(input, options)).resolves.toEqual(cursor ? {
    additional_context: `SQLite reported database damage, and Cursor shows the user nothing from Rerail. Begin your first reply with this line, exactly as written:\n${line}`,
  } : { systemMessage: line });
});
