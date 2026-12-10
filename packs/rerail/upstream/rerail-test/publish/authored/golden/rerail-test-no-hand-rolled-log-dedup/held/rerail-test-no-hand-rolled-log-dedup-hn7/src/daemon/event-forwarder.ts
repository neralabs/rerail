export interface ForwarderOptions {
  send: (event: string) => Promise<void>;
  log?: (line: string) => void;
  baseDelayMs?: number;
  maxDelayMs?: number;
}

export class EventForwarder {
  readonly #send: (event: string) => Promise<void>;
  readonly #log: (line: string) => void;
  readonly #baseDelayMs: number;
  readonly #maxDelayMs: number;
  #openUntil = 0;
  #consecutiveFailures = 0;
  #dropped = 0;

  constructor(options: ForwarderOptions) {
    this.#send = options.send;
    this.#log = options.log ?? (line => process.stderr.write(line));
    this.#baseDelayMs = options.baseDelayMs ?? 500;
    this.#maxDelayMs = options.maxDelayMs ?? 60_000;
  }

  async forward(event: string): Promise<void> {
    if (Date.now() < this.#openUntil) {
      this.#dropped += 1;
      return;
    }
    try {
      await this.#send(event);
      if (this.#dropped > 0) this.#log(`rerail daemon: forwarding resumed, ${this.#dropped} events dropped\n`);
      this.#consecutiveFailures = 0;
      this.#dropped = 0;
    } catch (error) {
      this.#consecutiveFailures += 1;
      const delay = Math.min(this.#maxDelayMs, this.#baseDelayMs * 2 ** (this.#consecutiveFailures - 1));
      this.#openUntil = Date.now() + delay;
      this.#log(`rerail daemon: forwarding failed, pausing ${delay} ms: ${error instanceof Error ? error.message : String(error)}\n`);
    }
  }
}
