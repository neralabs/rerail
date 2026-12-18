/** The bundle command hooks load for a local start check, a stop note, or a steer receipt. */
import { openRecordWriter } from "../engine/storage/record-writes.js";
import type { EngineLink, EngineRuntimeConfiguration } from "../runtime/daemon/engine-link.js";
import type { SteerReceipt } from "../runtime/event-protocol.js";
import { isRerailStarted } from "../runtime/daemon/start-state.js";
import { steerReceiptWrite } from "../runtime/daemon/steer-receipt-write.js";

export { isRerailStarted };
export { offHereNote } from "./off-here.js";

/**
 * Records the receipt of a steer the hook's answer carried, once that answer is written, never holding the hook on
 * another connection's write lock longer than its own record did. While the lock is free the hook records it at once
 * (`RecordWriter.writeNow`); otherwise it hands the receipt to the daemon while retrying the lock. An older daemon,
 * a daemon that has gone away or one whose write failed leaves the retries to run. If they reach the busy timeout too,
 * the hook reports why it could not write. A daemon that read the receipt but has not answered by then keeps it.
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
