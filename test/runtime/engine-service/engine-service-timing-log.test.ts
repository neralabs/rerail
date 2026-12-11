import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import { startEngineService } from "../../../src/runtime/engine-service.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { testEmbedder } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { startTestRepository } from "../../support/started-repository.js";

const SESSION = "timing-log";

describe("an engine service's hook runtimes", () => {
  // A hook names its configuration, and the runtime made for it dropped the service's timing log: hook sessions wrote
  // none of the runtime's timing lines.
  it("write their timing lines to the service's timing log when the hook names its configuration", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-timing-log-"));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const lines: string[] = [];
    const service = await startEngineService({
      socketPath: testEngineEndpoint(root),
      storageRoot: join(root, "state"),
      databasePath,
      embedder: testEmbedder,
      timingLog: line => lines.push(line),
    });
    onTestFinished(async () => {
      await service.close();
    });
    const configuration = { storageRoot: join(root, "state"), modelPath: resolve("model"), databasePath, workspaceRoot: root };
    await service.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: SESSION, cwd: root } }, configuration);
    await vi.waitFor(() => expect(lines).toContainEqual(expect.stringMatching(/^rerail: code-rule evaluator of session timing-log opened in \d+ ms\n$/u)), { timeout: 4_000 });
  });
});
