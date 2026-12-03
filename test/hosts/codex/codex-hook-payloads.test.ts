import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { runCodexHook } from "../../../src/hosts/codex/codex-hook.js";
import { hookOptions, serveText, sessionDatabaseQuery, temporaryDirectories } from "../../support/hook-events.js";
import { fixturesPath } from "../../support/oracles.js";

/**
 * Hook payloads real Codex 0.153.4 sessions sent on stdin, with ids and paths made neutral but every field and its JSON
 * type kept. In the first session the model has the `apply_patch` tool, whose PreToolUse and PostToolUse name it. In the
 * second its model has none, so it writes the patch as a shell heredoc: Codex applies it itself, its PreToolUse names
 * it `Bash`, and no PostToolUse follows.
 */
const RECORDING = "codex-0.153.4.json";

const temporaryDirectory = temporaryDirectories("rerail-codex-payloads-");

type Payload = Record<string, unknown>;

/** The recorded payloads with `<cwd>` replaced by `cwd`, escaped as a JSON string's text (a Windows path's backslashes). */
function payloads(cwd: string): Payload[] {
  const text = readFileSync(fixturesPath("host", "hook-payloads", RECORDING), "utf8");
  return JSON.parse(text.replaceAll("<cwd>", JSON.stringify(cwd).slice(1, -1))) as Payload[];
}

describe("Codex hook against payloads real sessions sent", () => {
  it("records both sessions' patches as edits of the file they name, each with its result", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const errors: string[] = [];
    for (const payload of payloads(root)) {
      const { stderr } = await serveText(input => runCodexHook(input, options), JSON.stringify(payload));
      if (stderr !== "") errors.push(`${String(payload.hook_event_name)}: ${stderr.trim()}`);
    }
    expect(errors).toEqual([]);

    const rows = sessionDatabaseQuery<{ eventId: string; toolName: string | null; effect: string | null }>(
      root,
      "SELECT event_id AS eventId, json_extract(payload_json, '$.toolName') AS toolName, json_extract(payload_json, '$.effect') AS effect FROM events WHERE kind IN ('call', 'result') ORDER BY sequence",
    ).map(row => [row.eventId, row.toolName, row.effect === null ? null : JSON.parse(row.effect) as unknown]);
    const route = { kind: "edit", files: [join(root, "api", "route.py")] };
    expect(rows).toEqual([
      ["fixture-patch-tool-session:tool-call:exec-fixture-1", "Bash", expect.objectContaining({ kind: "command" })],
      ["fixture-patch-tool-session:tool-result:exec-fixture-1", "Bash", null],
      ["fixture-patch-tool-session:tool-call:exec-fixture-2", "apply_patch", route],
      ["fixture-patch-tool-session:tool-result:exec-fixture-2", "apply_patch", null],
      ["fixture-patch-tool-session:tool-call:exec-fixture-3", "Bash", expect.objectContaining({ kind: "command" })],
      ["fixture-patch-tool-session:tool-result:exec-fixture-3", "Bash", null],
      // The shell patch's result is the session's next hook, the `cat` that follows it.
      ["fixture-shell-patch-session:tool-call:exec-fixture-1", "apply_patch", route],
      ["fixture-shell-patch-session:tool-result:exec-fixture-1", "apply_patch", null],
      ["fixture-shell-patch-session:tool-call:exec-fixture-2", "Bash", expect.objectContaining({ kind: "command" })],
      ["fixture-shell-patch-session:tool-result:exec-fixture-2", "Bash", null],
    ]);
  });
});
