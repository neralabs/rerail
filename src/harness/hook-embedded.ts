import type { SemanticEmbedder } from "../engine/native/semantic-types.js";
import { openRecordWriter } from "../engine/storage/record-writes.js";
import type { SteerReceipt } from "../runtime/event-protocol.js";
import { RerailRuntime } from "../runtime/runtime.js";
import { steerReceiptWrite } from "../runtime/session-store.js";
import type { HookOutput, SessionLock } from "./hook-adapter.js";
import type { HookRun } from "./hook-host.js";

/** Runs a hook with an explicit embedder and its own runtime, without a daemon. */
export async function runEmbeddedHook(hook: HookRun, embedder: SemanticEmbedder, lock: SessionLock): Promise<HookOutput> {
  const { session, storageRoot, databasePath } = hook;
  const runtime = new RerailRuntime({ storageRoot, databasePath, workspaceRoot: session.cwd, embedder });
  try {
    return await hook.handle(runtime, storageRoot, lock);
  } finally {
    await runtime.dispose();
  }
}

/** Records a steer once its answer is written, waiting no longer than SQLite's busy timeout for the write lock. */
export function recordOwnReceipt(databasePath: string, receipt: SteerReceipt): void {
  const writer = openRecordWriter(databasePath);
  try {
    writer.write(steerReceiptWrite(databasePath, receipt));
  } finally {
    writer.close();
  }
}
