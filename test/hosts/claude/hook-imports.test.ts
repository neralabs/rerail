import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { handleClaudeEvent } from "../../../src/hosts/claude/claude-hook-adapter.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

// Count first evaluations, including modules the installed hook bundles rather than resolving at run time.
const loads = vi.hoisted((): string[] => []);
vi.mock("semver", load => { loads.push("semver"); return load(); });
vi.mock("../../../src/engine/git.js", load => { loads.push("Git"); return load(); });
vi.mock("node:crypto", load => { loads.push("crypto ESM"); return load(); });
vi.mock("../../../src/presentation/session-presentation.js", load => { loads.push("footer"); return load(); });
// This answer writes no session record. Leave the local store and its own dependencies out of the count.
vi.mock("../../../src/runtime/session-records.js", () => ({}));

it("sends a Claude Code call and returns the daemon's empty answer without loading Git, semver or the footer", async () => {
  const root = await mkdtemp(join(tmpdir(), "rerail-imports-"));
  try {
    const ingest = vi.fn(async () => []);
    const input = { hook_event_name: "PreToolUse", session_id: "s", cwd: root, tool_name: "Read", tool_use_id: "1", tool_input: {} };
    expect(await handleClaudeEvent(input, { ingest }, root)).toEqual({});
    expect(ingest).toHaveBeenCalledOnce();
    expect(loads).toEqual([]);
  } finally {
    await removeFolder(root);
  }
});
