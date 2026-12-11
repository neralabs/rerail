/**
 * Rare and fallback paths for one-shot hooks that open SQLite, load Drizzle or construct an in-process
 * `RerailRuntime`. Built as its own standalone bundle (`dist/harness/hook-fallback.js`) and loaded lazily at run time
 * by `hook-host.ts` so normal daemon-backed hooks never load SQLite, Drizzle or the daemon runtime.
 */
import { openRecordWriter } from "../engine/storage/record-writes.js";
import type { EngineLink, EngineRuntimeConfiguration } from "../runtime/daemon/engine-link.js";
import type { SteerReceipt } from "../runtime/event-protocol.js";
import { isRerailStarted } from "../runtime/repository-start.js";
import { steerReceiptWrite } from "../runtime/session-store.js";

export { RerailRuntime } from "../runtime/runtime.js";
export { isRerailStarted };
export { offHereNote } from "./off-here.js";

/**
 * Records the receipt of a steer the hook's answer carried, once that answer is written, never holding the hook on
 * another connection's write lock longer than its own record did. While the lock is free the hook records it at once
 * (`RecordWriter.writeNow`); otherwise it hands the receipt to the daemon while retrying the lock.
 */
export async function recordReceipt(
  link: EngineLink,
  configuration: EngineRuntimeConfiguration,
  databasePath: string,
  receipt: SteerReceipt,
): Promise<void> {
  const write = steerReceiptWrite(databasePath, receipt);
  const writer = openRecordWriter(databasePath);
  const stop = new AbortController();
  let refused = false;
  try {
    if (writer.writeNow(write)) return;
    const written = writer.writeWhenFree(write, stop.signal);
    const handed = link.handReceipt(receipt, configuration, stop.signal).then(taken => {
      refused = !taken;
      return taken || written;
    });
    if (!await Promise.race([written, handed]) && refused) {
      throw new Error("the steer's receipt was not recorded: another process held the database's write lock past the busy timeout, and the Rerail daemon did not take it");
    }
  } finally {
    stop.abort();
    writer.close();
  }
}

/**
 * Records the receipt of a steer the answer of a hook that runs its own runtime (tests, embedded hosts) carried, once
 * that answer is written.
 */
export function recordOwnReceipt(databasePath: string, receipt: SteerReceipt): void {
  const writer = openRecordWriter(databasePath);
  try {
    writer.write(steerReceiptWrite(databasePath, receipt));
  } finally {
    writer.close();
  }
}
