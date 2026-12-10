export interface Snapshot {
  readonly sessions: number;
}

export class StatusSnapshot {
  #warned = false;
  #failedAt: number | undefined;
  #last: Snapshot | undefined;

  constructor(private readonly read: () => Snapshot) {}

  /** When the last read failed, shown by `rerail status`. */
  failedAt(): number | undefined {
    return this.#failedAt;
  }

  current(): Snapshot | undefined {
    try {
      this.#last = this.read();
      return this.#last;
    } catch (error) {
      this.#failedAt = Date.now();
      if (!this.#warned) {
        this.#warned = true;
        process.stderr.write(`rerail daemon: could not read the status: ${(error as Error).message}\n`);
      }
      return this.#last;
    }
  }
}
