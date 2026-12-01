/**
 * Lineage a launcher records (`rerail provenance dispatch`, docs/attribution-registry.md, "Agents and provenance"): a
 * session whose host did not tell who started it takes the lineage recorded for it when it opens again.
 */
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { DatabaseApiStores, invokeOperation, operations } from "../../../src/api/index.js";
import { BREAKS, type Scene, scene } from "./support/attribution-scene.js";

let open: Scene | undefined;
afterEach(async () => {
  await open?.close();
  open = undefined;
});

/** Records, as `rerail provenance dispatch` does through the daemon's API, that `by`'s agent started `sessionId`. */
async function dispatch(s: Scene, sessionId: string, by: string): Promise<void> {
  const operation = operations.find(candidate => candidate.id === "provenance_dispatch")!;
  const stores = new DatabaseApiStores(s.databasePath, {
    health: () => ({ pid: process.pid, database: { path: s.databasePath, exists: true }, native: { ok: true } }),
    origin: () => "http://127.0.0.1:4737",
  });
  try {
    await invokeOperation(operation, stores, { sessionId, by: { sessionId: by } }, { kind: "person" });
  } finally {
    stores.close();
  }
}

describe("lineage a launcher records", () => {
  it("is the reopened worker's: its orchestrator's presence where both work does not tie with the worker's", { timeout: 60_000 }, async () => {
    const s = open = await scene();
    const o = await s.session("o", s.main);
    // The launcher passed no RERAIL_SESSION_ID on: the worker's hooks never tell who started it.
    const w = await s.session("w", s.main);
    await dispatch(s, "w", "o");
    // Quiet, the worker is suspended; its next event opens it again.
    await w.suspend();
    const waiting = await o.shell("orca wait --all");
    const serving = await w.shell("npm run dev");
    // The worker's dev server regenerates a file while both commands run in the checkout.
    await s.personWrites(join(s.main, "src", "generated.py"), BREAKS);
    expect([...(await serving.end()).steers, ...(await w.next()).steers, ...(await w.turnEnd()).steers]).toHaveLength(1);
    expect([...(await waiting.end()).steers, ...(await o.next()).steers, ...(await o.turnEnd()).steers]).toEqual([]);
  });
});
