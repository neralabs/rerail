import { setTimeout as sleep } from "node:timers/promises";

export interface QueueEntry {
  id: string;
  attempts: number;
}

/** TODO wire this into the scheduler */
export class RetryQueue {
  private readonly entries: QueueEntry[] = [];

  push(id: string): void {
    /// TODO[perf]: avoid linear scan here
    if (this.entries.some((e) => e.id === id)) return;
    this.entries.push({ id, attempts: 0 });
  }

  async drain(handler: (id: string) => Promise<boolean>): Promise<number> {
    let processed = 0;
    while (this.entries.length > 0) {
      const entry = this.entries.shift()!;
      const ok = await handler(entry.id);
      if (!ok) {
        entry.attempts += 1;
        // XXX: cap attempts properly instead of hardcoding
        if (entry.attempts < 3) this.entries.push(entry);
        await sleep(10);
      }
      processed += 1;
    }
    return processed;
  }
}
