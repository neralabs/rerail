import { afterEach, describe, expect, it } from "vitest";
import { defaultRerailDatabasePath, SqliteAuditControlStore } from "../../src/engine/index.js";
import { runClaudeHook } from "../../src/hosts/claude/index.js";
import { runCodexHook } from "../../src/hosts/codex/index.js";
import { runCursorHook } from "../../src/hosts/cursor/index.js";
import { damageTable, putBackDamagedTable } from "../support/engine/damaged-page.js";
import { hookOptions, temporaryDirectories } from "../support/hook-events.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../support/native-daemon.js";
import { setUpTestRepository } from "../support/repository-rules.js";

const directory = temporaryDirectories("rerail-start-damage-");
afterEach(closeNativeTestDaemons);

describe.each([
  { host: "Claude Code", hook: runClaudeHook },
  { host: "Codex", hook: runCodexHook },
  { host: "Cursor", hook: runCursorHook },
])("$host session start", ({ host, hook }) => {
  const input = (cwd: string) => host === "Cursor" ? { cwd, hook_event_name: "sessionStart", conversation_id: "a" }
    : { cwd, hook_event_name: "SessionStart", session_id: "a", source: "startup" };
  function advice(path: string) {
    const line = `SQLite reported damage in ${path}: database disk image is malformed. Pause coding agents, then run rerail daemon stop. Before trying recovery, keep the original database and any -wal and -shm files together. Work on a copy or restore a known-good backup. Restart the daemon to clear the warning if SQLite's quick check passes.`;
    return host === "Cursor" ? {
      additional_context: `SQLite reported database damage, and Cursor shows the user nothing from Rerail. Begin your first reply with this line, exactly as written:\n${line}`,
    } : { systemMessage: line };
  }

  it("gives recovery advice when the hook cannot read the checkout", async () => {
    const cwd = await directory();
    const options = hookOptions(cwd);
    damageTable(options.databasePath!, "checkouts");
    await expect(hook(input(cwd), options)).resolves.toEqual(advice(options.databasePath!));
  });

  it("gives recovery advice when the daemon refuses the start over damaged settings", async () => {
    const cwd = await directory({ started: false });
    const path = defaultRerailDatabasePath();
    setUpTestRepository(cwd, {}, path);
    const controls = new SqliteAuditControlStore(path);
    try {
      controls.updateWorkspaceSettings(cwd, { mode: "steer" });
    } finally {
      controls.close();
    }
    await startNativeTestDaemon(cwd);
    await putBackDamagedTable(path, "audit_settings");
    await expect(hook(input(cwd))).resolves.toEqual(advice(path));
  });
});
