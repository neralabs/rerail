import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, expect, it, vi } from "vitest";
import { SqliteAuditControlStore } from "../../../src/engine/index.js";
import { ingestEngineEvent, startEngineService } from "../../../src/runtime/engine-service.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { eventRows, temporaryDirectories, testEmbedder } from "../../support/hook-events.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { startTestRepository } from "../../support/started-repository.js";

const directory = temporaryDirectories("rerail-damage-");
const corruption = new Database.SqliteError("database disk image is malformed", "SQLITE_CORRUPT");

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

async function openService() {
  const cwd = await directory();
  const databasePath = join(cwd, "rerail.sqlite");
  const service = await startEngineService({ socketPath: testEngineEndpoint(cwd), storageRoot: join(cwd, "state"), databasePath, embedder: testEmbedder });
  const message = `SQLite reported damage in ${databasePath}: database disk image is malformed`;
  const start = (sessionId: string, folder = cwd) => ingestEngineEvent(service, { kind: "session-start", eventId: sessionId, session: { host: "claude-code", sessionId, cwd: folder } });
  return { service, start, message, cwd, databasePath };
}

it("refuses direct and wrapped SQLite damage over the socket and logs the file once but records a readable checkout", async () => {
  const other = await directory({ started: false });
  const { service, start, message, cwd, databasePath } = await openService();
  try {
    startTestRepository(other, databasePath);
    vi.spyOn(RerailRuntime.prototype, "ingest").mockRejectedValueOnce(corruption).mockRejectedValueOnce(new Error("query failed", { cause: corruption }));
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    await expect(start("direct")).rejects.toMatchObject({ code: "database-corrupt", message });
    await expect(start("wrapped")).rejects.toMatchObject({ code: "database-corrupt", message });
    expect(stderr.mock.calls.map(([chunk]) => String(chunk)).join("")).toBe(`rerail: ${message}\n`);
    expect(service.databaseDamageObserved()).toBe(true);
    await start("readable", other);
    expect(eventRows(cwd, ["session-start"])).toEqual([["readable", "session-start"]]);
  } finally {
    await service.close();
  }
});

it("reports damage first seen by the settings timer before another event arrives", async () => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  const { service, start, message } = await openService();
  try {
    await start("idle");
    vi.spyOn(SqliteAuditControlStore.prototype, "dataVersion")
      .mockImplementationOnce(() => { throw new Error("read failed"); })
      .mockImplementation(() => { throw new Error("query failed", { cause: corruption }); });
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    // The first failed read and the damaged page have the same outer error class.
    vi.advanceTimersByTime(250);
    stderr.mockClear();
    vi.advanceTimersByTime(500);
    expect(stderr.mock.calls.map(([chunk]) => String(chunk)).join("")).toBe(`rerail: ${message}\n`);
    expect(service.databaseDamageObserved()).toBe(true);
  } finally {
    await service.close();
  }
});
