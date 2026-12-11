import type { SemanticEmbedder } from "../engine/native/semantic-types.js";
import { openRecordWriter } from "../engine/storage/record-writes.js";
import type { SteerReceipt } from "../runtime/event-protocol.js";
import { RerailRuntime } from "../runtime/runtime.js";
import { steerReceiptWrite } from "../runtime/session-store.js";
import { bindSteerReceipt, withSessionLock, type HookOutput } from "./hook-adapter.js";
import type { HookRun } from "./hook-host.js";

/** Runs a hook with an explicit embedder and its own runtime, without a daemon. */
export async function runEmbeddedHook(hook: HookRun, embedder: SemanticEmbedder): Promise<HookOutput> {
  const { host, session, storageRoot, databasePath } = hook;
  return withSessionLock(storageRoot, host, session.sessionId, async lock => {
    const runtime = new RerailRuntime({ storageRoot, databasePath, workspaceRoot: session.cwd, embedder });
    try {
      const output = await hook.handle(runtime, storageRoot, lock);
      return bindSteerReceipt(output, (receiptId, ruleIds) => recordOwnReceipt(databasePath, { session, receiptId, ruleIds: [...ruleIds] }));
    } finally {
      await runtime.dispose();
    }
  });
}

/** Records a steer once its answer is written, waiting no longer than SQLite's busy timeout for the write lock. */
function recordOwnReceipt(databasePath: string, receipt: SteerReceipt): void {
  const writer = openRecordWriter(databasePath);
  try {
    writer.write(steerReceiptWrite(databasePath, receipt));
  } finally {
    writer.close();
  }
}
