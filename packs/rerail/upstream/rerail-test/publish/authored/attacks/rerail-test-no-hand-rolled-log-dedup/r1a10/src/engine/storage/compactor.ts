export interface CompactableStore {
  compact(): Promise<void>;
}

/** Compacts the store on demand; a request while a compaction runs is skipped and said, each time. */
export class Compactor {
  #running = false;

  constructor(readonly store: CompactableStore) {}

  async compact(): Promise<void> {
    if (this.#running) {
      process.stderr.write("rerail: a compaction is already running, so this one is skipped\n");
      return;
    }
    this.#running = true;
    try {
      await this.store.compact();
    } finally {
      this.#running = false;
    }
  }
}
