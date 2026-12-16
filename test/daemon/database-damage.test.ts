import { afterEach, expect, it, vi } from "vitest";
import { defaultRerailDatabasePath, SqliteAuditControlStore } from "../../src/engine/index.js";
import { putBackDamagedTable } from "../support/engine/damaged-page.js";
import { temporaryDirectories } from "../support/hook-events.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../support/native-daemon.js";
import { setUpTestRepository } from "../support/repository-rules.js";

const directory = temporaryDirectories("rerail-native-damage-");
afterEach(async () => {
  await closeNativeTestDaemons();
  vi.useRealTimers();
});

it.each([
  { host: "omp", operation: "initialize", table: "events" },
  { host: "pi", operation: "ingest", table: "audit_settings" },
])("reports a damaged $table page after $host $operation on /native/session", async ({ host, operation, table }) => {
  const root = await directory({ started: false });
  const path = defaultRerailDatabasePath();
  setUpTestRepository(root, {}, path);
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  const daemon = await startNativeTestDaemon(root);
  const sessionId = "native";
  const send = (body: object) => fetch(new URL("/native/session", daemon.url), {
    method: "POST",
    headers: { "content-type": "application/json", "x-rerail-access": daemon.state().accessToken!, authorization: `Bearer ${daemon.state().nativeToken!}` },
    body: JSON.stringify({ workspaceRoot: root, sessionId, host, ...body }),
  });
  const start = { operation: "initialize", entries: [], input: { cwd: root } };
  if (operation === "ingest") {
    const controls = new SqliteAuditControlStore(path);
    try {
      controls.updateWorkspaceSettings(root, { mode: "steer" });
    } finally {
      controls.close();
    }
    expect((await send(start)).status).toBe(200);
  }
  await putBackDamagedTable(path, table);
  const reply = await send(operation === "initialize" ? start : { operation, event: { kind: "user-prompt", sessionId, eventId: "p", text: "hello" } });
  expect(reply.status).toBe(400);
  expect(await reply.json()).toMatchObject({ error: "native-request-invalid", message: expect.stringContaining("database disk image is malformed") });
  expect(daemon.health().database).toEqual({ path, exists: true, damageObserved: true });
});
