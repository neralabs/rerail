import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { describe, expect, it, vi } from "vitest";
import { startHistorySync } from "../../src/daemon/history-sync.js";

async function withRoot(work: (root: string) => Promise<void>): Promise<void> {
  const root = mkdtempSync(join(tmpdir(), "history-quiet-"));
  try {
    await work(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

describe("history sync", () => {
  it("sends nothing while no history changes", async () => {
    await withRoot(async root => {
      const send = vi.fn();
      const sync = startHistorySync({ root, send, intervalMs: 50 });
      await delay(600);
      expect(send).not.toHaveBeenCalled();
      sync.stop();
    });
  });
});
