import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { SessionEndScans } from "../../../src/runtime/daemon/session-end-scans.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { testEmbedder } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { startTestRepository, stopTestRepository } from "../../support/started-repository.js";

const temporaryDirectories: string[] = [];
afterEach(async () => {
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

/** A runtime over a checkout Rerail is set up and started in, whose sessions' ends ask `requested` for scans. */
async function runtimeAt(): Promise<{ runtime: RerailRuntime; checkout: string; databasePath: string; requested: string[] }> {
  const root = realpathSync(await mkdtemp(join(tmpdir(), "rerail-session-end-scan-")));
  temporaryDirectories.push(root);
  const checkout = join(root, "checkout");
  mkdirSync(checkout);
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: checkout });
  execFileSync("git", ["commit", "-q", "--allow-empty", "-m", "base"], { cwd: checkout });
  const databasePath = join(root, "rerail.sqlite");
  setUpTestRepository(checkout, {}, databasePath);
  startTestRepository(checkout, databasePath);
  const requested: string[] = [];
  const sessionEndScans = new SessionEndScans(async scanned => { requested.push(scanned); });
  const runtime = new RerailRuntime({
    storageRoot: join(root, "sessions"), databasePath, workspaceRoot: checkout, embedder: testEmbedder, autostart: false, startGate: true,
    sessionEndScans,
  });
  return { runtime, checkout, databasePath, requested };
}

describe("the scan at a session's end", () => {
  it("asks for the session's checkout when the session ends, and for none when the daemon stops with it open", async () => {
    const { runtime, checkout, requested } = await runtimeAt();
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "omp", sessionId: "ends", cwd: checkout } });
      await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: "ends" });
      expect(requested).toEqual([checkout]);
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "omp", sessionId: "open", cwd: checkout } });
    } finally {
      await runtime.dispose();
    }
    expect(requested).toEqual([checkout]);
  });

  it("asks for nothing where Rerail is stopped", async () => {
    const { runtime, checkout, databasePath, requested } = await runtimeAt();
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "omp", sessionId: "stopped", cwd: checkout } });
      stopTestRepository(checkout, databasePath);
      await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: "stopped" });
    } finally {
      await runtime.dispose();
    }
    expect(requested).toEqual([]);
  });
});
