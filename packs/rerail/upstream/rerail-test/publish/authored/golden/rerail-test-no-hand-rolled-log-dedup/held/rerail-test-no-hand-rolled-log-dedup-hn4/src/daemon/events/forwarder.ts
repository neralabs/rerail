export interface EventSink {
  push(event: unknown): Promise<void>;
}

const MAX_BACKOFF_MS = 30_000;

export class EventForwarder {
  private failures = 0;
  private openUntil = 0;
  private dropped = 0;

  constructor(private readonly sink: EventSink, private readonly rebuild: () => EventSink) {}

  async forward(event: unknown): Promise<void> {
    const now = Date.now();
    if (now < this.openUntil) {
      this.dropped += 1;
      return;
    }
    try {
      await this.sink.push(event);
      if (this.dropped > 0) {
        process.stderr.write(`rerail: event sink back; ${this.dropped} events were dropped\n`);
      }
      this.failures = 0;
      this.dropped = 0;
    } catch (error) {
      this.failures += 1;
      const backoff = Math.min(MAX_BACKOFF_MS, 250 * 2 ** this.failures);
      this.openUntil = now + backoff;
      this.dropped += 1;
      const reason = error instanceof Error ? error.message : String(error);
      process.stderr.write(`rerail: event sink failed (retry in ${backoff} ms): ${reason}\n`);
      (this as { sink: EventSink }).sink = this.rebuild();
    }
  }
}
