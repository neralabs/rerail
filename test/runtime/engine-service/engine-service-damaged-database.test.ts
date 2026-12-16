import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { SqliteAuditControlStore } from "../../../src/engine/index.js";
import { ingestEngineEvent, startEngineService } from "../../../src/runtime/engine-service.js";
import { putBackDamagedTable } from "../../support/engine/damaged-page.js";
import { eventRows, temporaryDirectories, testEmbedder } from "../../support/hook-events.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { startTestRepository } from "../../support/started-repository.js";

const directory = temporaryDirectories("rerail-damage-");

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

async function openService() {
  const cwd = await directory();
  const databasePath = join(cwd, "rerail.sqlite");
  const controls = new SqliteAuditControlStore(databasePath);
  try {
    controls.updateWorkspaceSettings(cwd, { mode: "steer" });
  } finally {
    controls.close();
  }
  const service = await startEngineService({ socketPath: testEngineEndpoint(cwd), storageRoot: join(cwd, "state"), databasePath, embedder: testEmbedder });
  const message = `SQLite reported damage in ${databasePath}: database disk image is malformed`;
  const start = (sessionId: string, folder = cwd) => ingestEngineEvent(service, { kind: "session-start", eventId: sessionId, session: { host: "claude-code", sessionId, cwd: folder } });
  return { service, start, message, cwd, databasePath };
}

it("refuses a damaged settings page over the socket and logs the file once but records a readable checkout", async () => {
  const other = await directory({ started: false });
  const { service, start, message, cwd, databasePath } = await openService();
  try {
    startTestRepository(other, databasePath);
    await putBackDamagedTable(databasePath, "audit_settings");
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    await expect(start("first")).rejects.toMatchObject({ code: "database-corrupt", message });
    await expect(start("second")).rejects.toMatchObject({ code: "database-corrupt", message });
    const damage = stderr.mock.calls.map(([chunk]) => String(chunk)).filter(line => line.includes("SQLite reported damage"));
    expect(damage).toEqual([`rerail: ${message}\n`]);
    expect(service.databaseDamageObserved()).toBe(true);
    // The other checkout has no saved settings. Its index lookup never reaches the damaged table page.
    await start("readable", other);
    expect(eventRows(cwd, ["session-start"])).toEqual([["readable", "session-start"]]);
  } finally {
    await service.close();
  }
});

it("reports damage first seen by the settings timer before another event arrives", async () => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  const { service, start, message, databasePath } = await openService();
  try {
    await start("idle");
    await putBackDamagedTable(databasePath, "audit_settings");
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    vi.runOnlyPendingTimers();
    const damage = stderr.mock.calls.map(([chunk]) => String(chunk)).filter(line => line.includes("SQLite reported damage"));
    expect(damage).toEqual([`rerail: ${message}\n`]);
    expect(service.databaseDamageObserved()).toBe(true);
  } finally {
    await service.close();
  }
});
