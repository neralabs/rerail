import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import { RerailDaemon } from "../../src/daemon/index.js";
import { SqliteSessionStore } from "../../src/runtime/index.js";
import { startFakeSink } from "../support/fake-sink.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("REMOTE_SINK");

const teardown: Array<() => Promise<void> | void> = [];
afterEach(async () => {
  for (const step of teardown.splice(0).reverse()) await step();
});

describe("remote sink with no remote configured", () => {
  it("keeps recorded events local", async () => {
    const dir = mkdtempSync(join(tmpdir(), "rerail-sink-paused-"));
    teardown.push(() => removeFolderSync(dir));
    const fake = await startFakeSink();
    teardown.push(() => fake.close());
    const dbFile = join(dir, "rerail.sqlite");
    const daemon = await RerailDaemon.start({ version: "test", databasePath: dbFile, workspaceRoot: dir, port: 0, remoteSink: { intervalMs: 100 } });
    teardown.push(() => daemon.close());

    const sessions = new SqliteSessionStore(dbFile, { repositoryId: "remote:example.com/team/app" });
    teardown.push(() => sessions.close());
    sessions.openSession({ host: "claude-code", sessionId: "s-9", cwd: dir }, Date.now());
    sessions.append({ sessionId: "s-9", eventId: "e-1", kind: "user-prompt", observedAt: Date.now(), payload: { text: "hi" } });

    await delay(500);
    expect(fake.requests).toHaveLength(0);
  });
});
