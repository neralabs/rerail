export interface QueuedEvent {
  readonly kind: string;
  readonly body: string;
}

const HIGH_WATER = 5_000;

export class EventQueue {
  readonly #queue: QueuedEvent[] = [];

  constructor(private readonly options: { log: (line: string) => void }) {}

  push(event: QueuedEvent): void {
    this.#queue.push(event);
    const depth = this.#queue.length;
    if (depth > HIGH_WATER) this.options.log(`rerail daemon: ${depth} events are waiting to be sent\n`);
  }

  take(max: number): QueuedEvent[] {
    return this.#queue.splice(0, max);
  }
}
