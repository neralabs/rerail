const BUDGET_BYTES = 256 * 1024 * 1024;

export class WriteBudget {
  #written = 0;

  /** Bytes written since the last compaction, shown by `rerail status`. */
  used(): number {
    return this.#written;
  }

  add(bytes: number): void {
    const total = this.#written + bytes;
    this.#written = total;
    if (total > BUDGET_BYTES) console.warn(`rerail: ${total} bytes written since the last compaction`);
  }

  reset(): void {
    this.#written = 0;
  }
}
